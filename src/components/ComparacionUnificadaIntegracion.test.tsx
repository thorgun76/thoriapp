import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';

/**
 * [C.1.D.2 · U1–U3] Integración del selector unificado sobre la superficie **real**.
 *
 * Estas pruebas montan `BenchmarksView` de verdad, con `SelectorDeGrupos` y los hooks
 * reales. Solo se sustituye la frontera IPC (`api`) y las dependencias externas. No son
 * pruebas aisladas de hook: lo que se comprueba es lo que la vista hace, que es justo donde
 * los tres defectos de integración aparecían.
 *
 * Motivo de cada bloque, con su causa comprobada:
 *
 *  - **U1**: `useComparison` solo escribía su `vistaPrevia` desde su propio `comparar()`.
 *    El coordinador unificado evaluaba por otra vía y nunca le entregaba la confirmación,
 *    así que guardar era inalcanzable por el flujo normal de la interfaz.
 *  - **U2**: `onClose` llamaba a `clearComparison`, que limpia el estado de `useComparison`,
 *    pero la tarjeta presentada la pinta el coordinador: cerrar no cerraba nada.
 *  - **U3**: `SelectorDeGrupos` recibía `seleccion.puedeComparar`, que no incluye el
 *    guardado en vuelo, y el cerrojo se refrescaba durante el render en vez de en el gesto.
 */

const loadBenchmarks = vi.fn();
const loadBenchmarksForGame = vi.fn();
const loadSavedComparisons = vi.fn();
const identidadesDelHistorial = vi.fn();
const compareBenchmarksEvaluada = vi.fn();
const compareBenchmarkGroups = vi.fn();
const saveComparisonEvaluada = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    loadBenchmarks: (...a: unknown[]) => loadBenchmarks(...a),
    loadBenchmarksForGame: (...a: unknown[]) => loadBenchmarksForGame(...a),
    loadSavedComparisons: (...a: unknown[]) => loadSavedComparisons(...a),
    identidadesDelHistorial: (...a: unknown[]) => identidadesDelHistorial(...a),
    compareBenchmarksEvaluada: (...a: unknown[]) => compareBenchmarksEvaluada(...a),
    compareBenchmarkGroups: (...a: unknown[]) => compareBenchmarkGroups(...a),
    saveComparisonEvaluada: (...a: unknown[]) => saveComparisonEvaluada(...a),
    benchmarksDelMismoJuego: () => Promise.resolve([]),
    juegosDelHistorial: () => Promise.resolve([]),
    deleteBenchmark: () => Promise.resolve(),
    deleteBenchmarksForGame: () => Promise.resolve(0),
    deleteSavedComparison: () => Promise.resolve(),
    openUrl: () => Promise.resolve(),
    getDebugLog: () => Promise.resolve([]),
    isDebugLogAvailable: () => Promise.resolve(false),
    // Dependencias externas del resto de la vista: no participan en la comparación.
    getShaderCache: () => Promise.resolve(null),
    cleanShaderCache: () => Promise.resolve(null),
    getAnticheatInfo: () => Promise.resolve(null),
    getRuntimeEnv: () => Promise.resolve(null),
  },
}));

import { BenchmarksView } from './BenchmarksView';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';
import type { ConfirmacionDeVistaPrevia } from '../lib/api';

function grabacion(id: string, number: number): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: `2026-11-0${number} 10:00:00`,
    duration_seconds: 120,
    avg_fps: number === 1 ? 60 : 70,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 40,
    max_fps: 70,
    min_fps: 30,
    frame_time_avg: 16,
    frame_time_1_percent_high: 20,
    total_frames: 600,
    notes: null,
    number,
    snapshot: null,
    launch_command: '%command%',
  } as Benchmark;
}

const A = grabacion('a', 1);
const B = grabacion('b', 2);
const C = grabacion('c', 3);

function acreditada(): IdentidadParaFicha {
  return {
    pertenencia: 'acreditada',
    se_muestra: true,
    comparable: true,
    aviso: '',
    explicacion: '',
  } as IdentidadParaFicha;
}

function mapa(ids: string[]): Record<string, IdentidadParaFicha> {
  return Object.fromEntries(ids.map((id) => [id, acreditada()]));
}

/**
 * Confirmación con la forma que devuelve Rust.
 *
 * Se construye aquí solo como **respuesta simulada del IPC**: es la carga que viaja, no una
 * evaluación inventada por TypeScript. La vista tiene que devolver exactamente este objeto
 * a `save_comparison_evaluada`, sin copiarlo ni reinterpretarlo, y eso es lo que se afirma.
 */
