import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, render as renderRTL, screen } from '@testing-library/react';
import { CompatTab } from './CompatTab';
import type { AntiCheatInfo, Game, GameInfo, GameRules } from '../lib/types';

vi.mock('../lib/api', () => ({ api: { openUrl: vi.fn().mockResolvedValue(undefined) } }));

import { ProveedorIdioma } from '../i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from '../i18n/idioma';
import type { ReactElement } from 'react';

let originalLang: string;
let originalPreference: string | null;
beforeEach(() => {
  originalLang = document.documentElement.lang;
  originalPreference = localStorage.getItem(LANGUAGE_STORAGE_KEY);
  localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
});
afterEach(() => {
  cleanup();
  if (originalPreference === null) localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  else localStorage.setItem(LANGUAGE_STORAGE_KEY, originalPreference);
  document.documentElement.lang = originalLang;
});
function render(ui: ReactElement) {
  const store = createLanguageStore();
  const result = renderRTL(ui, { wrapper: ({ children }) => <ProveedorIdioma store={store}>{children}</ProveedorIdioma> });
  return { ...result, store };
}


const game = { appid: 2807960, name: 'Battlefield 6' } as Game;
const rules = { name: 'Battlefield 6', appid: 2807960, bottleneck: '', summary: '', params: [], tips: [], has_rules: false } as GameRules;
const info: GameInfo = { name: 'Battlefield 6', native: false, tier: 'borked', errors: [] };

function renderTab(antiCheat: AntiCheatInfo | null) {
  return render(
    <CompatTab
      current={game}
      rules={rules}
      info={info}
      engine={null}
      antiCheat={antiCheat}
    />
  );
}

describe('CompatTab: anti-cheat', () => {
  it('muestra el bloqueo cuando el anti-cheat lo impide', () => {
    renderTab({
      status: 'Denied',
      anticheats: ['EA anticheat'],
      reference: 'https://example.com/bf',
    });

    // «Anti-cheat» sale dos veces: el título de la tarjeta y el índice de secciones.
    expect(screen.getAllByText('Anti-cheat').length).toBeGreaterThan(0);
    expect(screen.getByRole('heading', { name: 'Anti-cheat' })).toBeTruthy();
    expect(screen.getByText('Bloqueado por el anti-cheat')).toBeTruthy();
    expect(screen.getByText(/Usa: EA anticheat/)).toBeTruthy();
    // Y deja claro que ningún ajuste lo arregla.
    expect(screen.getByText(/No hay nada que configurar/)).toBeTruthy();
    expect(screen.getByText(/Ver la fuente/)).toBeTruthy();
  });

  it('avisa, sin bloquear, cuando funciona sin soporte oficial', () => {
    renderTab({ status: 'Running', anticheats: ['Easy Anti-Cheat'] });

    expect(screen.getByText('Funciona, sin soporte oficial')).toBeTruthy();
    expect(screen.queryByText(/No hay nada que configurar/)).toBeNull();
  });

  it('sin datos lo dice en vez de dar el juego por bueno', () => {
    renderTab(null);

    expect(screen.getByText('Sin datos')).toBeTruthy();
  });

  it('el tier de ProtonDB se muestra en español', () => {
    renderTab(null);

    expect(screen.getByText('No funciona')).toBeTruthy();
  });

  it('un juego sin reportes se enseña como «Pendiente» y en gris, no como roto', () => {
    const pending = { ...info, tier: 'pending' };
    render(<CompatTab current={game} rules={rules} info={pending} engine={null} antiCheat={null} />);

    const valor = screen.getByText('Pendiente');
    expect(valor).toBeTruthy();
    // Rojo está reservado a «no funciona»: falta de datos no es un fallo.
    expect(valor.style.color).toBe('var(--text-muted)');
  });
});

it('localiza el índice de compatibilidad sin cambiar los destinos', () => {
  const { store, container } = renderTab(null);
  const destino = container.querySelector('#sec-requisitos');
  const boton = screen.getByRole('button', { name: 'Requisitos' });
  act(() => store.setPreference('en'));
  expect(screen.getByRole('button', { name: 'Requirements' })).toBe(boton);
  expect(screen.getByRole('button', { name: 'Information' })).toBeTruthy();
  expect(container.querySelector('#sec-requisitos')).toBe(destino);
});

