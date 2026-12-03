import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, renderHook, waitFor } from '@testing-library/react';
import type { FinishedLog, ResultadoDeGuardado } from '../lib/types';

const scanNewMangohudLogs = vi.fn();
const markLogsProcessed = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    scanNewMangohudLogs: (...args: unknown[]) => scanNewMangohudLogs(...args),
    markLogsProcessed: (...args: unknown[]) => markLogsProcessed(...args),
  },
}));

import { POLL_MS, MAX_INTENTOS, useLogWatcher } from './useLogWatcher';
import { registroDeMarcas } from './registroDeMarcas';

function log(path: string, program = 'Juego', timestamp = '2026-11-02_14-43-52'): FinishedLog {
  return { path, program, timestamp };
}

/**
 * Desenlaces tal como los devuelve Rust. Se construyen aquí con el estado mínimo que el
 * hook mira: no se inventan campos que el contrato no tenga.
 */
const guardada = { estado: 'guardada' } as unknown as ResultadoDeGuardado;
const duplicada = { estado: 'duplicada' } as unknown as ResultadoDeGuardado;
const fueraDeRetencion = { estado: 'fuera_de_retencion' } as unknown as ResultadoDeGuardado;

beforeEach(() => {
  // El marcado ya no lo hace el vigilante, sino el registro compartido: se limpia entre
  // pruebas para que las marcas pendientes de una no afecten a la siguiente.
  registroDeMarcas.reiniciar();
  scanNewMangohudLogs.mockReset();
  markLogsProcessed.mockReset();
  scanNewMangohudLogs.mockResolvedValue([]);
  markLogsProcessed.mockResolvedValue(undefined);
  vi.useFakeTimers({ shouldAdvanceTime: true });
});

afterEach(() => {
  vi.useRealTimers();
});

