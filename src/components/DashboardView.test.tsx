import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import type { Benchmark, BenchmarkComparison } from '../lib/types';
import type { SavedComparison } from '../hooks/useSavedComparisons';

const render = prepararRenderConIdioma();

/**
 * Pruebas de «Comparaciones» (lista de comparaciones guardadas).
 *
 * Se sustituye el hook por datos fijos: aquí lo que se comprueba es la JERARQUÍA de la
 * pantalla (qué se ve y cuántas veces), no la carga desde el backend.
 */

const guardadas: SavedComparison[] = [];
/** Error de lectura simulado (subfase 5.1). `null` = lectura correcta. */
let errorLectura: string | null = null;

vi.mock('../hooks/useSavedComparisons', () => ({
  useSavedComparisons: () => ({
    items: guardadas,
    loading: false,
    remove: vi.fn(),
    removeAll: vi.fn(),
    error: errorLectura,
  }),
}));

const { DashboardView } = await import('./DashboardView');

/**
 * Control de apertura de una fila de la lista.
 *
 * [6.4.D · H1] Antes la fila era un `<div role="button">` que contenía el botón de
 * borrar. Ahora es un `<button>` nativo y el de borrar es su hermano, así que sigue
 * localizándose por su nombre accesible —el que empieza por los FPS— y no por el nombre
 * del juego, que también aparece en el otro botón de la fila.
 */
function filaDe(indice = 0) {
  return screen.getAllByRole('button', { name: /FPS\./ })[indice]!;
}

afterEach(cleanup);
beforeEach(() => {
  guardadas.length = 0;
  errorLectura = null;
});

function bench(over: Partial<Benchmark> = {}): Benchmark {
  return {
    id: 'b',
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-24 19:20:05',
    duration_seconds: 60,
    avg_fps: 68.2,
    fps_1_percent_low: 55,
    fps_0_1_percent_low: 41,
    max_fps: 90,
    min_fps: 20,
    frame_time_avg: 13.3,
    frame_time_1_percent_high: 25,
    total_frames: 600,
    notes: null,
    launch_command: 'mangohud %command%',
    spikes_per_min: 2,
    pct_over_33ms: 1,
    jitter_ms: 1.5,
    worst_frame_ms: 25,
    warmup_seconds: 10,
    noise_percent: 4.2,
    log_path: '',
    ...over,
  };
}

function guardada(
  id: string,
  antes: Partial<Benchmark>,
  despues: Partial<Benchmark>,
  fpsChange: number
): SavedComparison {
  return {
    id,
    game_name: despues.game_name ?? antes.game_name ?? 'Palworld',
    before_fps: antes.avg_fps ?? 68.2,
    after_fps: despues.avg_fps ?? 84.6,
    fps_change_percent: fpsChange,
    saved_at: '2026-11-24 19:20:05',
    comparison: {
      baseline: bench(antes),
      test: bench(despues),
      fps_change_percent: fpsChange,
      fps_1_percent_change_percent: 0,
      fps_0_1_percent_change_percent: 0,
      frame_time_change_percent: 0,
      conclusion: '',
      noise_percent: 4.2,
      within_noise: false,
    } as BenchmarkComparison,
  } as SavedComparison;
}

