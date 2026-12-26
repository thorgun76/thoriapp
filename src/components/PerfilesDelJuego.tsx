import { useState } from 'react';
import { ChevronDown, FolderOpen, Save } from 'lucide-react';
import type { Profile } from '../lib/types';

export interface PerfilesDelJuegoProps {
  /** Perfiles de **este** juego, ya filtrados por su clave acreditada. Es una derivación de la colección única. */
  perfiles: Profile[];
  /** Id del perfil cargado en el editor, o `null` si no se ha cargado ninguno. */
  cargadoId: string | null;
  /** Nombre del perfil cargado, ya resuelto. `null` si no hay. */
  cargadoNombre: string | null;
  /** Hay cambios sin guardar respecto a la instantánea del perfil cargado. */
  sinGuardar: boolean;
  /** El motor está ocupado: no se puede cargar nada todavía. */
  ocupado: boolean;
  /**
   * Carga el perfil indicado. El padre decide si pide confirmación: este componente no
   * descarta cambios por su cuenta.
   */
  onCargar: (perfil: Profile) => void;
  /** Vuelve a la configuración del perfil cargado, descartando lo que haya encima. */
  onRestaurarCargado: () => void;
  /** Lleva a la biblioteca global de perfiles. */
  onGestionar: () => void;
}

/**
 * Perfiles guardados de este juego, en la franja de controles de su cabecera.
 *
 * Es un atajo para lo que más se hace con un perfil: cargarlo. La gestión (importar,
 * exportar, renombrar, borrar, ordenar) se queda en la pestaña global; aquí solo se elige
 * y se carga.
 *
 * Decisiones que no son de estilo:
 *
 * - **Seleccionar no carga.** El desplegable solo cambia qué perfil está elegido; el
 *   comando no se toca hasta pulsar «Cargar perfil». Cargar es una operación que puede
 *   descartar trabajo, así que no puede pasar por mover un `<select>`.
 * - **El alto no crece con el número de perfiles**: el selector es un `<select>` nativo,
 *   que además resuelve teclado y accesibilidad sin inventar nada.
 * - **No hay aquí un botón de guardar.** El guardado permanece en `CommandBox`.
 *   Restaurar el perfil cargado reutiliza la operación de carga del padre.
 */
export function PerfilesDelJuego({
  perfiles,
  cargadoId,
  cargadoNombre,
  sinGuardar,
  ocupado,
  onCargar,
  onRestaurarCargado,
  onGestionar,
}: PerfilesDelJuegoProps) {
  // Selección aparte de la carga: elegir un perfil en la lista no debe cambiar nada.
  const [seleccionado, setSeleccionado] = useState<string>('');
  const elegido = perfiles.find((p) => p.id === seleccionado) ?? null;

  const cargado = perfiles.find((p) => p.id === cargadoId) ?? null;
  // Un perfil cargado puede no estar en esta lista (se borró, o vino de otro sitio): se
  // enseña su nombre igual, porque es lo que el usuario tiene delante.
  const nombreCargado = cargado?.name ?? cargadoNombre;

  return (
    <section aria-labelledby="titulo-perfiles-del-juego" className="min-w-0 p-3 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
      <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1 mb-2">
        <h3 id="titulo-perfiles-del-juego" className="text-sm font-bold text-[var(--text)]">Perfiles del juego</h3>
        <span className="text-xs text-[var(--text-dim)]">
          {perfiles.length === 0
            ? 'ninguno'
            : `${perfiles.length} ${perfiles.length === 1 ? 'perfil' : 'perfiles'}`}
        </span>
      </div>

      {perfiles.length === 0 ? (
        <div className="flex flex-wrap items-center gap-2">
          <p className="min-w-0 flex-[1_1_16rem] text-xs text-[var(--text-muted)] leading-snug">
            Este juego no tiene perfiles guardados. Configúralo y usa «Guardar perfil» para
            crear el primero.
          </p>
          <button
            type="button"
            onClick={onGestionar}
            className="flex max-w-full items-center justify-center gap-2 px-3 py-2 rounded-lg text-xs font-semibold text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] hover:text-[var(--text)] transition-colors"
          >
            <FolderOpen className="w-3.5 h-3.5 shrink-0" aria-hidden="true" /> Ver todos los perfiles
          </button>
        </div>
      ) : (
        <>
          <div className="flex min-w-0 flex-wrap items-end gap-2">
            <div className="min-w-0 flex-[1_1_14rem]">
              {/* `<select>` nativo: con cien perfiles el alto no cambia. */}
              <label className="block text-xs text-[var(--text-muted)] mb-1" htmlFor="perfil-juego">
                Elegir perfil
              </label>
              <div className="relative">
                <select
                  id="perfil-juego"
                  value={seleccionado}
                  onChange={(e) => setSeleccionado(e.target.value)}
                  // Deshabilitado mientras el motor trabaja: cargar dos veces seguidas dejaría
                  // dos peticiones compitiendo por la misma revisión.
                  disabled={ocupado}
                  className="w-full appearance-none px-3 py-2 pr-8 rounded-lg text-sm bg-[var(--bg)] text-[var(--text)] border border-[var(--border)] hover:border-[var(--border-hover)] focus:outline-none focus:border-[var(--border-hover)] focus-visible:ring-2 focus-visible:ring-[var(--action)] disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
                >
                  <option value="">Selecciona un perfil…</option>
                  {perfiles.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                      {p.command ? '' : ' (antiguo)'}
                    </option>
                  ))}
                </select>
                <ChevronDown
                  className="w-3.5 h-3.5 absolute right-2.5 top-1/2 -translate-y-1/2 pointer-events-none text-[var(--text-dim)]"
                  aria-hidden="true"
                />
              </div>
            </div>

            <button
              type="button"
              onClick={() => elegido && onCargar(elegido)}
              disabled={!elegido || ocupado}
              className="flex max-w-full items-center justify-center gap-2 px-3 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
            >
              <Save className="w-3.5 h-3.5 shrink-0" aria-hidden="true" /> Cargar perfil
            </button>
            <button
              type="button"
              onClick={onGestionar}
              className="flex max-w-full items-center justify-center gap-2 px-3 py-2 rounded-lg text-xs font-semibold text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] hover:text-[var(--text)] transition-colors"
            >
              <FolderOpen className="w-3.5 h-3.5 shrink-0" aria-hidden="true" /> Gestionar todos los perfiles
            </button>
          </div>

          {/* Qué está cargado. Se dice «cargado», nunca «activo»: Steam no está usando
              nada de esto todavía, y confundirlo llevaría a pegar el comando creyendo que
              ya está aplicado. */}
          {nombreCargado && (
            <div className="mt-2 pt-2 border-t border-[var(--border)] flex min-w-0 flex-wrap items-center gap-2">
              <div className="flex min-w-0 flex-[1_1_12rem] flex-wrap items-baseline gap-x-2 gap-y-1">
                <span className="text-xs text-[var(--text-muted)]">Cargado</span>
                <strong
                  className="min-w-0 break-words text-xs text-[var(--text)]"
                  title={nombreCargado}
                >
                  {nombreCargado}
                </strong>
              </div>

              {sinGuardar && (
                <p className="text-xs text-[var(--caution)] leading-snug">
                  Cambios sin guardar en este perfil.
                </p>
              )}

              <button
                type="button"
                onClick={onRestaurarCargado}
                disabled={ocupado}
                className="max-w-full px-3 py-1.5 rounded-lg text-xs font-semibold text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] hover:text-[var(--text)] transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
              >
                Restaurar perfil cargado
              </button>
            </div>
          )}
        </>
      )}
    </section>
  );
}
