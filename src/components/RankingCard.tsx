import { Copy, Eye, Trash2 } from 'lucide-react';
import { formatTimestamp } from '../lib/format';
import { clasificar, CRITERIO_RANKING, MAX_RANKING, type EntradaRanking } from '../lib/ranking';
import { comandoPegable, etiquetaPrueba, textoComando } from '../lib/pruebaLabel';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';

/**
 * Historial ordenado de grabaciones de **un solo juego**.
 *
 * Es una tabla **descriptiva**: ordena por 1 % low y muestra las métricas. No corona a
 * nadie ni declara qué configuración es mejor; eso solo puede salir de una evaluación de
 * Rust, y dos grabaciones sueltas no forman una comparación.
 *
 * Vive aparte de `BenchmarksView` porque se enseña en dos sitios: la ventana «Pruebas
 * de este juego» de la ficha del juego y la pestaña de benchmarks (que solo la pinta
 * cuando hay un juego abierto). El criterio de orden está en `lib/ranking.ts`.
 */

/** Título: cuántas grabaciones hay. Ni «mejor» ni «tus N de…» incorrecto con una sola. */
function tituloDeLaTarjeta(cuantas: number): string {
  if (cuantas === 1) return 'Historial de 1 grabación';
  return `Historial de ${cuantas} grabaciones`;
}

/** Subtítulo. Con una sola grabación, el criterio de orden no aplica a nada. */
function subtituloDeLaTarjeta(cuantas: number): string {
  if (cuantas === 1) {
    return 'Cuando haya más de una, se ordenarán por 1 % low. Las cifras no determinan por sí solas qué configuración es mejor.';
  }
  return CRITERIO_RANKING;
}

/**
 * Motivo del bloqueo, redactado por Rust.
 *
 * [T4] Tres situaciones que antes se decían igual y no lo son:
 *
 *  - `pendiente`: **Rust todavía no acreditó** la identidad. No es un juicio, es una espera.
 *  - `desconocida`: Rust contestó y no hay información de identidad.
 *  - cualquier otra no acreditada (`por_nombre`, `contradictoria`): hay dato, pero no acredita.
 *
 * [F3] **No** se usa «pendiente» como texto de reserva. Antes, cuando la ficha no traía
 * `aviso`, se escribía «Identidad pendiente de confirmar» sobre un dato que sencillamente
 * no estaba: la ausencia de información pasaba a leerse como una espera en curso. Si Rust no
 * dijo nada, lo que hay que decir es que no hay información, no que esté pendiente.
 *
 * El texto sale de la ficha de Rust (`aviso`/`explicacion`); lo único que se añade aquí es
 * el texto de reserva neutro y la frase de cierre, y **no** se inventa ningún estado nuevo.
 */
function textoDeLaPendiente(id: IdentidadParaFicha | undefined): string {
  const aviso = id?.aviso || 'Información de identidad no disponible';
  const explicacion = id?.explicacion ? ` ${id.explicacion}` : '';
  return `${aviso}${explicacion} No se usa para comparar.`;
}

/**
 * [T4] Chapa neutra para la identidad que aún no está acreditada.
 *
 * «Pendiente» solo cuando **Rust** dice `pendiente`. En los demás casos no acreditados la
 * chapa no se pinta: decir «pendiente» de una identidad desconocida convertiría una
 * respuesta en una espera. No se introduce ningún estado nuevo: solo se lee
 * `pertenencia`, que ya viaja en el contrato.
 */
function ChapaIdentidad({ id }: { id: IdentidadParaFicha | undefined }) {
  if (id?.pertenencia !== 'pendiente') return null;
  return (
    <span
      className="ml-1.5 inline-flex items-center rounded-full border border-caution/50 bg-[var(--caution-bg)] px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wide text-[var(--caution)] align-middle"
      data-testid="chapa-identidad-pendiente"
    >
      Pendiente
    </span>
  );
}