describe('useLogWatcher', () => {
  it('analiza una grabación nueva y la marca como conocida', async () => {
    const nueva = log('/home/u/goverlay/Juego_2026-11-02_14-43-52.csv');
    scanNewMangohudLogs.mockResolvedValue([nueva]);
    const process = vi.fn().mockResolvedValue(guardada);
    const onFound = vi.fn();

    const { result } = renderHook(() =>
      useLogWatcher({ folder: '/home/u/goverlay', process, onFound })
    );

    await waitFor(() => expect(process).toHaveBeenCalledWith(nueva, null));
    await waitFor(() => expect(onFound).toHaveBeenCalledWith(nueva, 'guardada'));
    // El vigilante **no** marca: el marcado lo hace `useBenchmarks` a través de
    // `registroDeMarcas`, único responsable para manual y automático (B2/B3). Aquí solo se
    // comprueba que, hecho el guardado, no queda ninguna marca pendiente.
    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    await waitFor(() => expect(result.current.lastFound).toEqual(nueva));
  });

  it('cuenta como recogida una duplicada y una fuera de retención', async () => {
    // C.1.D.1.B: son desenlaces terminales. No se escribió nada nuevo, pero tampoco hay
    // nada que reintentar: si no se marcasen, reaparecerían cada 5 s.
    const a = log('/x/a.csv', 'A');
    const b = log('/x/b.csv', 'B');
    scanNewMangohudLogs.mockResolvedValue([a, b]);
    const process = vi.fn().mockResolvedValueOnce(duplicada).mockResolvedValueOnce(fueraDeRetencion);
    const onFound = vi.fn();

    renderHook(() => useLogWatcher({ folder: '/x', process, onFound }));

    await waitFor(() => expect(onFound).toHaveBeenCalledTimes(2));
    expect(onFound).toHaveBeenCalledWith(a, 'duplicada');
    expect(onFound).toHaveBeenCalledWith(b, 'fuera_de_retencion');
  });

  it('no marca una grabación con fallo técnico', async () => {
    // `null` = no se sabe si quedó guardada. Marcarla la perdería para siempre.
    const nueva = log('/x/Juego_2026-11-02_14-43-52.csv');
    scanNewMangohudLogs.mockResolvedValue([nueva]);
    const process = vi.fn().mockResolvedValue(null);

    const { result } = renderHook(() => useLogWatcher({ folder: '/x', process }));

    await waitFor(() => expect(process).toHaveBeenCalled());
    expect(markLogsProcessed).not.toHaveBeenCalled();
    expect(result.current.lastFound).toBeNull();
  });

  it('sigue con las demás aunque una falle', async () => {
    const a = log('/x/a.csv', 'A');
    const b = log('/x/b.csv', 'B');
    scanNewMangohudLogs.mockResolvedValue([a, b]);
    const process = vi.fn().mockResolvedValueOnce(null).mockResolvedValueOnce(guardada);
    const onFound = vi.fn();

    const { result } = renderHook(() => useLogWatcher({ folder: '/x', process, onFound }));

    await waitFor(() => expect(process).toHaveBeenCalledTimes(2));
    // El fallo técnico de `a` no impide analizar `b`, y solo `b` (terminal) se anuncia.
    expect(onFound).toHaveBeenCalledTimes(1);
    expect(onFound).toHaveBeenCalledWith(b, 'guardada');
    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    expect(result.current.lastFound).toEqual(b);
  });

  it('sin carpeta no consulta nada', async () => {
    const process = vi.fn();
    renderHook(() => useLogWatcher({ folder: null, process }));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    });
    expect(scanNewMangohudLogs).not.toHaveBeenCalled();
    expect(process).not.toHaveBeenCalled();
  });

  it('desactivado no consulta nada aunque haya carpeta', async () => {
    const process = vi.fn();
    renderHook(() => useLogWatcher({ folder: '/x', process, enabled: false }));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    });
    expect(scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('vuelve a mirar cada pocos segundos', async () => {
    renderHook(() => useLogWatcher({ folder: '/x', process: async () => null }));
    await waitFor(() => expect(scanNewMangohudLogs).toHaveBeenCalledTimes(1));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS);
    });
    await waitFor(() => expect(scanNewMangohudLogs).toHaveBeenCalledTimes(2));
  });

  it('un error al leer la carpeta se cuenta, no rompe la pantalla', async () => {
    scanNewMangohudLogs.mockRejectedValue('no existe');
    const onError = vi.fn();
    renderHook(() => useLogWatcher({ folder: '/nada', process: async () => null, onError }));
    await waitFor(() => expect(onError).toHaveBeenCalled());
    expect(String(onError.mock.calls[0][0])).toContain('No se pudo revisar');
  });

  it('no se solapan dos pasadas si una tarda más que el intervalo', async () => {
    let resolve: (v: FinishedLog[]) => void = () => {};
    scanNewMangohudLogs.mockImplementation(
      () => new Promise<FinishedLog[]>((r) => { resolve = r; })
    );
    renderHook(() => useLogWatcher({ folder: '/x', process: async () => null }));

    await waitFor(() => expect(scanNewMangohudLogs).toHaveBeenCalledTimes(1));
    // Pasan tres intervalos mientras la primera sigue en marcha.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    });
    expect(scanNewMangohudLogs).toHaveBeenCalledTimes(1);
    await act(async () => {
      resolve([]);
    });
  });

  it('pasa la configuración del momento a cada grabación', async () => {
    const nueva = log('/x/a.csv');
    scanNewMangohudLogs.mockResolvedValue([nueva]);
    const setup = { command: 'mangohud %command%', at: '2026-11-02T14:43:52Z' };
    const captureSetup = vi.fn().mockReturnValue(setup);
    const process = vi.fn().mockResolvedValue(guardada);

    renderHook(() => useLogWatcher({ folder: '/x', process, captureSetup }));

    await waitFor(() => expect(process).toHaveBeenCalledWith(nueva, setup));
  });

  it('reintenta un fallo técnico y deja de intentarlo al agotar los intentos', async () => {
    // Un fallo transitorio puede resolverse solo, así que se reintenta; pero no para
    // siempre. Al agotar los intentos se avisa **una vez** y la grabación NO se marca.
    const nueva = log('/x/a.csv');
    scanNewMangohudLogs.mockResolvedValue([nueva]);
    const process = vi.fn().mockResolvedValue(null);
    const onError = vi.fn();

    renderHook(() => useLogWatcher({ folder: '/x', process, onError }));

    // Primer intento inmediato + los siguientes en cada sondeo.
    await waitFor(() => expect(process).toHaveBeenCalledTimes(1));
    for (let i = 1; i < MAX_INTENTOS; i++) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(POLL_MS);
      });
    }
    expect(process).toHaveBeenCalledTimes(MAX_INTENTOS);
    await waitFor(() => expect(onError).toHaveBeenCalledTimes(1));
    expect(onError.mock.calls[0][1]).toEqual({ definitivo: true });

    // Agotados: ni se reintenta ni se avisa otra vez, y sigue sin marcarse.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    });
    expect(process).toHaveBeenCalledTimes(MAX_INTENTOS);
    expect(onError).toHaveBeenCalledTimes(1);
    expect(markLogsProcessed).not.toHaveBeenCalled();
  });

  it('avisa de cada grabación que agota intentos, sin repetir', async () => {
    scanNewMangohudLogs.mockResolvedValue([log('/x/a.csv', 'A'), log('/x/b.csv', 'B')]);
    const onError = vi.fn();
    renderHook(() =>
      useLogWatcher({ folder: '/x', process: async () => null, onError })
    );

    for (let i = 1; i < MAX_INTENTOS; i++) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(POLL_MS);
      });
    }
    await waitFor(() => expect(onError).toHaveBeenCalledTimes(2));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    });
    expect(onError).toHaveBeenCalledTimes(2);
  });

  it('un fallo de la marca no convierte el guardado en fallido', async () => {
    // El historial ya confirmó la grabación. Que no se pueda apuntar la marca no la
    // desguardado: se reintenta la marca sin volver a analizar.
    const nueva = log('/x/a.csv');
    const onFound = vi.fn();
    // Rust sigue ofreciendo la grabación porque la marca nunca llega a escribirse.
    scanNewMangohudLogs.mockResolvedValue([nueva]);
    // La escritura del registro falla: es el caso real de B1, no una marca pendiente
    // colocada a mano. El fallo es del **registro**, no de la carpeta.
    markLogsProcessed.mockRejectedValue('registro: no se pudo escribir watch_state.json');

    const onSuspender = vi.fn();
    const processConMarca = vi.fn().mockResolvedValue(guardada);

    renderHook(() =>
      useLogWatcher({ folder: '/x', process: processConMarca, onFound, onSuspender })
    );

    // El desenlace terminal se anuncia igual: lo que falló fue recordarlo, no el guardado.
    await waitFor(() => expect(onFound).toHaveBeenCalledWith(nueva, 'guardada'));

    // Siguiente pasada: se reintenta **solo la marca**, sin volver a analizar. Se suspende
    // porque la marca sigue pendiente: sin registro no se puede acreditar qué está recogido.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS);
    });
    expect(processConMarca).toHaveBeenCalledTimes(1);
    expect(onSuspender).toHaveBeenCalled();
  });

  it('al cambiar de carpeta no se siguen las grabaciones de la anterior', async () => {
    // La lista se pidió para la carpeta A; si entretanto el usuario cambia a B, analizar
    // esas grabaciones las marcaría contra la referencia equivocada.
    const deA = log('/a/Juego_2026-11-02_14-43-52.csv');
    let resolver: (v: FinishedLog[]) => void = () => {};
    scanNewMangohudLogs.mockImplementationOnce(
      () => new Promise<FinishedLog[]>((r) => { resolver = r; })
    );
    const process = vi.fn().mockResolvedValue(guardada);

    const { rerender } = renderHook(
      ({ folder }) => useLogWatcher({ folder, process }),
      { initialProps: { folder: '/a' } }
    );

    await waitFor(() => expect(scanNewMangohudLogs).toHaveBeenCalledWith('/a'));
    rerender({ folder: '/b' });

    // Llega la respuesta de la carpeta vieja.
    await act(async () => {
      resolver([deA]);
    });
    expect(process).not.toHaveBeenCalledWith(deA, null);
  });

  it('checkNow fuerza una revisión inmediata', async () => {
    const { result } = renderHook(() =>
      useLogWatcher({ folder: '/x', process: async () => null })
    );
    await waitFor(() => expect(scanNewMangohudLogs).toHaveBeenCalledTimes(1));
    await act(async () => {
      await result.current.checkNow();
    });
    expect(scanNewMangohudLogs).toHaveBeenCalledTimes(2);
  });
});
