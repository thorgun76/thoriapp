import { useCallback, useEffect, useState } from 'react';
import { api } from '../lib/api';
import type { ContextoDeCaptura } from '../lib/api';
import type { Benchmark, OrigenComando, RecordedSetup } from '../lib/types';

/**
 * ¿Son el mismo juego dos nombres?
 *
 * Se comparan normalizados (minúsculas, sin ruta ni extensión) porque el nombre del CSV
 * sale del propio fichero de MangoHud y el de la ficha puede traer formato distinto.
 */
export function MismoJuego(a: string, b: string): boolean {
  const norm = (s: string) =>
    s
      .trim()
      .toLowerCase()
      .replace(/\.[a-z0-9]+$/, '')
      .replace(/\.(x86_64|x86|exe|bin)$/, '');
  return norm(a) === norm(b);
}

/**
 * Aviso para el usuario sobre de dónde salió el comando registrado.
 *
 * Cada origen se dice como es: del historial no es «el de la grabación», y «sin comando» no
 * es lo mismo que «comando leído al guardar».
 */
function avisoDeOrigen(origen: OrigenComando): string {
  if (origen === 'instantanea') {
    return '';
  }
  if (origen === 'comando_actual') {
    return ' · Comando tomado del actual, no de la grabación';
  }
  if (origen === 'historico') {
    return ' · Comando tomado del historial del juego, no de esta grabación';
  }
  return ' · Sin comando registrado';
}

/**
 * ¿La configuración capturada por el observador pertenece a esta grabación?
 *
 * `RecordedSetup` viaja con el juego con el que se capturó. Si no lo trae (capturas
 * anteriores), no puede demostrar pertenencia y no gana a las demás fuentes: es preferible
 * quedarse sin comando que atribuir a una grabación el de otro juego.
 *
 * Si el CSV no trae nombre (viene «Desconocido»), tampoco hay base para afirmarlo.
 */
export function instantaneaDeEsteJuego(
  setup: RecordedSetup | null | undefined,
  grabacion: { appid: number; game_name: string },
  currentAppid?: number
): boolean {
  const conJuego = setup as (RecordedSetup & { appid?: number; gameName?: string }) | null | undefined;
  const appidCaptura = conJuego?.appid ?? 0;
  const nombreCaptura = conJuego?.gameName;
  // Sin ninguna identidad en la captura no se puede afirmar nada.
  if (appidCaptura === 0 && !(nombreCaptura && nombreCaptura !== 'Desconocido')) {
    return false;
  }
  return esElMismoJuegoQueLaFicha({
    appidGrabacion: grabacion.appid || 0,
    currentAppid: appidCaptura || currentAppid,
    nombreGrabacion: grabacion.game_name,
    nombreFicha: nombreCaptura,
  });
}

/**
 * ¿La grabación es del juego que hay abierto en la ficha?
 *
 * Se decide con la evidencia de la grabación, no con la ficha abierta. Tener una ficha
 * abierta no acredita que una grabación sea de ese juego (C.1.B).
 *
 * - Si la grabación trae AppID, mandan los números: coinciden o no.
 * - Si trae AppID 0 (lo normal al analizar un CSV, porque MangoHud no escribe el AppID),
 *   solo el nombre puede decidirlo, y solo con dos nombres concretos. Un nombre vacío o
 *   «Desconocido» no afirma pertenencia.
 */
export function esElMismoJuegoQueLaFicha(datos: {
  appidGrabacion: number;
  currentAppid?: number;
  nombreGrabacion?: string;
  nombreFicha?: string;
}): boolean {
  const { appidGrabacion, currentAppid, nombreGrabacion, nombreFicha } = datos;
  if (appidGrabacion > 0) {
    return !!currentAppid && appidGrabacion === currentAppid;
  }
  const utilizable = (n?: string) => !!n && n.trim() !== '' && n !== 'Desconocido';
  if (!utilizable(nombreGrabacion) || !utilizable(nombreFicha)) {
    return false;
  }
  return MismoJuego(nombreGrabacion as string, nombreFicha as string);
}

/** Grabaciones que se conservan de cada juego. Debe coincidir con el backend. */
export const MAX_BENCHMARKS_PER_GAME = 10;

