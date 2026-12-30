import { useCallback, useEffect, useState } from 'react';
import type { ComponentType, Dispatch, SetStateAction } from 'react';
import { mismoMensaje, type TextoPresentacion } from '../i18n/recursos';

export interface ConfirmRequest {
  title: TextoPresentacion;
  message: TextoPresentacion;
  confirmLabel: TextoPresentacion;
  /** Opcional si el cuadro solo recoge un valor (ver `input`). */
  onConfirm?: () => void;
  /**
   * Se invoca al cerrar el cuadro **sin** elegir ninguna acción: Escape o clic fuera.
   *
   * Existe para que la salida segura pueda limpiar lo mismo que limpiaría su botón «no
   * hacer nada» (la continuación pendiente, en los cuadros de cambios). Los cierres que
   * elige el usuario en un botón **no** pasan por aquí.
   */
  onDismiss?: () => void;
  /** Si se indica, el cuadro muestra un campo de texto (sustituye a prompt()). */
  input?: {
    label: TextoPresentacion;
    defaultValue: string;
    placeholder?: TextoPresentacion;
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
    label: TextoPresentacion;
    /** `primary` para la recomendada (guardar), `danger` para la destructiva. */
    tone?: 'danger' | 'primary' | 'neutral';
    /** Icono monocromático a la izquierda del texto (`aria-hidden`). */
    icon?: ComponentType<{
      className?: string;
      'aria-hidden'?: boolean | 'true' | 'false';
    }>;
    /** Recibe el foco inicial del cuadro. Solo debe llevarlo la salida segura. */
    autoFocus?: boolean;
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
      if (e.key === 'Escape') {
        // Escape es una salida segura: no elige ninguna acción, así que limpia igual que
        // lo haría el botón «no hacer nada» del cuadro.
        confirmState.onDismiss?.();
        setConfirmState(null);
      }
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
export function useToast<T extends TextoPresentacion = string>(ms = 3000) {
  const [toast, setToastInterno] = useState<T | null>(null);
  // Conserva la identidad del setter y la deduplicación de cadenas del hook anterior.
  // Dos mensajes con la misma clave y los mismos parámetros no reinician el plazo.
  const setToast = useCallback<Dispatch<SetStateAction<T | null>>>((value) => {
    setToastInterno((actual) => {
      const nuevo = typeof value === 'function' ? value(actual) : value;
      if (actual !== null && nuevo !== null && mismoMensaje(actual, nuevo)) return actual;
      return nuevo;
    });
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToastInterno(null), ms);
    return () => clearTimeout(timer);
  }, [toast, ms]);

  return { toast, setToast };
}
