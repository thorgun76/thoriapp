import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { DetalleGrabacion } from './DetalleGrabacion';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';

/**
 * Pruebas del detalle individual de una grabación (C.1.D.3).
 *
 * Lo que se acredita aquí es **presentación y contrato**: que se enseña lo que consta, que
 * lo que falta se dice como «no consta» en vez de rellenarse con un cero o una invención, y
 * que no se calcula ni se clasifica nada por el camino.
 *
 * Las pruebas de navegación e independencia —las tres superficies, la conservación de la
 * selección, el modo registrado de `InstantaneaCard`— viven en las pruebas de cada superficie,
 * porque necesitan su estado. Aquí no se simula ninguna vista.
 */

afterEach(cleanup);

/** Grabación mínima válida. Cada prueba la ajusta con `{...base(), ...}`. */
function base(): Benchmark {
  return {
    id: 'bench_1',
    profile_id: 'Perfil A',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-01T10:00:00',
    duration_seconds: 60,
    avg_fps: 60,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 40,
    max_fps: 120,
    min_fps: 30,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 20,
    total_frames: 600,
    notes: null,
    launch_command: 'mangohud %command%',
    number: 3,
  };
}

function renderDetalle(
  bench: Benchmark,
  props: Partial<React.ComponentProps<typeof DetalleGrabacion>> = {}
) {
  const r = render(
    <DetalleGrabacion bench={bench} onVolver={() => {}} {...props} />
  );
  // [6.4.D · F01] Las secciones especializadas de la ficha pasaron a ser plegables: antes
  // siete bloques siempre abiertos empujaban fuera de la primera pantalla lo que se consulta
  // de verdad. El contenido sigue ahí íntegro; hay que desplegarlo. Se abre aquí, una sola
  // vez, en lugar de repetirlo en cada caso que lo inspecciona.
  //
  // Que las aserciones sigan leyendo `detalle-trazabilidad`, `detalle-muestras` o
  // `detalle-notas` es deliberado: acreditan que **no se ha perdido ningún campo** al
  // plegar. Lo que cambia es que hay que abrir el bloque para verlo.
  abrirTodosLosBloques();
  return r;
}

/**
 * Despliega todos los bloques plegados que sigan cerrados.
 *
 * Se busca por el nombre que anuncia el botón (`aria-expanded`), no por una clase CSS: si un
 * rótulo cambiara, el caso fallaría aquí y no en una comprobación de estilos. Se re-consulta
 * el DOM en cada vuelta porque desplegar un bloque monta contenido nuevo.
 */
function abrirTodosLosBloques(): void {
  for (let vuelta = 0; vuelta < 10; vuelta++) {
    const cerrado = screen
      .queryAllByRole('button')
      .find((b) => b.getAttribute('aria-expanded') === 'false');
    if (!cerrado) return;
    fireEvent.click(cerrado);
  }
}

/** Texto completo renderizado, para aserciones negativas (nada de clasificaciones). */
function texto(): string {
  return document.body.textContent ?? '';
}

const identidadAcreditada: IdentidadParaFicha = {
  pertenencia: 'acreditada',
  se_muestra: true,
  comparable: true,
  aviso: '',
  explicacion: '',
};

describe('DetalleGrabacion · información general', () => {
  it('muestra el número, el juego, la fecha de la grabación y la duración medida', () => {
    renderDetalle({ ...base(), duracion_medida: 60, metodologia_calculo: 'v2' });

    expect(screen.getByText('Prueba 3')).toBeTruthy();
    expect(screen.getByText('Palworld')).toBeTruthy();
    expect(screen.getByTestId('detalle-fecha').textContent).toContain('2026');
    expect(screen.getByTestId('detalle-duracion').textContent).toContain('1 min');
  });

  it('una grabación sin número se llama «Prueba sin número», nunca «Prueba 0»', () => {
    renderDetalle({ ...base(), number: null });

    expect(screen.getByText('Prueba sin número')).toBeTruthy();
    expect(texto()).not.toMatch(/Prueba 0/);
  });

  it('duración desconocida se dice, no se pinta «0 s»', () => {
    // v2 sin eje temporal: `duration_seconds` vale 0 pero significa «no consta».
    renderDetalle({
      ...base(),
      duration_seconds: 0,
      duracion_medida: null,
      metodologia_calculo: 'v2',
    });

    expect(screen.getByTestId('detalle-duracion').textContent).toContain(
      'duración no registrada'
    );
    expect(screen.getByTestId('detalle-duracion').textContent).not.toMatch(/0:00|0 s/);
  });

  it('sin AppID registrado lo dice en vez de enseñar «0»', () => {
    renderDetalle({ ...base(), appid: 0 });
    expect(screen.getByText('sin AppID registrado')).toBeTruthy();
  });
});

