import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import type { Benchmark, GroupComparison } from '../lib/types';

const loadBenchmarksForGame = vi.fn();
const deleteBenchmark = vi.fn();
const deleteBenchmarksForGame = vi.fn();
// Borrado global: se espía para comprobar que desde esta ventana **no** se usa nunca.
const deleteAllBenchmarks = vi.fn();
const compareBenchmarkGroups = vi.fn();
// [C.1.D.2] 1+1 se evalúa por el camino **individual**, no por el de grupos.
const compareBenchmarksEvaluada = vi.fn();
const identidadesDelHistorial = vi.fn();
// [6.5.D.1] La pestaña de comparaciones guardadas lee el inventario y la colección.
const inventarioDeDatos = vi.fn();
// [F18-r4] La pertenencia la resuelve Rust: la vista pide la presentación y obedece.
const presentacionDeJuego = vi.fn();
const loadComparisons = vi.fn();
const deleteComparison = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    loadBenchmarksForGame: (...a: unknown[]) => loadBenchmarksForGame(...a),
    deleteBenchmark: (...a: unknown[]) => deleteBenchmark(...a),
    deleteBenchmarksForGame: (...a: unknown[]) => deleteBenchmarksForGame(...a),
    deleteAllBenchmarks: (...a: unknown[]) => deleteAllBenchmarks(...a),
    compareBenchmarkGroups: (...a: unknown[]) => compareBenchmarkGroups(...a),
    compareBenchmarksEvaluada: (...a: unknown[]) => compareBenchmarksEvaluada(...a),
    identidadesDelHistorial: (...a: unknown[]) => identidadesDelHistorial(...a),
    inventarioDeDatos: (...a: unknown[]) => inventarioDeDatos(...a),
    presentacionDeJuego: (...a: unknown[]) => presentacionDeJuego(...a),
    loadComparisons: (...a: unknown[]) => loadComparisons(...a),
    deleteComparison: (...a: unknown[]) => deleteComparison(...a),
  },
}));

import { PruebasJuego } from './PruebasJuego';

function bench(
  id: string,
  n: number,
  { low1 = 50, fps = 60, low01 = 40, ts = '2026-11-01T10:00:00' } = {}
): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: ts,
    duration_seconds: 60,
    avg_fps: fps,
    fps_1_percent_low: low1,
    fps_0_1_percent_low: low01,
    max_fps: 120,
    min_fps: 10,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 33,
    total_frames: 3600,
    notes: null,
    launch_command: '',
    number: n,
  };
}

const grupo = (): GroupComparison[] => [
  {
    version_metodologia: 1,
    metric: 'avg_fps',
    veredicto: 'mejora',
    referencia: { presentadas: 2, validas: 2 },
    candidata: { presentadas: 2, validas: 2 },
    mediana_referencia: 55,
    mediana_candidata: 60,
    change_percent: 9,
    variacion: {
      margen_practico_percent: 3,
      incertidumbre_bootstrap_percent: { bajo_percent: 2, alto_percent: 16 },
    },
  },
];

const renderVista = (props: Partial<Parameters<typeof PruebasJuego>[0]> = {}) => {
  const onClose = vi.fn();
  const onMedir = vi.fn();
  const vista = render(
    <PruebasJuego
      appid={1623730}
      gameName="Palworld"
      onClose={onClose}
      onMedir={onMedir}
      {...props}
    />
  );
  // `vista` permite cambiar props sobre la **misma** instancia: un `render` nuevo crearía otro
  // estado y no probaría las transiciones reales.
  return { onClose, onMedir, vista };
};

/** Identidad resuelta por Rust, tal como la devuelve `identidadesDelHistorial`. */
const acreditada = {
  pertenencia: 'acreditada',
  se_muestra: true,
  comparable: true,
  aviso: '',
  explicacion: '',
};

/** Pendiente de confirmar: Rust **no** la incluye en el borrado masivo por juego. */
const pendiente = {
  pertenencia: 'pendiente',
  se_muestra: true,
  comparable: false,
  aviso: 'Identidad pendiente de confirmar',
  explicacion:
    'La grabación está conservada, pero todavía no se puede utilizar en comparaciones.',
};

