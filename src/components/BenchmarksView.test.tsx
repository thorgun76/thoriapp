import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { BenchmarksView, evidenciaCorrespondeAlPar } from './BenchmarksView';

// El backend no existe en los tests: se simula lo que devuelven los comandos.
vi.mock('../lib/api', () => ({
  api: {
    checkMangohudInstalled: vi.fn().mockResolvedValue(true),
    getMangohudLogDuration: vi.fn().mockResolvedValue(60),
    loadBenchmarks: vi.fn().mockResolvedValue([]),
    loadBenchmarksForGame: vi.fn().mockResolvedValue([]),
    // El grupo por juego lo decide Rust: en los tests se simula su respuesta.
    benchmarksDelMismoJuego: vi.fn(async (h: any[]) => h),
    // Agrupación para el desplegable de juego. Por defecto devuelve **una** entrada con lo
    // que responda `benchmarksDelMismoJuego`, para que los tests que simulan el grupo de
    // Rust sigan viendo exactamente ese grupo y no se pinte un desplegable de más.
    juegosDelHistorial: vi.fn(async (h: any[]) => {
      const grupo = await (api as any).benchmarksDelMismoJuego(h);
      return grupo.length
        ? [{ appid: grupo[0].appid ?? 0, etiqueta: grupo[0].game_name ?? 'Juego', benchmarks: grupo }]
        : [];
    }),
    loadComparisons: vi.fn().mockResolvedValue([]),
    // El IPC de grupo devuelve `{ metricas, evaluacion }`; el estado lo decide Rust.
    compareBenchmarkGroups: vi.fn().mockResolvedValue({
      metricas: [
        {
          version_metodologia: 1,
          metric: 'avg_fps',
          veredicto: 'mejora',
          referencia: { presentadas: 1, validas: 1 },
          candidata: { presentadas: 1, validas: 1 },
          mediana_referencia: 55,
          mediana_candidata: 60,
          change_percent: 9,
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
    }),
    detectMangohudLogPath: vi.fn().mockResolvedValue('/tmp/MangoHud'),
    openUrl: vi.fn().mockResolvedValue(undefined),
    getShaderCache: vi.fn().mockResolvedValue(null),
    // Borrado: se espían para poder comprobar que se llama al del alcance correcto y no a
    // `deleteAllBenchmarks`, que vaciaría el historial de todos los juegos.
    deleteBenchmarksForGame: vi.fn().mockResolvedValue(3),
    deleteAllBenchmarks: vi.fn().mockResolvedValue(undefined),
    deleteBenchmark: vi.fn().mockResolvedValue(undefined),
    // C.1.D.1.B: el guardado devuelve el desenlace que decide Rust. Por defecto, una
    // grabación guardada: es lo que esperaba el contrato antiguo (devolvía el Benchmark).
    analyzeMangohudLog: vi.fn().mockResolvedValue({
      id: 'nuevo',
      game_name: 'Palworld',
      appid: 0,
      launch_command: '',
    }),
    saveBenchmark: vi.fn().mockResolvedValue({
      estado: 'guardada',
      grabacion: { id: 'nuevo', game_name: 'Palworld', appid: 0, launch_command: '', number: 1 },
      expulsadas: [],
      total_tras_guardar: 1,
    }),
    fijarPistaDeJuego: vi.fn().mockResolvedValue(undefined),
    ultimoComandoRegistrado: vi.fn().mockResolvedValue(null),
    steamLaunchOptionsParaJuego: vi.fn().mockResolvedValue(null),
    // Guardado automático: por defecto no hay grabaciones nuevas en la carpeta.
    scanNewMangohudLogs: vi.fn().mockResolvedValue([]),
    markLogsProcessed: vi.fn().mockResolvedValue(undefined),
    // Identidad resuelta por Rust. Por defecto, todo comparable: es lo que hacían estas
    // pruebas antes de que la comparación dependiera del mapa de identidades. Los tests que
    // necesitan una grabación pendiente lo sobreescriben.
    identidadesDelHistorial: vi.fn(async (h: any[]) => {
      const mapa: Record<string, any> = {};
      for (const b of h) {
        mapa[b.id] = {
          pertenencia: 'acreditada',
          se_muestra: true,
          comparable: true,
          aviso: '',
          explicacion: '',
        };
      }
      return mapa;
    }),
  },
}));

// `openExternal` llama a api.openUrl: se comprueba contra el mismo mock.
import { api } from '../lib/api';

const MANGOHUD_URL = 'https://github.com/flightlessmango/MangoHud';

beforeEach(() => {
  vi.clearAllMocks();
  // `clearAllMocks` borra llamadas pero no la implementación: un test que simula un
  // fallo de lectura dejaría el mock roto para el siguiente. Se restaura aquí.
  (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([]);
  (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([]);
  (api.benchmarksDelMismoJuego as ReturnType<typeof vi.fn>).mockImplementation(
    async (h: unknown[]) => h
  );
  localStorage.clear();
  (api.identidadesDelHistorial as ReturnType<typeof vi.fn>).mockImplementation(
    async (h: { id: string }[]) => {
      const mapa: Record<string, unknown> = {};
      for (const b of h) {
        mapa[b.id] = {
          pertenencia: 'acreditada',
          se_muestra: true,
          comparable: true,
          aviso: '',
          explicacion: '',
        };
      }
      return mapa;
    }
  );
});

afterEach(cleanup);

describe('BenchmarksView: requisito de MangoHud', () => {
  it('dice que la grabación la hace MangoHud y enlaza a su instalación', async () => {
    // Sin este aviso, la pantalla pedía "pulsa Shift + F2" a gente que no tiene
    // MangoHud instalado, y el atajo simplemente no hacía nada.
    render(<BenchmarksView />);

    expect(await screen.findByText(/La grabación la hace/i)).toBeTruthy();
    expect(screen.getByRole('button', { name: /Cómo instalar MangoHud/i })).toBeTruthy();
  });

  it('abre la documentación de MangoHud al pulsar el enlace', async () => {
    render(<BenchmarksView />);

    fireEvent.click(await screen.findByRole('button', { name: /Cómo instalar MangoHud/i }));

    await waitFor(() => {
      expect(api.openUrl).toHaveBeenCalledWith(MANGOHUD_URL);
    });
  });

  it('enseña los comandos de instalación cuando MangoHud no está presente', async () => {
    vi.mocked(api.checkMangohudInstalled).mockResolvedValue(false);

    render(<BenchmarksView />);

    expect(await screen.findByText('MangoHud no está instalado')).toBeTruthy();
    expect(screen.getByText('sudo apt install mangohud')).toBeTruthy();
    expect(screen.getByRole('button', { name: /Guía paso a paso/i })).toBeTruthy();
  });

  it('no enseña el aviso de instalación cuando MangoHud sí está', async () => {
    // Se fija explícitamente: el test anterior cambió la respuesta del mock.
    vi.mocked(api.checkMangohudInstalled).mockResolvedValue(true);

    render(<BenchmarksView />);

    // Se espera a que la detección termine antes de asegurar que no aparece.
    await waitFor(() => expect(api.checkMangohudInstalled).toHaveBeenCalled());
    expect(screen.queryByText('MangoHud no está instalado')).toBeNull();
  });

  // ── Subfase 5.1: el historial ilegible se dice, no se pinta como «vacío» ──

  it('s51 avisa cuando no se pudo leer el historial de benchmarks', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockRejectedValue(
      'El historial de benchmarks está dañado (expected value at line 1). No se ha modificado nada en disco.'
    );

    render(<BenchmarksView />);

    const alerta = await screen.findByRole('alert');
    expect(alerta.textContent).toContain('No se pudo leer el historial');
    expect(alerta.textContent).toContain('dañado');
  });

  it('s51 sin error de lectura no aparece ningún aviso', async () => {
    render(<BenchmarksView />);

    // Se espera a que la carga termine para no confundir «todavía no» con «no hay».
    await screen.findByText(/La grabación la hace/i);
    await waitFor(() => expect(api.loadBenchmarks).toHaveBeenCalled());
    expect(screen.queryByText(/No se pudo leer el historial/)).toBeNull();
  });
});

/**
 * Subfase 5.2: la configuración solo se atribuye al juego de la grabación.
 *
 * La vista no llama al backend al montarse (no analiza sola), así que la protección se
 * comprueba sobre el contexto que se construye: se monta con un juego abierto y se mira
 * qué se le ofrece al guardar un CSV de ese juego y de otro.
 */
describe('BenchmarksView: contexto de captura (Prueba 12)', () => {
  const abierta = {
    appid: 251570,
    gameName: '7 Days to Die',
    perfilId: 'p-7dtd',
    perfilNombre: 'Estable',
    comando: 'gamemoderun %command%',
    modoProton: true,
  };

  const completo = {
    id: 'b1',
    profile_id: '',
    game_name: '7 Days to Die',
    appid: 251570,
    timestamp: '2026-11-24 19:20:05',
    duration_seconds: 60,
    avg_fps: 60,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 40,
    max_fps: 80,
    min_fps: 30,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 20,
    total_frames: 600,
    notes: null,
    number: 1,
    snapshot: null,
  };

  it('s52 la instantánea de la prueba más reciente se ofrece en la vista', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([completo]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([completo]);

    render(
      <BenchmarksView
        currentAppid={251570}
        currentGameName={'7 Days to Die'}
        currentLaunchCommand="gamemoderun %command%"
        contextoDelJuegoAbierto={abierta}
      />
    );

    // Un benchmark antiguo se anuncia como sin instantánea, no se rellena.
    expect(await screen.findByText('Instantánea no disponible')).toBeTruthy();
  });
});

/**
 * Alcance de la pestaña general (cierre de 5.3).
 *
 * «Benchmarks» no es solo la ficha de un juego: sin juego abierto enseña el historial de
 * **todos** los juegos, y con juego abierto se limita a uno. El encabezado y el borrado
 * estaban escritos como si siempre hubiera un solo juego.
 */
describe('BenchmarksView · alcance del historial', () => {
  function prueba(id: string, appid: number, nombre: string): any {
    return {
      id,
      profile_id: '',
      game_name: nombre,
      appid,
      timestamp: `2026-11-2${id.slice(-1)} 10:00:00`,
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
      number: 1,
      snapshot: null,
      launch_command: '%command%',
    };
  }

  const ocho = [
    ...Array.from({ length: 5 }, (_, i) => prueba(`p${i}`, 1623730, 'Palworld')),
    ...Array.from({ length: 3 }, (_, i) => prueba(`d${i}`, 4623570, 'Deskrawl')),
  ];

  it('sin juego abierto el historial es de todos los juegos, y lo dice', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(ocho);
    render(<BenchmarksView />);

    expect(await screen.findByText('Historial de todos los juegos')).toBeTruthy();
    // El texto antiguo afirmaba un alcance que los datos no tenían.
    expect(screen.queryByText('Historial de este juego')).toBeNull();
    expect(screen.getByText('8')).toBeTruthy();
  });

  /**
   * Aislamiento por juego (5.4.2.E, comprobaciones previas).
   *
   * Sin juego abierto la pestaña enseña el historial de **todos** los juegos. Eso es
   * correcto para el listado, pero no para comparar: ofrecer una selección que solo puede
   * acabar en «no son del mismo juego» es una trampa. La identidad la sigue decidiendo
   * Rust; aquí solo se deja de ofrecer lo que va a rechazar.
   */
  it('sin juego abierto solo se ofrece el grupo que devuelve Rust', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(ocho);
    // Rust agrupa por su regla (la más reciente es de Deskrawl): solo esas 3.
    (api.benchmarksDelMismoJuego as ReturnType<typeof vi.fn>).mockResolvedValue(
      ocho.filter((b) => b.appid === 4623570)
    );
    render(<BenchmarksView />);
    await screen.findByText('Historial de todos los juegos');

    // Se pidió la agrupación al backend y **no** se dedujo en React.
    await waitFor(() =>
      expect(api.benchmarksDelMismoJuego).toHaveBeenCalledWith(ocho)
    );
    const refs = await screen.findAllByLabelText(/como referencia$/);
    expect(refs.length).toBe(3);
    const etiquetas = refs.map((r) => r.getAttribute('aria-label')).join(' ');
    expect(etiquetas).not.toMatch(/Prueba [45]/);
  });

  /**
   * La agrupación es la de Rust, no una reimplementación más estricta: el mismo juego con
   * y sin subtítulo, o una prueba antigua sin AppID, no se descartan.
   */
  it('no reimplementa la identidad: acepta el grupo aunque los nombres difieran', async () => {
    const mixto = [
      prueba('a', 0, 'Deskrawl'),
      prueba('b', 0, 'Deskrawl: Idle ARPG'),
      prueba('c', 0, 'Deskrawl: Idle ARPG'),
    ];
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(mixto);
    (api.benchmarksDelMismoJuego as ReturnType<typeof vi.fn>).mockResolvedValue(mixto);
    render(<BenchmarksView />);
    await screen.findByText('Historial de todos los juegos');
    expect((await screen.findAllByLabelText(/como referencia$/)).length).toBe(3);
  });

  it('con juego abierto solo se ofrecen las pruebas de ese juego', async () => {
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(
      ocho.filter((b) => b.appid === 4623570)
    );
    render(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);
    await screen.findByText('Historial de este juego');
    expect(screen.queryAllByLabelText(/como referencia$/).length).toBe(3);
  });

  it('al cambiar de juego con una selección activa no queda una mezcla', async () => {
    // Juego abierto: Palworld. Se marca una selección válida.
    const palworld = ocho.filter((b) => b.appid === 1623730);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(palworld);
    const { rerender } = render(
      <BenchmarksView currentAppid={1623730} currentGameName="Palworld" />
    );
    await screen.findByText('Historial de este juego');
    fireEvent.click(screen.getAllByLabelText(/como referencia$/)[0]);

    // Cambia el juego abierto a Deskrawl: el historial es otro y la selección antigua
    // no puede sobrevivir apuntando a ids que ya no están.
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(
      ocho.filter((b) => b.appid === 4623570)
    );
    rerender(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);
    await screen.findByText('Historial de este juego');

    // Ninguna marca de referencia queda pulsada en el nuevo historial.
    const pulsadas = screen
      .queryAllByLabelText(/como referencia$/)
      .filter((r) => r.getAttribute('aria-pressed') === 'true');
    expect(pulsadas.length).toBe(0);
  });

  it('con juego abierto el historial es de ese juego, y lo dice', async () => {
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(
      ocho.filter((b) => b.appid === 4623570)
    );
    render(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);

    expect(await screen.findByText('Historial de este juego')).toBeTruthy();
    expect(screen.queryByText('Historial de todos los juegos')).toBeNull();
  });

  it('la confirmación de borrado describe el alcance real de lo que borra', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(ocho);
    render(<BenchmarksView />);

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todo el historial/i }));
    // Dice cuántos juegos y cuántas grabaciones: no «de este juego» cuando son dos.
    expect(await screen.findByText(/los 2 juegos del historial/)).toBeTruthy();
    expect(screen.queryByText(/Los demás juegos no se tocan/)).toBeNull();
  });

  it('desde un juego concreto no borra el historial de los demás', async () => {
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(
      ocho.filter((b) => b.appid === 4623570)
    );
    render(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);

    fireEvent.click(await screen.findByRole('button', { name: /^Borrar historial$/i }));
    // El botón de confirmar se llama igual que el de abrir: hay que buscarlo dentro del
    // diálogo, no en toda la pantalla.
    const dialogo = (await screen.findByRole('dialog')) as HTMLElement;
    const confirmar = within(dialogo).getByRole('button', { name: /^Borrar historial$/i });
    fireEvent.click(confirmar);

    // Lo grave que había: llamaba a `deleteAllBenchmarks` y se llevaba Palworld por delante.
    await vi.waitFor(() => expect(api.deleteBenchmarksForGame).toHaveBeenCalled());
    expect(api.deleteAllBenchmarks).not.toHaveBeenCalled();
  });
});

