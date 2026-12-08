import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { Toggle } from './Toggle';

afterEach(cleanup);

describe('Toggle', () => {
  it('se anuncia como interruptor, no como botón cualquiera', () => {
    render(<Toggle checked={false} onChange={() => {}} label="Guardado automático" />);
    const sw = screen.getByRole('switch', { name: 'Guardado automático' });
    expect(sw.getAttribute('aria-checked')).toBe('false');
  });

  it('refleja el estado encendido', () => {
    render(<Toggle checked onChange={() => {}} label="Guardado automático" />);
    expect(screen.getByRole('switch').getAttribute('aria-checked')).toBe('true');
  });

  it('al pulsarlo pide el valor contrario, no el mismo', () => {
    const onChange = vi.fn();
    render(<Toggle checked={false} onChange={onChange} label="X" />);
    fireEvent.click(screen.getByRole('switch'));
    expect(onChange).toHaveBeenCalledWith(true);
  });

  it('apagado pide false', () => {
    const onChange = vi.fn();
    render(<Toggle checked onChange={onChange} label="X" />);
    fireEvent.click(screen.getByRole('switch'));
    expect(onChange).toHaveBeenCalledWith(false);
  });

  it('se puede accionar con el teclado', () => {
    // Es un <button>, así que Enter y Espacio funcionan sin nada más.
    const onChange = vi.fn();
    render(<Toggle checked={false} onChange={onChange} label="X" />);
    const sw = screen.getByRole('switch');
    sw.focus();
    expect(document.activeElement).toBe(sw);
    fireEvent.click(sw); // lo que dispara Enter/Espacio en un button
    expect(onChange).toHaveBeenCalledWith(true);
  });

  it('deshabilitado no responde', () => {
    const onChange = vi.fn();
    render(<Toggle checked={false} onChange={onChange} label="X" disabled />);
    const sw = screen.getByRole('switch') as HTMLButtonElement;
    expect(sw.disabled).toBe(true);
    fireEvent.click(sw);
    expect(onChange).not.toHaveBeenCalled();
  });

  it('el nombre accesible no depende del texto visible, así que se lee siempre', () => {
    // El interruptor no lleva texto dentro: si no tuviera aria-label sería un botón
    // anónimo en el orden de tabulación.
    render(<Toggle checked={false} onChange={() => {}} label="Editar comando manualmente" />);
    expect(screen.getByRole('switch', { name: 'Editar comando manualmente' })).toBeTruthy();
  });
});

// ==================== UX-05: indicador claro y carril propio ====================
//
// Comprobaciones **estructurales** sobre las clases declaradas. jsdom no aplica CSS,
// así que el color real y el contraste se acreditan en la validación visual; aquí se
// verifica que la declaración es la acordada y que no queda ninguna regla antigua.

