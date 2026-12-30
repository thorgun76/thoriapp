import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render as renderRTL, screen } from '@testing-library/react';
import type { ReactElement } from 'react';
import { ProveedorIdioma } from '../i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from '../i18n/idioma';
import { Topbar, gpuModel, shortGpu } from './Topbar';

let originalLang: string;
beforeEach(() => { originalLang = document.documentElement.lang; });
afterEach(() => {
  cleanup();
  localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  document.documentElement.lang = originalLang;
});

function render(ui: ReactElement) {
  localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
  const store = createLanguageStore();
  return renderRTL(ui, { wrapper: ({ children }) => <ProveedorIdioma store={store}>{children}</ProveedorIdioma> });
}

describe('gpuModel', () => {
  it('quita la anotación del driver entre paréntesis', () => {
    expect(gpuModel('AMD Radeon RX 6800 XT (RADV NAVI21)')).toBe('RX 6800 XT');
  });

  it('quita el sufijo de Vulkan y el fabricante', () => {
    expect(gpuModel('NVIDIA GeForce RTX 3070/PCIe/SSE2')).toBe('RTX 3070');
  });

  it('no confunde el (R) de Intel con una anotación del driver', () => {
    // Cortar por el primer paréntesis dejaría «Intel» a secas.
    expect(gpuModel('Intel(R) UHD Graphics 630')).toBe('UHD Graphics 630');
  });

  it('deja intacto un nombre sin ruido', () => {
    expect(gpuModel('Intel Arc A770 Graphics')).toBe('Arc A770 Graphics');
  });

  it('con un nombre vacío no inventa nada', () => {
    expect(gpuModel('')).toBe('');
  });
});

describe('shortGpu', () => {
  it('deja el modelo si empieza por una familia conocida', () => {
    expect(shortGpu('RX 6800 XT')).toBe('RX 6800 XT');
    expect(shortGpu('Arc A770 Graphics')).toBe('Arc A770 Graphics');
  });

  it('deja entero un modelo de familia conocida', () => {
    expect(shortGpu('UHD Graphics 630')).toBe('UHD Graphics 630');
  });

  it('recorta a dos palabras el resto', () => {
    expect(shortGpu('Mesa zink Vulkan 1.4')).toBe('Mesa zink');
  });
});

describe('Topbar: contador trasladado al sidebar', () => {
  const props = {
    query: '',
    suggestions: [],
    showSuggestions: false,
    scanningLaunchers: false,
    hardware: null,
    onQueryChange: () => {},
    onFocus: () => {},
    onBlur: () => {},
    onPickSuggestion: () => {},
  };

  it('no muestra un contador redundante sin búsqueda', () => {
    const { container } = render(<Topbar {...props} />);
    expect(container.querySelector('input')).toBeTruthy();
    expect(container.textContent).not.toMatch(/\d+ juegos/);
  });

  it('conserva la búsqueda sin contador filtrado en la cabecera', () => {
    const { container } = render(<Topbar {...props} query="zelda" />);
    expect(container.querySelector('input')?.value).toBe('zelda');
    expect(container.textContent).not.toMatch(/\d+ (?:de \d+ )?juegos/);
  });

  it('localiza la búsqueda y el escaneo activos sin remontar ni alterar la sugerencia (8.E.2.A.1)', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
    const store = createLanguageStore();
    const game = { appid: 480, name: 'Spacewar' };
    const onPickSuggestion = vi.fn();
    const onQueryChange = vi.fn();
    const onFocus = vi.fn();
    const onBlur = vi.fn();
    renderRTL(<ProveedorIdioma store={store}>
      <Topbar {...props} query="Space" showSuggestions suggestions={[game]}
        scanningLaunchers onPickSuggestion={onPickSuggestion} onQueryChange={onQueryChange}
        onFocus={onFocus} onBlur={onBlur} />
    </ProveedorIdioma>);
    const input = screen.getByPlaceholderText('Buscar juegos para optimizar...') as HTMLInputElement;
    const estado = screen.getByText('Escaneando biblioteca…');
    const sugerencia = screen.getByRole('option');
    input.focus();
    input.setSelectionRange(1, 3);
    expect(document.activeElement).toBe(input);
    const focusCalls = onFocus.mock.calls.length;
    act(() => store.setPreference('en'));
    expect(screen.getByPlaceholderText('Search games to optimize...')).toBe(input);
    expect(screen.getByText('Scanning library…')).toBe(estado);
    expect(screen.getByRole('option')).toBe(sugerencia);
    expect(sugerencia.textContent).toContain('Spacewar');
    expect(sugerencia.textContent).toContain('Steam · 480');
    expect(input.value).toBe('Space');
    expect(input.selectionStart).toBe(1);
    expect(input.selectionEnd).toBe(3);
    expect(document.activeElement).toBe(input);
    expect(onFocus).toHaveBeenCalledTimes(focusCalls);
    expect(onBlur).not.toHaveBeenCalled();
    expect(onQueryChange).not.toHaveBeenCalled();
    expect(onPickSuggestion).not.toHaveBeenCalled();
    fireEvent.keyDown(input, { key: 'Enter' });
    expect(onPickSuggestion).toHaveBeenCalledTimes(1);
    expect(onPickSuggestion.mock.calls[0][0]).toBe(game);
    act(() => store.setPreference('es'));
    expect(screen.getByPlaceholderText('Buscar juegos para optimizar...')).toBe(input);
    expect(screen.getByText('Escaneando biblioteca…')).toBe(estado);
    expect(screen.getByRole('option')).toBe(sugerencia);
    expect(onPickSuggestion).toHaveBeenCalledTimes(1);
  });

  it('mantiene la miniatura alternativa hasta que la portada se carga', () => {
    const { container } = render(<Topbar {...props} showSuggestions suggestions={[{ appid: 480, name: 'Spacewar' }]} />);
    const alternativa = () => container.querySelector('[data-caratula="alternativa"]');
    const imagen = () => container.querySelector('img')!;
    expect(alternativa()?.textContent).toBe('S');
    expect(imagen().style.visibility).toBe('hidden');
    fireEvent.load(imagen());
    expect(imagen().style.visibility).toBe('visible');
    expect(alternativa()).toBeNull();
    fireEvent.error(imagen());
    expect(imagen()).toBeNull();
    expect(alternativa()?.textContent).toBe('S');
  });
});
