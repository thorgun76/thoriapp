import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, renderHook, waitFor } from '@testing-library/react';

/**
 * Pruebas de `useComparison` [C.3.c].
 *
 * Lo que se fija aquí son las garantías de **concurrencia**, que son las que hacen segura
 * la activación y las que ningún componente puede demostrar por sí solo:
 *
 *  - una respuesta de una selección anterior no se pinta (ni se puede guardar);
 *  - A→B→A no se cuela aunque los identificadores vuelvan a coincidir;
 *  - dos clics en el mismo tick envían **un** guardado;
 *  - un error de transporte no se confunde con «no se guardó»;
 *  - sin vista previa no hay comparación, y sin comparación no se pide nada.
 *
 * Todo con dobles del módulo `api`: esto demuestra el contrato del hook, **no** que Rust
 * evalúe bien. Esa evidencia está en las pruebas de Rust y en la validación real.
 */

const compareBenchmarksEvaluada = vi.fn();
const saveComparisonEvaluada = vi.fn();
const loadComparisons = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    compareBenchmarksEvaluada: (...a: unknown[]) => compareBenchmarksEvaluada(...a),
    saveComparisonEvaluada: (...a: unknown[]) => saveComparisonEvaluada(...a),
    loadComparisons: (...a: unknown[]) => loadComparisons(...a),
  },
}));

import { useComparison, claveDePar, claveDeSeleccion, puedeGuardar } from './useComparison';
import { COMPARISONS_CHANGED_EVENT } from './useSavedComparisons';
import type { ConfirmacionDeVistaPrevia, EvaluacionPersistida } from '../lib/api';

/** Evaluación mínima con la forma que produce Rust. */
function evaluacion(estado = 'mejora'): EvaluacionPersistida {
  return {
    metodologia_interpretacion: 'v1',
    evaluada_en: '2026-01-02 11:00:00',
    referencia: { id: 'a' },
    candidata: { id: 'b' },
    estado,
    confianza: 'provisional',
    condiciones: { compatibilidad_metodologica: 'establecida' },
    motivos: [],
    limitaciones: [],
    metricas: [],
  } as EvaluacionPersistida;
}

/** Confirmación como la que devuelve `compare_benchmarks_evaluada`. */
/**
 * El `SavedComparison` que devuelve `save_comparison_evaluada`, con la forma real.
 *
 * El contrato de Rust escribe de forma atómica y responde **después** de escribir, con el
 * registro completo (identificador, fecha, métricas y evaluación). Esto no es un acuse
 * vacío: es la única prueba directa de que el origen ya tiene la comparación.
 */
function filaGuardada(baselineId = 'a', testId = 'b', id = 'cmp_20260102110000000') {
  return {
    id,
    saved_at: '2026-01-02 11:00:00',
    game_name: 'Palworld',
    before_fps: 60,
    after_fps: 70,
    fps_change_percent: 16.6,
    comparison: {
      baseline: { id: baselineId, avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
      test: { id: testId, avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
      deltas: {},
    },
    evaluacion: evaluacion(),
    evaluacion_ilegible: null,
  };
}

function confirmacion(baselineId: string, testId: string, estado = 'mejora'): ConfirmacionDeVistaPrevia {
  return {
    evaluacion: evaluacion(estado),
    comparacion: {
      baseline: { id: baselineId },
      test: { id: testId },
    },
  } as ConfirmacionDeVistaPrevia;
}

/** Promesa que se resuelve a mano, para controlar el orden de las respuestas. */
function diferida<T>() {
  let resolver!: (v: T) => void;
  let rechazar!: (e: unknown) => void;
  const promesa = new Promise<T>((res, rej) => {
    resolver = res;
    rechazar = rej;
  });
  return { promesa, resolver, rechazar };
}

/**
 * [C.1.D.2] Monta el hook y **pide** la comparación, como hace el botón «Comparar».
 *
 * La comparación ya no se dispara al renderizar: montar o cambiar la selección no pide
 * nada a Rust. Cada prueba que espera una evaluación tiene que pedirla, y ese es
 * justamente el comportamiento que se está fijando.
 */
function montarYComparar(
  antesId: string | undefined,
  despuesId: string | undefined,
  onNotify?: (m: string) => void
) {
  const vista = renderHook(
    ({ a, b }: { a?: string; b?: string }) => useComparison(a, b, onNotify),
    { initialProps: { a: antesId, b: despuesId } }
  );
  act(() => {
    vista.result.current.comparar();
  });
  return vista;
}

beforeEach(() => {
  compareBenchmarksEvaluada.mockReset();
  saveComparisonEvaluada.mockReset();
  loadComparisons.mockReset();
  // La lista empieza **vacía**: si trajera el par, la comparación ya constaría como
  // guardada y el guardado ni se intentaría. Cada prueba que lo necesite la carga.
  loadComparisons.mockResolvedValue([]);
});

afterEach(cleanup);

describe('claves de identidad', () => {
  it('el par no colisiona con ids que contienen el separador', () => {
    // `("a|b", "c")` y `("a", "b|c")` tienen que ser pares distintos.
    expect(claveDePar('a|b', 'c')).not.toBe(claveDePar('a', 'b|c'));
  });

  it('cambiar la variable cambia la selección', () => {
    const conVariable = claveDeSeleccion('a', 'b', { codigo: 'mangohud' });
    const sinVariable = claveDeSeleccion('a', 'b', null);
    const otraVariable = claveDeSeleccion('a', 'b', { codigo: 'gamemode' });
    expect(conVariable).not.toBe(sinVariable);
    expect(conVariable).not.toBe(otraVariable);
  });
});

describe('useComparison: sin evaluación no hay comparación', () => {
  it('sin los dos ids no se pide nada y no hay comparación', () => {
    const { result } = renderHook(() => useComparison(undefined, undefined));
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(result.current.comparison).toBeNull();
    expect(result.current.evaluacion).toBeNull();
  });

  it('mientras la vista previa no llega, no hay comparación que pintar', () => {
    const d = diferida<ConfirmacionDeVistaPrevia>();
    compareBenchmarksEvaluada.mockReturnValue(d.promesa);

    const { result } = montarYComparar('a', 'b');
    expect(result.current.comparison).toBeNull();
    expect(result.current.confirmacion).toBeNull();
    // Y por tanto no se puede guardar nada.
    expect(puedeGuardar({ ...result.current, guardadoPerdido: null })).toBe(false);
  });

  it('la evaluación y la comparación llegan juntas', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result } = montarYComparar('a', 'b');

    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    expect(result.current.evaluacion).not.toBeNull();
    expect(result.current.confirmacion).not.toBeNull();
  });
});

