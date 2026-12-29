import { act, screen } from '@testing-library/react';
import ReactDOM from 'react-dom/client';
import type { Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useIdioma } from './i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from './i18n/idioma';
import { montar } from './main';

let romper = false;
vi.mock('./App', () => ({
  default: function AppDePrueba() {
    const { t } = useIdioma();
    if (romper) throw new Error('fallo de App');
    return <p>{t('startup.loading', { app: 'Thoriapp' })}</p>;
  },
}));

let originalLang: string;
let root: Root | undefined;
beforeEach(() => {
  originalLang = document.documentElement.lang;
  localStorage.clear();
  romper = false;
  document.body.innerHTML = '<div id="root" inert></div>';
  const createRoot = ReactDOM.createRoot;
  vi.spyOn(ReactDOM, 'createRoot').mockImplementation((element, options) => {
    root = createRoot(element, options);
    return root;
  });
});
afterEach(() => {
  if (root) act(() => root?.unmount());
  root = undefined;
  vi.restoreAllMocks();
  localStorage.clear();
  document.body.replaceChildren();
  document.documentElement.lang = originalLang;
});

describe('8.C: integración en el montaje real', () => {
  it('entrega a App el contexto del arranque sin releer almacenamiento ni remontar', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
    const store = createLanguageStore();
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'en');
    const montada = vi.fn();
    const error = vi.fn();
    act(() => montar(montada, error, store));
    const node = screen.getByText('Iniciando Thoriapp');
    expect(montada).toHaveBeenCalled();
    expect(error).not.toHaveBeenCalled();
    act(() => store.setPreference('en'));
    expect(screen.getByText('Starting Thoriapp')).toBe(node);
    expect(document.documentElement.lang).toBe('en');
  });

  it('mantiene la barrera principal activa y localiza su aviso si falla App', () => {
    const log = vi.spyOn(console, 'error').mockImplementation(() => {});
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'en');
    const store = createLanguageStore();
    romper = true;
    const montada = vi.fn();
    const error = vi.fn(() => document.getElementById('root')?.removeAttribute('inert'));
    act(() => montar(montada, error, store));
    expect(screen.getByRole('alert').textContent).toBe('Could not display Thoriapp. Close and reopen the application.');
    expect(error).toHaveBeenCalled();
    expect(montada).not.toHaveBeenCalled();
    expect(log).toHaveBeenCalled();
    act(() => store.setPreference('es'));
    expect(screen.getByRole('alert').textContent).toBe('No se pudo mostrar Thoriapp. Cierra y vuelve a abrir la aplicación.');
  });
});
