import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, renderHook, waitFor } from '@testing-library/react';
import type { FinishedLog, ResultadoDeGuardado } from '../lib/types';

/**
 * Regresiones **integradas** B1–B6.
 *
 * A diferencia de las pruebas unitarias de cada hook, aquí se ejercita el camino real:
 * el coordinador (`useRecogidaAutomatica`) sobre el vigilante real (`useLogWatcher`) y el
 * guardado real (`useBenchmarks`), con el IPC simulado. Lo que se comprueba es el
 * comportamiento de conjunto, que es donde estaban los defectos: cada pieza por separado
 * parecía correcta.
 */

const estadoRecogida = vi.fn();
const configurarRecogida = vi.fn();
const inicializarRecogida = vi.fn();
const scanNewMangohudLogs = vi.fn();
const markLogsProcessed = vi.fn();
const loadBenchmarks = vi.fn();
const analyzeMangohudLog = vi.fn();
const saveBenchmark = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    estadoRecogida: (...a: unknown[]) => estadoRecogida(...a),
    configurarRecogida: (...a: unknown[]) => configurarRecogida(...a),
    inicializarRecogida: (...a: unknown[]) => inicializarRecogida(...a),
    scanNewMangohudLogs: (...a: unknown[]) => scanNewMangohudLogs(...a),
    markLogsProcessed: (...a: unknown[]) => markLogsProcessed(...a),
    loadBenchmarks: (...a: unknown[]) => loadBenchmarks(...a),
    loadBenchmarksForGame: (...a: unknown[]) => loadBenchmarks(...a),
    analyzeMangohudLog: (...a: unknown[]) => analyzeMangohudLog(...a),
    saveBenchmark: (...a: unknown[]) => saveBenchmark(...a),
    fijarPistaDeJuego: vi.fn().mockResolvedValue(undefined),
    steamLaunchOptionsParaJuego: vi.fn().mockResolvedValue(null),
  },
}));

import { useRecogidaAutomatica } from './useRecogidaAutomatica';
import { useBenchmarks } from './useBenchmarks';
import { POLL_MS } from './useLogWatcher';
import { registroDeMarcas } from './registroDeMarcas';

const CARPETA = '/home/u/Games/goverlay';

function log(nombre: string, program = 'Palworld'): FinishedLog {
  return {
    path: `${CARPETA}/${program}_${nombre}.csv`,
    program,
    timestamp: nombre.replace('_', ' ').replace(/-(\d{2})-(\d{2})$/, ':$1:$2'),
  };
}

const duplicada = { estado: 'duplicada' } as unknown as ResultadoDeGuardado;

const estado = (parcial: Partial<Record<string, unknown>> = {}) => ({
  activo: true,
  decidido: true,
  referencia_vigente: true,
  suspendida: null,
  ...parcial,
});

/** Benchmark mínimo tal como lo devuelve Rust al analizar un CSV. */
function bench(timestamp = '2026-12-01 10:00:00') {
  return {
    id: 'b1',
    profile_id: '',
    game_name: 'Palworld',
    appid: 0,
    timestamp,
    duration_seconds: 30,
    avg_fps: 60,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 45,
    max_fps: 80,
    min_fps: 30,
    frame_time_avg: 16.6,
    frame_time_1_percent_low: 20,
    frame_time_0_1_percent_low: 22,
    gpu_load_avg: 90,
    cpu_load_avg: 40,
    gpu_temp_max: 70,
    cpu_temp_max: 65,
    gpu_clock_avg: 2000,
    cpu_clock_avg: 4000,
    vram_used_max: 6000,
    ram_used_max: 12000,
    process: 'Palworld',
    // Campos que el mensaje de un guardado confirmado lee de la grabación devuelta. Sin
    // ellos el mock sería incompleto y el flujo fallaría por una carencia del fixture, no
    // porque la app tenga un defecto.
    launch_command: '',
    expired: false,
  } as never;
}

/**
 * Coordinador real + guardado real, como en `App`.
 *
 * Se montan juntos a propósito: el defecto de B2/B3 era que cada uno marcaba por su lado.
 */
function montar() {
  const onNotify = vi.fn();

  const { result, rerender } = renderHook(
    ({ folder }: { folder: string | null }) => {
      const guardado = useBenchmarks({
        currentAppid: 0,
        currentGameName: 'Palworld',
        onNotify,
      });
      const recogida = useRecogidaAutomatica({
        folder,
        process: (l, setup) => guardado.analyze(l.path, '', 0, setup, 'automatica'),
        onNotify,
      });
      return { guardado, recogida };
    },
    { initialProps: { folder: CARPETA as string | null } }
  );

  return { result, rerender, onNotify };
}

