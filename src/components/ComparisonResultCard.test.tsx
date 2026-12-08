import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/react';
import { ComparisonResultCard } from './ComparisonResultCard';
import type { EvaluacionPersistida } from '../lib/api';
import type { Benchmark, BenchmarkComparison } from '../lib/types';

afterEach(cleanup);

/*
 * [F9] Cobertura de la evaluación tal como la pinta la tarjeta de resultado.
 *
 * Esta prueba vive aquí y no en `SavedComparisonDetail.test.tsx` porque la frase de
 * cobertura la emite `ComparisonResultCard`. El defecto que cubre: Rust declara
 * `evaluacion_parcial` en cuanto **alguna** métrica decisoria se quedó fuera, incluso si
 * **ninguna** se pudo juzgar; la tarjeta decía «se pudieron juzgar 0 de 3 … solo juzgó
 * parte», que se contradice con su propio recuento.
 */

function bench(over: Partial<Benchmark> = {}): Benchmark {
  return {
    id: 'b',
    profile_id: '',
    game_name: '7DaysToDie',
    appid: 251570,
    timestamp: '2026-11-02 14:43:52',
    duration_seconds: 60,
    avg_fps: 100,
    fps_1_percent_low: 70,
    fps_0_1_percent_low: 60,
    max_fps: 140,
    min_fps: 40,
    frame_time_avg: 10,
    frame_time_1_percent_high: 14.3,
    total_frames: 600,
    notes: null,
    launch_command: '%command%',
    spikes_per_min: 2,
    pct_over_33ms: 1,
    jitter_ms: 1.5,
    worst_frame_ms: 25,
    warmup_seconds: 10,
    noise_percent: 5,
    log_path: '/x/a.csv',
    ...over,
  };
}

function cmp(): BenchmarkComparison {
  return {
    baseline: bench(),
    test: bench({ id: 'b2' }),
    fps_change_percent: 0,
    fps_1_percent_change_percent: 0,
    fps_0_1_percent_change_percent: 0,
    frame_time_change_percent: 0,
    conclusion: '',
    noise_percent: 5,
    within_noise: false,
  } as BenchmarkComparison;
}

/**
 * Evaluación con `totales` métricas, de las que `evaluadas` tienen preferencia del motor.
 *
 * `evaluadas` es lo que decidió: `no_establecida` es exactamente «no se juzgó».
 */
function conCobertura(
  c: BenchmarkComparison,
  totales: number,
  evaluadas: number,
  limitaciones: string[] = [],
  /* [ajuste F12] Permite fijar el estado real del motor. Sin esto, cualquier cobertura
     >0 salía como `mejora`, y el caso «parcial con métricas efectivamente juzgadas» no se
     podía representar: se quedaba en un veredicto completo. */
  estado?: string,
  motivos: string[] = []
): EvaluacionPersistida {
  return {
    version: 1,
    metodologia: 'v1',
    metodologia_interpretacion: 'v1',
    evaluada_en: '2026-01-02 11:00:00',
    referencia: { id: c.baseline.id, number: c.baseline.number ?? null },
    candidata: { id: c.test.id, number: c.test.number ?? null },
    // Con cero métricas juzgadas el estado no puede ser una preferencia: el motor declara
    // resultado descriptivo/insuficiente, que es lo que la tarjeta debe presentar.
    estado: estado ?? (evaluadas === 0 ? 'datos_insuficientes' : 'mejora'),
    confianza: 'provisional',
    condiciones: { margen_porcentaje: 5, compatibilidad_metodologica: 'establecida' },
    ruido_combinado_porcentaje: 5,
    motivos,
    limitaciones,
    metricas: Array.from({ length: totales }, (_, i) => ({
      clave: `m${i}`,
      direccion: 'mas_es_mejor',
      elegible: true,
      preferencia: i < evaluadas ? 'favor_de_candidata' : 'no_establecida',
      apoyo_referencia: { percentil: { muestras: 5, valor: 0 } },
      apoyo_candidata: { percentil: { muestras: 5, valor: 0 } },
    })),
  } as unknown as EvaluacionPersistida;
}

function pintar(ev: EvaluacionPersistida): string {
  const c = cmp();
  const { container } = render(
    <ComparisonResultCard evaluacion={ev} comparison={c} onClose={() => {}} />
  );
  return container.textContent ?? '';
}

