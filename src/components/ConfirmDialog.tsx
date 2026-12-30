import { useState } from 'react';
import { resolverMensaje, translator, type Translate } from '../i18n/recursos';
import type { ConfirmRequest } from '../hooks/useConfirm';
import { useTrampaDeFoco } from '../hooks/useTrampaDeFoco';

/**
 * Cuadro de confirmación con el estilo de la app.
 *
 * Se usa en lugar de `window.confirm()` y `window.prompt()`, que en Tauri abren
 * el diálogo nativo del sistema y rompen la estética de la ventana.
 */
export function ConfirmDialog({
  state,
  onClose,
  t = translator('es'),
}: {
  state: ConfirmRequest;
  onClose: () => void;
  /** Los consumidores aún no localizados conservan su presentación española. */
  t?: Translate;
}) {
  // Solo se usa cuando el cuadro pide un valor (sustituye a prompt()).
  const [value, setValue] = useState(state.input?.defaultValue ?? '');

  // [INC-01.G.8] Aislamiento del foco: el mismo ciclo de Tab y la misma recuperación
  // `focusin` que usa `SaveProfileModal`. Se activa siempre porque el componente solo se
  // monta cuando hay una confirmación abierta; al cerrarse se desmonta y el listener se
  // retira. No se añade restauración genérica del foco: este diálogo no la tenía.
  const { contenedorRef, alPulsarTecla } = useTrampaDeFoco(true);

  const confirm = () => {
    const { input, onConfirm } = state;
    const current = value.trim();
    onClose();
    if (input) {
      if (current) input.onSubmit(current);
      return;
    }
    onConfirm?.();
  };

  const primaryClass =
    state.tone === 'primary'
      ? 'bg-[var(--action)] hover:bg-[var(--action-hover)] focus-visible:ring-2 focus-visible:ring-[var(--action)]'
      : 'bg-[var(--error)] hover:opacity-90 focus-visible:ring-2 focus-visible:ring-[var(--error)]';

  return (
    <div
      className="fixed inset-0 z-[60] flex items-center justify-center p-4 bg-black/60"
      onClick={() => {
        // Clic fuera = salida segura: igual que Escape, no elige ninguna acción.
        state.onDismiss?.();
        onClose();
      }}
    >
      <div
        ref={contenedorRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
        tabIndex={-1}
        onKeyDown={alPulsarTecla}
        onClick={(e) => e.stopPropagation()}
        className={`w-full ${state.variant === 'cambios' ? 'max-w-[660px]' : 'max-w-sm'} p-5 rounded-xl bg-[var(--surface)] border-2 border-[var(--border)] shadow-2xl`}
      >
        {state.variant === 'cambios' ? (
          <div className="flex items-start gap-3 mb-3">
            {/* Triángulo de advertencia en ámbar: el mismo tono que la app usa para lo que
                conviene mirar dos veces. Es decorativo, el título ya lo dice. */}
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              className="w-5 h-5 shrink-0 mt-0.5 text-amber-400"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0Z" />
              <line x1="12" y1="9" x2="12" y2="13" />
              <line x1="12" y1="17" x2="12.01" y2="17" />
            </svg>
            <h4 id="confirm-title" className="text-base font-bold text-[var(--text)]">
              {resolverMensaje(state.title, t)}
            </h4>
          </div>
        ) : (
          <h4 id="confirm-title" className="text-base font-bold text-[var(--text)] mb-2">
            {resolverMensaje(state.title, t)}
          </h4>
        )}
        <p
          className={`text-sm text-[var(--text-muted)] ${state.variant === 'cambios' ? 'mb-5 pl-8' : 'mb-5'}`}
        >
          {resolverMensaje(state.message, t)}
        </p>

        {state.input && (
          <label className="block mb-5">
            <span className="block text-xs font-semibold text-[var(--text-muted)] mb-1.5">
              {resolverMensaje(state.input.label, t)}
            </span>
            <input
              type="text"
              autoFocus
              value={value}
              placeholder={state.input.placeholder === undefined ? undefined : resolverMensaje(state.input.placeholder, t)}
              onChange={(e) => setValue(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') confirm();
              }}
              className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm text-[var(--text)] font-mono focus:outline-none focus:border-action/60 focus:ring-2 focus:ring-action/20"
            />
          </label>
        )}

        <div
          className={
            state.variant === 'cambios'
              ? // Tres columnas iguales en escritorio y una columna en ventanas estrechas.
                // La cuadrícula estira las acciones a la altura de la más alta de cada fila.
                'grid grid-cols-1 items-stretch gap-2 pt-4 border-t border-[var(--border)] md:grid-cols-3'
              : 'flex flex-wrap justify-end gap-2'
          }
        >
          {/* Cancelar va primero en el cuadro de cambios con perfil (izquierda → derecha:
              Cancelar, Descartar, Guardar y continuar). En el resto de cuadros se mantiene
              el orden de siempre: acciones extra y después Cancelar. */}
          {state.variant === 'cambios' && !state.sinCancelar && (
            <button
              type="button"
              autoFocus={!state.input}
              onClick={onClose}
              className="px-4 py-2 rounded-lg text-sm font-semibold bg-transparent text-[var(--text-muted)] border border-transparent hover:text-[var(--text)] hover:bg-[var(--bg)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
            >
              {t('common.cancel')}
            </button>
          )}
          {/* Acciones de tres vías (guardar / descartar / cancelar). Se cierran igual que
              el resto: la acción se ejecuta después de cerrar, para que un fallo suyo no
              deje el diálogo abierto encima del error. */}
          {state.accionesExtra?.map((accion) => {
            const Icono = accion.icon;
            return (
              <button
                key={typeof accion.label === 'string' ? accion.label : accion.label.key}
                type="button"
                autoFocus={accion.autoFocus}
                onClick={() => {
                  onClose();
                  accion.onSelect();
                }}
                className={
                  // En el cuadro de cambios **todos** los botones llevan el mismo trato: el
                  // morado de acción con texto e icono oscuros. La diferencia de color no
                  // puede ser la que diga cuál es seguro. En el resto se mantiene el estilo
                  // de siempre.
                  state.variant === 'cambios'
                    ? 'flex w-full min-w-0 min-h-[44px] items-center justify-center gap-2 px-3 py-2 rounded-lg text-center text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]'
                    : accion.tone === 'primary'
                      ? 'px-4 py-2 rounded-lg text-sm font-semibold text-[var(--action-fg)] bg-[var(--action)] hover:bg-[var(--action-hover)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]'
                      : accion.tone === 'danger'
                        ? 'px-4 py-2 rounded-lg text-sm font-semibold text-white bg-[var(--error)] hover:opacity-90 transition-colors'
                        : 'px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--bg)] text-[var(--text)] border border-[var(--border)] hover:border-action/50 transition-colors'
                }
              >
                {Icono && <Icono className="w-4 h-4 shrink-0" aria-hidden="true" />}
                {resolverMensaje(accion.label, t)}
              </button>
            );
          })}
          {!state.sinCancelar && state.variant !== 'cambios' && (
            <button
              type="button"
              autoFocus={!state.input}
              onClick={onClose}
              className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--bg)] text-[var(--text)] border border-[var(--border)] hover:border-action/50 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--action)]"
            >
              {t('common.cancel')}
            </button>
          )}
          {!state.sinConfirmar && (
            <button
              type="button"
              onClick={confirm}
              className={`px-4 py-2 rounded-lg text-sm font-semibold text-white transition-colors focus-visible:outline-none ${primaryClass}`}
            >
              {resolverMensaje(state.confirmLabel, t)}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

/**
 * Aviso breve en la esquina inferior derecha. Es el mismo toast que usan
 * Pruebas y Mis pruebas, para que todos los avisos se vean igual.
 */
export function Toast({ message }: { message: string }) {
  return (
    <div
      role="status"
      className="fixed bottom-6 right-6 z-50 px-5 py-3 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl shadow-action/20 text-sm font-semibold text-white"
    >
      {message}
    </div>
  );
}