/**
 * Igual que `montar`, pero con **dos** canales de aviso, como en `App`.
 *
 * `App` no comparte un solo `onNotify`: el guardado (`useBenchmarks`) habla a la interfaz y
 * el coordinador (`useRecogidaAutomatica`) tiene el suyo. Separarlos es lo que permite
 * atribuir cada aviso a su origen (C1) y comprobar que los fallos individuales de la
 * recogida automática no se anuncian por el canal del guardado.
 */
function montarConCanales(carpetaInicial: string | null = CARPETA) {
  const avisosGuardado = vi.fn();
  const avisosRecogida = vi.fn();

  const { result, rerender, unmount } = renderHook(
    ({ folder }: { folder: string | null }) => {
      const guardado = useBenchmarks({
        currentAppid: 0,
        currentGameName: 'Palworld',
        onNotify: avisosGuardado,
      });
      const recogida = useRecogidaAutomatica({
        folder,
        process: (l, setup) => guardado.analyze(l.path, '', 0, setup, 'automatica'),
        onNotify: avisosRecogida,
      });
      return { guardado, recogida };
    },
    { initialProps: { folder: carpetaInicial } }
  );

  return { result, rerender, unmount, avisosGuardado, avisosRecogida };
}

beforeEach(() => {
  vi.clearAllMocks();
  registroDeMarcas.reiniciar();
  localStorage.clear();
  // El sondeo va por temporizador: sin temporizadores falsos, avanzar `POLL_MS` no hace nada
  // y las pruebas mirarían una sola pasada. `shouldAdvanceTime` deja correr las promesas.
  vi.useFakeTimers({ shouldAdvanceTime: true });

  estadoRecogida.mockResolvedValue(estado());
  configurarRecogida.mockImplementation(async (_f: string, activo: boolean) =>
    estado({ activo })
  );
  inicializarRecogida.mockResolvedValue(estado());
  scanNewMangohudLogs.mockResolvedValue([]);
  markLogsProcessed.mockResolvedValue(undefined);
  loadBenchmarks.mockResolvedValue([]);
  analyzeMangohudLog.mockImplementation(async () => bench());
  // La grabación confirmada viaja en `grabacion` (el registro que persistió Rust), no en
  // `benchmark`: es de ahí de donde el mensaje de guardado lee el comando final.
  saveBenchmark.mockResolvedValue({
    estado: 'guardada',
    grabacion: bench(),
    expulsadas: [],
    total_tras_guardar: 1,
  });
});

afterEach(() => {
  vi.useRealTimers();
});

