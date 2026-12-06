/**
 * Piezas de presentación compartidas por la tarjeta de resultado y la vista de Benchmarks.
 *
 * [C.1.D.2] Se extraen de `BenchmarksView` para que `ComparisonResultCard` viva en su propio
 * módulo y pueda reutilizarse desde «Mis pruebas» sin dependencia circular. La extracción es
 * **mecánica**: el código es el mismo, y `BenchmarksView` lo reexporta, así que sus
 * consumidores y sus pruebas no cambian.
 *
 * Nada de lo que hay aquí decide nada: colores, textos y filas se derivan de lo que Rust ya
 * evaluó (`Veredicto`, `preferencia`, `margen`). El único umbral es `MIN_TIE_PERCENT`, que
 * es el de siempre.
 */
import type { BenchmarkComparison } from '../lib/types';
import { MIN_TIE_PERCENT } from '../lib/umbrales';
import { etiquetasDe } from '../lib/etiquetas';
import { tieThreshold } from '../lib/noise';
import type { ModeloDePresentacion, Tono } from '../lib/presentacionEvaluacion';
import { Scale, ThumbsDown, ThumbsUp } from 'lucide-react';
import type { Benchmark } from '../lib/types';
import { estabilidad } from '../lib/estabilidad';

export type Winner = 'base' | 'test' | 'tie';
export type Group = 'speed' | 'smooth';
export type Level = 'better' | 'same' | 'worse';

export interface MetricRow {
  key: string;
  group: Group;
  label: string;
  hint: string;
  base: number;
  test: number;
  decimals: number;
  unit: string;
  higherIsBetter: boolean;
  weight: number; // 0 = se muestra, pero no cuenta para el veredicto
  floor: number;  // evita porcentajes absurdos cuando el valor base es casi 0
  change: number; // cambio % real del número
  gain: number;   // positivo = mejor, negativo = peor
  winner: Winner;
}

export type RowDef = Omit<MetricRow, 'change' | 'gain' | 'winner'>;

/** Ganador de una métrica: por debajo de `tie` % la diferencia se considera empate. */
const winnerOf = (gain: number, tie: number): Winner =>
  Math.abs(gain) < tie ? 'tie' : gain > 0 ? 'test' : 'base';

function makeRow(d: RowDef): MetricRow {
  const denom = Math.max(Math.abs(d.base), d.floor);
  const change = ((d.test - d.base) / denom) * 100;
  const gain = d.higherIsBetter ? change : -change;
  const winner: Winner = winnerOf(gain, MIN_TIE_PERCENT);
  return { ...d, change, gain, winner };
}

/** Recalcula los ganadores con el margen de ruido real de las dos grabaciones. */
function applyTie(rows: MetricRow[], tie: number): MetricRow[] {
  if (!Number.isFinite(tie) || tie <= MIN_TIE_PERCENT) return rows;
  return rows.map((r) => ({ ...r, winner: winnerOf(r.gain, tie) }));
}


/**
 * Estabilidad 0-100: qué parte de tu velocidad media se mantiene en los peores momentos.
 *
 * Se delega en `lib/estabilidad.ts`, que sanea NaN/∞/negativos y satura a 100. Aquí se
 * devuelve 0 solo para que `buildRows` (que trabaja con `number`) siga funcionando; los
 * datos inválidos se detectan en `lib/presentacionEvaluacion.ts`, que es quien decide el
 * veredicto y el estado de cada métrica.
 */
export function smoothScore(b: Benchmark): number {
  return estabilidad(b.avg_fps, b.fps_1_percent_low, b.fps_0_1_percent_low) ?? 0;
}

export const hasStutterData = (b: Benchmark) =>
  b.spikes_per_min != null &&
  b.pct_over_33ms != null &&
  b.jitter_ms != null &&
  b.worst_frame_ms != null;

