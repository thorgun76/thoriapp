import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from 'react';
import {
  ArrowLeft,
  ChevronDown,
  Copy,
  FileText,
  Gamepad2,
  MoreVertical,
  Star,
  Trash2,
} from 'lucide-react';
import type { Profile } from '../lib/types';
import { useLocalCover } from '../hooks/useLocalCover';
import { useCaratulaVisible } from '../hooks/useCaratulaVisible';
import { coverUrl } from './GameCard';
import {
  agruparPerfilesPorJuego,
  recuentoDePerfiles,
  resumenDeGrupo,
  textosDeBorradoDeGrupo,
} from '../lib/gameView';

export interface PerfilesTabProps {
  /** Todos los perfiles guardados, de todos los juegos. Es la colección única. */
  profiles: Profile[];
  /**
   * Comando guardado de cada perfil, **por posición** en `profiles` (`null` = no
   * reconstruible). No es un índice por id: dos perfiles históricos pueden compartirlo y
   * entonces una fila mostraba el comando de la otra.
   */
  profileCommands: Array<string | null>;
  onCopy: (profile: Profile) => void;
  onExport: (profile: Profile) => void;
  onDelete: (profile: Profile) => void;
  onImportar: () => void;
  onExportarTodos: () => void;
  /**
   * Clave canónica (`juego_id`) de cada perfil, **por posición** en `profiles`.
   *
   * La calcula Rust. Se recibe así, y no indexada por id, porque dos perfiles históricos
   * pueden compartir id: un índice por id mezclaba la identidad de uno con la del gemelo.
   */
  claves: Array<string | null>;
  /** Identidad estructurada de cada perfil, por posición. `null` = sin asociación. */
  identidades: Array<import('../lib/types').IdentidadDeJuego | null>;
  /**
   * Borra todos los perfiles de un grupo acreditado.
   *
   * Recibe la identidad del juego y el **conjunto exacto** de ids que el usuario confirmó,
   * no un recuento: si entretanto se sustituyó un perfil por otro, Rust aborta aunque el
   * número coincida.
   */
  onBorrarGrupo?: (
    juego: import('../lib/types').IdentidadDeJuego | null,
    idsConfirmados: string[]
  ) => Promise<unknown>;
  /**
   * Estado de la lectura de la colección.
   *
   * Un fallo al leer **no** es una colección vacía: si se pintara el estado vacío, el
   * usuario creería que no tiene perfiles y podría guardar encima del fichero ilegible.
   */
  estadoDeLectura?: 'cargando' | 'disponible' | 'error';
  /**
   * Si el id de cada perfil está repetido en la colección, **por posición**.
   *
   * Lo calcula Rust. Un id ambiguo impide operar sobre ese registro por separado: exportar o
   * eliminar «por id» elegiría uno de los dos al azar, y elegir mal es tocar el perfil
   * equivocado. Se bloquea la acción y se explica por qué, en vez de ofrecer un botón que
   * Rust va a rechazar.
   */
  idsAmbiguos?: boolean[];
  /** Scroller único de App; permite retornar a la posición de la cuadrícula. */
  contenidoRef?: RefObject<HTMLDivElement | null>;
  /** Nueva intención de volver a la raíz, aceptada por la navegación de App. */
  solicitudRaiz?: number;
  /** Mensaje del error de lectura, si lo hay. */
  errorDeLectura?: string | null;
  /** Vuelve a leer la colección sin modificar el fichero. */
  onReintentarLectura?: () => void;
}