describe('B1: un fallo de marcado detiene la recogida', () => {
  it('1. dos candidatas: si la marca de la primera falla, la segunda no se analiza', async () => {
    // Antes se marcaba e se seguía con la siguiente candidata, así que se guardaba una
    // segunda grabación sobre un registro que ya se sabía roto.
    const a = log('2026-12-01_10-00-00', 'A');
    const b = log('2026-12-01_10-05-00', 'B');
    scanNewMangohudLogs.mockResolvedValue([a, b]);
    markLogsProcessed.mockRejectedValue('registro: no se pudo escribir watch_state.json');

    montar();

    await waitFor(() => expect(analyzeMangohudLog).toHaveBeenCalled());
    await act(async () => {
      await new Promise((r) => setTimeout(r, 200));
    });
    expect(analyzeMangohudLog).toHaveBeenCalledTimes(1);
    expect(analyzeMangohudLog).toHaveBeenCalledWith(a.path, 0);
    // La segunda no llegó a analizarse.
    expect(analyzeMangohudLog).not.toHaveBeenCalledWith(b.path, 0);
    // Y el guardado de la primera sí se confirma: lo que falló fue recordarlo.
    expect(saveBenchmark).toHaveBeenCalledTimes(1);
    expect(registroDeMarcas.rutasPendientes).toEqual([a.path]);
  });

  it('2. con la marca todavía fallando, no se analiza ninguna grabación nueva', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    const b = log('2026-12-01_10-05-00', 'B');
    scanNewMangohudLogs.mockResolvedValue([a]);
    markLogsProcessed.mockRejectedValue('registro: roto');

    montar();
    await waitFor(() => expect(analyzeMangohudLog).toHaveBeenCalledTimes(1));
    expect(registroDeMarcas.rutasPendientes).toContain(a.path);

    // Aparece otra grabación mientras la marca sigue pendiente.
    scanNewMangohudLogs.mockResolvedValue([a, b]);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    });

    // No se analiza `b`: sin registro no se puede acreditar qué está recogido.
    expect(analyzeMangohudLog).not.toHaveBeenCalledWith(b.path, 0);
    expect(analyzeMangohudLog).toHaveBeenCalledTimes(1);
  });

  it('3. recuperar la marca no vuelve a analizar ni a guardar', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    markLogsProcessed.mockRejectedValue("registro: roto");

    montar();
    await waitFor(() => expect(analyzeMangohudLog).toHaveBeenCalled());
    expect(analyzeMangohudLog).toHaveBeenCalledTimes(1);
    expect(registroDeMarcas.rutasPendientes).toEqual([a.path]);

    // El registro vuelve a aceptar escrituras.
    markLogsProcessed.mockResolvedValue(undefined);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS);
    });

    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    // La recuperación **solo** marca: ni se reanaliza ni se vuelve a guardar. Los
    // reintentos de la marca son legítimos (y por eso puede haber más de una llamada a
    // `markLogsProcessed`); lo que no puede repetirse es el análisis ni el guardado.
    expect(analyzeMangohudLog).toHaveBeenCalledTimes(1);
    expect(saveBenchmark).toHaveBeenCalledTimes(1);
  });

  it('8. una lectura correcta del registro no reanuda la recogida', async () => {
    // El fallo fue de **escritura**. Que una lectura funcione no demuestra que la escritura
    // se haya recuperado, así que la recogida sigue detenida.
    const a = log('2026-12-01_10-00-00', 'A');
    const b = log('2026-12-01_10-05-00', 'B');
    scanNewMangohudLogs.mockResolvedValue([a]);
    markLogsProcessed.mockRejectedValue('registro: roto');

    const { onNotify } = montar();
    await waitFor(() => expect(analyzeMangohudLog).toHaveBeenCalledTimes(1));

    // La lectura del estado vuelve a funcionar (no lanza) y la carpeta se puede enumerar.
    estadoRecogida.mockResolvedValue(estado());
    scanNewMangohudLogs.mockResolvedValue([a, b]);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    });

    expect(analyzeMangohudLog).not.toHaveBeenCalledWith(b.path, 0);
    // Y se ha avisado de que la recogida no sigue. El enunciado distingue el motivo (C4):
    // una marca pendiente es una **pausa** recuperable escribiendo, no una detención por
    // registro ilegible. Lo que importa aquí es que la recogida no continúa y se dice.
    expect(onNotify.mock.calls.flat().join(' ')).toMatch(/en pausa|detenid/i);
  });

  it('7. la marca se recupera aunque la recogida esté apagada', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    markLogsProcessed.mockRejectedValue("registro: roto");

    const { result } = montar();
    await waitFor(() => expect(analyzeMangohudLog).toHaveBeenCalledTimes(1));
    expect(registroDeMarcas.rutasPendientes).toEqual([a.path]);

    // El usuario apaga la recogida: la recuperación **no** puede depender de esa autorización.
    markLogsProcessed.mockResolvedValue(undefined);
    await act(async () => {
      await result.current.recogida.configurar(false);
    });
    await act(async () => {
      await result.current.recogida.refrescar();
    });

    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    expect(analyzeMangohudLog).toHaveBeenCalledTimes(1);
  });
});

describe('B2/B3: un solo dueño del marcado', () => {
  it('4. un guardado automático con desenlace terminal produce una sola marca inicial', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);

    montar();

    await waitFor(() => expect(saveBenchmark).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(markLogsProcessed).toHaveBeenCalled());
    // Un solo intento inicial: antes marcaban el guardado y el vigilante.
    expect(markLogsProcessed).toHaveBeenCalledTimes(1);
    expect(markLogsProcessed).toHaveBeenCalledWith([a.path]);
  });

  it('5. un guardado manual con desenlace terminal produce una sola marca inicial', async () => {
    const { result } = montar();
    await waitFor(() => expect(result.current.guardado.benchmarks).toEqual([]));

    await act(async () => {
      await result.current.guardado.analyze(`${CARPETA}/Palworld_2026-12-01_10-00-00.csv`, '', 0);
    });

    expect(markLogsProcessed).toHaveBeenCalledTimes(1);
    expect(markLogsProcessed).toHaveBeenCalledWith([
      `${CARPETA}/Palworld_2026-12-01_10-00-00.csv`,
    ]);
  });

  it('6. un fallo de marca manual conserva el guardado y usa la ruta pendiente compartida', async () => {
    const ruta = `${CARPETA}/Palworld_2026-12-01_10-00-00.csv`;
    markLogsProcessed.mockRejectedValue("registro: roto");

    const { result, onNotify } = montar();
    await waitFor(() => expect(result.current.guardado.benchmarks).toEqual([]));

    let desenlace: ResultadoDeGuardado | null = null;
    await act(async () => {
      desenlace = await result.current.guardado.analyze(ruta, '', 0);
    });

    // El guardado sigue confirmado: lo que falló fue recordarlo.
    expect(desenlace!.estado).toBe('guardada');
    // Y la ruta entra en el **mismo** mecanismo de pendientes que la recogida automática.
    expect(registroDeMarcas.rutasPendientes).toEqual([ruta]);
    // El aviso no dice que el guardado fallara.
    const avisos = onNotify.mock.calls.flat().join(' ');
    expect(avisos).toMatch(/se guardó/i);
    expect(avisos).not.toMatch(/no se pudo guardar/i);
  });
});

