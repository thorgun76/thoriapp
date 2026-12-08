import { useState } from 'react';
import { AlertCircle, Check, ChevronDown, Info, Scale } from 'lucide-react';
import type {
  EstadoDeComparabilidad,
  EstadoGlobalDeGrupo,
  EvaluacionGlobal,
  GroupComparison,
  MotivoDeExclusion,
  RecuentoDeGrabaciones,
  VeredictoDeGrupo,
} from '../lib/types';

/**
 * Resultado de comparar **grupos** de grabaciones (varias por configuración).
 *
 * Existe porque comparar una grabación contra otra no distingue una mejora real del
 * ruido del juego: dos partidas idénticas se separan fácilmente un 6 %. Con 3 o más
 * por lado el backend da un intervalo de confianza, y aquí se traduce a un veredicto
 * de tres estados en vez de dos: «no concluyente» es una respuesta válida.
 */

/** Icono y colores por veredicto, con el mismo lenguaje visual que el resto de la app. */
const STYLES: Record<
  VeredictoDeGrupo,
  { box: string; text: string; Icon: typeof Check; word: string }
> = {
  mejora: {
    box: 'bg-compatible/10 border-compatible/40',
    text: 'text-[var(--compatible)]',
    Icon: Check,
    word: 'Mejora',
  },
  empeora: {
    box: 'bg-error/10 border-error/40',
    text: 'text-[var(--error)]',
    Icon: AlertCircle,
    word: 'Empeora',
  },
  no_concluyente: {
    box: 'bg-[var(--bg)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: Scale,
    word: 'No concluyente',
  },
  datos_insuficientes: {
    box: 'bg-[var(--bg)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: Info,
    word: 'Faltan grabaciones',
  },
};

/**
 * Presentación del **estado global**. La decisión es de Rust: aquí solo se elige color,
 * icono y redacción a partir del código, sin mirar ninguna métrica.
 *
 * Ninguno de estos textos afirma equivalencia, causalidad ni reproducibilidad; en
 * particular `no_concluyente` dice que no se demostró un cambio, no que no lo haya.
 */
const ESTADOS: Record<
  EstadoGlobalDeGrupo,
  { box: string; text: string; Icon: typeof Check; titulo: string; detalle: string }
> = {
  favorable: {
    box: 'bg-compatible/10 border-compatible/40',
    text: 'text-[var(--compatible)]',
    Icon: Check,
    titulo: 'Todas las métricas concluyentes mejoran',
    detalle: 'Conviene la candidata, en lo que se pudo evaluar.',
  },
  desfavorable: {
    box: 'bg-error/10 border-error/40',
    text: 'text-[var(--error)]',
    Icon: AlertCircle,
    titulo: 'Todas las métricas concluyentes empeoran',
    detalle: 'Conviene la referencia, en lo que se pudo evaluar.',
  },
  mixto: {
    box: 'bg-[var(--bg)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: Scale,
    titulo: 'Unas métricas mejoran y otras empeoran',
    detalle:
      'No hay ganadora: elegir una métrica para decidir sería inventar el criterio. Mira cada línea antes de cambiar nada.',
  },
  parcial: {
    box: 'bg-[var(--bg)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: Info,
    titulo: 'Se pudo concluir solo en parte de las métricas',
    detalle:
      'Se afirma el cambio de lo evaluado y no se corona ganadora: falta parte del cuadro.',
  },
  no_concluyente: {
    box: 'bg-[var(--bg)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: Scale,
    titulo: 'No se ha demostrado un cambio',
    detalle:
      'El cambio no supera el margen práctico. Eso no significa que las dos configuraciones rindan igual.',
  },
  datos_insuficientes: {
    box: 'bg-[var(--bg)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: Info,
    titulo: 'Faltan grabaciones para concluir',
    detalle: 'Hacen falta 3 por lado y por métrica. Repite la medición.',
  },
};

/**
 * Rótulo principal de cada métrica en la tabla.
 *
 * [6.4.D] Se usan los nombres breves como etiqueta: en una columna estrecha, «1 % de los
 * peores frames» empujaba las cifras y partía la fila. El significado completo no se
 * pierde: `EXPLICACION` lo dice en el detalle de cada métrica.
 */