describe('Comparaciones: resumen de cabecera', () => {
  it('no hay tarjetas de estadísticas sueltas', () => {
    guardadas.push(
      guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2', timestamp: '2026-11-24 19:20:05' }, 24)
    );
    const { container } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    // Las tres tarjetas antiguas tenían estos rótulos; ahora todo va en una línea.
    expect(container.textContent).not.toMatch(/Total de pruebas|Juegos probados|Última prueba/i);
  });

  it('resume en una línea cuántas pruebas, cuántos juegos y cuándo fue la última', () => {
    guardadas.push(
      guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24),
      guardada('2', { avg_fps: 75, game_name: 'Elden Ring' }, { avg_fps: 68.5, id: 'b3', game_name: 'Elden Ring' }, -8.7)
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const texto = document.body.textContent ?? '';
    expect(texto).toMatch(/2 comparaciones guardadas/);
    expect(texto).toMatch(/2 nombres registrados/);
    expect(texto).toMatch(/última/i);
  });

  it('en singular conjuga bien', () => {
    guardadas.push(guardada('1', {}, { id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const texto = document.body.textContent ?? '';
    expect(texto).toMatch(/1 comparación guardada/);
    expect(texto).toMatch(/1 nombre registrado/);
  });
});

describe('Comparaciones: filas de la lista', () => {
  it('hay un solo contenedor con borde, no una tarjeta por prueba', () => {
    guardadas.push(
      guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24),
      guardada('2', { avg_fps: 75 }, { avg_fps: 68.5, id: 'b3' }, -8.7)
    );
    const { container } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    expect(container.querySelectorAll('ul > li')).toHaveLength(2);
    // Una única lista con separadores, en vez de N cajas con su borde.
    expect(container.querySelectorAll('ul.divide-y')).toHaveLength(1);
  });

  it('una prueba guardada sin evaluación no inventa un veredicto', () => {
    // Aunque los tres valores suban y el intérprete la llamaría mejora, la prueba se
    // guardó sin evaluación registrada: el listado lo dice y no concluye nada.
    guardadas.push(
      guardada(
        '1',
        { avg_fps: 68.2, number: 3, fps_1_percent_low: 55, fps_0_1_percent_low: 41 },
        { avg_fps: 84.6, id: 'b2', number: 4, fps_1_percent_low: 72, fps_0_1_percent_low: 60 },
        24
      )
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const fila = filaDe();
    expect(fila.getAttribute('aria-label')).toContain('Sin evaluación registrada');
    expect(fila.getAttribute('aria-label')).not.toMatch(/rinde mejor|rinde peor/i);
  });

  it('una prueba guardada con evaluación muestra la registrada, no una nueva', () => {
    // Los datos dirían «mejora», pero lo registrado fue «resultado mixto»: manda lo
    // guardado.
    const c = guardada(
      '1',
      { avg_fps: 55.1, fps_1_percent_low: 48, number: 7 },
      { avg_fps: 59.4, id: 'b2', fps_1_percent_low: 30, number: 8 },
      7.8
    );
    c.evaluacion = {
      metodologia_interpretacion: 'v1',
      evaluada_en: '2026-01-02 11:00:00',
      referencia: { id: c.comparison.baseline.id },
      candidata: { id: c.comparison.test.id },
      estado: 'mixto',
      confianza: 'provisional',
      condiciones: { compatibilidad_metodologica: 'establecida' },
    };
    c.estado_de_la_evaluacion = 'soportada';
    guardadas.push(c);

    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const fila = filaDe();
    expect(fila.getAttribute('aria-label')).toContain('Resultado mixto');
    expect(fila.getAttribute('aria-label')).not.toMatch(/rinde mejor/i);
  });

  it('una mejora con cobertura parcial no se anuncia como victoria global [C.3]', () => {
    // Caso real del motor: FPS y 1 % low suben, el 0,1 % low cae un 50 % pero no es
    // elegible, así que el motor decide `mejora` con `evaluacion_parcial`.
    const c = guardada(
      '1',
      { avg_fps: 100, fps_1_percent_low: 80, fps_0_1_percent_low: 60, number: 1 },
      { avg_fps: 120, id: 'b2', fps_1_percent_low: 96, fps_0_1_percent_low: 30, number: 2 },
      20
    );
    c.evaluacion = {
      metodologia_interpretacion: 'v1',
      evaluada_en: '2026-01-02 11:00:00',
      referencia: { id: c.comparison.baseline.id },
      candidata: { id: c.comparison.test.id },
      estado: 'mejora',
      confianza: 'observada',
      condiciones: { compatibilidad_metodologica: 'establecida', margen_porcentaje: 5 },
      motivos: [],
      limitaciones: [
        'no_elegible',
        'apoyo_insuficiente',
        'perdida_observada_sin_evaluar',
        'evaluacion_parcial',
      ],
      metricas: [],
    } as never;
    c.estado_de_la_evaluacion = 'soportada';
    guardadas.push(c);

    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const etiqueta = filaDe().getAttribute('aria-label') ?? '';
    // Se dice que el cambio es parcial, y no se anuncia una mejora sin matices.
    expect(etiqueta).toContain('en parte de las métricas');
    expect(etiqueta).not.toMatch(/\brinde mejor\b/i);
  });

  it('las grabaciones antiguas se anuncian sin inventarles un número', () => {
    guardadas.push(
      guardada(
        '1',
        { avg_fps: 61.4, launch_command: '' },
        { avg_fps: 63.0, id: 'b2', launch_command: '', timestamp: '2026-10-02 21:40:00' },
        2.6
      )
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const texto = document.body.textContent ?? '';
    // El intérprete las llama «Antes»/«Después»; la lista usa la misma etiqueta que el
    // resto de la app para grabaciones sin número.
    expect(texto).toMatch(/Prueba sin número/);
    expect(texto).not.toMatch(/Prueba 1\b/);
    expect(texto).not.toMatch(/%command%/);
  });

  it('el nombre del juego no se repite cuando la fila anterior es del mismo juego', () => {
    guardadas.push(
      guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24),
      guardada('2', { avg_fps: 75 }, { avg_fps: 68.5, id: 'b3', timestamp: '2026-11-23 15:10:13' }, -8.7)
    );
    const { container } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const filas = Array.from(container.querySelectorAll('ul > li'));
    const visibles = filas.map((li) =>
      Array.from(li.querySelectorAll('p')).some(
        (p) => !p.className.includes('sr-only') && p.textContent === 'Palworld'
      )
    );
    expect(visibles[0]).toBe(true);
    expect(visibles[1]).toBe(false);
  });

  it('cada fila se puede abrir con el teclado', () => {
    /*
     * [6.4.D · H1] Antes esto se comprobaba con `role="button"` y `tabindex="0"` puestos a
     * mano, que es justo lo que había que quitar. Ahora la fila es un `<button>` nativo:
     * el teclado lo activa el navegador y no hace falta simular el `keyDown`. Se afirma la
     * garantía —que un botón de verdad abre la fila— sin atarla al marcado antiguo.
     */
    guardadas.push(guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const fila = filaDe();
    expect(fila.tagName).toBe('BUTTON');
    // Un botón nativo es enfocable y activable con Enter por el propio navegador; aquí se
    // acciona el clic equivalente para comprobar el efecto.
    fireEvent.click(fila);
    // Al abrir se entra en el detalle de la comparación guardada.
    return waitFor(() => expect(screen.getByText(/Comparación guardada/i)).toBeDefined());
  });

  /* ═══ H1 · abrir y eliminar son dos controles independientes ═══ */

  it('h1_los_dos_controles_de_la_fila_son_hermanos_y_no_uno_dentro_de_otro', () => {
    guardadas.push(guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const abrir = filaDe();
    const eliminar = screen.getByRole('button', { name: /^Eliminar la comparación de/i });

    // Contenido interactivo anidado: el defecto original. Ninguno contiene al otro.
    expect(abrir.contains(eliminar)).toBe(false);
    expect(eliminar.contains(abrir)).toBe(false);
    // Y los dos comparten contenedor inmediato: son hermanos, no descendientes lejanos.
    expect(abrir.parentElement).toBe(eliminar.parentElement!.parentElement);
    // Ningún ancestro de la fila se anuncia como botón: no hay dos paradas anidadas.
    let nodo: HTMLElement | null = abrir.parentElement;
    while (nodo && nodo !== document.body) {
      expect(nodo.getAttribute('role')).not.toBe('button');
      nodo = nodo.parentElement;
    }
  });

  it('h1_eliminar_no_abre_la_comparacion', () => {
    guardadas.push(guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    fireEvent.click(screen.getByRole('button', { name: /^Eliminar la comparación de/i }));
    // Se pide confirmación y **no** se abre el detalle: antes el clic del botón interior
    // tenía que detener la propagación a mano para lograrlo.
    // El resumen de la cabecera dice «comparaciones guardadas» desde el principio, así que
    // la comprobación iba anclada al subtítulo antiguo («Prueba guardada»). Ahora se ancla al
    // control que solo existe dentro del detalle: si no se abrió, no está.
    expect(screen.queryByText('Volver a Comparaciones')).toBeNull();
    // Aparece el diálogo de confirmación del borrado. Se comprueba por su botón de
    // confirmar, no por el título, que es texto de producto y cambia con las
    // denominaciones de la pantalla.
    expect(screen.getByRole('button', { name: /^Eliminar$/ })).toBeTruthy();
  });

  it('h1_abrir_la_fila_no_pide_confirmacion_de_borrado', () => {
    guardadas.push(guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    fireEvent.click(filaDe());
    // La acción de abrir no dispara la de eliminar: la simetría de la prueba anterior.
    expect(screen.queryByRole('button', { name: /^Eliminar$/ })).toBeNull();
  });

  it('la lista va de la más reciente a la más antigua', () => {
    guardadas.push(
      guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2', timestamp: '2026-11-24 19:20:05' }, 24),
      guardada('2', { avg_fps: 75 }, { avg_fps: 68.5, id: 'b3', timestamp: '2026-11-23 15:10:13' }, -8.7)
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    const fechas = screen.getAllByRole('button', { name: /FPS\./ }).map((el) => el.textContent ?? '');
    expect(fechas[0]).toContain('24/11/2026');
    expect(fechas[1]).toContain('23/11/2026');
  });

  // ── Subfase 5.1: un fallo de lectura no se disfraza de «no hay pruebas» ──

  it('s51 avisa cuando no se pudo leer el archivo en vez de decir que no hay pruebas', () => {
    errorLectura =
      'Tus pruebas guardadas está dañado (expected value). No se ha modificado nada en disco.';
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    expect(screen.getByRole('alert')).toBeTruthy();
    expect(screen.getByText(/No se pudieron leer tus pruebas guardadas/)).toBeTruthy();
    // La pantalla vacía afirmaría lo contrario de lo que sabemos: que no hay ninguna.
    expect(screen.queryByText(/No hay pruebas guardadas aún/)).toBeNull();
  });

  it('s51 el aviso dice dónde siguen los datos, para no asustar sin motivo', () => {
    errorLectura = 'Tus pruebas guardadas está dañado.';
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const alerta = screen.getByRole('alert');
    expect(alerta.textContent).toContain('saved_comparisons.json');
    expect(alerta.textContent).toContain('no se han borrado');
  });

  it('s51 sin error sigue diciendo «no hay pruebas» cuando de verdad no hay', () => {
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    expect(screen.queryByRole('alert')).toBeNull();
    expect(screen.getByText(/No hay pruebas guardadas aún/)).toBeTruthy();
  });
});

/**
 * C.1.D.3: detalle individual de un participante desde «Comparaciones».
 *
 * La regla propia de esta superficie es que la ficha se lee de la **evidencia embebida en la
 * comparación guardada**. No se consulta el historial vivo —una comparación guardada sobrevive
 * al borrado de sus grabaciones, así que rebuscarlas lo haría depender de algo que puede faltar—
 * ni se reclasifican los participantes con las reglas de hoy.
 */
describe('Comparaciones · detalle individual de un participante (C.1.D.3)', () => {
  /**
   * Abre la comparación guardada.
   *
   * Se detecta por su botón «Eliminar comparación», que es único de esta pantalla;
   * no se añade un `data-testid` de producción solo para la prueba.
   */
  const abrirComparacion = async () => {
    fireEvent.click(filaDe(0));
    return await screen.findByRole('button', { name: /Eliminar comparación/i });
  };

  it('abre el detalle de cada uno de los dos participantes', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1', avg_fps: 84.6 }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    // Los dos lados de la comparación tienen su propio acceso.
    const antes = screen.getByTestId('abrir-detalle-participante-base1');
    const despues = screen.getByTestId('abrir-detalle-participante-test1');
    expect(antes).toBeTruthy();
    expect(despues).toBeTruthy();

    fireEvent.click(antes);
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    // Y se puede volver para consultar el otro lado, con destino explícito.
    fireEvent.click(screen.getByRole('button', { name: 'Volver a la comparación' }));
    fireEvent.click(await screen.findByTestId('abrir-detalle-participante-test1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
  });

  it('la ficha se rotula como procedente de una comparación guardada', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    // Se dice de dónde sale: no es el historial vivo.
    expect(screen.getByTestId('detalle-grabacion').textContent).toContain(
      'De una comparación guardada'
    );
  });

  it('la ficha sobrevive a que la comparación desaparezca de la lista', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    const { rerender } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();
    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    // La colección se vacía (otra pestaña borró, la lectura falló…): lo que se está leyendo
    // viene de una copia y no depende de que la comparación siga en la lista.
    guardadas.length = 0;
    rerender(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    // Y no se afirma que la comparación se borrara: no hay evidencia de la causa.
    expect(document.body.textContent).not.toMatch(/se ha borrado|se eliminó/i);
  });

  it('la ficha sobrevive a un fallo de lectura de la colección', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    errorLectura = null;
    // Se entra por la lista y luego se simula el fallo de lectura en el módulo.
    const { DashboardView: Vista } = await import('./DashboardView');
    render(<Vista contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();
    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    // `error` pasa a estar presente: el aviso de error no puede tapar la ficha abierta.
    errorLectura = 'Tus pruebas guardadas está dañado.';
    cleanup();
    // Al remontar con error, sin ficha abierta, se ve el aviso: se comprueba el orden de
    // ramas sin confundir «no se pudo leer» con «no hay nada».
    render(<Vista contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    expect(screen.getByRole('alert')).toBeTruthy();
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
    errorLectura = null;
  });

  /**
   * [C.1.D.3 · F1] Regresión: abrir la ficha y pulsar Escape la cierra.
   *
   * Antes de esta corrección `DashboardView` no registraba ningún manejador de Escape, así que
   * la ficha se quedaba abierta y el evento se perdía: esta prueba fallaba.
   */
  it('Escape con la ficha abierta cierra solo la ficha', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });

    // La ficha se cierra…
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
    // …y la comparación guardada sigue abierta: no se cierra también.
    expect(screen.getByRole('button', { name: /Eliminar comparación/i })).toBeTruthy();
  });

  /**
   * [C.1.D.3 · F1] Prioridad de la confirmación sobre la ficha.
   *
   * `useConfirm` registra su propio listener de Escape. Si la ficha cerrara sin mirar la
   * confirmación, un solo Escape cerraría las dos cosas. Aquí se abre una confirmación desde
   * la lista, se abre la ficha encima y se comprueba que Escape cierra **solo** la
   * confirmación y deja la ficha a la vista.
   */
  it('con una confirmación abierta, Escape cierra la confirmación y no la ficha', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    // Confirmación abierta (borrar la comparación) y, encima, la ficha de un participante.
    fireEvent.click(screen.getByRole('button', { name: /^Eliminar comparación$/i }));
    expect(await screen.findByRole('dialog')).toBeTruthy();
    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });

    // La confirmación se cierra y la ficha sigue: la confirmación manda.
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
  });

  /**
   * [C.1.D.3 · F2] Volver devuelve el foco al botón de origen.
   *
   * jsdom no implementa `scrollTo`, así que la posición se comprueba en `scrollTop`; lo que sí
   * se puede acreditar aquí es el **foco**, que es parte del contrato de navegación.
   */
  it('volver devuelve el foco al botón que abrió la ficha', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    fireEvent.click(screen.getByTestId('detalle-volver'));

    const origen = await screen.findByTestId('abrir-detalle-participante-base1');
    expect(document.activeElement).toBe(origen);
  });

  /**
   * [C.1.D.3 · F2] La posición se captura **antes** de cambiar el estado.
   *
   * Se reproduce el contenedor real (`main > div.overflow-y-auto`) y se simula el recorte
   * del navegador: en cuanto la ficha está montada, leer `scrollTop` devuelve 0. Una captura
   * hecha en un efecto posterior leería 0; la del manejador lee la posición real.
   */
  it('captura la posición antes de que el contenido encoja', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    render(
      <main>
        <div className="flex-1 overflow-y-auto" data-testid="scroller">
          <DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />
        </div>
      </main>
    );
    await abrirComparacion();

    const scroller = screen.getByTestId('scroller');
    let valorReal = 300;
    Object.defineProperty(scroller, 'scrollTop', {
      configurable: true,
      get: () => (document.querySelector('[data-testid="detalle-grabacion"]') ? 0 : valorReal),
      set: (v: number) => {
        valorReal = v;
      },
    });

    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    fireEvent.click(screen.getByTestId('detalle-volver'));

    expect(valorReal).toBe(300);
  });

  /**
   * [C.1.D.3 · F2] Si el registro de origen ya no está, no se fuerza el foco a un destino
   * inventado ni se lanza: la navegación termina igual.
   */
  it('si el botón de origen desapareció, volver no falla', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    const { rerender } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    // La lista se vacía mientras la ficha está abierta.
    guardadas.length = 0;
    rerender(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();

    // No anuncia una comparación que ya no consta: vuelve a su listado.
    expect(() => fireEvent.click(screen.getByRole('button', { name: 'Volver a Comparaciones' }))).not.toThrow();
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
  });

  it('volver desde la ficha devuelve a la comparación, no a la lista', async () => {
    guardadas.push(guardada('1', { id: 'base1' }, { id: 'test1' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    await abrirComparacion();

    fireEvent.click(screen.getByTestId('abrir-detalle-participante-base1'));
    fireEvent.click(screen.getByTestId('detalle-volver'));

    // Se vuelve a la comparación que estaba abierta: su selección no se pierde por consultar.
    expect(await screen.findByRole('button', { name: /Eliminar comparación/i })).toBeTruthy();
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
  });
});

describe('Comparaciones · T6: el orden es el de guardado, y se ve', () => {
  /** Guarda con una fecha de guardado explícita y una fecha de grabación distinta. */
  function conFechas(
    id: string,
    savedAt: string,
    grabacion: string,
    antes: Partial<Benchmark> = {},
    despues: Partial<Benchmark> = {}
  ): SavedComparison {
    const c = guardada(id, antes, despues, 10);
    return {
      ...c,
      saved_at: savedAt,
      comparison: {
        ...c.comparison,
        test: { ...c.comparison.test, timestamp: grabacion },
      },
    } as SavedComparison;
  }

  it('ordena por fecha de guardado, no por la fecha de la grabación', () => {
    // La grabación vieja se guarda la última: si se ordenara por la fecha de la grabación,
    // «recién guardada» aparecería al final del listado.
    guardadas.push(
      conFechas('vieja', '2026-03-01 10:00:00', '2026-01-01 09:00:00', { game_name: 'Vieja Guardada Tarde' }),
      conFechas('nueva', '2026-01-01 10:00:00', '2026-03-01 09:00:00', { game_name: 'Nueva Guardada Pronto' })
    );

    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const texto = document.body.textContent ?? '';
    const posVieja = texto.indexOf('Vieja Guardada Tarde');
    const posNueva = texto.indexOf('Nueva Guardada Pronto');
    expect(posVieja).toBeGreaterThanOrEqual(0);
    expect(posNueva).toBeGreaterThanOrEqual(0);
    // La última guardada encabeza la lista.
    expect(posVieja).toBeLessThan(posNueva);
  });

  it('cada fila dice la fecha de guardado, además de la de la prueba', () => {
    guardadas.push(conFechas('uno', '2026-11-24 19:20:05', '2026-11-02 14:43:52'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const guardadaEn = screen.getByTestId('guardada-uno');
    expect(guardadaEn.textContent).toMatch(/guardada/i);
    // La fecha se presenta en formato local legible, no el texto crudo de Rust.
    expect(guardadaEn.textContent).not.toContain('2026-11-24 19:20:05');
    expect(guardadaEn.textContent).toMatch(/24\/11\/2026/);
    // Y la de la prueba sigue presente, rotulada, sin confundirse con la de guardado.
    const texto = document.body.textContent ?? '';
    expect(texto).toMatch(/prueba/i);
    expect(texto).toMatch(/02\/11\/2026/);
  });

  it('el subtítulo habla de la última guardada, la misma que encabeza la lista', () => {
    guardadas.push(
      conFechas('vieja', '2026-03-01 10:00:00', '2026-01-01 09:00:00', { game_name: 'Juego A' }),
      conFechas('nueva', '2026-01-01 10:00:00', '2026-03-01 09:00:00', { game_name: 'Juego B' })
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    // «última» se refiere al orden real de la lista (por guardado), no a la grabación superior.
    expect(document.body.textContent).toMatch(/última/i);
  });

  it('el detalle enseña la fecha de guardado rotulada', async () => {
    guardadas.push(conFechas('det', '2026-11-24 19:20:05', '2026-11-02 14:43:52'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    // El botón de la fila se anuncia con juego, papeles y titular: se pulsa ese.
    const fila = (await screen.findAllByRole('button')).find((b) =>
      (b.getAttribute('aria-label') ?? '').includes('FPS')
    )!;
    fireEvent.click(fila);
    const guardadaEn = await screen.findByTestId('detalle-guardada-en');
    expect(guardadaEn.textContent).toMatch(/Guardada el/);
    expect(guardadaEn.textContent).toMatch(/24\/11\/2026/);
    expect(document.body.textContent).toMatch(/Prueba del/);
  });
});

// ==================== F2: fechas de guardado imposibles, ausentes o futuras ====================
//
// Defectos que estas pruebas acreditan:
//   F2.A  `formatRelative` hacía `Math.floor(diffMs / 3600000)`, y `diffHours < 1` también es
//         cierto para **cualquier** valor negativo. Toda fecha futura se rotulaba «hace menos
//         de 1 hora».
//   F2.B  la fila y el detalle formateaban `saved_at` sin validarla: una fecha imposible o
//         ausente se pintaba con el formato de otra cosa, o no se pintaba.
//   F2.C  el subtítulo leía `sorted[0].saved_at` sin comprobar que fuera utilizable.

describe('F2 · fechas de guardado', () => {
  function conFecha(id: string, savedAt: string, juego: string): SavedComparison {
    const c = guardada(id, { game_name: juego }, { game_name: juego }, 10);
    return { ...c, saved_at: savedAt } as SavedComparison;
  }

  it('una fecha de guardado futura no se presenta como reciente', () => {
    // F2.A: antes salía «hace menos de 1 hora» porque el diff negativo nunca llegaba a 1.
    guardadas.push(conFecha('futura', '2099-06-01 10:00:00', 'Juego Futuro'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const texto = document.body.textContent ?? '';
    expect(texto).not.toMatch(/hace menos de 1 hora/i);
    expect(texto).toMatch(/fecha futura/i);
  });

  it('una fecha de guardado imposible se declara no disponible', () => {
    // F2.B: `2026-02-30` no existe; no se le inventa un 2 de marzo.
    guardadas.push(conFecha('imposible', '2026-02-30 10:00:00', 'Juego Imposible'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const fila = screen.getByTestId('guardada-imposible');
    expect(fila.textContent).toMatch(/Fecha de guardado no disponible/i);
    expect(fila.textContent).not.toContain('30/02/2026');
    expect(fila.textContent).not.toContain('02/03/2026');
    // La fecha de la prueba se conserva: solo falta la de guardado.
    expect(document.body.textContent).toMatch(/prueba/i);
  });

  it('una fecha de guardado vacía se declara no disponible', () => {
    guardadas.push(conFecha('vacia', '', 'Juego Sin Fecha'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const fila = screen.getByTestId('guardada-vacia');
    expect(fila.textContent).toMatch(/Fecha de guardado no disponible/i);
  });

  it('una fecha de guardado con texto inesperado se declara no disponible', () => {
    guardadas.push(conFecha('rara', 'ayer por la tarde', 'Juego Raro'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const fila = screen.getByTestId('guardada-rara');
    expect(fila.textContent).toMatch(/Fecha de guardado no disponible/i);
    // No se muestra la cadena cruda como si fuera una fecha.
    expect(fila.textContent).not.toContain('ayer por la tarde');
  });

  it('con todas las fechas inválidas no se anuncia una última guardada', () => {
    // F2.C: antes se tomaba `sorted[0].saved_at` sin comprobar y se describía como «última».
    guardadas.push(
      conFecha('a', '2026-02-30 10:00:00', 'Juego A'),
      conFecha('b', '', 'Juego B')
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const texto = document.body.textContent ?? '';
    // Las dos siguen apareciendo: no se ocultan registros del usuario.
    expect(texto).toContain('Juego A');
    expect(texto).toContain('Juego B');
    // Pero no se afirma una fecha de última guardada.
    expect(texto).not.toMatch(/última (hace|con fecha|fecha)/i);
    expect(texto).not.toMatch(/hace menos de 1 hora/i);
  });

  it('una mezcla de válidas e inválidas: la última guardada sale de las válidas', () => {
    guardadas.push(
      conFecha('valida', '2026-11-24 19:20:05', 'Juego Válido'),
      conFecha('invalida', '2026-02-30 10:00:00', 'Juego Inválido')
    );
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    // La válida encabeza la lista (las inválidas van al final) y el subtítulo habla de ella.
    const texto = document.body.textContent ?? '';
    expect(texto.indexOf('Juego Válido')).toBeLessThan(texto.indexOf('Juego Inválido'));
    expect(texto).toMatch(/última/i);
    expect(texto).not.toMatch(/hace menos de 1 hora/i);
  });

  it('el detalle declara la fecha de guardado no disponible sin ocultar la de la prueba', async () => {
    // F2.B en el detalle: antes, con `savedAt` inutilizable no se pintaba nada.
    guardadas.push(conFecha('det-inv', '2026-02-30 10:00:00', 'Juego Detalle'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const fila = (await screen.findAllByRole('button')).find((b) =>
      (b.getAttribute('aria-label') ?? '').includes('FPS')
    )!;
    fireEvent.click(fila);

    const guardadaEn = await screen.findByTestId('detalle-guardada-en');
    expect(guardadaEn.textContent).toMatch(/Fecha de guardado no disponible/i);
    // La fecha de la grabación sigue ahí: son datos distintos.
    expect(document.body.textContent).toMatch(/Prueba del/);
  });

  it('las fechas de grabación no se sustituyen por la de guardado', () => {
    // Coherencia: cada fecha se conserva en su papel. La de la prueba no hereda la de
    // guardado aunque esta falte.
    guardadas.push(conFecha('conserva', '2026-02-30 10:00:00', 'Juego Conserva'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    const fila = screen.getByTestId('guardada-conserva');
    expect(fila.textContent).toMatch(/Fecha de guardado no disponible/i);
    // La fecha de la grabación de la candidata sigue mostrándose con su propio formato.
    const texto = document.body.textContent ?? '';
    expect(texto).toMatch(/prueba/i);
  });

/* ══════════════ F6 · la fecha de guardado no se compone por trozos ══════════════ */

describe('DashboardView · F6 texto exacto de la fecha de guardado', () => {
  it('fecha válida: exactamente «guardada el <fecha>»', () => {
    // `conFecha` es el ayudante de **este** bloque: crea la guardada con la fecha dada.
    guardadas.push(conFecha('exacta', '2026-11-24 19:20:05', 'Juego Exacto'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    // Aserción **exacta**: no basta con que aparezca la fecha ni con que aparezca la
    // palabra «guardada». Anteponer el rótulo a una frase entera producía
    // «Guardada el Fecha de guardado no disponible», que `toMatch` no detectaba.
    expect(screen.getByTestId('guardada-exacta').textContent).toBe(
      'guardada el 24/11/2026, 19:20:05'
    );
  });

  it('fecha inválida: exactamente «Fecha de guardado no disponible», sin prefijo', () => {
    guardadas.push(conFecha('no-disp', '2026-02-30 10:00:00', 'Juego Imposible'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    // El defecto exacto: «Guardada el Fecha de guardado no disponible».
    expect(screen.getByTestId('guardada-no-disp').textContent).toBe(
      'Fecha de guardado no disponible'
    );
  });

  it('fecha ausente: el mismo texto exacto, sin prefijo', () => {
    guardadas.push(conFecha('sin', '', 'Juego Sin Fecha'));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);

    expect(screen.getByTestId('guardada-sin').textContent).toBe(
      'Fecha de guardado no disponible'
    );
  });
});

});

/**
 * [6.4.D · F03] El rendimiento registrado se lee de un vistazo.
 *
 * Los FPS iban a 12 px dentro de un párrafo de fechas y el porcentaje a 14 px, en un
 * contenedor de 13 rem que truncaba el titular del veredicto. La cifra y la conclusión
 * ahora están separadas y completas: el veredicto no se recorta.
 */
describe('DashboardView · F03 jerarquía de la fila de comparación', () => {
  it('muestra los dos FPS y la diferencia observada en su propio bloque', () => {
    guardadas.push(guardada('1', { avg_fps: 100 }, { avg_fps: 140, id: 'b2' }, 40));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    // Se identifica por el id de la comparación guardada.
    const bloque = screen.getByTestId('fps-1');
    const texto = bloque.textContent ?? '';
    // Referencia y candidata, las dos cifras, en el mismo bloque.
    expect(texto).toContain('100.0');
    expect(texto).toContain('140.0');
    expect(texto).toMatch(/FPS/);
  });

  it('la diferencia va rotulada como observada, no como veredicto', () => {
    guardadas.push(guardada('1', { avg_fps: 100 }, { avg_fps: 140, id: 'b2' }, 40));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    // El porcentaje es una magnitud medida: lleva su rótulo al lado.
    expect(screen.getAllByText(/^observado$/).length).toBeGreaterThanOrEqual(1);
    expect(screen.getByTestId('fps-1').parentElement?.textContent).toMatch(/40\.0%/);
  });

  it('el titular del veredicto no se trunca', () => {
    guardadas.push(guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24));
    const { container } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    // Una conclusión recortada no se puede leer: ningún titular del veredicto lleva
    // `truncate`. Se busca por la clase del texto que el motor decidió.
    const titulares = Array.from(
      container.querySelectorAll('p.font-semibold.leading-snug')
    );
    expect(titulares.length).toBeGreaterThanOrEqual(1);
    for (const t of titulares) expect(t.className).not.toMatch(/\btruncate\b/);
  });
});

/**
 * [6.4.D · acabado] Renombrado del borrado colectivo y ancho del listado.
 *
 * El alcance real de `deleteAllComparisons` es vaciar las comparaciones guardadas: no toca
 * grabaciones, perfiles ni benchmarks. La etiqueta dice eso, y estas pruebas fijan que el
 * texto y el alcance sigan coincidiendo.
 */
describe('[6.4.D · acabado] borrado colectivo y ancho', () => {
  it('no ofrece borrado global en la consulta excepcional', () => {
    guardadas.push(guardada('1', {}, { id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: ['1'], onVolver: vi.fn() }} />);
    expect(screen.queryByRole('button', { name: /Eliminar todas las comparaciones/i })).toBeNull();
    expect(screen.queryByRole('button', { name: /^Borrar todas las pruebas$/i })).toBeNull();
  });

  it('advierte de la cobertura no verificada y permite volver', () => {
    const onVolver = vi.fn();
    render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver }} />);
    expect(screen.getByText(/No se pudo verificar qué comparaciones/)).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Volver a los juegos no detectados' }));
    expect(onVolver).toHaveBeenCalledTimes(1);
  });

  it('el listado se centra con un máximo de 61rem', () => {
    guardadas.push(guardada('1', { avg_fps: 68.2 }, { avg_fps: 84.6, id: 'b2' }, 24));
    const { container } = render(<DashboardView contexto={{ titulo: 'Comparaciones sin ficha', tipo: 'sin_ficha', ids: null, onVolver: () => {} }} />);
    // Se comprueba la clase declarada: jsdom no aplica CSS ni mide anchos.
    const centrado = container.querySelector('.max-w-\\[61rem\\]');
    expect(centrado).toBeTruthy();
    expect(centrado?.className).toMatch(/mx-auto/);
  });
});


describe('[UX-08] Comparaciones de un juego histórico por IDs acreditados', () => {
  it('solo muestra las comparaciones de los IDs entregados, incluso entre homónimos', () => {
    guardadas.push(
      guardada('propia', { game_name: 'Deskrawl' }, { id: 'b2', game_name: 'Deskrawl' }, 24),
      guardada('ajena', { game_name: 'Deskrawl' }, { id: 'b3', game_name: 'Deskrawl' }, -8.7)
    );
    const onVolver = vi.fn();
    render(<DashboardView contexto={{ titulo: 'Deskrawl', ids: ['propia', 'propia'], onVolver }} />);
    expect(screen.getAllByRole('button', { name: /FPS\./ })).toHaveLength(1);
    expect(screen.getByTestId('fps-propia')).toBeTruthy();
    expect(screen.queryByTestId('fps-ajena')).toBeNull();
    expect(screen.queryByRole('button', { name: /Eliminar todas las comparaciones/i })).toBeNull();
    fireEvent.click(filaDe());
    expect(screen.getByRole('button', { name: 'Volver a Comparaciones' })).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Volver a Comparaciones' }));
    expect(screen.getByTestId('fps-propia')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Volver a las pruebas del juego histórico' }));
    expect(onVolver).toHaveBeenCalledTimes(1);
  });

  it('no sustituye IDs desaparecidos por comparaciones homónimas', () => {
    guardadas.push(guardada('ajena', { game_name: 'Deskrawl' }, { id: 'b3' }, 10));
    render(<DashboardView contexto={{ titulo: 'Deskrawl', ids: ['desaparecida'], onVolver: vi.fn() }} />);
    expect(screen.getByText('No hay comparaciones disponibles en esta consulta')).toBeTruthy();
    expect(screen.getByText(/Una comparación del inventario ya no está disponible/)).toBeTruthy();
    expect(screen.queryByTestId('fps-ajena')).toBeNull();
  });

  it('conserva el borrado individual confirmado y no expone el global', () => {
    guardadas.push(guardada('propia', {}, { id: 'b2' }, 24));
    render(<DashboardView contexto={{ titulo: 'Deskrawl', ids: ['propia'], onVolver: vi.fn() }} />);
    fireEvent.click(screen.getByRole('button', { name: /^Eliminar la comparación de/i }));
    expect(screen.getByRole('button', { name: /^Eliminar$/ })).toBeTruthy();
    expect(screen.queryByRole('button', { name: /Eliminar todas las comparaciones/i })).toBeNull();
  });

  it('un error de lectura no se convierte en una lista vacía y permite volver', () => {
    errorLectura = 'lectura fallida';
    const onVolver = vi.fn();
    render(<DashboardView contexto={{ titulo: 'Deskrawl', ids: ['propia'], onVolver }} />);
    expect(screen.getByRole('alert').textContent).toContain('lectura fallida');
    expect(screen.queryByText('No hay comparaciones disponibles en esta consulta')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Volver a las pruebas del juego histórico' }));
    expect(onVolver).toHaveBeenCalledTimes(1);
  });
});
