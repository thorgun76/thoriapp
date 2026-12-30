import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, renderHook, waitFor } from '@testing-library/react';
import type { Benchmark, GrabacionExpulsada, ResultadoDeGuardado } from '../lib/types';
import { esElMismoJuegoQueLaFicha } from './useBenchmarks';

const analyzeMangohudLog = vi.fn();
const isLogAlreadySaved = vi.fn();
const saveBenchmark = vi.fn();
const ultimoComandoRegistrado = vi.fn();
const loadBenchmarksForGame = vi.fn();
const deleteBenchmarksForGame = vi.fn();
const deleteAllBenchmarks = vi.fn();
const deleteBenchmark = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    analyzeMangohudLog: (...a: unknown[]) => analyzeMangohudLog(...a),
    isLogAlreadySaved: (...a: unknown[]) => isLogAlreadySaved(...a),
    saveBenchmark: (...a: unknown[]) => saveBenchmark(...a),
    ultimoComandoRegistrado: (...a: unknown[]) => ultimoComandoRegistrado(...a),
    loadBenchmarksForGame: (...a: unknown[]) => loadBenchmarksForGame(...a),
    loadBenchmarks: (...a: unknown[]) => loadBenchmarksForGame(...a),
    deleteBenchmarksForGame: (...a: unknown[]) => deleteBenchmarksForGame(...a),
    deleteAllBenchmarks: (...a: unknown[]) => deleteAllBenchmarks(...a),
    deleteBenchmark: (...a: unknown[]) => deleteBenchmark(...a),
  },
}));

import { useBenchmarks } from './useBenchmarks';
import { useRecuentoDeBenchmarks } from './recuentoDeBenchmarks';
import { COMPARISONS_CHANGED_EVENT } from './useSavedComparisons';

const PALWORLD = 'mesa_glthread=true game-performance mangohud %command%';

/**
 * Marca de tiempo de una grabación **de ahora mismo**, con el formato que guarda Rust
 * (`YYYY-MM-DD HH:MM:SS`).
 *
 * Muchas pruebas analizan una grabación recién hecha: con una fecha fija, B5 la considera
 * vieja y no le atribuye la configuración actual, que es justo lo que estas pruebas
 * comprueban que sí pasa cuando la grabación es de este momento.
 */
function ahora(): string {
  const d = new Date();
  const p2 = (n: number) => String(n).padStart(2, '0');
  return (
    `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())} ` +
    `${p2(d.getHours())}:${p2(d.getMinutes())}:${p2(d.getSeconds())}`
  );
}

function bench(): Benchmark {
  return {
    id: 'x',
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: ahora(),
    duration_seconds: 30,
    avg_fps: 60,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 45,
    max_fps: 80,
    min_fps: 30,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 20,
    total_frames: 300,
    notes: null,
    launch_command: '',
    warmup_seconds: 0,
  };
}

/**
 * Envuelve una grabación en el desenlace `guardada` de `ResultadoDeGuardado` (C.1.D.1.B).
 *
 * `save_benchmark` ya no devuelve un `Benchmark` sino el desenlace del guardado. El doble
 * tiene que devolver la misma forma que Rust: los campos concretos de cada prueba se
 * conservan pasándolos aquí.
 */
function guardadaCon(
  grabacion: Benchmark,
  extra: { expulsadas?: GrabacionExpulsada[]; total_tras_guardar?: number } = {}
): ResultadoDeGuardado {
  return {
    estado: 'guardada',
    grabacion,
    expulsadas: extra.expulsadas ?? [],
    total_tras_guardar: extra.total_tras_guardar ?? 1,
  };
}

beforeEach(() => {
  analyzeMangohudLog.mockReset().mockResolvedValue(bench());
  isLogAlreadySaved.mockReset().mockResolvedValue(false);
  saveBenchmark.mockReset().mockResolvedValue(guardadaCon(bench()));
  ultimoComandoRegistrado.mockReset().mockResolvedValue(null);
  loadBenchmarksForGame.mockReset().mockResolvedValue([]);
});

afterEach(cleanup);