describe('DetalleGrabacion · los cinco estados de identidad de Rust', () => {
  const casos: Array<[IdentidadParaFicha['pertenencia'], string]> = [
    ['acreditada', 'Acreditada'],
    ['por_nombre', 'Por nombre'],
    ['pendiente', 'Pendiente de confirmar'],
    ['desconocida', 'Desconocida'],
    ['contradictoria', 'Contradictoria'],
  ];

  for (const [pertenencia, textoEsperado] of casos) {
    it(`presenta «${pertenencia}» sin colapsarlo con otro estado`, () => {
      renderDetalle(base(), {
        identidad: { ...identidadAcreditada, pertenencia, comparable: pertenencia === 'acreditada' },
      });

      const celda = screen.getByTestId('detalle-pertenencia');
      expect(celda.textContent).toContain(textoEsperado);
    });
  }

  it('no reconstruye la política: usa el aviso y la explicación que emitió Rust', () => {
    renderDetalle(base(), {
      identidad: {
        pertenencia: 'por_nombre',
        se_muestra: true,
        comparable: true,
        aviso: 'Coincide solo por nombre',
        explicacion: 'No hay AppID que lo acredite.',
      },
    });

    expect(texto()).toContain('Coincide solo por nombre');
    expect(texto()).toContain('No hay AppID que lo acredite.');
  });
});

describe('DetalleGrabacion · identidad ausente', () => {
  it('consulta pendiente no se presenta como acreditada', () => {
    renderDetalle(base(), { identidad: null, estadoIdentidad: 'pendiente' });

    // [T4] La espera se dice como espera, y la chapa la distingue de un «no consta» cerrado.
    expect(screen.getByTestId('detalle-sin-ficha-motivo').textContent).toContain(
      'todavía se está consultando'
    );
    expect(screen.getByTestId('detalle-sin-ficha-pendiente')).toBeTruthy();
    expect(texto()).not.toContain('Acreditada');
  });

  it('consulta fallida se distingue de una consulta en curso', () => {
    renderDetalle(base(), { identidad: null, estadoIdentidad: 'fallida' });

    // [T4] Un fallo no es una consulta en curso: se dice «falló» y no lleva chapa.
    expect(screen.getByTestId('detalle-sin-ficha-motivo').textContent).toContain('falló');
    expect(screen.queryByTestId('detalle-sin-ficha-pendiente')).toBeNull();
  });

  it('consulta resuelta sin ficha tampoco acredita nada', () => {
    renderDetalle(base(), { identidad: null, estadoIdentidad: 'resuelta' });

    // [T4] Rust contestó: hay ficha ausente, no consulta en curso. Tampoco es lo mismo que
    // una consulta fallida, así que el texto lo distingue.
    const motivo = screen.getByTestId('detalle-sin-ficha-motivo');
    expect(screen.getByTestId('detalle-sin-ficha').textContent).toContain('no consta');
    expect(motivo.textContent).toContain('Rust contestó y no hay ficha');
    expect(motivo.textContent).toContain('No se supone acreditada');
    expect(motivo.textContent).not.toContain('falló');
    expect(screen.queryByTestId('detalle-sin-ficha-pendiente')).toBeNull();
  });

  it('desde una comparación guardada no afirma haber consultado el historial', () => {
    renderDetalle(base(), { procedencia: 'comparacion_guardada' });

    expect(texto()).toContain('llevaba embebida');
    expect(texto()).not.toContain('se está consultando');
  });
});

