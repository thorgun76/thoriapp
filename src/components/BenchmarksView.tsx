import { useCallback, useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import type {
  RecordedSetup,
  Benchmark,
  BenchmarkComparison,
  JuegoDelHistorial,
  IdentidadParaFicha,
} from '../lib/types';
import { api } from '../lib/api';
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
import { DetalleGrabacion } from './DetalleGrabacion';
import { useComparison, puedeGuardar } from '../hooks/useComparison';
import { useConfirm, useToast } from '../hooks/useConfirm';
import { ConfirmDialog } from './ConfirmDialog';
import { fmtDuration, formatTimestamp } from '../lib/format';
import { marginLabel } from '../lib/noise';
import { duraMenosDe, textoDeDuracion } from '../lib/duracion';
import { ANTES, DESPUES } from '../lib/etiquetas';
import {
  formatearCifra,
  presentarSinEvaluacion,
  type ModeloDePresentacion,
} from '../lib/presentacionEvaluacion';
import { GroupComparisonCard } from './GroupComparisonCard';
import { SelectorDeGrupos } from './SelectorDeGrupos';
import { useComparacionUnificada } from '../hooks/useComparacionUnificada';
import {
  LEVEL_STYLE,
  smoothScore,
  tituloDeCabecera,
  type Group,
  type Level,
  type MetricRow,
} from './comparisonRows';
import { ComparisonResultCard } from './ComparisonResultCard';

// [C.1.D.2] Reexportados: la extracción es mecánica y sus consumidores no cambian.
export { ComparisonResultCard };
export { tituloDeCabecera };
export { TONO_STYLE, buildRows, type MetricRow } from './comparisonRows';

import { Toggle } from './Toggle';
import { openExternal } from '../lib/links';
import { desplazar, desplazamientoDe } from '../lib/desplazamiento';
import { etiquetaPrueba, sufijoOrigen, textoComando } from '../lib/pruebaLabel';
import { mensajeBorradoPorJuego } from '../lib/borradoPorJuego';
import { PruebaN } from './PruebaN';
import { InstantaneaCard } from './InstantaneaCard';
import {
  Upload, Trash2, BarChart3, AlertCircle, Zap, FileText, Search, Eye,
  Clock, Gamepad2, Timer, Info, Save, Check, ExternalLink, AlertTriangle,
  /* [F13] Indicador de despliegue del detalle técnico. */
  ChevronRight,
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
  solicitudRaiz?: number;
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
     * [T5] Detalle técnico de la suspensión, para diagnóstico.
     *
     * Es información **secundaria**: se enseña en un desplegable bajo la explicación, nunca
     * como el motivo principal. Ausente cuando no hay suspensión o cuando Rust no lo envía.
     */
    detalle?: string | null;
    /**
     * [T5] `true` si el registro se leyó y su contenido no es válido; `false` si no se pudo
     * leer. Lo decide Rust; aquí solo se redacta.
     */
    corrupto?: boolean | null;
    /**
     * Carpeta cuya vigilancia **Rust confirmó**, o `null` si aún no hay confirmación.
     *
     * Distinta de `carpetaVigilada`, que es la que el usuario tiene elegida (y que puede
     * estar todavía confirmándose). Solo con esta se anuncia vigilancia efectiva.
     */
    carpetaConfirmada?: string | null;
    /**
     * [F8] Hay una consulta a Rust **sin respuesta** para la carpeta vigente.
     *
     * Es la única fuente que distingue «aún preguntando» de «ya contestó, y contestó que no
     * hay referencia vigente»: en los dos casos `carpetaConfirmada` es `null`. Lo calcula el
     * hook (`!!folder && estado === null`); esta vista no lo reimplementa.
     */
    confirmando?: boolean;
    /**
     * [F8.B] Motivo del **fallo** de la consulta de estado vigente, o `null` si la última
     * consulta de esta carpeta no falló.
     *
     * Distinto de `confirmando`: un fallo no es una espera. Lo aporta el hook, que ahora
     * representa el ciclo de vida de la consulta (`pendiente` / `resuelta` / `fallida`) en
     * vez de deducir «pendiente» de la ausencia de estado. Además permite un aviso que
     * permanece, en lugar de depender del toast, que se desvanece.
     */
    falloDeConsulta?: string | null;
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



/** Nombres visibles de cada grabación. Únicos para toda la aplicación. */
export { ANTES as NOMBRE_ANTES, DESPUES as NOMBRE_DESPUES };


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
  /**
   * [6.4.D] Las dos barras de una tarjeta llevan **la misma estructura interna** para que
   * referencia y candidata se comparen de un vistazo: rótulo de la prueba, cifra grande
   * alineada a la derecha y, debajo, su barra sobre el mismo carril. Antes el rótulo y la
   * cifra compartían una línea de 12 px y la cifra no destacaba.
   *
   * La escala no cambia: sigue siendo `escalaAbsoluta` cuando existe y relativa a la mayor
   * de las dos cuando no. Solo se ha movido el marcado, no el cálculo.
   */
  const pct = (v: number) => {
    // La barra mide la cifra **visible**, no el valor en bruto: si la etiqueta dice 73,2
    // la barra no puede quedar en 73,17 %.
    const visible = dec === decimals ? v : Number(v.toFixed(dec));
    return `${Math.max(4, Math.min(100, (visible / max) * 100))}%`;
  };
  const style = level === 'descriptiva' ? null : LEVEL_STYLE[level];

  /**
   * [6.4.D · D.1] Una fila del medidor: rótulo de la prueba, barra y cifra, siempre igual.
   *
   * La estructura de las dos filas es idéntica y cada una ocupa una pista de altura fija
   * en la rejilla del medidor. Eso es lo que alinea de verdad las barras entre tarjetas:
   * `items-stretch` y `h-full` igualaban la **altura total**, pero si una ayuda o un pie
   * medían distinto, la primera barra arrancaba a otra altura y las dos cifras no se podían
   * leer en la misma línea.
   */
  const Fila = ({
    etiqueta,
    valor,
    color,
    ancho,
  }: {
    etiqueta: string;
    valor: number;
    color: string;
    ancho: string;
  }) => (
    <div className="min-w-0">
      <div className="flex items-baseline justify-between gap-3">
        <span className="text-[12px] font-semibold truncate text-[var(--text-muted)]" title={etiqueta}>
          {etiqueta}
        </span>
        {/* `tabular-nums` porque las dos cifras se leen en columna: con cifras
            proporcionales, «122,6» y «98,7» no alinean sus dígitos. */}
        <span className="text-[26px] font-bold tabular-nums leading-none text-[var(--text)] shrink-0">
          {valor.toFixed(dec)}
          <span className="ml-1 text-[12px] font-medium text-[var(--text-muted)]">{unit}</span>
        </span>
      </div>
      {/* Carril sobre el fondo de la tarjeta, no sobre `--surface`: así la barra se
          despega del panel y el extremo se lee aunque el valor sea bajo. */}
      <div className="mt-2 h-2.5 rounded-full bg-[var(--bg)] overflow-hidden">
        <div
          className="h-full rounded-full"
          style={{ width: ancho, backgroundColor: color }}
        />
      </div>
    </div>
  );

  return (
    <div className="h-full flex flex-col p-4 rounded-xl bg-[var(--bg)] border border-[var(--border)]">
      {/* Cabecera con altura mínima reservada, no recortada: el texto de ayuda se lee
          entero (aquí no se trunca nada) y el chip del veredicto cabe siempre. */}
      <div className="flex flex-col">
        <div className="flex items-start justify-between gap-2">
          <h4 className="text-sm font-bold text-[var(--text)] flex items-center gap-2">
            {icon}
            {title}
          </h4>
          {/* Sin chip cuando la métrica no se evalúa: un «Igual» o un «Mejor» aquí sería
              un veredicto que el motor no ha dado. */}
          {style && (
            <span className={`text-[11px] font-bold px-2 py-0.5 rounded-md whitespace-nowrap ${style.chip}`}>
              {style.word}
            </span>
          )}
        </div>
        <p className="mt-1 text-[12px] text-[var(--text-muted)] leading-snug">{help}</p>
      </div>

      {/* Los dos medidores comparten pistas fijas: la barra de referencia de esta tarjeta
          cae a la misma altura que la de la tarjeta vecina, y la de candidata también. */}
      <div className="mt-auto space-y-3.5">
        <Fila
          etiqueta={etiquetaBase}
          valor={base}
          color="var(--serie-referencia)"
          ancho={pct(base)}
        />
        <Fila
          etiqueta={etiquetaTest}
          valor={test}
          color="var(--serie-candidata)"
          ancho={pct(test)}
        />
      </div>

      {/* Pie de altura fija reservada, para que un texto más largo no descuadre el bloque
          de barras respecto de la tarjeta de al lado. */}
      <div className="mt-3 min-h-[2.5rem] border-t border-[var(--border)] pt-2">
        <p className="text-[12px] text-[var(--text-muted)] leading-snug">{footer}</p>
      </div>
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
        {/* [6.4.D] Cinco columnas con la «Dirección» separada de la «Preferencia».
            Antes eran cuatro y el cambio y el resultado compartían la última celda
            (» ▲ 3,2 % · Mejor candidata»), de modo que la cifra y el juicio se leían
            como un solo dato. Ahora la dirección tiene su columna y el resultado la suya. */}
        <div className="grid grid-cols-[1.5fr_0.75fr_0.75fr_0.75fr_1.15fr] gap-3 px-4 pb-2 border-b border-[var(--border)] text-[11px] font-semibold uppercase tracking-wide">
          <span className="text-[var(--text-dim)]">Medida</span>
          <span className="text-right" style={{ color: 'var(--serie-referencia)' }}>
            {etiquetaBase}
          </span>
          <span className="text-right" style={{ color: 'var(--serie-candidata)' }}>
            {etiquetaTest}
          </span>
          {/* [6.4.D · UX-02] La columna se llama «Cambio observado» y lleva una
              aclaración explícita: el color describe la dirección del número, no una
              mejora demostrada. El juicio vive en «Resultado», que sale de Rust. */}
          <span className="text-right text-[var(--text-dim)] whitespace-nowrap">
            Cambio observado
            <span
              className="mt-0.5 block text-[10px] font-normal normal-case tracking-normal text-[var(--text-muted)]"
              title="El color indica la dirección del cambio observado, no una mejora o empeoramiento demostrado"
            >
              dirección, no mejora
            </span>
          </span>
          <span className="text-right text-[var(--text-dim)]">Resultado</span>
        </div>

        {groups.map((g) => (
          <div key={g.id} className="space-y-1">
            <p className="px-4 pt-1 text-[11px] font-bold uppercase tracking-wide text-[var(--text-muted)]">
              {g.title}
            </p>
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
              /*
               * [6.4.D · UX-02] Dirección **observada** de esta fila, para el color.
               *
               * - `favorable`   — el número se movió hacia donde la métrica quiere ir.
               * - `desfavorable`— se movió en contra.
               * - `neutro`      — sin cambio, sin orientación acreditada o sin datos.
               *
               * `r.change` es el % del número y `r.higherIsBetter` su orientación; ambos
               * ya existen. No hay aquí ningún umbral, preferencia ni catálogo nuevo: es la
               * misma pareja con la que `comparisonRows.ts` calculó `gain`.
               */
              const cambioObservado =
                !Number.isFinite(r.change) ||
                r.change === 0 ||
                typeof r.higherIsBetter !== 'boolean'
                  ? 'neutro'
                  : (r.change > 0) === r.higherIsBetter
                    ? 'favorable'
                    : 'desfavorable';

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
                  className="grid grid-cols-[1.5fr_0.75fr_0.75fr_0.75fr_1.15fr] gap-3 items-center px-4 py-2.5 rounded-lg bg-[var(--bg)] border border-[var(--border)]"
                >
                  <div className="min-w-0">
                    <p className="text-sm font-semibold text-[var(--text)]">{r.label}</p>
                    <p className="text-[11px] text-[var(--text-dim)]">{r.hint}</p>
                  </div>
                  {/*
                    C3-21: los valores van en el mismo tono. Antes se ponía en negrita el
                    lado «ganador», lo que destacaba una cifra a partir de un umbral
                    calculado en React. La preferencia ya está dicha en la columna de
                    resultado, con el dato que estableció Rust.

                    [6.4.D] Las dos columnas se identifican con el color de su serie, no
                    con un color de resultado: son la misma prueba en todas las filas.
                  */}
                  <span className="text-right text-sm tabular-nums text-[var(--text-muted)]">
                    {formatearCifra(r.base, r.decimals)}{r.unit}
                  </span>
                  <span className="text-right text-sm tabular-nums text-[var(--text-muted)]">
                    {formatearCifra(r.test, r.decimals)}{r.unit}
                  </span>
                  {/*
                    Dirección: un hecho medido. La flecha y el signo informan del sentido, y
                    el color **descriptivo** refuerza la misma información sin añadir un
                    juicio.

                    [6.4.D · UX-02] El tono sale de `r.higherIsBetter`, la orientación que
                    ya declara `comparisonRows.ts` para cada métrica —la misma que decidió el
                    ganador— y **no** del signo bruto: bajar el frametime, el jitter o el peor
                    fotograma es bajar el número y aun así va en la dirección favorable.

                    No se toca la columna «Resultado»: su chip sigue saliendo de
                    `preferencia` (Rust). Un cambio favorable en el número no acredita una
                    mejora, y por eso aquí no se escribe «mejor» en ninguna parte.
                  */}
                  <span
                    className={`text-right text-sm font-semibold tabular-nums ${
                      cambioObservado === 'favorable'
                        ? 'text-[var(--cambio-favorable)]'
                        : cambioObservado === 'desfavorable'
                          ? 'text-[var(--cambio-desfavorable)]'
                          : 'text-[var(--text)]'
                    }`}
                    data-testid={`cambio-${r.key}`}
                    data-cambio-direccion={cambioObservado}
                  >
                    {r.change > 0 ? '▲' : r.change < 0 ? '▼' : '='}{' '}
                    {Math.abs(r.change).toFixed(1)}%
                  </span>
                  <div className="flex justify-end">
                    <span className={`text-[11px] font-bold px-2 py-1 rounded-md whitespace-nowrap ${chip}`}>
                      {word}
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

/**
 * ¿La evidencia de grupo corresponde **exactamente** al par individual presentado?
 *
 * [C.1.D.2 · D7] La comparación de grupo tiene una referencia y una candidata; la
 * individual, un lado «antes» y un lado «después». Mostrar la evidencia de grupo como si
 * describiera el par individual solo es legítimo cuando **coinciden uno a uno y en el mismo
 * sentido**. Comprobar la pertenencia como conjunto hacía que un par invertido —o con los
 * mismos dos miembros en otro orden— presentara una evidencia que no le corresponde.
 *
 * Es una comprobación de correspondencia, no de estadística: no decide nada sobre las
 * métricas, solo si esa evidencia es la de este par.
 */
export function evidenciaCorrespondeAlPar(
  referencia: readonly string[],
  candidata: readonly string[],
  antesId: string | null,
  despuesId: string | null
): boolean {
  if (antesId == null || despuesId == null) return false;
  if (referencia.length !== 1 || candidata.length !== 1) return false;
  return referencia[0] === antesId && candidata[0] === despuesId;
}


// `sufijoOrigen` y `textoComando` viven en `lib/pruebaLabel` para compartirse con el
// tooltip de `PruebaN` y con «Comparaciones» sin dependencias circulares.
export { sufijoOrigen, textoComando };

/* ─────────────────────────────── Vista principal ─────────────────────────────── */
export function BenchmarksView({
  solicitudRaiz = 0,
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

  // La comparación individual se declara más abajo, cuando ya se conoce la identidad
  // resuelta por Rust: sin ella no se puede saber qué grabaciones son elegibles.

  // La comparación de dos grabaciones es una pista; el grupo dice si es real. La
  // selección es explícita: la pantalla no reparte el historial por su cuenta.
  // Identidad resuelta por Rust para lo que se está mostrando. Misma fuente que la ficha
  // del juego (`identidadesDelHistorial`), para que las dos superficies no puedan discrepar.
  //
  // [C.1.D.2 · R4] Además del mapa se guarda el **estado de la consulta**. Antes, empezar y
  // fallar dejaban el mapa vacío sin más, así que «no hay ficha» significaba
  // indefinidamente «recarga pendiente» y una consulta fallida se presentaba como una
  // consulta en curso. Los tres estados se distinguen:
  //
  //  - `pendiente`: hay consulta en vuelo. No se concede acreditación y no se afirma pérdida.
  //  - `resuelta`: Rust contestó. Lo que falte en el mapa es una **respuesta**, no una espera.
  //  - `fallida`: la consulta falló. **No** concede acreditación y **no** destruye por sí
  //    sola una selección anterior: solo impide iniciar o guardar.
  const [identidades, setIdentidades] = useState<Record<string, IdentidadParaFicha>>({});
  const [consultaIdentidad, setConsultaIdentidad] = useState<
    'pendiente' | 'resuelta' | 'fallida'
  >('pendiente');

  /**
   * [C.1.D.3 · F4] La identidad **atada a la colección para la que se pidió**.
   *
   * El estado (`identidades`) y la colección (`benchmarks`) son dos `useState` distintos, y
   * entre un render y el siguiente pueden no corresponderse: al cambiar el historial, React
   * aplica primero la colección nueva y el mapa viejo sigue ahí hasta que corre el efecto.
   * Leer `identidades[b.id]` desde el render no acredita **de qué colección** salió esa ficha.
   *
   * Aquí se guarda, junto al mapa, la colección exacta que se envió a Rust. Al abrir la ficha
   * solo se acepta una identidad si su colección es la vigente (se pregunta por el mismo
   * `appid` y se comparan los `id` de las grabaciones); si no, la identidad no consta y la
   * consulta se presenta como pendiente. Es una comprobación de **procedencia**, no un
   * recálculo: la pertenencia sigue decidiéndola Rust.
   */
  const identidadPedida = useRef<{
    appid: number | undefined;
    ids: string;
    identidades: Record<string, IdentidadParaFicha>;
    consulta: 'pendiente' | 'resuelta' | 'fallida';
  }>({ appid: undefined, ids: '', identidades: {}, consulta: 'pendiente' });

  useEffect(() => {
    let vigente = true;
    // Se vacía **antes** de pedir las nuevas: si no, el mapa del juego anterior autorizaba
    // comparaciones del actual mientras su respuesta estaba en vuelo.
    setIdentidades({});
    identidadPedida.current = {
      appid: currentAppid,
      ids: '',
      identidades: {},
      consulta: 'pendiente',
    };
    if (benchmarks.length === 0) {
      // Sin grabaciones no hay nada que consultar: la consulta está resuelta (vacía).
      setConsultaIdentidad('resuelta');
      identidadPedida.current = {
        appid: currentAppid,
        ids: '',
        identidades: {},
        consulta: 'resuelta',
      };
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
        // El mapa queda atado a **esta** colección: si mañana llega otra, no vale.
        identidadPedida.current = {
          appid: currentAppid,
          ids,
          identidades: mapa,
          consulta: 'resuelta',
        };
      })
      .catch(() => {
        if (!vigente) return;
        setIdentidades({});
        setConsultaIdentidad('fallida');
        identidadPedida.current = {
          appid: currentAppid,
          ids,
          identidades: {},
          consulta: 'fallida',
        };
      });
    // Al cambiar de juego o de historial esta limpieza descarta la respuesta anterior: una
    // identidad del juego anterior no puede autorizar nada del actual.
    return () => {
      vigente = false;
    };
  }, [benchmarks, currentAppid]);

  /**
   * [C.1.D.2] Selección **explícita** de las dos grabaciones de la comparación individual.
   *
   * Antes el par era `delMismoJuego[1]` / `delMismoJuego[0]`: no lo elegía nadie, y por eso
   * la vista comparaba sola al entrar y cada vez que el historial cambiaba (guardar una
   * grabación, recogerla sola, borrar). Aquí el usuario marca las dos pruebas y la
   * evaluación solo sale de pulsar «Comparar».
   *
   * Reglas de la selección:
   *
   *  - Solo son elegibles las que Rust declara `comparable === true`. No se deduce
   *    identidad por nombre: eso sería una segunda política de identidad.
   *  - La preselección (las dos más recientes elegibles) se hace **una vez por contexto de
   *    juego**. No vuelve a imponerse si el usuario cambia la selección ni si llegan
   *    grabaciones nuevas.
   *  - Si el usuario la limpia, no se rellena sola. Si borra una de las seleccionadas, no
   *    se sustituye por otra: se queda a la espera de que elija.
   *  - Cambiar de juego invalida la selección: pertenecía al contexto anterior.
   */
  /**
   * ¿Hay un guardado en vuelo?
   *
   * [C.1.D.2 · U3] **Un solo** cerrojo, escrito en el gesto y no durante el render.
   *
   * Antes se refrescaba en el cuerpo del componente (`ref.current = saving`), lo que tiene
   * dos problemas: no protege en el mismo tick —entre el clic de «Guardar» y el render
   * siguiente el ref todavía dice `false`— y crea una segunda fuente de verdad que puede
   * desincronizarse del estado que ve el usuario. Aquí el ref se escribe **solo** en
   * `guardarComparacion` y en el `finally` que cierra el gesto, así que el cerrojo síncrono
   * y el bloqueo visual hablan siempre de lo mismo.
   */
  const guardadoEnVueloRef = useRef(false);

  /**
   * Cerrojo de guardado **para la interfaz**.
   *
   * [C.1.D.2 · U3] El ref protege de forma síncrona (dos gestos en el mismo tick), pero un
   * ref no provoca render: por sí solo dejaría el botón habilitado hasta que algo más
   * repintara. Este estado es el que mueve la interfaz, y se escribe en el mismo gesto que
   * el ref para que ambos digan lo mismo. El ref se libera en el `finally` del intento; el
   * estado, cuando `useComparison` termina.
   */
  const [guardadoEnVuelo, setGuardadoEnVuelo] = useState(false);

  /**
   * Coordinador **único** de la comparación (C.1.D.2).
   *
   * Antes había dos selecciones independientes —una pareja elegida con desplegables y un
   * marcado por lados— y dos botones «Comparar». Cada una tenía su propio ciclo de
   * invalidación, y presentar el resultado de una junto al marco de la otra permitía enseñar
   * una evaluación que no correspondía a lo seleccionado. Ahora hay **una** selección, **un**
   * botón y **un** coordinador, compartido con «Comparaciones».
   *
   * El coordinador no es un tercer motor: decide a qué comando se pregunta según cuántas
   * pruebas haya por lado (1+1 pareja, más de una conjunto), y delega en Rust la identidad,
   * la comparabilidad y el veredicto.
   */
  const comparacionUnificada = useComparacionUnificada({
    benchmarks,
    identidades,
    consulta: consultaIdentidad,
    guardadoEnVuelo,
  });

  /**
   * La pareja que se entrega a `useComparison`.
   *
   * [C.1.D.2] Solo existe cuando la composición es **exactamente** 1+1: el coordinador
   * devuelve `null` en cualquier otro caso, así que `useComparison` nunca recibe el primer
   * miembro de una lista más larga. Al dejar de ser 1+1, el par pasa a `undefined` y su
   * ciclo de guardado se invalida por la vía de siempre.
   */
  const antesIdIndividual = comparacionUnificada.parIndividual?.antesId ?? undefined;
  const despuesIdIndividual = comparacionUnificada.parIndividual?.despuesId ?? undefined;

  /**
   * La confirmación que se presenta y se guarda. **Fuente única.**
   *
   * Sale del coordinador —la evaluación que el botón pidió—, no de `useComparison`, que ya
   * solo guarda. Así se presenta **la evaluación de la selección vigente** y no la última
   * que produjo el ciclo de guardado.
   *
   * [C.1.D.2 · U1] Este mismo objeto se entrega a `useComparison` más abajo: lo que se
   * guarda es exactamente lo que se está viendo, sin copiarlo ni reinterpretarlo.
   */
  const confirmacionIndividual =
    comparacionUnificada.seleccion.estado.tipo === 'individual'
      ? comparacionUnificada.seleccion.estado.confirmacion
      : null;

  /**
   * ¿Esa confirmación describe todavía la pareja que `useComparison` tiene delante?
   *
   * [C.1.D.2 · U3] Exige las tres cosas a la vez: que la operación siga siendo de pareja,
   * que el resultado sea el vigente del coordinador y que exista confirmación. Con una
   * composición de grupos, o con un resultado ya descartado, no hay nada que guardar y no
   * se presenta nada.
   */
  const confirmacionVigenteParaElPar =
    comparacionUnificada.operacion === 'individual' &&
    comparacionUnificada.seleccion.hayResultadoVigente &&
    confirmacionIndividual != null;

  /**
   * Guardado de la pareja. **No evalúa**: recibe los ids que ya decidió el coordinador.
   *
   * [C.1.D.2] `useComparison` conserva todo su ciclo de guardado —identidad ordenada,
   * dudas por pareja, bloqueo de reintento, cerrojo síncrono, relectura ante respuesta
   * perdida y protección contra duplicados—, pero deja de ser el que dispara la
   * evaluación: se le entrega la confirmación del coordinador y solo la guarda.
   */
  const {
    confirmacion: confirmacionDelGuardado,
    isSaved: isCurrentSaved,
    saving: savingComparison,
    save: saveCurrentComparison,
    guardadoPerdido: guardadoPerdidoComparacion,
  } = useComparison(antesIdIndividual, despuesIdIndividual, notify, null, {
    confirmacion: confirmacionVigenteParaElPar ? confirmacionIndividual : null,
    vigente: confirmacionVigenteParaElPar,
  });

  /**
   * Qué se presenta: la evaluación individual **vigente** para la selección actual.
   *
   * Solo existe si la composición es 1+1 y el resultado es de esa composición: un resultado
   * de grupos, o el de una selección anterior, no se convierte en tarjeta individual.
   */
  const evaluacionDeLaPareja =
    comparacionUnificada.operacion === 'individual' &&
    comparacionUnificada.seleccion.hayResultadoVigente
      ? confirmacionIndividual?.evaluacion ?? null
      : null;

  /** Acreditación **vigente** de la pareja. Bloquea guardar; no purga el resultado. */
  const acreditadasAhora =
    comparacionUnificada.operacion === 'individual' &&
    comparacionUnificada.seleccion.puedeComparar;

  /**
   * ¿Se puede guardar lo que se está presentando?
   *
   * Hace falta la evaluación presentada **y** que el guardado sea del mismo par: si la
   * composición cambió, no se ofrece guardar algo que ya no se está viendo.
   */
  const guardadoCorrespondeALoPresentado =
    confirmacionIndividual != null && confirmacionDelGuardado === confirmacionIndividual;

  const sePuedeGuardar =
    acreditadasAhora &&
    guardadoCorrespondeALoPresentado &&
    puedeGuardar({
      confirmacion: confirmacionDelGuardado,
      isSaved: isCurrentSaved,
      saving: savingComparison,
      guardadoPerdido: guardadoPerdidoComparacion,
    });

  /**
   * Guardado con la autorización comprobada **también** en el manejador.
   *
   * [C.1.D.2 · D4] No basta con deshabilitar el botón: el manejador no debe iniciar el IPC
   * sin acreditación vigente. Un botón deshabilitado es una pista visual, no un contrato.
   */
  const guardarComparacion = useCallback(() => {
    if (!acreditadasAhora) {
      notify('No se puede guardar mientras no conste la identidad de las dos pruebas.');
      return;
    }
    // [C.1.D.2 · U1/U3] Se comprueban **todas** las condiciones del gesto, no solo la
    // acreditación: sin confirmación vigente del par no hay nada que guardar, y con un
    // cerrojo ya tomado no se abre un segundo intento. El cerrojo se escribe **aquí**, en
    // el mismo tick del clic, para que un «Comparar» inmediato encuentre la puerta cerrada.
    if (!confirmacionVigenteParaElPar) return;
    if (guardadoEnVueloRef.current) return;
    guardadoEnVueloRef.current = true;
    setGuardadoEnVuelo(true);
    // El `finally` libera el ref síncrono; el estado lo libera `useComparison` al terminar.
    // Se sueltan ambos en el mismo gesto, así que no quedan dos fuentes de verdad.
    void saveCurrentComparison().finally(() => {
      guardadoEnVueloRef.current = false;
      setGuardadoEnVuelo(false);
    });
  }, [
    acreditadasAhora,
    confirmacionVigenteParaElPar,
    saveCurrentComparison,
    notify,
  ]);

  /**
   * Cierra la tarjeta: descarta el resultado **en su dueño**.
   *
   * [C.1.D.2 · U2] La evaluación la pinta el coordinador, así que el cierre tiene que ir al
   * coordinador. La selección se conserva y las dudas de guardado también: cerrar una
   * tarjeta no deselecciona ni borra incertidumbre sobre un guardado anterior.
   */
  const cerrarResultadoIndividual = useCallback(() => {
    comparacionUnificada.seleccion.descartarResultado();
  }, [comparacionUnificada.seleccion]);

  /** Evidencia de grupo: solo la del conjunto presentado, nunca la de otra composición. */
  const groupRowsDeEstePar =
    comparacionUnificada.operacion === 'grupos' &&
    comparacionUnificada.seleccion.hayResultadoVigente &&
    comparacionUnificada.seleccion.estado.tipo === 'resultado'
      ? comparacionUnificada.seleccion.estado.filas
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
  /** [T5] Detalle técnico de la suspensión vigente, decidido por Rust. */
  const detalleSuspension = recogida?.detalle ?? null;
  const carpetaConfirmada = recogida?.carpetaConfirmada ?? null;
  /**
   * ¿Hay una consulta a Rust **sin respuesta todavía**? Lo dice el hook, no esta vista.
   *
   * [F8] Antes se deducía aquí de `carpetaConfirmada === null`, y eso confundía dos cosas
   * distintas: «todavía no ha respondido» y «respondió que no hay referencia vigente». Con
   * el registro restaurado (`activo:false`, `carpeta:null`) Rust **sí** contesta, pero sin
   * referencia vigente, así que `carpetaConfirmada` es `null` y la vista se quedaba diciendo
   * «Comprobando la carpeta vigilada…» para siempre sobre una consulta ya resuelta.
   *
   * `recogida.confirmando` es la única fuente que distingue esos dos casos. Se usa **tal
   * cual**; no se reimplementa la condición aquí para no volver a tener dos verdades sobre
   * lo mismo.
   *
   * [F8.B] El hook ya distingue además «la consulta falló» (`falloDeConsulta`), que antes se
   * confundía con «pendiente» porque el `catch` dejaba el estado a `null`. Un fallo **no** se
   * presenta como espera ni como desactivación confirmada: no hay dato de Rust que afirmar.
   */
  const confirmandoCarpeta = recogida?.confirmando ?? false;
  /** [F8.B] Fallo vigente de la consulta de estado, si lo hay. */
  const falloDeConsulta = recogida?.falloDeConsulta ?? null;
  /** Vigilancia efectiva: lo único que permite decir «Vigilando la carpeta». */
  const vigilandoDeVerdad =
    !recogidaSuspendida &&
    !confirmandoCarpeta &&
    falloDeConsulta === null &&
    autoRecoger &&
    carpetaConfirmada !== null;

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
      // también se fueran los informes de «Comparaciones», que es justo lo que ya no ocurre.
      //
      // El borrado por juego **conserva** las grabaciones de identidad pendiente
      // (`juego_borrable_en_bloque` exige pertenencia acreditada), así que su confirmación
      // no puede contar todo lo que se ve: decía «las N grabaciones» y el motor borraba
      // menos. `mensajeBorradoPorJuego` describe el criterio real sin inventar cantidades.
      message:
        alcance.tipo === 'juego'
          ? mensajeBorradoPorJuego(alcance.nombre ?? 'este juego', shown, identidades)
          : `Se eliminarán las ${shown.length} grabaciones de ${juegosEnPantalla === 1 ? '1 juego' : `los ${juegosEnPantalla} juegos`} del historial. Se borrarán todas las pruebas guardadas de esos juegos. Las comparaciones que hayas guardado en «Comparaciones» se conservan. Esta acción no se puede deshacer.`,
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

  /**
   * Detalle individual abierto (C.1.D.3).
   *
   * Guarda el `Benchmark` y la identidad que esta vista tenía en el momento de abrirlo: es una
   * **copia de lectura**. El `id` no basta, porque el historial se recarga sola (por la
   * recogida global) y se recorta por retención: una grabación puede desaparecer de `shown`
   * mientras se está leyendo, y buscarla por id en la colección viva borraría lo que el
   * usuario tiene delante o lo sustituiría por otro dato.
   *
   * El coordinador de comparaciones (`comparacionUnificada`) sigue montado y con su estado: el
   * panel sustituye solo el cuerpo de la vista, no a sus propietarios de estado.
   */
  const [detalle, setDetalle] = useState<{
    bench: Benchmark;
    identidad: IdentidadParaFicha | null;
    estadoIdentidad: 'pendiente' | 'resuelta' | 'fallida';
  } | null>(null);

  /**
   * [C.1.D.3 · F2] Desplazamiento y foco del acceso de origen.
   *
   * El contenedor que desplaza esta vista no es suyo: es el `div.flex-1.overflow-y-auto` de
   * `App.tsx`, compartido con otras vistas. Al cambiar el cuerpo por la ficha el contenido se
   * acorta, pero ese contenedor conserva su `scrollTop`; se guarda aquí y se restaura al
   * volver.
   */
  const desplazamientoPrevio = useRef<number | null>(null);
  const testidDeOrigen = useRef<string | null>(null);

  const abrirDetalleInterno = useCallback(
    (b: Benchmark) => {
      // [C.1.D.3 · F4] Solo se acepta la identidad si procede de **esta** colección. Si el
      // historial cambió y el mapa aún es el anterior, la ficha no se acredita con datos de
      // otra colección: se presenta como pendiente y sin identidad.
      const pedida = identidadPedida.current;
      const idsVigentes = benchmarks.map((x) => x.id).join('\u0000');
      const corresponde = pedida.appid === currentAppid && pedida.ids === idsVigentes;
      setDetalle({
        bench: b,
        identidad: corresponde ? pedida.identidades[b.id] ?? null : null,
        estadoIdentidad: corresponde ? pedida.consulta : 'pendiente',
      });
    },
    [benchmarks, currentAppid]
  );

  /**
   * Abre la ficha recordando **antes de cambiar el estado** desde dónde se abrió.
   *
   * [C.1.D.3 · F2] La captura no puede hacerse en un efecto posterior: cuando ese efecto
   * corre, el contenido anterior ya se ha sustituido y el navegador puede haber recortado el
   * desplazamiento al encogerse el contenido. Aquí se mide **sincrónicamente en el manejador**,
   * con el DOM todavía en su estado previo.
   */
  const abrirDetalle = useCallback(
    (b: Benchmark) => {
      testidDeOrigen.current = `abrir-detalle-${b.id}`;
      desplazamientoPrevio.current = desplazamientoDe(
        document.querySelector<HTMLElement>('main .overflow-y-auto')
      );
      abrirDetalleInterno(b);
    },
    [abrirDetalleInterno]
  );

  // [C.1.D.3 · F4] Un cambio explícito de contexto (otro juego) no puede seguir enseñando la
  // grabación anterior bajo el contexto nuevo. Se cierra la ficha, no la selección ni el
  // resultado del coordinador. Una actualización ordinaria del historial del **mismo** juego
  // (una grabación nueva, un borrado, la retención) no cambia `currentAppid` y por tanto no
  // cierra nada: el detalle abierto sigue con sus datos capturados.
  useEffect(() => {
    setDetalle(null);
  }, [currentAppid]);

  const ultimaSolicitudRaiz = useRef(solicitudRaiz);
  useEffect(() => {
    if (ultimaSolicitudRaiz.current === solicitudRaiz) return;
    ultimaSolicitudRaiz.current = solicitudRaiz;
    setDetalle(null);
  }, [solicitudRaiz]);

  // Al presentar la ficha se sube a una posición de lectura coherente; al volver se devuelve
  // el desplazamiento capturado y el foco al acceso de origen.
  useEffect(() => {
    const scroller = document.querySelector<HTMLElement>('main .overflow-y-auto');
    if (detalle) {
      // Solo se desplaza: la posición ya se capturó en el manejador, antes del cambio de
      // estado. Aquí el contenido nuevo ya está montado.
      desplazar(scroller, 0);
      return;
    }
    // Al volver, el contenido anterior se monta en este mismo commit; se restaura después
    // de que exista para que el desplazamiento no se aplique a un contenedor vacío.
    const previo = desplazamientoPrevio.current;
    if (previo === null) return;
    desplazamientoPrevio.current = null;
    desplazar(scroller, previo);
    // El foco, al final: `focus()` puede arrastrar el contenedor hacia el elemento, así que
    // se hace con la posición ya restaurada y `preventScroll` donde el navegador lo soporte.
    const testid = testidDeOrigen.current;
    testidDeOrigen.current = null;
    const origen = testid
      ? document.querySelector<HTMLElement>(`[data-testid="${testid}"]`)
      : null;
    // Alternativa coherente si la fila ya no está (por ejemplo, se borró la grabación): la
    // primera grabación de la lista, o el contenedor, que sigue siendo el mismo sitio.
    const destino = origen ?? document.querySelector<HTMLElement>('[data-testid^="abrir-detalle-"]');
    if (destino) destino.focus({ preventScroll: true });
    else scroller?.focus({ preventScroll: true });
  }, [detalle]);

  const durationIsPreset = DURATION_OPTIONS.some((o) => o.seconds === logDuration);
  const durationHint =
    logDuration === null
      ? 'Leyendo tu configuración…'
      : logDuration === 0
      ? 'Ahora no hay límite: tendrás que pulsar Shift + F2 otra vez para parar la grabación.'
      : durationIsPreset
      ? `Dentro del juego pulsa Shift + F2 para empezar. La grabación se detiene sola a los ${fmtDuration(logDuration)}.`
      : `Ahora cada grabación dura ${fmtDuration(logDuration)}. Elige una opción para cambiarlo.`;

  /**
   * Escape cierra el detalle, y **solo** el detalle (C.1.D.3 · §9).
   *
   * La prioridad la lleva el contenedor, no la ficha: `useConfirm` y `PruebasJuego` ya
   * registran listeners en `window`, y `stopPropagation` no impide que otro listener del
   * mismo `window` se ejecute. Por eso aquí se decide el orden de forma explícita:
   *
   *  1. Si hay una confirmación abierta, **no** se toca el detalle: el cuadro de
   *     confirmación se cierra con el suyo, que ya está registrado más arriba.
   *  2. Si no la hay y el detalle está abierto, se cierra el detalle.
   *
   * La lista y el selector siguen debajo sin desmontarse, así que `useSeleccionDeGrupos`
   * conserva selección y resultado. Cerrar el detalle no invalida nada: consultar no es
   * elegir.
   */
  useEffect(() => {
    if (!detalle || confirmState) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setDetalle(null);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [detalle, confirmState]);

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

      {/* [C.1.D.3] Detalle individual. Sustituye el **cuerpo** de la vista, no a sus
          propietarios de estado: `useBenchmarksConContexto`, `useComparacionUnificada` y
          `useSeleccionDeGrupos` siguen montados, así que abrir y cerrar la ficha no pierde
          la selección ni el resultado vigente. La lista no se pinta mientras tanto para no
          dejar dos lecturas de la misma grabación en pantalla. */}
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

        {/* F4.B2.R1.1: el ancho de la tarjeta, no el de la ventana, decide
            si ambos grupos y sus opciones caben en la misma fila. */}
        <div className="benchmark-recording-layout">
          {/* Duración de la grabación */}
          <div className="benchmark-recording-group">
            <div className="flex items-center gap-2 mb-3">
              <Timer className="w-4 h-4 text-[var(--action)]" aria-hidden="true" />
              <p className="text-sm font-bold text-[var(--text)]">¿Cuánto debe durar cada grabación?</p>
            </div>

            <div className="benchmark-recording-options" role="radiogroup" aria-label="Duración de la grabación">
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
              <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" aria-hidden="true" />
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
          <div className="benchmark-recording-group">
            <div className="flex items-center gap-2 mb-3">
              <Clock className="w-4 h-4 text-[var(--action)]" aria-hidden="true" />
              <p className="text-sm font-bold text-[var(--text)]">¿Cuánto arranque descartar?</p>
            </div>

            <div className="benchmark-recording-options" role="radiogroup" aria-label="Segundos iniciales que se descartan">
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
              <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" aria-hidden="true" />
              <span>
                Al empezar a grabar, el juego todavía carga el nivel y compila shaders: esos segundos hunden los
                «peores momentos» sin que el juego vaya peor de verdad. Se descartan los primeros segundos de
                cada grabación (si la grabación es muy corta, se analiza entera para no quedarte sin datos).
              </span>
            </p>
          </div>
        </div>

        {/* Análisis manual: lo que alimenta a «Analizar y guardar». La carpeta vigilada
            **no** está aquí: pertenece a la recogida automática ([6.4.C · C04]) y se
            mantiene independiente de esta ruta. */}
        <div className="mt-5 pt-4 border-t border-[var(--border)]">
          <p className="text-sm font-bold text-[var(--text)] mb-3">Análisis manual</p>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label
                  htmlFor="ruta-log-manual"
                  className="text-xs font-semibold text-[var(--text-muted)]"
                >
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
                  <Search className="w-3 h-3" aria-hidden="true" />
                  Detectar automáticamente
                </button>
              </div>
              <input
                id="ruta-log-manual"
                type="text"
                value={logPath}
                onChange={(e) => handleLogPathChange(e.target.value)}
                placeholder="/home/user/.local/share/goverlay/logs"
                className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] focus:outline-none focus:border-[var(--action)] transition-colors"
              />
            </div>

            <div>
              <label
                htmlFor="notas-analisis"
                className="text-xs font-semibold text-[var(--text-muted)] mb-1 block"
              >
                Notas (opcional)
              </label>
              <input
                id="notas-analisis"
                type="text"
                value={notes}
                onChange={(e) => setNotes(e.target.value)}
                placeholder="Ej: Con game-performance activado"
                className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] focus:outline-none focus:border-[var(--action)] transition-colors"
              />
            </div>
          </div>

          {/* La acción va junto a los campos que usa. En ventanas amplias no ocupa todo el
              ancho: alineada a la derecha, como en el prototipo. En estrechas sí ocupa el
              ancho completo, que es donde un botón estrecho se queda corto. */}
          <div className="mt-4 flex justify-end">
            <button
              onClick={analyzeLog}
              disabled={analyzing}
              className="w-full sm:w-auto px-5 py-2.5 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors duration-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center justify-center gap-2"
            >
              {analyzing ? (
                <>
                  <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" aria-hidden="true" />
                  Analizando...
                </>
              ) : (
                <>
                  <FileText className="w-4 h-4" aria-hidden="true" />
                  Analizar y guardar benchmark
                </>
              )}
            </button>
          </div>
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

          {/* [6.4.C · C04] La carpeta vigilada pertenece a **este** bloque: es lo que la
              recogida automática mira, no lo que se analiza a mano. Antes vivía en el
              formulario de análisis y se confundía con la ruta del log. Sigue siendo un
              valor **distinto** del de la ruta manual (`logPath`), con su propio estado y
              su propio callback: solo ha cambiado de sitio en pantalla. */}
          <div className="mt-3">
            <div className="flex items-center justify-between mb-1">
              <label
                htmlFor="carpeta-vigilada"
                className="text-xs font-semibold text-[var(--text-muted)]"
              >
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
                <Search className="w-3 h-3" aria-hidden="true" />
                Detectar
              </button>
            </div>
            <input
              id="carpeta-vigilada"
              type="text"
              value={carpetaVigilada ?? ''}
              onChange={(e) => onCarpetaVigiladaChange?.(e.target.value)}
              placeholder="/home/user/.local/share/goverlay/logs"
              className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] focus:outline-none focus:border-[var(--action)] transition-colors"
            />
            <p className="text-[11px] text-[var(--text-muted)] mt-1">
              Es independiente de la ruta del análisis manual: aquí eliges qué carpeta se mira
              sola, arriba qué fichero se analiza a mano.
            </p>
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
              {/* [T5] Información técnica secundaria: plegada, y rotulada como tal. Sin
                  esto el error del sistema iba dentro de la frase principal.

                  No se añade una línea aparte con la «causa» (corrupto / ilegible): el
                  mensaje de Rust ya la dice con sus palabras, y repetirla en la interfaz
                  era redundante. `corrupto` sigue en el contrato y lo usa el backend para
                  distinguir los dos casos; aquí solo hace falta el detalle. */}
              {detalleSuspension ? (
                <details className="group mt-1.5" data-testid="suspension-detalle-tecnico">
                  {/* [F7] `--text-dim` (#5A5F75) sobre el fondo del aviso (#221F1D) daba
                      2,60:1: por debajo de 4,5:1 el rótulo del desplegable se perdía en el
                      fondo y no se veía que era desplegable. `--text-muted` da 5,19:1 sobre
                      ese mismo fondo. No se toca la paleta ni el fondo del aviso.

                      El tamaño sube de 10 a 12 px: el detalle es monoespaciado y de una
                      sola tirada, y a 10 px con tres parpadeos de animación al lado se leía
                      peor de lo que su contraste permitía. */}
                  {/* [F13] El resumen parecía texto informativo. Ahora usa el violeta de
                      interacción de Thoriapp (`--action`) en reposo, con peso moderado y el
                      rótulo de la acción («Ver» / «Ocultar»), y un indicador que gira al
                      desplegar. Contraste medido sobre el fondo efectivo del aviso
                      (`--caution-bg` al 10 % sobre `--bg`): 6,01:1; sobre `--surface`,
                      5,06:1. Pasa 4,5:1 en los dos casos. Sin fondo nuevo, sin borde
                      permanente y sin botón grande: sigue siendo `<summary>` con su foco y
                      su teclado. */}
                  <summary className="cursor-pointer list-none inline-flex items-center gap-1.5 text-xs font-semibold text-[var(--action)] hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--caution-bg)] rounded">
                    <ChevronRight className="w-3.5 h-3.5 shrink-0 transition-transform duration-200 group-open:rotate-90" aria-hidden="true" />
                    <span className="group-open:hidden">Ver detalle técnico</span>
                    <span className="hidden group-open:inline">Ocultar detalle técnico</span>
                  </summary>
                  <p className="mt-1 break-all font-mono text-xs text-[var(--text-muted)]">
                    {detalleSuspension}
                  </p>
                </details>
              ) : null}
              <p className="text-[11px] text-[var(--text-muted)] mt-1 leading-relaxed">
                Puedes seguir guardando grabaciones manualmente.
              </p>
            </div>
          ) : falloDeConsulta ? (
            /* [F8.B] Consulta fallida: se dice que **no se pudo consultar**, no que esté
               desactivada. Afirmar «Desactivado» sería convertir una avería en una decisión
               del usuario, y decir «Comprobando» sería fingir que la espera sigue viva.
               Este aviso sustituye al toast transitorio: permanece mientras la consulta
               vigente siga fallida y lo retira una consulta posterior que responda. */
            <div
              role="status"
              data-testid="recogida-consulta-fallida"
              className="mt-3 p-3 rounded-lg bg-[var(--caution-bg)] border border-caution/40"
            >
              <p className="flex items-center gap-2 text-xs font-semibold text-[var(--caution)]">
                <AlertTriangle className="w-4 h-4 shrink-0" />
                No se pudo consultar el estado de la recogida automática
              </p>
              <p className="text-[11px] text-[var(--text-muted)] mt-1 leading-relaxed break-words">
                No se sabe si la recogida está activada: la consulta no llegó a responder.
                Esto no es una desactivación; se reintentará al volver a consultar el estado.
              </p>
              <details className="group mt-1.5" data-testid="consulta-detalle-tecnico">
                {/* [F13] Mismo tratamiento que el detalle de la suspensión: comparten
                    propósito (información técnica secundaria dentro de un aviso), así que
                    se ven igual. */}
                <summary className="cursor-pointer list-none inline-flex items-center gap-1.5 text-xs font-semibold text-[var(--action)] hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--caution-bg)] rounded">
                  <ChevronRight className="w-3.5 h-3.5 shrink-0 transition-transform duration-200 group-open:rotate-90" aria-hidden="true" />
                  <span className="group-open:hidden">Ver detalle técnico</span>
                  <span className="hidden group-open:inline">Ocultar detalle técnico</span>
                </summary>
                <p className="mt-1 break-all font-mono text-xs text-[var(--text-muted)]">
                  {falloDeConsulta}
                </p>
              </details>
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

          {/* [6.4.C · C01] Sin scroll vertical propio: el desplazamiento es el de
              `App` (`main .overflow-y-auto`), que es también el que consulta la captura y
              restauración de posición al abrir y cerrar el detalle. Un segundo scroller
              aquí producía dos barras verticales en la misma pantalla y limitaba el
              historial a 500 px. El `pr-1` solo reservaba hueco para esa barra interna. */}
          <div className="space-y-3">
            {shown.map((bench, idx) => {
              // idx 0 = la grabación más reciente, y es contra la que se compara.
              const isLatest = idx === 0;
              const score = smoothScore(bench);
              // `duration_seconds` vale 0 cuando no hay reloj fiable: ese cero no es «dura 0 s».
              const isShort = duraMenosDe(bench, SHORT_SECONDS);

              return (
                /* [6.4.C · C05/F01] Fila compacta en pantallas amplias.
                   Se retiraron las tres tarjetas interiores de métricas y la barra de
                   estabilidad: repetían en cada fila lo que ahora se lee de un vistazo en
                   una rejilla alineada. Las etiquetas y unidades siguen escritas junto a
                   cada cifra.

                   [F01/F01-A] Tres escalones, cada uno con sus posiciones declaradas.
                   Los breakpoints de Tailwind miden el **viewport**, no el contenedor: la
                   sidebar fija (`w-64`, 256 px) y el padding de `App`
                   (`p-4 lg:p-6 xl:p-8`) más el de la tarjeta (`p-5`) restan 296-320 px, así
                   que a 1024 px de ventana el contenido ronda 730 px. Por eso el escalón
                   intermedio va en `lg` (1024 px) y no en `md` (768 px), donde no habría
                   sitio para las acciones junto a la identidad.

                   Los cinco hijos son fijos y siempre los mismos: identidad, las tres
                   métricas y las acciones. La rejilla es de **tres columnas explícitas**
                   hasta `2xl`, de modo que la identidad y las acciones nunca pidan más
                   columnas de las declaradas (pedir `col-span-3` sobre una rejilla de dos
                   columnas creaba una columna implícita y descolocaba las métricas):
                   - base (< lg): identidad `col-span-3` en la fila 1; las tres métricas,
                     una por columna, en la fila 2; acciones `col-span-3` en la fila 3.
                   - `lg` (1024-1535 px): identidad `col-span-2` en la fila 1, acciones en
                     la columna 3 de esa misma fila; las tres métricas, una por columna, en
                     la fila 2.
                   - `2xl` (>=1536 px): cinco columnas, un hijo por columna, todo en una
                     fila. Ahí se restablecen fila y columna para que ninguna posición de
                     los escalones anteriores se imponga.
                   Sin alto fijo y sin scroll propio: la fila crece si el texto lo pide. */
                <div
                  key={bench.id}
                  className={`grid grid-cols-3 lg:grid-cols-3 2xl:grid-cols-[minmax(0,2fr)_repeat(3,minmax(0,1fr))_auto] items-center gap-x-3 gap-y-1.5 p-3 rounded-lg bg-[var(--bg)] border-2 transition-all duration-200 ${
                    isLatest
                      ? 'border-[#38bdf8] shadow-lg shadow-[#38bdf8]/10'
                      : 'border-[var(--border)]'
                  }`}
                >
                  {/* Identidad: Prueba N, juego, fecha y datos de la grabación */}
                  <div className="min-w-0 col-span-3 row-start-1 lg:col-span-2 2xl:col-span-1 2xl:col-start-1 2xl:row-start-auto">
                    <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                      <PruebaN
                        bench={bench}
                        onCopy={copiarComando}
                        className="text-sm font-bold text-[var(--text)]"
                      />
                      {isLatest && (
                        <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-bold text-white bg-[#38bdf8]">
                          Más reciente
                        </span>
                      )}
                      <span className="flex min-w-0 items-center gap-1 text-[var(--text)]">
                        <Gamepad2 className="w-3.5 h-3.5 shrink-0 text-[var(--action)]" aria-hidden="true" />
                        {/* [F01] `truncate` recorta y el nombre completo queda en
                            `title`: el texto íntegro se puede consultar sin abrir la ficha
                            y sin romper la alineación de la rejilla. */}
                        <span
                          className="truncate text-sm font-semibold"
                          title={bench.game_name || 'Desconocido'}
                        >
                          {bench.game_name || 'Desconocido'}
                        </span>
                      </span>
                    </div>

                    <div className="mt-0.5 flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs text-[var(--text-muted)]">
                      <span>{formatTimestamp(bench.timestamp)}</span>
                      <span aria-hidden="true">·</span>
                      <span>{textoDeDuracion(bench, fmtDuration)}</span>
                      {bench.warmup_seconds != null && bench.warmup_seconds > 0 && (
                        <>
                          <span aria-hidden="true">·</span>
                          <span
                            className="flex items-center gap-1"
                            title="Se descartaron los primeros segundos (carga y compilación inicial de shaders)"
                          >
                            sin los primeros {Math.round(bench.warmup_seconds)} s
                          </span>
                        </>
                      )}
                      {bench.noise_percent != null && (
                        <>
                          <span aria-hidden="true">·</span>
                          <span
                            className="font-semibold text-[var(--text-dim)]"
                            title="Cuánto puede moverse el FPS promedio solo por variación natural dentro de esta grabación"
                          >
                            ruido {marginLabel(bench.noise_percent)}
                          </span>
                        </>
                      )}
                      {isShort && (
                        <span className="flex items-center gap-1 text-[var(--caution)] font-semibold" title="Con grabaciones cortas el resultado puede variar">
                          <AlertCircle className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
                          Grabación corta
                        </span>
                      )}
                      {bench.notes && (
                        <>
                          <span aria-hidden="true">·</span>
                          <span className="min-w-0 break-words italic" title={bench.notes}>{bench.notes}</span>
                        </>
                      )}
                    </div>
                  </div>

                  {/* Tres métricas, cada una con su etiqueta y su unidad a la vista */}
                  <div className="flex flex-col leading-tight col-start-1 row-start-2 2xl:col-start-auto 2xl:row-start-auto" title="FPS promedio">
                    <span className="text-xs uppercase tracking-wide text-[var(--text-muted)]">Velocidad</span>
                    <span className="text-sm font-bold text-[var(--text)] tabular-nums">
                      {bench.avg_fps.toFixed(0)} <span className="text-xs font-medium text-[var(--text-muted)]">FPS</span>
                    </span>
                  </div>

                  <div
                    className="flex flex-col leading-tight col-start-2 row-start-2 2xl:col-start-auto 2xl:row-start-auto"
                    title="Qué tan parejo va el juego. Cuanto más alto, menos tirones."
                  >
                    {/* C3-08: es un índice 0-100, no un porcentaje de nada. */}
                    <span className="text-xs uppercase tracking-wide text-[var(--text-muted)]">Estabilidad</span>
                    <span className="text-sm font-bold text-[var(--text)] tabular-nums">
                      {formatearCifra(score, 0)}<span className="text-xs font-medium text-[var(--text-muted)]">/100</span>
                      {/* La clasificación descriptiva se conserva: el número solo no dice
                          si el valor es bueno o malo. */}
                      <span className="ml-1 text-xs font-normal text-[var(--text-muted)]">{smoothLabel(score)}</span>
                    </span>
                  </div>

                  <div
                    className="flex flex-col leading-tight col-start-3 row-start-2 2xl:col-start-auto 2xl:row-start-auto"
                    title="1% Low: tus FPS en el 1% de momentos más lentos"
                  >
                    <span className="text-xs uppercase tracking-wide text-[var(--text-muted)]">Peores momentos</span>
                    <span className="text-sm font-bold text-[var(--text)] tabular-nums">
                      {bench.fps_1_percent_low.toFixed(0)} <span className="text-xs font-medium text-[var(--text-muted)]">FPS</span>
                    </span>
                  </div>

                  {/* Acciones: siguen siendo botones propios, con su nombre accesible.
                      [F01] En estrecho bajan a su propia fila (`col-span-3`); desde `lg`
                      suben a la columna 3 de la fila de la identidad; en `2xl` cierran la
                      fila única. */}
                  <div className="flex items-center justify-end gap-1 col-span-3 row-start-3 lg:col-span-1 lg:col-start-3 lg:row-start-1 2xl:col-start-auto 2xl:row-start-auto shrink-0">
                    {/* Consultar no es elegir: este botón solo abre la ficha de **esta**
                        grabación y no toca la selección de comparación. */}
                    <button
                      onClick={() => abrirDetalle(bench)}
                      className="flex items-center gap-1 px-2 py-1.5 rounded-lg text-xs font-semibold text-[var(--text-muted)] hover:bg-action/10 hover:text-[var(--action)] transition-all duration-200"
                      title={`Ver el detalle de ${etiquetaPrueba(bench)}`}
                      aria-label={`Ver el detalle de ${etiquetaPrueba(bench)}`}
                      data-testid={`abrir-detalle-${bench.id}`}
                    >
                      <Eye className="w-4 h-4" aria-hidden="true" />
                      {/* [T7] El icono solo no dice qué hace. El texto lo nombra sin
                          convertir la fila entera en pulsable. */}
                      <span>Ver detalle</span>
                    </button>
                    <button
                      onClick={() => askDeleteBenchmark(bench.id)}
                      className="p-2 rounded-lg text-[var(--error)] hover:bg-error/10 transition-all duration-200"
                      title="Eliminar benchmark"
                      aria-label="Eliminar benchmark"
                    >
                      <Trash2 className="w-4 h-4" aria-hidden="true" />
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
                en el historial y podrás compararla con esta cuando pulses «Comparar».
              </p>
            </div>
          )}
        </article>
      )}

      {/* [C.1.D.2] Selector **único**. Marcar pruebas no evalúa nada; solo el botón
          «Comparar» pide la evaluación. Qué motor interviene depende de cuántas pruebas haya
          por lado —una y una, o un conjunto— y lo decide `useComparacionUnificada`, no el
          usuario. La app no reparte el historial por su cuenta. */}
      {delMismoJuego.length >= 2 && (
        <SelectorDeGrupos
          benchmarks={delMismoJuego}
          resultado={comparacionUnificada.seleccion}
          identidades={identidades}
          onComparar={comparacionUnificada.comparar}
          puedeCompararAhora={comparacionUnificada.puedeComparar}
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
            comparacionUnificada.seleccion.limpiar();
            setJuegoElegido(clave);
          }}
        />
      )}

      {/* Resultado del **conjunto**, solo si la composición vigente es de grupos. Un
          resultado de grupos con 1+1 no se pinta aquí: esa evaluación es la individual y
          tiene su propia tarjeta con su botón de guardar. */}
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


      {/* Resultado de la **pareja** (1+1). Se pinta **con** su evaluación: si no hay
          evaluación vigente no hay comparación, así que no existe una tarjeta sin
          veredicto del motor. Solo aparece cuando la composición vigente es exactamente
          una por lado; un resultado de grupos tiene su propia tarjeta. */}
      {evaluacionDeLaPareja && confirmacionIndividual && (
        <ComparisonResultCard
          evaluacion={evaluacionDeLaPareja}
          comparison={confirmacionIndividual.comparacion}
          groupRows={groupRowsDeEstePar}
          onClose={cerrarResultadoIndividual}
        >
          {/* Con el resultado del guardado en duda no se ofrece repetir: podría chocar
              con el duplicado y el usuario no sabría cuál de los dos estados es el real. */}
          {guardadoPerdidoComparacion?.tipo === 'desconocido' && (
            <p className="w-full mt-4 p-3 rounded-lg text-xs font-semibold bg-[var(--caution-bg)] border border-caution/50 text-[var(--caution)] flex items-start gap-2">
              <AlertCircle className="w-4 h-4 shrink-0" />
              No se pudo confirmar si esta comparación se guardó. Abre «Comparaciones» antes
              de intentarlo otra vez: si está, ya no hace falta.
            </p>
          )}
          {/* Hay una guardada de este par, pero no consta que sea este intento: se dice lo
              que se sabe y no se presenta como resultado confirmado. */}
          {guardadoPerdidoComparacion?.tipo === 'par_existente' && (
            <p className="w-full mt-4 p-3 rounded-lg text-xs font-semibold bg-[var(--caution-bg)] border border-caution/50 text-[var(--caution)] flex items-start gap-2">
              <AlertCircle className="w-4 h-4 shrink-0" />
              Ya hay una comparación guardada de estas dos pruebas, pero no se pudo
              confirmar si es la de este intento. Ábrela en «Comparaciones» para ver qué
              quedó registrado.
            </p>
          )}
          {/*
            [6.4.D · UX-03] Solo cambia la presentación. `w-full` hacía que la acción
            ocupara todo el ancho del resultado: en escritorio maximizado, un botón de más
            de 800 px para una acción que no es la principal de la pantalla. Ahora se
            centra con un máximo de ~300 px y conserva altura, icono, texto y color de
            acción. En ventanas estrechas `w-full` vuelve a mandar, así que no se recorta.
          */}
          <button
            type="button"
            onClick={guardarComparacion}
            disabled={!sePuedeGuardar || isCurrentSaved}
            className={`w-full sm:w-auto sm:min-w-[260px] sm:max-w-[300px] mx-auto mt-4 px-4 py-3 rounded-lg text-sm font-semibold transition-all duration-200 flex items-center justify-center gap-2 ${
              isCurrentSaved
                ? 'bg-compatible/10 text-[var(--compatible)] border border-compatible/40 cursor-default'
                : 'bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] disabled:opacity-50 disabled:cursor-not-allowed'
            }`}
          >
            {isCurrentSaved ? (
              <>
                <Check className="w-4 h-4" />
                Guardada en Comparaciones
              </>
            ) : (
              <>
                <Save className="w-4 h-4" />
                {savingComparison ? 'Guardando…' : 'Guardar comparación'}
              </>
            )}
          </button>
        </ComparisonResultCard>
      )}

      {/* [6.4.C · C07] Guía rápida plegada por defecto, con `<details>`/`<summary>`
          nativos: mismo patrón que el detalle técnico de más arriba. La guía se lee una
          vez y ocupa casi una pantalla entera, así que por defecto estorba. El resumen
          lleva el título y los tres pasos, de modo que sigue siendo identificable y
          descubrible sin desplegarla. `<summary>` ya es accesible con teclado y lector de
          pantalla; no hace falta reconstruirlo.

          No se pliega ningún aviso operativo: los de la recogida automática están fuera de
          este bloque y siguen siempre visibles. */}
      <details className="group rounded-xl bg-[var(--surface)] border border-[var(--border)]">
        <summary className="cursor-pointer list-none p-4 rounded-xl flex items-center gap-3 hover:bg-action/5 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]">
          <div className="w-9 h-9 rounded-lg bg-action/15 flex items-center justify-center shrink-0">
            <Zap className="w-4.5 h-4.5 text-[var(--action)]" aria-hidden="true" />
          </div>
          <div className="min-w-0 flex-1">
            <h3 className="text-sm font-bold text-[var(--text)]">Guía rápida de benchmarks</h3>
            <p className="text-xs text-[var(--text-muted)]">Mide si un cambio mejora tu juego, en 3 pasos</p>
          </div>
          <ChevronRight className="w-4 h-4 shrink-0 text-[var(--action)] transition-transform duration-200 group-open:rotate-90" aria-hidden="true" />
          <span className="group-open:hidden text-xs font-semibold text-[var(--action)]">Ver guía</span>
          <span className="hidden group-open:inline text-xs font-semibold text-[var(--action)]">Ocultar</span>
        </summary>

        <div className="px-4 pb-4">

        {/* Explicación del historial */}
        <div className="mb-6 p-4 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
          <h4 className="text-sm font-bold text-[var(--text)] mb-1">¿Cómo funciona el historial?</h4>
          <p className="text-xs text-[var(--text-muted)] mb-3">
            Cada grabación se guarda sola al analizarla. Nada se compara hasta que tú lo pides:
            eliges los participantes y pulsas «Comparar».
          </p>
          {/* [6.4.C · F04] Dos columnas solo cuando caben: en ventanas estrechas las dos
              tarjetas explicativas se apilan en una. Las demás rejillas de la vista ya
              llevaban su variante `sm:`; esta se había quedado sin ella. */}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div className="p-3 rounded-lg bg-[var(--surface)] border-2 border-[#38bdf8]/30">
              <div className="flex items-center gap-2 mb-2">
                <span className="w-5 h-5 rounded-full bg-[#38bdf8] text-[10px] font-bold text-white flex items-center justify-center">1</span>
                <span className="text-sm font-bold text-[#38bdf8]">Tú eliges qué comparar</span>
              </div>
              <p className="text-xs text-[var(--text-muted)]">
                Marca una prueba como referencia y otra como candidata, en el orden que quieras.
                Cada lado puede llevar varias pruebas para comparar conjuntos.
              </p>
            </div>
            <div className="p-3 rounded-lg bg-[var(--surface)] border-2 border-[var(--border)]">
              <div className="flex items-center gap-2 mb-2">
                <span className="w-5 h-5 rounded-full bg-[var(--text-muted)] text-[10px] font-bold text-white flex items-center justify-center">10</span>
                <span className="text-sm font-bold text-[var(--text)]">Las 10 últimas</span>
              </div>
              <p className="text-xs text-[var(--text-muted)]">
                Se conservan hasta 10 grabaciones por historial. Al superar ese límite, se
                conserva el conjunto de grabaciones más recientes.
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
                Esa grabación queda guardada y podrás seleccionarla después para comparar.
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
                Elige los participantes y pulsa <strong className="text-[var(--action)]">Comparar</strong>.
                Entonces verás qué cambió entre las grabaciones y qué se puede afirmar con
                ellas: no todo cambio medido basta para concluir que una configuración es mejor.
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
              Cada grabación se guarda sola al analizarla. <strong className="text-[var(--text)]">No se compara nada
              automáticamente</strong>: tú eliges los participantes y pulsas «Comparar».
            </li>
            <li>
              Se conservan hasta <strong className="text-[var(--text)]">10 grabaciones por historial</strong>. Al superar ese límite, se
              conserva el conjunto de grabaciones más recientes. Las demás historias no se tocan.
            </li>
            <li>
              Si quieres empezar una serie limpia, pulsa <strong className="text-[var(--text)]">Borrar historial</strong>. Los otros juegos no se tocan.
            </li>
            <li>
              Al comparar eliges <strong className="text-[var(--text)]">una o varias pruebas por lado</strong>: una por lado enfrenta esas dos; varias comparan el conjunto. El historial de <strong className="text-[var(--text)]">Comparaciones</strong> guarda las comparaciones que decidas conservar.
            </li>
          </ul>
        </div>

        {/* Ejemplo */}
        <div className="mt-6 p-4 rounded-lg bg-gradient-to-r from-[#38bdf8]/10 to-caution/10 border border-[var(--border)]">
          <h4 className="text-sm font-bold text-[var(--text)] mb-3">Ejemplo práctico</h4>
          <div className="space-y-2 text-xs text-[var(--text-muted)]">
            <div className="flex items-center gap-2">
              <span className="text-[var(--compatible)] font-bold">✓</span>
              <span>Grabación 1: Palworld sin optimizar → 60 FPS → queda guardada como una <strong className="text-[#38bdf8]">prueba</strong></span>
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
              {/* T2: la comparación solo ocurre al pulsarla. «Aparece sola» describía un
                  flujo anterior y contradecía el selector real. */}
              <span>Eliges la Grabación 2 como candidata y la Grabación 1 como referencia, y pulsas «Comparar» → <strong className="text-[var(--compatible)]">+16.7 % de FPS</strong>; si esa diferencia supera el margen y el resto de métricas acompañan, la evaluación dirá que una grabación rinde mejor. Si no, lo dirá como mixto, parcial o dentro del margen.</span>
            </div>
          </div>
        </div>
        </div>
      </details>

      </>
      )}

      {/* Cuadro de confirmación (estilo de la app, no el nativo) */}
      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}
    </div>
  );
}
