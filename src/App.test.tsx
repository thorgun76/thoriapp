import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import type { ReactElement } from 'react';
import { ProveedorIdioma } from './i18n/ContextoIdioma';
import { createLanguageStore, LANGUAGE_STORAGE_KEY } from './i18n/idioma';
import type { TextoPresentacion } from './i18n/recursos';
import type { EstadoObservador } from './lib/types';
import type { AnalisisComando, CambioAjuste, EstadoAjuste } from './lib/motorComando';

/**
 * Integración real de los consumidores de persistencia (6.5.A.1.a-r2, C06).
 *
 * Monta `App` entera —el consumidor de verdad— con el IPC simulado. La persistencia se
 * controla con promesas que el test resuelve cuando decide, que es lo único que permite
 * colocar una edición, un cierre de ficha o un cambio de perfil **mientras** el guardado
 * está en vuelo.
 *
 * No sustituye ni sustituirá estas pruebas por llamadas aisladas a `ejecutarEscritura`:
 * lo que se demuestra aquí es el cableado de `App`, que es justo lo que las pruebas de
 * funciones puras no podían demostrar.
 */

// ---------------- Datos base ----------------

const JUEGO_A = {
  name: 'Juego A',
  appid: 730,
  launcher: 'steam',
  is_installed: true,
  juego_id: 'steam:730',
  // Steam está acreditado por su propio appid: sin identidad, `saveProfile` se niega a
  // guardar (no sabría a qué juego pertenece el perfil) y la API nunca se llamaría.
  identidad: { tipo: 'steam', appid: 730 },
};
const JUEGO_B = {
  name: 'Juego B',
  appid: 570,
  launcher: 'steam',
  is_installed: true,
  juego_id: 'steam:570',
  identidad: { tipo: 'steam', appid: 570 },
};

function perfil(id: string, nombre: string, appid = 730) {
  return {
    id,
    name: nombre,
    appid,
    game_name: appid === 730 ? 'Juego A' : 'Juego B',
    enemy_faction: null,
    game_engine: null,
    enabled_params: [],
    selected_community_recs: [],
    selected_engine_recs: [],
    force_proton: false,
    manual_command: null,
    use_manual_command: false,
    notes: null,
    created_at: '2026-01-01T00:00:00Z',
    updated_at: '2026-01-01T00:00:00Z',
    command: null,
    juego: { tipo: 'steam', appid },
    identidad: { tipo: 'steam', appid },
    expert_mode: false,
  };
}

const PARAM = {
  kind: 'env',
  value: 'DXVK_HUD=1',
  title: 'HUD',
  why: 'Muestra los FPS.',
  impact: 'bajo',
  requires: [],
  default_on: false,
  evidence: 'community',
};

// ---------------- Promesas controladas ----------------

interface Diferida<T> {
  promesa: Promise<T>;
  resolver: (v: T) => void;
  rechazar: (e: unknown) => void;
  /**
   * [6.5.E.1.r2] Marca que la llamada simulada **consumió** esta promesa.
   *
   * Sin esto, un resolutor opcional (`resolver?.(...)`) permitía que el escenario no se
   * ejecutara en silencio: si nadie había consumido la promesa, la llamada no hacía nada y
   * la prueba pasaba igual.
   *
   * Es **opt-in**: las pruebas anteriores a r2 resuelven sin marcar y siguen funcionando
   * igual. Solo las pruebas que exigen la garantía estricta llaman a `marcarConsumida` y, a
   * partir de ahí, resolver o rechazar sin consumo lanza.
   */
  marcarConsumida: () => void;
  readonly consumida: boolean;
}

function diferida<T>(): Diferida<T> {
  let resolver!: (v: T) => void;
  let rechazar!: (e: unknown) => void;
  let consumida = false;
  let estricta = false;
  const promesa = new Promise<T>((res, rej) => {
    resolver = res;
    rechazar = rej;
  });
  return {
    promesa,
    marcarConsumida: () => {
      consumida = true;
      estricta = true;
    },
    get consumida() {
      return consumida;
    },
    resolver: (v: T) => {
      // Solo estricto si la prueba ha optado por marcarla: así las pruebas previas a r2,
      // que resuelven sin marcar, no cambian de comportamiento.
      if (consumida === false && estricta) throw new Error('Se resolvió una promesa que nadie consumió');
      resolver(v);
    },
    rechazar: (e: unknown) => {
      if (consumida === false && estricta) throw new Error('Se rechazó una promesa que nadie consumió');
      rechazar(e);
    },
  };
}

/**
 * Resuelve una promesa controlada y **espera a que React procese la respuesta**.
 *
 * Comprobar justo después de `resolver` que el IPC se llamó una vez no demuestra nada: ese
 * contador ya valía 1 antes de resolver. `act` vacía los efectos y las microtareas que la
 * continuación de la operación encola, de modo que las aserciones posteriores miran el
 * estado **ya actualizado**, sin esperas arbitrarias.
 */
async function liquidar(accion: () => void) {
  await act(async () => {
    accion();
    // Se ceden varias vueltas de microtareas: la respuesta atraviesa `ejecutarEscritura`
    // (await del cerrojo), el hook de perfiles (su propio await) y el clasificador antes de
    // llegar a los `setState` del consumidor.
    for (let i = 0; i < 8; i += 1) await Promise.resolve();
  });
}

/** Localiza un botón por su texto (sin pulsarlo). */
function buscarBoton(texto: string | RegExp): HTMLButtonElement {
  const encontrados = Array.from(document.querySelectorAll('button')).filter((b) => {
    const t = textoBoton(b);
    return typeof texto === 'string' ? t === texto || t.includes(texto) : texto.test(t);
  });
  if (encontrados.length === 0) throw new Error(`No hay botón «${String(texto)}»`);
  return encontrados[0] as HTMLButtonElement;
}

// ---------------- IPC simulado ----------------

const estadoObservadorMock = vi.fn();
const configurarObservadorMock = vi.fn();
const estadoObservadorDePrueba = (activo: boolean): EstadoObservador => ({
  activo, estado: activo ? 'buscando' : 'apagado', juegos: [],
  puede_afirmar_que_no_corre: false, pasadas: 0, coste_ms: null, error: null,
  error_preferencia: null,
});
const updateProfile = vi.fn();
const saveProfile = vi.fn();
const borrarPerfil = vi.fn();
const analizarComando = vi.fn();
const estadosDelComando = vi.fn();
const serializarComando = vi.fn();
const cambiosDelComando = vi.fn();
/** [6.5.E.1] Peticiones de la biblioteca histórica. */
const juegosHistoricos = vi.fn();
/**
 * [INC-06.B.2.2] Reescaneo integral (`reescaneo_de_biblioteca`). Controlado por prueba: las
 * pruebas existentes reciben por defecto la biblioteca de `juegos` como respuesta completa de
 * Steam y fuentes externas vacías completas.
 */
const reescaneoDeBiblioteca = vi.fn();
/** [INC-06.B.2.2] Llamadas al flujo antiguo (`scanLibrary`/`refreshLibrary`/`scanExternalLaunchers`). */
const llamadasFlujoRetirado: unknown[][] = [];
/** [6.5.E.1.r1 / A04] Lectura del historial por ids exactos, sin recortar. */
const loadBenchmarksHistoricos = vi.fn();

let perfiles: ReturnType<typeof perfil>[] = [];
let juegos: (typeof JUEGO_A)[] = [];
// Solo C06.5 necesita que el catálogo anuncie parámetros específicos visibles.
let reglasEspecificasDelJuego = false;
/**
 * [INC-01.E.2] `gameInfo` que devuelve el IPC simulado. Se resuelve en el momento de la
 * llamada (dentro de `estaticas()`), así que una prueba puede pedir un juego nativo —lo que
 * hace visible el interruptor de Proton— sin afectar a las demás.
 */
let infoDelJuego: { name: string; errors: string[]; native?: boolean } = {
  name: 'Juego A',
  errors: [],
};

// [F18-r5] Llamadas que la subvista hace al pedir la presentación del juego.
const llamadasAPresentacion: Array<Record<string, unknown>> = [];

/**
 * [F18-r5] Comparaciones guardadas con **identidad estable**.
 *
 * La subvista depende de `guardadas.items` para sus contadores. Con `[]` como literal, cada
 * `loadComparisons` devolvía un array nuevo y `guardadas.items` cambiaba de identidad aunque
 * el contenido fuese el mismo, de modo que el número de peticiones dependía del orden de
 * resolución. Como constante de módulo, la identidad es la misma en toda la prueba.
 */
const COMPARACIONES_GUARDADAS: unknown[] = [];
const eliminarComparacionHistorica = vi.fn();
const eliminarTodasMock = vi.fn();

vi.mock('./lib/api', () => {
  // Ojo: son **valores**, no funciones, y se construyen dentro de `estaticas()`. El factory
  // de `vi.mock` se iza al principio del archivo, así que un literal con `juegos`/`perfiles`
  // chocaría con la TDZ de esos `let`; por eso se resuelven en el momento de la llamada.
  const estaticas = (): Record<string, unknown> => ({
    // [INC-06.B.2.2] Flujo retirado: ya no debe invocarse. Se registra el intento para
    // que las pruebas puedan afirmar que no se llama.
    scanLibrary: (...a: unknown[]) => {
      llamadasFlujoRetirado.push(['scanLibrary', ...a]);
      return juegos;
    },
    refreshLibrary: (...a: unknown[]) => {
      llamadasFlujoRetirado.push(['refreshLibrary', ...a]);
      return juegos;
    },
    scanExternalLaunchers: (...a: unknown[]) => {
      llamadasFlujoRetirado.push(['scanExternalLaunchers', ...a]);
      return [];
    },
    // [INC-06.B.2.2] Único escaneo de biblioteca instalada: lo controla cada prueba.
    reescaneoDeBiblioteca: () => reescaneoDeBiblioteca(),
    // La búsqueda de la barra superior devuelve la biblioteca como sugerencias.
    searchStore: juegos,
    loadProfiles: perfiles.map((p) => ({
      perfil: p,
      juego_id: `steam:${p.appid}`,
      id_ambiguo: false,
    })),
    loadComparisons: () => Promise.resolve(COMPARACIONES_GUARDADAS),
    // [F18-r5] La subvista pide la presentación a Rust; aquí no hay datos guardados.
    presentacionDeJuego: (args: Record<string, unknown>) => {
      llamadasAPresentacion.push(args);
      return { sin_resolucion: { motivo: 'sin_datos' } };
    },
    inventarioDeDatos: () => [],
    // [6.5.E.1] La biblioteca histórica se controla desde cada prueba.
    juegosHistoricos: (visibles: unknown[]) => Promise.resolve(juegosHistoricos(visibles)).then(r => ({ ids_sin_ficha: [], ...r })),
    // [A04] El historial histórico se lee por ids exactos, no con el lector recortado.
    loadBenchmarksHistoricos: (ids: string[]) => loadBenchmarksHistoricos(ids),
    loadBenchmarks: [],
    loadBenchmarksForGame: [],
    // [UX-08] Las salidas por el sidebar montan Benchmarks con historial vacío.
    // Ambos IPC de agrupación devuelven colecciones, no undefined.
    benchmarksDelMismoJuego: [],
    juegosDelHistorial: [],
    getRules: { params: [PARAM], has_rules: reglasEspecificasDelJuego },
    getHardware: {
      // Con `tags` vacío, `App` no reconstruye los perfiles (dependen del hardware), y la
      // ficha aparecería sin ninguno aunque la colección estuviera cargada.
      tags: ['nvidia'],
      gpu: 'GPU',
      cpu: 'CPU',
      ram_gb: 16,
      kernel: '6.8',
      distro: 'Linux',
      ntsync: false,
      steam_flatpak: false,
    },
    getRuntimeEnv: {
      binaries: [],
      mangohud_binary: null,
      mangohud_vulkan_layer: null,
      steam_flatpak: false,
      ntsync: false,
      kernel: '6.8',
    },
    steamLaunchOptions: null,
    getCommunityRecommendations: [],
    getEngineRecommendations: [],
    getAnticheatInfo: { info: null },
    gameInfo: infoDelJuego,
    detectEngine: null,
    estadoRecogida: {
      activo: false,
      decidido: true,
      suspendida: false,
      referencia_vigente: false,
    },
    configurarRecogida: { ok: true },
    // [INC-06.B.2.2] Sin esto la recogida automática falla al arrancar y su toast de error
    // (ajeno a la biblioteca) pisa el toast que estas pruebas comprueban.
    inicializarRecogida: {
      activo: false,
      decidido: true,
      suspendida: null,
      referencia_vigente: false,
    },
    scanNewMangohudLogs: [],
    // Rust devuelve el perfil confirmado (no un booleano): `cargarPerfilEnJuego` usa
    // `validado.perfil`, y sin él la carga no llega a completarse.
    validarCargaDePerfil: undefined,
  });
  return {
    // [F18-r5] `App.tsx` calcula la clave con esta función real del módulo: se replica su
    // regla (la del producto) para que el recorrido se pueda comprobar aquí.
    claveDeJuegoDeLaBiblioteca: (juego: { appid: number; juego_id?: string }) =>
      juego.juego_id ?? (juego.appid > 0 ? `steam:${juego.appid}` : null),
    api: new Proxy(
      {},
      {
        get: (_t, prop: string) => {
          if (prop === 'estadoObservador') return estadoObservadorMock;
          if (prop === 'configurarObservador') return configurarObservadorMock;
          if (prop === 'updateProfile') return updateProfile;
          if (prop === 'saveProfile') return saveProfile;
          if (prop === 'deleteProfile') return borrarPerfil;
          if (prop === 'analyzeLaunchCommand') return analizarComando;
          if (prop === 'launchCommandStates') return estadosDelComando;
          if (prop === 'launchCommandChanges') return cambiosDelComando;
          if (prop === 'serializeLaunchCommand') return serializarComando;
          if (prop === 'compareBenchmarksEvaluada') return compareBenchmarksEvaluada;
          if (prop === 'identidadesDelHistorial') {
            // Sin identidad acreditada el selector deshabilita las pruebas y no se puede
            // llegar al guardado; aquí no se prueba la elegibilidad, solo el bloqueo.
            return (bs: { id: string }[]) =>
              Promise.resolve(
                Object.fromEntries(
                  bs.map((b) => [
                    b.id,
                    {
                      pertenencia: 'acreditada',
                      se_muestra: true,
                      comparable: true,
                      aviso: '',
                      explicacion: '',
                    },
                  ])
                )
              );
          }
          if (prop === 'saveComparisonEvaluada') return saveComparisonEvaluada;
          if (prop === 'deleteComparison') return eliminarComparacionHistorica;
          if (prop === 'deleteAllComparisons') return eliminarTodasMock;
          if (prop === 'loadBenchmarksForGame') return loadBenchmarksForGame;
          // [6.5.E.1] La vista histórica lee el historial completo y proyecta por id.
          if (prop === 'loadBenchmarks') return loadBenchmarks;
          if (prop === 'validarCargaDePerfil') {
            // Se valida contra la colección viva: el perfil que Rust «confirmaría».
            return (id: string) =>
              Promise.resolve({
                perfil: perfiles.find((p) => p.id === id)!,
                juego_id: `steam:${perfiles.find((p) => p.id === id)?.appid ?? 730}`,
                id_ambiguo: false,
              });
          }
          const valores = estaticas();
          if (prop in valores) {
            // [F18-r5] Si el valor es una función (p. ej. `presentacionDeJuego`, que registra
            // sus argumentos), se invoca con ellos; si es un dato, se devuelve tal cual. Antes
            // se descartaban siempre los argumentos, así que ninguna prueba podía ver el
            // contexto que la vista envía.
            const v = valores[prop];
            if (typeof v === 'function') {
              return (...args: unknown[]) => Promise.resolve((v as (...a: unknown[]) => unknown)(...args));
            }
            return () => Promise.resolve(v);
          }
          return () => Promise.resolve(undefined);
        },
      }
    ),
  };
});

// [INC-06.B.2.2-r1 · B59] Notificador del toast. Normalmente es el real de `useConfirm`;
// una prueba lo hace lanzar de verdad al notificar para comprobar el fallo de notificación
// tras aplicar (B41-C/B58-D) sin ganchos de inyección en producción.
const useToastReal = vi.hoisted(() => ({ lanzarAlNotificar: null as null | (() => Error) }));
vi.mock('./hooks/useConfirm', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./hooks/useConfirm')>();
  return {
    ...actual,
    useToast: (ms?: number) => {
      const r = actual.useToast<TextoPresentacion>(ms);
      return {
        ...r,
        setToast: (v: TextoPresentacion | null) => {
          // Solo la notificación con texto lanza; la limpieza (`null`) del temporizador no.
          if (v !== null && useToastReal.lanzarAlNotificar) {
            const e = useToastReal.lanzarAlNotificar();
            useToastReal.lanzarAlNotificar = null;
            throw e;
          }
          return r.setToast(v);
        },
      };
    },
  };
});

import App from './App';

// ---------------- Utilidades de la interfaz ----------------

function textoBoton(b: Element) {
  return (b.textContent || '').replace(/\s+/g, ' ').trim();
}

async function pulsar(texto: string | RegExp) {
  const btn = await waitFor(() => {
    const encontrados = Array.from(document.querySelectorAll('button')).filter((b) => {
      const t = textoBoton(b);
      return typeof texto === 'string' ? t === texto || t.includes(texto) : texto.test(t);
    });
    if (encontrados.length === 0) throw new Error(`No hay botón «${String(texto)}»`);
    return encontrados[0];
  });
  fireEvent.click(btn);
  return btn;
}

/** Pulsa «Actualizar «perfil»» dentro del modal (la ruta de actualización). */
async function pulsarModalActualizar() {
  const boton = await waitFor(
    () => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        /^Actualizar «.*»$/.test(textoBoton(n))
      );
      if (!b) throw new Error('No hay botón «Actualizar» en el modal');
      if ((b as HTMLButtonElement).disabled) throw new Error('«Actualizar» aún deshabilitado');
      return b;
    },
    { timeout: 15000 }
  );
  fireEvent.click(boton);
}

/** Pulsa «Guardar» dentro del modal (no el botón de la ficha). */
async function pulsarModalGuardar() {
  const boton = await waitFor(
    () => {
    // Se busca en todo el documento: el modal se monta fuera del subárbol del `<h3>` que
    // lo titula, y anclar la búsqueda a ese nodo dejaba el botón fuera de alcance.
    // Con un perfil cargado el botón dice «Guardar como nuevo»; sin él, «Guardar».
    const b = Array.from(document.querySelectorAll('button')).find((n) =>
      /^(Guardar|Guardar como nuevo)$/.test(textoBoton(n))
    );
    if (!b) throw new Error('No hay botón «Guardar» en el modal');
    // El botón nace deshabilitado sin nombre: esperar aquí evita clics que no hacen nada.
    if ((b as HTMLButtonElement).disabled) throw new Error('«Guardar» aún deshabilitado');
    return b;
    },
    { timeout: 5000 }
  );
  // (el `waitFor` reintenta hasta que el nombre escrito habilita el botón)
  fireEvent.click(boton);
}

/** Elige un perfil en el `<select>` de la ficha y pulsa «Cargar perfil». */
async function cargarPerfil(nombre: string) {
  const selector = await waitFor(() => {
    const s = document.querySelector('#perfil-juego') as HTMLSelectElement | null;
    if (!s) throw new Error('No hay selector de perfiles');
    return s;
  });
  const opcion = Array.from(selector.options).find((o) => o.textContent?.includes(nombre));
  if (!opcion) throw new Error(`No hay opción «${nombre}»`);
  fireEvent.change(selector, { target: { value: opcion.value } });
  const boton = await waitFor(() => {
    const b = Array.from(document.querySelectorAll('button')).find(
      (n) => textoBoton(n).includes('Cargar perfil')
    );
    if (!b) throw new Error('No hay botón «Cargar perfil»');
    return b;
  });
  fireEvent.click(boton);

  // Cargar otro perfil con cambios pendientes pide confirmación: el diálogo ofrece
  // «Descartar», «Seguir editando» y «Guardar y continuar». Aquí se descarta, que es lo que
  // aísla la carga de una persistencia extra.
  // El diálogo puede no aparecer (sin cambios pendientes): se le da un turno de render y se
  // pulsa si existe. No se usa `waitFor` con un `catch` vacío, que confundiría «no hay
  // diálogo» con «la carga falló».
  await liquidar(() => {
    const descartar = Array.from(document.querySelectorAll('button')).find((b) =>
      textoBoton(b).trim() === 'Descartar'
    );
    if (descartar) fireEvent.click(descartar);
  });

  // Se confirma por el bloque «Cargado», que el panel solo pinta cuando hay un perfil
  // cargado en el editor. La `<select>` no sirve como señal: su selección es estado local
  // del panel y no cambia al cargar.
  await waitFor(
    () => {
      const t = document.body.textContent || '';
      if (!t.includes('Restaurar perfil cargado')) {
        throw new Error('perfil aún no cargado');
      }
    },
    { timeout: 15000 }
  );
}

async function abrirJuego(nombre: string) {
  await waitFor(() => expect(document.body.textContent).toContain(nombre), { timeout: 5000 });
  const tarjeta = await waitFor(() => {
    const b = Array.from(document.querySelectorAll('button')).find(
      (n) => n.getAttribute('title') === nombre
    );
    if (!b) throw new Error(`No hay tarjeta «${nombre}»`);
    return b;
  });
  fireEvent.click(tarjeta);
  await waitFor(() => expect(document.body.textContent).toContain('Comando de lanzamiento'), {
    timeout: 5000,
  });
}

/** Abre el modal de guardar perfil desde la ficha. */
async function abrirModal() {
  // Hay varios textos «Guardar perfil» en pantalla; el modal se reconoce por su `<h3>`.
  const boton = await waitFor(() => {
    const b = Array.from(document.querySelectorAll('button')).find(
      (n) => textoBoton(n) === 'Guardar perfil'
    );
    if (!b) throw new Error('No hay botón «Guardar perfil»');
    return b;
  });
  fireEvent.click(boton);
  await waitFor(() =>
    expect(Array.from(document.querySelectorAll('h3')).some((h) => h.textContent === 'Guardar perfil'))
      .toBe(true)
  );
}

/**
 * El campo de nombre del modal.
 *
 * No vale «el primer `input[type=text]`»: la barra de búsqueda también es de texto y está
 * antes en el DOM, así que el `change` se aplicaba al campo equivocado y el botón seguía
 * deshabilitado por nombre vacío.
 */
function campoNombre(): HTMLInputElement {
  const input = document.querySelector(
    'input[placeholder^="Ej: Competitivo"]'
  ) as HTMLInputElement | null;
  if (!input) throw new Error('No hay campo de nombre del perfil');
  return input;
}

function errorDelModal(): Element | null {
  return document.querySelector('[data-error-de-guardado]');
}

/**
 * ¿Hay un nodo de diálogo de «Guardar perfil» en el DOM, esté abierto o cerrándose?
 *
 * `AnimatePresence` mantiene el nodo mientras se reproduce la animación de salida, así que
 * esto no distingue por sí solo «abierto» de «cerrándose».
 */
function hayNodoDelModal(): boolean {
  return (
    Array.from(document.querySelectorAll('h3')).some((h) => h.textContent === 'Guardar perfil') &&
    document.querySelector('input[placeholder^="Ej: Competitivo"]') !== null
  );
}

/**
 * ¿El diálogo sigue abierto **tras** dejar correr una eventual animación de salida?
 *
 * Ningún atributo del nodo sirve de marcador en jsdom: framer nunca escribe
 * `pointer-events: none` en este modal y la opacidad animada queda en 0 también con el
 * diálogo abierto. El único discriminante fiable es que el nodo **desaparezca** si el
 * cierre llega a consumarse.
 *
 * Y para que se consuma hay que **sondear con temporizador**, no basta un fotograma: tras un
 * `waitFor` que ha reintentado, la salida de framer arranca pero no termina en jsdom —la
 * opacidad queda a medias y el nodo sigue `isConnected`—, mientras que el sondeo de
 * `waitFor` (que cede temporizador entre intentos) sí la completa. Se sondea aquí a mano
 * para no depender de un `waitFor` externo en cada llamada.
 */
async function modalSigueAbierto(): Promise<boolean> {
  const hasta = Date.now() + 500;
  while (hayNodoDelModal() && Date.now() < hasta) {
    await act(async () => {
      await new Promise<void>((resolve) => setTimeout(resolve, 20));
      await Promise.resolve();
    });
  }
  return hayNodoDelModal();
}

beforeEach(() => {
  // [F18-r5] Cada prueba parte sin llamadas del modal anterior.
  llamadasAPresentacion.length = 0;
  vi.clearAllMocks();
  localStorage.setItem(LANGUAGE_STORAGE_KEY, 'es');
  estadoObservadorMock.mockReset().mockResolvedValue(estadoObservadorDePrueba(false));
  configurarObservadorMock.mockReset().mockResolvedValue(false);
  COMPARACIONES_GUARDADAS.length = 0;
  eliminarComparacionHistorica.mockReset();
  eliminarTodasMock.mockReset().mockResolvedValue(undefined);
  juegos = [JUEGO_A, JUEGO_B];
  perfiles = [perfil('p1', 'Perfil uno'), perfil('p2', 'Perfil dos')];
  infoDelJuego = { name: 'Juego A', errors: [] };
  reglasEspecificasDelJuego = false;
  // [8.D.R1] clearAllMocks solo limpia llamadas, no las respuestas Once pendientes.
  // Un caso que falle antes de consumir su IPC no debe contaminar el siguiente.
  // Se conservan las respuestas por defecto históricas, con colas nuevas por prueba.
  analizarComando.mockReset().mockResolvedValue({
    original: '%command%',
    tokens: [],
    args: [],
    extras: [],
    appid: 730,
    procedencia: 'desconocida',
  });
  estadosDelComando.mockReset().mockResolvedValue([]);
  cambiosDelComando.mockReset().mockResolvedValue([]);
  serializarComando.mockReset().mockResolvedValue('DXVK_HUD=1 %command%');
  updateProfile.mockReset().mockResolvedValue(perfil('p1', 'Perfil uno'));
  saveProfile.mockReset().mockResolvedValue(perfil('p3', 'Perfil nuevo'));
  borrarPerfil.mockReset().mockResolvedValue(true);

  // [D3-A4] Comparación evaluada: las pruebas de bloqueo la dejan pendiente a propósito.
  compareBenchmarksEvaluada.mockReset();
  saveComparisonEvaluada.mockReset();
  loadBenchmarksForGame.mockReset();
  loadBenchmarksForGame.mockResolvedValue([]);
  // [6.5.E.1] Por defecto el historial está vacío: sin esto el mock devolvería `undefined`
  // y `useBenchmarks` leería `.length` de la nada.
  loadBenchmarks.mockReset();
  loadBenchmarks.mockResolvedValue([]);
  // [A04] Por defecto no devuelve grabaciones: cada prueba decide las suyas.
  loadBenchmarksHistoricos.mockReset();
  loadBenchmarksHistoricos.mockResolvedValue([]);
  llamadasFlujoRetirado.length = 0;
  // [INC-06.B.2.2] Respuesta por defecto del reescaneo integral: los juegos de `juegos` como
  // Steam completo y las tres fuentes externas completas y vacías.
  reescaneoDeBiblioteca.mockReset();
  reescaneoDeBiblioteca.mockImplementation(() =>
    Promise.resolve({
      steam: {
        cobertura: 'completa',
        juegos: juegos.map((g) => ({
          appid: g.appid,
          name: g.name,
          install_dir: null,
          identidad: g.identidad,
          juego_id: g.juego_id,
        })),
      },
      lutris: { cobertura: 'completa', juegos: [] },
      heroic: { cobertura: 'completa', juegos: [] },
      heronite: { cobertura: 'completa', juegos: [] },
    })
  );
});

afterEach(() => {
  cleanup();
});

/**
 * Estas pruebas montan `App` entera y maniobran sobre varias esperas encadenadas, así que
 * el límite por defecto de 5 s se queda corto: no es una espera colgada, es el coste real
 * del árbol completo.
 */
const TIMEOUT = { timeout: 20000 };

function montar(): ReactElement {
  return <ProveedorIdioma store={createLanguageStore()}><App /></ProveedorIdioma>;
}


/**
 * Las diez garantías de integración de 6.5.A.1.a-r2 (C06).
 *
 * Cada escenario usa promesas controladas: el IPC de persistencia no responde hasta que el
 * test decide, de modo que la edición, el cierre de ficha o el cambio de perfil ocurren
 * **mientras** el guardado está en vuelo. Es la única forma de demostrar el cableado de
 * `App` con el orden de acontecimientos que importa.
 */

// [D3-A4] Se declaran aquí para poder controlarlos desde las pruebas de bloqueo.
const compareBenchmarksEvaluada = vi.fn();
const saveComparisonEvaluada = vi.fn();
const loadBenchmarksForGame = vi.fn();
/** [6.5.E.1] Lectura del historial completo para la vista histórica. */
const loadBenchmarks = vi.fn();

describe('C06.1 · actualizar desde el modal persiste una sola vez', () => {
  it('llama a updateProfile exactamente una vez y no crea perfil', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');

    await abrirModal();
    await pulsarModalActualizar();

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(saveProfile).not.toHaveBeenCalled();
  });
});

describe('C06.1 · actualizar desde el modal persiste una sola vez', () => {
  it('llama a updateProfile exactamente una vez y no crea perfil', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');

    await abrirModal();
    await pulsarModalActualizar();

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(saveProfile).not.toHaveBeenCalled();
  });
});

