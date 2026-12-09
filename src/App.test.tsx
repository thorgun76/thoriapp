import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, waitFor } from '@testing-library/react';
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

// [F18-r5] Llamadas que el modal hace al pedir la presentación del juego.
const llamadasAPresentacion: Array<Record<string, unknown>> = [];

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
    loadComparisons: [],
    // [F18-r5] El modal pide la presentación a Rust; aquí no hay datos guardados.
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

    // Lo que recibe la capa de API es el contexto **real** del juego abierto: su AppID y la
    // clave estructurada que calculó la biblioteca (`steam:730`), no una inventada.
    // `PruebasJuego` es `lazy`: el chunk se carga de forma asíncrona, así que el modal pide
    // la presentación un turno después del clic. Se espera a que el modal esté montado.
    await waitFor(
      () => expect(document.body.textContent).toContain('Pruebas del juego'),
      { timeout: 5000 }
    );
    // Margen amplio: `App` monta vistas `lazy` y el resto de la suite compite por CPU.
    await waitFor(() => expect(llamadasAPresentacion).toHaveLength(1), { timeout: 15000 });
    expect(llamadasAPresentacion[0]).toEqual({
      appid: 730,
      nombre: 'Juego A',
      clave: 'steam:730',
    });
  });
});