/** Arte de Steam solo con AppID acreditado por Rust; nunca a partir del perfil bruto. */
function CaratulaDePerfiles({ appid, nombre }: { appid: number | undefined; nombre: string }) {
  const local = useLocalCover(appid && appid > 0 ? { launcher: 'steam', appid, name: nombre } : null);
  const { src, visible, ref, onLoad, onError } = useCaratulaVisible(local, coverUrl(appid));
  return (
    <span className="relative block aspect-[3/4] rounded-xl overflow-hidden bg-[var(--card)] border border-[var(--border)] group-hover:border-action/50">
      {!visible && (
        <span
          aria-hidden="true"
          data-caratula="alternativa"
          className="absolute inset-0 flex items-center justify-center bg-gradient-to-br from-[var(--card)] to-[var(--bg)]"
        >
          <Gamepad2 className="w-10 h-10 text-[var(--text-dim)]" />
        </span>
      )}
      {src && (
        <img
          key={src}
          ref={ref}
          src={src}
          alt=""
          loading="lazy"
          onLoad={onLoad}
          onError={onError}
          style={{ visibility: visible ? 'visible' : 'hidden' }}
          className="absolute inset-0 w-full h-full object-cover"
        />
      )}
    </span>
  );
}

/**
 * Biblioteca global de perfiles: la pestaña «Mis perfiles».
 *
 * Aquí solo se **gestionan** perfiles; no se decide qué configuración está cargada en un
 * juego. Cargar un perfil o abrir el juego se hace desde la ficha del juego: desde la
 * biblioteca no se sabe si hay cambios sin guardar en la configuración actual.
 *
 * La lista sale siempre de la colección única que llega por props: no hay estado local de
 * perfiles, solo el de la interfaz (grupo abierto y detalle desplegado).
 */
