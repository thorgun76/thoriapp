import { useState } from 'react';
import { AlertTriangle, BarChart3, Trash2 } from 'lucide-react';
import { hayFechaDeGuardado, ordenarPorFechaDesc } from '../lib/format';
import { ListaDeComparaciones, fechaRelativaDeGuardado } from './ListaDeComparaciones';
import { useDetalleDeParticipante } from '../hooks/useDetalleDeParticipante';
import { SavedComparisonDetail } from './SavedComparisonDetail';
import { DetalleGrabacion } from './DetalleGrabacion';
import type { SavedComparison } from '../hooks/useSavedComparisons';
import { useSavedComparisons } from '../hooks/useSavedComparisons';
import { useConfirm, useToast } from '../hooks/useConfirm';
import { ConfirmDialog, Toast } from './ConfirmDialog';

/**
 * Agrupación **nominal** para el resumen del subtítulo.
 *
 * No es una regla de identidad: aquí solo se cuenta cuántos nombres distintos hay para
 * decir «N juegos». La asociación real de una comparación con un juego llega por los
 * identificadores que resuelve Rust (`idsDeComparaciones` del inventario), nunca por esto.
 * Se queda en el consumidor para que el componente compartido no arrastre la tentación de
 * usarla como identidad.
 */
const normGame = (n: string) => n.trim().toLowerCase();