beforeEach(() => {
  loadBenchmarksForGame.mockReset().mockResolvedValue([]);
  // Por defecto, identidad acreditada: el caso normal de la ficha. Se devuelve un mapa
  // derivado del historial en cada llamada, porque las pruebas cambian de grabaciones.
  identidadesDelHistorial.mockReset().mockImplementation(async (bs: Benchmark[]) => {
    const mapa: Record<string, unknown> = {};
    for (const b of bs) {
      mapa[b.id] = {
        pertenencia: 'acreditada',
        se_muestra: true,
        comparable: true,
        aviso: '',
        explicacion: '',
      };
    }
    return mapa;
  });
  // [6.5.D.1] Por defecto no hay comparaciones guardadas ni inventario que las asocie:
  // la pestaña nueva funciona, pero vacía. Las pruebas que la ejercitan lo sustituyen.
  inventarioDeDatos.mockReset().mockResolvedValue([]);
  // Por defecto Rust no resuelve: el juego no conserva datos.
  presentacionDeJuego.mockReset().mockResolvedValue({
    sin_resolucion: { motivo: 'sin_datos' },
  });
  loadComparisons.mockReset().mockResolvedValue([]);
  deleteComparison.mockReset().mockResolvedValue(undefined);
  deleteBenchmark.mockReset().mockResolvedValue(undefined);
  deleteBenchmarksForGame.mockReset().mockResolvedValue(0);
  // El IPC devuelve el sobre `{ metricas, evaluacion }`: el estado global lo decide Rust.
  // [C.1.D.2] Forma real de `compare_benchmarks_evaluada`: la comparación vive **dentro**
  // de la confirmación y la evaluación es `EvaluacionPersistida`, no el sobre de grupos.
  compareBenchmarksEvaluada.mockReset().mockResolvedValue({
    comparacion: {
      baseline: { id: 'a', avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
      test: { id: 'b', avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
      deltas: {},
    },
    evaluacion: {
      metodologia_interpretacion: 'v1',
      evaluada_en: '2026-11-01 10:00:00',
      referencia: { id: 'a' },
      candidata: { id: 'b' },
      estado: 'mejora',
      confianza: 'provisional',
      condiciones: { compatibilidad_metodologica: 'establecida' },
      motivos: [],
      limitaciones: [],
      metricas: [],
    },
  });
  compareBenchmarkGroups.mockReset().mockResolvedValue({
    metricas: grupo(),
    evaluacion: {
      version_metodologia: 1,
      estado: 'favorable',
      codigo: 'favorable',
      favor: 'candidata',
      concluyentes_a_favor: ['avg_fps'],
      concluyentes_en_contra: [],
      sin_datos_suficientes: [],
      no_comparables: [],
      sin_peso_en_el_conjunto: [],
      evaluadas: ['avg_fps'],
      comparabilidad: 'compatible',
      por_metrica: [],
    },
  });
});

afterEach(cleanup);

describe('PruebasJuego (historial del juego abierto)', () => {
  it('pide al backend solo las grabaciones de este juego, con appid y nombre', async () => {
    renderVista();
    // El nombre no es decorativo: sin él, las grabaciones antiguas (appid 0, porque
    // MangoHud no escribe el AppID) no se encontraban y la ventana salía vacía.
    await waitFor(() =>
      expect(loadBenchmarksForGame).toHaveBeenCalledWith({
        appid: 1623730,
        gameName: 'Palworld',
      })
    );
  });

  it('encuentra la prueba guardada antes, cuando aún no había appid', async () => {
    // Reproduce el fallo reportado: una grabación antigua de Palworld con appid 0.
    loadBenchmarksForGame.mockResolvedValue([{ ...bench('vieja', 1), appid: 0 }]);
    renderVista();

    // El historial se titula en singular y gramaticalmente correcto.
    expect(await screen.findByText('Historial de 1 grabación')).toBeTruthy();
    expect(screen.queryByText('Historial de 1 grabaciones')).toBeNull();
    // Y no se queda en el aviso de «todavía no hay pruebas».
    expect(screen.queryByText(/Todavía no hay pruebas/)).toBeNull();
  });

  it('titula con el nombre del juego, no de forma genérica', () => {
    renderVista();
    expect(screen.getByRole('heading', { name: 'Palworld' })).toBeTruthy();
  });

  it('avisa de cómo grabar cuando no hay pruebas, sin inventar datos', async () => {
    renderVista();
    expect(await screen.findByText(/Todavía no hay pruebas de Palworld/)).toBeTruthy();
    // Sin grabaciones no se pinta el historial.
    expect(screen.queryByText(/Historial de \d+ grabaci/i)).toBeNull();
    expect(screen.getByText(/Medir la primera/)).toBeTruthy();
  });

  it('enseña el ranking del juego cuando ya hay grabaciones', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    renderVista();
    const ranking = await screen.findByText('Historial de 2 grabaciones');
    // Dentro del ranking: el selector de grupos también nombra las pruebas.
    const tarjeta = ranking.closest('article')!;
    expect(within(tarjeta).getByText(/Prueba 2/)).toBeTruthy();
  });

  it('ordena por 1 % low y no por FPS medios', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('muchos-fps', 1, { low1: 30, fps: 120 }),
      bench('pareja', 2, { low1: 55, fps: 70 }),
    ]);
    renderVista();

    const ranking = await screen.findByText('Historial de 2 grabaciones');
    // El orden es el contrato que importa: la de peor promedio pero mejor 1 % low va
    // primera. Sin marca «Mejor»: el nombre de la prueba ya es el texto completo.
    const tarjeta = ranking.closest('article')!;
    const filas = within(tarjeta).getAllByText(/Prueba \d$/).map((n) => n.textContent);
    expect(filas).toEqual(['Prueba 2', 'Prueba 1']);
    // Y no se corona a nadie.
    expect(within(tarjeta).queryByText(/Mejor/)).toBeNull();
  });

  it('borra una grabación individual pidiendo confirmación', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    renderVista();

    fireEvent.click(await screen.findByLabelText('Borrar Prueba 1'));
    // Aún no se ha borrado: primero se confirma.
    expect(deleteBenchmark).not.toHaveBeenCalled();

    const dialogo = screen.getByRole('heading', { name: /¿Borrar Prueba 1\?/ }).closest('div')!
      .parentElement!;
    fireEvent.click(within(dialogo).getByRole('button', { name: 'Borrar' }));

    await waitFor(() => expect(deleteBenchmark).toHaveBeenCalledWith('a'));
  });

  it('borra solo el historial de este juego, no el de todos', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    deleteBenchmarksForGame.mockResolvedValue(2);
    renderVista();

    fireEvent.click(await screen.findByText(/Borrar todas/));

    const titulo = screen.getByRole('heading', { name: /borrar las grabaciones de este juego/i });
    const cuadro = titulo.closest('div')!.parentElement!;
    fireEvent.click(within(cuadro).getByRole('button', { name: 'Borrar todas' }));

    await waitFor(() =>
      expect(deleteBenchmarksForGame).toHaveBeenCalledWith({
        appid: 1623730,
        gameName: 'Palworld',
      })
    );
  });

  it('la confirmación no promete borrar una grabación de identidad pendiente', async () => {
    // Caso real de la validación: la Prueba 1 estaba pendiente y el motor la conservó,
    // aunque el diálogo anunciaba el total del historial.
    loadBenchmarksForGame.mockResolvedValue([
      bench('a', 1),
      bench('b', 2, { low1: 70 }),
      bench('c', 5, { low1: 65 }),
    ]);
    identidadesDelHistorial.mockResolvedValue({
      a: pendiente,
      b: acreditada,
      c: acreditada,
    });
    renderVista();

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todas/i }));
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBeGreaterThan(1));
    const confirmacion = screen
      .getAllByRole('dialog')
      .find((d) => /Se eliminarán/i.test(d.textContent ?? '')) as HTMLElement;
    const texto = confirmacion.textContent ?? '';

    // Se nombra la que se conserva, con el motivo real.
    expect(texto).toContain('Prueba 1 se conservará porque su identidad está pendiente');
    // No se anuncia el total del historial: el motor solo borrará las acreditadas.
    expect(texto).not.toContain('las 3 grabaciones');
    expect(texto).not.toMatch(/Se eliminarán las \d+ grabaciones/);
    // Y se comunica lo que sí se conserva.
    expect(texto).toContain('«Comparaciones»');
    expect(texto).toContain('otros juegos');
  });

  it('con todas las identidades acreditadas no menciona ninguna conservación por identidad', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    renderVista();

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todas/i }));
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBeGreaterThan(1));
    const confirmacion = screen
      .getAllByRole('dialog')
      .find((d) => /Se eliminarán/i.test(d.textContent ?? '')) as HTMLElement;
    const texto = confirmacion.textContent ?? '';

    expect(texto).toContain('cuya pertenencia a este juego esté acreditada');
    expect(texto).not.toContain('se conservará porque su identidad');
    // Sigue avisando de las comparaciones, que el motor no toca.
    expect(texto).toContain('«Comparaciones»');
  });

  it('cancelar la confirmación no borra nada', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    renderVista();

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todas/i }));
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBeGreaterThan(1));
    const confirmacion = screen
      .getAllByRole('dialog')
      .find((d) => /Se eliminarán/i.test(d.textContent ?? '')) as HTMLElement;

    fireEvent.click(within(confirmacion).getByRole('button', { name: /Cancelar/i }));

    expect(deleteBenchmarksForGame).not.toHaveBeenCalled();
    expect(deleteAllBenchmarks).not.toHaveBeenCalled();
  });

  it('no ofrece «Borrar todas» con una sola grabación', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1)]);
    renderVista();
    await screen.findByText('Historial de 1 grabación');
    expect(screen.queryByText(/Borrar todas/)).toBeNull();
  });

  it('explica la retención de grabaciones junto al borrado, sin inventar un límite de comparaciones', async () => {
    /* [F10] Este historial pinta `RankingCard`, así que el texto era el mismo defecto: decía
       «como máximo 10 pruebas por juego» y que la número 11 borraba la más antigua. Ni las
       comparaciones guardadas tienen límite ni la retención expulsa siempre otra grabación. */
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    renderVista();
    expect(
      await screen.findByText(/El límite de 10 se aplica a las grabaciones/)
    ).toBeTruthy();
    expect(screen.queryByText(/como máximo 10 pruebas por juego/)).toBeNull();
  });

  it('con una sola grabación no se compara nada ni se ofrece el selector', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1)]);
    renderVista();
    // La grabación sí aparece en el historial: no se oculta por ser la única.
    const titulo = await screen.findByText('Historial de 1 grabación');
    const tarjeta = titulo.closest('article')!;
    expect(within(tarjeta).getByText(/Prueba 1/)).toBeTruthy();
    // Pero un historial ordenado no es una comparación: no se pide ninguna evaluación y
    // no se ofrece el selector, porque no hay con qué comparar.
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    expect(screen.queryByText(/Comparar pruebas/i)).toBeNull();
    expect(within(tarjeta).queryByText(/Mejor/)).toBeNull();
  });

  it('no compara por su cuenta aunque haya varias grabaciones', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('a', 1),
      bench('b', 2, { low1: 70 }),
      bench('c', 3),
      bench('d', 4, { low1: 65 }),
    ]);
    renderVista();
    // El selector aparece, pero **sin selección no se pide comparación**: el reparto
    // automático por mitades se retiró en 5.4.2.C.
    expect(await screen.findByText(/Comparar pruebas/i)).toBeTruthy();
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
  });

  it('al marcar referencia y candidata compara exactamente lo seleccionado', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('a', 1),
      bench('b', 2, { low1: 70 }),
    ]);
    renderVista();
    await screen.findByText(/Comparar pruebas/i);

    // Se espera a que llegue la identidad: hasta entonces nada es seleccionable, que es
    // justo la garantía que se añadió.
    await waitFor(() => expect(identidadesDelHistorial).toHaveBeenCalled());
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );

    // Se marcan a mano: «a» como referencia y «b» como candidata.
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));

    // [C.1.D.2] Marcar **no** evalúa: la evaluación la pide el botón.
    expect(compareBenchmarksEvaluada).not.toHaveBeenCalled();
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    fireEvent.click(screen.getByTestId('comparar-pruebas'));

    // [C.1.D.2] Una prueba por lado es una **pareja**: se evalúa por el camino individual,
    // con la pareja orientada. Nunca por el motor de grupos, que estima con repeticiones
    // que aquí no existen.
    await waitFor(() =>
      expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null)
    );
    expect(compareBenchmarkGroups).not.toHaveBeenCalled();
    // El veredicto lo pone la evaluación de Rust que devolvió el IPC: la tarjeta lo
    // presenta, no lo deduce de las cifras.
    await waitFor(() =>
      // [T1] El veredicto nombra la grabación por su papel: la candidata, no «Después».
      expect(screen.getByText(/Mejor con Candidata/i)).toBeTruthy()
    );
  });

  it('una prueba marcada en un lado se mueve al marcarla en el otro', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2)]);
    renderVista();
    await screen.findByText(/Comparar pruebas/i);

    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );

    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 1 como candidata'));

    // Nunca queda en los dos grupos: la referencia se queda vacía.
    expect(screen.getByLabelText('Prueba 1 como referencia').getAttribute('aria-pressed')).toBe(
      'false'
    );
    expect(screen.getByLabelText('Prueba 1 como candidata').getAttribute('aria-pressed')).toBe(
      'true'
    );
  });

  it('un mapa de identidades anterior no autoriza nada mientras llega el del juego nuevo', async () => {
    // Defecto real: el mapa de identidades vivía en el estado de la vista y la limpieza
    // del efecto solo marcaba `vigente = false`. Entre que cambia el historial y llega su
    // respuesta, el mapa **anterior** seguía autorizando comparaciones.
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2)]);
    const { rerender } = render(
      <PruebasJuego
        appid={1623730}
        gameName="Palworld"
        onClose={vi.fn()}
        onMedir={vi.fn()}
      />
    );
    await waitFor(() => expect(identidadesDelHistorial).toHaveBeenCalled());

    // A partir de aquí la respuesta del juego nuevo no llega: se queda pendiente.
    identidadesDelHistorial.mockImplementation(() => new Promise(() => {}));

    // Juego **distinto**: con el mismo AppID la vista no recarga el historial. Se responde
    // según el AppID pedido, porque la vista usa el mismo método para los dos.
    // Los ids se repiten entre juegos a propósito: es lo que permite que un mapa del
    // historial anterior "encaje" con las filas del nuevo y las autorice por error.
    loadBenchmarksForGame.mockImplementation(async (arg: { appid?: number }) =>
      arg?.appid === 251570 ? [bench('a', 1), bench('b', 2)] : [bench('a', 1), bench('b', 2)]
    );
    rerender(
      <PruebasJuego
        appid={251570}
        gameName="Otro juego"
        onClose={vi.fn()}
        onMedir={vi.fn()}
      />
    );

    // Con la identidad del historial anterior en la mano, los botones parecerían válidos.
    // Mientras no haya veredicto vigente, no se puede montar ningún grupo.
    // Las filas del juego nuevo se cargan con su propio historial…
    await waitFor(() =>
      expect(loadBenchmarksForGame).toHaveBeenCalledWith(
        expect.objectContaining({ appid: 251570 })
      )
    );
    // …pero sin identidad vigente no se pueden marcar: el mapa anterior no autoriza.
    // Bloqueado, el botón cambia de etiqueta: «no se puede comparar».
    await waitFor(() =>
      expect(screen.getAllByLabelText(/no se puede comparar/).length).toBeGreaterThan(0)
    );
    expect(screen.queryByLabelText('Prueba 1 como referencia')).toBeNull();
    expect(screen.queryByLabelText('Prueba 2 como candidata')).toBeNull();
  });

  it('«medir» lleva a la pestaña de benchmarks en vez de duplicar el formulario', async () => {
    const { onMedir } = renderVista();
    fireEvent.click(await screen.findByText(/Medir la primera/));
    expect(onMedir).toHaveBeenCalledTimes(1);
  });

  it('copia el comando y lo confirma con un aviso', async () => {
    // El portapapeles no da señal visible: sin toast el usuario no sabe si se copió.
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.assign(navigator, { clipboard: { writeText } });
    loadBenchmarksForGame.mockResolvedValue([
      { ...bench('a', 1), launch_command: 'mangohud %command%' },
    ]);
    renderVista();

    fireEvent.click(await screen.findByLabelText('Copiar el comando de Prueba 1'));

    await waitFor(() => expect(writeText).toHaveBeenCalledWith('mangohud %command%'));
    expect(await screen.findByText('✓ Comando copiado')).toBeTruthy();
  });

  it('avisa si el portapapeles falla, sin romper la ventana', async () => {
    const writeText = vi.fn().mockRejectedValue(new Error('denegado'));
    Object.assign(navigator, { clipboard: { writeText } });
    loadBenchmarksForGame.mockResolvedValue([
      { ...bench('a', 1), launch_command: 'mangohud %command%' },
    ]);
    renderVista();

    fireEvent.click(await screen.findByLabelText('Copiar el comando de Prueba 1'));

    expect(await screen.findByText('❌ No se pudo copiar')).toBeTruthy();
  });

  it('Escape cierra la ventana', () => {
    const { onClose } = renderVista();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('el cierre no borra nada', async () => {
    const { onClose } = renderVista();
    fireEvent.click(screen.getByLabelText('Cerrar'));
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(deleteBenchmark).not.toHaveBeenCalled();
    expect(deleteBenchmarksForGame).not.toHaveBeenCalled();
  });
});