/**
 * C.1.D.1.A · Las confirmaciones de borrado dicen la verdad sobre las comparaciones.
 *
 * Las comparaciones guardadas son documentos históricos autónomos: embuten copia completa de
 * las dos grabaciones y **no** se borran al borrar el historial. Antes el texto decía «se
 * borrarán todas las pruebas guardadas», que se lee como si también se fueran los informes de
 * «Mis pruebas». Estas pruebas fijan que la confirmación lo aclara, en los dos alcances.
 */
describe('BenchmarksView · las confirmaciones avisan de que las comparaciones se conservan', () => {
  function prueba(id: string, appid: number, nombre: string): any {
    return {
      id,
      profile_id: '',
      game_name: nombre,
      appid,
      timestamp: '2026-11-25 10:00:00',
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
      number: 1,
      snapshot: null,
      launch_command: '%command%',
    };
  }

  const historial = [
    prueba('p0', 1623730, 'Palworld'),
    prueba('p1', 1623730, 'Palworld'),
    prueba('d0', 4623570, 'Deskrawl'),
    prueba('d1', 4623570, 'Deskrawl'),
  ];

  beforeEach(() => {
    vi.clearAllMocks();
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(historial);
  });

  it('borrar todo el historial aclara que las comparaciones guardadas se conservan', async () => {
    render(<BenchmarksView />);

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todo el historial/i }));

    // El aviso de conservación aparece en el diálogo de confirmación.
    expect(await screen.findByText(/comparaciones que hayas guardado en «Mis pruebas» se conservan/i))
      .toBeTruthy();
  });

  it('borrar el historial de un juego también lo aclara', async () => {
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(
      historial.filter((b) => b.appid === 4623570)
    );
    render(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);

    fireEvent.click(await screen.findByRole('button', { name: /^Borrar historial$/i }));

    expect(await screen.findByText(/comparaciones que hayas guardado en «Mis pruebas» se conservan/i))
      .toBeTruthy();
  });

  it('en un juego con una grabación pendiente no anuncia el total del historial', async () => {
    // Caso real de la validación: Prueba 1 pendiente, Pruebas 2 y 5 acreditadas. El motor
    // borró 2 y conservó la 1, pero el diálogo anunciaba las 3.
    const delJuego = [
      { ...prueba('p1', 4623570, 'Deskrawl'), number: 1 },
      { ...prueba('p2', 4623570, 'Deskrawl'), number: 2 },
      { ...prueba('p5', 4623570, 'Deskrawl'), number: 5 },
    ];
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(delJuego);
    (api.identidadesDelHistorial as ReturnType<typeof vi.fn>).mockResolvedValue({
      p1: {
        pertenencia: 'pendiente',
        se_muestra: true,
        comparable: false,
        aviso: 'Identidad pendiente de confirmar',
        explicacion: 'La grabación está conservada, pero todavía no se puede utilizar en comparaciones.',
      },
      p2: {
        pertenencia: 'acreditada', se_muestra: true, comparable: true, aviso: '', explicacion: '',
      },
      p5: {
        pertenencia: 'acreditada', se_muestra: true, comparable: true, aviso: '', explicacion: '',
      },
    });
    render(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);

    fireEvent.click(await screen.findByRole('button', { name: /^Borrar historial$/i }));
    const dialogo = (await screen.findByRole('dialog')) as HTMLElement;
    const texto = dialogo.textContent ?? '';

    expect(texto).toContain('Prueba 1 se conservará porque su identidad está pendiente');
    expect(texto).not.toMatch(/Se eliminarán las \d+ grabaciones/);
    expect(texto).toContain('«Mis pruebas» se conservan');
    expect(texto).toContain('otros juegos');
  });

  it('la confirmación no promete que se borrarán las comparaciones guardadas', async () => {
    render(<BenchmarksView />);

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todo el historial/i }));

    // El texto viejo decía «Se borrarán todas las pruebas guardadas», que se leía como si
    // también desaparecieran los informes. Ya no puede volver.
    expect(screen.queryByText(/Se borrarán todas las pruebas guardadas\./i)).toBeNull();
  });
});