describe('useBenchmarks: comando registrado', () => {
  it('usa el comando de la instantánea cuando la hay', async () => {
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: PALWORLD })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    // La instantánea iba con otro comando (el usuario cambió de perfil después).
    //
    // Se declara el juego con el que se capturó: desde C.1.B una captura sin juego no
    // puede demostrar pertenencia y no gana a las demás fuentes.
    await result.current.analyze('/tmp/log.csv', '', 0, {
      command: 'gamemoderun %command%',
      // Misma hora que la grabación (`bench().timestamp`): es la evidencia temporal que
      // exige B5 para poder afirmar que la captura describe a ESTA grabación.
      at: new Date().toISOString(),
      appid: 1623730,
      gameName: 'Palworld',
    });

    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe('gamemoderun %command%');
  });

  it('sin instantánea usa el comando actual', async () => {
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: PALWORLD })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
  });

  /**
   * Caso reportado: la grabación se hizo con
   * `mesa_glthread=true game-performance mangohud %command%`, tanto en Steam como en
   * Thoriapp, y se guardó como `%command%`.
   */
  it('una instantánea vacía NO borra el comando que se está mostrando', async () => {
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: PALWORLD })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    // Instantánea tomada en un momento en que el comando estaba vacío (p. ej. el perfil
    // aún no había cargado). `??` deja pasar el `''`, y el guardado lo convierte en
    // «%command%» igual que habría hecho el bug original.
    await result.current.analyze('/tmp/log.csv', '', 0, { command: '', at: 'x' });

    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
  });

  it('informa de dónde salió el comando, para poder auditarlo', async () => {
    const notify = vi.fn();
    // El aviso se construye con lo que el backend persiste (C.1.B), así que el doble tiene
    // que devolver lo mismo que habría guardado: sin foto de sesión que recuperar, el
    // comando es el del editor y el origen lo declara así.
    saveBenchmark.mockResolvedValue(
      guardadaCon({
        ...bench(),
        launch_command: PALWORLD,
        origen_comando: 'comando_actual',
      })
    );
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: PALWORLD, onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    // Con instantánea y vacía: el aviso tiene que decir que se usó el comando actual,
    // no la instantánea, porque es justo la duda que hay detrás del fallo.
    await result.current.analyze('/tmp/log.csv', '', 0, { command: '', at: 'x' });

    const msg = notify.mock.calls.map((c) => String(c[0])).join(' | ');
    expect(msg).toMatch(/comando tomado del actual, no de la grabación/i);
  });

  /**
   * C.1.B: la confirmación tiene que describir lo que el backend **persistió**, no lo que
   * React envió. Si el backend recupera el comando de la foto de sesión, el mensaje no
   * puede seguir diciendo «sin comando registrado» sobre una prueba que sí lo tiene.
   */
  it('la confirmación usa el comando persistido, no el enviado', async () => {
    const notify = vi.fn();
    // El backend devuelve la prueba ya con comando y origen de instantánea, aunque React
    // haya mandado el comando vacío (es lo que pasa al guardar sin la ficha abierta).
    saveBenchmark.mockResolvedValue(
      guardadaCon({
        ...bench(),
        launch_command: PALWORLD,
        origen_comando: 'instantanea',
      })
    );
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, { command: '', at: 'x' });

    const msg = notify.mock.calls.map((c) => String(c[0])).join(' | ');
    expect(msg).not.toMatch(/sin comando registrado/i);
  });

  it('sin comando persistido, la confirmación sí lo dice', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue(
      guardadaCon({
        ...bench(),
        launch_command: '',
        origen_comando: 'desconocido',
      })
    );
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    const msg = notify.mock.calls.map((c) => String(c[0])).join(' | ');
    expect(msg).toMatch(/sin comando registrado/i);
  });

  /**
   * Caso reportado: «voy a biblioteca → Palworld → traer comando de steam», luego a
   * Pruebas sin el juego abierto, graba, y la prueba sale «origen desconocido».
   *
   * Con la ficha abierta se usa su comando. Pero llegar a Pruebas desde la barra lateral
   * no abre ningún juego: ahí `currentAppid`/`currentLaunchCommand` no existen.
   */
  it('con un juego abierto usa su comando aunque la instantánea venga vacía', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: PALWORLD })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
  });

  it('grabando sin juego abierto, recupera el comando del juego de la grabación', async () => {
    // La grabación dice de qué juego es (MangoHud la nombra y el CSV trae el appid).
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });

    const comandoParaJuego = vi.fn().mockResolvedValue(PALWORLD);
    const { result } = renderHook(() =>
      useBenchmarks({ comandoParaJuego }) // sin currentAppid: no hay ficha abierta
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    // Se pregunta por el juego real, no por el que (no) está abierto.
    expect(comandoParaJuego).toHaveBeenCalledWith({ appid: 1623730, gameName: 'Palworld' });
    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
    expect(saveBenchmark.mock.calls[0][0].appid).toBe(1623730);
  });

  it('con la ficha de A abierta y una grabación de B sin callback, no se cuela el comando de A', async () => {
    // Auditoría definitiva de C.1.B: `actual` se inicializaba siempre con el comando del
    // editor. Si la grabación es de otro juego y no hay forma de preguntar por el suyo, el
    // comando de A sobrevivía y se guardaba como si fuera el de B.
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730, game_name: 'Palworld' });

    const { result } = renderHook(() =>
      useBenchmarks({
        currentAppid: 251570, // ficha de A abierta (7 Days to Die)
        currentGameName: '7 Days to Die',
        currentLaunchCommand: 'comando-de-A %command%',
        // Sin `comandoParaJuego`: no hay a quién preguntar por B.
      })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    const guardado = saveBenchmark.mock.calls[0][0];
    expect(guardado.launchCommand).not.toBe('comando-de-A %command%');
    expect(guardado.launchCommand ?? '').toBe('');
    // Y no se presenta como si hubiera comando de este juego.
    expect(guardado.origenComando).not.toBe('comando_actual');
  });

  it('sin juego abierto y con appid 0, pregunta por el nombre del juego', async () => {
    // Tu caso: el CSV no trae AppID (`appid: 0` viene siempre de `analyze_mangohud_log_command`), así que
    // la identidad es el nombre. Antes se comparaba `0 !== currentAppid` y, sin ficha
    // abierta, la recuperación no se ejecutaba nunca → «Comando no registrado».
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 0, game_name: 'Palworld' });
    const comandoParaJuego = vi.fn().mockResolvedValue(PALWORLD);

    const { result } = renderHook(() => useBenchmarks({ comandoParaJuego }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(comandoParaJuego).toHaveBeenCalledWith({ appid: 0, gameName: 'Palworld' });
    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
  });

  it('con la ficha de otro juego abierta, también recupera por nombre', async () => {
    // Abierto Elden Ring, la grabación es de Palworld: no vale el comando del editor.
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 0, game_name: 'Palworld' });
    const comandoParaJuego = vi.fn().mockResolvedValue(PALWORLD);

    const { result } = renderHook(() =>
      useBenchmarks({
        currentAppid: 1245620,
        currentGameName: 'Elden Ring',
        currentLaunchCommand: 'gamemoderun %command%',
        comandoParaJuego,
      })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(comandoParaJuego).toHaveBeenCalled();
    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
  });

  it('si el nombre coincide con el juego abierto, no se pregunta (ya se sabe)', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 0, game_name: 'Palworld' });
    const comandoParaJuego = vi.fn().mockResolvedValue('NO DEBERIA USARSE');

    const { result } = renderHook(() =>
      useBenchmarks({
        currentAppid: 1623730,
        currentGameName: 'Palworld',
        currentLaunchCommand: PALWORLD,
        comandoParaJuego,
      })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(comandoParaJuego).not.toHaveBeenCalled();
    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe(PALWORLD);
  });

  it('si no hay comando recuperable, no se inventa nada', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });
    const comandoParaJuego = vi.fn().mockResolvedValue(null);

    const { result } = renderHook(() => useBenchmarks({ comandoParaJuego }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe('');
    expect(saveBenchmark.mock.calls[0][0].origenComando).toBe('desconocido');
  });

  it('un fallo al recuperar no rompe el guardado', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });
    const comandoParaJuego = vi.fn().mockRejectedValue(new Error('boom'));

    const { result } = renderHook(() => useBenchmarks({ comandoParaJuego }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(saveBenchmark).toHaveBeenCalled();
    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe('');
  });

  it('la instantánea de la grabación sigue teniendo prioridad sobre todo', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });
    const comandoParaJuego = vi.fn().mockResolvedValue('NO DEBERIA USARSE');

    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: PALWORLD, comandoParaJuego })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, {
      command: 'gamemoderun %command%',
      // Fecha real y coincidente con la grabación: una captura sin hora válida ya no puede
      // acreditar que describe a esta grabación (B5).
      at: new Date().toISOString(),
      appid: 1623730,
      gameName: 'Palworld',
    });

    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe('gamemoderun %command%');
    expect(comandoParaJuego).not.toHaveBeenCalled();
  });

  /**
   * B5: coincidir en el juego no acredita contemporaneidad.
   *
   * Caso concreto: el juego está abierto **hoy** con una configuración, y se analiza una
   * grabación **vieja** del mismo juego. El AppID y el nombre coinciden, así que antes se
   * guardaba con el comando actual: un dato inventado sobre una prueba de hace días.
   */
  it('una grabación vieja del juego abierto NO se atribuye la configuración actual', async () => {
    // La grabación es de hace tres días; el juego abierto, con su comando de ahora.
    analyzeMangohudLog.mockResolvedValue({
      ...bench(),
      appid: 1623730,
      timestamp: '2026-11-20 09:00:00',
    });
    const contextoParaJuego = vi.fn().mockResolvedValue({
      appid_real: 1623730,
      comando_confirmado: PALWORLD,
      corresponde_al_juego: true,
    });

    const { result } = renderHook(() =>
      useBenchmarks({
        currentAppid: 1623730,
        currentGameName: 'Palworld',
        currentLaunchCommand: PALWORLD,
        contextoParaJuego,
      })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/Palworld_2026-11-20_09-00-00.csv', '', 0);

    const guardado = saveBenchmark.mock.calls[0][0];
    // Ni el comando actual del editor ni el contexto actual del juego: la configuración de
    // esta grabación es desconocida, porque no hay evidencia de que se grabara ahora.
    expect(guardado.launchCommand).not.toBe(PALWORLD);
    expect(guardado.launchCommand).toBe('');
    expect(contextoParaJuego).not.toHaveBeenCalled();
  });

  it('sin nada configurado se guarda vacío, no %command% inventado', async () => {
    const { result } = renderHook(() => useBenchmarks({ currentAppid: 1623730 }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, { command: '', at: 'x' });

    // «No se sabe» se guarda como «no registrado», nunca como «sin ajustes».
    expect(saveBenchmark.mock.calls[0][0].launchCommand).toBe('');
  });
});

