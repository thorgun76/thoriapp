import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, renderHook, waitFor, act } from '@testing-library/react';

/**
 * Motor de mentira: imita el contrato de la IPC, no sus reglas.
 *
 * Reconoce `AMD_VULKAN_ICD=RADV`, `game-performance` y `mangohud` como ajustes (índices 0,
 * 1 y 2) para poder probar la orquestación: acumulación de peticiones, orden de respuestas,
 * conservación del último estado bueno. Las reglas de verdad se prueban en Rust.
 */
const ANALIZAR = vi.fn();
const ESTADOS = vi.fn();
const CAMBIOS = vi.fn();
const SERIALIZAR = vi.fn();
const QUITAR = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    analyzeLaunchCommand: (...a: unknown[]) => ANALIZAR(...a),
    launchCommandStates: (...a: unknown[]) => ESTADOS(...a),
    launchCommandChanges: (...a: unknown[]) => CAMBIOS(...a),
    serializeLaunchCommand: (...a: unknown[]) => SERIALIZAR(...a),
    launchCommandRemoveSegment: (...a: unknown[]) => QUITAR(...a),
  },
}));

import { usarComando, activosDe, esAccionable } from './useComando';
import { estaEncendido as estaActivo } from '../lib/motorComando';

/** Los tres ajustes que el motor de mentira reconoce. */
const VALORES = ['AMD_VULKAN_ICD=RADV', 'game-performance', 'mangohud'];

/** Estado del ajuste `i` según si su valor aparece en el texto. */
function estadosDe(texto: string) {
  return VALORES.map((valor, indice) => ({
    indice,
    valor,
    kind: valor.includes('=') ? 'env' : 'arg',
    estado: texto.includes(valor) ? 'activo' : 'inactivo',
    ...(texto.includes(valor) ? { span: { inicio: 0, fin: valor.length } } : {}),
  }));
}

/** Análisis de mentira con la forma que espera TS. */
function analisisDe(texto: string) {
  return {
    original: texto,
    segmentos: [],
    avisos: [],
    editable: true,
    reconocidos: 0,
    conservados: 0,
    sintaxis_valida: true,
    motivo_sintaxis: null,
  };
}

/** Serializa de verdad: quita los valores ausentes y pone los presentes delante. */
function serializarDe(texto: string, cambios: { indice: number; activo: boolean }[]) {
  let piezas = texto.replace('%command%', '').trim().split(/\s+/).filter(Boolean);
  for (const c of cambios) {
    const valor = VALORES[c.indice];
    piezas = piezas.filter((p) => p !== valor);
    if (c.activo) piezas.unshift(valor);
  }
  // El orden canónico del motor: env, wrappers, args.
  piezas.sort((a, b) => VALORES.indexOf(a) - VALORES.indexOf(b));
  return piezas.length ? `${piezas.join(' ')} %command%` : '%command%';
}

const PARAMS = VALORES.map((value, i) => ({
  kind: i === 0 ? 'env' : 'wrapper',
  value,
  title: value,
  why: '',
  impact: 'high',
  requires: [],
  default_on: false,
  evidence: 'test',
  proton_only: false,
}));

beforeEach(() => {
  ANALIZAR.mockReset();
  ESTADOS.mockReset();
  CAMBIOS.mockReset();
  SERIALIZAR.mockReset();
  QUITAR.mockReset();

  ANALIZAR.mockImplementation((texto: string) => Promise.resolve(analisisDe(texto)));
  ESTADOS.mockImplementation((a: { original: string }) =>
    Promise.resolve(estadosDe(a.original)),
  );
  // Firma real: (analisis, appid, activos, extras). El appid y los extras son los del
  // análisis, para que Rust construya el mismo catálogo; aquí no hacen falta.
  CAMBIOS.mockImplementation(
    (a: { original: string }, _appid: number, activos: number[]) =>
      Promise.resolve(
        VALORES.map((_valor, indice) => ({ indice, activo: activos.includes(indice) })).filter(
          ({ indice, activo }) => estadosDe(a.original)[indice].estado !== (activo ? 'activo' : 'inactivo'),
        ),
      ),
  );
  SERIALIZAR.mockImplementation(
    (
      a: { original: string },
      _appid: number,
      cambios: { indice: number; activo: boolean }[],
    ) =>
      Promise.resolve({ comando: serializarDe(a.original, cambios), aplicado: true, error: null }),
  );
});

afterEach(cleanup);

const IMPORTADO = 'AMD_VULKAN_ICD=RADV game-performance mangohud %command%';

/** Monta el hook ya cargado con un comando de partida. */
async function montar(comandoInicial = IMPORTADO) {
  const r = renderHook(() =>
    usarComando(730, PARAMS as never, comandoInicial, true),
  );
  await waitFor(() => expect(r.result.current.revision.analisis).not.toBeNull());
  return r;
}