/**
 * Desplegable de juego en la tarjeta «Comparar grupos de pruebas».
 *
 * El defecto que estas pruebas fijan: sin juego abierto, el historial mezcla juegos y la
 * tarjeta recibía **solo** el grupo que devolvía Rust (el del juego más reciente). No había
 * forma de mirar los demás, y con fixtures mal fechados el juego «más reciente» ni siquiera
 * era el esperado.
 */
describe('BenchmarksView · desplegable de juego para comparar grupos', () => {
  function prueba(id: string, appid: number, nombre: string, dia: number): any {
    return {
      id,
      profile_id: '',
      game_name: nombre,
      appid,
      timestamp: `2026-11-${String(dia).padStart(2, '0')} 10:00:00`,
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
      number: dia,
      snapshot: null,
      launch_command: '%command%',
    };
  }

  // Tres juegos, con ALFA y ZETA teniendo cada uno 3 grabaciones (mínimo para comparar).
  const alfa = [1, 2, 3].map((d) => prueba(`a${d}`, 900001, 'SINTETICO ALFA', d));
  const zeta = [4, 5, 6].map((d) => prueba(`z${d}`, 900002, 'SINTETICO ZETA', d));
  // GAMMA tiene 4 para que los recuentos **distingan** un juego de otro: con dos juegos del
  // mismo tamaño, contar no demuestra qué juego se está mirando.
  const gamma = [7, 8, 9, 10].map((d) => prueba(`g${d}`, 900003, 'SINTETICO GAMMA', d));
  const historial = [...alfa, ...zeta, ...gamma];

  /**
   * Simula la agrupación de Rust: ZETA es la más reciente, así que va primero.
   */
  function mockJuegos() {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(historial);
    (api.benchmarksDelMismoJuego as ReturnType<typeof vi.fn>).mockResolvedValue(zeta);
    (api.juegosDelHistorial as ReturnType<typeof vi.fn>).mockResolvedValue([
      { appid: 900002, etiqueta: 'SINTETICO ZETA', benchmarks: zeta },
      { appid: 900001, etiqueta: 'SINTETICO ALFA', benchmarks: alfa },
      { appid: 900003, etiqueta: 'SINTETICO GAMMA', benchmarks: gamma },
    ]);
  }

  it('ofrece un desplegable con los juegos del historial', async () => {
    mockJuegos();
    render(<BenchmarksView />);

    const combo = await screen.findByLabelText('Juego');
    const opciones = Array.from(combo.querySelectorAll('option')).map((o) => o.textContent);
    expect(opciones).toHaveLength(3);
    expect(opciones.join(' ')).toContain('SINTETICO ALFA');
    expect(opciones.join(' ')).toContain('SINTETICO ZETA');
    // Se agenda el número de grabaciones, para no ofrecer un juego sin pruebas.
    expect(opciones.join(' ')).toContain('3 pruebas');
    expect(opciones.join(' ')).toContain('4 pruebas');
  });

  it('preselecciona el juego que devuelve Rust, no el primero del archivo', async () => {
    mockJuegos();
    render(<BenchmarksView />);

    const combo = (await screen.findByLabelText('Juego')) as HTMLSelectElement;
    // ZETA es el de actividad más reciente según Rust.
    expect(combo.selectedOptions[0].textContent).toContain('SINTETICO ZETA');
    // Y la lista de grabaciones es la de ZETA, no la de ALFA.
    const refs = await screen.findAllByLabelText(/como referencia$/);
    expect(refs.length).toBe(zeta.length);
  });

  it('al cambiar de juego muestra solo las grabaciones de ese juego', async () => {
    mockJuegos();
    render(<BenchmarksView />);

    const combo = (await screen.findByLabelText('Juego')) as HTMLSelectElement;
    fireEvent.change(combo, { target: { value: '900001\u0000SINTETICO ALFA' } });

    // Se comprueba el **contenido**: contar grabaciones no distingue un juego de otro si
    // los dos tienen el mismo número.
    await waitFor(() => {
      const etiquetas = screen
        .getAllByLabelText(/como referencia$/)
        .map((b) => b.getAttribute('aria-label'))
        .join(' ');
      expect(etiquetas).toContain('Prueba 1');
      expect(etiquetas).not.toContain('Prueba 4');
    });
  });

  it('cambiar de juego limpia la selección y el resultado anteriores', async () => {
    mockJuegos();
    render(<BenchmarksView />);

    // Se marca una referencia de ZETA.
    const refZ = await screen.findByLabelText(/Prueba 4 como referencia$/);
    fireEvent.click(refZ);
    await waitFor(() =>
      expect(screen.getByLabelText(/Prueba 4 como referencia$/).getAttribute('aria-pressed')).toBe(
        'true'
      )
    );

    // Al pasar a ALFA la marca desaparece: pertenecía a otras grabaciones.
    fireEvent.change(screen.getByLabelText('Juego') as HTMLSelectElement, {
      target: { value: '900001\u0000SINTETICO ALFA' },
    });
    // Se vuelve al juego original: la marca de ZETA **no** puede reaparecer. Si al cambiar
    // de juego solo se ocultara la selección (sin limpiarla), volver la restauraría, que es
    // justo lo que el usuario no ha pedido.
    await waitFor(() => expect(screen.queryByLabelText(/Prueba 1 como referencia$/)).toBeTruthy());
    fireEvent.change(screen.getByLabelText('Juego') as HTMLSelectElement, {
      target: { value: '900002\u0000SINTETICO ZETA' },
    });
    await waitFor(() => expect(screen.queryByLabelText(/Prueba 4 como referencia$/)).toBeTruthy());
    expect(
      screen.getByLabelText(/Prueba 4 como referencia$/).getAttribute('aria-pressed')
    ).toBe('false');
  });

  it('no pinta desplegable si solo hay un juego: sería un control inútil', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue(alfa);
    (api.benchmarksDelMismoJuego as ReturnType<typeof vi.fn>).mockResolvedValue(alfa);
    (api.juegosDelHistorial as ReturnType<typeof vi.fn>).mockResolvedValue([
      { appid: 900001, etiqueta: 'SINTETICO ALFA', benchmarks: alfa },
    ]);
    render(<BenchmarksView />);

    await screen.findByText('Comparar pruebas');
    expect(screen.queryByLabelText('Juego')).toBeNull();
  });
});

