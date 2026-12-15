import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { GameCardHistorica } from './GameCardHistorica';
import type { JuegoConDatos } from '../lib/api';

afterEach(cleanup);

/** Juego histórico mínimo, con la forma que devuelve Rust. */
const juego = (extra: Partial<JuegoConDatos> = {}): JuegoConDatos => ({
  clave: 'appid:4623570',
  etiqueta: 'Deskrawl',
  appid: 4623570,
  identidad: ['steam:4623570'],
  fuentes: ['pruebas'],
  pruebas: 3,
  comparaciones: 0,
  perfiles: 0,
  idsDePruebas: ['b1', 'b2', 'b3'],
  idsDeComparaciones: [],
  idsDePerfiles: [],
  asignacionSegura: true,
  instalacion: 'no_encontrado',
  aviso: '',
  ...extra,
});

const img = () => document.querySelector('img');

describe('GameCardHistorica', () => {
  it('muestra el nombre y el número de pruebas que resolvió Rust', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    expect(screen.getByText('Deskrawl')).toBeTruthy();
    expect(screen.getByText('3 pruebas guardadas')).toBeTruthy();
  });

  it('singulariza cuando solo hay una prueba', () => {
    render(<GameCardHistorica juego={juego({ pruebas: 1, idsDePruebas: ['b1'] })} onVerPruebas={() => {}} />);
    expect(screen.getByText('1 prueba guardada')).toBeTruthy();
  });

  it('usa la carátula de Steam cuando el AppID está acreditado', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    expect(img()?.getAttribute('src')).toContain('/steam/apps/4623570/');
  });

  it('la escala de grises va solo en la imagen, no en la tarjeta', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    // La tarjeta no se atenúa ni se desatura: sigue siendo interactiva y con color.
    expect(img()?.className).toContain('grayscale');
    const boton = screen.getByRole('button');
    expect(boton.className).not.toContain('grayscale');
    expect(boton.className).not.toContain('opacity-');
  });

  it('sin AppID acreditado no inventa carátula: cae al marcador', () => {
    // Un juego externo o agrupado por nombre no tiene AppID: pedir la carátula de Steam
    // sería atribuirle la de otro juego.
    const { container } = render(
      <GameCardHistorica juego={juego({ appid: null, clave: 'lutris:x', etiqueta: 'Vintage Story' })} onVerPruebas={() => {}} />
    );
    expect(img()).toBeNull();
    expect(container.querySelector('svg')).toBeTruthy();
  });

  it('si la carátula falla, cae al marcador en vez de dejar el hueco roto', () => {
    const { container } = render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    fireEvent.error(img()!);
    expect(img()).toBeNull();
    expect(container.querySelector('svg')).toBeTruthy();
  });

  it('no ofrece acciones que no existen sin el juego instalado', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    // Ni «Optimizar», ni lanzar, ni copia rápida de perfil.
    expect(screen.queryByText(/Optimizar/i)).toBeNull();
    expect(screen.queryByText(/Lanzar/i)).toBeNull();
    expect(screen.queryByText(/Copiar/i)).toBeNull();
  });

  it('no inventa un badge de lanzador', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    // La biblioteca histórica no sabe con qué lanzador se instaló: no se pinta ninguno.
    expect(screen.queryByText('Steam')).toBeNull();
    expect(screen.queryByText('Lutris')).toBeNull();
    expect(screen.queryByText('Heroic')).toBeNull();
  });

  it('al pulsarla pide las pruebas de ese juego', () => {
    const onVerPruebas = vi.fn();
    const j = juego();
    render(<GameCardHistorica juego={j} onVerPruebas={onVerPruebas} />);
    fireEvent.click(screen.getByRole('button'));
    expect(onVerPruebas).toHaveBeenCalledTimes(1);
    expect(onVerPruebas).toHaveBeenCalledWith(j);
  });

  it('es accesible por teclado con un nombre que dice qué hace', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    const boton = screen.getByRole('button');
    // `type="button"` evita que un Enter dentro de un formulario envíe el formulario.
    expect(boton.getAttribute('type')).toBe('button');
    const etiqueta = boton.getAttribute('aria-label') ?? '';
    expect(etiqueta).toContain('Deskrawl');
    expect(etiqueta).toContain('3 pruebas guardadas');
    expect(etiqueta.toLowerCase()).toContain('ver pruebas');
  });

  it('el rótulo «Ver pruebas» es decorativo: el nombre accesible lo da la tarjeta', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    // Si el rótulo contara, el lector de pantalla anunciaría el texto dos veces.
    expect(screen.getAllByText('Ver pruebas')[0].closest('[aria-hidden="true"]')).toBeTruthy();
  });
});
