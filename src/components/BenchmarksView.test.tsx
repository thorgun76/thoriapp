import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { BenchmarksView, DetailsTable, evidenciaCorrespondeAlPar } from './BenchmarksView';
import { buildRows } from './comparisonRows';
import { presentarSinEvaluacion } from '../lib/presentacionEvaluacion';
import type { Benchmark, BenchmarkComparison } from '../lib/types';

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

describe('BenchmarksView: distribución de opciones de grabación', () => {
  it('[F4.B2.R1.1.01] ambos grupos usan el ancho disponible y conservan sus cuatro opciones', async () => {
    render(<BenchmarksView />);
    const duracion = await screen.findByRole('radiogroup', { name: 'Duración de la grabación' });
    const arranque = screen.getByRole('radiogroup', { name: 'Segundos iniciales que se descartan' });
    const layout = duracion.closest('.benchmark-recording-layout');
    expect(layout).not.toBeNull();
    expect(arranque.closest('.benchmark-recording-layout')).toBe(layout);
    for (const grupo of [duracion, arranque]) {
      expect(grupo.className).toBe('benchmark-recording-options');
      expect(grupo.parentElement?.classList.contains('benchmark-recording-group')).toBe(true);
      expect(within(grupo).getAllByRole('radio')).toHaveLength(4);
      expect(within(grupo).getByRole('radio', { name: /Recomendado/ })).toBeTruthy();
    }
  });
});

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
 * «Comparaciones». Estas pruebas fijan que la confirmación lo aclara, en los dos alcances.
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
    expect(await screen.findByText(/comparaciones que hayas guardado en «Comparaciones» se conservan/i))
      .toBeTruthy();
  });

  it('borrar el historial de un juego también lo aclara', async () => {
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue(
      historial.filter((b) => b.appid === 4623570)
    );
    render(<BenchmarksView currentAppid={4623570} currentGameName="Deskrawl" />);

    fireEvent.click(await screen.findByRole('button', { name: /^Borrar historial$/i }));

    expect(await screen.findByText(/comparaciones que hayas guardado en «Comparaciones» se conservan/i))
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
    expect(texto).toContain('«Comparaciones» se conservan');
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

  // ==================== T5: motivo de usuario y detalle técnico separados ====================

  it('el detalle técnico va plegado y no se mezcla con el motivo', async () => {
    // El defecto: el error del sistema iba dentro de la misma frase que la explicación.
    const motivo = 'No se pudo leer el registro de grabaciones. La recogida automática queda suspendida.';
    const detalle = 'Permission denied (os error 13)';

    render(
      <BenchmarksView
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: motivo,
          detalle,
          corrupto: false,
          configurar: vi.fn(),
        }}
      />
    );

    // La frase principal no contiene la causa técnica.
    const aviso = screen.getByText(motivo);
    expect(aviso.textContent).not.toContain('os error');

    // No se repite la causa en una línea aparte: el mensaje de Rust ya la dice.
    expect(screen.queryByTestId('suspension-causa')).toBeNull();

    // El detalle existe, pero dentro de un desplegable rotulado como técnico.
    const tecnico = screen.getByTestId('suspension-detalle-tecnico');
    expect(tecnico.tagName.toLowerCase()).toBe('details');
    expect(tecnico.textContent).toContain(detalle);
    expect(tecnico.querySelector('summary')?.textContent).toMatch(/Detalle técnico/i);
  });

  it('un registro dañado se distingue de uno ilegible sin repetir la causa', async () => {
    // La distinción la hace Rust en `suspendida`; la interfaz no la reformula. Lo que sí
    // cambia entre ambos casos es el detalle técnico que se ofrece.
    const { unmount } = render(
      <BenchmarksView
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro está dañado: se pudo leer, pero su contenido no es el que Thoriapp espera.',
          detalle: 'expected value at line 1 column 1',
          corrupto: true,
          configurar: vi.fn(),
        }}
      />
    );
    expect(screen.getByText(/está dañado/)).toBeTruthy();
    expect(screen.getByTestId('suspension-detalle-tecnico').textContent).toContain(
      'expected value at line 1 column 1'
    );
    expect(screen.queryByTestId('suspension-causa')).toBeNull();
    unmount();

    render(
      <BenchmarksView
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'No se pudo leer el registro de grabaciones.',
          detalle: 'os error 13',
          corrupto: false,
          configurar: vi.fn(),
        }}
      />
    );
    expect(screen.getByText(/No se pudo leer el registro/)).toBeTruthy();
    expect(screen.getByTestId('suspension-detalle-tecnico').textContent).toContain('os error 13');
    expect(screen.queryByTestId('suspension-causa')).toBeNull();
  });

  it('sin detalle técnico no se pinta un desplegable vacío', async () => {
    render(
      <BenchmarksView
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro está dañado.',
          configurar: vi.fn(),
        }}
      />
    );
    expect(screen.getByText('El registro está dañado.')).toBeTruthy();
    expect(screen.queryByTestId('suspension-detalle-tecnico')).toBeNull();
    expect(screen.queryByTestId('suspension-causa')).toBeNull();
  });

  // ==================== Carpeta confirmada frente a transición ====================

  it('mientras se confirma la carpeta vigilada, no anuncia vigilancia efectiva', async () => {
    const VIGILADA = '/home/thor/.local/share/goverlay/logs';
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        // `recogida.estado: null` → Rust todavía no confirmó esta carpeta.
        // [F8] «Pendiente» lo dice `confirmando` del hook (`!!folder && estado === null`).
        // Antes esta prueba lo simulaba omitiendo `carpetaConfirmada`, que es justo la
        // inferencia que la vista hacía por su cuenta; ahora se declara el dato real.
        recogida={{
          activo: true,
          ultima: null,
          checking: false,
          confirmando: true,
          configurar: vi.fn(),
        }}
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

  it('la solicitud lateral vuelve del detalle sin desmontar Benchmarks', async () => {
    const vista = await montar();
    fireEvent.click(screen.getByTestId('abrir-detalle-g1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    vista.rerender(<main><div className="flex-1 overflow-y-auto" data-testid="scroller">
      <BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" solicitudRaiz={1} />
    </div></main>);
    expect(await screen.findByTestId('abrir-detalle-g1')).toBeTruthy();
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
  });

  it('abre la ficha sin disparar evaluación' , async () => {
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

// ==================== F4: «Ver detalle» se lee siempre ====================
//
// El defecto: el rótulo iba en `<span className="hidden sm:inline">`, así que en pantallas
// estrechas desaparecía y quedaba un icono de ojo sin nombre.

describe('BenchmarksView · F4 «Ver detalle» siempre visible', () => {
  const fila = {
    id: 'b-f4',
    profile_id: '',
    game_name: 'F4 Game',
    appid: 999001,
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

  it('el botón de detalle nombra la acción sin ocultarla', async () => {
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([fila]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([fila]);

    render(<BenchmarksView />);

    const boton = await screen.findByTestId('abrir-detalle-b-f4');
    const rotulo = Array.from(boton.querySelectorAll('span')).find((s) =>
      (s.textContent ?? '').includes('Ver detalle')
    );

    expect(rotulo).toBeTruthy();
    expect(rotulo!.textContent).toBe('Ver detalle');
    // No se oculta por ancho de pantalla: `hidden` no aparece en su clase.
    expect((rotulo!.getAttribute('class') ?? '')).not.toMatch(/\bhidden\b/);
    // El nombre accesible se conserva.
    expect(boton.getAttribute('aria-label')).toMatch(/Ver el detalle de/);
  });
});

/* ══════════════ F7 · legibilidad del «Detalle técnico» ══════════════ */

describe('BenchmarksView · F7 el detalle técnico es legible', () => {
  it('usa --text-muted (no --text-dim) y 12 px, sin perder desplegable ni foco', () => {
    render(
      <BenchmarksView
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'No se pudo leer el registro de Mangohud.',
          detalle: 'io error: Permission denied (os error 13)',
          configurar: vi.fn(),
        }}
      />
    );

    const tecnico = screen.getByTestId('suspension-detalle-tecnico');
    const summary = tecnico.querySelector('summary')!;
    const detalle = tecnico.querySelector('p')!;

    /* F7 fijaba `--text-muted` en los **dos** elementos. [F13] cambió el rótulo del
       desplegable al violeta de interacción (`--action`), a propósito: un control tiene que
       parecer un control. El **contenido técnico** sigue con el token neutro y a 12 px, que
       es lo que F7 protegía. Se acota la comprobación en vez de debilitarla. */
    const claseDetalle = detalle.getAttribute('class') ?? '';
    expect(claseDetalle).toContain('text-[var(--text-muted)]');
    expect(claseDetalle).not.toContain('text-[var(--text-dim)]');
    // 12 px: `text-xs`. Antes el detalle iba a 10 px.
    expect(claseDetalle).toContain('text-xs');
    expect(claseDetalle).not.toContain('text-[10px]');

    // El rótulo del desplegable ya no usa el token de texto secundario (F13).
    const claseSummary = summary.getAttribute('class') ?? '';
    expect(claseSummary).not.toContain('text-[var(--text-dim)]');
    expect(claseSummary).toContain('text-[var(--action)]');

    // El desplegable sigue siendo un <details> con su <summary>, no un div pulsable.
    expect(tecnico.tagName.toLowerCase()).toBe('details');
    expect(summary.tagName.toLowerCase()).toBe('summary');
    // Foco visible por teclado, conservado.
    expect(summary.getAttribute('class')).toMatch(/focus-visible:ring/);
    expect(summary.textContent).toMatch(/Detalle técnico/i);
    expect(tecnico.textContent).toContain('os error 13');
  });
});

/* ══════════════ F8 · estado de comprobación de la carpeta ══════════════ */

describe('BenchmarksView · F8 la carpeta resuelta no se queda «comprobando»', () => {
  const VIGILADA = '/home/thor/.local/share/goverlay/logs';

  it('resuelta sin referencia vigente y activo false: no dice «Comprobando»', () => {
    // El defecto: `carpetaConfirmada === null` se leía como «consulta pendiente». Rust ya
    // contestó —activo false, sin referencia vigente— y la vista se quedaba comprobando.
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          // El hook ya resolvió: no está confirmando y no hay carpeta confirmada.
          confirmando: false,
          carpetaConfirmada: null,
          configurar: vi.fn(),
        }}
      />
    );

    expect(screen.queryByText(/Comprobando la carpeta vigilada/i)).toBeNull();
    // Tampoco promete vigilancia.
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
    // Y dice lo que sí consta: está desactivado.
    expect(screen.getByText(/Desactivado/i)).toBeTruthy();
  });

  it('consulta realmente pendiente: sí dice «Comprobando»', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: true,
          ultima: null,
          checking: false,
          confirmando: true,
          configurar: vi.fn(),
        }}
      />
    );

    expect(screen.getByText(/Comprobando la carpeta vigilada/i)).toBeTruthy();
    expect(screen.queryByText(/Vigilando la carpeta/i)).toBeNull();
  });

  it('suspensión con activo false: prevalece el aviso de suspensión', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'No se pudo leer el registro de Mangohud.',
          // Aunque no haya confirmación, la suspensión manda.
          confirmando: true,
          configurar: vi.fn(),
        }}
      />
    );

    expect(screen.getByText(/No se pudo leer el registro de Mangohud\./)).toBeTruthy();
    expect(screen.queryByText(/Comprobando la carpeta vigilada/i)).toBeNull();
  });

  it('vigilancia confirmada: se conserva el comportamiento anterior', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: true,
          ultima: null,
          checking: false,
          confirmando: false,
          carpetaConfirmada: VIGILADA,
          configurar: vi.fn(),
        }}
      />
    );

    expect(screen.getByText(/Vigilando la carpeta/i)).toBeTruthy();
    expect(screen.queryByText(/Comprobando la carpeta vigilada/i)).toBeNull();
  });
});