/**
 * C.1.D.1.B: los dos consumidores de `analyze` en la vista.
 *
 * Estas pruebas ejercitan el código de producción: se rellena la ruta, se escribe una nota,
 * se pulsa el botón real y se activa el interruptor real del guardado automático. No se
 * replica en un helper la lógica que se pretende verificar; solo se prepara la respuesta de
 * `save_benchmark`, que es lo que decide Rust.
 */
describe('C.1.D.1.B: consumidores de analyze', () => {
  const NOTA = 'Nota escrita por el usuario';

  // Aislamiento: el `beforeEach` general llama a `vi.clearAllMocks()`, que borra las
  // llamadas pero **no** las implementaciones. Una prueba que rechaza el análisis dejaría
  // el mock roto para las siguientes, que entonces nunca llegarían a `saveBenchmark`.
  // `mockReset` (y no `clearAllMocks` global, que afectaría a las pruebas anteriores)
  // elimina además respuestas pendientes de `mockResolvedValueOnce`.
  beforeEach(() => {
    (api.analyzeMangohudLog as ReturnType<typeof vi.fn>).mockReset();
    (api.analyzeMangohudLog as ReturnType<typeof vi.fn>).mockResolvedValue({
      id: 'nuevo',
      game_name: 'Palworld',
      appid: 0,
      launch_command: '',
    });
    (api.saveBenchmark as ReturnType<typeof vi.fn>).mockReset();
    (api.saveBenchmark as ReturnType<typeof vi.fn>).mockResolvedValue({
      estado: 'guardada',
      grabacion: { id: 'nuevo', game_name: 'Palworld', appid: 0, launch_command: '', number: 1 },
      expulsadas: [],
      total_tras_guardar: 1,
    });
    (api.fijarPistaDeJuego as ReturnType<typeof vi.fn>).mockReset();
    (api.fijarPistaDeJuego as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
    (api.ultimoComandoRegistrado as ReturnType<typeof vi.fn>).mockReset();
    (api.ultimoComandoRegistrado as ReturnType<typeof vi.fn>).mockResolvedValue(null);
    (api.steamLaunchOptionsParaJuego as ReturnType<typeof vi.fn>).mockReset();
    (api.steamLaunchOptionsParaJuego as ReturnType<typeof vi.fn>).mockResolvedValue(null);
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockReset();
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockResolvedValue([]);
    (api.markLogsProcessed as ReturnType<typeof vi.fn>).mockReset();
    (api.markLogsProcessed as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  });

  const guardada = {
    estado: 'guardada' as const,
    grabacion: { id: 'nuevo', game_name: 'Palworld', appid: 0, launch_command: '', number: 1 },
    expulsadas: [],
    total_tras_guardar: 1,
  };
  const duplicada = {
    estado: 'duplicada' as const,
    existente: { id: 'previo', game_name: 'Palworld', appid: 0, launch_command: '', number: 3 },
  };
  const fuera = { estado: 'fuera_de_retencion' as const };

  const preparar = (respuesta: unknown) => {
    (api.saveBenchmark as ReturnType<typeof vi.fn>).mockResolvedValue(respuesta);
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([]);
  };

  /** Rellena la ruta y la nota, y pulsa «Analizar y guardar benchmark». */
  const analizarAMano = async () => {
    render(<BenchmarksView />);
    // La ruta es el campo de texto que no es el de notas; se localiza por el placeholder
    // de la nota para no depender del orden de los inputs.
    const boton = await screen.findByRole('button', { name: /Analizar y guardar benchmark/i });
    const inputs = screen.getAllByRole('textbox');
    const campoRuta = inputs.find((i) => (i as HTMLInputElement).placeholder !== 'Ej: Con game-performance activado');
    const campoNota = screen.getByPlaceholderText('Ej: Con game-performance activado');
    if (campoRuta) fireEvent.change(campoRuta, { target: { value: '/tmp/log.csv' } });
    fireEvent.change(campoNota, { target: { value: NOTA } });
    fireEvent.click(boton);
    await waitFor(() => expect(api.saveBenchmark).toHaveBeenCalled());
    return campoNota as HTMLInputElement;
  };

  it('manual, guardada: limpia las notas', async () => {
    preparar(guardada);
    const campoNota = await analizarAMano();
    await waitFor(() => expect(campoNota.value).toBe(''));
  });

  /** Espera al aviso que `useBenchmarks` emite para el desenlace indicado. */
  const esperarAviso = async (texto: string | RegExp) => {
    await screen.findByText(texto);
  };

  it('manual, duplicada: conserva las notas', async () => {
    preparar(duplicada);
    const campoNota = await analizarAMano();
    // Se espera al aviso del desenlace: sin esto la comprobación correría mientras el
    // guardado sigue pendiente y pasaría por casualidad.
    await esperarAviso('Esta grabación ya está guardada como Prueba 3.');
    expect(campoNota.value).toBe(NOTA);
  });

  it('manual, fuera de retención: conserva las notas', async () => {
    preparar(fuera);
    const campoNota = await analizarAMano();
    await esperarAviso(
      'No se guardó: queda fuera de las grabaciones más recientes de este juego.'
    );
    expect(campoNota.value).toBe(NOTA);
  });

  it('manual, fallo técnico: conserva las notas', async () => {
    (api.analyzeMangohudLog as ReturnType<typeof vi.fn>).mockRejectedValue('CSV ilegible');
    render(<BenchmarksView />);
    const boton = await screen.findByRole('button', { name: /Analizar y guardar benchmark/i });
    const inputs = screen.getAllByRole('textbox');
    const campoRuta = inputs.find((i) => (i as HTMLInputElement).placeholder !== 'Ej: Con game-performance activado');
    const campoNota = screen.getByPlaceholderText('Ej: Con game-performance activado') as HTMLInputElement;
    if (campoRuta) fireEvent.change(campoRuta, { target: { value: '/tmp/log.csv' } });
    fireEvent.change(campoNota, { target: { value: NOTA } });
    fireEvent.click(boton);

    // El aviso del fallo prueba que el análisis ya se intentó y terminó.
    await esperarAviso('No se pudo guardar la grabación: CSV ilegible');
    expect(campoNota.value).toBe(NOTA);
    // Sin guardado no hay registro que anotar.
    expect(api.saveBenchmark).not.toHaveBeenCalled();
  });

  // ==================== Recogida automática: presentación del estado confirmado ====================
  //
  // El vigilante ya no vive en esta vista: es global y lo gobierna `App`. Aquí solo se
  // comprueba que la vista **pinta lo que Rust confirmó** y que pide el cambio; la recogida
  // en sí (analizar, marcar, reintentar) se prueba en `useLogWatcher.test.tsx` y en
  // `useRecogidaAutomatica.test.tsx`.

  it('muestra el interruptor apagado si el estado confirmado está apagado', async () => {
    render(
      <BenchmarksView
        recogida={{ activo: false, ultima: null, checking: false, configurar: vi.fn() }}
      />
    );
    const interruptor = await screen.findByRole('switch', {
      name: /Guardar las grabaciones automáticamente/i,
    });
    expect(interruptor.getAttribute('aria-checked')).toBe('false');
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
  });

  it('muestra el interruptor encendido y la última recogida confirmada', async () => {
    const VIGILADA = '/home/thor/.local/share/goverlay/logs';
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: true,
          ultima: 'Palworld · 2026-12-01 10:00:00',
          checking: false,
          // Rust ya confirmó esta carpeta: es lo que permite anunciar vigilancia.
          carpetaConfirmada: VIGILADA,
          configurar: vi.fn(),
        }}
      />
    );
    const interruptor = await screen.findByRole('switch', {
      name: /Guardar las grabaciones automáticamente/i,
    });
    expect(interruptor.getAttribute('aria-checked')).toBe('true');
    expect(screen.getByText(/Palworld · 2026-12-01 10:00:00/)).toBeTruthy();
  });

  it('al pulsar el interruptor pide el cambio, sin adelantar el estado', async () => {
    // Nada de estado optimista: si Rust rechaza activar (por ejemplo, enumeración
    // incompleta), el interruptor no puede quedarse encendido mintiendo.
    const configurar = vi.fn();
    render(
      <BenchmarksView
        recogida={{ activo: false, ultima: null, checking: false, configurar }}
      />
    );
    const interruptor = await screen.findByRole('switch', {
      name: /Guardar las grabaciones automáticamente/i,
    });
    fireEvent.click(interruptor);

    expect(configurar).toHaveBeenCalledWith(true);
    // El estado mostrado sigue siendo el confirmado (apagado) hasta que Rust responda.
    expect(interruptor.getAttribute('aria-checked')).toBe('false');
  });

  it('sin estado de recogida se muestra inactiva, no activada por suposición', async () => {
    render(<BenchmarksView />);
    const interruptor = await screen.findByRole('switch', {
      name: /Guardar las grabaciones automáticamente/i,
    });
    expect(interruptor.getAttribute('aria-checked')).toBe('false');
  });

  // ==================== Ruta mostrada: la vigilada, no la manual ====================
  //
  // Defecto acreditado con capturas reales: el texto decía la ruta del CSV elegido para
  // analizar a mano («.../7DaysToDie_2026-12-03_15-42-18.csv») aunque la carpeta vigilada
  // fuera otra («.../goverlay/logs»).

  it('muestra la carpeta vigilada y no la ruta del CSV del análisis manual', async () => {
    const VIGILADA = '/home/thor/.local/share/goverlay/logs';
    localStorage.setItem(
      'mangohud_log_path',
      '/home/thor/.local/share/goverlay/logs/7DaysToDie_2026-12-03_15-42-18.csv'
    );

    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{ activo: true, ultima: null, checking: false, configurar: vi.fn() }}
      />
    );

    // La carpeta vigilada sigue en su campo específico...
    const campoVigilada = document.querySelector(`input[value="${VIGILADA}"]`);
    expect(campoVigilada).not.toBeNull();
    // ...y la explicación ya no interpola ninguna ruta: ni la vigilada ni el CSV manual.
    const explicacion = screen.getByTestId('explicacion-recogida');
    expect(explicacion.textContent).not.toContain(VIGILADA);
    expect(explicacion.textContent).not.toContain('.csv');
    expect(explicacion.textContent).not.toContain('/home/');
    expect(screen.getByRole('switch', { name: /Guardar las grabaciones/i })).toBeTruthy();
  });

  it('sin carpeta vigilada todavía, no presenta una carpeta provisional como vigilada', async () => {
    render(
      <BenchmarksView
        carpetaVigilada={null}
        recogida={{ activo: false, ultima: null, checking: false, configurar: vi.fn() }}
      />
    );
    // No se inventa ninguna ruta: la explicación es textual y no cita ninguna carpeta.
    const explicacion = screen.getByTestId('explicacion-recogida');
    expect(explicacion.textContent).not.toContain('/');
  });

  // ==================== R11: suspendida no es lo mismo que apagada ====================

  it('con el registro ilegible muestra la suspensión con su motivo, no el texto de desactivada', async () => {
    const motivo =
      'No se pudo leer el registro de grabaciones (permiso denegado). ' +
      'La recogida automática queda suspendida para no sobrescribirlo.';

    render(
      <BenchmarksView
        recogida={{ activo: true, ultima: null, checking: false, suspendida: motivo, configurar: vi.fn() }}
      />
    );

    expect(screen.getByText(/Recogida automática suspendida/i)).toBeTruthy();
    // El motivo real del backend se muestra tal cual: no se inventa «dañado».
    expect(screen.getByText(/permiso denegado/)).toBeTruthy();
    expect(screen.queryByText(/está dañado/i)).toBeNull();
    // Se dice que el guardado manual sigue disponible.
    expect(screen.getByText(/seguir guardando grabaciones manualmente/i)).toBeTruthy();
    // No se pinta el aviso de «Vigilando la carpeta» ni el de desactivada.
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
    expect(screen.queryByText(/Desactivado: las grabaciones se guardan solo/i)).toBeNull();
  });

  it('desactivada voluntariamente no muestra ningún aviso de suspensión', async () => {
    render(
      <BenchmarksView
        recogida={{ activo: false, ultima: null, checking: false, suspendida: null, configurar: vi.fn() }}
      />
    );

    expect(
      screen.getByText(/Desactivado: las grabaciones se guardan solo/i)
    ).toBeTruthy();
    expect(screen.queryByText(/Recogida automática suspendida/i)).toBeNull();
  });

  // ==================== R11 exacto: suspendida con activo:false ====================
  //
  // Lo que Rust devuelve de verdad cuando el registro no se puede leer: la preferencia
  // **no** queda activa (`activo:false`) y el motivo viene en `suspendida`. La regresión
  // anterior usaba `activo:true`, así que no reproducía R11: pasaba por el camino contrario
  // al real y ocultaba que la vista seguía mostrando «Desactivado».

  it('con activo:false y motivo de suspensión muestra la suspensión, no la desactivación', async () => {
    const motivo =
      'El registro de grabaciones está dañado (línea 3). ' +
      'La recogida automática queda suspendida para no sobrescribirlo.';

    render(
      <BenchmarksView
        recogida={{ activo: false, ultima: null, checking: false, suspendida: motivo, configurar: vi.fn() }}
      />
    );

    expect(screen.getByText(/Recogida automática suspendida/i)).toBeTruthy();
    expect(screen.getByText(/está dañado/)).toBeTruthy();
    // El texto que promete recogida automática no puede aparecer.
    expect(screen.queryByText(/Desactivado: las grabaciones se guardan solo/i)).toBeNull();
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
    expect(screen.queryByText(/Buscando grabaciones nuevas/i)).toBeNull();
  });

  it('la suspensión tiene prioridad sobre la desactivación, con el interruptor donde esté', async () => {
    const motivo = 'Registro de grabaciones no disponible. La recogida automática está detenida.';

    // Con activo:false el interruptor se pinta apagado (es el dato confirmado), pero el
    // aviso debe explicar la suspensión: la causa no es una elección del usuario.
    render(
      <BenchmarksView
        recogida={{ activo: false, ultima: null, checking: false, suspendida: motivo, configurar: vi.fn() }}
      />
    );

    expect(screen.getByRole('switch', { name: /Guardar las grabaciones/i })).toBeTruthy();
    expect(screen.getByText(/Recogida automática suspendida/i)).toBeTruthy();
    expect(screen.getByText(/Puedes seguir guardando grabaciones manualmente/i)).toBeTruthy();
  });

  // ==================== Carpeta confirmada frente a transición ====================

  it('mientras se confirma la carpeta vigilada, no anuncia vigilancia efectiva', async () => {
    const VIGILADA = '/home/thor/.local/share/goverlay/logs';
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        // `recogida.estado: null` → Rust todavía no confirmó esta carpeta.
        recogida={{ activo: true, ultima: null, checking: false, configurar: vi.fn() }}
      />
    );

    // No se afirma que se esté vigilando nada todavía.
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
    // Y se dice que la carpeta existe pero está pendiente de confirmarse.
    expect(screen.getByText(/Comprobando la carpeta vigilada/i)).toBeTruthy();
    // La ruta elegida vive en su campo, nunca en la explicación.
    expect(document.querySelector(`input[value="${VIGILADA}"]`)).not.toBeNull();
    expect(screen.getByTestId('explicacion-recogida').textContent).not.toContain(VIGILADA);
  });

  it('con carpeta confirmada por Rust anuncia vigilancia y distingue la ruta manual', async () => {
    const VIGILADA = '/home/thor/.local/share/goverlay/logs';
    localStorage.setItem(
      'mangohud_log_path',
      '/home/thor/.local/share/goverlay/logs/7DaysToDie_2026-12-03_15-42-18.csv'
    );

    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: true,
          ultima: null,
          checking: false,
          suspendida: null,
          carpetaConfirmada: VIGILADA,
          configurar: vi.fn(),
        }}
      />
    );

    expect(screen.getByText(/Vigilando la carpeta/i)).toBeTruthy();
    // Las dos rutas siguen siendo independientes: el CSV manual vive en su propio campo
    // (el `<input>`), y la explicación de la recogida nombra la carpeta vigilada.
    const campoManual = document.querySelector(
      'input[value*="7DaysToDie_2026-12-03_15-42-18.csv"]'
    ) as HTMLInputElement | null;
    expect(campoManual).not.toBeNull();
    // La explicación no interpola ninguna ruta: la vigilada vive en su campo.
    const explicacion = screen.getByTestId('explicacion-recogida');
    expect(explicacion.textContent).not.toContain(VIGILADA);
    expect(explicacion.textContent).not.toContain('7DaysToDie_2026-12-03_15-42-18.csv');
  });

  it('una suspensión por escritura de marcas también se muestra como suspendida', async () => {
    // El coordinador pone este motivo en `suspendida` cuando la marca de una grabación no se
    // pudo escribir (`onSuspender('escritura')`). No es corrupción del registro: el texto lo
    // dice así y la vista no lo reescribe. Antes esta suspensión se pintaba como vigilancia
    // activa porque el aviso dependía de `activo`, que aquí sigue siendo `true`.
    const motivo =
      'No se pudo registrar una grabación. La recogida automática está en pausa hasta que ' +
      'se pueda escribir el registro.';

    render(
      <BenchmarksView
        carpetaVigilada="/home/thor/.local/share/goverlay/logs"
        recogida={{
          activo: true,
          ultima: null,
          checking: false,
          suspendida: motivo,
          carpetaConfirmada: '/home/thor/.local/share/goverlay/logs',
          configurar: vi.fn(),
        }}
      />
    );

    expect(screen.getByText(/Recogida automática suspendida/i)).toBeTruthy();
    expect(screen.getByText(/No se pudo registrar una grabación/)).toBeTruthy();
    // No se afirma corrupción: el motivo real no es «dañado».
    expect(screen.queryByText(/está dañado/i)).toBeNull();
    // Y no se dice que esté vigilando.
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
  });
});

