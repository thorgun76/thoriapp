import { useId, useState, type ReactNode } from 'react';
import {
  ArrowLeft,
  Check,
  ChevronDown,
  Clock,
  FileText,
  FlaskConical,
  Gamepad2,
  HelpCircle,
  Layers,
  Terminal,
} from 'lucide-react';
import type {
  ApoyoDeMetricas,
  Benchmark,
  ContabilidadDeMuestras,
  IdentidadParaFicha,
  MotivoSinCalentamiento,
} from '../lib/types';
import { etiquetaPrueba, sufijoOrigen } from '../lib/pruebaLabel';
import { textoDeDuracion } from '../lib/duracion';
import { fmtDuration, formatTimestamp } from '../lib/format';
import { formatearCifra } from '../lib/presentacionEvaluacion';
import { InstantaneaCard } from './InstantaneaCard';

/**
 * Detalle individual de **una** grabación (C.1.D.3).
 *
 * ## Qué es y qué no es
 *
 * Es una vista de **consulta**. Enseña lo que consta de una grabación guardada —identidad
 * registrada, cifras, muestras, configuración, trazabilidad y notas— y nada más. Abrirla
 * **no** selecciona, **no** evalúa, **no** compara, **no** guarda y **no** borra: no tiene
 * IPC propio ni estado de negocio. Consultar no es elegir.
 *
 * Lo que deliberadamente **no** hace, porque no está acreditado por el contrato:
 *
 *  - No calcula métricas nuevas (ni estabilidad, ni índices, ni puntuaciones derivadas).
 *  - No clasifica cualitativamente el rendimiento («muy estable», «regular»…) ni emite
 *    veredicto alguno.
 *  - No reconstruye `contabilidad_muestras` ni `apoyo_metricas` si faltan, ni convierte su
 *    ausencia en ceros.
 *  - No inventa metodología, temporalidad, hardware ni configuración.
 *  - No pinta gráficos ni el diagnóstico de shaders: son otras superficies.
 *
 * ## Por qué la copia de lectura llega por prop
 *
 * El componente no guarda el `id` para volver a buscarlo en una colección viva. Quien lo
 * abre captura el `Benchmark` y su contexto —una **copia de lectura**— y se lo pasa. Así una
 * actualización del historial, una recogida, una expulsión por retención o la desaparición
 * del origen **no** cambian lo que se está leyendo, y la vista no afirma que algo se borró
 * cuando no tiene prueba de ello.
 */
export interface DetalleGrabacionProps {
  /** Copia de lectura de la grabación abierta. Nunca se rebusca por `id`. */
  bench: Benchmark;
  /**
   * De dónde se abrió. Cambia **una frase** de contexto, nada del contenido.
   *
   * No se usa para deducir nada: en `comparacion_guardada` la evidencia es la que llevaba
   * embebida la comparación al guardarse, y no se consulta el historial vivo ni se
   * reclasifican los participantes.
   */
  procedencia?: 'historial' | 'comparacion_guardada';
  /**
   * Ficha de identidad **emitida por Rust** para esta grabación, tal como la tenía la
   * superficie al abrir el detalle.
   *
   * Ausente = no consta ficha. **No** se asume comparable, no se rellena con una
   * pertenencia inventada y no se reconstruye la política de pertenencia aquí.
   */
  identidad?: IdentidadParaFicha | null;
  /**
   * Estado de la consulta de identidad en la superficie de origen.
   *
   * Distingue «aún se está preguntando» (`pendiente`) de «la pregunta falló» (`fallida`) y
   * de «Rust contestó pero no hay ficha para esta grabación» (`resuelta`). Sin esto los tres
   * casos se leerían igual y una consulta en curso parecería un hecho.
   */
  estadoIdentidad?: 'pendiente' | 'resuelta' | 'fallida';
  /** Copia el comando al portapapeles. Si falta, no se ofrece el botón. */
  onCopy?: (texto: string) => void;
  /**
   * Destino de navegación, separado de la procedencia de la evidencia. Si la comparación
   * de origen deja de estar disponible, el padre puede anunciar el retorno al listado.
   */
  destinoVolver?: 'historial' | 'comparacion' | 'comparaciones';
  /** Vuelve a la superficie de origen. Si el padre ofrece el retorno en su cabecera, se omite. */
  onVolver?: () => void;
}

/**
 * Bloques del detalle. Se rotulan siempre igual para poder recorrerlos de un vistazo.
 *
 * [6.4.D] `plegable` convierte el bloque en un desplegable. El título pasa a ser el control,
 * con `aria-expanded` y `aria-controls`, y el contenido se monta solo cuando está abierto,
 * igual que los demás desplegables de la aplicación.
 *
 * [6.4.D · F01] Antes solo «Trazabilidad» era plegable y las otras cinco secciones se
 * apilaban siempre abiertas: la ficha medía varios miles de píxeles y lo especializado
 * —contabilidad de muestras, trazabilidad, equipo— empujaba fuera de la primera pantalla lo
 * que se consulta de verdad. Ahora casi todas son plegables y la primera pantalla enseña
 * solo lo esencial. Los bloques que se pliegan por defecto pueden abrirse con
 * `abiertoInicial` si algún día conviene; el defecto sigue siendo cerrado.
 *
 * `sinMarco` quita el contenedor con borde y fondo. Se usa para la cabecera de la ficha, que
 * no compite con las tarjetas de cifras.
 */
