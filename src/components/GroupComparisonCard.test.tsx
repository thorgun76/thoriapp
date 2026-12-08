import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { EvaluacionGlobal, GroupComparison } from '../lib/types';
import { GroupComparisonCard } from './GroupComparisonCard';

afterEach(cleanup);

/**
 * [6.4.D] Abre el desplegable de cifras de **una** métrica.
 *
 * La tabla de seis columnas pasó a una cuadrícula de cinco con los datos estadísticos
 * plegados por métrica. La información sigue ahí y sigue siendo la misma; solo hay que
 * pedirla. Abrir antes de leer no debilita ninguna comprobación: los casos que usaban
 * este helper siguen afirmando exactamente los mismos valores.
 */
function desplegar(indice = 0): void {
  // Se vuelve a consultar en cada llamada: tras el primer clic React re-renderiza y el
  // nodo del segundo botón ya no es el que estaba en el DOM.
  fireEvent.click(
    screen.getAllByRole('button', { name: /Ver detalle del criterio/i })[indice]
  );
}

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
    // [6.4.D · F02] El intervalo del 95 % se ve **sin desplegar nada**, en las dos filas:
    // es lo que permite juzgar si una diferencia es sostenible.
    expect(screen.getAllByText('18,2 a 22,4 %').length).toBe(2);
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
    // [6.4.D] La etiqueta principal es el nombre breve; el significado completo vive en
    // el detalle de la métrica.
    expect(screen.getByText('1 % low')).toBeTruthy();
    expect(screen.getByText('0,1 % low')).toBeTruthy();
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
    expect(screen.getByText(/Empeoran: 1 % low/)).toBeTruthy();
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
    expect(screen.getByText(/Sin datos suficientes: 1 % low/)).toBeTruthy();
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

    // Los tres conceptos especializados viven en el desplegable de su métrica.
    desplegar(0);
    expect(screen.getByText('Margen exigido')).toBeTruthy();
    expect(screen.getByText('5,0 %')).toBeTruthy();
    expect(screen.getByText('Ruido en una misma grabación')).toBeTruthy();
    // El lado peor (4), no el más halagüeño (2,5).
    expect(screen.getByText('4,0 %')).toBeTruthy();
    expect(screen.getByText('Variación entre grabaciones')).toBeTruthy();
    expect(screen.getByText('1,5 % / 3,5 %')).toBeTruthy();
    // [6.4.D · F02] El intervalo sigue siendo de la métrica y se ve **en su fila**, junto al
    // cambio, sin necesidad de desplegar. No se ha perdido por el camino.
    expect(screen.getByTestId('intervalo-avg_fps').textContent).toBe('1,0 a 9,0 %');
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
    desplegar(0);
    expect(screen.getAllByText('3,0 %').length).toBeGreaterThanOrEqual(1);
    expect(screen.queryByText(/^0,0 %$/)).toBeNull();
    // Intervalo, ruido y variación entre grabaciones: los tres sin dato.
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

/**
 * C.1.C (H3) — La tarjeta **no** decide: presenta los códigos que manda Rust.
 *
 * Rust neutraliza el veredicto de una métrica cuando el hardware no está acreditado
 * (`stats::veredicto_publicable`), y el agregador deja las listas decisorias vacías. Estas
 * pruebas acreditan que la interfaz **respetan** ese resultado en vez de recomponerlo a
 * partir de las magnitudes: si la tarjeta dedujera «mejora» de un `+20 %`, el gate de Rust
 * no serviría de nada.
 */
