import { useCallback, useEffect, useRef, useState } from 'react';
import { AlertTriangle, ArrowRight, Info, X } from 'lucide-react';
import type { Benchmark } from '../lib/types';
import { useBenchmarks } from '../hooks/useBenchmarks';
import { useConfirm, useToast } from '../hooks/useConfirm';
import { ConfirmDialog } from './ConfirmDialog';
import { GroupComparisonCard } from './GroupComparisonCard';
import { SelectorDeGrupos } from './SelectorDeGrupos';
import { useComparacionUnificada } from '../hooks/useComparacionUnificada';
import { ComparisonResultCard } from './ComparisonResultCard';
import { RankingCard } from './RankingCard';
import { DetalleGrabacion } from './DetalleGrabacion';
import { api } from '../lib/api';
import type { IdentidadParaFicha } from '../lib/types';
import { etiquetaPrueba } from '../lib/pruebaLabel';
import { mensajeBorradoPorJuego } from '../lib/borradoPorJuego';
import { desplazar, desplazamientoDe } from '../lib/desplazamiento';

/**
 * «Pruebas de este juego»: el historial de un juego concreto, en una ventana.
 *
 * Es la versión ligera de la pestaña Benchmarks: **solo lee y borra**. Aquí no se analiza
 * ni se captura nada — para eso está la pestaña Benchmarks, y el botón de abajo lleva
 * allí. Meter el formulario de análisis en la ficha del juego la llenaría de campos que
 * no tienen que ver con optimizar.
 *
 * Todo lo que se enseña sale del backend filtrado por `appid` (`load_benchmarks_for_game`),
 * así que nunca se mezclan juegos. Comparar 1 % lows de juegos distintos no significaría
 * nada: son valores absolutos.
 */

interface Props {
  appid: number;
  gameName: string;
  onClose: () => void;
  /**
   * Lleva a la pestaña Benchmarks con este juego abierto, que es donde se analiza y se
   * guarda una prueba nueva. No se duplica ese formulario aquí.
   */
  onMedir: () => void;
}

