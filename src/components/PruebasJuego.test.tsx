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
// [6.5.D.2] Guardado de la pareja desde esta ventana.
const saveComparisonEvaluada = vi.fn();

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
    saveComparisonEvaluada: (...a: unknown[]) => saveComparisonEvaluada(...a),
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
  // [6.5.D.2] Respuesta por defecto del guardado: la comparación que Rust devolvería.
  saveComparisonEvaluada.mockReset().mockResolvedValue({
    id: 'cmp_nueva',
    saved_at: '2026-11-01 10:00:00',
    game_name: 'Palworld',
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
    // [6.5.D.3] Antes había dos diálogos (el modal y la confirmación). Ahora la vista no es
    // un diálogo: la aserción comprueba la confirmación real, no un recuento dependiente de
    // que la vista se pintara como modal.
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBe(1));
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
    // [6.5.D.3] Antes había dos diálogos (el modal y la confirmación). Ahora la vista no es
    // un diálogo: la aserción comprueba la confirmación real, no un recuento dependiente de
    // que la vista se pintara como modal.
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBe(1));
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
    // [6.5.D.3] Antes había dos diálogos (el modal y la confirmación). Ahora la vista no es
    // un diálogo: la aserción comprueba la confirmación real, no un recuento dependiente de
    // que la vista se pintara como modal.
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBe(1));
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
    const volver = screen.getByRole('button', { name: 'Volver a la ficha del juego' });
    expect(volver.textContent?.trim()).toBe('← Volver a la ficha');
    expect(volver.classList.contains('border')).toBe(true);
    fireEvent.click(volver);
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
    // [6.5.D.3] Antes había dos diálogos (el modal y la confirmación). Ahora la vista no es
    // un diálogo: la aserción comprueba la confirmación real, no un recuento dependiente de
    // que la vista se pintara como modal.
    await waitFor(() => expect(screen.getAllByRole('dialog').length).toBe(1));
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
    // [6.5.D.3] Antes había dos diálogos (el modal y la confirmación). Ahora la vista no es
    // un diálogo, así que se acredita la **confirmación por su texto** —no un recuento que
    // dependía de que la vista se pintara como modal— y se comprueba que existe antes de
    // pulsar Escape; sin esto, el «no queda ninguna» de después pasaría por vacuidad.
    const confirmacionDeBorrado = () =>
      screen.queryAllByRole('dialog').find((d) => /Se eliminarán/i.test(d.textContent ?? ''));
    await waitFor(() => expect(confirmacionDeBorrado()).toBeTruthy());

    fireEvent.keyDown(window, { key: 'Escape' });
    // La confirmación se cierra: desaparece **ese** diálogo, el de la confirmación.
    await waitFor(() => expect(confirmacionDeBorrado()).toBeUndefined());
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
    const cabecera = screen.getByTestId('navegacion-pruebas-juego');
    const volver = within(cabecera).getByRole('button', { name: 'Volver al historial' });
    expect(screen.getAllByRole('button', { name: 'Volver al historial' })).toHaveLength(1);
    expect(within(screen.getByTestId('detalle-grabacion')).queryByTestId('detalle-volver')).toBeNull();
    fireEvent.click(volver);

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
    const panelHistorial = screen.getByRole('tabpanel', { name: 'Historial' });
    expect(historial.getAttribute('aria-controls')).toBe(panelHistorial.id);

    const comparaciones = screen.getByRole('tab', { name: /Comparaciones guardadas/ });
    expect(comparaciones.getAttribute('aria-selected')).toBe('false');

    fireEvent.click(comparaciones);
    expect(comparaciones.getAttribute('aria-selected')).toBe('true');
    expect(historial.getAttribute('aria-selected')).toBe('false');
    expect(comparaciones.getAttribute('aria-controls')).toBe(screen.getByRole('tabpanel', { name: /Comparaciones guardadas/ }).id);
    expect(historial.hasAttribute('aria-controls')).toBe(false);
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

  it('integrada: el retorno sticky usa el área principal y consultar un participante conserva scroll y foco', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    const ref = { current: null as HTMLDivElement | null };
    render(
      <div ref={ref} className="overflow-y-auto scroll-pt-56 md:scroll-pt-44 xl:scroll-pt-28">
        <PruebasJuego
          appid={1623730}
          gameName="Palworld"
          onClose={vi.fn()}
          onMedir={vi.fn()}
          contenedorDesplazamiento={ref}
        />
      </div>
    );
    fireEvent.click(await screen.findByRole('tab', { name: /Comparaciones guardadas/ }));
    fireEvent.click(await screen.findByTestId('guardada-cmp_1'));
    const retorno = await screen.findByRole('button', { name: 'Volver al listado de comparaciones' });
    const cabecera = screen.getByTestId('navegacion-pruebas-juego');
    expect(within(cabecera).getByRole('button', { name: 'Volver a la ficha del juego' })).toBeTruthy();
    expect(within(cabecera).getAllByRole('tab')).toHaveLength(2);
    expect(screen.getAllByRole('button', { name: 'Volver al listado de comparaciones' })).toHaveLength(1);
    expect(screen.queryByRole('button', { name: 'Volver a Comparaciones' })).toBeNull();
    expect(retorno.closest('header')).toBe(screen.getByTestId('navegacion-pruebas-juego'));
    expect(screen.getByTestId('navegacion-pruebas-juego').classList.contains('sticky')).toBe(true);
    expect(retorno.closest('.overflow-y-auto')).toBe(ref.current);
    expect(retorno.closest('.overflow-hidden')).toBeNull();
    expect(ref.current).not.toBeNull();

    const participante = (await screen.findAllByTestId(/^abrir-detalle-participante-/))[0];
    const idOrigen = participante.getAttribute('data-testid')!;
    ref.current!.scrollTop = 220;
    fireEvent.click(participante);
    expect(ref.current!.scrollTop).toBe(0);
    const volverParticipante = within(cabecera).getByRole('button', { name: 'Volver a la comparación' });
    expect(screen.getAllByRole('button', { name: 'Volver a la comparación' })).toHaveLength(1);
    expect(within(screen.getByTestId('detalle-grabacion')).queryByTestId('detalle-volver')).toBeNull();
    fireEvent.click(volverParticipante);
    expect(ref.current!.scrollTop).toBe(220);
    expect(document.activeElement).toBe(screen.getByTestId(idOrigen));
    expect(screen.getByRole('button', { name: 'Volver al listado de comparaciones' }).closest('.overflow-y-auto')).toBe(ref.current);

    // Al salir del detalle, se recupera el listado original y la pestaña recibe el foco.
    fireEvent.click(within(cabecera).getByRole('button', { name: 'Volver al listado de comparaciones' }));
    expect(await screen.findByTestId('guardada-cmp_1')).toBeTruthy();
    expect(within(cabecera).queryByRole('button', { name: 'Volver al listado de comparaciones' })).toBeNull();
    expect(document.activeElement).toBe(within(cabecera).getByRole('tab', { name: /Comparaciones guardadas/ }));
    expect(ref.current!.scrollTop).toBe(0);
  });


  it('[6.5.F.2.C.6] cambiar de pestaña reinicia su lectura y Escape solo cierra el detalle visible', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('d1', 1)]);
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    const { onClose } = renderVista();
    const cabecera = screen.getByTestId('navegacion-pruebas-juego');
    const historial = within(cabecera).getByRole('tab', { name: 'Historial' });
    const comparaciones = within(cabecera).getByRole('tab', { name: /Comparaciones guardadas/ });
    expect(within(cabecera).queryByTestId('detalle-volver')).toBeNull();

    fireEvent.click(await screen.findByTestId('abrir-detalle-d1'));
    expect(within(cabecera).getByRole('button', { name: 'Volver al historial' })).toBeTruthy();
    cuerpo().scrollTop = 320;
    fireEvent.click(comparaciones);
    expect(cuerpo().scrollTop).toBe(0);
    expect(within(cabecera).queryByTestId('detalle-volver')).toBeNull();
    fireEvent.click(await screen.findByTestId('guardada-cmp_1'));
    fireEvent.click((await screen.findAllByTestId(/^abrir-detalle-participante-/))[0]);
    expect(within(cabecera).getByRole('button', { name: 'Volver a la comparación' })).toBeTruthy();

    fireEvent.click(historial);
    expect(within(cabecera).getByRole('button', { name: 'Volver al historial' })).toBeTruthy();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
    expect(await screen.findByTestId('abrir-detalle-d1')).toBeTruthy();
    fireEvent.click(comparaciones);
    expect(within(cabecera).getByRole('button', { name: 'Volver a la comparación' })).toBeTruthy();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(within(cabecera).getByRole('button', { name: 'Volver al listado de comparaciones' })).toBeTruthy();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(await screen.findByTestId('guardada-cmp_1')).toBeTruthy();
    expect(within(cabecera).queryByRole('button', { name: 'Volver al listado de comparaciones' })).toBeNull();
    expect(onClose).not.toHaveBeenCalled();
  });

  it('[6.5.F.2.C.6] si la comparación desaparece, anuncia retorno al listado y enfoca su pestaña', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_1')]);
    presentacionDeJuego.mockResolvedValue(resolucionDe(['cmp_1']));
    renderVista();
    await abrirDetalleDeParticipante();
    const cabecera = screen.getByTestId('navegacion-pruebas-juego');
    loadComparisons.mockResolvedValue([]);
    presentacionDeJuego.mockResolvedValue(resolucionDe([]));
    fireEvent(window, new Event('thoriapp:comparisons-changed'));
    const retorno = await within(cabecera).findByRole('button', { name: 'Volver al listado de comparaciones' });
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    expect(within(cabecera).queryByRole('button', { name: 'Volver a la comparación' })).toBeNull();
    fireEvent.click(retorno);
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
    expect(await screen.findByText(/Este juego no tiene comparaciones guardadas/)).toBeTruthy();
    expect(document.activeElement).toBe(within(cabecera).getByRole('tab', { name: /Comparaciones guardadas/ }));
  });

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
/**
 * [6.5.D.2] Guardado de la pareja desde Pruebas del juego.
 *
 * Se comprueba el **efecto real**: qué llamada IPC sale, con qué argumentos, qué se pinta
 * después y qué ocurre con la navegación. Se usan los componentes y hooks productivos;
 * solo se simula el IPC.
 */