describe('importar y seguir editando', () => {
  it('importar deja los ajustes reconocidos editables, sin modo manual', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    // Los tres ajustes del comando quedan activos y accionables.
    expect(activosDe(result.current.revision.estados)).toEqual([0, 1, 2]);
    for (const e of result.current.revision.estados) {
      expect(esAccionable(e)).toBe(true);
    }
    // Y el comando mostrado es el importado, byte a byte.
    expect(result.current.comando).toBe(IMPORTADO);
  });

  it('el original importado se conserva aunque se cambien ajustes', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    await act(async () => {
      result.current.fijarAjuste(2, false); // quitar mangohud
    });
    await waitFor(() => expect(result.current.comando).toBe('AMD_VULKAN_ICD=RADV game-performance %command%'));

    // El original sigue intacto: es contra lo que se mide qué cambió el usuario.
    expect(result.current.originalImportado).toBe(IMPORTADO);
  });

  it('desactivar y volver a activar deja el comando como estaba', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    await act(async () => {
      result.current.fijarAjuste(2, false);
    });
    await waitFor(() => expect(result.current.comando).not.toBe(IMPORTADO));

    await act(async () => {
      result.current.fijarAjuste(2, true);
    });
    await waitFor(() => expect(activosDe(result.current.revision.estados)).toContain(2));
    // Los tres vuelven a estar, sin duplicados.
    expect(result.current.comando.match(/mangohud/g)).toHaveLength(1);
  });

  it('restaurar devuelve exactamente el texto importado y sus estados', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    // Se estropea: se quitan dos ajustes.
    await act(async () => {
      result.current.fijarAjuste(0, false);
      result.current.fijarAjuste(1, false);
    });
    await waitFor(() => expect(result.current.comando).not.toBe(IMPORTADO));

    await act(async () => {
      await result.current.restaurarImportado();
    });

    expect(result.current.comando).toBe(IMPORTADO);
    expect(activosDe(result.current.revision.estados)).toEqual([0, 1, 2]);
    expect(result.current.revision.procedencia).toBe('original_restaurado');
  });
});

describe('cargar un perfil', () => {
  it('adopta el comando del perfil y lo dice en la procedencia', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    let confirmado: string | null = null;
    await act(async () => {
      confirmado = await result.current.cargarPerfil('DXVK_HUD=fps %command%');
    });

    expect(confirmado).toBe('DXVK_HUD=fps %command%');
    expect(result.current.comando).toBe('DXVK_HUD=fps %command%');
    expect(result.current.revision.procedencia).toBe('perfil');
  });

  it('NO pisa la instantánea original importada', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });
    await act(async () => {
      await result.current.cargarPerfil('DXVK_HUD=fps %command%');
    });

    // Cargar un perfil no es importar de Steam: «Restaurar el comando importado» tiene
    // que devolver lo que trajo Steam, no el perfil.
    expect(result.current.originalImportado).toBe(IMPORTADO);
  });

  it('si el motor falla no cambia nada y devuelve null', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });
    const antes = result.current.comando;

    // El análisis del perfil falla: es el primer paso de la carga.
    ANALIZAR.mockRejectedValueOnce(new Error('el motor no puede analizar esto'));
    let confirmado: string | null = 'sin tocar';
    await act(async () => {
      confirmado = await result.current.cargarPerfil('DXVK_HUD=fps %command%');
    });

    // Atomicidad: ni comando, ni procedencia, ni original se mueven.
    expect(confirmado).toBeNull();
    expect(result.current.comando).toBe(antes);
    expect(result.current.revision.procedencia).toBe('importado');
    expect(result.current.originalImportado).toBe(IMPORTADO);
  });

  it('un texto vacío no se carga ni toca el comando actual', async () => {
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    let confirmado: string | null = 'sin tocar';
    await act(async () => {
      confirmado = await result.current.cargarPerfil('   ');
    });

    expect(confirmado).toBeNull();
    expect(result.current.comando).toBe(IMPORTADO);
  });
});

describe('cuándo está el motor en vuelo', () => {
  it('cargando sigue puesto durante el reanálisis posterior a aplicar', async () => {
    // Se apagaba justo después de serializar, antes del reanálisis. Durante ese tramo la
    // revisión vigente seguía siendo la anterior: quien leyera la configuración en ese
    // instante —una referencia, la instantánea de un guardado— tomaba un estado que el
    // motor todavía no había confirmado para el comando nuevo. La operación solo termina
    // cuando hay revisión que describe el comando actual.
    const { result } = await montar('%command%');

    // El reanálisis posterior a aplicar se queda colgado hasta que lo soltemos.
    let soltarReanalisis: () => void = () => {};
    ANALIZAR.mockImplementationOnce(
      () =>
        new Promise((res) => {
          soltarReanalisis = () => res(analisisDe('mangohud %command%'));
        }),
    );
    ESTADOS.mockImplementationOnce((a: { original: string }) =>
      Promise.resolve(estadosDe(a.original)),
    );

    await act(async () => {
      result.current.fijarAjuste(2, true);
    });

    // La serialización ya terminó, pero el reanálisis no: sigue en vuelo.
    await waitFor(() => expect(ANALIZAR).toHaveBeenCalledTimes(2));
    expect(result.current.cargando).toBe(true);

    await act(async () => {
      soltarReanalisis();
    });

    await waitFor(() => expect(result.current.cargando).toBe(false));
    expect(result.current.comando).toBe('mangohud %command%');
  });

  it('cargando se apaga también cuando el motor no puede aplicar', async () => {
    const { result } = await montar('%command%');
    SERIALIZAR.mockImplementationOnce(() =>
      Promise.resolve({ comando: '', aplicado: false, error: 'no se puede' }),
    );

    await act(async () => {
      result.current.fijarAjuste(1, true);
    });

    await waitFor(() => expect(result.current.cargando).toBe(false));
    expect(result.current.fallo).not.toBeNull();
  });

  it('cargando se apaga cuando la serialización falla', async () => {
    const { result } = await montar('%command%');
    SERIALIZAR.mockImplementationOnce(() => Promise.reject(new Error('IPC roto')));

    await act(async () => {
      result.current.fijarAjuste(1, true);
    });

    await waitFor(() => expect(result.current.cargando).toBe(false));
    expect(result.current.fallo).not.toBeNull();
  });

  it('un ajuste pedido sigue pendiente hasta que el motor confirma', async () => {
    // `ajustesPendientes` no es lo mismo que `cargando`: es lo que se ha pedido y aún no
    // se ha confirmado. Sirve para no comparar contra un estado a medias.
    const { result } = await montar('%command%');

    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      (a: { original: string }, _appid: number, c: { indice: number; activo: boolean }[]) =>
        new Promise((res) => {
          soltar = () => res({ comando: serializarDe(a.original, c), aplicado: true, error: null });
        }),
    );

    await act(async () => {
      result.current.fijarAjuste(0, true);
    });

    expect(result.current.ajustesPendientes).not.toBeNull();

    await act(async () => {
      soltar(null);
    });

    await waitFor(() => expect(result.current.ajustesPendientes).toBeNull());
    expect(activosDe(result.current.revision.estados)).toEqual([0]);
  });
});

