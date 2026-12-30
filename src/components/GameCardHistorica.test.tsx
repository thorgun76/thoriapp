import { prepararRenderConIdioma } from '../i18n/renderConIdioma';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, screen, waitFor, act } from '@testing-library/react';
import { GameCardHistorica } from './GameCardHistorica';
import type { JuegoConDatos } from '../lib/api';
import { api } from '../lib/api';
import { clearCoverCache } from '../hooks/useLocalCover';

const render = prepararRenderConIdioma();

// Sin cleanup el DOM se acumula entre tests y los roles se duplican.
afterEach(cleanup);

beforeEach(() => {
  clearCoverCache();
  // [INC-05] Por defecto el juego no tiene arte local en disco: la tarjeta cae al
  // CDN de Steam o al marcador. Cada test sobrescribe si le interesa.
  vi.spyOn(api, 'getLocalCover').mockResolvedValue(null);
});

afterEach(() => {
  vi.restoreAllMocks();
});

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
  it('intenta CDN si la imagen local no se decodifica', async () => {
    vi.spyOn(api, 'getLocalCover').mockResolvedValue('data:image/jpeg;base64,ROTA');
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    await waitFor(() => expect(img()?.getAttribute('src')).toContain('ROTA'));
    fireEvent.error(img()!);
    expect(img()?.getAttribute('src')).toContain('steamstatic');
    fireEvent.error(img()!);
    expect(img()).toBeNull();
  });

  it('muestra el nombre y el número de pruebas que resolvió Rust', () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    expect(screen.getByText('Deskrawl')).toBeTruthy();
    expect(screen.getByText('3 pruebas guardadas')).toBeTruthy();
  });

  it('singulariza cuando solo hay una prueba', () => {
    render(<GameCardHistorica juego={juego({ pruebas: 1, idsDePruebas: ['b1'] })} onVerPruebas={() => {}} />);
    expect(screen.getByText('1 prueba guardada')).toBeTruthy();
  });

  it('usa la carátula de Steam cuando el AppID está acreditado', async () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    // Primero se resuelve el arte local (aquí no hay); después cae al CDN.
    await waitFor(() =>
      expect(img()?.getAttribute('src')).toContain('/steam/apps/4623570/')
    );
  });

  it('la escala de grises va solo en la imagen, no en la tarjeta', async () => {
    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    await waitFor(() => expect(img()).toBeTruthy());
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

  it('si la carátula falla, cae al marcador en vez de dejar el hueco roto', async () => {
    const { container } = render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
    await waitFor(() => expect(img()).toBeTruthy());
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

  // ---------------------------------------------------------------------------
  // INC-05: carátula local de Steam y nombre visible con mayúsculas.
  // ---------------------------------------------------------------------------

  it('reutiliza la portada local de Steam antes que el CDN', async () => {
    // Steam sí conserva arte local de Deskrawl en `appcache/librarycache`.
    const local = 'data:image/jpeg;base64,LOCAL';
    vi.spyOn(api, 'getLocalCover').mockResolvedValue(local);

    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);

    await waitFor(() => expect(img()?.getAttribute('src')).toBe(local));
    // El CDN no se usa cuando hay arte local.
    expect(img()?.getAttribute('src')).not.toContain('steamstatic.com');
  });

  it('pide la portada local con el descriptor mínimo de Steam acreditado', async () => {
    const spy = vi.spyOn(api, 'getLocalCover').mockResolvedValue('data:image/jpeg;base64,LOCAL');

    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);

    await waitFor(() =>
      expect(spy).toHaveBeenCalledWith('steam', 4623570, undefined, undefined)
    );
  });

  it('sin arte local cae a la carátula del CDN de Steam', async () => {
    vi.spyOn(api, 'getLocalCover').mockResolvedValue(null);

    render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);

    await waitFor(() =>
      expect(img()?.getAttribute('src')).toContain('/steam/apps/4623570/')
    );
  });

  it('sin AppID acreditado no consulta la portada local', async () => {
    const spy = vi.spyOn(api, 'getLocalCover').mockResolvedValue(null);

    render(
      <GameCardHistorica
        juego={juego({ appid: null, clave: 'name:vintage story', etiqueta: 'Vintage Story' })}
        onVerPruebas={() => {}}
      />
    );

    await waitFor(() => expect(img()).toBeNull());
    expect(spy).not.toHaveBeenCalled();
  });

  it('muestra el nombre con las mayúsculas originales que resolvió Rust', () => {
    // `etiqueta` es el nombre visible (`Deskrawl`), no la versión normalizada (`deskrawl`)
    // que se usaba para agrupar.
    render(<GameCardHistorica juego={juego({ etiqueta: 'Deskrawl' })} onVerPruebas={() => {}} />);
    expect(screen.getByText('Deskrawl')).toBeTruthy();
    expect(screen.queryByText('deskrawl')).toBeNull();
  });
});


it('VIS-01: no desplaza el marcador con una portada todavía no cargada', async () => {
  const { container } = render(<GameCardHistorica juego={juego()} onVerPruebas={() => {}} />);
  const alternativa = () => container.querySelector('[data-caratula="alternativa"]');
  await waitFor(() => expect(img()).toBeTruthy());
  expect(img()?.style.visibility).toBe('hidden');
  expect(alternativa()).toBeTruthy();
  fireEvent.load(img()!);
  expect(img()?.style.visibility).toBe('visible');
  expect(alternativa()).toBeNull();
});


it('8.E.2.B: la tarjeta histórica conserva identidad y foco al localizar sus recuentos', () => {
  const j = juego({ appid: null, pruebas: 1, comparaciones: 2, idsDePruebas: ['b1'], idsDeComparaciones: ['c1', 'c2'] });
  const onVerPruebas = vi.fn();
  const { store } = render(<GameCardHistorica juego={j} onVerPruebas={onVerPruebas} />);
  const card = screen.getByRole('button', { name: 'Deskrawl: 1 prueba guardada · 2 comparaciones guardadas. Ver pruebas' });
  card.focus();
  act(() => store.setPreference('en'));
  expect(screen.getByRole('button', { name: 'Deskrawl: 1 saved benchmark · 2 saved comparisons. View benchmarks' })).toBe(card);
  expect(document.activeElement).toBe(card);
  expect(api.getLocalCover).not.toHaveBeenCalled();
  fireEvent.click(card);
  expect(onVerPruebas).toHaveBeenCalledWith(j);
});