describe('GroupComparisonCard · H3 (hardware no acreditado)', () => {
  it('c1c_h3_un_veredicto_neutralizado_no_se_reconstruye_desde_la_magnitud', () => {
    // La magnitud es +20,7 % (lo que antes decía «Mejora»), pero Rust manda
    // `no_concluyente`. La tarjeta debe decir «No concluyente», no «Mejora».
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7 }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4 }),
        ]}
        evaluacion={evaluacion({
          estado: 'no_concluyente',
          codigo: 'no_concluyente',
          favor: null,
          concluyentes_a_favor: [],
          concluyentes_en_contra: [],
          comparabilidad: 'incompatible',
        })}
      />
    );

    // La cifra se conserva: es descriptiva.
    expect(screen.getAllByText(/20,7 %/).length).toBeGreaterThan(0);
    // Y no hay texto de mejora en la fila.
    expect(screen.queryByTitle(/Mejora en FPS promedio/i)).toBeNull();
  });

  it('c1c_h3_con_hardware_compatible_se_conserva_la_presentacion_anterior', () => {
    // Mismo +20,7 %, pero Rust **sí** concluye mejora: se presenta como antes.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'mejora', change_percent: 20.7 }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'mejora', change_percent: 12 }),
        ]}
        evaluacion={evaluacion({ comparabilidad: 'compatible' })}
      />
    );

    expect(screen.getAllByText(/20,7 %/).length).toBeGreaterThan(0);
    // El veredicto de la fila viaja en el `title` accesible; el código de Rust elige color
    // y palabra, y aquí se comprueba que la decisión «mejora» sigue publicándose.
    expect(screen.getByTitle(/Mejora en FPS promedio/i)).toBeTruthy();
  });

  it('c1c_h3_datos_insuficientes_conserva_su_significado', () => {
    // «Sin datos» no es «sin comparabilidad»: el texto habla de grabaciones que faltan.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            veredicto: 'datos_insuficientes',
            change_percent: null,
            referencia: { presentadas: 1, validas: 1 },
            candidata: { presentadas: 1, validas: 1 },
          }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4 }),
        ]}
        evaluacion={evaluacion({
          estado: 'no_concluyente',
          codigo: 'no_concluyente',
          favor: null,
          concluyentes_a_favor: [],
          comparabilidad: 'incompatible',
        })}
      />
    );

    // El significado de «faltan datos» se conserva y es distinto del de «sin
    // comparabilidad»: habla de grabaciones que no hay, no de un hardware no acreditado.
    expect(screen.getByText(/menos de 3 grabaciones/i)).toBeTruthy();
  });
});

/**
 * C.1.C (H3) — La explicación de un resultado neutralizado dice **por qué**.
 *
 * `veredicto_publicable` convierte en `no_concluyente` una mejora o un empeoramiento que sí
 * eran claros, cuando el hardware declarado no acredita que las dos pruebas se midieran en
 * lo mismo. El veredicto es el mismo que el de un cambio que no supera el margen, así que
 * una explicación que hable del margen —o que recomiende repetir la prueba para separar el
 * ruido— describe un motivo que no es el que hubo: por más grabaciones que se añadan, el
 * hardware seguirá sin acreditarse.
 */