describe('varias pulsaciones seguidas', () => {
  it('tres toggles rápidos acaban todos aplicados', async () => {
    // Sin acumulación, cada toggle se calculaba sobre el mismo comando viejo y el último
    // pisaba a los anteriores.
    const { result } = await montar('%command%');

    await act(async () => {
      result.current.fijarAjuste(0, true);
      result.current.fijarAjuste(1, true);
      result.current.fijarAjuste(2, true);
    });

    await waitFor(() => expect(activosDe(result.current.revision.estados)).toEqual([0, 1, 2]));
    expect(result.current.comando).toBe(IMPORTADO);
  });

  it('activar y desactivar repetidamente el mismo ajuste termina en el último estado', async () => {
    const { result } = await montar('%command%');

    for (const activo of [true, false, true, false]) {
      await act(async () => {
        result.current.fijarAjuste(2, activo);
      });
      await waitFor(() => expect(estaActivo(result.current.revision.estados[2])).toBe(activo));
    }
    expect(result.current.comando).not.toContain('mangohud');
  });

  it('con una petición en vuelo, el cambio siguiente se aplica después y no se pierde', async () => {
    const { result } = await montar('%command%');

    // La primera serialización se queda colgada hasta que la soltemos.
    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      (a: { original: string }, _appid: number, c: { indice: number; activo: boolean }[]) =>
        new Promise((res) => {
          soltar = () => res({ comando: serializarDe(a.original, c), aplicado: true, error: null });
        }),
    );

    await act(async () => {
      result.current.fijarAjuste(0, true);
    });
    await act(async () => {
      result.current.fijarAjuste(1, true);
    });

    await act(async () => {
      soltar(null);
    });

    // Las dos acaban dentro: no se ha perdido la segunda por llegar mientras la primera.
    await waitFor(() => expect(activosDe(result.current.revision.estados)).toEqual([0, 1]));
  });
});

describe('los fallos no destruyen el estado', () => {
  it('un error del motor conserva el último comando confirmado', async () => {
    const { result } = await montar(IMPORTADO);
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });
    const antes = result.current.comando;

    SERIALIZAR.mockResolvedValueOnce({
      comando: antes,
      aplicado: false,
      error: { tipo: 'texto_no_coincide', segmento: 0, esperado: 'a', recibido: 'b' },
    });

    await act(async () => {
      result.current.fijarAjuste(2, false);
    });

    await waitFor(() => expect(result.current.fallo).not.toBeNull());
    // El comando no cambió: se sigue viendo lo último bueno.
    expect(result.current.comando).toBe(antes);
    // Y la explicación es concreta, no un «error» genérico.
    expect(result.current.fallo?.detalle).toMatch(/vuelve a intentarlo|no encaja/i);
  });

  it('un fallo de análisis al importar no borra lo que había', async () => {
    const { result } = await montar(IMPORTADO);
    ANALIZAR.mockRejectedValueOnce(new Error('comando demasiado largo'));

    await act(async () => {
      await result.current.importar('x'.repeat(10));
    });

    expect(result.current.comando).toBe(IMPORTADO);
    expect(result.current.fallo?.mensaje).toBe('comando demasiado largo');
  });
});