const NOMBRES: Record<string, string> = {
  avg_fps: 'FPS promedio',
  fps1_percent_low: '1 % low',
  fps01_percent_low: '0,1 % low',
};

/** Denominación explicativa completa, para el detalle desplegable de cada métrica. */
const EXPLICACION: Record<string, string> = {
  avg_fps: 'Frames por segundo de media.',
  fps1_percent_low: '1 % de los peores frames: el 1 % de imágenes más lentas.',
  fps01_percent_low: '0,1 % de los peores frames: el 0,1 % de imágenes más lentas.',
};

const fmt = (n: number, dec = 1) => n.toFixed(dec).replace('.', ',');

/**
 * Grabaciones válidas mínimas por lado para que Rust calcule intervalo.
 *
 * Espeja `MIN_RUNS` de `src-tauri/src/stats.rs`. Se declara aquí porque el frontend no
 * recibe esa constante por IPC: solo recibe sus **efectos** (ausencia de intervalo y
 * veredicto de datos insuficientes). No decide ningún cálculo ni veredicto; únicamente
 * elige cuándo mostrar el aviso de «graba más veces», que Rust sigue gobernando.
 */
const MIN_RUNS_UI = 3;

/**
 * Concordancia de número para los recuentos.
 *
 * [C.1.D.2 · F1] El texto se lee como una frase («1 grabación de referencia y 2
 * candidatas»), no como un paréntesis comodín. Solo distingue singular de plural: el cero
 * también va en plural («0 candidatas»), que es como se dice en castellano.
 */
function plural(n: number, singular: string, plural_: string): string {
  return `${n} ${n === 1 ? singular : plural_}`;
}

/** Envuelve el icono del veredicto para no repetir el tamaño y el `shrink-0`. */
function Icono({ Icon }: { Icon: typeof Check }) {
  return <Icon className="w-5 h-5 shrink-0" />;
}