describe('B4: las transiciones de configuración se serializan', () => {
  it('9. pedir apagar mientras `configurar` está en vuelo no arranca otra candidata', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    const b = log('2026-12-01_10-05-00', 'B');
    scanNewMangohudLogs.mockResolvedValueOnce([a]);
    // El guardado de `a` tarda: mientras, el usuario apaga la recogida.
    let resolverGuardado: (v: ResultadoDeGuardado) => void = () => {};
    analyzeMangohudLog.mockImplementationOnce(
      () => new Promise((r) => { resolverGuardado = r as never; })
    );

    const { result } = montar();
    await waitFor(() => expect(analyzeMangohudLog).toHaveBeenCalledTimes(1));

    // Se pide apagar. La autorización se retira al **empezar**, no al recibir la respuesta.
    const apagando = result.current.recogida.configurar(false);
    resolverGuardado(bench());
    await act(async () => {
      await apagando;
    });

    scanNewMangohudLogs.mockResolvedValueOnce([b]);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    });

    expect(analyzeMangohudLog).not.toHaveBeenCalledWith(b.path, 0);
  });

  it('10. dos intenciones con latencias distintas dejan persistida la última', async () => {
    // La primera respuesta llega **después** de la segunda. Antes se descartaba la respuesta
    // vieja, pero la escritura ya se había enviado y podía llegar la última en Rust.
    const { result } = montar();
    await waitFor(() => expect(result.current.recogida.estado).not.toBeNull());

    let resolverPrimera: (v: unknown) => void = () => {};
    configurarRecogida.mockImplementationOnce(
      () => new Promise((r) => { resolverPrimera = r; })
    );

    let primera: Promise<void> = Promise.resolve();
    let segunda: Promise<void> = Promise.resolve();
    await act(async () => {
      primera = result.current.recogida.configurar(false);
      segunda = result.current.recogida.configurar(true);
    });

    // Se resuelve la primera (vieja) después de haber pedido ya la segunda.
    await act(async () => {
      resolverPrimera(estado({ activo: false }));
      await primera;
      await segunda;
    });

    // La segunda se lanzó **solo** después de terminar la primera: escritura serializada.
    expect(configurarRecogida.mock.calls.map((c) => c[1])).toEqual([false, true]);
    // Y lo que queda confirmado es la última intención, no la respuesta vieja.
    await waitFor(() => expect(result.current.recogida.activo).toBe(true));
  });

  it('11. A→B→A con una operación en vuelo termina en A (la última intención)', async () => {
    const A = '/home/u/goverlay';
    const B = '/home/u/otra';
    const { result, rerender } = montar();
    await waitFor(() => expect(result.current.recogida.estado).not.toBeNull());

    // Se cambia a B y de vuelta a A. La consulta de B queda en vuelo mientras se vuelve a A:
    // la cola de transiciones tiene que dejar el estado final en A, no en la respuesta de B.
    let resolverB: (v: unknown) => void = () => {};
    estadoRecogida.mockImplementationOnce(() => new Promise((r) => { resolverB = r; }));

    rerender({ folder: B });
    // El efecto de B ya ha arrancado su consulta (queda en vuelo).
    await act(async () => {
      await Promise.resolve();
    });
    rerender({ folder: A });

    // Llega (tarde) la respuesta de B mientras la carpeta vigente ya es A.
    await act(async () => {
      resolverB(estado({ activo: false }));
    });

    await waitFor(() => expect(result.current.recogida.estado?.activo).toBe(true));
    // El estado confirmado corresponde a **A**, la carpeta vigente al final.
    const llamadas = estadoRecogida.mock.calls;
    expect(llamadas[llamadas.length - 1]?.[0]).toBe(A);
  });
});