/* ═════ F8.B · el fallo de consulta no se presenta como desactivación ═════ */

/*
 * Antes, un fallo de la consulta de estado dejaba `estado` a `null` y la vista lo
 * interpretaba como «todavía comprobando» (o, sin `confirmando`, como «Desactivado»). Un
 * fallo no acredita ninguno de los dos: no hay dato de Rust que afirmar.
 *
 * Prioridad comprobada: suspensión > fallo > pendiente > vigilancia > desactivado.
 */
describe('BenchmarksView · F8.B fallo de la consulta de estado', () => {
  const VIGILADA = '/tmp/goverlay-logs';
  const base = { activo: true, ultima: null, checking: false, configurar: vi.fn() };

  it('consulta fallida: dice que no se pudo consultar, no que esté desactivada', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{ ...base, falloDeConsulta: 'No se pudo consultar la recogida automática: IPC caído' }}
      />
    );

    expect(screen.getByText(/No se pudo consultar el estado de la recogida automática/i)).toBeTruthy();
    // El defecto: se afirmaba una desactivación que nadie confirmó.
    expect(screen.queryByText(/^Desactivado:/)).toBeNull();
    // Y no se finge una espera viva.
    expect(screen.queryByText(/Comprobando la carpeta vigilada/)).toBeNull();
    expect(screen.queryByText(/Vigilando la carpeta/)).toBeNull();
  });

  it('el aviso de fallo permanece con su detalle técnico, sin depender del toast', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{ ...base, falloDeConsulta: 'No se pudo consultar la recogida automática: IPC caído' }}
      />
    );

    // Es un aviso persistente en la pantalla, no un mensaje transitorio.
    expect(screen.getByTestId('recogida-consulta-fallida')).toBeTruthy();
    expect(screen.getByTestId('consulta-detalle-tecnico')).toBeTruthy();
    expect(screen.getByText(/IPC caído/)).toBeTruthy();
    // No se ofrece reintento manual (no se añaden mecanismos nuevos).
    expect(screen.queryByRole('button', { name: /reintentar/i })).toBeNull();
  });

  it('consulta pendiente real: sigue diciendo «Comprobando», sin aviso de fallo', () => {
    render(
      <BenchmarksView carpetaVigilada={VIGILADA} recogida={{ ...base, confirmando: true }} />
    );

    expect(screen.getByText(/Comprobando la carpeta vigilada/)).toBeTruthy();
    expect(screen.queryByTestId('recogida-consulta-fallida')).toBeNull();
  });

  it('la suspensión tiene prioridad absoluta sobre el fallo de consulta', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          ...base,
          // Con el registro ilegible Rust devuelve `activo: false` y el motivo.
          activo: false,
          suspendida: 'El registro de grabaciones no se puede leer.',
          falloDeConsulta: 'No se pudo consultar la recogida automática: IPC caído',
        }}
      />
    );

    expect(screen.getByText(/Recogida automática suspendida/i)).toBeTruthy();
    expect(screen.queryByTestId('recogida-consulta-fallida')).toBeNull();
  });

  it('respuesta válida sin referencia vigente y activo false: ni fallo ni «Comprobando» eterno', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          ...base,
          activo: false,
          confirmando: false,
          falloDeConsulta: null,
          carpetaConfirmada: null,
        }}
      />
    );

    expect(screen.queryByTestId('recogida-consulta-fallida')).toBeNull();
    expect(screen.queryByText(/Comprobando la carpeta vigilada/)).toBeNull();
    // Resuelta y apagada: aquí sí procede decir que está desactivada.
    expect(screen.getByText(/^Desactivado:/)).toBeTruthy();
  });

  it('activo true sin referencia vigente: no se afirma desactivación voluntaria', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          ...base,
          activo: true,
          confirmando: false,
          falloDeConsulta: null,
          carpetaConfirmada: null,
        }}
      />
    );

    // Ni desactivada (el usuario la dejó activa) ni vigilando (no hay referencia vigente).
    expect(screen.queryByText(/^Desactivado:/)).toBeNull();
    expect(screen.queryByText(/Vigilando la carpeta/)).toBeNull();
    expect(screen.getByText(/Preparando la recogida/)).toBeTruthy();
  });

  it('vigilancia confirmada: se conserva el comportamiento anterior', () => {
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{ ...base, carpetaConfirmada: VIGILADA, ultima: 'Palworld · 10:00' }}
      />
    );

    expect(screen.getByText(/Vigilando la carpeta/)).toBeTruthy();
    expect(screen.queryByTestId('recogida-consulta-fallida')).toBeNull();
  });
});

