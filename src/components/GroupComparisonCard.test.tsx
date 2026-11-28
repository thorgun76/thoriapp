import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import type { EvaluacionGlobal, GroupComparison } from '../lib/types';
import { GroupComparisonCard } from './GroupComparisonCard';

afterEach(cleanup);

function makeRow(over: Partial<GroupComparison> = {}): GroupComparison {
  return {
    version_metodologia: 1,
    metric: 'avg_fps',
    veredicto: 'mejora',
    referencia: { presentadas: 4, validas: 4 },
    candidata: { presentadas: 4, validas: 4 },
    mediana_referencia: 58,
    mediana_candidata: 70,
    change_percent: 20.7,
    variacion: {
      margen_practico_percent: 3,
      incertidumbre_bootstrap_percent: { bajo_percent: 18.2, alto_percent: 22.4 },
    },
    ...over,
  };
}

const percentiles: GroupComparison[] = [
  makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4 }),
  makeRow({ metric: 'fps01_percent_low', veredicto: 'no_concluyente', change_percent: 6 }),
];


/**
 * Evaluación global mínima. La tarjeta **no** la construye: la recibe ya decidida, igual
 * que en el IPC real. En las pruebas se rellena a mano para fijar el código de Rust.
 */
function evaluacion(over: Partial<EvaluacionGlobal> = {}): EvaluacionGlobal {
  return {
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
    ...over,
  };
}