function confirmacion(antesId: string, despuesId: string): ConfirmacionDeVistaPrevia {
  return {
    comparacion: {
      baseline: { id: antesId, avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
      test: { id: despuesId, avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
      deltas: {},
    },
    evaluacion: {
      metodologia_interpretacion: 'v1',
      evaluada_en: '2026-11-01 10:00:00',
      referencia: { id: antesId },
      candidata: { id: despuesId },
      estado: 'mejora',
      confianza: 'provisional',
      condiciones: { compatibilidad_metodologica: 'establecida' },
      motivos: [],
      limitaciones: [],
      metricas: [],
    },
  } as unknown as ConfirmacionDeVistaPrevia;
}

function sobreDeGrupos() {
  // Forma **real** de `ResultadoDeGrupos`: la tarjeta de grupo lee `variacion` y la
  // evaluación, así que un sobre incompleto la hace lanzar y React desmonta el árbol. Eso
  // ya no es un fallo del producto sino del arnés, y aquí haría pasar por defecto lo que
  // solo era un mock mal formado.
  return {
    metricas: [
      {
        version_metodologia: 1,
        metric: 'avg_fps',
        veredicto: 'mejora',
        referencia: { presentadas: 1, validas: 1 },
        candidata: { presentadas: 2, validas: 2 },
        mediana_referencia: 60,
        mediana_candidata: 70,
        change_percent: 16.7,
        variacion: {
          margen_practico_percent: 3,
          incertidumbre_bootstrap_percent: { bajo_percent: 2, alto_percent: 16 },
        },
      },
    ],
    evaluacion: {
      version_metodologia: 1,
      estado: 'sin_datos',
      codigo: 'sin_datos',
      favor: null,
      concluyentes_a_favor: [],
      concluyentes_en_contra: [],
      sin_datos_suficientes: [],
      no_comparables: [],
      sin_peso_en_el_conjunto: [],
      evaluadas: [],
      comparabilidad: 'compatible',
      por_metrica: [],
    },
  };
}

/** Marca una pareja 1+1 y pulsa «Comparar», que es el gesto bajo prueba. */
async function elegirParejaYComparar() {
  await screen.findByTestId('comparar-pruebas');
  await waitFor(() =>
    expect(
      (marca(1, 'referencia') as HTMLButtonElement).disabled
    ).toBe(false)
  );
  fireEvent.click(marca(1, 'referencia'));
  fireEvent.click(marca(2, 'candidata'));
  fireEvent.click(screen.getByTestId('comparar-pruebas'));
}

/**
 * Botón de marcado de una prueba, buscado **por etiqueta exacta**.
 *
 * Con varias grabaciones la lista del historial también muestra «Prueba N», así que una
 * búsqueda por texto parcial encuentra dos nodos. La etiqueta accesible del control de
 * marcado es exacta y única, y es además el contrato que se está usando.
 */
function marca(n: number, lado: 'referencia' | 'candidata'): HTMLButtonElement {
  return screen.getByLabelText(`Prueba ${n} como ${lado}`) as HTMLButtonElement;
}

function renderVista(benchmarks: Benchmark[] = [A, B]) {
  loadBenchmarks.mockResolvedValue(benchmarks);
  loadBenchmarksForGame.mockResolvedValue(benchmarks);
  return render(<BenchmarksView currentAppid={1623730} currentGameName="Palworld" />);
}

beforeEach(() => {
  loadBenchmarks.mockReset();
  loadBenchmarksForGame.mockReset();
  loadSavedComparisons.mockReset().mockResolvedValue([]);
  identidadesDelHistorial.mockReset();
  compareBenchmarksEvaluada.mockReset();
  compareBenchmarkGroups.mockReset().mockResolvedValue(sobreDeGrupos());
  saveComparisonEvaluada.mockReset();
  identidadesDelHistorial.mockImplementation((historial: Benchmark[]) =>
    Promise.resolve(mapa((historial ?? []).map((b) => b.id)))
  );
  compareBenchmarksEvaluada.mockImplementation((antesId: string, despuesId: string) =>
    Promise.resolve(confirmacion(antesId, despuesId))
  );
});

afterEach(() => {
  cleanup();
});

// ─────────────────────────────────────────────────────────────────────────────
// U1 · El guardado individual tiene que estar conectado
// ─────────────────────────────────────────────────────────────────────────────
describe('U1 · guardado de la evaluación individual', () => {
  it('una pareja evaluada se puede guardar, y se guarda la confirmación exacta de Rust', async () => {
    const guardada = { id: 'comp-1', referencia: 'a', candidata: 'b' };
    saveComparisonEvaluada.mockResolvedValue(guardada);

    renderVista();
    await elegirParejaYComparar();

    // 5. Se presenta la evaluación individual.
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    // 6. El botón de guardar está **habilitado** si de verdad está conectado.
    const boton = await screen.findByRole('button', { name: /Guardar comparación/i });
    expect((boton as HTMLButtonElement).disabled).toBe(false);

    // 7–8. Se guarda una sola vez, con la confirmación exacta que devolvió el IPC.
    fireEvent.click(boton);
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    expect(saveComparisonEvaluada).toHaveBeenCalledWith(confirmacion('a', 'b'), null);

    // 9. El resultado del guardado se confirma en la interfaz.
    //
    // [D3-A6] Antes se buscaba por texto (`getByText`), y el mismo texto vive en dos sitios:
    // el aviso (`role="status"`) y el propio botón, ya deshabilitado. La consulta encontraba
    // dos elementos y lanzaba «Found multiple elements». Se identifica el **botón** por su
    // rol y nombre accesible, que además es lo que se afirma: que el control queda
    // deshabilitado porque la pareja ya está guardada. No se usa `getAllByText`: eso
    // escondería la ambigüedad en vez de resolverla.
    const botonTrasGuardar = await screen.findByRole('button', {
      name: /Guardada en Comparaciones/i,
    });
    expect((botonTrasGuardar as HTMLButtonElement).disabled).toBe(true);

    // Guardar **no** reevalúa: la evaluación presentada no se vuelve a pedir.
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
  });
});

// ─────────────────────────────────────────────────────────────────────────────
// U2 · Cerrar la tarjeta cierra el resultado que se está presentando
// ─────────────────────────────────────────────────────────────────────────────
describe('U2 · cierre de la tarjeta individual', () => {
  it('cerrar la tarjeta quita el resultado sin reevaluar y sin resucitar', async () => {
    renderVista();
    await elegirParejaYComparar();
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);

    // Se cierra la tarjeta.
    const cerrar = screen.getByRole('button', { name: /Cerrar comparación/i });
    fireEvent.click(cerrar);

    // Desaparece el resultado presentado…
    await waitFor(() =>
      expect(screen.queryByText(/Mejor con Candidata/i)).toBeNull()
    );
    // …no se pide otra evaluación para conseguirlo…
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);

    // …y no vuelve sola en un render posterior.
    await new Promise((r) => setTimeout(r, 50));
    expect(screen.queryByText(/Mejor con Candidata/i)).toBeNull();

    // Volver a pulsar «Comparar» sí produce un resultado nuevo.
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());
  });

  it('cerrar la tarjeta conserva la selección', async () => {
    renderVista();
    await elegirParejaYComparar();
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    fireEvent.click(screen.getByRole('button', { name: /Cerrar comparación/i }));
    await waitFor(() => expect(screen.queryByText(/Mejor con Candidata/i)).toBeNull());

    // La selección sigue puesta: cerrar una tarjeta no es deseleccionar.
    expect(
      marca(1, 'referencia').getAttribute('aria-pressed')
    ).toBe('true');
    expect(
      marca(2, 'candidata').getAttribute('aria-pressed')
    ).toBe('true');
  });

  it('cerrar la tarjeta durante un guardado en duda no borra la duda', async () => {
    // El guardado se **pierde** (fallo de transporte, no error tipado): la vista debe
    // seguir advirtiendo de la incertidumbre. Un error tipado sí permite afirmar que no se
    // guardó y no genera duda; para probar la duda hace falta el caso indecidible.
    saveComparisonEvaluada.mockRejectedValue(new Error('transporte roto'));

    renderVista();
    await elegirParejaYComparar();
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/i }));
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));

    // Cerrar la tarjeta **después** del fallo no puede borrar la constancia de la duda.
    const cerrar = screen.queryByRole('button', { name: /Cerrar comparación/i });
    if (cerrar) fireEvent.click(cerrar);

    // El aviso de guardado en duda sobrevive a cualquier cambio de lo presentado.
    await waitFor(() =>
      expect(document.body.textContent).toMatch(/No se pudo confirmar si esta comparación se guardó|Ya hay una comparación guardada de estas dos pruebas|No se pudo confirmar si se guardó/i)
    );
  });
});