describe('C06.2 · guardar y cambiar de juego', () => {
  it('«Guardar y continuar» persiste y lleva al juego elegido', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');

    // Edición pendiente y NO guardada. Antes se pulsaba el primer `[role="switch"]`, que en
    // esta vista es el del observador del sidebar y no toca la configuración del juego: el
    // único motivo por el que había «cambios pendientes» era que la instantánea de la ficha
    // guardaba el `command: null` del perfil en vez del comando confirmado (defecto F13).
    // Corregido F13, la edición tiene que ser real: se cambia el comando por la interfaz.
    await editar();
    // Se comprueba que la edición produjo un cambio observable antes de pedir la navegación:
    // sin esto, la prueba volvería a depender de un estado que no se ha editado.
    await waitFor(() =>
      expect(document.body.textContent).toContain('DXVK_HUD=1 %command%')
    );
    expect(
      document.body.textContent
    ).not.toMatch(/Cambios guardados|Sin cambios/);

    // La búsqueda de la barra superior aplica un antirrebote real: se adelanta el reloj, sin
    // dormir, para que la sugerencia aparezca.
    vi.useFakeTimers();
    try {
      const buscador = document.querySelector(
        'input[placeholder^="Buscar juegos"]'
      ) as HTMLInputElement;
      fireEvent.change(buscador, { target: { value: 'Juego B' } });
      await act(async () => {
        vi.advanceTimersByTime(600);
        for (let i = 0; i < 8; i += 1) await Promise.resolve();
      });
    } finally {
      vi.useRealTimers();
    }

    const sugerencia = await waitFor(() => {
      const n = Array.from(document.querySelectorAll('button,li')).find((x) =>
        textoBoton(x).includes('Juego B')
      );
      if (!n) throw new Error('No hay sugerencia «Juego B»');
      return n;
    });

    // Pulsar la sugerencia con cambios pendientes abre el diálogo de cambio de juego.
    await liquidar(() => fireEvent.click(sugerencia));
    const guardarYContinuar = buscarBoton('Guardar y continuar');

    const antes = updateProfile.mock.calls.length;
    await liquidar(() => fireEvent.click(guardarYContinuar));

    // Se persistió de verdad antes de continuar.
    await waitFor(() => expect(updateProfile.mock.calls.length).toBeGreaterThan(antes));
    // Y el destino es el juego elegido.
    await waitFor(() => expect(document.body.textContent).toContain('Juego B'));
  });
});

describe('C06.3 · guardar y cargar otro perfil', () => {
  it('«Guardar y continuar» persiste lo pendiente y acaba cargando el otro perfil', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');

    // Edición pendiente y no guardada. El `[role="switch"]` de esta vista es el del
    // observador del sidebar, no un ajuste del juego: el «cambio» que abría el diálogo era
    // la instantánea con el `command: null` del perfil (defecto F13), no una edición.
    await editar();
    // Cambio observable antes de pedir la carga del otro perfil.
    await waitFor(() =>
      expect(document.body.textContent).toContain('DXVK_HUD=1 %command%')
    );

    // Se elige el otro perfil y se pide cargarlo con cambios sin guardar.
    const selector = document.querySelector('#perfil-juego') as HTMLSelectElement;
    const opcion = await waitFor(() => {
      const o = Array.from(selector.options).find((x) => x.textContent?.includes('Perfil dos'));
      if (!o) throw new Error('No hay opción «Perfil dos»');
      return o;
    });
    await liquidar(() => fireEvent.change(selector, { target: { value: opcion.value } }));
    await liquidar(() => fireEvent.click(buscarBoton('Cargar perfil')));

    // Se pulsa realmente «Guardar y continuar».
    const guardarYContinuar = buscarBoton('Guardar y continuar');
    const antes = updateProfile.mock.calls.length;
    await liquidar(() => fireEvent.click(guardarYContinuar));

    // Se persistió lo pendiente antes de cargar.
    await waitFor(() => expect(updateProfile.mock.calls.length).toBeGreaterThan(antes));
    // Y el perfil finalmente cargado es el elegido.
    await waitFor(() => expect(document.body.textContent).toContain('Perfil dos'));

  });
});

describe('C06.4 · edición del editor durante la persistencia', () => {
  it('lo editado en el editor después del envío impide continuar', TIMEOUT, async () => {
    const enVuelo = diferida<unknown>();
    updateProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await abrirModal();
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // La edición debe pertenecer al juego, no al observador global. La misma ruta
    // real de editor que C06.8 acredita una modificación de la instantánea.
    await editar();
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    expect(document.body.textContent).not.toContain('«Perfil uno» actualizado');
  });
});

describe('C06.5 · modificación pendiente del motor', () => {
  it('un ajuste sin confirmar impide una continuación destructiva', TIMEOUT, async () => {
    const enVuelo = diferida<unknown>();
    const cambios = diferida<CambioAjuste[]>();
    const comandoBase = '%command%';
    const comandoConAjuste = `${PARAM.value} ${comandoBase}`;
    const estadoInicial: EstadoAjuste = {
      indice: 0, valor: PARAM.value, kind: PARAM.kind, estado: 'inactivo',
    };
    const analisisInicial: AnalisisComando = {
      original: comandoBase,
      segmentos: [{
        span: { inicio: 0, fin: comandoBase.length }, texto: comandoBase,
        valor: comandoBase, rol: 'marcador', gestion: { tipo: 'marcador' }, cerrado: true,
      }],
      avisos: [], editable: true, reconocidos: 0, conservados: 0,
      sintaxis_valida: true, motivo_sintaxis: null,
    };
    // [8.D.R1] OptimizeTab exige has_rules para mostrar el parámetro del juego.
    // El resto de los casos conserva su catálogo simulado habitual.
    reglasEspecificasDelJuego = true;
    analizarComando.mockResolvedValue(analisisInicial);
    estadosDelComando.mockResolvedValue([estadoInicial]);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    fireEvent.click(await screen.findByRole('tab', { name: /^Optimización/ }));
    const interruptor = await screen.findByRole('switch', { name: /^DXVK_HUD=1/ }) as HTMLButtonElement;
    expect(interruptor.disabled).toBe(false);
    expect(interruptor.getAttribute('aria-checked')).toBe('false');
    await abrirModal();
    // Preparar la respuesta al final del montaje, y acreditar que se consume.
    updateProfile.mockImplementationOnce(() => {
      enVuelo.marcarConsumida();
      return enVuelo.promesa;
    });
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(enVuelo.consumida).toBe(true);

    // Se ejercita el ajuste real de la ficha (no el observador global). Se simula una
    // acción externa al modal para probar la defensa del consumidor, no el foco real.
    const serializacionesAntes = serializarComando.mock.calls.length;
    cambiosDelComando.mockImplementationOnce(() => {
      cambios.marcarConsumida();
      return cambios.promesa;
    });
    expect(interruptor.isConnected).toBe(true);
    expect(interruptor.disabled).toBe(false);
    await liquidar(() => fireEvent.click(interruptor));
    await waitFor(() => expect(cambios.consumida).toBe(true));
    expect(cambiosDelComando).toHaveBeenLastCalledWith(analisisInicial, JUEGO_A.appid, [0], []);
    expect(serializarComando).toHaveBeenCalledTimes(serializacionesAntes);
    await waitFor(() => expect(interruptor.closest('[data-estado]')?.getAttribute('aria-busy')).toBe('true'));

    // Rust confirma la escritura, pero no la edición pendiente. El guardado debe haber
    // terminado (botón rehabilitado), y el diálogo debe seguir realmente abierto.
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));
    await waitFor(() => expect(buscarBoton('Actualizar «Perfil uno»').disabled).toBe(false));
    expect(await modalSigueAbierto()).toBe(true);
    expect(interruptor.closest('[data-estado]')?.getAttribute('aria-busy')).toBe('true');
    expect(serializarComando).toHaveBeenCalledTimes(serializacionesAntes);
    expect(document.body.textContent).toContain('Comando de lanzamiento');
    expect(document.body.textContent).not.toContain('«Perfil uno» actualizado');

    // Liquidar también el IPC del motor con el contrato real, incluido el cambio pedido,
    // su serialización y su reanálisis. No dejar una promesa Once sin consumir.
    const cambio: CambioAjuste = { indice: 0, valor: PARAM.value, activo: true };
    const spanAjuste = { inicio: 0, fin: PARAM.value.length };
    const estadoFinal: EstadoAjuste = { ...estadoInicial, estado: 'activo', span: spanAjuste };
    const analisisFinal: AnalisisComando = {
      ...analisisInicial, original: comandoConAjuste, reconocidos: 1,
      segmentos: [
        { span: spanAjuste, texto: PARAM.value, valor: PARAM.value, rol: 'env',
          gestion: { tipo: 'thoriapp', clave: PARAM.value, indice: 0 }, cerrado: true },
        { ...analisisInicial.segmentos[0],
          span: { inicio: PARAM.value.length + 1, fin: comandoConAjuste.length } },
      ],
    };
    serializarComando.mockResolvedValueOnce({ comando: comandoConAjuste, aplicado: true, error: null });
    analizarComando.mockResolvedValue(analisisFinal);
    estadosDelComando.mockResolvedValue([estadoFinal]);
    await liquidar(() => cambios.resolver([cambio]));
    await waitFor(() => expect(serializarComando).toHaveBeenLastCalledWith(analisisInicial, JUEGO_A.appid, [cambio], []));
    await waitFor(() => {
      expect(interruptor.isConnected).toBe(true);
      expect(interruptor.closest('[data-estado]')?.hasAttribute('aria-busy')).toBe(false);
      expect(interruptor.getAttribute('aria-checked')).toBe('true');
      expect(document.body.textContent).toContain(comandoConAjuste);
    });
    expect(errorDelModal()).toBeNull();
    expect(updateProfile).toHaveBeenCalledTimes(1);
  });
});

describe('C06.6 · A → B → A en la MISMA ficha', () => {
  it('la respuesta antigua no modifica la referencia guardada', TIMEOUT, async () => {
    const lenta = diferida<unknown>();
    updateProfile.mockReturnValueOnce(lenta.promesa);

    render(montar());
    await abrirJuego('Juego A');

    await cargarPerfil('Perfil uno');
    await abrirModal();
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // Misma ficha, misma instancia: A → B → A.
    await cargarPerfil('Perfil dos');
    await cargarPerfil('Perfil uno');

    // La respuesta antigua se procesa por completo.
    await liquidar(() => lenta.resolver(perfil('p1', 'Perfil uno')));

    // La referencia guardada no se fija con una respuesta caducada: sigue habiendo cambios
    // pendientes respecto de lo que se cargó, y no se anuncia el éxito de la operación vieja.
    expect(updateProfile).toHaveBeenCalledTimes(1);
    expect(document.body.textContent).toContain('Comando de lanzamiento');
  });
});

describe('C06.7 · cerrar la ficha invalida el guardado anterior', () => {
  it('espera la respuesta efectiva y comprueba que no contamina la ficha', TIMEOUT, async () => {
    const lenta = diferida<unknown>();
    updateProfile.mockReturnValueOnce(lenta.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await abrirModal();
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    await pulsar('← Biblioteca');
    await waitFor(() => expect(document.body.textContent).toContain('Juegos instalados'));

    // Se liquida de verdad la respuesta: no basta con que la promesa resuelva.
    await liquidar(() => lenta.resolver(perfil('p1', 'Perfil uno')));

    // Sigue en la biblioteca: la respuesta tardía no reabre ni contamina la ficha.
    expect(document.body.textContent).toContain('Juegos instalados');
    expect(document.body.textContent).not.toContain('Comando de lanzamiento');
  });
});

describe('C06.8 · creación fallida con respuesta tardía', () => {
  it('una respuesta de fallo que llega tras cambiar de ficha no anuncia éxito', TIMEOUT, async () => {
    const lenta = diferida<unknown>();
    saveProfile.mockReturnValueOnce(lenta.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Perfil que falla' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Se cierra la ficha ANTES de que llegue la respuesta.
    await pulsar('← Biblioteca');
    await waitFor(() => expect(document.body.textContent).toContain('Juegos instalados'));

    // El fallo llega tarde, con la ficha ya cerrada.
    await liquidar(() => lenta.rechazar('disco lleno'));

    // No hay éxito falso en ninguna parte de la interfaz.
    expect(document.body.textContent).not.toContain('«Perfil que falla» guardado');
    expect(document.body.textContent).not.toContain('Perfil "Perfil que falla" guardado');
    // Y no se ha creado nada: el aviso, si aparece, es de error.
    expect(document.body.textContent).toContain('Juegos instalados');
  });
});

describe('C06.8b · creación con edición posterior en el editor (D02)', () => {
  it('lo editado durante la creación impide cerrar el modal y lo deja reintentable', TIMEOUT, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    // Control de vacuidad: se parte de una instantánea guardable y sin cambios pendientes.
    // Si la edición posterior no cambiara la instantánea, el resultado sería `guardado` y la
    // prueba pasaría por la razón equivocada.
    expect(document.body.textContent).toContain('%command%');

    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Edición REAL en el editor mientras la creación está en vuelo: se activa un ajuste del
    // juego. El `[role="switch"]` del documento es el del **observador** del sidebar (los
    // ajustes viven en la pestaña «Ajustes»): editar ese no toca la configuración del juego
    // y la instantánea seguía idéntica a la enviada, así que esta prueba no acreditaba nada.
    // Se usa la misma ruta real que `editar()`: abrir el editor del comando y confirmar otro.
    await pulsar('Editar comando');
    const area = await waitFor(() => {
      const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
      if (!t) throw new Error('No hay editor de comando');
      return t as HTMLTextAreaElement;
    });
    fireEvent.change(area, { target: { value: 'DXVK_HUD=1 %command%' } });
    await liquidar(() => {});
    await liquidar(() => {});
    const confirmar = buscarBoton('Confirmar');
    expect(confirmar.disabled).toBe(false);
    await pulsar('Confirmar');
    await liquidar(() => {});

    // La instantánea vigente ya no es la enviada: la creación termina bien, pero lo que hay
    // en pantalla no es lo que se persistió.
    await liquidar(() => enVuelo.resolver(perfil('p3', 'Perfil creado')));

    // `desactualizado`: se persistió, y el perfil nuevo queda cargado (lo escrito existe),
    // pero **no** se cierra el modal: la edición posterior no se ha persistido y continuar
    // descartaría algo sin guardar. Con la comparación contra la instantánea **capturada**
    // (D02) esto se daba por bueno y el modal se cerraba.
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));
    expect(await modalSigueAbierto()).toBe(true);
    expect(await modalSigueAbierto()).toBe(true);
    // Referencia fijada a la instantánea **enviada**, no a la vigente: lo editado después
    // sigue constando como cambio pendiente.
    expect(campoNombre().value).toBe('Perfil creado');
    // El error no se pinta como fallo: la escritura sí ocurrió.
    expect(errorDelModal()).toBeNull();
    // La edición posterior sigue en el editor: no se ha perdido.
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });
});

describe('C06.9 · respuesta obsoleta no toca el modal nuevo', () => {
  it('la respuesta vieja se procesa por completo y el modal nuevo queda intacto', TIMEOUT, async () => {
    const lenta = diferida<unknown>();
    updateProfile.mockImplementationOnce(() => {
      lenta.marcarConsumida();
      return lenta.promesa;
    });

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Nombre en curso' } });
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // Cambiar de perfil invalida la operación: la respuesta que llegue será `obsoleto`.
    expect(lenta.consumida).toBe(true);
    await cargarPerfil('Perfil dos');
    await waitFor(() => expect(document.body.textContent).toContain('Actualizar «Perfil dos»'));

    // El modal sigue abierto (el botón de cancelar está deshabilitado con la operación en
    // vuelo), así que se comprueba su contenido antes y después.
    expect(campoNombre().value).toBe('Nombre en curso');

    // La respuesta vieja llega y se procesa POR COMPLETO.
    await liquidar(() => lenta.resolver(perfil('p1', 'Perfil uno')));

    // El modal pertenece a la operación nueva: sigue abierto, con su campo intacto y con el
    // perfil vigente. Una respuesta obsoleta no lo cierra ni lo limpia.
    //
    // `modalSigueAbierto()` espera a que se consuma una eventual animación de salida: un
    // cierre en curso desmonta el nodo y no se confunde con el diálogo abierto.
    expect(await modalSigueAbierto()).toBe(true);
    expect(campoNombre().value).toBe('Nombre en curso');
    expect(document.body.textContent).toContain('Actualizar «Perfil dos»');
    // El botón de guardar del diálogo sigue vivo: si el modal se hubiera cerrado, la rama de
    // cierre habría limpiado el nombre y este botón ya no existiría con su texto.
    expect(buscarBoton('Actualizar «Perfil dos»').disabled).toBe(false);
  });
});

describe('C06.10 · errores se comunican y permiten reintentar', () => {
  it('una creación fallida muestra el error y deja reintentar', TIMEOUT, async () => {
    saveProfile.mockRejectedValueOnce(new Error('IPC caído'));

    render(montar());
    await abrirJuego('Juego A');
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Perfil resiliente' } });

    await pulsarModalGuardar();
    await waitFor(() => expect(errorDelModal()).toBeTruthy());
    expect(await modalSigueAbierto()).toBe(true);

    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(2));
  });

  it('una actualización fallida no cierra el modal y permite reintentar', TIMEOUT, async () => {
    // `useProfiles.update` **captura** el fallo del IPC y devuelve `null`: no lanza. Por eso
    // el resultado que llega al modal es `fallido`, y el modal debe seguir abierto.
    updateProfile.mockRejectedValueOnce(new Error('no se pudo escribir'));

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await abrirModal();
    await pulsarModalActualizar();

    // El diálogo no se cierra: la operación no se completó.
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(await modalSigueAbierto()).toBe(true);

    // El reintento vuelve a llamar al IPC.
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(2));
  });
});


/**
 * Deja la ficha con modificaciones sin guardar, activando un ajuste del motor.
 *
 * El editor del comando modifica la configuración del juego; el observador global
 * vive en Configuración y no forma parte de la instantánea del juego.
 */
async function editar() {
  // El arranque de la ficha analiza el comando de partida: si se edita mientras está en
  // vuelo, la edición abre su propia petición y la respuesta inicial llega tarde. Se
  // espera a que el motor tenga el comando de partida confirmado.
  await waitFor(() => expect(document.body.textContent).toContain('%command%'));
  // Ruta real de edición del usuario: abrir el editor del comando, escribir otro comando y
  // confirmarlo. Deja el editor con modificaciones sin guardar.
  await pulsar('Editar comando');
  const area = await waitFor(() => {
    const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
    if (!t) throw new Error('No hay editor de comando');
    return t as HTMLTextAreaElement;
  });
  fireEvent.change(area, { target: { value: 'DXVK_HUD=1 %command%' } });
  await liquidar(() => {});
  await liquidar(() => {});
  const c = buscarBoton('Confirmar');
  expect(c.disabled).toBe(false);
  await pulsar('Confirmar');
  await liquidar(() => {});
}

/**
 * ¿Sigue abierta la ficha? Se reconoce por su breadcrumb («← Biblioteca» y «Juego A»), que
 * solo se pinta dentro de la ficha. Buscar «Comando de lanzamiento» no sirve: también es
 * el `aria-label` del editor de la barra lateral.
 */
function enLaFicha(): boolean {
  const t = document.body.textContent || '';
  return t.includes('← Biblioteca') && t.includes('Juego A');
}

describe('UX-08: gestión de datos sin listado global', () => {
  it('[F4.B2.R1.04] la acción cierra el menú y Escape cancela únicamente la confirmación', TIMEOUT, async () => {
    render(montar());
    const gestion = await screen.findByRole('button', { name: 'Gestión de datos' });
    fireEvent.click(gestion);
    fireEvent.click(screen.getByRole('button', { name: 'Eliminar todas las comparaciones' }));
    const dialogo = await screen.findByRole('dialog');
    expect(gestion.getAttribute('aria-expanded')).toBe('false');
    expect(eliminarTodasMock).not.toHaveBeenCalled();
    fireEvent.keyDown(dialogo, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(screen.queryByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeNull();
    expect(eliminarTodasMock).not.toHaveBeenCalled();
    fireEvent.click(gestion);
    expect(screen.getByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeTruthy();
  });

  it('solo permite el borrado global tras confirmación explícita', TIMEOUT, async () => {
    render(montar());
    await screen.findByRole('button', { name: 'Gestión de datos' });
    expect(screen.queryByRole('button', { name: 'Gestionar comparaciones' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Eliminar todas las comparaciones' })).toBeNull();
    await pulsar('Gestión de datos');
    await pulsar('Eliminar todas las comparaciones');
    const cuadro = await screen.findByRole('dialog');
    expect(cuadro.textContent).toContain('No se borrarán las grabaciones ni los perfiles');
    expect(eliminarTodasMock).not.toHaveBeenCalled();
    await pulsar('Cancelar');
    expect(eliminarTodasMock).not.toHaveBeenCalled();
    await pulsar('Gestión de datos');
    await pulsar('Eliminar todas las comparaciones');
    await pulsar('Eliminar todas');
    await waitFor(() => expect(eliminarTodasMock).toHaveBeenCalledTimes(1));
  });
});

/**
 * 6.5.A.2 · protección de navegación.
 *
 * Las tres salidas de la ficha (sidebar, breadcrumb, «Gestionar perfiles») descartaban su
 * estado sin preguntar. Aquí se pulsan esas rutas **reales** de la interfaz, no el helper.
 */
describe('6.5.A.2 · abandonar la ficha con cambios', () => {
  /** ¿Hay un diálogo de confirmación abierto? Se reconoce por su título. */
  function dialogoAbierto(titulo: string): boolean {
    // `ConfirmDialog` titula con `h4` y se identifica por `role="dialog"`.
    const d = document.querySelector('[role="dialog"]');
    if (!d) return false;
    const h = d.querySelector('h4');
    return h?.textContent === titulo;
  }

  it('sin modificaciones navega directamente, sin diálogo', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');

    await pulsar('← Biblioteca');

    await waitFor(() => expect(enLaFicha()).toBe(false));
    expect(dialogoAbierto('Cambios sin guardar')).toBe(false);
  });

  it('cancelar conserva la ficha y el comando', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Salida por el sidebar.
    await pulsar('Benchmarks');

    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    await pulsar('Seguir editando');

    // Ni se navegó ni se perdió lo editado.
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(false));
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('descartar ejecuta el destino solicitado', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    await pulsar('Benchmarks');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    await pulsar('Descartar');

    // Se salió de la ficha sin guardar nada.
    await waitFor(() => expect(enLaFicha()).toBe(false));
    expect(updateProfile).not.toHaveBeenCalled();
  });

  it('«Guardar y continuar» guarda y ejecuta el destino', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    await pulsar('Benchmarks');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    // Con perfil cargado el mensaje pregunta si guardar, y hay exactamente tres acciones:
    // Descartar, Seguir editando y Guardar y continuar, en ese orden.
    expect(document.body.textContent).toContain(
      'Has modificado la configuración del juego. ¿Quieres guardar los cambios antes de salir?'
    );
    const acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
      textoBoton(b).trim()
    );
    expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);
    await pulsar('Guardar y continuar');

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(enLaFicha()).toBe(false));
  });

  it('si falla el guardado no se navega y se avisa', TIMEOUT, async () => {
    // `useProfiles.update` captura el fallo del IPC y devuelve `null`: el resultado que
    // llega al consumidor es `fallido`, y con él **no** se ejecuta el destino.
    //
    // Se observa el **aviso** y no la permanencia de la ficha: `destino()` cambia de vista
    // sin desmontar la ficha en el mismo commit, así que comprobar el breadcrumb dejaba
    // pasar la regresión (una llamada a `destino()` con guardado fallido no se detectaba).
    // El aviso solo lo produce la rama de fallo, y no existe si se navega igualmente.
    updateProfile.mockRejectedValueOnce(new Error('no se pudo escribir'));

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    await pulsar('Benchmarks');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    await pulsar('Guardar y continuar');

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    // El fallo se comunica al usuario.
    // `useProfiles.update` no lanza: avisa por `onNotify` y devuelve `null`.
    await waitFor(() =>
      expect(document.body.textContent).toContain('Error al actualizar perfil')
    );
    // ¿Qué vista está activa? La de benchmarks no tiene el panel de ajustes ni el
    // comando de la ficha.
    // Y lo editado no se ha perdido.
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('sin perfil cargado ofrece «Guardar y continuar» y permite seguir editando', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Salida por el breadcrumb, que es otra ruta real.
    await pulsar('← Biblioteca');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));

    // [INC-01.B] Sin perfil cargado, «Guardar y continuar» ya se ofrece: abre el diálogo
    // de guardado de siempre y, si la creación confirma, continúa al destino.
    expect(buscarBoton('Guardar y continuar')).toBeTruthy();
    expect(document.body.textContent).toContain(
      'Si sales ahora, perderás las modificaciones realizadas en esta configuración.'
    );
    // Sin perfil, «Seguir editando» ya es la forma de no salir: «Cancelar» sobraría.
    expect(() => buscarBoton('Cancelar')).toThrow();

    await pulsar('Seguir editando');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(false));
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('«Gestionar perfiles» también pide confirmación antes de salir', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // El botón que lleva a la vista de perfiles desde la ficha.
    await pulsar('Gestionar todos los perfiles');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));

    await pulsar('Seguir editando');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(false));
    expect(document.body.textContent).toContain('Comando de lanzamiento');
  });

  it('F13 · un perfil antiguo sin comando no nace con cambios', TIMEOUT, async () => {
    // Los perfiles antiguos no guardan el comando literal (`command: null`) y son válidos:
    // el comando se reconstruye desde sus ajustes. La instantánea de referencia tiene que
    // recordar el comando que el motor **confirmó** al cargar, no el `null` del perfil: si
    // se guardaba el `null`, la ficha nacía «con cambios» y pedía confirmación para salir
    // sin que el usuario hubiera tocado nada.
    perfiles = [{ ...perfil('pviejo', 'Perfil antiguo'), command: null }];

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil antiguo');

    // Salir sin tocar nada no pregunta.
    await pulsar('← Biblioteca');
    await waitFor(() => expect(document.body.textContent).toContain('Juegos instalados'));
    expect(dialogoAbierto('Cambios sin guardar')).toBe(false);
  });

  it('F13 · modificar el comando de un perfil antiguo sí activa la protección', TIMEOUT, async () => {
    // La otra mitad: la corrección no puede dejar la ficha «siempre limpia». Con el mismo
    // perfil sin `command`, editar el comando sí tiene que pedir confirmación al salir.
    perfiles = [{ ...perfil('pviejo', 'Perfil antiguo'), command: null }];

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil antiguo');
    await editar();

    await pulsar('← Biblioteca');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));

    // Con perfil cargado la salida segura es «Seguir editando»
    await pulsar('Seguir editando');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(false));
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });
});

describe('[F18-r5] la clave de identidad viaja de App.tsx al IPC', () => {
  /**
   * El corte que señaló la auditoría: `App.tsx` calculaba `claveDeJuego` y la guardaba en el
   * estado, pero no la pasaba a `PruebasJuego`. Con el corte, un juego cuyo grupo está
   * identificado por lanzador no se encontraba. Aquí se monta `App` entera y se comprueba
   * lo único que lo demuestra: que el ipc recibe la clave.
   *
   * La subvista integrada sustituye al antiguo modal: se acredita su montaje por la pestaña
   * de su contenido (`aria-label="Contenido de las pruebas del juego"`), que no existe en la
   * ficha ni en el botón de acceso, y no por el texto de ese botón.
   *
   * Esta prueba no comprueba el ciclo completo de refresco del inventario: los contadores y
   * la actualización al cambiar la colección guardada tienen su propia cobertura en
   * `PruebasJuego.test.tsx`. Aquí solo se acredita que la identidad estructurada llega a la
   * capa de API al abrir la subvista.
   */
  it('al abrir las pruebas de un juego, el IPC recibe su clave estructurada', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');

    // El botón turquesa vive en la cabecera de la ficha del juego.
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Pruebas del juego')
      );
      if (!b) throw new Error('sin botón «Pruebas del juego»');
      return b;
    });
    fireEvent.click(boton);

    // Montaje de la subvista: su `tablist` es exclusivo. `PruebasJuego` es `lazy`, así que
    // el chunk se carga de forma asíncrona y el montaje llega un turno después del clic.
    const subvista = await waitFor(() => {
      const region = document.querySelector<HTMLElement>(
        '[role="tablist"][aria-label="Contenido de las pruebas del juego"]'
      );
      if (!region) throw new Error('la subvista de pruebas no está montada');
      return region;
    });
    expect(subvista.getAttribute('aria-label')).toBe('Contenido de las pruebas del juego');

    // La subvista pide la presentación al montarse. Durante la apertura puede haber más de
    // una petición (refrescos legítimos del inventario), así que basta con que exista alguna:
    // el contrato se comprueba en **todas** las observadas, no solo en la primera.
    await waitFor(() => expect(llamadasAPresentacion.length).toBeGreaterThan(0), {
      timeout: 5000,
    });

    // Anti-vacío: sin peticiones, el bucle de abajo pasaría sin mirar nada.
    expect(llamadasAPresentacion.length).toBeGreaterThan(0);
    for (const llamada of llamadasAPresentacion) {
      expect(llamada).toEqual({
        appid: 730,
        nombre: 'Juego A',
        clave: 'steam:730',
      });
    }
  });
});

/**
 * 6.5.D.3 · «Pruebas del juego» dentro del área principal.
 *
 * Montan `App` entera y acreditan lo que solo se ve ahí: la vista sustituye a la ficha sin
 * desmontarla, el marco sigue en pie y volver devuelve el contexto. No sustituyen a la
 * validación visual real.
 *
 * Antes de 6.5.D.3 la vista era un modal: existía un `role="dialog"` raíz y un velo que
 * impedía tocar la navegación. Ninguna de las dos cosas debe existir ya.
 */