describe('useComparison: respuestas fuera de orden', () => {
  it('una respuesta de la selección anterior se descarta', async () => {
    const primera = diferida<ConfirmacionDeVistaPrevia>();
    const segunda = diferida<ConfirmacionDeVistaPrevia>();
    compareBenchmarksEvaluada
      .mockReturnValueOnce(primera.promesa)
      .mockReturnValueOnce(segunda.promesa);

    const { result, rerender } = renderHook(({ a, b }) => useComparison(a, b), {
      initialProps: { a: 'a', b: 'b' },
    });
    act(() => {
      result.current.comparar();
    });
    rerender({ a: 'a', b: 'c' });
    // Cambiar de selección no evalúa: el usuario tiene que volver a pedirlo.
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
    act(() => {
      result.current.comparar();
    });

    // Llega primero la vieja, después la nueva: la vieja no puede ganar.
    primera.resolver(confirmacion('a', 'b'));
    await Promise.resolve();
    expect(result.current.comparison).toBeNull();

    segunda.resolver(confirmacion('a', 'c'));
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    expect(result.current.comparison?.test.id).toBe('c');
  });

  it('A→B→A no acepta la respuesta de la primera A', async () => {
    const deA1 = diferida<ConfirmacionDeVistaPrevia>();
    const deB = diferida<ConfirmacionDeVistaPrevia>();
    const deA2 = diferida<ConfirmacionDeVistaPrevia>();
    compareBenchmarksEvaluada
      .mockReturnValueOnce(deA1.promesa)
      .mockReturnValueOnce(deB.promesa)
      .mockReturnValueOnce(deA2.promesa);

    const { result, rerender } = renderHook(({ a, b }) => useComparison(a, b), {
      initialProps: { a: 'a', b: 'b' },
    });
    act(() => { result.current.comparar(); }); // primera A
    rerender({ a: 'a', b: 'c' }); // B
    act(() => { result.current.comparar(); }); // se pide B
    rerender({ a: 'a', b: 'b' }); // A otra vez
    act(() => { result.current.comparar(); }); // se pide la A vigente

    // La respuesta de la primera A llega tarde: mismos ids, pero otro token.
    deA1.resolver(confirmacion('a', 'b', 'empeora'));
    await Promise.resolve();
    expect(result.current.comparison).toBeNull();

    // La de B tampoco vale.
    deB.resolver(confirmacion('a', 'c'));
    await Promise.resolve();
    expect(result.current.comparison).toBeNull();

    deA2.resolver(confirmacion('a', 'b', 'mejora'));
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    expect(result.current.evaluacion?.estado).toBe('mejora');
  });

  it('cambiar la variable invalida la vista previa vigente', async () => {
    const sinVariable = diferida<ConfirmacionDeVistaPrevia>();
    const conVariable = diferida<ConfirmacionDeVistaPrevia>();
    compareBenchmarksEvaluada
      .mockReturnValueOnce(sinVariable.promesa)
      .mockReturnValueOnce(conVariable.promesa);

    const { result, rerender } = renderHook(
      ({ variable }) => useComparison('a', 'b', undefined, variable),
      { initialProps: { variable: null as { codigo: string } | null } }
    );
    act(() => { result.current.comparar(); });
    rerender({ variable: { codigo: 'mangohud' } });
    act(() => { result.current.comparar(); });

    sinVariable.resolver(confirmacion('a', 'b'));
    await Promise.resolve();
    expect(result.current.comparison).toBeNull();

    conVariable.resolver(confirmacion('a', 'b'));
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
  });
});

describe('useComparison: un guardado por gesto', () => {
  it('dos clics en el mismo tick envían un solo guardado', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const guardado = diferida<unknown>();
    saveComparisonEvaluada.mockReturnValue(guardado.promesa);

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    // Los dos clics ocurren antes de que React vuelva a renderizar: la protección tiene
    // que ser síncrona, no un `setState`.
    result.current.save();
    result.current.save();

    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
    guardado.resolver({});
    await waitFor(() => expect(result.current.saving).toBe(false));
  });

  it('la confirmación que se guarda es la de la vista previa aceptada', async () => {
    const conf = confirmacion('a', 'b');
    compareBenchmarksEvaluada.mockResolvedValue(conf);
    saveComparisonEvaluada.mockResolvedValue({});

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();
    expect(saveComparisonEvaluada).toHaveBeenCalledWith(conf, null);
  });
});

describe('useComparison: rechazo por identidad no comparable', () => {
  // Defecto real: `identidad_no_comparable` no figuraba en el contrato TypeScript ni en
  // `esErrorDeEvaluacion`, así que un rechazo de **dominio** se trataba como fallo de
  // transporte: se mostraba el objeto serializado y se disparaba la recuperación.
  const rechazo = {
    tipo: 'identidad_no_comparable',
    situacion: 'identidad_pendiente',
    mensaje:
      'La Prueba 1 tiene identidad pendiente de confirmar, así que no se puede utilizar en comparaciones.',
  };

  it('la vista previa muestra el motivo de Rust, no «no se pudo leer»', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockRejectedValue(rechazo);

    montarYComparar('a', 'b', onNotify);

    await waitFor(() => expect(onNotify).toHaveBeenCalled());
    const aviso = onNotify.mock.calls[0]?.[0] as string;
    expect(aviso).toContain('identidad pendiente de confirmar');
    expect(aviso).toContain('Prueba 1');
    // Un rechazo de identidad no es un fallo de lectura: el archivo está intacto.
    expect(aviso).not.toContain('no se pudo leer');
    expect(aviso).not.toContain('benchmarks.json');
    expect(aviso).not.toContain('[object Object]');
  });

  it('el guardado no dispara la recuperación por transporte ante un rechazo tipado', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue(rechazo);

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();

    // Lo que distingue dominio de transporte: no se relee la lista buscando el par.
    expect(loadComparisons).toHaveBeenCalledTimes(1);
    expect(result.current.guardadoPerdido).toBeNull();
    const aviso = onNotify.mock.calls[onNotify.mock.calls.length - 1]?.[0] as string;
    expect(aviso).toContain('identidad pendiente de confirmar');
    // Se muestra el texto de Rust tal cual, sin reescribirlo como fallo de lectura.
    expect(aviso).not.toContain('no se pudo leer');
    expect(aviso).not.toContain('[object Object]');
  });

  it('dos juegos distintos llegan con su propio motivo', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockRejectedValue({
      tipo: 'identidad_no_comparable',
      situacion: 'juegos_distintos',
      mensaje:
        'No se pueden comparar grabaciones de juegos distintos: «Palworld» (AppID 1623730) y «Hades II» (AppID 2420510).',
    });

    montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(onNotify).toHaveBeenCalled());
    const aviso = onNotify.mock.calls[0]?.[0] as string;
    expect(aviso).toContain('juegos distintos');
    // Sigue sin confundirse con un problema de lectura.
    expect(aviso).not.toContain('no se pudo leer');
  });

  it('un fallo de lectura real conserva su mensaje', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockRejectedValue({
      tipo: 'lectura_fallida',
      archivo: 'benchmarks.json',
      mensaje: 'JSON inválido',
    });

    montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(onNotify).toHaveBeenCalled());
    expect(onNotify.mock.calls[0]?.[0]).toContain('no se pudo leer benchmarks.json');
  });

  it('un fallo de transporte real sigue recuperándose por la lista', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue(new Error('IPC caído'));
    loadComparisons.mockResolvedValue([]);

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();

    // Segunda lectura: es la recuperación por transporte, que aquí sí corresponde.
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(2));
  });
});

