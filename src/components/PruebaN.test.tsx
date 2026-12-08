import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { PruebaN } from './PruebaN';
import type { Benchmark } from '../lib/types';

/**
 * «Prueba N» y su botón «Comando» (UX-01/UX-02).
 *
 * Lo que se fija aquí: el número es texto informativo, el comando se consulta con un botón
 * explícito que **nunca** se abre solo (ni por hover ni por foco), el panel es un disclosure
 * accesible con `aria-expanded`/`aria-controls`, y cuando no hay comando se dice, en vez de
 * inventar `%command%`.
 *
 * LIMITACIÓN: jsdom no evalúa pseudoclases CSS ni aplica el CSS de Tailwind. Nada de lo que
 * aquí se comprueba acredita el aspecto real ni la evaluación de `:hover`; lo que se fija es
 * el contrato del DOM y del estado de React, que es donde estaba el defecto.
 */

const bench = (extra: Partial<Benchmark> = {}): Benchmark =>
  ({
    id: 'b1',
    profile_id: '',
    game_name: 'Palworld',
    appid: 1623730,
    timestamp: '2026-11-23 15:10:13',
    duration_seconds: 30,
    avg_fps: 74.3,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 45,
    max_fps: 80,
    min_fps: 30,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 20,
    total_frames: 300,
    notes: null,
    launch_command: '%command%',
    origen_comando: 'instantanea',
    number: 2,
    ...extra,
  }) as Benchmark;

afterEach(cleanup);

/** Abre el panel desde el botón «Comando». Devuelve el botón disparador. */
const abrirComando = () => {
  const boton = screen.getByRole('button', { name: /^Comando de la / });
  fireEvent.click(boton);
  return boton;
};