/** «Comparaciones»: las comparaciones guardadas, de la más reciente a la más antigua. */
export function DashboardView() {
  const { toast, setToast } = useToast();
  const { confirmState, ask, close } = useConfirm();
  const { items, loading, remove, removeAll, error } = useSavedComparisons(setToast);
  const [selectedId, setSelectedId] = useState<string | null>(null);

  /**
   * El contenedor que de verdad desplaza esta superficie **no** es este componente: es el
   * `div.flex-1.overflow-y-auto` de `App.tsx`, compartido por varias vistas. Al sustituir el
   * cuerpo por la ficha, el contenido se acorta pero ese contenedor conserva su `scrollTop`,
   * así que la coordinación de scroll y foco vive en `useDetalleDeParticipante`, al que se le
   * pasa el scroller de esta superficie (acotado al `<main>` para no capturar el de un panel
   * interno).
   */
  const detalle = useDetalleDeParticipante({
    scroller: () => document.querySelector<HTMLElement>('main .overflow-y-auto'),
    // Si la fila desapareció (por ejemplo, se borró la comparación), el foco va a la primera
    // comparación de la lista, que es un destino coherente.
    origenDelFoco: () =>
      document.querySelector<HTMLElement>('[data-testid^="abrir-detalle-participante-"]'),
    bloqueadoPorConfirmacion: !!confirmState,
  });

  const copyText = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setToast('✓ Copiado al portapapeles');
    } catch {
      setToast('❌ No se pudo copiar');
    }
  };

  const deleteOne = async (id: string) => {
    await remove(id);
    if (selectedId === id) setSelectedId(null);
  };

  const deleteAll = async () => {
    await removeAll();
    setSelectedId(null);
  };

  const askDeleteOne = (c: SavedComparison) =>
    ask({
      title: 'Eliminar comparación',
      message: `Se eliminará la prueba de ${c.game_name || 'este juego'}. Esta acción no se puede deshacer.`,
      confirmLabel: 'Eliminar',
      onConfirm: () => deleteOne(c.id),
    });

  const askDeleteAll = () =>
    ask({
      // El alcance real es `delete_all_comparisons`: vacía las comparaciones guardadas y
      // **no** toca las grabaciones. La etiqueta lo dice tal cual.
      title: 'Eliminar todas las comparaciones',
      message: `Se eliminarán las ${items.length} comparaciones guardadas. Esta acción no se puede deshacer.`,
      confirmLabel: 'Eliminar todas',
      onConfirm: deleteAll,
    });

  const sorted = ordenarPorFechaDesc(items, (c) => c.saved_at);
  const selected = items.find((c) => c.id === selectedId) ?? null;

  // ── Cuadro de confirmación y aviso (se muestran en todas las pantallas) ──
  const overlays = (
    <>
      {toast && <Toast message={toast} />}
      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}
    </>
  );

  /**
   * El detalle individual se decide **antes** que `loading`, `error` y `selected`.
   *
   * Ese orden es el requisito: si la rama estuviera detrás de `selected == null` o de un
   * fallo de lectura, una recarga de la colección cerraría la ficha en la cara del usuario.
   * Lo que se lee viene de una copia, así que no depende de que la colección siga ahí.
   */
  if (detalle.abierto) {
    return (
      <div>
        <DetalleGrabacion
          bench={detalle.abierto.bench}
          procedencia={detalle.abierto.procedencia}
          destinoVolver={selected ? 'comparacion' : 'comparaciones'}
          onCopy={copyText}
          onVolver={detalle.cerrar}
        />
        {overlays}
      </div>
    );
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-center">
          <div className="w-12 h-12 border-4 border-action/30 border-t-[var(--action)] rounded-full animate-spin mx-auto mb-4"></div>
          <p className="text-[var(--text-muted)]">Cargando estadísticas...</p>
        </div>
      </div>
    );
  }

  /* ───────────────────────── Detalle de una prueba ───────────────────────── */
  if (selected) {
    return (
      <>
        <SavedComparisonDetail
          comparison={selected.comparison}
          evaluacion={selected.evaluacion}
          estadoDeLaEvaluacion={selected.estado_de_la_evaluacion}
          // [T6] La fecha de guardado, que es la que ordena el listado y la que el detalle
          // enseña rotulada junto a la de la grabación.
          savedAt={selected.saved_at}
          onBack={() => setSelectedId(null)}
          onDelete={() => askDeleteOne(selected)}
          onCopy={copyText}
          // El hook mide la posición **antes** de cambiar el estado y recuerda el botón de
          // origen por su `data-testid`, que es estable.
          onOpenDetalle={(b) => detalle.abrir(b, `abrir-detalle-participante-${b.id}`)}
        />
        {overlays}
      </>
    );
  }

  /* ───────────────────────────── No se pudo leer ───────────────────────────── */
  // Antes de decir «no hay pruebas»: si la lectura falló, no sabemos cuántas hay. El
  // archivo sigue en disco; decir «no hay ninguna» sería una afirmación falsa sobre datos
  // que probablemente existen.
  if (error) {
    return (
      <div className="max-w-[61rem] mx-auto">
        <div
          role="alert"
          className="p-5 rounded-xl bg-[var(--caution-bg)] border border-caution/50"
        >
          <h2 className="flex items-center gap-2 text-lg font-bold text-[var(--caution)] mb-2">
            <AlertTriangle className="w-5 h-5" />
            No se pudieron leer tus pruebas guardadas
          </h2>
          <p className="text-sm text-[var(--text-muted)] leading-relaxed break-words">{error}</p>
          <p className="text-xs text-[var(--text-dim)] mt-3">
            Las pruebas que tenías no se han borrado: siguen en
            <code className="mx-1 px-1.5 py-0.5 rounded bg-[var(--bg)] text-[var(--text)]">
              ~/.config/thoriapp/benchmarks/saved_comparisons.json
            </code>
            Thoriapp solo ha dejado de mostrarlas hasta que se pueda leer el archivo.
          </p>
        </div>
      </div>
    );
  }

  /* ───────────────────────── Sin pruebas guardadas ───────────────────────── */
  if (items.length === 0) {
    return (
      <div className="max-w-[61rem] mx-auto">
        <div className="text-center py-16">
          <BarChart3 className="w-16 h-16 text-[var(--text-dim)] mx-auto mb-4" />
          <h2 className="text-2xl font-bold text-[var(--text)] mb-2">
            No hay pruebas guardadas aún
          </h2>
          <p className="text-[var(--text-muted)] mb-6">
            Aquí aparecerán las comparaciones que guardes para consultarlas cuando quieras
          </p>
          <div className="text-sm text-[var(--text-dim)]">
            <p>💡 Consejo: en la pestaña "Benchmarks" compara dos grabaciones y pulsa "Guardar comparación"</p>
          </div>
        </div>
        {overlays}
      </div>
    );
  }

  /* ───────────────────────────── Estadísticas ───────────────────────────── */
  const idiomas = new Set(items.map((c) => normGame(c.game_name)));
  // [F2.C] La más reciente del listado: como `sorted` va por `saved_at`, esta es la última
  // **guardada**. Antes se leía la fecha de la grabación de la fila superior, que no es lo
  // que ordena la lista.
  //
  // `ordenarPorFechaDesc` deja al final las inválidas, así que `sorted[0]` solo es la última
  // guardada si su fecha es utilizable. Con todas inválidas no hay «última guardada»: el
  // subtítulo no puede afirmar una fecha que no se puede leer.
  const primera = sorted.length > 0 ? sorted[0].saved_at : null;
  const ultimaGuardada = hayFechaDeGuardado(primera) ? primera : null;

  // El subtítulo resume lo mismo que antes ocupaba tres tarjetas (pruebas, juegos y
  // última fecha) en una línea: sin cajas, sin iconos grandes y sin contadores sueltos.
  const subtitulo = [
    `${items.length} ${items.length === 1 ? 'comparación guardada' : 'comparaciones guardadas'}`,
    `${idiomas.size} ${idiomas.size === 1 ? 'juego' : 'juegos'}`,
    ultimaGuardada ? `última ${fechaRelativaDeGuardado(ultimaGuardada)}` : null,
  ]
    .filter(Boolean)
    .join(' · ');

  return (
    /*
     * [6.4.D] El ancho se limita y se centra, igual que la pantalla de Perfiles
     * (`max-w-[61rem] mx-auto`): esta vista se pintaba a todo lo ancho de la ventana, así que
     * en un monitor grande la lista se estiraba hasta el borde y las cifras quedaban a
     * media pantalla de distancia del nombre. No es un defecto de adaptación estrecha: en
     * ventanas pequeñas el contenido sigue siendo fluido y el espacio lateral es
     * deliberado.
     */
    <div className="max-w-[61rem] mx-auto space-y-5">
      {/* Header: título, resumen en una línea y la única acción destructiva. */}
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div className="min-w-0">
          <p className="text-xs text-[var(--text-muted)] mb-1">Dashboard</p>
          <h2 className="text-2xl font-bold text-[var(--text)]">Comparaciones guardadas</h2>
          <p className="text-sm text-[var(--text-muted)] mt-1">{subtitulo}</p>
        </div>
        <button
          type="button"
          onClick={askDeleteAll}
          className="px-3 py-1.5 rounded-lg text-xs font-semibold bg-error/10 text-[var(--error)] border border-error/30 hover:bg-error/20 hover:border-error/50 transition-all duration-200 flex items-center gap-1.5 group focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--error)]"
          title="Eliminar todas las comparaciones"
        >
          <Trash2 className="w-3.5 h-3.5 group-hover:rotate-12 transition-transform" aria-hidden="true" />
          Eliminar todas las comparaciones
        </button>
      </div>

      {/* Lista. Una fila por comparación. El veredicto, si existe, es el **guardado**: una
          prueba antigua no se reinterpreta con las reglas de hoy. El nombre del juego solo
          se repite cuando cambia respecto a la fila de arriba: con varias pruebas seguidas
          del mismo juego, repetirlo en cada línea era la mitad del texto de la pantalla. */}
      <ListaDeComparaciones
        registros={sorted}
        onAbrir={(c) => setSelectedId(c.id)}
        onEliminar={askDeleteOne}
      />

      {overlays}
    </div>
  );
}
