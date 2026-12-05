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

    // [C.1.D.2] Marcar no evalúa: la evaluación la pide «Comparar».
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    act(() => { expect(result.current.ejecutar()).toBe(true); });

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
    act(() => { result.current.ejecutar(); });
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
    act(() => { result.current.ejecutar(); });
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
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    // Una respuesta lenta para la nueva selección.
    let resolver: (v: ReturnType<typeof sobre>) => void = () => {};
    compareBenchmarkGroups.mockImplementationOnce(
      () => new Promise<ReturnType<typeof sobre>>((res) => { resolver = res; })
    );

    // [C.1.D.2] Cambiar la selección **no evalúa**: no sale ninguna petición nueva. El
    // resultado anterior deja de considerarse vigente (`hayResultadoVigente`) y la
    // siguiente evaluación la pide el usuario.
    act(() => result.current.alternar('p3', 'candidata'));
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
    expect(result.current.hayResultadoVigente).toBe(false);

    act(() => { result.current.ejecutar(); });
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
    act(() => { result.current.ejecutar(); });
    act(() => result.current.alternar('p3', 'candidata')); // B
    act(() => { result.current.ejecutar(); });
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
    act(() => { result.current.ejecutar(); });
    act(() => result.current.alternar('p3', 'candidata')); // B = (p1 | p2,p3)
    act(() => { result.current.ejecutar(); });
    act(() => result.current.quitar('p3')); // vuelve exactamente a A
    act(() => { result.current.ejecutar(); });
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
    act(() => { result.current.ejecutar(); });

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
    // [C.1.D.2 · D1] La selección **sigue viéndose**: una recarga pendiente no es evidencia
    // de que haya dejado de ser elegible. Antes desaparecía, y con ella el resultado.
    expect(result.current.seleccion).toEqual({ referencia: ['p1'], candidata: ['p2'] });
    // Pero no se puede iniciar nada mientras no haya identidad vigente: la seguridad manda.
    expect(result.current.puedeComparar).toBe(false);

    // Vuelve la identidad buena: la selección sigue donde estaba y vuelve a poder usarse.
    rerender({ ids: identidades(bs) });
    await waitFor(() =>
      expect(result.current.seleccion).toEqual({ referencia: ['p1'], candidata: ['p2'] })
    );
    expect(result.current.puedeComparar).toBe(true);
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
    act(() => { result.current.ejecutar(); });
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
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    act(() => result.current.limpiar());
    expect(result.current.seleccion.referencia).toEqual([]);
    expect(result.current.seleccion.candidata).toEqual([]);
    expect(result.current.estado.tipo).toBe('sin_seleccion');
  });
});

/**
 * [C.1.D.2] Regresión: la evaluación de grupos se disparaba sola.
 *
 * El `useEffect` evaluaba en cuanto había algo en los dos lados, y su clave incluía
 * **todo** el historial: guardar una grabación ajena a los grupos volvía a evaluar. Aquí se
 * fija que marcar no evalúa y que el historial no es un disparador.
 */
describe('C1D2: la comparación de grupos es una acción explícita', () => {
  it('marcar los dos lados no evalúa nada', async () => {
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    await Promise.resolve();

    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    expect(result.current.estado.tipo).toBe('sin_seleccion');
    // Pero sí se puede pedir.
    expect(result.current.puedeComparar).toBe(true);
  });

  it('un historial nuevo sin tocar la selección conserva el resultado válido', async () => {
    const inicial = historial();
    const { result, rerender } = renderHook(
      ({ bs }: { bs: Benchmark[] }) => useSeleccionDeGrupos(bs, identidades(bs)),
      { initialProps: { bs: inicial } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => {
      result.current.ejecutar();
    });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);

    // Llega una grabación nueva que no está en ningún grupo: no es un cambio de selección.
    const ampliado = [...inicial, bench('p4')];
    rerender({ bs: ampliado });
    await Promise.resolve();

    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
    expect(result.current.hayResultadoVigente).toBe(true);
  });

  it('ejecutar dos veces en el mismo tick envía una sola petición', () => {
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));

    let primera = false;
    let segunda = true;
    act(() => {
      primera = result.current.ejecutar();
      segunda = result.current.ejecutar();
    });

    expect(primera).toBe(true);
    expect(segunda).toBe(false);
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
  });

  it('no se ejecuta durante una recarga de identidades (sin acreditación vigente)', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    expect(result.current.puedeComparar).toBe(true);

    // Recarga: el mapa llega vacío, pero **no** es una pérdida confirmada.
    rerender({ ids: {} });
    expect(result.current.puedeComparar).toBe(false);

    let devuelto = true;
    act(() => {
      devuelto = result.current.ejecutar();
    });
    expect(devuelto).toBe(false);
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();

    // [C.1.D.2 · D1] Durante la recarga la selección **sigue viéndose**: un mapa vacío no
    // es una pérdida confirmada. Antes desaparecía de la vista, que era el defecto.
    expect(result.current.seleccion.referencia).toEqual(['p1']);
    expect(result.current.seleccion.candidata).toEqual(['p2']);

    // Al volver la acreditación se puede pedir sin volver a marcar nada.
    rerender({ ids: identidades(bs) });
    expect(result.current.seleccion.referencia).toEqual(['p1']);
    expect(result.current.seleccion.candidata).toEqual(['p2']);
    expect(result.current.puedeComparar).toBe(true);
  });

  it('limpiar tras un resultado deja de considerarlo vigente', async () => {
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => {
      result.current.ejecutar();
    });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    act(() => result.current.limpiar());
    expect(result.current.estado.tipo).toBe('sin_seleccion');
    expect(result.current.hayResultadoVigente).toBe(false);
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
  });
});

