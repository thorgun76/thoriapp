import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { SaveProfileModal } from './SaveProfileModal';

afterEach(cleanup);

const base = {
  open: true,
  name: 'Rendimiento',
  notes: '',
  onNameChange: vi.fn(),
  onNotesChange: vi.fn(),
  onCancel: vi.fn(),
  onSave: vi.fn(),
};

describe('SaveProfileModal', () => {
  it('sin perfil cargado solo ofrece guardar uno nuevo', () => {
    render(<SaveProfileModal {...base} />);

    expect(screen.getByText('Guardar')).toBeTruthy();
    // «Actualizar» sin perfil cargado no tiene sentido: no hay nada que actualizar.
    expect(screen.queryByText(/Actualizar/)).toBeNull();
  });

  it('con un perfil cargado ofrece actualizarlo y guardar como nuevo', () => {
    const onUpdate = vi.fn();
    render(<SaveProfileModal {...base} perfilCargado="Rendimiento" onUpdate={onUpdate} />);

    // Se dice cuál está cargado: no puede haber duda de qué se sobrescribe.
    expect(screen.getByText(/Hay un perfil cargado/)).toBeTruthy();
    expect(screen.getByText('Guardar como nuevo')).toBeTruthy();

    fireEvent.click(screen.getByText('Actualizar «Rendimiento»'));
    expect(onUpdate).toHaveBeenCalledTimes(1);
    expect(base.onSave).not.toHaveBeenCalled();
  });

  it('«Guardar como nuevo» crea en vez de actualizar', () => {
    const onSave = vi.fn();
    const onUpdate = vi.fn();
    render(
      <SaveProfileModal {...base} onSave={onSave} perfilCargado="Viejo" onUpdate={onUpdate} />
    );

    fireEvent.click(screen.getByText('Guardar como nuevo'));
    expect(onSave).toHaveBeenCalledTimes(1);
    // Nunca actualiza por su cuenta: son dos botones distintos a propósito.
    expect(onUpdate).not.toHaveBeenCalled();
  });

  it('sin nombre no deja guardar', () => {
    render(<SaveProfileModal {...base} name="   " />);
    expect(
      (screen.getByText('Guardar').closest('button') as HTMLButtonElement).disabled
    ).toBe(true);
  });
});
describe('SaveProfileModal · INC-01.B campos bloqueados mientras se guarda', () => {
  const modal = () => document.querySelector('h3')?.closest('div')?.parentElement ?? document.body;

  it('con `guardando`, nombre y notas quedan deshabilitados y el botón dice «Guardando…»', () => {
    render(<SaveProfileModal {...base} guardando />);

    const nombre = document.querySelector(
      'input[placeholder^="Ej: Competitivo"]'
    ) as HTMLInputElement;
    const notas = document.querySelector(
      'textarea[placeholder^="Describe esta configuración"]'
    ) as HTMLTextAreaElement;
    expect(nombre).toBeTruthy();
    expect(notas).toBeTruthy();
    // Cambiar el nombre a medias dejaría el diálogo describiendo algo distinto de lo enviado.
    expect(nombre.disabled).toBe(true);
    expect(notas.disabled).toBe(true);

    const guardando = screen.getByText('Guardando…').closest('button') as HTMLButtonElement;
    expect(guardando).toBeTruthy();
    expect(guardando.disabled).toBe(true);
    // «Cancelar» tampoco sale a medias de una escritura en curso.
    expect((screen.getByText('Cancelar').closest('button') as HTMLButtonElement).disabled).toBe(
      true
    );
    expect(modal()).toBeTruthy();
  });

  it('sin `guardando`, los campos se pueden editar y el botón vuelve a estar disponible', () => {
    render(<SaveProfileModal {...base} guardando={false} />);

    const nombre = document.querySelector(
      'input[placeholder^="Ej: Competitivo"]'
    ) as HTMLInputElement;
    const notas = document.querySelector(
      'textarea[placeholder^="Describe esta configuración"]'
    ) as HTMLTextAreaElement;
    expect(nombre.disabled).toBe(false);
    expect(notas.disabled).toBe(false);
    expect((screen.getByText('Guardar').closest('button') as HTMLButtonElement).disabled).toBe(
      false
    );
  });
});

/**
 * INC-01.E.7 · semántica accesible, ciclo de foco y restauración al cancelar.
 *
 * Con el fondo `inert` (App lo marca mientras el modal está abierto) el teclado solo
 * alcanza este diálogo. Aquí se acredita lo que depende del propio componente: su
 * semántica ARIA, que Tab/Shift+Tab no salgan y que el estado `guardando` conserve el
 * foco sin activar nada.
 *
 * jsdom **no** implementa `inert` (no está en `HTMLElement.prototype`): estas pruebas no
 * demuestran el comportamiento real de WebKitGTK, solo el contrato del componente.
 */
