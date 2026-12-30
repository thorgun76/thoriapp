import { beforeEach, afterEach } from 'vitest';
import { render as renderRTL, cleanup, type RenderOptions } from '@testing-library/react';
import type { ReactElement, ReactNode } from 'react';
import { ProveedorIdioma } from './ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from './idioma';

// Cada suite conserva el aislamiento del idioma y utiliza el proveedor real.
export function prepararRenderConIdioma() {
  let previous: string | null;
  let lang: string;
  beforeEach(() => {
    previous = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    lang = document.documentElement.lang;
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
  });
  afterEach(() => {
    cleanup();
    if (previous === null) localStorage.removeItem(LANGUAGE_STORAGE_KEY);
    else localStorage.setItem(LANGUAGE_STORAGE_KEY, previous);
    document.documentElement.lang = lang;
  });
  return (ui: ReactElement, options?: Omit<RenderOptions, 'wrapper'>) => {
    const store = createLanguageStore();
    const wrapper = ({ children }: { children: ReactNode }) => <ProveedorIdioma store={store}>{children}</ProveedorIdioma>;
    return { ...renderRTL(ui, { ...options, wrapper }), store };
  };
}
