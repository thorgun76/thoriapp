export const en = {
  'startup.loading': 'Starting {app}',
  'startup.loadError': 'Could not start {app}. Close and reopen the application.',
  'startup.renderError': 'Could not display {app}. Close and reopen the application.',
} as const;

export type TranslationKey = keyof typeof en;

export const es = {
  'startup.loading': 'Iniciando {app}',
  'startup.loadError': 'No se pudo iniciar {app}. Cierra y vuelve a abrir la aplicación.',
  'startup.renderError': 'No se pudo mostrar {app}. Cierra y vuelve a abrir la aplicación.',
} as const satisfies Record<TranslationKey, string>;

// Los parámetros se derivan de las plantillas inglesas; las pruebas verifican
// que ambos idiomas tienen las mismas claves y los mismos parámetros.
type Placeholder<S extends string> = S extends `${string}{${infer P}}${infer Rest}`
  ? P | Placeholder<Rest> : never;
type Args<K extends TranslationKey> = [Placeholder<(typeof en)[K]>] extends [never]
  ? [] : [Record<Placeholder<(typeof en)[K]>, string | number>];
export type Translate = <K extends TranslationKey>(key: K, ...args: Args<K>) => string;
export type Language = 'es' | 'en';

export function translator(language: Language): Translate {
  const messages = language === 'es' ? es : en;
  return (key, ...args) => {
    const values: Record<string, string | number> | undefined = args[0];
    const template = messages[key] ?? en[key];
    return template.replace(/\{([a-zA-Z][a-zA-Z0-9_]*)\}/g, (token, name: string) =>
      values && Object.prototype.hasOwnProperty.call(values, name)
        ? String(values[name]) : token);
  };
}
