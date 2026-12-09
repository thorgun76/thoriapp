import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { GameSidebar } from './GameSidebar';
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

/** Props de perfiles por defecto: el sidebar siempre los recibe, aunque no haya ninguno. */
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

describe('GameSidebar', () => {
  it('titula el bloque como «Tu hardware», sin el «perfil de»', () => {
    render(
      <GameSidebar
        perfiles={perfilesVacios}
        hardware={hardware}
        onMeasurePerformance={vi.fn()}
      />
    );

    expect(screen.getByText('Tu hardware')).toBeTruthy();
    expect(screen.queryByText(/Tu perfil de hardware/)).toBeNull();
  });

  it('no ofrece «Ajustar optimización»: ya se está en la vista del juego', () => {
    render(
      <GameSidebar
        perfiles={perfilesVacios}
        hardware={hardware}
        onMeasurePerformance={vi.fn()}
      />
    );

    expect(screen.queryByText(/Ajustar optimización/)).toBeNull();
  });

  it('no muestra el bloque de fuentes verificables', () => {
    render(
      <GameSidebar
        perfiles={perfilesVacios}
        hardware={hardware}
        onMeasurePerformance={vi.fn()}
      />
    );

    expect(screen.queryByText(/Fuentes verificables/)).toBeNull();
  });

  it('ya no ofrece «Medir y comparar»: la ventana de pruebas ya lleva a Benchmarks', () => {
    // Tenías dos botones para lo mismo. Ahora «Pruebas del juego» es la única acción y
    // desde dentro está «Medir una prueba nueva».
    render(
      <GameSidebar
        perfiles={perfilesVacios}
        hardware={hardware}
        onMeasurePerformance={vi.fn()}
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
      <GameSidebar
        perfiles={perfilesVacios}
        hardware={hardware}
        onMeasurePerformance={vi.fn()}
      />
    );

    expect(screen.queryByText(/Pruebas del juego/)).toBeNull();
    expect(screen.queryByText('Acciones rápidas')).toBeNull();
  });
});