/* ═════════ F10 · la guía no describe una retención que Rust no aplica ═════════ */

/*
 * «¿Y si grabo muchas veces?» afirmaba que al grabar la número 11 «se borra la más antigua de
 * ese juego». Rust agrupa por **clave de historial** (`game_key`) y admite
 * `fuera_de_retencion`: una grabación con fecha antigua puede quedar fuera de la retención
 * **sin** expulsar ninguna otra. La tarjeta superior ya lo explicaba bien; el apartado
 * inferior se había quedado atrás.
 */
describe('BenchmarksView · F10 la guía de retención es coherente', () => {
  const renderGuia = () => render(<BenchmarksView carpetaVigilada={null} />);

  it('ningún texto de la guía promete que la número 11 borre otra grabación', () => {
    const { container } = renderGuia();
    const texto = container.textContent ?? '';

    expect(texto).not.toMatch(/n[uú]mero 11/i);
    expect(texto).not.toMatch(/11 se borra/i);
    expect(texto).not.toMatch(/se borra la m[aá]s antigua/i);
  });

  it('las dos superficies de la guía usan la misma redacción de retención', () => {
    const { container } = renderGuia();
    const texto = container.textContent ?? '';

    // Tarjeta superior («Las 10 últimas») y apartado inferior coinciden en lo esencial.
    const coincidencias = texto.match(/10 grabaciones por historial/g) ?? [];
    expect(coincidencias.length).toBeGreaterThanOrEqual(2);
    expect(texto.match(/Al superar ese l[ií]mite, se conserva el conjunto de grabaciones m[aá]s recientes/g)?.length ?? 0)
      .toBeGreaterThanOrEqual(2);
  });

  it('el apartado inferior no atribuye el límite a «ese juego» como si borrara otra', () => {
    const { container } = renderGuia();
    const texto = container.textContent ?? '';

    expect(texto).not.toMatch(/se borra la m[aá]s antigua de ese juego/i);
    // Sí se conserva la idea correcta: cada historial es independiente.
    expect(texto).toMatch(/historias no se tocan/i);
  });
});

/* ════════ F13 · el detalle técnico se reconoce como control, no como texto ════════ */

/*
 * El resumen del detalle se pintaba con `--text-muted` y sin rótulo de acción: se leía como
 * información, no como algo que se puede desplegar. Se aplica el violeta de interacción que
 * Thoriapp ya usa en el resto de la interfaz, se nombra la acción y se añade un indicador.
 */