/**
 * Nombre comercial con subtítulo (defecto real de la Prueba 4).
 *
 * La Biblioteca llama al juego «Deskrawl: Idle ARPG»; MangoHud escribe «Deskrawl» y deja
 * `appid: 0`. La ventana decía «Todavía no hay pruebas» teniendo cuatro. La identidad la
 * decide Rust (`coinciden_por_identidad`); aquí se comprueba que la ventana **no** aplica
 * un segundo criterio por su cuenta: pasa appid y nombre tal cual y enseña lo que llega.
 */
describe('PruebasJuego · identidad pendiente (5.4.3.C.1.A)', () => {
  it('avisa de la identidad pendiente sin presentar la prueba como inválida', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2)]);
    // Rust ya resolvió: 'a' está pendiente de confirmar su identidad.
    identidadesDelHistorial.mockResolvedValue({
      a: {
        pertenencia: 'pendiente',
        se_muestra: true,
        comparable: false,
        aviso: 'Identidad pendiente de confirmar',
        explicacion:
          'La grabación está conservada, pero todavía no se puede utilizar en comparaciones.',
      },
      b: {
        pertenencia: 'acreditada',
        se_muestra: true,
        comparable: true,
        aviso: '',
        explicacion: '',
      },
    });

    renderVista();

    const aviso = await screen.findByTestId('identidad-pendiente');
    // El aviso identifica **qué** prueba afecta: con varias en el historial, uno suelto no
    // dice a cuál se refiere.
    expect(aviso.textContent).toContain('Prueba 1');
    expect(aviso.textContent).toContain('Identidad pendiente de confirmar');
    expect(aviso.textContent).toContain('La grabación está conservada');
    // No se dice que esté corrupta ni que sus datos no sirvan: solo que no se compara.
    expect(aviso.textContent).not.toMatch(/corrupt/i);
    expect(aviso.textContent).not.toMatch(/inválid/i);
  });

  it('no avisa cuando todas las grabaciones tienen identidad acreditada', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2)]);
    identidadesDelHistorial.mockResolvedValue({
      a: {
        pertenencia: 'acreditada',
        se_muestra: true,
        comparable: true,
        aviso: '',
        explicacion: '',
      },
      b: {
        pertenencia: 'por_nombre',
        se_muestra: true,
        comparable: true,
        aviso: '',
        explicacion: '',
      },
    });

    renderVista();
    // Se espera a que la consulta de identidad haya terminado antes de afirmar la ausencia.
    await waitFor(() => expect(identidadesDelHistorial).toHaveBeenCalled());
    await waitFor(() =>
      expect(screen.queryByTestId('identidad-pendiente')).toBeNull()
    );
  });

  it('la consulta de identidad sólo recibe las pruebas de este juego', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1)]);
    renderVista();
    await waitFor(() => expect(identidadesDelHistorial).toHaveBeenCalled());
    const recibido = identidadesDelHistorial.mock.calls[0][0] as Benchmark[];
    expect(recibido.map((b) => b.id)).toEqual(['a']);
  });
});

