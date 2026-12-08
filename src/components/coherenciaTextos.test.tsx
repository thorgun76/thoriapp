/**
 * Pruebas de regresión de la fase **C.1.D.4** (textos y coherencia funcional).
 *
 * Cada bloque cubre una intervención T1–T8 y fija el defecto concreto que la motivó, no solo
 * el texto nuevo. Un cambio de redacción que vuelva a introducir el defecto —un orden
 * temporal que el registro no afirma, una fecha inventada, un error del sistema dentro de la
 * frase que lee el usuario— debe romper aquí.
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';

import { DetalleGrabacion } from './DetalleGrabacion';
import type { Benchmark } from '../lib/types';
import {
  esFechaValida,
  formatTimestamp,
  ordenarPorFechaDesc,
  parseFechaLocal,
} from '../lib/format';
import { etiquetasDe } from '../lib/etiquetas';
import { tituloDeCabecera } from './comparisonRows';
import { textoDePreferencia } from '../lib/presentacionEvaluacion';
import type { ModeloDePresentacion } from '../lib/presentacionEvaluacion';

afterEach(cleanup);

/**
 * Modelo mínimo pero **tipado** de una comparación ganadora.
 *
 * Se construyen todos los campos obligatorios para que el test siga siendo válido si el
 * modelo gana campos nuevos: el compilador obliga a rellenarlos en vez de que la prueba
 * siga pasando con un objeto incompleto.
 */
function modeloGanadora(
  sobre: Partial<ModeloDePresentacion> = {}
): ModeloDePresentacion {
  return {
    origen: 'persistida',
    estado: 'soportada',
    tono: 'positivo',
    titulo: 'mejora',
    veredicto: { tipo: 'ganadora', favor: 'candidata', estado: { codigo: 'mejora', texto: 'mejora', conocido: true } },
    quienFavorece: 'candidata',
    confianza: null,
    estadoEvaluado: null,
    cobertura: {
      evaluadas: 0,
      totales: 0,
      parcial: false,
      conPreferencia: 0,
      indistintas: 0,
      perdidaEnMetricaExcluida: false,
      coberturaInsuficienteParaConclusion: false,
    },
    motivos: [],
    limitaciones: [],
    estadoDeLectura: 'soportada',
    metricasAfectadas: [],
    margenAplicado: null,
    ruidoCombinado: null,
    compatibilidad: null,
    variableEvaluada: null,
    metricas: [],
    descriptivas: {
      fpsAntes: null,
      fpsDespues: null,
      diferenciaFpsPct: null,
      deltaLow1Pct: null,
      deltaLow01Pct: null,
      deltaFrameTimePct: null,
      estabilidad: null,
    },
    narrativaOriginal: null,
    ...sobre,
  };
}

/* ────────────────────────────── T1 · papeles ────────────────────────────── */

describe('T1 · las grabaciones se nombran por su papel en la comparación', () => {
  it('sin número, son referencia y candidata, no un orden temporal', () => {
    // El registro no afirma que una grabación sea anterior a la otra: el usuario puede
    // marcar como referencia una grabación posterior. «Antes»/«Después» inventaban ese
    // orden.
    expect(etiquetasDe({ baseline: {}, test: {} })).toEqual({
      antes: 'Referencia',
      despues: 'Candidata',
    });
  });

  it('con número se sigue usando el número, que sí consta', () => {
    expect(etiquetasDe({ baseline: { number: 1 }, test: { number: 2 } })).toEqual({
      antes: 'Prueba 1',
      despues: 'Prueba 2',
    });
  });

  it('un número no válido no se convierte en etiqueta', () => {
    // `0`, negativo o no finito no son números de prueba: se usa el papel.
    for (const n of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
      expect(etiquetasDe({ baseline: { number: n }, test: { number: n } })).toEqual({
        antes: 'Referencia',
        despues: 'Candidata',
      });
    }
  });

  it('el texto por defecto de la cabecera nombra el papel, no un lado', () => {
    // Se ejercita la rama que **usa los valores por defecto** (sin `etiquetas`): es donde
    // antes se colaba el nombre del lado («la nueva»). Con un modelo mínimo real del motor.
    const m = modeloGanadora();
    const titulo = tituloDeCabecera(m);
    expect(titulo).toMatch(/candidata/i);
    expect(titulo).not.toMatch(/despu[eé]s/i);
  });

  it('con etiquetas explícitas se usa el papel que llega', () => {
    const m = modeloGanadora();
    expect(tituloDeCabecera(m, { antes: 'Referencia', despues: 'Candidata' })).toMatch(
      /Candidata/
    );
  });

  it('solo_descriptiva no atribuye el resultado a la metodología', () => {
    // [T3] Una evaluación descriptiva puede deberse a incompatibilidad de hardware o a
    // compatibilidad no establecida, no solo a la metodología. La cabecera enuncia el estado
    // y el motivo lo aporta Rust en `motivos`/`limitaciones`.
    const m = modeloGanadora({ titulo: 'solo_descriptiva' });
    const titulo = tituloDeCabecera(m);
    expect(titulo).toBe('Comparación descriptiva');
    expect(titulo).not.toMatch(/metodolog/i);
    expect(titulo).not.toMatch(/hardware/i);
  });

  it('la preferencia se dice «a favor de la candidata», no «mejor con Después»', () => {
    // [T1] El vocabulario persistido es el mismo, lo que cambia es la redacción que ve el
    // usuario. Se comprueba el accesor real que usan las vistas, no una copia del texto.
    expect(textoDePreferencia('favor_de_candidata')).toBe('a favor de la candidata');
    expect(textoDePreferencia('favor_de_referencia')).toBe('a favor de la referencia');
    expect(textoDePreferencia('favor_de_candidata')).not.toMatch(/\bAntes\b|\bDespu[eé]s\b/);
    expect(textoDePreferencia('favor_de_referencia')).not.toMatch(/\bAntes\b|\bDespu[eé]s\b/);
    // Un código desconocido se devuelve tal cual: no se inventa una traducción.
    expect(textoDePreferencia('otro')).toBe('otro');
  });
});

