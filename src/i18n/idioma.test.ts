import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createLanguageStore, LANGUAGE_STORAGE_KEY, resolveLanguage, type LanguagePreference } from './idioma';
import { en, es, mensaje, mismoMensaje, resolverMensaje, translator, type Translate, type TranslationKey, type Language } from './recursos';

let originalLang: string;
let leerIdiomas: () => readonly string[];
beforeEach(() => {
  originalLang = document.documentElement.lang;
  localStorage.clear();
  leerIdiomas = () => ['es-ES'];
  vi.spyOn(navigator, 'languages', 'get').mockImplementation(() => leerIdiomas());
});
afterEach(() => {
  vi.restoreAllMocks();
  localStorage.clear();
  document.documentElement.lang = originalLang;
});

describe('8.C: resolución y persistencia', () => {
  const resoluciones: Array<[readonly string[], Language]> = [
    [['es-ES'], 'es'], [['ES-mx'], 'es'], [['en-US'], 'en'],
    [['fr-FR', 'es-419'], 'es'], [['en-GB', 'es'], 'en'],
    [['de-DE'], 'en'], [[], 'en'], [['es--ES', 'en'], 'en'],
    [['es--ES', 'es'], 'es'], [['esp', 'en'], 'en'],
  ];
  it.each(resoluciones)('resuelve %j en %s', (languages, expected) => {
    expect(resolveLanguage('auto', languages)).toBe(expected);
  });

  it('respeta las preferencias explícitas', () => {
    expect(resolveLanguage('es', ['en'])).toBe('es');
    expect(resolveLanguage('en', ['es'])).toBe('en');
  });

  it('distingue preferencia ausente y valor inválido sin reescribir', () => {
    expect(createLanguageStore().getSnapshot()).toEqual({ preference: 'auto', language: 'es', persistence: 'default' });
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'fr');
    expect(createLanguageStore().getSnapshot()).toEqual({ preference: 'auto', language: 'es', persistence: 'invalid' });
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('fr');
  });

  const preferencias: LanguagePreference[] = ['auto', 'es', 'en'];
  it.each(preferencias)('persiste y recupera %s sin tocar otras claves', preference => {
    localStorage.setItem('otra-clave', 'intacta');
    const store = createLanguageStore();
    store.setPreference(preference);
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe(preference);
    expect(localStorage.getItem('otra-clave')).toBe('intacta');
    expect(createLanguageStore().getSnapshot()).toEqual({ preference, language: preference === 'en' ? 'en' : 'es', persistence: 'saved' });
  });

  it('ignora preferencias inválidas recibidas en ejecución sin alterar el estado ni el almacenamiento', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
    const store = createLanguageStore();
    const initial = store.getSnapshot();
    // @ts-expect-error simula una llamada externa que incumple el contrato
    store.setPreference('fr');
    expect(store.getSnapshot()).toBe(initial);
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('es');
  });

  it('tolera que el getter de localStorage lance al acceder', () => {
    vi.spyOn(window, 'localStorage', 'get').mockImplementation(() => { throw new Error('denegado'); });
    const store = createLanguageStore();
    expect(store.getSnapshot()).toEqual({ preference: 'auto', language: 'es', persistence: 'unavailable' });
    store.setPreference('en');
    expect(store.getSnapshot()).toEqual({ preference: 'en', language: 'en', persistence: 'unavailable' });
    expect(document.documentElement.lang).toBe('en');
  });

  it('tolera fallo de lectura y permite guardar posteriormente', () => {
    const read = vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => { throw new Error('lectura'); });
    const store = createLanguageStore();
    expect(store.getSnapshot().persistence).toBe('unavailable');
    read.mockRestore();
    store.setPreference('es');
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('es');
    expect(store.getSnapshot().persistence).toBe('saved');
  });

  it('un fallo de escritura no impide cambiar ni simula persistencia; permite reintentar', () => {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
    const store = createLanguageStore();
    const write = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => { throw new Error('cuota'); });
    store.setPreference('en');
    expect(store.getSnapshot()).toEqual({ preference: 'en', language: 'en', persistence: 'unavailable' });
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('es');
    write.mockRestore();
    store.setPreference('en');
    expect(store.getSnapshot().persistence).toBe('saved');
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('en');
  });

  it('publica instantáneas estables, actualiza lang y permite cancelar la suscripción', () => {
    const store = createLanguageStore();
    const initial = store.getSnapshot();
    const listener = vi.fn(() => expect(document.documentElement.lang).toBe(store.getSnapshot().language));
    const unsubscribe = store.subscribe(listener);
    store.refreshLanguage();
    expect(store.getSnapshot()).toBe(initial);
    store.setPreference('en');
    expect(store.getSnapshot()).not.toBe(initial);
    expect(listener).toHaveBeenCalledTimes(1);
    unsubscribe();
    store.setPreference('es');
    expect(listener).toHaveBeenCalledTimes(1);
  });

  it('usa navigator.language si no hay lista y cae a inglés si no puede leerla', () => {
    leerIdiomas = () => [];
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('es-ES');
    expect(createLanguageStore().getSnapshot().language).toBe('es');
    leerIdiomas = () => { throw new Error('sin idioma'); };
    expect(createLanguageStore().getSnapshot().language).toBe('en');
  });
});

