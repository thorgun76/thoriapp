import { createContext, useContext, useEffect, useMemo, useSyncExternalStore, type ReactNode } from 'react';
import type { LanguagePreference, LanguageState, LanguageStore } from './idioma';
import { translator, type Translate } from './recursos';

interface LanguageContext extends LanguageState {
  t: Translate;
  setPreference: (preference: LanguagePreference) => void;
}

const ContextoIdioma = createContext<LanguageContext | null>(null);

export function ProveedorIdioma({ store, children }: { store: LanguageStore; children: ReactNode }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  useEffect(() => {
    window.addEventListener('languagechange', store.refreshLanguage);
    store.refreshLanguage();
    return () => window.removeEventListener('languagechange', store.refreshLanguage);
  }, [store]);
  const value = useMemo(() => ({ ...state, t: translator(state.language), setPreference: store.setPreference }), [state, store]);
  return <ContextoIdioma.Provider value={value}>{children}</ContextoIdioma.Provider>;
}

export function useIdioma(): LanguageContext {
  const value = useContext(ContextoIdioma);
  if (!value) throw new Error('Falta ProveedorIdioma');
  return value;
}
