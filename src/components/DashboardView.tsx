import { useCallback, useEffect, useRef, useState } from 'react';
import { motion } from 'framer-motion';
import { AlertTriangle, BarChart3, Trash2, ChevronRight } from 'lucide-react';
import { nombreLegible, etiquetasDe } from '../lib/etiquetas';
import { presentarGuardada } from '../lib/presentacionEvaluacion';
import type { ModeloDePresentacion } from '../lib/presentacionEvaluacion';
import {
  formatTimestamp,
  hayFechaDeGuardado,
  ordenarPorFechaDesc,
  parseFechaLocal,
  textoDeFechaDeGuardado,
} from '../lib/format';
import { PruebaN } from './PruebaN';
import { SavedComparisonDetail } from './SavedComparisonDetail';
import { DetalleGrabacion } from './DetalleGrabacion';
import type { Benchmark } from '../lib/types';
import type { SavedComparison } from '../hooks/useSavedComparisons';
import { useSavedComparisons } from '../hooks/useSavedComparisons';
import { useConfirm, useToast } from '../hooks/useConfirm';
import { ConfirmDialog, Toast } from './ConfirmDialog';
import { desplazar, desplazamientoDe } from '../lib/desplazamiento';

// Fecha de la prueba: la de la grabación **candidata**.
//
// [T6] Antes se ordenaba el listado por esta fecha. Pero aquí se consultan **pruebas
// guardadas**, y el orden que se pide es el de guardado: la fecha de la grabación puede
// ser muy anterior a la de guardado (se importa una grabación vieja y se guarda hoy), así
// que ordenar por ella descolocaba lo recién guardado y coincidía con el subtítulo solo
// por casualidad. Se conserva el nombre porque la ficha de cada fila **sí** muestra la
// fecha de la prueba.
const testDateOf = (c: SavedComparison) => c.comparison.test.timestamp;

const normGame = (n: string) => n.trim().toLowerCase();

/** Color del **titular**, según lo que el modelo autoriza a afirmar. */
const TONO_TEXTO = {
  positivo: 'text-[var(--compatible)]',
  negativo: 'text-[var(--error)]',
  aviso: 'text-[var(--caution)]',
  neutro: 'text-[var(--text-muted)]',
} as const;

/**
 * Cómo se resume una prueba guardada en el listado.
 *
 * Todo sale del **modelo de presentación compartido**: aquí no se decide nada. Tres cosas
 * que este resumen garantiza, y que la versión anterior no:
 *
 *  - un registro **malformado no lanza**: devuelve un aviso. Un archivo estropeado no puede
 *    tumbar la lista entera, que era el fallo H5;
 *  - el **porcentaje de FPS no se colorea por el estado** (H6): el color del veredicto va
 *    en el titular, y el número se queda neutro, porque es una magnitud medida y no un
 *    juicio;
 *  - una histórica sin evaluación no adquiere titular de veredicto.
 */
function resumenDeGuardada(c: SavedComparison): {
  texto: string;
  color: string;
  /** `true` si el estado viene de una evaluación legible (y por tanto hay veredicto). */
  conEvaluacion: boolean;
} {
  let modelo: ModeloDePresentacion;
  try {
    modelo = presentarGuardada(c);
  } catch {
    // Un registro imposible de presentar se presenta como no legible, no se propaga:
    // perder una fila es aceptable, perder la pantalla no.
    return {
      texto: 'Evaluación no legible',
      color: TONO_TEXTO.aviso,
      conEvaluacion: false,
    };
  }

  const color = TONO_TEXTO[modelo.tono] ?? TONO_TEXTO.neutro;
  // Un cambio con cobertura parcial se dice como tal: la fila no puede anunciar «Mejora»
  // a secas cuando el motor solo pudo decidir con parte de las métricas.
  if (modelo.veredicto.tipo === 'cambio_parcial') {
    return {
      texto:
        modelo.veredicto.favor === 'candidata'
          ? 'Mejora en parte de las métricas'
          : 'Empeora en parte de las métricas',
      color,
      conEvaluacion: true,
    };
  }
  switch (modelo.titulo) {
    case 'historica':
      return { texto: 'Sin evaluación registrada', color, conEvaluacion: false };
    case 'no_soportada':
      return { texto: 'Evaluación de otra versión', color, conEvaluacion: false };
    case 'malformada':
      return { texto: 'Evaluación no legible', color, conEvaluacion: false };
    case 'datos_insuficientes':
      return { texto: 'Datos insuficientes', color, conEvaluacion: true };
    case 'solo_descriptiva':
      return { texto: 'Solo descriptivo', color, conEvaluacion: true };
    case 'mixto':
      return { texto: 'Resultado mixto', color, conEvaluacion: true };
    case 'sin_cambio':
      return { texto: 'Sin cambio', color, conEvaluacion: true };
    case 'mejora':
      return { texto: 'Mejora', color, conEvaluacion: true };
    case 'empeora':
      return { texto: 'Empeora', color, conEvaluacion: true };
  }
}