describe('useComparison: guardado perdido por transporte', () => {
  it('un error tipado afirma que no se guardó', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'confirmacion_rechazada',
      motivo: 'entradas_cambiadas',
    });

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();
    expect(result.current.guardadoPerdido).toBeNull();
    expect(onNotify).toHaveBeenCalledWith(expect.stringContaining('Vuelve a comparar'));
  });

  it('si la relectura encuentra una guardada del par, NO se declara recuperado', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue(new Error('IPC caído'));
    // Primera lectura (al montar): nada guardado. Relectura tras el fallo: hay una
    // comparación de ese par… pero podría ser anterior a este intento.
    loadComparisons
      .mockResolvedValueOnce([])
      .mockResolvedValue([{ comparison: { baseline: { id: 'a' }, test: { id: 'b' } } }]);

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();
    await waitFor(() => expect(result.current.guardadoPerdido).toEqual({ tipo: 'par_existente' }));

    // El aviso nombra el registro existente y **no** afirma que sea este intento.
    const aviso = onNotify.mock.calls[onNotify.mock.calls.length - 1]?.[0] as string;
    expect(aviso).toContain('Ya hay una comparación guardada');
    expect(aviso).toContain('no se pudo confirmar');
    expect(aviso).not.toContain('recuperó');

    // Y no se ofrece repetir: el par ya tiene una guardada y no se sabe cuál es cuál.
    expect(
      puedeGuardar({ ...result.current, guardadoPerdido: result.current.guardadoPerdido! })
    ).toBe(false);
  });

  it('una comparación previa del mismo par no se presenta como el resultado del intento', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue(new Error('IPC caído'));
    // Ya estaba guardada **antes** del intento: la lista inicial ya la tiene.
    loadComparisons.mockResolvedValue([
      { comparison: { baseline: { id: 'a' }, test: { id: 'b' } } },
    ]);

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();
    // Ni «recuperado» ni «guardada»: el guardado ni siquiera debía ofrecerse.
    expect(result.current.guardadoPerdido).toBeNull();
  });

  it('si no se puede saber, se conserva la incertidumbre y no se ofrece guardar', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue(new Error('IPC caído'));
    loadComparisons
      .mockResolvedValueOnce([])
      .mockRejectedValue(new Error('la lista tampoco se puede leer'));

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();
    await waitFor(() => expect(result.current.guardadoPerdido).toEqual({ tipo: 'desconocido' }));

    // Repetir podría chocar con el duplicado y el usuario no sabría cuál es el estado real.
    expect(puedeGuardar({ ...result.current, guardadoPerdido: result.current.guardadoPerdido! })).toBe(
      false
    );
  });
});

describe('useComparison: concurrencia con orden de resolución controlado', () => {
  it('una relectura de la lista resuelta tarde no pisa a una más reciente', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));

    // Se controla **cada** relectura en orden: la de montaje y las dos que se disparan a
    // mano. `save()` hace su propia relectura, así que no se puede depender de cuántas
    // ocurren: se interceptan todas.
    const cola: Array<{ resolver: (v: unknown[]) => void }> = [];
    loadComparisons.mockImplementation(() => {
      const d = diferida<unknown[]>();
      cola.push({ resolver: d.resolver });
      return d.promesa;
    });

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    // Montaje: lista vacía.
    cola[0].resolver([]);
    await new Promise((r) => setTimeout(r, 10));

    // Dos relecturas disparadas por el evento del listado, sin resolver todavía.
    window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    await waitFor(() => expect(cola.length).toBe(2));
    window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    await waitFor(() => expect(cola.length).toBe(3));

    // Llega **primero** la más nueva (la tercera), que sí tiene el par.
    cola[2].resolver([{ comparison: { baseline: { id: 'a' }, test: { id: 'b' } } }]);
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // Y ahora la vieja (la segunda), que no lo tiene: no debe desmarcarlo.
    cola[1].resolver([]);
    await new Promise((r) => setTimeout(r, 20));
    expect(result.current.isSaved).toBe(true);
  });

  it('un fallo tardío de un guardado anterior no escribe su duda en la selección nueva', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockImplementation(async (a: string, b: string) =>
      confirmacion(a, b)
    );
    saveComparisonEvaluada.mockRejectedValue(new Error('IPC caído'));
    loadComparisons.mockResolvedValue([]);

    const { result, rerender } = renderHook(
      ({ a, b }: { a: string; b: string }) => useComparison(a, b, onNotify),
      { initialProps: { a: 'a', b: 'b' } }
    );
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    // Se lanza el guardado de (a,b) y se cambia de selección **antes** de que falle.
    // [R2] Con un guardado en vuelo no se inicia otra evaluación: se cambia de selección y
    // la evaluación nueva espera a que el guardado termine.
    const guardado = result.current.save();
    rerender({ a: 'c', b: 'd' });
    expect(result.current.comparar()).toBe(false);

    await guardado;
    act(() => { result.current.comparar(); });
    await waitFor(() =>
      expect(result.current.comparison?.baseline.id).toBe('c')
    );

    // La duda era del intento sobre (a,b): no contamina (c,d).
    expect(result.current.guardadoPerdido).toBeNull();
    expect(puedeGuardar({ ...result.current, guardadoPerdido: result.current.guardadoPerdido })).toBe(
      true
    );
  });

  it('A→B→A durante un guardado: la respuesta de la primera A no se aplica', async () => {
    const onNotify = vi.fn();
    const guardadoA = diferida<void>();
    compareBenchmarksEvaluada.mockImplementation(async (a: string, b: string) =>
      confirmacion(a, b)
    );
    loadComparisons.mockResolvedValue([]);
    saveComparisonEvaluada.mockReturnValueOnce(guardadoA.promesa).mockResolvedValue(undefined);

    const { result, rerender } = renderHook(
      ({ a, b }: { a: string; b: string }) => useComparison(a, b, onNotify),
      { initialProps: { a: 'a', b: 'b' } }
    );
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    const primero = result.current.save();
    // [R2] Con el guardado de la primera A en vuelo no se inicia otra evaluación. Se cambia
    // de selección (B y otra vez A) mientras el guardado sigue pendiente: la respuesta vieja
    // llega cuando la selección vigente vuelve a ser la misma pareja.
    rerender({ a: 'c', b: 'd' });
    expect(result.current.comparar()).toBe(false);
    rerender({ a: 'a', b: 'b' });
    expect(result.current.comparar()).toBe(false);

    guardadoA.resolver(undefined);
    await primero;

    // Ahora sí se puede evaluar la pareja vigente.
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    // El guardado ocurrió (se refresca la lista), pero no se declara duda alguna sobre la
    // selección vigente ni se la marca como guardada por la respuesta vieja.
    expect(result.current.guardadoPerdido).toBeNull();
  });

  it('un guardado en curso no impide que la selección nueva pida su propia vista previa', async () => {
    const onNotify = vi.fn();
    const guardadoA = diferida<void>();
    const vistas: string[] = [];
    compareBenchmarksEvaluada.mockImplementation(async (a: string, b: string) => {
      vistas.push(`${a}/${b}`);
      return confirmacion(a, b);
    });
    loadComparisons.mockResolvedValue([]);
    saveComparisonEvaluada.mockReturnValueOnce(guardadoA.promesa);

    const { result, rerender } = renderHook(
      ({ a, b }: { a: string; b: string }) => useComparison(a, b, onNotify),
      { initialProps: { a: 'a', b: 'b' } }
    );
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    const primero = result.current.save();
    rerender({ a: 'c', b: 'd' });
    // [R2] Mientras el guardado está en vuelo no se pide la vista previa de la nueva
    // selección. Se pide en cuanto el guardado termina.
    expect(result.current.comparar()).toBe(false);
    expect(vistas).toEqual(['a/b']);

    guardadoA.resolver(undefined);
    await primero;

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(vistas).toContain('c/d'));
    expect(vistas).toEqual(['a/b', 'c/d']);
  });
});