export function GroupComparisonCard({
  rows,
  etiquetas,
  evaluacion,
}: {
  rows: GroupComparison[];
  /**
   * Estado global decidido por Rust. Sin él no se pinta ningún veredicto de conjunto:
   * reconstruirlo aquí a partir de las métricas sería volver a la autoridad del frontend.
   */
  evaluacion?: EvaluacionGlobal | null;
  /**
   * Nombres de los dos grupos. Aquí se comparan **varias** pruebas por lado, así que no
   * se puede hablar de una «Prueba N» concreta: las etiquetas dicen qué lado es cuál
   * («antes del cambio» / «después del cambio»), que es lo que de verdad representa.
   *
   * [F5.B] Si el llamador no las da, el valor por defecto nombra **grupos** («Grupo de
   * referencia» / «Grupo candidato»), no momentos. Antes decía «Antes»/«Después», que
   * describe una cronología y no lo que se compara: el lado de referencia es la
   * configuración de partida, no necesariamente la más antigua, y ninguna de las dos
   * etiquetas decía de qué lado del veredicto estaba cada columna. Las etiquetas
   * explícitas del llamador se respetan tal cual.
   */
  etiquetas?: { antes: string; despues: string };
}) {
  const et = etiquetas ?? { antes: 'Grupo de referencia', despues: 'Grupo candidato' };

  /**
   * Ruido dentro de una misma grabación: cuánto varía la métrica entre pasadas de la
   * MISMA configuración. Se da el lado peor de los dos para no enseñar el más halagüeño.
   * Sin dato se dice «—»: no se rellena con cero.
   */

  if (!rows.length) return null;

  // 5.4.2.D: el veredicto **global** ya no es el del FPS medio. Lo decide Rust
  // (`evaluar_conjunto`) y aquí solo se pinta su código. `principal` se conserva para la
  // línea descriptiva de cada métrica, no para decidir nada.
  const principal = rows.find((r) => r.metric === 'avg_fps') ?? rows[0];
  /**
   * [C.1.D.2 · F1] Cuántas grabaciones hay **en cada lado**, para el texto descriptivo.
   *
   * Antes se usaba `Math.min(referencia.validas, candidata.validas)` de **una** métrica, y
   * eso mezclaba dos conceptos distintos:
   *
   *  - `presentadas` = lo que el usuario eligió. Es el dato que describe la composición y
   *    es estable entre métricas (`presentadas: valores.len()` en Rust).
   *  - `validas` = lo que entró **en esa métrica concreta**. Una grabación sin 0,1 % low
   *    sigue siendo una grabación, pero no cuenta como válida para esa métrica.
   *
   * Con dos candidatas donde una no aporta un percentil, el texto afirmaba «1 grabación por
   * lado»: una cifra más restrictiva que la selección real. Se toma `presentadas`, que es el
   * recuento acreditado de la selección evaluada, y no se calcula ningún nuevo estadístico.
   *
   * `principal` se conserva como fuente porque el recuento de presentadas es el mismo en
   * todas las métricas del mismo resultado; no se agrega entre filas para no inventar una
   * cifra que Rust no dijo.
   */
  const grabacionesReferencia = principal.referencia.presentadas;
  const grabacionesCandidata = principal.candidata.presentadas;

  /**
   * Válidas por lado en la métrica principal. Alimenta **solo** el aviso de suficiencia,
   * porque es lo que Rust mira para decidir si calcula intervalo (`MIN_RUNS`).
   */
  const minimoValidoPrincipal = Math.min(
    principal.referencia.validas,
    principal.candidata.validas
  );
  const global = evaluacion?.estado ? ESTADOS[evaluacion.estado] : null;
  // El detalle del estado global no siempre es el del margen: si el hardware declarado es
  // el motivo, decir que «el cambio no supera el margen» sería falso. Se explica la causa
  // real, y solo se habla del margen cuando no hay una causa de hardware que lo explique.
  const detalleGlobal = !global
    ? ''
    : evaluacion?.estado === 'no_concluyente'
      ? detalleGlobalNoConcluyente(rows)
      : global.detalle;
  // Las pérdidas observadas se enseñan aunque el global no concluya.
  const perdidas = evaluacion?.concluyentes_en_contra ?? [];
  const ganadas = evaluacion?.concluyentes_a_favor ?? [];

  return (
    <section className="mb-6 p-5 rounded-2xl bg-[var(--surface)] border border-[var(--border)]">
      <div className="flex items-start justify-between gap-4 mb-4">
        <div className="min-w-0">
          <p className="text-[11px] font-bold uppercase tracking-[0.14em] text-[var(--text-dim)] mb-1">
            Comparación de varias pruebas
          </p>
          <h3 className="text-lg font-bold text-[var(--text)]">
            ¿El cambio es real o es ruido?
          </h3>
          <p className="text-xs text-[var(--text-muted)] mt-1 leading-relaxed">
            {plural(grabacionesReferencia, 'grabación', 'grabaciones')} de referencia y{' '}
            {plural(grabacionesCandidata, 'candidata', 'candidatas')}. Se compara la{' '}
            <strong>mediana</strong> de cada grupo, no la mejor ni la peor sesión.
          </p>
        </div>
      </div>

      {/* Estado del CONJUNTO: código de Rust, nunca deducido de una métrica. */}
      {global && evaluacion && (
        <div className={`p-4 rounded-xl border ${global.box} mb-4`} data-estado-global={evaluacion.estado}>
          <p className={`flex items-center gap-2 font-bold ${global.text}`}>
            <Icono Icon={global.Icon} />
            {global.titulo}
          </p>
          <p className="mt-2 text-xs text-[var(--text)] leading-relaxed">
            {detalleGlobal}
          </p>

          {/* Las pérdidas se conservan aunque el global no concluya: son el dato más
              accionable de un resultado mixto o parcial. */}
          {(ganadas.length > 0 || perdidas.length > 0) && (
            <ul className="mt-3 space-y-1.5 text-[12px] text-[var(--text-muted)]">
              {ganadas.length > 0 && (
                <li>
                  Mejoran: {ganadas.map((m) => NOMBRES[m] ?? m).join(', ')}.
                </li>
              )}
              {perdidas.length > 0 && (
                <li className="text-[var(--error)]">
                  Empeoran: {perdidas.map((m) => NOMBRES[m] ?? m).join(', ')}.
                </li>
              )}
            </ul>
          )}

          {/* Lo que quedó fuera y por qué. Sin esto, un «parcial» parece un fallo. */}
          {(evaluacion.sin_datos_suficientes.length > 0 ||
            evaluacion.no_comparables.length > 0 ||
            evaluacion.sin_peso_en_el_conjunto.length > 0) && (
            <p className="mt-2 text-[12px] text-[var(--text-muted)] leading-relaxed">
              {evaluacion.sin_datos_suficientes.length > 0 && (
                <>Sin datos suficientes: {evaluacion.sin_datos_suficientes.map((m) => NOMBRES[m] ?? m).join(', ')}. </>
              )}
              {evaluacion.no_comparables.length > 0 && (
                <>No comparables: {evaluacion.no_comparables.map((m) => NOMBRES[m] ?? m).join(', ')}. </>
              )}
              {evaluacion.sin_peso_en_el_conjunto.length > 0 && (
                <>
                  {evaluacion.sin_peso_en_el_conjunto.map((m) => NOMBRES[m] ?? m).join(', ')}: se
                  muestra su resultado, pero todavía no decide el conjunto porque no hay un
                  criterio acreditado para juzgarlo.
                </>
              )}
            </p>
          )}

          {evaluacion.comparabilidad !== 'compatible' && (
            <p className="mt-2 text-[12px] text-[var(--text-muted)] leading-relaxed">
              {evaluacion.comparabilidad === 'desconocido'
                ? 'No consta que las condiciones fueran las mismas: falta información, no es que coincidan.'
                : 'Las condiciones no coinciden: el cambio medido mezcla más cosas que el cambio.'}
            </p>
          )}
        </div>
      )}

      {/* Los percentiles, uno por línea: son la otra mitad del resultado y una mejora
          de promedio con peores 1 % lows es justo lo que hay que ver.

          [6.4.D] La tabla anterior metía seis columnas —incluido un `dl` de tres
          conceptos dentro de «Intervalo 95 %»— en el ancho de la tarjeta, así que
          «Cambio» y «Veredicto» quedaban pegadas y la última columna desbordaba. Ahora:

           · Columnas con anchos relativos y separación real entre Cambio y Veredicto.
           · El veredicto va bajo la métrica, con los descartes, no como columna estrecha.

          [6.4.D · F02] El intervalo del 95 % **vuelve a la tabla**, en su propia columna y
          junto a la métrica a la que pertenece. La primera implementación lo escondió en el
          desplegable aunque estuviera calculado, y el intervalo es justo lo que permite leer
          si una diferencia es sostenible: no puede estar a un clic. Lo que sigue plegado es
          lo especializado —margen exigido, ruido intragrabación, variación entre
          grabaciones y la explicación extensa—, que no se necesita para interpretar la
          fila pero sí para auditar el criterio.

          Nada se elimina: todo está a un control de distancia y el estado sigue visible. */}
      {rows.length > 1 && (
        <div className="overflow-x-auto">
          <div className="min-w-[560px]">
            <div
              className="grid grid-cols-[1.2fr_0.7fr_0.7fr_0.75fr_1.05fr] gap-3 px-2 pb-2 border-b border-[var(--border)] text-[12px] font-semibold uppercase tracking-wide"
              data-testid="cabecera-grupo"
            >
              <span className="text-[var(--text-dim)]">Métrica</span>
              <span className="text-right" style={{ color: 'var(--serie-referencia)' }}>
                {et.antes}
              </span>
              <span className="text-right" style={{ color: 'var(--serie-candidata)' }}>
                {et.despues}
              </span>
              <span className="text-right text-[var(--text-dim)]">Cambio</span>
              <span className="text-right text-[var(--text-dim)]">Estado por métrica</span>
            </div>
            {/* El intervalo se rotula una vez, sobre la columna que lo contiene. */}
            <p className="px-2 pb-1 text-[12px] text-[var(--text-dim)]">
              El intervalo del 95 % de cada métrica aparece en su fila, bajo el cambio.
            </p>
            <div className="divide-y divide-[var(--border)]">
              {rows.map((r) => (
                <FilaGrupal key={r.metric} r={r} />
              ))}
            </div>
          </div>
        </div>
      )}

      {/* El intervalo es una estimación condicionada; se dice una sola vez, con la tabla. */}
      {rows.some((r) => r.variacion.incertidumbre_bootstrap_percent) && (
        <p className="mt-3 text-[12px] text-[var(--text-muted)] leading-relaxed">
          El intervalo del 95 % describe <strong>estas</strong> grabaciones y el margen
          exigido es el de cada métrica: no demuestra que el resultado se repita.
        </p>
      )}

      {/* [C.1.D.2 · F1] Esta advertencia **no** es el recuento descriptivo de arriba: es la
          condición de suficiencia de Rust (`MIN_RUNS`, src-tauri/src/stats.rs:776), que se
          evalúa sobre los valores **válidos de la métrica** (`a.len()`, `d.len()`). Aquí se
          reproduce con `validas` de la métrica principal para seguir avisando en el mismo
          caso en que Rust no calcula intervalo. Se deja explícito y no se reutiliza
          `presentadas`: son dos conceptos distintos y mezclarlos ocultaría el aviso. */}
      {minimoValidoPrincipal < MIN_RUNS_UI && (
        <p className="mt-3 text-[12px] text-[var(--text-muted)] flex items-start gap-1.5 leading-relaxed">
          <Info className="w-3.5 h-3.5 shrink-0 mt-0.5" />
          Con menos de 3 grabaciones por lado no se puede separar el efecto del cambio
          del ruido del juego. Graba la misma escena varias veces antes y después.
        </p>
      )}
    </section>
  );
}