describe('ComparisonResultCard · F9 cobertura de la evaluación', () => {
  it('cero métricas evaluadas: dice «Ninguna de las N», no «se juzgó parte»', () => {
    const texto = pintar(conCobertura(cmp(), 3, 0, ['evaluacion_parcial']));

    // El defecto: «Se pudieron juzgar 0 de 3 … las demás no se pudieron decidir».
    expect(texto).toMatch(/Ninguna de las 3 métricas se pudo juzgar/i);
    expect(texto).not.toMatch(/Se pudieron juzgar 0 de 3/i);
    // [F9.B] La etiqueta de `evaluacion_parcial` es una traducción de **TypeScript**
    // (`presentacionEvaluacion.ts`), no un texto emitido por Rust: el código del motor no
    // se toca. Ahora dice «no se pudieron juzgar todas las métricas», que se cumple con 0
    // evaluadas y con una parte, así que no contradice ningún recuento.
    expect(texto).not.toMatch(/Se pudieron juzgar \d+ de \d+/i);
  });

  it('evaluación parcial efectiva: se dice que se juzgó parte y se conserva el veredicto', () => {
    const texto = pintar(conCobertura(cmp(), 4, 2, ['evaluacion_parcial']));

    expect(texto).toMatch(/Se pudieron juzgar 2 de 4/i);
    expect(texto).not.toMatch(/Ninguna de las/i);
    // No se suprime el veredicto por ser parcial: Rust sigue siendo la autoridad. Una
    // evaluación parcial no es una evaluación ausente ni ilegible.
    expect(texto).not.toMatch(/no se puede leer/i);
    expect(texto).toMatch(/Mejora|mejora/i);
  });

  it('evaluación completa: no se anuncia ninguna limitación de cobertura', () => {
    const texto = pintar(conCobertura(cmp(), 3, 3));

    expect(texto).not.toMatch(/Ninguna de las/i);
    expect(texto).not.toMatch(/Se pudieron juzgar/i);
  });
});

/* ═══════════ F9.B · la etiqueta de evaluación parcial no se contradice ═══════════ */

/*
 * `evaluacion_parcial` es un **código de Rust**; su texto es una traducción de TypeScript.
 * Antes decía «la evaluación solo juzgó parte de las métricas», que con cero métricas
 * juzgadas se contradecía con el recuento de al lado. El código y sus condiciones no
 * cambian: solo la redacción.
 */
describe('ComparisonResultCard · F9.B etiqueta de evaluación parcial', () => {
  it('la etiqueta dice que no se pudieron juzgar todas, no que se juzgara parte', () => {
    const texto = pintar(conCobertura(cmp(), 4, 2, ['evaluacion_parcial']));

    expect(texto).toMatch(/no se pudieron juzgar todas las métricas/i);
    // El defecto: la etiqueta afirmaba que se había juzgado una parte.
    expect(texto).not.toMatch(/solo juzgó parte/i);
  });

  it('cero evaluadas: la etiqueta y la cobertura no se contradicen', () => {
    const texto = pintar(conCobertura(cmp(), 3, 0, ['evaluacion_parcial']));

    expect(texto).toMatch(/Ninguna de las 3 métricas se pudo juzgar/i);
    // La etiqueta neutra sigue siendo cierta con cero; «solo juzgó parte» no lo sería.
    expect(texto).toMatch(/no se pudieron juzgar todas las métricas/i);
    expect(texto).not.toMatch(/solo juzgó parte/i);
  });

  it('cobertura completa: no aparece la etiqueta de parcial', () => {
    const texto = pintar(conCobertura(cmp(), 3, 3, []));

    expect(texto).not.toMatch(/no se pudieron juzgar todas las métricas/i);
    expect(texto).not.toMatch(/solo juzgó parte/i);
    expect(texto).not.toMatch(/Ninguna de las/i);
  });

  it('conserva el veredicto y los motivos de Rust al traducir', () => {
    const texto = pintar(
      conCobertura(cmp(), 4, 2, ['evaluacion_parcial', 'apoyo_insuficiente'])
    );

    // Un veredicto parcial válido **no** se suprime por decisión de TypeScript.
    expect(texto).toMatch(/Mejora|mejora/i);
    expect(texto).toMatch(/las muestras no bastan para sostener una preferencia/i);
  });

  it('limitación solo de hardware: no se atribuye a la metodología', () => {
    const texto = pintar(conCobertura(cmp(), 4, 2, ['hardware_no_acreditado']));

    expect(texto).toMatch(/no hay información suficiente para acreditar la compatibilidad/i);
    expect(texto).not.toMatch(/metodologías no están establecidas como comparables/i);
  });
});

/* ═════════ F12 · el resultado actual dice por qué no hubo veredicto ═════════ */

/*
 * Los motivos ya llegaban por el contrato (`EvaluacionPersistida.motivos`) y el modelo de
 * presentación ya los exponía (`modelo.motivos`), pero esta tarjeta no los pintaba: solo los
 * veía la comparación guardada. La misma evaluación descriptiva decía menos aquí que en
 * «Comparaciones».
 *
 * Los códigos son los que emite Rust de verdad, no inventados: `metodologias_no_comparables`
 * está en el motor y `compatibilidad_no_establecida`, `hardware_incompatible` y
 * `hardware_no_acreditado` también (los tres últimos los distingue `motivoDeDescriptiva`).
 */