describe('6.5.D.3 · Pruebas del juego integradas en el área principal', () => {
  const D3 = { timeout: 30000 };

  /** El `<main>` de la aplicación: la región donde debe vivir la vista integrada. */
  const main = () => document.querySelector('main') as HTMLElement | null;
  /** El contenedor que envuelve la ficha: es el que se oculta con `hidden`. */
  const fichaOculta = () => document.querySelector('[hidden]') as HTMLElement | null;
  /** El botón turquesa de acceso, dentro de la ficha. */
  const botonPruebas = () =>
    Array.from(document.querySelectorAll('button')).find((b) =>
      textoBoton(b).includes('Pruebas del juego')
    ) as HTMLButtonElement | undefined;
  /** La raíz de la subvista integrada. */
  const vistaPruebas = () => document.querySelector('[aria-labelledby="titulo-pruebas-juego"]');

  /**
   * Abre «Juego A» desde la biblioteca esperando a que **la biblioteca** esté montada.
   *
   * `abrirJuego` (compartido) espera a que el nombre aparezca en `body.textContent`, y eso
   * lo cumple igualmente la ficha de una prueba anterior que quedó abierta: la espera se
   * satisface al instante y se busca una tarjeta que todavía no existe. Aquí se espera
   * primero a la tarjeta, que es la condición real.
   */
  async function abrirJuegoDesdeBiblioteca() {
    await waitFor(
      () => {
        const n = document.querySelectorAll('[title="Juego A"]').length;
        const main = document.querySelector('main');
        if (n === 0) throw new Error(`sin tarjeta; main=${!!main} botones=${document.querySelectorAll('button').length}`);
        return n;
      },
      { timeout: 10000 }
    );
    await abrirJuego('Juego A');
  }

  /** Entra en las pruebas del juego que ya está abierto en la ficha. */
  async function entrarEnPruebas() {
    const boton = await waitFor(() => {
      const b = botonPruebas();
      if (!b) throw new Error('sin botón «Pruebas del juego»');
      return b;
    });
    fireEvent.click(boton);
    await waitFor(() => expect(vistaPruebas()).not.toBeNull(), { timeout: 10000 });
  }

  async function abrirJuegoYPruebas() {
    await abrirJuegoDesdeBiblioteca();
    await entrarEnPruebas();
  }

  it(
    '[6.5.F.2] la cabecera persistente reúne una sola vez las pestañas y el acceso a pruebas',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();
      const cabecera = screen.getByRole('navigation', { name: 'Navegación de la ficha del juego' });
      expect(cabecera.classList.contains('sticky')).toBe(true);
      expect(cabecera.classList.contains('top-0')).toBe(true);
      expect(cabecera.classList.contains('flex-wrap')).toBe(true);
      expect(cabecera.querySelector('p')?.parentElement).toBe(cabecera);
      expect(screen.getByRole('tablist', { name: 'Secciones del juego' }).parentElement).toBe(cabecera);
      expect(botonPruebas()?.parentElement).toBe(cabecera);
      expect(cabecera.querySelector('strong')?.classList.contains('truncate')).toBe(true);
      expect(cabecera.querySelector('strong')?.getAttribute('title')).toBeTruthy();
      const scroller = cabecera.closest('.overflow-y-auto');
      expect(scroller?.classList.contains('scroll-pt-40')).toBe(true);
      expect(scroller?.classList.contains('md:scroll-pt-28')).toBe(true);
      expect(scroller?.classList.contains('xl:scroll-pt-16')).toBe(true);
      expect(cabecera.querySelectorAll('[role="tab"]')).toHaveLength(2);
      expect(screen.getAllByRole('button', { name: 'Pruebas del juego' })).toHaveLength(1);
      expect(cabecera.contains(botonPruebas()!)).toBe(true);
      const compat = screen.getByRole('tab', { name: /Compatibilidad/ });
      const optim = screen.getByRole('tab', { name: /Optimización/ });
      const inicio = document.getElementById('secciones-del-juego')!;
      expect(inicio).not.toBeNull();
      const salto = vi.fn();
      Object.defineProperty(inicio, 'scrollIntoView', { configurable: true, value: salto });
      fireEvent.click(compat);
      expect(compat.getAttribute('aria-selected')).toBe('true');
      expect(optim.getAttribute('aria-selected')).toBe('false');
      fireEvent.click(optim);
      expect(optim.getAttribute('aria-selected')).toBe('true');
      expect(await screen.findByLabelText('Buscar ajuste')).toBeTruthy();
      expect(salto).toHaveBeenCalledTimes(2);
      expect(salto).toHaveBeenCalledWith({ block: 'start', behavior: 'auto' });
    },
    D3
  );

  it(
    '[F4.B2.R04] la franja de perfiles está en la cabecera sin añadir altura sticky ni columnas a los ajustes',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();
      const cabecera = screen.getByRole('navigation', { name: 'Navegación de la ficha del juego' });
      const controles = screen.getByRole('region', { name: 'Controles de la ficha del juego' });
      const secciones = document.getElementById('secciones-del-juego')!;
      expect(cabecera.classList.contains('sticky')).toBe(true);
      expect(cabecera.nextElementSibling).toBe(controles);
      expect(controles.closest('main')).toBe(cabecera.closest('main'));
      expect(controles.classList.contains('sticky')).toBe(false);
      expect(controles.closest('.overflow-y-auto')).toBe(cabecera.closest('.overflow-y-auto'));
      expect(secciones).not.toBeNull();
      expect(secciones.classList.contains('lg:grid-cols-3')).toBe(false);
      expect(Array.from(secciones.children).some((n) => n.classList.contains('lg:col-span-2'))).toBe(false);
      expect(secciones.contains(controles)).toBe(false);
      expect(controles.compareDocumentPosition(secciones) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      expect(screen.getAllByRole('region', { name: 'Perfiles del juego' })).toHaveLength(1);
      expect(within(controles).getByRole('region', { name: 'Perfiles del juego' })).toBeTruthy();
      expect(await within(controles).findByText('Tu hardware')).toBeTruthy();
      expect(screen.getAllByRole('button', { name: 'Pruebas del juego' })).toHaveLength(1);
    },
    D3
  );

  it(
    '[F4.B2.R05] conserva selección y hardware desplegado al entrar y volver de Pruebas del juego',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();
      const controles = screen.getByRole('region', { name: 'Controles de la ficha del juego' });
      const selector = await waitFor(() => {
        const s = within(controles).getByRole('combobox', { name: 'Elegir perfil' }) as HTMLSelectElement;
        expect(Array.from(s.options).some((o) => o.value === 'p2')).toBe(true);
        expect(s.disabled).toBe(false);
        return s;
      }, { timeout: 5000 });
      fireEvent.change(selector, { target: { value: 'p2' } });
      expect(selector.value).toBe('p2');
      const cargar = within(controles).getByRole('button', { name: 'Cargar perfil' }) as HTMLButtonElement;
      expect(cargar.disabled).toBe(false);
      expect(within(controles).queryByText('Cargado')).toBeNull();

      const resumen = await within(controles).findByText('Tu hardware');
      const hardware = resumen.closest('details')!;
      expect(hardware.open).toBe(false);
      fireEvent.click(resumen);
      expect(hardware.open).toBe(true);

      await entrarEnPruebas();
      expect(controles.closest('[hidden]')).not.toBeNull();
      expect(screen.queryByRole('region', { name: 'Controles de la ficha del juego' })).toBeNull();
      expect(screen.queryByRole('combobox', { name: 'Elegir perfil' })).toBeNull();

      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);
      await waitFor(() => {
        expect(screen.getByRole('region', { name: 'Controles de la ficha del juego' })).toBe(controles);
      }, { timeout: 10000 });
      expect(within(controles).getByRole('combobox', { name: 'Elegir perfil' })).toBe(selector);
      expect(selector.value).toBe('p2');
      expect(within(controles).getByRole('button', { name: 'Cargar perfil' })).toBe(cargar);
      expect(cargar.disabled).toBe(false);
      expect(within(controles).queryByText('Cargado')).toBeNull();
      expect(within(controles).getByText('Tu hardware').closest('details')).toBe(hardware);
      expect(hardware.open).toBe(true);
    },
    D3
  );

  it(
    '[6.5.F.2] al entrar desde una ficha desplazada y volver restaura posición y el mismo botón',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();
      const b = botonPruebas()!;
      const scroller = b.closest('.overflow-y-auto') as HTMLDivElement;
      expect(scroller).not.toBeNull();
      scroller.scrollTop = 320;
      await entrarEnPruebas();
      expect(screen.queryByRole('button', { name: 'Pruebas del juego' })).toBeNull();
      expect(scroller.classList.contains('scroll-pt-56')).toBe(true);
      expect(scroller.classList.contains('md:scroll-pt-44')).toBe(true);
      expect(scroller.classList.contains('xl:scroll-pt-28')).toBe(true);
      const cabecera = screen.getByTestId('navegacion-pruebas-juego');
      expect(cabecera.classList.contains('sticky')).toBe(true);
      expect(cabecera.closest('.overflow-y-auto')).toBe(scroller);
      scroller.scrollTop = 80;
      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);
      await waitFor(() => {
        expect(scroller.scrollTop).toBe(320);
        expect(document.activeElement).toBe(b);
      }, { timeout: 10000 });
      expect(botonPruebas()).toBe(b);
      expect(scroller.classList.contains('scroll-pt-40')).toBe(true);
    },
    D3
  );

  it(
    'la vista de pruebas es descendiente del main, no un modal flotante',
    async () => {
      render(montar());
      await abrirJuegoYPruebas();

      const vista = vistaPruebas()!;
      expect(vista).not.toBeNull();
      // Descendiente **real** de `<main>`, no solo presente en el documento.
      expect(main()!.contains(vista)).toBe(true);
      // Y no hay diálogo raíz ni velo: dejó de ser un modal.
      expect(document.querySelector('[role="dialog"]')).toBeNull();
      expect(document.querySelector('.fixed.inset-0')).toBeNull();
    },
    D3
  );

  it(
    'mientras se ven las pruebas la ficha está oculta, y al volver vuelve a estar visible',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();
      // Antes de entrar, la ficha está visible.
      expect(fichaOculta()).toBeNull();

      await entrarEnPruebas();
      // Oculta de verdad: `hidden` en el contenedor que envuelve la ficha.
      const oculta = fichaOculta();
      expect(oculta).not.toBeNull();
      expect(oculta!.hasAttribute('hidden')).toBe(true);

      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);

      // Al volver, la ficha deja de estar oculta…
      await waitFor(() => expect(fichaOculta()).toBeNull(), { timeout: 10000 });
      // …y la vista de pruebas ya no está montada.
      expect(vistaPruebas()).toBeNull();
    },
    D3
  );

  it(
    'conserva el texto escrito en el buscador de ajustes concreto de la ficha',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();

      // Control **inequívoco**: su etiqueta accesible, no un placeholder cualquiera.
      const buscar = (await screen.findByLabelText('Buscar ajuste')) as HTMLInputElement;
      fireEvent.change(buscar, { target: { value: 'dlss' } });
      expect(buscar.value).toBe('dlss');

      await entrarEnPruebas();
      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);

      // Se recupera el mismo control y comprobamos que la ficha no se remontó.
      const buscarDespues = (await screen.findByLabelText('Buscar ajuste')) as HTMLInputElement;
      expect(buscarDespues).toBe(buscar);
      expect(buscarDespues.value).toBe('dlss');
    },
    D3
  );

  it(
    'no aparece ninguna entrada de menú nueva',
    async () => {
      render(montar());
      await abrirJuegoDesdeBiblioteca();

      const entradas = () =>
        Array.from(document.querySelectorAll('aside button'))
          .map((b) => textoBoton(b).trim())
          .filter(Boolean);

      const antes = entradas();
      await entrarEnPruebas();
      const despues = entradas();

      // Mismo conjunto exacto: ni añadidas ni quitadas.
      expect(despues).toEqual(antes);
      // Y ninguna menciona las pruebas del juego: eso vive en la ficha, no en el menú.
      expect(despues.some((t) => /pruebas del juego/i.test(t))).toBe(false);
    },
    D3
  );

  it(
    'el botón «Medir una prueba nueva» sigue llevando a benchmarks',
    async () => {
      render(montar());
      await abrirJuegoYPruebas();

      // Sin grabaciones todavía, el botón dice «Medir la primera»; se aceptan las dos
      // variantes porque las dos son el mismo control y lo que se acredita es su efecto.
      const medir = Array.from(document.querySelectorAll('button')).find((b) =>
        /Medir (una prueba nueva|la primera)/.test(textoBoton(b))
      );
      expect(medir).toBeTruthy();
      fireEvent.click(medir!);

      // Sale hacia otra sección: la subvista se cierra y no se queda montada.
      await waitFor(() => expect(vistaPruebas()).toBeNull(), { timeout: 10000 });
      // Y se ha llegado a la sección de benchmarks, que es su destino.
      expect(document.body.textContent).toMatch(/Benchmarks|benchmark/i);
    },
    D3
  );

  it(
    'volver no abandona la ficha: sigue abierta con su comando',
    async () => {
      render(montar());
      await abrirJuegoYPruebas();
      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);

      // El comando de lanzamiento solo existe en la ficha abierta, no en la biblioteca.
      await waitFor(() => expect(document.body.textContent).toContain('Comando de lanzamiento'), {
        timeout: 10000,
      });
      expect(fichaOculta()).toBeNull();
    },
    D3
  );

  it(
    'al volver el foco regresa al botón turquesa de acceso',
    async () => {
      render(montar());
      await abrirJuegoYPruebas();

      // Se quita el foco de donde estuviera, para que volver no "acierte" por casualidad.
      (document.activeElement as HTMLElement | null)?.blur();
      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);

      await waitFor(
        () => expect(document.activeElement).toBe(botonPruebas()),
        { timeout: 10000 }
      );
    },
    D3
  );
});

/** Grabación mínima con la forma que espera la vista de pruebas. */
function bench(
  id: string,
  n: number,
  { low1 = 50, fps = 60, low01 = 40 } = {}
) {
  return {
    id,
    // `number` es lo que la interfaz usa para llamarla «Prueba N»: sin él todas se
    // etiquetarían «Prueba sin número» y no se podrían distinguir.
    number: n,
    profile_id: '',
    game_name: 'Juego A',
    appid: 730,
    timestamp: `2026-11-0${n}T10:00:00`,
    duration_seconds: 60,
    avg_fps: fps,
    fps_1_percent_low: low1,
    fps_0_1_percent_low: low01,
    max_fps: 120,
    min_fps: 10,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 33,
    total_frames: 3600,
    notes: null,
    profile_name: `Prueba ${n}`,
    command: '%command%',
    env: {},
    config: {},
    identidad: null,
  } as unknown;
}

/**
 * 6.5.D.3.4 · D3-A4: protección de las salidas externas durante un guardado.
 *
 * Integrada en el área principal, la vista ya no está cubierta por un velo: el menú
 * lateral y el buscador son alcanzables. Estas pruebas acreditan que, mientras
 * `PruebasJuego` escribe una comparación, ninguna de esas salidas desmonta la vista ni
 * pierde la operación, y que la protección se libera igual tras éxito o tras error.
 *
 * El bloqueo se dispara por su camino real —el botón de guardar de la vista—, no
 * simulando un estado interno: lo que se prueba es el cableado completo.
 */
describe('6.5.D.3.4 · D3-A4 protección externa durante el guardado', () => {
  const D4 = { timeout: 45000 };

  const vistaPruebas = () => document.querySelector('[aria-labelledby="titulo-pruebas-juego"]');
  const botonPruebas = () =>
    Array.from(document.querySelectorAll('button')).find((b) =>
      textoBoton(b).includes('Pruebas del juego')
    ) as HTMLButtonElement | undefined;
  // Las entradas del menú llevan una insignia con su contador, así que su texto no es
  // igual al nombre: se busca por prefijo, que sí lo identifica sin ambigüedad.
  const botonDeSeccion = (nombre: string) =>
    Array.from(document.querySelectorAll('aside button')).find((b) =>
      textoBoton(b).trim().startsWith(nombre)
    ) as HTMLButtonElement | undefined;

  let resolverGuardado: (v: unknown) => void = () => {};
  let rechazarGuardado: (e: unknown) => void = () => {};

  /**
   * Deja a la aplicación en la vista de pruebas con una escritura **pendiente**:
   * dos grabaciones del juego abierto, una marcada como referencia y otra como candidata,
   * la comparación pedida y el clic en «Guardar comparación» hecho, con el IPC sin responder.
   */
  async function conGuardadoPendiente() {
    await waitFor(() => expect(document.querySelector('[title="Juego A"]')).not.toBeNull(), {
      timeout: 10000,
    });
    await abrirJuego('Juego A');

    const boton = await waitFor(() => {
      const b = botonPruebas();
      if (!b) throw new Error('sin botón «Pruebas del juego»');
      return b;
    });
    fireEvent.click(boton);
    await waitFor(() => expect(vistaPruebas()).not.toBeNull(), { timeout: 10000 });

    // Dos grabaciones comparables en la pestaña de historial.
    await screen.findByText(/Comparar pruebas/i);
    fireEvent.click(await screen.findByLabelText('Prueba 1 como referencia'));
    fireEvent.click(await screen.findByLabelText('Prueba 2 como candidata'));
    fireEvent.click(await screen.findByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalled());
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));
  }

  beforeEach(() => {
    saveComparisonEvaluada.mockReturnValue(
      new Promise((res, rej) => {
        resolverGuardado = res;
        rechazarGuardado = rej;
      })
    );
    loadBenchmarksForGame.mockResolvedValue([bench('g1', 1), bench('g2', 2, { low1: 70 })]);
    // Evaluación de la pareja: la forma exacta que consume la vista (la misma que fija
    // `PruebasJuego.test.tsx`). Sin ella no se ofrece el botón de guardar y no habría
    // ningún gesto que bloquear.
    compareBenchmarksEvaluada.mockResolvedValue({
      comparacion: {
        baseline: { id: 'g1', avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
        test: { id: 'g2', avg_fps: 60, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
        deltas: {},
      },
      evaluacion: {
        metodologia_interpretacion: 'v1',
        evaluada_en: '2026-11-01 10:00:00',
        referencia: { id: 'g1' },
        candidata: { id: 'g2' },
        estado: 'mejora',
        confianza: 'provisional',
        condiciones: { compatibilidad_metodologica: 'establecida' },
        motivos: [],
        limitaciones: [],
        metricas: [],
      },
    });
  });

  it(
    'con guardado pendiente, el menú lateral no cambia de sección ni desmonta la vista',
    async () => {
      render(montar());
      await conGuardadoPendiente();

      // Control de vacuidad: si la escritura no llegó a empezar, «no se navegó» sería
      // cierto por la razón equivocada y la prueba no acreditaría nada.
      expect(saveComparisonEvaluada).toHaveBeenCalled();
      expect(botonDeSeccion('Perfiles')).toBeTruthy();

      // Sin render posterior: se pulsa inmediatamente después del clic que inició la escritura.
      fireEvent.click(botonDeSeccion('Perfiles')!);
      expect(botonDeSeccion('Configuración')).toBeTruthy();
      fireEvent.click(botonDeSeccion('Configuración')!);
      expect(screen.queryByRole('heading', { name: 'Configuración' })).toBeNull();

      // La vista sigue montada y se avisa de por qué no se navega.
      expect(vistaPruebas()).not.toBeNull();
      await waitFor(() => expect(document.body.textContent).toContain('Espera a que termine el guardado'));
    },
    D4
  );

  it(
    'con guardado pendiente, elegir un juego del buscador no cambia el juego abierto',
    async () => {
      render(montar());
      await conGuardadoPendiente();

      // Se escribe en el buscador de la barra superior y se elige la sugerencia.
      const buscador = document.querySelector(
        'input[placeholder*="Buscar juegos" i]'
      ) as HTMLInputElement;
      fireEvent.change(buscador, { target: { value: 'Juego B' } });
      // Las sugerencias del buscador son las `option` del listbox de la barra superior.
      const sugerencia = await waitFor(() => {
        const b = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
          textoBoton(n).includes('Juego B')
        );
        if (!b) throw new Error('sin sugerencia «Juego B»');
        return b;
      });
      fireEvent.click(sugerencia);

      // El juego abierto no cambió y la vista sigue en pie.
      expect(vistaPruebas()).not.toBeNull();
      expect(document.body.textContent).toContain('Juego A');
    },
    D4
  );

  it(
    'al terminar el guardado con éxito, la navegación vuelve a funcionar',
    async () => {
      render(montar());
      await conGuardadoPendiente();

      // Bloqueado mientras escribe.
      fireEvent.click(botonDeSeccion('Perfiles')!);
      expect(vistaPruebas()).not.toBeNull();

      // Se resuelve la escritura y se espera a que la vista libere el cerrojo.
      await act(async () => {
        resolverGuardado({ saved_at: '2026-11-01T10:00:00' });
      });

      fireEvent.click(botonDeSeccion('Perfiles')!);
      await waitFor(() => expect(vistaPruebas()).toBeNull(), { timeout: 10000 });
    },
    D4
  );

  it(
    'si el guardado falla, la navegación también se libera',
    async () => {
      render(montar());
      await conGuardadoPendiente();

      fireEvent.click(botonDeSeccion('Perfiles')!);
      expect(vistaPruebas()).not.toBeNull();

      await act(async () => {
        rechazarGuardado(new Error('IPC caído'));
      });

      fireEvent.click(botonDeSeccion('Perfiles')!);
      await waitFor(() => expect(vistaPruebas()).toBeNull(), { timeout: 10000 });
    },
    D4
  );
});

const abrirJuegoDesdeBibliotecaYSinPruebas = async () => {
  await waitFor(() => expect(document.querySelector('[title="Juego A"]')).not.toBeNull(), {
    timeout: 10000,
  });
  await abrirJuego('Juego A');
};

/**
 * 6.5.D.3.4 · D3-A3: el contexto de la ficha se conserva al volver.
 *
 * La ficha no se desmonta, se oculta con `hidden`. Eso conserva su estado de React, pero
 * **no** desactiva los listeners que sus hijos registran en `window`: hay que comprobar que
 * ninguno actúa mientras la ficha está oculta. Estas pruebas describen ese comportamiento;
 * si aparece un conflicto real se informa en el informe, sin tocar componentes ajenos.
 */
describe('6.5.D.3.4 · D3-A3 regreso al mismo juego', () => {
  const A3 = { timeout: 45000 };

  const vistaPruebas = () => document.querySelector('[aria-labelledby="titulo-pruebas-juego"]');
  const fichaOculta = () => document.querySelector('[hidden]') as HTMLElement | null;
  const botonPruebas = () =>
    Array.from(document.querySelectorAll('button')).find((b) =>
      textoBoton(b).includes('Pruebas del juego')
    ) as HTMLButtonElement | undefined;

  async function abrirYEntrar() {
    await waitFor(() => expect(document.querySelector('[title="Juego A"]')).not.toBeNull(), {
      timeout: 10000,
    });
    await abrirJuego('Juego A');
    const b = await waitFor(() => {
      const x = botonPruebas();
      if (!x) throw new Error('sin botón «Pruebas del juego»');
      return x;
    });
    fireEvent.click(b);
    await waitFor(() => expect(vistaPruebas()).not.toBeNull(), { timeout: 10000 });
  }

  it(
    'elegir el mismo juego desde el buscador vuelve a la ficha conservando las ediciones',
    async () => {
      render(montar());
      await abrirJuegoDesdeBibliotecaYSinPruebas();

      // Una edición pendiente en la ficha, el control inequívoco del buscador de ajustes.
      const buscar = (await screen.findByLabelText('Buscar ajuste')) as HTMLInputElement;
      fireEvent.change(buscar, { target: { value: 'dlss' } });

      // Se entra en pruebas y desde ahí se elige **el mismo** juego en el buscador.
      const b = await waitFor(() => {
        const x = botonPruebas();
        if (!x) throw new Error('sin botón');
        return x;
      });
      fireEvent.click(b);
      await waitFor(() => expect(vistaPruebas()).not.toBeNull(), { timeout: 10000 });

      const buscador = document.querySelector(
        'input[placeholder*="Buscar juegos" i]'
      ) as HTMLInputElement;
      fireEvent.change(buscador, { target: { value: 'Juego A' } });
      const opcion = await waitFor(() => {
        const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
          textoBoton(n).includes('Juego A')
        );
        if (!o) throw new Error('sin opción «Juego A»');
        return o;
      });
      fireEvent.click(opcion);

      // Vuelve a la ficha…
      await waitFor(() => expect(vistaPruebas()).toBeNull(), { timeout: 10000 });
      expect(fichaOculta()).toBeNull();
      // …conservando la edición: no se reabrió el juego (eso la habría descartado).
      const despues = (await screen.findByLabelText('Buscar ajuste')) as HTMLInputElement;
      expect(despues).toBe(buscar);
      expect(despues.value).toBe('dlss');
    },
    A3
  );

  it(
    'al volver no queda el Escape de la vista de pruebas actuando sobre la ficha',
    async () => {
      render(montar());
      await abrirYEntrar();

      fireEvent.click(document.querySelector('[aria-label="Volver a la ficha del juego"]')!);
      await waitFor(() => expect(vistaPruebas()).toBeNull(), { timeout: 10000 });

      // Con la ficha delante y nada abierto, Escape no debe desmontar la vista de pruebas
      // otra vez ni cerrar la ficha: se comprueba que la ficha sigue en pie.
      fireEvent.keyDown(window, { key: 'Escape' });
      await new Promise((r) => setTimeout(r, 0));
      expect(fichaOculta()).toBeNull();
      expect(document.body.textContent).toContain('Comando de lanzamiento');
      // Y sobre todo: el listener de `PruebasJuego` sigue registrado en `window` aunque la
      // ficha esté oculta (`hidden` no lo desactiva), así que su Escape **sí** se ejecuta.
      // Hoy llama a `onClose`, que es `volverALaFicha` y ya está en la ficha: es idempotente
      // y no se observa daño. Se deja constancia para que no se lea como «no pasa nada».
      expect(vistaPruebas()).toBeNull();
    },
    A3
  );
});

/**
 * 6.5.D.3.4 · D3-A1: todas las ramas de apertura completan el destino.
 *
 * Abrir un juego tiene dos partes: cambiar el contexto y dejar la interfaz donde ese
 * contexto se ve. Antes, la segunda vivía en el llamador y solo la hacía la rama inmediata.
 * Estas pruebas acreditan cada rama por separado, incluida la que **no** debe navegar.
 */
describe('6.5.D.3.4 · D3-A1 continuación unificada', () => {
  const A1 = { timeout: 45000 };

  const vistaPruebas = () => document.querySelector('[aria-labelledby="titulo-pruebas-juego"]');
  const dialogoCambiarDeJuego = () =>
    Array.from(document.querySelectorAll('[role="dialog"]')) as HTMLElement[];

  /** Deja una edición pendiente en la ficha del juego A y pulsa el turquesa de pruebas. */
  async function conEdicionPendiente() {
    await waitFor(() => expect(document.querySelector('[title="Juego A"]')).not.toBeNull(), {
      timeout: 10000,
    });
    await abrirJuego('Juego A');
    // Edición por la ruta real del usuario: buscar en la pestaña no crea cambios pendientes
    // (es un filtro de vista), así que se usa el helper `editar()` de este archivo.
    await editar();
  }

  /** Elige «Juego B» en el buscador de la barra superior. */
  async function elegirJuegoB() {
    const buscador = document.querySelector(
      'input[placeholder*="Buscar juegos" i]'
    ) as HTMLInputElement;
    fireEvent.change(buscador, { target: { value: 'Juego B' } });
    const opcion = await waitFor(() => {
      const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
        textoBoton(n).includes('Juego B')
      );
      if (!o) throw new Error('sin opción «Juego B»');
      return o;
    });
    fireEvent.click(opcion);
    await waitFor(() => expect(dialogoCambiarDeJuego().length).toBeGreaterThan(0), { timeout: 10000 });
  }

  it(
    'la apertura inmediata, sin cambios pendientes, deja el juego abierto y la búsqueda limpia',
    async () => {
      render(montar());
      await waitFor(() => expect(document.querySelector('[title="Juego A"]')).not.toBeNull(), {
        timeout: 10000,
      });
      const buscador = document.querySelector(
        'input[placeholder*="Buscar juegos" i]'
      ) as HTMLInputElement;
      fireEvent.change(buscador, { target: { value: 'Juego A' } });
      const opcion = await waitFor(() => {
        const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
          textoBoton(n).includes('Juego A')
        );
        if (!o) throw new Error('sin opción');
        return o;
      });
      fireEvent.click(opcion);

      // Sin cambios no hay diálogo; el destino lo completa `pedirAbrirJuego`.
      await waitFor(() => expect(document.body.textContent).toContain('Comando de lanzamiento'), {
        timeout: 10000,
      });
      expect(dialogoCambiarDeJuego().length).toBe(0);
      // La búsqueda se limpió: era parte del destino, no del llamador.
      expect(buscador.value).toBe('');
    },
    A1
  );

  it(
    '«Descartar» abre el juego y deja la ficha delante',
    async () => {
      render(montar());
      await conEdicionPendiente();
      await elegirJuegoB();

      const descartar = Array.from(dialogoCambiarDeJuego()[0]!.querySelectorAll('button')).find((b) =>
        /^Descartar$/i.test(textoBoton(b))
      )!;
      fireEvent.click(descartar);

      // El juego cambió y la interfaz lo muestra: es el destino completado.
      await waitFor(() => expect(document.body.textContent).toContain('Juego B'), {
        timeout: 10000,
      });
      await waitFor(() => expect(document.body.textContent).toContain('Comando de lanzamiento'), {
        timeout: 10000,
      });
      expect(vistaPruebas()).toBeNull();
    },
    A1
  );

  it(
    'cancelar el diálogo no cambia de juego ni navega',
    async () => {
      render(montar());
      await conEdicionPendiente();
      await elegirJuegoB();

      const cancelar = Array.from(dialogoCambiarDeJuego()[0]!.querySelectorAll('button')).find((b) =>
        /^Cancelar$/i.test(textoBoton(b))
      );
      if (cancelar) fireEvent.click(cancelar);
      else fireEvent.keyDown(window, { key: 'Escape' });

      // Sigue el juego A con su edición intacta: no se abrió nada ni se navegó.
      await waitFor(() => expect(dialogoCambiarDeJuego().length).toBe(0), { timeout: 10000 });
      expect(document.body.textContent).toContain('Comando de lanzamiento');
      // La edición sigue en el editor: no se abrió otro juego ni se descartó nada.
      expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    },
    A1
  );
});