describe('B6: avisos', () => {
  it('13. tres fallos individuales producen un solo aviso definitivo', async () => {
    // Una grabación que falla técnicamente tres veces se avisa **una vez**, no en cada pasada.
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    analyzeMangohudLog.mockRejectedValue('CSV a medio escribir');

    const { onNotify } = montar();

    // De una pasada en una: avanzar de golpe varios intervalos no da tiempo a que la pasada
    // anterior termine, y `busy` haría que se saltasen.
    for (let i = 0; i < 5; i += 1) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(POLL_MS);
      });
    }
    const definitivos = onNotify.mock.calls
      .flat()
      .filter((m) => typeof m === 'string' && /No se pudo recoger/.test(m));
    expect(definitivos).toHaveLength(1);
  });

  it('14. una carpeta que falla una y otra vez no llena la pantalla de avisos', async () => {
    scanNewMangohudLogs.mockRejectedValue('no se pudo leer la carpeta');

    const { onNotify } = montar();

    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 5);
    });

    const sobreLaCarpeta = onNotify.mock.calls
      .flat()
      .filter((m) => typeof m === 'string' && /carpeta/i.test(m));
    // Muchas pasadas, un solo aviso.
    expect(sobreLaCarpeta.length).toBeLessThanOrEqual(1);
  });

  it('no se anuncia una duplicada como grabación nueva', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    saveBenchmark.mockResolvedValue({
      estado: 'duplicada',
      grabacion: bench(),
      expulsadas: [],
      total_tras_guardar: 1,
    });

    const { onNotify } = montar();
    await waitFor(() => expect(saveBenchmark).toHaveBeenCalled());

    const avisos = onNotify.mock.calls.flat().join(' ');
    expect(avisos).not.toMatch(/guardada/i);
    // Sí se marca: es un desenlace terminal y no debe reaparecer cada 5 s.
    await waitFor(() => expect(markLogsProcessed).toHaveBeenCalledWith([a.path]));
    // `duplicada` es un desenlace terminal: se marca, pero no se anuncia como guardada.
    void duplicada;
  });
});

/**
 * Ajuste focalizado C1–C5.
 *
 * Cada prueba ejercita el camino real (coordinador + vigilante + guardado) y comprueba
 * **todos** los avisos emitidos, no solo los que casan con un texto elegido: filtrar por
 * texto es lo que dejaba pasar «No se pudo guardar la grabación» sin contarlo.
 */
describe('C1: los avisos dependen del origen', () => {
  it('tres fallos automáticos producen un único aviso definitivo y ninguno por el canal del guardado', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    // Fallo técnico reintentable: ni `guardada`, ni `duplicada`, ni `fuera_de_retencion`.
    analyzeMangohudLog.mockRejectedValue('CSV a medio escribir');

    const { avisosGuardado, avisosRecogida } = montarConCanales();

    for (let i = 0; i < 5; i += 1) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(POLL_MS);
      });
    }

    // Por el canal del **guardado** no sale nada: reintentar es asunto del vigilante, y
    // anunciar cada intento era el aviso repetido que C1 corrige.
    expect(avisosGuardado.mock.calls.flat()).toEqual([]);

    // Por el de la recogida, exactamente **un** aviso, y es el definitivo.
    const recogida = avisosRecogida.mock.calls.flat();
    expect(recogida).toHaveLength(1);
    expect(recogida[0]).toMatch(/No se pudo recoger/);
    expect(recogida[0]).toMatch(/Sigue en la carpeta/);
  });

  it('un fallo manual sí avisa de inmediato, por su canal', async () => {
    analyzeMangohudLog.mockRejectedValue('CSV a medio escribir');

    const { result, avisosGuardado, avisosRecogida } = montarConCanales();
    await waitFor(() => expect(result.current.guardado).toBeDefined());

    let desenlace: ResultadoDeGuardado | null = null;
    await act(async () => {
      desenlace = await result.current.guardado.analyze(`${CARPETA}/A_2026-12-01_10-00-00.csv`, '', 0);
    });

    // El contrato del análisis manual no cambia: falla, devuelve `null` y avisa ya.
    expect(desenlace).toBeNull();
    const manual = avisosGuardado.mock.calls.flat();
    expect(manual).toHaveLength(1);
    expect(manual[0]).toMatch(/No se pudo guardar la grabación/);
    // Y no se cuela por el canal de la recogida automática.
    expect(avisosRecogida.mock.calls.flat()).toEqual([]);
  });
});

describe('C2: la recuperación de marcas no necesita carpeta ni recogida activa', () => {
  it('una marca pendiente se recupera sin carpeta vigilada', async () => {
    const ruta = `${CARPETA}/A_2026-12-01_10-00-00.csv`;
    markLogsProcessed.mockRejectedValueOnce('registro: roto');
    await expect(registroDeMarcas.marcar(ruta)).resolves.toBeDefined();
    expect(registroDeMarcas.rutasPendientes).toEqual([ruta]);

    // El registro vuelve a aceptar escrituras mientras **no** hay carpeta.
    markLogsProcessed.mockResolvedValue(undefined);
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: null, process: async () => null, onNotify: vi.fn() })
    );
    await act(async () => {
      await result.current.checkNow();
    });

    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    // Sin carpeta no se enumera nada: recuperar la marca no habilita el análisis.
    expect(scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('una marca pendiente se recupera con la recogida apagada', async () => {
    const ruta = `${CARPETA}/A_2026-12-01_10-00-00.csv`;
    // La preferencia efectiva la fija `inicializarRecogida` (es quien decide la instalación
    // nueva y migra la clave heredada): es ese mock el que tiene que devolverla apagada. Fijar
    // solo `estadoRecogida` dejaba la recogida encendida y el escaneo ocurría.
    inicializarRecogida.mockResolvedValue(estado({ activo: false }));
    markLogsProcessed.mockRejectedValueOnce('registro: roto');
    await expect(registroDeMarcas.marcar(ruta)).resolves.toBeDefined();

    markLogsProcessed.mockResolvedValue(undefined);
    montar();

    for (let i = 0; i < 2; i += 1) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(POLL_MS);
      });
    }

    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    // Apagada sigue apagada: recuperar la marca no enciende la recogida ni analiza nada.
    expect(scanNewMangohudLogs).not.toHaveBeenCalled();
  });
});

