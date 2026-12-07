import { Check, Minus, RotateCcw, X } from 'lucide-react';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';
import type { LadoDeGrupo } from '../lib/types';
import { etiquetaPrueba } from '../lib/pruebaLabel';
import type { EstadoDeComparacion, ResultadoDeSeleccion } from '../hooks/useSeleccionDeGrupos';

/**
 * Selector **único** de comparación: elige qué pruebas se comparan y con qué papel.
 *
 * [C.1.D.2] Sustituye a los dos selectores que había (dos desplegables para una pareja y
 * este marcado por lados) y a la preselección automática. Hay **un solo** gesto de
 * evaluación —el botón «Comparar»— y una sola selección. Qué motor evalúa no lo decide el
 * usuario: si marca una prueba por lado se evalúa la pareja; si marca más, el conjunto. La
 * orquestación la hace `useComparacionUnificada`, y la identidad, la comparabilidad y el
 * veredicto los decide Rust.
 *
 * El componente no decide nada: pinta el historial, las marcas y el estado que le da el
 * hook.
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
  /**
   * Gesto de evaluación del **coordinador** (`useComparacionUnificada.comparar`).
   *
   * Si falta, se usa el camino de grupos del propio hook. Ese respaldo existe para las
   * pruebas del hook, **no** para las superficies: una pareja 1+1 nunca debe llegar al motor
   * de grupos, así que las dos superficies pasan el gesto del coordinador.
   */
  onComparar?: () => boolean;
  /**
   * ¿Se puede iniciar la comparación **ahora mismo**, según el coordinador?
   *
   * [C.1.D.2 · U3] `resultado.puedeComparar` describe la **selección**: hay par completo y
   * acreditado. No incluye si hay un guardado en vuelo, porque eso no es una propiedad de la
   * selección sino del momento. Con un guardado pendiente hay que bloquear el botón —y el
   * manejador— aunque la selección siga siendo válida.
   *
   * Si falta, se usa `resultado.puedeComparar`: así el selector sigue sirviendo a quien
   * solo quiera el criterio de selección (sus pruebas), sin inventar un segundo criterio.
   */
  puedeCompararAhora?: boolean;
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

/**
 * [T4] Motivo por el que una fila no es seleccionable, con su situación de identidad.
 *
 * La ficha de Rust distingue una identidad **pendiente** (aún no confirmada) de una
 * desconocida o contradictoria (ya contestada). Antes las tres caían en el mismo
 * «pendiente de confirmar», que de un dato que falta hacía una espera en curso. No se
 * introduce ningún estado nuevo: solo se lee `pertenencia`, que ya viaja en el contrato.
 *
 * [F3] La chapa «Pendiente» solo se pinta cuando Rust dice `pendiente`. Cuando no hay
 * `aviso` el texto es neutro («Información de identidad no disponible»): decir
 * «pendiente de confirmar» sobre una ficha vacía convertía la ausencia en espera.
 */
function MotivoNoSeleccionable({ identidad }: { identidad: IdentidadParaFicha | undefined }) {
  return (
    <span className="block text-[11px] text-[var(--text-muted)]" data-testid="selector-no-comparable">
      {identidad?.pertenencia === 'pendiente' ? (
        <span
          className="mr-1 inline-flex items-center rounded-full border border-caution/50 bg-[var(--caution-bg)] px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wide text-[var(--caution)] align-middle"
          data-testid="selector-identidad-pendiente"
        >
          Pendiente
        </span>
      ) : null}
      {identidad?.aviso || 'Información de identidad no disponible'}
    </span>
  );
}

