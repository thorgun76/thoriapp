import { describe, expect, it } from 'vitest';
import { clasificar, CRITERIO_RANKING, MAX_RANKING } from './ranking';
import type { Benchmark } from './types';

/** Grabación mínima: solo lo que mira el ranking. */
function bench(
  id: string,
  { low1 = 50, fps = 60, low01 = 40, timestamp = '2024-01-01T00:00:00' } = {}
): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'TF2',
    appid: 440,
    timestamp,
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
  };
}

const ids = (lista: { bench: Benchmark }[]) => lista.map((e) => e.bench.id);

/**
 * `clasificar` no deduce comparabilidad: la recibe ya resuelta por Rust.
 *
 * Sin este mapa ninguna grabación compite, así que las pruebas de orden y ganadora tienen
 * que declararlas comparables explícitamente.
 */
function todas(bs: Benchmark[]): Map<string, boolean> {
  return new Map(bs.map((b) => [b.id, true]));
}

describe('clasificar (ranking de un juego)', () => {
  it('ordena por 1 % low, no por FPS medios', () => {
    // La de más FPS medios tiene peores lows: no puede ganar. Es el caso que un
    // promedio esconde (bajar ajustes sube el promedio y hunde los mínimos).
    const casos = [bench('promedio-alto', { low1: 30, fps: 120 }), bench('pareja', { low1: 55, fps: 70 })];
    const lista = clasificar(casos, MAX_RANKING, todas(casos));
    expect(ids(lista)).toEqual(['pareja', 'promedio-alto']);
    // Sin concepto de ganadora: el historial solo dice en qué orden van.
    expect(lista[0]).not.toHaveProperty('ganadora');
    expect(lista[0]).not.toHaveProperty('pctVsGanadora');
  });

  it('desempata por FPS medios cuando el 1 % low es igual', () => {
    const casos = [bench('lenta', { low1: 50, fps: 60 }), bench('rapida', { low1: 50, fps: 90 })];
    const lista = clasificar(casos, MAX_RANKING, todas(casos));
    expect(ids(lista)).toEqual(['rapida', 'lenta']);
  });

  it('desempata por estabilidad cuando lows y FPS coinciden', () => {
    // Mismo 1 % low y mismos FPS medios; la estabilidad depende del 0,1 % low.
    const casos = [
      bench('inestable', { low1: 50, fps: 60, low01: 10 }),
      bench('estable', { low1: 50, fps: 60, low01: 45 }),
    ];
    const lista = clasificar(casos, MAX_RANKING, todas(casos));
    expect(ids(lista)).toEqual(['estable', 'inestable']);
  });

  it('con una sola grabación no hay ganadora y sí posición descriptiva', () => {
    const unica = [bench('unica')];
    const lista = clasificar(unica, MAX_RANKING, todas(unica));
    expect(lista).toHaveLength(1);
    expect(lista[0]).not.toHaveProperty('ganadora');
    // La 1 es un número de orden del historial, no una corona.
    expect(lista[0].puesto).toBe(1);
  });

  it('devuelve lista vacía sin grabaciones', () => {
    expect(clasificar([])).toEqual([]);
  });

  it('asigna puestos consecutivos sin porcentajes frente a la primera', () => {
    const casos = [bench('a', { low1: 60 }), bench('b', { low1: 30 }), bench('c', { low1: 45 })];
    const lista = clasificar(casos, MAX_RANKING, todas(casos));
    expect(lista.map((e) => e.puesto)).toEqual([1, 2, 3]);
    // No se calcula ninguna diferencia relativa: sería una comparación que nadie hizo.
    for (const e of lista) expect(e).not.toHaveProperty('pctVsGanadora');
    // Y las métricas que sí existen se conservan intactas.
    expect(lista.map((e) => e.low1)).toEqual([60, 45, 30]);
  });

  it(`no clasifica más de ${MAX_RANKING} grabaciones`, () => {
    const muchas = Array.from({ length: 14 }, (_, i) => bench(`b${i}`, { low1: 20 + i }));
    expect(clasificar(muchas, MAX_RANKING, todas(muchas))).toHaveLength(MAX_RANKING);
  });

  it('descarta las grabaciones sin 1 % low en vez de ponerlas últimas con 0', () => {
    const lista = clasificar([
      bench('valida', { low1: 40 }),
      bench('sin-dato', { low1: 0 }),
    ]);
    expect(ids(lista)).toEqual(['valida']);
  });

  it('mantiene el orden de entrada entre iguales salvo por fecha', () => {
    const lista = clasificar([
      bench('vieja', { low1: 50, fps: 60, low01: 40, timestamp: '2024-01-01T00:00:00' }),
      bench('nueva', { low1: 50, fps: 60, low01: 40, timestamp: '2024-06-01T00:00:00' }),
    ]);
    // Todo idéntico: gana la más reciente, que es la que el usuario acaba de hacer.
    expect(ids(lista)).toEqual(['nueva', 'vieja']);
  });

  it('el criterio describe el orden y no promete un veredicto', () => {
    expect(CRITERIO_RANKING).toBe(
      'Ordenado por 1 % low. Las cifras no determinan por sí solas qué configuración es mejor.'
    );
    // Ni «mejor configuración» como conclusión ni trofeo: es orden, no veredicto.
    expect(CRITERIO_RANKING).not.toMatch(/cuál va mejor de tus/i);
  });
});