describe('useBenchmarks: lo que dice Steam', () => {
  // C.1.B: la lectura de Steam se pide por el AppID **de la grabación**, no por el de la
  // ficha abierta. Antes, con el CSV en appid 0, se preguntaba por el juego de la ficha y
  // sus opciones acababan atribuidas a la grabación.
  it('no pide las opciones de Steam con el AppID de la ficha abierta', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 0, game_name: 'Palworld' });
    const steamParaJuego = vi.fn().mockResolvedValue(PALWORLD);

    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: '%command%', steamParaJuego })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, { command: '', at: 'x' });

    // Lo que se manda es el AppID de la grabación (0), no el de la ficha (1623730). El
    // nombre sí puede viajar: es la única pista real cuando falta el número.
    expect(steamParaJuego).toHaveBeenCalledWith({ appid: 0, gameName: 'Palworld' });
  });

  it('guarda las opciones de Steam de la grabación', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 0, game_name: 'Palworld' });
    const steamParaJuego = vi.fn().mockResolvedValue(PALWORLD);

    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentLaunchCommand: '%command%', steamParaJuego })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, {
      command: '',
      at: 'x',
    });

    // Steam se consulta por el AppID de la grabación: al analizar un CSV es 0, y entonces
    // solo el nombre identifica el juego.
    expect(steamParaJuego).toHaveBeenCalledWith({ appid: 0, gameName: 'Palworld' });
    expect(saveBenchmark.mock.calls[0][0].steamCommand).toBe(PALWORLD);
  });

  it('Steam sin opciones se guarda como cadena vacía, no como «no se sabe»', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });
    const steamParaJuego = vi.fn().mockResolvedValue('');

    const { result } = renderHook(() => useBenchmarks({ steamParaJuego }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(saveBenchmark.mock.calls[0][0].steamCommand).toBe('');
  });

  it('si Steam no se puede leer, no se inventa nada', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 1623730 });
    const steamParaJuego = vi.fn().mockRejectedValue(new Error('sin localconfig'));

    const { result } = renderHook(() => useBenchmarks({ steamParaJuego }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    expect(saveBenchmark).toHaveBeenCalled();
    expect(saveBenchmark.mock.calls[0][0].steamCommand).toBeNull();
  });

  it('con AppID 0 se pregunta igual: el backend resuelve el juego por nombre', async () => {
    analyzeMangohudLog.mockResolvedValue({ ...bench(), appid: 0, game_name: 'Palworld' });
    const steamParaJuego = vi.fn().mockResolvedValue(PALWORLD);

    const { result } = renderHook(() => useBenchmarks({ steamParaJuego }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0, null);

    // El CSV de MangoHud nunca trae AppID: si no se preguntara por nombre, una prueba
    // analizada sin la ficha abierta se quedaría siempre sin saber qué se ejecutó.
    expect(steamParaJuego).toHaveBeenCalledWith({ appid: 0, gameName: 'Palworld' });
    expect(saveBenchmark.mock.calls[0][0].steamCommand).toBe(PALWORLD);
  });
});