describe('puedeGuardar', () => {
  const base = {
    confirmacion: confirmacion('a', 'b'),
    isSaved: false,
    saving: false,
    guardadoPerdido: null,
  };

  it('con confirmación, sin guardar y sin duda: sí', () => {
    expect(puedeGuardar(base)).toBe(true);
  });

  it('sin confirmación: no', () => {
    expect(puedeGuardar({ ...base, confirmacion: null })).toBe(false);
  });

  it('ya guardada: no', () => {
    expect(puedeGuardar({ ...base, isSaved: true })).toBe(false);
  });

  it('guardando: no', () => {
    expect(puedeGuardar({ ...base, saving: true })).toBe(false);
  });

  it('con el resultado en duda: no', () => {
    expect(puedeGuardar({ ...base, guardadoPerdido: { tipo: 'desconocido' } })).toBe(false);
  });
});

/**
 * Regresión de C3-13: **selección estable no puede re-pedir la comparación**.
 *
 * El fallo venía de que `onNotify` viajaba en las dependencias del efecto y el componente
 * real lo recrea en cada render (`const notify = (m) => setToast(m)`). Cualquier
 * re-render (pintar el propio toast, abrir un desplegable, cualquier `setState`) cambiaba
 * la identidad del callback, el efecto se limpiaba y se volvía a lanzar: la vista previa se
 * invalidaba y se repetía el IPC indefinidamente.
 *
 * Los mocks no lo veían porque `renderHook` recibe `onNotify` una sola vez y no lo recrea.
 * Aquí se recrea en cada render, como hace `BenchmarksView`.
 */
describe('C3-13: selección estable con callback recreado', () => {
  beforeEach(() => {
    compareBenchmarksEvaluada.mockReset();
    loadComparisons.mockReset();
    loadComparisons.mockResolvedValue([]);
    compareBenchmarksEvaluada.mockImplementation(async () => confirmacion('a', 'b'));
  });

  it('renderizar de nuevo con la misma selección no repite el IPC', async () => {
    // `onNotify` nueva en cada render, como en el componente real.
    const { result, rerender } = renderHook(
      ({ antes, despues }: { antes: string; despues: string }) =>
        useComparison(antes, despues, (m: string) => void m),
      { initialProps: { antes: 'a', despues: 'b' } }
    );
    act(() => { result.current.comparar(); });

    await waitFor(() => expect(result.current.evaluacion).not.toBeNull());
    const llamadasIniciales = compareBenchmarksEvaluada.mock.calls.length;

    // Diez re-renders con la MISMA selección: no debe salir ni una petición más.
    for (let i = 0; i < 10; i++) {
      rerender({ antes: 'a', despues: 'b' });
    }

    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(llamadasIniciales);
    // Y la vista previa sigue disponible: es lo que permite guardar.
    expect(result.current.evaluacion).not.toBeNull();
    expect(result.current.comparison).not.toBeNull();
    expect(
      puedeGuardar({
        confirmacion: result.current.confirmacion,
        isSaved: result.current.isSaved,
        saving: result.current.saving,
        guardadoPerdido: result.current.guardadoPerdido,
      })
    ).toBe(true);
  });

  it('con el toast pintado (re-render continuo) la vista previa no se invalida', async () => {
    const { result, rerender } = renderHook(
      ({ tick }: { tick: number }) => {
        // `tick` fuerza un render nuevo, y el callback se recrea: es lo que hace el toast.
        void tick;
        return useComparison('a', 'b', () => undefined);
      },
      { initialProps: { tick: 0 } }
    );
    act(() => { result.current.comparar(); });

    await waitFor(() => expect(result.current.evaluacion).not.toBeNull());

    for (let i = 1; i <= 5; i++) {
      rerender({ tick: i });
      // Entre render y render la evaluación tiene que seguir ahí.
      expect(result.current.evaluacion).not.toBeNull();
    }
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(1);
  });

  it('cambiar la candidata SÍ invalida y vuelve a pedir', async () => {
    const { result, rerender } = renderHook(
      ({ antes, despues }: { antes: string; despues: string }) =>
        useComparison(antes, despues, () => undefined),
      { initialProps: { antes: 'a', despues: 'b' } }
    );
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.evaluacion).not.toBeNull());
    const antesDe = compareBenchmarksEvaluada.mock.calls.length;

    // [C.1.D.2] Cambiar de selección **invalida** pero no evalúa: no sale ninguna petición.
    rerender({ antes: 'a', despues: 'c' });
    await Promise.resolve();
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(antesDe);
    expect(result.current.evaluacion).toBeNull();

    // Y la evaluación de la selección nueva sale de pulsar «Comparar».
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(compareBenchmarksEvaluada.mock.calls.length).toBe(antesDe + 1));
    expect(compareBenchmarksEvaluada).toHaveBeenLastCalledWith('a', 'c', null);
  });

  it('cambiar la referencia SÍ invalida y vuelve a pedir', async () => {
    const { result, rerender } = renderHook(
      ({ antes, despues }: { antes: string; despues: string }) =>
        useComparison(antes, despues, () => undefined),
      { initialProps: { antes: 'a', despues: 'b' } }
    );
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.evaluacion).not.toBeNull());
    const antesDe = compareBenchmarksEvaluada.mock.calls.length;

    rerender({ antes: 'z', despues: 'b' });
    await Promise.resolve();
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(antesDe);
    expect(result.current.evaluacion).toBeNull();

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(compareBenchmarksEvaluada.mock.calls.length).toBe(antesDe + 1));
    expect(compareBenchmarksEvaluada).toHaveBeenLastCalledWith('z', 'b', null);
  });
});

