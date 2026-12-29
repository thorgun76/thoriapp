import { translator, type Language, type Translate } from './recursos';

export type LanguagePreference = 'auto' | Language;
export const LANGUAGE_STORAGE_KEY = 'thoriapp.language.preference';
export type Persistence = 'saved' | 'default' | 'invalid' | 'unavailable';

export interface LanguageState {
  readonly preference: LanguagePreference;
  readonly language: Language;
  readonly persistence: Persistence;
}

export function isPreference(value: unknown): value is LanguagePreference {
  return value === 'auto' || value === 'es' || value === 'en';
}

export function resolveLanguage(preference: LanguagePreference, languages: readonly string[]): Language {
  if (preference !== 'auto') return preference;
  for (const locale of languages) {
    try {
      const primary = Intl.getCanonicalLocales(locale)[0]?.split('-')[0];
      if (primary === 'es' || primary === 'en') return primary;
    } catch { /* Una etiqueta inválida no impide evaluar las siguientes. */ }
  }
  return 'en';
}

function browserLanguages(): readonly string[] {
  try {
    const languages = navigator.languages;
    return languages?.length ? languages : [navigator.language];
  } catch { return []; }
}

function readPreference(): Pick<LanguageState, 'preference' | 'persistence'> {
  try {
    const value = window.localStorage.getItem(LANGUAGE_STORAGE_KEY);
    if (isPreference(value)) return { preference: value, persistence: 'saved' };
    return { preference: 'auto', persistence: value === null ? 'default' : 'invalid' };
  } catch { return { preference: 'auto', persistence: 'unavailable' }; }
}

// Una instancia por arranque; el estado no se vuelve a leer al montar React.
export function createLanguageStore() {
  const initial = readPreference();
  let state: LanguageState = { ...initial, language: resolveLanguage(initial.preference, browserLanguages()) };
  const listeners = new Set<() => void>();
  document.documentElement.lang = state.language;

  function publish(preference: LanguagePreference, persistence: Persistence) {
    const language = resolveLanguage(preference, browserLanguages());
    document.documentElement.lang = language;
    if (state.preference === preference && state.language === language && state.persistence === persistence) return;
    state = { preference, language, persistence };
    listeners.forEach(listener => listener());
  }

  const t: Translate = (key, ...args) => translator(state.language)(key, ...args);
  return {
    getSnapshot: () => state,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    t,
    setPreference(preference: LanguagePreference) {
      if (!isPreference(preference)) return;
      let persistence: Persistence = 'saved';
      try { window.localStorage.setItem(LANGUAGE_STORAGE_KEY, preference); }
      catch { persistence = 'unavailable'; }
      publish(preference, persistence);
    },
    refreshLanguage() { publish(state.preference, state.persistence); },
  };
}

export type LanguageStore = ReturnType<typeof createLanguageStore>;
