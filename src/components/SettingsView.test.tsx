import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ProveedorIdioma } from '../i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from '../i18n/idioma';
import type { ControlObservador } from '../hooks/useObservador';
import type { EstadoObservador } from '../lib/types';
import { SettingsView } from './SettingsView';

const estado = (activo: boolean): EstadoObservador => ({
  activo, estado: activo ? 'buscando' : 'apagado', juegos: [],
  puede_afirmar_que_no_corre: false, pasadas: 0, coste_ms: null, error: null, error_preferencia: null,
});
const control = (extra: Partial<ControlObservador> = {}): ControlObservador => ({
  estado: estado(true), errorPreferencia: null, errorLectura: null, errorCambio: null,
  cambiando: false, cambiar: vi.fn(async () => {}), consultar: vi.fn(), ...extra,
});
let originalLang: string;
beforeEach(() => {
  originalLang = document.documentElement.lang;
  localStorage.clear();
  vi.spyOn(navigator, 'languages', 'get').mockReturnValue(['es-ES']);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  document.documentElement.lang = originalLang;
});
function montar(observador = control(), store = createLanguageStore()) {
  const vista = (o: ControlObservador) => <ProveedorIdioma store={store}><SettingsView observador={o} /></ProveedorIdioma>;
  const result = render(vista(observador));
  return { ...result, store, actualizar: (o: ControlObservador) => result.rerender(vista(o)) };
}
const toggle = () => screen.getByRole('switch', { name: 'Detectar juegos automáticamente' }) as HTMLButtonElement;
const radio = (name: string) => screen.getByRole('radio', { name }) as HTMLInputElement;

describe('8.D · selector de idioma', () => {
  it('auto es una preferencia distinta del idioma efectivo y solo un radio está seleccionado', () => {
    const { store } = montar();
    expect(store.getSnapshot().language).toBe('es');
    expect(radio('Automático (sistema)').checked).toBe(true);
    expect(radio('Español').checked).toBe(false);
    expect(radio('English').checked).toBe(false);
    expect(new Set(screen.getAllByRole('radio').map(r => (r as HTMLInputElement).name)).size).toBe(1);
    expect(screen.getByRole('group', { name: 'Idioma' })).toBeTruthy();
  });
  it('[8.D.R2] ambos encabezados están dentro de tarjetas equivalentes y el grupo conserva su nombre', () => {
    const { store } = montar();
    const idioma = screen.getByRole('heading', { level: 3, name: 'Idioma' });
    const deteccion = screen.getByRole('heading', { level: 3, name: 'Detección de juegos' });
    const tarjeta = idioma.closest('section')!;
    const grupo = screen.getByRole('group', { name: 'Idioma' });
    expect(tarjeta).toBeTruthy();
    expect(tarjeta.className).toBe(deteccion.closest('section')!.className);
    expect(idioma.className).toBe(deteccion.className);
    expect(tarjeta.firstElementChild).toBe(idioma);
    expect(grupo.tagName).toBe('FIELDSET');
    expect(grupo.getAttribute('aria-labelledby')).toBe(idioma.id);
    expect(grupo.classList.contains('border-0')).toBe(true);
    expect(grupo.querySelector('legend')).toBeNull();
    expect(grupo.contains(radio('Español'))).toBe(true);
    act(() => store.setPreference('en'));
    expect(screen.getByRole('heading', { level: 3, name: 'Language' })).toBe(idioma);
    expect(screen.getByRole('group', { name: 'Language' })).toBe(grupo);
  });
  it('cambia inmediatamente, mantiene el nodo y el foco y vuelve a automático', () => {
    montar();
    const ingles = radio('English');
    ingles.focus();
    fireEvent.click(ingles);
    expect(screen.getByRole('heading', { name: 'Settings' })).toBeTruthy();
    expect(radio('English')).toBe(ingles);
    expect(document.activeElement).toBe(ingles);
    expect(ingles.checked).toBe(true);
    expect(document.documentElement.lang).toBe('en');
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('en');
    fireEvent.click(radio('Automatic (system)'));
    expect(radio('Automático (sistema)').checked).toBe(true);
    expect(document.documentElement.lang).toBe('es');
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('auto');
  });
  it('recupera preferencia guardada incluso si el sistema es español', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'en');
    montar();
    expect(radio('English').checked).toBe(true);
    expect(screen.getByRole('heading', { name: 'Settings' })).toBeTruthy();
  });
  it('la preferencia inválida avisa y permite guardar la misma opción automática', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'invalida');
    montar();
    expect(radio('Automático (sistema)').checked).toBe(true);
    expect(screen.getByRole('alert').textContent).toContain('no es válida');
    fireEvent.click(screen.getByRole('button', { name: 'Volver a guardar la preferencia de idioma' }));
    expect(screen.queryByRole('alert')).toBeNull();
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('auto');
  });
  it('un fallo de escritura no impide cambiar el idioma y el aviso se localiza', () => {
    montar();
    const escritura = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => { throw new Error('denegado'); });
    fireEvent.click(radio('English'));
    expect(radio('English').checked).toBe(true);
    expect(screen.getByRole('alert').textContent).toContain('Could not access language storage');
    expect(document.documentElement.lang).toBe('en');
    escritura.mockRestore();
    fireEvent.click(screen.getByRole('button', { name: 'Save language preference again' }));
    expect(screen.queryByRole('alert')).toBeNull();
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('en');
  });
  it('un fallo de lectura del almacenamiento se muestra desde el primer render', () => {
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => { throw new Error('denegado'); });
    montar();
    expect(screen.getByRole('alert').textContent).toContain('No se ha podido acceder al almacenamiento');
    expect(radio('Automático (sistema)').checked).toBe(true);
  });
});

