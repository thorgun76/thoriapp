import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';

afterEach(cleanup);
import { Sidebar } from './Sidebar';

/**
 * Subfase 5.3: el interruptor del observador de procesos.
 *
 * La prueba que importa aquí es de regresión visual: la primera versión usaba un carril de
 * 36×20 px con un desplazamiento de 18 px y el círculo se salía del carril al activarse.
 * Eso no lo detecta un test de comportamiento, solo comprobar las clases que colocan el
 * círculo dentro del carril.
 *
 * No se mide el píxel (no hay motor de maquetación en jsdom), pero sí se fija el
 * invariante que causaba el desbordamiento: carril `w-11` (44 px) y círculo `w-4` (16 px)
 * con desplazamiento máximo 24 px, que deja el círculo justo dentro del borde.
 */
describe('Sidebar · interruptor del observador (5.3)', () => {
  const base = {
    sidebarView: 'library' as const,
    hasCurrentGame: false,
    profilesCount: 0,
    onNavigate: vi.fn(),
  };

  const estado = (activo: boolean) => ({
    activo,
    estado: activo ? ('buscando' as const) : ('apagado' as const),
    puede_afirmar_que_no_corre: false,
    pasadas: 3,
    coste_ms: 1.6,
    error: null,
    juegos: [],
  });

  it('simplifica el pie sin sustituir el bloque del entorno Linux', () => {
    render(<Sidebar {...base} observador={estado(true)} />);
    expect(screen.queryByText('Tu entorno Linux')).toBeNull();
    expect(screen.queryByText('Cargando...')).toBeNull();
    expect(screen.queryByText('L', { exact: true })).toBeNull();
    expect(screen.queryByText('Detecta juegos en ejecución.')).toBeNull();
    expect(screen.queryByText('Observar procesos')).toBeNull();
    expect(screen.getByText('Detección de juegos')).toBeTruthy();
    const interruptor = screen.getByRole('switch', { name: 'Detección de juegos' });
    const bloque = interruptor.parentElement!.parentElement!;
    expect(bloque.classList.contains('mb-3')).toBe(false);
    expect(bloque.parentElement!.children.length).toBe(1);
  });

  it('conserva tres entradas y retira Comparaciones del menú lateral', () => {
    const onNavigate = vi.fn();
    render(<Sidebar {...base} onNavigate={onNavigate} />);
    const destinos = [
      ['Mi biblioteca', 'library'],
      ['Perfiles', 'profiles'],
      ['Benchmarks', 'benchmarks'],
    ];
    for (const [nombre, destino] of destinos) {
      fireEvent.click(screen.getByRole('button', { name: nombre }));
      expect(onNavigate).toHaveBeenLastCalledWith(destino);
    }
    expect(onNavigate).toHaveBeenCalledTimes(3);
    expect(screen.queryByRole('button', { name: /Comparaciones/i })).toBeNull();
  });

  it('marca Biblioteca como sección activa en sus subvistas', () => {
    const onNavigate = vi.fn();
    render(<Sidebar {...base} sidebarView="library" onNavigate={onNavigate} />);
    const biblioteca = screen.getByRole('button', { name: 'Mi biblioteca' });
    expect(biblioteca.className).toContain('bg-action/10');
    fireEvent.click(biblioteca);
    expect(onNavigate).toHaveBeenCalledWith('library');
  });

  it('el carril y el círculo tienen medidas compatibles en ambos estados', () => {
    const { container, rerender } = render(
      <Sidebar {...base} observador={estado(true)} onCambiarObservador={vi.fn()} />
    );
    const carril = () => container.querySelector('[role="switch"]') as HTMLElement;
    const circulo = () => carril().querySelector('span') as HTMLElement;

    // Activado: carril de 44 px, círculo de 16 px desplazado 24 px → 24+16 = 40 < 44.
    expect(carril().className).toContain('w-11');
    expect(carril().className).toContain('h-6');
    expect(circulo().className).toContain('w-4');
    expect(circulo().className).toContain('translate-x-6');
    expect(carril().getAttribute('aria-checked')).toBe('true');

    // Desactivado: sin desplazamiento, el círculo queda a la izquierda del carril.
    rerender(<Sidebar {...base} observador={estado(false)} onCambiarObservador={vi.fn()} />);
    expect(circulo().className).toContain('translate-x-1');
    expect(circulo().className).not.toContain('translate-x-6');
    expect(carril().getAttribute('aria-checked')).toBe('false');
  });

  it('no usa desplazamientos que saquen el círculo del carril', () => {
    render(<Sidebar {...base} observador={estado(true)} onCambiarObservador={vi.fn()} />);
    const texto = document.body.innerHTML;
    // El valor que causaba el defecto: 18 px en un carril de 36 px con círculo de 16 px.
    expect(texto).not.toContain('translate-x-[18px]');
    expect(texto).not.toContain('w-9 h-5');
  });

  it('al pulsar avisa con el valor nuevo, no con el que tenía', () => {
    const onCambiar = vi.fn();
    render(
      <Sidebar {...base} observador={estado(true)} onCambiarObservador={onCambiar} />
    );
    fireEvent.click(screen.getByRole('switch'));
    expect(onCambiar).toHaveBeenCalledWith(false);
  });

  /**
   * Estados diferenciados exigidos por el usuario.
   *
   * Todos vienen decididos de Rust. React solo elige la frase: no adivina el nombre ni usa
   * el juego seleccionado en la interfaz como si fuera el observado.
   */
  describe('estados diferenciados', () => {
    const conEstado = (extra: Record<string, unknown>) => ({
      ...estado(true),
      ...extra,
    });
    const juego = (nombre: string | null, appid: number | null = 1) => ({
      clave: '1@0',
      appid,
      nombre,
    });

    const pinta = (o: Record<string, unknown>) =>
      render(<Sidebar {...base} observador={o as never} onCambiarObservador={vi.fn()} />);

    it('observador desactivado', () => {
      pinta(estado(false));
      expect(screen.getByText('Detección desactivada')).toBeTruthy();
    });

    it('buscando un juego', () => {
      pinta(conEstado({ estado: 'buscando' }));
      expect(screen.getByText('Esperando a que inicies un juego')).toBeTruthy();
    });

    it('observando sin juegos conserva el estado de espera', () => {
      pinta(conEstado({ estado: 'observando', juegos: [] }));
      expect(screen.getByText('Esperando a que inicies un juego')).toBeTruthy();
    });

    it('Palworld en ejecución, con su nombre comercial', () => {
      pinta(conEstado({ estado: 'observando', juegos: [juego('Palworld', 1623730)] }));
      expect(screen.getByText('En ejecución: Palworld')).toBeTruthy();
    });

    it('En ejecución: 7 Days to Die', () => {
      pinta(
        conEstado({ estado: 'observando', juegos: [juego('7 Days to Die', 251570)] })
      );
      expect(screen.getByText('En ejecución: 7 Days to Die')).toBeTruthy();
    });

    it('juego detectado pero sin identidad conocida', () => {
      pinta(conEstado({ estado: 'observando', juegos: [juego(null, null)] }));
      expect(screen.getByText('Juego detectado · Identidad desconocida')).toBeTruthy();
    });

    it('varios juegos a la vez: se dicen todos', () => {
      pinta(
        conEstado({
          estado: 'observando',
          juegos: [juego('Palworld', 1623730), juego('7 Days to Die', 251570)],
        })
      );
      const t = screen.getByText(/Varios juegos en ejecución/).textContent;
      expect(t).toContain('Palworld');
      expect(t).toContain('7 Days to Die');
    });

    it('sin visibilidad de procesos', () => {
      pinta(conEstado({ estado: 'sin_visibilidad' }));
      expect(screen.getByText('Sin visibilidad de procesos')).toBeTruthy();
    });

    it('no confunde «desactivado» con «sin visibilidad»', () => {
      // Son cosas distintas: apagado es una decisión, sin visibilidad es un límite.
      const { rerender } = render(
        <Sidebar {...base} observador={estado(false)} onCambiarObservador={vi.fn()} />
      );
      expect(screen.queryByText('Sin visibilidad de procesos')).toBeNull();
      rerender(
        <Sidebar
          {...base}
          observador={conEstado({ estado: 'sin_visibilidad' }) as never}
          onCambiarObservador={vi.fn()}
        />
      );
      expect(screen.queryByText('Detección desactivada')).toBeNull();
    });
  });

  it('arranca apagado mientras el backend no diga lo contrario', () => {
    // Regresión: el valor inicial era `true`, así que el interruptor aparecía encendido en
    // la primera pintura aunque el observador estuviera apagado.
    render(<Sidebar {...base} observador={null} onCambiarObservador={vi.fn()} />);
    const carril = document.querySelector('[role="switch"]') as HTMLElement;
    expect(carril.getAttribute('aria-checked')).toBe('false');
  });

  it('refleja lo que diga el backend, activado o no', () => {
    const { rerender } = render(
      <Sidebar {...base} observador={estado(false)} onCambiarObservador={vi.fn()} />
    );
    const carril = () => document.querySelector('[role="switch"]') as HTMLElement;
    expect(carril().getAttribute('aria-checked')).toBe('false');
    // Llega el estado real de Rust: encendido.
    rerender(
      <Sidebar {...base} observador={estado(true)} onCambiarObservador={vi.fn()} />
    );
    expect(carril().getAttribute('aria-checked')).toBe('true');
  });

  it('dice el estado en palabras y no enseña los milisegundos de forma permanente', () => {
    render(<Sidebar {...base} observador={estado(true)} onCambiarObservador={vi.fn()} />);
    expect(screen.getByText('Esperando a que inicies un juego')).toBeTruthy();
    // El coste sigue en el IPC como dato técnico, pero no ocupa la barra lateral.
    expect(screen.queryByText(/ms por pasada/)).toBeNull();
  });

  it('apagado no enseña coste, porque no hay pasadas', () => {
    render(<Sidebar {...base} observador={estado(false)} onCambiarObservador={vi.fn()} />);
    const pie = document.body.textContent ?? '';
    expect(pie).toContain('Detección desactivada');
    expect(pie).not.toContain('ms por pasada');
  });

  it('sin datos del backend el interruptor no miente', () => {
    render(<Sidebar {...base} observador={null} onCambiarObservador={vi.fn()} />);
    expect(document.body.textContent).toContain('Sin datos');
  });

  // ==================== UX-05: el observador conserva su verde ====================
  //
  // Comprobaciones estructurales: jsdom no aplica CSS, así que el color real se
  // acredita en la validación visual. Aquí se verifica la declaración acordada.

    it('usa el interruptor compartido con el carril verde propio', () => {
      render(<Sidebar {...base} observador={estado(true)} onCambiarObservador={vi.fn()} />);
      const carril = document.querySelector('[role="switch"]') as HTMLElement;
      // Identidad del observador: verde, no el violeta de los ajustes.
      expect(carril.className).toContain('bg-[var(--toggle-on-observer)]');
      expect(carril.className).not.toContain('bg-[var(--toggle-on)]');
      // Y el indicador es el claro común, no el `bg-white` escrito a mano de antes.
      const indicador = carril.querySelector('span') as HTMLElement;
      expect(indicador.className).toContain('bg-[var(--toggle-knob)]');
    });

    it('no quedan colores de interruptor en hexadecimal', () => {
      const { container } = render(
        <Sidebar {...base} observador={estado(true)} onCambiarObservador={vi.fn()} />,
      );
      const carril = container.querySelector('[role="switch"]') as HTMLElement;
      expect(carril.className).not.toContain('#38C9A3');
      expect(carril.className).not.toContain('#353D4D');
    });

    it('conserva el nombre accesible y el callback tras reutilizar Toggle', () => {
      const onCambiar = vi.fn();
      render(<Sidebar {...base} observador={estado(false)} onCambiarObservador={onCambiar} />);
      const carril = screen.getByRole('switch', { name: 'Detección de juegos' });
      fireEvent.click(carril);
      expect(onCambiar).toHaveBeenCalledTimes(1);
      expect(onCambiar).toHaveBeenCalledWith(true);
    });

});


