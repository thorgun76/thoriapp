import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, renderHook, act, waitFor } from '@testing-library/react';
import type { Benchmark, GroupComparison, IdentidadParaFicha } from '../lib/types';

/**
 * Pruebas de `useSeleccionDeGrupos` [5.4.2.C].
 *
 * Lo que se fija aquí es lo que ninguna de las dos pantallas puede demostrar por sí sola:
 *
 *  - la selección es **explícita** (nada se reparte por mitades);
 *  - una grabación no puede estar en los dos grupos;
 *  - borrar una prueba seleccionada la saca de la selección;
 *  - sin selección válida **no se llama** al backend;
 *  - cambiar la selección, el juego o el historial invalida el resultado anterior;
 *  - una respuesta tardía se descarta, incluido A→B→A;
 *  - el error llega por **código**, no por texto.
 *
 * Todo con dobles de `api`: esto demuestra el contrato del hook, **no** que Rust resuelva
 * bien la identidad. Esa evidencia está en `pruebas_grupos_a` y `pruebas_grupos_b`.
 */

const compareBenchmarkGroups = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    compareBenchmarkGroups: (...a: unknown[]) => compareBenchmarkGroups(...a),
  },
}));

const { useSeleccionDeGrupos } = await import('./useSeleccionDeGrupos');

function bench(id: string): Benchmark {
  return { id, game_name: 'Palworld', appid: 1623730 } as Benchmark;
}

/** Historial de tres pruebas, que es lo mínimo para tener dos grupos con sentido. */
function historial(): Benchmark[] {
  return [bench('p1'), bench('p2'), bench('p3')];
}

/**
 * Identidades como las resuelve Rust: todas comparables salvo las indicadas.
 *
 * El hook **no** deduce comparabilidad; sin este mapa nada se puede seleccionar, que es
 * justo lo que comprueban las regresiones de identidad pendiente.
 */
function identidades(
  bs: Benchmark[],
  noComparables: string[] = []
): Record<string, IdentidadParaFicha> {
  const fuera = new Set(noComparables);
  const m: Record<string, IdentidadParaFicha> = {};
  for (const b of bs) {
    const comparable = !fuera.has(b.id);
    m[b.id] = {
      pertenencia: comparable ? 'acreditada' : 'pendiente',
      se_muestra: true,
      comparable,
      aviso: comparable ? '' : 'Identidad pendiente de confirmar',
      explicacion: '',
    };
  }
  return m;
}

function fila(): GroupComparison {
  return {
    version_metodologia: 1,
    metric: 'avg_fps',
    veredicto: 'mejora',
    referencia: { presentadas: 1, validas: 1 },
    candidata: { presentadas: 1, validas: 1 },
    mediana_referencia: 60,
    mediana_candidata: 70,
    change_percent: 16.6,
    variacion: {
      margen_practico_percent: 3,
      incertidumbre_bootstrap_percent: null,
    },
  };
}

/**
 * El IPC devuelve el **sobre** `{ metricas, evaluacion }`: el estado global lo decide Rust
 * y el cliente no lo recompone. Aquí basta una evaluación mínima para el transporte.
 */
const sobre = (metricas: GroupComparison[], favor: 'candidata' | 'referencia' | null = null) => ({
  metricas,
  evaluacion: {
    version_metodologia: 1,
    estado: favor ? ('favorable' as const) : ('parcial' as const),
    codigo: favor ? 'favorable' : 'parcial',
    favor,
    concluyentes_a_favor: [],
    concluyentes_en_contra: [],
    sin_datos_suficientes: [],
    no_comparables: [],
    evaluadas: [],
    comparabilidad: 'compatible' as const,
    por_metrica: [],
  },
});

beforeEach(() => {
  compareBenchmarkGroups.mockReset();
  compareBenchmarkGroups.mockResolvedValue(sobre([fila()]));
});

afterEach(cleanup);