describe('8.D · Toggle corporativo trasladado (conserva regresiones 5.3 y UX-05)', () => {
  it('el carril y el círculo tienen medidas compatibles y conservan el verde, no hexadecimal', () => {
    const { actualizar } = montar();
    const carril = toggle();
    const circulo = carril.querySelector('span')!;
    expect(carril.className).toContain('w-11');
    expect(carril.className).toContain('h-6');
    expect(circulo.className).toContain('w-4');
    expect(circulo.className).toContain('translate-x-6');
    expect(carril.className).toContain('bg-[var(--toggle-on-observer)]');
    expect(carril.className).not.toContain('bg-[var(--toggle-on)]');
    expect(circulo.className).toContain('bg-[var(--toggle-knob)]');
    expect(carril.className).not.toContain('#38C9A3');
    expect(carril.className).not.toContain('#353D4D');
    expect(carril.outerHTML).not.toContain('translate-x-[18px]');
    expect(carril.outerHTML).not.toContain('w-9 h-5');
    expect(carril.getAttribute('aria-checked')).toBe('true');
    actualizar(control({ estado: estado(false) }));
    expect(toggle()).toBe(carril);
    expect(circulo.className).toContain('translate-x-1');
    expect(circulo.className).not.toContain('translate-x-6');
    expect(carril.getAttribute('aria-checked')).toBe('false');
  });
  it('pide el valor nuevo sin anticipar el resultado y bloquea mientras cambia', () => {
    const o = control();
    const { actualizar } = montar(o);
    fireEvent.click(toggle());
    expect(o.cambiar).toHaveBeenCalledTimes(1);
    expect(o.cambiar).toHaveBeenCalledWith(false);
    expect(toggle().getAttribute('aria-checked')).toBe('true');
    actualizar({ ...o, cambiando: true });
    expect(toggle().disabled).toBe(true);
    fireEvent.click(toggle());
    expect(o.cambiar).toHaveBeenCalledTimes(1);
    actualizar({ ...o, estado: estado(false) });
    expect(toggle().disabled).toBe(false);
    expect(toggle().getAttribute('aria-checked')).toBe('false');
    fireEvent.click(toggle());
    expect(o.cambiar).toHaveBeenLastCalledWith(true);
  });
  it('[8.D.R2] el estado transitorio se anuncia sin ocupar espacio ni desmontar el control', () => {
    const o = control();
    const { actualizar, store } = montar(o);
    const aviso = screen.getByRole('status');
    const interruptor = toggle();
    expect(aviso.classList.contains('sr-only')).toBe(true);
    expect(aviso.hasAttribute('aria-hidden')).toBe(false);
    expect(aviso.textContent).toBe('');
    actualizar({ ...o, cambiando: true });
    expect(screen.getByRole('status')).toBe(aviso);
    expect(aviso.textContent).toContain('Aplicando preferencia');
    expect(aviso.classList.contains('sr-only')).toBe(true);
    expect(toggle()).toBe(interruptor);
    expect(interruptor.disabled).toBe(true);
    expect(interruptor.getAttribute('aria-checked')).toBe('true');
    act(() => store.setPreference('en'));
    expect(aviso.textContent).toContain('Applying preference');
    actualizar({ ...o, estado: estado(false) });
    expect(screen.getByRole('status')).toBe(aviso);
    expect(aviso.textContent).toBe('');
    expect(screen.getByRole('switch', { name: 'Detect games automatically' })).toBe(interruptor);
    expect(interruptor.disabled).toBe(false);
    expect(interruptor.getAttribute('aria-checked')).toBe('false');
  });
  it('[8.D.R2] los errores siguen visibles durante y después de un reintento', () => {
    const o = control({ estado: estado(false), errorPreferencia: { tipo: 'guardado', detalle: 'E/S original' } });
    const { actualizar } = montar(o);
    const aviso = screen.getByRole('alert');
    expect(aviso.classList.contains('sr-only')).toBe(false);
    expect(aviso.closest('.sr-only')).toBeNull();
    actualizar({ ...o, cambiando: true });
    expect(screen.getByRole('alert')).toBe(aviso);
    expect(aviso.closest('.sr-only')).toBeNull();
    expect(toggle().disabled).toBe(true);
    actualizar(o);
    expect(screen.getByRole('alert')).toBe(aviso);
    expect(aviso.closest('.sr-only')).toBeNull();
    expect(toggle().disabled).toBe(false);
  });
  it('deshabilita el control cuando no hay confirmación inicial', () => {
    const o = control({ estado: null });
    montar(o);
    expect(toggle().disabled).toBe(true);
    expect(toggle().getAttribute('aria-checked')).toBe('false');
    expect(screen.getByRole('status').textContent).toContain('Consultando estado');
    expect(screen.getByRole('status').classList.contains('sr-only')).toBe(true);
    fireEvent.click(toggle());
    expect(o.cambiar).not.toHaveBeenCalled();
  });
  it('muestra el fallo de guardado y reintenta el valor actual sin invertirlo', () => {
    const o = control({ estado: estado(false), errorPreferencia: { tipo: 'guardado', detalle: 'E/S original' } });
    const { store } = montar(o);
    expect(screen.getByRole('alert').textContent).toContain('No se ha podido guardar');
    expect(toggle().getAttribute('aria-checked')).toBe('false');
    fireEvent.click(screen.getByRole('button', { name: 'Volver a guardar la preferencia actual' }));
    expect(o.cambiar).toHaveBeenCalledWith(false);
    act(() => store.setPreference('en'));
    expect(screen.getByRole('alert').textContent).toContain('Could not save');
    expect(screen.getByText('E/S original')).toBeTruthy();
  });
  it('distingue el fallo de lectura de la preferencia de un fallo de consulta IPC', () => {
    const o = control({ estado: estado(false), errorPreferencia: { tipo: 'lectura', detalle: 'corrupto' } });
    const { actualizar } = montar(o);
    expect(screen.getByRole('alert').textContent).toContain('se desactivó al iniciar por precaución');
    actualizar({ ...o, estado: null, errorLectura: 'IPC no disponible' });
    expect(screen.getAllByRole('alert')).toHaveLength(2);
    expect(toggle().disabled).toBe(true);
    fireEvent.click(screen.getByRole('button', { name: 'Volver a consultar el estado' }));
    expect(o.consultar).toHaveBeenCalledTimes(1);
    expect(o.cambiar).not.toHaveBeenCalled();
  });
  it('no presenta como confirmado un cambio cuyo IPC falló', () => {
    montar(control({ estado: estado(true), errorCambio: 'timeout' }));
    expect(screen.getByRole('alert').textContent).toContain('No se ha podido confirmar la solicitud');
    expect(toggle().getAttribute('aria-checked')).toBe('true');
  });
});