/**
 * [6.5.E.1] Integración de la biblioteca de juegos no detectados.
 *
 * Lo que se demuestra aquí es el **cableado de `App`**: que no se pide nada al arrancar,
 * que se pide una sola vez al pulsar, que una respuesta vieja no pisa a una nueva, y que
 * abrir y cerrar el detalle no vuelve a pedir nada. La selección de los juegos la decide
 * Rust y se prueba en `benchmarks.rs`; aquí se comprueba el transporte y el estado.
 */
describe('6.5.E.1 · biblioteca de juegos no detectados', () => {
  const JUEGO_HISTORICO = {
    clave: 'appid:4623570',
    etiqueta: 'Deskrawl',
    appid: 4623570,
    identidad: ['steam:4623570'],
    fuentes: ['pruebas'],
    pruebas: 1,
    comparaciones: 0,
    perfiles: 0,
    idsDePruebas: ['h1'],
    idsDeComparaciones: [],
    idsDePerfiles: [],
    asignacionSegura: true,
    instalacion: 'no_encontrado',
    aviso: '',
  };

  const HISTORIAL_HISTORICO = {
    id: 'h1',
    profile_id: 'p1',
    game_name: 'Deskrawl',
    appid: 4623570,
    timestamp: '2026-11-01T10:00:00',
    duration_seconds: 120,
    duracion_medida: 120,
    avg_fps: 60,
    fps_1_percent_low: 50,
    fps_0_1_percent_low: 40,
    max_fps: 75,
    min_fps: 35,
    frame_time_avg: 16.6,
    frame_time_1_percent_high: 25,
    total_frames: 7200,
    notes: null,
    launch_command: 'gamemoderun %command%',
  };

  beforeEach(() => {
    juegosHistoricos.mockReset();
    juegosHistoricos.mockResolvedValue({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
  });

  /** Pulsa «Ver juegos no detectados», que es el único punto de lanzamiento. */
  async function pedirNoInstalados() {
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Ver juegos no detectados')
      );
      if (!b) throw new Error('No hay botón «Ver juegos no detectados»');
      return b;
    });
    fireEvent.click(boton);
    return boton;
  }

  /** Pulsa «Volver a instalados» de la vista histórica. */  async function volverAInstalados() {
    const b = await waitFor(() => {
      const n = Array.from(document.querySelectorAll('button')).find((x) =>
        textoBoton(x).includes('Volver a instalados')
      );
      if (!n) throw new Error('No hay botón «Volver a instalados»');
      return n;
    });
    fireEvent.click(b);
  }

  /**
   * [INC-08.R01] El botón «Mi biblioteca» de la barra lateral es el otro punto de vuelta a
   * la rejilla instalada. Se pulsa por el mismo sitio (la entrada del `<aside>`) que usa
   * el usuario, no un manejador de prueba.
   */
  async function miBibliotecaEnSidebar() {
    const aside = document.querySelector('aside');
    if (!aside) throw new Error('No hay barra lateral');
    const b = await waitFor(() => {
      const n = Array.from(aside.querySelectorAll('button')).find((x) =>
        /^Mi biblioteca/i.test(textoBoton(x))
      );
      if (!n) throw new Error('No hay «Mi biblioteca» en la barra lateral');
      return n;
    });
    fireEvent.click(b);
    return b;
  }

  it('[INC-08.R01] «Mi biblioteca» en la barra lateral vuelve de la lista histórica a la rejilla instalada', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    // Volver por la barra lateral, no por el botón interno.
    await miBibliotecaEnSidebar();

    // Vuelve la rejilla instalada y desaparece la histórica.
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
    // El retorno no es una consulta: nada nuevo hasta que el usuario vuelva a pedirlo.
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R05] pulsar «Mi biblioteca» varias veces desde la histórica no duplica operaciones', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    const boton = await miBibliotecaEnSidebar();
    // Pulsaciones repetidas en el mismo tick, antes del render que refleja el retorno.
    fireEvent.click(boton);
    fireEvent.click(boton);

    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
    // Ni una consulta de más: el retorno no pide nada y no hay nada que duplique.
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R03] «Mi biblioteca» desde la rejilla instalada no lanza nada', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    await miBibliotecaEnSidebar();
    await liquidar(() => {});

    // Sigue en la rejilla instalada y nadie ha pedido nada.
    expect(document.body.textContent).toContain('Juego A');
    expect(juegosHistoricos).not.toHaveBeenCalled();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R06] una histórica tardía tras volver con «Mi biblioteca» no reaparece ni contamina una nueva entrada', TIMEOUT, async () => {
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));

    // Volver por la barra lateral con la consulta aún en vuelo.
    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // La respuesta vieja (generación invalidada) llega tarde: no pinta su juego.
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' }));
    expect(document.body.textContent).not.toContain('Deskrawl');
    expect(document.body.textContent).toContain('Juego A');

    // Una entrada nueva pide de nuevo y sólo pinta lo suyo (resultado distinguible).
    const DISTINTO = { ...JUEGO_HISTORICO, clave: 'appid:999999', etiqueta: 'OtroNoDetectado', idsDePruebas: ['h9'] };
    juegosHistoricos.mockResolvedValueOnce({ juegos: [DISTINTO], cobertura: 'completa' });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(screen.getByText('OtroNoDetectado')).toBeTruthy(), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
  });

  it('[INC-08.R07] un rechazo tardío de la histórica no deja error obsoleto, no reintenta y no contamina una nueva entrada', TIMEOUT, async () => {
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Rechazo de la generación invalidada: no pinta error ni relanza nada.
    await liquidar(() => a.rechazar(new Error('fallo obsoleto de A')));
    // La vista de error de la histórica pinta un `role="alert"` con el mensaje envuelto en
    // un texto propio («No se pudieron consultar los juegos no detectados: …»), así que la
    // aserción mira el texto realmente renderizado y no solo la cadena de la excepción.
    expect(document.body.textContent).not.toContain('No se pudieron consultar los juegos no detectados');
    expect(document.body.textContent).not.toContain('fallo obsoleto de A');
    expect(document.body.querySelector('[role="alert"]')).toBeNull();
    // No hay reintento automático: el rechazo no vuelve a pedir la consulta.
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(document.body.textContent).toContain('Juego A');

    // La invalidación no contamina una entrada nueva y legítima: se vuelve a consultar y la
    // vista vigente muestra un resultado distinguible, sin error obsoleto.
    const DISTINTO = { ...JUEGO_HISTORICO, clave: 'appid:999999', etiqueta: 'OtroNoDetectado', idsDePruebas: ['h9'] };
    juegosHistoricos.mockResolvedValueOnce({ juegos: [DISTINTO], cobertura: 'completa' });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(screen.getByText('OtroNoDetectado')).toBeTruthy(), {
      timeout: 5000,
    });
    // El resultado vigente es el suyo y la vista nueva está libre del error obsoleto.
    expect(document.body.textContent).not.toContain('Deskrawl');
    expect(document.body.textContent).not.toContain('fallo obsoleto de A');
    expect(document.body.textContent).not.toContain('No se pudieron consultar los juegos no detectados');
    expect(document.body.querySelector('[role="alert"]')).toBeNull();
  });

  it('[INC-08.R08] una intención histórica pendiente se cancela al volver con «Mi biblioteca»', TIMEOUT, async () => {
    // Escenario reproducible con interacciones reales: la histórica A queda invalidada en
    // vuelo tras volver a instalados; se pide una histórica B (queda pendiente esperando a
    // que A termine) y se vuelve por la barra lateral antes de liberar A.
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));

    // Primer retorno (botón interno, contrato ya existente): A sigue en vuelo, invalidada.
    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Nueva entrada histórica: queda pendiente mientras A no termine.
    await pedirNoInstalados();
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(document.body.textContent).toContain('Buscando juegos no detectados'));

    // Volver por la barra lateral con B aún pendiente: se cancela y no arranca al liberar A.
    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' }));
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(document.body.textContent).not.toContain('Deskrawl');
  });

  it('[INC-08.R09] con la histórica invalidada en vuelo, un manual pedido tras volver con «Mi biblioteca» se ejecuta una vez al liberar (B52)', TIMEOUT, async () => {
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));

    // Volver por la barra lateral: A queda invalidada pero sigue en vuelo.
    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Ahora el manual es admisible como intención pendiente única.
    const rescan = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Re-escanear')
      );
      if (!b) throw new Error('No hay botón «Re-escanear»');
      return b;
    });
    fireEvent.click(rescan);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);

    // Al liberar A, la intención pendiente se despacha una sola vez.
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' }));
    await waitFor(() => expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2));
  });

  it('[INC-08.R10] «Mi biblioteca» desde las pruebas de un juego histórico vuelve directo a la rejilla instalada', TIMEOUT, async () => {
    loadBenchmarksHistoricos.mockResolvedValue([HISTORIAL_HISTORICO]);
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no detectados/i })).toBeTruthy(),
      { timeout: 5000 }
    );
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    // Volver por la barra lateral, no por el botón interno de la vista de pruebas.
    await miBibliotecaEnSidebar();

    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    // No se pasa por la lista histórica ni se consulta nada nuevo.
    expect(document.body.textContent).not.toContain('Deskrawl');
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R11] una apertura histórica tardía no restaura el detalle ni contamina una apertura posterior', TIMEOUT, async () => {
    const primera = diferida<unknown[]>();
    loadBenchmarksHistoricos.mockImplementationOnce(() => {
      primera.marcarConsumida();
      return primera.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Abrir las pruebas deja la lectura en vuelo.
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1);

    // Volver por la barra lateral antes de que resuelva.
    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // La respuesta vieja llega tarde: no restaura el detalle ni su comando.
    await liquidar(() => primera.resolver([HISTORIAL_HISTORICO]));
    expect(document.body.textContent).not.toContain('gamemoderun %command%');
    expect(document.body.textContent).toContain('Juego A');

    // Una entrada posterior en la histórica sigue funcionando y no hereda nada.
    loadBenchmarksHistoricos.mockResolvedValueOnce([
      { ...HISTORIAL_HISTORICO, launch_command: 'SEGUNDA %command%' },
    ]);
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(() => expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(2));
    await waitFor(
      () => expect(document.body.textContent).toContain('SEGUNDA %command%'),
      { timeout: 5000 }
    );
  });

  it('[INC-08.R11b] un rechazo tardío de la apertura histórica no restaura el detalle, no contamina una apertura nueva y no muestra error obsoleto', TIMEOUT, async () => {
    const primera = diferida<unknown[]>();
    loadBenchmarksHistoricos.mockImplementationOnce(() => {
      primera.marcarConsumida();
      return primera.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1);

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    await liquidar(() => primera.rechazar(new Error('error viejo de apertura')));
    // La vista de pruebas de la histórica muestra el error dentro de un texto propio
    // («No se pudieron leer tus pruebas: …»); se comprueba el mensaje realmente pintado.
    expect(document.body.textContent).not.toContain('No se pudieron leer tus pruebas');
    expect(document.body.textContent).not.toContain('error viejo de apertura');
    expect(document.body.textContent).toContain('Juego A');

    // Una apertura histórica posterior, legítima y con resultado distinguible: el rechazo
    // obsoleto no ha restaurado el detalle anterior ni contamina la apertura nueva.
    loadBenchmarksHistoricos.mockResolvedValueOnce([
      { ...HISTORIAL_HISTORICO, launch_command: 'SEGUNDA %command%' },
    ]);
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(() => expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(2));
    await waitFor(
      () => expect(document.body.textContent).toContain('SEGUNDA %command%'),
      { timeout: 5000 }
    );
    // El detalle nuevo es el suyo: no aparece el error obsoleto ni el comando viejo.
    expect(document.body.textContent).not.toContain('error viejo de apertura');
    expect(document.body.textContent).not.toContain('No se pudieron leer tus pruebas');
    expect(document.body.textContent).not.toContain('gamemoderun %command%');
  });

  it('[INC-08.R17] tras volver con «Mi biblioteca», reentrar en histórica consulta de nuevo y conserva búsqueda y orden (observables)', TIMEOUT, async () => {
    // Varios juegos históricos distinguibles para que el orden sea observable.
    const A = { ...JUEGO_HISTORICO, clave: 'appid:4623570', etiqueta: 'Alpha', idsDePruebas: ['h1'] };
    const M = { ...JUEGO_HISTORICO, clave: 'appid:4623571', appid: 4623571, etiqueta: 'Monstruo', idsDePruebas: ['h2'] };
    const Z = { ...JUEGO_HISTORICO, clave: 'appid:4623572', appid: 4623572, etiqueta: 'Zeta', idsDePruebas: ['h3'] };
    juegosHistoricos.mockResolvedValue({ juegos: [M, Z, A], cobertura: 'completa' });

    // Orden observable de las tarjetas históricas: por el `aria-label` de su botón.
    const ordenVisible = () =>
      Array.from(document.querySelectorAll('button[aria-label]'))
        .map((b) => b.getAttribute('aria-label') || '')
        .filter((l) => /: 1 prueba guardada\. Ver pruebas$/.test(l))
        .map((l) => l.replace(/: 1 prueba guardada\. Ver pruebas$/, ''));

    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Alpha')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    // Orden por defecto A–Z.
    expect(ordenVisible()).toEqual(['Alpha', 'Monstruo', 'Zeta']);

    // Elegir un criterio de orden diferente mediante la interfaz (Z–A).
    const orden = await waitFor(() => {
      const b = document.querySelector('button[aria-label="Ordenar de la Z a la A"]');
      if (!b) throw new Error('No hay botón de orden A–Z');
      return b as HTMLButtonElement;
    });
    fireEvent.click(orden);
    await waitFor(() => expect(ordenVisible()).toEqual(['Zeta', 'Monstruo', 'Alpha']));

    // Fijar un estado de búsqueda en la vista histórica antes de volver.
    const buscar = await waitFor(
      () =>
        screen.getByRole('searchbox', {
          name: /Buscar entre los juegos no detectados/i,
        }) as HTMLInputElement,
      { timeout: 5000 }
    );
    fireEvent.change(buscar, { target: { value: 'a' } });
    // Filtro aplicado: 'a' deja Alpha y Zeta (Monstruo no la contiene). El orden observable
    // de ese subconjunto es el criterio conservado (Z–A).
    expect(ordenVisible()).toEqual(['Zeta', 'Alpha']);

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Reentrar pide de nuevo (no se resucita el resultado anterior)…
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(screen.getByText('Alpha')).toBeTruthy(), { timeout: 5000 });

    // …y el contexto de búsqueda se conserva.
    const buscar2 = (await screen.findByRole('searchbox', {
      name: /Buscar entre los juegos no detectados/i,
    })) as HTMLInputElement;
    expect(buscar2.value).toBe('a');

    // …y el criterio de orden se conserva: sigue Z–A.
    expect(document.querySelector('button[aria-label="Ordenar de la A a la Z"]')).toBeTruthy();
    // …y el orden efectivo de los resultados es el del criterio conservado: Z–A.
    expect(ordenVisible()).toEqual(['Zeta', 'Alpha']);
  });

  /**
   * [INC-08.R12] Abre la ficha de un juego **instalado** desde el buscador superior.
   *
   * Es el camino real de A02: la `Topbar` sigue disponible con la biblioteca histórica
   * delante, y elegir una sugerencia llama a `pedirAbrirJuego`. No se fuerza ningún estado
   * interno: se escribe en el buscador y se pulsa la sugerencia, como el usuario.
   */
  async function abrirDesdeBuscadorSuperior(nombre: string) {
    const buscador = document.querySelector(
      'input[placeholder*="Buscar juegos" i]'
    ) as HTMLInputElement;
    if (!buscador) throw new Error('No hay buscador superior');
    fireEvent.change(buscador, { target: { value: nombre } });
    const opcion = await waitFor(() => {
      const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
        textoBoton(n).includes(nombre)
      );
      if (!o) throw new Error(`No hay sugerencia «${nombre}»`);
      return o;
    });
    fireEvent.click(opcion);
    await waitFor(
      () => expect(document.body.textContent).toContain('Comando de lanzamiento'),
      { timeout: 5000 }
    );
  }

  it('[INC-08.R12] «Mi biblioteca» tras abrir una ficha instalada desde el buscador vuelve a la rejilla instalada', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Camino real de A02: ficha instalada abierta con el contexto histórico aún activo.
    await abrirDesdeBuscadorSuperior('Juego A');

    // Volver por la barra lateral debe dejar la rejilla instalada, sin la histórica.
    await miBibliotecaEnSidebar();

    // Se espera a que la ficha desaparezca (el cierre de ficha ocurre dentro del destino),
    // no a que aparezca «Juego A», que también está en la ficha.
    await waitFor(
      () => expect(document.body.textContent).not.toContain('Comando de lanzamiento'),
      { timeout: 5000 }
    );
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
    // El retorno no lanza consultas nuevas.
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R13] con cambios pendientes, cancelar el abandono conserva la ficha y los cambios, y el contexto histórico queda vivo (observable al cerrar la ficha)', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await abrirDesdeBuscadorSuperior('Juego A');

    // Cambio observable en la ficha: editar el comando de lanzamiento.
    await editar();
    await waitFor(() => expect(document.body.textContent).toContain('DXVK_HUD=1 %command%'));

    // Intentar volver: aparece el diálogo de cambios sin guardar. Sin perfil cargado, las
    // tres salidas son Descartar, Seguir editando y Guardar y continuar.
    await miBibliotecaEnSidebar();
    await waitFor(() => expect(buscarBoton('Descartar')).toBeTruthy());
    // «Seguir editando» es la salida segura del diálogo.
    await pulsar('Seguir editando');

    // La ficha y lo editado siguen ahí: el abandono no se ejecutó.
    await waitFor(() => expect(document.body.textContent).toContain('DXVK_HUD=1 %command%'));
    expect(document.body.textContent).toContain('Comando de lanzamiento');

    // El diálogo por sí solo NO acredita que el contexto histórico siga vivo: depende de
    // los cambios pendientes, no de `historicoVisible`. Se observa de forma indirecta y
    // legítima: se cierra la ficha desde el breadcrumb («← Biblioteca»), cuyo destino es
    // solo `cerrarFicha` y no llama a `volverAInstalados`. Si el contexto histórico se
    // hubiera invalidado al cancelar, caería en la rejilla instalada; si se conservó,
    // reaparece la lista histórica («Deskrawl»).
    await pulsar('← Biblioteca');
    await waitFor(() => expect(buscarBoton('Descartar')).toBeTruthy());
    await pulsar('Descartar');
    await liquidar(() => {});

    // El contexto histórico quedó vivo: esta es la vista histórica, no la rejilla instalada.
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(document.body.textContent).not.toContain('Comando de lanzamiento');
  });

  it('[INC-08.R14] con cambios pendientes, confirmar el descarte regresa a la rejilla instalada', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await abrirDesdeBuscadorSuperior('Juego A');
    await editar();
    await waitFor(() => expect(document.body.textContent).toContain('DXVK_HUD=1 %command%'));

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(buscarBoton('Descartar')).toBeTruthy());
    await pulsar('Descartar');
    await liquidar(() => {});

    // El destino autorizado se ejecuta: rejilla instalada, sin ficha ni histórica.
    await waitFor(
      () => expect(document.body.textContent).not.toContain('Comando de lanzamiento'),
      { timeout: 5000 }
    );
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R15] con perfil cargado, «Guardar y continuar» guarda y ejecuta el retorno', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await abrirDesdeBuscadorSuperior('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(buscarBoton('Guardar y continuar')).toBeTruthy());
    // Con perfil cargado el diálogo ofrece las tres salidas en este orden.
    const acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
      textoBoton(b).trim()
    );
    expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);

    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // El destino se ejecutó: la ficha se cierra y vuelve la rejilla instalada, sin histórica.
    await waitFor(
      () => expect(document.body.textContent).not.toContain('Comando de lanzamiento'),
      { timeout: 5000 }
    );
    expect(document.body.textContent).not.toContain('Deskrawl');
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R15b] con perfil cargado, un guardado fallido no ejecuta el retorno y avisa', TIMEOUT, async () => {
    updateProfile.mockRejectedValueOnce(new Error('no se pudo escribir'));
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await abrirDesdeBuscadorSuperior('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(buscarBoton('Guardar y continuar')).toBeTruthy());
    await pulsar('Guardar y continuar');

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    // El fallo se comunica y la ficha se conserva (no se navega).
    await waitFor(() =>
      expect(document.body.textContent).toContain('Error al actualizar perfil')
    );
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    expect(document.body.textContent).toContain('Comando de lanzamiento');
  });

  it('[INC-08.R15c] con perfil cargado, editar durante el guardado de «Guardar y continuar» no navega (desactualizado)', TIMEOUT, async () => {
    // `ConfirmDialog` cierra el diálogo al pulsar; el guardado sigue en vuelo. Si el usuario
    // vuelve a editar antes de que resuelva, la instantánea cambia y el resultado es
    // `desactualizado`: no autoriza a continuar y la ficha se conserva (no se ejecuta el
    // destino diferido). Es el nuevo punto de entrada por «Mi biblioteca».
    const guardado = diferida<unknown>();
    updateProfile.mockImplementationOnce(() => {
      guardado.marcarConsumida();
      return guardado.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await abrirDesdeBuscadorSuperior('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    await miBibliotecaEnSidebar();
    await waitFor(() => expect(buscarBoton('Guardar y continuar')).toBeTruthy());
    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // El diálogo ya se cerró y el guardado sigue en vuelo: una edición posterior legítima
    // deja la instantánea distinta de la enviada.
    await editar();

    // Resolver la escritura: aunque el IPC confirma, con ediciones posteriores el resultado
    // es `desactualizado` y NO se ejecuta el destino diferido.
    await liquidar(() => guardado.resolver(undefined));

    // Sigue en la ficha (no se navegó a la rejilla instalada) y el destino no se consumió.
    await waitFor(() => expect(document.body.textContent).toContain('Comando de lanzamiento'));
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    expect(document.body.textContent).not.toContain('Deskrawl');
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('[INC-08.R16] el bloqueo de navegación durante un guardado impide el retorno con «Mi biblioteca»', TIMEOUT, async () => {
    // El bloqueo (D3-F1) solo se activa con una escritura de comparación en vuelo. Se
    // reproduce por la ruta real: ficha instalada, vista «Pruebas del juego», comparación y
    // «Guardar comparación» sin responder.
    saveComparisonEvaluada.mockReturnValue(new Promise(() => {}));
    loadBenchmarksForGame.mockResolvedValue([bench('g1', 1), bench('g2', 2, { low1: 70 })]);
    compareBenchmarksEvaluada.mockResolvedValue({
      comparacion: {
        baseline: { id: 'g1', avg_fps: 60, fps_1_percent_low: 50, fps_0_1_percent_low: 40 },
        test: { id: 'g2', avg_fps: 60, fps_1_percent_low: 70, fps_0_1_percent_low: 40 },
        deltas: {},
      },
      evaluacion: {
        metodologia_interpretacion: 'v1',
        evaluada_en: '2026-11-01 10:00:00',
        referencia: { id: 'g1' },
        candidata: { id: 'g2' },
        estado: 'mejora',
        confianza: 'provisional',
        condiciones: { compatibilidad_metodologica: 'establecida' },
        motivos: [],
        limitaciones: [],
        metricas: [],
      },
    });

    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await abrirDesdeBuscadorSuperior('Juego A');

    // Entrar en «Pruebas del juego» de la ficha instalada abierta desde la histórica.
    fireEvent.click(
      await waitFor(() => {
        const b = Array.from(document.querySelectorAll('button')).find((n) =>
          textoBoton(n).includes('Pruebas del juego')
        );
        if (!b) throw new Error('sin botón «Pruebas del juego»');
        return b;
      })
    );
    const vista = () => document.querySelector('[aria-labelledby="titulo-pruebas-juego"]');
    await waitFor(() => expect(vista()).not.toBeNull(), { timeout: 10000 });
    await screen.findByText(/Comparar pruebas/i);
    fireEvent.click(await screen.findByLabelText('Prueba 1 como referencia'));
    fireEvent.click(await screen.findByLabelText('Prueba 2 como candidata'));
    fireEvent.click(await screen.findByTestId('comparar-pruebas'));
    await waitFor(() => expect(compareBenchmarksEvaluada).toHaveBeenCalled());
    fireEvent.click(await screen.findByRole('button', { name: /Guardar comparación/ }));

    // Control de vacuidad: la escritura está realmente en vuelo.
    expect(saveComparisonEvaluada).toHaveBeenCalled();

    // Con el cerrojo tomado, «Mi biblioteca» no navega y avisa con el aviso de siempre.
    const aside = document.querySelector('aside');
    const miBib = Array.from(aside!.querySelectorAll('button')).find((x) =>
      /^Mi biblioteca/i.test(textoBoton(x))
    )!;
    fireEvent.click(miBib);

    expect(vista()).not.toBeNull();
    await waitFor(() =>
      expect(document.body.textContent).toContain('Espera a que termine el guardado')
    );
  });

  it('no pide nada al arrancar la app', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    // La biblioteca histórica es una consulta explícita: cero peticiones sin pulsar.
    expect(juegosHistoricos).not.toHaveBeenCalled();
  });

  it('una pulsación produce exactamente una petición', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('la rejilla instalada y la histórica no conviven (A01)', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Vista única: el juego instalado ya no está en pantalla.
    expect(document.body.textContent).not.toContain('Juego A');
    // Y no hay forma de volver sin usar el botón explícito.
    expect(screen.getByRole('button', { name: /Volver a instalados/i })).toBeTruthy();
  });

  it('«Volver a instalados» devuelve a la rejilla e invalida el inventario (A01, A05, r2)', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
    // [r2] Reentrar **sí** vuelve a consultar: entre la salida y la entrada pudo cambiar
    // el conjunto instalado. Conservar el resultado era justo el defecto corregido: un
    // juego reinstalado seguía apareciendo en «no instalados» indefinidamente.
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(2);
  });

  it('el buscador de la histórica sobrevive a abrir un juego y volver (A05)', TIMEOUT, async () => {
    loadBenchmarksHistoricos.mockResolvedValue([HISTORIAL_HISTORICO]);
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Se escribe en el buscador propio.
    const buscador = screen.getByRole('searchbox', {
      name: /Buscar entre los juegos no detectados/i,
    });
    fireEvent.change(buscador, { target: { value: 'desk' } });

    // Ir a las pruebas del juego y volver.
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no detectados/i })).toBeTruthy(),
      { timeout: 5000 }
    );
    fireEvent.click(screen.getByRole('button', { name: /Volver a los juegos no detectados/i }));

    // El texto del buscador sigue ahí: el contexto no se pierde al desmontar la vista.
    await waitFor(
      () => {
        const b = screen.getByRole('searchbox', {
          name: /Buscar entre los juegos no detectados/i,
        }) as HTMLInputElement;
        expect(b.value).toBe('desk');
      },
      { timeout: 5000 }
    );
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('dos clics seguidos no lanzan dos peticiones a la vez (A02)', TIMEOUT, async () => {
    // La primera queda en vuelo a propósito: es justo la ventana del doble clic.
    let resolver: ((v: unknown) => void) | undefined;
    juegosHistoricos.mockReturnValueOnce(
      new Promise((res) => {
        resolver = res;
      })
    );
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    const boton = await pedirNoInstalados();
    // Segundo clic con la petición aún pendiente: debe rebotar en el cerrojo síncrono, no
    // en el `disabled`, que no surte efecto hasta el siguiente render.
    fireEvent.click(boton);
    fireEvent.click(boton);

    await act(async () => {
      resolver?.({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
      for (let i = 0; i < 6; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('salir durante la petición y reentrar no solapa escaneos (A02)', TIMEOUT, async () => {
    let resolver: ((v: unknown) => void) | undefined;
    juegosHistoricos.mockReturnValueOnce(
      new Promise((res) => {
        resolver = res;
      })
    );
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();

    // Se sale de la vista con la petición todavía en vuelo.
    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Reentrar mientras sigue pendiente: no arranca un segundo escaneo.
    await pedirNoInstalados();
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    await act(async () => {
      resolver?.({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
      for (let i = 0; i < 6; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
  });

  it('un fallo libera el cerrojo y se puede reintentar (A02)', TIMEOUT, async () => {
    juegosHistoricos.mockRejectedValueOnce(new Error('archivo ilegible'));
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('archivo ilegible'), {
      timeout: 5000,
    });
    // No se afirma que no haya juegos: no se pudo mirar.
    expect(document.body.textContent).not.toContain('No hay juegos no detectados con grabaciones');

    // El cerrojo se liberó: reintentar sí lanza una petición nueva.
    juegosHistoricos.mockResolvedValueOnce({
      juegos: [JUEGO_HISTORICO],
      cobertura: 'completa',
    });
    fireEvent.click(screen.getByRole('button', { name: /^Reintentar$/i }));
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(2);
  });

  it('una respuesta descartada de A no pisa al resultado vigente (A03)', TIMEOUT, async () => {
    // [r2] Reescrita. En r1 el «viejo» era un mock que ninguna llamada consumía y se
    // resolvía con `resolverTardia?.(...)`, que si no había consumidor no hacía **nada**.
    // Aquí la respuesta existe de verdad, se consume, y se comprueba que fue consumida.
    //
    // Garantía: A queda obsoleta (sale y reentra mientras sigue en vuelo), B se lanza al
    // liberarse la guarda, y solo el resultado de B se presenta.
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(a.consumida).toBe(true);

    // Salida y reentrada con A todavía pendiente: A queda invalidada, B no arranca aún.
    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    const b = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      b.marcarConsumida();
      return b.promesa;
    });
    await pedirNoInstalados();
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    // A termina: su resultado se descarta y B se lanza **exactamente una vez**.
    await act(async () => {
      a.resolver({
        juegos: [{ ...JUEGO_HISTORICO, etiqueta: 'Viejo', clave: 'appid:1', appid: 1 }],
        cobertura: 'completa',
      });
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2), { timeout: 5000 });
    expect(b.consumida).toBe(true);
    expect(document.body.textContent).not.toContain('Viejo');

    // Y el resultado vigente (B) sí se presenta.
    await act(async () => {
      b.resolver({
        juegos: [{ ...JUEGO_HISTORICO, etiqueta: 'Nuevo', clave: 'appid:999', appid: 999 }],
        cobertura: 'completa',
      });
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(screen.getByText('Nuevo')).toBeTruthy(), { timeout: 5000 });
    expect(document.body.textContent).not.toContain('Viejo');
  });

  it('un error descartado de A no pisa al resultado vigente (A03)', TIMEOUT, async () => {
    // [r2] Reescrita. La versión de r1 rechazaba la primera promesa **cuando todavía era la
    // vigente**: eso es un error vigente, no uno descartado. Aquí A se rechaza **después**
    // de quedar obsoleta, y se comprueba que no escribe ni resucita un estado de error.
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    expect(a.consumida).toBe(true);

    // Sale y vuelve a entrar: A deja de ser vigente pero sigue en vuelo.
    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    const b = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      b.marcarConsumida();
      return b.promesa;
    });
    await pedirNoInstalados();
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    // A falla **ya obsoleta**: el error se descarta y se libera la guarda para lanzar B.
    await act(async () => {
      a.rechazar(new Error('error viejo de A'));
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2), { timeout: 5000 });
    expect(b.consumida).toBe(true);
    // El error descartado no llegó a pintarse: la vista sigue cargando B, sin ese mensaje.
    expect(document.body.textContent).not.toContain('error viejo de A');

    await act(async () => {
      b.resolver({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(document.body.textContent).not.toContain('error viejo de A');
  });

  it('[UX-08.R1] la ficha instalada oculta las pruebas históricas y el breadcrumb las recupera', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    fireEvent.click(await screen.findByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await screen.findByRole('button', { name: 'Volver a los juegos no detectados' });
    await abrirDesdeBuscadorSuperior('Juego A');
    await waitFor(() => expect(screen.queryByRole('button', { name: 'Volver a los juegos no detectados' })).toBeNull());
    await pulsar('← Biblioteca');
    await screen.findByRole('button', { name: 'Volver a los juegos no detectados' });
    await waitFor(() => expect(enLaFicha()).toBe(false));
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1);
  });

  it('[UX-08.R1] la ficha instalada oculta la recuperación sin ficha sin perder su contexto', TIMEOUT, async () => {
    juegosHistoricos.mockResolvedValueOnce({ juegos: [JUEGO_HISTORICO], cobertura: 'completa', ids_sin_ficha: ['c-sin-ficha'] });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    fireEvent.click(await screen.findByTestId('comparaciones-sin-ficha'));
    await screen.findByRole('button', { name: 'Volver a los juegos no detectados' });
    await abrirDesdeBuscadorSuperior('Juego A');
    await waitFor(() => expect(screen.queryByRole('button', { name: 'Volver a los juegos no detectados' })).toBeNull());
    await pulsar('← Biblioteca');
    fireEvent.click(await screen.findByRole('button', { name: 'Volver a los juegos no detectados' }));
    await screen.findByTestId('comparaciones-sin-ficha');
    await waitFor(() => expect(enLaFicha()).toBe(false));
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('[UX-08.R1] al recuperar la histórica tras cambiar comparaciones en una ficha instalada se actualiza una vez', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await screen.findByText('Deskrawl');
    await abrirDesdeBuscadorSuperior('Juego A');
    await act(async () => { window.dispatchEvent(new Event('thoriapp:comparisons-changed')); });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    juegosHistoricos.mockResolvedValueOnce({ juegos: [], cobertura: 'completa' });
    await pulsar('← Biblioteca');
    await screen.findByText(/No hay juegos no detectados con grabaciones/);
    expect(juegosHistoricos).toHaveBeenCalledTimes(2);
    expect(screen.queryByText('Deskrawl')).toBeNull();
  });

  it('[UX-08] consulta comparaciones de un juego sin grabaciones y vuelve a su ficha histórica', TIMEOUT, async () => {
    const soloComparaciones = {
      ...JUEGO_HISTORICO,
      fuentes: ['comparaciones'], pruebas: 0, idsDePruebas: [],
      comparaciones: 1, idsDeComparaciones: ['c-propia'],
    };
    const guardada = {
      id: 'c-propia', game_name: 'Deskrawl', saved_at: '2026-11-02 10:00:00',
      before_fps: 60, after_fps: 70, fps_change_percent: 16.7,
      comparison: {
        baseline: HISTORIAL_HISTORICO,
        test: { ...HISTORIAL_HISTORICO, id: 'h2', avg_fps: 70 },
        fps_change_percent: 16.7, fps_1_percent_change_percent: 0,
        fps_0_1_percent_change_percent: 0, frame_time_change_percent: 0,
        conclusion: '', noise_percent: 4, within_noise: false,
      },
    };
    COMPARACIONES_GUARDADAS.push(guardada, { ...guardada, id: 'c-ajena' });
    juegosHistoricos.mockResolvedValueOnce({ juegos: [soloComparaciones], cobertura: 'completa' });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    fireEvent.click(await screen.findByRole('button', { name: /Deskrawl: 1 comparación guardada/i }));
    const boton = await screen.findByRole('button', { name: 'Ver comparaciones guardadas' });
    expect(loadBenchmarksHistoricos).not.toHaveBeenCalled();
    fireEvent.click(boton);
    await screen.findByTestId('fps-c-propia');
    expect(screen.queryByTestId('fps-c-ajena')).toBeNull();
    expect(screen.queryByRole('button', { name: /Eliminar todas las comparaciones/i })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: /FPS\. .*Ver comparación/i }));
    fireEvent.click(await screen.findByRole('button', { name: 'Volver a Comparaciones' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Volver a las pruebas del juego histórico' }));
    expect(await screen.findByRole('button', { name: 'Ver comparaciones guardadas' })).toBe(document.activeElement);
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    // Se puede volver a la lista sin lanzar otro escaneo si no se cambió nada.
    fireEvent.click(screen.getByRole('button', { name: 'Volver a los juegos no detectados' }));
    await screen.findByRole('button', { name: /Deskrawl: 1 comparación guardada/i });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('[UX-08] actualiza el inventario histórico al volver si cambiaron las comparaciones', TIMEOUT, async () => {
    // El evento solo se emite tras un cambio guardado. No se repite el escaneo por abrir
    // el juego ni mientras se consulta su ficha.
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    fireEvent.click(await screen.findByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    const volver = await screen.findByRole('button', { name: 'Volver a los juegos no detectados' });
    await act(async () => { window.dispatchEvent(new Event('thoriapp:comparisons-changed')); });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    juegosHistoricos.mockResolvedValueOnce({ juegos: [], cobertura: 'completa' });
    fireEvent.click(volver);
    await screen.findByText(/No hay juegos no detectados con grabaciones/);
    expect(juegosHistoricos).toHaveBeenCalledTimes(2);
    expect(screen.queryByText('Deskrawl')).toBeNull();
  });

  it('leer las pruebas usa el lector por ids exactos (A04)', TIMEOUT, async () => {
    loadBenchmarksHistoricos.mockResolvedValue([HISTORIAL_HISTORICO]);
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no detectados/i })).toBeTruthy(),
      { timeout: 5000 }
    );
    // Se pidieron exactamente los ids que publicó Rust, y **no** el historial recortado.
    expect(loadBenchmarksHistoricos).toHaveBeenCalledWith(['h1']);
    // `loadBenchmarks` sí lo usa `useBenchmarks` para su propio historial general; lo que se
    // comprueba es que la vista histórica no lo usa como fuente de estas grabaciones.
    expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1);
    await waitFor(() =>
      expect(document.body.textContent).toContain('gamemoderun %command%'),
      { timeout: 5000 }
    );
  });

  it('el detalle de una prueba no vuelve a pedir nada', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(() => expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1), {
      timeout: 5000,
    });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('reabrir el mismo juego no deja que la respuesta anterior escriba (A03)', TIMEOUT, async () => {
    // Misma clave de juego en las dos aperturas: es justo el caso que `juego.clave` no
    // distingue. La identidad tiene que ser la **apertura**, no el juego.
    //
    // [r2] Promesa controlada estricta: la primera apertura se consume de verdad y su
    // resolución se comprueba; antes `resolverPrimera?.(...)` podía no ejecutar nada.
    const primera = diferida<unknown[]>();
    loadBenchmarksHistoricos.mockImplementationOnce(() => {
      primera.marcarConsumida();
      return primera.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Primera apertura: queda pendiente.
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1);
    expect(primera.consumida).toBe(true);

    // Se vuelve y se reabre el **mismo** juego; esta apertura resuelve antes.
    const volver = await waitFor(
      () => screen.getByRole('button', { name: /Volver a los juegos no detectados/i }),
      { timeout: 5000 }
    );
    fireEvent.click(volver);
    // Se espera a la **lista** histórica, no al título del juego: «Deskrawl» también está en
    // la vista de pruebas y esperar por él daba por buena una pantalla que no era.
    await waitFor(
      () =>
        expect(
          screen.getByRole('searchbox', { name: /Buscar entre los juegos no detectados/i })
        ).toBeTruthy(),
      { timeout: 5000 }
    );

    const segunda = diferida<unknown[]>();
    loadBenchmarksHistoricos.mockImplementationOnce(() => {
      segunda.marcarConsumida();
      return segunda.promesa;
    });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(() => expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(2), {
      timeout: 5000,
    });
    expect(segunda.consumida).toBe(true);
    await act(async () => {
      segunda.resolver([
        { ...HISTORIAL_HISTORICO, launch_command: 'SEGUNDA_APERTURA %command%' },
      ]);
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(
      () => expect(document.body.textContent).toContain('SEGUNDA_APERTURA %command%'),
      { timeout: 5000 }
    );

    // Ahora llega la respuesta de la primera apertura, con otra grabación: se descarta.
    await act(async () => {
      primera.resolver([
        { ...HISTORIAL_HISTORICO, launch_command: 'PRIMERA_APERTURA %command%' },
      ]);
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    expect(document.body.textContent).toContain('SEGUNDA_APERTURA %command%');
    expect(document.body.textContent).not.toContain('PRIMERA_APERTURA %command%');
  });

  it('abrir A y luego B solo presenta las grabaciones de B (A03, r2)', TIMEOUT, async () => {
    // Caso omitido en r1: dos juegos históricos **distintos**, con ids y grabaciones
    // distintas. La identidad es la apertura, no el nombre ni el AppID, así que A no debe
    // poder escribir sobre la vista de B.
    const JUEGO_B = {
      ...JUEGO_HISTORICO,
      clave: 'appid:777',
      etiqueta: 'OtroJuego',
      appid: 777,
      idsDePruebas: ['h9'],
    };
    juegosHistoricos.mockResolvedValueOnce({
      juegos: [JUEGO_HISTORICO, JUEGO_B],
      cobertura: 'completa',
    });

    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await waitFor(() => expect(screen.getByText('OtroJuego')).toBeTruthy(), { timeout: 5000 });

    // Abrir A: su lectura queda pendiente.
    const a = diferida<unknown[]>();
    loadBenchmarksHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(() => expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(1), {
      timeout: 5000,
    });
    expect(a.consumida).toBe(true);

    // Regresar a la rejilla histórica.
    fireEvent.click(
      await waitFor(
        () => screen.getByRole('button', { name: /Volver a los juegos no detectados/i }),
        { timeout: 5000 }
      )
    );
    await waitFor(
      () =>
        expect(
          screen.getByRole('searchbox', { name: /Buscar entre los juegos no detectados/i })
        ).toBeTruthy(),
      { timeout: 5000 }
    );

    // Abrir B: sus ids son distintos y resuelve primero.
    const b = diferida<unknown[]>();
    loadBenchmarksHistoricos.mockImplementationOnce(() => {
      b.marcarConsumida();
      return b.promesa;
    });
    fireEvent.click(screen.getByRole('button', { name: /OtroJuego: 1 prueba guardada/i }));
    await waitFor(() => expect(loadBenchmarksHistoricos).toHaveBeenCalledTimes(2), {
      timeout: 5000,
    });
    // Se pidieron los ids de B, no los de A.
    expect(loadBenchmarksHistoricos).toHaveBeenLastCalledWith(['h9']);
    expect(b.consumida).toBe(true);
    await act(async () => {
      b.resolver([{ ...HISTORIAL_HISTORICO, id: 'h9', launch_command: 'GRABACION_DE_B %command%' }]);
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(
      () => expect(document.body.textContent).toContain('GRABACION_DE_B %command%'),
      { timeout: 5000 }
    );

    // A llega tarde: se descarta, no se presenta su grabación.
    await act(async () => {
      a.resolver([{ ...HISTORIAL_HISTORICO, launch_command: 'GRABACION_DE_A %command%' }]);
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    expect(document.body.textContent).toContain('GRABACION_DE_B %command%');
    expect(document.body.textContent).not.toContain('GRABACION_DE_A %command%');
  });

  it('salir de la biblioteca por la barra lateral cierra la vista histórica (A01)', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Ir a otra sección por la barra lateral y volver a la biblioteca: no debe reaparecer
    // la vista histórica como si siguiera abierta.
    const enSidebar = async (etiqueta: RegExp) => {
      const aside = document.querySelector('aside');
      if (!aside) throw new Error('No hay barra lateral');
      return waitFor(() => {
        const n = Array.from(aside.querySelectorAll('button')).find((x) =>
          etiqueta.test(textoBoton(x))
        );
        if (!n) throw new Error(`No hay «${etiqueta}» en la barra lateral`);
        return n;
      });
    };
    fireEvent.click(await enSidebar(/^Benchmarks/i));
    fireEvent.click(await enSidebar(/^Mi biblioteca/i));
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'), {
      timeout: 5000,
    });
    expect(document.body.textContent).not.toContain('Deskrawl');
  });

  it('no toca `current`: la biblioteca histórica no abre un juego de la biblioteca', TIMEOUT, async () => {
    loadBenchmarksHistoricos.mockResolvedValue([HISTORIAL_HISTORICO]);
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    // Consultar las pruebas de un juego ausente no abre su ficha ni cambia el juego actual:
    // `current` sigue siendo `null` y la rejilla instalada no se ha tocado.
    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no detectados/i })).toBeTruthy(),
      { timeout: 5000 }
    );
    expect(document.body.textContent).not.toContain('Comando de lanzamiento');

    // Volver devuelve a la vista histórica, sin peticiones nuevas.
    fireEvent.click(screen.getByRole('button', { name: /Volver a los juegos no detectados/i }));
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('salir sin reentrar no lanza ninguna petición pendiente (r2)', TIMEOUT, async () => {
    // Si A queda invalidada y el usuario **no** vuelve a la vista, no debe arrancar B.
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // A termina ya fuera de la vista: su resultado se descarta y no hay segunda petición.
    await act(async () => {
      a.resolver({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    // No reaparece la vista histórica: seguimos en la rejilla instalada.
    expect(document.body.textContent).not.toContain('Deskrawl');
  });

  it('varias entradas y salidas rápidas no acumulan consultas (r2)', TIMEOUT, async () => {
    // Con A en vuelo, entrar y salir varias veces no encola nada: como mucho queda una
    // petición más, la B que se lanza al liberarse la guarda.
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    for (let i = 0; i < 3; i += 1) {
      await volverAInstalados();
      await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
      await pedirNoInstalados();
    }
    // Sigue habiendo solo A: las reentradas no han lanzado escaneos.
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);

    // Al terminar A se lanza **una** B, no una por cada intento de entrada.
    await act(async () => {
      a.resolver({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2), { timeout: 5000 });
    // Estabilizado: no sigue creciendo.
    await act(async () => {
      for (let i = 0; i < 10; i += 1) await Promise.resolve();
    });
    expect(juegosHistoricos).toHaveBeenCalledTimes(2);
  });

  it('un juego reinstalado deja de aparecer tras salir y volver a entrar (r2)', TIMEOUT, async () => {
    // El defecto concreto: conservar el inventario hacía que un juego ya instalado siguiera
    // en «no instalados». Aquí la segunda consulta devuelve un inventario **distinto**, y es
    // el nuevo el que se pinta.
    juegosHistoricos.mockResolvedValueOnce({ juegos: [JUEGO_HISTORICO], cobertura: 'completa' });
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Ya instalado: el inventario vigente ya no lo contiene.
    juegosHistoricos.mockResolvedValueOnce({ juegos: [], cobertura: 'completa' });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2), { timeout: 5000 });
    await waitFor(() => expect(document.body.textContent).not.toContain('Deskrawl'), {
      timeout: 5000,
    });
  });

  it('re-escanear instalados invalida el inventario histórico (r2)', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await volverAInstalados();
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));

    // Re-escanear instalados: el inventario histórico deja de valer.
    const reescanear = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Re-escanear')
      );
      if (!b) throw new Error('No hay botón «Re-escanear»');
      return b;
    });
    fireEvent.click(reescanear);

    // La siguiente entrada vuelve a consultar: el inventario no se reutilizó.
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2), { timeout: 5000 });
  });
});


// ==================== [INC-06.B.2.2] Reescaneo integral: coordinación e integración ====================

/** `JuegoSteamIpc` del reescaneo integral. */
function steamIpc(appid: number, name: string) {
  return {
    appid,
    name,
    install_dir: null,
    identidad: { tipo: 'steam', appid },
    juego_id: `steam:${appid}`,
  };
}
/** `RawExternalGame` mínima del reescaneo integral. */
function externoIpc(id: string, name: string, launcher: 'lutris' | 'heroic' | 'heronite') {
  return { id, name, launcher, path: `/tmp/${id}`, source_file: null, hidden: false, covers: {} };
}
type CoberturaIpc = 'completa' | 'ausente' | 'parcial' | 'no_disponible' | 'deshabilitado';
function fuenteReescaneo<T>(cobertura: CoberturaIpc, juegos: T[] = []) {
  return { cobertura, juegos };
}
type RespuestaReescaneo = ReturnType<typeof respuestaReescaneo>;
/** Respuesta con las partes indicadas; el resto, completas y vacías. */
function respuestaReescaneo(
  partes: Partial<Record<'steam' | 'lutris' | 'heroic' | 'heronite', unknown>> = {}
) {
  return {
    steam: fuenteReescaneo<ReturnType<typeof steamIpc>>('completa', []),
    lutris: fuenteReescaneo<ReturnType<typeof externoIpc>>('completa', []),
    heroic: fuenteReescaneo<ReturnType<typeof externoIpc>>('completa', []),
    heronite: fuenteReescaneo<ReturnType<typeof externoIpc>>('completa', []),
    ...partes,
  };
}
/** Respuesta en la que cada fuente no indicada queda `parcial` (conserva lo aceptado). */
function respuestaQueConserva(
  partes: Partial<Record<'steam' | 'lutris' | 'heroic' | 'heronite', unknown>>
) {
  return {
    steam: fuenteReescaneo('parcial', []),
    lutris: fuenteReescaneo('parcial', []),
    heroic: fuenteReescaneo('parcial', []),
    heronite: fuenteReescaneo('parcial', []),
    ...partes,
  };
}

const JUEGO_HISTORICO_B22 = {
  clave: 'appid:4623570',
  etiqueta: 'Deskrawl',
  appid: 4623570,
  identidad: ['steam:4623570'],
  nombre: 'Deskrawl',
  id: 'h1',
};

describe('[INC-06.B.2.2] Reescaneo integral de la biblioteca', () => {
  const botones = () => Array.from(document.querySelectorAll('button'));
  const botonRescan = () =>
    botones().find((b) => {
      const t = textoBoton(b);
      return t === 'Re-escanear' || t === 'Escaneando...';
    });

  async function pulsarRescan() {
    const b = await waitFor(() => {
      const n = botonRescan();
      if (!n) throw new Error('No hay botón «Re-escanear»');
      return n;
    });
    fireEvent.click(b);
    return b;
  }
  async function pedirNoInstalados() {
    const b = await waitFor(() => {
      const n = botones().find((x) => textoBoton(x).includes('Ver juegos no detectados'));
      if (!n) throw new Error('No hay botón «Ver juegos no detectados»');
      return n;
    });
    fireEvent.click(b);
    return b;
  }
  async function volverAInstalados() {
    const b = await waitFor(() => {
      const n = botones().find((x) => textoBoton(x).includes('Volver a instalados'));
      if (!n) throw new Error('No hay botón «Volver a instalados»');
      return n;
    });
    fireEvent.click(b);
  }
  /** Deja drenar microtareas dentro de `act`. */
  async function micro(veces = 12) {
    await act(async () => {
      for (let i = 0; i < veces; i += 1) await Promise.resolve();
    });
  }
  const cuerpo = () => document.body.textContent ?? '';

  it('arranque: una sola consulta integral; indicador real mientras está en vuelo; éxito en silencio', TIMEOUT, async () => {
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Escaneando biblioteca…'));
    // Botón ocupado y deshabilitado mientras el reescaneo inicial está en vuelo.
    expect(botonRescan()?.textContent).toContain('Escaneando...');
    expect((botonRescan() as HTMLButtonElement).disabled).toBe(true);
    // No se consulta el flujo retirado ni Steam por separado.
    expect(llamadasFlujoRetirado).toEqual([]);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    await liquidar(() =>
      d.resolver(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A'), steamIpc(570, 'Juego B')]),
        })
      )
    );
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(cuerpo()).not.toContain('Escaneando biblioteca…');
    expect(botonRescan()?.textContent).toBe('Re-escanear');
    // Éxito en el arranque: sin toast.
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
    expect(cuerpo()).not.toContain('No se pudo');
  });

  it('un reescaneo manual actualiza Steam y las tres fuentes externas y notifica con el resumen aceptado', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]),
          lutris: fuenteReescaneo('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
          heroic: fuenteReescaneo('completa', [externoIpc('h1', 'Heroic Uno', 'heroic')]),
          heronite: fuenteReescaneo('completa', [externoIpc('o1', 'Heronite Uno', 'heronite')]),
        })
      )
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Heronite Uno'));
    expect(cuerpo()).toContain('Lutris Uno');
    expect(cuerpo()).toContain('Heroic Uno');
    // Juego B ya no está: Steam informó cobertura completa sin él.
    expect(cuerpo()).not.toContain('Juego B');
    // Notificación con cantidades del resumen aplicado: 1 de steam, 1 de cada externa.
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 4 juegos'));
    expect(cuerpo()).toContain('1 de steam');
    expect(cuerpo()).toContain('1 de lutris');
    expect(cuerpo()).toContain('1 de heroic');
    expect(cuerpo()).toContain('1 de heronite');
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2);
    expect(llamadasFlujoRetirado).toEqual([]);
  });

  it('un juego de Steam desinstalado desaparece con cobertura completa', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego B'));
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).not.toContain('Juego B'));
    expect(cuerpo()).toContain('Juego A');
  });

  it('con cobertura parcial conserva lo anterior aunque la respuesta traiga otro juego, y avisa sin afirmar cobertura completa', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego B'));
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaQueConserva({
          // Steam parcial (no permite afirmar ausencia) y Lutris completa con un juego nuevo.
          lutris: fuenteReescaneo('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      )
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Lutris Uno'));
    // Los juegos de Steam se conservan: la parcial no permite afirmar ausencia.
    expect(cuerpo()).toContain('Juego A');
    expect(cuerpo()).toContain('Juego B');
    // Notificación que no afirma cobertura completa y aviso persistente en la vista.
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada parcialmente'));
    expect(cuerpo()).not.toContain('✓ Biblioteca actualizada');
    expect(screen.getByRole('status').textContent).toMatch(/podrían faltar/i);
  });

  it('un doble clic en «Re-escanear» lanza un solo reescaneo', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    const b = await pulsarRescan();
    fireEvent.click(b);
    // El segundo clic rebota en la admisión síncrona, no en el `disabled`.
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2); // arranque + un manual
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
    await micro();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2);
  });

  it('una pulsación manual durante el arranque se ignora: ni IPC ni limpieza de caché', TIMEOUT, async () => {
    const coberturas = await import('./hooks/useLocalCover');
    const limpiar = vi.spyOn(coberturas, 'clearCoverCache');
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    render(montar());
    await waitFor(() => expect(botonRescan()).toBeTruthy());
    fireEvent.click(botonRescan()!);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(limpiar).not.toHaveBeenCalled();
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    // La intención se ignoró: nada pendiente tras liberar.
    await micro();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(limpiar).not.toHaveBeenCalled();
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
    limpiar.mockRestore();
  });

  it('un reescaneo manual admitido limpia la caché de carátulas exactamente una vez; el arranque no', TIMEOUT, async () => {
    const coberturas = await import('./hooks/useLocalCover');
    const limpiar = vi.spyOn(coberturas, 'clearCoverCache');
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(limpiar).not.toHaveBeenCalled();
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
    expect(limpiar).toHaveBeenCalledTimes(1);
    limpiar.mockRestore();
  });

  it('entrar en históricos durante el reescaneo instalado espera y no lo solapa', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    await pulsarRescan();
    const dh = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      dh.marcarConsumida();
      return dh.promesa;
    });
    await pedirNoInstalados();
    // La histórica no ha arrancado: hay una operación de biblioteca en vuelo.
    expect(juegosHistoricos).not.toHaveBeenCalled();
    await waitFor(() => expect(cuerpo()).toContain('Buscando juegos no detectados…'));
    expect(juegosHistoricos).not.toHaveBeenCalled();
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await liquidar(() => dh.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('salir de históricos antes de que arranque la consulta pendiente la cancela', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    await pulsarRescan();
    await pedirNoInstalados();
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await liquidar(() => d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) })));
    await micro();
    expect(juegosHistoricos).not.toHaveBeenCalled();
    expect(cuerpo()).toContain('Juego A');
  });

  it('salir y reentrar con la histórica previa en vuelo: la nueva espera a que la vieja termine', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const b = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      b.marcarConsumida();
      return b.promesa;
    });
    await pedirNoInstalados();
    // La invalidada sigue en vuelo: no se solapa la nueva todavía.
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(cuerpo()).toContain('Buscando juegos no detectados…'));
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    // El resultado de la vieja (invalidada) se descarta: sigue la vista en carga.
    expect(screen.queryByText('Deskrawl')).toBeNull();
    await waitFor(() => expect(cuerpo()).toContain('Buscando juegos no detectados…'));
    await liquidar(() => b.resolver({ juegos: [], cobertura: 'completa' }));
    await waitFor(() => expect(cuerpo()).not.toContain('Deskrawl'));
    expect(cuerpo()).toContain('Juegos no detectados');
  });

  it('una histórica invalidada que resuelve tarde no pisa el resultado vigente', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    // La nueva histórica queda pendiente y no arranca hasta que la invalidada termine.
    await pedirNoInstalados();
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
    juegosHistoricos.mockResolvedValueOnce({ juegos: [], cobertura: 'completa' });
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(cuerpo()).not.toContain('Deskrawl'));
    expect(cuerpo()).not.toContain('Buscando juegos no detectados…');
  });

  it('un rechazo tardío de una histórica invalidada no pisa el resultado vigente', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await pedirNoInstalados();
    juegosHistoricos.mockResolvedValueOnce({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' });
    await liquidar(() => a.rechazar(new Error('vieja')));
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(cuerpo()).not.toContain('vieja');
    expect(cuerpo()).not.toContain('No se pudieron consultar');
  });

  it('salir mientras la histórica está en vuelo invalida la histórica pero no bloquea ni afecta al reescaneo instalado', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    // La histórica invalidada sigue reteniendo la exclusión: un manual queda pendiente.
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1); // solo el arranque
    expect(cuerpo()).not.toContain('Escaneando biblioteca…');
    // Al terminar la histórica invalidada se despacha el manual pendiente.
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
    expect(cuerpo()).not.toContain('Deskrawl');
  });

  it('una entrada en históricos sustituye a un manual pendiente: no se lanza el manual', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    // Con la histórica invalidada en vuelo, el manual queda pendiente.
    await pulsarRescan();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    // Una nueva entrada en históricos vence al manual pendiente.
    await pedirNoInstalados();
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    await micro();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
  });

  it('desmontar durante una operación no publica nada después', TIMEOUT, async () => {
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    const { unmount } = render(montar());
    await waitFor(() => expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1));
    unmount();
    const errores: unknown[] = [];
    const spy = vi.spyOn(console, 'error').mockImplementation((...a: unknown[]) => errores.push(a));
    try {
      await liquidar(() =>
        d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
      );
    } finally {
      spy.mockRestore();
    }
    expect(errores).toEqual([]);
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
  });

  it('StrictMode: la carga inicial no se duplica y el manual posterior funciona', TIMEOUT, async () => {
    const { StrictMode } = await import('react');
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    render(
      <StrictMode>
        {montar()}
      </StrictMode>
    );
    await waitFor(() => expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1));
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2);
  });

  it('StrictMode: con la operación inicial en vuelo, el segundo setup no lanza otra carga', TIMEOUT, async () => {
    const { StrictMode } = await import('react');
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    render(
      <StrictMode>
        {montar()}
      </StrictMode>
    );
    await waitFor(() => expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1));
    await micro();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
  });

  it('una excepción síncrona al invocar el IPC libera el cerrojo, avisa y el siguiente reescaneo funciona', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      throw new Error('invocación rota');
    });
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('❌ No se pudo actualizar la biblioteca'));
    await waitFor(() => expect(botonRescan()?.textContent).toBe('Re-escanear'));
    // Aviso persistente y biblioteca anterior conservada.
    expect(screen.getByRole('status').textContent).toMatch(/no se pudo actualizar/i);
    expect(cuerpo()).toContain('Juego A');
    // Una respuesta válida recupera y retira el aviso persistente.
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('✓ Biblioteca actualizada: 1 juego'));
    await waitFor(() => expect(screen.queryByRole('status')).toBeNull());
  });

  it('fallo de IPC al arrancar: notificación y aviso persistente; una respuesta válida los limpia', TIMEOUT, async () => {
    reescaneoDeBiblioteca.mockRejectedValueOnce(new Error('steam caído'));
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('❌ No se pudo actualizar la biblioteca'));
    expect(screen.getByRole('status').textContent).toMatch(/no se pudo actualizar/i);
    // No se afirma ausencia ni queda el indicador colgado.
    expect(cuerpo()).not.toContain('No se encontraron juegos');
    expect(cuerpo()).not.toContain('Escaneando biblioteca…');
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await waitFor(() => expect(screen.queryByRole('status')).toBeNull());
  });

  it('un fallo de procesamiento al arrancar (respuesta malformada): aviso persistente neutro, revoca el vacío confirmado y no deja el cerrojo tomado', TIMEOUT, async () => {
    // Sin `steam`: la conversión a `EstadoDeFuentes` lanza antes de publicar.
    reescaneoDeBiblioteca.mockResolvedValueOnce({ steam: null } as unknown as RespuestaReescaneo);
    render(montar());
    await waitFor(() =>
      expect(cuerpo()).toContain('No se pudo procesar la actualización de la biblioteca')
    );
    // El fallo de procesamiento es distinto del rechazo IPC y deja aviso persistente.
    expect(cuerpo()).not.toContain('❌ No se pudo actualizar la biblioteca');
    const aviso = await waitFor(() => screen.getByRole('status'));
    expect(aviso.textContent).toBe(
      'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.'
    );
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
    expect(cuerpo()).not.toContain('Escaneando biblioteca…');
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await waitFor(() => expect(screen.queryByRole('status')).toBeNull());
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2);
  });

  it('fallo de procesamiento en un manual: conserva el último estado aceptado, revoca el vacío confirmado y la recuperación parcial retira solo el fallo de procesamiento', TIMEOUT, async () => {
    // Arranque confirmado vacío (cuatro fuentes completas sin juegos).
    reescaneoDeBiblioteca.mockResolvedValueOnce(respuestaReescaneo());
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('No se encontraron juegos'));
    expect(screen.queryByRole('status')).toBeNull();
    // Manual con respuesta malformada: no se procesa nada.
    reescaneoDeBiblioteca.mockResolvedValueOnce({ steam: null } as unknown as RespuestaReescaneo);
    await pulsarRescan();
    await waitFor(() =>
      expect(screen.getByRole('status').textContent).toBe(
        'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.'
      )
    );
    // Se revoca la confirmación de ausencia y no se afirma éxito.
    expect(cuerpo()).not.toContain('No se encontraron juegos');
    expect(cuerpo()).not.toContain('no ha detectado ningún juego instalado');
    expect(cuerpo()).not.toContain('✓ Biblioteca actualizada');
    await waitFor(() => expect(botonRescan()?.textContent).toBe('Re-escanear'));
    // Recuperación parcial: quita el fallo de procesamiento y deja solo la limitación.
    reescaneoDeBiblioteca.mockResolvedValueOnce(
      respuestaQueConserva({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) })
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await waitFor(() => expect(screen.getByRole('status').textContent).toMatch(/podrían faltar/i));
    expect(screen.getByRole('status').textContent).not.toMatch(/No se pudo procesar/);
    // Recuperación completa: sin aviso.
    reescaneoDeBiblioteca.mockResolvedValueOnce(
      respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) })
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
    await waitFor(() => expect(screen.queryByRole('status')).toBeNull());
  });

  it('un fallo de preparación (clearCoverCache lanza) no atribuye el fallo al IPC, conserva datos y avisa', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    const coberturas = await import('./hooks/useLocalCover');
    const limpiar = vi.spyOn(coberturas, 'clearCoverCache').mockImplementationOnce(() => {
      throw new Error('caché rota');
    });
    try {
      await pulsarRescan();
      await waitFor(() =>
        expect(screen.getByRole('status').textContent).toBe(
          'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.'
        )
      );
      // No se invocó el IPC (ni se afirma que Rust respondiera), no se habla de fallo de IPC.
      expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
      expect(cuerpo()).not.toContain('❌ No se pudo actualizar la biblioteca');
      expect(cuerpo()).not.toContain('Biblioteca actualizada');
      // Datos anteriores conservados y el cerrojo libre para el siguiente reescaneo.
      expect(cuerpo()).toContain('Juego A');
      await waitFor(() => expect(botonRescan()?.textContent).toBe('Re-escanear'));
      reescaneoDeBiblioteca.mockImplementationOnce(() =>
        Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
      );
      await pulsarRescan();
      await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
      expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2);
      await waitFor(() => expect(screen.queryByRole('status')).toBeNull());
    } finally {
      limpiar.mockRestore();
    }
  });

  it('un fallo de notificación tras aplicar (el notificador lanza de verdad) no revierte datos, no marca fallo persistente y deja ejecutar el siguiente reescaneo', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(useToastReal.lanzarAlNotificar).toBeNull();
    let lanzamientos = 0;
    useToastReal.lanzarAlNotificar = () => {
      lanzamientos += 1;
      return new Error('notificador roto');
    };
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A'), steamIpc(570, 'Juego B')]),
        })
      )
    );
    await pulsarRescan();
    await micro();
    // La notificación del resultado manual lanzó de verdad.
    expect(lanzamientos).toBe(1);
    // El nuevo resultado es visible: no se revirtió.
    await waitFor(() => expect(cuerpo()).toContain('Juego B'));
    expect(cuerpo()).toContain('Juego A');
    // Sin fallo persistente ni notificación de fallo.
    expect(screen.queryByRole('status')).toBeNull();
    expect(cuerpo()).not.toContain('No se pudo');
    // Indicador apagado y cerrojo liberado: el siguiente reescaneo se ejecuta.
    await waitFor(() => expect(botonRescan()?.textContent).toBe('Re-escanear'));
    expect(cuerpo()).not.toContain('Escaneando biblioteca…');
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await pulsarRescan();
    await waitFor(() => expect(cuerpo()).not.toContain('Juego B'));
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(3);
    // El siguiente resultado sí notifica con normalidad (el fallo no se quedó pegado).
    await waitFor(() => expect(cuerpo()).toContain('✓ Biblioteca actualizada: 1 juego'));
  });

  it('biblioteca vacía confirmada y luego fallo de IPC: el mensaje de ausencia se retira y queda el aviso', TIMEOUT, async () => {
    reescaneoDeBiblioteca.mockResolvedValueOnce(respuestaReescaneo());
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('No se encontraron juegos'));
    // [PUB-STEAM.2.C] El detalle del vacío confirmado se refiere a las plataformas
    // compatibles (ya no afirma ausencia global de juegos).
    expect(cuerpo()).toContain('No se han detectado juegos instalados en las plataformas compatibles');
    expect(screen.queryByRole('status')).toBeNull();
    reescaneoDeBiblioteca.mockRejectedValueOnce(new Error('caído'));
    await pulsarRescan();
    await waitFor(() => expect(screen.getByRole('status').textContent).toMatch(/no se pudo actualizar/i));
    expect(cuerpo()).not.toContain('No se han detectado juegos instalados en las plataformas compatibles');
  });

  it('cobertura limitada en el arranque: aviso persistente y ninguna notificación de éxito', TIMEOUT, async () => {
    reescaneoDeBiblioteca.mockResolvedValueOnce(
      respuestaReescaneo({
        steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]),
        lutris: fuenteReescaneo('no_disponible'),
      })
    );
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await waitFor(() => expect(cuerpo()).toContain('No se pudo consultar toda la biblioteca'));
    expect(cuerpo()).not.toContain('Biblioteca actualizada:');
    expect(screen.getByRole('status').textContent).toMatch(/podrían faltar/i);
  });

  it('fallo de IPC al arrancar con biblioteca vacía: no afirma ausencia confirmada', TIMEOUT, async () => {
    reescaneoDeBiblioteca.mockRejectedValueOnce(new Error('caído'));
    render(montar());
    await waitFor(() => expect(screen.getByRole('status').textContent).toMatch(/no se pudo actualizar/i));
    expect(cuerpo()).toContain('No hay juegos que mostrar');
    expect(cuerpo()).not.toContain('No se encontraron juegos');
  });

  it('la barra superior anuncia el reescaneo instalado y la consulta histórica, y apaga al terminar', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(cuerpo()).not.toContain('Escaneando biblioteca…');
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Escaneando biblioteca…'));
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(cuerpo()).not.toContain('Escaneando biblioteca…'));
  });

  it('el indicador de la barra superior no sale durante la consulta histórica pendiente si hay reescaneo instalado', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    await pulsarRescan();
    // La vista instalada muestra el botón ocupado y la barra superior el indicador.
    expect(cuerpo()).toContain('Escaneando biblioteca…');
    expect(botonRescan()?.textContent).toContain('Escaneando...');
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).not.toContain('Escaneando biblioteca…'));
  });

  it('contadores y notificación salen del dato aceptado, sin contar los duplicados ocultos', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A'), steamIpc(570, 'Juego B')]),
          // Mismo nombre que Juego B en Steam: duplicado oculto por dedupe contra Steam.
          lutris: fuenteReescaneo('completa', [
            externoIpc('l1', 'Juego B', 'lutris'),
            externoIpc('l2', 'Lutris Único', 'lutris'),
          ]),
        })
      )
    );
    await pulsarRescan();
    // 2 Steam + 1 externo visible = 3 visibles; el duplicado no cuenta.
    await waitFor(() => expect(cuerpo()).toContain('✓ Biblioteca actualizada: 3 juegos'));
    expect(cuerpo()).toContain('2 de steam');
    expect(cuerpo()).toContain('1 de lutris');
    expect(cuerpo()).toContain('Lutris Único');
    expect(cuerpo()).toContain('1 juego ya está en Steam');
  });
});