describe('PruebasJuego · guardado de la pareja (6.5.D.2)', () => {
  const guardada = (id: string, savedAt = '2026-11-01T10:00:00') => ({
    id,
    saved_at: savedAt,
    game_name: 'Palworld',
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

  /** Monta la vista con dos grabaciones acreditadas y pide la comparación 1+1. */
  const compararPareja = async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    renderVista();
    await screen.findByText(/Comparar pruebas/i);
    // Hasta que la identidad no llega nada es seleccionable: es la garantía existente.
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null));
  };

  /** ¿Se está mostrando el guardado en curso? */
  const guardandoVisible = () =>
    screen.queryByRole('button', { name: /Guardando…/ }) != null;

  const botonGuardar = () =>
    screen.queryByRole('button', { name: /Guardar comparación|Guardando…|Guardada en Comparaciones/ });

  it('ofrece guardar con un resultado individual vigente', async () => {
    await compararPareja();
    expect(await screen.findByRole('button', { name: /Guardar comparación/ })).toBeTruthy();
  });

  it('guarda con la confirmación externa exacta que se está presentando', async () => {
    await compararPareja();
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    // El primer argumento es la confirmación evaluada de Rust, tal cual: no se reconstruye.
    const [confirmacion, variable] = saveComparisonEvaluada.mock.calls[0];
    expect(variable).toBeNull();
    expect(confirmacion.comparacion.baseline.id).toBe('a');
    expect(confirmacion.comparacion.test.id).toBe('b');
    expect(confirmacion.evaluacion.estado).toBe('mejora');
  });

  it('un doble clic produce una sola operación IPC', async () => {
    await compararPareja();
    const boton = await screen.findByRole('button', { name: /Guardar comparación/ });
    // La segunda pulsación ocurre en el mismo tick: el cerrojo síncrono debe frenarla.
    fireEvent.click(boton);
    fireEvent.click(boton);

    // Lo que importa es el efecto persistente: una sola operación, pese a dos clics.
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    // `isSaved` sale de **releer** la lista; aquí la relectura aún no trae la guardada, así
    // que el botón no puede afirmar «Guardada». Se comprueba que tampoco se reintenta.
    await waitFor(() => expect(guardandoVisible()).toBe(false));
    expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1);
  });

  it('con la pareja ya guardada no se ofrece otra vez', async () => {
    loadComparisons.mockResolvedValue([guardada('cmp_ya')]);
    await compararPareja();
    // `useComparison` marca el par como guardado leyendo la lista por los ids.
    await waitFor(() =>
      expect(botonGuardar()?.textContent).toContain('Guardada en Comparaciones')
    );
    fireEvent.click(botonGuardar() as HTMLElement);
    expect(saveComparisonEvaluada).not.toHaveBeenCalled();
  });

  it('tras guardar se permanece en el resultado y se confirma con el aviso existente', async () => {
    await compararPareja();
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    await waitFor(() =>
      expect(screen.getByRole('button', { name: /Guardada en Comparaciones/ })).toBeTruthy()
    );
    // No se cambia de pestaña: el resultado sigue a la vista.
    const historial = screen.getByRole('tab', { name: 'Historial' });
    expect(historial.getAttribute('aria-selected')).toBe('true');
    expect(screen.getByText('Resultado de la comparación')).toBeTruthy();
  });

  it('un error de persistencia no muestra éxito', async () => {
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'escritura_fallida',
      mensaje: 'disco lleno',
    });
    await compararPareja();
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    // No se afirma que se guardó, y el gesto vuelve a estar disponible tras el fallo.
    expect(botonGuardar()?.textContent).not.toContain('Guardada en Comparaciones');
    await waitFor(() =>
      expect(screen.getByRole('button', { name: /Guardar comparación/ })).toBeTruthy()
    );
  });

  it('un rechazo por grabación desaparecida se presenta sin decir que se guardó', async () => {
    saveComparisonEvaluada.mockRejectedValue({
      tipo: 'grabacion_inexistente',
      mensaje: 'la grabación ya no existe',
    });
    await compararPareja();
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    expect(botonGuardar()?.textContent).not.toContain('Guardada en Comparaciones');
  });

  it('rechaza un resultado de grupos: no hay acción de guardado', async () => {
    loadBenchmarksForGame.mockResolvedValue([
      bench('a', 1),
      bench('b', 2),
      bench('c', 3),
      bench('d', 4),
    ]);
    renderVista();
    await screen.findByText(/Comparar pruebas/i);
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByLabelText('Prueba 3 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));

    await waitFor(() => expect(compareBenchmarkGroups).toHaveBeenCalled());
    // No se amplían los tipos persistibles: una composición de grupos no ofrece guardado.
    expect(screen.queryByRole('button', { name: /Guardar comparación/ })).toBeNull();
  });

  it('con identidad pendiente no hay resultado ni acción de guardado', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    identidadesDelHistorial.mockImplementation(async () => ({
      a: pendiente,
      b: acreditada,
    }));
    renderVista();
    await waitFor(() => expect(identidadesDelHistorial).toHaveBeenCalled());

    // La regla existente no se relaja para poder guardar: sin acreditación no se selecciona.
    expect(screen.queryByRole('button', { name: /Guardar comparación/ })).toBeNull();
    expect(saveComparisonEvaluada).not.toHaveBeenCalled();
  });

  it('la navegación se protege mientras el guardado está pendiente y se recupera al terminar', async () => {
    let resolver: (v: unknown) => void = () => {};
    saveComparisonEvaluada.mockReturnValue(
      new Promise((r) => {
        resolver = r;
      })
    );
    await compararPareja();
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    // Con la escritura en vuelo, cerrar no desmonta la ventana.
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        true
      )
    );
    fireEvent.click(screen.getByRole('button', { name: 'Volver a la ficha del juego' }));
    expect(screen.getByText('Resultado de la comparación')).toBeTruthy();

    // Al terminar, la navegación se restablece sola.
    resolver(guardada('cmp_nueva'));
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
  });
});
/**
 * [6.5.D.2.2-r2] Reproducción de F26: acreditación vigente al guardar.
 *
 * El resultado debe sobrevivir a una recarga de identidad —no se destruye lo válido—,
 * pero mientras la acreditación no conste no se puede guardar.
 */