describe('DetalleGrabacion · métricas registradas', () => {
  it('muestra las cifras guardadas con sus unidades', () => {
    renderDetalle(base());

    const metricas = screen.getByTestId('detalle-metricas').textContent ?? '';
    expect(metricas).toContain('60');
    expect(metricas).toContain('FPS');
    // `formatearCifra` usa `toFixed`: el decimal va con punto. Se comprueba el valor
    // exacto del frametime medio y la unidad, no el separador decimal.
    expect(metricas).toContain('16.60');
    expect(metricas).toContain('ms');
  });

  it('una métrica ausente se dice, no se pinta como 0', () => {
    renderDetalle({ ...base(), frame_time_1_percent_high: NaN });

    const metricas = screen.getByTestId('detalle-metricas').textContent ?? '';
    // El hueco lleva «no consta»; lo que no puede aparecer es un cero inventado.
    expect(metricas).toContain('no consta');
  });

  it('no calcula estabilidad ni ningún índice derivado', () => {
    renderDetalle(base());

    expect(texto()).not.toMatch(/Estabilidad/i);
    expect(texto()).not.toMatch(/\/100/);
  });

  it('no emite veredictos ni clasificaciones cualitativas', () => {
    renderDetalle(base());

    // Un veredicto sería una frase que decide cuál es preferible. El texto de esta vista
    // puede **negar** explícitamente que decida («no dice si la configuración es mejor o
    // peor»), así que se comprueba el vocabulario de veredicto y de clasificación, no esas
    // dos palabras sueltas dentro de una negación.
    expect(texto()).not.toMatch(/ganadora|veredicto|rinde mejor|es mejor que|resultado:/i);
    expect(texto()).not.toMatch(/Muy estable|Algo irregular|Muy irregular|Muy regular/i);
  });
});

describe('DetalleGrabacion · muestras y metodología', () => {
  it('prefiere sample_count y lo rotula como muestras', () => {
    renderDetalle({ ...base(), total_frames: 600, sample_count: 900 });

    const celda = screen.getByTestId('detalle-muestras-valor');
    expect(celda.textContent).toContain('900');
    expect(celda.textContent).not.toContain('total_frames');
  });

  it('sin sample_count usa total_frames declarando que son muestras históricas, no fotogramas', () => {
    renderDetalle({ ...base(), total_frames: 600 });

    const celda = screen.getByTestId('detalle-muestras-valor');
    expect(celda.textContent).toContain('600');
    expect(celda.textContent).toContain('no fotogramas');
  });

  it('metodología ausente es «no registrada», nunca «v1» inventada', () => {
    renderDetalle({ ...base(), metodologia_calculo: null });

    const bloque = screen.getByTestId('detalle-muestras').textContent ?? '';
    expect(bloque).toContain('no registrada');
    expect(bloque).not.toMatch(/\bv1\b/);
  });

  it('contabilidad y apoyo ausentes se dicen; no se reconstruyen con ceros', () => {
    renderDetalle({ ...base(), contabilidad_muestras: null, apoyo_metricas: null });

    expect(screen.getByTestId('detalle-sin-contabilidad').textContent).toContain(
      'no consta'
    );
    expect(screen.getByTestId('detalle-sin-apoyo').textContent).toContain('no consta');
    expect(texto()).not.toContain('Filas del registro');
  });

  it('declara el calentamiento no aplicado con su motivo', () => {
    renderDetalle({
      ...base(),
      contabilidad_muestras: {
        filas_originales: 700,
        filas_con_rendimiento_valido: 690,
        filas_con_rendimiento_invalido: 10,
        excluidas_por_calentamiento: 0,
        muestras_analizadas: 690,
        incidencias: {
          filas_repetidas: 0,
          orden_invertido: 0,
          negativas: 0,
          no_finitas: 0,
          reloj_incompleto: 0,
        },
        eje_temporal_fiable: true,
        columna_elapsed_presente: true,
        calentamiento_no_aplicado: 'sin_eje_temporal',
      },
    });

    expect(screen.getByTestId('detalle-calentamiento').textContent).toContain(
      'no había eje temporal fiable'
    );
  });

  it('el apoyo declara la cola nominal y distingue «percentil puro» de cero muestras', () => {
    renderDetalle({
      ...base(),
      apoyo_metricas: {
        fps_0_1_percent_low: {
          muestras: 600,
          cola_nominal: 0.6,
          observaciones_interpoladas: 2,
          muestras_en_la_media: null,
        },
      },
    });

    const bloque = screen.getByTestId('detalle-apoyo').textContent ?? '';
    expect(bloque).toContain('0.60');
    expect(bloque).toContain('percentil puro');
    // La vista **niega** expresamente que la cola nominal sea un tamaño efectivo; lo que no
    // puede es afirmarlo. Se acredita la negación, no la ausencia de la palabra.
    expect(bloque).toContain('no un tamaño efectivo');
  });
});