/**
 * C.1.C (H3) — Confirmación obsoleta por cambio de **significado**.
 *
 * `significado_cambiado` es distinto de `entradas_cambiadas`: los datos son los mismos,
 * pero la evaluación se hizo con unas reglas de interpretación que ya no son las vigentes
 * (aquí, V1 frente a V2). El guardado no ocurrió y no ocurrirá reintentándolo con la misma
 * confirmación: lo que hay que hacer es **volver a comparar** para obtener una evaluación
 * vigente.
 */
describe('useComparison · confirmación obsoleta por significado cambiado', () => {
  it('c1c_significado_cambiado_informa_de_que_debe_volver_a_comparar', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'confirmacion_rechazada',
      motivo: 'significado_cambiado',
    });

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();

    // 1. La confirmación se envió **tal cual la produjo Rust**, sin retocarla.
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
    const enviada = saveComparisonEvaluada.mock.calls[0]?.[0];
    expect(enviada).toEqual(confirmacion('a', 'b'));
    // Ni siquiera se le cambia la metodología para «arreglarla»: se envía la de Rust.
    expect((enviada as { evaluacion?: { metodologia_interpretacion?: string } }).evaluacion
      ?.metodologia_interpretacion).toBe(
      confirmacion('a', 'b').evaluacion.metodologia_interpretacion
    );
    // 2. No se comunica éxito.
    expect(onNotify).not.toHaveBeenCalledWith(expect.stringContaining('✓'));
    // 3. El guardado no ocurrió y no queda como duda de transporte.
    expect(result.current.guardadoPerdido).toBeNull();
    // 4. Se pide volver a comparar.
    expect(onNotify).toHaveBeenCalledWith(expect.stringContaining('Vuelve a comparar'));
    // 5. No se reintenta solo: un único intento, y no se relee como si fuera transporte.
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
    expect(loadComparisons).toHaveBeenCalledTimes(1);
  });

  it('c1c_significado_cambiado_no_se_presenta_como_fallo_de_transporte', async () => {
    const onNotify = vi.fn();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'confirmacion_rechazada',
      motivo: 'significado_cambiado',
    });

    const { result } = montarYComparar('a', 'b', onNotify);
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await result.current.save();

    // Un error de transporte deja el resultado en duda; este no: consta que no se guardó.
    expect(result.current.guardadoPerdido).toBeNull();
    const mensaje = String(onNotify.mock.calls[0]?.[0] ?? '');
    expect(mensaje).toMatch(/no se guardó nada/i);
    expect(mensaje).not.toMatch(/no se pudo confirmar si es la de este intento/i);
    expect(mensaje).not.toMatch(/IPC/i);
  });
});

/**
 * [C.1.D.2] Regresión del defecto que motivó el bloque: la comparación se disparaba sola.
 *
 * El síntoma en la app era un aviso de «identidad pendiente de confirmar» sin que el
 * usuario hubiera pedido comparar nada. La causa era un `useEffect` que llamaba al IPC con
 * solo tener dos ids, y los ids se derivaban del historial: guardar una grabación, o que la
 * recogida automática guardara una, cambiaba esos ids y volvía a evaluar.
 *
 * Estas pruebas fijan que el IPC **solo** sale de `comparar()`.
 */
describe('C1D2: la comparación es una acción explícita', () => {
  it('montar con un par válido no evalúa nada', () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    renderHook(() => useComparison('a', 'b'));

    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
  });

  it('recibir otra grabación en el historial no evalúa nada', async () => {
    // Reproduce el flujo del defecto: el historial cambia y la selección derivada cambia.
    const { result, rerender } = renderHook(({ a, b }) => useComparison(a, b), {
      initialProps: { a: 'a', b: 'b' },
    });

    // Sin petición previa, ningún cambio de selección pide nada.
    rerender({ a: 'a', b: 'c' });
    rerender({ a: 'c', b: 'd' });
    await Promise.resolve();

    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(result.current.comparison).toBeNull();
  });

  it('solo se pide lo que se pide: un clic, una evaluación', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => {
      result.current.comparar();
    });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    // Diez re-renders después sigue habiendo una sola petición.
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
  });

  it('un segundo clic mientras la evaluación está en vuelo no duplica el IPC', () => {
    const d = diferida<ConfirmacionDeVistaPrevia>();
    compareBenchmarksEvaluada.mockReturnValue(d.promesa);
    const { result } = renderHook(() => useComparison('a', 'b'));

    let primera = false;
    let segunda = true;
    act(() => {
      primera = result.current.comparar();
      segunda = result.current.comparar();
    });

    expect(primera).toBe(true);
    // El cerrojo es síncrono: el segundo clic del mismo tick no entra.
    expect(segunda).toBe(false);
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
  });

  it('sin par completo, comparar no llama a Rust', () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result } = renderHook(() => useComparison('a', undefined));

    let devuelto = true;
    act(() => {
      devuelto = result.current.comparar();
    });

    expect(devuelto).toBe(false);
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
  });

  it('un cambio de selección posterior invalida el resultado sin reevaluar', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result, rerender } = renderHook(({ a, b }) => useComparison(a, b), {
      initialProps: { a: 'a', b: 'b' },
    });

    act(() => {
      result.current.comparar();
    });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    rerender({ a: 'a', b: 'c' });
    await Promise.resolve();

    // El resultado de (a,b) ya no representa la selección vigente...
    expect(result.current.comparison).toBeNull();
    expect(result.current.hayResultadoVigente).toBe(false);
    // ...y no se ha pedido nada por ello.
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
  });

  it('una actualización ajena a la selección conserva el resultado válido', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result, rerender } = renderHook(
      ({ a, b, tick }: { a: string; b: string; tick: number }) => {
        void tick;
        return useComparison(a, b);
      },
      { initialProps: { a: 'a', b: 'b', tick: 0 } }
    );

    act(() => {
      result.current.comparar();
    });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    for (let i = 1; i <= 5; i++) {
      rerender({ a: 'a', b: 'b', tick: i });
      expect(result.current.comparison).not.toBeNull();
      expect(result.current.hayResultadoVigente).toBe(true);
    }
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
  });
});

/**
 * [C.1.D.2 · D3] Reevaluar no absuelve un guardado incierto.
 *
 * El defecto confirmado: `comparar()` y `clear()` ponían `guardadoPerdido` a `null`. Volver a
 * evaluar la misma pareja —o cerrar la tarjeta y reabrirla— borraba la duda y volvía a
 * ofrecer «Guardar», aunque no constara que el intento anterior no se hubiera guardado.
 * Una evaluación nueva **no** demuestra nada sobre el guardado anterior.
 */