describe('PruebaN', () => {
  it('muestra «Prueba N» con el número de la grabación, como texto informativo', () => {
    render(<PruebaN bench={bench({ number: 3 })} />);
    expect(screen.getByText('Prueba 3')).toBeTruthy();
    // UX-01: el número deja de ser un control. El único botón con el número es «Comando».
    expect(screen.queryByRole('button', { name: /^Prueba 3$/ })).toBeNull();
  });

  it('dice «Prueba sin número» en grabaciones antiguas', () => {
    render(<PruebaN bench={bench({ number: null })} />);
    expect(screen.getByText('Prueba sin número')).toBeTruthy();
    expect(screen.queryByRole('button', { name: /^Prueba sin número$/ })).toBeNull();
  });

  it('el botón «Comando» se identifica y nombra la prueba a la que pertenece', () => {
    render(<PruebaN bench={bench({ number: 3 })} />);
    const btn = screen.getByRole('button', { name: 'Comando de la Prueba 3' });
    expect(btn.getAttribute('aria-label')).toBe('Comando de la Prueba 3');
  });

  it('el panel lleva el comando completo, sin recortar', () => {
    const cmd = `PROTON_ENABLE_NVAPI=1 gamemoderun mangohud %command% --arg="valor con espacios"`;
    render(<PruebaN bench={bench({ steam_command: cmd })} />);
    abrirComando();
    expect(document.body.textContent).toContain(cmd);
  });

  it('conserva comillas y variables de entorno', () => {
    const cmd = `A=1 B=2 --x="dos palabras" %command%`;
    render(<PruebaN bench={bench({ steam_command: cmd })} />);
    abrirComando();
    const panel = document.body.textContent ?? '';
    expect(panel).toContain('A=1 B=2');
    expect(panel).toContain('--x="dos palabras"');
  });

  it('no recorta comandos muy largos', () => {
    const largo = `A=1 ${'B=2 '.repeat(60)}%command%`;
    render(<PruebaN bench={bench({ steam_command: largo })} />);
    abrirComando();
    expect(document.body.textContent).toContain(largo);
  });

  it('sin comando dice «Comando no registrado» y no inventa %command%', () => {
    render(<PruebaN bench={bench({ steam_command: null, launch_command: '' })} />);
    abrirComando();
    const panel = document.body.textContent ?? '';
    expect(panel).toContain('Comando no registrado');
    expect(panel).not.toContain('%command%');
  });

  it('empieza cerrado y el panel no está en el DOM', () => {
    render(<PruebaN bench={bench()} />);
    const btn = screen.getByRole('button', { name: /^Comando de la / });
    expect(btn.getAttribute('aria-expanded')).toBe('false');
    // Cerrado no queda ningún control invisible en el recorrido de Tab.
    expect(screen.queryByRole('button', { name: /Copiar/ })).toBeNull();
    expect(document.getElementById(btn.getAttribute('aria-controls')!)).toBeNull();
  });

  it('se abre y se cierra con el botón, con aria-expanded y aria-controls coherentes', () => {
    render(<PruebaN bench={bench()} />);
    const btn = screen.getByRole('button', { name: /^Comando de la / });
    const panelId = btn.getAttribute('aria-controls')!;
    expect(panelId).toBeTruthy();

    fireEvent.click(btn);
    expect(btn.getAttribute('aria-expanded')).toBe('true');
    expect(document.getElementById(panelId)).toBeTruthy();

    fireEvent.click(btn);
    expect(btn.getAttribute('aria-expanded')).toBe('false');
    expect(document.getElementById(panelId)).toBeNull();
  });

  it('no se abre al pasar el ratón ni al recibir foco', () => {
    render(<PruebaN bench={bench()} />);
    const btn = screen.getByRole('button', { name: /^Comando de la / });

    // El foco por sí solo no abre: no hay apertura automática por `group-focus-within`.
    btn.focus();
    expect(document.activeElement).toBe(btn);
    expect(btn.getAttribute('aria-expanded')).toBe('false');

    // `mouseEnter` no evalúa pseudoclases CSS en jsdom; lo que se comprueba es que **no
    // existe** ningún manejador de ratón que abra el panel. La apertura por hover queda
    // descartada estructuralmente (ver la prueba de las clases más abajo).
    fireEvent.mouseEnter(btn.parentElement!);
    expect(btn.getAttribute('aria-expanded')).toBe('false');
  });

  it('no conserva reglas de apertura automática por hover ni por foco', () => {
    // Comprobación estructural: si alguien reintrodujera `group-hover` o
    // `group-focus-within`, el panel volvería a abrirse solo y el defecto UX volvería.
    const { container } = render(<PruebaN bench={bench()} />);
    const html = container.innerHTML;
    expect(html).not.toMatch(/group-hover/);
    expect(html).not.toMatch(/group-focus-within/);
  });

  it('Escape cierra el panel y devuelve el foco al botón «Comando»', () => {
    render(<PruebaN bench={bench()} />);
    const btn = abrirComando();
    expect(btn.getAttribute('aria-expanded')).toBe('true');

    fireEvent.keyDown(btn, { key: 'Escape' });
    expect(btn.getAttribute('aria-expanded')).toBe('false');
    expect(document.activeElement).toBe(btn);
  });

  it('un clic fuera cierra el panel', () => {
    render(<PruebaN bench={bench()} />);
    const btn = abrirComando();
    expect(btn.getAttribute('aria-expanded')).toBe('true');

    fireEvent.mouseDown(document.body);
    expect(btn.getAttribute('aria-expanded')).toBe('false');
  });

  it('el panel abierto deja «Copiar» accesible por teclado', () => {
    render(<PruebaN bench={bench({ steam_command: 'mangohud %command%' })} onCopy={vi.fn()} />);
    abrirComando();
    const copiar = screen.getByRole('button', { name: /Copiar/ });
    copiar.focus();
    expect(document.activeElement).toBe(copiar);
  });

  it('copia el comando al portapapeles', () => {
    const onCopy = vi.fn();
    const cmd = 'mesa_glthread=true mangohud %command%';
    render(<PruebaN bench={bench({ steam_command: cmd })} onCopy={onCopy} />);

    abrirComando();
    fireEvent.click(screen.getByRole('button', { name: /Copiar/ }));

    // Se copia el comando tal cual, sin el prefijo «Steam:» que solo es presentación.
    expect(onCopy).toHaveBeenCalledWith(cmd);
  });

  it('no ofrece copiar cuando Steam no tenía opciones: no habría nada válido que pegar', () => {
    render(<PruebaN bench={bench({ steam_command: '' })} onCopy={vi.fn()} />);
    abrirComando();
    expect(document.body.textContent).toContain('sin opciones de lanzamiento');
    expect(screen.queryByRole('button', { name: /Copiar/ })).toBeNull();
  });

  it('sin comando no ofrece botón de copiar', () => {
    render(<PruebaN bench={bench({ steam_command: null, launch_command: '' })} onCopy={vi.fn()} />);
    abrirComando();
    expect(screen.queryByRole('button', { name: /Copiar/ })).toBeNull();
  });

  it('sin handler de copia no pinta el botón', () => {
    render(<PruebaN bench={bench({ steam_command: 'x' })} />);
    abrirComando();
    expect(screen.queryByRole('button', { name: /Copiar/ })).toBeNull();
  });

  it('la variante compacto sólo pinta el número, sin botón «Comando»', () => {
    render(<PruebaN bench={bench({ number: 4 })} compacto />);
    expect(screen.getByText('Prueba 4')).toBeTruthy();
    expect(screen.queryByRole('button', { name: /Comando de la / })).toBeNull();
  });
});
