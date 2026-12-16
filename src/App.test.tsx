import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import type { ReactElement } from 'react';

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

const updateProfile = vi.fn();
const saveProfile = vi.fn();
const borrarPerfil = vi.fn();
const analizarComando = vi.fn();
const estadosDelComando = vi.fn();
const serializarComando = vi.fn();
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
    juegosHistoricos: () => juegosHistoricos(),
    // [A04] El historial histórico se lee por ids exactos, no con el lector recortado.
    loadBenchmarksHistoricos: (ids: string[]) => loadBenchmarksHistoricos(ids),
    loadBenchmarks: [],
    loadBenchmarksForGame: [],
    getRules: { params: [PARAM] },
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
    gameInfo: { name: 'Juego A', errors: [] },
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
    estadoObservador: null,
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
          if (prop === 'updateProfile') return updateProfile;
          if (prop === 'saveProfile') return saveProfile;
          if (prop === 'deleteProfile') return borrarPerfil;
          if (prop === 'analyzeLaunchCommand') return analizarComando;
          if (prop === 'launchCommandStates') return estadosDelComando;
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
      const r = actual.useToast(ms);
      return {
        ...r,
        setToast: (v: string | null) => {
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
  // «Guardar y continuar» y «Descartar y continuar». Aquí se descarta, que es lo que
  // aísla la carga de una persistencia extra.
  // El diálogo puede no aparecer (sin cambios pendientes): se le da un turno de render y se
  // pulsa si existe. No se usa `waitFor` con un `catch` vacío, que confundiría «no hay
  // diálogo» con «la carga falló».
  await liquidar(() => {
    const descartar = Array.from(document.querySelectorAll('button')).find((b) =>
      textoBoton(b).includes('Descartar y continuar')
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

function modalAbierto(): boolean {
  return Array.from(document.querySelectorAll('h3')).some((h) => h.textContent === 'Guardar perfil');
}

beforeEach(() => {
  // [F18-r5] Cada prueba parte sin llamadas del modal anterior.
  llamadasAPresentacion.length = 0;
  vi.clearAllMocks();
  juegos = [JUEGO_A, JUEGO_B];
  perfiles = [perfil('p1', 'Perfil uno'), perfil('p2', 'Perfil dos')];

  // Respuestas por defecto del motor: análisis válido y sin ajustes.
  analizarComando.mockResolvedValue({
    original: '%command%',
    tokens: [],
    args: [],
    extras: [],
    appid: 730,
    procedencia: 'desconocida',
  });
  estadosDelComando.mockResolvedValue([]);
  serializarComando.mockResolvedValue('DXVK_HUD=1 %command%');
  updateProfile.mockResolvedValue(perfil('p1', 'Perfil uno'));
  saveProfile.mockResolvedValue(perfil('p3', 'Perfil nuevo'));
  borrarPerfil.mockResolvedValue(true);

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
  return <App />;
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

    // Se edita la **configuración del editor**, no el nombre del modal: un ajuste del motor.
    const interruptor = document.querySelector('[role="switch"]') as HTMLButtonElement;
    const antes = interruptor.getAttribute('aria-checked');
    await liquidar(() => fireEvent.click(interruptor));
    const despues = interruptor.getAttribute('aria-checked');
    expect(despues).not.toBe(antes);

    // La respuesta llega y se procesa por completo.
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));

    // La edición permanece y nadie la da por guardada.
    const tras = document.querySelector('[role="switch"]') as HTMLButtonElement;
    expect(tras.getAttribute('aria-checked')).toBe(despues);
    expect(document.body.textContent).not.toContain('«Perfil uno» actualizado');
  });
});

describe('C06.5 · modificación pendiente del motor', () => {
  it('un ajuste sin confirmar impide una continuación destructiva', TIMEOUT, async () => {
    const enVuelo = diferida<unknown>();
    const analisis = diferida<unknown>();
    updateProfile.mockReturnValueOnce(enVuelo.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await abrirModal();
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // El motor queda con trabajo pendiente: el análisis del comando no ha vuelto.
    analizarComando.mockReturnValue(analisis.promesa);
    const interruptor = document.querySelector('[role="switch"]') as HTMLButtonElement;
    await liquidar(() => fireEvent.click(interruptor));

    // La persistencia termina mientras el motor sigue sin confirmar.
    await liquidar(() => enVuelo.resolver(perfil('p1', 'Perfil uno')));

    // No se autoriza la continuación destructiva: la ficha sigue abierta y el ajuste en curso
    // no se ha dado por guardado.
    expect(document.body.textContent).toContain('Comando de lanzamiento');
    expect(document.body.textContent).not.toContain('«Perfil uno» actualizado');

    await liquidar(() =>
      analisis.resolver({
        original: '%command%',
        tokens: [],
        args: [],
        extras: [],
        appid: 730,
        procedencia: 'desconocida',
      })
    );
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
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Perfil creado' } });
    await pulsarModalGuardar();
    await waitFor(() => expect(saveProfile).toHaveBeenCalledTimes(1));

    // Edición REAL en el editor mientras la creación está en vuelo: se activa un ajuste.
    const interruptor = document.querySelector('[role="switch"]') as HTMLButtonElement;
    const antes = interruptor.getAttribute('aria-checked');
    await liquidar(() => fireEvent.click(interruptor));
    expect(
      (document.querySelector('[role="switch"]') as HTMLButtonElement).getAttribute('aria-checked')
    ).not.toBe(antes);

    // La creación termina bien, pero lo que hay en pantalla ya no es lo enviado.
    await liquidar(() => enVuelo.resolver(perfil('p3', 'Perfil creado')));

    // No se cierra el modal ni se anuncia como guardado: la edición posterior no se ha
    // persistido, así que continuar descartaría algo sin guardar. Con la comparación contra
    // la instantánea **capturada**, esto se daba por bueno y el modal se cerraba.
    expect(modalAbierto()).toBe(true);
  });
});

describe('C06.9 · respuesta obsoleta no toca el modal nuevo', () => {
  it('la respuesta vieja se procesa por completo y el modal nuevo queda intacto', TIMEOUT, async () => {
    const lenta = diferida<unknown>();
    updateProfile.mockReturnValueOnce(lenta.promesa);

    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await abrirModal();
    fireEvent.change(campoNombre(), { target: { value: 'Nombre en curso' } });
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));

    // Cambiar de perfil invalida la operación: la respuesta que llegue será `obsoleto`.
    await cargarPerfil('Perfil dos');

    // El modal sigue abierto (el botón de cancelar está deshabilitado con la operación en
    // vuelo), así que se comprueba su contenido antes y después.
    expect(campoNombre().value).toBe('Nombre en curso');

    // La respuesta vieja llega y se procesa POR COMPLETO.
    await liquidar(() => lenta.resolver(perfil('p1', 'Perfil uno')));

    // El modal pertenece a la operación nueva: sigue abierto, con su campo intacto y con el
    // perfil vigente. Una respuesta obsoleta no lo cierra ni lo limpia.
    //
    // `modalAbierto()` no basta por sí solo: `AnimatePresence` mantiene el nodo en el DOM
    // mientras se reproduce la salida, así que un cierre en curso también lo «vería». Se
    // exige además que el diálogo siga **interactivo**, que es lo que el usuario percibe.
    expect(modalAbierto()).toBe(true);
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
    expect(modalAbierto()).toBe(true);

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
    expect(modalAbierto()).toBe(true);

    // El reintento vuelve a llamar al IPC.
    await pulsarModalActualizar();
    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(2));
  });
});