describe('DetalleGrabacion · trazabilidad', () => {
  it('distingue Steam leído y vacío de Steam no leído', () => {
    const { unmount } = renderDetalle({ ...base(), steam_command: '' });
    expect(screen.getByTestId('detalle-steam-vacio').textContent).toContain(
      'sin opciones de lanzamiento'
    );
    unmount();

    renderDetalle({ ...base(), steam_command: null });
    const trazabilidad = screen.getByTestId('detalle-trazabilidad').textContent ?? '';
    // [C.1.D.3 · F3] Se afirma **ausencia de lectura**, no que se intentara y fallara:
    // una grabación histórica no permite acreditar el intento.
    expect(trazabilidad).toContain('no consta una lectura de Steam');
    expect(trazabilidad).not.toContain('sin opciones de lanzamiento');
  });

  it('sin comando registrado lo dice en vez de inventar `%command%`', () => {
    renderDetalle({ ...base(), launch_command: '', steam_command: null });

    const trazabilidad = screen.getByTestId('detalle-trazabilidad').textContent ?? '';
    expect(trazabilidad).toContain('comando no registrado');
    expect(trazabilidad).not.toContain('%command%');
  });

  it('asociación de sesión: valor registrado, ausente y valor futuro desconocido', () => {
    const { unmount } = renderDetalle({
      ...base(),
      sesion_id: 'sesion_abc',
      asociacion_sesion: 'verificada',
    });
    // El valor guardado se conserva en `data-valor`; en pantalla se añade una etiqueta
    // comprensible sin cambiar su significado.
    const asociacion = screen.getByTestId('detalle-asociacion');
    expect(asociacion.getAttribute('data-valor')).toBe('verificada');
    expect(asociacion.textContent).toContain('verificada');
    expect(screen.getByTestId('detalle-trazabilidad').textContent).toContain('sesion_abc');
    unmount();

    // Ausente: no se le supone acreditación.
    const { unmount: u2 } = renderDetalle({ ...base(), sesion_id: null });
    expect(screen.queryByTestId('detalle-asociacion')).toBeNull();
    const t2 = screen.getByTestId('detalle-trazabilidad').textContent ?? '';
    // [C.1.D.3 · F3] Ausencia de **enlace registrado**, no afirmación de inexistencia.
    expect(t2).toContain('sin enlace de sesión registrado');
    expect(t2).toContain('no consta');
    u2();

    // Valor de una versión futura: se enseña tal cual y no se descarta.
    renderDetalle({ ...base(), asociacion_sesion: 'criterio_del_futuro' });
    // [C.1.D.3 · F3] El literal futuro se conserva íntegro y se avisa de que no se reconoce
    // su criterio. No se descarta ni se traduce a una asociación conocida.
    const futura = screen.getByTestId('detalle-asociacion');
    expect(futura.textContent).toContain('criterio_del_futuro');
    expect(futura.textContent).toContain('no se reconoce su criterio');
  });

  it('un enlace de sesión no se presenta como ejecución verificada', () => {
    renderDetalle({ ...base(), sesion_id: 'sesion_abc', asociacion_sesion: 'probable' });

    // La única mención a «ejecución verificada» es la que niega que el enlace la acredite.
    // No puede aparecer una afirmación de que la hubo.
    const menciones = texto().match(/[^.]*ejecución verificada/g) ?? [];
    expect(menciones).toHaveLength(1);
    expect(menciones[0]).toContain('no acredita');
  });
});

describe('DetalleGrabacion · notas', () => {
  it('la nota se enseña completa, sin recortar', () => {
    const larga =
      'Probado con game-performance y mesa_glthread activados. La primera media hora va bien y luego baja.';
    renderDetalle({ ...base(), notes: larga });

    expect(screen.getByTestId('detalle-notas').textContent).toContain(larga);
  });

  it('sin notas lo dice', () => {
    renderDetalle({ ...base(), notes: null });
    expect(screen.getByTestId('detalle-notas').textContent).toContain('sin notas');
  });
});