describe('C1D2-D3: la duda de guardado sobrevive a una reevaluación', () => {
  /** Provoca un guardado con transporte roto y relectura sin constancia. */
  async function guardadoIncierto(result: {
    current: { save: () => Promise<void> };
  }) {
    saveComparisonEvaluada.mockRejectedValueOnce(new Error('IPC caído'));
    loadComparisons.mockResolvedValueOnce([]);
    await act(async () => {
      await result.current.save();
    });
  }

  it('reevaluar la misma pareja no borra la duda ni vuelve a ofrecer guardar', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await guardadoIncierto(result);
    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(puedeGuardar({ ...result.current })).toBe(false);

    // El usuario vuelve a evaluar la misma pareja.
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    // La duda sigue: la evaluación nueva no demuestra que no se guardó.
    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(puedeGuardar({ ...result.current })).toBe(false);
  });

  it('cerrar la tarjeta y reevaluar tampoco borra la duda', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await guardadoIncierto(result);
    expect(result.current.guardadoPerdido).not.toBeNull();

    // Cerrar la tarjeta y volver a evaluar la misma pareja.
    act(() => { result.current.clear(); });
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(puedeGuardar({ ...result.current })).toBe(false);
  });

  it('cambiar de selección y volver a la pareja conserva su duda', async () => {
    compareBenchmarksEvaluada.mockImplementation(async (a: string, b: string) =>
      confirmacion(a, b)
    );
    const { result, rerender } = renderHook(
      ({ a, b }: { a: string; b: string }) => useComparison(a, b),
      { initialProps: { a: 'a', b: 'b' } }
    );

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await guardadoIncierto(result);
    expect(result.current.guardadoPerdido).not.toBeNull();

    // Otra pareja: su duda no aplica, y la de (a,b) tampoco debe contaminarla.
    rerender({ a: 'c', b: 'd' });
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison?.baseline.id).toBe('c'));
    expect(result.current.guardadoPerdido).toBeNull();

    // Volver a la pareja original: su duda sigue ahí.
    rerender({ a: 'a', b: 'b' });
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison?.baseline.id).toBe('a'));

    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(puedeGuardar({ ...result.current })).toBe(false);
  });

  it('un guardado confirmado sí resuelve la duda del par', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(undefined);
    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await act(async () => {
      await result.current.save();
    });

    // Aquí consta que se guardó: no queda duda que conservar.
    expect(result.current.guardadoPerdido).toBeNull();
  });

  /**
   * [C.1.D.2 · R2] `comparar()` **no** puede arrancar con un guardado en vuelo.
   *
   * Antes esta prueba no llegaba a intentar una evaluación durante el guardado: solo
   * comprobaba que, al terminar, la duda aparecía. Ahora se **intenta de verdad** y se
   * verifica que no se invoca el IPC, además de que el tratamiento del guardado en vuelo no
   * se ve alterado.
   */
  it('no se inicia una evaluación con un guardado en vuelo y la respuesta de guardado manda', async () => {
    const guardado = diferida<void>();
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockReturnValueOnce(guardado.promesa);
    loadComparisons.mockResolvedValue([]);

    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    // Una evaluación hasta aquí, la que abrió la tarjeta.
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);

    let guardadoPendiente: Promise<void>;
    act(() => {
      guardadoPendiente = result.current.save();
    });
    expect(result.current.saving).toBe(true);

    // **Durante** el guardado se intenta una evaluación nueva.
    let aceptada: boolean | undefined;
    act(() => {
      aceptada = result.current.comparar();
    });

    // No se inicia: ni se acepta, ni se llama al IPC, ni se marca `comparando`.
    expect(aceptada).toBe(false);
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
    expect(result.current.comparando).toBe(false);

    guardado.rechazar(new Error('IPC caído'));
    await act(async () => {
      await guardadoPendiente;
    });

    // La respuesta del guardado se procesa igualmente: no se perdió por otra operación.
    expect(result.current.saving).toBe(false);
    expect(result.current.guardadoPerdido).not.toBeNull();
  });
});

/**
 * [C.1.D.2 · R1] La duda de guardado pertenece al **intento original**.
 *
 * Defecto: dentro del error de transporte, `aplicarSiSigueVigente` exigía `tokenDelIntento`
 * y `claveDelIntento` antes de llamar a `marcarDuda`. Con las dudas ya indexadas por par,
 * esa condición es errónea: si el usuario cambia de selección mientras el guardado está en
 * vuelo, la incertidumbre **real** de ese intento nunca llegaba a registrarse.
 *
 * El registro de incertidumbre y la presentación del aviso son dos cosas distintas:
 *  - el registro es del **par intentado**, y ocurre mientras el hook siga montado;
 *  - el aviso es de la **selección vigente**, y no debe contaminar otra pareja.
 */
describe('C1D2-R1: la incertidumbre se registra aunque la selección haya cambiado', () => {
  it('cambiar a B durante el guardado registra la duda de A', async () => {
    compareBenchmarksEvaluada.mockImplementation(async (a: string, b: string) =>
      confirmacion(a, b)
    );

    const { result, rerender } = renderHook(
      ({ a, b }: { a: string; b: string }) => useComparison(a, b),
      { initialProps: { a: 'a', b: 'b' } }
    );

    // 1. Evaluar A.
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison?.baseline.id).toBe('a'));

    // 2. Iniciar guardado con promesa controlada.
    const guardado = diferida<void>();
    saveComparisonEvaluada.mockReturnValueOnce(guardado.promesa);
    let pendiente: Promise<void>;
    act(() => { pendiente = result.current.save(); });

    // 3. Cambiar a B antes de recibir respuesta. No se evalúa B todavía: `comparar()` no
    // debe arrancar con un guardado en vuelo (R2), así que la selección cambia y punto.
    rerender({ a: 'c', b: 'd' });
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);

    // 4. Rechazar por error de transporte.  5. Relectura sin constancia.
    loadComparisons.mockResolvedValue([]);
    guardado.rechazar(new Error('IPC caído'));
    await act(async () => { await pendiente; });

    // La selección vigente es (c,d): aquí **no** se presenta la duda de (a,b).
    expect(result.current.guardadoPerdido).toBeNull();

    // 6. Volver a A y reevaluar.  7. La duda sigue registrada y no se permite repetir.
    rerender({ a: 'a', b: 'b' });
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison?.baseline.id).toBe('a'));

    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(puedeGuardar({ ...result.current })).toBe(false);
  });

  it('cerrar la tarjeta durante el guardado registra la duda de A', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));

    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    const guardado = diferida<void>();
    saveComparisonEvaluada.mockReturnValueOnce(guardado.promesa);
    let pendiente: Promise<void>;
    act(() => { pendiente = result.current.save(); });

    // Cierre de la tarjeta mientras el guardado sigue en vuelo.
    act(() => { result.current.clear(); });

    loadComparisons.mockResolvedValue([]);
    guardado.rechazar(new Error('IPC caído'));
    await act(async () => { await pendiente; });

    // Reevaluar la misma pareja: la duda del intento original se conserva.
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(puedeGuardar({ ...result.current })).toBe(false);
  });

  it('con relectura que sí consta, la duda se registra como par existente', async () => {
    compareBenchmarksEvaluada.mockImplementation(async (a: string, b: string) =>
      confirmacion(a, b)
    );

    const { result, rerender } = renderHook(
      ({ a, b }: { a: string; b: string }) => useComparison(a, b),
      { initialProps: { a: 'a', b: 'b' } }
    );

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison?.baseline.id).toBe('a'));

    const guardado = diferida<void>();
    saveComparisonEvaluada.mockReturnValueOnce(guardado.promesa);
    let pendiente: Promise<void>;
    act(() => { pendiente = result.current.save(); });

    rerender({ a: 'c', b: 'd' });
    loadComparisons.mockResolvedValue([
      { comparison: { baseline: { id: 'a' }, test: { id: 'b' } } },
    ]);
    guardado.rechazar(new Error('IPC caído'));
    await act(async () => { await pendiente; });

    // Volver a A: consta que hay una guardada del par, sin confirmar que sea este intento.
    rerender({ a: 'a', b: 'b' });
    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison?.baseline.id).toBe('a'));

    expect(result.current.guardadoPerdido?.tipo).toBe('par_existente');
  });
});