// ── Borrado ──────────────────────────────────────────────────────────────────
//
// La ventana «Pruebas de este juego» borra solo el historial del juego abierto. Usar
// `deleteAllBenchmarks` desde ahí vaciaría la lista entera y se llevaría por delante las
// pruebas de los otros juegos.

describe('useBenchmarks: carga filtrada al juego', () => {
  it('pasa el nombre del juego, no solo el appid', async () => {
    loadBenchmarksForGame.mockReset().mockResolvedValue([]);
    renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld' })
    );

    // Las grabaciones antiguas tienen appid 0: sin el nombre no se encuentran y la
    // ventana «Pruebas del juego» se quedaba vacía.
    await waitFor(() =>
      expect(loadBenchmarksForGame).toHaveBeenCalledWith({
        appid: 1623730,
        gameName: 'Palworld',
      })
    );
  });
});

describe('useBenchmarks: borrado filtrado al juego', () => {
  beforeEach(() => {
    loadBenchmarksForGame.mockReset().mockResolvedValue([]);
    deleteBenchmarksForGame.mockReset().mockResolvedValue(0);
    deleteAllBenchmarks.mockReset().mockResolvedValue(undefined);
    deleteBenchmark.mockReset().mockResolvedValue(undefined);
  });

  it('borra solo el historial del juego abierto, no todos', async () => {
    deleteBenchmarksForGame.mockResolvedValue(3);
    const onNotify = vi.fn();
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.removeAllForGame();

    expect(deleteBenchmarksForGame).toHaveBeenCalledWith({
      appid: 1623730,
      gameName: 'Palworld',
    });
    expect(deleteAllBenchmarks).not.toHaveBeenCalled();
    expect(onNotify).toHaveBeenCalledWith(expect.stringContaining('3 pruebas de este juego'));
  });

  it('dice claramente que no había nada que borrar', async () => {
    deleteBenchmarksForGame.mockResolvedValue(0);
    const onNotify = vi.fn();
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.removeAllForGame();

    // Antes se anunciaba «Se eliminaron 0 pruebas», que parece un error.
    expect(onNotify).toHaveBeenCalledWith('No había pruebas que borrar');
  });

  it('sin juego no llama al backend', async () => {
    const { result } = renderHook(() => useBenchmarks({}));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.removeAllForGame();

    expect(deleteBenchmarksForGame).not.toHaveBeenCalled();
  });

  it('recarga el historial después de borrar', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench()]);
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld' })
    );
    await waitFor(() => expect(result.current.benchmarks).toHaveLength(1));

    await result.current.removeAllForGame();

    // Una llamada al montar y otra tras borrar.
    await waitFor(() => expect(loadBenchmarksForGame).toHaveBeenCalledTimes(2));
  });

  // ── Subfase 5.1: distinguir «no hay pruebas» de «no se pudo leer» ──

  it('s51 expone el error de lectura en vez de mostrar una lista vacía', async () => {
    loadBenchmarksForGame.mockReset().mockRejectedValue(
      'El historial de pruebas está dañado. No se ha modificado nada en disco.'
    );

    const { result } = renderHook(() => useBenchmarks({ currentAppid: 1623730 }));

    await waitFor(() => expect(result.current.error).not.toBeNull());
    expect(result.current.error).toMatch(/dañado/);
  });

  it('s51 conserva las pruebas ya cargadas si una recarga falla', async () => {
    const una = bench();
    loadBenchmarksForGame.mockReset().mockResolvedValueOnce([una]);

    const { result } = renderHook(() => useBenchmarks({ currentAppid: 1623730 }));
    await waitFor(() => expect(result.current.benchmarks).toHaveLength(1));

    // La segunda carga falla: los datos anteriores NO se borran de la pantalla, porque
    // pintar cero pruebas afirmaría que no hay ninguna.
    loadBenchmarksForGame.mockRejectedValueOnce('no se pudo leer');
    await result.current.load();

    await waitFor(() => expect(result.current.error).not.toBeNull());
    expect(result.current.benchmarks).toHaveLength(1);
  });

  it('s51 sin error, error vuelve a null tras una carga correcta', async () => {
    loadBenchmarksForGame.mockReset().mockRejectedValueOnce('fallo').mockResolvedValueOnce([]);

    const { result } = renderHook(() => useBenchmarks({ currentAppid: 1623730 }));
    await waitFor(() => expect(result.current.error).not.toBeNull());

    await result.current.load();
    await waitFor(() => expect(result.current.error).toBeNull());
  });

  /**
   * Subfase 5.2: el contexto de captura viaja con el guardado.
   */
  it('s52 manda el contexto del juego al guardar', async () => {
    const contextoParaJuego = vi.fn().mockResolvedValue({
      appidReal: 1623730,
      comandoConfirmado: PALWORLD,
      perfilId: 'p1',
      perfilNombre: 'Rendimiento',
      modoProton: false,
      correspondeAlJuego: true,
    });

    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', contextoParaJuego })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    // Se pide para el juego de la GRABACIÓN, no para «lo que haya abierto».
    expect(contextoParaJuego).toHaveBeenCalledWith({ appid: 1623730, gameName: 'Palworld' });
    expect(saveBenchmark.mock.calls[0][0].contexto).toMatchObject({
      perfilId: 'p1',
      correspondeAlJuego: true,
    });
  });

  it('s52 si el contexto falla, la prueba se guarda igual sin él', async () => {
    const contextoParaJuego = vi.fn().mockRejectedValue('boom');
    // Una sola marca temporal para el doble y la expectativa, aunque cambie el segundo.
    const esperado = guardadaCon(bench());
    saveBenchmark.mockResolvedValue(structuredClone(esperado));

    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, contextoParaJuego })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const ok = await result.current.analyze('/tmp/log.csv', '', 0);

    // El resultado de negocio se devuelve entero, no como booleano (C.1.D.1.B).
    expect(ok).toEqual(esperado);
    expect(ok?.estado).toBe('guardada');
    expect(saveBenchmark).toHaveBeenCalledTimes(1);
    // Sin contexto: la instantánea se guardará con la configuración en desconocido, no con
    // datos de otro sitio.
    expect(saveBenchmark.mock.calls[0][0].contexto ?? null).toBeNull();
  });

  // C.1.D.1.A: las comparaciones guardadas son documentos históricos autónomos y ya **no**
  // se purgan al borrar grabaciones. Esta prueba sustituye a la de 5.3, que exigía el aviso
  // de purga: daba por hecho lo contrario de lo que ahora es correcto. Aquí se fija el nuevo
  // contrato: borrar el historial de un juego **no** toca la lista de comparaciones.
  it('al borrar el historial de un juego no avisa de cambios en las comparaciones', async () => {
    deleteBenchmarksForGame.mockResolvedValue(2);
    const oyente = vi.fn();
    window.addEventListener(COMPARISONS_CHANGED_EVENT, oyente);
    try {
      const { result } = renderHook(() =>
        useBenchmarks({ currentAppid: 4623570, currentGameName: 'Deskrawl' })
      );
      await waitFor(() => expect(result.current.benchmarks).toEqual([]));
      await result.current.removeAllForGame();
      // Si avisara, la interfaz recargaría «Comparaciones» para un cambio que no ha ocurrido.
      expect(oyente).not.toHaveBeenCalled();
    } finally {
      window.removeEventListener(COMPARISONS_CHANGED_EVENT, oyente);
    }
  });

  it('al borrar todo el historial tampoco avisa de cambios en las comparaciones', async () => {
    deleteAllBenchmarks.mockResolvedValue(undefined);
    const oyente = vi.fn();
    window.addEventListener(COMPARISONS_CHANGED_EVENT, oyente);
    try {
      const { result } = renderHook(() => useBenchmarks({}));
      await waitFor(() => expect(result.current.benchmarks).toEqual([]));
      await result.current.removeAll();
      expect(oyente).not.toHaveBeenCalled();
    } finally {
      window.removeEventListener(COMPARISONS_CHANGED_EVENT, oyente);
    }
  });
});