/** Ruido dentro de una misma grabación, por el lado peor (no el más halagüeño). */
function ruidoIntra(r: GroupComparison): string {
  const vals = [
    r.variacion.ruido_intragrabacion_referencia_percent,
    r.variacion.ruido_intragrabacion_candidata_percent,
  ].filter((v): v is number => v != null);
  return vals.length ? `${fmt(Math.max(...vals))} %` : '—';
}

/** Variación entre grabaciones repetidas de la misma configuración, por lado. */
function entreGrabaciones(r: GroupComparison): string {
  const v = r.variacion.variabilidad_entre_grabaciones_percent;
  if (v == null) return '—';
  return `${fmt(v.referencia_percent)} % / ${fmt(v.candidata_percent)} %`;
}

/**
 * Una métrica del resultado de grupo.
 *
 * [6.4.D] Existe como componente propio porque la tabla pasó de seis columnas apretadas a
 * cinco legibles y los cuatro datos estadísticos se pliegan **por métrica**. La fila
 * conserva todo lo que mostraba la tabla anterior:
 *
 *  · las medianas de cada lado y el cambio observado (una cifra, sin juicio de color);
 *  · el veredicto de la métrica, con sus descartes, en su propia celda —ya no comparte
 *    columna con el cambio, que era lo que los pegaba;
 *  · intervalo del 95 %, margen exigido, ruido en una misma grabación y variación entre
 *    grabaciones, en un desplegable con `aria-expanded` y control por teclado.
 *
 * La frase completa de `textoVeredicto` deja de vivir solo en el `title`: se muestra al
 * desplegar, así que existe para teclado, para táctil y para lectores de pantalla. El
 * `title` se conserva como pista del ratón, no como único acceso.
 */