/**
 * [C.1.D.2 · R2] `save()` comprueba por sí mismo las condiciones de seguridad.
 *
 * No basta con que la interfaz deshabilite el botón: el hook no debe iniciar el IPC de
 * guardado cuando no es seguro, aunque el manejador se invoque igualmente.
 */
describe('C1D2-R2: save() no depende de que el botón esté deshabilitado', () => {
  it('no inicia el IPC de guardado si el par tiene una duda pendiente', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    // Primer intento: transporte roto y lista sin constancia ⇒ duda registrada.
    saveComparisonEvaluada.mockRejectedValueOnce(new Error('IPC caído'));
    loadComparisons.mockResolvedValue([]);

    const { result } = renderHook(() => useComparison('a', 'b'));

    act(() => { result.current.comparar(); });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());

    await act(async () => { await result.current.save(); });
    expect(result.current.guardadoPerdido).not.toBeNull();
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);

    // Se fuerza una llamada al manejador pese a la duda: no debe llegar a Rust.
    await act(async () => { await result.current.save(); });
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('no inicia el IPC de guardado sin evaluación vigente', async () => {
    const { result } = renderHook(() => useComparison('a', 'b'));

    await act(async () => { await result.current.save(); });
    expect(saveComparisonEvaluada).not.toHaveBeenCalled();
  });
});
/**
 * [D.2.2-r2 · F27] Un guardado confirmado por el origen no puede deshacerse porque la
 * relectura de la lista falle.
 *
 * El defecto: `save` anunciaba el éxito y dependía por completo de `refreshSaved`; si esa
 * relectura fallaba, `savedKeys` no cambiaba y el mismo par se podía volver a enviar.
 */
describe('useComparison: F27 guardado confirmado con relectura fallida', () => {
  const guardada = (idA: string, idB: string, savedAt = '2026-11-01T10:00:00') => ({
    id: `cmp_${idA}${idB}`,
    saved_at: savedAt,
    game_name: 'Palworld',
    before_fps: 60,
    after_fps: 70,
    fps_change_percent: 16.6,
    comparison: {
      baseline: { id: idA, avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
      test: { id: idB, avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
      deltas: {},
    },
    evaluacion: null,
  });

  it('si la escritura se confirma y la relectura falla, no se puede reenviar el par', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue({});

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));
    // La lectura **posterior al guardado** falla: el defecto de partida.
    loadComparisons.mockRejectedValueOnce(new Error('lectura rota'));

    await act(async () => {
      await result.current.save();
    });
    // La escritura consta como confirmada aunque la lista no se haya podido releer.
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // Un segundo intento, ya liberado el cerrojo, no envía nada más.
    await act(async () => {
      await result.current.save();
    });
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('mientras la relectura está diferida no se puede guardar otra vez', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue({});
    const relectura = diferida<unknown>();

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));
    // La siguiente lectura (la del guardado) queda pendiente.
    loadComparisons.mockImplementationOnce(() => relectura.promesa);

    let fin: Promise<void> | undefined;
    act(() => {
      fin = result.current.save();
    });
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    // El cerrojo sigue activo durante la espera.
    expect(result.current.saving).toBe(true);
    result.current.save();
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);

    relectura.resolver([]);
    await act(async () => {
      await fin;
    });
  });

  it('un borrado legítimo devuelve el gesto: primero consta que estaba, luego deja de estar', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    // El origen escribe y responde con el registro: a partir de aquí consta que está.
    loadComparisons.mockResolvedValue([filaGuardada()]);
    await act(async () => {
      await result.current.save();
    });
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // El usuario la elimina: una lectura posterior, que antes la veía, ya no la trae.
    loadComparisons.mockResolvedValue([]);
    act(() => {
      window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    });
    await waitFor(() => expect(result.current.isSaved).toBe(false));
    // Y el gesto vuelve a estar disponible: no queda bloqueado para siempre.
    await act(async () => {
      window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    });
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('una lectura fuera de orden no retira la evidencia de un guardado confirmado', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue({});

    // La lectura del guardado queda diferida y la provoca el evento; se prepara una
    // segunda lectura más nueva que sí trae la comparación.
    const lenta = diferida<unknown>();

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));
    loadComparisons.mockImplementationOnce(() => lenta.promesa);

    let fin: Promise<void> | undefined;
    act(() => {
      fin = result.current.save();
    });
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));

    // Llega una lectura más nueva que sí la trae.
    loadComparisons.mockResolvedValue([guardada('a', 'b')]);
    act(() => {
      window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    });
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // La lectura vieja resuelve tarde y vacía: no puede borrar la evidencia.
    lenta.resolver([]);
    await act(async () => {
      await fin;
    });
    expect(result.current.isSaved).toBe(true);
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('un error de escritura no marca el par como guardado', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'escritura_fallida',
      mensaje: 'disco lleno',
    });

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalled());

    await act(async () => {
      await result.current.save();
    });
    expect(result.current.isSaved).toBe(false);
  });

  it('la evidencia de un par no bloquea a otro distinto', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue({});

    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));
    loadComparisons.mockRejectedValueOnce(new Error('lectura rota'));
    await act(async () => {
      await result.current.save();
    });
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // Otro par se puede guardar con normalidad: la evidencia es **por par**.
    const { result: otro } = montarYComparar('c', 'd');
    await waitFor(() => expect(otro.current.comparison).not.toBeNull());
    await waitFor(() => expect(otro.current.isSaved).toBe(false));
    // Y puede enviarse: la marca de ["a","b"] no lo bloquea.
    await act(async () => {
      await otro.current.save();
    });
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(2);
  });
});