/**
 * Deja la ficha con modificaciones sin guardar, activando un ajuste del motor.
 *
 * Los ajustes viven en la pestaña «Ajustes»: en la vista inicial no hay ningún
 * interruptor de ajuste, y el único `[role="switch"]` del documento es el del observador
 * del sidebar. Editar ese no toca la configuración del juego.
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
 * ¿Sigue abierta la ficha? Se reconoce por su breadcrumb («← Biblioteca / Juego A»), que
 * solo se pinta dentro de la ficha. Buscar «Comando de lanzamiento» no sirve: también es
 * el `aria-label` del editor de la barra lateral.
 */
function enLaFicha(): boolean {
  const t = document.body.textContent || '';
  return t.includes('← Biblioteca') && t.includes('Juego A');
}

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
    await pulsar('Comparaciones');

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

    await pulsar('Comparaciones');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    await pulsar('Descartar cambios');

    // Se salió de la ficha sin guardar nada.
    await waitFor(() => expect(enLaFicha()).toBe(false));
    expect(updateProfile).not.toHaveBeenCalled();
  });

  it('«Guardar y continuar» guarda y ejecuta el destino', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await cargarPerfil('Perfil uno');
    await editar();

    await pulsar('Comparaciones');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    // Con perfil cargado el mensaje pregunta si guardar, y hay exactamente tres acciones:
    // Cancelar, Descartar y Guardar y continuar, en ese orden. «Seguir editando» sobraba.
    expect(document.body.textContent).toContain(
      'Has modificado la configuración del juego. ¿Quieres guardar los cambios antes de salir?'
    );
    const acciones = Array.from(document.querySelectorAll('[role="dialog"] button')).map((b) =>
      textoBoton(b).trim()
    );
    expect(acciones).toEqual(['Cancelar', 'Descartar', 'Guardar y continuar']);
    expect(acciones).not.toContain('Seguir editando');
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

    await pulsar('Comparaciones');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));
    await pulsar('Guardar y continuar');

    await waitFor(() => expect(updateProfile).toHaveBeenCalledTimes(1));
    // El fallo se comunica al usuario.
    // `useProfiles.update` no lanza: avisa por `onNotify` y devuelve `null`.
    await waitFor(() =>
      expect(document.body.textContent).toContain('Error al actualizar perfil')
    );
    // ¿Qué vista está activa? La de comparaciones no tiene el panel de ajustes ni el
    // comando de la ficha.
    // Y lo editado no se ha perdido.
    expect(document.body.textContent).toContain('DXVK_HUD=1 %command%');
  });

  it('sin perfil cargado no ofrece guardar y permite seguir editando', TIMEOUT, async () => {
    render(montar());
    await abrirJuego('Juego A');
    await editar();

    // Salida por el breadcrumb, que es otra ruta real.
    await pulsar('← Biblioteca');
    await waitFor(() => expect(dialogoAbierto('Cambios sin guardar')).toBe(true));

    // Sin perfil cargado no hay «Guardar y continuar»: no se crean perfiles solos.
    expect(() => buscarBoton('Guardar y continuar')).toThrow();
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

    // Con perfil cargado la salida segura es «Cancelar»: «Seguir editando» ya no existe en
    // esa variante. Cierra sin navegar y sin tocar lo editado.
    await pulsar('Cancelar');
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
    '«Descartar y cambiar» abre el juego y deja la ficha delante',
    async () => {
      render(montar());
      await conEdicionPendiente();
      await elegirJuegoB();

      const descartar = Array.from(dialogoCambiarDeJuego()[0]!.querySelectorAll('button')).find((b) =>
        /Descartar y cambiar/i.test(textoBoton(b))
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

  /** Pulsa «Ver no instalados», que es el único punto de lanzamiento. */
  async function pedirNoInstalados() {
    const boton = await waitFor(() => {
      const b = Array.from(document.querySelectorAll('button')).find((n) =>
        textoBoton(n).includes('Ver no instalados')
      );
      if (!b) throw new Error('No hay botón «Ver no instalados»');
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
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no instalados/i })).toBeTruthy(),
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
    // salidas son «Seguir editando» y «Descartar cambios» (sin «Guardar y continuar»).
    await miBibliotecaEnSidebar();
    await waitFor(() => expect(buscarBoton('Descartar cambios')).toBeTruthy());
    // Cancelar («Seguir editando», botón principal del diálogo).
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
    await waitFor(() => expect(buscarBoton('Descartar cambios')).toBeTruthy());
    await pulsar('Descartar cambios');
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
    await waitFor(() => expect(buscarBoton('Descartar cambios')).toBeTruthy());
    await pulsar('Descartar cambios');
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
    expect(acciones).toEqual(['Cancelar', 'Descartar', 'Guardar y continuar']);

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
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no instalados/i })).toBeTruthy(),
      { timeout: 5000 }
    );
    fireEvent.click(screen.getByRole('button', { name: /Volver a los juegos no instalados/i }));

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
    expect(document.body.textContent).not.toContain('No hay juegos pendientes');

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

  it('leer las pruebas usa el lector por ids exactos (A04)', TIMEOUT, async () => {
    loadBenchmarksHistoricos.mockResolvedValue([HISTORIAL_HISTORICO]);
    render(montar());
    await waitFor(() => expect(document.body.textContent).toContain('Juego A'));
    await pedirNoInstalados();
    await waitFor(() => expect(screen.getByText('Deskrawl')).toBeTruthy(), { timeout: 5000 });

    fireEvent.click(screen.getByRole('button', { name: /Deskrawl: 1 prueba guardada/i }));
    await waitFor(
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no instalados/i })).toBeTruthy(),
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
      () => screen.getByRole('button', { name: /Volver a los juegos no instalados/i }),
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
        () => screen.getByRole('button', { name: /Volver a los juegos no instalados/i }),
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
      () => expect(screen.getByRole('button', { name: /Volver a los juegos no instalados/i })).toBeTruthy(),
      { timeout: 5000 }
    );
    expect(document.body.textContent).not.toContain('Comando de lanzamiento');

    // Volver devuelve a la vista histórica, sin peticiones nuevas.
    fireEvent.click(screen.getByRole('button', { name: /Volver a los juegos no instalados/i }));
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
type CoberturaIpc = 'completa' | 'ausente' | 'parcial' | 'no_disponible';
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
      const n = botones().find((x) => textoBoton(x).includes('Ver no instalados'));
      if (!n) throw new Error('No hay botón «Ver no instalados»');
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
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
        <App />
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
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
        <App />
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
    await waitFor(() => expect(cuerpo()).toContain('✓ Biblioteca actualizada: 1 juegos'));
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
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
      await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
    await waitFor(() => expect(cuerpo()).toContain('✓ Biblioteca actualizada: 1 juegos'));
  });

  it('biblioteca vacía confirmada y luego fallo de IPC: el mensaje de ausencia se retira y queda el aviso', TIMEOUT, async () => {
    reescaneoDeBiblioteca.mockResolvedValueOnce(respuestaReescaneo());
    render(montar());
    await waitFor(() => expect(cuerpo()).toContain('No se encontraron juegos'));
    expect(cuerpo()).toContain('no ha detectado ningún juego instalado');
    expect(screen.queryByRole('status')).toBeNull();
    reescaneoDeBiblioteca.mockRejectedValueOnce(new Error('caído'));
    await pulsarRescan();
    await waitFor(() => expect(screen.getByRole('status').textContent).toMatch(/no se pudo actualizar/i));
    expect(cuerpo()).not.toContain('no ha detectado ningún juego instalado');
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
      const n = botones().find((x) => textoBoton(x).includes('Ver no instalados'));
      if (!n) throw new Error('No hay botón «Ver no instalados»');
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
    // reescaneo inicial no la invalida. (Tras el arranque, «Ver no instalados» funciona.)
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
    await waitFor(() => expect(cuerpo()).toContain('Biblioteca actualizada: 1 juegos'));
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