export function PerfilesTab({
  profiles,
  profileCommands,
  idsAmbiguos = [],
  contenidoRef,
  solicitudRaiz = 0,
  onCopy,
  onExport,
  onDelete,
  onImportar,
  onExportarTodos,
  estadoDeLectura = 'disponible',
  errorDeLectura = null,
  onReintentarLectura,
  claves,
  identidades,
  onBorrarGrupo,
}: PerfilesTabProps) {
  // Vista contextual abierta, por clave acreditada (o 'sin-asociacion').
  const [grupoAbierto, setGrupoAbierto] = useState<string | null>(null);
  // Qué perfil tiene su configuración desplegada, por **posición** (los ids pueden repetirse).
  const [perfilDesplegado, setPerfilDesplegado] = useState<number | null>(null);
  /**
   * Confirmación de borrado colectivo en curso.
   *
   * Guarda la **instantánea** del conjunto que se anunció al abrir el diálogo: su clave, su
   * identidad y los ids exactos de esos perfiles. No se recalcula al pulsar «Eliminar»; si la
   * colección cambia, se envía la instantánea vieja y Rust aborta pidiendo nueva confirmación.
   */
  const [confirmandoBorrado, setConfirmandoBorrado] = useState<{
    clave: string;
    identidad: import('../lib/types').IdentidadDeJuego | null;
    ids: string[];
  } | null>(null);

  // Agrupación por la identidad que calcula Rust: nunca por nombre ni appid. El lanzador
  // sale de esa misma identidad (F33), no del nombre del juego ni de su carátula.
  const grupos = useMemo(
    () => agruparPerfilesPorJuego(profiles, claves, identidades),
    [profiles, claves, identidades]
  );

  const grupoVigente = estadoDeLectura === 'disponible'
    ? grupos.find(g => (g.juego_id ?? 'sin-asociacion') === grupoAbierto) : undefined;
  const claveVigente = grupoVigente ? grupoVigente.juego_id ?? 'sin-asociacion' : null;
  const tarjetas = useRef(new Map<string, HTMLButtonElement>());
  const retornoRef = useRef<HTMLButtonElement>(null);
  const cancelarBorradoRef = useRef<HTMLButtonElement | null>(null);
  const accionesDeGrupo = useRef(new Map<string, HTMLButtonElement>());
  const tituloRef = useRef<HTMLHeadingElement>(null);
  const origen = useRef<{ clave: string; scroll: number } | null>(null);

  // Al navegar o recuperar la vista tras una recarga, no en cada render.
  useLayoutEffect(() => {
    if (estadoDeLectura === 'cargando') return;
    if (claveVigente !== null) {
      // Si una confirmación sobrevivió a la recarga, su botón seguro conserva el foco.
      if (cancelarBorradoRef.current) return;
      retornoRef.current?.focus({ preventScroll: true });
      if (contenidoRef?.current) contenidoRef.current.scrollTop = 0;
    } else if (origen.current) {
      const anterior = origen.current;
      origen.current = null;
      const tarjeta = tarjetas.current.get(anterior.clave);
      (tarjeta ?? tituloRef.current)?.focus({ preventScroll: true });
      if (contenidoRef?.current) contenidoRef.current.scrollTop = tarjeta ? anterior.scroll : 0;
    }
  }, [claveVigente, contenidoRef, estadoDeLectura]);

  // loadAll también se usa tras borrar/importar: una carga transitoria no implica que
  // el juego haya desaparecido. Solo se descarta la fila abierta por posición.
  useEffect(() => {
    if (estadoDeLectura === 'cargando') {
      setPerfilDesplegado(null);
      return;
    }
    if (grupoAbierto !== null && !grupoVigente) {
      setGrupoAbierto(null);
      setPerfilDesplegado(null);
    }
    if (confirmandoBorrado && (estadoDeLectura !== 'disponible' ||
      !grupos.some(g => (g.juego_id ?? 'sin-asociacion') === confirmandoBorrado.clave))) {
      setConfirmandoBorrado(null);
    }
  }, [grupoAbierto, grupoVigente, confirmandoBorrado, estadoDeLectura, grupos]);

  /**
   * Menú contextual abierto, por clave de juego, o `null` si no hay ninguno.
   *
   * Es estado **controlado** y exclusivo: un `<details>` nativo mantiene su propio estado
   * abierto/cerrado fuera de React, así que al abrir la confirmación el menú seguía pintado
   * encima, cerrarlo desde el código exigía tocar el DOM y dos grupos podían estar abiertos
   * a la vez. Con la clave aquí, abrir uno cierra el otro por construcción.
   */
  const [menuAbierto, setMenuAbierto] = useState<string | null>(null);
  // El botón visible y el sidebar recorren exactamente la misma transición local.
  const volverAPerfiles = useCallback(() => {
    setGrupoAbierto(null);
    setPerfilDesplegado(null);
    setMenuAbierto(null);
    setConfirmandoBorrado(null);
  }, []);
  const ultimaSolicitudRaiz = useRef(solicitudRaiz);
  useLayoutEffect(() => {
    if (ultimaSolicitudRaiz.current === solicitudRaiz) return;
    ultimaSolicitudRaiz.current = solicitudRaiz;
    volverAPerfiles();
  }, [solicitudRaiz, volverAPerfiles]);
  // Un menú abierto de un grupo que deja de existir (porque sus perfiles se borraron) no
  // debe sobrevivir: quedaría un flotante sin dueño.
  const claveDelMenuVigente =
    estadoDeLectura === 'disponible' && menuAbierto !== null &&
    (claveVigente === null || claveVigente === menuAbierto) &&
    grupos.some((g) => (g.juego_id ?? 'sin-asociacion') === menuAbierto)
      ? menuAbierto
      : null;

  useEffect(() => {
    if (menuAbierto !== null && claveDelMenuVigente === null) setMenuAbierto(null);
  }, [menuAbierto, claveDelMenuVigente]);

  const grupoConfirmado = confirmandoBorrado
    ? grupos.find(g => (g.juego_id ?? 'sin-asociacion') === confirmandoBorrado.clave)
    : undefined;
  const textosBorrado = confirmandoBorrado && grupoConfirmado
    ? (grupoConfirmado.sinAsociacion ? {
        pregunta: `¿Eliminar los perfiles sin asociación (${confirmandoBorrado.ids.length})?`,
        detalle: 'Esta acción no se puede deshacer.',
        boton: confirmandoBorrado.ids.length === 1 ? 'Eliminar 1 perfil' : `Eliminar ${confirmandoBorrado.ids.length} perfiles`,
      } : textosDeBorradoDeGrupo(confirmandoBorrado.ids.length, grupoConfirmado.nombre))
    : null;

  /**
   * Escape cierra el menú (y devuelve el foco a su disparador).
   *
   * El clic exterior se escucha en el **documento**, no en el contenedor de esta pestaña:
   * con el `onClick` del contenedor, pulsar en la barra lateral, la cabecera o cualquier
   * zona fuera de `PerfilesTab` no pasaba por aquí y el menú se quedaba abierto (F31-A).
   *
   * Se registra en fase de captura para enterarse del clic aunque otro control lo corte, y
   * se retira en la limpieza del efecto: como el efecto depende de `claveDelMenuVigente`, solo
   * existe mientras hay un menú abierto, así que no se acumulan listeners.
   *
   * Se escucha `click` y no `mousedown`: cerrar al bajar el botón se adelantaría al gesto
   * que el usuario está empezando en otro control (arrastrar un deslizador, seleccionar
   * texto), y un menú debe cerrarse cuando el clic **ocurre**, no cuando se insinúa.
   */
  useEffect(() => {
    if (claveDelMenuVigente === null) return;
    const alPulsar = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.stopPropagation();
      setMenuAbierto(null);
      accionesDeGrupo.current.get(claveDelMenuVigente)?.focus();
    };
    const alPulsarFuera = (e: MouseEvent) => {
      const objetivo = e.target;
      if (!(objetivo instanceof Element)) return;
      // Dentro del menú abierto (o de su disparador): lo resuelve su propio `onClick`.
      // El disparador se marca con `data-menu-de-grupo` como su contenedor, así que abrir
      // o cerrar desde él sigue funcionando con un solo gesto.
      if (objetivo.closest('[data-menu-de-grupo]')) return;
      setMenuAbierto(null);
    };
    document.addEventListener('keydown', alPulsar);
    document.addEventListener('click', alPulsarFuera, true);
    return () => {
      document.removeEventListener('keydown', alPulsar);
      document.removeEventListener('click', alPulsarFuera, true);
    };
  }, [claveDelMenuVigente]);

  useEffect(() => {
    if (!confirmandoBorrado) return;
    const cancelar = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      setConfirmandoBorrado(null);
      accionesDeGrupo.current.get(confirmandoBorrado.clave)?.focus();
    };
    document.addEventListener('keydown', cancelar);
    return () => document.removeEventListener('keydown', cancelar);
  }, [confirmandoBorrado]);

  return (
    <div className="min-w-0 max-w-6xl mx-auto">
      <div className="flex flex-wrap items-start justify-between gap-3 mb-6">
        <div>
          <p className="text-xs text-[var(--text-muted)] mb-2">Perfiles</p>
          <h2 ref={tituloRef} tabIndex={-1} className="text-2xl font-bold">Tus configuraciones guardadas</h2>
        </div>
        <div className="flex flex-wrap gap-2">
          <button
            onClick={onImportar}
            className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors flex items-center gap-2"
          >
            <Star className="w-4 h-4" />
            Importar perfil
          </button>
          <button
            onClick={onExportarTodos}
            className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors flex items-center gap-2"
          >
            <Copy className="w-4 h-4" />
            Exportar todos
          </button>
        </div>
      </div>

      {estadoDeLectura === 'disponible' && grupoVigente && (
        <button
          type="button"
          ref={retornoRef}
          onClick={volverAPerfiles}
          className="mb-4 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors flex items-center gap-2 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
        >
          <ArrowLeft className="w-4 h-4" aria-hidden="true" /> Volver a perfiles
        </button>
      )}
      {/* La confirmación ocupa el ancho disponible, no una celda de la cuadrícula. */}
      {estadoDeLectura === 'disponible' && grupoConfirmado && textosBorrado && (
        <div
          className="mb-4 rounded-lg border border-error/40 bg-error/5 p-3"
          role="alertdialog"
          aria-label={`Eliminar los perfiles de ${grupoConfirmado.nombre}`}
        >
          {/* Todos los textos usan el número de la **instantánea** confirmada
              (`textosBorrado`), no `n` del grupo actual: si la colección cambia
              con el diálogo abierto, lo que se anuncia sigue siendo lo que se
              confirmó. F32: concordancia en singular y plural. */}
          <p className="text-sm font-semibold text-[var(--text)] mb-1">
            {textosBorrado.pregunta}
          </p>
          <p className="text-xs text-[var(--text-dim)] mb-1">
            {textosBorrado.detalle}
          </p>
          <p className="text-xs text-[var(--text-dim)] mb-3">
            {grupoConfirmado.sinAsociacion
              ? 'No se eliminan perfiles asociados, grabaciones ni comparaciones.'
              : 'No se modifica Steam ni se borra el juego: solo se eliminan sus perfiles guardados en Thoriapp.'}
          </p>
          <div className="flex flex-wrap gap-2 justify-end">
            <button
              type="button"
              ref={(el) => {
                cancelarBorradoRef.current = el;
                el?.focus();
              }}
              onClick={() => {
                // Cancelar no deja nada abierto: ni confirmación ni menú, y el
                // foco vuelve al disparador del grupo.
                setConfirmandoBorrado(null);
                setMenuAbierto(null);
                if (confirmandoBorrado) accionesDeGrupo.current.get(confirmandoBorrado.clave)?.focus();
              }}
              className="px-3 py-1.5 rounded-lg text-xs font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
            >
              Cancelar
            </button>
            <button
              type="button"
              onClick={async () => {
                // Se envía la **instantánea** capturada al abrir, no `n` ni el
                // estado actual: si la colección cambió, Rust debe verlo.
                const confirmado = confirmandoBorrado;
                if (!confirmado) return;
                setConfirmandoBorrado(null);
                setMenuAbierto(null);
                accionesDeGrupo.current.get(confirmado.clave)?.focus();
                await onBorrarGrupo?.(confirmado.identidad, confirmado.ids);
              }}
              className="px-3 py-1.5 rounded-lg text-xs font-semibold bg-error/10 text-[var(--error)] border border-error/30 hover:bg-error/20 transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--error)]"
            >
              {textosBorrado.boton}
            </button>
          </div>
        </div>
      )}

      {estadoDeLectura === 'cargando' ? (
        <div className="text-center py-16" role="status" aria-live="polite">
          <p className="text-[var(--text-muted)]">Cargando perfiles…</p>
        </div>
      ) : estadoDeLectura === 'error' ? (
        // Un fichero ilegible **no** se presenta como vacío, y no se ofrece guardar encima.
        <div className="text-center py-16" role="alert">
          <p className="text-[var(--error)] mb-2">No se pudieron leer tus perfiles</p>
          <p className="text-xs text-[var(--text-dim)] mb-4 break-words">
            {errorDeLectura ?? 'Error de lectura'}
          </p>
          <p className="text-xs text-[var(--text-dim)] mb-4">
            El fichero no se ha modificado. Vuelve a intentarlo; si sigue fallando, revísalo
            antes de guardar nada nuevo.
          </p>
          {onReintentarLectura && (
            <button
              type="button"
              onClick={onReintentarLectura}
              className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
            >
              Reintentar
            </button>
          )}
        </div>
      ) : profiles.length === 0 ? (
        <div className="text-center py-16">
          <Star className="w-12 h-12 text-[var(--text-dim)] mx-auto mb-4" />
          <p className="text-[var(--text-muted)] mb-2">No tienes perfiles guardados</p>
          <p className="text-xs text-[var(--text-dim)]">
            Configura un juego y guarda la configuración como perfil
          </p>
        </div>
      ) : (
        <div className={grupoVigente ? 'max-w-4xl mx-auto space-y-3' : 'grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4'}>
          {(grupoVigente ? [grupoVigente] : grupos).map((grupo) => {
            const claveDeGrupo = grupo.juego_id ?? 'sin-asociacion';
            const abierto = claveVigente === claveDeGrupo;
            const identidad = identidades[grupo.indices[0]];
            const appid = !grupo.sinAsociacion && identidad?.tipo === 'steam' ? identidad.appid : undefined;
            const n = grupo.indices.length;
            const resumen = grupo.sinAsociacion
              ? `Sin juego acreditado · ${recuentoDePerfiles(n)} que se conservan tal cual`
              : `${resumenDeGrupo(grupo.lanzador, n)} ${n === 1 ? 'guardado' : 'guardados'}`;
            // Un solo menú abierto: se pinta el de la clave vigente, no el que quedó en el
            // estado de un grupo que ya no existe.
            const menuDeEsteGrupo = claveDelMenuVigente === claveDeGrupo;
            return (
              <div
                key={claveDeGrupo}
                className={`min-w-0 ${abierto || grupo.sinAsociacion ? 'col-span-full rounded-xl bg-[var(--surface)] border border-[var(--border)]' : ''}`}
              >
                <div className={abierto || grupo.sinAsociacion ? 'flex items-center gap-2 p-3' : 'relative'}>
                  {abierto ? (
                    <div className="flex-1 min-w-0 flex items-center gap-3">
                      {!grupo.sinAsociacion && (
                        <span className="w-16 shrink-0">
                          <CaratulaDePerfiles key={claveDeGrupo} appid={appid} nombre={grupo.nombre} />
                        </span>
                      )}
                      <div className="min-w-0">
                        <h3 className="font-bold break-words">{grupo.nombre}</h3>
                        <p className="text-xs text-[var(--text-dim)]">{resumen}</p>
                      </div>
                    </div>
                  ) : (
                    <button
                      type="button"
                      ref={el => {
                        if (el) tarjetas.current.set(claveDeGrupo, el);
                        else tarjetas.current.delete(claveDeGrupo);
                      }}
                      onClick={() => {
                        origen.current = { clave: claveDeGrupo, scroll: contenidoRef?.current?.scrollTop ?? 0 };
                        setMenuAbierto(null);
                        setConfirmandoBorrado(null);
                        setPerfilDesplegado(null);
                        setGrupoAbierto(claveDeGrupo);
                      }}
                      className={`group rounded-xl text-left focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)] ${grupo.sinAsociacion ? 'flex flex-1 items-center gap-3 min-w-0' : 'block w-full'}`}
                    >
                      {grupo.sinAsociacion ? (
                        <span
                          aria-hidden="true"
                          data-caratula="alternativa"
                          className="w-10 h-12 shrink-0 rounded bg-[var(--card)] flex items-center justify-center"
                        >
                          <FileText className="w-5 h-5 text-[var(--text-dim)]" />
                        </span>
                      ) : (
                        <CaratulaDePerfiles key={claveDeGrupo} appid={appid} nombre={grupo.nombre} />
                      )}
                      <span className={`block min-w-0 ${grupo.sinAsociacion ? '' : 'mt-2 pr-8 min-h-12'}`}>
                        <span title={grupo.nombre} className="block text-sm font-bold text-[var(--text)] break-words line-clamp-2">{grupo.nombre}</span>
                        <span data-resumen-de-grupo className="block text-xs text-[var(--text-dim)]">
                          {resumen}
                        </span>
                      </span>
                    </button>
                  )}

                  {abierto && grupo.sinAsociacion && onBorrarGrupo && (
                    <button type="button"
                      ref={el => {
                        if (el) accionesDeGrupo.current.set(claveDeGrupo, el);
                        else accionesDeGrupo.current.delete(claveDeGrupo);
                      }}
                      onClick={() => setConfirmandoBorrado({
                        clave: claveDeGrupo, identidad: null,
                        ids: grupo.indices.map(i => profiles[i].id),
                      })}
                      className="shrink-0 px-3 py-1.5 rounded-lg text-xs font-semibold bg-error/10 text-[var(--error)] border border-error/30 hover:bg-error/20 focus-visible:outline focus-visible:outline-2 focus-visible:outline-[var(--error)]"
                    >Eliminar todos</button>
                  )}
                  {/* Menú del grupo: solo para grupos acreditados. «Perfiles sin
                      asociación» tiene su acción explícita en la cabecera.

                      F31: estado controlado, un único menú, cierre al elegir, al cancelar,
                      al pulsar fuera y con Escape. No se usa `<details>`: mantiene estado
                      propio fuera de React y por eso quedaba abierto encima de la
                      confirmación. */}
                  {!grupo.sinAsociacion && onBorrarGrupo && (
                    <div className={abierto ? 'relative' : 'absolute inset-x-0 bottom-0 flex justify-end pointer-events-none'} data-menu-de-grupo>
                      <button
                        type="button"
                        aria-label={`Acciones de ${grupo.nombre}`}
                        aria-haspopup="menu"
                        aria-expanded={menuDeEsteGrupo}
                        ref={el => {
                          if (el) accionesDeGrupo.current.set(claveDeGrupo, el);
                          else accionesDeGrupo.current.delete(claveDeGrupo);
                        }}
                        onClick={() => setMenuAbierto(menuDeEsteGrupo ? null : claveDeGrupo)}
                        className="pointer-events-auto p-2 rounded-lg text-[var(--text-dim)] hover:bg-[var(--card-hover)] hover:text-[var(--text)] transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
                      >
                        <MoreVertical className="w-4 h-4" />
                      </button>
                      {menuDeEsteGrupo && (
                        <div
                          role="menu"
                          className={`absolute right-0 top-full mt-1 z-20 pointer-events-auto rounded-lg bg-[var(--surface)] border border-[var(--border)] shadow-xl p-2 ${abierto ? 'w-64' : 'w-full max-w-[16rem]'}`}
                        >
                          <button
                            type="button"
                            role="menuitem"
                            ref={(el) => el?.focus()}
                            onClick={() => {
                              const identidad = identidades[grupo.indices[0]] ?? null;
                              if (!identidad) return;
                              // Elegir cierra el menú **antes** de abrir la confirmación:
                              // los dos a la vez dejaban el menú flotando encima.
                              setMenuAbierto(null);
                              setConfirmandoBorrado({
                                clave: claveDeGrupo,
                                identidad,
                                ids: grupo.indices.map((i) => profiles[i].id),
                              });
                            }}
                            className="w-full text-left px-3 py-2 rounded-lg text-xs font-semibold text-[var(--error)] hover:bg-error/10 transition-colors flex items-center gap-2 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--error)]"
                          >
                            <Trash2 className="w-3 h-3 shrink-0" />
                            Eliminar todos los perfiles
                          </button>
                        </div>
                      )}
                    </div>
                  )}
                </div>

                {abierto && (
                  <div className="border-t border-[var(--border)] p-2 space-y-1">
                    {grupo.indices.map((idx) => {
                      const profile = profiles[idx];
                      const abiertoEste = perfilDesplegado === idx;
                      // Lectura por **posición**: el comando pertenece a esta fila por
                      // construcción, aunque dos registros compartan id.
                      const command = profileCommands[idx] ?? null;
                      const ambiguo = idsAmbiguos[idx] === true;
                      return (
                        <div key={idx} className="rounded-lg border border-[var(--border)]">
                          <div className="flex flex-wrap items-center gap-2 p-2">
                            <button
                              type="button"
                              onClick={() => setPerfilDesplegado(abiertoEste ? null : idx)}
                              aria-expanded={abiertoEste}
                              className="flex-1 min-w-0 flex items-center gap-2 text-left rounded-lg px-1 py-1 hover:bg-[var(--card-hover)] transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
                            >
                              <ChevronDown
                                className={`w-3 h-3 shrink-0 text-[var(--text-dim)] transition-transform ${abiertoEste ? '' : '-rotate-90'}`}
                              />
                              <span className="text-sm text-[var(--text)] truncate">
                                {profile.name}
                              </span>
                              {!command && (
                                <span className="text-[10px] text-[var(--text-dim)] shrink-0">
                                  sin comando
                                </span>
                              )}
                            </button>
                            <button
                              type="button"
                              onClick={() => onCopy(profile)}
                              className="px-2 py-1 rounded-lg text-xs font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors flex items-center gap-1 shrink-0 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
                            >
                              <Copy className="w-3 h-3" />
                              Copiar
                            </button>
                            {/* Con id repetido, exportar o borrar «por id» actuaría sobre
                                el gemelo que Rust elija. Se deshabilitan y se explica. */}
                            <button
                              type="button"
                              disabled={ambiguo}
                              onClick={() => onExport(profile)}
                              title={
                                ambiguo
                                  ? 'Este perfil comparte identificador con otro: no se puede exportar por separado sin arriesgar el equivocado'
                                  : undefined
                              }
                              className="px-2 py-1 rounded-lg text-xs font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors shrink-0 disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--action)]"
                            >
                              Exportar
                            </button>
                            <button
                              type="button"
                              disabled={ambiguo}
                              onClick={() => onDelete(profile)}
                              title={
                                ambiguo
                                  ? 'Este perfil comparte identificador con otro: no se puede eliminar por separado sin arriesgar el equivocado'
                                  : undefined
                              }
                              className="px-2 py-1 rounded-lg text-xs font-semibold bg-error/10 text-[var(--error)] border border-error/30 hover:bg-error/20 transition-colors shrink-0 disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--error)]"
                            >
                              Eliminar
                            </button>
                          </div>
                          {abiertoEste && (
                            <div className="px-3 pb-3 pt-1 space-y-2">
                              {/* F28: metadatos que **existen** en el perfil, tal cual. No
                                  se inventan fechas ni parámetros; lo que falta no se pinta. */}
                              {profile.notes && (
                                <div>
                                  <p className="text-xs text-[var(--text-dim)] mb-1">Notas</p>
                                  <p className="text-xs text-[var(--text)] whitespace-pre-wrap break-words">
                                    {profile.notes}
                                  </p>
                                </div>
                              )}
                              <div className="flex flex-wrap gap-x-4 gap-y-1 text-[10px] text-[var(--text-dim)]">
                                {profile.created_at && (
                                  <span>Creado: {profile.created_at}</span>
                                )}
                                {profile.updated_at &&
                                  profile.updated_at !== profile.created_at && (
                                    <span>Actualizado: {profile.updated_at}</span>
                                  )}
                                {profile.version_efectiva !== undefined && (
                                  <span>Formato: v{profile.version_efectiva}</span>
                                )}
                              </div>

                              {/* Comando **literal** guardado, diferenciado del reconstruido. */}
                              <div>
                                <p className="text-xs text-[var(--text-dim)] mb-1">
                                  {profile.command
                                    ? 'Comando guardado (literal)'
                                    : 'Comando reconstruido desde sus ajustes'}
                                </p>
                                <code className="block text-xs text-[var(--compatible)] font-mono break-all rounded-lg bg-[var(--bg)] border border-[var(--border)] p-2">
                                  {profile.command ||
                                    command ||
                                    'Este perfil no tiene comando guardado'}
                                </code>
                              </div>

                              {/* F26: el motivo del bloqueo, a la vista y no solo en un título. */}
                              {ambiguo && (
                                <p
                                  role="note"
                                  className="text-[10px] text-[var(--warn)] border border-[var(--warn)]/40 rounded-lg p-2"
                                >
                                  Este perfil comparte identificador con otro registro. Se puede
                                  consultar y copiar su comando, pero exportarlo o eliminarlo por
                                  separado se ha desactivado para no tocar el registro equivocado.
                                  «Exportar todos los perfiles» sigue disponible.
                                </p>
                              )}
                            </div>
                          )}
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
