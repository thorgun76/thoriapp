import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, screen } from '@testing-library/react';
import { PruebasHistoricas, proyectarPruebas } from './PruebasHistoricas';
import type { Benchmark } from '../lib/types';
import type { JuegoConDatos } from '../lib/api';

const render = prepararRenderConIdioma();

afterEach(cleanup);

/** Grabación con la forma real que devuelve el backend. */
const bench = (id: string, extra: Partial<Benchmark> = {}): Benchmark => ({
  id,
  profile_id: 'p1',
  game_name: 'Deskrawl',
  appid: 4623570,
  timestamp: '2026-11-01T10:00:00',
  duration_seconds: 120,
  duracion_medida: 120,
  avg_fps: 60,
  fps_1_percent_low: 50,
  fps_0_1_percent_low: 40,
  max_fps: 75,
  min_fps: 35,
  frame_time_avg: 16.6,
  frame_time_1_percent_high: 25,
  total_frames: 7200,
  notes: null,
  launch_command: 'gamemoderun %command%',
  ...extra,
});

const juego = (extra: Partial<JuegoConDatos> = {}): JuegoConDatos => ({
  clave: 'appid:4623570',
  etiqueta: 'Deskrawl',
  appid: 4623570,
  identidad: ['steam:4623570'],
  fuentes: ['pruebas'],
  pruebas: 2,
  comparaciones: 0,
  perfiles: 0,
  idsDePruebas: ['b1', 'b2'],
  idsDeComparaciones: [],
  idsDePerfiles: [],
  asignacionSegura: true,
  instalacion: 'no_encontrado',
  aviso: '',
  ...extra,
});

const baseProps = {
  juego: juego(),
  pruebas: [] as Benchmark[],
  faltan: 0,
  duplicados: [] as string[],
  cargando: false,
  error: null as string | null,
  onAbrirDetalle: () => {},
  onVolver: () => {},
};

describe('proyectarPruebas', () => {
  it('selecciona exactamente los ids pedidos, sin comparar nombres', () => {
    const historial = [bench('b1'), bench('b2'), bench('otro')];
    const r = proyectarPruebas(['b2', 'b1'], historial);
    expect(r.pruebas.map((b) => b.id).sort()).toEqual(['b1', 'b2']);
    expect(r.faltan).toBe(0);
    expect(r.duplicados).toEqual([]);
  });

  it('dos juegos con el mismo nombre no se mezclan: manda el id', () => {
    // Mismo `game_name` y mismo `appid`: solo el id distingue la pertenencia, y esa la
    // decidió Rust. Aquí no se adivina por nombre.
    const historial = [bench('b1'), bench('de-otro-juego')];
    const r = proyectarPruebas(['b1'], historial);
    expect(r.pruebas).toHaveLength(1);
    expect(r.pruebas[0].id).toBe('b1');
  });

  it('un id pedido repetido no produce filas duplicadas', () => {
    const r = proyectarPruebas(['b1', 'b1', 'b2'], [bench('b1'), bench('b2')]);
    expect(r.pruebas).toHaveLength(2);
  });

  it('un id que ya no existe se cuenta como faltante, no se inventa', () => {
    const r = proyectarPruebas(['b1', 'borrada'], [bench('b1')]);
    expect(r.pruebas.map((b) => b.id)).toEqual(['b1']);
    expect(r.faltan).toBe(1);
  });

  it('un id duplicado en el historial no se pinta: no se elige uno al azar', () => {
    const r = proyectarPruebas(['b1'], [bench('b1'), bench('b1')]);
    expect(r.pruebas).toHaveLength(0);
    expect(r.duplicados).toEqual(['b1']);
  });

  it('ordena por fecha descendente para leer lo más reciente primero', () => {
    const r = proyectarPruebas(
      ['vieja', 'nueva'],
      [bench('vieja', { timestamp: '2026-01-01T10:00:00' }), bench('nueva', { timestamp: '2026-12-01T10:00:00' })]
    );
    expect(r.pruebas[0].id).toBe('nueva');
  });

  it('una lista vacía de ids no devuelve nada y no inventa faltantes', () => {
    const r = proyectarPruebas([], [bench('b1')]);
    expect(r.pruebas).toEqual([]);
    expect(r.faltan).toBe(0);
  });

  it('registros añadidos después no se cuelan en la lista', () => {
    // El inventario se construyó con dos ids; luego se graba otra prueba del mismo juego.
    const r = proyectarPruebas(['b1', 'b2'], [bench('b1'), bench('b2'), bench('b3')]);
    expect(r.pruebas.map((b) => b.id)).toEqual(['b1', 'b2']);
  });
});

describe('PruebasHistoricas', () => {
  it('dice que el juego no aparece en la biblioteca sin afirmar que esté desinstalado', () => {
    render(<PruebasHistoricas {...baseProps} />);
    expect(screen.getByText(/no aparece en tu biblioteca/i)).toBeTruthy();
    // «No detectado» es todo lo que consta; decir «desinstalado» sería una afirmación.
    expect(screen.queryByText(/desinstalad/i)).toBeNull();
  });

  it('lista las pruebas y abre el detalle de la pulsada', () => {
    const onAbrirDetalle = vi.fn();
    const b = bench('b1', { timestamp: '2026-11-01T10:00:00' });
    render(
      <PruebasHistoricas {...baseProps} pruebas={[b]} faltan={0} onAbrirDetalle={onAbrirDetalle} />
    );
    fireEvent.click(screen.getByRole('button', { name: /Ver el detalle/i }));
    expect(onAbrirDetalle).toHaveBeenCalledWith(b);
  });

  it('sin pruebas lo dice, sin dejar la vista en blanco', () => {
    render(<PruebasHistoricas {...baseProps} />);
    expect(screen.getByText(/No hay pruebas que mostrar/i)).toBeTruthy();
  });

  it('un error de lectura se anuncia como tal', () => {
    render(<PruebasHistoricas {...baseProps} error="archivo ilegible" />);
    const alerta = screen.getByRole('alert');
    expect(alerta.textContent).toContain('archivo ilegible');
  });

  it('avisa cuando el contador no cuadra con lo que se ve', () => {
    render(<PruebasHistoricas {...baseProps} pruebas={[bench('b1')]} faltan={2} />);
    expect(screen.getByText(/Faltan 2 de las pruebas/i)).toBeTruthy();
  });

  it('avisa del id duplicado en el historial en vez de elegir uno', () => {
    render(<PruebasHistoricas {...baseProps} duplicados={['b1']} />);
    expect(screen.getByText(/identificador repetido/i)).toBeTruthy();
  });

  it('no ofrece Medir, Optimizar, Lanzar ni borrar', () => {
    render(<PruebasHistoricas {...baseProps} pruebas={[bench('b1')]} />);
    expect(screen.queryByText(/^Medir$/i)).toBeNull();
    expect(screen.queryByText(/Optimizar/i)).toBeNull();
    expect(screen.queryByText(/Lanzar/i)).toBeNull();
    expect(screen.queryByText(/Eliminar/i)).toBeNull();
    expect(screen.queryByText(/Borrar/i)).toBeNull();
  });

  it('vuelve atrás con el botón de volver', () => {
    const onVolver = vi.fn();
    render(<PruebasHistoricas {...baseProps} onVolver={onVolver} />);
    fireEvent.click(screen.getByRole('button', { name: /Volver/i }));
    expect(onVolver).toHaveBeenCalledTimes(1);
  });
});
