import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import type {
  RecordedSetup,
  Benchmark,
  BenchmarkComparison,
  GroupComparison,
  JuegoDelHistorial,
  IdentidadParaFicha,
} from '../lib/types';
import { api } from '../lib/api';
import type { EvaluacionPersistida } from '../lib/api';
import { useMangoHud } from '../hooks/useMangoHud';
import { useBenchmarksConContexto } from '../hooks/useBenchmarksConContexto';
import {
  WARMUP_OPTIONS,
  DEFAULT_WARMUP,
  WARMUP_STORAGE_KEY,
  leerWarmup,
} from '../lib/warmup';
import { useShaderCache } from '../hooks/useShaderCache';
import { ShaderStutterCard } from './ShaderStutterCard';
import { useComparison, puedeGuardar } from '../hooks/useComparison';
import { useConfirm, useToast } from '../hooks/useConfirm';
import { ConfirmDialog } from './ConfirmDialog';
import { fmtDuration, formatTimestamp } from '../lib/format';
import { tieThreshold, marginLabel } from '../lib/noise';
import { duraMenosDe, textoDeDuracion } from '../lib/duracion';
import { MIN_TIE_PERCENT } from '../lib/umbrales';
import { ANTES, DESPUES, etiquetasDe } from '../lib/etiquetas';
import { estabilidad } from '../lib/estabilidad';
import {
  formatearCifra,
  presentarEvaluacion,
  presentarSinEvaluacion,
  textoDeEtiqueta,
  type ModeloDePresentacion,
  type Tono,
} from '../lib/presentacionEvaluacion';
import { GroupComparisonCard } from './GroupComparisonCard';
import { SelectorDeGrupos } from './SelectorDeGrupos';
import { useSeleccionDeGrupos } from '../hooks/useSeleccionDeGrupos';
import { Toggle } from './Toggle';
import { openExternal } from '../lib/links';
import { sufijoOrigen, textoComando } from '../lib/pruebaLabel';
import { mensajeBorradoPorJuego } from '../lib/borradoPorJuego';
import { PruebaN } from './PruebaN';
import { InstantaneaCard } from './InstantaneaCard';
import {
  Upload, Trash2, BarChart3, AlertCircle, Zap, FileText, Search,
  Clock, Gamepad2, Gauge, Activity, ChevronDown, Timer, ThumbsUp, ThumbsDown,
  Scale, Info, Save, Check, ExternalLink, AlertTriangle,
} from 'lucide-react';

/* ── Documentación que se enlaza desde esta pantalla ── */
const MANGOHUD_URL = 'https://github.com/flightlessmango/MangoHud';
const MANGOHUD_WIKI_URL = 'https://wiki.archlinux.org/title/MangoHud';

/** Enlace externo pequeño: se abre con Rust, que valida el dominio contra su lista. */
function HelpLink({ url, children }: { url: string; children: ReactNode }) {
  return (
    <button
      type="button"
      onClick={() => openExternal(url)}
      className="text-xs font-semibold text-[var(--action)] hover:text-[var(--action-hover)] inline-flex items-center gap-1 underline underline-offset-2 hover:no-underline transition-colors rounded focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
    >
      <ExternalLink className="w-3 h-3" />
      {children}
    </button>
  );
}

/* ────────────────────────────── Tipos ────────────────────────────── */

// Se re-exportan para quien ya los importaba desde aquí (DashboardView).
export type { Benchmark, BenchmarkComparison };

interface BenchmarksViewProps {
  currentAppid?: number;
  currentGameName?: string;
  currentLaunchCommand?: string;
  /** Nombre del perfil activo, para dejarlo apuntado con la grabación. */
  currentProfileName?: string;
  /**
   * Carpeta que vigila la recogida automática.
   *
   * Es **independiente** de `logPath`, que es el CSV o carpeta del análisis manual: elegir
   * un fichero a mano para analizarlo no cambia qué carpeta se vigila, ni al contrario.
   */
  carpetaVigilada?: string | null;
  onCarpetaVigiladaChange?: (path: string) => void;
  /**
   * ¿Hay un juego abierto ahora mismo?
   *
   * Importa porque llegados aquí desde la barra lateral (`Pruebas`, `Benchmarks`) no
   * tiene por qué haber ninguno: la app permite ver el historial sin abrir un juego. Sin
   * juego abierto no se sabe qué comando había, y guardar `%command%` sería inventárselo.
   */
  hayJuegoAbierto?: boolean;
  /**
   * Revisión del motor para la instantánea (subfase 5.2).
   *
   * Sirve para saber si dos datos de la instantánea salieron de la misma versión del
   * comando. Opcional: sin él se guarda la instantánea sin ese dato.
   */
  revisionMotor?: number | null;
  /** ¿El comando actual tiene cambios sin guardar respecto al perfil cargado? */
  cambiosSinGuardar?: boolean;
  /**
   * Lo que la interfaz sabe de la configuración **del juego abierto**.
   *
   * Se pide por juego para no atribuir a la grabación el perfil o el comando de otro. Si
   * el juego de la grabación no es el abierto, el contexto resultante lleva
   * `correspondeAlJuego: false` y el backend lo registra como desconocido.
   */
  contextoDelJuegoAbierto?: {
    appid: number;
    gameName: string;
    perfilId: string | null;
    perfilNombre: string | null;
    comando: string;
    modoProton: boolean;
  } | null;
  /**
   * Estado **confirmado** de la recogida automática y la orden de cambiarlo.
   *
   * Lo gobierna `App`, que es la dueña del vigilante; esta vista solo lo pinta. Si no llega,
   * la sección se muestra inactiva: es preferible decir «no está activada» a inventar un
   * estado que Rust no ha confirmado.
   */
  recogida?: {
    activo: boolean;
    ultima: string | null;
    checking: boolean;
    /**
     * Motivo por el que la recogida está suspendida, o `null` si no lo está.
     *
     * Viene del backend, que distingue «registro ilegible» de «registro dañado»; aquí solo
     * se muestra. Sin este dato la vista no puede diferenciar una suspensión de un apagado
     * voluntario, y esa confusión fue justo el defecto de R11.
     */
    suspendida?: string | null;
    /**
     * Carpeta cuya vigilancia **Rust confirmó**, o `null` si aún no hay confirmación.
     *
     * Distinta de `carpetaVigilada`, que es la que el usuario tiene elegida (y que puede
     * estar todavía confirmándose). Solo con esta se anuncia vigilancia efectiva.
     */
    carpetaConfirmada?: string | null;
    configurar: (activo: boolean) => void | Promise<void>;
  } | null;
  /**
   * Guardado compartido con la recogida automática.
   *
   * Se pasa desde `App` para que analizar a mano y recoger sola sean **el mismo** flujo con
   * la misma lista: con dos instancias, un guardado automático no aparecería en el historial
   * de esta pantalla hasta volver a cargarla. Si no llega, la vista crea el suyo (uso
   * aislado, como en las pruebas de esta pantalla).
   */
  guardado?: ReturnType<typeof useBenchmarksConContexto> | null;
}

/* ─────────────────────── Constantes y utilidades ─────────────────────── */

// La más reciente va en azul (#38bdf8); el resto, neutro. Verde y rojo se reservan para "mejor" y "peor".

// Grabaciones más cortas que esto dan resultados poco fiables
const SHORT_SECONDS = 45;

const DURATION_OPTIONS = [
  { seconds: 30, label: '30 s', note: 'Rápido' },
  { seconds: 60, label: '1 min', note: 'Recomendado' },
  { seconds: 90, label: '1 min 30 s', note: 'Muy fiable' },
  { seconds: 120, label: '2 min', note: 'Más duración' },
];

// Segundos iniciales que se descartan: incluyen la carga del nivel y la compilación
// inicial de shaders, que no representan el rendimiento en juego.

/**
 * Estabilidad 0-100: qué parte de tu velocidad media se mantiene en los peores momentos.
 *
 * Se delega en `lib/estabilidad.ts`, que sanea NaN/∞/negativos y satura a 100. Aquí se
 * devuelve 0 solo para que `buildRows` (que trabaja con `number`) siga funcionando; los
 * datos inválidos se detectan en `lib/presentacionEvaluacion.ts`, que es quien decide el
 * veredicto y el estado de cada métrica.
 */
function smoothScore(b: Benchmark): number {
  return estabilidad(b.avg_fps, b.fps_1_percent_low, b.fps_0_1_percent_low) ?? 0;
}

/**
 * C3-08: nombres que **no** describen velocidad ni calidad del juego.
 *
 * «Muy fluido» / «Fluido» valoraban el juego entero con un índice que solo mide
 * regularidad, y daban a entender una preferencia que el motor no emite. Se nombra lo que
 * mide —cuánto se mantiene la velocidad media en los peores momentos— y nada más.
 */
function smoothLabel(score: number): string {
  if (score >= 65) return 'Muy regular';
  if (score >= 50) return 'Regular';
  if (score >= 35) return 'Algo irregular';
  return 'Muy irregular';
}

const hasStutterData = (b: Benchmark) =>
  b.spikes_per_min != null &&
  b.pct_over_33ms != null &&
  b.jitter_ms != null &&
  b.worst_frame_ms != null;

type Winner = 'base' | 'test' | 'tie';
type Group = 'speed' | 'smooth';
type Level = 'better' | 'same' | 'worse';