describe('C1D2-D7: la evidencia de grupo exige el mismo par y el mismo sentido', () => {
  const ANTES = 'p1';
  const DESPUES = 'p2';

  it('acepta el par exacto y bien orientado', () => {
    expect(evidenciaCorrespondeAlPar([ANTES], [DESPUES], ANTES, DESPUES)).toBe(true);
  });

  it('rechaza el par invertido', () => {
    expect(evidenciaCorrespondeAlPar([DESPUES], [ANTES], ANTES, DESPUES)).toBe(false);
  });

  it('rechaza un par distinto aunque comparta un miembro', () => {
    expect(evidenciaCorrespondeAlPar([ANTES], ['p3'], ANTES, DESPUES)).toBe(false);
    expect(evidenciaCorrespondeAlPar(['p3'], [DESPUES], ANTES, DESPUES)).toBe(false);
  });

  it('rechaza un par completamente ajeno', () => {
    expect(evidenciaCorrespondeAlPar(['p3'], ['p4'], ANTES, DESPUES)).toBe(false);
  });

  it('rechaza grupos de más de un miembro por lado', () => {
    expect(evidenciaCorrespondeAlPar([ANTES, 'p3'], [DESPUES], ANTES, DESPUES)).toBe(false);
    expect(evidenciaCorrespondeAlPar([ANTES], [DESPUES, 'p4'], ANTES, DESPUES)).toBe(false);
  });

  it('rechaza cuando falta alguno de los lados del par individual', () => {
    expect(evidenciaCorrespondeAlPar([ANTES], [DESPUES], null, DESPUES)).toBe(false);
    expect(evidenciaCorrespondeAlPar([ANTES], [DESPUES], ANTES, null)).toBe(false);
  });

  it('rechaza la ausencia de evidencia', () => {
    expect(evidenciaCorrespondeAlPar([], [], ANTES, DESPUES)).toBe(false);
  });
});