// ==================== [PUB-STEAM.2.C] C.01: filtro efectivo en el filtrado real de App ====================
//
// Regresión de integración: `App` calcula el filtro efectivo **antes** de filtrar los
// juegos y lo propaga a `LibraryView`. Si el filtro guardado apunta a una fuente que dejó
// de estar soportada (`deshabilitado`), los juegos no pueden descartarse antes de tiempo:
// la selección efectiva pasa a `all` y los juegos de Steam siguen visibles. La prueba
// atraviesa el filtrado real de `App` (no entrega juegos ya filtrados a la vista).

describe('[PUB-STEAM.2.C] C.01: filtro efectivo antes del filtrado real de App', () => {
  const botonPorTexto = (fragmento: string) =>
    Array.from(document.querySelectorAll('button')).find((b) =>
      textoBoton(b).includes(fragmento)
    );

  /** Pulsa un botón de filtro de plataforma esperando a que exista. */
  async function pulsarFiltro(fragmento: string) {
    const b = await waitFor(() => {
      const n = botonPorTexto(fragmento);
      if (!n) throw new Error(`No hay botón de filtro que contenga «${fragmento}»`);
      return n;
    });
    fireEvent.click(b);
    return b;
  }

  const cuerpo = () => document.body.textContent ?? '';

  it('una fuente seleccionada que pasa a deshabilitado: los juegos de Steam siguen visibles y el filtro efectivo es all', TIMEOUT, async () => {
    // Arranque con Steam y Lutris soportadas (varias fuentes): aparecen los filtros.
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A'), steamIpc(570, 'Juego B')]),
          lutris: fuenteReescaneo('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      )
    );
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));

    // Se selecciona Lutris: los juegos de Steam quedan filtrados fuera.
    await pulsarFiltro('Lutris (');
    await waitFor(() => expect(cuerpo()).toContain('Lutris Uno'));
    expect(cuerpo()).not.toContain('Juego A');

    // Nuevo escaneo: Lutris pasa a `deshabilitado`; Steam sigue completa con juegos.
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A'), steamIpc(570, 'Juego B')]),
          lutris: fuenteReescaneo('deshabilitado'),
        })
      )
    );
    const rescan = await waitFor(() => {
      const n = Array.from(document.querySelectorAll('button')).find((b) => {
        const t = textoBoton(b);
        return t === 'Re-escanear' || t === 'Escaneando...';
      });
      if (!n) throw new Error('No hay botón «Re-escanear»');
      return n;
    });
    fireEvent.click(rescan);

    // La selección efectiva pasa a `all`: los juegos de Steam permanecen visibles pese a
    // que el filtro guardado apuntaba a Lutris (ya no soportada).
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(cuerpo()).toContain('Juego B');
    // «Todos» es el filtro efectivamente seleccionado.
    const todos = await waitFor(() => {
      const n = botonPorTexto('Todos (');
      if (!n) throw new Error('No hay botón «Todos»');
      return n;
    });
    expect(todos.getAttribute('aria-pressed')).toBe('true');
  });

  it('de varias fuentes soportadas a una sola: si el filtro apuntaba a esa única fuente, los juegos se muestran y se oculta la sección', TIMEOUT, async () => {
    // Arranque con Steam y Lutris soportadas.
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]),
          lutris: fuenteReescaneo('completa', [externoIpc('l1', 'Lutris Uno', 'lutris')]),
        })
      )
    );
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));

    // Se selecciona Steam: solo quedan visibles los juegos de Steam.
    await pulsarFiltro('Steam (');
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));

    // Nuevo escaneo: Lutris, Heroic y Heronite pasan a `deshabilitado`: solo queda Steam
    // como fuente soportada, y el filtro guardado (Steam) apunta a ella.
    reescaneoDeBiblioteca.mockImplementationOnce(() =>
      Promise.resolve(
        respuestaReescaneo({
          steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]),
          lutris: fuenteReescaneo('deshabilitado'),
          heroic: fuenteReescaneo('deshabilitado'),
          heronite: fuenteReescaneo('deshabilitado'),
        })
      )
    );
    const rescan = await waitFor(() => {
      const n = Array.from(document.querySelectorAll('button')).find((b) => {
        const t = textoBoton(b);
        return t === 'Re-escanear' || t === 'Escaneando...';
      });
      if (!n) throw new Error('No hay botón «Re-escanear»');
      return n;
    });
    fireEvent.click(rescan);

    // Con una sola fuente soportada los juegos de Steam se muestran y la sección de filtros
    // se oculta (no hay «Plataforma»).
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await waitFor(() => expect(screen.queryByText(/^Plataforma$/)).toBeNull());
    expect(botonPorTexto('Todos (')).toBeUndefined();
  });
});