// ─────────────────────────────────────────────────────────────────────────────
// U3 · Bloqueo de evaluación mientras hay un guardado en vuelo
// ─────────────────────────────────────────────────────────────────────────────
describe('U3 · cerrojo de guardado sobre la evaluación', () => {
  it('con un guardado pendiente no se lanza ninguna evaluación nueva', async () => {
    let resolverGuardado: (v: unknown) => void = () => {};
    saveComparisonEvaluada.mockImplementation(
      () => new Promise((res) => { resolverGuardado = res; })
    );

    renderVista([A, B, C]);
    await elegirParejaYComparar();
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    // 1. Se guarda y el guardado **queda pendiente**.
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/i }));
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));

    const evaluaciones = compareBenchmarksEvaluada.mock.calls.length;
    const grupos = compareBenchmarkGroups.mock.calls.length;

    // 2. Intentar evaluar la misma pareja no hace nada.
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(evaluaciones);

    // 3. Cambiar a una composición de grupos e intentarlo tampoco.
    fireEvent.click(marca(3, 'candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));

    // 4. Ninguno de los dos IPC de evaluación se ha invocado.
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(evaluaciones);
    expect(compareBenchmarkGroups.mock.calls.length).toBe(grupos);

    // 5. Al resolverse el guardado se recupera la disponibilidad.
    resolverGuardado({ id: 'comp-1' });
    await waitFor(() =>
      expect((screen.getByTestId('comparar-pruebas') as HTMLButtonElement).disabled).toBe(false)
    );
  });

  it('el botón refleja el cerrojo: se deshabilita durante el guardado', async () => {
    let resolverGuardado: (v: unknown) => void = () => {};
    saveComparisonEvaluada.mockImplementation(
      () => new Promise((res) => { resolverGuardado = res; })
    );

    renderVista();
    await elegirParejaYComparar();
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    const botonComparar = screen.getByTestId('comparar-pruebas') as HTMLButtonElement;
    expect(botonComparar.disabled).toBe(false);

    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/i }));

    // El estado **visual** del botón también se bloquea, no solo el manejador.
    await waitFor(() => expect(botonComparar.disabled).toBe(true));

    resolverGuardado({ id: 'comp-1' });
    await waitFor(() => expect(botonComparar.disabled).toBe(false));
  });
});