describe('GroupComparisonCard', () => {
  it('muestra el estado global y el cambio por métrica', () => {
    render(
      <GroupComparisonCard
        rows={[makeRow(), makeRow({ metric: 'fps1_percent_low' })]}
        evaluacion={evaluacion()}
      />
    );
    // El titular del conjunto es el estado que decidió Rust, no la métrica que más subió.
    expect(screen.getByText(/Todas las métricas concluyentes mejoran/)).toBeTruthy();
    // El cambio y el intervalo son de cada métrica: aparecen en su fila.
    expect(screen.getAllByText(/20,7 %/).length).toBe(2);
    expect(screen.getAllByText(/18,2 % a 22,4 %/).length).toBe(2);
  });

  it('un resultado no concluyente se dice sin disfrazar', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            veredicto: 'no_concluyente',
            change_percent: 2.1,
            variacion: {
              margen_practico_percent: 3,
              incertidumbre_bootstrap_percent: { bajo_percent: -1.4, alto_percent: 5.6 },
            },
          }),
          // Segunda métrica: la tabla (y con ella el detalle por fila) solo se pinta así.
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente' }),
        ]}
        evaluacion={evaluacion({
          estado: 'no_concluyente',
          codigo: 'no_concluyente',
          favor: null,
          concluyentes_a_favor: [],
          evaluadas: ['avg_fps'],
        })}
      />
    );
    expect(screen.getByText(/No se ha demostrado un cambio/)).toBeTruthy();
    // Y se dice que **no** es equivalencia: es la distinción que la fase protege.
    expect(screen.getByText(/no significa que las dos configuraciones rindan igual/i)).toBeTruthy();
    // La redacción del veredicto vive en el frontend; Rust solo manda el código.
    // La frase completa de la métrica va en el `title` de su fila (la tabla solo se
    // pinta con más de una métrica).
    expect(screen.getByTitle(/el cambio medido es \+2,1 %/)).toBeTruthy();
  });

  it('enseña también los percentiles, no solo el promedio', () => {
    render(<GroupComparisonCard rows={[makeRow(), ...percentiles]} />);
    expect(screen.getByText('1 % de los peores frames')).toBeTruthy();
    expect(screen.getByText('0,1 % de los peores frames')).toBeTruthy();
  });

  it('con pocas grabaciones explica que no se puede separar el efecto del ruido', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            veredicto: 'datos_insuficientes',
            referencia: { presentadas: 2, validas: 2 },
            candidata: { presentadas: 2, validas: 2 },
            variacion: { margen_practico_percent: 3 },
          }),
        ]}
      />
    );
    expect(screen.getByText(/menos de 3 grabaciones/i)).toBeTruthy();
  });

  it('con grabaciones descartadas lo dice a la vista, no solo en el tooltip', () => {
    // GAMMA real: 3 candidatas presentadas, una con 1 % low no positivo → 2 válidas.
    //
    // La versión anterior de esta prueba leía `title` y pasaba: el texto existía, pero solo
    // como tooltip, así que en pantalla no se veía nada. Aquí se exige que el dato esté
    // **visible**, que es lo que se comprobó en CachyOS y no aparecía.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            veredicto: 'datos_insuficientes',
            referencia: { presentadas: 3, validas: 3 },
            candidata: {
              presentadas: 3,
              validas: 2,
              exclusiones: [{ motivo: 'no_positivo', cuantas: 1 }],
            },
            variacion: { margen_practico_percent: 3 },
          }),
          makeRow({ metric: 'fps1_percent_low' }),
        ]}
      />
    );
    // Texto en el documento y no dentro de un atributo.
    const visible = screen.getByText(/se descartó 1 de 3/i);
    expect(visible).toBeTruthy();
    expect(visible.getAttribute('title')).toBeNull();
    expect(screen.getByText(/no era un valor positivo/i)).toBeTruthy();
    // La referencia no tuvo descartes: no se inventa uno donde no lo hay.
    expect(screen.queryByText(/En la referencia se descart/i)).toBeNull();
  });

  it('GAMMA: el contrato real del motor produce el aviso visible del descarte', () => {
    // La fila de abajo no es una invención: es el JSON que devuelve el IPC para el 1 % low
    // de GAMMA (ref. 21-23 vs cand. 24-26), capturado del motor. Si el contrato cambia de
    // forma, esta prueba se rompe aquí y no en la pantalla.
    const gammaReal = {
      version_metodologia: 1,
      metric: 'fps1_percent_low',
      veredicto: 'datos_insuficientes',
      referencia: { presentadas: 3, validas: 3 },
      candidata: {
        presentadas: 3,
        validas: 2,
        exclusiones: [{ motivo: 'no_positivo', cuantas: 1 }],
      },
      mediana_referencia: 50,
      mediana_candidata: 50,
      change_percent: 0,
      variacion: { margen_practico_percent: 8 },
      comparabilidad: [
        { condicion: 'metodologia_de_calculo', estado: 'compatible' },
        { condicion: 'comando_de_lanzamiento', estado: 'compatible' },
        { condicion: 'hardware_declarado', estado: 'compatible' },
        { condicion: 'esquema_de_instantanea', estado: 'compatible' },
      ],
    } as unknown as GroupComparison;

    render(
      <GroupComparisonCard
        rows={[makeRow({ metric: 'avg_fps' }), gammaReal]}
        evaluacion={{
          version_metodologia: 1,
          estado: 'parcial',
          codigo: 'parcial',
          favor: null,
          concluyentes_a_favor: ['avg_fps'],
          concluyentes_en_contra: [],
          sin_datos_suficientes: [],
          no_comparables: [],
          evaluadas: ['avg_fps'],
          sin_peso_en_el_conjunto: ['fps01_percent_low'],
          comparabilidad: 'compatible',
          // Lo que el motor devuelve por métrica; el 1 % low es el que tiene el descarte.
          por_metrica: [
            { metrica: 'avg_fps', veredicto: 'mejora', descartadas: 0, exclusiones: [] },
            { metrica: 'fps1_percent_low', veredicto: 'datos_insuficientes', descartadas: 1, exclusiones: ['no_positivo'] },
            { metrica: 'fps01_percent_low', veredicto: 'no_concluyente', descartadas: 0, exclusiones: [] },
          ],
        }}
      />
    );

    // Los tres números del criterio de aceptación, a la vista.
    expect(screen.getByText(/se descartó 1 de 3/i)).toBeTruthy();
    expect(screen.getByText(/no era un valor positivo/i)).toBeTruthy();
    // Y el veredicto de la métrica sigue siendo el suyo.
    expect(screen.getAllByText(/Faltan grabaciones/i).length).toBeGreaterThan(0);
  });

  it('el cambio se escribe con coma decimal, como el resto de la app', () => {
    // Los percentiles son los que se pintan en la tabla (el promedio va aparte).
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ change_percent: 4.25 }),
          makeRow({ metric: 'fps1_percent_low', mediana_referencia: 58.5, mediana_candidata: 61 }),
        ]}
      />
    );
    expect(screen.getByText('58,5')).toBeTruthy();
    // Aparece en el titular (+4,3 %) y en la fila de la tabla: basta con que esté.
    expect(screen.getAllByText('+4,3 %').length).toBeGreaterThan(0);
  });

  it('la ausencia se muestra como huella, nunca como cero', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            veredicto: 'datos_insuficientes',
            mediana_referencia: null,
            mediana_candidata: null,
            change_percent: null,
            variacion: { margen_practico_percent: 3 },
          }),
          makeRow({ metric: 'fps1_percent_low', change_percent: null }),
        ]}
      />
    );
    // Ningún «0,0 %» ni «0,0» inventado por la tarjeta.
    expect(screen.queryByText('0,0 %')).toBeNull();
    expect(screen.getAllByText('—').length).toBeGreaterThan(0);
    // Sin intervalo calculado no se pinta una línea de intervalo vacía.
    expect(screen.queryByText(/Intervalo del 95 %/)).toBeNull();
  });

  it('el intervalo se presenta como condicionado, no como prueba de reproducibilidad', () => {
    render(<GroupComparisonCard rows={[makeRow()]} evaluacion={evaluacion()} />);
    expect(screen.getByText(/no demuestra que el resultado se repita/i)).toBeTruthy();
  });

  // --- 5.4.2.D: el conjunto lo decide Rust y aquí solo se pinta el código ---

  it('sin evaluación no pinta ningún veredicto de conjunto', () => {
    render(<GroupComparisonCard rows={[makeRow()]} />);
    // Sin evaluación, la tarjeta no inventa un titular: enseñar «mejora en FPS medios»
    // como si fuera el conjunto es justo lo que 5.4.2.D retira.
    expect(screen.queryByText(/Todas las métricas/)).toBeNull();
    expect(screen.queryByText(/No hay ganadora/)).toBeNull();
  });

  it('un resultado mixto no corona a nadie y conserva las pérdidas', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow(),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'empeora', change_percent: -12 }),
        ]}
        evaluacion={evaluacion({
          estado: 'mixto',
          codigo: 'mixto',
          favor: null,
          concluyentes_a_favor: ['avg_fps'],
          concluyentes_en_contra: ['fps1_percent_low'],
        })}
      />
    );
    expect(screen.getByText(/Unas métricas mejoran y otras empeoran/)).toBeTruthy();
    expect(screen.getByText(/No hay ganadora/)).toBeTruthy();
    // La pérdida observada se conserva: es el dato accionable del caso mixto.
    expect(screen.getByText(/Empeoran: 1 % de los peores frames/)).toBeTruthy();
  });

  it('un resultado parcial dice qué quedó fuera y por qué', () => {
    render(
      <GroupComparisonCard
        rows={[makeRow()]}
        evaluacion={evaluacion({
          estado: 'parcial',
          codigo: 'parcial',
          favor: null,
          sin_datos_suficientes: ['fps1_percent_low'],
        })}
      />
    );
    expect(screen.getByText(/Se pudo concluir solo en parte/)).toBeTruthy();
    expect(screen.getByText(/Sin datos suficientes: 1 % de los peores frames/)).toBeTruthy();
  });

  it('comparabilidad desconocida se dice como falta de información', () => {
    render(
      <GroupComparisonCard
        rows={[makeRow()]}
        evaluacion={evaluacion({ estado: 'parcial', comparabilidad: 'desconocido' })}
      />
    );
    expect(screen.getByText(/falta información, no es que coincidan/i)).toBeTruthy();
  });

  it('datos insuficientes del conjunto se distingue de «no concluyente»', () => {
    render(
      <GroupComparisonCard
        rows={[makeRow({ veredicto: 'datos_insuficientes' })]}
        evaluacion={evaluacion({
          estado: 'datos_insuficientes',
          codigo: 'datos_insuficientes',
          favor: null,
          concluyentes_a_favor: [],
          evaluadas: [],
        })}
      />
    );
    expect(screen.getByText(/Faltan grabaciones para concluir/)).toBeTruthy();
    expect(screen.queryByText(/No se ha demostrado un cambio/)).toBeNull();
  });

  it('sin filas no pinta nada', () => {
    const { container } = render(<GroupComparisonCard rows={[]} />);
    expect(container.innerHTML).toBe('');
  });
});


