import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, renderHook, waitFor } from '@testing-library/react';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';

const compareBenchmarksEvaluada = vi.fn();
const compareBenchmarkGroups = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    compareBenchmarksEvaluada: (...a: unknown[]) => compareBenchmarksEvaluada(...a),
    compareBenchmarkGroups: (...a: unknown[]) => compareBenchmarkGroups(...a),
  },
}));

import {
  operacionDeSeleccion,
  parIndividualVigente,
  useComparacionUnificada,
} from './useComparacionUnificada';

/**
 * [C.1.D.2] El selector unificado.
 *
 * Estas pruebas son el contrato de la unificación: **hay una sola** selección y **un solo**
 * gesto de evaluación, y la cardinalidad decide a qué comando se pregunta. Lo que se vigila
 * aquí es que los dos caminos no se confundan, porque ese cruce era el defecto que motivó la
 * unificación: enseñar el resultado de un motor junto a la selección del otro.
 */

function bench(id: string, number: number): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: `2026-11-0${number} 10:00:00`,
    duration_seconds: 120,
    avg_fps: 60,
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

const A = bench('a', 1);
const B = bench('b', 2);
const C = bench('c', 3);

function identidad(): IdentidadParaFicha {
  return {
    pertenencia: 'acreditada',
    se_muestra: true,
    comparable: true,
    aviso: '',
    explicacion: '',
  } as IdentidadParaFicha;
}

function identidades(ids: string[]): Record<string, IdentidadParaFicha> {
  return Object.fromEntries(ids.map((id) => [id, identidad()]));
}

function confirmacion(antesId: string, despuesId: string) {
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
  };
}

function sobreDeGrupos() {
  return {
    metricas: [
      {
        metrica: 'avg_fps',
        referencia: { media: 60, validas: 1 },
        candidata: { media: 70, validas: 1 },
      },
    ],
    evaluacion: null,
  };
}

beforeEach(() => {
  compareBenchmarksEvaluada.mockReset().mockResolvedValue(confirmacion('a', 'b'));
  compareBenchmarkGroups.mockReset().mockResolvedValue(sobreDeGrupos());
});

afterEach(() => {
  cleanup();
});

describe('operacionDeSeleccion: la cardinalidad decide el comando', () => {
  it('sin un lado completo no se pregunta nada', () => {
    expect(operacionDeSeleccion({ referencia: [], candidata: [] })).toBe('ninguna');
    expect(operacionDeSeleccion({ referencia: ['a'], candidata: [] })).toBe('ninguna');
    expect(operacionDeSeleccion({ referencia: [], candidata: ['b'] })).toBe('ninguna');
  });

  it('exactamente una por lado es una pareja', () => {
    expect(operacionDeSeleccion({ referencia: ['a'], candidata: ['b'] })).toBe('individual');
  });

  it('más de una en cualquier lado es un conjunto', () => {
    expect(operacionDeSeleccion({ referencia: ['a', 'b'], candidata: ['c'] })).toBe('grupos');
    expect(operacionDeSeleccion({ referencia: ['a'], candidata: ['b', 'c'] })).toBe('grupos');
    expect(operacionDeSeleccion({ referencia: ['a', 'b'], candidata: ['c'] })).toBe('grupos');
  });
});

describe('parIndividualVigente: la pareja exacta y orientada', () => {
  it('acepta solo la misma pareja en el mismo orden', () => {
    const sel = { referencia: ['a'], candidata: ['b'] };
    expect(parIndividualVigente(sel, 'a', 'b')).toBe(true);
    // Invertida: es otra composición.
    expect(parIndividualVigente(sel, 'b', 'a')).toBe(false);
  });

  it('rechaza una selección más amplia que contenga la pareja', () => {
    // El resultado es de «a vs b», pero lo seleccionado es un conjunto: presentarlo como
    // la evaluación del conjunto sería afirmar algo que ese motor no dijo.
    expect(parIndividualVigente({ referencia: ['a', 'b'], candidata: ['c'] }, 'a', 'c')).toBe(
      false
    );
  });

  it('rechaza cuando falta alguno de los dos lados', () => {
    expect(parIndividualVigente({ referencia: ['a'], candidata: ['b'] }, null, 'b')).toBe(false);
    expect(parIndividualVigente({ referencia: ['a'], candidata: ['b'] }, 'a', null)).toBe(false);
  });
});