/** «Comparaciones»: las comparaciones guardadas, de la más reciente a la más antigua. */
export function DashboardView() {
  const { toast, setToast } = useToast();
  const { confirmState, ask, close } = useConfirm();
  const { items, loading, remove, removeAll, error } = useSavedComparisons(setToast);
  const [selectedId, setSelectedId] = useState<string | null>(null);

  /**
   * Detalle individual de un participante (C.1.D.3).
   *
   * **Copia de lectura**: guarda el `Benchmark` embebido en la comparación guardada y la
   * procedencia, no el `id`. Los participantes de una comparación guardada no se rebuscan en
   * el historial vivo: la comparación es autosuficiente (sobrevive al borrado de sus
   * grabaciones), y consultar el historial para «reclasificarlos» sería inventar una
   * identidad que no es la que se guardó.
   *
   * Que se mantenga por copia y no por `id` tiene una consecuencia deliberada: si la
   * colección de comparaciones se recarga, falla o la comparación seleccionada desaparece, lo
   * que el usuario está leyendo **no** cambia ni se vacía. Y no se afirma que desapareciera,
   * porque desde aquí no hay evidencia de la causa.
   */
  const [detalleParticipante, setDetalleParticipante] = useState<{
    bench: Benchmark;
    procedencia: 'comparacion_guardada';
  } | null>(null);

  /**
   * Scroll y foco del acceso de origen.
   *
   * El contenedor que de verdad desplaza esta superficie **no** es este componente: es el
   * `div.flex-1.overflow-y-auto` de `App.tsx`, compartido por varias vistas. Al sustituir el
   * cuerpo por la ficha, el contenido se acorta pero ese contenedor conserva su `scrollTop`,
   * así que se guarda aquí y se devuelve al volver. El botón de origen se localiza por su
   * `data-testid`, que es estable y no depende de que la fila siga en la colección.
   */
  const desplazamientoPrevio = useRef<number | null>(null);
  const testidDeOrigen = useRef<string | null>(null);

  const cerrarDetalle = useCallback(() => {
    setDetalleParticipante(null);
  }, []);

  // Al presentar la ficha se sube a una posición de lectura coherente: si se abrió desde el
  // final de una lista larga, mantener ese desplazamiento dejaría la ficha cortada arriba.
  // El contenedor es el de `App.tsx` (`main > div.flex-1.overflow-y-auto`), compartido por
  // varias vistas: se acota al `<main>` para no capturar el de un panel interno.
  //
  // [C.1.D.3 · F2] La **captura** no se hace aquí sino en `onOpenDetalle`, antes de cambiar
  // el estado: en este efecto el contenido anterior ya se ha sustituido.
  useEffect(() => {
    const scroller = document.querySelector<HTMLElement>('main .overflow-y-auto');
    if (detalleParticipante) {
      desplazar(scroller, 0);
      return;
    }
    // Al volver, se restaura el desplazamiento y luego el foco, para que enfocar no arrastre
    // el contenedor y anule la posición restaurada.
    const previo = desplazamientoPrevio.current;
    if (previo === null) return;
    desplazamientoPrevio.current = null;
    desplazar(scroller, previo);
    const testid = testidDeOrigen.current;
    testidDeOrigen.current = null;
    const origen = testid
      ? document.querySelector<HTMLElement>(`[data-testid="${testid}"]`)
      : null;
    // Si la fila desapareció (por ejemplo, se borró la comparación), el foco va a un destino
    // coherente —la primera comparación de la lista— y no a uno inventado.
    const destino =
      origen ?? document.querySelector<HTMLElement>('[data-testid^="abrir-detalle-participante-"]');
    if (destino) destino.focus({ preventScroll: true });
    else scroller?.focus({ preventScroll: true });
  }, [detalleParticipante]);

  /**
   * Escape cierra **solo** la ficha. Una confirmación abierta tiene prioridad: mientras haya
   * una, este manejador no hace nada, porque `useConfirm` ya la cierra por su cuenta.
   * No se toca la comparación guardada ni la selección vigente.
   */
  useEffect(() => {
    if (!detalleParticipante) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      if (confirmState) return;
      setDetalleParticipante(null);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [detalleParticipante, confirmState]);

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

  /**
   * Fecha relativa del subtítulo. [T6] Es la de **guardado**, no la de la grabación: el
   * listado se ordena por `saved_at`, así que el subtítulo tiene que hablar de lo mismo.
   *
   * [F2.A] Se usa el mismo intérprete validado que el orden (`parseFechaLocal`): la versión
   * anterior hacía `new Date(s.replace(' ', 'T'))` y, ante una fecha futura, `diffHours`
   * salía negativo. Como la condición era `diffHours < 1`, **toda** fecha futura —y también
   * un `saved_at` ilegible— acababa rotulada «hace menos de 1 hora». Una fecha futura no es
   * «reciente»: es una fecha futura, y se dice tal cual.
   */
  const formatRelative = (dateString: string) => {
    const date = parseFechaLocal(dateString);
    // Sin fecha utilizable no se inventa una relación temporal.
    if (!date) return 'fecha no disponible';

    const diffMs = Date.now() - date.getTime();
    // Una fecha posterior a ahora no se puede describir en pasado.
    if (diffMs < 0) {
      return `con fecha futura (${date.toLocaleDateString('es-ES')})`;
    }

    const diffHours = Math.floor(diffMs / (1000 * 60 * 60));
    const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

    if (diffHours < 1) return 'hace menos de 1 hora';
    if (diffHours < 24) return `hace ${diffHours} hora${diffHours > 1 ? 's' : ''}`;
    if (diffDays < 7) return `hace ${diffDays} día${diffDays > 1 ? 's' : ''}`;
    return date.toLocaleDateString('es-ES');
  };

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
  if (detalleParticipante) {
    return (
      <div>
        <DetalleGrabacion
          bench={detalleParticipante.bench}
          procedencia={detalleParticipante.procedencia}
          onCopy={copyText}
          onVolver={cerrarDetalle}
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
          onOpenDetalle={(b) => {
            // Se recuerda de dónde se abrió para poder devolver ahí el foco al volver.
            testidDeOrigen.current = `abrir-detalle-participante-${b.id}`;
            // [C.1.D.3 · F2] La posición se mide **antes** de cambiar el estado, con el DOM
            // todavía en su estado previo; medirla en un efecto posterior llegaría tarde.
            desplazamientoPrevio.current = desplazamientoDe(
              document.querySelector<HTMLElement>('main .overflow-y-auto')
            );
            setDetalleParticipante({ bench: b, procedencia: 'comparacion_guardada' });
          }}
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
    ultimaGuardada ? `última ${formatRelative(ultimaGuardada)}` : null,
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
      <motion.ul
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.25 }}
        className="rounded-xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] overflow-hidden"
      >
        {sorted.map((test, i) => {
          const et = etiquetasDe(test.comparison);
          const resumen = resumenDeGuardada(test);
          const titulo = resumen.texto;
          const mismoJuego =
            i > 0 && normGame(sorted[i - 1].game_name) === normGame(test.game_name);
          const pctCambio = test.fps_change_percent;

          return (
            <li key={test.id} className="relative group flex items-stretch">
              {/*
                H1 · [6.4.D] Aquí había un `<div role="button">` que **contenía** el botón
                de eliminar: contenido interactivo anidado dentro de un control. El HTML
                no lo permite, el nombre accesible del contenedor envolvía la acción de
                borrar y el recorrido con Tab tenía dos paradas donde debía haber dos
                controles hermanos (y no un control dentro de otro).

                Ahora son **dos controles nativos independientes** dentro de un `<li>`
                neutro: abrir la comparación y eliminarla. Cada uno tiene su Tab, su
                activación con Enter y Espacio —las de un botón de verdad— y su anillo de
                foco. El `stopPropagation` y el `onKeyDown` defensivos desaparecen: ya no
                hay propagación que detener porque no hay anidamiento.

                La fila sigue siendo compacta: el botón de abrir ocupa el ancho
                disponible y el de eliminar se superpone a su derecha, fuera del flujo.
              */}
              <button
                type="button"
                onClick={() => setSelectedId(test.id)}
                aria-label={`${nombreLegible(test.game_name)}: ${et.antes} ${test.before_fps.toFixed(1)} FPS, ${et.despues} ${test.after_fps.toFixed(1)} FPS. ${titulo}`}
                className="flex-1 min-w-0 flex items-center gap-3 pl-3 sm:pl-4 pr-16 sm:pr-20 py-2.5 text-left hover:bg-[var(--bg)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-[var(--action)]"
              >
                {/* Juego (solo cuando cambia) y la línea de identificación.
                    [6.4.D · F03] El juego deja de ser una línea más: es lo que identifica
                    la fila. La conclusión ya no se trunca a una línea corta, porque
                    truncarla perdía justo lo que dice el veredicto. */}
                <div className="min-w-0 flex-1">
                  <p
                    className={`text-[15px] font-semibold text-[var(--text)] ${
                      mismoJuego ? 'sr-only' : 'truncate'
                    }`}
                  >
                    {nombreLegible(test.game_name)}
                  </p>
                  <p className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[12px] text-[var(--text-muted)]">
                    <span className="font-mono tabular-nums">
                      <PruebaN bench={test.comparison.baseline} compacto />
                      <span className="text-[var(--text-dim)]"> → </span>
                      <PruebaN bench={test.comparison.test} compacto />
                    </span>
                    <span className="text-[var(--text-dim)]" aria-hidden="true">·</span>
                    {/* [T6] La fecha de la **prueba**, rotulada: sin rótulo, junto a la de
                        guardado, las dos parecerían la misma. */}
                    <span className="font-mono tabular-nums">
                      <span className="text-[var(--text-dim)]">prueba </span>
                      {formatTimestamp(testDateOf(test))}
                    </span>
                    <span className="text-[var(--text-dim)]" aria-hidden="true">·</span>
                    {/* [F2.B] La fecha por la que se ordena la lista, leída con el mismo
                        intérprete validado que el orden. Si no se puede interpretar se dice
                        que no está disponible, en vez de pintar la cadena cruda. */}
                    <span className="font-mono tabular-nums" data-testid={`guardada-${test.id}`}>
                      {textoDeFechaDeGuardado(test.saved_at, 'guardada el')}
                    </span>
                  </p>
                  {/* El titular del veredicto, legible y sin truncar: es una conclusión,
                      no una etiqueta decorativa. */}
                  <p className={`mt-1 text-[13px] font-semibold leading-snug ${resumen.color}`}>
                    {titulo}
                  </p>
                </div>

                {/* [6.4.D · F03] Rendimiento en cifras grandes: los dos FPS registrados y la
                    diferencia observada. Antes los FPS iban a 12 px dentro de un párrafo y
                    el porcentaje a 14 px, así que la fila no se podía leer de un vistazo.
                    El color NO sale del signo: la magnitud va en texto normal. */}
                <div className="flex items-center gap-3 shrink-0 sm:gap-5">
                  <div
                    className="text-right whitespace-nowrap"
                    data-testid={`fps-${test.id}`}
                  >
                    <p className="text-[11px] font-semibold uppercase tracking-wide text-[var(--text-dim)]">
                      FPS
                    </p>
                    <p className="text-[19px] font-bold tabular-nums leading-tight">
                      <span style={{ color: 'var(--serie-referencia)' }}>
                        {test.before_fps.toFixed(1)}
                      </span>
                      <span className="mx-1 text-[var(--text-dim)] font-normal">→</span>
                      <span style={{ color: 'var(--serie-candidata)' }}>
                        {test.after_fps.toFixed(1)}
                      </span>
                    </p>
                  </div>
                  <div className="text-right whitespace-nowrap">
                    {/* Magnitud medida: color de texto normal, sin heredar el tono del
                        veredicto. Que el cambio sea del +8 % no lo hace bueno. */}
                    <p className="text-[19px] font-bold font-mono tabular-nums leading-tight text-[var(--text)]">
                      {pctCambio > 0 ? '+' : ''}
                      {pctCambio.toFixed(1)}%
                    </p>
                    <p className="text-[11px] text-[var(--text-dim)]">observado</p>
                  </div>
                </div>
              </button>

              {/*
                H1 · el segundo control, **hermano** del anterior y no dentro de él. Se
                superpone a la derecha de la fila para que el conjunto siga siendo compacto,
                y por eso el botón de abrir reserva ese hueco con `pr-16 sm:pr-20`.
              */}
              <div className="absolute inset-y-0 right-0 flex items-center gap-1 pr-3 sm:pr-4 pointer-events-none">
                <button
                  type="button"
                  onClick={() => askDeleteOne(test)}
                  className="pointer-events-auto p-1.5 rounded-lg text-[var(--text-dim)] hover:text-[var(--error)] hover:bg-error/10 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--error)]"
                  title="Eliminar esta comparación"
                  aria-label={`Eliminar la comparación de ${test.game_name || 'este juego'}`}
                >
                  <Trash2 className="w-4 h-4" aria-hidden="true" />
                </button>

                {/* La flecha es decorativa: no es un control y no debe capturar el puntero. */}
                <ChevronRight
                  className="pointer-events-none w-4 h-4 text-[var(--text-dim)] group-hover:text-[var(--action)] transition-colors"
                  aria-hidden="true"
                />
              </div>
            </li>
          );
        })}
      </motion.ul>

      {overlays}
    </div>
  );
}