/**
 * [C.1.D.2 · D1/D4] Integración sobre la superficie real.
 *
 * Los tests de hook demuestran el contrato interno; estos demuestran lo que la vista hace.
 * D1: durante una recarga de identidades la tarjeta válida se sigue viendo, pero no se puede
 * iniciar ni guardar nada. D4: el manejador no lanza el IPC de guardado sin acreditación
 * vigente, aunque alguien consiga pulsar el botón.
 */
describe('C1D2-D1/D4: recarga de identidades en la vista', () => {
  function grabacion(id: string, timestamp: string, number: number) {
    return {
      id,
      profile_id: '',
      game_name: '7 Days to Die',
      appid: 251570,
      timestamp,
      duration_seconds: 60,
      avg_fps: 60,
      fps_1_percent_low: 50,
      fps_0_1_percent_low: 40,
      max_fps: 80,
      min_fps: 30,
      frame_time_avg: 16.6,
      frame_time_1_percent_high: 20,
      total_frames: 600,
      notes: null,
      number,
      snapshot: null,
    };
  }

  const u1 = grabacion('g1', '2026-11-20 10:00:00', 1);
  const u2 = grabacion('g2', '2026-11-21 10:00:00', 2);

  it('sin pulsar «Comparar» no se evalúa nada', async () => {
    const evaluada = vi.fn().mockResolvedValue(null);
    (api as Record<string, unknown>).compareBenchmarksEvaluada = evaluada;
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2]);

    render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);

    // La selección se ofrece, pero no se dispara sola. [C.1.D.2] El selector unificado
    // empieza **sin selección**: no hay ninguna pareja preseleccionada que evaluar.
    await screen.findByTestId('comparar-pruebas');
    expect(evaluada).not.toHaveBeenCalled();
  });

  it('el botón de guardar exige acreditación vigente', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2]);
    // Identidad pendiente: no se puede afirmar que el par siga siendo comparable.
    (api.identidadesDelHistorial as ReturnType<typeof vi.fn>).mockResolvedValue({
      g1: { pertenencia: 'pendiente', se_muestra: true, aviso: '', explicacion: '' },
      g2: { pertenencia: 'pendiente', se_muestra: true, aviso: '', explicacion: '' },
    });

    render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);

    await screen.findByTestId('comparar-pruebas');
    // Sin acreditación vigente no se puede iniciar la comparación. [C.1.D.2] Con identidad
    // pendiente las grabaciones ni siquiera son marcables: su aria-label lo dice, y el botón
    // queda deshabilitado. No se puede ni llegar a seleccionar el par.
    const boton = screen.getByTestId('comparar-pruebas') as HTMLButtonElement;
    expect(boton.disabled).toBe(true);
    expect(screen.queryByLabelText(/Prueba 1 como referencia/i)).toBeNull();
    expect(screen.getAllByLabelText(/Prueba 1 no se puede comparar/i).length).toBeGreaterThan(0);
  });

  it('una grabación con identidad pendiente no dispara evaluación ni aviso', async () => {
    // Escenario: hay una selección válida y llega una grabación nueva cuya identidad aún no
    // consta. Nada de eso debe evaluar por su cuenta ni avisar de un error.
    const evaluada = vi.fn().mockResolvedValue(null);
    (api as Record<string, unknown>).compareBenchmarksEvaluada = evaluada;
    const u3 = { ...u1, id: 'g3', number: 3 };
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2, u3]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2, u3]);
    (api.identidadesDelHistorial as ReturnType<typeof vi.fn>).mockResolvedValue({
      g1: { pertenencia: 'acreditada', se_muestra: true, comparable: true, aviso: '', explicacion: '' },
      g2: { pertenencia: 'acreditada', se_muestra: true, comparable: true, aviso: '', explicacion: '' },
      g3: { pertenencia: 'pendiente', se_muestra: true, aviso: 'Identidad pendiente', explicacion: 'Todavía no se puede usar.' },
    });

    render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);

    await screen.findByTestId('comparar-pruebas');
    // No se evalúa nada por su cuenta.
    expect(evaluada).not.toHaveBeenCalled();
    // Y no se presenta como una pérdida ni como un error.
    expect(screen.queryByTestId('identidad-pendiente')).toBeNull();
    expect(screen.queryByText(/No hay dos pruebas comparables/i)).toBeNull();
  });

  it('la acción explícita compara exactamente lo seleccionado, por el camino de la pareja', async () => {
    // [C.1.D.2] La comparación es bajo demanda también aquí: marcar no evalúa y el botón
    // compara exactamente la selección vigente, una sola vez.
    const individual = vi.fn().mockResolvedValue(null);
    (api as Record<string, unknown>).compareBenchmarksEvaluada = individual;
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([u1, u2]);

    render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);

    await waitFor(() =>
      expect(
        (screen.getByLabelText(/Prueba 1 como referencia/i) as HTMLButtonElement).disabled
      ).toBe(false)
    );

    fireEvent.click(screen.getByLabelText(/Prueba 1 como referencia/i));
    fireEvent.click(screen.getByLabelText(/Prueba 2 como candidata/i));

    // Marcar no evalúa.
    expect(individual).not.toHaveBeenCalled();
    expect(api.compareBenchmarkGroups).not.toHaveBeenCalled();

    fireEvent.click(screen.getByTestId('comparar-pruebas'));

    // [C.1.D.2] Una prueba por lado es una pareja: se evalúa por el camino individual y
    // **nunca** por el motor de grupos, que necesitaría repeticiones que aquí no hay.
    await waitFor(() =>
      expect(individual).toHaveBeenCalledWith('g1', 'g2', null)
    );
    expect(individual).toHaveBeenCalledTimes(1);
    expect(api.compareBenchmarkGroups).not.toHaveBeenCalled();
  });
});