describe('restablecer y copiar no se mezclan con una actualización en curso', () => {
  it('restaurar mientras hay una modificación pendiente termina en el original', async () => {
    // El usuario pulsa un toggle y, sin esperar, «Restaurar comando original». La petición
    // del toggle puede volver después: no puede dejar el comando a medias.
    const { result } = await montar();
    await act(async () => {
      await result.current.importar(IMPORTADO);
    });

    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      (a: { original: string }, _appid: number, c: { indice: number; activo: boolean }[]) =>
        new Promise((res) => {
          soltar = () => res({ comando: serializarDe(a.original, c), aplicado: true, error: null });
        }),
    );

    await act(async () => {
      result.current.fijarAjuste(2, false);
    });
    // Y ahora restaurar, sin soltar la anterior.
    await act(async () => {
      await result.current.restaurarImportado();
    });

    await act(async () => {
      soltar(null);
    });

    // Pase lo que pase con la petición vieja, el comando es el importado.
    await waitFor(() => expect(result.current.comando).toBe(IMPORTADO));
  });

  it('copiar durante una actualización devuelve el último confirmado, no el pedido', async () => {
    // Si `comando` cambiara al pedir el cambio, se copiaría algo que el motor podría
    // rechazar y el usuario pegaría en Steam un comando que no existe.
    const { result } = await montar('%command%');

    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      () => new Promise((res) => { soltar = res; }),
    );
    await act(async () => {
      result.current.fijarAjuste(2, true);
    });

    // Todavía sin confirmar: el comando sigue siendo el de antes.
    expect(result.current.comando).toBe('%command%');

    await act(async () => {
      soltar({ comando: 'mangohud %command%', aplicado: true, error: null });
    });
    await waitFor(() => expect(result.current.comando).toBe('mangohud %command%'));
  });

  it('importar otro comando durante una modificación pendiente gana el importado', async () => {
    const { result } = await montar('%command%');

    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      () => new Promise((res) => { soltar = res; }),
    );
    await act(async () => {
      result.current.fijarAjuste(2, true);
    });

    await act(async () => {
      await result.current.importar(IMPORTADO);
    });
    await act(async () => {
      soltar({ comando: 'mangohud %command%', aplicado: true, error: null });
    });

    await waitFor(() => expect(result.current.comando).toBe(IMPORTADO));
    expect(result.current.originalImportado).toBe(IMPORTADO);
  });
});

describe('cambiar de juego', () => {
  it('deja de aplicar respuestas del juego anterior', async () => {
    const r = renderHook(({ appid }) => usarComando(appid, PARAMS as never, IMPORTADO, true), {
      initialProps: { appid: 730 },
    });
    await waitFor(() => expect(r.result.current.revision.analisis).not.toBeNull());

    // Petición del juego 730 que se queda en vuelo.
    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      () => new Promise((res) => { soltar = res; }),
    );
    await act(async () => {
      r.result.current.fijarAjuste(2, false);
    });

    // Se cambia de juego antes de que vuelva.
    r.rerender({ appid: 570 });
    await waitFor(() => expect(r.result.current.revision.analisis).not.toBeNull());

    // Llega la respuesta vieja: no puede tocar el estado del juego nuevo.
    await act(async () => {
      soltar({ comando: '%command%', aplicado: true, error: null });
    });
    expect(r.result.current.comando).toBe(IMPORTADO);
  });
});

/**
 * Finalización y vigencia de las operaciones del motor (F05, F06).
 *
 * Lo que se prueba aquí es que ninguna respuesta —fallo o éxito— deja una operación colgada
 * ni se confunde con la de una operación anterior.
 */
describe('finalización de operaciones', () => {
  it('un fallo de launchCommandStates no deja la operación bloqueada', async () => {
    // Antes `launchCommandStates` se pedía fuera del `try`: su rechazo escapaba sin pasar
    // por el manejo de errores y `cargando` se quedaba encendido para siempre.
    const r = await montar('%command%');
    ESTADOS.mockImplementationOnce(() => Promise.reject(new Error('IPC caído')));

    await act(async () => {
      r.result.current.fijarAjuste(1, true);
    });

    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    expect(r.result.current.fallo).not.toBeNull();
    // La revisión anterior sigue en pie: un fallo no borra el trabajo.
    expect(r.result.current.revision.analisis).not.toBeNull();
  });

  it('un fallo de carga inicial tampoco deja el motor en vuelo', async () => {
    ESTADOS.mockImplementationOnce(() => Promise.reject(new Error('IPC caído')));
    const r = renderHook(() => usarComando(730, PARAMS as never, '%command%', true));

    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    expect(r.result.current.fallo).not.toBeNull();
  });

  it('una respuesta automática tardía no pisa una edición ya adoptada', async () => {
    const r = await montar('%command%');

    // El usuario edita y el motor confirma el ajuste.
    await act(async () => {
      r.result.current.fijarAjuste(2, true);
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));

    // La carga inicial ya había abierto su propia petición; queda superada por la edición,
    // así que al resolverse no puede devolver la vista al comando anterior.
    await act(async () => {
      await Promise.resolve();
    });
    expect(r.result.current.comando).toBe('mangohud %command%');
  });

  it('cargar un perfil fallido no se confunde con un perfil confirmado antes', async () => {
    const r = await montar('%command%');

    // Primero se carga un perfil correctamente: su procedencia es 'perfil'.
    await act(async () => {
      const ok = await r.result.current.cargarPerfil('mangohud %command%');
      expect(ok).toBe('mangohud %command%');
    });

    // Después, un perfil que el motor no puede analizar. Antes se leía la última revisión
    // confirmada del hook, que seguía siendo la del perfil anterior y **también** tenía
    // procedencia 'perfil': el fallo se devolvía como si este perfil se hubiera cargado.
    ANALIZAR.mockImplementationOnce(() => Promise.reject(new Error('comando inválido')));
    await act(async () => {
      const resultado = await r.result.current.cargarPerfil('game-performance %command%');
      expect(resultado).toBeNull();
    });

    await waitFor(() => expect(r.result.current.fallo).not.toBeNull());
    // Y la configuración vigente sigue siendo la del perfil que sí se cargó.
    expect(r.result.current.comando).toBe('mangohud %command%');
  });

  it('cargar un perfil confirma su propio comando y no otro', async () => {
    const r = await montar('%command%');
    // El motor de mentira no reescribe si no hay ajustes que cambiar, así que el texto que
    // confirma es el de entrada ya recortado. Lo que se comprueba es que `cargarPerfil`
    // devuelve **la confirmación de su propia operación** y su procedencia, no el comando
    // del perfil que se hubiera cargado antes.
    await act(async () => {
      const ok = await r.result.current.cargarPerfil('  game-performance %command%  ');
      expect(ok).toBe('game-performance %command%');
    });
    expect(r.result.current.revision.procedencia).toBe('perfil');
  });

  it('un ajuste pendiente no se interpreta como ausencia de trabajo', async () => {
    const r = await montar('%command%');
    let soltar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      (a: { original: string }, _appid: number, c: { indice: number; activo: boolean }[]) =>
        new Promise((res) => {
          soltar = () => res({ comando: serializarDe(a.original, c), aplicado: true, error: null });
        }),
    );

    await act(async () => {
      r.result.current.fijarAjuste(0, true);
    });

    // En vuelo: hay trabajo pedido y aún no confirmado.
    expect(r.result.current.ajustesPendientes).not.toBeNull();
    expect(r.result.current.cargando).toBe(true);

    await act(async () => {
      soltar(null);
    });
    await waitFor(() => expect(r.result.current.ajustesPendientes).toBeNull());
  });
});

