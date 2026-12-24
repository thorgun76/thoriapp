import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { ListaDeComparaciones } from './ListaDeComparaciones';
import type { Benchmark, BenchmarkComparison } from '../lib/types';
import type { SavedComparison } from '../hooks/useSavedComparisons';

/**
 * Pruebas de la lista compartida de comparaciones guardadas (6.5.C.2).
 *
 * La lista se extrajo de `DashboardView` sin cambiar presentación: estas pruebas fijan lo
 * que el componente **debe** seguir haciendo por sí mismo —pintar filas, ofrecer las dos
 * acciones hermanas, mostrar la evaluación guardada y respetar el modo de etiqueta— y, sobre
 * todo, lo que **no** debe hacer: filtrar, reordenar, agrupar por identidad o reinterpretar.
 *
 * El comportamiento de la pantalla completa (orden, subtítulo, borrado, detalle, desplazamiento
 * y foco) sigue cubierto por `DashboardView.test.tsx`, que no se ha modificado.
 */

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
  juego: string,
  extras: Partial<SavedComparison> = {}
): SavedComparison {
  return {
    id,
    game_name: juego,
    before_fps: 68.2,
    after_fps: 84.6,
    fps_change_percent: 24.0,
    saved_at: '2026-11-24 19:20:05',
    comparison: {
      baseline: bench({ id: `${id}-base`, game_name: juego, avg_fps: 68.2 }),
      test: bench({ id: `${id}-test`, game_name: juego, avg_fps: 84.6 }),
      fps_change_percent: 24.0,
      fps_1_percent_change_percent: 0,
      fps_0_1_percent_change_percent: 0,
      frame_time_change_percent: 0,
      conclusion: '',
      noise_percent: 4.2,
      within_noise: false,
    } as BenchmarkComparison,
    ...extras,
  } as SavedComparison;
}

const noop = () => {};

// Sin `globals` en Vitest, el DOM no se limpia solo entre pruebas y las filas se acumulan.
afterEach(() => cleanup());

describe('ListaDeComparaciones (6.5.C.2)', () => {
  it('pinta una fila por registro y llama a los callbacks de su fila', () => {
    const onAbrir = vi.fn();
    const onEliminar = vi.fn();
    const registros = [guardada('a', 'Palworld'), guardada('b', 'Deskrawl')];

    render(
      <ListaDeComparaciones registros={registros} onAbrir={onAbrir} onEliminar={onEliminar} />
    );

    // Un control de apertura por registro (su nombre accesible acaba en los FPS).
    const abrir = screen.getAllByRole('button', { name: /FPS\./ });
    expect(abrir).toHaveLength(2);
    expect(screen.getAllByText('Ver comparación')).toHaveLength(2);
    for (const boton of abrir) {
      expect(boton.textContent).toContain('Ver comparación');
      expect(boton.querySelector('button')).toBeNull();
      expect(boton.getAttribute('aria-label')).toContain('Ver comparación');
    }

    fireEvent.click(abrir[1]!);
    expect(onAbrir).toHaveBeenCalledWith(registros[1]);

    // La acción de borrar es un control **hermano**, y borra la fila a la que se pulsa.
    fireEvent.click(screen.getAllByRole('button', { name: /^Eliminar la comparación/ })[0]!);
    expect(onEliminar).toHaveBeenCalledWith(registros[0]);
    expect(onAbrir).toHaveBeenCalledTimes(1);
  });

  it('sin evaluación guardada se declara que no la hay, sin inventar veredicto', () => {
    render(
      <ListaDeComparaciones
        registros={[guardada('h', 'Palworld')]}
        onAbrir={noop}
        onEliminar={noop}
      />
    );
    expect(screen.getByText('Sin evaluación registrada')).toBeTruthy();
  });

  it('con `mostrarJuego="nunca"` no repite el nombre visible, pero conserva el resumen', () => {
    const registros = [guardada('a', 'Palworld'), guardada('b', 'Palworld')];

    const { container, rerender } = render(
      <ListaDeComparaciones registros={registros} onAbrir={noop} onEliminar={noop} />
    );
    // «Visible» = no oculto con `sr-only`. El texto puede seguir en el DOM para lectores de
    // pantalla, pero no se muestra como encabezado.
    const nombresVisibles = () =>
      Array.from(container.querySelectorAll('p'))
        .filter((p) => p.className.includes('text-[15px]'))
        .filter((p) => !p.className.includes('sr-only'))
        .map((p) => p.textContent);

    // Con 'auto', la primera fila lo enseña y la segunda lo **omite** por ser el mismo juego:
    // esa era y sigue siendo la presentación de `DashboardView`.
    expect(nombresVisibles()).toEqual(['Palworld']);

    rerender(
      <ListaDeComparaciones
        registros={registros}
        onAbrir={noop}
        onEliminar={noop}
        mostrarJuego="nunca"
      />
    );
    // Ni la primera fila lo enseña: dentro de la ficha de un juego el nombre es el mismo en
    // todas y sobra. El texto sigue en el DOM para lectores de pantalla.
    expect(nombresVisibles()).toEqual([]);
    expect(container.textContent).toContain('Palworld');
    // Lo que no se pierde es el resumen: sigue habiendo dos filas y sus cifras.
    expect(screen.getAllByRole('button', { name: /FPS\./ })).toHaveLength(2);
  });

  it('no filtra ni reordena: pinta exactamente los registros que recibe, en su orden', () => {
    // Dos juegos distintos alternados: si la lista decidiera identidad o agrupara, sobraría
    // o faltaría alguna fila, o cambiaría el orden.
    const registros = [
      guardada('a', 'Palworld'),
      guardada('b', 'Deskrawl'),
      guardada('c', 'Palworld'),
    ];
    const { container } = render(
      <ListaDeComparaciones registros={registros} onAbrir={noop} onEliminar={noop} />
    );

    const fps = Array.from(container.querySelectorAll('[data-testid^="fps-"]')).map((n) =>
      n.getAttribute('data-testid')
    );
    expect(fps).toEqual(['fps-a', 'fps-b', 'fps-c']);
  });

  it('un registro malformado no tumba la lista', () => {
    // `comparison` es obligatorio en Rust, así que no puede faltar; lo que sí puede llegar
    // corrupto son los campos de la comparación. Se elimina el veredicto para forzar el
    // camino de «no legible» que la lista declara no lanzar.
    const roto = guardada('roto', 'Palworld');
    (roto as { estado_de_la_evaluacion?: unknown }).estado_de_la_evaluacion = {
      tipo: 'inventado_por_la_prueba',
    };

    render(
      <ListaDeComparaciones
        registros={[roto, guardada('bien', 'Deskrawl')]}
        onAbrir={noop}
        onEliminar={noop}
      />
    );

    // El registro roto no tumba la lista: siguen estando las dos filas.
    expect(screen.getAllByRole('button', { name: /FPS\./ })).toHaveLength(2);
    expect(screen.getByText('Deskrawl')).toBeTruthy();
  });
});
