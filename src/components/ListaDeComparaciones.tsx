import { motion } from 'framer-motion';
import { ChevronRight, Trash2 } from 'lucide-react';
import type { SavedComparison } from '../hooks/useSavedComparisons';
import { presentarGuardada } from '../lib/presentacionEvaluacion';
import type { ModeloDePresentacion } from '../lib/presentacionEvaluacion';
import { nombreLegible, etiquetasDe } from '../lib/etiquetas';
import {
  formatTimestamp,
  parseFechaLocal,
  textoDeFechaDeGuardado,
} from '../lib/format';
import { PruebaN } from './PruebaN';

/**
 * Lista de comparaciones guardadas, para reutilizar entre superficies.
 *
 * Extraído de `DashboardView` sin cambiar nada de lo que se pinta: mismas filas, mismas
 * acciones, mismas fechas, mismo veredicto y la misma accesibilidad (dos controles
 * **hermanos** por fila, nunca un botón dentro de otro).
 *
 * Qué **no** hace, deliberadamente: no filtra, no agrupa y no decide de qué juego es una
 * comparación. `SavedComparison` solo trae `game_name`, así que agrupar por nombre
 * reimplementaría en TypeScript una regla que ya vive en Rust. Quien necesite agrupar lo
 * hace en su consumidor (`agruparPorNombre` exportado aquí solo reproduce la presentación
 * anterior de `DashboardView`; la asociación real llega por `idsDeComparaciones` del
 * inventario).
 *
 * Tampoco reinterpreta nada: el veredicto sale de `presentarGuardada`, que lee la
 * evaluación **guardada**. Una comparación antigua no se vuelve a evaluar al abrirla.
 */

/** Fecha de la **grabación** de la prueba que se comparó. */
const testDateOf = (c: SavedComparison) => c.comparison.test.timestamp;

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
export function fechaRelativaDeGuardado(dateString: string): string {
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
}

/**
 * Normaliza un nombre de juego para **presentación** (decidir si el nombre de una fila se
 * repite respecto de la anterior).
 *
 * No es una regla de identidad y no debe usarse como tal: no decide a qué juego pertenece
 * nada. Se exporta para que el consumidor conserve la presentación anterior sin volver a
 * escribirla.
 */
export function agruparPorNombre(anterior: string, actual: string): boolean {
  return anterior.trim().toLowerCase() === actual.trim().toLowerCase();
}

interface Props {
  /** Comparaciones ya ordenadas por quien las muestra. */
  registros: SavedComparison[];
  /** Abre el detalle de una comparación. */
  onAbrir: (c: SavedComparison) => void;
  /** Pide el borrado de una comparación (el consumidor confirma). */
  onEliminar: (c: SavedComparison) => void;
  /**
   * Si las filas deben repetir el nombre del juego.
   *
   * Con `'auto'` (por defecto) solo se muestra cuando cambia respecto de la fila anterior:
   * es la presentación de `DashboardView`, donde conviven juegos distintos. Dentro de la
   * ficha de un juego el nombre es el mismo en todas las filas y sobra, así que se pasa
   * `'nunca'`. Nunca se oculta información nueva: `'auto'` solo omite una repetición.
   */
  mostrarJuego?: 'auto' | 'nunca';
}

/**
 * Filas de comparaciones guardadas.
 *
 * Se pintan como una `<ul>`; cada fila tiene **dos controles hermanos** (abrir y eliminar),
 * no un botón dentro de otro: el HTML no permite contenido interactivo anidado y el nombre
 * accesible del contenedor acababa incluyendo la acción de borrar.
 */
export function ListaDeComparaciones({
  registros,
  onAbrir,
  onEliminar,
  mostrarJuego = 'auto',
}: Props) {
  return (
    <motion.ul
      initial={{ opacity: 0, y: 12 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.25 }}
      className="rounded-xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] overflow-hidden"
    >
      {registros.map((test, i) => {
        const et = etiquetasDe(test.comparison);
        const resumen = resumenDeGuardada(test);
        const titulo = resumen.texto;
        const mismoJuego =
          mostrarJuego === 'nunca' ||
          (i > 0 && agruparPorNombre(registros[i - 1].game_name, test.game_name));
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
              onClick={() => onAbrir(test)}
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
                onClick={() => onEliminar(test)}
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
  );
}
