import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/react';
import { Topbar, gpuModel, shortGpu } from './Topbar';

afterEach(cleanup);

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
