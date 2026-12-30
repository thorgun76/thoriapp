import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import type { Benchmark } from '../lib/types';

const render = prepararRenderConIdioma();

/**
 * [6.5.D.2.2-r3 · F25] Integración **entre pantallas**.
 *
 * El encargo es explícito: un guardado originado en «Pruebas del juego» debe actualizar
 * «Comparaciones» (el Dashboard) mediante el evento que ya existe, con los hooks reales y
 * una única fuente de IPC simulada compartida. Las pruebas antiguas del Dashboard sustituyen
 * `useSavedComparisons` por datos fijos, así que no pueden demostrar esto: aquí **no** se
 * sustituye ningún hook, solo el módulo `api`.
 */

const loadComparisons = vi.fn();
const saveComparisonEvaluada = vi.fn();
const compareBenchmarksEvaluada = vi.fn();
const loadBenchmarksForGame = vi.fn();
const identidadesDelHistorial = vi.fn();
const presentacionDeJuego = vi.fn();
const deleteComparison = vi.fn();
const deleteBenchmark = vi.fn();
const deleteBenchmarksForGame = vi.fn();
const deleteAllBenchmarks = vi.fn();
const compareBenchmarkGroups = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    loadComparisons: (...a: unknown[]) => loadComparisons(...a),
    saveComparisonEvaluada: (...a: unknown[]) => saveComparisonEvaluada(...a),
    compareBenchmarksEvaluada: (...a: unknown[]) => compareBenchmarksEvaluada(...a),
    loadBenchmarksForGame: (...a: unknown[]) => loadBenchmarksForGame(...a),
    identidadesDelHistorial: (...a: unknown[]) => identidadesDelHistorial(...a),
    presentacionDeJuego: (...a: unknown[]) => presentacionDeJuego(...a),
    deleteComparison: (...a: unknown[]) => deleteComparison(...a),
    deleteBenchmark: (...a: unknown[]) => deleteBenchmark(...a),
    deleteBenchmarksForGame: (...a: unknown[]) => deleteBenchmarksForGame(...a),
    deleteAllBenchmarks: (...a: unknown[]) => deleteAllBenchmarks(...a),
    compareBenchmarkGroups: (...a: unknown[]) => compareBenchmarkGroups(...a),
  },
}));

const { PruebasJuego } = await import('./PruebasJuego');
const { DashboardView } = await import('./DashboardView');

/** Una grabación completa, con la forma real de `Benchmark`. */
function grabacion(id: string, n: number, fps: number, low1: number): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-01T10:00:00',
    duration_seconds: 60,
    avg_fps: fps,
    fps_1_percent_low: low1,
    fps_0_1_percent_low: 40,
    max_fps: 120,
    min_fps: 10,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 33,
    total_frames: 3600,
    notes: null,
    launch_command: '',
    number: n,
  };
}

const evaluacion = () => ({
  metodologia_interpretacion: 'v1',
  evaluada_en: '2026-11-01 10:00:00',
  referencia: { id: 'a' },
  candidata: { id: 'b' },
  estado: 'mejora',
  confianza: 'provisional',
  condiciones: { compatibilidad_metodologica: 'establecida' },
  motivos: ['mejora_de_media'],
  limitaciones: ['muestra_pequena'],
  metricas: [],
});

const confirmacion = () => ({
  comparacion: {
    baseline: { id: 'a', avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
    test: { id: 'b', avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
    deltas: {},
  },
  evaluacion: evaluacion(),
});

const filaGuardada = () => ({
  id: 'cmp_nueva',
  saved_at: '2026-11-01 10:05:00',
  game_name: 'Palworld',
  before_fps: 60,
  after_fps: 70,
  fps_change_percent: 16.6,
  comparison: confirmacion().comparacion,
  evaluacion: evaluacion(),
  evaluacion_ilegible: null,
});

/** Fuente compartida: la colección que el origen tiene en disco. */
let coleccion: unknown[] = [];

beforeEach(() => {
  coleccion = [];
  loadComparisons.mockReset().mockImplementation(async () => coleccion);
  saveComparisonEvaluada.mockReset();
  compareBenchmarksEvaluada.mockReset().mockImplementation(async () => confirmacion());
  loadBenchmarksForGame.mockReset().mockResolvedValue([
    grabacion('a', 1, 60, 50),
    grabacion('b', 2, 70, 70),
  ]);
  identidadesDelHistorial.mockReset().mockImplementation(async (bs: Benchmark[]) =>
    Object.fromEntries(
      bs.map((b) => [
        b.id,
        {
          pertenencia: 'acreditada',
          se_muestra: true,
          comparable: true,
          aviso: '',
          explicacion: '',
        },
      ])
    )
  );
  presentacionDeJuego.mockReset().mockResolvedValue({
    resuelta: {
      ids_de_pruebas: ['a', 'b'],
      ids_de_comparaciones: [],
      comparaciones: 0,
      clave: 'steam:1623730',
      por_nombre: false,
    },
  });
});

afterEach(cleanup);

describe('Integración Pruebas del juego → Dashboard (F25)', () => {
  it('un guardado en Pruebas aparece en el Dashboard sin recargar la ventana', async () => {
    // Las dos superficies se montan juntas, como en la aplicación: comparten ventana, y por
    // tanto el evento entre pantallas.
    render(
      <>
        <PruebasJuego
          appid={1623730}
          gameName="Palworld"
          onClose={vi.fn()}
          onMedir={vi.fn()}
        />
        <DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />
      </>
    );

    // El Dashboard arranca sin comparaciones.
    await waitFor(() => expect(loadComparisons).toHaveBeenCalled());
    expect(screen.queryAllByRole('button', { name: /FPS\./ }).length).toBe(0);

    // Se compara la pareja en Pruebas del juego.
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null));

    // El origen escribe y responde con la fila; la colección compartida la publica.
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
    coleccion = [filaGuardada()];
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));

    // El Dashboard se entera por el evento existente, sin recargar ni reiniciar nada.
    await waitFor(() =>
      expect(screen.getAllByRole('button', { name: /FPS\./ }).length).toBeGreaterThan(0)
    );
    // Y es la comparación correcta, no una fila cualquiera.
    const filas = screen.getAllByRole('button', { name: /FPS\./ });
    expect(filas.some((f) => /Palworld|60|70/.test(f.textContent ?? ''))).toBe(true);
  });

  it('el Dashboard no se actualiza si el guardado no llega a confirmarse', async () => {
    render(
      <>
        <PruebasJuego
          appid={1623730}
          gameName="Palworld"
          onClose={vi.fn()}
          onMedir={vi.fn()}
        />
        <DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />
      </>
    );
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalled());

    // La escritura falla: el origen no tiene nada nuevo, y la colección sigue vacía.
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'escritura_fallida',
      mensaje: 'no se pudo escribir',
    });
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));

    // El Dashboard sigue sin filas: no se inventa una entrada optimista.
    await waitFor(() => expect(loadComparisons).toHaveBeenCalled());
    expect(screen.queryAllByRole('button', { name: /FPS\./ }).length).toBe(0);
  });
});
