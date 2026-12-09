import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useDetalleDeParticipante } from './useDetalleDeParticipante';
import type { Benchmark } from '../lib/types';

/**
 * Pruebas de la coordinación del detalle de participante (6.5.C.2).
 *
 * Lo que se extrajo de `DashboardView` no era «abrir una ficha», sino cuatro garantías que
 * habían costado defectos (C.1.D.3 · F2/F4). Aquí se fijan, sin depender de la pantalla que
 * lo consuma:
 *
 *  1. el desplazamiento se mide **antes** de abrir y se restaura al volver;
 *  2. al volver, el foco regresa al control de origen;
 *  3. si el origen desapareció, el foco va al destino que da el consumidor, no a uno inventado;
 *  4. Escape cierra la ficha, salvo que haya una confirmación abierta.
 *
 * El contenedor de scroll lo pone el consumidor: la prueba usa uno propio, para demostrar que
 * el hook no depende del scroller de `App.tsx`.
 */

function bench(id: string): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-24 19:20:05',
    duration_seconds: 60,
    avg_fps: 68.2,
    fps_1_percent_low: 55,
    fps_0_1_percent_low: 41,
    max_fps: 90,
    min_fps: 20,
    frame_time_avg: 13.3,
    frame_time_1_percent_high: 25,
    total_frames: 600,
    notes: null,
    launch_command: 'mangohud %command%',
    spikes_per_min: 2,
    pct_over_33ms: 1,
    jitter_ms: 1.5,
    worst_frame_ms: 25,
    warmup_seconds: 10,
    noise_percent: 4.2,
    log_path: '',
  };
}

afterEach(() => cleanup());

/**
 * Componente de pruebas: monta el hook con un scroller **propio** y pinta dos vistas
 * excluyentes —lista con su botón de origen, o ficha—, igual que hace un consumidor real.
 */
function Sonda({ conOrigen = true, bloqueado = false }: { conOrigen?: boolean; bloqueado?: boolean }) {
  const detalle = useDetalleDeParticipante({
    scroller: () => document.querySelector<HTMLElement>('[data-testid="scroller"]'),
    origenDelFoco: () => document.querySelector<HTMLElement>('[data-testid="alternativo"]'),
    bloqueadoPorConfirmacion: bloqueado,
  });

  return (
    <div data-testid="scroller" tabIndex={-1}>
      {detalle.abierto ? (
        <>
          <p>Ficha de {detalle.abierto.bench.id}</p>
          <button type="button" onClick={detalle.cerrar}>
            Volver
          </button>
        </>
      ) : (
        <>
          {conOrigen && (
            <button
              type="button"
              data-testid="origen"
              onClick={() => detalle.abrir(bench('p1'), 'origen')}
            >
              Abrir detalle
            </button>
          )}
          <button type="button" data-testid="alternativo">
            Alternativo
          </button>
        </>
      )}
    </div>
  );
}

const scroller = () => screen.getByTestId('scroller');

/**
 * [F24] Consumidor que **se re-renderiza mientras la ficha está abierta** y vuelve a crear
 * sus callbacks en cada render, que es lo que hacen los consumidores reales al pasar
 * funciones inline. Es el escenario del defecto: el efecto de apertura dependía de las
 * referencias de `scroller` y `origenDelFoco`.
 *
 * `senal` cambia el contenido del padre sin tocar la ficha: simula el renderizado periódico
 * de `App.tsx` (estado del observador cada 5 s) y una recarga de la colección guardada.
 */
function ConsumidorConCallbacksNuevos({ senal }: { senal: number }) {
  const detalle = useDetalleDeParticipante({
    // Funciones **inline**: referencia nueva en cada render, como en PruebasJuego/Dashboard.
    scroller: () => document.querySelector<HTMLElement>('[data-testid="scroller"]'),
    origenDelFoco: () => document.querySelector<HTMLElement>('[data-testid="alternativo"]'),
  });

  return (
    <div data-testid="scroller" tabIndex={-1}>
      {detalle.abierto ? (
        <>
          <p>Ficha de {detalle.abierto.bench.id}</p>
          <p data-testid="senal">{senal}</p>
          <button type="button" onClick={detalle.cerrar}>
            Volver
          </button>
        </>
      ) : (
        <>
          <button
            type="button"
            data-testid="origen"
            onClick={() => detalle.abrir(bench('p1'), 'origen')}
          >
            Abrir detalle
          </button>
          <button type="button" data-testid="alternativo">
            Alternativo
          </button>
        </>
      )}
    </div>
  );
}