describe('8.C: recursos', () => {
  it('conserva paridad exacta de claves, parámetros y plantillas no vacías', () => {
    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort());
    const params = (message: string) => [...message.matchAll(/\{([a-zA-Z][a-zA-Z0-9_]*)\}/g)].map(m => m[1]).sort();
    for (const key of Object.keys(en) as TranslationKey[]) {
      expect(es[key].trim()).not.toBe('');
      expect(en[key].trim()).not.toBe('');
      expect(params(es[key])).toEqual(params(en[key]));
      for (const message of [es[key], en[key]]) {
        expect(message.replace(/\{[a-zA-Z][a-zA-Z0-9_]*\}/g, '')).not.toMatch(/[{}]/);
      }
    }
  });

  it('identifica mensajes diferidos por clave y parámetros originales, no por el idioma', () => {
    const valores = { zone: 'Zona {message}', message: 'Error original $&' };
    const original = mensaje('renderError.title', valores);
    valores.message = 'otro error';
    const equivalente = mensaje('renderError.title', { message: 'Error original $&', zone: 'Zona {message}' });
    expect(mismoMensaje(original, equivalente)).toBe(true);
    expect(mismoMensaje(original, mensaje('renderError.title', valores))).toBe(false);
    expect(mismoMensaje(original, mensaje('toast.copyFailed'))).toBe(false);
    expect(resolverMensaje(original, translator('es'))).toBe('No se pudo mostrar Zona {message}: Error original $&');
    expect(resolverMensaje(original, translator('en'))).toBe('Could not display Zona {message}: Error original $&');
    expect(mismoMensaje('Error original $&', 'Error original $&')).toBe(true);
    expect(mismoMensaje(original, 'No se pudo mostrar Zona {message}: Error original $&')).toBe(false);
  });

  it('recurre al inglés si falta inesperadamente una entrada española', () => {
    const key = 'startup.loading';
    const descriptor = Object.getOwnPropertyDescriptor(es, key)!;
    try {
      Object.defineProperty(es, key, { ...descriptor, value: undefined });
      expect(translator('es')(key, { app: 'Thoriapp' })).toBe('Starting Thoriapp');
    } finally {
      Object.defineProperty(es, key, descriptor);
    }
  });

  it('interpola literalmente, sin interpretar HTML ni volver a expandir valores', () => {
    const app = '<img src=x onerror=alert(1)> $& {app}';
    expect(translator('es')('startup.loading', { app })).toBe(`Iniciando ${app}`);
    expect(translator('en')('startup.loading', { app })).toBe(`Starting ${app}`);
  });
});

// Contratos estáticos: el cuerpo no se ejecuta; tsc comprueba las llamadas.
function comprobarTipos(t: Translate) {
  t('startup.loading', { app: 'Thoriapp' });
  // @ts-expect-error clave inexistente
  t('startup.unknown', { app: 'Thoriapp' });
  // @ts-expect-error parámetro obligatorio
  t('startup.loading');
  // @ts-expect-error nombre de parámetro incorrecto
  t('startup.loading', { name: 'Thoriapp' });
  // @ts-expect-error valor de parámetro incorrecto
  t('startup.loading', { app: true });
}
void comprobarTipos;