describe('PruebasJuego · nombre comercial con subtítulo', () => {
  it('pasa el nombre con subtítulo al backend sin recortarlo ni normalizarlo en React', async () => {
    loadBenchmarksForGame.mockResolvedValue([]);
    renderVista({ appid: 0, gameName: 'Deskrawl: Idle ARPG' });

    await screen.findByText(/Todavía no hay pruebas de Deskrawl: Idle ARPG/);
    // Una sola política de identidad: la de Rust. React no toca el nombre.
    expect(loadBenchmarksForGame).toHaveBeenCalledWith({
      appid: 0,
      gameName: 'Deskrawl: Idle ARPG',
    });
  });

  it('enseña las cuatro grabaciones que devuelve el backend para ese juego', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('d1', 1, { fps: 60 }),
      bench('d2', 2, { fps: 70 }),
      bench('d3', 3, { fps: 55 }),
      bench('d4', 4, { fps: 65 }),
    ]);
    renderVista({ appid: 0, gameName: 'Deskrawl: Idle ARPG' });

    expect(await screen.findByText('Historial de 4 grabaciones')).toBeTruthy();
    expect(screen.queryByText(/Todavía no hay pruebas/)).toBeNull();
  });

  it('el borrado desde esta ventana usa el alcance del juego, con su nombre exacto', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('d1', 1),
      bench('d2', 2),
      bench('d3', 3),
      bench('d4', 4),
    ]);
    renderVista({ appid: 0, gameName: 'Deskrawl: Idle ARPG' });

    fireEvent.click(await screen.findByRole('button', { name: /Borrar todas/i }));
    // La ventana de pruebas **ya** es un `role="dialog"`, así que hay dos. Se busca el de
    // confirmación por su título, no por posición.
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBeGreaterThan(1));
    const confirmacion = screen
      .getAllByRole('dialog')
      .find((d) => /Se eliminarán/i.test(d.textContent ?? '')) as HTMLElement;
    expect(confirmacion).toBeTruthy();
    // El texto de la confirmación nombra el juego tal como se llama en la ficha.
    expect(confirmacion.textContent).toContain('Deskrawl: Idle ARPG');
    fireEvent.click(within(confirmacion).getByRole('button', { name: 'Borrar todas' }));

    await waitFor(() =>
      expect(deleteBenchmarksForGame).toHaveBeenCalledWith({
        appid: 0,
        gameName: 'Deskrawl: Idle ARPG',
      })
    );
    // Y nunca el borrado global.
    expect(deleteAllBenchmarks).not.toHaveBeenCalled();
  });
});