export function buildRows(c: BenchmarkComparison): MetricRow[] {
  const b = c.baseline;
  const t = c.test;

  const rows: MetricRow[] = [
    makeRow({
      key: 'avg', group: 'speed', label: 'FPS promedio', hint: 'Imágenes por segundo. Más alto es más rápido',
      base: b.avg_fps, test: t.avg_fps, decimals: 1, unit: '',
      higherIsBetter: true, weight: 1, floor: 0.01,
    }),
    makeRow({
      key: 'ft', group: 'speed', label: 'Tiempo por imagen', hint: 'Milisegundos por imagen. Menos es más rápido',
      base: b.frame_time_avg, test: t.frame_time_avg, decimals: 2, unit: ' ms',
      higherIsBetter: false, weight: 0, floor: 0.01,
    }),
    makeRow({
      key: 'smooth', group: 'smooth', label: 'Estabilidad de FPS', hint: 'Índice propio de Thoriapp, sobre 100. Más alto = más parejo',
      base: smoothScore(b), test: smoothScore(t), decimals: 0, unit: '',
      higherIsBetter: true, weight: 3, floor: 1,
    }),
    makeRow({
      key: 'low1', group: 'smooth', label: 'Peores momentos (1% Low)', hint: 'FPS en el 1% más lento. Más alto es más rápido',
      base: b.fps_1_percent_low, test: t.fps_1_percent_low, decimals: 1, unit: '',
      higherIsBetter: true, weight: 2, floor: 0.01,
    }),
    makeRow({
      key: 'low01', group: 'smooth', label: 'Peores tirones (0.1% Low)', hint: 'FPS en el 0.1% más lento. Más alto es más rápido',
      base: b.fps_0_1_percent_low, test: t.fps_0_1_percent_low, decimals: 1, unit: '',
      higherIsBetter: true, weight: 1, floor: 0.01,
    }),
  ];

  // Las métricas de tirones solo existen en benchmarks nuevos: se comparan solo si ambos las tienen
  if (hasStutterData(b) && hasStutterData(t)) {
    rows.push(
      makeRow({
        key: 'spikes', group: 'smooth', label: 'Tirones bruscos por minuto', hint: 'Cuántos tirones por minuto. Descriptiva',
        base: b.spikes_per_min!, test: t.spikes_per_min!, decimals: 1, unit: '',
        higherIsBetter: false, weight: 3, floor: 1,
      }),
      makeRow({
        key: 'over33', group: 'smooth', label: 'Tiempo bajo 30 FPS', hint: '% del tiempo por debajo de 30 FPS. Descriptiva',
        base: b.pct_over_33ms!, test: t.pct_over_33ms!, decimals: 1, unit: '%',
        higherIsBetter: false, weight: 2, floor: 1,
      }),
      makeRow({
        key: 'jitter', group: 'smooth', label: 'Saltos entre imágenes', hint: 'Variación media entre imágenes. Descriptiva',
        base: b.jitter_ms!, test: t.jitter_ms!, decimals: 2, unit: ' ms',
        higherIsBetter: false, weight: 1, floor: 0.5,
      }),
      makeRow({
        key: 'worst', group: 'smooth', label: 'Peor tirón', hint: 'Duración del peor fotograma. Descriptiva',
        base: b.worst_frame_ms!, test: t.worst_frame_ms!, decimals: 1, unit: ' ms',
        higherIsBetter: false, weight: 0, floor: 5,
      }),
    );
  }

  return applyTie(rows, tieThreshold(c.noise_percent));
}


/**
 * Nivel visual de una métrica, **copiado** de la preferencia que estableció el motor.
 *
 * `MetricaPresentada` no tiene `mejor`/`peor`: solo `preferencia`. Así el color de una
 * métrica no puede nacer de un signo ni de un umbral calculado aquí. `no_establecida`
 * (o una preferencia desconocida) se pinta como «sin preferencia», no como «igual».
 */
export function levelDePreferencia(preferencia: string | null | undefined): Level {
  if (preferencia === 'favor_de_candidata') return 'better';
  if (preferencia === 'favor_de_referencia') return 'worse';
  return 'same';
}