describe('C3: los motivos de suspensión no se confunden', () => {
  it('un fallo global de lectura se distingue de una marca pendiente de escritura', async () => {
    scanNewMangohudLogs.mockRejectedValue('registro: no se pudo leer');
    const { result } = montar();

    await waitFor(() => expect(result.current.recogida.suspendida).not.toBeNull());
    // Fallo de **lectura**: no hay ninguna marca pendiente.
    expect(registroDeMarcas.rutasPendientes).toEqual([]);
  });

  it('un registro corrupto no se reanuda aunque una escritura funcione', async () => {
    // Rust declara el registro corrupto: es un problema de **lectura**, y persistir una
    // marca no acredita que el registro vuelva a leerse bien.
    inicializarRecogida.mockResolvedValue(
      estado({ suspendida: 'Registro de grabaciones corrupto' })
    );
    // Hay grabaciones disponibles: si la suspensión no se respetara, se verían.
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);

    const { result } = montar();
    await waitFor(() => expect(result.current.recogida.suspendida).toMatch(/corrupto/i));
    const suspensionDeLectura = result.current.recogida.suspendida;
    expect(suspensionDeLectura).toMatch(/corrupto/i);

    // Se provoca una marca real y se acredita que **una escritura satisfactoria tuvo lugar**:
    // no basta con que el mock esté preparado para resolver.
    const ruta = `${CARPETA}/A_2026-12-01_10-00-00.csv`;
    markLogsProcessed.mockResolvedValue(undefined);
    await act(async () => {
      await expect(registroDeMarcas.marcar(ruta)).resolves.toBe(true);
    });
    expect(markLogsProcessed).toHaveBeenCalledTimes(1);
    expect(markLogsProcessed).toHaveBeenCalledWith([ruta]);
    expect(registroDeMarcas.yaMarcada(ruta)).toBe(true);
    expect(registroDeMarcas.hayPendientes).toBe(false);

    // La suspensión de **lectura** sigue en pie tras esa escritura correcta.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    });
    expect(result.current.recogida.suspendida).toMatch(/corrupto/i);

    // No empieza ninguna recogida automática: ni se enumera ni se analiza ni se guarda.
    const analisisAntes = analyzeMangohudLog.mock.calls.length;
    expect(scanNewMangohudLogs).not.toHaveBeenCalled();
    expect(analyzeMangohudLog.mock.calls.length).toBe(analisisAntes);
    expect(saveBenchmark).not.toHaveBeenCalled();
    // Y la vía manual sigue disponible.
    expect(result.current.guardado.analyze).toBeTypeOf('function');
  });

  it('un fallo de escritura posterior no sustituye una suspensión de lectura sin resolver', async () => {
    // Suspensión de **lectura** vigente…
    inicializarRecogida.mockResolvedValue(
      estado({ suspendida: 'Registro de grabaciones corrupto' })
    );
    scanNewMangohudLogs.mockResolvedValue([]);

    const { result } = montar();
    await waitFor(() => expect(result.current.recogida.suspendida).toMatch(/corrupto/i));
    // Se deja asentar el efecto: la pasada inicial pudo lanzarse antes de que el estado
    // llegara desde Rust, y lo que se mide es el sondeo **con** la suspensión ya conocida.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    scanNewMangohudLogs.mockClear();

    // …y ahora una escritura falla. El fallo de escritura **no** puede rebautizar la
    // suspensión como si fuera un problema de registro-de-escritura recuperable: la de
    // lectura sigue sin resolverse y no hay que reanudar nada al escribir bien.
    markLogsProcessed.mockRejectedValue('registro: roto');
    await act(async () => {
      await expect(registroDeMarcas.marcar(`${CARPETA}/B_x.csv`)).resolves.toBe(false);
    });
    expect(registroDeMarcas.hayPendientes).toBe(true);

    expect(result.current.recogida.suspendida).toMatch(/corrupto/i);
    expect(result.current.recogida.suspendida).not.toMatch(/No se pudo registrar/);

    // Aunque luego la escritura funcione, la suspensión de lectura sigue en pie.
    markLogsProcessed.mockResolvedValue(undefined);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    });
    expect(result.current.recogida.suspendida).toMatch(/corrupto/i);
    // Lo que importa no es que se enumere (una pasada inicial pudo quedar en vuelo con
    // `roto=false`), sino que **con la suspensión de lectura vigente no se analiza ni se
    // guarda nada**: enumerar no es recoger.
    expect(analyzeMangohudLog).not.toHaveBeenCalled();
    expect(saveBenchmark).not.toHaveBeenCalled();
    expect(result.current.guardado.analyze).toBeTypeOf('function');
  });

  it('una lectura correcta no levanta una suspensión por marca pendiente', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    analyzeMangohudLog.mockResolvedValue(bench());
    // La marca falla siempre: el registro no acepta escrituras.
    markLogsProcessed.mockRejectedValue('registro: roto');

    const { result } = montar();
    await waitFor(() => expect(registroDeMarcas.rutasPendientes).toEqual([a.path]));

    // La **lectura** de la carpeta funcionaría; aun así no se puede reanudar.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS * 2);
    });

    expect(registroDeMarcas.rutasPendientes).toEqual([a.path]);
    expect(result.current.recogida.suspendida).not.toBeNull();
    // Y la vía manual sigue disponible.
    expect(result.current.guardado.analyze).toBeTypeOf('function');
  });
});

