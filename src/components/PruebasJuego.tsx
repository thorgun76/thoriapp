import { useCallback, useEffect, useState } from 'react';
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
import { api } from '../lib/api';
import type { IdentidadParaFicha } from '../lib/types';
import { etiquetaPrueba } from '../lib/pruebaLabel';
import { mensajeBorradoPorJuego } from '../lib/borradoPorJuego';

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
  useEffect(() => {
    let vigente = true;
    // Se vacía **antes** de pedir las nuevas. Marcar `vigente = false` solo descarta la
    // respuesta que llegue tarde; no impedía que, entre el cambio de historial y su
    // respuesta, el mapa **anterior** siguiera autorizando comparaciones del juego nuevo.
    // Sin mapa no hay nada comparable: es la opción segura.
    setIdentidades({});
    if (benchmarks.length === 0) {
      setConsultaIdentidad('resuelta');
      return;
    }
    setConsultaIdentidad('pendiente');
    api
      .identidadesDelHistorial(benchmarks)
      .then((r) => {
        if (!vigente) return;
        setIdentidades(r ?? {});
        setConsultaIdentidad('resuelta');
      })
      .catch(() => {
        if (!vigente) return;
        setIdentidades({});
        setConsultaIdentidad('fallida');
      });
    return () => {
      vigente = false;
    };
  }, [benchmarks]);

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

  // Escape cierra: la ventana tapa la ficha del juego.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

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

        <div className="flex-1 overflow-y-auto p-6 space-y-5">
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
        </div>

        <footer className="px-6 py-4 border-t border-[var(--border)] bg-[var(--surface)] shrink-0 flex items-center justify-between gap-3">
          <p className="text-[11px] text-[var(--text-dim)] leading-relaxed">
            El detalle de cada prueba está en «Mis pruebas».
          </p>
          <button
            type="button"
            onClick={onMedir}
            className="shrink-0 flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-white hover:bg-[var(--action-hover)] transition-colors"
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