describe('[6.4.D · F01] divulgación progresiva de la ficha', () => {
  /** Renderiza **sin** desplegar nada: es el estado con el que se abre la ficha. */
  function renderSinDesplegar(bench: Benchmark) {
    return render(<DetalleGrabacion bench={bench} onVolver={() => {}} />);
  }

  it('los detalles especializados nacen plegados', () => {
    renderSinDesplegar(base());
    for (const nombre of [
      // [6.4.D · 7.4] El bloque se llama ahora «Métricas adicionales»: las tres
      // protagonistas y la fluidez ya no están dentro, así que repetirlas era duplicación.
      /^Métricas adicionales$/i,
      // [6.4.D · F03] El resumen pasó a formar parte del botón, así que su nombre
      // accesible ya no es solo el título: empieza por él y sigue con las muestras. Se
      // busca por el comienzo en vez de exigir el nombre completo. La garantía que
      // acredita esta prueba —que el bloque nace plegado— no cambia.
      /^Muestras y metodología/i,
      /^Trazabilidad$/i,
      /^Notas$/i,
    ]) {
      const control = screen.getByRole('button', { name: nombre });
      expect(control.getAttribute('aria-expanded')).toBe('false');
    }
  });

  it('las cifras principales se ven sin desplegar nada', () => {
    renderSinDesplegar({ ...base(), avg_fps: 122, fps_1_percent_low: 99, fps_0_1_percent_low: 88 });
    const destacadas = screen.getByTestId('detalle-metricas-destacadas').textContent ?? '';
    expect(destacadas).toContain('122');
    expect(destacadas).toContain('99');
    expect(destacadas).toContain('88');
  });

  it('la identificación de la grabación se ve sin desplegar nada', () => {
    renderSinDesplegar(base());
    const general = screen.getByTestId('detalle-general').textContent ?? '';
    expect(general).toContain('Palworld');
    expect(general).toContain('Prueba 3');
  });

  it('desplegar una sección añade su contenido y no lo sustituye', () => {
    renderSinDesplegar({ ...base(), notes: 'Nota registrada.' });
    const control = screen.getByRole('button', { name: /^Notas$/i });
    // Cerrado: el bloque existe (su rótulo se ve) pero la nota todavía no está montada.
    expect(screen.getByTestId('detalle-notas').textContent).not.toContain('Nota registrada.');
    fireEvent.click(control);
    // Abierto: aparece la nota íntegra. Nada se ha recalculado ni reescrito.
    expect(screen.getByTestId('detalle-notas').textContent).toContain('Nota registrada.');
  });

  it('el control anuncia el contenido que gobierna y responde al teclado', () => {
    renderSinDesplegar(base());
    const control = screen.getByRole('button', { name: /^Trazabilidad$/i });
    const id = control.getAttribute('aria-controls');
    expect(id).toBeTruthy();
    // Cerrado: el contenido no está montado, así que el destino no existe todavía.
    expect(document.getElementById(id as string)).toBeNull();
    // Un botón nativo activa con Intro y con Espacio; aquí basta con que sea un botón y
    // que cambiar `aria-expanded` monte el contenido declarado en `aria-controls`.
    fireEvent.click(control);
    expect(control.getAttribute('aria-expanded')).toBe('true');
    expect(document.getElementById(id as string)).not.toBeNull();
  });
});

describe('DetalleGrabacion · histórico sin campos opcionales', () => {
  it('una grabación antigua se abre sin inventar snapshot, muestras ni metodología', () => {
    const antigua: Benchmark = {
      id: 'bench_old',
      profile_id: '',
      game_name: 'Juego antiguo',
      appid: 0,
      timestamp: '2025-01-01T00:00:00',
      duration_seconds: 45,
      avg_fps: 55,
      fps_1_percent_low: 40,
      fps_0_1_percent_low: 30,
      max_fps: 90,
      min_fps: 20,
      frame_time_avg: 18,
      frame_time_1_percent_high: 30,
      total_frames: 450,
      notes: null,
      launch_command: '',
      number: null,
      // Deliberadamente **sin** snapshot, duracion_medida, metodologia_calculo,
      // contabilidad_muestras, apoyo_metricas, sample_count, sesion_id ni asociacion_sesion.
    };

    renderDetalle(antigua);

    expect(screen.getByText('Prueba sin número')).toBeTruthy();
    // Duración histórica con `duration_seconds`: es la que se midió entonces.
    expect(screen.getByTestId('detalle-duracion').textContent).toContain('45 s');
    // InstantaneaCard, sin snapshot, lo dice en vez de reconstruir configuración.
    expect(texto()).toContain('Instantánea no disponible');
    // `total_frames` como muestras históricas.
    expect(screen.getByTestId('detalle-muestras-valor').textContent).toContain('450');
    expect(screen.getByTestId('detalle-sin-contabilidad')).toBeTruthy();
    expect(screen.getByTestId('detalle-sin-apoyo')).toBeTruthy();
  });
});

