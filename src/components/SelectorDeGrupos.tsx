import { Check, Minus, RotateCcw, X } from 'lucide-react';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';
import type { LadoDeGrupo } from '../lib/types';
import { etiquetaPrueba } from '../lib/pruebaLabel';
import type { EstadoDeComparacion, ResultadoDeSeleccion } from '../hooks/useSeleccionDeGrupos';

/**
 * Selector **explícito** de los dos grupos que se van a comparar.
 *
 * Sustituye al reparto automático por mitades. Aquí el usuario marca qué pruebas son la
 * referencia y cuáles la candidata; la pantalla no elige por él. El componente no decide
 * nada de identidad ni de estadística: solo pinta el historial y las marcas que el hook
 * mantiene.
 *
 * Cada grabación se nombra como «Prueba N», igual que en el resto de la app, para que el
 * usuario reconozca lo que ya vio en el historial.
 */

interface Props {
  benchmarks: Benchmark[];
  resultado: ResultadoDeSeleccion;
  /** Texto que explica para qué se comparan. Cambia según la superficie. */
  descripcion?: string;
  /**
   * Juegos entre los que se puede elegir. **Ausente** = no hay elección que ofrecer (un
   * solo juego, o la vista ya está dentro de un juego), y entonces no se pinta desplegable.
   *
   * Los juegos vienen ya agrupados por Rust: aquí no se decide identidad.
   */
  juegos?: { clave: string; etiqueta: string; grabaciones: number }[];
  /** Clave del juego cuyas grabaciones se están mostrando. */
  juegoElegido?: string;
  onElegirJuego?: (clave: string) => void;
  /**
   * Identidad resuelta por Rust. Gobierna qué se puede seleccionar y explica el motivo.
   * **Ausente o sin entrada** = no comparable: no se asume lo contrario.
   */
  identidades?: Record<string, IdentidadParaFicha> | null;
}

/** Códigos del rechazo del backend, en castellano. No se analiza ningún texto. */
function textoDelRechazo(estado: Extract<EstadoDeComparacion, { tipo: 'rechazada' }>): string {
  const f = estado.falla;
  switch (f?.tipo) {
    case 'grupo_vacio':
      return 'Falta seleccionar grabaciones en uno de los dos grupos.';
    case 'no_encontrada':
      return 'Una de las grabaciones seleccionadas ya no existe en el historial.';
    case 'ambigua':
      return 'Una de las grabaciones seleccionadas coincide con más de una del historial.';
    case 'repetida':
      return 'La misma grabación aparece dos veces en un grupo.';
    case 'en_ambos_lados':
      return 'La misma grabación está en los dos grupos.';
    case 'identidad_incompatible':
      // El texto lo redacta Rust, que es quien distingue «no está probado» de «es otro
      // juego». Antes había aquí un mensaje fijo que decía «no son del mismo juego» también
      // cuando la identidad estaba pendiente.
      return (
        f?.mensaje ??
        mensajeDeSituacion(f?.situacion) ??
        'Las grabaciones seleccionadas no se pueden comparar por su identidad.'
      );
    default:
      return 'No se pudo comparar la selección.';
  }
}

/** Estilo del botón Ref./Cand.: marcado, disponible o bloqueado por identidad. */
function claseDelBoton(activo: boolean, seleccionable: boolean): string {
  if (activo) return 'bg-[var(--action)] text-white border-[var(--action)]';
  if (!seleccionable) {
    return 'bg-[var(--surface)] text-[var(--text-dim)] border-[var(--border)] opacity-50 cursor-not-allowed';
  }
  return 'bg-[var(--surface)] text-[var(--text-muted)] border-[var(--border)] hover:text-[var(--text)]';
}

/**
 * Motivo del rechazo por identidad, a partir del **código** que envía Rust.
 *
 * Devuelve `null` si el código no se reconoce, para que quien llama decida el texto en vez
 * de mostrar una cadena vacía. No se analiza ningún texto libre.
 */
function mensajeDeSituacion(situacion?: string): string | null {
  switch (situacion) {
    case 'identidad_pendiente':
      return 'Una de las grabaciones tiene identidad pendiente de confirmar, así que no se puede utilizar en comparaciones.';
    case 'identidad_contradictoria':
      return 'Una de las grabaciones tiene una identidad contradictoria, así que no se puede utilizar en comparaciones.';
    case 'juegos_distintos':
      return 'Las grabaciones seleccionadas no son del mismo juego.';
    default:
      return null;
  }
}