export function RankingCard({
  rows,
  identidades,
  onDelete,
  onDeleteAll,
  onCopy,
  onOpenDetalle,
}: {
  /** Grabaciones del juego, sin ordenar (la tarjeta las clasifica). */
  rows: Benchmark[];
  /**
   * Identidad resuelta por Rust para cada grabación (`identidadesDelHistorial`).
   *
   * **Ausente o sin entrada** = no consta, y no se asume comparable. La tarjeta no deduce
   * identidad: solo la consume.
   */
  identidades?: Record<string, IdentidadParaFicha> | null;
  /** Borra una grabación concreta. Sin esto no se pinta el botón de borrar. */
  onDelete?: (b: Benchmark) => void;
  /** Borra todo el historial del juego. Sin esto no se pinta el botón. */
  onDeleteAll?: () => void;
  /**
   * Copia el comando de una grabación al portapapeles.
   *
   * Va junto al de borrar porque son las dos acciones de la fila: recuperar el comando con
   * el que se hizo la prueba (para volver a ponerlo en Steam) y descartarla. Antes había que
   * buscarla en la pestaña Benchmarks para poder copiarla.
   */
  onCopy?: (comando: string) => void;
  /**
   * Abre el detalle individual de una grabación (C.1.D.3). Sin esto no se pinta el botón.
   *
   * Es una acción **de lectura**: consultar una grabación no la selecciona, no la evalúa y
   * no la borra. Va antes que copiar y borrar para que el orden de la fila sea
   * ver → usar → descartar.
   */
  onOpenDetalle?: (b: Benchmark) => void;
}) {
  // Solo cuenta como comparable lo que Rust afirma explícitamente.
  const mapa = new Map<string, boolean>();
  for (const b of rows) {
    const id = identidades?.[b.id];
    if (id?.comparable === true) mapa.set(b.id, true);
  }
  const ordenadas: EntradaRanking[] = clasificar(rows, MAX_RANKING, mapa);
  if (ordenadas.length === 0) return null;

  const hayBorrado = Boolean(onDelete ?? onDeleteAll);

  return (
    <article className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
      <div className="flex items-start justify-between gap-3 mb-1">
        <h3 className="text-base font-bold text-[var(--text)] flex items-center gap-2">
          {/* Sin trofeo: un historial ordenado no corona a nadie. */}
          {tituloDeLaTarjeta(ordenadas.length)}
        </h3>
        {onDeleteAll && ordenadas.length > 1 && (
          <button
            type="button"
            onClick={onDeleteAll}
            className="shrink-0 flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-semibold text-[var(--error)] bg-error/10 border border-error/30 hover:bg-error/20 transition-colors"
            aria-label="Borrar todas las grabaciones de este juego"
          >
            <Trash2 className="w-3.5 h-3.5" />
            Borrar todas
          </button>
        )}
      </div>
      <p className="text-xs text-[var(--text-muted)] mb-4 leading-relaxed">
        {subtituloDeLaTarjeta(ordenadas.length)}
      </p>

      <div className="space-y-2">
        {ordenadas.map((r) => {
          // Identidad: se pregunta a Rust por **esta** grabación, no a su posición. Antes se
          // usaba «¿hay al menos dos?», así que una única grabación acreditada aparecía como
          // pendiente y dos pendientes se anunciaban como acreditadas.
          const identidad = identidades?.[r.bench.id];
          const pendiente = identidad?.comparable !== true;
          return (
            <div
              key={r.bench.id}
              className="flex items-center gap-3 px-3 py-2.5 rounded-lg border bg-[var(--bg)] border-[var(--border)]"
            >
              <span className="w-6 h-6 rounded-full flex items-center justify-center text-xs font-bold shrink-0 bg-[var(--surface)] text-[var(--text-muted)]">
                {/* Posición descriptiva del historial. Sin identidad acreditada no se
                    inventa un número: el hueco sería "1". */}
                {r.puesto > 0 ? r.puesto : '–'}
              </span>

              <div className="min-w-0 flex-1">
                <p className="text-sm font-semibold text-[var(--text)] truncate">
                  {etiquetaPrueba(r.bench)}
                  {/* [T4] Chapa junto a la prueba a la que afecta: un aviso suelto no dice
                      de cuál de las grabaciones habla. */}
                  <ChapaIdentidad id={identidad} />
                </p>
                {pendiente ? (
                  <p
                    className="text-[11px] text-[var(--text-muted)]"
                    data-testid="identidad-no-comparable-ranking"
                  >
                    {textoDeLaPendiente(identidad)}
                  </p>
                ) : null}
                <p className="text-xs text-[var(--text-dim)] truncate">
                  {formatTimestamp(r.bench.timestamp)}
                  {' · '}
                  {/* Se dice de dónde sale el texto: mezclar nota y comando hacía que el
                      `%command%` pareciera una nota escrita por el usuario. */}
                  {r.bench.notes ?? textoComando(r.bench) ?? 'Comando no registrado'}
                </p>
              </div>

              <div className="text-right shrink-0">
                <p className="text-sm font-bold text-[var(--text)] font-mono">
                  {r.low1.toFixed(0)} FPS{' '}
                  <span className="text-[10px] font-normal text-[var(--text-dim)]">
                    1 % low
                  </span>
                </p>
                <p className="text-[11px] text-[var(--text-muted)] font-mono">
                  {r.fps.toFixed(0)} medios
                  {r.estabilidad != null && ` · ${Math.round(r.estabilidad)}/100`}
                </p>
              </div>

              {onOpenDetalle && (
                <button
                  type="button"
                  onClick={() => onOpenDetalle(r.bench)}
                  className="shrink-0 inline-flex items-center gap-1 px-1.5 py-1 rounded-lg text-[11px] font-semibold text-[var(--text-muted)] hover:text-[var(--action)] hover:bg-action/10 transition-colors"
                  aria-label={`Ver el detalle de ${etiquetaPrueba(r.bench)}`}
                  title={`Ver el detalle de ${etiquetaPrueba(r.bench)}`}
                  data-testid={`abrir-detalle-${r.bench.id}`}
                >
                  <Eye className="w-4 h-4" aria-hidden="true" />
                  {/* [T7] El icono solo no dice qué hace: el texto lo nombra y sigue
                      siendo un botón pequeño, no una fila entera pulsable.

                      [F4] El texto es **visible siempre**. Con `hidden sm:inline`
                      desaparecía en pantallas estrechas y quedaba un ojo sin nombre
                      justo donde más falta hace: el icono no es evidente por sí solo. */}
                  <span>Ver detalle</span>
                </button>
              )}

              {onCopy &&
                (() => {
                  // Sin comando registrado no hay nada que copiar: se omite el botón en vez
                  // de copiar un `%command%` inventado.
                  const comando = comandoPegable(r.bench);
                  if (!comando) return null;
                  return (
                    <button
                      type="button"
                      onClick={() => onCopy(comando)}
                      className="shrink-0 p-1.5 rounded-lg text-[var(--text-dim)] hover:text-[var(--action)] hover:bg-action/10 transition-colors"
                      aria-label={`Copiar el comando de ${etiquetaPrueba(r.bench)}`}
                      title={`Copiar el comando de ${etiquetaPrueba(r.bench)}`}
                    >
                      <Copy className="w-4 h-4" />
                    </button>
                  );
                })()}

              {onDelete && (
                <button
                  type="button"
                  onClick={() => onDelete(r.bench)}
                  className="shrink-0 p-1.5 rounded-lg text-[var(--text-dim)] hover:text-[var(--error)] hover:bg-error/10 transition-colors"
                  aria-label={`Borrar ${etiquetaPrueba(r.bench)}`}
                  title={`Borrar ${etiquetaPrueba(r.bench)}`}
                >
                  <Trash2 className="w-4 h-4" />
                </button>
              )}
            </div>
          );
        })}
      </div>

      {hayBorrado && ordenadas.length > 1 && (
        <p className="text-[11px] text-[var(--text-muted)] mt-3 leading-relaxed">
          {/* [F10] «10 pruebas por juego» y «la número 11 borra la más antigua» eran dos
              afirmaciones falsas. La retención de 10 se aplica a las **grabaciones**
              (`MAX_BENCHMARKS_PER_GAME`), no a las comparaciones guardadas, que no tienen
              límite: Rust comprueba que la retención no reescribe `saved_comparisons.json`.
              Además, una grabación con fecha antigua puede quedar fuera de la retención
              (`fuera_de_retencion`) sin expulsar ninguna otra. */}
          Las comparaciones guardadas no se borran solas: solo desaparecen si las borras tú.
          El límite de 10 se aplica a las grabaciones de cada historial.
        </p>
      )}
    </article>
  );
}