interface UseBenchmarksOptions {
  currentAppid?: number;
  currentGameName?: string;
  currentLaunchCommand?: string;
  /**
   * Comando configurado para el juego de una grabación que **no** es el que está abierto.
   *
   * Llegar a «Pruebas» desde la barra lateral no abre ningún juego; si el usuario graba
   * así, la grabación sí dice de qué juego es (el nombre, del propio fichero, y el AppID
   * cuando el logro lo trae) y Thoriapp puede recuperar el comando verdadero en vez de
   * guardar la prueba sin él.
   *
   * El AppID llega a 0 cuando el CSV no lo trae: el nombre es entonces la única identidad,
   * por eso se pasan las dos cosas. Devuelve `null` si no lo sabe; no se inventa nada.
   */
  comandoParaJuego?: (juego: { appid: number; gameName: string }) => Promise<string | null>;
  /**
   * Opciones de lanzamiento que Steam tiene configuradas para un juego.
   *
   * Se leen **al guardar** la prueba, no al grabar: Steam no deja saber cuándo cambió el
   * usuario el texto, así que la lectura más cercana a la grabación es la última hecha
   * antes de guardarla. Es lo que Steam tenía configurado, no prueba de lo que se ejecutó:
   * dato que dice con qué argumento se hizo la prueba (el comando del editor puede
   * perfectamente no haber llegado nunca a Steam).
   *
   * Devuelve `null` si no se pudo leer: entonces la prueba queda sin dato, no con `''`.
   *
   * Se pasa también el nombre porque el AppID de un CSV de MangoHud es 0: el backend
   * resuelve el juego por nombre contra la biblioteca de Steam.
   */
  steamParaJuego?: (juego: { appid: number; gameName: string }) => Promise<string | null>;
  /**
   * Contexto de captura para la instantánea histórica (subfase 5.2).
   *
   * Se pide **por juego de la grabación**, no «lo que haya abierto»: el CSV puede ser de un
   * juego distinto del que el usuario está configurando. Si la interfaz no puede decir que
   * el contexto es de ESE juego, devuelve `correspondeAlJuego: false` y la configuración se
   * registra como desconocida.
   *
   * Si no se pasa, la instantánea se guarda igual pero sin configuración: el hueco queda
   * visible como «desconocido», nunca relleno con datos de otro sitio.
   */
  contextoParaJuego?: (juego: {
    appid: number;
    gameName: string;
  }) => Promise<ContextoDeCaptura | null>;
  onNotify?: (message: string) => void;
}

/**
 * Las grabaciones de MangoHud: cargarlas, analizar un log nuevo y borrarlas.
 *
 * El backend conserva las últimas MAX_BENCHMARKS_PER_GAME grabaciones de cada juego, así
 * que aquí solo se mantiene la lista tal cual llega de Rust (de la más antigua a la más
 * reciente). El recorte no se replica aquí: si algún día cambia en Rust, cambia solo allí.
 */