function FilaGrupal({ r }: { r: GroupComparison }) {
  const [abierta, setAbierta] = useState(false);
  const s = STYLES[r.veredicto] ?? STYLES.no_concluyente;
  const descartes = textoDescartes(r);
  const incertidumbre = r.variacion.incertidumbre_bootstrap_percent;
  const idDetalle = `grupo-detalle-${r.metric}`;

  return (
    <div className="py-2.5 px-2">
      <div className="grid grid-cols-[1.2fr_0.7fr_0.7fr_0.75fr_1.05fr] gap-3 items-baseline">
        <div className="min-w-0">
          <p className="text-[13px] font-semibold text-[var(--text)] leading-tight">
            {NOMBRES[r.metric] ?? r.metric}
          </p>
          {/*
            [6.4.D · UX-04] El control va **debajo del nombre de su métrica**, en la
            primera columna.

            Antes vivía en una segunda cuadrícula con un hueco `aria-hidden` delante, para
            empujarlo a partir de la segunda columna: en pantalla real aparecía desplazado
            hacia el espacio entre «Métrica» y «Referencia», sin pertenecer visualmente a
            ninguna de las dos. Aquí queda alineado a la izquierda con el nombre que
            describe, y todos los controles de la tabla comparten el mismo eje.

            Sigue siendo un `<button>` nativo, con `aria-expanded`/`aria-controls` y
            `focus-visible` intactos.
          */}
          <button
            type="button"
            onClick={() => setAbierta((v) => !v)}
            aria-expanded={abierta}
            aria-controls={idDetalle}
            className="mt-1 inline-flex items-center gap-1 rounded px-1.5 py-0.5 -ml-1.5 text-[12px] font-semibold text-[var(--action)] hover:bg-[var(--action)]/10 hover:underline underline-offset-2 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
            title={textoVeredicto(r)}
          >
            <ChevronDown
              className={`h-3.5 w-3.5 shrink-0 motion-safe:transition-transform motion-safe:duration-200 ${abierta ? 'rotate-180' : ''}`}
              aria-hidden="true"
            />
            {abierta ? 'Ocultar detalle del criterio' : 'Ver detalle del criterio'}
          </button>
        </div>
        <p className="text-right text-[20px] font-bold tabular-nums leading-none text-[var(--text)]">
          {r.mediana_referencia == null ? '—' : fmt(r.mediana_referencia)}
        </p>
        <p className="text-right text-[20px] font-bold tabular-nums leading-none text-[var(--text)]">
          {r.mediana_candidata == null ? '—' : fmt(r.mediana_candidata)}
        </p>
        {/* Cambio observado: solo la cifra y su sentido. El color NO sale del signo. */}
        <div className="text-right">
          <p className="text-[20px] font-bold tabular-nums leading-none text-[var(--text)]">
            {r.change_percent == null
              ? '—'
              : `${r.change_percent >= 0 ? '+' : ''}${fmt(r.change_percent)} %`}
          </p>
          {/* [6.4.D · F02] El intervalo del 95 %, visible y pegado a su métrica. Sin él, un
              «+32,3 %» parece una mejora; con él se ve si el rango deja el cero dentro. */}
          <p
            className="text-[12px] tabular-nums text-[var(--text-muted)] leading-tight"
            data-testid={`intervalo-${r.metric}`}
          >
            {/* Sin intervalo calculado se dice con «—», igual que el resto de ausencias:
                no se escribe un cero ni se deja el hueco vacío. */}
            {incertidumbre == null
              ? '—'
              : `${fmt(incertidumbre.bajo_percent)} a ${fmt(incertidumbre.alto_percent)} %`}
          </p>
        </div>
        {/* La redacción del veredicto de esta métrica vive en TypeScript; el código de
            Rust solo elige el texto y el color de la celda. */}
        <div className="text-right">
          <span className={`text-[12px] font-bold inline-block px-2 py-0.5 rounded-md ${s.box} ${s.text}`}>
            {s.word}
          </span>
        </div>
      </div>

      {/* Descartes: a la vista, no solo en el `title`. Son información accionable. */}
      {descartes.length > 0 && (
        <ul className="mt-1 grid grid-cols-[1.35fr_3.65fr] gap-3">
          <li aria-hidden="true" />
          <li className="text-[12px] text-[var(--text-muted)] leading-relaxed">
            {descartes.map((frase) => (
              <span key={frase} className="block">
                {frase}
              </span>
            ))}
          </li>
        </ul>
      )}

      {/* [6.4.D · F02] Aquí queda lo especializado que **no** hace falta para interpretar la
          fila: el margen exigido, el ruido de una misma grabación, la variación entre
          grabaciones y la explicación extensa del veredicto. El intervalo del 95 % ya está
          en la tabla y no se repite. */}
      {/* [6.4.D · UX-04] El contenido desplegado conserva el ancho completo: es una
          explicación, no una columna de la tabla. */}
      {abierta && (
        <div className="mt-1.5">
          <div id={idDetalle} className="rounded-lg border border-[var(--border)] bg-[var(--bg)] px-3 py-2 space-y-1.5">
          {/* El significado completo de la métrica, que en la fila va abreviada. */}
          {EXPLICACION[r.metric] && (
            <p className="text-[12px] text-[var(--text-dim)] leading-relaxed">
              {EXPLICACION[r.metric]}
            </p>
          )}
          {/* La frase que antes solo existía en el `title`, ahora legible sin ratón. */}
          <p className="text-[13px] text-[var(--text)] leading-relaxed" data-testid={`motivo-${r.metric}`}>
            {textoVeredicto(r)}
          </p>
          {/* Cuatro conceptos distintos, nombrados por separado: el intervalo que
              estima la diferencia con estas grabaciones, el margen que se exige, lo
              que cambia entre dos pasadas de la MISMA configuración y lo que cambia
              entre grabaciones. Fundirlos en una cifra daría a entender que el
              intervalo ya incluye el ruido del juego. */}
          <dl className="grid grid-cols-1 sm:grid-cols-2 gap-x-4 gap-y-1.5 text-[12px] leading-snug">
            <div className="flex items-baseline justify-between gap-2">
              <dt className="text-[var(--text-dim)]">Margen exigido</dt>
              <dd className="tabular-nums text-[var(--text)]">
                {r.variacion.margen_practico_percent == null
                  ? '—'
                  : `${fmt(r.variacion.margen_practico_percent)} %`}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-2">
              <dt className="text-[var(--text-dim)]">Ruido en una misma grabación</dt>
              <dd className="tabular-nums text-[var(--text)]">{ruidoIntra(r)}</dd>
            </div>
            <div className="flex items-baseline justify-between gap-2">
              <dt className="text-[var(--text-dim)]">Variación entre grabaciones</dt>
              <dd className="tabular-nums text-[var(--text)]">{entreGrabaciones(r)}</dd>
            </div>
          </dl>
          </div>
        </div>
      )}
    </div>
  );
}