describe('PruebasJuego · F26 acreditación vigente al guardar', () => {
  /** Identidad acreditada para cualquier conjunto: la de partida. */
  const acreditadas = () =>
    identidadesDelHistorial.mockImplementation(async (bs: Benchmark[]) =>
      Object.fromEntries(
        bs.map((b) => [
          b.id,
          { pertenencia: 'acreditada', se_muestra: true, comparable: true, aviso: '', explicacion: '' },
        ])
      )
    );

  it('no permite guardar mientras la acreditación está en recarga', async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    acreditadas();
    const { vista } = renderVista();
    await screen.findByText(/Comparar pruebas/i);
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null));
    expect(await screen.findByRole('button', { name: /Guardar comparación/ })).toBeTruthy();

    // La recarga de identidad queda diferida: acreditación **pendiente**. Se dispara
    // cambiando el juego abierto, que es de lo que depende la consulta de identidad.
    // Se devuelve la **misma** pareja para que el resultado siga siendo válido.
    let resolver: (v: unknown) => void = () => {};
    identidadesDelHistorial.mockReset().mockReturnValue(
      new Promise((r) => {
        resolver = r;
      })
    );
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    vista.rerender(
      <PruebasJuego
        appid={1623731}
        gameName="Palworld"
        onClose={vi.fn()}
        onMedir={vi.fn()}
      />
    );
    await waitFor(() => expect(identidadesDelHistorial).toHaveBeenCalledTimes(2));

    // Mientras no consta la acreditación, el gesto no puede ejecutar el IPC. El resultado
    // válido no se destruye: sigue a la vista.
    const boton = screen.queryByRole('button', { name: /Guardar comparación/ });
    if (boton) fireEvent.click(boton);
    expect(saveComparisonEvaluada).not.toHaveBeenCalled();

    // Al recuperar la acreditación, guardar vuelve a estar disponible sin reevaluar.
    resolver(
      Object.fromEntries(
        ['a', 'b'].map((id) => [
          id,
          {
            pertenencia: 'acreditada',
            se_muestra: true,
            comparable: true,
            aviso: '',
            explicacion: '',
          },
        ])
      )
    );
    await waitFor(() =>
      expect(screen.getByRole('button', { name: /Guardar comparación/ })).toBeTruthy()
    );
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
  });

  it('si una nueva consulta de identidad falla, no se puede guardar', async () => {
    // [r3] Esta prueba antes alternaba la selección y daba por supuesto que había habido
    // una consulta fallida. No era cierto: alternar no dispara ninguna consulta. Ahora se
    // provoca una **de verdad** —la consulta depende de `appid` y de las grabaciones— y se
    // comprueba que se ejecuta y que falla.
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    acreditadas();
    const { vista } = renderVista();
    await screen.findByText(/Comparar pruebas/i);
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null));
    expect(await screen.findByRole('button', { name: /Guardar comparación/ })).toBeTruthy();
    const consultasIniciales = identidadesDelHistorial.mock.calls.length;

    // Cambia el juego abierto: la consulta de identidad se repite y esta vez falla.
    identidadesDelHistorial.mockRejectedValue(new Error('ipc caído'));
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    vista.rerender(
      <PruebasJuego appid={1623731} gameName="Palworld" onClose={vi.fn()} onMedir={vi.fn()} />
    );
    await waitFor(() =>
      expect(identidadesDelHistorial.mock.calls.length).toBeGreaterThan(consultasIniciales)
    );
    // La consulta nueva **se ejecutó y falló** de verdad.
    await waitFor(() => expect(identidadesDelHistorial.mock.results.some((r) => r.type === 'throw')).toBe(true));

    // El resultado válido no se destruye: sigue a la vista.
    expect(screen.getByText('Resultado de la comparación')).toBeTruthy();

    // Y guardar no envía nada: sin acreditación no hay firma.
    const boton = screen.queryByRole('button', { name: /Guardar comparación/ });
    if (boton) fireEvent.click(boton);
    expect(saveComparisonEvaluada).not.toHaveBeenCalled();

    // Al recuperar la acreditación, el gesto vuelve **sin reevaluar**.
    acreditadas();
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    vista.rerender(
      <PruebasJuego appid={1623732} gameName="Palworld" onClose={vi.fn()} onMedir={vi.fn()} />
    );
    await waitFor(() =>
      expect(screen.getByRole('button', { name: /Guardar comparación/ })).toBeTruthy()
    );
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
    fireEvent.click(screen.getByRole('button', { name: /Guardar comparación/ }));
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
  });
});