describe('BenchmarksView · F13 el detalle técnico se ve interactivo', () => {
  const VIGILADA = '/tmp/goverlay-logs';

  const conSuspension = (detalle: string) =>
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro de grabaciones no se puede leer.',
          detalle,
          configurar: vi.fn(),
        }}
      />
    );

  const conFallo = (motivo: string) =>
    render(
      <BenchmarksView
        carpetaVigilada={VIGILADA}
        recogida={{
          activo: true,
          ultima: null,
          checking: false,
          falloDeConsulta: motivo,
          configurar: vi.fn(),
        }}
      />
    );

  it('el detalle de la suspensión se rotula «Ver detalle técnico» y usa el color de acción', () => {
    const { container } = conSuspension('os error 13');
    const summary = container.querySelector('[data-testid="suspension-detalle-tecnico"] summary')!;

    expect(summary.textContent).toMatch(/Ver detalle técnico/i);
    expect(summary.textContent).toMatch(/Ocultar detalle técnico/i);
    // El color semántico de interacción, no el token de texto secundario.
    const clase = summary.getAttribute('class') ?? '';
    expect(clase).toContain('text-[var(--action)]');
    expect(clase).not.toContain('text-[var(--text-muted)]');
    // Peso moderado, no el mismo que un título.
    expect(clase).toContain('font-semibold');
  });

  it('el detalle del fallo de consulta recibe el mismo tratamiento', () => {
    const { container } = conFallo('IPC caído');
    const summary = container.querySelector('[data-testid="consulta-detalle-tecnico"] summary')!;

    expect(summary.textContent).toMatch(/Ver detalle técnico/i);
    expect(summary.textContent).toMatch(/Ocultar detalle técnico/i);
    const clase = summary.getAttribute('class') ?? '';
    expect(clase).toContain('text-[var(--action)]');
    expect(clase).not.toContain('text-[var(--text-muted)]');
  });

  it('conserva la semántica nativa: sigue siendo <summary> con su foco y su teclado', () => {
    const { container } = conSuspension('os error 13');
    const details = container.querySelector('[data-testid="suspension-detalle-tecnico"]')!;

    expect(details.tagName.toLowerCase()).toBe('details');
    const summary = details.querySelector('summary')!;
    // No se convierte en botón: el desplegable nativo mantiene teclado y lector de pantalla.
    expect(summary.tagName.toLowerCase()).toBe('summary');
    expect(summary.getAttribute('class') ?? '').toContain('focus-visible:ring-2');
    // Sin fondo nuevo ni borde permanente.
    const clase = summary.getAttribute('class') ?? '';
    expect(clase).not.toMatch(/\bbg-\[/);
    expect(clase).not.toMatch(/\bborder\b/);
  });

  it('lleva un indicador de despliegue que se oculta a Lectores como decoración', () => {
    const { container } = conSuspension('os error 13');
    const details = container.querySelector('[data-testid="suspension-detalle-tecnico"]')!;
    const summary = details.querySelector('summary')!;
    const icono = summary.querySelector('svg');

    expect(icono).not.toBeNull();
    // Decorativo: el texto ya nombra la acción.
    expect(icono!.getAttribute('aria-hidden')).toBe('true');
    /* [ajuste F13] El `group` tiene que estar en el <details>, que es el elemento cuyo
       estado `open` alimenta `group-open:`. Ponerlo en el <summary> dejaba el selector sin
       ancestro que cumplir: ni el rótulo cambiaba ni la flecha giraba. */
    expect(details.getAttribute('class') ?? '').toContain('group');
    expect(summary.getAttribute('class') ?? '').not.toContain('group');
  });

  it('el contenido técnico sigue siendo neutro y del tamaño legible ya establecido', () => {
    const { container } = conSuspension('os error 13');
    const detalle = container.querySelector('[data-testid="suspension-detalle-tecnico"] p')!;
    const clase = detalle.getAttribute('class') ?? '';

    expect(clase).toContain('text-xs');
    expect(clase).toContain('text-[var(--text-muted)]');
    expect(detalle.textContent).toContain('os error 13');
  });
});

/* ═══════ F13 · el desplegable responde al estado real del <details> ═══════ */

/*
 * [ajuste F13] `group` estaba en el `<summary>`. Tailwind v3 genera para `group-open:` el
 * selector `.group[open] .group-open\:X`, que exige que el `.group` sea **ancestro** del
 * elemento. Puesto en el `<summary>`, ningún descendiente lo cumplía: el rótulo no cambiaba
 * y la flecha no giraba. Se comprueba la semántica del selector generado, no la presencia de
 * cadenas de clase en el DOM.
 */