/**
 * [6.5.D.2.2-r3 · F27] La evidencia de guardado, contrastada con el **contrato real**.
 *
 * El contrato importa: `save_comparison_evaluada` escribe de forma atómica y responde
 * después de escribir, devolviendo el `SavedComparison` completo; `load_comparisons` lee ese
 * mismo fichero. No existe publicación diferida en producción —eso era una suposición de
 * las pruebas—, así que la respuesta del IPC es la prueba más directa de que el par existe.
 *
 * La regla que se fija aquí: la **ausencia** en una lectura nunca retira la evidencia de
 * una escritura confirmada. Solo un borrado demostrado (se vio antes, ya no está) la retira.
 */
describe('useComparison: F27 contra el contrato real de escritura', () => {
  /** Dispara el aviso entre pantallas, que provoca una relectura. */
  const avisarCambio = async () => {
    await act(async () => {
      window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    });
  };

  const guardarYEsperar = async (result: { current: ReturnType<typeof useComparison> }) => {
    await act(async () => {
      await result.current.save();
    });
  };

  it('1. escritura confirmada y relectura fallida: el par consta como guardado', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    loadComparisons.mockRejectedValueOnce(new Error('lectura rota'));
    await guardarYEsperar(result);

    // El origen confirmó; la lectura falló. No puede parecer no guardado.
    await waitFor(() => expect(result.current.isSaved).toBe(true));
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('2. varias lecturas seguidas sin el registro no retiran la evidencia', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    // La lista nunca trae la fila: es el escenario que el auditor señaló.
    loadComparisons.mockResolvedValue([]);
    await guardarYEsperar(result);
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    for (let i = 0; i < 3; i++) await avisarCambio();

    // Ninguna lectura la ha encontrado nunca: no hay borrado que demostrar.
    expect(result.current.isSaved).toBe(true);
    // Y no se ha enviado nada más: sigue siendo un único guardado.
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
    await guardarYEsperar(result);
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('3. el aviso inmediatamente posterior al guardado tampoco retira la evidencia', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    loadComparisons.mockResolvedValue([]);
    await guardarYEsperar(result);
    // El propio guardado emite el aviso; la lectura que dispara no trae la fila.
    await avisarCambio();
    await waitFor(() => expect(result.current.isSaved).toBe(true));
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('4. una respuesta obsoleta no altera la evidencia de un guardado confirmado', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    loadComparisons.mockResolvedValue([]);
    await guardarYEsperar(result);
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // El guardado ya emitió su aviso y su relectura terminó. Ahora se prepara una lectura
    // **vacía y lenta** que saldrá del paso, y una posterior que sí trae la fila.
    const lenta = diferida<unknown[]>();
    loadComparisons.mockReturnValueOnce(lenta.promesa);
    const avisoObsoleto = act(async () => {
      window.dispatchEvent(new Event(COMPARISONS_CHANGED_EVENT));
    });
    loadComparisons.mockResolvedValue([filaGuardada()]);
    await avisarCambio();
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // La obsoleta resuelve la última, con la lista vieja y vacía: no debe retirar nada.
    await act(async () => {
      lenta.resolver([]);
    });
    await avisoObsoleto;
    expect(result.current.isSaved).toBe(true);
  });

  it('5. registro encontrado por una lectura y eliminado después: el gesto vuelve', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    loadComparisons.mockResolvedValue([filaGuardada()]);
    await guardarYEsperar(result);
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // Ahora sí hay borrado demostrable: estaba vista y deja de estarlo.
    loadComparisons.mockResolvedValue([]);
    await avisarCambio();
    await waitFor(() => expect(result.current.isSaved).toBe(false));

    // Y no queda bloqueado para siempre: un guardado posterior vuelve a enviarse.
    saveComparisonEvaluada.mockResolvedValue(filaGuardada('a', 'b', 'cmp_2'));
    await guardarYEsperar(result);
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(2);
  });

  it('6. borrado legítimo sin que el hook llegara a ver la fila no bloquea el par', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    // Guardado confirmado, pero ninguna lectura trae nunca la fila; después el usuario la
    // borra sin que la interfaz la haya visto. Debe poder volver a guardarse.
    loadComparisons.mockResolvedValue([]);
    await guardarYEsperar(result);
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    // Nunca constó que estuviera, así que la ausencia no puede afirmar un borrado: la
    // evidencia se conserva y el gesto no se ofrece. Es la contrapartida explícita de no
    // retirar evidencia por lecturas vacías.
    await avisarCambio();
    expect(result.current.isSaved).toBe(true);
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);

    // No es un bloqueo permanente: al cambiar de selección, el par deja de ser el actual y
    // la evidencia se limpia con el resto del estado del par anterior.
    const { result: otro } = renderHook(() => useComparison('c', 'd'));
    await waitFor(() => expect(otro.current.comparison).toBeNull());
    expect(otro.current.isSaved).toBe(false);
  });

  it('7. un error de escritura tipado no marca el par como guardado', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    saveComparisonEvaluada.mockRejectedValueOnce({
      tipo: 'escritura_fallida',
      mensaje: 'no se pudo escribir',
    });
    await guardarYEsperar(result);

    // El origen dijo que no escribió: no hay evidencia y no es incertidumbre.
    expect(result.current.isSaved).toBe(false);
    expect(result.current.guardadoPerdido).toBeNull();
  });

  it('8. la incertidumbre de transporte no se convierte en «guardado»', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    saveComparisonEvaluada.mockRejectedValueOnce(new Error('IPC caído'));
    await guardarYEsperar(result);

    // No consta que se guardara: no se afirma, y se declara la duda.
    expect(result.current.isSaved).toBe(false);
    expect(result.current.guardadoPerdido).not.toBeNull();
    // Y la duda impide reenviar a ciegas.
    await guardarYEsperar(result);
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('9. la evidencia de un par no afecta a otro', async () => {
    compareBenchmarksEvaluada.mockResolvedValue(confirmacion('a', 'b'));
    saveComparisonEvaluada.mockResolvedValue(filaGuardada());
    const { result } = montarYComparar('a', 'b');
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    await waitFor(() => expect(loadComparisons).toHaveBeenCalledTimes(1));

    loadComparisons.mockResolvedValue([]);
    await guardarYEsperar(result);
    await waitFor(() => expect(result.current.isSaved).toBe(true));

    const { result: otro } = montarYComparar('c', 'd');
    await waitFor(() => expect(otro.current.comparison).not.toBeNull());
    expect(otro.current.isSaved).toBe(false);
    await act(async () => {
      await otro.current.save();
    });
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(2);
  });
});