describe('SaveProfileModal · INC-01.E.7 accesibilidad y foco', () => {
  const dialogo = () => screen.getByRole('dialog');

  const nombreDelModal = () =>
    document.querySelector('input[placeholder^="Ej: Competitivo"]') as HTMLInputElement;
  const notasDelModal = () =>
    document.querySelector(
      'textarea[placeholder^="Describe esta configuración"]'
    ) as HTMLTextAreaElement;
  const boton = (texto: string) =>
    Array.from(dialogo().querySelectorAll('button')).find(
      (b) => b.textContent?.trim() === texto
    ) as HTMLButtonElement | undefined;

  /** Pulsen lo que pulsen: Tab o Shift+Tab sobre el control activo. */
  const pulsarTab = (shiftKey = false): KeyboardEvent => {
    const activo = document.activeElement as HTMLElement;
    const evento = new KeyboardEvent('keydown', {
      key: 'Tab',
      shiftKey,
      bubbles: true,
      cancelable: true,
    });
    activo.dispatchEvent(evento);
    return evento;
  };

  it('se anuncia como diálogo modal y asocia su título visible', () => {
    render(<SaveProfileModal {...base} />);

    const d = dialogo();
    expect(d.getAttribute('aria-modal')).toBe('true');
    const idTitulo = d.getAttribute('aria-labelledby');
    expect(idTitulo).toBeTruthy();
    const titulo = document.getElementById(idTitulo!);
    expect(titulo).toBeTruthy();
    expect(titulo!.textContent).toBe('Guardar perfil');
    // El título es el `h3` visible del diálogo, no un texto oculto.
    expect(d.contains(titulo!)).toBe(true);
  });

  it('el nombre del perfil recibe el foco inicial al abrir', () => {
    render(<SaveProfileModal {...base} />);
    const nombre = document.querySelector(
      'input[placeholder^="Ej: Competitivo"]'
    ) as HTMLInputElement;
    expect(document.activeElement).toBe(nombre);
  });

  it('Tab recorre el ciclo completo hacia delante y vuelve al primero', () => {
    render(<SaveProfileModal {...base} />);
    const nombre = nombreDelModal();
    const notas = notasDelModal();
    const cancelar = boton('Cancelar')!;
    const guardar = boton('Guardar')!;

    // [INC-01.G.2] Antes los pasos intermedios se delegaban al navegador; ahora cada
    // desplazamiento se intercepta y se resuelve en el orden del DOM. jsdom no implementa
    // la navegación nativa, así que se observa el contrato: defaultPrevented + el control
    // que queda enfocado tras cada paso.
    expect(document.activeElement).toBe(nombre);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(notas);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(cancelar);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(guardar);
    // Del último al primero: el ciclo se cierra.
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(nombre);
  });

  it('Shift+Tab recorre el ciclo completo hacia atrás y vuelve al último', () => {
    render(<SaveProfileModal {...base} />);
    const nombre = nombreDelModal();
    const notas = notasDelModal();
    const cancelar = boton('Cancelar')!;
    const guardar = boton('Guardar')!;

    // Desde el primero hacia atrás: se entra por el último, sin salir del diálogo.
    expect(document.activeElement).toBe(nombre);
    expect(pulsarTab(true).defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(guardar);
    expect(pulsarTab(true).defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(cancelar);
    expect(pulsarTab(true).defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(notas);
    expect(pulsarTab(true).defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(nombre);
  });

  it('con un perfil cargado, el botón «Actualizar» entra en el ciclo', () => {
    render(<SaveProfileModal {...base} perfilCargado="Rendimiento" onUpdate={vi.fn()} />);
    const nombre = nombreDelModal();
    const notas = notasDelModal();
    const cancelar = boton('Cancelar')!;
    const actualizar = Array.from(dialogo().querySelectorAll('button')).find((b) =>
      b.textContent?.includes('Actualizar')
    ) as HTMLButtonElement;
    const guardar = boton('Guardar como nuevo')!;
    expect(actualizar).toBeTruthy();

    // Orden del DOM: nombre → notas → Cancelar → Actualizar → Guardar como nuevo.
    expect(document.activeElement).toBe(nombre);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(notas);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(cancelar);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(actualizar);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(guardar);
    // Se cierra el ciclo por el primero.
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(nombre);
    // Y hacia atrás entra por el último.
    expect(pulsarTab(true).defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(guardar);
  });

  it('el botón Guardar deshabilitado queda fuera del ciclo', () => {
    render(<SaveProfileModal {...base} name="   " />);
    const nombre = nombreDelModal();
    const notas = notasDelModal();
    const cancelar = boton('Cancelar')!;
    const guardar = boton('Guardar')!;
    expect(guardar.disabled).toBe(true);

    // Sin nombre no hay control al final: del último habilitado se vuelve al primero.
    expect(document.activeElement).toBe(nombre);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(notas);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(cancelar);
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(nombre);
    // Nunca se enfoca el deshabilitado.
    expect(document.activeElement).not.toBe(guardar);
  });

  it('con `guardando`, sin controles disponibles, Tab mantiene el foco en el contenedor', () => {
    render(<SaveProfileModal {...base} guardando />);
    const d = dialogo();
    // Todos los controles están deshabilitados: el contenedor es el único foco posible.
    expect(d.querySelectorAll('input:not([disabled]), textarea:not([disabled]), button:not([disabled])').length).toBe(
      0
    );

    d.focus();
    fireEvent.keyDown(d, { key: 'Tab' });
    expect(document.activeElement).toBe(d);
    fireEvent.keyDown(d, { key: 'Tab', shiftKey: true });
    expect(document.activeElement).toBe(d);
  });

  it('cancelar devuelve el foco al control que lo tenía antes de abrir', () => {
    const externo = document.createElement('button');
    externo.textContent = 'Guardar perfil';
    document.body.appendChild(externo);
    externo.focus();
    expect(document.activeElement).toBe(externo);

    const { rerender } = render(<SaveProfileModal {...base} open={false} />);
    rerender(<SaveProfileModal {...base} open />);
    // Al abrirse, el foco se va al nombre del perfil.
    const nombre = document.querySelector(
      'input[placeholder^="Ej: Competitivo"]'
    ) as HTMLInputElement;
    expect(document.activeElement).toBe(nombre);

    // Cancelar marca el cierre como cancelación y, tras desmontarse el modal, restaura.
    fireEvent.click(screen.getByText('Cancelar'));
    expect(base.onCancel).toHaveBeenCalledTimes(1);
    rerender(<SaveProfileModal {...base} open={false} />);
    expect(document.activeElement).toBe(externo);
    externo.remove();
  });

  it('un control previo desmontado no recibe el foco al cancelar', () => {
    const externo = document.createElement('button');
    document.body.appendChild(externo);
    externo.focus();

    const { rerender } = render(<SaveProfileModal {...base} open={false} />);
    rerender(<SaveProfileModal {...base} open />);
    // El control que abrió el diálogo desaparece (p. ej. la ficha se desmonta).
    externo.remove();

    fireEvent.click(screen.getByText('Cancelar'));
    rerender(<SaveProfileModal {...base} open={false} />);
    // No se enfoca un nodo desconectado ni se lanza.
    expect(document.activeElement).not.toBe(externo);
  });

  it('guardar no restaura el foco: solo cancelar lo hace', () => {
    const externo = document.createElement('button');
    document.body.appendChild(externo);
    externo.focus();

    const { rerender } = render(<SaveProfileModal {...base} open={false} />);
    rerender(<SaveProfileModal {...base} open />);
    fireEvent.click(screen.getByText('Guardar'));
    expect(base.onSave).toHaveBeenCalledTimes(1);
    rerender(<SaveProfileModal {...base} open={false} />);
    // Tras guardar puede haber navegación legítima: no se pisa el foco.
    expect(document.activeElement).not.toBe(externo);
    externo.remove();
  });

  it('un control del contenedor o fuera de la lista entra por el extremo correspondiente', () => {
    render(<SaveProfileModal {...base} />);
    const nombre = nombreDelModal();
    const guardar = boton('Guardar')!;
    const d = dialogo();

    // Con el foco en el contenedor, Tab entra por el primero y Shift+Tab por el último.
    d.focus();
    expect(pulsarTab().defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(nombre);
    d.focus();
    expect(pulsarTab(true).defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(guardar);
  });

  it('no se interceptan otras teclas', () => {
    render(<SaveProfileModal {...base} />);
    const nombre = nombreDelModal();
    expect(document.activeElement).toBe(nombre);

    // Cualquier tecla que no sea Tab sigue su curso normal.
    const evento = new KeyboardEvent('keydown', {
      key: 'ArrowDown',
      bubbles: true,
      cancelable: true,
    });
    nombre.dispatchEvent(evento);
    expect(evento.defaultPrevented).toBe(false);
    expect(document.activeElement).toBe(nombre);
  });
});

/**
 * INC-01.G.2 · recuperación localizada del foco con `focusin`.
 *
 * Mientras el diálogo está abierto, si algo mueve el foco a un control externo se
 * devuelve al diálogo. La recuperación se activa solo con el diálogo abierto y se limpia
 * al cerrar o desmontar. jsdom no acredita el comportamiento real de WebKitGTK.
 */
describe('SaveProfileModal · INC-01.G.2 recupación del foco', () => {
  const dialogo = () => screen.getByRole('dialog');
  const nombreDelModal = () =>
    document.querySelector('input[placeholder^="Ej: Competitivo"]') as HTMLInputElement;

  /** Enfoca un control externo al diálogo (simula que el foco escaping). */
  const enfocarFuera = (): HTMLButtonElement => {
    const fuera = document.createElement('button');
    fuera.textContent = 'Control externo';
    document.body.appendChild(fuera);
    fuera.focus();
    return fuera;
  };

  it('si el foco escapa a un control externo, vuelve al diálogo', () => {
    render(<SaveProfileModal {...base} />);
    const nombre = nombreDelModal();
    expect(document.activeElement).toBe(nombre);

    const fuera = enfocarFuera();
    // El `focusin` del enfoque externo dispara la recuperación.
    expect(document.activeElement).toBe(nombre);
    expect(dialogo().contains(document.activeElement!)).toBe(true);
    fuera.remove();
  });

  it('no recupera el foco cuando el modal está cerrado', () => {
    const fuera = document.createElement('button');
    fuera.textContent = 'Control externo';
    document.body.appendChild(fuera);

    render(<SaveProfileModal {...base} open={false} />);
    fuera.focus();
    // Sin modal abierto, el foco externo se queda donde está.
    expect(document.activeElement).toBe(fuera);
    fuera.remove();
  });

  it('la recuperación no interfiere con la restauración del foco al cancelar', () => {
    const externo = document.createElement('button');
    externo.textContent = 'Guardar perfil';
    document.body.appendChild(externo);
    externo.focus();

    const { rerender } = render(<SaveProfileModal {...base} open={false} />);
    rerender(<SaveProfileModal {...base} open />);
    expect(document.activeElement).toBe(nombreDelModal());

    // Cancelar: la recuperación se desactiva antes de restaurar, y el foco vuelve al
    // control previo, no a un control interno del modal.
    fireEvent.click(screen.getByText('Cancelar'));
    rerender(<SaveProfileModal {...base} open={false} />);
    expect(document.activeElement).toBe(externo);
    externo.remove();
  });

  it('al cerrarse y reabrirse, la recuperación vuelve a estar activa', () => {
    const { rerender } = render(<SaveProfileModal {...base} open />);
    const nombre = nombreDelModal();
    expect(document.activeElement).toBe(nombre);

    // Primera apertura: la recuperación está activa.
    const fuera1 = enfocarFuera();
    expect(document.activeElement).toBe(nombre);
    fuera1.remove();

    // Cierre (cancelación) y reapertura.
    fireEvent.click(screen.getByText('Cancelar'));
    rerender(<SaveProfileModal {...base} open={false} />);
    rerender(<SaveProfileModal {...base} open />);
    expect(document.activeElement).toBe(nombreDelModal());

    // Tras reabrir, la recuperación vuelve a estar activa.
    const fuera2 = enfocarFuera();
    expect(document.activeElement).toBe(nombreDelModal());
    fuera2.remove();
  });

  it('no roba el foco a otro diálogo legítimamente activo', () => {
    // Un diálogo distinto (p. ej. el de cambios) enfocado por su propio `autoFocus`:
    // el `focusin` de nuestro modal no se lo quita.
    const otro = document.createElement('div');
    otro.setAttribute('role', 'dialog');
    const botonOtro = document.createElement('button');
    botonOtro.textContent = 'Seguir editando';
    otro.appendChild(botonOtro);
    document.body.appendChild(otro);

    render(<SaveProfileModal {...base} />);
    expect(document.activeElement).toBe(nombreDelModal());

    botonOtro.focus();
    // El foco se queda en el otro diálogo: no se le roba.
    expect(document.activeElement).toBe(botonOtro);
    otro.remove();
  });

  it('al desmontarse, el listener de `focusin` se limpia', () => {
    const fuera = document.createElement('button');
    fuera.textContent = 'Control externo';
    document.body.appendChild(fuera);

    const { unmount } = render(<SaveProfileModal {...base} />);
    expect(document.activeElement).toBe(nombreDelModal());

    unmount();
    // Sin modal montado, el foco externo no se ve atraído.
    fuera.focus();
    expect(document.activeElement).toBe(fuera);
    fuera.remove();
  });
});