/**
 * ¿Hay evidencia suficiente para que el veredicto de una sola comparación valga?
 *
 * La tarjeta de arriba (una grabación contra otra) sigue siendo útil como pista, pero
 * cuando el grupo dice «no concluyente» no puede quedarse un «Gana la grabación
 * nueva» al lado: el usuario leería solo el titular optimista.
 */
/**
 * Qué grabaciones se descartaron y por qué, en una frase.
 *
 * Los recuentos (`presentadas`, `validas`) y los motivos (`no_finito`, `no_positivo`) los
 * decide Rust; aquí solo se redactan. Sin esto la pantalla decía «faltan grabaciones» sin
 * decir que algunas **se presentaron y se descartaron**, que es información distinta:
 * faltan datos no es lo mismo que haber descartado un dato que no era válido.
 */
const MOTIVOS: Record<MotivoDeExclusion, string> = {
  no_finito: 'no era un número válido',
  no_positivo: 'no era un valor positivo',
};

function textoDescartes(r: GroupComparison): string[] {
  const partes: string[] = [];
  const lados: Array<[string, RecuentoDeGrabaciones]> = [
    ['referencia', r.referencia],
    ['candidata', r.candidata],
  ];
  for (const [nombre, cuenta] of lados) {
    const excluidas = cuenta.presentadas - cuenta.validas;
    if (excluidas <= 0) continue;
    const motivos = (cuenta.exclusiones ?? [])
      .filter((e) => e.cuantas > 0)
      .map((e) => `${e.cuantas} porque el valor ${MOTIVOS[e.motivo] ?? e.motivo}`)
      .join(' y ');
    partes.push(
      `En la ${nombre} se descart${excluidas === 1 ? 'ó' : 'aron'} ${excluidas} de ${cuenta.presentadas}${motivos ? ` (${motivos})` : ''}.`
    );
  }
  return partes;
}