function Bloque({
  titulo,
  icono,
  children,
  testid,
  plegable = false,
  abiertoInicial = false,
  sinMarco = false,
  resumen,
}: {
  titulo: string;
  icono: ReactNode;
  children: ReactNode;
  testid?: string;
  plegable?: boolean;
  abiertoInicial?: boolean;
  sinMarco?: boolean;
  /**
   * [6.4.D · 7.5] Sumario visible **con el bloque cerrado**.
   *
   * Lo que hace falta para leer las cifras —cuántas muestras y con qué metodología— no
   * puede exigir abrir un desplegable.
   *
   * [6.4.D · F03] Va **dentro** del `<button>` que gobierna el bloque, como segunda línea.
   * Antes se pintaba en un `<p>` hermano, fuera del control: pulsar el resumen no hacía
   * nada y la superficie pulsable se quedaba en la línea del título. No es un segundo botón
   * ni un control anidado; es la misma cabecera, ahora completa.
   */
  resumen?: ReactNode;
}) {
  const [abierto, setAbierto] = useState(abiertoInicial);
  const id = useId();

  if (!plegable) {
    return (
      <section
        className={
          sinMarco
            ? ''
            : 'rounded-xl bg-[var(--surface)] border border-[var(--border)] p-4'
        }
        data-testid={testid}
      >
        <h4 className="mb-2 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">
          {icono}
          {titulo}
        </h4>
        {children}
      </section>
    );
  }

  return (
    <section
      className="rounded-xl bg-[var(--surface)] border border-[var(--border)]"
      data-testid={testid}
    >
      <h4>
        <button
          type="button"
          onClick={() => setAbierto((v) => !v)}
          aria-expanded={abierto}
          aria-controls={id}
          /* [F03] El botón abarca las dos líneas: título y resumen. El bloque es el mismo
             en los dos casos; `block` permite que la primera línea reparta espacio igual
             que antes y que la segunda herede su sangría. */
          className="w-full block px-4 py-3 text-left rounded-xl text-[13px] font-semibold text-[var(--text)] transition-colors hover:bg-[var(--card-hover)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
        >
          <span className="flex items-center justify-between gap-2">
            <span className="flex items-center gap-2">
              {icono}
              {titulo}
            </span>
            <ChevronDown
              className={`h-4 w-4 shrink-0 text-[var(--text-muted)] motion-safe:transition-transform motion-safe:duration-200 ${abierto ? 'rotate-180' : ''}`}
              aria-hidden="true"
            />
          </span>
          {resumen && (
            <span className="mt-0.5 block text-[12px] font-normal text-[var(--text-muted)] leading-relaxed">
              {resumen}
            </span>
          )}
        </button>
      </h4>
      {abierto && (
        <div id={id} className="border-t border-[var(--border)] px-4 pb-4 pt-3">
          {children}
        </div>
      )}
    </section>
  );
}

/** Fila etiqueta / valor. `null` = no consta: se dice, no se deja el hueco vacío. */
/**
 * Par etiqueta/valor de la ficha.
 *
 * [6.4.D · 7.1] Antes la etiqueta iba al extremo izquierdo y el valor al derecho, con todo
 * el ancho de la sección entre ellos: había que recorrer la fila entera con la vista para
 * asociar «Perfil» con su valor. Ahora el valor acompaña a la etiqueta, en columna y
 * pegado, y la cuadrícula del contenedor reparte las columnas.
 */
function Fila({ etiqueta, children }: { etiqueta: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5 min-w-0 py-0.5">
      <span className="text-[11px] font-semibold uppercase tracking-wide text-[var(--text-dim)]">
        {etiqueta}
      </span>
      <span className="text-[13px] text-[var(--text)] break-words">{children}</span>
    </div>
  );
}

/** «No consta», con el mismo tono en todas las ausencias. */
function NoConsta({ children = 'no consta' }: { children?: ReactNode }) {
  return <span className="italic text-[var(--text-dim)]">{children}</span>;
}

/**
 * Texto de la pertenencia **tal como la emitió Rust**.
 *
 * Se usan los cinco valores del contrato sin colapsarlos ni reordenarlos: `acreditada`,
 * `por_nombre`, `pendiente`, `desconocida` y `contradictoria` se describen, no se
 * re-clasifican. La fuerza de cada una la decidió `evidencia_de_identidad_guardada` en
 * Rust; aquí solo se pone en palabras.
 */
const TEXTO_DE_PERTENENCIA: Record<IdentidadParaFicha['pertenencia'], string> = {
  acreditada: 'Acreditada (AppID comprobado)',
  por_nombre: 'Por nombre (sin AppID que lo acredite)',
  pendiente: 'Pendiente de confirmar',
  desconocida: 'Desconocida',
  contradictoria: 'Contradictoria (los datos no coinciden)',
};