export function useBenchmarks({
  currentAppid,
  currentGameName,
  currentLaunchCommand,
  comandoParaJuego,
  steamParaJuego,
  contextoParaJuego,
  onNotify,
}: UseBenchmarksOptions) {
  const [benchmarks, setBenchmarks] = useState<Benchmark[]>([]);
  const [analyzing, setAnalyzing] = useState(false);
  /**
   * Motivo por el que no se pudo leer el historial, o `null`.
   *
   * «No hay pruebas» y «no se pudieron leer las pruebas» son afirmaciones distintas: la
   * primera se pinta como una pantalla vacía; la segunda tiene que verse, porque debajo
   * hay un archivo con datos que no se han perdido.
   */
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      // `0` **no** es «no hay juego»: es un juego sin AppID de Steam, que es el caso de
      // todas las grabaciones de MangoHud (`analyze_log` deja `appid` a 0 porque el CSV no
      // lo trae). Con `!currentAppid` la ventana de un juego sin AppID pedía el historial
      // **completo** y luego lo enseñaba sin filtrar; lo correcto es filtrar por nombre.
      // Solo `undefined` significa «no hay ningún juego abierto».
      const hayJuego = currentAppid !== undefined && currentAppid !== null;
      const list = hayJuego
        ? await api.loadBenchmarksForGame({ appid: currentAppid, gameName: currentGameName })
        : await api.loadBenchmarks();
      setBenchmarks(list);
      setError(null);
    } catch (e) {
      console.error('Error al cargar benchmarks:', e);
      setError(String(e));
    }
  }, [currentAppid, currentGameName]);

  useEffect(() => {
    load();
  }, [load]);

  /**
   * Analiza el log de MangoHud y lo guarda.
   * `warmupSeconds` descarta los primeros segundos de la grabación (arranque y carga).
   * Devuelve `false` si había un duplicado o hubo error, para que la vista sepa
   * si limpiar el campo de notas.
   */
  const analyze = useCallback(
    async (
      logPath: string,
      notes: string,
      warmupSeconds: number,
      /**
       * Configuración que había al grabar. Si no se pasa, se usa el comando actual; es lo
       * correcto cuando el usuario acaba de analizar el fichero a mano.
       */
      setup?: RecordedSetup | null
    ): Promise<boolean> => {
      if (!logPath.trim()) {
        onNotify?.('Ingresa la ruta del log de MangoHud');
        return false;
      }

      setAnalyzing(true);
      try {
        const benchmark = await api.analyzeMangohudLog(logPath, warmupSeconds);

        // Se compara la RUTA del CSV, no las métricas. Comparar números daba falsos
        // positivos: dos grabaciones distintas en la misma zona del juego producen cifras
        // casi idénticas y la segunda se rechazaba como "duplicado".
        const duplicate = await api.isLogAlreadySaved(logPath);
        if (duplicate) {
          onNotify?.('⚠️ Esa grabación ya está guardada en el historial');
          return false;
        }

        // El log a veces no trae el nombre del juego: se usa el que tiene abierto la app.
        let gameName = benchmark.game_name;
        const knownName = currentGameName && currentGameName !== 'Desconocido';
        if ((!gameName || gameName === 'Desconocido') && knownName) {
          gameName = currentGameName;
        }

        // Comando registrado para ESTA grabación.
        //
        // Prioridad: la instantánea tomada al detectar la grabación (`setup.command`). Si
        // no hay instantánea, se usa el comando configurado ahora, que es lo único que se
        // sabe: puede no ser el de la grabación, pero es mejor que nada y la interfaz lo
        // etiqueta como «comando registrado», no como «comando ejecutado».
        //
        // Nunca se inventa `%command%`: ese texto significa «sin ajustes activos», así que
        // ponerlo por defecto convertiría «no lo sé» en «no había nada configurado», que
        // es justo el error que mostraba una prueba de Palworld con
        // `mesa_glthread=true game-performance mangohud %command%` como `%command%`.
        // Una instantánea **vacía no gana** a un comando conocido. `??` no servía: deja
        // pasar `''` (la instantánea se tomó con el perfil aún sin cargar, `rules` nulo,
        // o un juego sin reglas), y entonces se guardaba «sin comando» cuando la app sí
        // sabía cuál era. Ese hueco es exactamente el que después se pintaba como
        // `%command%`, dando a entender «sin ajustes» en una grabación que se hizo con
        // `mesa_glthread=true game-performance mangohud %command%`.
        // El AppID de la grabación es **el suyo**, no el de la ficha abierta (C.1.B). Antes
        // `currentAppid` iba primero, así que tener abierta una ficha bastaba para tratar la
        // grabación como si fuera de ese juego: se le pedía el comando a otro juego y, si
        // coincidía el número, se daba por del mismo. Una ficha abierta no acredita nada
        // sobre una grabación.
        //
        // Al analizar un CSV `benchmark.appid` viene a 0 (MangoHud no escribe el AppID), así
        // que lo normal es quedarse en 0 y resolver por nombre: es lo honesto.
        const appidGrabacion = benchmark.appid || 0;

        // La captura tomada al pulsar «grabar» solo vale si se tomó con el juego de ESTA
        // grabación. Antes tenía prioridad incondicional, así que una configuración
        // capturada con la ficha A abierta se guardaba como la de una grabación B: el texto
        // del comando viajaba, pero con él no viajaba el juego.
        //
        // Se decide con la misma regla que el resto de fuentes, no con una comprobación
        // aparte. Una captura antigua sin juego no puede demostrar pertenencia: no gana.
        const deInstantanea = instantaneaDeEsteJuego(setup, benchmark, currentAppid)
          ? (setup?.command ?? '').trim()
          : '';
        // El comando del editor solo es un punto de partida si la grabación es de ese juego.
        // Antes se inicializaba siempre con él, así que con la ficha A abierta y una grabación
        // de B se conservaba el comando de A cuando no había forma de preguntar por el de B
        // (auditoría definitiva de C.1.B).
        let actual = '';

        // Si la grabación no es del juego abierto, el comando del editor no vale: se
        // pregunta por el juego real. Es lo que pasa al grabar desde «Pruebas» sin haber
        // abierto la ficha.
        //
        // Ojo con identificar ese juego: `benchmark.appid` viene **siempre a 0** al analizar
        // un CSV (MangoHud no escribe el AppID en el fichero). Así que la identidad real es
        // el nombre del juego, que sí viaja en los logros. Comparar solo por appid hacía
        // que esta recuperación no se ejecutara nunca.
        // ¿La grabación es del juego abierto? Se decide con la evidencia de la propia
        // grabación, nunca dando por hecho que lo es porque haya una ficha abierta:
        //
        // - Si la grabación trae AppID y hay ficha, mandan los números.
        // - Si la grabación trae AppID 0 (lo normal al analizar un CSV), solo el nombre
        //   puede decidirlo, y solo cuando ambos nombres son concretos. Sin nombre en la
        //   grabación, o con «Desconocido», no se afirma pertenencia.
        //
        // Un `false` no es un error: significa «no puedo afirmar que sea el mismo juego», y
        // eso lleva a preguntar por el juego real en vez de reutilizar el del editor.
        const mismoJuego = esElMismoJuegoQueLaFicha({
          appidGrabacion,
          currentAppid,
          nombreGrabacion: benchmark.game_name,
          nombreFicha: currentGameName,
        });

        // Si la grabación no es del juego abierto, se pregunta por el juego real. Lo que
        // devuelve el backend sale del **historial de pruebas**, no de lo que estaba
        // configurado al grabar: se marca como `historico` y no se presenta como evidencia
        // contemporánea (C.1.B, auditoría externa).
        // Solo si la grabación es del juego abierto, el comando del editor describe a ESTE
        // juego y sirve como referencia.
        if (mismoJuego) {
          actual = (currentLaunchCommand ?? '').trim();
        }

        let vinoDelHistorial = false;
        if (!deInstantanea && !mismoJuego && comandoParaJuego) {
          try {
            actual = (
              (await comandoParaJuego({
                appid: appidGrabacion,
                gameName: benchmark.game_name,
              })) ?? ''
            ).trim();
            vinoDelHistorial = actual !== '';
          } catch {
            actual = '';
          }
        }

        const comandoRegistrado = deInstantanea || actual;
        // De dónde salió el texto, para el registro de la grabación. Sin esto, cuando una
        // prueba sale con `%command%` no hay forma de saber si fue porque de verdad no
        // había ajustes o porque el dato se perdió por el camino.
        const origenComando: OrigenComando = deInstantanea
          ? 'instantanea'
          : !actual
            ? 'desconocido'
            : vinoDelHistorial
              ? 'historico'
              : 'comando_actual';

        // Lo que Steam tiene configurado. El CSV no trae AppID, así que aquí solo se puede
        // preguntar por el juego de la grabación cuando ese AppID se conoce por la propia
        // grabación; **no** se usa el de la ficha abierta (C.1.B).
        //
        // La lectura que de verdad importa la hace el backend al guardar, por el AppID
        // **acreditado** en ese momento (`save_benchmark_con`), que es el único que puede
        // demostrar a qué juego pertenece. Esta llamada es una comodidad para cuando el
        // AppID ya viene resuelto; si no lo viene, se manda 0 y el backend decide.
        //
        // Si la lectura falla, la prueba se guarda sin dato: `null` no es `''`.
        let steamCommand: string | null = null;
        try {
          steamCommand = steamParaJuego
            ? await steamParaJuego({ appid: appidGrabacion, gameName })
            : await api
                .steamLaunchOptionsParaJuego({ appid: appidGrabacion, gameName })
                .then((o: { opciones: string } | null) => o?.opciones ?? null);
        } catch {
          steamCommand = null;
        }

        // Contexto de configuración para la instantánea. Un fallo aquí no impide
        // la prueba: la instantánea queda con la configuración en desconocido, que es un
        // estado que la interfaz sabe mostrar.
        let contexto: ContextoDeCaptura | null = null;
        try {
          contexto = contextoParaJuego
            ? await contextoParaJuego({ appid: appidGrabacion, gameName: benchmark.game_name })
            : null;
        } catch {
          contexto = null;
        }

        // Pista para el observador de sesiones: el juego del que trata esta grabación. No
        // es evidencia de identidad —el AppID del CSV no existe—, solo dice qué juego
        // acaba de grabarse, para poder ponerle nombre a una sesión sin identificar.
        // Un fallo aquí no puede impedir guardar la prueba.
        try {
          await api.fijarPistaDeJuego(benchmark.game_name ?? gameName ?? null);
        } catch {
          // Sin pista el backend sigue funcionando; solo pierde ese desempate.
        }

        const guardada = await api.saveBenchmark({
          benchmark,
          profileId: '',
          gameName,
          appid: appidGrabacion,
          launchCommand: comandoRegistrado,
          origenComando,
          steamCommand,
          notes: notes || null,
          contexto,
        });

        // El aviso se construye con lo que el backend **persistió**, no con lo que React
        // envió: el backend puede recuperar el comando de la foto de sesión (C.1.B) y
        // entonces el mensaje diría «sin comando registrado» sobre una prueba que sí lo
        // tiene. `guardada` es el registro definitivo.
        const comandoFinal = (guardada?.launch_command ?? '').trim();
        const origenFinal: OrigenComando =
          guardada?.origen_comando ?? (comandoFinal ? origenComando : 'desconocido');
        const avisoOrigen = avisoDeOrigen(origenFinal);

        // El backend conserva las últimas MAX_BENCHMARKS_PER_GAME grabaciones de cada
        // juego; el mensaje solo explica en qué punto de la serie queda esta.
        const count = benchmarks.length;
        // Se dice de dónde salió el comando cuando no fue de la instantánea: es la
        // diferencia entre «esta prueba se grabó así» y «el comando se leyó al guardar».
        if (origenFinal !== 'instantanea') {
          console.info(
            `[benchmark] comando registrado desde ${origenFinal}: "${comandoFinal}"`
          );
        }
        if (count === 0) {
          onNotify?.(
            `✓ Guardada como punto de partida (${gameName}). Cambia algo y graba otra vez para comparar${avisoOrigen}`
          );
        } else if (count >= MAX_BENCHMARKS_PER_GAME) {
          onNotify?.(
            `✓ Guardada. Ya tenías ${MAX_BENCHMARKS_PER_GAME}: se borró la más antigua de ${gameName}${avisoOrigen}`
          );
        } else {
          onNotify?.(
            `✓ Guardada (${count + 1} de ${MAX_BENCHMARKS_PER_GAME}). Se compara sola con la anterior${avisoOrigen}`
          );
        }

        await load();
        return true;
      } catch (e) {
        onNotify?.(`❌ Error: ${e}`);
        return false;
      } finally {
        setAnalyzing(false);
      }
    },
    [benchmarks, currentAppid, currentGameName, currentLaunchCommand, comandoParaJuego, steamParaJuego, load, onNotify]
  );

  const remove = useCallback(
    async (id: string) => {
      try {
        await api.deleteBenchmark(id);
        onNotify?.('✓ Benchmark eliminado');
        await load();
      } catch (e) {
        onNotify?.(`❌ Error al eliminar: ${e}`);
      }
    },
    [load, onNotify]
  );

  const removeAll = useCallback(async () => {
    try {
      await api.deleteAllBenchmarks();
      onNotify?.(`✓ Se eliminaron ${benchmarks.length} benchmarks`);
      await load();
      // C.1.D.1.A: el borrado de benchmarks **no** toca las comparaciones guardadas, así
      // que aquí no hay nada que refrescar en «Mis pruebas». Antes se avisaba de un cambio
      // que ya no ocurre, y eso hacía recargar una lista que sigue igual.
    } catch (e) {
      onNotify?.(`❌ Error al eliminar: ${e}`);
    }
  }, [benchmarks.length, load, onNotify]);

  /**
   * Borra **solo** el historial del juego abierto.
   *
   * `removeAll` vacía la lista entera, que desde la ficha de un juego se llevaría por
   * delante las pruebas de todos los demás. Aquí se pide al backend que filtre por juego.
   */
  const removeAllForGame = useCallback(async () => {
    if (!currentAppid && !currentGameName) return;
    try {
      const borradas = await api.deleteBenchmarksForGame({
        appid: currentAppid ?? 0,
        gameName: currentGameName ?? '',
      });
      onNotify?.(
        borradas ? `✓ Se eliminaron ${borradas} pruebas de este juego` : 'No había pruebas que borrar'
      );
      await load();
      // C.1.D.1.A: igual que en `removeAll`, el borrado no modifica las comparaciones
      // guardadas, así que no se notifica un cambio que no ha ocurrido.
    } catch (e) {
      onNotify?.(`❌ Error al eliminar: ${e}`);
    }
  }, [currentAppid, currentGameName, load, onNotify]);

  return { benchmarks, analyzing, load, analyze, remove, removeAll, removeAllForGame, error };
}