describe('useDetalleDeParticipante (6.5.C.2)', () => {
  it('mide el desplazamiento antes de abrir y lo restaura al cerrar', () => {
    render(<Sonda />);

    // El usuario ha bajado en la lista larga.
    scroller().scrollTop = 420;
    fireEvent.click(screen.getByText('Abrir detalle'));

    // Al presentar la ficha se sube a una posición de lectura coherente.
    expect(screen.getByText('Ficha de p1')).toBeTruthy();
    expect(scroller().scrollTop).toBe(0);

    fireEvent.click(screen.getByText('Volver'));
    // Se recupera la posición exacta, no una aproximada.
    expect(scroller().scrollTop).toBe(420);
  });

  it('devuelve el foco al control de origen', () => {
    render(<Sonda />);
    fireEvent.click(screen.getByText('Abrir detalle'));
    fireEvent.click(screen.getByText('Volver'));

    expect(document.activeElement).toBe(screen.getByTestId('origen'));
  });

  it('si el origen ya no existe, el foco va al destino que da el consumidor', () => {
    const { rerender } = render(<Sonda />);
    fireEvent.click(screen.getByText('Abrir detalle'));
    // Mientras se lee la ficha, la fila de origen desaparece (por ejemplo, se borró).
    rerender(<Sonda conOrigen={false} />);
    fireEvent.click(screen.getByText('Volver'));

    expect(document.activeElement).toBe(screen.getByTestId('alternativo'));
  });

  it('Escape cierra la ficha', () => {
    render(<Sonda />);
    fireEvent.click(screen.getByText('Abrir detalle'));
    expect(screen.getByText('Ficha de p1')).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByText('Ficha de p1')).toBeNull();
  });

  it('con una confirmación abierta, Escape no cierra la ficha', () => {
    render(<Sonda bloqueado />);
    fireEvent.click(screen.getByText('Abrir detalle'));

    fireEvent.keyDown(window, { key: 'Escape' });
    // La confirmación tiene prioridad: `useConfirm` cierra la suya, no la ficha.
    expect(screen.getByText('Ficha de p1')).toBeTruthy();
  });

  // ---------------------------------------------------------------------------
  // [F24] El desplazamiento inicial pertenece a la **transición** de apertura, no a
  // cualquier renderizado posterior.
  // ---------------------------------------------------------------------------

  it('un renderizado posterior no reinicia la posición de lectura', () => {
    const { rerender } = render(<ConsumidorConCallbacksNuevos senal={0} />);
    fireEvent.click(screen.getByTestId('origen'));
    expect(scroller().scrollTop).toBe(0);

    // El usuario se ha desplazado dentro de la ficha abierta.
    scroller().scrollTop = 300;

    // El padre se re-renderiza (observador, recarga de la colección…) con callbacks nuevos.
    rerender(<ConsumidorConCallbacksNuevos senal={1} />);
    rerender(<ConsumidorConCallbacksNuevos senal={2} />);

    expect(scroller().scrollTop).toBe(300);
  });

  it('abre al principio una sola vez, no en cada render posterior', () => {
    const { rerender } = render(<ConsumidorConCallbacksNuevos senal={0} />);
    fireEvent.click(screen.getByTestId('origen'));
    expect(scroller().scrollTop).toBe(0);

    scroller().scrollTop = 150;
    for (let i = 1; i <= 5; i += 1) {
      rerender(<ConsumidorConCallbacksNuevos senal={i} />);
      expect(scroller().scrollTop).toBe(150);
    }
  });

  it('abrir otra ficha sí empieza desde el principio', () => {
    // Abrir un participante nuevo es una transición real: ahí sí se sube.
    const { rerender } = render(<ConsumidorConCallbacksNuevos senal={0} />);
    fireEvent.click(screen.getByTestId('origen'));
    scroller().scrollTop = 500;
    rerender(<ConsumidorConCallbacksNuevos senal={1} />);
    expect(scroller().scrollTop).toBe(500);

    fireEvent.click(screen.getByText('Volver'));
    scroller().scrollTop = 640;
    fireEvent.click(screen.getByTestId('origen'));
    expect(scroller().scrollTop).toBe(0);
  });

  it('volver restaura la posición aunque haya habido renderizados intermedios', () => {
    const { rerender } = render(<ConsumidorConCallbacksNuevos senal={0} />);
    scroller().scrollTop = 420;
    fireEvent.click(screen.getByTestId('origen'));
    expect(scroller().scrollTop).toBe(0);

    rerender(<ConsumidorConCallbacksNuevos senal={1} />);
    scroller().scrollTop = 200;
    rerender(<ConsumidorConCallbacksNuevos senal={2} />);

    fireEvent.click(screen.getByText('Volver'));
    expect(scroller().scrollTop).toBe(420);
    expect(document.activeElement).toBe(screen.getByTestId('origen'));
  });

  it('Escape sigue teniendo prioridad y restaura la posición', () => {
    const { rerender } = render(<ConsumidorConCallbacksNuevos senal={0} />);
    scroller().scrollTop = 100;
    fireEvent.click(screen.getByTestId('origen'));
    rerender(<ConsumidorConCallbacksNuevos senal={1} />);

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByText('Ficha de p1')).toBeNull();
    expect(scroller().scrollTop).toBe(100);
  });
});