/**
 * [T4] Chapa neutra de «Pendiente».
 *
 * Una identidad **pendiente** no es un error ni una pérdida: Rust todavía no la confirmó y
 * la grabación se conserva. Se marca con una chapa de aviso neutra —sin verde de válido ni
 * rojo de error— para que se distinga de un vistazo de lo acreditado, sin cambiar de
 * estado, de IPC ni de contrato.
 */
function ChapaPendiente({ testid }: { testid?: string }) {
  return (
    <span
      className="ml-1 inline-flex items-center rounded-full border border-caution/50 bg-[var(--caution-bg)] px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wide text-[var(--caution)] align-middle"
      data-testid={testid}
    >
      Pendiente
    </span>
  );
}

/** Motivos de calentamiento no aplicado, en el idioma del contrato. */
const TEXTO_SIN_CALENTAMIENTO: Record<MotivoSinCalentamiento, string> = {
  no_solicitado: 'no se solicitó',
  sin_eje_temporal: 'no había eje temporal fiable',
  pocas_muestras: 'no había muestras suficientes',
  quedaria_demasiado_corto: 'la grabación habría quedado demasiado corta',
  quedarian_pocas_muestras: 'habrían quedado pocas muestras',
};

/**
 * Etiquetas comprensibles de las asociaciones **conocidas**.
 *
 * Las seis claves son exactamente las que escribe `Asociacion::como_texto()`
 * (`sessions.rs`). Se traduce solo la presentación: el valor guardado no se toca ni se
 * reinterpreta. Si llega cualquier otro texto —de una versión futura— se enseña su literal
 * con un aviso de que no se reconoce su criterio, en vez de descartarlo o adivinar qué
 * significa.
 */
const ETIQUETA_DE_ASOCIACION: Record<string, string> = {
  verificada: 'verificada (se pudo casar con una sesión)',
  probable: 'probable',
  unica_sesion_del_juego: 'única sesión del juego',
  ambigua: 'ambigua',
  no_coincide: 'no coincide',
  no_comprobable: 'no comprobable',
};

/**
 * Identidad registrada de la grabación.
 *
 * Tres cosas distintas, y se presentan por separado a propósito:
 *
 *  1. **Evidencia registrada** (AppID real y su procedencia) — va dentro de la instantánea,
 *     que pinta `InstantaneaCard`. Aquí solo se resume la pertenencia que emitió Rust.
 *  2. **Ficha de identidad** — `IdentidadParaFicha`, si la superficie la tenía.
 *  3. **Ausencia** — se dice qué falta y por qué, sin suponer comparable.
 */
function IdentidadRegistrada({
  identidad,
  estadoIdentidad,
  procedencia,
}: {
  identidad?: IdentidadParaFicha | null;
  estadoIdentidad?: 'pendiente' | 'resuelta' | 'fallida';
  procedencia: 'historial' | 'comparacion_guardada';
}) {
  if (identidad) {
    return (
      <>
        <Fila etiqueta="Pertenencia">
          <span data-testid="detalle-pertenencia">
            {TEXTO_DE_PERTENENCIA[identidad.pertenencia] ?? identidad.pertenencia}
          </span>
          {/* [T4] Solo la pendiente lleva chapa: es la única situación en la que la
              grabación espera una respuesta que puede cambiar su elegibilidad. */}
          {identidad.pertenencia === 'pendiente' ? (
            <ChapaPendiente testid="detalle-pertenencia-pendiente" />
          ) : null}
        </Fila>
        {identidad.aviso ? (
          <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-muted)]">
            {identidad.aviso}
          </p>
        ) : null}
        {identidad.explicacion ? (
          <p className="mt-0.5 text-[12px] leading-relaxed text-[var(--text-dim)]">
            {identidad.explicacion}
          </p>
        ) : null}
      </>
    );
  }

  if (procedencia === 'comparacion_guardada') {
    // En «Mis pruebas» no se consulta el historial vivo ni se reclasifican los
    // participantes: lo que consta es lo que la comparación llevaba embebido al guardarse.
    // [T4] Es una situación **distinta** de «no consta la identidad»: aquí no hay una
    // pregunta en curso ni un fallo, es que esta superficie no vuelve a preguntar.
    return (
      <>
        <Fila etiqueta="Pertenencia">
          <span className="italic text-[var(--text-dim)]" data-testid="detalle-pertenencia-no-consultada">
            no se vuelve a consultar
          </span>
        </Fila>
        <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-dim)]">
          Esta vista muestra la evidencia que la comparación guardada llevaba embebida: no
          consulta el historial actual ni vuelve a clasificar al participante.
        </p>
      </>
    );
  }

  // [T4] Tres situaciones distintas, y se dicen distinto: hay una consulta en curso, la
  // consulta falló, o Rust contestó y no hay ficha. Antes las tres acababan en el mismo
  // párrafo gris «no consta», que no distingue esperar de no tener el dato.
  const texto =
    estadoIdentidad === 'pendiente'
      ? 'La identidad de esta grabación todavía se está consultando: no se afirma nada sobre ella.'
      : estadoIdentidad === 'fallida'
        ? 'La consulta de identidad falló, así que no hay ficha para esta grabación. No se supone acreditada.'
        : 'Rust contestó y no hay ficha de identidad para esta grabación. No se supone acreditada.';
  return (
    <>
      <Fila etiqueta="Pertenencia">
        <span className="italic text-[var(--text-dim)]" data-testid="detalle-sin-ficha">
          no consta
        </span>
        {estadoIdentidad === 'pendiente' ? <ChapaPendiente testid="detalle-sin-ficha-pendiente" /> : null}
      </Fila>
      {/* La explicación va aquí y no dentro de la celda: `detalle-sin-ficha` es el valor
          («no consta»); el porqué es un texto aparte, con su propio gancho de prueba. */}
      <p
        className="mt-1 text-[12px] leading-relaxed text-[var(--text-dim)]"
        data-testid="detalle-sin-ficha-motivo"
      >
        {texto}
      </p>
    </>
  );
}

