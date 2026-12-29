import { memo, StrictMode } from 'react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ProveedorIdioma, useIdioma } from './ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from './idioma';

let originalLang: string;
let idiomas: readonly string[];
beforeEach(() => {
  originalLang = document.documentElement.lang;
  localStorage.clear();
  idiomas = ['es-ES'];
  vi.spyOn(navigator, 'languages', 'get').mockImplementation(() => idiomas);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  document.documentElement.lang = originalLang;
});

const Consumidor = memo(function Consumidor() {
  const { t, preference, persistence, setPreference } = useIdioma();
  return <>
    <p>{t('startup.loading', { app: 'Thoriapp' })}</p>
    <output>{preference}:{persistence}</output>
    <button onClick={() => setPreference('en')}>en</button>
    <button onClick={() => setPreference('auto')}>auto</button>
  </>;
});

describe('8.C: contexto reactivo', () => {
  it('usa la instancia inicial, cambia sin remontar un consumidor memoizado y actualiza lang', () => {
    const store = createLanguageStore();
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'en'); // No releer al montar.
    render(<StrictMode><ProveedorIdioma store={store}><Consumidor /></ProveedorIdioma></StrictMode>);
    const original = screen.getByText('Iniciando Thoriapp');
    fireEvent.click(screen.getByRole('button', { name: 'en' }));
    expect(screen.getByText('Starting Thoriapp')).toBe(original);
    expect(document.documentElement.lang).toBe('en');
    expect(screen.getByText('en:saved')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'auto' }));
    expect(screen.getByText('Iniciando Thoriapp')).toBe(original);
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('auto');
  });

  it('reacciona a languagechange solo en automático y limpia el listener al desmontar', () => {
    const store = createLanguageStore();
    const view = render(<StrictMode><ProveedorIdioma store={store}><Consumidor /></ProveedorIdioma></StrictMode>);
    idiomas = ['en-US'];
    act(() => window.dispatchEvent(new Event('languagechange')));
    expect(screen.getByText('Starting Thoriapp')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'en' }));
    idiomas = ['es-ES'];
    act(() => window.dispatchEvent(new Event('languagechange')));
    expect(screen.getByText('Starting Thoriapp')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'auto' }));
    expect(screen.getByText('Iniciando Thoriapp')).toBeTruthy();
    view.unmount();
    idiomas = ['en-US'];
    window.dispatchEvent(new Event('languagechange'));
    expect(store.getSnapshot().language).toBe('es');
  });

  it('mantiene la interfaz reactiva cuando falla el almacenamiento', () => {
    vi.spyOn(window, 'localStorage', 'get').mockImplementation(() => { throw new Error('denegado'); });
    render(<ProveedorIdioma store={createLanguageStore()}><Consumidor /></ProveedorIdioma>);
    fireEvent.click(screen.getByRole('button', { name: 'en' }));
    expect(screen.getByText('Starting Thoriapp')).toBeTruthy();
    expect(screen.getByText('en:unavailable')).toBeTruthy();
  });
});