describe('GroupComparisonCard · H3 explica el motivo real', () => {
  /** Condiciones de una métrica con el hardware en el estado pedido. */
  function conHardware(estado: 'compatible' | 'incompatible' | 'desconocido'): GroupComparison['comparabilidad'] {
    return [
      { condicion: 'metodologia_de_calculo', estado: 'compatible' },
      { condicion: 'comando_de_lanzamiento', estado: 'compatible' },
      { condicion: 'hardware_declarado', estado },
      { condicion: 'esquema_de_instantanea', estado: 'compatible' },
    ];
  }

  /** Global neutralizado por H3: sin ganadora y sin listas decisorias. */
  function globalNeutralizado(comparabilidad: 'incompatible' | 'desconocido'): EvaluacionGlobal {
    return evaluacion({
      estado: 'no_concluyente',
      codigo: 'no_concluyente',
      favor: null,
      concluyentes_a_favor: [],
      concluyentes_en_contra: [],
      comparabilidad,
    });
  }

  it('c1c_h3_incompatible_con_diferencia_positiva_no_corona_ni_recomienda', () => {
    // +20,7 % es la magnitud que antes decía «Mejora». Con hardware incompatible se
    // presenta como observación: sin ganadora y sin atribuir el resultado al margen.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7, comparabilidad: conHardware('incompatible') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('incompatible') }),
        ]}
        evaluacion={globalNeutralizado('incompatible')}
      />
    );

    // La cifra se conserva: es una observación, no se borra.
    expect(screen.getAllByText(/20,7 %/).length).toBeGreaterThan(0);
    // El motivo es el hardware declarado…
    expect(screen.getAllByTitle(/hardware declarado es diferente/i).length).toBeGreaterThan(0);
    // …y **no** el margen ni una recomendación de repetir.
    expect(screen.queryByTitle(/no supera el margen/i)).toBeNull();
    expect(screen.queryByTitle(/Repite la prueba/i)).toBeNull();
    // Ni ganadora ni recomendación interpretativa.
    expect(screen.queryByText(/Conviene la candidata/i)).toBeNull();
    expect(screen.queryByText(/Conviene la referencia/i)).toBeNull();
  });

  it('c1c_h3_incompatible_con_diferencia_negativa_tampoco_recomienda_revertir', () => {
    // −18 % es una pérdida clara. Neutralizada por hardware, no se convierte en
    // «empeora» ni en consejo de volver atrás.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: -18, comparabilidad: conHardware('incompatible') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: -5, comparabilidad: conHardware('incompatible') }),
        ]}
        evaluacion={globalNeutralizado('incompatible')}
      />
    );

    expect(screen.getAllByText(/-18,0 %/).length).toBeGreaterThan(0);
    expect(screen.getAllByTitle(/hardware declarado es diferente/i).length).toBeGreaterThan(0);
    expect(screen.queryByTitle(/Empeora en/i)).toBeNull();
    expect(screen.queryByTitle(/no supera el margen/i)).toBeNull();
    expect(screen.queryByText(/Conviene la referencia/i)).toBeNull();
  });

  it('c1c_h3_desconocido_no_afirma_que_los_equipos_sean_iguales_ni_distintos', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7, comparabilidad: conHardware('desconocido') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('desconocido') }),
        ]}
        evaluacion={globalNeutralizado('desconocido')}
      />
    );

    // Dice que falta información para acreditar; no dice que fueran distintos.
    expect(screen.getAllByTitle(/no hay información suficiente para acreditar/i).length).toBeGreaterThan(0);
    expect(screen.queryByTitle(/hardware declarado es diferente/i)).toBeNull();
    // No se atribuye al ruido ni al margen.
    expect(screen.queryByTitle(/no supera el margen/i)).toBeNull();
    expect(screen.queryByTitle(/efecto del ruido/i)).toBeNull();
  });

  it('c1c_h3_los_dos_motivos_de_hardware_no_se_confunden', () => {
    const incompatible = render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7, comparabilidad: conHardware('incompatible') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('incompatible') }),
        ]}
        evaluacion={globalNeutralizado('incompatible')}
      />
    );
    const textoIncompatible = incompatible.container.textContent ?? '';
    incompatible.unmount();

    const desconocido = render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7, comparabilidad: conHardware('desconocido') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('desconocido') }),
        ]}
        evaluacion={globalNeutralizado('desconocido')}
      />
    );
    const textoDesconocido = desconocido.container.textContent ?? '';

    // Cada uno explica lo suyo y solo lo suyo.
    expect(textoIncompatible).toMatch(/hardware declarado es diferente/i);
    expect(textoIncompatible).not.toMatch(/no hay información suficiente para acreditar/i);
    expect(textoDesconocido).toMatch(/no hay información suficiente para acreditar/i);
    expect(textoDesconocido).not.toMatch(/hardware declarado es diferente/i);
  });

  it('c1c_h3_compatible_conserva_la_explicacion_estadistica', () => {
    // Sin causa de hardware, el margen **sí** es el motivo legítimo y el texto de siempre
    // se conserva tal cual.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 2.1, comparabilidad: conHardware('compatible') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 1, comparabilidad: conHardware('compatible') }),
        ]}
        evaluacion={evaluacion({ estado: 'no_concluyente', codigo: 'no_concluyente', favor: null, concluyentes_a_favor: [], comparabilidad: 'compatible' })}
      />
    );

    expect(screen.getAllByTitle(/no supera el margen/i).length).toBeGreaterThan(0);
    expect(screen.queryByTitle(/hardware declarado es diferente/i)).toBeNull();
  });

  it('c1c_h3_una_condicion_ajena_no_se_presenta_como_hardware', () => {
    // El comando de lanzamiento es incompatible, pero el **hardware** es compatible. El
    // resultado no se concluye por otra razón, y la explicación no puede culpar al
    // hardware: deducirlo de la comparabilidad global sería exactamente ese error.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            veredicto: 'no_concluyente',
            change_percent: 20.7,
            comparabilidad: [
              { condicion: 'metodologia_de_calculo', estado: 'compatible' },
              { condicion: 'comando_de_lanzamiento', estado: 'incompatible' },
              { condicion: 'hardware_declarado', estado: 'compatible' },
              { condicion: 'esquema_de_instantanea', estado: 'compatible' },
            ],
          }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('compatible') }),
        ]}
        evaluacion={evaluacion({ estado: 'no_concluyente', codigo: 'no_concluyente', favor: null, concluyentes_a_favor: [], comparabilidad: 'incompatible' })}
      />
    );

    expect(screen.queryByTitle(/hardware declarado es diferente/i)).toBeNull();
    expect(screen.queryByTitle(/no hay información suficiente para acreditar/i)).toBeNull();
  });

  it('c1c_h3_el_resumen_global_no_atribuye_al_margen_un_resultado_de_hardware', () => {
    const { container } = render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7, comparabilidad: conHardware('incompatible') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('incompatible') }),
        ]}
        evaluacion={globalNeutralizado('incompatible')}
      />
    );
    const texto = container.textContent ?? '';

    // El resumen nombra el hardware y no afirma que el cambio no superara el margen.
    expect(texto).toMatch(/hardware declarado es diferente/i);
    expect(texto).not.toMatch(/El cambio no supera el margen práctico/i);
  });

  it('c1c_h3_el_resumen_global_conserva_la_magnitud_y_el_intervalo', () => {
    const { container } = render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 20.7, comparabilidad: conHardware('desconocido') }),
          makeRow({ metric: 'fps1_percent_low', veredicto: 'no_concluyente', change_percent: 4, comparabilidad: conHardware('desconocido') }),
        ]}
        evaluacion={globalNeutralizado('desconocido')}
      />
    );
    // [6.4.D · F02] El intervalo se ve directamente, sin desplegar nada.
    const texto = container.textContent ?? '';

    // Cifras, intervalo y recuentos se conservan: son observaciones, no conclusiones.
    expect(texto).toMatch(/20,7 %/);
    expect(texto).toMatch(/18,2 a 22,4 %/);
    expect(texto).toMatch(/58,0/);
    expect(texto).toMatch(/70,0/);
  });
});