/**
 * C.1.D.3: detalle individual desde «Pruebas del juego».
 *
 * Estas pruebas cubren lo que las del componente puro no pueden: la **navegación**. Abrir
 * una ficha no puede alterar la selección, ni volver a pedir evaluación, ni cerrar la
 * ventana; y la prioridad de Escape tiene que repartirse entre capas sin que una cierre dos.
 */
describe('PruebasJuego · detalle individual (C.1.D.3)', () => {
  const abrirDetalle = async (id = 'd1') => {
    const boton = await screen.findByTestId(`abrir-detalle-${id}`);
    fireEvent.click(boton);
    return boton;
  };

  it('abre la ficha sin pedir evaluación ni identidades otra vez', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    const { onClose } = renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    const llamadasComparacion = compareBenchmarksEvaluada.mock.calls.length;
    const llamadasGrupos = compareBenchmarkGroups.mock.calls.length;
    const llamadasIdentidad = identidadesDelHistorial.mock.calls.length;

    await abrirDetalle('d1');

    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    // Consultar no es evaluar: ninguna de las tres ha vuelto a llamarse.
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(llamadasComparacion);
    expect(compareBenchmarkGroups.mock.calls.length).toBe(llamadasGrupos);
    expect(identidadesDelHistorial.mock.calls.length).toBe(llamadasIdentidad);
    // Y la ventana sigue abierta.
    expect(onClose).not.toHaveBeenCalled();
  });

  it('al volver, el historial y la selección siguen como estaban', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('d1', 1),
      bench('d2', 2),
      bench('d3', 3),
      bench('d4', 4),
    ]);
    renderVista();
    await screen.findByText('Historial de 4 grabaciones');

    // Se selecciona una grabación como referencia antes de abrir el detalle. El selector
    // rotula cada lado con la etiqueta visible de la prueba, no con su id.
    const seleccionar = (n: number) =>
      screen.getByRole('button', { name: `Prueba ${n} como referencia` });
    fireEvent.click(seleccionar(2));
    await waitFor(() => expect(seleccionar(2).getAttribute('aria-pressed')).toBe('true'));

    await abrirDetalle('d2');
    fireEvent.click(screen.getByTestId('detalle-volver'));

    // Sigue seleccionada: consultar no deselecciona.
    expect(seleccionar(2).getAttribute('aria-pressed')).toBe('true');
  });

  it('Escape con el detalle abierto cierra el detalle, no la ventana', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    const { onClose } = renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    await abrirDetalle('d1');
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });

    // Se cierra una sola capa: el detalle. La ventana sigue abierta.
    await waitFor(() => expect(screen.queryByTestId('detalle-grabacion')).toBeNull());
    expect(onClose).not.toHaveBeenCalled();
  });

  it('Escape sin detalle sigue cerrando la ventana', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1)]);
    const { onClose } = renderVista();
    await screen.findByText(/Historial de 1 grabación/);

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('con una confirmación abierta, Escape cierra la confirmación y no el detalle', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    await abrirDetalle('d1');

    // Se abre la confirmación desde dentro del detalle no es posible; se abre antes de
    // entrar y se comprueba la prioridad en el orden real: confirmación > detalle.
    fireEvent.click(screen.getByTestId('detalle-volver'));
    fireEvent.click(await screen.findByRole('button', { name: /Borrar todas/i }));
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBeGreaterThan(1));

    fireEvent.keyDown(window, { key: 'Escape' });
    // La confirmación se cierra…
    await waitFor(() =>
      expect(
        screen.getAllByRole('dialog').filter((d) => /Se eliminarán/i.test(d.textContent ?? ''))
      ).toHaveLength(0)
    );
    // …y no se borró nada por el camino.
    expect(deleteBenchmarksForGame).not.toHaveBeenCalled();
  });

  it('abrir otra grabación no arrastra el estado de la anterior', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    // Sin instantánea guardada, la tarjeta de configuración no se monta (no hay nada que
    // desplegar), así que el estado visual observable de la ficha es su contenido: la
    // cabecera y los bloques son de la grabación que se abrió, no de la previa.
    await abrirDetalle('d1');
    expect(screen.getByText('Prueba 1')).toBeTruthy();

    fireEvent.click(screen.getByTestId('detalle-volver'));
    await waitFor(() => expect(screen.queryByTestId('detalle-grabacion')).toBeNull());
    await abrirDetalle('d2');

    // El rótulo es el de d2 y no queda rastro del de d1 en la ficha.
    const ficha = screen.getByTestId('detalle-grabacion');
    expect(within(ficha).getByText('Prueba 2')).toBeTruthy();
    expect(within(ficha).queryByText('Prueba 1')).toBeNull();
  });

  /** [C.1.D.3 · F2] Volver devuelve el foco al botón de origen, dentro de la misma ventana. */
  it('volver devuelve el foco al botón de origen', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    await abrirDetalle('d1');
    fireEvent.click(screen.getByTestId('detalle-volver'));

    const origen = await screen.findByTestId('abrir-detalle-d1');
    expect(document.activeElement).toBe(origen);
  });

  /**
   * [C.1.D.3 · F2] El contenedor que desplaza aquí es el cuerpo de **esta** ventana, no el de
   * la página. Se comprueba que se guarda y se devuelve su `scrollTop` (jsdom no implementa
   * `scrollTo`, por eso se mide `scrollTop`).
   */
  it('guarda y devuelve el desplazamiento del cuerpo de la ventana', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    // Se simula que el usuario había bajado en la lista: el cuerpo es el ancestro con scroll.
    const cuerpo = screen
      .getByTestId('abrir-detalle-d1')
      .closest('.overflow-y-auto') as HTMLElement | null;
    expect(cuerpo).toBeTruthy();
    cuerpo!.scrollTop = 180;

    await abrirDetalle('d1');
    // Al abrir, la ficha se lee desde arriba.
    expect(cuerpo!.scrollTop).toBe(0);

    fireEvent.click(screen.getByTestId('detalle-volver'));
    // Y al volver, se recupera la posición de la lista.
    expect(cuerpo!.scrollTop).toBe(180);
  });

  /**
   * [C.1.D.3 · F2] Aquí también se captura **antes** del cambio de estado.
   *
   * El cuerpo de la ventana se simula como haría el navegador: en cuanto la ficha está
   * montada, leer `scrollTop` devuelve 0 porque el contenido encogió. Una captura hecha en
   * un efecto posterior leería 0; la hecha en el manejador lee la posición real.
   */
  it('captura la posición antes de que el cuerpo encoja', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    renderVista();
    await screen.findByText('Historial de 2 grabaciones');

    const cuerpo = screen.getByTestId('abrir-detalle-d1').closest('.overflow-y-auto') as HTMLElement;
    expect(cuerpo).toBeTruthy();

    let valorReal = 260;
    Object.defineProperty(cuerpo, 'scrollTop', {
      configurable: true,
      get: () => (document.querySelector('[data-testid="detalle-grabacion"]') ? 0 : valorReal),
      set: (v: number) => {
        valorReal = v;
      },
    });

    fireEvent.click(screen.getByTestId('abrir-detalle-d1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    fireEvent.click(screen.getByTestId('detalle-volver'));

    // Se recupera la posición real, no el 0 impuesto al montar la ficha.
    expect(valorReal).toBe(260);
  });

  /**
   * [C.1.D.3 · F4] Un cambio de `appid` sin desmontar no deja la ficha del juego anterior.
   */
  it('cambiar de juego cierra la ficha abierta', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    const { vista } = renderVista();
    await screen.findByText('Historial de 2 grabaciones');
    await abrirDetalle('d1');
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    vista.rerender(
      <PruebasJuego appid={999999} gameName="Otro juego" onClose={() => {}} onMedir={() => {}} />
    );

    await waitFor(() => expect(screen.queryByTestId('detalle-grabacion')).toBeNull());
  });
});

