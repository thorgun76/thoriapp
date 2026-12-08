import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { SectionNav } from './SectionNav';

afterEach(cleanup);

const sections = [
  { id: 'sec-uno', label: 'Uno' },
  { id: 'sec-dos', label: 'Dos' },
];

describe('SectionNav', () => {
  it('no se pinta con menos de dos secciones (un índice de un solo sitio sobra)', () => {
    const { container } = render(<SectionNav sections={[sections[0]]} />);

    expect(container.innerHTML).toBe('');
  });

  it('pinta una entrada por sección', () => {
    render(<SectionNav sections={sections} />);

    expect(screen.getByRole('navigation', { name: /Secciones de esta pestaña/ })).toBeTruthy();
    expect(screen.getByText('Uno')).toBeTruthy();
    expect(screen.getByText('Dos')).toBeTruthy();
  });

  it('al pulsar una entrada salta a su bloque', () => {
    const target = document.createElement('div');
    target.id = 'sec-dos';
    target.scrollIntoView = vi.fn();
    document.body.appendChild(target);

    render(<SectionNav sections={sections} />);
    fireEvent.click(screen.getByText('Dos'));

    expect(target.scrollIntoView).toHaveBeenCalled();
    target.remove();
  });

  it('si el bloque no existe no falla', () => {
    // Los ids dependen de lo que se pinte (p. ej. Proton Pulse solo con datos).
    render(<SectionNav sections={sections} />);

    expect(() => fireEvent.click(screen.getByText('Uno'))).not.toThrow();
  });
});

// ==================== Modo sin resaltado (accesos rápidos) ====================
//
// En Juegos la barra funciona como índice de accesos rápidos: salta, pero no marca
// ninguna entrada. Estas pruebas fijan ese modo **y** que el predeterminado no cambia.

describe('SectionNav · resaltarActiva', () => {
  /** `IntersectionObserver` espía: solo interesa saber si se construye. */
  function conObserver() {
    const construidos: unknown[] = [];
    class Espia {
      constructor() { construidos.push(this); }
      observe() {} unobserve() {} disconnect() {}
      takeRecords() { return []; }
    }
    (globalThis as unknown as { IntersectionObserver: unknown }).IntersectionObserver = Espia;
    return construidos;
  }

  afterEach(() => {
    delete (globalThis as unknown as { IntersectionObserver?: unknown }).IntersectionObserver;
  });

  it('por defecto conserva el resaltado y crea el observer', () => {
    const construidos = conObserver();
    render(<SectionNav sections={sections} />);

    expect(construidos).toHaveLength(1);
    // El predeterminado marca la primera sección, como antes.
    expect(screen.getByText('Uno').getAttribute('aria-current')).toBe('true');
    expect(screen.getByText('Dos').getAttribute('aria-current')).toBeNull();
  });

  it('sin resaltado no emite aria-current en ninguna entrada', () => {
    conObserver();
    render(<SectionNav sections={sections} resaltarActiva={false} />);

    for (const label of ['Uno', 'Dos']) {
      expect(screen.getByText(label).getAttribute('aria-current')).toBeNull();
    }
  });

  it('sin resaltado no crea IntersectionObserver', () => {
    const construidos = conObserver();
    render(<SectionNav sections={sections} resaltarActiva={false} />);

    expect(construidos).toHaveLength(0);
  });

  it('sin resaltado todas las entradas llevan el estilo neutro', () => {
    conObserver();
    render(<SectionNav sections={sections} resaltarActiva={false} />);

    for (const label of ['Uno', 'Dos']) {
      const b = screen.getByText(label);
      // El estilo neutro: fondo de superficie y texto atenuado, sin el resalte violeta.
      expect(b.className).toContain('bg-[var(--surface)]');
      expect(b.className).toContain('text-[var(--text-muted)]');
      expect(b.className).not.toContain('bg-action/15');
      expect(b.className).not.toContain('font-semibold');
    }
  });

  it('pulsar una entrada no deja resaltado persistente', () => {
    conObserver();
    const dos = document.createElement('div');
    dos.id = 'sec-dos';
    dos.scrollIntoView = vi.fn();
    document.body.appendChild(dos);

    render(<SectionNav sections={sections} resaltarActiva={false} />);
    fireEvent.click(screen.getByText('Dos'));

    // Ni antes ni después del clic: no hay entrada marcada.
    expect(screen.getByText('Dos').getAttribute('aria-current')).toBeNull();
    expect(screen.getByText('Uno').getAttribute('aria-current')).toBeNull();

    dos.remove();
  });

  it('sin resaltado el destino y los argumentos de scroll no cambian', () => {
    conObserver();
    const dos = document.createElement('div');
    dos.id = 'sec-dos';
    dos.scrollIntoView = vi.fn();
    document.body.appendChild(dos);

    render(<SectionNav sections={sections} resaltarActiva={false} />);
    fireEvent.click(screen.getByText('Dos'));

    expect(dos.scrollIntoView).toHaveBeenCalledWith({ behavior: 'smooth', block: 'start' });

    dos.remove();
  });

  it('con el resaltado activo el salto sigue marcando la entrada pulsada', () => {
    conObserver();
    const dos = document.createElement('div');
    dos.id = 'sec-dos';
    dos.scrollIntoView = vi.fn();
    document.body.appendChild(dos);

    render(<SectionNav sections={sections} />);
    fireEvent.click(screen.getByText('Dos'));

    expect(dos.scrollIntoView).toHaveBeenCalledWith({ behavior: 'smooth', block: 'start' });
    expect(screen.getByText('Dos').getAttribute('aria-current')).toBe('true');

    dos.remove();
  });

  it('al apagar el resaltado se desconecta el observer anterior', () => {
    const desconectados: number[] = [];
    let creados = 0;
    class Espia {
      i = creados++;
      constructor() {}
      observe() {} unobserve() {}
      disconnect() { desconectados.push(this.i); }
      takeRecords() { return []; }
    }
    (globalThis as unknown as { IntersectionObserver: unknown }).IntersectionObserver = Espia;

    const { rerender } = render(<SectionNav sections={sections} />);
    expect(creados).toBe(1);

    rerender(<SectionNav sections={sections} resaltarActiva={false} />);

    // El observer del modo con resaltado queda desconectado y no se crea otro.
    expect(desconectados).toEqual([0]);
    expect(creados).toBe(1);
    // Y ya no hay entrada marcada.
    expect(screen.getByText('Uno').getAttribute('aria-current')).toBeNull();
  });

  it('menos de dos secciones sigue sin pintar el índice en ambos modos', () => {
    conObserver();
    const uno = render(<SectionNav sections={[sections[0]]} />);
    expect(uno.container.innerHTML).toBe('');
    uno.unmount();
    // Con la sección ya montada, el modo sin resaltado tampoco pinta nada.
    const { container } = render(
      <SectionNav sections={[sections[0]]} resaltarActiva={false} />,
    );
    expect(container.innerHTML).toBe('');
  });

  it('un destino inexistente no falla en modo sin resaltado', () => {
    conObserver();
    render(<SectionNav sections={sections} resaltarActiva={false} />);

    expect(() => fireEvent.click(screen.getByText('Uno'))).not.toThrow();
  });
});