describe('DetalleGrabacion · controles', () => {
  it('el botón Volver llama a onVolver', () => {
    const onVolver = vi.fn();
    renderDetalle(base(), { onVolver });

    fireEvent.click(screen.getByTestId('detalle-volver'));
    expect(onVolver).toHaveBeenCalledTimes(1);
  });

  it('[6.5.F.2.C.6] si la cabecera externa ofrece el retorno, no duplica el botón ni oculta la procedencia', () => {
    renderDetalle(base(), { procedencia: 'comparacion_guardada', onVolver: undefined });
    expect(screen.queryByTestId('detalle-volver')).toBeNull();
    expect(screen.getByText('De una comparación guardada')).toBeTruthy();
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
  });

  it('el acceso al detalle es un botón accesible', () => {
    renderDetalle(base());
    const volver = screen.getByTestId('detalle-volver');
    expect(volver.classList.contains('border')).toBe(true);
    expect(volver.tagName).toBe('BUTTON');
    expect(volver.textContent?.trim()).toBe('Volver al historial');
  });

  it('distingue el retorno a la comparación de su procedencia registrada', () => {
    const onVolver = vi.fn();
    const { rerender } = renderDetalle(base(), { procedencia: 'comparacion_guardada', onVolver });
    fireEvent.click(screen.getByRole('button', { name: 'Volver a la comparación' }));
    expect(onVolver).toHaveBeenCalledTimes(1);

    rerender(
      <DetalleGrabacion
        bench={base()}
        procedencia="comparacion_guardada"
        destinoVolver="comparaciones"
        onVolver={onVolver}
      />
    );
    expect(screen.getByText('De una comparación guardada')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Volver a Comparaciones' }));
    expect(onVolver).toHaveBeenCalledTimes(2);
  });

  it('no registra listeners propios de Escape: la prioridad la lleva el contenedor', () => {
    const espia = vi.spyOn(window, 'addEventListener');
    renderDetalle(base());

    // Si este componente añadiera su propio listener competiría con `useConfirm` y con
    // `PruebasJuego`, que ya escuchan en el mismo `window`.
    const deTeclado = espia.mock.calls.filter(([tipo]) => tipo === 'keydown');
    expect(deTeclado).toHaveLength(0);
    espia.mockRestore();
  });
});

/**
 * [C.1.D.3 · F3] El comando de Thoriapp y las opciones de Steam son **dos datos distintos**.
 *
 * Regresión: la ficha usaba `textoComando`, que prioriza `steam_command`. Con los dos
 * informados y diferentes, solo se veía Steam y `launch_command` desaparecía de la vista que
 * precisamente existe para enseñar lo registrado.
 */
describe('DetalleGrabacion · comando registrado frente a opciones de Steam (F3)', () => {
  const DOS_FUENTES: Partial<Benchmark> = {
    launch_command: 'mangohud gamemoderun %command% -novid',
    steam_command: '-dx11 -windowed',
    origen_comando: 'instantanea',
  };

  it('con ambos informados y distintos, se enseñan los dos por separado', () => {
    renderDetalle({ ...base(), ...DOS_FUENTES });

    // El comando registrado por Thoriapp, íntegro.
    expect(screen.getByTestId('detalle-comando').textContent).toBe(
      'mangohud gamemoderun %command% -novid'
    );
    // Y las opciones de Steam, también íntegras y aparte.
    expect(screen.getByTestId('detalle-steam').textContent).toBe('-dx11 -windowed');
  });

  it('el comando no se duplica ni se sustituye por el de Steam', () => {
    renderDetalle({ ...base(), ...DOS_FUENTES });
    const trazabilidad = screen.getByTestId('detalle-trazabilidad').textContent ?? '';
    // Ni se pierde el de Thoriapp…
    expect(trazabilidad).toContain('mangohud gamemoderun');
    // …ni aparece dos veces (que era el síntoma de duplicar las opciones de Steam).
    expect(trazabilidad.match(/-dx11 -windowed/g) ?? []).toHaveLength(1);
  });

  it('con origen `instantanea` sí consta que el comando es de esta grabación', () => {
    renderDetalle({ ...base(), ...DOS_FUENTES });
    const origen = screen.getByTestId('detalle-origen-comando');
    expect(origen.textContent).toContain('de la grabación');
  });

  it('con origen `comando_actual` no se afirma que el comando sea el de la grabación', () => {
    renderDetalle({ ...base(), ...DOS_FUENTES, origen_comando: 'comando_actual' });
    const origen = screen.getByTestId('detalle-origen-comando');
    expect(origen.textContent).toContain('no consta que sea el de esta grabación');
    // Se conserva la semántica existente de `sufijoOrigen`.
    expect(origen.textContent).toContain('leído al guardar');
  });

  it('con origen `historico` tampoco, y se dice que viene del historial', () => {
    renderDetalle({ ...base(), ...DOS_FUENTES, origen_comando: 'historico' });
    const origen = screen.getByTestId('detalle-origen-comando');
    expect(origen.textContent).toContain('no consta que sea el de esta grabación');
    expect(origen.textContent).toContain('del historial');
  });

  it('ausencia histórica: sin `origen_comando` el origen es desconocido, no inventado', () => {
    renderDetalle({ ...base(), launch_command: 'mangohud %command%', origen_comando: undefined });
    const trazabilidad = screen.getByTestId('detalle-trazabilidad').textContent ?? '';
    expect(trazabilidad).toContain('origen desconocido');
    expect(screen.queryByTestId('detalle-origen-comando')).toBeNull();
  });

  it('Steam no leído no se presenta como lectura fallida', () => {
    renderDetalle({ ...base(), launch_command: 'mangohud %command%', steam_command: undefined });
    const trazabilidad = screen.getByTestId('detalle-trazabilidad').textContent ?? '';
    expect(trazabilidad).toContain('no consta una lectura de Steam');
    // No se afirma que se intentara y fallara.
    expect(trazabilidad).not.toMatch(/no se pudieron leer|falló|error al leer/i);
  });
});

/**
 * [C.1.D.3 · F5] Métricas de fluidez persistidas que la ficha omitía.
 */
describe('DetalleGrabacion · métricas de fluidez persistidas (F5)', () => {
  it('muestra las cuatro métricas registradas con sus unidades', () => {
    renderDetalle({
      ...base(),
      spikes_per_min: 3.5,
      pct_over_33ms: 2.25,
      jitter_ms: 1.75,
      worst_frame_ms: 41.5,
    });

    const bloque = screen.getByTestId('detalle-fluidez').textContent ?? '';
    expect(bloque).toContain('3.5');
    expect(bloque).toContain('/min');
    expect(bloque).toContain('2.3');
    expect(bloque).toContain('%');
    expect(bloque).toContain('1.75');
    expect(bloque).toContain('41.50');
    expect(bloque).toContain('ms');
  });

  it('un cero registrado es un cero, no una ausencia', () => {
    renderDetalle({
      ...base(),
      spikes_per_min: 0,
      pct_over_33ms: 0,
      jitter_ms: 0,
      worst_frame_ms: 0,
    });

    const bloque = screen.getByTestId('detalle-fluidez').textContent ?? '';
    expect(bloque).toContain('0');
    // Un cero no puede presentarse como «no consta».
    expect(bloque).not.toContain('no consta');
  });

  it('la ausencia no se convierte en cero', () => {
    renderDetalle({
      ...base(),
      spikes_per_min: null,
      pct_over_33ms: null,
      jitter_ms: null,
      worst_frame_ms: null,
    });

    const bloque = screen.getByTestId('detalle-fluidez').textContent ?? '';
    expect(bloque).toContain('no consta');
    // No se inventan ceros donde no hay dato.
    expect(bloque).not.toMatch(/\b0\b/);
  });

  it('una grabación histórica sin estas métricas no finge tenerlas', () => {
    renderDetalle({ ...base() });
    const bloque = screen.getByTestId('detalle-fluidez').textContent ?? '';
    expect(bloque).toContain('no consta');
  });
});

/**
 * [6.4.D · acabado] Lo que se lee sin desplegar y lo que no se duplica.
 *
 * La ficha enseñaba la fluidez solo dentro de un desplegable y repetía las tres cifras
 * protagonistas dentro de él. Estas pruebas fijan el reparto resultante.
 */
describe('[6.4.D · acabado] fluidez visible y sin duplicación', () => {
  it('los indicadores de fluidez se ven sin desplegar nada', () => {
    render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
    const fluidez = screen.getByTestId('detalle-fluidez');
    // Visible de entrada: no está dentro de un bloque plegado.
    const plegado = fluidez.closest('[aria-expanded]');
    expect(plegado).toBeNull();
    for (const rotor of [/Tirones por minuto/i, /33 ms/i, /Jitter/i, /Peor fotograma/i]) {
      expect(within(fluidez).getByText(rotor)).toBeTruthy();
    }
  });

  it('las tres cifras protagonistas no se repiten dentro del desplegable', () => {
    const bench = base();
    render(<DetalleGrabacion bench={bench} onVolver={() => {}} />);
    abrirTodosLosBloques();

    // «FPS promedio» aparece una sola vez en toda la ficha: en las destacadas.
    expect(screen.getAllByText('FPS promedio')).toHaveLength(1);
    expect(screen.getAllByText('0,1 % low')).toHaveLength(1);
    // Y la fluidez tampoco se repite dentro del bloque adicional.
    const adicionales = screen.getByTestId('detalle-metricas');
    expect(within(adicionales).queryByText(/Tirones por minuto/i)).toBeNull();
  });

  it('las métricas adicionales conservan las cifras que no son protagonistas', () => {
    render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
    abrirTodosLosBloques();
    const adicionales = screen.getByTestId('detalle-metricas');
    for (const rotor of [/FPS máximo/i, /FPS mínimo/i, /Frametime medio/i, /1 % alto/i]) {
      expect(within(adicionales).getByText(rotor)).toBeTruthy();
    }
  });

  /**
   * [6.4.D · F03] La cabecera del bloque es **toda** pulsable.
   *
   * El resumen se pintaba en un `<p>` fuera del `<button>` que gobierna el desplegable, así
   * que pulsar «500 muestras analizadas · metodología v2» no hacía nada: solo respondía la
   * línea del título. Se acredita aquí pulsando el elemento que contiene el resumen, no el
   * botón por su nombre accesible, que es lo que ocultaba el defecto.
   *
   * jsdom no mide superficies: esto acredita la **pertenencia** del resumen al control, no
   * el tamaño real de la zona pulsable.
   */
  describe('F03 el resumen pertenece al control de la cabecera', () => {
    const botonDeMuestras = () =>
      screen.getByRole('button', { name: /Muestras y metodología/i });

    it('el resumen vive dentro del único botón de la cabecera', () => {
      render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
      const resumen = screen.getByTestId('detalle-muestras-resumen');
      const boton = botonDeMuestras();

      expect(boton.contains(resumen)).toBe(true);
      // Un solo botón en el bloque: no se añadió un control para el resumen.
      const bloque = screen.getByTestId('detalle-muestras');
      expect(within(bloque).getAllByRole('button')).toHaveLength(1);
    });

    it('pulsar el resumen abre el bloque y volver a pulsarlo lo cierra', () => {
      render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
      const boton = botonDeMuestras();
      expect(boton.getAttribute('aria-expanded')).toBe('false');

      fireEvent.click(screen.getByTestId('detalle-muestras-resumen'));
      expect(boton.getAttribute('aria-expanded')).toBe('true');

      fireEvent.click(screen.getByTestId('detalle-muestras-resumen'));
      expect(boton.getAttribute('aria-expanded')).toBe('false');
    });

    it('pulsar el título conserva su comportamiento y el contenido queda fuera', () => {
      render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
      const boton = botonDeMuestras();

      // El título sigue abriendo por sí solo.
      fireEvent.click(within(boton).getByText('Muestras y metodología'));
      expect(boton.getAttribute('aria-expanded')).toBe('true');

      // El contenido desplegado no forma parte del botón: se puede seleccionar sin cerrar.
      const panel = document.getElementById(boton.getAttribute('aria-controls')!)!;
      expect(panel).toBeTruthy();
      expect(boton.contains(panel)).toBe(false);
      expect(panel.textContent).toMatch(/Muestras/i);
    });

    it('Enter y Espacio siguen abriendo el botón nativo', () => {
      render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
      const boton = botonDeMuestras();

      fireEvent.keyDown(boton, { key: 'Enter', code: 'Enter' });
      fireEvent.click(boton); // Enter activa un <button> nativo mediante click
      expect(boton.getAttribute('aria-expanded')).toBe('true');

      fireEvent.keyDown(boton, { key: ' ', code: 'Space' });
      fireEvent.click(boton); // Espacio, igual
      expect(boton.getAttribute('aria-expanded')).toBe('false');
      // Sigue siendo un botón nativo, no un div con rol.
      expect(boton.tagName.toLowerCase()).toBe('button');
      expect(boton.getAttribute('type')).toBe('button');
    });

    it('los bloques sin resumen conservan su cabecera de una línea', () => {
      render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
      // «Notas» no recibe resumen: su botón no gana una segunda línea.
      const notas = screen.getByRole('button', { name: /^Notas$/i });
      expect(notas.querySelectorAll('span.block')).toHaveLength(0);
      expect(notas.textContent?.trim()).toBe('Notas');
    });

    it('el resumen sigue visible con el bloque abierto y no se duplica', () => {
      render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
      fireEvent.click(screen.getByTestId('detalle-muestras-resumen'));
      // El contenido desplegado queda fuera del botón y no repite el resumen.
      expect(screen.getAllByTestId('detalle-muestras-resumen')).toHaveLength(1);
    });
  });

  it('el resumen de muestras y metodología se ve con el bloque cerrado', () => {
    render(<DetalleGrabacion bench={base()} onVolver={() => {}} />);
    // Sin desplegar: el resumen está.
    const resumen = screen.getByTestId('detalle-muestras-resumen');
    expect(resumen.textContent).toMatch(/muestras analizadas/i);
    expect(resumen.textContent).toMatch(/metodología/i);
  });
});