export function SelectorDeGrupos({
  benchmarks,
  resultado,
  descripcion,
  juegos,
  juegoElegido,
  onElegirJuego,
  identidades,
}: Props) {
  const { seleccion, alternar, quitar, limpiar, estado } = resultado;

  // Del historial se pinta lo más reciente arriba, pero la selección conserva su orden.
  const filas = [...benchmarks].reverse();

  const etiqueta = (id: string) =>
    etiquetaPrueba(benchmarks.find((b) => b.id === id) ?? null);

  return (
    <section className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
      <header className="flex items-start justify-between gap-3 mb-3">
        <div className="min-w-0">
          <h3 className="text-sm font-bold text-[var(--text)]">Comparar grupos de pruebas</h3>
          <p className="mt-1 text-xs text-[var(--text-muted)] leading-relaxed">
            {descripcion ??
              'Marca qué pruebas son la referencia y cuáles la candidata. La app no reparte el historial por su cuenta.'}
          </p>
        </div>
        {(seleccion.referencia.length > 0 || seleccion.candidata.length > 0) && (
          <button
            type="button"
            onClick={limpiar}
            className="shrink-0 flex items-center gap-1 px-2 py-1 rounded-lg text-[11px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--bg)] transition-colors"
          >
            <RotateCcw className="w-3 h-3" />
            Limpiar
          </button>
        )}
      </header>

      {/* Qué juego se está comparando. Solo aparece cuando hay más de uno: con un solo
          juego sería un control que no cambia nada. */}
      {juegos && juegos.length > 1 && (
        <div className="mb-3 flex items-center gap-2">
          <label
            htmlFor="juego-a-comparar"
            className="text-[11px] font-bold uppercase tracking-[0.12em] text-[var(--text-dim)] shrink-0"
          >
            Juego
          </label>
          <select
            id="juego-a-comparar"
            value={juegoElegido ?? juegos[0].clave}
            onChange={(e) => onElegirJuego?.(e.target.value)}
            className="min-w-0 flex-1 px-2 py-1.5 rounded-lg text-xs bg-[var(--bg)] border border-[var(--border)] text-[var(--text)] focus:outline-none focus:border-[var(--accent)]"
          >
            {juegos.map((j) => (
              <option key={j.clave} value={j.clave}>
                {j.etiqueta} ({j.grabaciones} {j.grabaciones === 1 ? 'prueba' : 'pruebas'})
              </option>
            ))}
          </select>
        </div>
      )}

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 mb-3">
        {(['referencia', 'candidata'] as const).map((lado) => (
          <div key={lado} className="p-2 rounded-lg bg-[var(--bg)] border border-[var(--border)]">
            <p className="text-[11px] font-bold uppercase tracking-[0.12em] text-[var(--text-dim)] mb-1.5">
              {lado === 'referencia' ? 'Referencia' : 'Candidata'}
              <span className="ml-1 font-mono text-[var(--text-muted)]">
                {seleccion[lado].length}
              </span>
            </p>
            {seleccion[lado].length === 0 ? (
              <p className="text-[11px] text-[var(--text-dim)] italic">Sin pruebas</p>
            ) : (
              <ul className="space-y-1">
                {seleccion[lado].map((id) => (
                  <li key={id} className="flex items-center justify-between gap-2 text-xs">
                    <span className="truncate text-[var(--text)]">{etiqueta(id)}</span>
                    <button
                      type="button"
                      onClick={() => quitar(id)}
                      aria-label={`Quitar ${etiqueta(id)}`}
                      className="shrink-0 p-0.5 rounded text-[var(--text-dim)] hover:text-[var(--error)] transition-colors"
                    >
                      <X className="w-3 h-3" />
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
        ))}
      </div>

      <ul className="space-y-1">
        {filas.map((b) => {
          const enReferencia = seleccion.referencia.includes(b.id);
          const enCandidata = seleccion.candidata.includes(b.id);
          // Solo lo que Rust declara comparable entra en un grupo. La fila se sigue viendo.
          const identidad = identidades?.[b.id];
          const seleccionable = identidad?.comparable === true;
          return (
            <li
              key={b.id}
              className="flex items-center justify-between gap-2 px-2 py-1.5 rounded-lg border border-[var(--border)] bg-[var(--bg)]"
            >
              <span className="min-w-0 text-xs text-[var(--text)] truncate">
                {etiquetaPrueba(b)}
                {seleccionable ? null : (
                  <span
                    className="block text-[11px] text-[var(--text-muted)]"
                    data-testid="selector-no-comparable"
                  >
                    {identidad?.aviso || 'Identidad pendiente de confirmar'}
                  </span>
                )}
              </span>
              <div className="flex items-center gap-1 shrink-0">
                {(['referencia', 'candidata'] as LadoDeGrupo[]).map((lado) => {
                  const activo = lado === 'referencia' ? enReferencia : enCandidata;
                  return (
                    <button
                      key={lado}
                      type="button"
                      onClick={() => alternar(b.id, lado)}
                      disabled={!seleccionable}
                      aria-pressed={activo}
                      aria-label={
                        seleccionable
                          ? `${etiquetaPrueba(b)} como ${lado}`
                          : `${etiquetaPrueba(b)} no se puede comparar`
                      }
                      title={
                        seleccionable
                          ? undefined
                          : `${identidad?.aviso || 'Identidad pendiente de confirmar'}. ${identidad?.explicacion || ''}`.trim()
                      }
                      className={`flex items-center gap-1 px-2 py-1 rounded-md text-[11px] font-semibold border transition-colors ${claseDelBoton(activo, seleccionable)}`}
                    >
                      {activo ? <Check className="w-3 h-3" /> : <Minus className="w-3 h-3" />}
                      {lado === 'referencia' ? 'Ref.' : 'Cand.'}
                    </button>
                  );
                })}
              </div>
            </li>
          );
        })}
      </ul>

      {/* Sin selección válida no se pide nada al backend, y se dice por qué. */}
      <p className="mt-3 text-[11px] text-[var(--text-muted)] leading-relaxed" role="status">
        {estado.tipo === 'sin_seleccion'
          ? enAlgunoTexto(seleccion)
          : estado.tipo === 'comparando'
            ? 'Comparando la selección…'
            : estado.tipo === 'rechazada'
              ? textoDelRechazo(estado)
              : 'Comparación hecha con la selección actual.'}
      </p>
    </section>
  );
}

function enAlgunoTexto(seleccion: { referencia: string[]; candidata: string[] }): string {
  if (seleccion.referencia.length === 0 && seleccion.candidata.length === 0) {
    return 'Selecciona al menos una prueba en cada grupo para comparar.';
  }
  return 'Faltan pruebas en uno de los dos grupos: no se compara hasta que haya al menos una en cada uno.';
}