/** Una métrica con su unidad y su nombre exactos. `null` se dice, no se pinta como 0. */
function Metrica({
  etiqueta,
  valor,
  unidad,
  decimales = 1,
  nota,
  destacada = false,
  secundaria = false,
}: {
  etiqueta: string;
  valor: number | null | undefined;
  unidad: string;
  decimales?: number;
  nota?: string;
  /**
   * [6.4.D · F01] Cifra protagonista, para los tres valores que definen la grabación.
   * Antes todas las métricas medían lo mismo (18 px) y ninguna se leía como principal.
   */
  destacada?: boolean;
  /**
   * [6.4.D · 7.3] Cifra secundaria de un indicador de fluidez: 20 px, entre la
   * protagonista (28) y una métrica más (18). No es un veredicto, así que no lleva color
   * de rendimiento.
   */
  secundaria?: boolean;
}) {
  const texto = formatearCifra(valor, decimales);
  return (
    <div
      className={
        destacada
          ? 'rounded-xl border border-[var(--border)] bg-[var(--surface)] px-4 py-3'
          : 'rounded-lg border border-[var(--border)] bg-[var(--bg)] px-3 py-2'
      }
    >
      <div className="text-[12px] font-medium text-[var(--text-muted)]">{etiqueta}</div>
      <div
        className={
          destacada
            ? 'mt-1 text-[28px] font-bold tabular-nums leading-none tracking-tight text-[var(--text)]'
            : secundaria
            ? 'mt-0.5 text-[20px] font-bold tabular-nums leading-none text-[var(--text)]'
            : 'text-lg font-bold tabular-nums text-[var(--text)]'
        }
      >
        {texto == null ? (
          <NoConsta />
        ) : (
          <>
            {texto}
            <span
              className={
                destacada
                  ? 'ml-1.5 text-[12px] font-medium text-[var(--text-muted)]'
                  : 'ml-1 text-xs font-normal text-[var(--text-muted)]'
              }
            >
              {unidad}
            </span>
          </>
        )}
      </div>
      {nota ? <div className="mt-1 text-[12px] text-[var(--text-dim)]">{nota}</div> : null}
    </div>
  );
}