/* ───────────────────────── T6 · fechas de guardado ──────────────────────── */

describe('T6 · fechas locales de Rust, sin desplazarlas de zona', () => {
  it('interpreta el formato de Rust como hora local, campo a campo', () => {
    const d = parseFechaLocal('2026-01-08 09:35:00')!;
    expect(d).not.toBeNull();
    // Los campos son los escritos: no hay conversión de zona en ningún sentido.
    expect(d.getFullYear()).toBe(2026);
    expect(d.getMonth()).toBe(0);
    expect(d.getDate()).toBe(8);
    expect(d.getHours()).toBe(9);
    expect(d.getMinutes()).toBe(35);
    expect(d.getSeconds()).toBe(0);
  });

  it('acepta el separador ISO y los segundos opcionales', () => {
    expect(parseFechaLocal('2026-01-08T09:35:00')).not.toBeNull();
    expect(parseFechaLocal('2026-01-08T09:35')).not.toBeNull();
    expect(parseFechaLocal('2026-01-08')).not.toBeNull();
  });

  it('rechaza una fecha que no existe en el calendario', () => {
    // `new Date(2026, 1, 30)` devolvería el 2 de marzo en silencio. Eso convertía un dato
    // inválido en una fecha inventada.
    expect(parseFechaLocal('2026-02-30 10:00:00')).toBeNull();
    expect(parseFechaLocal('2026-13-01 10:00:00')).toBeNull();
    expect(parseFechaLocal('2026-04-31 10:00:00')).toBeNull();
    expect(esFechaValida('2026-02-30 10:00:00')).toBe(false);
  });

  it('rechaza texto vacío o con otro formato', () => {
    for (const v of ['', '   ', 'ayer', '08/01/2026', '2026-1-8', '20260108']) {
      expect(parseFechaLocal(v)).toBeNull();
    }
    expect(parseFechaLocal(null)).toBeNull();
    expect(parseFechaLocal(undefined)).toBeNull();
  });

  it('ordena por fecha descendente y deja las inválidas al final', () => {
    const items = [
      { id: 'vieja', saved_at: '2026-01-01 10:00:00' },
      { id: 'rota', saved_at: 'no es una fecha' },
      { id: 'nueva', saved_at: '2026-03-01 10:00:00' },
      { id: 'media', saved_at: '2026-02-01 10:00:00' },
    ];
    expect(ordenarPorFechaDesc(items, (i) => i.saved_at).map((i) => i.id)).toEqual([
      'nueva',
      'media',
      'vieja',
      'rota',
    ]);
  });

  it('no muta el array de entrada', () => {
    const items = [
      { id: 'a', saved_at: '2026-01-01 10:00:00' },
      { id: 'b', saved_at: '2026-02-01 10:00:00' },
    ];
    const copia = [...items];
    ordenarPorFechaDesc(items, (i) => i.saved_at);
    expect(items).toEqual(copia);
  });

  it('es estable: un empate conserva el orden de entrada', () => {
    const items = [
      { id: 'primera', saved_at: '2026-02-01 10:00:00' },
      { id: 'segunda', saved_at: '2026-02-01 10:00:00' },
    ];
    expect(ordenarPorFechaDesc(items, (i) => i.saved_at).map((i) => i.id)).toEqual([
      'primera',
      'segunda',
    ]);
  });

  it('una fecha inválida no se presenta como texto de fecha', () => {
    // `formatTimestamp` devuelve el texto original en vez de inventar un instante.
    expect(formatTimestamp('no es una fecha')).toBe('no es una fecha');
  });
});