describe('useComparacionUnificada', () => {
  it('empieza sin operación y no pide nada', () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({ benchmarks: [A, B], identidades: identidades(['a', 'b']) })
    );
    expect(result.current.operacion).toBe('ninguna');
    expect(result.current.parIndividual).toBeNull();
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('marcar no evalúa: solo el gesto explícito pregunta', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({ benchmarks: [A, B], identidades: identidades(['a', 'b']) })
    );

    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));

    // Ningún efecto dispara la evaluación: la selección queda preparada.
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    expect(result.current.operacion).toBe('individual');

    act(() => result.current.comparar());
    await waitFor(() =>
      expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null)
    );
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('una sola pulsación hace una sola petición', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({ benchmarks: [A, B], identidades: identidades(['a', 'b']) })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));

    act(() => result.current.comparar());

    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1));
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('más de una prueba por lado va al motor de grupos', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({
        benchmarks: [A, B, C],
        identidades: identidades(['a', 'b', 'c']),
      })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));
    act(() => result.current.seleccion.alternar('c', 'candidata'));

    expect(result.current.operacion).toBe('grupos');
    // En una composición de grupos no hay pareja que guardar.
    expect(result.current.parIndividual).toBeNull();

    act(() => result.current.comparar());
    await waitFor(() =>
      expect(compareBenchmarkGroups).toHaveBeenCalledWith(['a'], ['b', 'c'])
    );
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
  });

  it('de 1+1 a 1+2 cambia el comando y deja de haber pareja', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({
        benchmarks: [A, B, C],
        identidades: identidades(['a', 'b', 'c']),
      })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));

    expect(result.current.operacion).toBe('individual');
    expect(result.current.parIndividual).toEqual({ antesId: 'a', despuesId: 'b' });

    act(() => result.current.comparar());
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1));

    // Se amplía la candidata: la operación pasa a conjunto.
    act(() => result.current.seleccion.alternar('c', 'candidata'));
    expect(result.current.operacion).toBe('grupos');
    // Sin pareja vigente no se ofrece guardar: lo evaluado ya no es lo seleccionado.
    expect(result.current.parIndividual).toBeNull();

    act(() => result.current.comparar());
    await waitFor(() => expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1));
  });

  it('de 1+2 a 1+1 cambia el comando y no reutiliza el resultado de grupos', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({
        benchmarks: [A, B, C],
        identidades: identidades(['a', 'b', 'c']),
      })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));
    act(() => result.current.seleccion.alternar('c', 'candidata'));
    act(() => result.current.comparar());
    await waitFor(() => expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1));

    // Se reduce a una pareja: la operación cambia y la evaluación anterior no sirve.
    act(() => result.current.seleccion.quitar('c'));
    expect(result.current.operacion).toBe('individual');
    expect(result.current.parIndividual).toEqual({ antesId: 'a', despuesId: 'b' });
    expect(result.current.seleccion.hayResultadoVigente).toBe(false);

    act(() => result.current.comparar());
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1));
  });

  it('el rechazo del camino individual no se presenta como resultado', async () => {
    compareBenchmarksEvaluada.mockRejectedValue({
      tipo: 'identidad_no_comparable',
      situacion: 'identidad_pendiente',
      mensaje: 'La identidad de una prueba no consta.',
    });

    const { result } = renderHook(() =>
      useComparacionUnificada({ benchmarks: [A, B], identidades: identidades(['a', 'b']) })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));
    act(() => result.current.comparar());

    await waitFor(() =>
      expect(result.current.seleccion.estado.tipo).toBe('rechazada_individual')
    );
    expect(result.current.seleccion.hayResultadoVigente).toBe(false);
  });

  it('un rechazo obsoleto no se presenta', async () => {
    // A→B→A: la respuesta de A llega cuando ya rige B. Ninguna de las dos se pinta.
    let resolverPrimera: (v: unknown) => void = () => {};
    compareBenchmarksEvaluada.mockImplementationOnce(
      () => new Promise((res) => { resolverPrimera = res; })
    );

    const { result } = renderHook(() =>
      useComparacionUnificada({ benchmarks: [A, B], identidades: identidades(['a', 'b']) })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));
    act(() => result.current.comparar());

    // Durante la petición se cambia la selección.
    await act(async () => {
      result.current.seleccion.alternar('b', 'referencia');
    });

    await act(async () => {
      resolverPrimera(confirmacion('a', 'b'));
      await Promise.resolve();
    });

    // La respuesta tardía de la composición anterior no se presenta.
    expect(result.current.seleccion.estado.tipo).not.toBe('individual');
    expect(result.current.seleccion.hayResultadoVigente).toBe(false);
  });

  it('con la identidad pendiente no se puede iniciar', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({
        benchmarks: [A, B],
        identidades: {},
        consulta: 'pendiente',
      })
    );
    expect(result.current.seleccion.puedeComparar).toBe(false);
    expect(result.current.seleccion.esperandoIdentidad).toBe(false);

    act(() => result.current.comparar());
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('con un guardado en vuelo no se lanza otra comparación', async () => {
    const { result } = renderHook(() =>
      useComparacionUnificada({
        benchmarks: [A, B],
        identidades: identidades(['a', 'b']),
        guardadoEnVuelo: true,
      })
    );
    act(() => result.current.seleccion.alternar('a', 'referencia'));
    act(() => result.current.seleccion.alternar('b', 'candidata'));

    act(() => result.current.comparar());
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
  });
});