/**
 * [C.1.D.2 · F1] El contador de grabaciones describe **lo seleccionado**, no la métrica
 * más restrictiva.
 *
 * `runs` tomaba `Math.min(validas)` de una sola métrica. `validas` cuenta las grabaciones
 * que entraron **en esa métrica**: puede ser menor que lo elegido (una grabación sin 0,1 %
 * low sigue siendo una grabación) y puede cambiar de una métrica a otra. El texto acababa
 * afirmando «1 grabación por lado» con dos candidatas marcadas.
 *
 * Lo que se afirma aquí es solo la presentación: `presentadas` es lo que Rust dice que el
 * usuario eligió y es estable entre métricas. Los cálculos no cambian.
 */
describe('F1 · recuento de grabaciones por lado', () => {
  it('1 referencia y 2 candidatas: dice 1 y 2, no el mínimo de validas', () => {
    // La métrica tiene menos válidas que presentadas: el contador no debe encogerse.
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            referencia: { presentadas: 1, validas: 1 },
            candidata: { presentadas: 2, validas: 1 },
          }),
        ]}
      />
    );
    expect(
      screen.getByText(/1 grabación de referencia y 2 candidatas/i)
    ).toBeTruthy();
  });

  it('2 referencias y 1 candidata: el orden de los lados se respeta', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            referencia: { presentadas: 2, validas: 1 },
            candidata: { presentadas: 1, validas: 1 },
          }),
        ]}
      />
    );
    expect(
      screen.getByText(/2 grabaciones de referencia y 1 candidata/i)
    ).toBeTruthy();
  });

  it('grupos simétricos: plural en los dos lados', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            referencia: { presentadas: 3, validas: 3 },
            candidata: { presentadas: 3, validas: 3 },
          }),
        ]}
      />
    );
    expect(
      screen.getByText(/3 grabaciones de referencia y 3 candidatas/i)
    ).toBeTruthy();
  });

  it('singular y plural en los dos lados a la vez', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            referencia: { presentadas: 1, validas: 1 },
            candidata: { presentadas: 1, validas: 1 },
          }),
        ]}
      />
    );
    expect(
      screen.getByText(/1 grabación de referencia y 1 candidata/i)
    ).toBeTruthy();
  });

  it('no se inventa el recuento si las métricas discrepan: manda `presentadas`', () => {
    // Escenario real: una métrica pierde una grabación por falta de dato. Lo elegido no
    // cambia, así que el texto tampoco.
    const conHueco = makeRow({
      metric: 'fps01_percent_low',
      referencia: { presentadas: 1, validas: 1 },
      candidata: { presentadas: 2, validas: 0 },
    });
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            referencia: { presentadas: 1, validas: 1 },
            candidata: { presentadas: 2, validas: 2 },
          }),
          conHueco,
        ]}
      />
    );
    expect(
      screen.getByText(/1 grabación de referencia y 2 candidatas/i)
    ).toBeTruthy();
    // Y no se cuela el recuento de la métrica restrictiva.
    expect(screen.queryByText(/0 candidatas|1 candidata\b/i)).toBeNull();
  });
});