describe('Toggle: indicador claro unificado (UX-05)', () => {
  /** El indicador es el span interno; el carril es el propio botón. */
  function piezas(container: HTMLElement) {
    const boton = container.querySelector('[role="switch"]')!;
    return { carril: boton, indicador: boton.querySelector('span')! };
  }

  it('el indicador es claro en encendido, apagado y parcial', () => {
    for (const props of [
      { checked: true },
      { checked: false },
      { checked: true, indeterminate: true },
    ]) {
      const { container, unmount } = render(
        <Toggle onChange={() => {}} label="X" {...props} />,
      );
      const { indicador } = piezas(container);
      expect(indicador.className).toContain('bg-[var(--toggle-knob)]');
      // Ya no hay indicador oscuro en ningún estado.
      expect(indicador.className).not.toContain('action-fg');
      unmount();
    }
  });

  it('el carril activo usa el token de interruptor, no el violeta de botones', () => {
    const { container } = render(<Toggle checked onChange={() => {}} label="X" />);
    const { carril } = piezas(container);
    expect(carril.className).toContain('bg-[var(--toggle-on)]');
    // `--action` sigue reservado a botones: el carril no lo usa.
    expect(carril.className).not.toContain('bg-[var(--action)]');
  });

  it('apagado usa el token neutro', () => {
    const { container } = render(<Toggle checked={false} onChange={() => {}} label="X" />);
    expect(piezas(container).carril.className).toContain('bg-[var(--border)]');
  });

  it('el parcial se sigue distinguiendo del activo pleno', () => {
    const { container } = render(
      <Toggle checked indeterminate onChange={() => {}} label="X" />,
    );
    const { carril } = piezas(container);
    // El carril del parcial es el violeta con alfa: mismo tono, más claro.
    expect(carril.className).toContain('bg-[var(--toggle-on-parcial)]');
    // Y sigue anunciándose como parcial.
    expect(carril.getAttribute('aria-checked')).toBe('mixed');
  });

  it('la atenuación del parcial no toca el botón entero (regresión de contraste)', () => {
    // `opacity-80` en el botón atenuaba también el indicador y el anillo de foco: el
    // indicador compuesto caía a 3,38:1. La atenuación va ahora en el alfa del carril.
    const { container } = render(
      <Toggle checked indeterminate onChange={() => {}} label="X" />,
    );
    const { carril, indicador } = piezas(container);
    expect(carril.className).not.toContain('opacity-80');
    // Solo queda el `disabled:opacity-50`, que es otro estado y otro prefijo.
    expect(carril.className.replace('disabled:opacity-50', '')).not.toContain('opacity-');
    // El indicador queda opaco y claro.
    expect(indicador.className).toContain('bg-[var(--toggle-knob)]');
    expect(indicador.className).not.toContain('opacity-');
  });

  it('el anillo de foco sobrevive al estado parcial', () => {
    const { container } = render(
      <Toggle checked indeterminate onChange={() => {}} label="X" />,
    );
    expect(piezas(container).carril.className).toContain(
      'focus-visible:ring-[var(--action)]',
    );
  });

  it('deshabilitado se conserva intacto con la atenuación en el carril', () => {
    const onChange = vi.fn();
    const { container } = render(
      <Toggle checked indeterminate disabled onChange={onChange} label="X" />,
    );
    const { carril } = piezas(container);
    expect(carril.className).toContain('disabled:opacity-50');
    expect((carril as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(carril);
    expect(onChange).not.toHaveBeenCalled();
  });

  it('acepta un carril parcial propio sin atenuar el indicador', () => {
    const { container } = render(
      <Toggle
        checked
        indeterminate
        onChange={() => {}}
        label="X"
        carrilActivo="bg-[var(--toggle-on-observer)]"
        carrilParcial="bg-[var(--toggle-on-observer)]"
      />,
    );
    const { carril, indicador } = piezas(container);
    expect(carril.className).toContain('bg-[var(--toggle-on-observer)]');
    expect(indicador.className).toContain('bg-[var(--toggle-knob)]');
  });

  it('acepta un carril propio sin cambiar nada más (observador verde)', () => {
    const { container } = render(
      <Toggle
        checked
        onChange={() => {}}
        label="Observar procesos"
        carrilActivo="bg-[var(--toggle-on-observer)]"
      />,
    );
    const { carril, indicador } = piezas(container);
    expect(carril.className).toContain('bg-[var(--toggle-on-observer)]');
    // El indicador sigue siendo el claro común.
    expect(indicador.className).toContain('bg-[var(--toggle-knob)]');
    expect(carril.getAttribute('aria-label')).toBe('Observar procesos');
  });

  it('conserva el foco visible del sistema global', () => {
    const { container } = render(<Toggle checked={false} onChange={() => {}} label="X" />);
    expect(piezas(container).carril.className).toContain('focus-visible:ring-[var(--action)]');
  });

  it('conserva dimensiones y animación', () => {
    const { container } = render(<Toggle checked={false} onChange={() => {}} label="X" />);
    const { carril, indicador } = piezas(container);
    for (const c of ['h-6', 'w-11', 'rounded-full', 'transition-colors']) {
      expect(carril.className).toContain(c);
    }
    for (const c of ['h-4', 'w-4', 'rounded-full', 'transition-transform']) {
      expect(indicador.className).toContain(c);
    }
  });
});