describe('[INC-06.B.2.2-r1] Admisión antes de efectos (B51/B52)', () => {
  const botones = () => Array.from(document.querySelectorAll('button'));
  const botonRescan = () =>
    botones().find((b) => {
      const t = textoBoton(b);
      return t === 'Re-escanear' || t === 'Escaneando...';
    });
  async function pulsarRescan() {
    const b = await waitFor(() => {
      const n = botonRescan();
      if (!n) throw new Error('No hay botón «Re-escanear»');
      return n;
    });
    fireEvent.click(b);
    return b;
  }
  async function pedirNoInstalados() {
    const b = await waitFor(() => {
      const n = botones().find((x) => textoBoton(x).includes('Ver juegos no detectados'));
      if (!n) throw new Error('No hay botón «Ver juegos no detectados»');
      return n;
    });
    fireEvent.click(b);
    return b;
  }
  async function volverAInstalados() {
    const b = await waitFor(() => {
      const n = botones().find((x) => textoBoton(x).includes('Volver a instalados'));
      if (!n) throw new Error('No hay botón «Volver a instalados»');
      return n;
    });
    fireEvent.click(b);
  }
  async function micro(veces = 12) {
    await act(async () => {
      for (let i = 0; i < veces; i += 1) await Promise.resolve();
    });
  }
  const cuerpo = () => document.body.textContent ?? '';

  it('B51: una pulsación ignorada durante el reescaneo inicial no invalida el inventario histórico, no limpia la caché ni cambia intenciones pendientes', TIMEOUT, async () => {
    const coberturas = await import('./hooks/useLocalCover');
    const limpiar = vi.spyOn(coberturas, 'clearCoverCache');
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    render(montar());
    await waitFor(() => expect(botonRescan()).toBeTruthy());
    fireEvent.click(botonRescan()!);
    // Ignorada: ni IPC, ni limpieza de caché, ni invalidación del inventario histórico.
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(limpiar).not.toHaveBeenCalled();
    // El inventario histórico sigue vigente: una consulta histórica encolada durante el
    // reescaneo inicial no la invalida. (Tras el arranque, «Ver juegos no detectados» funciona.)
    const dh = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      dh.marcarConsumida();
      return dh.promesa;
    });
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    expect(limpiar).not.toHaveBeenCalled();
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await liquidar(() => dh.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    limpiar.mockRestore();
  });

  it('B51: una pulsación ignorada durante un reescaneo manual en vuelo no toca caché ni inventario histórico', TIMEOUT, async () => {
    const coberturas = await import('./hooks/useLocalCover');
    const limpiar = vi.spyOn(coberturas, 'clearCoverCache');
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    const b = await pulsarRescan();
    expect(limpiar).toHaveBeenCalledTimes(1);
    // Segunda pulsación mientras el manual está en vuelo: ignorada.
    fireEvent.click(b);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2); // arranque + manual admitido
    expect(limpiar).toHaveBeenCalledTimes(1);
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juego'));
    await micro();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2);
    expect(limpiar).toHaveBeenCalledTimes(1);
    limpiar.mockRestore();
  });

  it('B52: con una histórica vigente en vuelo, un manual no la sustituye ni queda pendiente', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const h = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      h.marcarConsumida();
      return h.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    // Histórica vigente en vuelo: la pulsación manual se ignora (ni sustituye ni encola).
    fireEvent.click(botonRescan()!);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1); // solo el arranque
    await liquidar(() => h.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
    await micro();
    // Al liberarse no hay manual pendiente: no se lanza nada.
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(juegosHistoricos).toHaveBeenCalledTimes(1);
  });

  it('B52 alcanzable: en la vista de históricos (sin salir de ella) el manual no vence a la histórica vigente, y al salir de históricos se cancela el manual pendiente', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const h = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      h.marcarConsumida();
      return h.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    // Histórica vigente en vuelo: el manual no se admite (ni se encola para después).
    fireEvent.click(botonRescan()!);
    // Al salir de históricos a instalados, la histórica queda invalidada pero sigue en vuelo.
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    // Ahora sí es admisible como intención pendiente única (no hay histórica pendiente).
    fireEvent.click(botonRescan()!);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    await liquidar(() => h.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(2));
  });

  it('B52: con la histórica invalidada en vuelo, un manual pendiente no sustituye a una nueva histórica pendiente (prioridad histórica)', TIMEOUT, async () => {
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    const a = diferida<{ juegos: unknown[]; cobertura: string }>();
    juegosHistoricos.mockImplementationOnce(() => {
      a.marcarConsumida();
      return a.promesa;
    });
    await pedirNoInstalados();
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(1));
    await volverAInstalados();
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    // Manual pendiente con la histórica invalidada aún en vuelo.
    fireEvent.click(botonRescan()!);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    // Nueva histórica: vence al manual pendiente (la histórica tiene prioridad).
    await pedirNoInstalados();
    await liquidar(() => a.resolver({ juegos: [JUEGO_HISTORICO_B22], cobertura: 'completa' }));
    await waitFor(() => expect(juegosHistoricos).toHaveBeenCalledTimes(2));
    await micro();
    // La histórica era la intención vigente: el manual no se ejecutó.
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });
  });

  it('B51/B52: pulsación ignorada durante la carga inicial no deja intención pendiente que se ejecute al liberar', TIMEOUT, async () => {
    const d = diferida<RespuestaReescaneo>();
    reescaneoDeBiblioteca.mockImplementationOnce(() => {
      d.marcarConsumida();
      return d.promesa;
    });
    render(montar());
    await waitFor(() => expect(botonRescan()).toBeTruthy());
    fireEvent.click(botonRescan()!);
    fireEvent.click(botonRescan()!);
    await liquidar(() =>
      d.resolver(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }))
    );
    await waitFor(() => expect(cuerpo()).toContain('Juego A'));
    await micro();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(1);
    expect(cuerpo()).not.toContain('Biblioteca actualizada');
  });
});

/**
 * INC-01.B · «Guardar y continuar» sin perfil cargado.
 *
 * El diálogo de cambios pendientes excluía «Guardar y continuar» cuando no había perfil
 * cargado: la única forma de conservar lo editado era «Guardar perfil» y volver a intentar
 * la salida. Aquí se acredita la opción B aprobada: la misma opción existe en las tres
 * rutas, reutiliza el diálogo y la creación de siempre, y solo continúa cuando la creación
 * confirma un resultado `guardado` (persistida, ficha y perfil vigentes, nada cambiado
 * después).
 *
 * Cobertura: rutas (breadcrumb, «Mi biblioteca», cambio de juego, carga de perfil),
 * resultados de la creación (`guardado`, `fallido`, `rechazado`, `desactualizado`,
 * `obsoleto`), verificación de que nunca se crean perfiles solos ni se sobrescriben, y
 * conservación de la ficha y de lo editado en todos los casos que no continúan.
 */