/* ═══════════ F5.B · los encabezados de grupo nombran grupos, no momentos ═══════════ */

/*
 * Las dos columnas comparadas son **grupos** (varias pruebas por lado). «Antes» y
 * «Después» describían una cronología que no tiene por qué cumplirse: el grupo de
 * referencia es la configuración de partida, no la más antigua. Estos casos fijan la
 * orientación (referencia primero, candidata después) y que las palabras «Antes» y
 * «Después» no aparecen en los encabezados visibles.
 */
describe('GroupComparisonCard · F5.B encabezados de grupo', () => {
  /**
   * [6.4.D] Las celdas de cabecera, en orden, para comprobar también la orientación.
   *
   * La tabla de seis columnas se sustituyó por una cuadrícula de cinco: el marcado cambió,
   * la garantía que estos casos protegen —qué nombres se ven y en qué orden— no. Se
   * localiza la cabecera por su clase de cuadrícula en lugar de por `<table>`, que ya no
   * existe, y se recogen sus hijos directos, que son las celdas en el orden visual.
   */
  function cabeceras(): string[] {
    const cabecera = document.querySelector('[data-testid="cabecera-grupo"]');
    expect(cabecera).not.toBeNull();
    return Array.from(cabecera!.children).map((th) => (th.textContent ?? '').trim());
  }

  it('sin etiquetas del llamador, los encabezados dicen «Grupo de referencia» y «Grupo candidato»', () => {
    render(<GroupComparisonCard rows={percentiles} evaluacion={evaluacion()} />);
    const th = cabeceras();

    expect(th).toContain('Grupo de referencia');
    expect(th).toContain('Grupo candidato');
    // El defecto: los encabezados decían «Antes» y «Después».
    expect(th).not.toContain('Antes');
    expect(th).not.toContain('Después');
  });

  it('orientación correcta: la referencia va antes que la candidata', () => {
    render(<GroupComparisonCard rows={percentiles} evaluacion={evaluacion()} />);
    const th = cabeceras();

    // No basta con que aparezcan las dos: el orden de las columnas es la orientación.
    expect(th.indexOf('Grupo de referencia')).toBeLessThan(th.indexOf('Grupo candidato'));
    // Y la referencia es la primera columna de datos, después de «Métrica».
    expect(th.indexOf('Métrica')).toBeLessThan(th.indexOf('Grupo de referencia'));
  });

  it('las etiquetas explícitas del llamador se respetan tal cual', () => {
    render(
      <GroupComparisonCard
        rows={percentiles}
        evaluacion={evaluacion()}
        etiquetas={{ antes: 'Perfil A', despues: 'Perfil B' }}
      />
    );
    const th = cabeceras();

    expect(th).toContain('Perfil A');
    expect(th).toContain('Perfil B');
    // El valor por defecto no se cuela cuando el llamador ya nombra los lados.
    expect(th).not.toContain('Grupo de referencia');
    expect(th).not.toContain('Antes');
  });

  it('los dos flujos reales (BenchmarksView y PruebasJuego) no pasan etiquetas: usan el defecto nuevo', () => {
    // Los dos llamadores del producto renderizan sin `etiquetas`, así que el texto que ve
    // el usuario en ambos es el del valor por defecto. Se comprueba sobre el componente
    // tal como lo invocan, que es lo que hace que este caso cubra los dos flujos.
    render(<GroupComparisonCard rows={percentiles} evaluacion={evaluacion()} />);
    const th = cabeceras();

    expect(th).not.toContain('Antes');
    expect(th).not.toContain('Después');
    expect(th).toContain('Grupo de referencia');
  });
});