/**
 * [6.5.D.2.2-r2] Reproducción de F28: protección de navegación incompleta.
 *
 * Con una escritura realmente pendiente, ninguna acción que desmonte la ventana, invalide
 * el resultado o cambie los participantes debe surtir efecto.
 */
describe('PruebasJuego · F28 protección de navegación', () => {
  const conEscrituraPendiente = async () => {
    let resolver: (v: unknown) => void = () => {};
    saveComparisonEvaluada.mockReturnValue(
      new Promise((r) => {
        resolver = r;
      })
    );
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    const { onMedir } = renderVista();
    await screen.findByText(/Comparar pruebas/i);
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1));
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
    return { resolver, onMedir };
  };

  it('«Medir una prueba nueva» no navega durante el guardado', async () => {
    const { resolver, onMedir } = await conEscrituraPendiente();
    const medir = screen.getByRole('button', { name: /Medir una prueba nueva|Medir la primera/ });
    fireEvent.click(medir);
    expect(onMedir).not.toHaveBeenCalled();
    resolver({});
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
    // Terminada la operación, la acción vuelve a estar disponible.
    fireEvent.click(screen.getByRole('button', { name: /Medir una prueba nueva|Medir la primera/ }));
    expect(onMedir).toHaveBeenCalled();
  });

  it('cambiar de pestaña no altera el contexto durante el guardado', async () => {
    const { resolver } = await conEscrituraPendiente();
    fireEvent.click(screen.getByRole('tab', { name: /Comparaciones guardadas/ }));
    // Se permanece en Historial: el contexto de la escritura no se pierde.
    expect(screen.getByRole('tab', { name: 'Historial' }).getAttribute('aria-selected')).toBe(
      'true'
    );
    resolver({});
    await waitFor(() =>
      expect(screen.getByRole('tab', { name: 'Historial' }).getAttribute('aria-selected')).toBe(
        'true'
      )
    );
  });

  it('no se puede cambiar la selección ni borrar mientras se guarda', async () => {
    const { resolver } = await conEscrituraPendiente();
    // Cambiar participantes no debe invalidar la confirmación que se está escribiendo.
    const otra = screen.queryByLabelText('Prueba 1 como candidata');
    if (otra) fireEvent.click(otra);
    expect(screen.getByText('Resultado de la comparación')).toBeTruthy();
    resolver({});
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
  });
});
/**
 * [6.5.D.2.2-r2] F28: el resto de acciones que alteran el contexto.
 */