/** Bloque de muestras: contabilidad, apoyo por percentil y metodología. */
function MuestrasYMetodologia({
  bench,
  contabilidad,
  apoyo,
}: {
  bench: Benchmark;
  contabilidad: ContabilidadDeMuestras | null | undefined;
  apoyo: ApoyoDeMetricas | null | undefined;
}) {
  // `sample_count` es el nombre honesto; `total_frames` es su respaldo histórico y **contiene
  // muestras, no fotogramas** (MangoHud guarda ~10 filas por segundo). Se prefiere el primero
  // y se declara cuando el valor viene del nombre antiguo.
  const muestras =
    bench.sample_count != null && Number.isFinite(bench.sample_count)
      ? { valor: bench.sample_count, origen: 'sample_count' as const }
      : bench.total_frames != null && Number.isFinite(bench.total_frames)
        ? { valor: bench.total_frames, origen: 'total_frames' as const }
        : null;

  // Metodología tal como se dirá en el resumen Y en el bloque: una sola fuente de texto.
  const metodologiaTexto =
    bench.metodologia_calculo === 'v2'
      ? 'v2'
      : bench.metodologia_calculo == null
        ? null // ausente = no registrada; no se deduce «v1»
        : String(bench.metodologia_calculo);

  return (
    <Bloque
      titulo="Muestras y metodología"
      plegable
      icono={<Layers className="h-3.5 w-3.5" />}
      testid="detalle-muestras"
      /* [6.4.D · 7.5] Resumen visible con el bloque cerrado: cuántas muestras se analizaron
         y con qué metodología. Es contexto para juzgar las cifras, así que no puede exigir
         abrir nada. El desplegable sigue teniendo la tabla de percentiles y el reparto. */
      resumen={
        <span data-testid="detalle-muestras-resumen">
          {muestras ? (
            <>
              {muestras.valor.toLocaleString('es-ES')} muestras analizadas
              {muestras.origen === 'total_frames' ? ' (campo histórico)' : ''}
            </>
          ) : (
            'Muestras no registradas'
          )}
          {' · '}
          {metodologiaTexto ? `metodología ${metodologiaTexto}` : 'metodología no registrada'}
        </span>
      }
    >
      <Fila etiqueta="Muestras">
        {muestras ? (
          <span data-testid="detalle-muestras-valor">
            {muestras.valor.toLocaleString('es-ES')}
            {muestras.origen === 'total_frames' ? (
              <span className="ml-1 text-xs text-[var(--text-dim)]">
                (campo histórico `total_frames`; son muestras, no fotogramas)
              </span>
            ) : null}
          </span>
        ) : (
          <NoConsta />
        )}
      </Fila>

      <Fila etiqueta="Metodología">
        {bench.metodologia_calculo === 'v2' ? (
          'v2'
        ) : bench.metodologia_calculo == null ? (
          /* Ausente = no registrada. No se deduce «v1»: una grabación puede ser de una
             versión que no declaraba metodología, y afirmar cuál era sería inventarla. */
          <NoConsta>no registrada</NoConsta>
        ) : (
          <NoConsta>{String(bench.metodologia_calculo)}</NoConsta>
        )}
      </Fila>

      {contabilidad ? (
        <div className="mt-2 border-t border-[var(--border)]/50 pt-2" data-testid="detalle-contabilidad">
          <p className="mb-1 text-[12px] text-[var(--text-dim)] leading-relaxed">
            Reparto de las filas del registro. Cada fila entra en un solo grupo: ninguna se
            cuenta dos veces.
          </p>
          <Fila etiqueta="Filas del registro">{contabilidad.filas_originales}</Fila>
          <Fila etiqueta="Con rendimiento válido">{contabilidad.filas_con_rendimiento_valido}</Fila>
          <Fila etiqueta="Con rendimiento inválido">{contabilidad.filas_con_rendimiento_invalido}</Fila>
          {contabilidad.excluidas_por_calentamiento > 0 ? (
            <Fila etiqueta="Excluidas por calentamiento">
              {contabilidad.excluidas_por_calentamiento}
            </Fila>
          ) : null}
          <Fila etiqueta="Analizadas (n de los percentiles)">
            {contabilidad.muestras_analizadas}
          </Fila>
          <Fila etiqueta="Eje temporal fiable">
            {contabilidad.eje_temporal_fiable ? 'Sí' : 'No'}
          </Fila>
          {contabilidad.calentamiento_no_aplicado ? (
            <Fila etiqueta="Calentamiento no aplicado">
              <span data-testid="detalle-calentamiento">
                {TEXTO_SIN_CALENTAMIENTO[contabilidad.calentamiento_no_aplicado] ??
                  contabilidad.calentamiento_no_aplicado}
              </span>
            </Fila>
          ) : null}
        </div>
      ) : (
        <p className="mt-2 text-[12px] text-[var(--text-dim)]" data-testid="detalle-sin-contabilidad">
          El reparto de muestras no consta en esta grabación: no se reconstruye.
        </p>
      )}

      {apoyo ? (
        <div className="mt-2 border-t border-[var(--border)]/50 pt-2" data-testid="detalle-apoyo">
          <p className="mb-1 text-[12px] text-[var(--text-dim)] leading-relaxed">
            Sobre cuántas muestras se calculó cada percentil. Es el cálculo, no un tamaño
            efectivo: en grabaciones cortas la cola nominal puede ser menor que una muestra.
          </p>
          {/*
            [6.4.D] Antes eran **cinco tarjetas apiladas**, cada una con cuatro filas
            etiqueta–valor: veinte líneas para el mismo bloque de datos, y la ficha crecía
            hasta que lo importante quedaba lejos. Ahora es **una tabla de cinco filas y
            cuatro columnas**: los mismos cinco percentiles y los mismos cuatro campos, con
            las etiquetas una sola vez. No cambia ninguna cifra ni ningún cálculo: se
            pinta lo que llega en `apoyo`.

            Se conserva la distinción que el modelo hace: `muestras_en_la_media` a `null`
            es un percentil puro, **no** cero muestras, y se dice con «percentil puro».
          */}
          <div className="overflow-x-auto">
            <table className="w-full min-w-[420px] text-[12px] border-collapse">
              <caption className="sr-only">
                Muestras sobre las que se calculó cada percentil de esta grabación.
              </caption>
              <thead>
                <tr className="text-left text-[var(--text-dim)]">
                  <th scope="col" className="py-1 pr-2 font-semibold">Métrica</th>
                  <th scope="col" className="py-1 px-2 font-semibold text-right">Muestras (n)</th>
                  <th scope="col" className="py-1 px-2 font-semibold text-right">Cola nominal</th>
                  <th scope="col" className="py-1 px-2 font-semibold text-right">Interpoladas</th>
                  <th scope="col" className="py-1 pl-2 font-semibold text-right">En la media</th>
                </tr>
              </thead>
              <tbody>
                {(
                  [
                    ['1 % low', apoyo.fps_1_percent_low],
                    ['0,1 % low', apoyo.fps_0_1_percent_low],
                    ['Máximo', apoyo.max_fps],
                    ['Mínimo', apoyo.min_fps],
                    ['Frametime 1 % alto', apoyo.frame_time_1_percent_high],
                  ] as const
                )
                  .filter(([, a]) => a != null)
                  .map(([etiqueta, a]) => (
                    <tr
                      key={etiqueta}
                      className="border-t border-[var(--border)]/40"
                      data-testid={`detalle-apoyo-${etiqueta}`}
                    >
                      <th scope="row" className="py-1 pr-2 text-left font-semibold text-[var(--text-muted)]">
                        {etiqueta}
                      </th>
                      <td className="py-1 px-2 text-right tabular-nums text-[var(--text)]">
                        {a!.muestras}
                      </td>
                      <td className="py-1 px-2 text-right tabular-nums text-[var(--text-muted)]">
                        {formatearCifra(a!.cola_nominal, 2)}
                      </td>
                      <td className="py-1 px-2 text-right tabular-nums text-[var(--text-muted)]">
                        {a!.observaciones_interpoladas}
                      </td>
                      <td className="py-1 pl-2 text-right tabular-nums text-[var(--text-muted)]">
                        {a!.muestras_en_la_media == null ? (
                          /* `null` = percentil puro: no hubo media de cola. **No** es cero. */
                          <NoConsta>percentil puro</NoConsta>
                        ) : (
                          a!.muestras_en_la_media
                        )}
                      </td>
                    </tr>
                  ))}
              </tbody>
            </table>
          </div>
        </div>
      ) : (
        <p className="mt-2 text-[12px] text-[var(--text-dim)]" data-testid="detalle-sin-apoyo">
          El apoyo de los percentiles no consta en esta grabación: no se recalcula.
        </p>
      )}
    </Bloque>
  );
}