/** Redacción del veredicto. Vive aquí (frontend), no en Rust: el backend manda códigos. */
/**
 * Estado del **hardware declarado** según lo que ya decidió Rust, o `null` si este
 * resultado no lo trae entre sus condiciones.
 *
 * Se busca **esa** condición por su nombre. Deducirla de `EvaluacionGlobal.comparabilidad`
 * sería mentir: ese campo es el peor estado de **todas** las condiciones, así que un
 * comando distinto o un esquema de instantánea distinto lo bajarían a `incompatible` sin
 * que el hardware tenga nada que ver. Es la misma política que `stats.rs`
 * (`hardware_no_acredita`): solo la condición `hardware_declarado` decide aquí.
 *
 * `null` significa «no consta esta condición», que **no** es `compatible`: no se acredita
 * nada a partir de su ausencia.
 */
function estadoDelHardware(r: GroupComparison): EstadoDeComparabilidad | null {
  const condiciones = r.comparabilidad ?? [];
  for (const c of condiciones) {
    if (c.condicion === 'hardware_declarado') return c.estado;
  }
  return null;
}

/**
 * Detalle del estado global `no_concluyente`, según por qué no se concluyó.
 *
 * El global se neutraliza cuando **alguna** métrica tenía el hardware sin acreditar, así
 * que el resumen no puede seguir diciendo que el cambio no supera el margen: eso describe
 * el caso estadístico y no el caso del hardware.
 *
 * El peor estado manda, igual que en Rust: `incompatible` es más concluyente que
 * `desconocido`, porque uno dice que el equipo era otro y el otro que no se sabe.
 */