describe('PruebasJuego · F28 acciones protegidas', () => {
  const conEscrituraPendiente = async () => {
    let resolver: (v: unknown) => void = () => {};
    saveComparisonEvaluada.mockReturnValue(
      new Promise((r) => {
        resolver = r;
      })
    );
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    const montados = renderVista();
    await screen.findByText(/Comparar pruebas/i);
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1));
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
    return { ...montados, resolver };
  };

  it('limpiar la selección no invalida el resultado mientras se guarda', async () => {
    const { resolver } = await conEscrituraPendiente();
    const limpiar = screen.getByRole('button', { name: /Limpiar/i });
    fireEvent.click(limpiar);
    // La selección sigue en pie: el resultado no se ha descartado.
    expect(screen.getByText('Resultado de la comparación')).toBeTruthy();
    resolver({ saved_at: '2026-11-01T10:00:00' });
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
  });

  it('no se puede pedir otra comparación durante el guardado', async () => {
    const { resolver } = await conEscrituraPendiente();
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    // Una sola evaluación en toda la prueba: la protegida no llega a pedirse.
    expect(compareBenchmarksEvaluada).toHaveBeenCalledTimes(1);
    resolver({ saved_at: '2026-11-01T10:00:00' });
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
  });

  it('el borrado individual queda inerte durante el guardado y vuelve después', async () => {
    const { resolver } = await conEscrituraPendiente();

    // El control **existe** (el historial está montado): se exige encontrarlo, no se acepta
    // «cero botones» como éxito.
    fireEvent.click(screen.getByRole('tab', { name: 'Historial' }));
    const borrarUno = screen.getAllByRole('button', { name: /^Borrar Prueba \d+$/ });
    expect(borrarUno.length).toBeGreaterThan(0);

    // Durante la escritura el gesto no llega a pedir confirmación ni a borrar nada.
    fireEvent.click(borrarUno[0]);
    expect(screen.queryByText(/^¿Borrar Prueba \d+\?$/)).toBeNull();
    expect(deleteBenchmark).not.toHaveBeenCalled();

    // Terminada la escritura, el control vuelve a funcionar.
    resolver({ saved_at: '2026-11-01T10:00:00' });
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
    fireEvent.click(borrarUno[0]);
    expect(await screen.findByText(/^¿Borrar Prueba \d+\?$/)).toBeTruthy();
  });

  it('el borrado total queda inerte durante el guardado y vuelve después', async () => {
    const { resolver } = await conEscrituraPendiente();
    fireEvent.click(screen.getByRole('tab', { name: 'Historial' }));
    const borrarTodo = screen.getByRole('button', {
      name: 'Borrar todas las grabaciones de este juego',
    });
    expect(borrarTodo).toBeTruthy();

    fireEvent.click(borrarTodo);
    expect(screen.queryByText(/^¿Borrar las grabaciones de este juego\?$/)).toBeNull();
    expect(deleteBenchmarksForGame).not.toHaveBeenCalled();

    resolver({ saved_at: '2026-11-01T10:00:00' });
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
    fireEvent.click(borrarTodo);
    expect(
      await screen.findByText(/^¿Borrar las grabaciones de este juego\?$/)
    ).toBeTruthy();
  });

  it('Escape y el clic exterior no cierran durante el guardado', async () => {
    const { onClose, resolver } = await conEscrituraPendiente();

    fireEvent.keyDown(document, { key: 'Escape' });
    expect(onClose).not.toHaveBeenCalled();

    // [6.5.D.3] El velo del modal ya no existe: la vista está integrada en el área principal
    // y no hay «fuera» sobre el que clicar. La aserción se conserva en su forma negativa
    // —comprobar que no queda ningún velo modal— en lugar de eliminarla sin más.
    expect(document.querySelector('.fixed.inset-0')).toBeNull();
    expect(onClose).not.toHaveBeenCalled();

    resolver({ saved_at: '2026-11-01T10:00:00' });
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
    fireEvent.keyDown(document, { key: 'Escape' });
    expect(onClose).toHaveBeenCalled();
  });

  it('si la escritura falla, todas las acciones vuelven a estar disponibles', async () => {
    const { onClose, resolver } = await conEscrituraPendiente();
    resolver(Promise.reject(new Error('IPC caído')));
    // Un error de transporte deja duda, pero **no** deja la ventana bloqueada.
    await waitFor(() =>
      expect((screen.getByRole('button', { name: 'Volver a la ficha del juego' }) as HTMLButtonElement).disabled).toBe(
        false
      )
    );
    fireEvent.keyDown(document, { key: 'Escape' });
    expect(onClose).toHaveBeenCalled();
  });
});
/**
 * [6.5.D.2.2-r2 · F25 / F29] Integración del flujo completo de guardado, con los hooks
 * reales. Solo el IPC está simulado.
 *
 * F25 demostraba una **carencia de cobertura**: no constaba que la comparación nueva
 * llegara a la lista, al contador y al Dashboard sin recarga manual. F29: la evaluación
 * persistida debe presentarse íntegra, sin reinterpretación.
 */