/**
 * F05 y F06: la inicialización automática entra en la misma secuencia y ninguna
 * finalización —ni un fallo— deja el motor describiendo una operación que ya no es la suya.
 *
 * Todas usan **promesas controladas**: la respuesta no se resuelve hasta que el test lo
 * dice, así el orden de llegada es el del caso, no el del azar de los microtareas.
 */
describe('inicialización automática dentro de la secuencia (F05)', () => {
  it('una inicialización antigua que termina tarde no pisa una edición posterior', async () => {
    // El análisis inicial se queda en vuelo. El usuario, mientras tanto, edita y el motor
    // confirma su cambio. Cuando por fin llega la respuesta automática, describe el comando
    // de partida: aplicarla devolvería la vista atrás y se perdería la edición.
    // Se distingue por el **texto analizado**, no por el orden de las llamadas: la
    // automática analiza el comando de partida y la edición analiza el suyo.
    let soltarInicial: (v: unknown) => void = () => {};
    ANALIZAR.mockImplementation((texto: string) =>
      texto === '%command%'
        ? new Promise((res) => {
            soltarInicial = () => res(analisisDe(texto));
          })
        : Promise.resolve(analisisDe(texto)),
    );

    const r = renderHook(() => usarComando(730, PARAMS as never, '%command%', true));

    // El usuario edita antes de que llegue la carga automática.
    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));

    // Ahora sí llega la automática, ya superada.
    await act(async () => {
      soltarInicial(null);
    });

    // La edición sigue mandando: la automática no la ha pisado.
    expect(r.result.current.comando).toBe('mangohud %command%');
    expect(r.result.current.revision.procedencia).toBe('importado');
  });

  it('una inicialización antigua no publica su error sobre una edición posterior', async () => {
    // Mismo caso, pero la automática termina mal. Su error ya no describe nada: la
    // operación vigente es la edición, que terminó bien y sin fallo.
    let fallarInicial: (e: unknown) => void = () => {};
    ANALIZAR.mockImplementation((texto: string) =>
      texto === '%command%'
        ? new Promise((_res, rej) => {
            fallarInicial = (e) => rej(e);
          })
        : Promise.resolve(analisisDe(texto)),
    );

    const r = renderHook(() => usarComando(730, PARAMS as never, '%command%', true));

    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));

    await act(async () => {
      fallarInicial(new Error('IPC de la carga inicial caído'));
    });

    expect(r.result.current.comando).toBe('mangohud %command%');
    expect(r.result.current.fallo).toBeNull();
  });
});

describe('sustituciones desordenadas (F05)', () => {
  it('una sustitución antigua que termina tarde no pisa a la más reciente', async () => {
    // Importar A y, sin esperar, importar B. La respuesta de A puede llegar después que la
    // de B; si se aplicara, el usuario vería volver A.
    const r = await montar('%command%');

    let soltarA: (v: unknown) => void = () => {};
    let fallarA: (e: unknown) => void = () => {};
    ANALIZAR.mockImplementationOnce(
      (texto: string) =>
        new Promise((res, rej) => {
          soltarA = () => res(analisisDe(texto));
          fallarA = (e) => rej(e);
        }),
    );

    // A queda en vuelo: **no** se espera su promesa, porque no va a terminar hasta que la
    // soltemos. Se lanza sin `await` y se guarda para liquidarla al final.
    const aEnVuelo = r.result.current.importar('game-performance %command%');

    // Llega B y se confirma mientras A sigue en vuelo.
    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));

    // Ahora termina A, la antigua.
    await act(async () => {
      soltarA(null);
      await aEnVuelo;
    });

    // Gana la más reciente: la respuesta antigua no ha pisado nada.
    expect(r.result.current.comando).toBe('mangohud %command%');
    void fallarA;
  });

  it('una sustitución antigua que falla no publica su error sobre la más reciente', async () => {
    const r = await montar('%command%');

    let fallarA: (e: unknown) => void = () => {};
    ANALIZAR.mockImplementationOnce(
      () =>
        new Promise((_res, rej) => {
          fallarA = (e) => rej(e);
        }),
    );

    const aEnVuelo = r.result.current.importar('game-performance %command%');

    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });

    await act(async () => {
      fallarA(new Error('la vieja falló'));
      await aEnVuelo;
    });

    expect(r.result.current.comando).toBe('mangohud %command%');
    expect(r.result.current.fallo).toBeNull();
  });
});