function detalleGlobalNoConcluyente(rows: GroupComparison[]): string {
  const estados = rows.map(estadoDelHardware);
  if (estados.includes('incompatible')) {
    return 'El hardware declarado es diferente entre las dos pruebas, así que las diferencias observadas no se pueden atribuir al cambio. Se muestran las cifras medidas.';
  }
  if (estados.includes('desconocido')) {
    return 'No hay información suficiente para acreditar la compatibilidad del hardware declarado, así que las diferencias observadas no se pueden atribuir al cambio. Se muestran las cifras medidas.';
  }
  return ESTADOS.no_concluyente.detalle;
}

/**
 * Explicación de una métrica **no concluyente** cuando el hardware no acredita que las dos
 * pruebas se midieran en lo mismo.
 *
 * El veredicto `no_concluyente` lo puso Rust neutralizando un resultado que sí era
 * estadísticamente claro, así que atribuirlo al margen —y aconsejar «repite para separar el
 * efecto del ruido»— sería falso además de inútil: por más grabaciones que se añadan, el
 * equipo declarado seguirá siendo otro o seguirá sin acreditarse. Se dice lo que pasa y se
 * enmarcan las cifras como lo que son, observaciones.
 *
 * `null` si el hardware no permite explicar el resultado (compatible, o la condición no
 * consta): entonces manda la explicación estadística de siempre.
 */
function explicacionPorHardware(
  r: GroupComparison,
  nombres: string,
  signo: string
): string | null {
  const estado = estadoDelHardware(r);
  if (estado === 'incompatible') {
    return `No concluyente en ${nombres}: el hardware declarado es diferente entre las dos pruebas, así que la diferencia observada (${signo}) no se puede atribuir al cambio. Las cifras se conservan como observación.`;
  }
  if (estado === 'desconocido') {
    return `No concluyente en ${nombres}: no hay información suficiente para acreditar la compatibilidad del hardware declarado, así que la diferencia observada (${signo}) no se puede atribuir al cambio. Las cifras se conservan como observación.`;
  }
  return null;
}

function textoVeredicto(r: GroupComparison): string {
  const nombres = NOMBRES[r.metric] ?? r.metric;
  if (r.veredicto === 'datos_insuficientes') {
    const faltan = Math.max(0, 3 - Math.min(r.referencia.validas, r.candidata.validas));
    return `Faltan grabaciones para concluir en ${nombres}: hacen falta 3 por lado y faltan ${faltan}. Con menos, cualquier diferencia puede ser casualidad.`;
  }
  const cambio = r.change_percent;
  if (cambio == null) {
    return `No se pudo calcular el cambio en ${nombres}.`;
  }
  const signo = `${cambio >= 0 ? '+' : ''}${fmt(cambio)} %`;
  if (r.veredicto === 'mejora') return `Mejora en ${nombres}: ${signo}.`;
  if (r.veredicto === 'empeora') return `Empeora en ${nombres}: ${signo}.`;
  // No concluyente: primero, si el motivo es el hardware. Solo si no lo es se habla del
  // margen, que es la explicación estadística legítima y **no** la única posible.
  const porHardware = explicacionPorHardware(r, nombres, signo);
  if (porHardware) return porHardware;
  return `No concluyente en ${nombres}: el cambio medido es ${signo} y no supera el margen. Repite la prueba para separar el efecto del ruido.`;
}