describe('Sidebar · VIS-02/03', () => {
  const base = { sidebarView: 'library' as const, hasCurrentGame: false, onNavigate: vi.fn() };
  it('muestra los tres recuentos con nombres accesibles estables', () => {
    const { rerender } = render(<Sidebar {...base} libraryCount={9} profilesCount={19} benchmarksCount={51} />);
    for (const [nombre, total] of [['Mi biblioteca', '9'], ['Perfiles', '19'], ['Benchmarks', '51']]) {
      expect(screen.getByRole('button', { name: nombre }).textContent).toContain(total);
    }
    rerender(<Sidebar {...base} hasCurrentGame benchmarksCount={52} libraryCount={9} profilesCount={19} />);
    expect(screen.getByRole('button', { name: 'Benchmarks' }).textContent).toContain('52');
  });
  it('distingue un total desconocido de un cero confirmado', () => {
    const { rerender } = render(<Sidebar {...base} />);
    const boton = () => screen.getByRole('button', { name: 'Benchmarks' });
    expect(boton().getAttribute('aria-describedby')).toBeNull();
    rerender(<Sidebar {...base} benchmarksCount={0} />);
    expect(boton().textContent).toContain('0');
    expect(boton().getAttribute('aria-describedby')).toBe('sidebar-recuento-benchmarks');
  });
});