describe('finalización que libera el estado pendiente (F06)', () => {
  it('una excepción libera el estado pendiente y deja el motor libre', async () => {
    // Un fallo del motor no puede dejar `cargando` encendido ni las marcas optimistas
    // puestas: sin esto el indicador giraba para siempre y el ajuste seguía «pedido».
    const r = await montar('%command%');
    SERIALIZAR.mockImplementationOnce(() => Promise.reject(new Error('IPC roto')));

    await act(async () => {
      r.result.current.fijarAjuste(1, true);
    });

    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    expect(r.result.current.fallo?.mensaje).toBe('IPC roto');
    // El estado optimista se ha soltado: no queda nada pedido sin confirmar.
    expect(r.result.current.ajustesPendientes).toBeNull();
    // Y la revisión anterior sobrevive: un fallo no borra el trabajo.
    expect(r.result.current.revision.analisis).not.toBeNull();
  });

  it('con una excepción, una edición posterior sigue pudiendo aplicarse', async () => {
    // Que se libere el estado no basta: el motor tiene que seguir aceptando trabajo.
    const r = await montar('%command%');
    SERIALIZAR.mockImplementationOnce(() => Promise.reject(new Error('IPC roto')));

    await act(async () => {
      r.result.current.fijarAjuste(1, true);
    });
    await waitFor(() => expect(r.result.current.cargando).toBe(false));

    await act(async () => {
      r.result.current.fijarAjuste(2, true);
    });

    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));
  });

  it('una operación obsoleta no limpia el estado pendiente de la vigente', async () => {
    // La operación vieja termina (con error) cuando ya hay otra más reciente en vuelo. No
    // puede apagar el «cargando» ni soltar los ajustes pendientes de la nueva: eso dejaría
    // al usuario viendo un motor libre mientras su edición sigue aplicándose.
    const r = await montar('%command%');

    // Primera operación: serialización controlada, terminará mal.
    let fallarVieja: (e: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      () =>
        new Promise((_res, rej) => {
          fallarVieja = (e) => rej(e);
        }),
    );
    await act(async () => {
      r.result.current.fijarAjuste(0, true);
    });

    // Segunda operación: sustitución que abre petición nueva y también queda en vuelo.
    let soltarNueva: (v: unknown) => void = () => {};
    ANALIZAR.mockImplementationOnce(
      (texto: string) =>
        new Promise((res) => {
          soltarNueva = () => res(analisisDe(texto));
        }),
    );
    const nuevaEnVuelo = act(async () => {
      await r.result.current.importar('mangohud %command%');
    });

    // La vieja falla ahora, con la nueva en marcha.
    await act(async () => {
      fallarVieja(new Error('la vieja falló'));
    });

    // La operación vigente sigue en vuelo: no se ha soltado su estado.
    expect(r.result.current.cargando).toBe(true);
    // Y su error no se ha publicado como si fuera de la nueva.
    expect(r.result.current.fallo).toBeNull();

    await act(async () => {
      soltarNueva(null);
    });
    await nuevaEnVuelo;
    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    expect(r.result.current.comando).toBe('mangohud %command%');
  });
});

/**
 * Correcciones finales de 6.5.A.1.b: propiedad del indicador de carga, liberación al fallar
 * el reanálisis y `quitarSegmento` dentro de la secuencia.
 *
 * Promesas controladas: la respuesta no se resuelve hasta que el test lo decide.
 */
describe('propiedad del indicador de carga (compartido)', () => {
  it('una sustitución pendiente mantiene cargando aunque termine una operación anterior', async () => {
    // La primera edición enciende el indicador y queda en vuelo. Luego se importa otro
    // comando: esa es la operación vigente y también mantiene el indicador. Cuando la
    // primera —ya superada— termina, **no** puede apagarlo: la importación sigue trabajando
    // y el usuario vería el motor libre cuando no lo está.
    const r = await montar('%command%');

    // La importación queda en vuelo: es la vigente.
    let soltarImportacion: (v: unknown) => void = () => {};
    ANALIZAR.mockImplementationOnce(
      (texto: string) =>
        new Promise((res) => {
          soltarImportacion = () => res(analisisDe(texto));
        }),
    );
    const importacion = r.result.current.importar('mangohud %command%');
    await waitFor(() => expect(r.result.current.cargando).toBe(true));

    // Una segunda sustitución adelanta a la importación y **sí** queda superada ella.
    // Su salida recorre la rama de «operación superada», que es la que no puede apagar el
    // indicador de la vigente.
    let soltarSegunda: (v: unknown) => void = () => {};
    ANALIZAR.mockImplementationOnce(
      (texto: string) =>
        new Promise((res) => {
          soltarSegunda = () => res(analisisDe(texto));
        }),
    );
    const segunda = r.result.current.importar('gamemode %command%');

    // La importación es ahora la antigua: termina sin ser la vigente.
    await act(async () => {
      soltarImportacion(null);
      await importacion;
    });

    // La segunda sigue en vuelo y el indicador **sigue encendido**: la antigua no lo apagó.
    expect(r.result.current.cargando).toBe(true);

    await act(async () => {
      soltarSegunda(null);
      await segunda;
    });
    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    expect(r.result.current.comando).toBe('gamemode %command%');
  });
});

