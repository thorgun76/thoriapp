import { useEffect, useState } from 'react';

export interface ConfirmRequest {
  title: string;
  message: string;
  confirmLabel: string;
  /** Opcional si el cuadro solo recoge un valor (ver `input`). */
  onConfirm?: () => void;
  /** Si se indica, el cuadro muestra un campo de texto (sustituye a prompt()). */
  input?: {
    label: string;
    defaultValue: string;
    placeholder?: string;
    onSubmit: (value: string) => void;
  };
  /** Color del botón principal: rojo para acciones destructivas (por defecto). */
  tone?: 'danger' | 'primary';
  /**
   * Presentación específica del cuadro.
   *
   * Existe para que un cuadro pueda tener su propio diseño **sin** cambiar el de los demás:
   * solo `cambios` (salir con modificaciones sin guardar) usa icono de advertencia, botones
   * rojos de contorno en vez de relleno y botón principal morado. El resto sigue igual.
   */
  variant?: 'cambios';
  /**
   * Omite el botón «Cancelar».
   *
   * Solo para cuadros donde otra acción ya significa «no hacer nada» y tenerlas dos sería
   * ofrecer lo mismo dos veces con distinto nombre. Escape y el clic fuera siguen cerrando
   * sin ejecutar nada.
   */
  sinCancelar?: boolean;
  /**
   * Omite el botón principal (`confirmLabel`).
   *
   * Cuando el cuadro ofrece tres salidas y una de ellas ya es «no hacer nada», el botón
   * principal sobra: se queda como una de las acciones y el cierre seguro lo cubre Escape.
   */
  sinConfirmar?: boolean;
  /**
   * Botones adicionales, a la izquierda de «Cancelar».
   *
   * Existe porque descartar trabajo tiene tres salidas razonables, no dos: guardar lo que
   * hay y seguir, perderlo y seguir, o no hacer nada. Con solo «Cancelar / Aceptar» el
   * usuario tenía que elegir entre abortar o perder los cambios, y el caso «guárdalos antes
   * de continuar» no se podía ni expresar.
   *
   * Se pintan en orden; «Cancelar» va siempre al final y nunca ejecuta nada.
   */
  accionesExtra?: {
    label: string;
    /** `primary` para la recomendada (guardar), `danger` para la destructiva. */
    tone?: 'danger' | 'primary' | 'neutral';
    onSelect: () => void;
  }[];
}

/**
 * Sustituye a `window.confirm()`, que bloquea la ventana entera en Tauri.
 *
 * Devuelve el estado del cuadro, la función para pedir una confirmación y la de
 * cerrarlo. Escape cierra el cuadro sin ejecutar nada.
 */
export function useConfirm() {
  const [confirmState, setConfirmState] = useState<ConfirmRequest | null>(null);

  useEffect(() => {
    if (!confirmState) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setConfirmState(null);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [confirmState]);

  const ask = (request: ConfirmRequest) => setConfirmState(request);
  const close = () => setConfirmState(null);

  return { confirmState, ask, close };
}

/**
 * Toast que se borra solo a los `ms` milisegundos. Cualquier componente con
 * avisos breves repite este patrón, así que vive aquí.
 */
export function useToast(ms = 3000) {
  const [toast, setToast] = useState<string | null>(null);

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), ms);
    return () => clearTimeout(timer);
  }, [toast, ms]);

  return { toast, setToast };
}