// C.1.B (hallazgo 1.4): tener una ficha abierta no acredita que una grabación sea de ese
// juego. La pertenencia se decide con la evidencia de la grabación.
describe('C.1.B: pertenencia de la grabación al juego abierto', () => {
  it('con AppID de grabación mandan los números', () => {
    expect(
      esElMismoJuegoQueLaFicha({
        appidGrabacion: 1623730,
        currentAppid: 1623730,
        nombreGrabacion: 'Palworld',
        nombreFicha: 'Palworld',
      })
    ).toBe(true);
    // Mismo nombre, AppID distinto: no es el mismo juego. El número manda.
    expect(
      esElMismoJuegoQueLaFicha({
        appidGrabacion: 1623730,
        currentAppid: 251570,
        nombreGrabacion: 'Palworld',
        nombreFicha: 'Palworld',
      })
    ).toBe(false);
  });

  it('sin AppID de grabación solo decide el nombre, y solo si es concreto', () => {
    expect(
      esElMismoJuegoQueLaFicha({
        appidGrabacion: 0,
        currentAppid: 1623730,
        nombreGrabacion: 'Palworld',
        nombreFicha: 'Palworld',
      })
    ).toBe(true);
    // Un nombre «Desconocido» no afirma pertenencia: es ausencia de dato.
    expect(
      esElMismoJuegoQueLaFicha({
        appidGrabacion: 0,
        currentAppid: 1623730,
        nombreGrabacion: 'Desconocido',
        nombreFicha: 'Palworld',
      })
    ).toBe(false);
    // Sin nombre en la grabación tampoco.
    expect(
      esElMismoJuegoQueLaFicha({ appidGrabacion: 0, currentAppid: 1623730, nombreFicha: 'Palworld' })
    ).toBe(false);
  });

  it('una ficha abierta no convierte en propia una grabación de otro juego', () => {
    // Es el caso real: ficha de 7 Days to Die abierta mientras se analiza un CSV de Palworld.
    expect(
      esElMismoJuegoQueLaFicha({
        appidGrabacion: 0,
        currentAppid: 251570,
        nombreGrabacion: 'Palworld',
        nombreFicha: '7 Days to Die',
      })
    ).toBe(false);
  });
});