/**
 * 5.4.2.E: los cuatro conceptos de variación son distintos y deben verse por separado.
 * Fundirlos en una sola cifra haría creer que el intervalo ya incluye el ruido del juego.
 */
describe('GroupComparisonCard · conceptos de variación', () => {
  it('presenta margen, ruido intragrabación, variación entre grabaciones e intervalo', () => {
    const fila = makeRow({
      variacion: {
        margen_practico_percent: 5,
        ruido_intragrabacion_referencia_percent: 2.5,
        ruido_intragrabacion_candidata_percent: 4,
        variabilidad_entre_grabaciones_percent: {
          referencia_percent: 1.5,
          candidata_percent: 3.5,
        },
        incertidumbre_bootstrap_percent: { bajo_percent: 1, alto_percent: 9 },
      },
    });
    // La tabla se pinta con dos métricas o más: se acompaña de una segunda fila.
    render(<GroupComparisonCard rows={[fila, makeRow({ metric: 'fps1_percent_low' })]} />);

    // Dos filas pintan las mismas etiquetas: se mira la primera.
    expect(screen.getAllByText('Margen exigido:').length).toBe(2);
    expect(screen.getByText('5,0 %')).toBeTruthy();
    expect(screen.getAllByText('Ruido en una misma grabación:').length).toBe(2);
    // El lado peor (4), no el más halagüeño (2,5).
    expect(screen.getByText('4,0 %')).toBeTruthy();
    expect(screen.getAllByText('Variación entre grabaciones:').length).toBe(2);
    expect(screen.getByText('1,5 % / 3,5 %')).toBeTruthy();
  });

  it('sin dato no inventa un cero en ninguno de los cuatro', () => {
    const fila = makeRow({
      variacion: {
        margen_practico_percent: 3,
        ruido_intragrabacion_referencia_percent: null,
        ruido_intragrabacion_candidata_percent: null,
        variabilidad_entre_grabaciones_percent: null,
        incertidumbre_bootstrap_percent: null,
      },
    });
    render(<GroupComparisonCard rows={[fila, makeRow({ metric: 'fps1_percent_low' })]} />);
    // Los tres conceptos que son mediciones quedan ausentes y se dicen con «—»; el
    // margen es una decisión configurada y por eso siempre tiene valor. Ninguno se
    // convierte en un «0 %» inventado.
    expect(screen.getAllByText('3,0 %').length).toBeGreaterThanOrEqual(1);
    expect(screen.queryByText(/^0,0 %$/)).toBeNull();
    expect(screen.getAllByText('—').length).toBeGreaterThanOrEqual(3);
  });
});


/**
 * 5.4.2.E: el 0,1 % low conserva su valor descriptivo, pero no decide el conjunto.
 * La tarjeta debe decirlo en vez de dejar creer que su resultado pesó.
 */
describe('GroupComparisonCard · el 0,1 % low no decide', () => {
  it('explica que la métrica se muestra pero no decide el conjunto', () => {
    render(
      <GroupComparisonCard
        rows={percentiles}
        evaluacion={evaluacion({
          estado: 'no_concluyente',
          codigo: 'no_concluyente',
          favor: null,
          concluyentes_a_favor: [],
          concluyentes_en_contra: [],
          evaluadas: [],
          sin_peso_en_el_conjunto: ['fps01_percent_low'],
        })}
      />
    );
    expect(screen.getByText(/todavía no decide el conjunto/i)).toBeTruthy();
  });

  it('sin métricas sin peso no añade el aviso', () => {
    render(<GroupComparisonCard rows={percentiles} evaluacion={evaluacion()} />);
    expect(screen.queryByText(/todavía no decide el conjunto/i)).toBeNull();
  });
});
