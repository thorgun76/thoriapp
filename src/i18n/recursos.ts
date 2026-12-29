export const en = {
  'startup.loading': 'Starting {app}',
  'startup.loadError': 'Could not start {app}. Close and reopen the application.',
  'startup.renderError': 'Could not display {app}. Close and reopen the application.',
  'settings.title': "Settings",
  'settings.language': "Language",
  'settings.languageDescription': "Choose the application language. Changes apply immediately.",
  'settings.automatic': "Automatic (system)",
  'settings.languageUnavailable': "Could not access language storage. The current language works, but your preference may not be retained after restarting.",
  'settings.languageInvalid': "The saved language preference is invalid. Automatic mode is being used. Select an option to save a valid preference.",
  'settings.retryLanguage': "Save language preference again",
  'observer.title': "Game detection",
  'observer.control': "Detect games automatically",
  'observer.description': "Detects running games and records their sessions.",
  'observer.consequences': "When disabled, automatic detection stops. Manual benchmarks remain available, but automatic association with game sessions may be limited.",
  'observer.off': "Detection disabled",
  'observer.waiting': "Waiting for you to start a game",
  'observer.noVisibility': "No process visibility",
  'observer.multiple': "Multiple games running: {names}",
  'observer.running': "Running: {name}",
  'observer.unknownGame': "unidentified game",
  'observer.unknownIdentity': "Game detected · Unknown identity",
  'observer.noData': "No data",
  'observer.loading': "Reading observer state…",
  'observer.changing': "Applying preference…",
  'observer.runtimeError': 'The observer reported a problem during game detection.',
  'observer.readError': "Could not confirm the observer state. It will be checked again automatically.",
  'observer.changeError': "Could not confirm the request to change game detection. The preference may not be retained after restarting.",
  'observer.preferenceReadError': "Could not read the saved observer preference. Detection was disabled at startup as a precaution.",
  'observer.preferenceWriteError': "Could not save the observer preference. The change applies to this session, but may be lost after restarting Thoriapp.",
  'observer.retryPreference': "Save current preference again",
  'observer.retryRead': "Check state again",
  'observer.diagnostic': "Technical details",
  'observer.preferenceWarning': "Observer preference not confirmed",
} as const;

export type TranslationKey = keyof typeof en;

export const es = {
  'startup.loading': 'Iniciando {app}',
  'startup.loadError': 'No se pudo iniciar {app}. Cierra y vuelve a abrir la aplicación.',
  'startup.renderError': 'No se pudo mostrar {app}. Cierra y vuelve a abrir la aplicación.',
  'settings.title': "Configuración",
  'settings.language': "Idioma",
  'settings.languageDescription': "Selecciona el idioma de la aplicación. Los cambios se aplican de inmediato.",
  'settings.automatic': "Automático (sistema)",
  'settings.languageUnavailable': "No se ha podido acceder al almacenamiento del idioma. El idioma actual funciona, pero la preferencia podría no conservarse al reiniciar.",
  'settings.languageInvalid': "La preferencia de idioma guardada no es válida. Se utiliza el modo automático. Selecciona una opción para guardar una preferencia válida.",
  'settings.retryLanguage': "Volver a guardar la preferencia de idioma",
  'observer.title': "Detección de juegos",
  'observer.control': "Detectar juegos automáticamente",
  'observer.description': "Detecta los juegos en ejecución y registra sus sesiones.",
  'observer.consequences': "Si la desactivas, se detiene la detección automática. Los benchmarks manuales siguen disponibles, pero su asociación automática con sesiones de juego puede verse limitada.",
  'observer.off': "Detección desactivada",
  'observer.waiting': "Esperando a que inicies un juego",
  'observer.noVisibility': "Sin visibilidad de procesos",
  'observer.multiple': "Varios juegos en ejecución: {names}",
  'observer.running': "En ejecución: {name}",
  'observer.unknownGame': "juego sin identificar",
  'observer.unknownIdentity': "Juego detectado · Identidad desconocida",
  'observer.noData': "Sin datos",
  'observer.loading': "Consultando estado del observador…",
  'observer.changing': "Aplicando preferencia…",
  'observer.runtimeError': 'El observador ha comunicado un problema durante la detección de juegos.',
  'observer.readError': "No se ha podido confirmar el estado del observador. Se consultará de nuevo automáticamente.",
  'observer.changeError': "No se ha podido confirmar la solicitud de cambio de detección. La preferencia podría no conservarse al reiniciar.",
  'observer.preferenceReadError': "No se ha podido leer la preferencia guardada del observador. La detección se desactivó al iniciar por precaución.",
  'observer.preferenceWriteError': "No se ha podido guardar la preferencia del observador. El cambio se aplica durante esta ejecución, pero podría perderse al reiniciar Thoriapp.",
  'observer.retryPreference': "Volver a guardar la preferencia actual",
  'observer.retryRead': "Volver a consultar el estado",
  'observer.diagnostic': "Detalles técnicos",
  'observer.preferenceWarning': "Preferencia del observador no confirmada",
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