/**
 * C.1.D.1.B: el guardado devuelve el desenlace que decidió Rust, no un booleano. La
 * autoridad sobre duplicados, retención y expulsiones es el backend; aquí solo se comprueba
 * que el hook transmite esos resultados sin perder ni inventar información.
 */
describe('C.1.D.1.B: desenlaces del guardado', () => {
  const mensajes = (notify: { mock: { calls: unknown[][] } }) =>
    notify.mock.calls.map((c) => String(c[0])).join(' | ');

  it('guardada sin expulsiones: mensaje con el número que dio Rust', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue(guardadaCon({ ...bench(), number: 4 }));
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    expect(salida?.estado).toBe('guardada');
    expect(mensajes(notify)).toMatch(/Grabación guardada como Prueba 4\./);
    expect(mensajes(notify)).not.toMatch(/retir/i);
  });

  it('guardada sin número no inventa «Prueba N»', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue(guardadaCon({ ...bench(), number: null }));
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    expect(mensajes(notify)).toMatch(/Grabación guardada\./);
    expect(mensajes(notify)).not.toMatch(/Prueba/);
  });

  it('guardada con una expulsión lo dice, y el número sale de expulsadas.length', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue(
      guardadaCon(
        { ...bench(), number: 10 },
        {
          expulsadas: [
            { id: 'a', number: 1, game_name: 'Palworld', timestamp: '2026-01-01 10:00:00' },
          ],
          total_tras_guardar: 10,
        }
      )
    );
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    expect(mensajes(notify)).toMatch(/Se retiró una grabación antigua del historial\./);
  });

  it('guardada con varias expulsiones: N es el número real devuelto', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue(
      guardadaCon(
        { ...bench(), number: 10 },
        {
          expulsadas: [
            { id: 'a', number: 1, game_name: 'Palworld', timestamp: '2026-01-01 10:00:00' },
            { id: 'b', number: 2, game_name: 'Palworld', timestamp: '2026-01-02 10:00:00' },
            { id: 'c', number: null, game_name: 'Palworld', timestamp: '2026-01-03 10:00:00' },
          ],
          total_tras_guardar: 10,
        }
      )
    );
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    expect(mensajes(notify)).toMatch(/Se retiraron 3 grabaciones antiguas del historial\./);
  });

  it('historial local lleno y cero expulsiones: no anuncia ningún borrado', async () => {
    const notify = vi.fn();
    // Diez grabaciones locales, que es el límite que antes disparaba el aviso falso.
    loadBenchmarksForGame.mockResolvedValue(
      Array.from({ length: 10 }, (_, i) => ({ ...bench(), id: `b${i}`, number: i + 1 }))
    );
    saveBenchmark.mockResolvedValue(guardadaCon({ ...bench(), number: 11 }));
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toHaveLength(10));

    await result.current.analyze('/tmp/log.csv', '', 0);

    // La lista local NO demuestra una expulsión: lo dice Rust o no se dice.
    expect(mensajes(notify)).not.toMatch(/retir|borr/i);
    expect(mensajes(notify)).toMatch(/Grabación guardada como Prueba 11\./);
  });

  it('historial local vacío y expulsiones reales: las anuncia igual', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue(
      guardadaCon(
        { ...bench(), number: 10 },
        {
          expulsadas: [
            { id: 'a', number: 1, game_name: 'Palworld', timestamp: '2026-01-01 10:00:00' },
          ],
          total_tras_guardar: 10,
        }
      )
    );
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    expect(mensajes(notify)).toMatch(/Se retiró una grabación antigua del historial\./);
  });

  it('duplicada numerada: lo dice y no confirma un guardado nuevo', async () => {
    const notify = vi.fn();
    const existente = { ...bench(), number: 7 };
    saveBenchmark.mockResolvedValue({ estado: 'duplicada', existente });
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    expect(salida).toEqual({ estado: 'duplicada', existente });
    expect(mensajes(notify)).toMatch(/ya está guardada como Prueba 7\./);
    // Nada de «✓ Grabación guardada» ni aviso de origen: no se guardó nada nuevo.
    expect(mensajes(notify)).not.toMatch(/Grabación guardada/);
    expect(mensajes(notify)).not.toMatch(/Comando tomado|Sin comando registrado/);
  });

  it('duplicada sin número: mensaje de historial, sin inventar Prueba N', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue({
      estado: 'duplicada',
      existente: { ...bench(), number: null },
    });
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    expect(mensajes(notify)).toMatch(/ya está guardada en el historial\./);
    expect(mensajes(notify)).not.toMatch(/Prueba/);
  });

  it('fuera de retención: resultado terminal y aviso sin confirmación de guardado', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue({ estado: 'fuera_de_retencion' });
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    expect(salida).toEqual({ estado: 'fuera_de_retencion' });
    expect(mensajes(notify)).toMatch(/No se guardó: queda fuera de las grabaciones más recientes/);
    expect(mensajes(notify)).not.toMatch(/Grabación guardada/);
  });

  it('rechazo técnico de saveBenchmark: null y motivo', async () => {
    const notify = vi.fn();
    saveBenchmark.mockRejectedValue('permiso denegado');
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    expect(salida).toBeNull();
    expect(mensajes(notify)).toBe('No se pudo guardar la grabación: permiso denegado');
  });

  it('fallo de análisis previo al guardado: null y no se llama a saveBenchmark', async () => {
    const notify = vi.fn();
    analyzeMangohudLog.mockRejectedValue('CSV ilegible');
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    expect(salida).toBeNull();
    expect(saveBenchmark).not.toHaveBeenCalled();
    expect(mensajes(notify)).toBe('No se pudo guardar la grabación: CSV ilegible');
  });

  it('ruta vacía: null y no se analiza nada', async () => {
    const notify = vi.fn();
    const { result } = renderHook(() => useBenchmarks({ currentAppid: 1623730, onNotify: notify }));
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('   ', '', 0);

    expect(salida).toBeNull();
    expect(analyzeMangohudLog).not.toHaveBeenCalled();
    expect(mensajes(notify)).toMatch(/Ingresa la ruta del log/);
  });

  it('guardada seguida de fallo de refresco: conserva resultado, historial y estado error', async () => {
    const notify = vi.fn();
    const previas = [{ ...bench(), id: 'prev1', number: 1 }];
    loadBenchmarksForGame.mockResolvedValueOnce(previas);
    saveBenchmark.mockResolvedValue(guardadaCon({ ...bench(), number: 2 }));

    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    // Se espera la carga inicial de verdad antes de programar el fallo de la siguiente.
    await waitFor(() => expect(result.current.benchmarks).toHaveLength(1));
    await waitFor(() => expect(result.current.error).toBeNull());

    loadBenchmarksForGame.mockRejectedValueOnce('disco ocupado');

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    // La persistencia está confirmada: el fallo de refresco no la convierte en null.
    expect(salida?.estado).toBe('guardada');
    expect(mensajes(notify)).toMatch(/no se pudo actualizar el historial/i);
    expect(mensajes(notify)).not.toMatch(/No se pudo guardar la grabación/);
    // El historial anterior no se borra y el error de lectura queda visible.
    expect(result.current.benchmarks).toEqual(previas);
    await waitFor(() => expect(result.current.error).toMatch(/disco ocupado/));
  });

  it('el precheck de duplicados ya no se consulta al guardar', async () => {
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld' })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/log.csv', '', 0);

    // La decisión es de Rust: dos fuentes podían contradecirse.
    expect(isLogAlreadySaved).not.toHaveBeenCalled();
  });

  it('un estado desconocido se devuelve como null, no como guardado', async () => {
    const notify = vi.fn();
    saveBenchmark.mockResolvedValue({ estado: 'estado_del_futuro' });
    const { result } = renderHook(() =>
      useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', onNotify: notify })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    const salida = await result.current.analyze('/tmp/log.csv', '', 0);

    expect(salida).toBeNull();
    expect(mensajes(notify)).toMatch(/No se pudo confirmar el resultado del guardado\./);
    expect(mensajes(notify)).not.toMatch(/Grabación guardada/);
  });

  it('usa el contextoParaJuego actualizado cuando cambia entre renders', async () => {
    const primero = vi.fn().mockResolvedValue({ appidReal: 1, correspondeAlJuego: true });
    const segundo = vi.fn().mockResolvedValue({ appidReal: 2, correspondeAlJuego: true });

    const { result, rerender } = renderHook(
      ({ fn }) => useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld', contextoParaJuego: fn }),
      { initialProps: { fn: primero } }
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    rerender({ fn: segundo });

    await result.current.analyze('/tmp/log.csv', '', 0);

    // Faltaba en las dependencias: el callback podía quedarse con el viejo.
    expect(segundo).toHaveBeenCalledTimes(1);
    expect(primero).not.toHaveBeenCalled();
  });

  it('analyzing se restaura después de cada clase de resultado', async () => {
    const casos: Array<[string, unknown]> = [
      ['guardada', guardadaCon(bench())],
      ['duplicada', { estado: 'duplicada', existente: bench() }],
      ['fuera_de_retencion', { estado: 'fuera_de_retencion' }],
      ['desconocido', { estado: 'otro' }],
      ['rechazo', null],
    ];
    for (const [, respuesta] of casos) {
      if (respuesta === null) {
        saveBenchmark.mockRejectedValue('boom');
      } else {
        saveBenchmark.mockResolvedValue(respuesta);
      }
      const { result } = renderHook(() =>
        useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld' })
      );
      await waitFor(() => expect(result.current.benchmarks).toEqual([]));

      await result.current.analyze('/tmp/log.csv', '', 0);

      // Pase lo que pase, el botón no se queda bloqueado.
      await waitFor(() => expect(result.current.analyzing).toBe(false));
      cleanup();
    }
  });
});

