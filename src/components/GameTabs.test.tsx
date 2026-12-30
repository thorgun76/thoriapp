import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render as renderRTL, screen } from '@testing-library/react';
import { GAME_TABS, GameTabs } from './GameTabs';
import { translator } from '../i18n/recursos';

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


describe('GameTabs', () => {
  it('pinta una pestaña compacta por sección y conserva su resumen accesible', () => {
    render(<GameTabs view="recommendations" onSelect={() => {}} />);

    const tabs = screen.getAllByRole('tab');
    expect(tabs).toHaveLength(GAME_TABS.length);
    expect(screen.getByText('Compatibilidad')).toBeTruthy();
    expect(screen.getByText('Optimización')).toBeTruthy();
    // El resumen no aumenta la altura de la cabecera pero sigue siendo accesible.
    expect(screen.getByText(/anti-cheat y ProtonDB/i).classList.contains('sr-only')).toBe(true);
    expect(screen.getByText(/ajustes avanzados/i).classList.contains('sr-only')).toBe(true);
    expect(tabs[0].getAttribute('title')).toBe(translator('es')(GAME_TABS[0].hint));
    expect(tabs[1].getAttribute('title')).toBe(translator('es')(GAME_TABS[1].hint));
    const lista = screen.getByRole('tablist');
    expect(lista.classList.contains('flex-wrap')).toBe(true);
    expect(lista.classList.contains('grid-cols-2')).toBe(false);
    expect(lista.classList.contains('max-w-full')).toBe(true);
  });

  it('marca como seleccionada solo la pestaña activa', () => {
    render(<GameTabs view="compatibility" onSelect={() => {}} />);

    const [compat, optim] = screen.getAllByRole('tab');
    expect(compat.getAttribute('aria-selected')).toBe('true');
    expect(optim.getAttribute('aria-selected')).toBe('false');
  });

  it('refuerza solo la tarjeta activa con borde de color y fondo teñido', () => {
    render(<GameTabs view="recommendations" onSelect={() => {}} />);

    const [compat, optim] = screen.getAllByRole('tab');
    // La activa: borde de 2 px a color, fondo teñido y cursor de dedo. El halo y el
    // degradado se quitaron para aligerar la navegación; el tinte sigue marcando cuál está
    // seleccionada, junto con el borde, que no comparte la inactiva.
    expect(optim.className).toMatch(/border-2/);
    expect(optim.className).toMatch(/border-action/);
    expect(optim.className).toMatch(/bg-action\/10/);
    expect(optim.className).toMatch(/cursor-pointer/);
    // La inactiva: borde discreto, y el morado solo al pasar el ratón.
    expect(compat.className).toMatch(/border-\[var\(--border\)\]/);
    expect(compat.className).toMatch(/hover:border-action/);
    expect(optim.className).not.toMatch(/hover:border-action/);
  });

  it('avisa del id de la pestaña pulsada', () => {
    const onSelect = vi.fn();
    render(<GameTabs view="compatibility" onSelect={onSelect} />);

    fireEvent.click(screen.getByText('Optimización'));

    expect(onSelect).toHaveBeenCalledWith('recommendations');
  });
});

it('localiza pestañas y ayudas sin remontar ni modificar selección o destino', () => {
  const onSelect = vi.fn();
  const { store } = render(<GameTabs view="compatibility" onSelect={onSelect} />);
  const [compat, optim] = screen.getAllByRole('tab');
  compat.focus();
  act(() => store.setPreference('en'));
  expect(screen.getByRole('tablist', { name: 'Game sections' })).toBeTruthy();
  expect(screen.getByText('Compatibility').closest('button')).toBe(compat);
  expect(screen.getByText('Optimization').closest('button')).toBe(optim);
  expect(compat.title).toBe('Requirements, anti-cheat and ProtonDB');
  expect(screen.getByText('Performance, FPS and advanced settings').classList.contains('sr-only')).toBe(true);
  expect(document.activeElement).toBe(compat);
  expect(compat.getAttribute('aria-selected')).toBe('true');
  expect(onSelect).not.toHaveBeenCalled();
  fireEvent.click(optim);
  expect(onSelect).toHaveBeenCalledWith('recommendations');
  act(() => store.setPreference('es'));
  expect(screen.getByText('Compatibilidad').closest('button')).toBe(compat);
});