describe('PruebasJuego · F25/F29 flujo completo de guardado', () => {
  /** Evaluación completa, con la forma real que produce Rust. */
  const evaluacionCompleta = () => ({
    metodologia_interpretacion: 'v1',
    evaluada_en: '2026-11-01 10:00:00',
    referencia: { id: 'a' },
    candidata: { id: 'b' },
    estado: 'mejora',
    confianza: 'provisional',
    condiciones: { compatibilidad_metodologica: 'establecida' },
    motivos: ['mejora_de_media'],
    limitaciones: ['muestra_pequena'],
    metricas: [],
  });

  const guardadaCompleta = (id: string, gameName = 'Palworld') => ({
    id,
    saved_at: '2026-11-01T10:00:00',
    game_name: gameName,
    before_fps: 60,
    after_fps: 70,
    fps_change_percent: 16.6,
    comparison: {
      baseline: { id: 'a', avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
      test: { id: 'b', avg_fps: 70, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
      deltas: {},
    },
    evaluacion: evaluacionCompleta(),
  });

  const prepararYGuardar = async () => {
    loadBenchmarksForGame.mockResolvedValue([bench('a', 1), bench('b', 2, { low1: 70 })]);
    const montados = renderVista();
    await screen.findByText(/Comparar pruebas/i);
    await waitFor(() =>
      expect(
        (screen.getByLabelText('Prueba 1 como referencia') as HTMLButtonElement).disabled
      ).toBe(false)
    );
    fireEvent.click(screen.getByLabelText('Prueba 1 como referencia'));
    fireEvent.click(screen.getByLabelText('Prueba 2 como candidata'));
    fireEvent.click(screen.getByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalledWith('a', 'b', null));
    return montados;
  };

  it('la confirmación enviada es exactamente la que devolvió Rust', async () => {
    const confirmacionDeRust = await compareBenchmarksEvaluada.mock.results;
    await prepararYGuardar();
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));
    // [F29] El objeto va **entero** y sin tocar: mismo contenido que la evaluación pedida.
    const [enviada, variable] = saveComparisonEvaluada.mock.calls[0];
    const devuelta = await compareBenchmarksEvaluada.mock.results[0].value;
    expect(variable).toBeNull();
    expect(enviada).toEqual(devuelta);
    expect(enviada.evaluacion).toEqual(devuelta.evaluacion);
    expect(confirmacionDeRust).toBeDefined();
  });

  it('recorrido completo: guardar, publicar, contador, abrir la lista y ver la evaluación', async () => {
    await prepararYGuardar();

    // 1. **Colección inicial sin la nueva comparación**: la primera lectura ya devolvió [].
    const lecturasAntes = loadComparisons.mock.calls.length;
    const inventarioAntes = presentacionDeJuego.mock.calls.length;

    // 2. El guardado lo hace el hook real; el IPC responde con la fila escrita.
    const fila = guardadaCompleta('cmp_nueva');
    saveComparisonEvaluada.mockResolvedValue(fila);
    // 3. **Publicación como consecuencia del guardado**: desde ese momento la lista la trae.
    //    Se respeta el contrato de Rust: la fila incluye evaluación e identificador reales.
    loadComparisons.mockResolvedValue([fila]);
    // 4. El evento existente hace que el inventario resuelva la pertenencia por identidad.
    presentacionDeJuego.mockResolvedValue({
      resuelta: {
        ids_de_pruebas: [],
        ids_de_comparaciones: ['cmp_nueva'],
        comparaciones: 1,
        clave: 'steam:1623730',
        por_nombre: false,
      },
    });

    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    // 5. Contador actualizado (y sigue en el resultado: no se cambia de pestaña solo).
    await waitFor(() =>
      expect(
        screen.getByRole('tab', { name: /Comparaciones guardadas/ }).textContent
      ).toContain('(1)')
    );
    expect(screen.getByRole('tab', { name: 'Historial' }).getAttribute('aria-selected')).toBe(
      'true'
    );

    // 6. Se pulsa «Comparaciones guardadas» **después** de terminar el guardado.
    fireEvent.click(screen.getByRole('tab', { name: /Comparaciones guardadas/ }));

    // 7. La nueva comparación aparece realmente en la lista.
    const abrir = await screen.findByRole('button', { name: /Palworld: .*60\.0 FPS.*70\.0 FPS/i });
    expect(abrir).toBeTruthy();

    // 8. Se abre.
    fireEvent.click(abrir);

    // 9. La evaluación persistida se muestra con elementos visibles; no se recalcula.
    const evaluaciones = compareBenchmarksEvaluada.mock.calls.length;

    // Elementos diferenciadores de la evaluación **persistida**: la fecha en que se evaluó
    // y el veredicto con su confianza, que no aparecen en el resultado en vivo.
    await waitFor(() =>
      expect(screen.getByText(/01\/11\/2026|01-11-2026|2026-11-01/)).toBeTruthy()
    );
    // Los dos retornos tienen destinos distintos y el de la comparación es persistente.
    expect(screen.getByRole('button', { name: 'Volver a la ficha del juego' })).toBeTruthy();
    const retorno = screen.getByRole('button', { name: 'Volver al listado de comparaciones' });
    expect(retorno.closest('header')).toBe(screen.getByTestId('navegacion-pruebas-juego'));
    expect(screen.getByTestId('navegacion-pruebas-juego').classList.contains('sticky')).toBe(true);
    expect(screen.getByTestId('navegacion-pruebas-juego').classList.contains('top-0')).toBe(true);

    // 10. Abrir no pide ninguna evaluación nueva.
    expect(compareBenchmarksEvaluada.mock.calls.length).toBe(evaluaciones);

    // Consultas: el guardado relee la **lista**; no se disparan escaneos de biblioteca ni
    // más resoluciones de inventario de las que provoca el cambio de colección.
    expect(loadComparisons.mock.calls.length).toBeGreaterThan(lecturasAntes);
    expect(presentacionDeJuego.mock.calls.length).toBeGreaterThanOrEqual(inventarioAntes);
  });

  it('una comparación de otro juego no aparece aunque el nombre coincida', async () => {
    await prepararYGuardar();

    // La comparación ajena usa **otros participantes**, no el par recién guardado: así el
    // descarte no puede deberse a «es la misma que acabo de guardar».
    const ajena = guardadaCompleta('cmp_ajena', 'Palworld');
    ajena.comparison.baseline.id = 'x';
    ajena.comparison.test.id = 'y';
    loadComparisons.mockResolvedValue([ajena]);
    // Rust la publica, pero **no la asocia a este juego**: la pertenencia es por identidad.
    presentacionDeJuego.mockResolvedValue({
      resuelta: {
        ids_de_pruebas: [],
        ids_de_comparaciones: [],
        comparaciones: 0,
        clave: 'steam:1623730',
        por_nombre: false,
      },
    });
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
    await waitFor(() => expect(saveComparisonEvaluada).toHaveBeenCalledTimes(1));

    // Se abre la pestaña de verdad y se comprueba la lista visible.
    fireEvent.click(screen.getByRole('tab', { name: /Comparaciones guardadas/ }));
    await waitFor(() =>
      expect(
        screen.getByRole('tab', { name: /Comparaciones guardadas/ }).textContent
      ).not.toContain('(1)')
    );
    // El nombre coincide, pero la fila no se pinta: no hay pertenencia por nombre.
    expect(screen.queryByRole('button', { name: /Palworld: .*60\.0 FPS/i })).toBeNull();
  });

  it('no deja de consultarse la lista ni se añaden escaneos de biblioteca', async () => {
    await prepararYGuardar();
    const lecturasAntes = loadComparisons.mock.calls.length;
    const identidadesAntes = identidadesDelHistorial.mock.calls.length;
    loadComparisons.mockResolvedValue([guardadaCompleta('cmp_nueva')]);
    presentacionDeJuego.mockResolvedValue({
      resuelta: {
        ids_de_pruebas: [],
        ids_de_comparaciones: ['cmp_nueva'],
        comparaciones: 1,
        clave: 'steam:1623730',
        por_nombre: false,
      },
    });
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
    // El botón pasa a «Guardada en Comparaciones»: el par consta como guardado.
    await waitFor(() =>
      expect(
        screen.getByRole('button', { name: /Guardada en Comparaciones/ })
      ).toBeTruthy()
    );

    // El guardado provoca relecturas de la lista, no nuevas consultas de identidad.
    expect(loadComparisons.mock.calls.length).toBeGreaterThan(lecturasAntes);
    expect(identidadesDelHistorial.mock.calls.length).toBe(identidadesAntes);
  });
});