/**
 * Evaluación **descriptiva** con los motivos dados.
 *
 * [ajuste F12] Antes este helper dejaba `estado` en `datos_insuficientes` (0 métricas), que
 * es un estado **distinto** de `solo_descriptiva`. Rust solo emite los motivos de
 * metodología y hardware en la rama `!permiso_interpretativo`, que termina siempre en
 * `solo_descriptiva`; así que la fixture tiene que ser ese estado para representar el caso
 * real. Las demás combinaciones se cubren aparte, en «la condición no se dispara».
 */
function conDescriptiva(
  motivos: string[],
  mas: Partial<EvaluacionPersistida> = {},
  totales = 3,
  evaluadas = 3
): EvaluacionPersistida {
  const ev = conCobertura(cmp(), totales, evaluadas, [], 'solo_descriptiva', motivos);
  return { ...ev, ...mas } as unknown as EvaluacionPersistida;
}

/** Texto de la tarjeta, sin depender de que exista el bloque. */
function pintarCon(ev: EvaluacionPersistida): string {
  const { container } = render(
    <ComparisonResultCard evaluacion={ev} comparison={cmp()} onClose={() => {}} />
  );
  return container.textContent ?? '';
}


describe('ComparisonResultCard · F12 motivos de comparabilidad', () => {
  it('metodología no comparable: se nombra la metodología, no el hardware', () => {
    const ev = conDescriptiva(['compatibilidad_no_establecida']);
    const { container } = render(
      <ComparisonResultCard evaluacion={ev} comparison={cmp()} onClose={() => {}} />
    );
    const texto = container.textContent ?? '';

    expect(texto).toMatch(/La metodolog[ií]a no est[aá] acreditada como comparable/i);
    // No se le atribuye al hardware lo que no dijo.
    expect(texto).not.toMatch(/hardware declarado no era el mismo/i);
    expect(texto).not.toMatch(/no consta que el hardware/i);
    expect(container.querySelector('[data-testid="motivo-compatibilidad_no_establecida"]')).not.toBeNull();
  });

  it('hardware incompatible: se dice que era otro equipo', () => {
    const texto = pintarCon(conDescriptiva(['hardware_incompatible']));

    expect(texto).toMatch(/El hardware declarado no era el mismo/i);
    expect(texto).not.toMatch(/La metodolog[ií]a no est[aá] acreditada/i);
    expect(texto).toMatch(/el hardware declarado es diferente/i);
  });

  it('hardware no acreditado: no se confunde con hardware distinto', () => {
    const texto = pintarCon(conDescriptiva(['hardware_no_acreditado']));

    expect(texto).toMatch(/No consta que el hardware fuera el mismo/i);
    // La diferencia importa: «no consta» no es «se sabe que era otro».
    expect(texto).not.toMatch(/El hardware declarado no era el mismo/i);
    expect(texto).toMatch(/no hay informaci[oó]n suficiente para acreditar/i);
  });

  it('metodología y hardware juntos: se dice que se acumulan, sin elegir una', () => {
    const texto = pintarCon(
      conDescriptiva(['compatibilidad_no_establecida', 'hardware_no_acreditado'])
    );

    expect(texto).toMatch(/acumula limitaciones de metodolog[ií]a y de hardware/i);
    expect(texto).not.toMatch(/^La metodolog[ií]a no est[aá] acreditada como comparable/i);
  });

  it('motivo desconocido para la presentación: se enseña su código, no se inventa causa', () => {
    const texto = pintarCon(conDescriptiva(['motivo_que_no_existe_todavia']));

    expect(texto).toMatch(/no detall[oó] por qu[eé]/i);
    expect(texto).toMatch(/motivo_que_no_existe_todavia/);
  });

  it('descriptiva sin motivos no añade un bloque vacío', () => {
    const { container } = render(
      <ComparisonResultCard
        evaluacion={conDescriptiva([])}
        comparison={cmp()}
        onClose={() => {}}
      />
    );

    expect(container.querySelector('[data-testid="motivos-comparabilidad"]')).toBeNull();
  });
});

/*
 * [ajuste F12] El defecto que motivó esta ronda.
 *
 * La condición anterior era `quienFavorece == null && motivos.length > 0`. La ausencia de
 * ganadora no acredita que la comparación sea descriptiva: `datos_insuficientes` también
 * deja `quienFavorece` a `null`, y Rust **sí** le rellena motivos (`sin_margen`,
 * `sin_metricas_medibles`). Con esos códigos `motivoDeDescriptiva` caía en su texto de
 * reserva —«no detalló por qué»—, falso, y el bloque hablaba de comparabilidad en un caso
 * que no lo es.
 *
 * Cada prueba de este bloque falla con la condición anterior y pasa con la actual.
 */