describe('useSeleccionDeGrupos', () => {
  it('no llama al backend mientras no haya selección en los dos grupos', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));
    expect(result.current.estado.tipo).toBe('sin_seleccion');
    expect(result.current.puedeComparar).toBe(false);

    // Solo un lado: sigue sin compararse.
    act(() => result.current.alternar('p1', 'referencia'));
    expect(result.current.puedeComparar).toBe(false);
    expect(result.current.estado.tipo).toBe('sin_seleccion');

    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('con una prueba por lado compara la selección, no el historial partido', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p3', 'candidata'));

    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));
    expect(compareBenchmarkGroups).toHaveBeenCalledWith(['p1'], ['p3']);
    // `p2` no entró en ningún grupo: no se reparte nada por mitades.
    expect(compareBenchmarkGroups).not.toHaveBeenCalledWith(
      expect.arrayContaining(['p2']),
      expect.anything()
    );
  });

  it('una grabación no puede estar en los dos grupos a la vez', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p1', 'candidata'));

    // Marcarla en el otro lado la mueve: nunca queda duplicada.
    expect(result.current.seleccion.referencia).toEqual([]);
    expect(result.current.seleccion.candidata).toEqual(['p1']);
  });

  it('volver a pulsar el mismo lado la saca del grupo', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'referencia'));
    expect(result.current.seleccion.referencia).toEqual(['p1']);
    act(() => result.current.alternar('p1', 'referencia'));
    expect(result.current.seleccion.referencia).toEqual([]);
  });

  it('quitar la saca del grupo donde esté', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'candidata'));
    act(() => result.current.quitar('p1'));
    expect(result.current.seleccion.candidata).toEqual([]);
  });

  it('borrar una prueba seleccionada la saca y no se manda un id fantasma', async () => {
    const inicial = historial();
    const { result, rerender } = renderHook(
      ({ bs }: { bs: Benchmark[] }) => useSeleccionDeGrupos(bs, identidades(bs)),
      { initialProps: { bs: inicial } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    compareBenchmarkGroups.mockClear();
    // Se borra la candidata: el historial que llega ya no la tiene.
    rerender({ bs: [bench('p1'), bench('p3')] });

    expect(result.current.seleccion.candidata).toEqual([]);
    // Al quedarse un lado vacío, no se compara: no se envía `p2`.
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    expect(result.current.estado.tipo).toBe('sin_seleccion');
  });

  it('cambiar de juego cambia la selección efectiva y descarta el resultado', async () => {
    const { result, rerender } = renderHook(
      ({ bs }: { bs: Benchmark[] }) => useSeleccionDeGrupos(bs, identidades(bs)),
      { initialProps: { bs: historial() } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    compareBenchmarkGroups.mockClear();
    // Otro juego: ninguno de los ids anteriores existe en este historial.
    rerender({ bs: [bench('q1'), bench('q2')] });

    expect(result.current.seleccion.referencia).toEqual([]);
    expect(result.current.seleccion.candidata).toEqual([]);
    expect(result.current.estado.tipo).toBe('sin_seleccion');
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('cambiar la selección invalida el resultado anterior', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    // Una respuesta lenta para la nueva selección.
    let resolver: (v: ReturnType<typeof sobre>) => void = () => {};
    compareBenchmarkGroups.mockImplementationOnce(
      () => new Promise<ReturnType<typeof sobre>>((res) => { resolver = res; })
    );

    act(() => result.current.alternar('p3', 'candidata'));
    // Mientras no llega la nueva respuesta, no se sigue enseñando la anterior.
    expect(result.current.estado.tipo).toBe('comparando');

    await act(async () => { resolver(sobre([fila()])); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));
    expect(compareBenchmarkGroups).toHaveBeenLastCalledWith(['p1'], ['p2', 'p3']);
  });

  it('una respuesta tardía de otra selección se descarta (A→B→A)', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    const pendientes: Array<(v: ReturnType<typeof sobre>) => void> = [];
    compareBenchmarkGroups.mockImplementation(
      () => new Promise<ReturnType<typeof sobre>>((res) => { pendientes.push(res); })
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata')); // A
    act(() => result.current.alternar('p3', 'candidata')); // B
    await waitFor(() => expect(pendientes.length).toBeGreaterThanOrEqual(2));

    const marcaA = fila();
    marcaA.change_percent = 111;
    // Llega **después** la respuesta de A, cuando la selección vigente es B.
    await act(async () => { pendientes[0](sobre([marcaA])); });

    // La obsoleta **no** se pinta: el estado sigue siendo «comparando».
    expect(result.current.estado.tipo).toBe('comparando');

    const marcaB = fila();
    marcaB.change_percent = 222;
    await act(async () => { pendientes[1](sobre([marcaB])); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    const final = result.current.estado;
    if (final.tipo !== 'resultado') throw new Error('se esperaba un resultado');
    expect(final.filas[0].change_percent).toBe(222);
  });

  /**
   * Regresión de la protección A→B→A.
   *
   * La versión anterior comparaba **claves**: si la selección vuelve a ser la misma, la
   * clave de la primera y de la tercera solicitud coinciden y una respuesta tardía de la
   * primera pasaba el filtro. Esta prueba es la que lo detecta: pide A, pide B y vuelve a
   * pedir A, responde primero la A vigente y después, tarde, la A original.
   */
  it('una respuesta de una generación anterior no pisa el resultado de la misma selección', async () => {
    const pendientes: Array<[string[], string[], (v: ReturnType<typeof sobre>) => void]> = [];
    compareBenchmarkGroups.mockImplementation((a: string[], b: string[]) =>
      new Promise<ReturnType<typeof sobre>>((res) => {
        pendientes.push([a, b, res]);
      })
    );

    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata')); // A = (p1 | p2)
    act(() => result.current.alternar('p3', 'candidata')); // B = (p1 | p2,p3)
    act(() => result.current.quitar('p3')); // vuelve exactamente a A
    await waitFor(() => expect(pendientes.length).toBe(3));

    // La primera y la tercera solicitud llevan la **misma** selección (se compara el
    // par completo: la referencia es `p1` en las tres y no distingue nada).
    expect([pendientes[0][0], pendientes[0][1]]).toEqual([
      pendientes[2][0],
      pendientes[2][1],
    ]);
    expect(pendientes[1][1]).not.toEqual(pendientes[0][1]);

    // Responde la A vigente.
    const marcaBuena = fila();
    marcaBuena.change_percent = 222;
    await act(async () => { pendientes[2][2](sobre([marcaBuena])); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    // Y ahora, tarde, la A de la primera generación.
    const marcaVieja = fila();
    marcaVieja.change_percent = 111;
    await act(async () => { pendientes[0][2](sobre([marcaVieja])); });

    const final = result.current.estado;
    if (final.tipo !== 'resultado') throw new Error('se esperaba un resultado');
    expect(final.filas[0].change_percent).toBe(222);
  });

  it('el rechazo del backend se expone por código, no por texto', async () => {
    compareBenchmarkGroups.mockRejectedValueOnce({
      tipo: 'identidad_incompatible',
      referencia: 'p1',
      candidata: 'p2',
      causa: 'appid_distinto',
    });

    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));
    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));

    await waitFor(() => expect(result.current.estado.tipo).toBe('rechazada'));
    expect(result.current.estado.tipo === 'rechazada' && result.current.estado.falla.tipo).toBe(
      'identidad_incompatible'
    );
  });

  it('no se puede seleccionar una grabación pendiente', () => {
    const bs = historial();
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(bs, identidades(bs, ['p1']))
    );

    // Alternar no debe dejar entrar un id no autorizado, ni siquiera en el estado interno.
    act(() => result.current.alternar('p1', 'referencia'));
    expect(result.current.seleccion.referencia).toEqual([]);
    expect(result.current.puedeComparar).toBe(false);
  });

  it('no se selecciona nada si las identidades todavía no han llegado', () => {
    const bs = historial();
    const { result } = renderHook(() => useSeleccionDeGrupos(bs, {}));

    act(() => result.current.alternar('p1', 'referencia'));
    // Ausencia de dato no es autorización.
    expect(result.current.seleccion.referencia).toEqual([]);
  });

  it('perder la comparabilidad saca la grabación y no vuelve sola al recuperarla', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    expect(result.current.seleccion.referencia).toEqual(['p1']);

    // Pierde la comparabilidad: sale de la selección.
    rerender({ ids: identidades(bs, ['p1']) });
    await waitFor(() => expect(result.current.seleccion.referencia).toEqual([]));

    // Y al recuperarla NO reaparece marcada: el usuario no lo ha pedido.
    rerender({ ids: identidades(bs) });
    await waitFor(() => expect(result.current.seleccion.referencia).toEqual([]));
  });

  it('una recarga temporal de identidades no borra una selección válida', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));

    // Mapa vacío = consulta en curso, no un veredicto: no se purga.
    rerender({ ids: {} });
    expect(result.current.seleccion).toEqual({ referencia: [], candidata: [] });
    // Aunque no se compara mientras no haya identidad vigente: la seguridad manda.
    expect(result.current.puedeComparar).toBe(false);

    // Vuelve la identidad buena: la selección sigue donde estaba.
    rerender({ ids: identidades(bs) });
    await waitFor(() =>
      expect(result.current.seleccion).toEqual({ referencia: ['p1'], candidata: ['p2'] })
    );
  });

  it('un id eliminado no reaparece seleccionado si vuelve al historial', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ lista }: { lista: Benchmark[] }) =>
        useSeleccionDeGrupos(lista, identidades(lista)),
      { initialProps: { lista: bs } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));

    // Se borra p1 del historial.
    rerender({ lista: bs.filter((b) => b.id !== 'p1') });
    await waitFor(() => expect(result.current.seleccion.referencia).toEqual([]));

    // Vuelve a aparecer: no se re-marca solo.
    rerender({ lista: bs });
    await waitFor(() => expect(result.current.seleccion.referencia).toEqual([]));
  });

  it('una respuesta asíncrona obsoleta no resucita una selección retirada', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    rerender({ ids: identidades(bs, ['p1']) });
    await waitFor(() => expect(result.current.seleccion.referencia).toEqual([]));

    // La respuesta de la comparación anterior llegaba tarde; su clave ya no es la vigente.
    expect(result.current.estado.tipo).not.toBe('resultado');
  });

  it('limpiar deja la selección vacía y sin resultado', async () => {
    const { result } = renderHook(() => useSeleccionDeGrupos(historial(), identidades(historial())));

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    act(() => result.current.limpiar());
    expect(result.current.seleccion.referencia).toEqual([]);
    expect(result.current.seleccion.candidata).toEqual([]);
    expect(result.current.estado.tipo).toBe('sin_seleccion');
  });
});