/**
 * R03: el origen `historico` en el flujo automático.
 *
 * Defecto real de CachyOS: con la app en la biblioteca (sin ficha abierta) y una grabación
 * de un juego que no está abierto, el comando se recupera del historial de pruebas y el
 * frontend lo etiqueta como `historico`. Esa etiqueta la rechazaba Rust al deserializar los
 * argumentos del IPC, así que la recogida agotaba sus tres intentos sin aviso.
 *
 * La corrección de Rust se acredita en `src-tauri/src/benchmarks.rs`. Las pruebas Rust son
 * las que demuestran el contrato. Aquí se fija el **contrato del frontend**: que en ese
 * escenario se envía exactamente `'historico'`, que es lo que Rust ya acepta.
 */
describe('useBenchmarks: origen histórico (R03)', () => {
  it('desde la biblioteca, sin juego abierto, envía origen historico y el comando del historial', async () => {
    ultimoComandoRegistrado.mockResolvedValue('mesa_glthread=true mangohud %command%');
    // El CSV de MangoHud no trae AppID: llega a 0 y la identidad va por nombre.
    analyzeMangohudLog.mockResolvedValue({ ...bench(), game_name: '7DaysToDie', appid: 0 });

    // Sin `currentAppid` ni `hayJuegoAbierto`: Thoriapp está en la biblioteca.
    const { result } = renderHook(() =>
      useBenchmarks({
        comandoParaJuego: (juego) => {
          expect(juego.appid).toBe(0); // el CSV no trae AppID
          return Promise.resolve('mesa_glthread=true mangohud %command%');
        },
      })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/7DaysToDie_2026-12-03_15-42-18.csv', '', 0);
    await waitFor(() => expect(result.current.analyzing).toBe(false));

    const llamadas = saveBenchmark.mock.calls;
    const payload = llamadas[llamadas.length - 1][0] as {
      origenComando?: string;
      launchCommand?: string;
    };
    expect(payload.origenComando).toBe('historico');
    expect(payload.launchCommand).toBe('mesa_glthread=true mangohud %command%');
  });

  it('una grabación vieja del mismo juego no se atribuye la configuración actual (regresión conservada)', async () => {
    // Regresión de la sección 14: aunque la ficha esté abierta, una grabación de hace días
    // no hereda el comando de hoy. Se comprueba que la corrección de R03 no la relajó.
    const viejo: Benchmark = {
      ...bench(),
      game_name: 'Palworld',
      appid: 1623730,
      timestamp: '2026-11-20 09:00:00',
    };
    analyzeMangohudLog.mockResolvedValue(viejo);
    saveBenchmark.mockResolvedValue(guardadaCon(viejo));

    const { result } = renderHook(() =>
      useBenchmarks({
        currentAppid: 1623730,
        currentGameName: 'Palworld',
        currentLaunchCommand: PALWORLD,
      })
    );
    await waitFor(() => expect(result.current.benchmarks).toEqual([]));

    await result.current.analyze('/tmp/viejo.csv', '', 0);
    await waitFor(() => expect(result.current.analyzing).toBe(false));

    const llamadas = saveBenchmark.mock.calls;
    const payload = llamadas[llamadas.length - 1][0] as { launchCommand?: string };
    expect(payload.launchCommand).toBe('');
  });
});


describe('VIS-02: escrituras contextuales actualizan el total global', () => {
  it('relee el global tras guardar y tras cada modalidad de borrado, sin contar la lista del juego', async () => {
    let global = Array.from({ length: 5 }, (_, i) => ({ ...bench(), id: `g${i}` }));
    const contextual = [bench()];
    // El mock histórico de este archivo comparte la función para ambas lecturas;
    // el argumento distingue inequívocamente la contextual de la global.
    loadBenchmarksForGame.mockImplementation(async (juego?: unknown) => juego ? contextual : global);
    const contador = renderHook(useRecuentoDeBenchmarks);
    const ficha = renderHook(() => useBenchmarks({ currentAppid: 1623730, currentGameName: 'Palworld' }));
    await waitFor(() => {
      expect(contador.result.current).toBe(5);
      expect(ficha.result.current.benchmarks).toEqual(contextual);
    });
    saveBenchmark.mockImplementationOnce(async () => {
      global = [...global, { ...bench(), id: 'nueva' }];
      return guardadaCon(bench(), { total_tras_guardar: 2 });
    });
    await act(async () => { await ficha.result.current.analyze('/tmp/vis-02.csv', '', 0); });
    await waitFor(() => expect(contador.result.current).toBe(6));
    deleteBenchmark.mockReset().mockImplementationOnce(async () => { global = global.slice(1); });
    await act(async () => { await ficha.result.current.remove('g0'); });
    await waitFor(() => expect(contador.result.current).toBe(5));
    deleteBenchmarksForGame.mockReset().mockImplementationOnce(async () => {
      global = global.slice(2);
      return 2;
    });
    await act(async () => { await ficha.result.current.removeAllForGame(); });
    await waitFor(() => expect(contador.result.current).toBe(3));
    deleteAllBenchmarks.mockReset().mockImplementationOnce(async () => { global = []; });
    await act(async () => { await ficha.result.current.removeAll(); });
    await waitFor(() => expect(contador.result.current).toBe(0));
  });
});
