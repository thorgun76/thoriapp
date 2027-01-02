import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, screen, within } from '@testing-library/react';
import { GameHeaderControls } from './GameHeaderControls';
import type { Hardware } from '../lib/types';

const render = prepararRenderConIdioma();

afterEach(cleanup);

const hardware: Hardware = {
  gpu: 'AMD RX 6800',
  vendor: 'Amd',
  cpu: 'Ryzen 5 5600',
  ram_gb: 16,
  kernel: '6.9.1',
  distro: 'Fedora 40',
  session: 'wayland',
  mesa: '24.1',
  ntsync: true,
  game_performance: true,
  vram_mb: 16384,
  cpu_threads: 12,
  cpu_cores: 6,
  cpu_avx2: true,
  tags: [],
};

/** Props de perfiles por defecto: la cabecera siempre los recibe, aunque no haya ninguno. */
const perfilesVacios = {
  perfiles: [],
  cargadoId: null,
  cargadoNombre: null,
  sinGuardar: false,
  ocupado: false,
  onCargar: vi.fn(),
  onRestaurarCargado: vi.fn(),
  onGestionar: vi.fn(),
};

describe('GameHeaderControls', () => {
  it('titula el bloque como «Tu hardware», sin el «perfil de»', () => {
    render(
      <GameHeaderControls
        perfiles={perfilesVacios}
        hardware={hardware}
      />
    );

    expect(screen.getByText('Tu hardware')).toBeTruthy();
    expect(screen.queryByText(/Tu perfil de hardware/)).toBeNull();
  });

  it('no ofrece «Ajustar optimización»: ya se está en la vista del juego', () => {
    render(
      <GameHeaderControls
        perfiles={perfilesVacios}
        hardware={hardware}
      />
    );

    expect(screen.queryByText(/Ajustar optimización/)).toBeNull();
  });

  it('no muestra el bloque de fuentes verificables', () => {
    render(
      <GameHeaderControls
        perfiles={perfilesVacios}
        hardware={hardware}
      />
    );

    expect(screen.queryByText(/Fuentes verificables/)).toBeNull();
  });

  it('ya no ofrece «Medir y comparar»: la ventana de pruebas ya lleva a Benchmarks', () => {
    // Tenías dos botones para lo mismo. Ahora «Pruebas del juego» es la única acción y
    // desde dentro está «Medir una prueba nueva».
    render(
      <GameHeaderControls
        perfiles={perfilesVacios}
        hardware={hardware}
      />
    );

    expect(screen.queryByText(/Medir y comparar/)).toBeNull();
  });

  // [6.5.D.1] «Pruebas del juego» ya no vive aquí: subió a la cabecera de la ficha
  // (App.tsx) para estar visible sin desplazarse. Al quedarse sin acciones, el bloque
  // «Acciones rápidas» se retiró entero, no se dejó vacío. La navegación del botón se
  // comprueba en `App.test.tsx`, que es donde se monta de verdad.
  it('ya no pinta «Pruebas del juego» ni el bloque de acciones rápidas', () => {
    render(
      <GameHeaderControls
        perfiles={perfilesVacios}
        hardware={hardware}
      />
    );

    expect(screen.queryByText(/Pruebas del juego/)).toBeNull();
    expect(screen.queryByText('Acciones rápidas')).toBeNull();
  });

  it('[F4.B2.R01] el hardware se consulta bajo demanda sin perder los datos detectados', () => {
    render(<GameHeaderControls perfiles={perfilesVacios} hardware={hardware} />);

    const resumen = screen.getByText('Tu hardware');
    const detalles = resumen.closest('details')!;
    expect(resumen.tagName).toBe('SUMMARY');
    expect(detalles).not.toBeNull();
    expect(detalles.open).toBe(false);

    fireEvent.click(resumen);
    expect(detalles.open).toBe(true);
    const datos = within(detalles);
    const campos = [
      ['Sistema', 'Fedora 40'],
      ['Gráficos', 'AMD RX 6800'],
      ['CPU', 'Ryzen 5 5600'],
      ['RAM', '16,0 GB'],
      ['Kernel', '6.9.1'],
      ['NTSYNC', '✓ Disponible'],
    ];
    for (const [etiqueta, valor] of campos) {
      const dt = datos.getByText(etiqueta);
      expect(dt.tagName).toBe('DT');
      expect(dt.nextElementSibling?.tagName).toBe('DD');
      expect(dt.nextElementSibling?.textContent).toBe(valor);
    }

    fireEvent.click(resumen);
    expect(detalles.open).toBe(false);
    expect(screen.getByRole('region', { name: 'Perfiles del juego' })).toBeTruthy();
  });

  it('[SEG-06] RAM desconocida se presenta sin inventar cero y conserva el resto del hardware', () => {
    render(<GameHeaderControls perfiles={perfilesVacios} hardware={{ ...hardware, ram_gb: null }} />);
    fireEvent.click(screen.getByText('Tu hardware'));
    expect(screen.getByText('RAM').nextElementSibling?.textContent).toBe('Sin dato');
    expect(screen.queryByText('0.0 GB')).toBeNull();
    expect(screen.getByText('AMD RX 6800')).toBeTruthy();
    expect(screen.getByRole('region', { name: 'Perfiles del juego' })).toBeTruthy();
  });

  it('[F4.B2.R02] sin hardware no inventa información ni pierde el acceso a perfiles', () => {
    const onGestionar = vi.fn();
    render(<GameHeaderControls perfiles={{ ...perfilesVacios, onGestionar }} hardware={null} />);

    expect(screen.queryByText('Tu hardware')).toBeNull();
    expect(screen.queryByText('RAM')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Ver todos los perfiles' }));
    expect(onGestionar).toHaveBeenCalledTimes(1);
  });

  it('[F4.B2.R03] no presenta NTSYNC como disponible cuando no lo detectó', () => {
    render(<GameHeaderControls perfiles={perfilesVacios} hardware={{ ...hardware, ntsync: false }} />);

    fireEvent.click(screen.getByText('Tu hardware'));
    expect(screen.getByText('Fedora 40')).toBeTruthy();
    expect(screen.queryByText('NTSYNC')).toBeNull();
    expect(screen.queryByText('✓ Disponible')).toBeNull();
  });
});

describe('[8E-C] hardware bilingüe', () => {
  it('cambia el formato regional sin perder el desplegable ni modificar el hardware', () => {
    const hw = { ...hardware, ram_gb: 31.3 };
    const { store } = render(<GameHeaderControls perfiles={perfilesVacios} hardware={hw} />);
    const summary = screen.getByText('Tu hardware');
    const details = summary.closest('details')!;
    fireEvent.click(summary);
    expect(details.open).toBe(true);
    expect(within(details).getByText('31,3 GB')).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByText('Your hardware')).toBe(summary);
    expect(details.open).toBe(true);
    expect(within(details).getByText('31.3 GB')).toBeTruthy();
    expect(within(details).getByText('System')).toBeTruthy();
    expect(within(details).getByText('Graphics')).toBeTruthy();
    expect(within(details).getByText('AMD RX 6800')).toBeTruthy();
    expect(within(details).getByText('✓ Available')).toBeTruthy();
    expect(screen.getByRole('region', { name: 'Game details controls' }).contains(details)).toBe(true);
    expect(hw).toEqual({ ...hardware, ram_gb: 31.3 });
    act(() => store.setPreference('es'));
    expect(screen.getByText('Tu hardware')).toBe(summary);
    expect(within(details).getByText('31,3 GB')).toBeTruthy();
  });

  it('SEG-06 conserva RAM desconocida, ausencia de datos y texto original de Rust', () => {
    const hw = { ...hardware, ram_gb: null, gpu: 'No detectada', kernel: '', ntsync: false };
    const { store } = render(<GameHeaderControls perfiles={perfilesVacios} hardware={hw} />);
    fireEvent.click(screen.getByText('Tu hardware'));
    act(() => store.setPreference('en'));
    expect(screen.getByText('RAM').nextElementSibling?.textContent).toBe('No data');
    expect(screen.getByText('Kernel').nextElementSibling?.textContent).toBe('No data');
    expect(screen.getByText('Graphics').nextElementSibling?.textContent).toBe('No detectada');
    expect(screen.queryByText('0.0 GB')).toBeNull();
    expect(screen.queryByText('✓ Available')).toBeNull();
  });

  it('localiza carga, error y ausencia sin inventar un equipo', () => {
    const { store, rerender } = render(<GameHeaderControls perfiles={perfilesVacios} hardware={null} hardwareLoading />);
    expect(screen.getByText('Detectando hardware…')).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByText('Detecting hardware…')).toBeTruthy();
    const error = 'lectura denegada: /proc/meminfo {count}';
    rerender(<GameHeaderControls perfiles={perfilesVacios} hardware={null} hardwareLoading={false} hardwareError={error} />);
    expect(screen.getByText(`Could not detect the hardware: ${error}`)).toBeTruthy();
    expect(screen.queryByText('Your hardware')).toBeNull();
    act(() => store.setPreference('es'));
    expect(screen.getByText(`No se pudo detectar el hardware: ${error}`)).toBeTruthy();
    rerender(<GameHeaderControls perfiles={perfilesVacios} hardware={null} hardwareLoading={false} />);
    expect(screen.getByText('No hay datos del hardware.')).toBeTruthy();
    expect(screen.queryByText('Tu hardware')).toBeNull();
  });
});