describe('libertad de los ajustes pedidos al fallar', () => {
  it('un fallo de reanálisis libera los ajustes pendientes', async () => {
    // La serialización sale bien, pero el reanálisis del comando nuevo falla. La operación
    // ha terminado: los ajustes pedidos no se van a confirmar y no pueden quedarse puestos.
    const r = await montar('%command%');

    let soltarReanalisis: (v: unknown) => void = () => {};
    let fallarReanalisis: (e: unknown) => void = () => {};
    ANALIZAR.mockImplementationOnce(
      () =>
        new Promise((res, rej) => {
          soltarReanalisis = (v) => res(v);
          fallarReanalisis = (e) => rej(e);
        }),
    );

    await act(async () => {
      r.result.current.fijarAjuste(2, true);
    });

    expect(r.result.current.ajustesPendientes).not.toBeNull();

    await act(async () => {
      fallarReanalisis(new Error('reanálisis caído'));
    });

    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    // Lo pedido se ha soltado: no queda nada en vuelo ni marcas optimistas sin dueño.
    expect(r.result.current.ajustesPendientes).toBeNull();
    // El fallo se explica y la última revisión confirmada se conserva.
    expect(r.result.current.fallo?.mensaje).toBe('reanálisis caído');
    expect(r.result.current.revision.analisis).not.toBeNull();
    void soltarReanalisis;
  });
});

describe('quitar un segmento dentro de la secuencia', () => {
  it('quitar un segmento actualiza realmente el comando', async () => {
    // Antes el análisis devuelto se descartaba: el motor quitaba el argumento y la pantalla
    // seguía mostrando el comando viejo.
    const r = await montar(IMPORTADO);
    QUITAR.mockResolvedValueOnce({ comando: 'AMD_VULKAN_ICD=RADV mangohud %command%', aplicado: true, error: null });

    await act(async () => {
      await r.result.current.quitarSegmento(0);
    });

    await waitFor(() =>
      expect(r.result.current.comando).toBe('AMD_VULKAN_ICD=RADV mangohud %command%'),
    );
    expect(r.result.current.revision.procedencia).toBe('propuesta');
    expect(r.result.current.cargando).toBe(false);
  });

  it('una respuesta antigua de quitar no sobrescribe una edición posterior', async () => {
    // Quitar un segmento queda en vuelo; el usuario importa otro comando. Cuando llega la
    // respuesta vieja no puede tocar la revisión, ni el error, ni el indicador.
    const r = await montar(IMPORTADO);

    let soltarQuitar: (v: unknown) => void = () => {};
    QUITAR.mockImplementationOnce(
      () =>
        new Promise((res) => {
          soltarQuitar = () =>
            res({ comando: 'game-performance %command%', aplicado: true, error: null });
        }),
    );
    const quitando = r.result.current.quitarSegmento(0);

    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));

    await act(async () => {
      soltarQuitar(null);
      await quitando;
    });

    // La edición posterior sigue mandando: la respuesta vieja no ha tocado nada.
    expect(r.result.current.comando).toBe('mangohud %command%');
    expect(r.result.current.fallo).toBeNull();
    expect(r.result.current.cargando).toBe(false);
  });
});

describe('quitarSegmento frente a una aplicación en vuelo (F01/F06)', () => {
  it('si quitar un segmento supera una aplicación, no quedan ajustes pendientes', async () => {
    // La aplicación queda en vuelo con un ajuste pedido. Quitar un segmento la supera.
    // Su bucle ya terminó, así que nadie recogería lo pedido: se quedaba marcado para
    // siempre. La operación superada tiene que soltarlo al descubrir que no manda.
    const r = await montar(IMPORTADO);

    let soltarSerializar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementationOnce(
      () =>
        new Promise((res) => {
          soltarSerializar = () =>
            res({ comando: 'game-performance %command%', aplicado: true, error: null });
        }),
    );
    await act(async () => {
      r.result.current.fijarAjuste(1, true);
    });
    expect(r.result.current.ajustesPendientes).not.toBeNull();

    QUITAR.mockResolvedValueOnce({
      comando: 'AMD_VULKAN_ICD=RADV mangohud %command%',
      aplicado: true,
      error: null,
    });
    await act(async () => {
      await r.result.current.quitarSegmento(0);
    });
    await waitFor(() => expect(r.result.current.cargando).toBe(false));

    // La aplicación superada termina ahora.
    await act(async () => {
      soltarSerializar(null);
    });

    // Lo que importa: el ajuste que había pedido la operación superada ya no está. El
    // resultado vigente puede tener su propio conjunto (lo que describe el análisis de
    // `quitarSegmento`), pero no puede seguir arrastrando el pedido de la superada.
    expect(r.result.current.ajustesPendientes?.has(1)).not.toBe(true);
    expect(r.result.current.cargando).toBe(false);
    // Y no ha pisado lo que confirmó la operación vigente.
    expect(r.result.current.comando).toBe('AMD_VULKAN_ICD=RADV mangohud %command%');
  });
});

