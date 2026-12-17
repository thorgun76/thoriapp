import { useEffect, useRef } from 'react';

/**
 * Aislamiento del foco para diálogos modales (INC-01.G.8).
 *
 * Extrae **solo** el mecanismo común que ya funcionaba en `SaveProfileModal` (INC-01.G.2):
 *
 *  1. Cálculo de controles enfocables en el orden del DOM (una única fuente para el ciclo
 *     de Tab y para la recuperación: si usaran criterios distintos podrían discrepar en
 *     mitad de un movimiento).
 *  2. Ciclo explícito y cerrado de Tab/Shift+Tab. Cada paso se intercepta y el siguiente
 *     control se calcula aquí, sin delegar en el orden secuencial del navegador, que puede
 *     diferir del DOM y dejar salir el foco (V16).
 *  3. Recuperación localizada del foco (`focusin` en `document`): si algo externo lleva el
 *     foco fuera del diálogo mientras está abierto, vuelve al primer control disponible o
 *     al contenedor si no hay ninguno.
 *  4. Registro y limpieza del listener de `focusin` (solo con el diálogo lógicamente
 *     abierto; se retira al cerrar y al desmontar).
 *
 * **No** absorbe lo particular de cada diálogo: semántica ARIA, foco inicial, `tabIndex`
 * del contenedor, restauración del foco al cancelar, estado `guardando`, Escape o clic
 * fuera. Tampoco gestiona ventanas modales globales ni contexto: es un hook local que se
 * enchufa al contenedor real del diálogo.
 *
 * `opciones.suspenderRecuperacion` permite a un consumidor suspender **sincrónicamente**
 * la recuperación durante una transición propia (por ejemplo, la restauración del foco al
 * cancelar en `SaveProfileModal`). El booleano `activo` sola no basta si el listener sigue
 * registrado hasta que React ejecuta el efecto pasivo.
 */
export interface OpcionesDeTrampaDeFoco {
  /**
   * Ref a un booleano que, mientras sea `true`, hace que la recuperación `focusin` no
   * actúe. Se consulta en el momento del evento, no en el render, para que un cierre
   * síncrono (como `onCancel`) suspenda la recuperación antes de que el efecto pasivo
   * tenga oportunidad de limpiar el listener.
   */
  suspenderRecuperacion?: { current: boolean };
}

export function useTrampaDeFoco(
  activo: boolean,
  opciones: OpcionesDeTrampaDeFoco = {}
): {
  contenedorRef: React.MutableRefObject<HTMLDivElement | null>;
  alPulsarTecla: (e: React.KeyboardEvent<HTMLDivElement>) => void;
} {
  const contenedorRef = useRef<HTMLDivElement>(null);
  const suspender = opciones.suspenderRecuperacion;

  /**
   * Controles enfocables del diálogo, en el orden del DOM (el visual y el de Tab).
   *
   * Excluye deshabilitados, `tabIndex={-1}` y lo marcado `aria-hidden`. Es la única
   * fuente para el ciclo de Tab y para la recuperación del foco.
   */
  const controlesEnfocables = (cont: HTMLElement): HTMLElement[] =>
    Array.from(
      cont.querySelectorAll<HTMLElement>('input, textarea, select, button, [href], [tabindex]')
    ).filter(
      (el) =>
        !(el as HTMLInputElement).disabled &&
        el.tabIndex !== -1 &&
        el.getAttribute('aria-hidden') !== 'true'
    );

  /**
   * Tab/Shift+Tab no salen del diálogo y, si no hay controles disponibles, el foco se
   * queda en el contenedor. No se intercepta ninguna otra tecla: Enter, Escape y el resto
   * siguen su curso normal.
   */
  const alPulsarTecla = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== 'Tab') return;
    const cont = contenedorRef.current;
    if (!cont) return;
    const focos = controlesEnfocables(cont);
    const activoEl = document.activeElement as HTMLElement | null;
    if (focos.length === 0) {
      e.preventDefault();
      cont.focus();
      return;
    }
    const primero = focos[0];
    const ultimo = focos[focos.length - 1];
    const indice = activoEl ? focos.indexOf(activoEl) : -1;
    e.preventDefault();
    if (e.shiftKey) {
      // Desde el contenedor, fuera de la lista o en el primero: al último.
      if (indice <= 0) {
        ultimo.focus();
        return;
      }
      focos[indice - 1].focus();
      return;
    }
    // Desde el contenedor, fuera de la lista o en el último: al primero.
    if (indice < 0 || indice >= focos.length - 1) {
      primero.focus();
      return;
    }
    focos[indice + 1].focus();
  };

  /**
   * Recuperación localizada del foco mientras el diálogo está abierto.
   *
   * Se activa **solo** con `activo === true` y se limpia al dejar de estarlo o al
   * desmontarse. No roba el foco a otro diálogo legítimamente activo: si el elemento
   * enfocado está dentro de un `[role="dialog"]` distinto de este, no se toca.
   */
  useEffect(() => {
    if (!activo) return;
    const alCambiarElFoco = (e: Event) => {
      const cont = contenedorRef.current;
      if (!cont) return;
      // Un cierre en curso que manda sobre la recuperación (p. ej. la restauración del
      // foco al cancelar en SaveProfileModal) la suspende de forma síncrona.
      if (suspender?.current) return;
      const objetivo = e.target;
      if (!(objetivo instanceof HTMLElement)) return;
      if (cont.contains(objetivo)) return;
      // Otro diálogo activo: no se le quita el foco.
      const otroDialogo = objetivo.closest('[role="dialog"]');
      if (otroDialogo && otroDialogo !== cont) return;
      const focos = controlesEnfocables(cont);
      if (focos.length === 0) {
        cont.focus();
        return;
      }
      focos[0].focus();
    };
    document.addEventListener('focusin', alCambiarElFoco);
    return () => document.removeEventListener('focusin', alCambiarElFoco);
  }, [activo, suspender]);

  return { contenedorRef, alPulsarTecla };
}