/**
 * [6.4.D · F02] El intervalo del 95 % no puede estar a un clic.
 *
 * La primera implementación lo escondió en el desplegable de la métrica aunque estuviera
 * calculado. Sin intervalo, un «+32,3 %» en el 0,1 % low parece una mejora; con él se ve si
 * el rango deja el cero dentro. Estas pruebas fijan que siga visible y pegado a su métrica.
 */
describe('GroupComparisonCard · F02 el intervalo se ve sin desplegar', () => {
  it('muestra el intervalo de cada métrica sin abrir el detalle del criterio', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow(),
          makeRow({
            metric: 'fps1_percent_low',
            variacion: {
              margen_practico_percent: 3,
              incertidumbre_bootstrap_percent: { bajo_percent: -4, alto_percent: 12 },
            },
          }),
        ]}
      />
    );
    // Ni un solo desplegable abierto, y los dos intervalos ya están.
    expect(screen.getByTestId('intervalo-avg_fps').textContent).toBe('18,2 a 22,4 %');
    expect(screen.getByTestId('intervalo-fps1_percent_low').textContent).toBe('-4,0 a 12,0 %');
  });

  it('el intervalo no se repite dentro del detalle del criterio', () => {
    render(<GroupComparisonCard rows={[makeRow(), makeRow({ metric: 'fps1_percent_low' })]} />);
    desplegar(0);
    const detalle = document
      .querySelector('[data-testid="motivo-avg_fps"]')
      ?.closest('[id]') as HTMLElement | null;
    expect(detalle).toBeTruthy();
    // El intervalo vive en la tabla; el detalle se queda con margen, ruido y variación.
    expect(detalle?.textContent ?? '').not.toMatch(/18,2 a 22,4 %/);
    expect(detalle?.textContent ?? '').toMatch(/Margen exigido/);
  });

  it('sin intervalo calculado se dice con «—», no se inventa un cero', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            variacion: { margen_practico_percent: 3, incertidumbre_bootstrap_percent: null },
          }),
          makeRow({ metric: 'fps1_percent_low' }),
        ]}
      />
    );
    expect(screen.getByTestId('intervalo-avg_fps').textContent).toBe('—');
  });
});

/**
 * [6.4.D · acabado] La jerarquía cambia; lo que se puede concluir, no.
 *
 * Las cifras ganan protagonismo, pero el intervalo del 95 %, los descartes y el veredicto
 * por métrica siguen donde estaban, y una diferencia sin evidencia sigue siendo neutra.
 */
describe('[6.4.D · acabado] coherencia tras la jerarquía', () => {
  it('usa los nombres breves como etiqueta principal', () => {
    render(
      <GroupComparisonCard
        rows={[makeRow({ metric: 'fps1_percent_low' }), makeRow({ metric: 'fps01_percent_low' })]}
      />
    );
    expect(screen.getByText('1 % low')).toBeTruthy();
    expect(screen.getByText('0,1 % low')).toBeTruthy();
    // El significado completo sigue disponible en el detalle.
    desplegar(0);
    expect(screen.getByText(/1 % de los peores frames/i)).toBeTruthy();
  });

  it('conserva el intervalo del 95 % junto a su métrica', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({
            variacion: {
              margen_practico_percent: 3,
              incertidumbre_bootstrap_percent: { bajo_percent: 18.2, alto_percent: 22.4 },
            },
          }),
          makeRow({ metric: 'fps1_percent_low' }),
        ]}
      />
    );
    expect(screen.getByTestId('intervalo-avg_fps').textContent).toBe('18,2 a 22,4 %');
  });

  it('una diferencia no concluyente no se colorea por su signo', () => {
    render(
      <GroupComparisonCard
        rows={[
          makeRow({ veredicto: 'no_concluyente', change_percent: 32.3 }),
          makeRow({ metric: 'fps1_percent_low' }),
        ]}
      />
    );
    // La cifra alta no convierte la fila en una mejora: el chip sigue diciendo lo que dijo
    // el motor, y no hay verde ni rojo de rendimiento en la tabla.
    expect(screen.getAllByText(/No concluyente/i).length).toBeGreaterThanOrEqual(1);
    const tabla = screen.getByTestId('cabecera-grupo').parentElement!;
    expect(tabla.querySelector('.text-emerald-400, .text-green-400, .text-red-400')).toBeNull();
  });
});
