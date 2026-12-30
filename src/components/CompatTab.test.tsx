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