describe('BenchmarksView · ajuste F13 el selector group-open alcanza al rótulo y a la flecha', () => {
  const SEL_HIDDEN = '.group[open] .group-open\\:hidden';
  const SEL_INLINE = '.group[open] .group-open\\:inline';
  const SEL_ROTATE = '.group[open] .group-open\\:rotate-90';

  it('las reglas que emite Tailwind usan el combinador de descendiente', () => {
    /* Se fija la forma del selector para que este contrato no se rompa en silencio si
       cambia la versión de Tailwind: si dejara de ser descendiente, estas pruebas fallarían
       y habría que revisar la colocación de `group`. */
    /* `open` no es un atributo válido en <div>, así que la mecánica del selector se prueba
       con un <details> real, que es el caso de uso. */
    const d = document.createElement('details');
    d.className = 'group';
    const s = document.createElement('span');
    s.className = 'group-open:inline';
    d.append(s);
    d.open = true;
    document.body.append(d);
    expect(s.matches(SEL_INLINE)).toBe(true);
    d.open = false;
    expect(s.matches(SEL_INLINE)).toBe(false);
    d.remove();
  });

  it('plegado: se lee «Ver detalle técnico» y la flecha apunta a la derecha', () => {
    const { container } = render(
      <BenchmarksView
        carpetaVigilada="/tmp/goverlay-logs"
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro no se puede leer.',
          detalle: 'os error 13',
          configurar: vi.fn(),
        }}
      />
    );
    const details = container.querySelector('[data-testid="suspension-detalle-tecnico"]')!;
    const ver = details.querySelector('summary .group-open\\:hidden')!;
    const ocultar = details.querySelector('summary .group-open\\:inline')!;
    const icono = details.querySelector('summary svg')!;

    // Cerrado: la regla de abierto no se cumple, así que rige el estado plegado.
    expect(details.hasAttribute('open')).toBe(false);
    expect(ver.textContent).toBe('Ver detalle técnico');
    expect(ocultar.textContent).toBe('Ocultar detalle técnico');
    expect(icono.matches(SEL_ROTATE)).toBe(false);
  });

  it('abierto: rige «Ocultar detalle técnico» y la flecha gira 90°', () => {
    const { container } = render(
      <BenchmarksView
        carpetaVigilada="/tmp/goverlay-logs"
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro no se puede leer.',
          detalle: 'os error 13',
          configurar: vi.fn(),
        }}
      />
    );
    const details = container.querySelector('[data-testid="suspension-detalle-tecnico"]')!;
    details.setAttribute('open', '');

    const ver = details.querySelector('summary .group-open\\:hidden')!;
    const ocultar = details.querySelector('summary .group-open\\:inline')!;
    const icono = details.querySelector('summary svg')!;

    // Con el <details> abierto y `group` en él, el selector sí se cumple.
    expect(ver.matches(SEL_HIDDEN)).toBe(true);
    expect(ocultar.matches(SEL_INLINE)).toBe(true);
    expect(icono.matches(SEL_ROTATE)).toBe(true);
    expect(ocultar.textContent).toBe('Ocultar detalle técnico');
  });

  it('el violeta sigue en reposo: --action, no el token secundario', () => {
    const { container } = render(
      <BenchmarksView
        carpetaVigilada="/tmp/goverlay-logs"
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro no se puede leer.',
          detalle: 'os error 13',
          configurar: vi.fn(),
        }}
      />
    );
    const summary = container.querySelector(
      '[data-testid="suspension-detalle-tecnico"] summary'
    )!;
    const clase = summary.getAttribute('class') ?? '';

    expect(clase).toContain('text-[var(--action)]');
    // Sin hover ni focus: la clase del color es la del estado de reposo.
    expect(clase).not.toContain('text-[var(--text-muted)]');
    expect(clase).not.toContain('text-[var(--text-dim)]');
  });

  it('sin estado React añadido: el desplegable sigue siendo nativo y conserva testid y foco', () => {
    const { container } = render(
      <BenchmarksView
        carpetaVigilada="/tmp/goverlay-logs"
        recogida={{
          activo: false,
          ultima: null,
          checking: false,
          suspendida: 'El registro no se puede leer.',
          detalle: 'os error 13',
          configurar: vi.fn(),
        }}
      />
    );
    const details = container.querySelector('[data-testid="suspension-detalle-tecnico"]')!;
    const summary = details.querySelector('summary')!;

    expect(details.tagName.toLowerCase()).toBe('details');
    expect(summary.tagName.toLowerCase()).toBe('summary');
    expect(summary.getAttribute('class') ?? '').toContain('focus-visible:ring-2');
    // El estado lo lleva el atributo `open` del propio elemento, no un useState.
    details.setAttribute('open', '');
    expect(details.hasAttribute('open')).toBe(true);
  });
});

/* ─────────────── 6.4.C · garantías de la reorganización visual ─────────────── */