describe('C4: los mensajes describen el desenlace real', () => {
  it('los tres desenlaces terminales se enuncian según lo que pasó de verdad', async () => {
    // Un fallo de marca en cada desenlace: el texto no puede decir «se guardó» de una
    // duplicada que ya existía ni de una que quedó fuera de retención.
    const casos = [
      { estado: 'guardada', esperado: /se guardó/i, prohibido: /ya existía|no se incorporó/i },
      { estado: 'duplicada', esperado: /ya existía/i, prohibido: /se guardó|no se incorporó/i },
      {
        estado: 'fuera_de_retencion',
        esperado: /no se incorporó al historial/i,
        prohibido: /se guardó|ya existía/i,
      },
    ] as const;

    for (const caso of casos) {
      registroDeMarcas.reiniciar();
      vi.clearAllMocks();
      scanNewMangohudLogs.mockResolvedValue([log('2026-12-01_10-00-00', 'A')]);
      markLogsProcessed.mockRejectedValue('registro: roto');
      saveBenchmark.mockResolvedValue({
        estado: caso.estado,
        grabacion: bench(),
        expulsadas: [],
        total_tras_guardar: 1,
      });

      const { avisosGuardado, unmount } = montarConCanales();
      await waitFor(() => expect(saveBenchmark).toHaveBeenCalled());

      // Solo el aviso que habla del **registro**: el del desenlace de negocio es otro
      // («ya está guardada como Prueba N», «queda fuera de las más recientes») y es correcto.
      const delRegistro = avisosGuardado.mock.calls
        .flat()
        .filter((m): m is string => typeof m === 'string' && /registro/i.test(m));
      expect(delRegistro).toHaveLength(1);
      expect(delRegistro[0]).toMatch(caso.esperado);
      expect(delRegistro[0]).not.toMatch(caso.prohibido);
      unmount();
    }
  });

  it('un fallo de marca tras un guardado confirmado dice que se guardó', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    markLogsProcessed.mockRejectedValue('registro: roto');
    saveBenchmark.mockResolvedValue({
      estado: 'guardada',
      grabacion: bench(),
      expulsadas: [],
      total_tras_guardar: 1,
    });

    const { avisosGuardado } = montarConCanales();
    await waitFor(() => expect(saveBenchmark).toHaveBeenCalled());

    const avisos = avisosGuardado.mock.calls.flat();
    const marca = avisos.find((m) => typeof m === 'string' && /registro/i.test(m));
    expect(marca).toBeDefined();
    // Veraz: el benchmark se guardó; lo que falló fue recordarlo.
    expect(marca).toMatch(/se guardó/);
    // Y no se afirma nada sobre el disco que no se pueda acreditar.
    expect(avisos.join(' ')).not.toMatch(/No se ha modificado nada en disco/);
  });
});