/** Preferencia de una métrica del modelo, o `null` si el motor no la estableció. */
export function preferenciaDe(modelo: ModeloDePresentacion, clave: string): string | null {
  const m = modelo.metricas.find((mm) => mm.clave === clave);
  return m?.preferencia?.codigo ?? null;
}

/** Color de cada estado del resultado, compartido con la vista de pruebas guardadas. */
export const TONO_STYLE: Record<Tono, { box: string; iconBox: string; text: string; Icon: typeof ThumbsUp }> = {
  positivo: { box: 'border-compatible/60 bg-compatible/10', iconBox: 'bg-compatible/20', text: 'text-[var(--compatible)]', Icon: ThumbsUp },
  negativo: { box: 'border-error/60 bg-error/10',           iconBox: 'bg-error/20',      text: 'text-[var(--error)]',      Icon: ThumbsDown },
  aviso:    { box: 'border-caution/60 bg-caution/10',       iconBox: 'bg-caution/20',    text: 'text-[var(--caution)]',    Icon: Scale },
  neutro:   { box: 'border-[var(--border)] bg-[var(--bg)]', iconBox: 'bg-border/40',     text: 'text-[var(--text-muted)]', Icon: Scale },
};

const LEVEL_STYLE: Record<Level, { chip: string; word: string }> = {
  better: { chip: 'bg-compatible/15 text-[var(--compatible)]', word: 'Mejor' },
  // «Sin preferencia» y no «Igual»: que el motor no establezca preferencia no es que las
  // dos pruebas sean equivalentes.
  same:   { chip: 'bg-border/40 text-[var(--text-muted)]',     word: 'Sin preferencia' },
  worse:  { chip: 'bg-error/15 text-[var(--error)]',           word: 'Peor' },
};

export { LEVEL_STYLE };

/**
 * Texto de la cabecera del modelo. Vive aquí porque es redacción, no metodología.
 *
 * [T1] Sin etiquetas se usa «la referencia» y «la candidata», que son los **papeles** de
 * cada lado. «La nueva» y «la anterior» afirmaban un orden de grabación que el registro no
 * acredita: los participantes se eligen en cualquier orden y el lado `test` puede ser
 * anterior al `baseline`.
 *
 * [T3] Un caso `solo_descriptiva` **no** se enuncia como «las metodologías no son
 * comparables»: esa es solo una de las causas posibles. Rust emite el motivo real
 * (`compatibilidad_no_establecida`, `hardware_incompatible`, `hardware_no_acreditado`…) y
 * el titular no puede contradecirlo ni atribuir al método un impedimento que fue del
 * equipo. La cabecera dice el estado; los motivos de Rust se enseñan debajo, tal cual.
 */
export function tituloDeCabecera(m: ModeloDePresentacion, etiquetas?: ReturnType<typeof etiquetasDe>): string {
  const despues = etiquetas?.despues ?? 'la candidata';
  const antes = etiquetas?.antes ?? 'la referencia';
  // `cambio_parcial` se interroga **antes** que el titular: un caso con cobertura parcial
  // conserva `titulo: 'mejora' | 'empeora'`, pero no puede enunciarse como victoria.
  if (m.veredicto.tipo === 'cambio_parcial') {
    const aFavor = m.veredicto.favor === 'candidata' ? despues : antes;
    return `Mejora observada con ${aFavor}, solo en parte de las métricas`;
  }
  switch (m.titulo) {
    case 'historica':
      return 'Comparación sin evaluación registrada';
    case 'no_soportada':
      return 'Evaluación de otra versión';
    case 'malformada':
      return 'La evaluación no se puede leer';
    case 'datos_insuficientes':
      return 'Sin datos suficientes para decidir';
    case 'solo_descriptiva':
      // El motivo lo dice Rust en `motivos`/`limitaciones`; aquí solo el estado.
      return 'Comparación descriptiva';
    case 'mixto':
      return 'Unas métricas mejoran y otras empeoran';
    case 'sin_cambio':
      return 'Sin un cambio que se pueda sostener';
    case 'mejora':
      return `Mejor con ${despues}`;
    case 'empeora':
      return `Mejor con ${antes}`;
  }
}