/**
 * [6.5.D.1] Pestaña «Comparaciones guardadas».
 *
 * Lo que se comprueba aquí es lo que puede romperse en silencio: que el historial sigue
 * siendo la pestaña inicial, que la pertenencia sale de los ids que resolvió Rust y **no**
 * del nombre, que un fallo de lectura no se presenta como «no hay ninguna», y que Escape
 * cierra un solo nivel.
 */
describe('PruebasJuego · comparaciones guardadas (6.5.D.1)', () => {
  /** Registro guardado mínimo, con la forma real de `SavedComparison`. */
  const guardada = (id: string, gameName = 'Palworld', savedAt = '2026-11-01T10:00:00') => ({
    id,
    saved_at: savedAt,
    game_name: gameName,
    before_fps: 60,
    after_fps: 70,
    fps_change_percent: 16.6,
    comparison: {
      baseline: { id: 'a', avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
      test: { id: 'b', avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
      deltas: {},
    },
    evaluacion: null,
  });

  /** Entrada de inventario de este juego, con los ids que Rust le asigna. */
  /**
   * [F18-r4] Resolución de presentación tal como la devuelve Rust para unos ids.
   *
   * Sustituye a `inventarioDeDatos` donde la prueba solo quería decir «este juego
   * conserva estas comparaciones»: ahora lo que la vista obedece es la resolución.
   */
  const resolucionDe = (ids: string[]) => ({
    resuelta: {
      clave: 'appid:1623730',
      pruebas: 0,
      comparaciones: ids.length,
      ids_de_pruebas: [],
      ids_de_comparaciones: ids,
      por_nombre: false,
    },
  });


  it('abre en el historial y solo cambia de pestaña al pulsarla', async () => {
    renderVista();
    const historial = await screen.findByRole('tab', { name: 'Historial' });
    expect(historial.getAttribute('aria-selected')).toBe('true');

    const comparaciones = screen.getByRole('tab', { name: /Comparaciones guardadas/ });
    expect(comparaciones.getAttribute('aria-selected')).toBe('false');

    fireEvent.click(comparaciones);
    expect(comparaciones.getAttribute('aria-selected')).toBe('true');
    expect(historial.getAttribute('aria-selected')).toBe('false');
  });

  it('muestra solo las comparaciones que Rust asocia al juego, no las que coinciden por nombre', async () => {
    // La comparación `de-otro-juego` se llama igual («Palworld») pero Rust no la asocia a
    // este juego: el nombre no decide pertenencia.
    loadComparisons.mockResolvedValue([
      guardada('cmp_suya'),
      guardada('cmp_de_otro_juego', 'Palworld'),
    ]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_suya']));
    renderVista();

    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    // Cada fila expone un único `guardada-<id>`: se identifica por id, no por nombre.
    expect(await screen.findAllByTestId(/^guardada-cmp_/)).toHaveLength(1);
    expect(screen.getByTestId('guardada-cmp_suya')).toBeTruthy();
  });

  it('el contador refleja las filas de este juego', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1'), guardada('cmp_2'), guardada('cmp_3')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1', 'cmp_2']));
    renderVista();

    await waitFor(() =>
      expect(
        screen.getByRole('tab', { name: /Comparaciones guardadas/ }).textContent
      ).toContain('(2)')
    );
  });

  it('[F18-r2] un juego identificado sin datos no se anuncia como identidad sin resolver', async () => {
    // Rust lo identifica (tiene clave y AppID) y no conserva comparaciones: ausencia real.
    presentacionDeJuego.mockResolvedValue({ sin_resolucion: { motivo: 'sin_datos' } });
    renderVista({ appid: 1623730, gameName: 'Palworld', claveDeJuego: 'steam:1623730' });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(await screen.findByText(/no tiene comparaciones guardadas/)).toBeTruthy();
    expect(screen.queryByText(/No se puede determinar/)).toBeNull();
  });

  it('[F18-r2] sin identidad acreditada no se afirma que no haya comparaciones', async () => {
    presentacionDeJuego.mockResolvedValue({
      sin_resolucion: { motivo: 'identidad_sin_resolver' },
    });
    renderVista({ appid: 0, gameName: 'Juego sin vincular', claveDeJuego: null });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(await screen.findByText(/no se puede determinar qué comparaciones/)).toBeTruthy();
    expect(screen.queryByText(/no tiene comparaciones guardadas/)).toBeNull();
  });

  // -------------------------------------------------------------------------
  // [F24] El desplazamiento inicial pertenece a la apertura, no a cada render.
  // -------------------------------------------------------------------------

  /** El contenedor que desplaza esta ventana es el cuerpo con `overflow-y-auto`. */
  const cuerpo = () => document.querySelector<HTMLElement>('.overflow-y-auto') as HTMLElement;

  /** Abre la pestaña, la primera comparación y el detalle de su primer participante. */
  const abrirDetalleDeParticipante = async () => {
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));
    fireEvent.click(await screen.findByTestId('guardada-cmp_1'));
    const botones = await screen.findAllByTestId(/^abrir-detalle-participante-/);
    fireEvent.click(botones[0]);
    return screen.getByTestId('detalle-grabacion');
  };

  it('[F24] desplegar una sección conserva la posición de lectura', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    renderVista();
    const ficha = await abrirDetalleDeParticipante();

    // La ficha se abre arriba.
    expect(cuerpo().scrollTop).toBe(0);

    // El usuario baja y despliega una sección plegable.
    cuerpo().scrollTop = 340;
    const plegables = ficha.querySelectorAll<HTMLElement>('button[aria-expanded]');
    expect(plegables.length).toBeGreaterThan(0);
    fireEvent.click(plegables[0]);

    // El contenido se despliega y la lectura NO retrocede al principio.
    expect(plegables[0].getAttribute('aria-expanded')).toBe('true');
    expect(cuerpo().scrollTop).toBe(340);
  });

  it('[F24] varias secciones desplegadas a la vez conservan su estado y la posición', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    renderVista();
    const ficha = await abrirDetalleDeParticipante();

    const plegables = Array.from(
      ficha.querySelectorAll<HTMLElement>('button[aria-expanded="false"]')
    );
    expect(plegables.length).toBeGreaterThanOrEqual(2);

    cuerpo().scrollTop = 210;
    fireEvent.click(plegables[0]);
    cuerpo().scrollTop = 260;
    fireEvent.click(plegables[1]);

    // Las dos siguen abiertas y el scroll no se ha reiniciado.
    expect(plegables[0].getAttribute('aria-expanded')).toBe('true');
    expect(plegables[1].getAttribute('aria-expanded')).toBe('true');
    expect(cuerpo().scrollTop).toBe(260);
  });

  it('[F24] una recarga de la colección no reinicia el desplazamiento de la ficha abierta', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    const { vista } = renderVista();
    await abrirDetalleDeParticipante();

    cuerpo().scrollTop = 400;

    // La colección guardada se vuelve a leer (otra pestaña guardó, se borró algo…): el
    // consumidor se re-renderiza con callbacks nuevos, la ficha es la misma.
    loadComparisons.mockResolvedValue([guardada('cmp_1'), guardada('cmp_2')]);
    vista.rerender(
      <PruebasJuego
        appid={1623730}
        gameName="Palworld"
        onClose={vi.fn()}
        onMedir={vi.fn()}
      />
    );

    // La ficha sigue abierta y la lectura no se ha movido.
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    expect(cuerpo().scrollTop).toBe(400);
  });

  it('[F24] el detalle abierto desde Historial conserva su comportamiento', async () => {
    // El Historial no usa `useDetalleDeParticipante`: tiene su propio efecto, ya dependiente
    // solo de `detalle`. Se fija aquí que sigue abriendo arriba y que un render del padre no
    // mueve la lectura.
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1), bench('d2', 2)]);
    const { vista } = renderVista();
    fireEvent.click(await screen.findByTestId('abrir-detalle-d1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    expect(cuerpo().scrollTop).toBe(0);

    cuerpo().scrollTop = 275;
    const plegables = screen
      .getByTestId('detalle-grabacion')
      .querySelectorAll<HTMLElement>('button[aria-expanded]');
    if (plegables.length > 0) {
      fireEvent.click(plegables[0]);
    }
    vista.rerender(
      <PruebasJuego appid={1623730} gameName="Palworld" onClose={vi.fn()} onMedir={vi.fn()} />
    );
    expect(cuerpo().scrollTop).toBe(275);
  });

  it('[F18-r5] la clave estructurada viaja al IPC aunque el AppID sea 0', async () => {
    // [F18-r5] App.tsx transmitía la clave a la vista, pero la vista no la reenviaba. Un
    // juego de Heroic o Lutris (AppID 0) no se podía encontrar por esa vía.
    loadComparisons.mockResolvedValue([guardada('cmp_heroic')]);
    presentacionDeJuego.mockResolvedValue({
      resuelta: {
        clave: 'heroic:epic:hades',
        pruebas: 0,
        comparaciones: 1,
        ids_de_pruebas: [],
        ids_de_comparaciones: ['cmp_heroic'],
        por_nombre: false,
      },
    });
    renderVista({ appid: 0, gameName: 'Hades', claveDeJuego: 'heroic:epic:hades' });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(presentacionDeJuego).toHaveBeenCalledWith(
      expect.objectContaining({ appid: 0, clave: 'heroic:epic:hades' })
    );
    expect(await screen.findByTestId('guardada-cmp_heroic')).toBeTruthy();
  });

  it('[F18-r5] sin clave ni AppID se envía el contexto real y se obedece el motivo', async () => {
    presentacionDeJuego.mockResolvedValue({
      sin_resolucion: { motivo: 'identidad_sin_resolver' },
    });
    renderVista({ appid: 0, gameName: 'Desconocido', claveDeJuego: null });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(presentacionDeJuego).toHaveBeenCalledWith(
      expect.objectContaining({ appid: 0, clave: null, nombre: 'Desconocido' })
    );
    expect(await screen.findByText(/no se puede determinar qué comparaciones/)).toBeTruthy();
  });

  it('[F19] presenta comparaciones históricas sin declararlas acreditadas', async () => {
    // Deskrawl: sin grupo propio, pero ambos participantes conservan la misma identidad
    // observada. Se consultan, y la vista lo dice como histórico.
    loadComparisons.mockResolvedValue([guardada('cmp_dk')]);
    presentacionDeJuego.mockResolvedValue({
      historica: { appid: 4623570, ids_de_comparaciones: ['cmp_dk'] },
    });
    renderVista({ appid: 0, gameName: 'Deskrawl', claveDeJuego: null });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(await screen.findByTestId('guardada-cmp_dk')).toBeTruthy();
    expect(screen.getByText(/no tenía identidad acreditada/)).toBeTruthy();
  });

  it('[F18-r4] sin AppID vinculado presenta lo que Rust resuelva por nombre, sin inventar', async () => {
    // [F18-r4] La pertenencia la decide Rust. Antes, un juego con AppID 0 se declaraba
    // siempre «sin determinar», aunque Rust pudiera resolverlo por nombre. Ahora la vista
    // obedece la resolución: si Rust resuelve, se presentan sus comparaciones.
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue({
      resuelta: {
        clave: 'name:deskrawl',
        pruebas: 0,
        comparaciones: 1,
        ids_de_pruebas: [],
        ids_de_comparaciones: ['cmp_1'],
        por_nombre: true,
      },
    });
    renderVista({ appid: 0 });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(await screen.findByTestId('guardada-cmp_1')).toBeTruthy();
    // El contexto que se envía a Rust es el real del juego abierto.
    expect(presentacionDeJuego).toHaveBeenCalledWith(
      expect.objectContaining({ appid: 0, clave: null })
    );
  });

  it('[F18-r4] una identidad sin resolver no afirma que no haya comparaciones', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue({
      sin_resolucion: { motivo: 'identidad_sin_resolver' },
    });
    renderVista({ appid: 0 });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(
      await screen.findByText(/no se puede determinar qué comparaciones guardadas son suyas/)
    ).toBeTruthy();
    expect(screen.queryByTestId('guardada-cmp_1')).toBeNull();
  });

  it('un fallo de lectura del inventario se presenta como error, no como ausencia', async () => {
    presentacionDeJuego.mockRejectedValue('disco ilegible');
    renderVista();
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(
      await screen.findByText(/No se pudieron leer tus comparaciones guardadas/)
    ).toBeTruthy();
    expect(screen.queryByText(/no tiene comparaciones guardadas/)).toBeNull();
  });

  it('un juego sin comparaciones sí dice que no tiene ninguna', async () => {
    presentacionDeJuego.mockResolvedValue(resolucionDe([]));
    renderVista();
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    expect(await screen.findByText(/Este juego no tiene comparaciones guardadas/)).toBeTruthy();
  });

  it('abre el detalle de una comparación y Escape vuelve al listado sin cerrar la ventana', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    const { onClose } = renderVista();

    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));
    fireEvent.click(await screen.findByTestId('guardada-cmp_1'));
    // La fila desaparece: el listado se sustituyó por el detalle.
    await waitFor(() => expect(screen.queryByTestId('guardada-cmp_1')).toBeNull());

    fireEvent.keyDown(window, { key: 'Escape' });
    // Vuelve al listado, con la ventana abierta y sin cerrar la pestaña.
    await waitFor(() => expect(screen.getByTestId('guardada-cmp_1')).toBeTruthy());
    expect(onClose).not.toHaveBeenCalled();
  });

  it('eliminar pide confirmación y, al aceptar, borra esa comparación', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    renderVista();

    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));
    fireEvent.click(
      await screen.findByRole('button', { name: /Eliminar la comparación de/ })
    );

    const confirmar = await screen.findByRole('button', { name: 'Eliminar' });
    fireEvent.click(confirmar);

    await waitFor(() => expect(deleteComparison).toHaveBeenCalledWith('cmp_1'));
  });

  it('[F18] resuelve el juego por su identidad de lanzador, no solo por AppID', async () => {
    // Juego de Heroic: sin AppID de Steam, con clave estructurada.
    loadComparisons.mockResolvedValue([guardada('cmp_heroic', 'Hades')]);
    presentacionDeJuego.mockResolvedValue({
      resuelta: {
        clave: 'gaming:heroic:epic:hades',
        pruebas: 0,
        comparaciones: 1,
        ids_de_pruebas: [],
        ids_de_comparaciones: ['cmp_heroic'],
        por_nombre: false,
      },
    });
    renderVista({ appid: 0, gameName: 'Hades', claveDeJuego: 'heroic:epic:hades' });

    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    // Se encuentra por identidad estructurada aunque el AppID sea 0.
    expect(await screen.findByTestId('guardada-cmp_heroic')).toBeTruthy();
    expect(
      screen.getByRole('tab', { name: /Comparaciones guardadas/ }).textContent
    ).toContain('(1)');
  });

  it('[F18-r2] recoge todas las coincidencias de una misma vía, no solo la primera', async () => {
    // Dos entradas coinciden con la clave de identidad. Un `find` se habría quedado con una
    // y habría pintado su lista, escondiendo la ambigüedad.
    // Identidades distintas para el mismo nombre: Rust no resuelve.
    presentacionDeJuego.mockResolvedValue({
      sin_resolucion: { motivo: 'ambigua' },
    });
    // Clave estructurada y AppID señalan entradas **distintas**: ambigüedad real.
    renderVista({ appid: 1623730, gameName: 'Palworld', claveDeJuego: 'gaming:lutris:palworld' });
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));

    // No se inventa una elección: se dice que no se puede asignar con certeza.
    expect(await screen.findByText(/No se puede determinar con certeza/)).toBeTruthy();
    expect(screen.queryByTestId('guardada-cmp_otro')).toBeNull();
  });

  it('el historial sigue completo: el texto de orden por 1 % low y sus acciones', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2)]);
    renderVista();

    expect(await screen.findByText(/Ordenado por 1 % low/)).toBeTruthy();
    expect(screen.getByText(/Medir una prueba nueva/)).toBeTruthy();
    // La pestaña de comparaciones no sustituye al historial: es otra vista.
    expect(screen.queryByTestId(/^guardada-cmp_/)).toBeNull();
  });
});