describe('ComparisonResultCard · ajuste F12 la condición no se dispara fuera de lo descriptivo', () => {
  const bloque = (ev: EvaluacionPersistida) => {
    const { container } = render(
      <ComparisonResultCard evaluacion={ev} comparison={cmp()} onClose={() => {}} />
    );
    return container.querySelector('[data-testid="motivos-comparabilidad"]');
  };

  it('comparación válida no concluyente (`mixto`): no se presenta como descriptiva', () => {
    /* El motor sí decidió: las métricas van en sentidos distintos. No hay ganadora, pero la
       comparación es válida y no es descriptiva. Se le dan motivos de comparabilidad a
       propósito: si la condición mirase solo `quienFavorece === null`, el bloque aparecería
       y hablaría de metodología en un caso que el motor no declaró descriptivo. */
    const ev = conCobertura(cmp(), 3, 3, [], 'mixto', ['compatibilidad_no_establecida']);
    const texto = pintarCon(ev);

    expect(bloque(ev)).toBeNull();
    expect(texto).not.toMatch(/La metodolog[ií]a no est[aá] acreditada/i);
  });

  it('comparación válida no concluyente (`sin_cambio`): tampoco', () => {
    const ev = conCobertura(cmp(), 3, 3, [], 'sin_cambio', ['hardware_incompatible']);

    expect(bloque(ev)).toBeNull();
  });

  it('datos insuficientes con `sin_margen`: no dice que el motor «no detalló por qué»', () => {
    /* Este es el caso que la condición anterior rompía. Rust sí detalla el motivo
       (`sin_margen`), así que afirmar que no lo detalló era una afirmación falsa, y encima
       se hablaba de comparabilidad. */
    const ev = conCobertura(cmp(), 3, 0, [], 'datos_insuficientes', ['sin_margen']);
    const texto = pintarCon(ev);

    expect(bloque(ev)).toBeNull();
    expect(texto).not.toMatch(/no detall[oó] por qu[eé]/i);
    expect(texto).not.toMatch(/La metodolog[ií]a no est[aá] acreditada/i);
  });

  it('datos insuficientes con `sin_metricas_medibles`: tampoco', () => {
    const ev = conCobertura(cmp(), 3, 0, [], 'datos_insuficientes', ['sin_metricas_medibles']);

    expect(bloque(ev)).toBeNull();
    expect(pintarCon(ev)).not.toMatch(/no detall[oó] por qu[eé]/i);
  });

  it('veredicto válido (ganadora): el bloque no aparece', () => {
    const ev = conCobertura(cmp(), 3, 3, [], 'mejora');

    expect(bloque(ev)).toBeNull();
  });

  it('cobertura parcial de verdad (1 de 3 juzgadas, cambio sostenido): no es descriptiva', () => {
    /* El modelo de presentación degrada `mejora` con cobertura parcial a
       `cambio_parcial`, y `quienFavorece` queda a `null` — pero **no** es `solo_descriptiva`.
       Antes bastaba ese `null` para pintar el bloque. */
    const ev = conCobertura(cmp(), 3, 1, ['evaluacion_parcial'], 'mejora');
    const texto = pintarCon(ev);

    expect(bloque(ev)).toBeNull();
    // Lo que sí debe verse: el recuento real de cobertura.
    expect(texto).toMatch(/1 de 3/i);
  });

  it('cobertura parcial de 2 de 3: igual criterio', () => {
    const ev = conCobertura(cmp(), 3, 2, ['evaluacion_parcial'], 'mejora');

    expect(bloque(ev)).toBeNull();
    expect(pintarCon(ev)).toMatch(/2 de 3/i);
  });

  it('descriptiva con cobertura parcial: sí aparece, porque el estado lo es', () => {
    // El estado manda, no la cobertura: `solo_descriptiva` con 1 de 3 sigue siendo
    // descriptiva y sus motivos son comparabilidad.
    const ev = conCobertura(
      cmp(),
      3,
      1,
      ['evaluacion_parcial'],
      'solo_descriptiva',
      ['hardware_incompatible']
    );
    const texto = pintarCon(ev);

    expect(bloque(ev)).not.toBeNull();
    expect(texto).toMatch(/El hardware declarado no era el mismo/i);
    // Y el recuento de cobertura convive con el motivo.
    expect(texto).toMatch(/1 de 3/i);
  });

  it('cobertura nula con motivos de comparabilidad: se presenta como descriptiva', () => {
    const ev = conCobertura(cmp(), 3, 0, [], 'solo_descriptiva', [
      'compatibilidad_no_establecida',
    ]);

    expect(bloque(ev)).not.toBeNull();
    expect(pintarCon(ev)).toMatch(/La metodolog[ií]a no est[aá] acreditada/i);
  });
});