describe('[8E-C] compatibilidad bilingüe', () => {
  it('traduce etiquetas, errores de presentación y anti-cheat sin reinterpretar fuentes', () => {
    const raw = 'Steam: fallo de consulta {detail}';
    const item: GameInfo = { ...info, native: undefined, tier: 'pending', total: 12345, confidence: 'strong', errors: [raw] };
    const { store } = render(<CompatTab current={game} rules={{ ...rules, bottleneck: 'CPU original', summary: 'Resumen original' }}
      info={item} engine={{ name: 'Unreal Engine', version: '5.1', api: 'dx12' }}
      antiCheat={{ status: 'Denied', anticheats: ['EA anticheat'], note: 'Nota original {count}', reference: 'https://areweanticheatyet.com/' }} />);
    expect(screen.getByText('Desconocida')).toBeTruthy();
    expect(screen.queryByText('Requiere Proton')).toBeNull();
    expect(screen.getByText('12.345')).toBeTruthy();
    expect(screen.getByText('Bloqueado por el anti-cheat')).toBeTruthy();
    const details = screen.getByText('No se pudieron obtener algunos datos del juego').closest('details')!;
    details.open = true;
    act(() => store.setPreference('en'));
    expect(screen.getByRole('heading', { name: 'Game information' })).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'ProtonDB compatibility' })).toBeTruthy();
    expect(screen.getByText('Unknown')).toBeTruthy();
    expect(screen.queryByText('Requires Proton')).toBeNull();
    expect(screen.getByText('Pending')).toBeTruthy();
    expect(screen.getByText('12,345')).toBeTruthy();
    expect(screen.getByText('High')).toBeTruthy();
    expect(screen.getByText('DX12')).toBeTruthy();
    expect(screen.getByText('Blocked by anti-cheat')).toBeTruthy();
    expect(screen.getByText('Uses: EA anticheat')).toBeTruthy();
    expect(screen.getByText('Last known change: Nota original {count}')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'View source' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'View on ProtonDB' })).toBeTruthy();
    expect(screen.getByText('Some game information could not be retrieved').closest('details')).toBe(details);
    expect(details.open).toBe(true);
    expect(screen.getByText(raw)).toBeTruthy();
    expect(screen.getByText('CPU original')).toBeTruthy();
    expect(screen.getByText('Resumen original')).toBeTruthy();
    expect(screen.getByText('2807960')).toBeTruthy();
  });

  it.each([
    [true, 'Native Linux'], [false, 'Requires Proton'], [null, 'Unknown'],
  ] as const)('distingue ejecución %s con el valor original de Steam', (native, expected) => {
    const item = { ...info, native } as unknown as GameInfo; // serde serializa Option::None como null.
    const { store } = render(<CompatTab current={game} rules={rules} info={item} engine={null} antiCheat={null} />);
    act(() => store.setPreference('en'));
    expect(screen.getByText(expected)).toBeTruthy();
  });

  it('conserva tier y confianza nuevos, y diferencia cero conocido de ausencia', () => {
    const item = { ...info, tier: 'NewTier', total: 0, confidence: 'OriginalConfidence' };
    const { store, rerender } = render(<CompatTab current={game} rules={rules} info={item} engine={null} antiCheat={null} />);
    act(() => store.setPreference('en'));
    expect(screen.getByText('NewTier')).toBeTruthy();
    expect(screen.getByText('Unrecognized tier; the original value is shown.')).toBeTruthy();
    expect(screen.getByText('OriginalConfidence')).toBeTruthy();
    expect(screen.getByText('Reports').nextElementSibling?.textContent).toBe('0');
    rerender(<CompatTab current={game} rules={rules} info={{ ...item, total: undefined }} engine={null} antiCheat={null} />);
    expect(screen.queryByText('Reports')).toBeNull();
  });

  it('muestra la carga de Proton Pulse sin inventar una tarjeta de resultados vacía', () => {
    const props = { current: game, rules, info, engine: null, antiCheat: null };
    const { store, rerender } = render(<CompatTab {...props} protonPulse={null} protonPulseLoading />);
    expect(screen.getByText('Buscando reportes de tu GPU…')).toBeTruthy();
    act(() => store.setPreference('en'));
    expect(screen.getByText('Looking for reports for your GPU…')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Reports for your GPU' })).toBeTruthy();
    rerender(<CompatTab {...props} protonPulse={null} protonPulseLoading={false} />);
    expect(screen.queryByRole('heading', { name: 'Proton Pulse reports' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Reports for your GPU' })).toBeNull();
  });
});