describe('F10 · una actualización del catálogo no borra la edición', () => {
  it('cambiar las recomendaciones por rerender conserva el comando editado', async () => {
    // El usuario edita: el motor confirma un comando distinto del de partida. Después llega
    // una lista de recomendaciones nueva, que obliga a reanalizar. Ese reanálisis no puede
    // volver a imponer `comandoInicial`: debe conservar el comando vigente, su procedencia y
    // el texto importado.
    const r = renderHook(
      ({ extras }: { extras: string[] }) =>
        usarComando(730, PARAMS as never, '%command%', true, extras),
      { initialProps: { extras: [] as string[] } },
    );
    await waitFor(() => expect(r.result.current.revision.analisis).not.toBeNull());
    expect(r.result.current.comando).toBe('%command%');

    // El usuario activa un ajuste y el motor confirma el comando reescrito.
    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));
    expect(r.result.current.revision.procedencia).toBe('importado');
    expect(r.result.current.revision.originalImportado).toBe('mangohud %command%');

    // Llega una recomendación nueva: el catálogo efectivo cambia y hay que reanalizar.
    await act(async () => {
      r.rerender({ extras: ['mangohud'] });
    });

    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    // El comando editado sigue ahí: la actualización no lo devolvió al de partida.
    expect(r.result.current.comando).toBe('mangohud %command%');
    expect(r.result.current.revision.procedencia).toBe('importado');
    expect(r.result.current.revision.originalImportado).toBe('mangohud %command%');
  });
});

describe('F11 · una respuesta obsoleta no borra una petición posterior', () => {
  it('la aplicación superada no limpia un ajuste pedido después', async () => {
    // La aplicación queda en vuelo. Quitar un segmento la supera y, al tomar el mando,
    // cancela lo pendiente. Después el usuario pide **otro** ajuste y luego termina la
    // aplicación superada: no puede borrar esa petición nueva, que es de otra operación.
    const r = await montar(IMPORTADO);

    let soltarSerializar: (v: unknown) => void = () => {};
    SERIALIZAR.mockImplementation(
      () =>
        new Promise((res) => {
          soltarSerializar = () =>
            res({ comando: 'game-performance %command%', aplicado: true, error: null });
        }),
    );
    await act(async () => {
      r.result.current.fijarAjuste(1, true);
    });

    QUITAR.mockResolvedValueOnce({
      comando: 'AMD_VULKAN_ICD=RADV mangohud %command%',
      aplicado: true,
      error: null,
    });
    await act(async () => {
      await r.result.current.quitarSegmento(0);
    });
    await waitFor(() => expect(r.result.current.cargando).toBe(false));

    // Petición posterior al mando de `quitarSegmento`.
    await act(async () => {
      r.result.current.fijarAjuste(2, true);
    });
    expect(r.result.current.ajustesPendientes).not.toBeNull();
    const pedidosDespues = r.result.current.ajustesPendientes;

    // Ahora termina la aplicación =superada=.
    await act(async () => {
      soltarSerializar(null);
    });

    // La petición posterior sigue viva: la obsoleta no la ha borrado.
    await waitFor(() => expect(r.result.current.ajustesPendientes).not.toBeNull());
    expect(r.result.current.ajustesPendientes).toEqual(pedidosDespues);
  });
});

describe('F12 · el reinicio por cambio de juego no hereda la revisión anterior', () => {
  it('al cambiar de appid se usa el comando inicial del juego nuevo', async () => {
    // Se abre un juego, se importa un comando distinto y se cambia de juego. El efecto de
    // inicialización distingue arranque de reanálisis por la última revisión confirmada: si
    // el reinicio no la borra, el juego nuevo se cree en «reanálisis» y conserva el comando
    // importado del anterior en lugar de analizar el suyo.
    const r = renderHook(
      ({ appid, inicial }: { appid: number; inicial: string }) =>
        usarComando(appid, PARAMS as never, inicial, true, []),
      { initialProps: { appid: 730, inicial: '%command%' } },
    );
    await waitFor(() => expect(r.result.current.comando).toBe('%command%'));

    await act(async () => {
      await r.result.current.importar('mangohud %command%');
    });
    await waitFor(() => expect(r.result.current.comando).toBe('mangohud %command%'));
    expect(r.result.current.revision.procedencia).toBe('importado');

    // Otro juego, con su propio comando de partida.
    await act(async () => {
      r.rerender({ appid: 570, inicial: 'DXVK_HUD=1 %command%' });
    });

    await waitFor(() => expect(r.result.current.cargando).toBe(false));
    // El juego nuevo usa **su** comando inicial, no el importado del anterior.
    expect(r.result.current.comando).toBe('DXVK_HUD=1 %command%');
    expect(r.result.current.revision.procedencia).toBe('inicial');
    expect(r.result.current.revision.originalImportado).toBeNull();
  });
});