// ─────────────────────────────────────────────────────────────────────────────
// Garantías adicionales de integración
// ─────────────────────────────────────────────────────────────────────────────
describe('garantías de integración del guardado', () => {
  it('sin acreditación vigente el guardado está bloqueado', async () => {
    // Identidad pendiente para la segunda grabación: el par no está acreditado.
    identidadesDelHistorial.mockResolvedValue({
      a: acreditada(),
      b: { pertenencia: 'pendiente', se_muestra: true, aviso: '', explicacion: '' },
    });

    renderVista();
    await screen.findByTestId('comparar-pruebas');
    // Con identidad pendiente ni siquiera se puede marcar el par.
    expect(screen.queryByLabelText(/Prueba 2 como candidata/i)).toBeNull();
    expect((screen.getByTestId('comparar-pruebas') as HTMLButtonElement).disabled).toBe(true);
    expect(saveComparisonEvaluada).not.toHaveBeenCalled();
  });

  it('la incertidumbre de guardado sobrevive a pasar a grupos y volver', async () => {
    saveComparisonEvaluada.mockRejectedValue(new Error('transporte roto'));

    renderVista([A, B, C]);
    await elegirParejaYComparar();

    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/i }));
    await waitFor(() =>
      expect(document.body.textContent).toMatch(/No se pudo confirmar si esta comparación se guardó|Ya hay una comparación guardada de estas dos pruebas|No se pudo confirmar si se guardó/i)
    );

    // Se amplía a grupos y se vuelve a la pareja 1+1.
    fireEvent.click(marca(3, 'candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1));

    fireEvent.click(marca(3, 'candidata')); // desmarca
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy());

    // La duda del guardado sigue constando: es del par, no de esta evaluación.
    expect(document.body.textContent).toMatch(/No se pudo confirmar si esta comparación se guardó|Ya hay una comparación guardada de estas dos pruebas|No se pudo confirmar si se guardó/i);
  });

  it('una respuesta A→B→A no resucita el resultado de A', async () => {
    let resolverPrimera: (v: unknown) => void = () => {};
    compareBenchmarksEvaluada.mockImplementationOnce(
      () => new Promise((res) => { resolverPrimera = res; })
    );

    renderVista();
    await elegirParejaYComparar();

    // Antes de que llegue la primera respuesta se cambia la candidata.
    fireEvent.click(marca(2, 'candidata')); // desmarca
    fireEvent.click(marca(1, 'candidata')); // a → candidata
    fireEvent.click(marca(2, 'referencia')); // b → referencia

    // La respuesta de la composición anterior llega tarde.
    resolverPrimera(confirmacion('a', 'b'));
    await new Promise((r) => setTimeout(r, 50));

    // No se presenta: describe una composición que ya no está seleccionada.
    expect(screen.queryByText(/Mejor con Candidata/i)).toBeNull();
  });
});