/**
 * [C.1.D.2 · D1] Recarga temporal de identidades.
 *
 * El defecto confirmado: la selección efectiva se derivaba de `disponibles`, que depende de
 * la acreditación **actual**. Al vaciarse el mapa durante una recarga desaparecía la
 * selección, cambiaba la clave de composición, se invalidaba la petición y se perdía un
 * resultado que seguía siendo válido. Además se presentaban descartes no confirmados.
 *
 * Separa lo que la prueba anterior mezclaba:
 *   1. selección del usuario,
 *   2. acreditación vigente,
 *   3. evaluación asociada a la selección.
 */
describe('C1D2-D1: recarga temporal no destruye selección ni resultado', () => {
  it('durante la recarga la selección efectiva se conserva', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    // Recarga: el mapa llega vacío.
    rerender({ ids: {} });

    // La selección **sigue viéndose**: no es una pérdida confirmada.
    expect(result.current.seleccion.referencia).toEqual(['p1']);
    expect(result.current.seleccion.candidata).toEqual(['p2']);
    // El resultado no se toca: su composición no ha cambiado.
    expect(result.current.estado.tipo).toBe('resultado');
    expect(result.current.hayResultadoVigente).toBe(true);
    // Pero no se puede iniciar nada nuevo sin acreditación.
    expect(result.current.puedeComparar).toBe(false);
  });

  it('durante la recarga no se presentan descartes no confirmados', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));

    rerender({ ids: {} });
    expect(result.current.descartados).toEqual([]);
  });

  it('pérdida definitiva confirmada: purga la selección y su resultado', async () => {
    const bs = historial();
    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    // Respuesta definitiva: p2 ya no es comparable.
    rerender({ ids: identidades(bs, ['p2']) });
    await waitFor(() => expect(result.current.seleccion.candidata).toEqual([]));

    expect(result.current.seleccion.referencia).toEqual(['p1']);
    expect(result.current.estado.tipo).not.toBe('resultado');
    expect(result.current.hayResultadoVigente).toBe(false);
  });

  it('un resultado recibido durante la recarga no autoriza acciones acreditadas', async () => {
    const bs = historial();
    let resolver: (v: ReturnType<typeof sobre>) => void = () => {};
    compareBenchmarkGroups.mockImplementation(
      () => new Promise<ReturnType<typeof sobre>>((res) => { resolver = res; })
    );

    const { result, rerender } = renderHook(
      ({ ids }: { ids: Record<string, unknown> }) => useSeleccionDeGrupos(bs, ids as never),
      { initialProps: { ids: identidades(bs) } }
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });

    // La identidad se vacía mientras la respuesta está en vuelo.
    rerender({ ids: {} });
    await act(async () => { resolver(sobre([fila()])); });

    // El resultado puede mostrarse (su composición no cambió), pero no autoriza nada que
    // exija acreditación vigente.
    expect(result.current.puedeComparar).toBe(false);
  });
});

/**
 * [C.1.D.2 · D2] El estado expuesto representa **solo** la selección vigente.
 *
 * El defecto: al cambiar la composición se invalidaba `peticion` pero `estado` podía seguir
 * siendo `resultado`. Las superficies pintan según `estado.tipo`, así que presentaban el
 * veredicto de una composición que ya no era la seleccionada.
 */
describe('C1D2-D2: una composición distinta no presenta el resultado anterior', () => {
  it('cambiar de composición oculta el resultado inmediatamente y no evalúa', async () => {
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    // Composición distinta y todavía acreditada.
    act(() => result.current.alternar('p3', 'candidata'));

    expect(result.current.estado.tipo).not.toBe('resultado');
    expect(result.current.hayResultadoVigente).toBe(false);
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
  });

  it('volver a la composición anterior no resucita su resultado invalidado', async () => {
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));

    act(() => result.current.alternar('p3', 'candidata')); // otra composición
    act(() => result.current.quitar('p3')); // vuelve exactamente a la anterior
    act(() => result.current.alternar('p2', 'candidata'));

    expect(result.current.estado.tipo).not.toBe('resultado');
    expect(result.current.hayResultadoVigente).toBe(false);
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
  });

  it('un rechazo anterior no se presenta con otra composición', async () => {
    compareBenchmarkGroups.mockRejectedValueOnce({
      tipo: 'identidad_incompatible',
      referencia: 'p1',
      candidata: 'p2',
      causa: 'appid_distinto',
    });
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('rechazada'));

    act(() => result.current.alternar('p3', 'candidata'));
    expect(result.current.estado.tipo).not.toBe('rechazada');
  });

  it('R6: el estado expuesto nunca es el de una composición anterior', async () => {
    const { result } = renderHook(() =>
      useSeleccionDeGrupos(historial(), identidades(historial()))
    );

    act(() => result.current.alternar('p1', 'referencia'));
    act(() => result.current.alternar('p2', 'candidata'));
    act(() => { result.current.ejecutar(); });
    await waitFor(() => expect(result.current.estado.tipo).toBe('resultado'));
    expect(result.current.hayResultadoVigente).toBe(true);

    // Cambio de composición: el resultado de (p1, p2) ya no corresponde a lo seleccionado.
    // La comprobación es **síncrona**, en el mismo acto que cambia la selección: no se
    // espera a que un efecto limpie nada.
    act(() => result.current.alternar('p3', 'referencia'));

    expect(result.current.estado.tipo).toBe('sin_seleccion');
    expect(result.current.hayResultadoVigente).toBe(false);
    // No se ha lanzado ninguna evaluación nueva: cambiar la selección no compara.
    expect(compareBenchmarkGroups).toHaveBeenCalledTimes(1);
  });
});