/**
 * C.1.D.3: detalle individual desde el historial de Benchmarks.
 *
 * Aquí la ficha se abre desde la lista y desde el ranking. Lo que se fija es que consultar no
 * es seleccionar: abrirla no dispara evaluación, no cambia la pareja elegida y no la pierde al
 * volver.
 */
describe('C1D3: detalle individual de una grabación', () => {
  function grabacion(id: string, number: number, timestamp = '2026-11-20 10:00:00') {
    return {
      id,
      profile_id: '',
      game_name: '7 Days to Die',
      appid: 251570,
      timestamp,
      duration_seconds: 60,
      avg_fps: 60,
      fps_1_percent_low: 50,
      fps_0_1_percent_low: 40,
      max_fps: 80,
      min_fps: 30,
      frame_time_avg: 16.6,
      frame_time_1_percent_high: 20,
      total_frames: 600,
      notes: null,
      number,
      snapshot: null,
    };
  }

  const g1 = grabacion('g1', 1, '2026-11-20 10:00:00');
  const g2 = grabacion('g2', 2, '2026-11-21 10:00:00');

  const montar = async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2]);
    // Se reproduce el contenedor real de `App.tsx` (`main > div.overflow-y-auto`): la vista
    // no es dueña de ese scroll, lo comparte con las demás, y la ficha busca ese selector.
    const vista = render(
      <main>
        <div className="flex-1 overflow-y-auto" data-testid="scroller">
          <BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />
        </div>
      </main>
    );
    await screen.findByTestId('abrir-detalle-g1');
    return vista;
  };

  it('abre la ficha sin disparar evaluación', async () => {
    const evaluada = vi.fn().mockResolvedValue(null);
    (api as Record<string, unknown>).compareBenchmarksEvaluada = evaluada;
    await montar();

    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));

    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    // Consultar no evalúa: es una lectura de lo ya guardado.
    expect(evaluada).not.toHaveBeenCalled();
  });

  it('se rotula como procedente del historial', async () => {
    await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));

    expect(screen.getByTestId('detalle-grabacion').textContent).toContain(
      'Del historial de pruebas'
    );
  });

  it('volver conserva la selección de la pareja', async () => {
    await montar();

    // Se elige una referencia antes de abrir la ficha.
    fireEvent.click(screen.getByRole('button', { name: 'Prueba 1 como referencia' }));
    await waitFor(() =>
      expect(
        screen.getByRole('button', { name: 'Prueba 1 como referencia' }).getAttribute('aria-pressed')
      ).toBe('true')
    );

    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    fireEvent.click(screen.getByTestId('detalle-volver'));

    // La pareja sigue elegida: consultar no borra la selección.
    expect(
      screen.getByRole('button', { name: 'Prueba 1 como referencia' }).getAttribute('aria-pressed')
    ).toBe('true');
  });

  it('Escape con la ficha abierta la cierra sin tocar la vista', async () => {
    await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });

    await waitFor(() => expect(screen.queryByTestId('detalle-grabacion')).toBeNull());
    // El historial sigue ahí: no se cerró nada más.
    expect(await screen.findByTestId('abrir-detalle-g1')).toBeTruthy();
  });

  it('la ficha abierta no se rompe si el historial se recarga', async () => {
    await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    // Lo que se lee viene de una copia, no de una búsqueda por id en la colección viva.
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([]);
    fireEvent.click(screen.getByTestId('detalle-volver'));

    // Al volver no queda un id colgado esperando una grabación que ya no está.
    await waitFor(() => expect(screen.queryByTestId('detalle-grabacion')).toBeNull());
  });

  /**
   * [C.1.D.3 · F2] Volver devuelve el foco al botón que abrió la ficha.
   *
   * jsdom no implementa `scrollTo`; el desplazamiento se comprueba por `scrollTop` y aquí se
   * acredita la parte que sí es observable: el foco.
   */
  /**
   * [C.1.D.3 · F2] El **momento** de la captura, no solo su valor.
   *
   * En pantalla real, al sustituir una lista larga por una ficha corta el contenido encoge y
   * el navegador reajusta `scrollTop` a un valor menor. Un efecto posterior a la apertura
   * mediría ya ese valor recortado y restauraría una posición falsa. jsdom no reajusta nada
   * por su cuenta, así que aquí se **simula el recorte** con un `MutationObserver`: en cuanto
   * la ficha aparece en el DOM, el contenedor se recorta como haría el navegador.
   *
   * Si la captura se hiciera en un efecto (después del commit), leería el valor recortado y
   * esta prueba fallaría. Solo pasa si se midió antes, en el manejador.
   */
  it('captura la posición antes de que el contenido encoja', async () => {
    await montar();
    const scroller = screen.getByTestId('scroller');

    /**
     * Aquí no basta con mirar el `scrollTop` final: jsdom no recorta nada, así que una
     * captura hecha tarde leería el mismo 420 que una hecha a tiempo y la prueba no
     * distinguiría nada. Se **simula** el recorte del navegador con una regla que solo
     * depende del DOM: en cuanto la ficha está presente, leer `scrollTop` devuelve 0
     * (el contenido ya encogió). Así, una captura posterior al commit lee 0 y una captura
     * anterior al cambio de estado lee 420. La prueba discrimina por el **momento**.
     */
    let valorReal = 420;
    Object.defineProperty(scroller, 'scrollTop', {
      configurable: true,
      get: () =>
        document.querySelector('[data-testid="detalle-grabacion"]') ? 0 : valorReal,
      set: (v: number) => {
        valorReal = v;
      },
    });

    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.click(screen.getByTestId('detalle-volver'));

    // Se recupera 420, la posición real de origen, no el 0 que el navegador ya habría
    // impuesto en el momento de montar la ficha.
    expect(valorReal).toBe(420);
  });

  /**
   * [C.1.D.3 · F4] La identidad que se captura tiene que ser la de **esta** colección.
   *
   * No basta con que el efecto vacíe el mapa: entre que llega una colección nueva y que corre
   * el efecto, el render ya ve la colección nueva con el mapa viejo. Aquí se fuerza ese orden
   * con respuestas **fuera de orden**: la consulta de la colección A queda pendiente, cambia
   * la colección a B, y solo entonces se resuelve A (tarde) y luego B. Si la ficha se
   * acreditara con el mapa de A, se estaría atribuyendo a una grabación una identidad que
   * Rust calculó para otra colección.
   */
  it('no acredita una identidad que procede de otra colección', async () => {
    /**
     * Cada consulta queda retenida hasta que la prueba la resuelve, para poder controlar el
     * orden. La primera corresponde a la colección A; la segunda, a la B.
     */
    const retenidas: Array<{ resolver: (v: Record<string, unknown>) => void }> = [];
    (api.identidadesDelHistorial as ReturnType<typeof vi.fn>).mockImplementation(
      () =>
        new Promise((res) => {
          retenidas.push({ resolver: res as (v: Record<string, unknown>) => void });
        })
    );
    (api.deleteBenchmark as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2]);
    await montar();

    // La consulta de A se resuelve como **acreditada**, con una explicación reconocible.
    expect(retenidas).toHaveLength(1);
    retenidas[0].resolver({
      g1: {
        pertenencia: 'acreditada',
        se_muestra: true,
        comparable: true,
        aviso: '',
        explicacion: 'IDENTIDAD DE LA COLECCIÓN ANTIGUA',
      },
    });
    await waitFor(() => expect(screen.queryByTestId('abrir-detalle-g2')).not.toBeNull());

    // Cambia la colección (se borra g2) sin cambiar de juego. El historial nuevo se aplica y
    // la consulta de B se pide; A ya está en el mapa hasta que el efecto lo vacíe.
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    fireEvent.click(screen.getAllByLabelText('Eliminar benchmark')[1]);
    fireEvent.click(await screen.findByRole('button', { name: 'Eliminar' }));

    // Con la colección B vigente y sin esperar a su consulta, se abre la ficha.
    await waitFor(() => expect(screen.queryByTestId('abrir-detalle-g2')).toBeNull());
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));

    const ficha = screen.getByTestId('detalle-grabacion').textContent ?? '';
    // La identidad calculada para A no se atribuye a la colección B.
    expect(ficha).not.toContain('IDENTIDAD DE LA COLECCIÓN ANTIGUA');
  });

  it('con la consulta pendiente, la ficha no acredita identidad', async () => {
    // Respuesta que no llega: la consulta queda en vuelo.
    (api.identidadesDelHistorial as ReturnType<typeof vi.fn>).mockImplementation(
      () => new Promise(() => {})
    );
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2]);

    render(
      <main>
        <div className="flex-1 overflow-y-auto" data-testid="scroller">
          <BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />
        </div>
      </main>
    );
    await screen.findByTestId('abrir-detalle-g1');
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));

    const ficha = screen.getByTestId('detalle-grabacion').textContent ?? '';
    // Pendiente no es «pertenece» ni «no pertenece»: no se acredita.
    expect(ficha).toContain('se está consultando');
  });

  it('volver devuelve el foco al botón de origen', async () => {
    await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.click(screen.getByTestId('detalle-volver'));

    const origen = await screen.findByTestId('abrir-detalle-g1');
    expect(document.activeElement).toBe(origen);
  });

  /**
   * [C.1.D.3 · F4] Un cambio explícito de juego no sigue enseñando la grabación anterior.
   *
   * Se abre la ficha del juego A y se cambia el contexto al juego B: la ficha no puede seguir
   * visible bajo el contexto nuevo.
   */
  it('cambiar de juego cierra la ficha abierta del anterior', async () => {
    const vista = await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    // Otro juego sobre la **misma** instancia: `currentAppid` cambia en el componente ya
    // montado, que es la transición real. Un `render` nuevo crearía otro estado y no probaría
    // nada.
    const otro = { ...g1, id: 'g9', appid: 999, game_name: 'Otro juego' };
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([otro]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([otro]);
    vista.rerender(
      <main>
        <div className="flex-1 overflow-y-auto" data-testid="scroller">
          <BenchmarksView currentAppid={999} currentGameName="Otro juego" />
        </div>
      </main>
    );

    await waitFor(() => expect(screen.queryByTestId('detalle-grabacion')).toBeNull());
  });

  /**
   * [C.1.D.3 · F4] Una actualización ordinaria del historial del **mismo** juego no cierra la
   * ficha abierta ni cambia sus datos: lo leído es una copia.
   */
  it('una actualización del historial del mismo juego no cierra la ficha', async () => {
    const vista = await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    const antes = screen.getByTestId('detalle-grabacion').textContent;

    // Se guarda una grabación nueva del mismo juego: el historial cambia, el contexto no.
    const g3 = grabacion('g3', 3, '2026-11-22 10:00:00');
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2, g3]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1, g2, g3]);
    vista.rerender(
      <main>
        <div className="flex-1 overflow-y-auto" data-testid="scroller">
          <BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />
        </div>
      </main>
    );

    expect(screen.getByTestId('detalle-grabacion').textContent).toBe(antes);
  });
});