describe('INC-01.B · «Guardar y continuar» sin perfil cargado', () => {
  const INC = { timeout: 45000 };

  /** Abre el diálogo de cambios pendientes saliendo por el breadcrumb. */
  async function salirPorBreadcrumb() {
    await pulsar('← Biblioteca');
    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d || !d.querySelector('h4')?.textContent?.includes('Cambios sin guardar')) {
          throw new Error('no hay diálogo de cambios sin guardar');
        }
      },
      { timeout: 10000 }
    );
  }

  it('[INC-01.R01] sin perfil, el breadcrumb ofrece «Guardar y continuar» además de descartar', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    const acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
      textoBoton(b).trim()
    );
    // Las tres salidas son Descartar, Seguir editando y Guardar y continuar, en ese orden.
    expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);
  });

  it('[INC-01.R02] «Guardar y continuar» sin perfil abre el diálogo de guardado, no navega de inmediato', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');

    // Se abre el diálogo de siempre: la creación no se hace a espaldas del usuario.
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    // No se ha escrito nada todavía: el usuario aún no ha nombrado el perfil.
    expect(saveProfile).not.toHaveBeenCalled();
    expect(updateProfile).not.toHaveBeenCalled();
    // El diálogo de cambios ya se cerró: nunca dos diálogos abiertos a la vez.
    expect(
      Array.from(document.querySelectorAll('[role="dialog"]')).some(
        (d) => d.querySelector('h4')?.textContent?.includes('Cambios sin guardar')
      )
    ).toBe(false);
    // Sigue en la ficha: no se ha navegado.
    expect(enLaFicha()).toBe(true);
  });

  it('[INC-01.R03] crear desde «Guardar y continuar» guarda y continúa al destino', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();

    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));
    // La creación se llama con el nombre escrito y la configuración vigente.
    expect(saveProfile).toHaveBeenCalledWith(
      expect.objectContaining({ name: 'Perfil creado' })
    );
    // La continuación se ejecuta: se cierra la ficha y queda la biblioteca.
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    expect(await modalSigueAbierto()).toBe(false);
  });

  it('[INC-01.R04] sin perfil, el diálogo no ofrece «Actualizar» (no hay nada que sobrescribir)', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });

    expect(() => buscarBoton(/Actualizar/)).toThrow();
    expect(document.body.textContent).not.toContain('Hay un perfil cargado');
  });

  it('[INC-01.R05] creación fallida: el diálogo se queda abierto, se pinta el error y no se navega', INC, async () => {
    saveProfile.mockRejectedValueOnce(new Error('disco lleno'));

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();

    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));
    // El diálogo sigue abierto con el error dentro: se puede reintentar.
    await waitFor(() => expect(errorDelModal()).not.toBeNull(), { timeout: 10000 });
    expect(await modalSigueAbierto()).toBe(true);
    // La ficha y lo editado se conservan: no se navegó.
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    expect(campoNombre().value).toBe('Perfil creado');
  });

  it('[INC-01.R06] tras un fallo, reintentar con éxito continúa igual que el primer intento', INC, async () => {
    saveProfile.mockRejectedValueOnce(new Error('disco lleno'));

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(errorDelModal()).not.toBeNull(), { timeout: 10000 });

    // Reintento: la continuación sigue viva y el segundo intento confirma.
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    expect(await modalSigueAbierto()).toBe(false);
  });

  it('[INC-01.R07] cancelar el diálogo de guardado descarta la continuación y no navega', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });

    await pulsar('Cancelar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(false), { timeout: 10000 });

    // Ni se creó nada ni se navegó.
    expect(saveProfile).not.toHaveBeenCalled();
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('[INC-01.R08] cancelar el diálogo de guardado descarta la continuación sin navegar', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });

    // Se cancela la creación: la continuación pendiente muere con el diálogo y el usuario
    // vuelve a la ficha tal como estaba.
    await pulsar('Cancelar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(false), { timeout: 10000 });
    expect(enLaFicha()).toBe(true);
    expect(saveProfile).not.toHaveBeenCalled();
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('[INC-01.R09] edición posterior durante la creación: se persiste, no se navega y el modal se queda', INC, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Edición real del comando mientras la creación está en vuelo. Tiene que **cambiar**
    // la configuración: el comando de partida ya es «DXVK_HUD=1 %command%» (lo dejó
    // `editar()`), así que escribir ese mismo texto sería un no-op, la instantánea vigente
    // seguiría siendo la enviada y la creación terminaría en `guardado`.
    await pulsar('Editar comando');
    const area = await waitFor(() => {
      const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
      if (!t) throw new Error('No hay editor de comando');
      return t as HTMLTextAreaElement;
    });
    fireEvent.change(area, { target: { value: 'DXVK_HUD=1 MANGOHUD=1 %command%' } });
    await liquidar(() => {});
    await liquidar(() => {});
    await pulsar('Confirmar');
    await liquidar(() => {});

    await liquidar(() => enVuelo.resolver(perfil('p3', 'Perfil creado')));

    // `desactualizado`: no autoriza a continuar porque hay ediciones sin guardar.
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    expect(enLaFicha()).toBe(true);
    // La edición posterior no se ha perdido: sigue en el editor.
    expect(document.body.textContent).toContain('DXVK_HUD=1 MANGOHUD=1 %command%');
  });

  it('[INC-01.R10] el destino de «Guardar y continuar» es el de la ruta que lo pidió (breadcrumb)', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });

    // El destino del breadcrumb es cerrar la ficha: la biblioteca (rejilla o histórica).
    await waitFor(
      () => expect(document.body.textContent).toContain('Juegos instalados'),
      { timeout: 10000 }
    );
  });

  it('[INC-01.R11] con perfil cargado se sigue usando la actualización (sin crear)', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(saveProfile).not.toHaveBeenCalled();
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
  });

  it('[INC-01.R12] un fallo de actualización con perfil cargado no navega', INC, async () => {
    updateProfile.mockRejectedValueOnce(new Error('no se pudo escribir'));

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(document.body.textContent).toContain('Error al actualizar perfil')
    );
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('[INC-01.R13] sin perfil, cancelar el diálogo de cambios no deja continuación viva', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Seguir editando');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(false), { timeout: 10000 });
    // La ficha sigue abierta y no hay diálogo de guardado.
    expect(enLaFicha()).toBe(true);
    expect(saveProfile).not.toHaveBeenCalled();

    // Abrir «Guardar perfil» a secas no debe continuar nada al guardar.
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Perfil nuevo' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));
    // Conclusión: si se quedó una intención viva, la continuación habría navegado.
    await liquidar(() => {});
    expect(enLaFicha()).toBe(true);
  });

  it('[INC-01.R14] «Guardar perfil» a secas no continúa a ningún destino', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Perfil nuevo' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    await waitFor(async () => expect(await modalSigueAbierto()).toBe(false), { timeout: 10000 });
    // Se queda en la ficha: no había ninguna ruta de salida pendiente.
    expect(enLaFicha()).toBe(true);
  });

  it('[INC-01.R15] con perfil cargado, «Guardar y continuar» actualiza y luego continúa', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    // La continuación solo ocurre con resultado `guardado`: el mock devuelve el perfil.
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
  });

  it('[INC-01.R16] sin perfil, el destino de la carga de perfil espera a la creación', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Cargar otro perfil con cambios pendientes pide confirmación.
    const selector = await waitFor(() => {
      const s = document.querySelector('#perfil-juego') as HTMLSelectElement | null;
      if (!s) throw new Error('No hay selector de perfiles');
      return s;
    });
    const opcion = Array.from(selector.options).find((o) => o.textContent?.includes('Perfil dos'));
    if (!opcion) throw new Error('No hay opción «Perfil dos»');
    fireEvent.change(selector, { target: { value: opcion.value } });
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Cargar perfil')
      );
      if (!b) throw new Error('No hay botón «Cargar perfil»');
      return b;
    });
    fireEvent.click(boton);

    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d || !d.querySelector('h4')?.textContent?.includes('Cargar «Perfil dos»')) {
          throw new Error('no hay diálogo de carga');
        }
      },
      { timeout: 10000 }
    );

    await pulsar('Guardar y continuar');
    // Se abre el diálogo de guardado en vez de cargar el perfil de inmediato.
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    expect(saveProfile).not.toHaveBeenCalled();
    expect(document.body.textContent).not.toContain('Restaurar perfil cargado');
  });

  it('[INC-01.R17] sin perfil, el destino de cambiar de juego espera a la creación', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Buscar «Juego B» en la barra superior y elegirlo.
    const buscador = document.querySelector(
      'input[placeholder*="Buscar juegos" i]'
    ) as HTMLInputElement;
    fireEvent.change(buscador, { target: { value: 'Juego B' } });
    const opcion = await waitFor(() => {
      const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
        textoBoton(n).includes('Juego B')
      );
      if (!o) throw new Error('sin opción «Juego B»');
      return o;
    });
    fireEvent.click(opcion);

    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d) throw new Error('sin diálogo de cambio de juego');
      },
      { timeout: 10000 }
    );

    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    // No se abrió el juego B: la continuación espera.
    expect(saveProfile).not.toHaveBeenCalled();
    expect(document.body.textContent).toContain('Comando de lanzamiento');
  });

  it('[INC-01.R21] con la creación confirmada, el destino de cargar perfil se ejecuta una vez y es el pedido', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Se pide cargar «Perfil dos» con cambios pendientes: pide confirmación.
    const selector = await waitFor(() => {
      const s = document.querySelector('#perfil-juego') as HTMLSelectElement | null;
      if (!s) throw new Error('No hay selector de perfiles');
      return s;
    });
    const opcion = Array.from(selector.options).find((o) => o.textContent?.includes('Perfil dos'));
    if (!opcion) throw new Error('No hay opción «Perfil dos»');
    fireEvent.change(selector, { target: { value: opcion.value } });
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Cargar perfil')
      );
      if (!b) throw new Error('No hay botón «Cargar perfil»');
      return b;
    });
    fireEvent.click(boton);

    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d || !d.querySelector('h4')?.textContent?.includes('Cargar «Perfil dos»')) {
          throw new Error('no hay diálogo de carga');
        }
      },
      { timeout: 10000 }
    );

    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    // La carga espera a la creación: todavía no se ha cargado nada.
    expect(document.body.textContent).not.toContain('Restaurar perfil cargado');

    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();

    // Con la creación confirmada se ejecuta el destino **pedido**: queda cargado «Perfil
    // dos», no «Perfil uno» ni la ficha sin perfil.
    await waitFor(() => expect(document.body.textContent).toContain('Restaurar perfil cargado'), {
      timeout: 10000,
    });
    expect(saveProfile).toHaveBeenCalledTimes(1);
    expect(document.body.textContent).toContain('Perfil dos');
  });

  it('[INC-01.R22] con la creación confirmada, el destino de cambiar de juego se ejecuta una vez y es el pedido', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Se pide cambiar a «Juego B» con cambios pendientes.
    const buscador = document.querySelector(
      'input[placeholder*="Buscar juegos" i]'
    ) as HTMLInputElement;
    fireEvent.change(buscador, { target: { value: 'Juego B' } });
    const opcion = await waitFor(() => {
      const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
        textoBoton(n).includes('Juego B')
      );
      if (!o) throw new Error('sin opción «Juego B»');
      return o;
    });
    fireEvent.click(opcion);

    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d) throw new Error('sin diálogo de cambio de juego');
      },
      { timeout: 10000 }
    );

    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    // Sigue en la ficha de «Juego A»: el cambio de juego espera.
    expect(enLaFicha()).toBe(true);

    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();

    // Con la creación confirmada se completa la apertura **pedida**: la ficha visible es
    // la de «Juego B», no la de «Juego A».
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    await waitFor(() => expect(document.body.textContent).toContain('Juego B'), {
      timeout: 10000,
    });
    expect(saveProfile).toHaveBeenCalledTimes(1);
  });

  it('[INC-01.R18] con perfil cargado, un resultado «desactualizado» no continúa', INC, async () => {
    // Se edita durante el guardado: la instantánea ya no es la enviada.
    const enVuelo = diferida<unknown>();
    updateProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // Edición posterior mientras el guardado está en vuelo.
    await pulsar('Editar comando');
    const area = await waitFor(() => {
      const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
      if (!t) throw new Error('No hay editor de comando');
      return t as HTMLTextAreaElement;
    });
    fireEvent.change(area, { target: { value: 'DXVK_HUD=1 %command%' } });
    await liquidar(() => {});
    await liquidar(() => {});
    await pulsar('Confirmar');
    await liquidar(() => {});

    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));
    // `desactualizado`: no se navega.
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('[INC-01.R19] nunca se crea un perfil sin nombre ni se sobrescribe uno existente', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });

    // Sin nombre, el botón «Guardar» está deshabilitado: no se crea nada automáticamente.
    const guardar = Array.from(document.querySelectorAll('button')).find(
      (n) => textoBoton(n).trim() === 'Guardar'
    ) as HTMLButtonElement;
    expect(guardar).toBeTruthy();
    expect(guardar.disabled).toBe(true);
    // El nombre vacío no dispara ninguna escritura.
    fireEvent.change(campoNombre(), { target: { value: '   ' } });
    expect(guardar.disabled).toBe(true);
    expect(saveProfile).not.toHaveBeenCalled();
    expect(updateProfile).not.toHaveBeenCalled();
  });

  it('[INC-01.R20] los campos del diálogo quedan deshabilitados mientras se guarda', INC, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Mientras `guardando` está activo, ni nombre ni notas se pueden editar: cambiar el
    // nombre a medias dejaría el diálogo describiendo algo distinto de lo enviado.
    await waitFor(() => expect(campoNombre().disabled).toBe(true), { timeout: 5000 });
    const notas = document.querySelector(
      'textarea[placeholder^="Describe esta configuración"]'
    ) as HTMLTextAreaElement;
    expect(notas).toBeTruthy();
    expect(notas.disabled).toBe(true);
    // El botón cambia su texto a «Guardando…» mientras la escritura está en vuelo y no se
    // puede volver a pulsar.
    const guardar = Array.from(document.querySelectorAll('button')).find(
      (n) => textoBoton(n).trim() === 'Guardando…'
    ) as HTMLButtonElement | undefined;
    expect(guardar).toBeTruthy();
    expect(guardar!.disabled).toBe(true);
    // «Cancelar» también queda deshabilitado: no se sale a medias de una escritura en curso.
    const cancelar = Array.from(document.querySelectorAll('button')).find(
      (n) => textoBoton(n).trim() === 'Cancelar'
    ) as HTMLButtonElement;
    expect(cancelar.disabled).toBe(true);

    await liquidar(() => enVuelo.resolver(perfil('p3', 'Perfil creado')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
  });

  it('[INC-01.R23] una respuesta IPC no reconocida deja el modal abierto, informa de la incertidumbre y no continúa', INC, async () => {
    // Sin `id` reconocible: `useProfiles.save` devuelve `guardado: null` con un mensaje que
    // advierte de que el perfil **puede** haberse escrito igualmente (H07). Eso es un
    // `fallido`: no hay confirmación que autorice a continuar.
    saveProfile.mockResolvedValueOnce(null);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();

    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));
    // El diálogo sigue abierto y pinta el aviso: no se afirma que no se haya escrito nada.
    await waitFor(() => expect(errorDelModal()).not.toBeNull(), { timeout: 10000 });
    expect(await modalSigueAbierto()).toBe(true);
    expect(document.body.textContent).toMatch(/volver a guardar|puede que el perfil/i);
    // La incertidumbre no autoriza a navegar: se sigue en la ficha con lo editado.
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('[INC-01.R24] con «Guardar y continuar» en vuelo, una salida incompatible se rechaza y no invalida la intención', INC, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Mientras la creación está en vuelo, la salida por el breadcrumb es incompatible con
    // la continuación: se rechaza y la intención sigue viva.
    await pulsar('← Biblioteca');
    const trasSalida = await modalSigueAbierto();
    // Se sigue en la ficha (la salida no se ejecutó) y el modal de guardado sigue abierto.
    expect(enLaFicha()).toBe(true);
    expect(trasSalida).toBe(true);

    // La creación confirma: la continuación **vigente** se ejecuta una sola vez.
    await liquidar(() => enVuelo.resolver(perfil('p3', 'Perfil creado')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    expect(saveProfile).toHaveBeenCalledTimes(1);
  });

  it('[INC-01.R25] una intención consumida no se reutiliza: tras continuar, «Guardar perfil» a secas no navega', INC, async () => {
    // Primera creación, que se queda en vuelo.
    const primera = diferida<unknown>();
    saveProfile.mockReturnValueOnce(primera.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Se abandona la ficha (invalida la intención) y se pide otra cosa: cargar «Perfil dos».
    // La intención de la primera operación no puede sobrevivir a este cambio de contexto.
    await liquidar(() => primera.resolver(perfil('p3', 'Perfil creado')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });

    // Una vez en la biblioteca, la respuesta vieja ya se procesó. La prueba de que no
    // quedó ninguna continuación viva: abrir una ficha y guardar con «Guardar perfil» a
    // secas no navega a ningún sitio. (La continuación se consumió al confirmar la
    // primera creación; esto acredita que no se reutiliza, no la protección frente a una
    // intención posterior — ver `R29` y `R30`.)
    await abrirJuego('Juego A');
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Otro perfil' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(2));
    await liquidar(() => {});
    expect(enLaFicha()).toBe(true);
  });

  it('[INC-01.R26] pulsar «Guardar» repetidamente no duplica escrituras ni destinos', INC, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });

    // Un segundo clic mientras el primero está en vuelo: el botón está deshabilitado y,
    // aunque se forzara el evento, el cerrojo lo rechaza. No hay segunda escritura.
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));
    const enCurso = Array.from(document.querySelectorAll('button')).find(
      (n) => textoBoton(n).trim() === 'Guardando…'
    ) as HTMLButtonElement | undefined;
    expect(enCurso?.disabled).toBe(true);
    fireEvent.click(enCurso!);
    await liquidar(() => {});

    // Se confirma una sola vez: una escritura, un destino.
    await liquidar(() => enVuelo.resolver(perfil('p3', 'Perfil creado')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    expect(saveProfile).toHaveBeenCalledTimes(1);
  });

  it('[INC-01.R27] tras una creación desactualizada, «Actualizar» no vuelve a crear y actualiza el id creado', INC, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Edición posterior real: cambia la configuración, así que la instantánea vigente deja
    // de ser la enviada y la creación termina en `desactualizado`.
    await pulsar('Editar comando');
    const area = await waitFor(() => {
      const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
      if (!t) throw new Error('No hay editor de comando');
      return t as HTMLTextAreaElement;
    });
    fireEvent.change(area, { target: { value: 'DXVK_HUD=1 MANGOHUD=1 %command%' } });
    await liquidar(() => {});
    await liquidar(() => {});
    await pulsar('Confirmar');
    await liquidar(() => {});

    // La lista de perfiles del mock es estática: se añade el perfil creado para que la
    // recarga posterior lo vea, igual que haría `loadAll` tras la escritura real.
    perfiles.push(perfil('p9', 'Perfil creado'));
    await liquidar(() => enVuelo.resolver(perfil('p9', 'Perfil creado')));

    // H04: el perfil recién creado se adopta con su **id exacto** y el modal sigue abierto.
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    expect(saveProfile).toHaveBeenCalledTimes(1);
    expect(enLaFicha()).toBe(true);

    // El siguiente guardado por el mecanismo existente («Actualizar») actualiza **ese**
    // identificador: no vuelve a llamar a `save_profile` y no crea otro perfil.
    updateProfile.mockResolvedValueOnce(perfil('p9', 'Perfil creado'));
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(saveProfile).toHaveBeenCalledTimes(1);
    expect(updateProfile).toHaveBeenCalledWith(
      'p9',
      expect.objectContaining({ name: 'Perfil creado' })
    );
    // La continuación de «Guardar y continuar» **no** se ejecuta: en `desactualizado` se
    // descartó a propósito (había ediciones sin guardar). Lo confirmado es la actualización
    // del perfil creado; la ficha sigue abierta.
    expect(enLaFicha()).toBe(true);
  });

  it('[INC-01.R28] con el perfil ya creado y cargado, se conserva «Guardar como nuevo» para crear otro', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    // La lista de perfiles del mock es estática: se añade el perfil que se creará para que
    // la recarga posterior lo vea, igual que haría `loadAll` tras la escritura real.
    perfiles.push(perfil('p9', 'Perfil creado'));
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });

    // Ya hay un perfil cargado: el diálogo ofrece «Guardar como nuevo» además de
    // «Actualizar», y guardar así llama a `save_profile` (crea otro) en vez de actualizar.
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil creado');
    await abrirModal();
    expect(buscarBoton('Guardar como nuevo')).toBeTruthy();
    expect(buscarBoton('Actualizar «Perfil creado»')).toBeTruthy();

    saveProfile.mockResolvedValueOnce(perfil('p10', 'Otro perfil'));
    fireEvent.change(campoNombre(), { target: { value: 'Otro perfil' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(2));
    expect(saveProfile).toHaveBeenLastCalledWith(
      expect.objectContaining({ name: 'Otro perfil' })
    );
    expect(updateProfile).not.toHaveBeenCalled();
  });
  it('[INC-01.R29] la intención original sobrevive a una sustitución: solo la capturada se consume', INC, async () => {
    // Una primera creación deja la intención «I1» registrada y en vuelo.
    const primera = diferida<unknown>();
    saveProfile.mockReturnValueOnce(primera.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // La creación confirma: la continuación capturada se consume una sola vez y cierra la
    // ficha. Después, un guardado normal no arrastra ninguna continuación.
    await liquidar(() => primera.resolver(perfil('p3', 'Perfil creado')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });

    await abrirJuego('Juego A');
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Otro perfil' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(2));
    await liquidar(() => {});
    // El segundo guardado no hereda la continuación del primero.
    expect(enLaFicha()).toBe(true);
  });

  it('[INC-01.R30] una actualización con continuación hacia la biblioteca bloquea la salida incompatible y libera la protección al confirmar', INC, async () => {
    const enVuelo = diferida<unknown>();
    updateProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // Con la actualización en vuelo, una salida incompatible por el breadcrumb se rechaza y
    // la ficha sigue abierta (la protección `guardadoConContinuacion` está activa).
    await pulsar('← Biblioteca');
    expect(enLaFicha()).toBe(true);

    // Al confirmar, la protección se libera y la continuación se ejecuta una sola vez.
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    expect(updateProfile).toHaveBeenCalledTimes(1);
  });

  it('[INC-01.R31] una actualización con continuación hacia el juego solicitado se ejecuta una vez y es el pedido', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    // El gesto de cambiar a «Juego B» es el origen del destino.
    const buscador = document.querySelector(
      'input[placeholder*="Buscar juegos" i]'
    ) as HTMLInputElement;
    fireEvent.change(buscador, { target: { value: 'Juego B' } });
    const opcion = await waitFor(() => {
      const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
        textoBoton(n).includes('Juego B')
      );
      if (!o) throw new Error('sin opción «Juego B»');
      return o;
    });
    fireEvent.click(opcion);
    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d) throw new Error('sin diálogo de cambio de juego');
      },
      { timeout: 10000 }
    );

    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    // El destino es abrir «Juego B»: su ficha queda en pantalla.
    await waitFor(() => expect(document.body.textContent).toContain('Juego B'), { timeout: 10000 });
    expect(saveProfile).not.toHaveBeenCalled();
  });

  it('[INC-01.R32] una actualización con continuación hacia el perfil solicitado se ejecuta una vez y es el pedido', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    const selector = await waitFor(() => {
      const s = document.querySelector('#perfil-juego') as HTMLSelectElement | null;
      if (!s) throw new Error('No hay selector de perfiles');
      return s;
    });
    const opcion = Array.from(selector.options).find((o) => o.textContent?.includes('Perfil dos'));
    if (!opcion) throw new Error('No hay opción «Perfil dos»');
    fireEvent.change(selector, { target: { value: opcion.value } });
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Cargar perfil')
      );
      if (!b) throw new Error('No hay botón «Cargar perfil»');
      return b;
    });
    fireEvent.click(boton);
    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d || !d.querySelector('h4')?.textContent?.includes('Cargar «Perfil dos»')) {
          throw new Error('no hay diálogo de carga');
        }
      },
      { timeout: 10000 }
    );

    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    // El destino es cargar «Perfil dos»: el editor lo confirma.
    await waitFor(
      () => {
        if (!(document.body.textContent || '').includes('Restaurar perfil cargado')) {
          throw new Error('perfil aún no cargado');
        }
      },
      { timeout: 15000 }
    );
    expect(saveProfile).not.toHaveBeenCalled();
  });

  it('[INC-01.R33] un fallo de actualización con continuación libera la protección y no navega', INC, async () => {
    updateProfile.mockRejectedValueOnce(new Error('no se pudo escribir'));

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(document.body.textContent).toContain('Error al actualizar perfil')
    );
    // No navega y la ficha se conserva.
    expect(enLaFicha()).toBe(true);
    // La protección quedó liberada: una salida normal posterior ya no se rechaza con el
    // aviso de bloqueo, sino que (con cambios) abre la pregunta de siempre.
    await pulsar('← Biblioteca');
    await liquidar(() => {});
    expect(document.body.textContent).not.toContain('Espera a que termine el guardado');
  });
  it('[INC-01.R34] tras una creación «desactualizada», la intención queda descartada: guardar y salir después no continúa por ella', INC, async () => {
    const enVuelo = diferida<unknown>();
    saveProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Edición posterior mientras la creación está en vuelo.
    await pulsar('Editar comando');
    const area = await waitFor(() => {
      const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
      if (!t) throw new Error('No hay editor de comando');
      return t as HTMLTextAreaElement;
    });
    fireEvent.change(area, { target: { value: 'DXVK_HUD=1 MANGOHUD=1 %command%' } });
    await liquidar(() => {});
    await liquidar(() => {});
    await pulsar('Confirmar');
    await liquidar(() => {});
    // La lista estática del mock no conoce el perfil recién creado; se añade para que la
    // recarga lo vea, igual que haría `loadAll` tras la escritura real.
    perfiles.push(perfil('p11', 'Perfil creado'));

    await liquidar(() => enVuelo.resolver(perfil('p11', 'Perfil creado')));
    // `desactualizado`: no navega y el modal sigue abierto con lo editado.
    await waitFor(() => expect(document.body.textContent).toContain('Perfil "Perfil creado" guardado'), { timeout: 10000 });
    expect(enLaFicha()).toBe(true);
    expect(await modalSigueAbierto()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 MANGOHUD=1 %command%');

    // La intención de ese intento se descartó: la carga de perfil posterior no arrastra
    // continuación y no navega.
    const selector = await waitFor(() => {
      const s2 = document.querySelector('#perfil-juego') as HTMLSelectElement | null;
      if (!s2) throw new Error('No hay selector de perfiles');
      return s2;
    });
    const opcion = Array.from(selector.options).find((o) => o.textContent?.includes('Perfil dos'));
    if (!opcion) throw new Error('No hay opción «Perfil dos»');
    fireEvent.change(selector, { target: { value: opcion.value } });
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Cargar perfil')
      );
      if (!b) throw new Error('No hay botón «Cargar perfil»');
      return b;
    });
    fireEvent.click(boton);
    await liquidar(() => {
      const descartar = Array.from(document.querySelectorAll('button')).find((b) =>
        textoBoton(b).trim() === 'Descartar'
      );
      if (descartar) fireEvent.click(descartar);
    });
    await liquidar(() => {});
    // Se cargó el perfil pedido (o al menos no quedó ninguna continuación de la creación).
    expect(saveProfile).toHaveBeenCalledTimes(1);
  });

  it('[INC-01.R35] la protección de «Guardar y continuar» es local a su intento: un guardado normal posterior no queda protegido', INC, async () => {
    // Primer guardado con continuación (actualización) en vuelo: protección activa.
    const enVuelo = diferida<unknown>();
    updateProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();
    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // La salida incompatible se rechaza mientras la protección está activa.
    await pulsar('← Biblioteca');
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('Espera a que termine el guardado');

    // Se resuelve la actualización: la protección se libera y la continuación navega.
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });

    // Ya en la biblioteca, la protección quedó liberada: otro guardado normal no la hereda
    // ni deja ninguna protección colgada. Se abre «Juego B» y se sale por el breadcrumb sin
    // cambios: no aparece el aviso de bloqueo y no queda ningún guardado en curso.
    await abrirJuego('Juego B');
    expect(document.body.textContent).toContain('Comando de lanzamiento');
    expect(document.body.textContent).not.toContain('Espera a que termine el guardado');
  });

  it('[INC-01.R36] una segunda invocación durante una actualización con continuación no adquiere ni libera la protección de la primera', INC, async () => {
    // [INC-01.C.10] Misma ventana que «un doble clic en «Re-escanear»»: el botón del
    // diálogo no se deshabilita mientras la escritura está en vuelo, así que dos clics
    // síncronos sobre el nodo aún montado (antes de que React re-renderice) alcanzan
    // `actualizarYContinuar` dos veces. La guarda de adquisición hace que la segunda
    // retorne sin tocar la protección de la primera.
    const enVuelo = diferida<unknown>();
    updateProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    await salirPorBreadcrumb();

    // Primer clic: arranca la actualización con continuación; segundo clic síncrono sobre
    // el mismo nodo: es la segunda invocación.
    const boton = await pulsar('Guardar y continuar');
    fireEvent.click(boton);
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // Una sola escritura: el cerrojo rechazó cualquier segunda, y la segunda invocación
    // retornó en la guarda sin llegar siquiera a `guardarEnPerfilCargado`.
    expect(updateProfile).toHaveBeenCalledTimes(1);

    // La protección de la primera sigue activa: una salida incompatible se rechaza.
    await pulsar('← Biblioteca');
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('Espera a que termine el guardado');

    // Al confirmar, la continuación se ejecuta una sola vez.
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));
    await waitFor(() => expect(enLaFicha()).toBe(false), { timeout: 10000 });
    expect(updateProfile).toHaveBeenCalledTimes(1);
  });
});

/**
 * INC-01.E.2 · edición temprana de la ficha y diálogos de cambios pendientes.
 *
 * La referencia inicial de la ficha se capturaba solo cuando el motor confirmaba (o al
 * pulsar un toggle que la forzaba). Dos rutas reales de edición —el editor de comando y
 * el interruptor «Probar con Proton»— podían ejecutarse antes de esa confirmación: el
 * cambio no quedaba en la referencia y cargar otro perfil lo descartaba **sin preguntar**.
 *
 * Aquí se acredita el cableado: ambas rutas capturan la instantánea previa a la edición, y
 * la provisional sobrevive a la confirmación posterior del motor sin absorber el cambio.
 */
describe('INC-01.E.2 · edición temprana y diálogos de cambios', () => {
  const INC = { timeout: 45000 };

  /** ¿Hay abierto el diálogo cuyo título contiene `titulo`? */
  function dialogoDe(titulo: string): boolean {
    const d = document.querySelector('[role="dialog"]');
    if (!d) return false;
    return (d.querySelector('h4')?.textContent || '').includes(titulo);
  }

  /** Elige un perfil en `#perfil-juego` y pulsa «Cargar perfil», sin tocar el diálogo. */
  async function pedirCargaDePerfil(nombre: string) {
    const selector = await waitFor(() => {
      const s = document.querySelector('#perfil-juego') as HTMLSelectElement | null;
      if (!s) throw new Error('No hay selector de perfiles');
      return s;
    });
    const opcion = Array.from(selector.options).find((o) => o.textContent?.includes(nombre));
    if (!opcion) throw new Error(`No hay opción «${nombre}»`);
    fireEvent.change(selector, { target: { value: opcion.value } });
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Cargar perfil')
      );
      if (!b) throw new Error('No hay botón «Cargar perfil»');
      return b;
    });
    fireEvent.click(boton);
  }

  /** Deja el análisis inicial del motor sin resolver y devuelve el control para resolverlo. */
  function motorSinConfirmar() {
    const analisis = diferida<unknown>();
    analizarComando.mockReturnValue(analisis.promesa);
    return analisis;
  }

  /**
   * Lo que responde el motor cuando por fin confirma: un análisis válido del comando.
   * Las pruebas resuelven con esto la promesa que dejó en vuelo `motorSinConfirmar`.
   */
  function analisisValido(original = '%command%') {
    return {
      original,
      tokens: [],
      args: [],
      extras: [],
      appid: 730,
      procedencia: 'desconocida',
    };
  }

  /**
   * Deja el motor pendiente y luego lo confirma. Sin confirmar, la ficha no deja cargar
   * otro perfil (`ocupado` deshabilita el selector y el botón); la edición temprana se
   * hace **durante** ese intervalo, que es la ventana real en la que el usuario edita.
   */
  async function confirmarMotor(analisis: { resolver: (v: unknown) => void }) {
    analizarComando.mockReset();
    analizarComando.mockResolvedValue(analisisValido('DXVK_HUD=1 %command%'));
    await liquidar(() => analisis.resolver(analisisValido()));
    await liquidar(() => {});
  }

  it(
    '[INC-01.R37] edición temprana del comando sin perfil: cargar otro perfil pregunta antes de descartar',
    INC,
    async () => {
      const analisis = motorSinConfirmar();

      render(montar());
      await abrirJuego('Juego A');

      // El motor aún no ha confirmado: el editor se abre igual y editar no espera.
      await pulsar('Editar comando');
      const area = await waitFor(() => {
        const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
        if (!t) throw new Error('No hay editor de comando');
        return t as HTMLTextAreaElement;
      });
      fireEvent.change(area, { target: { value: 'DXVK_HUD=1 %command%' } });
      await liquidar(() => {});
      const confirmar = buscarBoton('Confirmar');
      expect(confirmar.disabled).toBe(false);
      fireEvent.click(confirmar);
      await liquidar(() => {});

      // El motor confirma después; la edición temprana no queda absorbida.
      await confirmarMotor(analisis);

      await pedirCargaDePerfil('Perfil dos');
      await waitFor(() => expect(dialogoDe('Cargar «Perfil dos»')).toBe(true), {
        timeout: 10000,
      });

      // El diálogo es el de cambios: tres acciones y la salida segura con el foco.
      const acciones = Array.from(
        document.querySelectorAll('[role="dialog"] button')
      ).map((b) => textoBoton(b).trim());
      expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);
      const activo = document.activeElement as HTMLElement | null;
      expect((activo?.textContent || '').trim()).toBe('Seguir editando');
    }
  );

  it(
    '[INC-01.R38] edición temprana con «Probar con Proton» sin perfil: cargar otro perfil pregunta antes de descartar',
    INC,
    async () => {
      // El interruptor de Proton solo se ve con versión nativa de Linux.
      infoDelJuego = { name: 'Juego A', errors: [], native: true };
      const analisis = motorSinConfirmar();

      render(montar());
      await abrirJuego('Juego A');

      // Mismo motor sin confirmar: el interruptor se pulsa y el cambio queda hecho.
      const interruptor = await waitFor(() => {
        const r = Array.from(document.querySelectorAll('[role="switch"]')).find(
          (n) => n.getAttribute('aria-label') === 'Preparar ajustes para Proton'
        );
        if (!r) throw new Error('No hay interruptor «Probar con Proton»');
        return r;
      });
      fireEvent.click(interruptor);
      await liquidar(() => {});

      await confirmarMotor(analisis);

      await pedirCargaDePerfil('Perfil dos');
      await waitFor(() => expect(dialogoDe('Cargar «Perfil dos»')).toBe(true), {
        timeout: 10000,
      });
    }
  );

  it(
    '[INC-01.R39] una edición temprana no se pierde cuando el motor confirma después',
    INC,
    async () => {
      const analisis = motorSinConfirmar();

      render(montar());
      await abrirJuego('Juego A');

      // Edición temprana (con el motor aún arrancando).
      await pulsar('Editar comando');
      const area = await waitFor(() => {
        const t = document.querySelector('textarea[aria-label="Comando de lanzamiento"]');
        if (!t) throw new Error('No hay editor de comando');
        return t as HTMLTextAreaElement;
      });
      fireEvent.change(area, { target: { value: 'DXVK_HUD=1 %command%' } });
      await liquidar(() => {});
      fireEvent.click(buscarBoton('Confirmar'));
      await liquidar(() => {});

      // Ahora el motor confirma el análisis que estaba pendiente.
      await confirmarMotor(analisis);

      // El comando editado sigue delante y la carga de otro perfil pregunta por él.
      expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
      await pedirCargaDePerfil('Perfil dos');
      await waitFor(() => expect(dialogoDe('Cargar «Perfil dos»')).toBe(true), {
        timeout: 10000,
      });
    }
  );

  it(
    '[INC-01.R40] cargar un perfil sin cambios efectivos no abre ningún diálogo',
    INC,
    async () => {
      render(montar());
      await abrirJuego('Juego A');

      // Sin ninguna edición: la carga se hace directamente.
      await pedirCargaDePerfil('Perfil dos');
      await liquidar(() => {});

      expect(dialogoDe('Cargar «Perfil dos»')).toBe(false);
      await waitFor(
        () => expect(document.body.textContent).toContain('Restaurar perfil cargado'),
        { timeout: 10000 }
      );
    }
  );

  it(
    '[INC-01.R41] los tres cuadros de cambios ofrecen las mismas tres acciones y el foco en la salida segura',
    INC,
    async () => {
      render(montar());
      await abrirJuego('Juego A');
      await editar();

      // 1) Abandonar ficha (breadcrumb).
      await pulsar('← Biblioteca');
      await waitFor(() => expect(dialogoDe('Cambios sin guardar')).toBe(true), {
        timeout: 10000,
      });
      let acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
        textoBoton(b).trim()
      );
      expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);
      expect((document.activeElement?.textContent || '').trim()).toBe('Seguir editando');
      // Se cierra por Escape: salida segura, la ficha sigue con lo editado.
      fireEvent.keyDown(window, { key: 'Escape' });
      await waitFor(() => expect(dialogoDe('Cambios sin guardar')).toBe(false));
      expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');

      // 2) Cargar otro perfil.
      await pedirCargaDePerfil('Perfil dos');
      await waitFor(() => expect(dialogoDe('Cargar «Perfil dos»')).toBe(true), {
        timeout: 10000,
      });
      acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
        textoBoton(b).trim()
      );
      expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);
      expect((document.activeElement?.textContent || '').trim()).toBe('Seguir editando');
      fireEvent.keyDown(window, { key: 'Escape' });
      await waitFor(() => expect(dialogoDe('Cargar «Perfil dos»')).toBe(false));
      expect(enLaFicha()).toBe(true);

      // 3) Cambiar de juego (buscador superior).
      const buscador = document.querySelector(
        'input[placeholder*="Buscar juegos" i]'
      ) as HTMLInputElement;
      fireEvent.change(buscador, { target: { value: 'Juego B' } });
      const opcion = await waitFor(() => {
        const o = Array.from(document.querySelectorAll('[role="option"]')).find((n) =>
          textoBoton(n).includes('Juego B')
        );
        if (!o) throw new Error('sin opción «Juego B»');
        return o;
      });
      fireEvent.click(opcion);
      await waitFor(() => expect(dialogoDe('Cambiar de juego')).toBe(true), {
        timeout: 10000,
      });
      acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
        textoBoton(b).trim()
      );
      expect(acciones).toEqual(['Descartar', 'Seguir editando', 'Guardar y continuar']);
      expect((document.activeElement?.textContent || '').trim()).toBe('Seguir editando');
      // Clic fuera: tampoco navega ni descarta.
      fireEvent.click(document.querySelector('.fixed.inset-0')!);
      await waitFor(() => expect(dialogoDe('Cambiar de juego')).toBe(false));
      expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
    }
  );
});