describe('C2 residual: la marca pendiente que aparece después del efecto', () => {
  it('sin carpeta, una marca pendiente nacida después del montaje se recupera sola', async () => {
    // Arranque **sin carpeta vigilada** y registro **sin pendientes**: el efecto establece su
    // intervalo en ese estado. La marca pendiente nace después, con un guardado manual.
    const a = log('2026-12-01_10-00-00', 'A');
    analyzeMangohudLog.mockResolvedValue(bench());
    saveBenchmark.mockResolvedValue({
      estado: 'guardada',
      grabacion: bench(),
      expulsadas: [],
      total_tras_guardar: 1,
    });

    const { result } = montarConCanales(null);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(registroDeMarcas.hayPendientes).toBe(false);

    // Guardado manual con desenlace terminal (el parámetro de origen es `'manual'` por
    // defecto) y fallo de marcado: queda pendiente. La primera escritura falla; a partir de
    // ahí el registro vuelve a aceptar escrituras. Se usa un contador y no `...Once` porque
    // el reintento puede consumir el `Once` antes de que la prueba lo espere.
    // Las escrituras fallan **hasta que la prueba lo permita**: mientras el registro las
    // rechace no hay recuperación posible, ni dentro del guardado ni por el intervalo.
    let escrituras = 0;
    let registroAcepta = false;
    markLogsProcessed.mockImplementation(() => {
      escrituras += 1;
      return registroAcepta
        ? Promise.resolve(undefined)
        : Promise.reject('registro: roto');
    });
    await act(async () => {
      await result.current.guardado.analyze(a.path, '', 0);
    });
    // El registro sigue rechazando escrituras: la marca queda pendiente de verdad.
    expect(registroDeMarcas.hayPendientes).toBe(true);

    // Ahora el registro vuelve a aceptar escrituras. No se llama a `checkNow`, no se cambia
    // de carpeta, no se navega y no se enciende la recogida: solo se avanza el tiempo, y la
    // recuperación tiene que llegar **sola** por el intervalo que el efecto tiene que haber
    // armado en el aviso de la pendiente.
    registroAcepta = true;
    const escriturasAntes = escrituras;
    for (let i = 0; i < 3; i += 1) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(POLL_MS);
      });
    }

    expect(escrituras).toBeGreaterThan(escriturasAntes);
    expect(registroDeMarcas.hayPendientes).toBe(false);
    // El guardado manual ocurrió **una vez** y no se repite al recuperar la marca: no se
    // reanaliza ni se vuelve a guardar.
    expect(analyzeMangohudLog).toHaveBeenCalledTimes(1);
    expect(saveBenchmark).toHaveBeenCalledTimes(1);
    // Y sin carpeta no se enumera: la recuperación no autoriza análisis.
    expect(scanNewMangohudLogs).not.toHaveBeenCalled();
  });
});

describe('C5: la autorización se comprueba después de la espera', () => {
  it('cambiar de carpeta durante la recuperación asíncrona no analiza con autorización vieja', async () => {
    const a = log('2026-12-01_10-00-00', 'A');
    scanNewMangohudLogs.mockResolvedValue([a]);
    analyzeMangohudLog.mockResolvedValue(bench());

    const { rerender } = montar();
    // Se deja que la recogida se asiente: sin esto, la pasada inicial (anterior a la marca
    // pendiente) sería la que analizase y la prueba no describiría la carrera de C5.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS);
    });
    analyzeMangohudLog.mockClear();
    scanNewMangohudLogs.mockClear();

    // Ahora la marca falla y su recuperación queda en vuelo, sin resolver. La ruta tiene que
    // ser **distinta** de la ya marcada por la pasada anterior: `marcar` es idempotente y con
    // una ruta ya vista no escribiría nada, así que no habría marca pendiente.
    const rutaVieja = `${CARPETA}/B_2026-12-01_10-05-00.csv`;
    let resolverRecuperacion: (v: unknown) => void = () => {};
    // La **primera** escritura falla (la que deja la marca pendiente) y la **segunda** —el
    // reintento de la pasada siguiente— queda en vuelo hasta que la prueba lo decida.
    // Se usa `mockImplementation` con un contador porque `marcar` consume una sola llamada
    // por invocación y encadenar `...Once` agotaba las dos en la primera.
    let escrituras = 0;
    markLogsProcessed.mockImplementation(() => {
      escrituras += 1;
      if (escrituras === 1) return Promise.reject('registro: roto');
      return new Promise((r) => { resolverRecuperacion = r; });
    });
    await act(async () => {
      void registroDeMarcas.marcar(rutaVieja);
      await Promise.resolve();
    });
    expect(registroDeMarcas.rutasPendientes).toEqual([rutaVieja]);

    // La siguiente pasada arranca y se queda esperando la recuperación de esa marca.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_MS);
    });

    // Mientras espera, la carpeta cambia. El `rerender` va dentro de `act` para que el efecto
    // que invalida la generación se ejecute **antes** de resolver la recuperación.
    await act(async () => {
      rerender({ folder: '/home/u/otra' });
    });

    // Se resuelve la recuperación: la pasada vieja debe morir aquí, sin analizar.
    await act(async () => {
      resolverRecuperacion(undefined);
      await vi.advanceTimersByTimeAsync(0);
    });

    // La marca sí se recuperó: no se pierde lo ya escrito.
    expect(registroDeMarcas.rutasPendientes).toEqual([]);
    // Y ninguna grabación se analizó con la autorización de la carpeta anterior.
    expect(analyzeMangohudLog).not.toHaveBeenCalled();
  });
});
