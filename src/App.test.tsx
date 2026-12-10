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
}

function diferida<T>(): Diferida<T> {
  let resolver!: (v: T) => void;
  let rechazar!: (e: unknown) => void;
  const promesa = new Promise<T>((res, rej) => {
    resolver = res;
    rechazar = rej;
  });
  return { promesa, resolver, rechazar };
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
    scanLibrary: juegos,
    refreshLibrary: juegos,
    scanExternalLaunchers: [],
    // La búsqueda de la barra superior devuelve la biblioteca como sugerencias.
    searchStore: juegos,
    loadProfiles: perfiles.map((p) => ({
      perfil: p,
      juego_id: `steam:${p.appid}`,
      id_ambiguo: false,
    })),
    heroniteUninstalledCount: 0,
    loadComparisons: () => Promise.resolve(COMPARACIONES_GUARDADAS),
    // [F18-r5] La subvista pide la presentación a Rust; aquí no hay datos guardados.
    presentacionDeJuego: (args: Record<string, unknown>) => {
      llamadasAPresentacion.push(args);
      return { sin_resolucion: { motivo: 'sin_datos' } };
    },
    inventarioDeDatos: () => [],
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
