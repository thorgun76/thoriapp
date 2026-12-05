import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';
import { SelectorDeGrupos } from './SelectorDeGrupos';
import { useSeleccionDeGrupos } from '../hooks/useSeleccionDeGrupos';

/**
 * [C.1.D.2 · F3] Texto de estado del selector **antes** de comparar.
 *
 * El defecto: con una selección completa (1 referencia + 2 candidatas) y el botón ya
 * habilitado, pero sin haber pulsado «Comparar», el selector mostraba «Faltan pruebas en
 * uno de los dos grupos». Era falso —las pruebas estaban— y contradecía al propio botón,
 * que ya estaba activo.
 *
 * La causa estaba en `enAlgunoTexto`: se alcanzaba cuando `estado.tipo === 'sin_seleccion'`,
 * que es también el estado de una selección **completa todavía sin evaluar**. El helper solo
 * distinguía «vacía» de «incompleta», así que todo lo completo sin evaluar caía en el
 * mensaje de incompleta. Ahora lo resuelve `textoDeSeleccionSinEvaluar`, con tres casos.
 *
 * Estas pruebas reproducen el caso por DOM, con el hook y el selector reales.
 */

afterEach(cleanup);

function grabacion(id: string, number: number): Benchmark {
  return {
    id,
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: `2026-12-0${number} 10:00:00`,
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
    number,
    snapshot: null,
    launch_command: '%command%',
  } as Benchmark;
}

const A = grabacion('a', 1);
const B = grabacion('b', 2);
const C = grabacion('c', 3);

/** Toda grabación acreditada: aquí se prueba el **texto**, no la elegibilidad. */
function identidadesAcreditadas(benchmarks: Benchmark[]) {
  const mapa: Record<string, IdentidadParaFicha> = {};
  for (const b of benchmarks) {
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

/**
 * Monta el selector sobre el hook real, sin simular nada del dominio.
 *
 * `onComparar` devuelve `true` sin evaluar: esta prueba es de **presentación**, y lo que
 * se afirma es que el texto no miente cuando todavía no se ha pulsado el botón.
 */
function montar(benchmarks: Benchmark[]) {
  const onComparar = vi.fn(() => true);
  function Arnés() {
    const resultado = useSeleccionDeGrupos(
      benchmarks,
      identidadesAcreditadas(benchmarks),
      'resuelta'
    );
    return (
      <SelectorDeGrupos
        benchmarks={benchmarks}
        resultado={resultado}
        identidades={identidadesAcreditadas(benchmarks)}
        onComparar={onComparar}
        puedeCompararAhora={resultado.puedeComparar}
      />
    );
  }
  render(<Arnés />);
  return { onComparar };
}

/** La línea de estado bajo el botón «Comparar». */
function textoDeEstado(): string {
  return screen.getByRole('status').textContent ?? '';
}

/** Marca una prueba en un lado, por su etiqueta accesible exacta. */
function marcar(numero: number, lado: 'referencia' | 'candidata') {
  fireEvent.click(screen.getByLabelText(`Prueba ${numero} como ${lado}`));
}

const boton = () => screen.getByTestId('comparar-pruebas') as HTMLButtonElement;

describe('F3 · texto de estado del selector antes de comparar', () => {
  it('1 referencia y 2 candidatas, sin pulsar Comparar: pide comparar, no dice que faltan', async () => {
    montar([A, B, C]);

    marcar(1, 'referencia');
    marcar(2, 'candidata');
    marcar(3, 'candidata');

    // La selección está completa y el botón ya se puede pulsar…
    await waitFor(() => expect(boton().disabled).toBe(false));

    // …así que el texto no puede decir que falta algo.
    expect(textoDeEstado()).toMatch(/Pulsa «Comparar» para evaluar las pruebas seleccionadas/i);
    expect(textoDeEstado()).not.toMatch(/Faltan pruebas en uno de los dos grupos/i);
  });

  it('1+1 sin pulsar Comparar: mismo texto de «pulsa Comparar»', async () => {
    montar([A, B]);

    marcar(1, 'referencia');
    marcar(2, 'candidata');

    await waitFor(() => expect(boton().disabled).toBe(false));
    expect(textoDeEstado()).toMatch(/Pulsa «Comparar» para evaluar las pruebas seleccionadas/i);
    expect(textoDeEstado()).not.toMatch(/Faltan pruebas/i);
  });

  it('selección incompleta: se sigue avisando de que faltan pruebas', async () => {
    montar([A, B, C]);

    marcar(1, 'referencia');

    expect(textoDeEstado()).toMatch(/Faltan pruebas en uno de los dos grupos/i);
    expect(textoDeEstado()).not.toMatch(/Pulsa «Comparar»/i);
    // Incompleta ⇒ no se puede comparar.
    expect(boton().disabled).toBe(true);
  });

  it('solo candidatas, sin referencia: también falta un lado', async () => {
    montar([A, B, C]);

    marcar(2, 'candidata');

    expect(textoDeEstado()).toMatch(/Faltan pruebas en uno de los dos grupos/i);
    expect(boton().disabled).toBe(true);
  });

  it('selección vacía: conserva el mensaje de invitar a seleccionar', async () => {
    montar([A, B, C]);

    expect(textoDeEstado()).toMatch(/Selecciona al menos una prueba en cada grupo/i);
    expect(textoDeEstado()).not.toMatch(/Pulsa «Comparar»/i);
    expect(textoDeEstado()).not.toMatch(/Faltan pruebas/i);
    expect(boton().disabled).toBe(true);
  });

  it('no se pide comparar mientras la identidad está pendiente', async () => {
    // Con identidad pendiente la selección no se puede ni completar: no debe aparecer el
    // texto de «pulsa Comparar», que daría por hecha una composición que no lo está.
    function Arnés() {
      const resultado = useSeleccionDeGrupos([A, B, C], {}, 'pendiente');
      return (
        <SelectorDeGrupos
          benchmarks={[A, B, C]}
          resultado={resultado}
          identidades={identidadesAcreditadas([A, B, C])}
          puedeCompararAhora={resultado.puedeComparar}
        />
      );
    }
    render(<Arnés />);

    await waitFor(() => expect(boton().disabled).toBe(true));
    expect(textoDeEstado()).not.toMatch(/Pulsa «Comparar» para evaluar las pruebas seleccionadas/i);
  });

  it('al volver a una selección incompleta deja de pedir comparar', async () => {
    montar([A, B, C]);

    marcar(1, 'referencia');
    marcar(2, 'candidata');
    await waitFor(() => expect(boton().disabled).toBe(false));

    // Se desmarca la única candidata: la composición deja de estar completa.
    act(() => marcar(2, 'candidata'));

    await waitFor(() => expect(boton().disabled).toBe(true));
    expect(textoDeEstado()).toMatch(/Faltan pruebas en uno de los dos grupos/i);
    expect(textoDeEstado()).not.toMatch(/Pulsa «Comparar»/i);
  });
});
