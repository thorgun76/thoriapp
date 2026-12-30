import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render as renderRTL, screen } from '@testing-library/react';
import type { ReactElement } from 'react';
import { ProveedorIdioma } from '../i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from '../i18n/idioma';

let originalLang: string;
beforeEach(() => { originalLang = document.documentElement.lang; });
afterEach(() => {
  cleanup();
  localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  document.documentElement.lang = originalLang;
});
function render(ui: ReactElement) {
  localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
  const store = createLanguageStore();
  return renderRTL(ui, { wrapper: ({ children }) => <ProveedorIdioma store={store}>{children}</ProveedorIdioma> });
}
import { Sidebar } from './Sidebar';

describe('Sidebar · indicador de solo lectura (8.D)', () => {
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
    error_preferencia: null,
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
    expect(screen.queryByRole('switch')).toBeNull();
    const bloque = screen.getByText('Detección de juegos').parentElement!;
    expect(bloque.classList.contains('mb-3')).toBe(false);
    expect(bloque.parentElement!.lastElementChild).toBe(screen.getByRole('button', { name: 'Configuración' }));
  });

  it('conserva tres entradas de trabajo y añade Configuración, sin Comparaciones', () => {
    const onNavigate = vi.fn();
    render(<Sidebar {...base} onNavigate={onNavigate} />);
    const destinos = [
      ['Mi biblioteca', 'library'],
      ['Perfiles', 'profiles'],
      ['Benchmarks', 'benchmarks'],
      ['Configuración', 'settings'],
    ];
    for (const [nombre, destino] of destinos) {
      fireEvent.click(screen.getByRole('button', { name: nombre }));
      expect(onNavigate).toHaveBeenLastCalledWith(destino);
    }
    expect(onNavigate).toHaveBeenCalledTimes(4);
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
      render(<Sidebar {...base} observador={o as never} />);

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
        <Sidebar {...base} observador={estado(false)} />
      );
      expect(screen.queryByText('Sin visibilidad de procesos')).toBeNull();
      rerender(
        <Sidebar
          {...base}
          observador={conEstado({ estado: 'sin_visibilidad' }) as never}
        />
      );
      expect(screen.queryByText('Detección desactivada')).toBeNull();
    });
  });

  it('dice el estado en palabras y no enseña los milisegundos de forma permanente', () => {
    render(<Sidebar {...base} observador={estado(true)} />);
    expect(screen.getByText('Esperando a que inicies un juego')).toBeTruthy();
    // El coste sigue en el IPC como dato técnico, pero no ocupa la barra lateral.
    expect(screen.queryByText(/ms por pasada/)).toBeNull();
  });

  it('apagado no enseña coste, porque no hay pasadas', () => {
    render(<Sidebar {...base} observador={estado(false)} />);
    const pie = document.body.textContent ?? '';
    expect(pie).toContain('Detección desactivada');
    expect(pie).not.toContain('ms por pasada');
  });

  it('sin datos del backend el indicador no miente', () => {
    render(<Sidebar {...base} observador={null} />);
    expect(document.body.textContent).toContain('Sin datos');
  });

  it('marca Configuración como destino activo y conserva las otras entradas', () => {
    render(<Sidebar {...base} sidebarView="settings" observador={estado(true)} />);
    expect(screen.getByRole('button', { name: 'Configuración' }).getAttribute('aria-current')).toBe('page');
    expect(screen.getByRole('button', { name: 'Mi biblioteca' }).getAttribute('aria-current')).toBeNull();
    expect(screen.queryByRole('switch')).toBeNull();
  });

  it('localiza el acceso y el indicador sin traducir nombres comerciales ni remontarlos', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
    const store = createLanguageStore();
    renderRTL(<ProveedorIdioma store={store}><Sidebar {...base} observador={{ ...estado(true), estado: 'observando', juegos: [{ clave: '1@1', appid: 1, nombre: 'Palworld' }] }} avisoObservador /></ProveedorIdioma>);
    const acceso = screen.getByRole('button', { name: 'Configuración' });
    expect(screen.getByText('En ejecución: Palworld')).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('button', { name: 'Settings' })).toBe(acceso);
    expect(screen.getByText('Running: Palworld')).toBeTruthy();
    expect(screen.getByText('Observer preference not confirmed')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'My library' })).toBeTruthy();
  });

});


describe('Sidebar · navegación bilingüe (8.E.2.A.1)', () => {
  it('cambia ES/EN/ES sin remontar, perder foco, cambiar destinos ni falsear recuentos', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
    const store = createLanguageStore();
    const onNavigate = vi.fn();
    renderRTL(<ProveedorIdioma store={store}>
      <Sidebar sidebarView="library" hasCurrentGame={false} libraryCount={0}
        benchmarksCount={51} onNavigate={onNavigate} />
    </ProveedorIdioma>);
    const biblioteca = screen.getByRole('button', { name: 'Mi biblioteca' });
    const perfiles = screen.getByRole('button', { name: 'Perfiles' });
    const benchmarks = screen.getByRole('button', { name: 'Benchmarks' });
    const slogan = screen.getByText('Mide · Compara · Optimiza');
    const workspace = screen.getByText('Espacio de trabajo');
    biblioteca.focus();
    expect(document.activeElement).toBe(biblioteca);
    act(() => store.setPreference('en'));
    expect(screen.getByRole('button', { name: 'My library' })).toBe(biblioteca);
    expect(screen.getByRole('button', { name: 'Profiles' })).toBe(perfiles);
    expect(screen.getByRole('button', { name: 'Benchmarks' })).toBe(benchmarks);
    expect(screen.getByText('Measure · Compare · Optimize')).toBe(slogan);
    expect(slogan.className).toContain('whitespace-nowrap');
    expect(slogan.className).toContain('text-[11px]');
    expect(screen.getByText('Workspace')).toBe(workspace);
    expect(screen.queryByRole('button', { name: 'Mi biblioteca' })).toBeNull();
    expect(document.activeElement).toBe(biblioteca);
    expect(biblioteca.getAttribute('aria-current')).toBe('page');
    expect(biblioteca.getAttribute('aria-describedby')).toBe('sidebar-recuento-library');
    expect(document.getElementById('sidebar-recuento-library')?.textContent).toBe('0');
    expect(perfiles.getAttribute('aria-describedby')).toBeNull();
    expect(document.getElementById('sidebar-recuento-benchmarks')?.textContent).toBe('51');
    expect(onNavigate).not.toHaveBeenCalled();
    fireEvent.click(perfiles);
    fireEvent.click(benchmarks);
    fireEvent.click(biblioteca);
    expect(onNavigate.mock.calls).toEqual([['profiles'], ['benchmarks'], ['library']]);
    act(() => store.setPreference('es'));
    expect(screen.getByRole('button', { name: 'Mi biblioteca' })).toBe(biblioteca);
    expect(screen.getByRole('button', { name: 'Perfiles' })).toBe(perfiles);
    expect(screen.getByText('Mide · Compara · Optimiza')).toBe(slogan);
    expect(screen.getByText('Espacio de trabajo')).toBe(workspace);
    expect(onNavigate).toHaveBeenCalledTimes(3);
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