/**
 * Identidad frente a cantidad.
 *
 * `comparable` es la identidad que resolvió Rust, **no** «hay al menos dos». Antes se
 * sobrescribía con la cantidad y eso invertía los dos casos que se prueban aquí.
 */
describe('clasificar · la identidad no depende de cuántas grabaciones haya', () => {
  it('una única grabación acreditada sigue siendo comparable', () => {
    const unica = [bench('unica')];
    const lista = clasificar(unica, MAX_RANKING, todas(unica));
    expect(lista[0].comparable).toBe(true);
    expect(lista[0].puesto).toBe(1);
  });

  it('dos grabaciones pendientes no se vuelven comparables por ser dos', () => {
    // Sin mapa: no consta identidad para ninguna. No se presume acreditada.
    const casos = [bench('a'), bench('b')];
    const lista = clasificar(casos, MAX_RANKING, new Map());
    expect(lista.map((e) => e.comparable)).toEqual([false, false]);
    expect(lista.map((e) => e.puesto)).toEqual([0, 0]);
  });

  it('una acreditada entre varias pendientes conserva las dos condiciones', () => {
    const casos = [bench('acreditada', { low1: 50 }), bench('pendiente1', { low1: 70 }), bench('pendiente2', { low1: 30 })];
    const mapa = new Map([['acreditada', true]]);
    const lista = clasificar(casos, MAX_RANKING, mapa);
    // La pendiente con más 1 % low NO recibe el puesto 1: no compite.
    expect(ids(lista)).toEqual(['pendiente1', 'acreditada', 'pendiente2']);
    const porId = new Map(lista.map((e) => [e.bench.id, e]));
    expect(porId.get('acreditada')?.comparable).toBe(true);
    expect(porId.get('acreditada')?.puesto).toBe(1);
    expect(porId.get('pendiente1')?.comparable).toBe(false);
    expect(porId.get('pendiente1')?.puesto).toBe(0);
    expect(porId.get('pendiente2')?.comparable).toBe(false);
    expect(porId.get('pendiente2')?.puesto).toBe(0);
  });

  it('aval ausente o null no se presume acreditado', () => {
    const casos = [bench('a')];
    expect(clasificar(casos, MAX_RANKING, null)[0].comparable).toBe(false);
    expect(clasificar(casos, MAX_RANKING, undefined)[0].comparable).toBe(false);
  });

  it('las pendientes conservan sus métricas aunque no tengan puesto', () => {
    const pendiente = bench('p', { low1: 42, fps: 88 });
    const lista = clasificar([pendiente], MAX_RANKING, new Map());
    expect(lista[0].puesto).toBe(0);
    expect(lista[0].low1).toBe(42);
    expect(lista[0].fps).toBe(88);
    expect(lista[0].bench.id).toBe('p');
  });
});
