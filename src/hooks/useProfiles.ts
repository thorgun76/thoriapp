import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../lib/api';
import { buildProfileCommand, checkManualCommand } from '../lib/command';
import { deniedCommand, deniedReason, isDenied, isDeniedCommand } from '../lib/anticheat';
import type { GameEngine, IdentidadDeJuego, ImportPreview, Profile } from '../lib/types';

interface UseProfilesOptions {
  /** Tags de hardware para filtrar recomendaciones. Getter para no recrear callbacks. */
  getHwTags: () => string[];
  /** GPU del equipo, para los parámetros del motor que dependen del modelo (RT). */
  getGpuName?: () => string | null;
  /** Avisos (toast). */
  onNotify?: (message: string) => void;
}

/**
 * Perfiles guardados: carga, reconstrucción de comandos, guardado, borrado,
 * reordenado e import/export.
 *
 * La reconstrucción de comandos se hace EN PARALELO. Antes era un bucle
 * secuencial de 4 llamadas IPC por perfil (~80 round-trips en serie con 20
 * perfiles) y bloqueaba el arranque.
 */
export function useProfiles({ getHwTags, getGpuName, onNotify }: UseProfilesOptions) {
  const [profiles, setProfiles] = useState<Profile[]>([]);
  /**
   * Lo **derivado** por Rust para cada perfil, **por posición** en `profiles`.
   *
   * No se indexa por `id`: dos perfiles históricos pueden compartir id (colecciones
   * antiguas lo permitían), y un índice por id **sobrescribía** uno con otro, de modo que la
   * fila visible y sus datos derivados dejaban de corresponderse. La posición es única por
   * construcción y respeta el orden de la colección, que es el que se pinta.
   *
   * No forma una segunda colección de perfiles: `profiles` sigue siendo la única lista. Es
   * un índice de los datos que Rust calcula y no se persisten, para poder agrupar y para no
   * operar sobre un id repetido.
   */
  const [derivado, setDerivado] = useState<Array<{ juego_id: string | null; id_ambiguo: boolean }>>([]);
  /**
   * Identidad **estructurada** de cada perfil, por posición.
   *
   * Hace falta para devolvérsela a Rust (borrar los perfiles del juego) sin recomponerla en
   * React a partir del appid: un externo con AppID 0 no puede reconstruirse. `null` = perfil
   * histórico sin identidad acreditada.
   */
  const [identidades, setIdentidades] = useState<Array<IdentidadDeJuego | null>>([]);
  /**
   * Estado de la **lectura** de la colección.
   *
   * Antes un fallo al leer se tragaba en `console.error` y la colección quedaba vacía, así
   * que un `profiles.json` ilegible se presentaba como «no tienes perfiles» —y sobre ese
   * vacío falso se podía guardar, pisando el fichero bueno—. Ahora el error se distingue
   * del vacío real y la interfaz puede decirlo y ofrecer reintentar.
   */
  const [estadoDeLectura, setEstadoDeLectura] = useState<
    | { tipo: 'cargando' }
    | { tipo: 'disponible' }
    | { tipo: 'error'; mensaje: string }
  >({ tipo: 'cargando' });
  /**
   * Comando guardado de cada perfil, **por posición** en `profiles`.
   *
   * No es un índice por id: dos perfiles históricos pueden compartir id y entonces una fila
   * acabaría mostrando el comando de la otra. `null` = no se pudo reconstruir.
   */
  const [profileCommands, setProfileCommands] = useState<Array<string | null>>([]);
  /** Importación a la espera de que el usuario confirme en el cuadro de vista previa. */
  const [pendingImport, setPendingImport] = useState<{
    content: string;
    preview: ImportPreview;
  } | null>(null);

  const mountedRef = useRef(true);
  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
    };
  }, []);

  /**
   * Reconstruye un comando. `ctx` cachea lo que es igual para todos los
   * perfiles (recomendaciones de comunidad por hardware, y motor por appid),
   * así N perfiles no repiten N veces la misma consulta.
   *
   * Si el juego está `Denied` por el anti-cheat, el comando **no se reconstruye**:
   * se devuelve el motivo. Un perfil guardado antes de que la app bloqueara estos
   * juegos seguía generando un comando válido, y esa era la puerta de atrás del
   * bloqueo de la vista del juego.
   */
  const rebuildOne = useCallback(
    async (
      profile: Profile,
      communityRecs: Awaited<ReturnType<typeof api.getCommunityRecommendations>>,
      /** Indexadas por `juego_id`: la clave canónica que calcula Rust. */
      engineCache: Map<string, GameEngine | null>,
      /** Un solo aviso por juego, no por appid: dos juegos externos no comparten clave. */
      deniedCache?: Map<string, string | null>,
      /** Clave canónica del juego. `null` = sin identidad: no se comparte caché. */
      juegoId?: string | null
    ): Promise<string> => {
      // Lo primero: el comando que se guardó, literal.
      //
      // Reconstruirlo a partir de `enabled_params` no puede dar lo mismo: los argumentos que
      // Thoriapp no conoce no están en el catálogo, así que no hay de dónde sacarlos, y el
      // orden lo decide el motor al serializar. Por eso se guarda el texto.
      //
      // Se valida igual que un manual: un archivo importado puede traer cualquier cosa y
      // esta es la puerta por la que ese texto llegaría a la caja del comando.
      if (profile.command && profile.command.trim()) {
        const guardado = profile.command.trim();
        if (checkManualCommand(guardado).safe) return guardado;
      }

      if (profile.use_manual_command && profile.manual_command) {
        // Mismo criterio que `buildProfileCommand`: un comando manual que no pasa la
        // comprobación se ignora y el perfil se reconstruye normal. Si no se hiciera
        // aquí, un perfil importado antes de este cambio seguiría devolviendo su
        // comando tal cual por esta puerta.
        const manual = profile.manual_command.trim();
        if (checkManualCommand(manual).safe) {
          return manual;
        }
      }
      try {
        // appid 0 = juego de otro launcher: no hay ficha de anti-cheat que consultar.
        //
        // La caché se indexa por `juego_id` cuando existe. Si el juego **no** tiene
        // identidad acreditada no se usa caché: compartir una entrada por appid haría que
        // la comprobación de un juego externo respondiera por otro.
        const claveDeCache = juegoId ?? null;
        if (profile.appid !== 0) {
          let denial =
            claveDeCache === null ? undefined : deniedCache?.get(claveDeCache);
          if (denial === undefined) {
            denial = await api
              .getAnticheatInfo(profile.appid)
              .then((r) => (isDenied(r.info) ? deniedReason(r.info) : null))
              // Si el catálogo no se puede leer, no se bloquea: negar por defecto
              // dejaría sin comando a juegos que funcionan sin problema.
              .catch(() => null);
            if (claveDeCache !== null) deniedCache?.set(claveDeCache, denial);
          }
          // `null` = aún no se consultó; `''` = se consultó y no está denegado.
          if (denial) return deniedCommand(profile.appid);
        }

        const rules = await api.getRules(profile.appid);

        // Mismo criterio que el anti-cheat: si no hay identidad acreditada no se cachea,
        // para no devolver el motor de un juego para el comando de otro.
        let engine =
          claveDeCache === null ? undefined : engineCache.get(claveDeCache);
        if (engine === undefined) {
          engine = await api.detectEngine(profile.appid, profile.game_name);
          if (claveDeCache !== null) engineCache.set(claveDeCache, engine);
        }
        const engineRecs = engine
          ? await api.getEngineRecommendations(engine, getGpuName?.() ?? null)
          : [];

        return buildProfileCommand(profile, rules, communityRecs, engine, engineRecs);
      } catch (e) {
        console.error(`Error al reconstruir comando para perfil ${profile.id}:`, e);
        return '%command%';
      }
    },
    [getGpuName]
  );

  /**
   * Carga todos los perfiles y reconstruye sus comandos en paralelo.
   *
   * Devuelve si la lectura salió bien. No lanza: quien llama necesita distinguir «el
   * guardado falló» de «el guardado fue bien pero la lista no se pudo releer», y un `throw`
   * desde aquí convertía lo segundo en lo primero.
   */
  const loadAll = useCallback(async (): Promise<boolean> => {
    setEstadoDeLectura({ tipo: 'cargando' });
    try {
      const [allProfiles, communityRecs] = await Promise.all([
        api.loadProfiles(),
        api.getCommunityRecommendations(getHwTags()).catch(() => []),
      ]);
      if (!mountedRef.current) return true;

      // `PerfilParaUi` es el perfil persistido + lo que Rust deriva de él. La colección
      // sigue siendo una sola (`profiles`); `juego_id`/`id_ambiguo` solo se indexan aparte
      // porque no se persisten y hacen falta para agrupar y para no operar por id repetido.
      setProfiles(allProfiles.map((p) => p.perfil));
      setDerivado(
        allProfiles.map((p) => ({
          juego_id: p.juego_id,
          id_ambiguo: p.id_ambiguo,
        }))
      );
      setIdentidades(allProfiles.map((p) => p.perfil.identidad ?? null));

      // Las cachés se indexan por **juego_id** (la clave que calcula Rust), no por appid:
      // con appid todos los juegos externos caían en `0` y compartían entrada de caché,
      // de modo que el motor detectado para uno se aplicaba al comando de otro.
      const engineCache = new Map<string, GameEngine | null>();
      const deniedCache = new Map<string, string | null>();
      // Los comandos se guardan **por posición**, igual que las claves de identidad.
      //
      // Indexarlos por `perfil.id` con `Object.fromEntries` hacía que dos perfiles históricos
      // con el mismo id se pisaran: el último sobrescribía al primero y una fila mostraba el
      // comando de su gemelo. La posición es única por construcción.
      const comandos = await Promise.all(
        allProfiles.map(({ perfil, juego_id }) =>
          rebuildOne(perfil, communityRecs, engineCache, deniedCache, juego_id)
        )
      );
      if (!mountedRef.current) return true;
      setProfileCommands(comandos);
      setEstadoDeLectura({ tipo: 'disponible' });
      return true;
    } catch (e) {
      console.error('Error al cargar perfiles:', e);
      if (!mountedRef.current) return false;
      // La colección se deja **como estaba**: lo que no se pudo leer no se sustituye por
      // un vacío, y sin lectura válida no se habilita guardar.
      setEstadoDeLectura({
        tipo: 'error',
        mensaje: e instanceof Error ? e.message : String(e),
      });
      return false;
    }
  }, [getHwTags, rebuildOne]);

  /** Copia al portapapeles el comando de un perfil (recalculado al momento). */
  const copyCommand = useCallback(
    async (profile: Profile) => {
      let command = '%command%';
      try {
        const communityRecs = await api
          .getCommunityRecommendations(getHwTags())
          .catch(() => []);
        command = await rebuildOne(
          profile,
          communityRecs,
          new Map(),
          undefined,
          // Se busca por **identidad de objeto**, no por id: con ids repetidos el índice
          // por id devolvía el derivado del gemelo.
          derivado[profiles.indexOf(profile)]?.juego_id ?? null
        );
      } catch (e) {
        console.error('Error al cargar perfil:', e);
      }
      // Perfil de un juego con anti-cheat denegado: `command` es el motivo, no
      // un comando. Se avisa y NO se toca el portapapeles, para que nadie pegue
      // ahí lo que había (potencialmente el comando de otro juego).
      if (isDeniedCommand(command)) {
        onNotify?.(`✗ ${command}`);
        return;
      }
      await navigator.clipboard.writeText(command);
      onNotify?.(`✓ Comando copiado: ${command}`);
    },
    [getHwTags, rebuildOne, onNotify, derivado]
  );

  /**
   * Perfiles de un juego, derivados de la colección única.
   *
   * Es una derivación, no una segunda colección: si hubiera dos listas habría dos verdades
   * y la biblioteca global y la del juego podrían discrepar.
   *
   * Se filtra por la **clave de identidad** que calcula Rust (`juego_id`), no por AppID:
   * con AppID todos los juegos externos valen 0 y la ficha de uno enseñaba los perfiles de
   * otro. Un juego sin identidad no tiene perfiles, porque ninguno podría acreditarse suyo.
   *
   * @param juegoId Clave canónica del juego. `null` = sin identidad ⇒ sin perfiles.
   */
  const profilesForGame = useCallback(
    (juegoId: string | null | undefined): Profile[] =>
      juegoId === null || juegoId === undefined
        ? []
        : profiles.filter((_, i) => derivado[i]?.juego_id === juegoId),
    [profiles, derivado]
  );

  /**
   * Resultado de un guardado, con la distinción que el diálogo necesita.
   *
   * `ok` es lo que decide si se cierra el diálogo y si se anuncia éxito, y depende **solo**
   * de que Rust confirmara el guardado. La recarga de la colección es posterior y puede
   * fallar por su cuenta: si eso ocurriera, lo guardado sigue estando guardado y presentarlo
   * como un fallo llevaría al usuario a repetirlo (y a crear un duplicado).
   */
  /** Comprueba que lo que llegó por el IPC es un perfil con id, sin confiar en el tipo. */
  function esPerfilDevuelto(valor: unknown): valor is Profile {
    return (
      typeof valor === 'object' &&
      valor !== null &&
      typeof (valor as { id?: unknown }).id === 'string' &&
      (valor as { id: string }).id.length > 0
    );
  }

  type ResultadoDeGuardado = {
    /**
     * Perfil exacto que devolvió Rust. `null` solo si el guardado falló.
     *
     * Es un `Profile` **plano**, no un `PerfilParaUi`: `save_profile` devuelve
     * `Result<Profile, String>`, sin la envoltura `{ perfil, juego_id, id_ambiguo }` que sí
     * traen `load_profiles` y `validar_carga_de_perfil`. Tiparlo como `PerfilParaUi` hacía
     * que el acceso `guardado.perfil.id` compilara y fallara en ejecución con
     * «undefined is not an object», después de que Rust ya hubiera guardado.
     */
    guardado: Profile | null;
    /** La recarga posterior de la lista falló. El guardado, no. */
    recargaFallida: boolean;
    /** Mensaje de Rust cuando el guardado falló de verdad. */
    error: string | null;
  };

  /**
   * Guarda el perfil del juego abierto.
   *
   * Devuelve el `Profile` **exacto** que confirmó Rust, con su id definitivo. Antes se
   * recargaba la lista y se buscaba «el que tiene este appid y este nombre», lo que fallaba
   * con dos perfiles homónimos y con dos juegos externos (ambos con appid 0).
   *
   * El aviso de éxito se emite **después** de recargar la colección: emitirlo antes hacía
   * que la notificación se pintara por debajo del diálogo mientras aún estaba abierto. El
   * mensaje lo decide quien llama, que es el único que sabe en qué orden cerrar el diálogo
   * y mostrar el aviso; aquí solo se entrega el resultado.
   */
  const save = useCallback(
    async (
      payload: Parameters<typeof api.saveProfile>[0] & { juego: IdentidadDeJuego },
      _name: string
    ): Promise<ResultadoDeGuardado> => {
      let guardado: Profile;
      try {
        guardado = await api.saveProfile(payload);
      } catch (e) {
        // El mensaje de Rust explica la causa (permisos, ruta, JSON corrupto…).
        // Mostrarlo evita el genérico «error al guardar» que no dice nada.
        const detalle = typeof e === 'string' ? e : e instanceof Error ? e.message : String(e);
        console.error('Error al guardar perfil:', e);
        return { guardado: null, recargaFallida: false, error: detalle };
      }

      // El IPC no está tipado en ejecución: lo que llega por el puente es `unknown` hasta
      // que alguien lo comprueba. Si la respuesta no trae un perfil plano con id, seguir
      // adelante hacía `guardado.id` sobre `undefined` y el `TypeError` escapaba como
      // rechazo sin gestionar **después** de que Rust ya hubiera guardado: el diálogo se
      // quedaba abierto, sin aviso, y el usuario podía repetir un guardado confirmado.
      //
      // Aquí se informa de un fallo explícito y, sobre todo, se dice que **no** hay que
      // repetirlo sin comprobar antes la lista, porque lo más probable es que sí se guardó.
      if (!esPerfilDevuelto(guardado)) {
        console.error('save_profile devolvió una respuesta inesperada:', guardado);
        return {
          guardado: null,
          recargaFallida: false,
          error:
            'Rust no devolvió un perfil reconocible. Comprueba la pestaña de perfiles ' +
            'antes de volver a guardar: puede que el perfil sí se haya guardado.',
        };
      }

      // A partir de aquí Rust ya confirmó: nada de lo que pase puede convertir esto en un
      // fallo de guardado.
      //
      // `loadAll` no propaga sus errores (los deja en `estadoDeLectura`), así que la recarga
      // se juzga por lo que devuelve. Envolverla en un `try/catch` daba un indicador que
      // nunca llegaba a ser cierto.
      const recargaOk = await loadAll();
      if (!recargaOk) {
        console.error('El perfil se guardó pero la lista no se pudo recargar.');
      }
      return { guardado, recargaFallida: !recargaOk, error: null };
    },
    [loadAll]
  );

  /**
   * Actualiza un perfil existente conservando su identidad.
   *
   * No crea un perfil nuevo ni toca `created_at`: lo hace Rust (`update_profile`). Si el id
   * no existe, se informa y **no** se crea nada, para que un id perdido no acabe en un
   * duplicado silencioso.
   */
  const update = useCallback(
    async (
      profileId: string,
      payload: Parameters<typeof api.updateProfile>[1],
      name: string
    ): Promise<Profile | null> => {
      try {
        const actualizado = await api.updateProfile(profileId, payload);
        // Misma comprobación que en `save`: el IPC no está tipado en ejecución y
        // `update_profile` también devuelve un `Profile` plano. Dar por bueno lo que
        // llegue haría que quien lea `actualizado.id` reventara fuera del `try`.
        if (!esPerfilDevuelto(actualizado)) {
          console.error('update_profile devolvió una respuesta inesperada:', actualizado);
          onNotify?.(
            'Rust no devolvió un perfil reconocible al actualizar. Comprueba la lista ' +
              'antes de volver a guardar: puede que el cambio sí se haya guardado.'
          );
          await loadAll();
          return null;
        }
        onNotify?.(`Perfil "${name}" actualizado`);
        await loadAll();
        return actualizado;
      } catch (e) {
        const detalle = typeof e === 'string' ? e : e instanceof Error ? e.message : String(e);
        console.error('Error al actualizar perfil:', e);
        onNotify?.(`Error al actualizar perfil: ${detalle}`);
        return null;
      }
    },
    [loadAll, onNotify]
  );

  const remove = useCallback(
    async (profileId: string): Promise<string | null> => {
      try {
        await api.deleteProfile(profileId);
        onNotify?.('Perfil eliminado');
        await loadAll();
        // Devuelve el id borrado para que quien llama sepa que **Rust aceptó** el borrado.
        // Con `void`, un rechazo y un éxito eran indistinguibles y la referencia al perfil
        // cargado se soltaba también cuando no se había borrado nada.
        return profileId;
      } catch (e) {
        console.error('Error al eliminar perfil:', e);
        onNotify?.('Error al eliminar perfil');
        return null;
      }
    },
    [loadAll, onNotify]
  );

  /**
   * Borra **todos** los perfiles de un juego, en una sola transacción de Rust.
   *
   * No se itera desde aquí: un bucle en React daría N escrituras y dejaría la colección a
   * medias si una fallaba. Rust borra el conjunto completo o nada.
   *
   * `idsConfirmados` es el conjunto **exacto** que el usuario vio al confirmar, no un
   * recuento: si entretanto se sustituyó un perfil por otro, Rust aborta. Aquí no se
   * recalcula ni se amplía ese conjunto.
   *
   * Devuelve el resultado exacto de Rust (con `ids_eliminados`), o `null` si rechazó la
   * operación; en ese caso la colección se deja **intacta** y no se anuncia ningún éxito.
   */
  const removeAllOfGame = useCallback(
    async (juego: IdentidadDeJuego | null, idsConfirmados: string[]) => {
      try {
        const resultado = juego === null
          ? await api.borrarPerfilesSinAsociacion(idsConfirmados)
          : await api.borrarPerfilesDelJuego(juego, idsConfirmados);
        onNotify?.(
          resultado.eliminados === 1
            ? 'Perfil eliminado'
            : `${resultado.eliminados} perfiles eliminados`
        );
        await loadAll();
        return resultado;
      } catch (e) {
        const detalle = typeof e === 'string' ? e : e instanceof Error ? e.message : String(e);
        console.error('Error al eliminar los perfiles del juego:', e);
        // El mensaje de Rust explica qué pasó (identidad, cambio de conjunto, ids
        // repetidos); se muestra tal cual en vez de un genérico que no dice nada.
        onNotify?.(detalle);
        return null;
      }
    },
    [loadAll, onNotify]
  );

  /** Reordena y persiste el nuevo orden. */
  const reorder = useCallback(
    async (newProfiles: Profile[]) => {
      setProfiles(newProfiles);
      try {
        await api.reorderProfiles(newProfiles.map((p) => p.id));
        onNotify?.('Orden de perfiles actualizado');
      } catch (e) {
        console.error('Error al reordenar perfiles:', e);
        onNotify?.('Error al guardar el orden');
      }
    },
    [onNotify]
  );

  const importFromText = useCallback(
    async (content: string) => {
      try {
        // Primero se mira qué hay, sin escribir nada. Si el archivo está mal, esto
        // falla y no se toca disco; si está bien, el llamante decide si confirma.
        const preview = await api.previewImportProfile(content);
        if (preview.profiles.length === 0) {
          onNotify?.(
            preview.duplicates > 0
              ? 'Esos perfiles ya están guardados, no hay nada que importar.'
              : 'El archivo no contiene perfiles que importar.'
          );
          return;
        }
        setPendingImport({ content, preview });
      } catch (err) {
        onNotify?.(`Error al importar: ${String(err)}`);
      }
    },
    [onNotify]
  );

  /** El usuario confirmó en el cuadro: ahora sí se escribe. */
  const confirmImport = useCallback(async () => {
    const pending = pendingImport;
    if (!pending) return;
    setPendingImport(null);
    try {
      const imported = await api.importProfileFromText(pending.content);
      onNotify?.(`${imported.length} perfil(es) importado(s) correctamente`);
      await loadAll();
    } catch (err) {
      onNotify?.(`Error al importar: ${String(err)}`);
    }
  }, [pendingImport, loadAll, onNotify]);

  const cancelImport = useCallback(() => setPendingImport(null), []);

  const exportAll = useCallback(
    async (path: string) => {
      try {
        const savedTo = await api.exportAllProfiles(path);
        onNotify?.(`Perfiles exportados en ${savedTo}`);
      } catch (err) {
        onNotify?.(`Error al exportar: ${String(err)}`);
      }
    },
    [onNotify]
  );

  const exportOne = useCallback(
    async (profileId: string, path: string) => {
      try {
        await api.exportProfile(profileId, path);
        onNotify?.('Perfil exportado correctamente');
      } catch {
        onNotify?.('Error al exportar perfil');
      }
    },
    [onNotify]
  );

  return {
    profiles,
    /**
     * Lo derivado por Rust para cada perfil, por id (`juego_id`, `id_ambiguo`).
     *
     * Se expone para que la vista no tenga que recomponer la clave del juego a partir del
     * AppID: la clave canónica la calcula Rust y aquí solo se lee.
     */
    derivado,
    /** Identidad estructurada por posición (`null` = perfil histórico sin acreditar). */
    identidades,
    /** `cargando` / `disponible` / `error`: un fallo de lectura no es una colección vacía. */
    estadoDeLectura,
    /** Reintenta la lectura sin tocar lo que ya haya en disco. */
    reintentarLectura: loadAll,
    /** Borra todos los perfiles de un juego en una sola transacción de Rust. */
    removeAllOfGame,
    profileCommands,
    loadAll,
    copyCommand,
    save,
    update,
    remove,
    reorder,
    importFromText,
    confirmImport,
    cancelImport,
    pendingImport,
    exportAll,
    exportOne,
    profilesForGame,
  };
}