export function DetalleGrabacion({
  bench,
  procedencia = 'historial',
  identidad,
  estadoIdentidad,
  onCopy,
  destinoVolver = procedencia === 'comparacion_guardada' ? 'comparacion' : 'historial',
  onVolver,
}: DetalleGrabacionProps) {
  /**
   * [C.1.D.3 · F3] El comando **registrado por Thoriapp**, separado de las opciones de Steam.
   *
   * Antes se usaba `textoComando`, que prioriza `steam_command`. Con ambos informados y
   * distintos, la ficha enseñaba solo Steam y **ocultaba** `launch_command`: un dato
   * registrado desaparecía de la vista cuyo propósito es mostrarlo. Aquí se enseña aparte y
   * con su procedencia real, y no se afirma que corresponda a esta grabación cuando
   * `origen_comando` dice que se leyó al guardar, que viene del historial o que no se sabe.
   * `textoComando` y sus consumidores anteriores no se tocan.
   */
  const comandoRegistrado = (bench.launch_command || '').trim();
  // `''` en `steam_command` = se leyó Steam y no había opciones (dato real). `null`/ausente =
  // no consta una lectura. Son cosas distintas y se dicen distinto.
  const steamRegistrado = bench.steam_command !== undefined && bench.steam_command !== null;

  return (
    <div className="space-y-3" data-testid="detalle-grabacion">
      <div className="flex items-center justify-between gap-3">
        {onVolver && (
          <button
            type="button"
            onClick={onVolver}
            className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-[var(--border-hover)] bg-[var(--surface)] px-3 py-1.5 text-xs font-semibold text-[var(--text)] transition-colors hover:border-[var(--action)] hover:text-[var(--action)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
            data-testid="detalle-volver"
          >
            <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
            {destinoVolver === 'comparacion'
              ? 'Volver a la comparación'
              : destinoVolver === 'comparaciones'
                ? 'Volver a Comparaciones'
                : 'Volver al historial'}
          </button>
        )}
        <span className="text-[12px] text-[var(--text-dim)]">
          {procedencia === 'comparacion_guardada'
            ? 'De una comparación guardada'
            : 'Del historial de pruebas'}
        </span>
      </div>

      {/* ── Identidad e información general ─────────────────────────────────────── */}
      {/* [6.4.D · F01] Cabecera sin marco: la identificación no compite con las cifras. */}
      <Bloque
        titulo="Identidad y datos generales"
        icono={<Gamepad2 className="h-3.5 w-3.5" />}
        testid="detalle-general"
        sinMarco
      >
        <div className="mb-2">
          <div className="text-base font-bold text-[var(--text)]">
            {etiquetaPrueba(bench)}
            <span className="ml-2 text-sm font-normal text-[var(--text-muted)]">
              {bench.game_name || 'Juego sin nombre registrado'}
            </span>
          </div>
          <div className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12px] text-[var(--text-muted)]">
            <Clock className="h-3 w-3" />
            {/* Fecha de **la grabación**. No es la fecha de guardado de una comparación:
                esa es otra y vive en su superficie. */}
            <span data-testid="detalle-fecha">{formatTimestamp(bench.timestamp)}</span>
            <span>•</span>
            <span data-testid="detalle-duracion">
              Duró {textoDeDuracion(bench, fmtDuration)}
            </span>
          </div>
        </div>
        {/* Cuadrícula local compacta: cada valor queda bajo su etiqueta, en parejas
            próximas, y se reparte en más columnas cuando hay ancho. */}
        <div className="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2">
          <Fila etiqueta="AppID">
            {bench.appid ? bench.appid : <NoConsta>sin AppID registrado</NoConsta>}
          </Fila>
          <Fila etiqueta="Perfil">
            {bench.profile_id ? bench.profile_id : <NoConsta>sin perfil registrado</NoConsta>}
          </Fila>
        </div>
        {/* Divisoria tenue: el token de borde, sin opacidad extra que la haga dominar. */}
        <div className="mt-3 border-t border-[var(--border)] pt-3">
          <IdentidadRegistrada
            identidad={identidad}
            estadoIdentidad={estadoIdentidad}
            procedencia={procedencia}
          />
        </div>
      </Bloque>

      {/* ── Cifras protagonistas ────────────────────────────────────────────────
          [6.4.D · F01] Los tres valores que definen una grabación van primero, a 28 px y sin
          contenedor que los envuelva con otros siete. El resto baja a bloques plegables. */}
      <div
        className="grid grid-cols-1 gap-3 sm:grid-cols-3"
        data-testid="detalle-metricas-destacadas"
      >
        <Metrica
          etiqueta="FPS promedio"
          valor={bench.avg_fps}
          unidad="FPS"
          decimales={0}
          destacada
        />
        <Metrica
          etiqueta="1 % low"
          valor={bench.fps_1_percent_low}
          unidad="FPS"
          decimales={0}
          destacada
        />
        <Metrica
          etiqueta="0,1 % low"
          valor={bench.fps_0_1_percent_low}
          unidad="FPS"
          decimales={0}
          destacada
        />
      </div>

      {/* ── 7.3 Indicadores de fluidez, visibles de entrada ────────────────────────
          Estaban dentro del desplegable de métricas registradas, así que la respuesta a
          «¿dio tirones?» exigía abrir un bloque. Ahora van justo debajo de las tres
          protagonistas, con cifras secundarias de 20 px: describen la grabación, no la
          puntúan. No llevan color de rendimiento ni se convierten en veredictos. */}
      <div
        className="grid grid-cols-2 gap-2 rounded-xl border border-[var(--border)] bg-[var(--surface)] p-3 sm:grid-cols-4"
        data-testid="detalle-fluidez"
      >
        <Metrica
          etiqueta="Tirones por minuto"
          valor={bench.spikes_per_min}
          unidad="/min"
          decimales={1}
          secundaria
        />
        <Metrica
          etiqueta="Tiempo sobre 33 ms"
          valor={bench.pct_over_33ms}
          unidad="%"
          decimales={1}
          secundaria
        />
        <Metrica etiqueta="Jitter" valor={bench.jitter_ms} unidad="ms" decimales={2} secundaria />
        <Metrica
          etiqueta="Peor fotograma"
          valor={bench.worst_frame_ms}
          unidad="ms"
          decimales={2}
          secundaria
        />
      </div>
      <p className="text-[12px] leading-relaxed text-[var(--text-dim)]">
        Se guardaron con la grabación y no forman parte de ninguna puntuación: describen cómo
        se comportó, no si la configuración es mejor.
      </p>

      {/* ── 7.4 Métricas adicionales ───────────────────────────────────────────────
          Antes este bloque se llamaba «Métricas registradas» y repetía las tres
          protagonistas y la fluidez, que ya están fuera. Se elimina **solo esa
          repetición**: no se quita ningún dato. Lo que queda —máximo, mínimo, frametime
          medio y 1 % alto— son las cifras que no caben en la lectura principal. */}
      <Bloque
        titulo="Métricas adicionales"
        icono={<FlaskConical className="h-3.5 w-3.5" />}
        testid="detalle-metricas"
        plegable
      >
        <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
          <Metrica etiqueta="FPS máximo" valor={bench.max_fps} unidad="FPS" decimales={0} />
          <Metrica etiqueta="FPS mínimo" valor={bench.min_fps} unidad="FPS" decimales={0} />
          <Metrica
            etiqueta="Frametime medio"
            valor={bench.frame_time_avg}
            unidad="ms"
            decimales={2}
          />
          <Metrica
            etiqueta="Frametime 1 % alto"
            valor={bench.frame_time_1_percent_high}
            unidad="ms"
            decimales={2}
          />
        </div>
        <p className="mt-2 text-[12px] leading-relaxed text-[var(--text-dim)]">
          Son las cifras que se guardaron con la grabación. Esta vista no las recalcula ni las
          compara con nada: un número aquí no dice si la configuración es mejor o peor.
        </p>
      </Bloque>

      <MuestrasYMetodologia
        bench={bench}
        contabilidad={bench.contabilidad_muestras}
        apoyo={bench.apoyo_metricas}
      />

      {/* ── Configuración y hardware registrados ────────────────────────────────── */}
      {/* Modo exclusivamente registrado: no consulta `sessions.json` ni siquiera al
          desplegar. Sin `hardwareDeclarado`: esa condición la calculó Rust para una
          comparación, y aquí no hay comparación que valga. */}
      <InstantaneaCard bench={bench} onCopy={onCopy} soloRegistrado />

      {/* ── Trazabilidad ────────────────────────────────────────────────────────── */}
      <Bloque
        titulo="Trazabilidad"
        icono={<Terminal className="h-3.5 w-3.5" />}
        testid="detalle-trazabilidad"
        plegable
      >
        {/* [T8] Cada comando va rotulado por su **procedencia**, no por un nombre genérico.
            «Comando registrado por Thoriapp» no decía de qué comando se trataba: el que
            Thoriapp confirmó al configurar, o el que llevaba esta grabación. El valor no se
            reconstruye ni se completa; lo único que cambia es el rótulo que lo explica. */}
        <Fila etiqueta="Comando asociado a la grabación">
          {comandoRegistrado ? (
            <span className="break-all font-mono text-[12px] text-[var(--text-code)]" data-testid="detalle-comando">
              {comandoRegistrado}
            </span>
          ) : (
            <NoConsta>comando no registrado</NoConsta>
          )}
        </Fila>
        <Fila etiqueta="Procedencia del comando">
          {bench.origen_comando === 'instantanea' ? (
            /* Único caso en que consta que el comando es el de esta grabación. */
            <span data-testid="detalle-origen-comando">
              de la grabación{sufijoOrigen(bench)}
            </span>
          ) : bench.origen_comando ? (
            /* `comando_actual` o `historico`: el sufijo existente ya dice, sin cambiarlo, que
               **no** es el de esta grabación. */
            <span data-testid="detalle-origen-comando" data-origen={bench.origen_comando}>
              no consta que sea el de esta grabación{sufijoOrigen(bench)}
            </span>
          ) : (
            /* Ausente: grabación anterior al campo. No se puede afirmar de dónde salió. */
            <NoConsta>origen desconocido</NoConsta>
          )}
        </Fila>
        <Fila etiqueta="Opciones de lanzamiento leídas de Steam">
          {steamRegistrado ? (
            bench.steam_command === '' ? (
              /* Cadena vacía registrada: se leyó Steam y no había opciones. Es un dato. */
              <span data-testid="detalle-steam-vacio">leídas, sin opciones de lanzamiento</span>
            ) : (
              <span className="break-all font-mono text-[12px] text-[var(--text-code)]" data-testid="detalle-steam">
                {bench.steam_command}
              </span>
            )
          ) : (
            /* Ausente: **no consta una lectura**. No se afirma que se intentara leer y
               fallara, porque una grabación histórica no permite acreditarlo. */
            <NoConsta>no consta una lectura de Steam</NoConsta>
          )}
        </Fila>
        <Fila etiqueta="Sesión enlazada">
          {bench.sesion_id ? (
            <span className="break-all font-mono text-[12px] text-[var(--text-code)]">{bench.sesion_id}</span>
          ) : (
            /* Ausencia de **enlace registrado**, no afirmación de que la sesión no exista. */
            <NoConsta>sin enlace de sesión registrado</NoConsta>
          )}
        </Fila>
        <Fila etiqueta="Asociación con la sesión">
          {bench.asociacion_sesion ? (
            /* Se conserva el literal y se añade una etiqueta comprensible para los valores
               conocidos. Un valor de una versión futura se enseña tal cual, avisando de que
               no se reconoce su criterio: no se le supone más fuerza que la escrita. */
            <span data-testid="detalle-asociacion" data-valor={bench.asociacion_sesion}>
              {ETIQUETA_DE_ASOCIACION[bench.asociacion_sesion] ?? (
                <>
                  <span className="break-all font-mono text-[12px] text-[var(--text-code)]">{bench.asociacion_sesion}</span>
                  <span className="ml-1 text-[var(--text-dim)]">
                    (no se reconoce su criterio)
                  </span>
                </>
              )}
            </span>
          ) : (
            <NoConsta>no consta</NoConsta>
          )}
        </Fila>
        <Fila etiqueta="Archivo de registro">
          {bench.log_path ? (
            <span className="break-all font-mono text-[12px] text-[var(--text-code)]">{bench.log_path}</span>
          ) : (
            <NoConsta>no consta</NoConsta>
          )}
        </Fila>
        <p className="mt-2 flex items-start gap-1.5 text-[12px] leading-relaxed text-[var(--text-dim)]">
          <HelpCircle className="mt-0.5 h-3 w-3 shrink-0" />
          <span>
            Estas tres cosas son distintas y aquí van separadas: el comando que Thoriapp
            proponía, las opciones que Steam tenía registradas y la evidencia de lo que llegó a
            ejecutarse. Un enlace de sesión no acredita por sí solo una ejecución verificada.
          </span>
        </p>
      </Bloque>

      {/* ── Notas completas ─────────────────────────────────────────────────────── */}
      <Bloque
        titulo="Notas"
        icono={<FileText className="h-3.5 w-3.5" />}
        testid="detalle-notas"
        plegable
      >
        {bench.notes && bench.notes.trim() ? (
          /* Sin truncar: en el historial la nota se recorta a una línea para no romper la
             lista, y éste es el sitio donde se lee entera. */
          <p className="whitespace-pre-wrap break-words text-[12px] leading-relaxed text-[var(--text)]">
            {bench.notes}
          </p>
        ) : (
          <p className="text-[12px] text-[var(--text-dim)]">
            <NoConsta>sin notas</NoConsta>
          </p>
        )}
      </Bloque>

      <div className="flex items-center gap-1.5 pb-1 text-[12px] text-[var(--text-dim)]">
        <Check className="h-3 w-3" />
        <span>
          Vista de solo lectura: no consulta sesiones en vivo, no recalcula y no compara.
        </span>
      </div>
    </div>
  );
}