/* ─────────────────── T4 · la pertenencia pendiente se ve ─────────────────── */

/** Grabación mínima válida, compartida por las pruebas de componente. */
const grabacionBase: Benchmark = {
  id: 'b1',
  profile_id: '',
  game_name: 'Palworld',
  appid: 1623730,
  timestamp: '2026-11-01 10:00:00',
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
  launch_command: '%command%',
  number: 1,
} as Benchmark;

describe('T4 · una pertenencia pendiente se distingue de una resuelta', () => {

  it('una grabación pendiente lleva chapa; una acreditada no', () => {
    const { unmount } = render(
      <DetalleGrabacion
        bench={grabacionBase}
        onVolver={() => {}}
        identidad={{
          pertenencia: 'pendiente',
          se_muestra: true,
          comparable: false,
          aviso: '',
          explicacion: '',
        }}
      />
    );
    expect(screen.getByTestId('detalle-pertenencia-pendiente')).toBeTruthy();
    unmount();

    // Pintar «Pendiente» sobre una identidad ya resuelta convertiría una respuesta en una
    // espera que no existe.
    render(
      <DetalleGrabacion
        bench={grabacionBase}
        onVolver={() => {}}
        identidad={{
          pertenencia: 'acreditada',
          se_muestra: true,
          comparable: true,
          aviso: '',
          explicacion: '',
        }}
      />
    );
    expect(screen.queryByTestId('detalle-pertenencia-pendiente')).toBeNull();
  });
});

/* ────────── T8 · procedencia de los comandos, no un rótulo ambiguo ────────── */

describe('T8 · los comandos se rotulan por su procedencia', () => {
  it('el comando del detalle se nombra como el asociado a la grabación', () => {
    render(
      <DetalleGrabacion
        bench={{
          ...grabacionBase,
          launch_command: 'mangohud %command%',
        } as Benchmark}
        onVolver={() => {}}
      />
    );
    // [6.4.D] «Trazabilidad» pasó a ser un bloque plegado, así que el rótulo del comando
    // hay que desplegarlo. El valor y el rótulo no cambian.
    const control = screen.queryByRole('button', { name: /^Trazabilidad$/i });
    if (control && control.getAttribute('aria-expanded') === 'false') {
      fireEvent.click(control);
    }
    const texto = document.body.textContent ?? '';
    // El valor no cambia; el rótulo dice de qué comando se trata.
    expect(texto).toContain('Comando asociado a la grabación');
    expect(texto).toContain('mangohud %command%');
    // El rótulo viejo era ambiguo sobre qué comando se estaba enseñando.
    expect(texto).not.toContain('Comando registrado por Thoriapp');
  });
});

/* ───────── T2 · la selección manual es requisito, no un detalle ───────── */

describe('T2 · la interfaz no promete comparación automática', () => {
  it('el detalle de una grabación no anuncia comparaciones automáticas', () => {
    // Comprobación de comportamiento sobre una superficie real: lo que se pinta no afirma
    // que grabar varias veces comparará solo.
    render(<DetalleGrabacion bench={grabacionBase} onVolver={() => {}} />);
    const texto = document.body.textContent ?? '';
    expect(texto).not.toMatch(/se comparan automáticamente/i);
    expect(texto).not.toMatch(/compara automáticamente/i);
  });
});

/* ───────────────── T7 · «Ver detalle», no solo un icono ────────────────── */

describe('T7 · la acción de detalle se rotula con texto', () => {
  it('el detalle ofrece una acción de vuelta con texto visible', () => {
    render(<DetalleGrabacion bench={grabacionBase} onVolver={() => {}} />);
    // La navegación de la vista no depende solo de un icono sin nombre accesible.
    const botones = screen.getAllByRole('button');
    const conTexto = botones.filter((b) => (b.textContent ?? '').trim().length > 0);
    expect(conTexto.length).toBeGreaterThan(0);
    for (const b of botones) {
      // Todo botón tiene nombre accesible: o texto, o aria-label explícito.
      const nombre =
        (b.textContent ?? '').trim() || b.getAttribute('aria-label') || '';
      expect(nombre.length, b.outerHTML.slice(0, 80)).toBeGreaterThan(0);
    }
  });
});
