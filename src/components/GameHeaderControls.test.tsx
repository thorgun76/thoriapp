import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { GameHeaderControls } from './GameHeaderControls';
import type { Hardware } from '../lib/types';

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
      ['RAM', '16.0 GB'],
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