/** Estilo del botón Ref./Cand.: marcado, disponible o bloqueado por identidad. */
function claseDelBoton(activo: boolean, seleccionable: boolean): string {
  if (activo) return 'bg-[var(--action)] text-[var(--action-fg)] border-[var(--action)]';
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
  onComparar,
  puedeCompararAhora,
}: Props) {
  const { seleccion, alternar, quitar, limpiar, estado, puedeComparar, ejecutar, comparando } =
    resultado;

  /**
   * Condición **efectiva** del botón.
   *
   * [C.1.D.2 · U3] Se combinan las dos cosas que tienen que darse: la selección es
   * comparable y el coordinador no está ocupado guardando. El `&&` con el valor del
   * coordinador se aplica **sea** cual sea su estado, para que un coordinador que diga
   * «todavía no» nunca quede tapado por el criterio de selección.
   */
  const sePuedeCompararAhora = puedeComparar && (puedeCompararAhora ?? true);

  // Del historial se pinta lo más reciente arriba, pero la selección conserva su orden.
  const filas = [...benchmarks].reverse();

  const etiqueta = (id: string) =>
    etiquetaPrueba(benchmarks.find((b) => b.id === id) ?? null);

  return (
    <section className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
      <header className="flex items-start justify-between gap-3 mb-3">
        <div className="min-w-0">
          <h3 className="text-sm font-bold text-[var(--text)]">Comparar pruebas</h3>
          <p className="mt-1 text-xs text-[var(--text-muted)] leading-relaxed">
            {descripcion ??
              'Marca las pruebas que quieras comparar: una por lado compara esas dos; varias, el conjunto. La app no reparte el historial por su cuenta.'}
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
            /* [C.1.D.2] `color-scheme: dark` hace que WebKitGTK pinte el desplegable
               **nativo** con los colores del tema oscuro. Sin él, el control sale con fondo
               claro del sistema y el texto, heredado del tema, casi blanco: ilegible.
               Es una propiedad CSS, no un color inventado, y se limita a este control:
               el tema global no cambia. Los `<option>` van explícitos porque el desplegable
               abierto lo pinta el motor y algunos no respetan `color-scheme`. */
            style={{
              colorScheme: 'dark',
              backgroundColor: 'var(--bg)',
              color: 'var(--text)',
            }}
            className="min-w-0 flex-1 px-2 py-1.5 rounded-lg text-xs bg-[var(--bg)] border border-[var(--border)] text-[var(--text)] focus:outline-none focus:border-[var(--accent)]"
          >
            {juegos.map((j) => (
              <option
                key={j.clave}
                value={j.clave}
                style={{ backgroundColor: 'var(--surface)', color: 'var(--text)' }}
              >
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
                {seleccionable ? null : <MotivoNoSeleccionable identidad={identidad} />}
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
                          : `${identidad?.aviso || 'Información de identidad no disponible'}. ${identidad?.explicacion || ''}`.trim()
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

      {/* [C.1.D.2] La evaluación es una **acción explícita**. Marcar pruebas deja la
          selección preparada y no pide nada a Rust; solo este botón evalúa.

          El gesto va al **coordinador**, no al hook de grupos: es él quien decide a qué
          comando se pregunta según la cardinalidad. Llamar a `ejecutar` directamente
          mandaría una pareja 1+1 al motor de grupos, que es justo lo que no se debe hacer. */}
      <div className="mt-3 flex items-center gap-2">
        <button
          type="button"
          onClick={onComparar ?? ejecutar}
          disabled={!sePuedeCompararAhora}
          data-testid="comparar-pruebas"
          className="px-3 py-1.5 rounded-lg text-[11px] font-bold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
        >
          {comparando ? 'Comparando…' : 'Comparar'}
        </button>
      </div>

      {/* Sin selección válida no se pide nada al backend, y se dice por qué. */}
      <p className="mt-2 text-[11px] text-[var(--text-muted)] leading-relaxed" role="status">
        {estado.tipo === 'comparando'
          ? 'Comparando la selección…'
          : estado.tipo === 'rechazada'
            ? textoDelRechazo(estado)
            : estado.tipo === 'rechazada_individual'
              ? textoDelRechazoIndividual(estado.error)
              : estado.tipo === 'sin_seleccion'
                ? textoDeSeleccionSinEvaluar(seleccion)
                : 'Comparación hecha con la selección actual.'}
      </p>
    </section>
  );
}

/**
 * Texto del estado **sin evaluación**, que son tres situaciones distintas.
 *
 * [C.1.D.2 · F3] Antes había solo dos textos —vacía e incompleta— y se aplicaban a
 * `estado.tipo === 'sin_seleccion'`, que también es el estado de una selección **completa
 * todavía sin evaluar**. Con 1 referencia y 2 candidatas el selector ya permitía pulsar
 * «Comparar» y, a la vez, decía «Faltan pruebas en uno de los dos grupos»: se contradecía
 * consigo mismo, y el mensaje era falso.
 *
 * Los tres casos se distinguen por la **composición**, que es lo único que este texto
 * describe. La acreditación de identidad no entra aquí: tiene su propia presentación
 * (`puedeComparar`, los avisos por ficha y el estado del botón), y mezclarla haría que este
 * texto afirmara cosas sobre datos que no le toca juzgar.
 */
function textoDeSeleccionSinEvaluar(seleccion: {
  referencia: string[];
  candidata: string[];
}): string {
  const hayReferencia = seleccion.referencia.length > 0;
  const hayCandidata = seleccion.candidata.length > 0;
  if (!hayReferencia && !hayCandidata) {
    return 'Selecciona al menos una prueba en cada grupo para comparar.';
  }
  // Completa y sin resultado todavía: lo único que falta es el gesto.
  if (hayReferencia && hayCandidata) {
    return 'Pulsa «Comparar» para evaluar las pruebas seleccionadas.';
  }
  return 'Faltan pruebas en uno de los dos grupos: no se compara hasta que haya al menos una en cada uno.';
}

/**
 * Texto del rechazo del camino **individual**.
 *
 * Lo redacta Rust cuando puede (`mensaje`), y aquí solo se traduce el **código** de la
 * situación. No se analiza ningún texto libre, y no se reutiliza el mensaje de los grupos:
 * un rechazo de `compare_benchmarks_evaluada` no es una `FallaDeGrupo`.
 */
function textoDelRechazoIndividual(error: unknown): string {
  if (error && typeof error === 'object') {
    const e = error as { tipo?: string; situacion?: string; mensaje?: string };
    if (e.tipo === 'identidad_no_comparable') {
      return (
        mensajeDeSituacion(e.situacion) ??
        e.mensaje ??
        'Las dos pruebas seleccionadas no se pueden comparar por su identidad.'
      );
    }
    if (e.mensaje) return e.mensaje;
  }
  return 'No se pudo comparar la pareja seleccionada.';
}