interface MetricRow {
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

type RowDef = Omit<MetricRow, 'change' | 'gain' | 'winner'>;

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
function levelDePreferencia(preferencia: string | null | undefined): Level {
  if (preferencia === 'favor_de_candidata') return 'better';
  if (preferencia === 'favor_de_referencia') return 'worse';
  return 'same';
}

/** Preferencia de una métrica del modelo, o `null` si el motor no la estableció. */
function preferenciaDe(modelo: ModeloDePresentacion, clave: string): string | null {
  const m = modelo.metricas.find((mm) => mm.clave === clave);
  return m?.preferencia?.codigo ?? null;
}

/** Nombres visibles de cada grabación. Únicos para toda la aplicación. */
export { ANTES as NOMBRE_ANTES, DESPUES as NOMBRE_DESPUES };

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

/* ─────────────────────────── Componentes pequeños ─────────────────────────── */

/** Dos barras (la de antes y la nueva) con el mismo criterio, para ver quién gana de un vistazo. */
export function CompareMeter({
  icon,
  title,
  help,
  base,
  test,
  decimals,
  unit,
  level,
  footer,
  etiquetaBase,
  etiquetaTest,
  escalaAbsoluta,
  precisionMostrada,
}: {
  icon: ReactNode;
  title: string;
  help: string;
  base: number;
  test: number;
  decimals: number;
  unit: string;
  /**
   * `better`/`worse` solo si el motor estableció la preferencia de la métrica.
   * `same` es «sin preferencia establecida», y `descriptiva` es una métrica que el motor
   * no evalúa (estabilidad, frametime): no lleva chip de ninguna clase.
   */
  level: Level | 'descriptiva';
  footer: string;
  /** Cómo se llama cada grabación: «Prueba 1» o «Antes» en las antiguas. */
  etiquetaBase: string;
  etiquetaTest: string;
  /**
   * C3-19: máximo de la escala, para índices con un techo conocido (la estabilidad es
   * 0-100). Sin esto la barra se dibuja **relativa** a la mayor de las dos grabaciones:
   * 73 contra 62 salía al 100 % y al 85 %, y la misma cifra se veía más llena aquí que
   * en el historial. Las métricas sin techo (FPS medios) siguen relativas: ahí comparar
   * las dos barras entre sí es lo que se quiere leer.
   */
  escalaAbsoluta?: number;
  /**
   * C3-19b: decimales con los que se pinta la cifra del extremo. Por defecto, `decimals`.
   * La estabilidad mostraba «73 → 62» redondeando a entero mientras la diferencia se
   * calculaba con el valor real (−11,7): dos lecturas del mismo dato que no cuadraban.
   */
  precisionMostrada?: number;
}) {
  const dec = precisionMostrada ?? decimals;
  const max = escalaAbsoluta ?? Math.max(base, test, 0.0001);
  const pct = (v: number) => {
    // La barra mide la cifra **visible**, no el valor en bruto: si la etiqueta dice 73,2
    // la barra no puede quedar en 73,17 %.
    const visible = dec === decimals ? v : Number(v.toFixed(dec));
    return `${Math.max(4, Math.min(100, (visible / max) * 100))}%`;
  };
  const style = level === 'descriptiva' ? null : LEVEL_STYLE[level];

  return (
    <div className="p-4 rounded-xl bg-[var(--bg)] border border-[var(--border)]">
      <div className="flex items-center justify-between gap-2 mb-1">
        <h4 className="text-sm font-bold text-[var(--text)] flex items-center gap-2">
          {icon}
          {title}
        </h4>
        {/* Sin chip cuando la métrica no se evalúa: un «Igual» o un «Mejor» aquí sería
            un veredicto que el motor no ha dado. */}
        {style && (
          <span className={`text-xs font-bold px-2.5 py-1 rounded-md whitespace-nowrap ${style.chip}`}>
            {style.word}
          </span>
        )}
      </div>
      <p className="text-xs text-[var(--text-muted)] mb-4">{help}</p>

      <div className="space-y-3">
        <div>
          <div className="flex justify-between text-xs mb-1">
            <span className="font-semibold text-[#38bdf8]" title={etiquetaBase}>{etiquetaBase}</span>
            <span className="font-bold text-[var(--text)]">{base.toFixed(dec)}{unit}</span>
          </div>
          <div className="h-2.5 rounded-full bg-[var(--surface)] overflow-hidden">
            <div className="h-full rounded-full bg-[#38bdf8] transition-all duration-500" style={{ width: pct(base) }} />
          </div>
        </div>
        <div>
          <div className="flex justify-between text-xs mb-1">
            <span className="font-semibold text-[var(--caution)]" title={etiquetaTest}>{etiquetaTest}</span>
            <span className="font-bold text-[var(--text)]">{test.toFixed(dec)}{unit}</span>
          </div>
          <div className="h-2.5 rounded-full bg-[var(--surface)] overflow-hidden">
            <div className="h-full rounded-full bg-[var(--caution)] transition-all duration-500" style={{ width: pct(test) }} />
          </div>
        </div>
      </div>

      <p className="text-xs text-[var(--text-muted)] mt-3">{footer}</p>
    </div>
  );
}

/** Qué métrica del motor corresponde a cada fila de la tabla de detalle. */
const CLAVE_POR_FILA: Record<string, string> = {
  avg: 'avg_fps',
  ft: 'frame_time_avg',
  low1: 'fps_1_percent_low',
  low01: 'fps_0_1_percent_low',
  // `smooth` no está a propósito: la estabilidad no la evalúa el motor (C3-03/C3-08).
};

export function DetailsTable({
  rows,
  modelo,
  etiquetaBase = 'Antes',
  etiquetaTest = 'Después',
}: {
  rows: MetricRow[];
  /**
   * Modelo compartido. La tabla **no** decide «Mejor»/«Peor»: pinta la preferencia que el
   * motor estableció para cada métrica (C3-21). `row.gain` y `row.winner` se siguen
   * calculando para otras partes de la vista, pero aquí no deciden nada.
   */
  modelo: ModeloDePresentacion;
  etiquetaBase?: string;
  etiquetaTest?: string;
}) {
  const porClave = new Map(modelo.metricas.map((m) => [m.clave, m]));
  const groups: { id: Group; title: string }[] = [
    { id: 'speed', title: 'FPS medios' },
    { id: 'smooth', title: 'Estabilidad y peores momentos' },
  ];

  return (
    <div className="overflow-x-auto mt-3">
      <div className="min-w-[520px] space-y-4">
        <div className="grid grid-cols-[1.6fr_0.8fr_0.8fr_1.4fr] gap-3 px-4 text-xs font-semibold">
          <span className="text-[var(--text-dim)]">Medida</span>
          <span className="text-[#38bdf8] text-right">{etiquetaBase}</span>
          <span className="text-[var(--caution)] text-right">{etiquetaTest}</span>
          <span className="text-[var(--text-dim)] text-right">Resultado</span>
        </div>

        {groups.map((g) => (
          <div key={g.id} className="space-y-2">
            <p className="px-4 text-xs font-bold text-[var(--text-muted)]">{g.title}</p>
            {rows.filter((r) => r.group === g.id).map((r) => {
              const ev = porClave.get(CLAVE_POR_FILA[r.key] ?? '') ?? null;
              // C3-21: el chip sale de la preferencia de Rust, nunca del signo del cambio.
              // Sin preferencia —descriptiva, excluida o indistinta— no hay «Mejor» ni
              // «Peor»: la fila se muestra, pero no afirma dirección.
              const chip =
                ev?.estado === 'descriptiva' || ev == null || ev.estado === 'no_evaluada'
                  ? 'bg-border/40 text-[var(--text-muted)]'
                  : ev.estado === 'indistinta'
                  ? 'bg-border/40 text-[var(--text-muted)]'
                  : ev.preferencia?.codigo === 'favor_de_referencia'
                  ? 'bg-error/15 text-[var(--error)]'
                  : 'bg-compatible/15 text-[var(--compatible)]';
              const word =
                ev?.estado === 'descriptiva' || ev == null
                  ? 'Descriptiva'
                  : ev.estado === 'no_evaluada'
                  ? 'No evaluada'
                  : ev.estado === 'indistinta'
                  ? 'Sin cambio apreciable'
                  : ev.preferencia?.codigo === 'favor_de_referencia'
                  ? `Mejor ${etiquetaBase}`
                  : `Mejor ${etiquetaTest}`;

              return (
                <div
                  key={r.key}
                  className="grid grid-cols-[1.6fr_0.8fr_0.8fr_1.4fr] gap-3 items-center px-4 py-2.5 rounded-lg bg-[var(--bg)] border border-[var(--border)]"
                >
                  <div>
                    <p className="text-sm font-semibold text-[var(--text)]">{r.label}</p>
                    <p className="text-[11px] text-[var(--text-dim)]">{r.hint}</p>
                  </div>
                  {/*
                    C3-21: los valores van en el mismo tono. Antes se ponía en negrita el
                    lado «ganador», lo que destacaba una cifra a partir de un umbral
                    calculado en React. La preferencia ya está dicha en la columna de
                    resultado, con el dato que estableció Rust.
                  */}
                  <span className="text-right text-sm text-[var(--text-muted)]">
                    {formatearCifra(r.base, r.decimals)}{r.unit}
                  </span>
                  <span className="text-right text-sm text-[var(--text-muted)]">
                    {formatearCifra(r.test, r.decimals)}{r.unit}
                  </span>
                  <div className="flex justify-end">
                    <span className={`text-xs font-bold px-2 py-1 rounded-md whitespace-nowrap ${chip}`}>
                      {r.change > 0 ? '▲' : r.change < 0 ? '▼' : '='} {Math.abs(r.change).toFixed(1)}% · {word}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        ))}
      </div>
    </div>
  );
}

/**
 * Resumen de una comparación para mostrarlo fuera de esta pantalla.
 *
 * Ya no hay intérprete en TypeScript: el resumen **copia** el veredicto del modelo de
 * presentación, que lo toma de la evaluación de Rust. Los nombres de la unión de tipos se
 * mantienen para no tocar a sus consumidores.
 */
export type OverallWinner = 'antes' | 'despues' | 'empate' | 'depende';

export function summarizeComparison(comparacion: BenchmarkComparison): {
  winner: OverallWinner;
  title: string;
} {
  const modelo = presentarSinEvaluacion(comparacion);
  // Sin evaluación no hay ganadora: `depende` es la respuesta honesta, no un empate.
  // Este resumen se usa para comparaciones que aún no han pasado por el motor.
  return {
    winner: modelo.quienFavorece === 'candidata'
      ? 'despues'
      : modelo.quienFavorece === 'referencia'
      ? 'antes'
      : 'depende',
    title: tituloDeCabecera(modelo),
  };
}

/** Texto de la cabecera del modelo. Vive aquí porque es redacción, no metodología. */
export function tituloDeCabecera(m: ModeloDePresentacion, etiquetas?: ReturnType<typeof etiquetasDe>): string {
  const despues = etiquetas?.despues ?? 'la nueva';
  const antes = etiquetas?.antes ?? 'la anterior';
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
      return 'Solo descriptiva: las metodologías no son comparables';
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

/* ───────────────────── Tarjeta de resultado (se reutiliza en Mis pruebas) ───────────────────── */

export function ComparisonResultCard({
  evaluacion,
  comparison,
  onClose,
  closeLabel = 'Cerrar comparación',
  title = 'Resultado de la comparación',
  groupRows,
  children,
}: {
  /**
   * Evaluación calculada por Rust para esta comparación.
   *
   * **Obligatoria a propósito**: no hay una tarjeta de resultado sin evaluación. Si se
   * quisiera pintar una comparación histórica, se hace con el modelo de presentación de
   * una guardada, no aquí.
   */
  evaluacion: EvaluacionPersistida;
  comparison: BenchmarkComparison;
  onClose?: () => void;
  closeLabel?: string;
  title?: string;
  /**
   * Comparación de todas las grabaciones del juego. Es la que puede decir si la
   * diferencia de estas dos es real; la de una sola contra otra no puede.
   */
  groupRows?: GroupComparison[] | null;
  children?: ReactNode;
}) {
  const [showDetails, setShowDetails] = useState(false);

  // Único modelo de presentación: el mismo que usan «Mis pruebas» y el panel. No hay
  // aquí ninguna regla: estado, preferencia y margen vienen ya decididos por Rust.
  const etiquetas = etiquetasDe(comparison);
  const modelo = presentarEvaluacion(evaluacion, comparison, { origen: 'evaluada' });
  const rows = buildRows(comparison);

  const style = TONO_STYLE[modelo.tono];
  const VerdictIcon = style.Icon;

  const smoothRow = rows.find((rr) => rr.key === 'smooth')!;
  const avg = modelo.descriptivas.fpsAntes != null && modelo.descriptivas.fpsDespues != null
    ? { antes: modelo.descriptivas.fpsAntes, despues: modelo.descriptivas.fpsDespues, pct: modelo.descriptivas.diferenciaFpsPct }
    : null;

  // La estabilidad es **descriptiva**: se dice qué mide y qué no, nunca quién gana. Rust
  // no la evalúa, así que aquí no puede haber ni preferencia ni «mejor con».
  const estRef = modelo.descriptivas.estabilidad?.referencia ?? null;
  const estCand = modelo.descriptivas.estabilidad?.candidata ?? null;
  const smoothFooter =
    estRef == null || estCand == null
      ? 'No hay datos suficientes para describir la estabilidad.'
      // C3-19: el índice es un número con decimales de máquina; se enseña redondeado y
      // sin signo, porque no afirma una dirección. Redondear aquí no lo altera: el dato
      // guardado y el que usa el resto del modelo siguen intactos.
      : `Índice descriptivo (0-100): ${formatearCifra(estRef.indice, 0)} → ${formatearCifra(estCand.indice, 0)}. Mide qué parte de la velocidad media se mantiene en los peores momentos; no dice si el juego va lo bastante rápido ni si la diferencia es real.`;

  const margen = modelo.margenAplicado;
  const evidencia = estadoDeEvidencia(groupRows);
  const margenTexto = margen != null ? `${margen.toFixed(1)} %` : null;

  return (
    <article
      className="p-5 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl shadow-action/10"
    >
      <h3 className="text-base font-bold text-[var(--text)] mb-4">{title}</h3>

      {modelo.limitaciones.length > 0 && (
        <div className="mb-4 p-3 rounded-lg bg-[var(--caution-bg)] border border-caution/50 space-y-1.5">
          {modelo.limitaciones.map((l) => (
            <p key={l.codigo} className="text-xs text-[var(--caution)] font-semibold flex items-start gap-2">
              <AlertCircle className="w-4 h-4 shrink-0" />
              {textoDeEtiqueta(l)}
            </p>
          ))}
        </div>
      )}

      {/* Veredicto: una sola fuente, la evaluación de Rust. */}
      <div className={`p-5 rounded-xl border-2 mb-4 flex items-start gap-4 ${style.box}`}>
        <div className={`w-12 h-12 rounded-xl flex items-center justify-center shrink-0 ${style.iconBox}`}>
          <VerdictIcon className={`w-6 h-6 ${style.text}`} />
        </div>
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2 mb-1">
            <p className={`text-xl font-bold ${style.text}`}>{tituloDeCabecera(modelo, etiquetas)}</p>
            {modelo.confianza && (
              <span className="text-[11px] font-bold px-2 py-0.5 rounded-md bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)]">
                {textoDeEtiqueta(modelo.confianza)}
              </span>
            )}
          </div>

          {/* Cobertura: una evaluación parcial no es una victoria global, y se dice. */}
          {modelo.cobertura.parcial && (
            <p className="text-sm text-[var(--text)] mt-1">
              Se pudieron juzgar {modelo.cobertura.evaluadas} de {modelo.cobertura.totales}{' '}
              métricas. Lo que favorece a una prueba no convierte el resultado en una
              victoria: las demás no se pudieron decidir.
            </p>
          )}
          {/* C3-18: `evaluadas` incluye las indistintas a propósito (participaron), pero
              «con preferencia establecida» es otra cosa. Se dicen por separado para no
              afirmar una preferencia que el motor no emitió. */}
          {modelo.quienFavorece == null && modelo.cobertura.evaluadas > 0 && !modelo.cobertura.parcial && (
            <p className="text-sm text-[var(--text)] mt-1">
              {modelo.cobertura.conPreferencia > 0
                ? `${modelo.cobertura.conPreferencia} de ${modelo.cobertura.totales} métricas con preferencia establecida`
                : `${modelo.cobertura.totales} métricas evaluadas, ninguna con preferencia establecida`}
              {modelo.cobertura.indistintas > 0 &&
                ` (${modelo.cobertura.indistintas} indistinta${modelo.cobertura.indistintas === 1 ? '' : 's'}: la diferencia quedó dentro del margen)`}
              .
            </p>
          )}

          {/* C3-17: ruido estimado y margen aplicado son dos cifras distintas y se nombran
              por separado, cada una con lo que es. No son un intervalo de confianza ni una
              garantía de reproducibilidad: el ruido es una estimación de la variación entre
              mediciones, y el margen es lo que la evaluación exigió para afirmar un cambio. */}
          {(margenTexto || modelo.ruidoCombinado != null) && (
            <div className="mt-2 space-y-1">
              {modelo.ruidoCombinado != null && (
                <p className="text-xs text-[var(--text-muted)] flex items-start gap-1.5">
                  <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                  <span>
                    Ruido combinado estimado: <strong>±{formatearCifra(modelo.ruidoCombinado, 1)} %</strong>.
                    Es la variación esperada entre mediciones, no un intervalo de confianza.
                  </span>
                </p>
              )}
              {margenTexto && (
                <p className="text-xs text-[var(--text-muted)] flex items-start gap-1.5">
                  <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                  <span>
                    Margen aplicado por la evaluación: <strong>{margenTexto}</strong>. Por
                    debajo de esa diferencia no se afirma un cambio. Repite la prueba antes
                    de decidir.
                  </span>
                </p>
              )}
            </div>
          )}
          {/* C3-23: el aviso dice lo que el resultado permite decir. «Dentro del ruido»
              solo se afirma cuando el motor concluye `no_concluyente` con repeticiones; si
              lo que falta son grabaciones, se pide grabar, no se diagnostica el ruido. */}
          {evidencia.tipo === 'sin_repeticiones' && (
            <p className="text-xs font-semibold text-[var(--caution)] mt-2 flex items-start gap-1.5">
              <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
              <span>
                Faltan repeticiones para sostener este cambio: no hay suficientes
                grabaciones de cada configuración. Graba la misma escena varias veces antes
                y después.
              </span>
            </p>
          )}
          {evidencia.tipo === 'no_concluyente' && (
            <p className="text-xs font-semibold text-[var(--caution)] mt-2 flex items-start gap-1.5">
              <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
              <span>
                Con las repeticiones que tienes, el cambio entre las dos configuraciones no
                se distingue del ruido entre partidas.
              </span>
            </p>
          )}
        </div>
      </div>

      {/* FPS medios y estabilidad. El nivel de los FPS sale de la preferencia que
          estableció el motor; la estabilidad no tiene nivel porque no se evalúa. */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
        <CompareMeter
          icon={<Gauge className="w-4 h-4 text-[var(--action)]" />}
          title="FPS medios"
          help="Cuántas imágenes por segundo (FPS) muestra el juego."
          base={avg?.antes ?? 0}
          test={avg?.despues ?? 0}
          decimals={0}
          unit=" FPS"
          level={levelDePreferencia(preferenciaDe(modelo, 'avg_fps'))}
          etiquetaBase={etiquetas.antes}
          etiquetaTest={etiquetas.despues}
          footer={
            avg == null || avg.pct == null
              ? 'No hay FPS medios guardados.'
              : `${avg.despues - avg.antes >= 0 ? '+' : ''}${(avg.despues - avg.antes).toFixed(1)} FPS (${avg.pct >= 0 ? '+' : ''}${avg.pct.toFixed(1)} %)${margenTexto ? `, margen ${margenTexto}` : ''}.`
          }
        />
        <CompareMeter
          icon={<Activity className="w-4 h-4 text-[var(--action)]" />}
          title="Estabilidad de FPS"
          help="Índice propio de Thoriapp (0-100): qué parte de la velocidad media se mantiene en los peores momentos. Alto no significa que la velocidad sea suficiente."
          base={smoothRow.base}
          test={smoothRow.test}
          decimals={0}
          unit=""
          /* C3-19: índice con techo conocido, escala absoluta 0-100. Sin esto la barra se
             dibujaba relativa a la mayor de las dos grabaciones (73 → 100 %, 62 → 85 %). */
          escalaAbsoluta={100}
          /* C3-19b: un decimal en el extremo, para que la cifra visible y la diferencia
             (−11,7 puntos) hablen del mismo número. */
          precisionMostrada={1}
          /* Descriptiva: sin preferencia, sin chip de «mejor/peor», sin veredicto. */
          level="descriptiva"
          etiquetaBase={etiquetas.antes}
          etiquetaTest={etiquetas.despues}
          footer={smoothFooter}
        />
      </div>

      {/* Detalles técnicos */}
      <button
        type="button"
        onClick={() => setShowDetails((s) => !s)}
        aria-expanded={showDetails}
        className="w-full flex items-center justify-between px-4 py-2.5 rounded-lg text-sm font-semibold text-[var(--text-muted)] bg-[var(--bg)] border border-[var(--border)] hover:border-action/50 hover:text-[var(--text)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
      >
        Ver detalles técnicos
        <ChevronDown className={`w-4 h-4 transition-transform duration-200 ${showDetails ? 'rotate-180' : ''}`} />
      </button>
      {showDetails && (
        <DetailsTable
          rows={rows}
          modelo={modelo}
          etiquetaBase={etiquetas.antes}
          etiquetaTest={etiquetas.despues}
        />
      )}

      {children}

      {onClose && (
        <button
          type="button"
          onClick={onClose}
          className="w-full mt-4 px-4 py-2.5 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] hover:border-action/50 transition-all duration-200"
        >
          {closeLabel}
        </button>
      )}
    </article>
  );
}

/**
 * ¿El grupo dice que no hay diferencia demostrable?
 *
 * Sin datos de grupo (menos de dos grabaciones) no se avisa: no hay nada que
 * contradecir. Con datos, si ninguna métrica supera el ruido, el veredicto de una
 * sola comparación es una pista, no un resultado.
 */
/**
 * Qué se puede decir de la evidencia de grupo, sin inventar la causa.
 *
 * C3-23: tener repeticiones y no concluir **no** demuestra que la diferencia esté dentro
 * del ruido. Son tres situaciones distintas y el motor las separa con datos que ya emite:
 *
 *  - `sin_repeticiones`: no hay filas, o alguna métrica se quedó sin grabaciones por lado.
 *  - `no_concluyente`: hay repeticiones y ninguna métrica superó su margen. Eso es lo más
 *    parecido a «no se distingue del ruido», pero el veredicto del motor es
 *    `no_concluyente`, así que se dice **eso**, no una causa más fuerte.
 *  - `ninguna`: hay evidencia a favor o en contra.
 *
 * No se calcula ningún umbral aquí: solo se leen `verdict` y los recuentos de grabaciones.
 */
type EstadoDeEvidencia =
  | { tipo: 'sin_evidencia_que_mostrar' }
  | { tipo: 'sin_repeticiones' }
  | { tipo: 'no_concluyente' }
  | { tipo: 'hay_veredicto' };

function estadoDeEvidencia(rows?: GroupComparison[] | null): EstadoDeEvidencia {
  if (!rows || rows.length === 0) return { tipo: 'sin_evidencia_que_mostrar' };
  if (rows.some((r) => r.veredicto === 'mejora' || r.veredicto === 'empeora')) {
    return { tipo: 'hay_veredicto' };
  }
  // Ninguna métrica llegó a veredicto: ¿es por falta de repeticiones o por margen?
  // El umbral lo decide Rust (`datos_insuficientes`); aquí no se re-deriva.
  const sinRepeticiones = rows.some((r) => r.veredicto === 'datos_insuficientes');
  return sinRepeticiones ? { tipo: 'sin_repeticiones' } : { tipo: 'no_concluyente' };
}

// `sufijoOrigen` y `textoComando` viven en `lib/pruebaLabel` para compartirse con el
// tooltip de `PruebaN` y con «Mis pruebas» sin dependencias circulares.
export { sufijoOrigen, textoComando };

/* ─────────────────────────────── Vista principal ─────────────────────────────── */
export function BenchmarksView({
  currentAppid,
  currentGameName,
  currentLaunchCommand,
  currentProfileName,
  carpetaVigilada,
  onCarpetaVigiladaChange,
  hayJuegoAbierto = true,
  revisionMotor = null,
  cambiosSinGuardar = false,
  contextoDelJuegoAbierto = null,
  recogida = null,
  guardado = null,
}: BenchmarksViewProps) {
  const [logPath, setLogPath] = useState<string>(
    () => localStorage.getItem('mangohud_log_path') || carpetaVigilada || '/tmp/MangoHud'
  );
  const [notes, setNotes] = useState('');
  // Segundos iniciales que se descartan al analizar. Se recuerda entre sesiones.
  // Una sola lectura validada de la preferencia: la comparte la recogida automática.
  const [warmup, setWarmup] = useState<number>(() => leerWarmup(localStorage));
  const { toast, setToast } = useToast();
  const { confirmState, ask, close } = useConfirm();

  // Los hooks notifican con un toast propio de esta vista.
  const notify = (message: string) => setToast(message);

  // Copiar el comando desde el tooltip de «Prueba N» del historial. Recibe el comando ya
  // limpio (sin el prefijo «Steam:»), listo para pegar en Steam.
  const copiarComando = async (texto: string) => {
    try {
      await navigator.clipboard.writeText(texto);
      setToast('✓ Comando copiado');
    } catch {
      setToast('❌ No se pudo copiar');
    }
  };

  const {
    installed: mangohudInstalled,
    duration: logDuration,
    changeDuration,
    detectLogPath,
    restoreConfig,
  } = useMangoHud(notify);

  /**
   * Instancia propia, solo para cuando la vista se usa suelta (sus pruebas).
   *
   * Se llama **siempre**, no dentro de un condicional: saltarse un hook cuando llega el
   * guardado compartido rompería el orden de hooks entre renders. Pedir el estado y no
   * usarlo es barato; desordenar los hooks no.
   */
  const propio = useBenchmarksConContexto({
    currentAppid,
    currentGameName,
    currentLaunchCommand,
    hayJuegoAbierto,
    revisionMotor,
    cambiosSinGuardar,
    contextoDelJuegoAbierto,
    onNotify: notify,
  });

  const {
    benchmarks,
    analyzing,
    analyze,
    remove: deleteBenchmark,
    removeAll: deleteAllBenchmarks,
    removeAllForGame: deleteAllForGame,
    error: errorHistorial,
  } = guardado ?? propio;

  // Caché de shaders del juego para el diagnóstico del arranque (solo recorre discos).
  const shaderCache = useShaderCache(currentAppid);

  // La lista llega de Rust en orden de guardado (la más antigua primero). Aquí se
  // muestra al revés: lo más reciente arriba, que es lo que interesa al entrar.
  const shown: Benchmark[] = [...benchmarks].reverse();

  /**
   * Qué está enseñando esta vista, y por tanto qué alcance tienen sus textos y sus acciones.
   *
   * La pestaña general **no** es «el historial de un juego»: carga todos los juegos cuando no
   * hay ninguno abierto y se limita a uno cuando lo hay (`useBenchmarks` decide por
   * `currentAppid`). El encabezado y el botón de borrar
   * estaban escritos como si siempre fuera un solo juego, así que con ocho pruebas de dos
   * juegos la cabecera decía «Historial de este juego» y el borrado se anunciaba como «Las
   * pruebas de otros juegos no se tocan» mientras se ofrecía a borrar el archivo entero.
   *
   * Se deriva una sola vez y lo consumen el título, el borrado y su confirmación: si cada
   * sitio lo dedujera por su cuenta, volverían a discrepar.
   */
  const alcance =
    currentAppid || currentGameName
      ? { tipo: 'juego' as const, nombre: currentGameName ?? 'este juego' }
      : { tipo: 'general' as const, nombre: null };

  // Cuántos juegos distintos hay de verdad en lo que se enseña. Sirve para no afirmar
  // «todos los juegos» cuando en realidad solo hay uno guardado.
  const juegosEnPantalla = new Set(
    shown.map((b) => (b.appid ? `appid:${b.appid}` : `nombre:${b.game_name.trim().toLowerCase()}`))
  ).size;

  /**
   * Grabaciones de **un solo juego** para las comparaciones.
   *
   * Sin juego abierto la pestaña enseña el historial de todos los juegos, y ahí `shown[0]`
   * y `shown[1]` podían ser de juegos distintos: peor aún, la del selector de grupos. Rust
   * rechaza esas parejas (`mismo_juego`), pero ofrecer una selección que solo puede acabar
   * en error es una trampa.
   *
   * El grupo lo **decide Rust** (`benchmarks_del_mismo_juego`), no esta vista: deducirlo
   * aquí sería una segunda política de identidad y, además, más estricta que la del
   * backend, así que escondería grabaciones válidas. Con juego abierto el historial ya
   * viene filtrado y el grupo es él mismo.
   */
  // Grupo por juego pedido a Rust. Sin juego abierto el historial mezcla juegos; con juego
  // abierto ya viene filtrado y no hace falta preguntar.
  const [grupoDelJuego, setGrupoDelJuego] = useState<Benchmark[]>([]);

  // Juegos del historial, agrupados por Rust con la **misma** regla de identidad que el
  // resto del módulo. Sin juego abierto el historial mezcla juegos y hay que poder elegir
  // uno; deducir aquí los grupos sería una segunda política de identidad.
  const [juegos, setJuegos] = useState<JuegoDelHistorial[]>([]);

  useEffect(() => {
    if (currentAppid || currentGameName) {
      setGrupoDelJuego([]);
      setJuegos([]);
      return;
    }
    let vigente = true;
    // Las dos consultas son la misma pregunta a Rust («¿qué juegos hay?») vista de dos
    // formas. Si la agrupación falla, ambas caen al historial completo: el selector de
    // grupos sigue validando la identidad al comparar, así que no se mezclan juegos.
    Promise.all([
      api.benchmarksDelMismoJuego(benchmarks).catch(() => [] as Benchmark[]),
      api.juegosDelHistorial(benchmarks).catch(() => [] as JuegoDelHistorial[]),
    ]).then(([grupo, lista]) => {
      if (!vigente) return;
      setGrupoDelJuego(grupo);
      setJuegos(lista);
    });
    return () => {
      vigente = false;
    };
  }, [benchmarks, currentAppid, currentGameName]);

  // Juego elegido a mano en la tarjeta de comparación. `null` = el que propone el backend
  // (el de actividad más reciente). Se identifica por AppID **y** etiqueta: un AppID 0 no
  // basta para distinguir dos juegos que solo constan por nombre.
  const [juegoElegido, setJuegoElegido] = useState<string | null>(null);
  const claveJuego = (j: { appid: number; etiqueta: string }) => `${j.appid}\u0000${j.etiqueta}`;

  const juegoSeleccionado =
    (juegos.length
      ? (juegos.find((j) => claveJuego(j) === juegoElegido) ?? juegos[0])
      : null) || null;

  const delMismoJuego = juegoSeleccionado
    ? juegoSeleccionado.benchmarks
    : grupoDelJuego.length
      ? grupoDelJuego
      : shown;

  // Se compara siempre la más reciente contra la siguiente más antigua **del mismo juego**.
  const antesId = delMismoJuego[1]?.id;
  const despuesId = delMismoJuego[0]?.id;

  const {
    comparison,
    evaluacion,
    confirmacion: confirmacionComparacion,
    isSaved: isCurrentSaved,
    saving: savingComparison,
    save: saveCurrentComparison,
    clear: clearComparison,
    guardadoPerdido: guardadoPerdidoComparacion,
  } = useComparison(antesId, despuesId, notify);

  // Regla única de «se puede guardar»: vive en el hook, no se reimplementa aquí.
  const sePuedeGuardar = puedeGuardar({
    confirmacion: confirmacionComparacion,
    isSaved: isCurrentSaved,
    saving: savingComparison,
    guardadoPerdido: guardadoPerdidoComparacion,
  });

  // La comparación de dos grabaciones es una pista; el grupo dice si es real. La
  // selección es explícita: la pantalla no reparte el historial por su cuenta.
  // Identidad resuelta por Rust para lo que se está mostrando. Misma fuente que la ficha
  // del juego (`identidadesDelHistorial`), para que las dos superficies no puedan discrepar.
  //
  // Si la consulta falla o llega vacía, el mapa queda vacío y **nada** resulta comparable:
  // no se asume autorización por defecto.
  const [identidades, setIdentidades] = useState<Record<string, IdentidadParaFicha>>({});
  useEffect(() => {
    let vigente = true;
    // Se vacía **antes** de pedir las nuevas: si no, el mapa del juego anterior autorizaba
    // comparaciones del actual mientras su respuesta estaba en vuelo.
    setIdentidades({});
    if (benchmarks.length === 0) return;
    api
      .identidadesDelHistorial(benchmarks)
      .then((r) => {
        if (vigente) setIdentidades(r ?? {});
      })
      .catch(() => {
        if (vigente) setIdentidades({});
      });
    // Al cambiar de juego o de historial esta limpieza descarta la respuesta anterior: una
    // identidad del juego anterior no puede autorizar nada del actual.
    return () => {
      vigente = false;
    };
  }, [benchmarks]);

  const seleccionDeGrupos = useSeleccionDeGrupos(benchmarks, identidades);
  const groupRows =
    seleccionDeGrupos.estado.tipo === 'resultado'
      ? seleccionDeGrupos.estado.filas
      : null;
  // Estado global del conjunto, decidido en Rust. Sin él la tarjeta no pinta veredicto.
  const evaluacionDeGrupo =
    seleccionDeGrupos.estado.tipo === 'resultado'
      ? seleccionDeGrupos.estado.evaluacion
      : null;

  /**
   * Recogida automática.
   *
   * Aquí **no** vive el vigilante: es global y lo gobierna `App` (ver
   * `useRecogidaAutomatica`). Antes se montaba en esta vista, así que cambiar de pantalla lo
   * apagaba y con él se perdían los reintentos. Esta vista solo muestra el estado
   * **confirmado por Rust** y pide los cambios; no mantiene su propia idea de si está
   * activo, porque tener dos fuentes es exactamente lo que producía que la interfaz dijera
   * «activado» mientras la recogida estaba apagada.
   */
  const autoRecoger = recogida?.activo ?? false;
  const ultimaRecogida = recogida?.ultima ?? null;
  const checking = recogida?.checking ?? false;
  /**
   * La recogida está suspendida por un problema del registro.
   *
   * **No** depende de `activo`: cuando el registro no se puede leer, Rust devuelve
   * `activo:false` con el motivo en `suspendida`. Atar la suspensión a `activo` fue el
   * defecto de esta ronda: la vista caía en el texto de desactivación y ocultaba el aviso.
   */
  const suspendidaPorRegistro = recogida?.suspendida ?? null;
  const recogidaSuspendida = suspendidaPorRegistro !== null;
  const carpetaConfirmada = recogida?.carpetaConfirmada ?? null;
  /**
   * La carpeta está elegida pero Rust todavía no la confirmó, y no hay suspensión.
   *
   * No se anuncia vigilancia hasta que Rust confirma: decir «vigilando» sobre una carpeta
   * que aún se está comprobando sería prometer algo que no consta.
   */
  const confirmandoCarpeta = !recogidaSuspendida && !!carpetaVigilada && carpetaConfirmada === null;
  /** Vigilancia efectiva: lo único que permite decir «Vigilando la carpeta». */
  const vigilandoDeVerdad =
    !recogidaSuspendida && !confirmandoCarpeta && autoRecoger && carpetaConfirmada !== null;

  /**
   * Instantánea del comando configurado, tomada en el momento de la acción.
   *
   * El valor se toma **aquí**, no dentro del guardado: entre pulsar «analizar» y que el
   * backend escriba pasan segundos, y en ese hueco el usuario puede cambiar el perfil.
   *
   * `command` va tal cual (solo se recortan los extremos). No se tokeniza, no se
   * reordena y no se quitan `mangohud` ni los wrappers: es el texto que el usuario tiene
   * configurado, y reconstruirlo cambiaría la historia de la prueba.
   */
  const capturarSetup = (): RecordedSetup => ({
    command: (currentLaunchCommand || '').trim(),
    profileName: currentProfileName || undefined,
    expectedSeconds: logDuration ?? undefined,
    at: new Date().toISOString(),
    // Con qué juego se capturó. Es lo que permite descartar esta foto si la grabación que
    // aparece es de otro juego: sin esta identidad, la captura de la ficha A se atribuía a
    // una grabación B (C.1.B, auditoría externa).
    appid: currentAppid || undefined,
    gameName: currentGameName || undefined,
  });

  /**
   * Enciende o apaga la recogida. Rust persiste la preferencia y establece la referencia de
   * la carpeta antes de devolver, así que aquí no hay nada que sembrar ni que recordar.
   */
  const toggleAutoRecoger = (next: boolean) => {
    void recogida?.configurar(next);
  };

  /**
   * Cambiar la ruta **manual** (el CSV o carpeta que se analiza a mano) no toca la carpeta
   * vigilada: son dos cosas distintas y se configuran por separado. Antes esta función
   * propagaba la ruta a `App`, así que elegir un CSV para analizarlo cambiaba en silencio la
   * carpeta de la recogida automática.
   */
  const handleLogPathChange = (newPath: string) => {
    setLogPath(newPath);
    localStorage.setItem('mangohud_log_path', newPath);
  };

  const analyzeLog = async () => {
    // También el guardado manual necesita la instantánea: antes se pasaba `undefined` y
    // se caía al comando "actual" en el momento de guardar, que no es el de la grabación.
    const resultado = await analyze(logPath, notes, warmup, capturarSetup());
    // Las notas se limpian solo si de verdad se guardó. Ante duplicada, fuera de retención
    // o fallo técnico se conservan: el texto describe la grabación que el usuario sigue
    // teniendo delante. El desenlace ya lo cuenta `useBenchmarks`; aquí no se duplica.
    if (resultado?.estado === 'guardada') {
      setNotes('');
    }
  };

  const changeWarmup = (seconds: number) => {
    setWarmup(seconds);
    localStorage.setItem(WARMUP_STORAGE_KEY, String(seconds));
  };

  // Confirmaciones propias de la app (en vez de confirm() nativo, que bloquea la ventana)
  const askDeleteAll = () =>
    ask({
      title: 'Borrar el historial',
      // El alcance de la confirmación tiene que ser el mismo que el de la vista. Antes decía
      // siempre «de este juego… los demás no se tocan», también cuando la vista enseñaba
      // varios juegos y el botón borraba **todo**.
      //
      // C.1.D.1.A: el borrado de benchmarks ya **no** toca las comparaciones guardadas, así
      // que la confirmación lo dice. Antes «todas las pruebas guardadas» se leía como si
      // también se fueran los informes de «Mis pruebas», que es justo lo que ya no ocurre.
      //
      // El borrado por juego **conserva** las grabaciones de identidad pendiente
      // (`juego_borrable_en_bloque` exige pertenencia acreditada), así que su confirmación
      // no puede contar todo lo que se ve: decía «las N grabaciones» y el motor borraba
      // menos. `mensajeBorradoPorJuego` describe el criterio real sin inventar cantidades.
      message:
        alcance.tipo === 'juego'
          ? mensajeBorradoPorJuego(alcance.nombre ?? 'este juego', shown, identidades)
          : `Se eliminarán las ${shown.length} grabaciones de ${juegosEnPantalla === 1 ? '1 juego' : `los ${juegosEnPantalla} juegos`} del historial. Se borrarán todas las pruebas guardadas de esos juegos. Las comparaciones que hayas guardado en «Mis pruebas» se conservan. Esta acción no se puede deshacer.`,
      confirmLabel: 'Borrar historial',
      // **Alcance real del borrado.** Antes llamaba siempre a `deleteAllBenchmarks`, que vacía
      // el archivo entero. Desde la ficha de un juego eso se llevaba por delante las pruebas
      // de todos los demás, justo lo contrario de lo que la confirmación prometía.
      onConfirm: alcance.tipo === 'juego' ? deleteAllForGame : deleteAllBenchmarks,
    });

  const askDeleteBenchmark = (id: string) =>
    ask({
      title: 'Eliminar esta grabación',
      message: 'Se eliminará esta grabación del historial. Esta acción no se puede deshacer.',
      confirmLabel: 'Eliminar',
      onConfirm: () => deleteBenchmark(id),
    });

  const durationIsPreset = DURATION_OPTIONS.some((o) => o.seconds === logDuration);
  const durationHint =
    logDuration === null
      ? 'Leyendo tu configuración…'
      : logDuration === 0
      ? 'Ahora no hay límite: tendrás que pulsar Shift + F2 otra vez para parar la grabación.'
      : durationIsPreset
      ? `Dentro del juego pulsa Shift + F2 para empezar. La grabación se detiene sola a los ${fmtDuration(logDuration)}.`
      : `Ahora cada grabación dura ${fmtDuration(logDuration)}. Elige una opción para cambiarlo.`;

  return (
    <div className="space-y-6">
      {/* Toast */}
      {toast && (
        <div
          role="status"
          className="fixed bottom-6 right-6 z-50 px-5 py-3 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl shadow-action/20 text-sm font-semibold text-white"
        >
          {toast}
        </div>
      )}

      {/* Aviso: sin MangoHud no hay nada que grabar */}
      {mangohudInstalled === false && (
        <article className="p-5 rounded-xl bg-[var(--caution-bg)] border-2 border-[var(--caution)]">
          <div className="flex items-start gap-3">
            <AlertCircle className="w-6 h-6 text-[var(--caution)] shrink-0 mt-0.5" />
            <div className="flex-1">
              <h3 className="text-base font-bold text-[var(--caution)] mb-2">
                MangoHud no está instalado
              </h3>
              <p className="text-sm text-[var(--text)] mb-3">
                MangoHud es necesario para grabar logs de rendimiento y analizar el impacto de los parámetros de optimización.
              </p>
              <div className="space-y-2 text-sm text-[var(--text-muted)]">
                <p className="font-semibold">Cómo instalar MangoHud:</p>
                <div className="bg-[var(--bg)] p-3 rounded-lg font-mono text-xs">
                  <p className="text-[var(--text-dim)]"># Ubuntu/Debian/Pop!_OS</p>
                  <p className="text-[var(--compatible)]">sudo apt install mangohud</p>
                  <p className="text-[var(--text-dim)] mt-2"># Fedora</p>
                  <p className="text-[var(--compatible)]">sudo dnf install mangohud</p>
                  <p className="text-[var(--text-dim)] mt-2"># Arch/Manjaro</p>
                  <p className="text-[var(--compatible)]">sudo pacman -S mangohud</p>
                </div>
                <div className="flex flex-wrap items-center gap-x-4 gap-y-1 pt-1">
                  <HelpLink url={MANGOHUD_URL}>Documentación oficial</HelpLink>
                  <HelpLink url={MANGOHUD_WIKI_URL}>Guía paso a paso (Arch Wiki)</HelpLink>
                </div>
              </div>
            </div>
          </div>
        </article>
      )}

      {/* Grabar y analizar */}
      <article className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
        <div className="mb-4">
          <h3 className="text-base font-bold text-[var(--text)] flex items-center gap-2">
            <Upload className="w-5 h-5 text-[var(--action)]" />
            Grabar y analizar
          </h3>
          <p className="text-sm text-[var(--text-muted)] mt-1">
            Graba con <kbd className="px-1.5 py-0.5 rounded bg-[var(--bg)] border border-[var(--border)] text-[11px] font-semibold text-[var(--text)]">Shift + F2</kbd> dentro del juego y analiza el resultado aquí.
          </p>
          <div className="mt-2 p-2.5 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
            <p className="text-xs text-[var(--text-muted)] flex items-start gap-1.5">
              <Info className="w-3.5 h-3.5 shrink-0 mt-0.5 text-[var(--action)]" />
              <span>
                La grabación la hace <strong className="text-[var(--text)]">MangoHud</strong>, no esta app: tienes que
                tenerlo instalado y activo en el juego. Sin él, Shift + F2 no hace nada.
              </span>
            </p>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1 mt-2 pl-5">
              <HelpLink url={MANGOHUD_URL}>Cómo instalar MangoHud</HelpLink>
              <HelpLink url={MANGOHUD_WIKI_URL}>Guía de MangoHud (Arch Wiki)</HelpLink>
            </div>
          </div>
        </div>

        <div className="space-y-4">
          {/* Duración de la grabación */}
          <div className="p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
            <div className="flex items-center gap-2 mb-3">
              <Timer className="w-4 h-4 text-[var(--action)]" />
              <p className="text-sm font-bold text-[var(--text)]">¿Cuánto debe durar cada grabación?</p>
            </div>

            <div className="grid grid-cols-2 sm:grid-cols-4 gap-2" role="radiogroup" aria-label="Duración de la grabación">
              {DURATION_OPTIONS.map((opt) => {
                const active = logDuration === opt.seconds;
                return (
                  <button
                    key={opt.seconds}
                    type="button"
                    role="radio"
                    aria-checked={active}
                    onClick={() => changeDuration(opt.seconds)}
                    className={`px-3 py-2.5 rounded-lg border-2 text-center transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] ${
                      active
                        ? 'border-[var(--action)] bg-action/15'
                        : 'border-[var(--border)] hover:border-action/50'
                    }`}
                  >
                    <span className={`block text-sm font-bold ${active ? 'text-[var(--text)]' : 'text-[var(--text-muted)]'}`}>
                      {opt.label}
                    </span>
                    <span className={`block text-[11px] ${opt.seconds === 60 ? 'text-[var(--action)] font-semibold' : 'text-[var(--text-dim)]'}`}>
                      {opt.note}
                    </span>
                  </button>
                );
              })}
            </div>

            <p className="text-xs text-[var(--text-muted)] mt-3 flex items-start gap-1.5">
              <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
              <span>
                {durationHint} Más tiempo da resultados más fiables. Si cambias esto con el juego abierto y no se aplica, reinícialo.
              </span>
            </p>

            {/* Deshacer: la copia .thoriapp.bak se crea antes de cada cambio, pero
                hasta ahora no había forma de restaurarla desde aquí. */}
            <button
              type="button"
              onClick={restoreConfig}
              title="Vuelve al MangoHud.conf que había antes de que Thoriapp lo modificara"
              className="mt-3 text-xs text-[var(--text-muted)] hover:text-[var(--action)] underline underline-offset-2 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] rounded"
            >
              Deshacer mis cambios en MangoHud.conf
            </button>
          </div>

          {/* Calentamiento: se descarta el arranque de la grabación */}
          <div className="p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
            <div className="flex items-center gap-2 mb-3">
              <Clock className="w-4 h-4 text-[var(--action)]" />
              <p className="text-sm font-bold text-[var(--text)]">¿Cuánto arranque descartar?</p>
            </div>

            <div className="grid grid-cols-2 sm:grid-cols-4 gap-2" role="radiogroup" aria-label="Segundos iniciales que se descartan">
              {WARMUP_OPTIONS.map((opt) => {
                const active = warmup === opt.seconds;
                return (
                  <button
                    key={opt.seconds}
                    type="button"
                    role="radio"
                    aria-checked={active}
                    onClick={() => changeWarmup(opt.seconds)}
                    className={`px-3 py-2.5 rounded-lg border-2 text-center transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] ${
                      active
                        ? 'border-[var(--action)] bg-action/15'
                        : 'border-[var(--border)] hover:border-action/50'
                    }`}
                  >
                    <span className={`block text-sm font-bold ${active ? 'text-[var(--text)]' : 'text-[var(--text-muted)]'}`}>
                      {opt.label}
                    </span>
                    <span className={`block text-[11px] ${opt.seconds === DEFAULT_WARMUP ? 'text-[var(--action)] font-semibold' : 'text-[var(--text-dim)]'}`}>
                      {opt.note}
                    </span>
                  </button>
                );
              })}
            </div>

            <p className="text-xs text-[var(--text-muted)] mt-3 flex items-start gap-1.5">
              <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
              <span>
                Al empezar a grabar, el juego todavía carga el nivel y compila shaders: esos segundos hunden los
                «peores momentos» sin que el juego vaya peor de verdad. Se descartan los primeros segundos de
                cada grabación (si la grabación es muy corta, se analiza entera para no quedarte sin datos).
              </span>
            </p>
          </div>

          <div>
            <div className="flex items-center justify-between mb-1">
              <label className="text-xs font-semibold text-[var(--text-muted)]">
                Ruta del log de MangoHud
              </label>
              <button
                onClick={async () => {
                  const detectedPath = await detectLogPath();
                  if (detectedPath) {
                    handleLogPathChange(detectedPath);
                    setToast('✓ Ruta detectada automáticamente');
                  }
                }}
                className="text-xs text-[var(--action)] hover:text-[var(--action-hover)] flex items-center gap-1 transition-colors"
              >
                <Search className="w-3 h-3" />
                Detectar automáticamente
              </button>
            </div>
            <input
              type="text"
              value={logPath}
              onChange={(e) => handleLogPathChange(e.target.value)}
              placeholder="/home/user/.local/share/goverlay/logs"
              className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] focus:outline-none focus:border-[var(--action)] transition-colors"
            />
          </div>

          <div>
            <div className="flex items-center justify-between mb-1">
              <label className="text-xs font-semibold text-[var(--text-muted)]">
                Carpeta vigilada (recogida automática)
              </label>
              <button
                onClick={async () => {
                  const detectada = await detectLogPath();
                  if (detectada) {
                    onCarpetaVigiladaChange?.(detectada);
                    setToast('✓ Carpeta vigilada detectada automáticamente');
                  }
                }}
                className="text-xs text-[var(--action)] hover:text-[var(--action-hover)] flex items-center gap-1 transition-colors"
              >
                <Search className="w-3 h-3" />
                Detectar
              </button>
            </div>
            <input
              type="text"
              value={carpetaVigilada ?? ''}
              onChange={(e) => onCarpetaVigiladaChange?.(e.target.value)}
              placeholder="/home/user/.local/share/goverlay/logs"
              className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] focus:outline-none focus:border-[var(--action)] transition-colors"
            />
            <p className="text-[11px] text-[var(--text-muted)] mt-1">
              Es independiente de la ruta de arriba: ahí eliges qué analizar a mano, aquí qué
              carpeta se mira sola.
            </p>
          </div>

          <div>
            <label className="text-xs font-semibold text-[var(--text-muted)] mb-1 block">
              Notas (opcional)
            </label>
            <input
              type="text"
              value={notes}
              onChange={(e) => setNotes(e.target.value)}
              placeholder="Ej: Con game-performance activado"
              className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] focus:outline-none focus:border-[var(--action)] transition-colors"
            />
          </div>

          <button
            onClick={analyzeLog}
            disabled={analyzing}
            className="w-full px-4 py-2.5 rounded-lg text-sm font-semibold bg-[var(--action)] text-white hover:bg-[var(--action-hover)] transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center justify-center gap-2 shadow-lg shadow-action/20 hover:shadow-xl hover:shadow-action/30"
          >
            {analyzing ? (
              <>
                <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                Analizando...
              </>
            ) : (
              <>
                <FileText className="w-4 h-4" />
                Analizar y guardar benchmark
              </>
            )}
          </button>
        </div>

        {/* Guardado automático: grabar con Shift+F2 y no volver a tocar nada */}
        <div className="mt-4 pt-4 border-t border-[var(--border)]">
          <div className="flex items-start justify-between gap-4">
            <div className="min-w-0">
              <p className="text-sm font-semibold text-[var(--text)]">
                Guardar las grabaciones automáticamente
              </p>
              <p
                data-testid="explicacion-recogida"
                className="text-xs text-[var(--text-muted)] mt-1 leading-relaxed"
              >
                {/* Sin rutas: la carpeta vigilada se ve en su propio campo, y el CSV del
                    análisis manual en el suyo. Interpolar aquí una ruta fue el defecto de
                    las capturas de CachyOS: se enseñaba la manual aunque se vigilara otra. */}
                Graba con <strong>Shift + F2</strong> dentro del juego. Cuando esta opción
                está activa, Thoriapp recoge las grabaciones al finalizar. No arranca
                grabaciones por su cuenta ni modifica tu configuración de MangoHud.
              </p>
            </div>
            <Toggle
              checked={autoRecoger}
              onChange={toggleAutoRecoger}
              label="Guardar las grabaciones automáticamente"
            />
          </div>

          {/* Sin juego abierto, el guardado automático no puede registrar el comando: se
              dice aquí, antes de grabar, en vez de descubrirlo en el historial. */}
          {/* Sin juego abierto, el guardado automático no puede registrar el comando: se
              se dice aquí, antes de grabar, en vez de descubrirlo en el historial.
              Solo cuando la vigilancia es **efectiva**: con la recogida suspendida o sin
              confirmar, este aviso prometería un guardado que no va a ocurrir. */}
          {vigilandoDeVerdad && !hayJuegoAbierto && (
            <div className="mt-3 p-3 rounded-lg bg-[var(--caution-bg)] border border-caution/40">
              <p className="text-xs text-[var(--caution)] font-semibold">
                No hay ningún juego abierto.
              </p>
              <p className="text-[11px] text-[var(--text-muted)] mt-1 leading-relaxed">
                Puedes grabar y se guardará la prueba, pero quedará sin comando registrado:
                Thoriapp no sabe qué ajustes había puestos. Abre el juego en la Biblioteca
                antes de grabar si quieres que la comparación sepa qué cambió.
              </p>
            </div>
          )}

          {/* Prioridad de presentación: 1) suspendida (sea cual sea `activo`), 2) carpeta o
              referencia pendiente, 3) vigilancia efectiva, 4) desactivada voluntaria. */}
          {recogidaSuspendida ? (
            /* Suspendida: **no** se mira `activo`. Con el registro ilegible Rust devuelve
               `activo:false` y el motivo aquí; atarlo a `activo` mostraba «Desactivado»
               mientras la recogida estaba detenida para proteger el registro (R11). */
            <div
              role="status"
              className="mt-3 p-3 rounded-lg bg-[var(--caution-bg)] border border-caution/40"
            >
              <p className="flex items-center gap-2 text-xs font-semibold text-[var(--caution)]">
                <AlertTriangle className="w-4 h-4 shrink-0" />
                Recogida automática suspendida
              </p>
              <p className="text-[11px] text-[var(--text-muted)] mt-1 leading-relaxed break-words">
                {suspendidaPorRegistro}
              </p>
              <p className="text-[11px] text-[var(--text-muted)] mt-1 leading-relaxed">
                Puedes seguir guardando grabaciones manualmente.
              </p>
            </div>
          ) : confirmandoCarpeta ? (
            <div className="mt-3 flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <span className="w-2 h-2 rounded-full shrink-0 bg-[var(--action)] animate-pulse" aria-hidden="true" />
              <span className="min-w-0">Comprobando la carpeta vigilada…</span>
            </div>
          ) : vigilandoDeVerdad ? (
            <div className="mt-3 flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <span
                className={`w-2 h-2 rounded-full shrink-0 ${
                  checking ? 'bg-[var(--action)] animate-pulse' : 'bg-[var(--compatible)]'
                }`}
                aria-hidden="true"
              />
              <span className="min-w-0">
                {checking ? 'Buscando grabaciones nuevas…' : 'Vigilando la carpeta'}
                {ultimaRecogida && <> · última guardada: <strong className="text-[var(--text)]">{ultimaRecogida}</strong></>}
              </span>
            </div>
          ) : autoRecoger ? (
            /* Activa, pero Rust aún no confirmó esta carpeta: no se promete vigilancia. */
            <div className="mt-3 flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <span className="w-2 h-2 rounded-full shrink-0 bg-[var(--action)] animate-pulse" aria-hidden="true" />
              <span className="min-w-0">Preparando la recogida…</span>
            </div>
          ) : (
            <p className="mt-3 text-[11px] text-[var(--text-dim)] leading-relaxed">
              Desactivado: las grabaciones se guardan solo cuando pulsas el botón de arriba.
            </p>
          )}
        </div>
      </article>

      {/* Subfase 5.1: si el historial no se pudo leer, se dice. Sin esto la lista
          simplemente no aparecía y parecía que no había grabaciones. */}
      {errorHistorial && (
        <article
          role="alert"
          className="p-4 rounded-xl bg-[var(--caution-bg)] border border-caution/50"
        >
          <p className="flex items-center gap-2 text-sm font-semibold text-[var(--caution)] mb-1">
            <AlertTriangle className="w-4 h-4" />
            No se pudo leer el historial de benchmarks
          </p>
          <p className="text-xs text-[var(--text-muted)] leading-relaxed break-words">
            {errorHistorial}
          </p>
        </article>
      )}

      {/* Diagnóstico del arranque: shaders compilándose al principio */}
      {shown.length > 0 && (
        <ShaderStutterCard benchmark={shown[0]} cache={shaderCache} loadingCache={shaderCache === null && !!currentAppid} />
      )}

      {/* Clasificación: con varias grabaciones, decir cuál gana de un vistazo */}

      {/* Configuración histórica de la prueba más reciente (subfase 5.2). Plegada por
          defecto; se despliega para auditar con qué se hizo. */}
      {shown.length > 0 && (
        <InstantaneaCard bench={shown[0]} onCopy={copiarComando} />
      )}

      {/* Lista de Benchmarks */}
      {shown.length > 0 && (
        <article className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
          <div className="flex items-center justify-between mb-4">
            <h3 className="text-base font-bold text-[var(--text)] flex items-center gap-2">
              <BarChart3 className="w-5 h-5 text-[var(--action)]" />
              {alcance.tipo === 'juego' ? 'Historial de este juego' : 'Historial de todos los juegos'}
              <span className="text-xs font-normal text-[var(--text-muted)] bg-[var(--bg)] px-2 py-0.5 rounded-full">
                {shown.length}
              </span>
            </h3>
            <button
              onClick={askDeleteAll}
              className="px-3 py-1.5 rounded-lg text-xs font-semibold bg-error/10 text-[var(--error)] border border-error/30 hover:bg-error/20 hover:border-error/50 hover:scale-105 transition-all duration-200 flex items-center gap-1.5 group"
              title={
                alcance.tipo === 'juego'
                  ? `Borrar todo el historial de ${alcance.nombre}`
                  : 'Borrar el historial de todos los juegos'
              }
            >
              <Trash2 className="w-3.5 h-3.5 group-hover:rotate-12 transition-transform" />
              {alcance.tipo === 'juego' ? 'Borrar historial' : 'Borrar todo el historial'}
            </button>
          </div>

          <div className="space-y-3 max-h-[500px] overflow-y-auto pr-1">
            {shown.map((bench, idx) => {
              // idx 0 = la grabación más reciente, y es contra la que se compara.
              const isLatest = idx === 0;
              const score = smoothScore(bench);
              // `duration_seconds` vale 0 cuando no hay reloj fiable: ese cero no es «dura 0 s».
              const isShort = duraMenosDe(bench, SHORT_SECONDS);

              return (
                <div
                  key={bench.id}
                  className={`p-4 rounded-xl bg-[var(--bg)] border-2 transition-all duration-200 ${
                    isLatest
                      ? 'border-[#38bdf8] shadow-lg shadow-[#38bdf8]/10'
                      : 'border-[var(--border)]'
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex-1 min-w-0">
                      {/* Identidad de la grabación: «Prueba N», con su comando consultable
                          al pasar el ratón, al llegar con el teclado o al pulsar. El
                          comando no se pinta siempre: ocupa dos líneas y ensucia la lista. */}
                      <div className="mb-3 flex items-center gap-2">
                        <PruebaN
                          bench={bench}
                          onCopy={copiarComando}
                          className="text-sm font-bold text-[var(--text)]"
                        />
                        {isLatest && (
                          <span className="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-bold text-white bg-[#38bdf8]">
                            Más reciente
                          </span>
                        )}
                      </div>

                      {/* Nombre del juego */}
                      <div className="flex items-center gap-2 mb-2">
                        <Gamepad2 className="w-4 h-4 text-[var(--action)]" />
                        <h4 className="text-base font-bold text-[var(--text)] truncate">
                          {bench.game_name || 'Desconocido'}
                        </h4>
                      </div>

                      <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-[var(--text-muted)] mb-4">
                        <Clock className="w-3.5 h-3.5" />
                        <span>{formatTimestamp(bench.timestamp)}</span>
                        <span>•</span>
                        <span>Duró {textoDeDuracion(bench, fmtDuration)}</span>
                        {bench.warmup_seconds != null && bench.warmup_seconds > 0 && (
                          <>
                            <span>•</span>
                            <span
                              className="flex items-center gap-1"
                              title="Se descartaron los primeros segundos (carga y compilación inicial de shaders)"
                            >
                              <Clock className="w-3.5 h-3.5" />
                              sin los primeros {Math.round(bench.warmup_seconds)} s
                            </span>
                          </>
                        )}
                        {bench.noise_percent != null && (
                          <span
                            className="font-semibold text-[var(--text-dim)]"
                            title="Cuánto puede moverse el FPS promedio solo por variación natural dentro de esta grabación"
                          >
                            • ruido {marginLabel(bench.noise_percent)}
                          </span>
                        )}
                        {isShort && (
                          <span className="flex items-center gap-1 text-[var(--caution)] font-semibold" title="Con grabaciones cortas el resultado puede variar">
                            <AlertCircle className="w-3.5 h-3.5" />
                            Grabación corta
                          </span>
                        )}
                        {bench.notes && (
                          <>
                            <span>•</span>
                            <span className="italic truncate max-w-[200px]">{bench.notes}</span>
                          </>
                        )}
                      </div>

                      {/* Resumen simple */}
                      <div className="grid grid-cols-3 gap-3">
                        <div className="bg-[var(--surface)] rounded-lg p-3 border border-[var(--border)]" title="FPS promedio">
                          <div className="text-xs text-[var(--text-muted)] mb-1 font-medium">Velocidad</div>
                          <div className="text-2xl font-bold text-[var(--text)]">
                            {bench.avg_fps.toFixed(0)}
                            <span className="text-xs font-medium text-[var(--text-muted)] ml-1">FPS</span>
                          </div>
                        </div>

                        <div
                          className="bg-[var(--surface)] rounded-lg p-3 border border-[var(--border)]"
                          title="Qué tan parejo va el juego. Cuanto más alto, menos tirones."
                        >
                          {/* C3-08: es un índice 0-100, no un porcentaje de nada. */}
                          <div className="text-xs text-[var(--text-muted)] mb-1 font-medium">Estabilidad</div>
                          <div className="text-2xl font-bold text-[var(--text)]">{formatearCifra(score, 0)}<span className="text-sm font-normal text-[var(--text-dim)]">/100</span></div>
                          <div className="h-1.5 rounded-full bg-[var(--bg)] overflow-hidden mt-1.5">
                            <div className="h-full rounded-full bg-[var(--action)]" style={{ width: `${score}%` }} />
                          </div>
                          <div className="text-[11px] text-[var(--text-muted)] mt-1">{smoothLabel(score)}</div>
                        </div>

                        <div
                          className="bg-[var(--surface)] rounded-lg p-3 border border-[var(--border)]"
                          title="1% Low: tus FPS en el 1% de momentos más lentos"
                        >
                          <div className="text-xs text-[var(--text-muted)] mb-1 font-medium">Peores momentos</div>
                          <div className="text-2xl font-bold text-[var(--text)]">
                            {bench.fps_1_percent_low.toFixed(0)}
                            <span className="text-xs font-medium text-[var(--text-muted)] ml-1">FPS</span>
                          </div>
                        </div>
                      </div>
                    </div>

                    <button
                      onClick={() => askDeleteBenchmark(bench.id)}
                      className="p-2 rounded-lg text-[var(--error)] hover:bg-error/10 hover:scale-110 transition-all duration-200"
                      title="Eliminar benchmark"
                      aria-label="Eliminar benchmark"
                    >
                      <Trash2 className="w-4 h-4" />
                    </button>
                  </div>
                </div>
              );
            })}
          </div>

          <p className="text-xs text-[var(--text-dim)] mt-3">
            Velocidad = FPS promedio. Estabilidad = índice de 0 a 100 sobre cuánto se mantiene la velocidad media en los peores momentos (más alto, menos tirones); es descriptivo y no decide si un juego es mejor. Peores momentos = tus FPS en el 1% más lento.
          </p>

          {shown.length === 1 && (
            <div className="mt-4 p-3 rounded-lg bg-[#38bdf8]/10 border border-[#38bdf8]/30">
              <p className="text-xs text-[var(--text)]">
                <strong className="text-[#38bdf8]">Punto de partida guardado.</strong> Cambia una sola cosa en el juego, graba otra vez
                y pulsa <strong className="text-[var(--action)]">Analizar y guardar</strong>: la nueva grabación se guardará
                en el historial y se comparará sola con esta.
              </p>
            </div>
          )}
        </article>
      )}

      {/* ¿La diferencia es real? La selección de grupos es explícita: el usuario marca
          referencia y candidata, y sin selección en los dos lados no se compara nada. */}
      {delMismoJuego.length >= 2 && (
        <SelectorDeGrupos
          benchmarks={delMismoJuego}
          resultado={seleccionDeGrupos}
          identidades={identidades}
          descripcion="Marca qué pruebas son la referencia y cuáles la candidata. La app no divide el historial por su cuenta."
          juegos={
            juegos.length > 1
              ? juegos.map((j) => ({
                  clave: `${j.appid}\u0000${j.etiqueta}`,
                  etiqueta: j.etiqueta,
                  grabaciones: j.benchmarks.length,
                }))
              : undefined
          }
          juegoElegido={juegoSeleccionado ? claveJuego(juegoSeleccionado) : undefined}
          onElegirJuego={(clave) => {
            if (clave === juegoElegido) return;
            // Cambiar de juego invalida todo lo anterior: la selección, el resultado y
            // los errores pertenecían a las grabaciones del juego anterior.
            seleccionDeGrupos.limpiar();
            setJuegoElegido(clave);
          }}
        />
      )}
      {groupRows &&
        groupRows.some((r) => r.referencia.validas + r.candidata.validas > 0) && (
        <GroupComparisonCard rows={groupRows} evaluacion={evaluacionDeGrupo} />
      )}

      {/* Resultado de la comparación. Se pinta **con** su evaluación: si no hay
          evaluación vigente no hay comparación, así que no existe una tarjeta sin
          veredicto del motor. */}
      {comparison && evaluacion && (
        <ComparisonResultCard
          evaluacion={evaluacion}
          comparison={comparison}
          groupRows={groupRows}
          onClose={clearComparison}
        >
          {/* Con el resultado del guardado en duda no se ofrece repetir: podría chocar
              con el duplicado y el usuario no sabría cuál de los dos estados es el real. */}
          {guardadoPerdidoComparacion?.tipo === 'desconocido' && (
            <p className="w-full mt-4 p-3 rounded-lg text-xs font-semibold bg-[var(--caution-bg)] border border-caution/50 text-[var(--caution)] flex items-start gap-2">
              <AlertCircle className="w-4 h-4 shrink-0" />
              No se pudo confirmar si esta comparación se guardó. Abre «Mis pruebas» antes
              de intentarlo otra vez: si está, ya no hace falta.
            </p>
          )}
          {/* Hay una guardada de este par, pero no consta que sea este intento: se dice lo
              que se sabe y no se presenta como resultado confirmado. */}
          {guardadoPerdidoComparacion?.tipo === 'par_existente' && (
            <p className="w-full mt-4 p-3 rounded-lg text-xs font-semibold bg-[var(--caution-bg)] border border-caution/50 text-[var(--caution)] flex items-start gap-2">
              <AlertCircle className="w-4 h-4 shrink-0" />
              Ya hay una comparación guardada de estas dos pruebas, pero no se pudo
              confirmar si es la de este intento. Ábrela en «Mis pruebas» para ver qué
              quedó registrado.
            </p>
          )}
          <button
            type="button"
            onClick={saveCurrentComparison}
            disabled={!sePuedeGuardar || isCurrentSaved}
            className={`w-full mt-4 px-4 py-3 rounded-lg text-sm font-semibold transition-all duration-200 flex items-center justify-center gap-2 ${
              isCurrentSaved
                ? 'bg-compatible/10 text-[var(--compatible)] border border-compatible/40 cursor-default'
                : 'bg-[var(--action)] text-white hover:bg-[var(--action-hover)] shadow-lg shadow-action/20 disabled:opacity-50 disabled:cursor-not-allowed'
            }`}
          >
            {isCurrentSaved ? (
              <>
                <Check className="w-4 h-4" />
                Guardada en Mis pruebas
              </>
            ) : (
              <>
                <Save className="w-4 h-4" />
                {savingComparison ? 'Guardando…' : 'Guardar en Mis pruebas'}
              </>
            )}
          </button>
        </ComparisonResultCard>
      )}

      {/* Guía rápida */}
      <article className="p-6 rounded-xl bg-gradient-to-br from-[var(--surface)] to-[var(--bg)] border-2 border-[var(--border)]">
        <div className="flex items-center gap-3 mb-5">
          <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-[var(--action)] to-[var(--caution)] flex items-center justify-center">
            <Zap className="w-5 h-5 text-white" />
          </div>
          <div>
            <h3 className="text-lg font-bold text-[var(--text)]">Guía rápida de benchmarks</h3>
            <p className="text-xs text-[var(--text-muted)]">Mide si un cambio mejora tu juego, en 3 pasos</p>
          </div>
        </div>

        {/* Explicación del historial */}
        <div className="mb-6 p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
          <h4 className="text-sm font-bold text-[var(--text)] mb-1">¿Cómo funciona el historial?</h4>
          <p className="text-xs text-[var(--text-muted)] mb-3">
            No tienes que elegir nada: cada grabación se guarda sola y se compara con la anterior.
          </p>
          <div className="grid grid-cols-2 gap-3">
            <div className="p-3 rounded-lg bg-[var(--surface)] border-2 border-[#38bdf8]/30">
              <div className="flex items-center gap-2 mb-2">
                <span className="w-5 h-5 rounded-full bg-[#38bdf8] text-[10px] font-bold text-white flex items-center justify-center">1</span>
                <span className="text-sm font-bold text-[#38bdf8]">La más reciente</span>
              </div>
              <p className="text-xs text-[var(--text-muted)]">
                La última que grabaste. Se compara sola con la de antes, así ves al momento si el cambio sirvió.
              </p>
            </div>
            <div className="p-3 rounded-lg bg-[var(--surface)] border-2 border-[var(--border)]">
              <div className="flex items-center gap-2 mb-2">
                <span className="w-5 h-5 rounded-full bg-[var(--text-muted)] text-[10px] font-bold text-white flex items-center justify-center">10</span>
                <span className="text-sm font-bold text-[var(--text)]">Las 10 últimas</span>
              </div>
              <p className="text-xs text-[var(--text-muted)]">
                Guardamos las <strong className="text-[var(--text)]">10 últimas</strong> de cada juego. La número 11 borra la más antigua: no tienes que limpiar nada.
              </p>
            </div>
          </div>
        </div>

        {/* Pasos */}
        <div className="space-y-4">
          <div className="flex gap-4 p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)] hover:border-action/50 transition-colors">
            <div className="w-10 h-10 rounded-full bg-gradient-to-br from-[var(--action)] to-[var(--action-hover)] flex items-center justify-center text-sm font-bold text-white shrink-0 shadow-lg shadow-action/20">
              1
            </div>
            <div className="flex-1">
              <p className="font-bold text-[var(--text)] mb-1">Graba cómo va tu juego, sin cambios</p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                Arriba, elige cuánto debe durar la grabación (lo ideal es 1 minuto). En el juego pulsa <kbd className="px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border)] text-[var(--text)] font-mono text-[10px]">Shift + F2</kbd> y
                juega siempre por la misma zona. Cuando termine, pulsa <strong className="text-[var(--action)]">Analizar y guardar</strong>.
                Esa grabación queda guardada sola como <strong className="text-[#38bdf8]">punto de partida</strong>.
              </p>
            </div>
          </div>

          <div className="flex gap-4 p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)] hover:border-action/50 transition-colors">
            <div className="w-10 h-10 rounded-full bg-gradient-to-br from-[var(--action)] to-[var(--action-hover)] flex items-center justify-center text-sm font-bold text-white shrink-0 shadow-lg shadow-action/20">
              2
            </div>
            <div className="flex-1">
              <p className="font-bold text-[var(--text)] mb-1">Cambia una sola cosa y graba otra vez</p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                Activa un parámetro (por ejemplo <code className="px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border)] text-[var(--text)] font-mono text-[10px]">game-performance</code>)
                y repite la grabación en el mismo sitio y con la misma duración. Pulsa <strong className="text-[var(--action)]">Analizar y guardar</strong>:
                queda guardada en el historial de este juego.
              </p>
            </div>
          </div>

          <div className="flex gap-4 p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)] hover:border-action/50 transition-colors">
            <div className="w-10 h-10 rounded-full bg-gradient-to-br from-[var(--action)] to-[var(--action-hover)] flex items-center justify-center text-sm font-bold text-white shrink-0 shadow-lg shadow-action/20">
              3
            </div>
            <div className="flex-1">
              <p className="font-bold text-[var(--text)] mb-1">Mira el resultado</p>
              <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                La comparación aparece sola, sin pulsar nada más. Verás qué cambió entre las
                dos grabaciones y qué se puede afirmar con ellas: no todo cambio medido basta
                para concluir que una configuración es mejor.
              </p>
              <div className="mt-2 p-2 rounded bg-caution/10 border border-caution/30">
                <p className="text-[11px] text-[var(--caution)] font-semibold">
                  💡 Mira también la estabilidad: un juego con más FPS pero con tirones se siente peor. Es un dato descriptivo, no un veredicto.
                </p>
              </div>
            </div>
          </div>
        </div>

        {/* Qué pasa si grabo más veces */}
        <div className="mt-4 p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
          <h4 className="text-sm font-bold text-[var(--text)] mb-2">¿Y si grabo muchas veces?</h4>
          <ul className="space-y-1.5 text-xs text-[var(--text-muted)] leading-relaxed list-disc pl-4">
            <li>
              Cada grabación se guarda sola. Se comparan siempre las <strong className="text-[var(--text)]">dos últimas</strong>, así que
              no necesitas anotar nada a mano.
            </li>
            <li>
              De cada juego se conservan las <strong className="text-[var(--text)]">10 grabaciones más recientes</strong>. Al grabar la
              número 11 se borra la más antigua de ese juego, sin tocar los demás.
            </li>
            <li>
              Si quieres empezar una serie limpia, pulsa <strong className="text-[var(--text)]">Borrar historial</strong>. Los otros juegos no se tocan.
            </li>
            <li>
              Para comparar, Thoriapp enfrenta las <strong className="text-[var(--text)]">dos últimas grabaciones</strong> del juego. Elegir a mano otras dos todavía no está disponible; el historial de <strong className="text-[var(--text)]">Mis pruebas</strong> sirve para consultar las anteriores.
            </li>
          </ul>
        </div>

        {/* Ejemplo */}
        <div className="mt-6 p-4 rounded-lg bg-gradient-to-r from-[#38bdf8]/10 to-caution/10 border border-[var(--border)]">
          <h4 className="text-sm font-bold text-[var(--text)] mb-3">Ejemplo práctico</h4>
          <div className="space-y-2 text-xs text-[var(--text-muted)]">
            <div className="flex items-center gap-2">
              <span className="text-[var(--compatible)] font-bold">✓</span>
              <span>Grabación 1: Palworld sin optimizar → 60 FPS → queda como <strong className="text-[#38bdf8]">punto de partida</strong></span>
            </div>
            <div className="flex items-center gap-2">
              <span className="text-[var(--compatible)] font-bold">✓</span>
              <span>Activa <code className="px-1 py-0.5 rounded bg-[var(--surface)] border border-[var(--border)] font-mono text-[10px]">game-performance</code></span>
            </div>
            <div className="flex items-center gap-2">
              <span className="text-[var(--compatible)] font-bold">✓</span>
              <span>Grabación 2: Palworld con game-performance → 70 FPS → se guarda en el historial</span>
            </div>
            <div className="flex items-center gap-2">
              <span className="text-[var(--compatible)] font-bold">✓</span>
              {/* G: «más FPS + estabilidad mantenida = gana» no es la regla de Rust. Una
                  comparación puede ser mixta, parcial o quedar dentro del margen; cuál de
                  las dos rinde mejor lo decide la evaluación, y a veces no lo decide. */}
              <span>La comparación aparece sola → <strong className="text-[var(--compatible)]">+16.7 % de FPS</strong>; si esa diferencia supera el margen y el resto de métricas acompañan, la evaluación dirá que una grabación rinde mejor. Si no, lo dirá como mixto, parcial o dentro del margen.</span>
            </div>
          </div>
        </div>
      </article>

      {/* Cuadro de confirmación (estilo de la app, no el nativo) */}
      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}
    </div>
  );
}