export function PruebasJuego({
  appid,
  gameName,
  onClose,
  onMedir,
}: Props) {
  const { toast, setToast } = useToast();
  const { confirmState, ask, close } = useConfirm();
  const notify = useCallback((m: string) => setToast(m), [setToast]);

  const { benchmarks, remove, removeAllForGame, error } = useBenchmarks({
    currentAppid: appid,
    currentGameName: gameName,
    onNotify: notify,
  });


  /**
   * Identidad efectiva de cada grabación, **resuelta por Rust**.
   *
   * El frontend no decide pertenencia: solo enseña lo que llega. Si la llamada falla, el
   * mapa queda vacío y **ninguna** grabación resulta comparable: no se asume que lo sean.
   * Es preferible no ofrecer comparación a ofrecerla sin saber si está autorizada.
   */
  const [identidades, setIdentidades] = useState<Record<string, IdentidadParaFicha>>({});
  /**
   * [C.1.D.2 · R4] Estado de la consulta de identidad: `pendiente`, `resuelta` o `fallida`.
   *
   * Antes empezar y fallar dejaban el mismo mapa vacío, así que «no hay ficha» significaba
   * indefinidamente «recarga pendiente» y una consulta fallida se presentaba como una en
   * curso. Una consulta **fallida** no acredita nada, pero tampoco destruye por sí sola una
   * selección anterior: solo impide iniciar o guardar.
   */
  const [consultaIdentidad, setConsultaIdentidad] = useState<
    'pendiente' | 'resuelta' | 'fallida'
  >('pendiente');
  /**
   * [C.1.D.3 · F4] La identidad **atada a la colección para la que se pidió**.
   *
   * `identidades` y `benchmarks` son dos `useState` distintos: al recargarse el historial,
   * React aplica la colección nueva antes de que corra el efecto que vacía el mapa. Leer
   * `identidades[b.id]` desde el render no acredita de qué colección salió esa ficha, y
   * vaciar el mapa en un efecto no arregla ese hueco: llega **después**.
   *
   * Se guarda junto al mapa la colección exacta enviada a Rust. La ficha solo acepta una
   * identidad si coincide con la colección vigente (mismo juego y mismas grabaciones); si no,
   * la identidad no consta y se presenta como pendiente. No se decide pertenencia aquí: la
   * sigue decidiendo Rust.
   */
  const identidadPedida = useRef<{
    appid: number;
    ids: string;
    identidades: Record<string, IdentidadParaFicha>;
    consulta: 'pendiente' | 'resuelta' | 'fallida';
  }>({ appid: appid, ids: '', identidades: {}, consulta: 'pendiente' });

  useEffect(() => {
    let vigente = true;
    // Se vacía **antes** de pedir las nuevas. Marcar `vigente = false` solo descarta la
    // respuesta que llegue tarde; no impedía que, entre el cambio de historial y su
    // respuesta, el mapa **anterior** siguiera autorizando comparaciones del juego nuevo.
    // Sin mapa no hay nada comparable: es la opción segura.
    setIdentidades({});
    identidadPedida.current = { appid, ids: '', identidades: {}, consulta: 'pendiente' };
    if (benchmarks.length === 0) {
      setConsultaIdentidad('resuelta');
      identidadPedida.current = { appid, ids: '', identidades: {}, consulta: 'resuelta' };
      return;
    }
    setConsultaIdentidad('pendiente');
    const ids = benchmarks.map((b) => b.id).join('\u0000');
    api
      .identidadesDelHistorial(benchmarks)
      .then((r) => {
        if (!vigente) return;
        const mapa = r ?? {};
        setIdentidades(mapa);
        setConsultaIdentidad('resuelta');
        identidadPedida.current = { appid, ids, identidades: mapa, consulta: 'resuelta' };
      })
      .catch(() => {
        if (!vigente) return;
        setIdentidades({});
        setConsultaIdentidad('fallida');
        identidadPedida.current = { appid, ids, identidades: {}, consulta: 'fallida' };
      });
    return () => {
      vigente = false;
    };
  }, [benchmarks, appid]);

  /** Las que no se pueden comparar todavía, con su explicación ya compuesta en Rust. */
  const pendientes = benchmarks
    .map((b) => ({ b, id: identidades[b.id] }))
    .filter((x): x is { b: (typeof benchmarks)[number]; id: IdentidadParaFicha } =>
      Boolean(x.id) && !x.id!.comparable,
    );

  // El coordinador **único**, el mismo que usa Benchmarks (C.1.D.2). Aquí no se guarda
  // nada: una pareja 1+1 se evalúa en modo lectura y el resultado se presenta sin botón de
  // guardar. La orquestación por cardinalidad no se reimplementa en esta superficie.
  const comparacionUnificada = useComparacionUnificada({
    benchmarks,
    identidades,
    consulta: consultaIdentidad,
  });

  /**
   * Copia el comando de una grabación para poder volver a ponerlo en Steam.
   *
   * Se confirma con un toast porque el portapapeles no da señal visible: sin aviso el
   * usuario no sabe si se copió.
   */
  const copiarComando = useCallback(async (texto: string) => {
    try {
      await navigator.clipboard.writeText(texto);
      setToast('✓ Comando copiado');
    } catch {
      setToast('❌ No se pudo copiar');
    }
  }, [setToast]);

  /**
   * Detalle individual abierto (C.1.D.3).
   *
   * **Copia de lectura**: se guarda el `Benchmark` y la identidad que había al abrirlo, no el
   * `id`. Esta ventana tiene su propio `useBenchmarks`, que se recarga cuando cambia el
   * historial (recogida global, retención): buscar luego el `id` en la lista viva haría que
   * la ficha desapareciera o cambiara sola mientras se lee.
   *
   * No es un modal apilado: sustituye el **contenido** del cuerpo de esta misma ventana, con
   * un botón «Volver». `useComparacionUnificada` sigue montado.
   */
  const [detalle, setDetalle] = useState<{
    bench: Benchmark;
    identidad: IdentidadParaFicha | null;
    estadoIdentidad: 'pendiente' | 'resuelta' | 'fallida';
  } | null>(null);

  /**
   * [C.1.D.3 · F2] Desplazamiento y foco del acceso de origen.
   *
   * Aquí el contenedor que desplaza **no** es el de `App.tsx`: es el cuerpo de esta misma
   * ventana (`div.flex-1.overflow-y-auto`, más abajo). Por eso se guarda una referencia al
   * elemento y no se busca el de la página: hay un solo propietario del scroll por superficie
   * y confundirlos restauraría una posición en el contenedor equivocado.
   */
  const cuerpoRef = useRef<HTMLDivElement | null>(null);
  const desplazamientoPrevio = useRef<number | null>(null);
  const testidDeOrigen = useRef<string | null>(null);

  const abrirDetalleInterno = useCallback(
    (b: Benchmark) => {
      // [C.1.D.3 · F4] Solo se acepta una identidad que proceda de **esta** colección.
      const pedida = identidadPedida.current;
      const idsVigentes = benchmarks.map((x) => x.id).join('\u0000');
      const corresponde = pedida.appid === appid && pedida.ids === idsVigentes;
      setDetalle({
        bench: b,
        identidad: corresponde ? pedida.identidades[b.id] ?? null : null,
        estadoIdentidad: corresponde ? pedida.consulta : 'pendiente',
      });
    },
    [benchmarks, appid]
  );

  /**
   * Abre la ficha recordando **antes de cambiar el estado** desde dónde se abrió.
   *
   * [C.1.D.3 · F2] El cuerpo de esta ventana es su propio contenedor de scroll. Se mide
   * sincrónicamente en el manejador, con el DOM aún en su estado previo: en un efecto
   * posterior el contenido ya se sustituyó y el navegador puede haber recortado la posición.
   */
  const abrirDetalle = useCallback(
    (b: Benchmark) => {
      testidDeOrigen.current = `abrir-detalle-${b.id}`;
      desplazamientoPrevio.current = desplazamientoDe(cuerpoRef.current);
      abrirDetalleInterno(b);
    },
    [abrirDetalleInterno]
  );

  /**
   * Escape, con la prioridad **en el contenedor** (C.1.D.3 · §9).
   *
   * `useConfirm` y esta ventana registran listeners en `window`, y `stopPropagation` no evita
   * que otro listener del mismo `window` se ejecute. Por eso el orden se decide aquí, en un
   * único listener, en vez de añadir uno en `DetalleGrabacion` que competiría con ellos:
   *
   *  1. Confirmación abierta → la cierra su listener; esta ventana no hace nada.
   *  2. Detalle abierto → se cierra **solo** el detalle, la ventana sigue.
   *  3. Sin detalle → se cierra la ventana, como siempre.
   *
   * La rama 1 se acredita además con una prueba que abre la confirmación con el detalle
   * abierto y comprueba que el detalle sigue visible.
   */
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      if (confirmState) return;
      if (detalle) {
        setDetalle(null);
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose, detalle, confirmState]);

  /**
   * [C.1.D.3 · F2] Al presentar la ficha se sube al principio del cuerpo; al volver se
   * restaura la posición capturada y se devuelve el foco.
   *
   * La captura **no** se hace aquí: se hace en `abrirDetalle`, antes de cambiar el estado,
   * porque en este efecto el contenido anterior ya está desmontado y el navegador pudo
   * recortar el desplazamiento al encogerse el cuerpo.
   */
  useEffect(() => {
    const cuerpo = cuerpoRef.current;
    if (detalle) {
      desplazar(cuerpo, 0);
      return;
    }
    // Al volver, el cuerpo con la lista se monta en este mismo commit: se restaura después.
    const previo = desplazamientoPrevio.current;
    if (previo === null) return;
    desplazamientoPrevio.current = null;
    desplazar(cuerpo, previo);
    // El foco va al final y sin arrastrar el contenedor: `preventScroll` evita que enfocar
    // anule la posición recién restaurada.
    const testid = testidDeOrigen.current;
    testidDeOrigen.current = null;
    const origen = testid
      ? document.querySelector<HTMLElement>(`[data-testid="${testid}"]`)
      : null;
    // Alternativa coherente si la fila ya no está: la primera grabación del historial, que
    // es el mismo sitio donde se estaba; si tampoco hay, el propio cuerpo.
    const destino =
      origen ?? document.querySelector<HTMLElement>('[data-testid^="abrir-detalle-"]');
    if (destino) destino.focus({ preventScroll: true });
    else cuerpo?.focus({ preventScroll: true });
  }, [detalle]);

  /**
   * [C.1.D.3 · F4] Un cambio de juego no puede seguir enseñando la grabación del anterior.
   * El componente se monta por juego desde `App.tsx`, pero se deja explícito para que un
   * cambio de `appid` sin desmontar no arrastre la ficha.
   */
  useEffect(() => {
    setDetalle(null);
  }, [appid]);

  const confirmarBorrado = (b: Benchmark) =>
    ask({
      title: `¿Borrar ${etiquetaPrueba(b)}?`,
      message:
        'Se elimina esta grabación del historial de este juego. Las demás no cambian y los números no se renumeran.',
      confirmLabel: 'Borrar',
      onConfirm: () => remove(b.id),
    });

  /**
   * Confirmación del borrado masivo **de este juego**.
   *
   * Antes decía «Se eliminarán las ${benchmarks.length} grabaciones», es decir, contaba
   * también las de identidad pendiente, que el motor **conserva** (`juego_borrable_en_bloque`
   * exige pertenencia acreditada). En la validación real el diálogo anunció 3 y el motor borró
   * 2. El texto se compone en `mensajeBorradoPorJuego`, que no inventa cantidades y nombra la
   * grabación conservada cuando Rust la marca como pendiente.
   */
  const confirmarBorradoTotal = () =>
    ask({
      title: '¿Borrar las grabaciones de este juego?',
      message: mensajeBorradoPorJuego(gameName, benchmarks, identidades),
      confirmLabel: 'Borrar todas',
      onConfirm: () => removeAllForGame(),
    });

  const vacio = benchmarks.length === 0;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="titulo-pruebas-juego"
    >
      {/* Cierra al pulsar fuera: el overlay no es accionable, solo un atajo. */}
      <div className="absolute inset-0" onClick={onClose} aria-hidden="true" />

      <div className="relative w-full max-w-3xl max-h-[85vh] flex flex-col rounded-2xl bg-[var(--bg)] border border-[var(--border)] shadow-2xl overflow-hidden">
        <header className="flex items-start justify-between gap-3 px-6 py-4 border-b border-[var(--border)] bg-[var(--surface)] shrink-0">
          <div className="min-w-0">
            <p className="text-[11px] font-bold uppercase tracking-[0.14em] text-[var(--text-dim)]">
              Historial de este juego
            </p>
            <h2 id="titulo-pruebas-juego" className="text-lg font-bold text-[var(--text)] truncate">
              {gameName}
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="shrink-0 p-2 rounded-lg text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--bg)] transition-colors"
            aria-label="Cerrar"
          >
            <X className="w-5 h-5" />
          </button>
        </header>

        <div ref={cuerpoRef} className="flex-1 overflow-y-auto p-6 space-y-5">
          {/* [C.1.D.3] Detalle individual. Se pinta **antes** que la lista y los avisos y
              los sustituye: es navegación interna dentro de esta misma ventana, no un modal
              encima. La ventana, el header y su botón de cerrar siguen siendo los mismos, así
              que no hay dos capas que puedan cerrarse a la vez. */}
          {detalle ? (
            <DetalleGrabacion
              bench={detalle.bench}
              procedencia="historial"
              identidad={detalle.identidad}
              estadoIdentidad={detalle.estadoIdentidad}
              onCopy={copiarComando}
              onVolver={() => setDetalle(null)}
            />
          ) : (
          <>
          {/* No se pudieron leer: NO es «no hay ninguna». Se dice cuál de las dos cosas
              pasa, porque la pantalla vacía de abajo afirmaría lo segundo. */}
          {error && (
            <div
              role="alert"
              className="p-4 rounded-xl bg-[var(--caution-bg)] border border-caution/50"
            >
              <p className="flex items-center gap-2 text-sm font-semibold text-[var(--caution)] mb-1">
                <AlertTriangle className="w-4 h-4" />
                No se pudo leer el historial de {gameName}
              </p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed break-words">
                {error}
              </p>
            </div>
          )}
          {error ? null : vacio ? (
            <div className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
              <p className="flex items-center gap-2 text-sm font-semibold text-[var(--text)] mb-1">
                <Info className="w-4 h-4 text-[#38bdf8]" />
                Todavía no hay pruebas de {gameName}
              </p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                Graba con <strong>Shift+F2</strong> dentro del juego, cierra la grabación y
                la app la analizará y la guardará sola. Con la segunda ya se puede comparar
                cuál va mejor.
              </p>
            </div>
          ) : (
            <>
              <RankingCard
                rows={benchmarks}
                identidades={identidades}
                onDelete={confirmarBorrado}
                onDeleteAll={confirmarBorradoTotal}
                onCopy={copiarComando}
                onOpenDetalle={abrirDetalle}
              />
              {/* Una grabación conservada cuya identidad no está confirmada no es
                  «inválida» ni está corrupta: se dice qué pasa exactamente, para que no
                  sorprenda que falte en las comparaciones. */}
              {pendientes.map(({ b, id }) => (
                <div
                  key={b.id}
                  className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]"
                  data-testid="identidad-pendiente"
                >
                  <p className="flex items-center gap-2 text-sm font-semibold text-[var(--text)] mb-1">
                    <Info className="w-4 h-4 text-[#38bdf8]" />
                    {/* Qué prueba es: con varias en el historial, un aviso suelto no dice
                        a cuál se refiere. */}
                    <span>{etiquetaPrueba(b)}:</span>
                    {id.aviso}
                  </p>
                  <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                    {id.explicacion}
                  </p>
                </div>
              ))}
              {/* Con una sola grabación no hay grupos que comparar: el selector no
                  aparecería más que para decir que falta todo. */}
              {benchmarks.length >= 2 && (
                <SelectorDeGrupos
                  benchmarks={benchmarks}
                  identidades={identidades}
                  resultado={comparacionUnificada.seleccion}
                  onComparar={comparacionUnificada.comparar}
                  puedeCompararAhora={comparacionUnificada.puedeComparar}
                  descripcion={
                    // [C.1.D.2 · R4] No se presenta como veredicto lo que aún no consta.
                    consultaIdentidad === 'fallida'
                      ? 'No se pudo consultar la identidad de las pruebas. No se puede comparar hasta reintentarlo.'
                      : consultaIdentidad === 'pendiente'
                        ? 'Consultando la identidad de las pruebas…'
                        : 'Marca las pruebas que quieras comparar: una por lado compara esas dos; varias, el conjunto.'
                  }
                />
              )}

              {/* Resultado del **conjunto**. Solo cuando la composición vigente es de
                  grupos: un 1+1 se presenta con la tarjeta de pareja, que es la evaluación
                  que se pidió. */}
              {comparacionUnificada.operacion === 'grupos' &&
                comparacionUnificada.seleccion.hayResultadoVigente &&
                comparacionUnificada.seleccion.estado.tipo === 'resultado' &&
                comparacionUnificada.seleccion.estado.filas.some(
                  (r) => r.referencia.validas + r.candidata.validas > 0
                ) && (
                  <GroupComparisonCard
                    rows={comparacionUnificada.seleccion.estado.filas}
                    evaluacion={comparacionUnificada.seleccion.estado.evaluacion}
                  />
                )}

              {/* Resultado de la **pareja** en modo lectura. Sin botón de guardar: esta
                  superficie no persiste comparaciones (C.1.D.2), y por eso tampoco tiene
                  que ofrecer el gesto. */}
              {comparacionUnificada.operacion === 'individual' &&
                comparacionUnificada.seleccion.hayResultadoVigente &&
                comparacionUnificada.seleccion.estado.tipo === 'individual' && (
                  <ComparisonResultCard
                    evaluacion={comparacionUnificada.seleccion.estado.confirmacion.evaluacion}
                    comparison={comparacionUnificada.seleccion.estado.confirmacion.comparacion}
                    title="Resultado de la comparación"
                  />
                )}
            </>
          )}
          </>
          )}
        </div>

        <footer className="px-6 py-4 border-t border-[var(--border)] bg-[var(--surface)] shrink-0 flex items-center justify-between gap-3">
          <p className="text-[11px] text-[var(--text-dim)] leading-relaxed">
            Pulsa «Ver detalle» en cada grabación para consultar sus datos, su comando y su
            identidad sin salir de esta ventana.
          </p>
          <button
            type="button"
            onClick={onMedir}
            className="shrink-0 flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors"
          >
            {vacio ? 'Medir la primera' : 'Medir una prueba nueva'}
            <ArrowRight className="w-4 h-4" />
          </button>
        </footer>
      </div>

      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}
      {toast && (
        <div className="fixed bottom-6 right-6 px-4 py-2.5 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl text-sm font-semibold text-white z-[60]">
          {toast}
        </div>
      )}
    </div>
  );
}