describe('6.4.C · Benchmarks: historial continuo y controles conservados', () => {
  /**
   * C01: el historial ya no lleva scroll vertical propio. Un segundo scroller dentro de la
   * vista peleaba con el de `App` (`main .overflow-y-auto`), que es el que usan la captura
   * y la restauración de posición al abrir y cerrar el detalle: dos barras verticales en la
   * misma pantalla y el historial cortado a 500 px.
   *
   * Se comprueba sobre el contenedor de la lista, no sobre toda la vista: un scroll
   * **horizontal** legítimo en otra parte (comparativas) no debe hacer fallar esta prueba.
   */
  /** Grabación mínima con la forma que devuelve Rust (`Benchmark`). */
  function grabacion(id: string, number: number) {
    return {
      id,
      profile_id: '',
      game_name: '7 Days to Die',
      appid: 251570,
      timestamp: '2026-11-20 10:00:00',
      duration_seconds: 60,
      avg_fps: 61.4,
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

  it('C01: el contenedor del historial no crea su propio scroll vertical', async () => {
    const g1 = grabacion('g1', 1);
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    const { container } = render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);
    await screen.findByTestId('abrir-detalle-g1');
    const articulo = Array.from(container.querySelectorAll<HTMLElement>('article')).find(
      (a) => /Historial de (este juego|todos los juegos)/i.test(a.textContent ?? '')
    );
    expect(articulo, 'el historial debe renderizarse').toBeTruthy();
    // El contenedor de las filas es el primer hijo que las agrupa.
    const lista = articulo!.querySelector<HTMLElement>('.space-y-3');
    expect(lista, 'la lista de filas debe existir').toBeTruthy();
    const clases = lista!.className;
    expect(clases).not.toMatch(/overflow-y-auto|overflow-auto|overflow-scroll/);
    expect(clases).not.toMatch(/max-h-\[/);
    expect(clases).not.toMatch(/\bpr-1\b/);
  });

  /**
   * C02/C03: los controles del formulario siguen ahí, con sus roles y su acción
   * principal. La reorganización es visual: nada de esto puede desaparecer.
   */
  it('C03: conserva los campos del análisis manual y la acción principal', () => {
    render(<BenchmarksView />);
    expect(screen.getByLabelText(/Ruta del log de MangoHud/i)).toBeTruthy();
    expect(screen.getByLabelText(/Notas \(opcional\)/i)).toBeTruthy();
    const accion = screen.getByRole('button', { name: /Analizar y guardar benchmark/i });
    expect((accion as HTMLButtonElement).disabled).toBe(false);
  });

  it('C02: conserva los grupos de opciones de duración y calentamiento', () => {
    render(<BenchmarksView />);
    expect(screen.getByRole('radiogroup', { name: 'Duración de la grabación' })).toBeTruthy();
    expect(
      screen.getByRole('radiogroup', { name: 'Segundos iniciales que se descartan' })
    ).toBeTruthy();
  });

  /**
   * C04: la ruta manual y la carpeta vigilada son **dos** campos distintos y siguen
   * siendo independientes. Escribir en uno no puede cambiar el otro: es la garantía que
   * impide que la separación visual se convierta en acoplamiento.
   */
  it('C04: la ruta manual y la carpeta vigilada se editan por separado', () => {
    const onCarpetaVigiladaChange = vi.fn();
    render(
      <BenchmarksView
        carpetaVigilada="/vigilada"
        onCarpetaVigiladaChange={onCarpetaVigiladaChange}
      />
    );
    const manual = screen.getByLabelText(/Ruta del log de MangoHud/i) as HTMLInputElement;
    const vigilada = screen.getByLabelText(/Carpeta vigilada/i) as HTMLInputElement;
    expect(manual).not.toBe(vigilada);
    expect(vigilada.value).toBe('/vigilada');

    fireEvent.change(vigilada, { target: { value: '/otra' } });
    // Solo se avisa del cambio de la carpeta vigilada; la ruta manual no se toca.
    expect(onCarpetaVigiladaChange).toHaveBeenCalledWith('/otra');
    expect(manual.value).not.toBe('/otra');
  });

  /**
   * C05: la fila compacta conserva sus dos acciones y los datos que la identifican.
   */
  it('C05: la fila compacta conserva «Ver detalle» y «Eliminar benchmark»', async () => {
    const g1 = grabacion('g1', 7);
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);
    await screen.findByTestId('abrir-detalle-g1');
    expect(screen.getByTestId('abrir-detalle-g1')).toBeTruthy();
    expect(screen.getByLabelText('Eliminar benchmark')).toBeTruthy();
    // El número de prueba y la velocidad media siguen visibles en la fila. «Prueba 7»
    // aparece además en el selector de grupos, así que se acota a la fila del historial.
    const fila = screen.getByTestId('abrir-detalle-g1').closest('div.grid')!;
    expect(within(fila as HTMLElement).getByText(/Prueba 7/)).toBeTruthy();
    expect(within(fila as HTMLElement).getByText('Velocidad')).toBeTruthy();
    expect(within(fila as HTMLElement).getByText(/^61/)).toBeTruthy();
  });

  /**
   * C07: la guía arranca plegada y se puede desplegar. El contenido sigue en el DOM (no se
   * ha borrado nada), pero no ocupa pantalla hasta que se pide.
   */
  it('C07: la guía rápida arranca cerrada y su contenido sigue disponible', () => {
    const { container } = render(<BenchmarksView />);
    const guia = Array.from(container.querySelectorAll<HTMLElement>('details')).find((d) =>
      /Gu[ií]a r[áa]pida de benchmarks/i.test(d.textContent ?? '')
    );
    expect(guia, 'la guía debe existir como <details>').toBeTruthy();
    expect(guia!.hasAttribute('open')).toBe(false);
    // El contenido no se ha eliminado: sigue dentro, plegado.
    expect(guia!.textContent).toMatch(/Ejemplo pr[áa]ctico/i);
    expect(guia!.textContent).toMatch(/\+16[.,]7 ?% de FPS/);
  });
});

/* ─────────── 6.4.C · F05: cobertura proporcional de la reorganización ─────────── */

describe('6.4.C · F05: opciones, estados y distribución adaptable', () => {
  /** Grabación mínima con la forma que devuelve Rust (`Benchmark`). */
  function grabacion(id: string, number: number) {
    return {
      id,
      profile_id: '',
      game_name: '7 Days to Die',
      appid: 251570,
      timestamp: '2026-11-20 10:00:00',
      duration_seconds: 60,
      avg_fps: 61.4,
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

  it('duración y calentamiento ofrecen cuatro opciones reales cada uno', async () => {
    // `changeDuration` es asíncrona: marca de forma optimista y confirma contra Rust. Si el
    // comando rechaza, revierte. Se simula el éxito para comprobar el camino real.
    (api as Record<string, unknown>).setMangohudLogDuration = vi.fn().mockResolvedValue(undefined);
    render(<BenchmarksView />);
    const duracion = screen.getByRole('radiogroup', { name: 'Duración de la grabación' });
    const calentamiento = screen.getByRole('radiogroup', {
      name: 'Segundos iniciales que se descartan',
    });
    // Cuatro opciones, no una muestra: la reorganización no puede haber perdido ninguna.
    expect(within(duracion).getAllByRole('radio')).toHaveLength(4);
    expect(within(calentamiento).getAllByRole('radio')).toHaveLength(4);
    // Y son seleccionables de verdad: al pulsar una, queda marcada.
    const segunda = within(duracion).getAllByRole('radio')[1];
    fireEvent.click(segunda);
    await waitFor(() => expect(segunda.getAttribute('aria-checked')).toBe('true'));
  });

  it('el botón de analizar está disponible y pasa a «Analizando…» mientras trabaja', async () => {
    // Se retiene la promesa para observar el estado intermedio real, no uno simulado.
    let resolver: (v: unknown) => void = () => {};
    (api as Record<string, unknown>).analyzeMangohudLog = vi.fn(
      () => new Promise((r) => { resolver = r; })
    );
    render(<BenchmarksView />);
    const boton = screen.getByRole('button', { name: /Analizar y guardar benchmark/i });
    expect((boton as HTMLButtonElement).disabled).toBe(false);

    fireEvent.click(boton);
    const analizando = await screen.findByRole('button', { name: /Analizando/i });
    // Deshabilitado mientras dura: no se puede encadenar un segundo análisis.
    expect((analizando as HTMLButtonElement).disabled).toBe(true);

    resolver(null);
    await waitFor(() => {
      expect(
        (screen.getByRole('button', { name: /Analizar y guardar benchmark/i }) as HTMLButtonElement)
          .disabled
      ).toBe(false);
    });
  });

  /**
   * La ruta manual es estado interno (persistido en `localStorage`); la carpeta vigilada es
   * una prop con su propio callback. La independencia se comprueba en las dos direcciones:
   * escribir en una no puede cambiar la otra ni avisar de su cambio.
   */
  it('la ruta manual y la carpeta vigilada son independientes en ambas direcciones', () => {
    const onCarpetaVigiladaChange = vi.fn();
    render(
      <BenchmarksView
        carpetaVigilada="/vigilada"
        onCarpetaVigiladaChange={onCarpetaVigiladaChange}
      />
    );
    const manual = screen.getByLabelText(/Ruta del log de MangoHud/i) as HTMLInputElement;
    const vigilada = screen.getByLabelText(/Carpeta vigilada/i) as HTMLInputElement;
    expect(vigilada.value).toBe('/vigilada');

    // Vigilada → manual: la carpeta vigilada cambia y se avisa; la ruta manual no se toca.
    const manualAntes = manual.value;
    fireEvent.change(vigilada, { target: { value: '/otra-vigilada' } });
    expect(onCarpetaVigiladaChange).toHaveBeenCalledWith('/otra-vigilada');
    expect(manual.value).toBe(manualAntes);

    // Manual → vigilada: la ruta manual cambia y **no** se avisa de la carpeta vigilada.
    (onCarpetaVigiladaChange as ReturnType<typeof vi.fn>).mockClear();
    const vigiladaAntes = vigilada.value;
    fireEvent.change(manual, { target: { value: '/otro-manual' } });
    expect(manual.value).toBe('/otro-manual');
    expect(onCarpetaVigiladaChange).not.toHaveBeenCalled();
    expect(vigilada.value).toBe(vigiladaAntes);
  });

  /**
   * F05: la guía se abre y se cierra con el atributo `open` de `<details>`.
   *
   * LIMITACIÓN: jsdom no implementa el comportamiento nativo de activación de
   * `<summary>` (pulsarlo no alterna `open` por sí solo). Por eso aquí se comprueba el
   * contrato que sí es verificable —que el contenido está asociado al `<details>` y que
   * `open` lo controla—, y la interacción real con clic o teclado queda para la
   * validación en el equipo. No se simula el clic y se presenta como si probara el widget.
   */
  it('la guía es un <details> cerrado cuyo contenido depende de `open`', () => {
    const { container } = render(<BenchmarksView />);
    const guia = Array.from(container.querySelectorAll<HTMLDetailsElement>('details')).find(
      (d) => /Gu[ií]a r[áa]pida de benchmarks/i.test(d.textContent ?? '')
    );
    expect(guia).toBeTruthy();
    expect(guia!.tagName).toBe('DETAILS');
    // Arranca cerrada y el contenido sigue dentro (plegado, no eliminado).
    expect(guia!.open).toBe(false);
    expect(guia!.querySelector('summary')).toBeTruthy();
    expect(guia!.textContent).toMatch(/Ejemplo pr[áa]ctico/i);

    // El contenido se muestra u oculta por `open`, que es el mecanismo nativo.
    guia!.open = true;
    expect(guia!.open).toBe(true);
  });

  /**
   * F05: distribución adaptable **declarada** del historial.
   *
   * LIMITACIÓN: jsdom no aplica CSS, así que esta prueba NO acredita el aspecto real de la
   * rejilla. Lo que fija es lo que sí se puede verificar: que la fila declara una
   * distribución en la base (anchos estrechos) y no solo en un breakpoint, y que la
   * identidad y las acciones ocupan fila completa en la base. La comprobación visual
   * corresponde al equipo.
   */
  it('la fila del historial declara una distribución coherente en los tres escalones', async () => {
    const g1 = grabacion('g1', 1);
    (api.loadBenchmarks as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    (api.loadBenchmarksForGame as ReturnType<typeof vi.fn>).mockResolvedValue([g1]);
    render(<BenchmarksView currentAppid={251570} currentGameName="7 Days to Die" />);
    await screen.findByTestId('abrir-detalle-g1');

    const fila = screen.getByTestId('abrir-detalle-g1').closest<HTMLElement>('div.grid');
    expect(fila, 'la fila debe ser una rejilla').toBeTruthy();
    const clases = fila!.className;

    // Cinco hijos fijos, en el orden del DOM que exige la distribución.
    const hijos = Array.from(fila!.children) as HTMLElement[];
    expect(hijos).toHaveLength(5);
    const [identidad, ...resto] = hijos;
    const metricas = resto.slice(0, 3);
    const acciones = resto[3];

    /* La rejilla declara **tres columnas explícitas** hasta `2xl`. Es la garantía que
       falló en F01-A: con dos columnas declaradas y una identidad que pide `col-span-3`,
       el navegador crea una columna implícita y las métricas dejan de repartirse una por
       columna. Se comprueba la coherencia de la declaración, no el renderizado: jsdom no
       aplica CSS y no puede acreditar el aspecto real. */
    expect(clases).toMatch(/(^|\s)grid-cols-3(\s|$)/);
    expect(clases).toMatch(/(^|\s)lg:grid-cols-3(\s|$)/);
    // En `2xl` sí hay cinco columnas: una por hijo, en una sola fila.
    expect(clases).toMatch(/2xl:grid-cols-\[minmax\(0,2fr\)_repeat\(3,minmax\(0,1fr\)\)_auto\]/);
    // Ningún escalón intermedio declara una rejilla de dos columnas.
    expect(clases).not.toMatch(/md:grid-cols-/);
    expect(clases).not.toMatch(/lg:grid-cols-\[[^\]]*minmax\(0,1fr\)_auto/);

    // Base: identidad y acciones a las tres columnas, cada una en su fila.
    expect(identidad.className).toMatch(/col-span-3/);
    expect(identidad.className).toMatch(/row-start-1/);
    expect(acciones.className).toMatch(/col-span-3/);
    expect(acciones.className).toMatch(/row-start-3/);
    // Las tres métricas, una por columna, en la fila 2. Se comprueba cada índice de forma
    // explícita: una regex construida en bucle es innecesaria y menos legible.
    expect(metricas[0].className).toMatch(/col-start-1/);
    expect(metricas[1].className).toMatch(/col-start-2/);
    expect(metricas[2].className).toMatch(/col-start-3/);
    for (const m of metricas) expect(m.className).toMatch(/row-start-2/);

    // Escalón `lg`: identidad 2 columnas, acciones en la 3 de la fila 1, métricas en la 2.
    expect(identidad.className).toMatch(/lg:col-span-2/);
    expect(acciones.className).toMatch(/lg:col-start-3/);
    expect(acciones.className).toMatch(/lg:row-start-1/);
    metricas.forEach((m) => expect(m.className).not.toMatch(/lg:col-start-/));

    // `2xl`: se restablecen fila y columna para que no se impongan las anteriores. La
    // identidad fija la columna 1 explícitamente; el resto vuelve a colocación automática.
    expect(identidad.className).toMatch(/2xl:col-span-1/);
    expect(identidad.className).toMatch(/2xl:col-start-1/);
    expect(identidad.className).toMatch(/2xl:row-start-auto/);
    for (const hijo of [...metricas, acciones]) {
      expect(hijo.className).toMatch(/2xl:col-start-auto/);
      expect(hijo.className).toMatch(/2xl:row-start-auto/);
    }

    // Sin alto fijo ni scroll propio: la fila crece con el texto.
    expect(clases).not.toMatch(/max-h-|overflow-y-auto|overflow-auto/);
  });
});

/* ══════════════ [6.4.D · UX-02] Cambio observado, color descriptivo ══════════════ */

/**
 * El color de la columna de cambio sale de `higherIsBetter`, la orientación que ya declara
 * `comparisonRows.ts` para cada métrica (espejo de `mas_es_mejor` de Rust), y **no** del
 * signo bruto ni de un catálogo nuevo.
 *
 * Se acredita aquí, con las filas reales de `buildRows`, que:
 * - bajar el frametime, el jitter o el peor fotograma es **favorable** aunque el número baje;
 * - subir los FPS es favorable;
 * - un cambio nulo o sin orientación queda **neutro**;
 * - el color **no** decide el veredicto: la columna «Resultado» no cambia por esto.
 */
describe('BenchmarksView · UX-02 el color describe la dirección, no juzga', () => {
  const comparacion = (base: Partial<Benchmark>, test: Partial<Benchmark>): BenchmarkComparison =>
    ({
      baseline: {
        id: 'a',
        game_name: 'Palworld',
        appid: 1623730,
        timestamp: '2026-11-20 10:00:00',
        avg_fps: 60,
        fps_1_percent_low: 50,
        fps_0_1_percent_low: 40,
        max_fps: 80,
        min_fps: 30,
        frame_time_avg: 16.6,
        frame_time_1_percent_high: 20,
        total_frames: 600,
        spikes_per_min: 2,
        pct_over_33ms: 1,
        jitter_ms: 1.5,
        worst_frame_ms: 25,
        number: 1,
        snapshot: null,
        ...base,
      },
      test: {
        id: 'b',
        game_name: 'Palworld',
        appid: 1623730,
        timestamp: '2026-11-21 10:00:00',
        avg_fps: 60,
        fps_1_percent_low: 50,
        fps_0_1_percent_low: 40,
        max_fps: 80,
        min_fps: 30,
        frame_time_avg: 16.6,
        frame_time_1_percent_high: 20,
        total_frames: 600,
        spikes_per_min: 2,
        pct_over_33ms: 1,
        jitter_ms: 1.5,
        worst_frame_ms: 25,
        number: 2,
        snapshot: null,
        ...test,
      },
      fps_change_percent: 0,
      fps_1_percent_change_percent: 0,
      fps_0_1_percent_change_percent: 0,
      frame_time_change_percent: 0,
      conclusion: '',
      noise_percent: 5,
      within_noise: false,
    }) as BenchmarkComparison;

  /** Pinta la tabla con las filas y el modelo reales del proyecto. */
  const pintar = (c: BenchmarkComparison) => {
    const rows = buildRows(c);
    const modelo = presentarSinEvaluacion(c);
    render(<DetailsTable rows={rows} modelo={modelo} />);
    return { rows, modelo };
  };

  const direccion = (key: string) =>
    screen.getByTestId(`cambio-${key}`).getAttribute('data-cambio-direccion') as string;

  it('subir los FPS medios es favorable', () => {
    pintar(comparacion({}, { avg_fps: 72 }));
    expect(direccion('avg')).toBe('favorable');
  });

  it('bajar los FPS medios es desfavorable', () => {
    pintar(comparacion({}, { avg_fps: 48 }));
    expect(direccion('avg')).toBe('desfavorable');
  });

  it('bajar el frametime es favorable aunque el número descienda', () => {
    // El caso que motivaba la corrección: 16,6 → 12,5 ms es ▼ y aun así va a mejor.
    pintar(comparacion({}, { frame_time_avg: 12.5 }));
    const el = screen.getByTestId('cambio-ft');
    expect(el.getAttribute('data-cambio-direccion')).toBe('favorable');
    // La flecha sigue diciendo que el número bajó: no se disfraza el hecho medido.
    expect(el.textContent).toContain('▼');
  });

  it('subir el frametime es desfavorable', () => {
    pintar(comparacion({}, { frame_time_avg: 22 }));
    expect(direccion('ft')).toBe('desfavorable');
  });

  it('bajar el jitter y el peor fotograma es favorable', () => {
    pintar(comparacion({}, { jitter_ms: 0.7, worst_frame_ms: 18 }));
    expect(direccion('jitter')).toBe('favorable');
    expect(direccion('worst')).toBe('favorable');
  });

  it('un cambio nulo es neutro, no favorable', () => {
    pintar(comparacion({}, {}));
    expect(direccion('avg')).toBe('neutro');
    expect(direccion('ft')).toBe('neutro');
  });

  it('sin orientación no se inventa una dirección, suba o baje el número', () => {
    /*
     * [F02] La prueba anterior forzaba a la vez `higherIsBetter: undefined` **y**
     * `change: 0`. Con cambio cero la primera condición ya devolvía `neutro`, así que la
     * prueba pasaba sin ejercitar nunca la ausencia de orientación: el defecto quedaba
     * tapado. Ahora se usa un cambio finito y distinto de cero, en los dos sentidos.
     */
    for (const cambio of [10, -10]) {
      const c = comparacion({}, { avg_fps: 90 });
      const rows = buildRows(c).map((r) =>
        r.key === 'avg' ? { ...r, higherIsBetter: undefined as never, change: cambio } : r
      );
      const { unmount } = render(
        <DetailsTable rows={rows} modelo={presentarSinEvaluacion(c)} />
      );
      // Sin orientación acreditada no hay dirección: ni favorable ni desfavorable.
      expect(direccion('avg')).toBe('neutro');
      unmount();
    }
  });

  it('la cabecera dice «Cambio observado» y aclara que no es «mejora»', () => {
    pintar(comparacion({}, { avg_fps: 72 }));
    expect(screen.getByText(/Cambio observado/i)).toBeTruthy();
    // La aclaración está en el texto de la cabecera, no solo en un title.
    expect(screen.getByText(/dirección, no mejora/i)).toBeTruthy();
  });

  it('el color no cambia el veredicto: la columna «Resultado» sale del modelo', () => {
    // Mismo cambio favorable en el número, pero sin evaluación: el resultado sigue siendo
    // descriptivo y no se convierte en «Mejor» por estar en verde.
    pintar(comparacion({}, { avg_fps: 72 }));
    const tabla = screen.getByTestId('cambio-avg').closest('div')!;
    const texto = tabla.parentElement?.parentElement?.textContent ?? '';
    expect(texto).toMatch(/Descriptiva/i);
    expect(texto).not.toMatch(/Mejor candidata/i);
  });

  it('no usa verde ni rojo de veredicto, sino los tokens descriptivos', () => {
    pintar(comparacion({ avg_fps: 60 }, { avg_fps: 72, frame_time_avg: 14 }));
    const favorable = screen.getByTestId('cambio-avg').getAttribute('class') ?? '';
    expect(favorable).toContain('--cambio-favorable');
    // Ni el verde de veredicto ni el rojo de veredicto.
    expect(favorable).not.toMatch(/emerald|green-400|text-green/);
    expect(favorable).not.toMatch(/red-400/);
  });
});