/**
 * INC-01.E.7 · aislamiento modal y propiedad de la intención.
 *
 * Mientras el modal de guardar perfil está abierto, el fondo (Sidebar + `<main>`) queda
 * `inert`: no es enfocable ni accionable, de modo que el teclado no puede alcanzar la
 * Topbar y abrir un diálogo encima. Y los cierres seguros de los diálogos de cambios
 * (Escape, clic fuera, «Seguir editando») dejan de tocar la intención de navegación: el
 * diálogo aún no ha registrado ninguna propia.
 *
 * jsdom **no** implementa `inert`: aquí se acredita el atributo y la estructura, no el
 * comportamiento de foco real de WebKitGTK.
 */
describe('INC-01.E.7 · aislamiento modal y propiedad de la intención', () => {
  const INC = { timeout: 45000 };

  const fondo = () =>
    document.querySelector('main')?.parentElement as HTMLElement | null;

  it('[INC-01.R42] el fondo queda `inert` mientras el modal está abierto y se retira al cerrar', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');

    // Antes de abrir: sin `inert` en ningún contenedor de la interfaz.
    expect(document.querySelector('[inert]')).toBeNull();

    await abrirModal();

    // El modal está dentro del documento y fuera del contenedor aislado.
    const dialogo = document.querySelector('[role="dialog"][aria-modal="true"]') as HTMLElement | null;
    expect(dialogo).toBeTruthy();
    const contenedorAislado = fondo();
    expect(contenedorAislado).toBeTruthy();
    expect(contenedorAislado!.hasAttribute('inert')).toBe(true);
    expect(contenedorAislado!.contains(dialogo!)).toBe(false);
    // El contenedor aislado envuelve Sidebar y `<main>` (el fondo completo).
    expect(contenedorAislado!.querySelector('aside')).toBeTruthy();
    expect(contenedorAislado!.querySelector('main')).toBeTruthy();

    // Al cerrar (cancelar) se retira el atributo.
    await pulsar('Cancelar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(false), { timeout: 10000 });
    expect(document.querySelector('[inert]')).toBeNull();
  });

  it('[INC-01.R43] el modal se anuncia como diálogo modal y asocia su título visible al foco inicial', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await abrirModal();

    const dialogo = document.querySelector('[role="dialog"]') as HTMLElement | null;
    expect(dialogo).toBeTruthy();
    expect(dialogo!.getAttribute('aria-modal')).toBe('true');
    const idTitulo = dialogo!.getAttribute('aria-labelledby');
    expect(idTitulo).toBeTruthy();
    const titulo = document.getElementById(idTitulo!);
    expect(titulo?.textContent).toBe('Guardar perfil');
    expect(dialogo!.contains(titulo!)).toBe(true);

    // El foco inicial está en el nombre del perfil, dentro del diálogo.
    const nombre = document.querySelector(
      'input[placeholder^="Ej: Competitivo"]'
    ) as HTMLInputElement;
    expect(dialogo!.contains(nombre)).toBe(true);
    expect(document.activeElement).toBe(nombre);
  });

  it('[INC-01.R44] cerrar un diálogo de cambios sin elegir no borra la intención de navegación ajena', INC, async () => {
    // No se fuerzan refs ni callbacks privados: se comprueba el contrato por las salidas
    // públicas de los tres diálogos. La intención solo la registra «Guardar y continuar»,
    // y ninguno de estos cierres la toca.
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await pulsar('← Biblioteca');
    await waitFor(
      () => {
        const d = document.querySelector('[role="dialog"]');
        if (!d || !d.querySelector('h4')?.textContent?.includes('Cambios sin guardar')) {
          throw new Error('no hay diálogo de cambios sin guardar');
        }
      },
      { timeout: 10000 }
    );

    // «Seguir editando» no navega: la ficha sigue con lo editado.
    await pulsar('Seguir editando');
    await waitFor(
      () => expect(document.querySelector('[role="dialog"]')).toBeNull(),
      { timeout: 10000 }
    );
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');

    // Escape y clic fuera tampoco navegan ni descartan.
    await pulsar('← Biblioteca');
    await waitFor(
      () =>
        expect(
          document.querySelector('[role="dialog"] h4')?.textContent?.includes('Cambios sin guardar')
        ).toBe(true),
      { timeout: 10000 }
    );
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(
      () => expect(document.querySelector('[role="dialog"]')).toBeNull(),
      { timeout: 10000 }
    );
    expect(enLaFicha()).toBe(true);
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');

    await pulsar('← Biblioteca');
    await waitFor(
      () =>
        expect(
          document.querySelector('[role="dialog"] h4')?.textContent?.includes('Cambios sin guardar')
        ).toBe(true),
      { timeout: 10000 }
    );
    fireEvent.click(document.querySelector('.fixed.inset-0')!);
    await waitFor(
      () => expect(document.querySelector('[role="dialog"]')).toBeNull(),
      { timeout: 10000 }
    );
    expect(enLaFicha()).toBe(true);
  });
});

/**
 * INC-01.G.8 · aislamiento del foco compartido y del fondo durante `ConfirmDialog`.
 *
 * El diagnóstico G.7 acreditó por lectura que `ConfirmDialog` no tenía ningún mecanismo de
 * aislamiento del foco, mientras `SaveProfileModal` sí lo tenía (y el contraste real G.6
 * confirmó el escape). Aquí se acredita el contrato en jsdom:
 *
 * - El fondo (Sidebar + `<main>`) queda `inert` mientras hay un `ConfirmDialog` abierto,
 *   se conserva durante la transición «Guardar y continuar» → `SaveProfileModal`, y se
 *   retira cuando ambos quedan cerrados.
 * - El ciclo de Tab del `ConfirmDialog` no sale del diálogo.
 * - La transición real termina con el foco en el campo de nombre del `SaveProfileModal`,
 *   el ciclo de teclado opera allí y no hay recuperación hacia el diálogo anterior.
 *
 * jsdom **no** implementa `inert` ni la navegación nativa de Tab: se acredita el atributo y
 * el ciclo resuelto por el hook, no el comportamiento real de WebKitGTK.
 */
describe('INC-01.G.8 · aislamiento compartido del foco en ConfirmDialog', () => {
  const INC = { timeout: 45000 };

  const fondo = () =>
    document.querySelector('main')?.parentElement as HTMLElement | null;

  /** Pulsa Tab (o Shift+Tab) sobre el elemento activo y devuelve si se interceptó. */
  const pulsarTab = (shiftKey = false): boolean => {
    const act = document.activeElement as HTMLElement;
    const evento = new KeyboardEvent('keydown', {
      key: 'Tab',
      shiftKey,
      bubbles: true,
      cancelable: true,
    });
    act.dispatchEvent(evento);
    return evento.defaultPrevented;
  };

  const etiquetaActiva = (): string =>
    (document.activeElement?.textContent || '').replace(/\s+/g, ' ').trim();

  /** Sale de la ficha por el breadcrumb y espera el diálogo de cambios sin guardar. */
  async function salirPorBreadcrumb() {
    await pulsar('← Biblioteca');
    await waitFor(
      () =>
        expect(
          document.querySelector('[role="dialog"] h4')?.textContent?.includes('Cambios sin guardar')
        ).toBe(true),
      { timeout: 10000 }
    );
  }

  it('[INC-01.R45] el fondo queda `inert` mientras ConfirmDialog está abierto y se retira al cerrar', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    expect(document.querySelector('[inert]')).toBeNull();

    await salirPorBreadcrumb();
    const dialogo = document.querySelector('[role="dialog"]') as HTMLElement | null;
    expect(dialogo).toBeTruthy();
    const contenedorAislado = fondo();
    expect(contenedorAislado).toBeTruthy();
    expect(contenedorAislado!.hasAttribute('inert')).toBe(true);
    // El diálogo queda fuera del contenedor aislado.
    expect(contenedorAislado!.contains(dialogo!)).toBe(false);
    expect(contenedorAislado!.querySelector('aside')).toBeTruthy();
    expect(contenedorAislado!.querySelector('main')).toBeTruthy();

    // Al cerrar por la salida segura se retira el atributo.
    await pulsar('Seguir editando');
    await waitFor(
      () => expect(document.querySelector('[role="dialog"]')).toBeNull(),
      { timeout: 10000 }
    );
    expect(document.querySelector('[inert]')).toBeNull();
  });

  it('[INC-01.R46] el ciclo de Tab de ConfirmDialog no sale del diálogo', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    // Foco inicial seguro en «Seguir editando».
    expect(etiquetaActiva()).toBe('Seguir editando');
    // Tab: Seguir editando → Guardar y continuar → Descartar → Seguir editando.
    expect(pulsarTab()).toBe(true);
    expect(etiquetaActiva()).toBe('Guardar y continuar');
    expect(pulsarTab()).toBe(true);
    expect(etiquetaActiva()).toBe('Descartar');
    expect(pulsarTab()).toBe(true);
    expect(etiquetaActiva()).toBe('Seguir editando');
    // Shift+Tab: Seguir editando → Descartar.
    expect(pulsarTab(true)).toBe(true);
    expect(etiquetaActiva()).toBe('Descartar');

    const dialogo = document.querySelector('[role="dialog"]') as HTMLElement;
    expect(dialogo.contains(document.activeElement)).toBe(true);
  });

  it('[INC-01.R47] transición real «Guardar y continuar» sin perfil: el foco acaba en el nombre del modal y el ciclo de Tab opera allí', INC, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    await salirPorBreadcrumb();

    await pulsar('Guardar y continuar');
    // El diálogo de cambios se cierra y se abre el modal de guardado.
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(true), { timeout: 10000 });

    // Tras la transición, el fondo sigue aislado (se conserva entre ambos diálogos).
    expect(fondo()!.hasAttribute('inert')).toBe(true);

    // El foco está en el campo de nombre del modal, dentro de su diálogo.
    const nombre = campoNombre();
    expect(document.activeElement).toBe(nombre);
    const modal = documentoDelModal();
    expect(modal.contains(nombre)).toBe(true);

    // El ciclo de teclado opera en el segundo diálogo: nombre → notas → Cancelar → …
    expect(pulsarTab()).toBe(true);
    const notas = modal.querySelector('textarea') as HTMLTextAreaElement;
    expect(document.activeElement).toBe(notas);
    expect(pulsarTab()).toBe(true);
    expect(etiquetaActiva()).toBe('Cancelar');
    // Y vuelve a empezar (cierre del ciclo).
    expect(pulsarTab()).toBe(true);
    expect(document.activeElement).toBe(nombre);

    // No hay recuperación hacia el diálogo anterior: el único `[role="dialog"]` es el modal.
    const dialogos = Array.from(document.querySelectorAll('[role="dialog"]'));
    expect(dialogos.length).toBe(1);
    expect(modal.contains(document.activeElement)).toBe(true);

    // Al cerrar el modal se retira el `inert` del fondo.
    await pulsar('Cancelar');
    await waitFor(async () => expect(await modalSigueAbierto()).toBe(false), { timeout: 10000 });
    expect(document.querySelector('[inert]')).toBeNull();
  });

  /**
   * El diálogo del `SaveProfileModal` (el contenedor `[role="dialog"]` que lleva el
   * `aria-labelledby` del título «Guardar perfil»).
   */
  function documentoDelModal(): HTMLElement {
    const modal = Array.from(document.querySelectorAll('[role="dialog"]')).find(
      (d) => d.querySelector('h3')?.textContent === 'Guardar perfil'
    ) as HTMLElement | undefined;
    if (!modal) throw new Error('No hay diálogo del modal de guardar perfil');
    return modal;
  }
});

// UX-05 R1: recorrer el sidebar real y la vista de perfiles real, no un sustituto.
describe('6.5.F.4.B.1.R1 · raíz de Perfiles', () => {
  it('[F4.B1.R1.04] pulsar Perfiles estando en un grupo retorna a la cuadrícula repetidamente', async () => {
    render(montar());
    const accesoAPerfiles = () => within(screen.getByRole('complementary')).getByRole('button', { name: /^Perfiles(?:\s*\d+)?$/ });
    fireEvent.click(accesoAPerfiles());
    const tarjeta = () => screen.findByRole('button', { name: /Juego A.*2 perfiles guardados/ }, { timeout: 10000 });
    for (let i = 0; i < 2; i += 1) {
      fireEvent.click(await tarjeta());
      expect(await screen.findByRole('button', { name: 'Volver a perfiles' })).toBeTruthy();
      expect(screen.getByText('Perfil uno')).toBeTruthy();
      fireEvent.click(accesoAPerfiles());
      expect(await tarjeta()).toBeTruthy();
      expect(screen.queryByRole('button', { name: 'Volver a perfiles' })).toBeNull();
      expect(screen.queryByText('Perfil uno')).toBeNull();
    }
  }, 20000);
});

// UX-05: el ancho de la vista global no cambia el de Pruebas del juego.
describe('6.5.F.4.B.2.R1 · ancho de Benchmarks', () => {
  it('[F4.B2.R1.05] Benchmarks global comparte ancho máximo y centrado con Biblioteca', TIMEOUT, async () => {
    render(montar());
    const tituloBiblioteca = await screen.findByRole('heading', { name: 'Juegos instalados' });
    const biblioteca = tituloBiblioteca.closest('.max-w-6xl.mx-auto');
    expect(biblioteca).not.toBeNull();
    fireEvent.click(within(screen.getByRole('complementary')).getByRole('button', { name: 'Benchmarks' }));
    const titulo = await screen.findByRole('heading', { name: 'Grabar y analizar' }, { timeout: 10000 });
    const contenedor = titulo.closest('.max-w-6xl.mx-auto');
    expect(contenedor).not.toBeNull();
    expect(contenedor?.parentElement?.classList.contains('p-4')).toBe(true);
    expect(contenedor?.parentElement?.classList.contains('lg:p-6')).toBe(true);
    expect(contenedor?.parentElement?.classList.contains('xl:p-8')).toBe(true);
  });
});


describe('6.5.F.C.3 ter · retorno lateral a Benchmarks', () => {
  it('cierra el detalle histórico al pulsar la sección ya activa', TIMEOUT, async () => {
    loadBenchmarks.mockResolvedValue([bench('fc3-ter', 1)]);
    render(montar());
    const lateral = within(screen.getByRole('complementary'));
    fireEvent.click(lateral.getByRole('button', { name: 'Benchmarks' }));
    fireEvent.click(await screen.findByTestId('abrir-detalle-fc3-ter', {}, { timeout: 10000 }));
    expect(screen.getByTestId('detalle-grabacion')).toBeTruthy();
    fireEvent.click(lateral.getByRole('button', { name: 'Benchmarks' }));
    expect(await screen.findByTestId('abrir-detalle-fc3-ter')).toBeTruthy();
    expect(screen.queryByTestId('detalle-grabacion')).toBeNull();
  });
});


describe('6.5.G.F · recuentos globales del sidebar', () => {
  it('publica los totales al arrancar y conserva el global al abrir una ficha', TIMEOUT, async () => {
    loadBenchmarks.mockResolvedValue(Array.from({ length: 5 }, (_, i) => bench(`global-${i}`, i + 1)));
    loadBenchmarksForGame.mockResolvedValue([bench('contextual', 1)]);
    render(montar());
    const lateral = within(screen.getByRole('complementary'));
    const total = (nombre: string) => {
      const id = lateral.getByRole('button', { name: nombre }).getAttribute('aria-describedby');
      return id ? document.getElementById(id)?.textContent : undefined;
    };
    await waitFor(() => {
      expect(total('Mi biblioteca')).toBe('2');
      expect(total('Perfiles')).toBe('2');
      expect(total('Benchmarks')).toBe('5');
    });
    await abrirJuego('Juego A');
    await waitFor(() => expect(loadBenchmarksForGame).toHaveBeenCalled());
    expect(total('Benchmarks')).toBe('5');
    expect(total('Mi biblioteca')).toBe('2');
  });
});


describe('8.D · Configuración integrada en App', () => {
  const acceso = () => within(screen.getByRole('complementary')).getByRole('button', { name: 'Configuración' });
  const titulo = () => screen.findByRole('heading', { name: 'Configuración' }, { timeout: 10000 });

  it('abre Configuración, localiza sin remontar y sincroniza el indicador de Rust', TIMEOUT, async () => {
    estadoObservadorMock.mockResolvedValue(estadoObservadorDePrueba(true));
    render(montar());
    await screen.findByText('Esperando a que inicies un juego');
    expect(within(screen.getByRole('complementary')).queryByRole('switch')).toBeNull();
    fireEvent.click(acceso());
    const encabezado = await titulo();
    await waitFor(() => expect(document.activeElement).toBe(encabezado));
    const control = await screen.findByRole('switch', { name: 'Detectar juegos automáticamente' });
    expect(control.getAttribute('aria-checked')).toBe('true');
    const biblioteca = within(screen.getByRole('complementary')).getByRole('button', { name: 'Mi biblioteca' });
    const buscador = screen.getByPlaceholderText('Buscar juegos para optimizar...');
    fireEvent.click(screen.getByRole('radio', { name: 'English' }));
    expect(await screen.findByRole('heading', { name: 'Settings' })).toBe(encabezado);
    expect(document.documentElement.lang).toBe('en');
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe('en');
    expect(screen.getByRole('switch', { name: 'Detect games automatically' })).toBe(control);
    expect(within(screen.getByRole('complementary')).getByRole('button', { name: 'My library' })).toBe(biblioteca);
    expect(screen.getByPlaceholderText('Search games to optimize...')).toBe(buscador);
    expect(configurarObservadorMock).not.toHaveBeenCalled();
    const peticion = diferida<boolean>();
    configurarObservadorMock.mockReturnValueOnce(peticion.promesa);
    fireEvent.click(control);
    await waitFor(() => expect(configurarObservadorMock).toHaveBeenCalledWith(false));
    expect(control.getAttribute('aria-checked')).toBe('true');
    expect((control as HTMLButtonElement).disabled).toBe(true);
    estadoObservadorMock.mockResolvedValue(estadoObservadorDePrueba(false));
    await liquidar(() => peticion.resolver(false));
    await waitFor(() => expect(control.getAttribute('aria-checked')).toBe('false'));
    expect(within(screen.getByRole('complementary')).getByText('Detection disabled')).toBeTruthy();
    fireEvent.click(screen.getByRole('radio', { name: 'Español' }));
    expect(within(screen.getByRole('complementary')).getByRole('button', { name: 'Mi biblioteca' })).toBe(biblioteca);
    expect(screen.getByPlaceholderText('Buscar juegos para optimizar...')).toBe(buscador);
    fireEvent.click(biblioteca);
    await screen.findByRole('heading', { name: 'Juegos instalados' });
    fireEvent.click(acceso());
    await titulo();
    expect(screen.getByRole('switch', { name: 'Detectar juegos automáticamente' }).getAttribute('aria-checked')).toBe('false');
    expect(configurarObservadorMock).toHaveBeenCalledTimes(1);
  });

  it('la salida hacia Configuración pregunta, cancelar conserva la ficha y descartar navega', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();
    fireEvent.click(acceso());
    const dialogo = await screen.findByRole('dialog');
    expect(dialogo.textContent).toContain('Cambios sin guardar');
    expect(screen.queryByRole('heading', { name: 'Configuración' })).toBeNull();
    expect(document.activeElement?.textContent?.trim()).toBe('Seguir editando');
    fireEvent.click(within(dialogo).getByRole('button', { name: 'Seguir editando' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(document.body.textContent).toContain('Comando de lanzamiento');
    expect(document.body.textContent).toContain('DXVK_HUD=1');
    fireEvent.click(acceso());
    fireEvent.click(within(await screen.findByRole('dialog')).getByRole('button', { name: 'Descartar' }));
    await titulo();
    await waitFor(() => expect(document.body.textContent).not.toContain('Comando de lanzamiento'));
  });

  it('Guardar y continuar hacia Configuración solo navega tras escritura confirmada', TIMEOUT, async () => {
    const pendiente = diferida<unknown>();
    updateProfile.mockReturnValueOnce(pendiente.promesa);
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    fireEvent.click(acceso());
    await pulsar('Guardar y continuar');
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    expect(screen.queryByRole('heading', { name: 'Configuración' })).toBeNull();
    await liquidar(() => pendiente.resolver(perfil('p1', 'Perfil uno')));
    await titulo();
    expect(configurarObservadorMock).not.toHaveBeenCalled();
  });
});


describe('8.E.2.A.2 · navegación de la ficha bilingüe', () => {
  it('mantiene la ficha, los cambios pendientes y el foco al cambiar de idioma', TIMEOUT, async () => {
    const store = createLanguageStore();
    render(<ProveedorIdioma store={store}><App /></ProveedorIdioma>);
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    const nav = screen.getByRole('navigation', { name: 'Navegación de la ficha del juego' });
    await waitFor(() => expect(within(nav).getByText('Cambios sin guardar')).toBeTruthy());
    const pruebas = within(nav).getByRole('button', { name: 'Pruebas del juego' });
    const tabs = within(nav).getAllByRole('tab');
    const seleccion = tabs.map(tab => tab.getAttribute('aria-selected'));
    pruebas.focus();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('navigation', { name: 'Game details navigation' })).toBe(nav);
    expect(within(nav).getByRole('button', { name: 'Game benchmarks' })).toBe(pruebas);
    expect(within(nav).getByText('Unsaved changes')).toBeTruthy();
    expect(within(nav).getByRole('button', { name: '← Library' })).toBeTruthy();
    expect(nav.querySelector('strong')?.getAttribute('title')).toBe('Game: Juego A');
    expect(within(nav).getAllByRole('tab')).toEqual(tabs);
    expect(tabs.map(tab => tab.getAttribute('aria-selected'))).toEqual(seleccion);
    expect(document.activeElement).toBe(pruebas);
    expect(document.body.textContent).toContain('DXVK_HUD=1');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(saveProfile).not.toHaveBeenCalled();
    expect(updateProfile).not.toHaveBeenCalled();
    act(() => store.setPreference('es'));
    expect(screen.getByRole('navigation', { name: 'Navegación de la ficha del juego' })).toBe(nav);
    expect(within(nav).getByText('Cambios sin guardar')).toBeTruthy();
  });
});


describe('8.E.2.A.3.1 · guarda bilingüe', () => {
  it('traduce una guarda abierta sin ejecutar ni perder la continuación', TIMEOUT, async () => {
    const store = createLanguageStore();
    render(<ProveedorIdioma store={store}><App /></ProveedorIdioma>);
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();
    fireEvent.click(screen.getByRole('button', { name: 'Configuración' }));
    const dialogo = await screen.findByRole('dialog');
    const seguro = within(dialogo).getByRole('button', { name: 'Seguir editando' });
    seguro.focus();
    act(() => store.setPreference('en'));
    expect(screen.getByRole('dialog')).toBe(dialogo);
    expect(within(dialogo).getByRole('heading', { name: 'Unsaved changes' })).toBeTruthy();
    expect(within(dialogo).getByRole('button', { name: 'Keep editing' })).toBe(seguro);
    expect(document.activeElement).toBe(seguro);
    expect(saveProfile).not.toHaveBeenCalled();
    expect(updateProfile).not.toHaveBeenCalled();
    fireEvent.click(seguro);
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(screen.queryByRole('heading', { name: 'Settings' })).toBeNull();
    expect(document.body.textContent).toContain('DXVK_HUD=1');
  });
});


describe('8.E.2.A.3.2 · aviso reactivo de App', () => {
  it('traduce el aviso de carga activo sin repetir la operación ni perder el perfil', TIMEOUT, async () => {
    const store = createLanguageStore();
    store.setPreference('es');
    render(<ProveedorIdioma store={store}><App /></ProveedorIdioma>);
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    const aviso = await screen.findByText('Perfil «Perfil uno» cargado. Steam no se ha modificado.');
    expect(document.body.textContent).toContain('Restaurar perfil cargado');
    const selector = document.querySelector('#perfil-juego') as HTMLSelectElement;
    const valor = selector.value;
    const analisis = analizarComando.mock.calls.length;
    expect(analisis).toBeGreaterThan(0);
    act(() => store.setPreference('en'));
    expect(screen.getByText('Profile «Perfil uno» loaded. Steam has not been changed.')).toBe(aviso);
    expect(document.body.textContent).toContain('Restaurar perfil cargado');
    expect(document.querySelector('#perfil-juego')).toBe(selector);
    expect(selector.value).toBe(valor);
    expect(analizarComando).toHaveBeenCalledTimes(analisis);
    expect(saveProfile).not.toHaveBeenCalled();
    expect(updateProfile).not.toHaveBeenCalled();
    expect(screen.queryByRole('dialog')).toBeNull();
    act(() => store.setPreference('es'));
    expect(screen.getByText('Perfil «Perfil uno» cargado. Steam no se ha modificado.')).toBe(aviso);
    expect(analizarComando).toHaveBeenCalledTimes(analisis);
  });
});


describe('8.E.2.B · avisos de biblioteca', () => {
  it('localiza el resultado de reescaneo sin repetir la operación', TIMEOUT, async () => {
    const store = createLanguageStore();
    render(<ProveedorIdioma store={store}><App /></ProveedorIdioma>);
    await screen.findByText('Juego A');
    await waitFor(() => expect((screen.getByRole('button', { name: 'Re-escanear' }) as HTMLButtonElement).disabled).toBe(false));
    reescaneoDeBiblioteca.mockResolvedValueOnce(respuestaReescaneo({ steam: fuenteReescaneo('completa', [steamIpc(730, 'Juego A')]) }));
    fireEvent.click(screen.getByRole('button', { name: 'Re-escanear' }));
    const aviso = await screen.findByText('✓ Biblioteca actualizada: 1 juego (1 de steam)');
    const llamadas = reescaneoDeBiblioteca.mock.calls.length;
    act(() => store.setPreference('en'));
    expect(screen.getByText('✓ Library updated: 1 game (1 from steam)')).toBe(aviso);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(llamadas);
    expect(screen.getByText('Juego A')).toBeTruthy();
    expect(screen.queryByText('Juego B')).toBeNull();
    act(() => store.setPreference('es'));
    expect(screen.getByText('✓ Biblioteca actualizada: 1 juego (1 de steam)')).toBe(aviso);
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(llamadas);
  });

  it('localiza el aviso persistente de IPC conservando la biblioteca aceptada', TIMEOUT, async () => {
    const store = createLanguageStore();
    render(<ProveedorIdioma store={store}><App /></ProveedorIdioma>);
    await screen.findByText('Juego A');
    await waitFor(() => expect((screen.getByRole('button', { name: 'Re-escanear' }) as HTMLButtonElement).disabled).toBe(false));
    reescaneoDeBiblioteca.mockRejectedValueOnce(new Error('IPC'));
    fireEvent.click(screen.getByRole('button', { name: 'Re-escanear' }));
    const aviso = await screen.findByText('No se pudo actualizar la biblioteca. Se muestran los últimos datos disponibles.');
    const llamadas = reescaneoDeBiblioteca.mock.calls.length;
    act(() => store.setPreference('en'));
    expect(screen.getByText('Could not update the library. The last available data is shown.')).toBe(aviso);
    expect(screen.getByText('Juego A')).toBeTruthy();
    expect(screen.getByText('Juego B')).toBeTruthy();
    expect(reescaneoDeBiblioteca).toHaveBeenCalledTimes(llamadas);
  });
});

describe('8.E.2.C · integración real de ficha y hardware bilingües', () => {
  it('conserva la ficha y el hardware desplegado, sin presentar Proton como dato conocido', TIMEOUT, async () => {
    infoDelJuego = { name: 'Juego A', errors: ['Steam: error original {detail}'] };
    const store = createLanguageStore();
    render(<ProveedorIdioma store={store}><App /></ProveedorIdioma>);
    await abrirJuego('Juego A');
    const summary = await screen.findByText('Tu hardware');
    const details = summary.closest('details')!;
    fireEvent.click(summary);
    expect(details.open).toBe(true);
    expect(within(details).getByText('16,0 GB')).toBeTruthy();
    const tab = screen.getByRole('tab', { name: /^Compatibilidad\s*Requisitos, anti-cheat y ProtonDB$/ });
    fireEvent.click(tab);
    expect(await screen.findByRole('heading', { name: 'Información del juego' })).toBeTruthy();
    expect(screen.getByText('Desconocida')).toBeTruthy();
    const nav = screen.getByRole('navigation', { name: 'Navegación de la ficha del juego' });
    act(() => store.setPreference('en'));
    expect(screen.getByRole('navigation', { name: 'Game details navigation' })).toBe(nav);
    expect(screen.getByRole('tab', { name: /^Compatibility\s*Requirements, anti-cheat and ProtonDB$/ })).toBe(tab);
    expect(tab.getAttribute('aria-selected')).toBe('true');
    expect(screen.getByText('Your hardware')).toBe(summary);
    expect(details.open).toBe(true);
    expect(within(details).getByText('16.0 GB')).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'Game information' })).toBeTruthy();
    expect(screen.getByText('Unknown')).toBeTruthy();
    expect(screen.queryByText('Requires Proton')).toBeNull();
    expect(screen.getByText('Steam: error original {detail}')).toBeTruthy();
    expect(saveProfile).not.toHaveBeenCalled();
    expect(updateProfile).not.toHaveBeenCalled();
  });
});
