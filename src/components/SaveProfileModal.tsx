import { useEffect, useId, useRef } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { useTrampaDeFoco } from '../hooks/useTrampaDeFoco';

interface SaveProfileModalProps {
  open: boolean;
  name: string;
  notes: string;
  onNameChange: (value: string) => void;
  onNotesChange: (value: string) => void;
  onCancel: () => void;
  /**
   * Crea un perfil nuevo con el nombre escrito. Nunca sobrescribe: si ya existe uno con
   * ese nombre, lo dice `onSaveError`.
   */
  onSave: () => void;
  /**
   * Perfil cargado, si lo hay. Con él se ofrece actualizarlo en el sitio en vez de crear
   * otro, que es lo que se quiere el 90 % de las veces.
   */
  perfilCargado?: string | null;
  /** Actualiza el perfil cargado. Solo se ofrece si hay uno. */
  onUpdate?: () => void;
  /**
   * Hay un guardado en curso. Bloquea los botones para que un segundo gesto no cree otro
   * perfil: el diálogo no se cierra hasta que Rust confirma, y ese hueco es justo donde se
   * pulsaba «Guardar» otra vez.
   */
  guardando?: boolean;
  /**
   * Error del último intento de guardado. Se pinta **dentro** del diálogo, que es donde el
   * usuario está mirando: antes solo se avisaba con una notificación que salía por debajo
   * del fondo desenfocado, de modo que un fallo parecía no haber hecho nada.
   *
   * `null` = no hay error que mostrar.
   */
  errorDelGuardado?: string | null;
}

/** Modal para nombrar y guardar la configuración actual como perfil. */
export function SaveProfileModal({
  open,
  name,
  notes,
  onNameChange,
  onNotesChange,
  onCancel,
  onSave,
  perfilCargado = null,
  onUpdate,
  guardando = false,
  errorDelGuardado = null,
}: SaveProfileModalProps) {
  // [INC-01.E.7 / INC-01.G.2] Accesibilidad y foco del diálogo.
  // - `aria-labelledby` se asocia al título visible (`h3`) y `aria-modal` declara que el
  //   resto de la interfaz queda inaccesible mientras tanto (el fondo se marca `inert`
  //   en App mientras este modal está abierto).
  // - `tabIndex={-1}` permite que el contenedor retenga el foco cuando todos los controles
  //   están deshabilitados (`guardando`), sin activar nada.
  // - [INC-01.G.2] El ciclo de Tab se resuelve **entero** aquí: cada paso se intercepta y
  //   el siguiente control se calcula en el orden del DOM. Antes los pasos intermedios se
  //   delegaban al navegador y, si su orden secuencial difería del calculado, el foco
  //   podía salir del diálogo (INC-01.G, V16).
  // - [INC-01.G.2] Un `focusin` localizado devuelve el foco al diálogo si algo externo lo
  //   mueve fuera mientras sigue abierto.
  // - [INC-01.G.8] El ciclo de Tab y esa recuperación viven ahora en `useTrampaDeFoco`, la
  //   misma implementación que usa `ConfirmDialog`. Lo particular de este modal —foco
  //   inicial, estado `guardando`, restauración del foco al cancelar— se queda aquí.
  const tituloId = useId();
  // Elemento que tenía el foco antes de abrir: es a donde vuelve al cancelar, y solo
  // entonces.
  const focoPrevioRef = useRef<HTMLElement | null>(null);
  const estabaAbiertoRef = useRef(false);
  // Se marca que el cierre actual es una cancelación (no un guardado exitoso).
  const cierrePorCancelacionRef = useRef(false);

  // La protección de cancelación se pasa al hook por referencia: `cierrePorCancelacionRef`
  // la cambia `alCancelar` de forma síncrona, antes de que el efecto pasivo del hook tenga
  // oportunidad de limpiar el listener de `focusin`.
  const { contenedorRef: dialogoRef, alPulsarTecla } = useTrampaDeFoco(open, {
    suspenderRecuperacion: cierrePorCancelacionRef,
  });

  // Se captura **en el render** en que `open` pasa a true: cuando el commit pinta el
  // diálogo y `autoFocus` mueve el foco al nombre, el elemento anterior ya no sería
  // recuperable desde un efecto. Es una lectura, no una suscripción.
  if (open && !estabaAbiertoRef.current) {
    const activo = document.activeElement;
    focoPrevioRef.current =
      activo instanceof HTMLElement && activo !== document.body ? activo : null;
    cierrePorCancelacionRef.current = false;
  }
  estabaAbiertoRef.current = open;

  useEffect(() => {
    if (open || !cierrePorCancelacionRef.current) return;
    cierrePorCancelacionRef.current = false;
    const previo = focoPrevioRef.current;
    focoPrevioRef.current = null;
    if (!previo || !previo.isConnected) return;
    // No se enfoca un control deshabilitado.
    if ((previo as HTMLButtonElement).disabled) return;
    // Si el foco ya está en otro sitio (otro diálogo abierto, navegación posterior), no se
    // pisa: solo se restaura cuando el foco sigue dentro de este diálogo o sin asignar.
    const activo = document.activeElement;
    const enEsteModal = !!dialogoRef.current && !!activo && dialogoRef.current.contains(activo);
    if (activo && activo !== document.body && !enEsteModal) return;
    previo.focus();
  }, [open]);

  // Mientras se guarda, todos los controles están deshabilitados: el foco debe poder
  // quedarse en el contenedor (que no activa nada) en vez de perderse en `body`.
  useEffect(() => {
    if (!open || !guardando) return;
    const cont = dialogoRef.current;
    if (!cont) return;
    const activo = document.activeElement;
    if (!activo || activo === document.body || cont.contains(activo)) {
      if (activo !== cont) cont.focus();
    }
  }, [open, guardando]);

  /** Cancelar es la única salida que restaura el foco; guardar puede navegar. */
  const alCancelar = () => {
    cierrePorCancelacionRef.current = true;
    onCancel();
  };

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4"
          // Solo cierra si el clic es en el fondo (antes, arrastrar desde dentro soltaba
          // fuera y cerraba el diálogo a media escritura) y no hay un guardado en curso.
          onClick={(e) => {
            if (e.target === e.currentTarget && !guardando) alCancelar();
          }}
        >
          <motion.div
            ref={dialogoRef}
            role="dialog"
            aria-modal="true"
            aria-labelledby={tituloId}
            tabIndex={-1}
            onKeyDown={alPulsarTecla}
            initial={{ scale: 0.9, opacity: 0 }}
            animate={{ scale: 1, opacity: 1 }}
            exit={{ scale: 0.9, opacity: 0 }}
            className="bg-[var(--surface)] border border-[var(--border)] rounded-2xl max-w-md w-full p-6 focus:outline-none"
            onClick={(e) => e.stopPropagation()}
          >
            <h3 id={tituloId} className="text-lg font-bold mb-4">
              Guardar perfil
            </h3>
            {perfilCargado && (
              <p className="text-xs text-[var(--text-muted)] mb-4 -mt-2 leading-snug">
                Hay un perfil cargado: <strong>{perfilCargado}</strong>. Puedes actualizarlo o
                guardar esta configuración como uno nuevo.
              </p>
            )}
            <div className="space-y-4">
              {errorDelGuardado && (
                <p
                  role="alert"
                  data-error-de-guardado
                  className="text-xs text-[var(--error)] bg-[var(--error-bg)] border border-[var(--error)]/30 rounded-lg px-3 py-2 leading-snug"
                >
                  {errorDelGuardado}
                </p>
              )}
              <div>
                <label className="text-sm font-semibold text-[var(--text)] mb-2 block">
                  Nombre del perfil
                </label>
                <input
                  type="text"
                  value={name}
                  onChange={(e) => onNameChange(e.target.value)}
                  placeholder="Ej: Competitivo, Calidad visual, etc."
                  disabled={guardando}
                  className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm focus:outline-none focus:border-[var(--action)] disabled:opacity-50 disabled:cursor-not-allowed"
                  autoFocus
                />
              </div>
              <div>
                <label className="text-sm font-semibold text-[var(--text)] mb-2 block">
                  Notas (opcional)
                </label>
                <textarea
                  value={notes}
                  onChange={(e) => onNotesChange(e.target.value)}
                  placeholder="Describe esta configuración..."
                  disabled={guardando}
                  className="w-full px-3 py-2 rounded-lg bg-[var(--bg)] border border-[var(--border)] text-sm focus:outline-none focus:border-[var(--action)] resize-none disabled:opacity-50 disabled:cursor-not-allowed"
                  rows={3}
                />
              </div>
              <div className="flex gap-3">
                <button
                  onClick={alCancelar}
                  disabled={guardando}
                  className="flex-1 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--bg)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  Cancelar
                </button>
                {/* «Actualizar» solo aparece con un perfil cargado: sin él no hay nada que
                    actualizar, y crearlo a espaldas del usuario es justo lo que no debe
                    pasar. */}
                {perfilCargado && onUpdate && (
                  <button
                    onClick={onUpdate}
                    disabled={guardando}
                    className="flex-1 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                  >
                    Actualizar «{perfilCargado}»
                  </button>
                )}
                <button
                  onClick={onSave}
                  disabled={!name.trim() || guardando}
                  aria-busy={guardando}
                  className={`flex-1 px-4 py-2 rounded-lg text-sm font-semibold transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                    perfilCargado
                      ? 'bg-[var(--bg)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)]'
                      : 'bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)]'
                  }`}
                >
                  {guardando
                    ? 'Guardando…'
                    : perfilCargado
                      ? 'Guardar como nuevo'
                      : 'Guardar'}
                </button>
              </div>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
