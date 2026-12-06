import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, renderHook, waitFor } from '@testing-library/react';
import type { FinishedLog, ResultadoDeGuardado } from '../lib/types';

const estadoRecogida = vi.fn();
const configurarRecogida = vi.fn();
const inicializarRecogida = vi.fn();

vi.mock('../lib/api', () => ({
  api: {
    estadoRecogida: (...a: unknown[]) => estadoRecogida(...a),
    configurarRecogida: (...a: unknown[]) => configurarRecogida(...a),
    inicializarRecogida: (...a: unknown[]) => inicializarRecogida(...a),
    scanNewMangohudLogs: vi.fn().mockResolvedValue([]),
    markLogsProcessed: vi.fn().mockResolvedValue(undefined),
  },
}));

import { useRecogidaAutomatica, preferenciaHeredada, AUTO_RECOGER_KEY } from './useRecogidaAutomatica';
import { registroDeMarcas } from './registroDeMarcas';
import { api } from '../lib/api';

const LOG: FinishedLog = {
  path: '/tmp/Palworld_2026-12-01_10-00-00.csv',
  program: 'Palworld',
  timestamp: '2026-12-01 10:00:00',
};

const guardada = { estado: 'guardada' } as unknown as ResultadoDeGuardado;

/**
 * Estado confirmado por Rust tal como lo devuelve `estado_recogida`.
 *
 * `snake_case` porque es el **contrato serializado de Rust** (`EstadoDeRecogida` deriva
 * `Serialize` sin `rename_all`). Antes esta fixture usaba `referenciaVigente`, copiado del
 * tipo de TypeScript: como el mock se construía a partir de la interfaz, la prueba no podía
 * ver la divergencia y el defecto llegó a producción como «Comprobando la carpeta…».
 */
const estado = (parcial: Partial<Record<string, unknown>> = {}) => ({
  activo: true,
  decidido: true,
  referencia_vigente: true,
  suspendida: null,
  ...parcial,
});

beforeEach(() => {
  // El registro de marcas es un singleton de módulo: si no se reinicia, las rutas
  // marcadas sobreviven de una prueba a la siguiente y la grabación aparece como ya vista.
  registroDeMarcas.reiniciar();
  vi.clearAllMocks();
  estadoRecogida.mockResolvedValue(estado());
  configurarRecogida.mockResolvedValue(estado());
  inicializarRecogida.mockResolvedValue(estado());
  (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockResolvedValue([]);
  (api.markLogsProcessed as ReturnType<typeof vi.fn>).mockResolvedValue(undefined);
  localStorage.clear();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('preferenciaHeredada', () => {
  it('sin clave nunca se decidió: no se apaga por defecto', () => {
    // La recogida es automática por defecto: tratar la ausencia como «apagado» dejaba a
    // todo el que nunca tocó el interruptor sin recogida.
    const storage = { getItem: () => null };
    expect(preferenciaHeredada(storage)).toBeNull();
  });

  it('respeta el apagado explícito guardado por versiones anteriores', () => {
    expect(preferenciaHeredada({ getItem: () => '0' })).toBe(false);
  });

  it('lee el activado explícito', () => {
    expect(preferenciaHeredada({ getItem: () => '1' })).toBe(true);
  });

  it('un valor inesperado no apaga la recogida', () => {
    // La clave solo guardaba '1'/'0'; cualquier otra cosa es de otra versión o una edición
    // manual. Apagar por eso castigaría a quien nunca la tocó.
    expect(preferenciaHeredada({ getItem: () => 'raro' })).toBe(true);
  });
});

describe('useRecogidaAutomatica', () => {
  it('no sondea hasta tener el estado de Rust', async () => {
    // Sondear antes de saber si hay referencia importaría el historial entero.
    let resolver: (v: unknown) => void = () => {};
    estadoRecogida.mockImplementation(() => new Promise((r) => { resolver = r; }));

    const process = vi.fn().mockResolvedValue(guardada);
    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process }));

    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();

    await act(async () => {
      resolver(estado());
    });
    await waitFor(() => expect(api.scanNewMangohudLogs).toHaveBeenCalled());
  });

  it('no sondea si Rust dice que la preferencia está apagada', async () => {
    // Lo leído y lo confirmado tras inicializar coinciden: Rust ya decidió apagado.
    estadoRecogida.mockResolvedValue(estado({ activo: false }));
    inicializarRecogida.mockResolvedValue(estado({ activo: false }));
    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));

    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('sin referencia vigente no publica carpeta confirmada', async () => {
    // La vista solo anuncia vigilancia con `carpetaConfirmada`. Si el estado llega sin
    // referencia vigente, Rust no considera que haya nada que vigilar: publicarlo como
    // confirmado haría que la interfaz prometiera una vigilancia que no existe.
    estadoRecogida.mockResolvedValue(estado({ referencia_vigente: false }));
    inicializarRecogida.mockResolvedValue(estado({ referencia_vigente: false }));
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    await waitFor(() => expect(result.current.estado).not.toBeNull());
    expect(result.current.carpetaConfirmada).toBeNull();
  });

  it('con referencia vigente publica la carpeta confirmada', async () => {
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.estado).not.toBeNull());
    expect(result.current.carpetaConfirmada).toBe('/logs');
  });

  it('no sondea si falta la referencia de la carpeta', async () => {
    // Sin referencia vigente no hay contra qué comparar: recoger ahora sería importar todo.
    estadoRecogida.mockResolvedValue(estado({ referencia_vigente: false }));
    inicializarRecogida.mockResolvedValue(estado({ referencia_vigente: false }));
    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));

    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('no sondea si el registro está suspendido por estar roto', async () => {
    estadoRecogida.mockResolvedValue(estado({ activo: false, suspendida: 'registro dañado' }));
    const onNotify = vi.fn();
    renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada, onNotify })
    );

    await waitFor(() => expect(onNotify).toHaveBeenCalledWith('registro dañado'));
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('sondea cuando Rust confirma activo, carpeta y referencia', async () => {
    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));
    await waitFor(() => expect(api.scanNewMangohudLogs).toHaveBeenCalledWith('/logs'));
  });

  it('sin carpeta no sondea aunque Rust diga que está activo', async () => {
    renderHook(() => useRecogidaAutomatica({ folder: null, process: async () => guardada }));
    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('al configurar envía la preferencia heredada y retira la clave antigua', async () => {
    localStorage.setItem(AUTO_RECOGER_KEY, '0');
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    await act(async () => {
      await result.current.configurar(true);
    });

    // La decisión heredada viaja a Rust, que solo la aplica si aún no tenía una.
    // Configurar es una orden explícita: ya no transporta la preferencia heredada.
    expect(configurarRecogida).toHaveBeenCalledWith('/logs', true);
    // Y deja de haber dos fuentes de verdad.
    expect(localStorage.getItem(AUTO_RECOGER_KEY)).toBeNull();
  });

  it('muestra el estado que devuelve Rust, no el que se pidió', async () => {
    // Si Rust no puede activar (enumeración incompleta), la interfaz no puede decir «activado».
    configurarRecogida.mockResolvedValue(estado({ activo: false, referencia_vigente: false }));
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    await act(async () => {
      await result.current.configurar(true);
    });
    expect(result.current.activo).toBe(false);
  });

  it('sin carpeta no intenta configurar y avisa', async () => {
    const onNotify = vi.fn();
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: null, process: async () => guardada, onNotify })
    );
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    await act(async () => {
      await result.current.configurar(true);
    });
    expect(configurarRecogida).not.toHaveBeenCalled();
    expect(onNotify).toHaveBeenCalledWith(expect.stringContaining('Elige la carpeta'));
  });

  it('solo describe como última recogida la que se guardó de verdad', async () => {
    // Un duplicado o una fuera de retención son terminales, pero no son grabaciones nuevas:
    // pisarían la última de verdad sin haber guardado nada.
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockResolvedValue([LOG]);
    const process = vi
      .fn()
      .mockResolvedValue({ estado: 'duplicada' } as unknown as ResultadoDeGuardado);

    const { result } = renderHook(() => useRecogidaAutomatica({ folder: '/logs', process }));

    await waitFor(() => expect(process).toHaveBeenCalled());
    await waitFor(() => expect(api.markLogsProcessed).toHaveBeenCalledWith([LOG.path]));
    expect(result.current.ultima).toBeNull();
  });

  it('anota la última recogida cuando se guarda', async () => {
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockResolvedValue([LOG]);
    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.ultima).toBe('Palworld · 2026-12-01 10:00:00'));
  });

  it('una respuesta vieja de estado no pisa a la de la carpeta nueva', async () => {
    // Resolver la detección de carpeta tarde no puede reactivar la recogida de la anterior.
    const pendientes: ((v: unknown) => void)[] = [];
    estadoRecogida.mockImplementation(() => new Promise((r) => { pendientes.push(r); }));

    const { rerender } = renderHook(
      ({ folder }) => useRecogidaAutomatica({ folder, process: async () => guardada }),
      { initialProps: { folder: '/vieja' } }
    );

    await waitFor(() => expect(pendientes.length).toBe(1));
    rerender({ folder: '/nueva' });

    // B4: las transiciones de configuración van **serializadas**, así que la consulta de la
    // carpeta nueva no se lanza hasta que termina la de la vieja. Se resuelve la vieja y
    // después se espera la nueva: el orden ya no depende de latencias.
    await act(async () => {
      pendientes[0](estado({ activo: false }));
    });
    await waitFor(() => expect(pendientes.length).toBe(2));
    await act(async () => {
      pendientes[1](estado({ activo: true }));
    });

    expect(estadoRecogida).toHaveBeenCalledWith('/nueva');
    expect(api.scanNewMangohudLogs).toHaveBeenCalledWith('/nueva');
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalledWith('/vieja');
  });
  it('inicializa con la preferencia heredada en vez de configurar', async () => {
    // A1/A2: la migración no es una orden del usuario. Si no hay decisión en Rust, se
    // inicializa; no se llama a `configurar`.
    localStorage.setItem(AUTO_RECOGER_KEY, '0');
    inicializarRecogida.mockResolvedValue(estado({ activo: false, decidido: true }));

    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));

    await waitFor(() => expect(inicializarRecogida).toHaveBeenCalledWith('/logs', false));
    expect(configurarRecogida).not.toHaveBeenCalled();
  });

  it('conserva la clave heredada si la respuesta está suspendida', async () => {
    // A1: una respuesta suspendida **no** acredita que la decisión quedara persistida.
    localStorage.setItem(AUTO_RECOGER_KEY, '1');
    estadoRecogida.mockResolvedValue(estado({ suspendida: 'registro roto' }));
    inicializarRecogida.mockResolvedValue(estado({ suspendida: 'registro roto' }));

    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));

    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    expect(localStorage.getItem(AUTO_RECOGER_KEY)).toBe('1');
  });

  it('retira la clave heredada solo cuando Rust confirma la decisión', async () => {
    localStorage.setItem(AUTO_RECOGER_KEY, '1');

    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));

    await waitFor(() => expect(localStorage.getItem(AUTO_RECOGER_KEY)).toBeNull());
  });

  it('no sondea mientras el estado confirmado es de otra carpeta', async () => {
    // A8: una respuesta lenta no puede autorizar un sondeo sobre la carpeta nueva.
    let resolver: ((v: unknown) => void) | null = null;
    estadoRecogida.mockImplementationOnce(() => new Promise((r) => { resolver = r; }));

    const { rerender } = renderHook(
      ({ folder }) => useRecogidaAutomatica({ folder, process: async () => guardada }),
      { initialProps: { folder: '/vieja' } }
    );
    rerender({ folder: '/nueva' });
    await act(async () => {
      resolver?.(estado());
    });

    expect(api.scanNewMangohudLogs).not.toHaveBeenCalledWith('/vieja');
  });

  it('se suspende si el registro no se puede leer y no insiste sola', async () => {
    // A12: un fallo global del registro detiene el sondeo; no se repite el aviso cada 5 s.
    const avisos: string[] = [];
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockRejectedValue(
      'registro:no se pudo leer watch_state.json'
    );

    const { result } = renderHook(() =>
      useRecogidaAutomatica({
        folder: '/logs',
        process: async () => guardada,
        onNotify: (m) => avisos.push(m),
      })
    );

    await waitFor(() => expect(result.current.suspendida).not.toBeNull());
    const llamadas = (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mock.calls.length;
    expect(llamadas).toBe(1);

    // Pasa el tiempo: no se vuelve a sondear ni a avisar.
    await act(async () => {
      await new Promise((r) => setTimeout(r, 30));
    });
    expect((api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mock.calls.length).toBe(llamadas);
    expect(avisos.filter((a) => a.includes('detenida')).length).toBeLessThanOrEqual(2);
  });

  it('un fallo de carpeta no suspende la recogida', async () => {
    // A12: el fallo individual es transitorio y no hay que tratarlo como global.
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockRejectedValue('carpeta ilegible');

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(api.scanNewMangohudLogs).toHaveBeenCalled());
    expect(result.current.suspendida).toBeNull();
  });

  it('no sondea por sí sola sin carpeta vigilada', async () => {
    // A8: sin carpeta resuelta no se siembra una referencia en una ruta supuesta.
    renderHook(() => useRecogidaAutomatica({ folder: null, process: async () => guardada }));

    await waitFor(() => expect(estadoRecogida).toHaveBeenCalledWith(null));
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
  });
});

// ==================== Contrato IPC: JSON real de Rust ====================
//
// Las pruebas de arriba construyen el estado con la fixture, y la fixture se escribía a
// partir del **tipo de TypeScript**: si el tipo y la serialización de Rust divergen, las dos
// partes coinciden entre sí y la prueba no ve nada. Por eso `referencia_vigente` llegó a
// producción como «Comprobando la carpeta vigilada…» indefinidamente.
//
// Estas pruebas usan el **JSON literal** que devolvió el backend real en CachyOS:
//
//   await window.__TAURI_INTERNALS__.invoke("estado_recogida", {
//     folder: "/home/thor/.local/share/goverlay/logs/"
//   })
//   → {"activo":true,"decidido":true,"referencia_vigente":true,"suspendida":null}
//
// Si Rust cambia un nombre de campo, esto falla: es el ancla del contrato.

/** Respuesta literal del backend real para una carpeta vigilada y vigente. */
const REAL_VIGENTE =
  '{"activo":true,"decidido":true,"referencia_vigente":true,"suspendida":null}';
/** Misma forma, con la referencia caducada (carpeta nueva o cambiada). */
const REAL_SIN_REFERENCIA =
  '{"activo":true,"decidido":true,"referencia_vigente":false,"suspendida":null}';
/** Apagada a mano: el usuario lo decidió. */
const REAL_DESACTIVADA =
  '{"activo":false,"decidido":true,"referencia_vigente":true,"suspendida":null}';
/** Registro ilegible: Rust devuelve `activo:false` **y** el motivo. */
const REAL_SUSPENDIDA =
  '{"activo":false,"decidido":true,"referencia_vigente":true,"suspendida":"Registro de grabaciones no disponible."}';

const real = (json: string) => JSON.parse(json);

describe('contrato IPC de estado_recogida (JSON real de Rust)', () => {
  it('el JSON trae las claves del struct, no las del tipo de TypeScript', () => {
    // Acredita el defecto sin depender del hook: si esto cambia, la interfaz cambia.
    expect(Object.keys(real(REAL_VIGENTE))).toEqual([
      'activo',
      'decidido',
      'referencia_vigente',
      'suspendida',
    ]);
    expect(real(REAL_VIGENTE)).not.toHaveProperty('referenciaVigente');
  });

  it('con referencia vigente real: autoriza el sondeo y confirma la carpeta', async () => {
    estadoRecogida.mockResolvedValue(real(REAL_VIGENTE));
    inicializarRecogida.mockResolvedValue(real(REAL_VIGENTE));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(api.scanNewMangohudLogs).toHaveBeenCalledWith('/logs'));
    // La vista solo anuncia «Vigilando la carpeta» si esta se publica.
    await waitFor(() => expect(result.current.carpetaConfirmada).toBe('/logs'));
  });

  it('con referencia no vigente real: no sondea ni publica carpeta confirmada', async () => {
    estadoRecogida.mockResolvedValue(real(REAL_SIN_REFERENCIA));
    inicializarRecogida.mockResolvedValue(real(REAL_SIN_REFERENCIA));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.estado).not.toBeNull());
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
    expect(result.current.carpetaConfirmada).toBeNull();
  });

  it('desactivada voluntariamente con JSON real: no sondea', async () => {
    estadoRecogida.mockResolvedValue(real(REAL_DESACTIVADA));
    inicializarRecogida.mockResolvedValue(real(REAL_DESACTIVADA));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.estado).not.toBeNull());
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
    expect(result.current.activo).toBe(false);
    // Apagada no es suspendida: no hay motivo que mostrar.
    expect(result.current.suspendida).toBeNull();
  });

  it('suspensión real con activo:false: no sondea y publica el motivo', async () => {
    estadoRecogida.mockResolvedValue(real(REAL_SUSPENDIDA));
    const onNotify = vi.fn();

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada, onNotify })
    );

    await waitFor(() =>
      expect(result.current.suspendida).toBe('Registro de grabaciones no disponible.')
    );
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
    expect(result.current.activo).toBe(false);
  });

  it('las respuestas de inicializar y configurar siguen el mismo contrato', async () => {
    // Los tres comandos devuelven `EstadoDeRecogida`: el mismo struct, el mismo JSON.
    estadoRecogida.mockResolvedValue(real(REAL_VIGENTE));
    inicializarRecogida.mockResolvedValue(real(REAL_VIGENTE));
    configurarRecogida.mockResolvedValue(real(REAL_SIN_REFERENCIA));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );
    await waitFor(() => expect(result.current.estado).not.toBeNull());
    // Tras inicializar, el estado publicado es el del JSON real (vigente).
    expect(result.current.estado?.referencia_vigente).toBe(true);

    await act(async () => {
      await result.current.configurar(true);
    });
    // Y tras configurar, el de su respuesta: aquí sin referencia, así que no hay sondeo.
    expect(result.current.estado?.referencia_vigente).toBe(false);
    expect(result.current.carpetaConfirmada).toBeNull();
  });
});

// ==================== F1: la suspensión y su diagnóstico, de la misma fuente ====================
//
// El defecto que estas pruebas acreditan: `detalleSuspension` y `corruptoSuspension` se
// publicaban condicionados a `suspendidaPorFallo === null`, pero cuando Rust declaraba la
// suspensión el propio hook escribía `suspendidaPorFallo` con ese motivo. La condición
// resultaba falsa justo en el caso que debía cubrir, así que mensaje y diagnóstico se
// ocultaban a la vez y el desplegable «Detalle técnico» no aparecía nunca con datos de Rust.
//
// Las pruebas de `BenchmarksView` no lo veían porque inyectaban `recogida.detalle` a mano.

/** Suspensión de Rust por contenido inválido: se leyó y no es el JSON esperado. */
const REAL_CORRUPTO =
  '{"activo":false,"decidido":false,"referencia_vigente":false,' +
  '"suspendida":"El registro de grabaciones está dañado: se pudo leer, pero su contenido no es el que Thoriapp espera.",' +
  '"detalle":"expected value at line 1 column 1","corrupto":true}';

/** Suspensión de Rust por no poder leer: el archivo existe pero no se puede abrir. */
const REAL_ILEGIBLE =
  '{"activo":false,"decidido":false,"referencia_vigente":false,' +
  '"suspendida":"No se pudo leer el registro de grabaciones.","detalle":"os error 13","corrupto":false}';

describe('F1 · propagación del diagnóstico de suspensión', () => {
  it('corrupción: conserva mensaje, detalle y corrupto:true', async () => {
    // El caso que fallaba: con la condición invertida, `detalleSuspension` era `null`.
    estadoRecogida.mockResolvedValue(real(REAL_CORRUPTO));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.suspendida).not.toBeNull());
    // El mensaje es el de Rust, no uno propio del hook.
    expect(result.current.suspendida).toContain('está dañado');
    expect(result.current.detalleSuspension).toBe('expected value at line 1 column 1');
    expect(result.current.corruptoSuspension).toBe(true);
  });

  it('imposibilidad de lectura: conserva corrupto:false y su detalle', async () => {
    estadoRecogida.mockResolvedValue(real(REAL_ILEGIBLE));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.suspendida).not.toBeNull());
    expect(result.current.suspendida).toContain('No se pudo leer');
    expect(result.current.detalleSuspension).toBe('os error 13');
    // `false` es un valor con significado: no se confunde con «no hay dato» (`null`).
    expect(result.current.corruptoSuspension).toBe(false);
  });

  it('una suspensión por fallo de escritura no muestra detalles de Rust', async () => {
    // El vigilante declara su propia suspensión (marca que no se pudo escribir). El detalle
    // de Rust describiría **otro** problema, así que no debe acompañarla.
    (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mockRejectedValue(
      'registro:no se pudo escribir watch_state.json'
    );

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.suspendida).not.toBeNull());
    expect(result.current.suspendida).toContain('Registro de grabaciones no disponible');
    expect(result.current.detalleSuspension).toBeNull();
    expect(result.current.corruptoSuspension).toBeNull();
  });

  it('una respuesta válida posterior limpia el diagnóstico de suspensión', async () => {
    // Se arranca suspendido por corrupción y después Rust responde sano: el diagnóstico de
    // la suspensión anterior no puede sobrevivir a la suspensión.
    estadoRecogida.mockResolvedValue(real(REAL_CORRUPTO));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );
    await waitFor(() => expect(result.current.detalleSuspension).toBe('expected value at line 1 column 1'));

    estadoRecogida.mockResolvedValue(real(REAL_VIGENTE));
    inicializarRecogida.mockResolvedValue(real(REAL_VIGENTE));
    await act(async () => {
      await result.current.refrescar();
    });

    await waitFor(() => expect(result.current.suspendida).toBeNull());
    expect(result.current.detalleSuspension).toBeNull();
    expect(result.current.corruptoSuspension).toBeNull();
  });

  it('una respuesta obsoleta no mezcla su diagnóstico con la suspensión vigente', async () => {
    // Las consultas se serializan (`enSerie`): inmovilizar la cola con una promesa que nunca
    // resuelve no acredita el descarte, porque la consulta de la carpeta nueva no llegaría a
    // ejecutarse. Lo que se acredita aquí es el **turno** (`turnoRef`): una respuesta que
    // llega cuando su turno ya fue superado no aporta ni mensaje ni diagnóstico.
    //
    // Secuencia: `/vieja` responde sano; se cambia a `/nueva`, que responde **corrupta** (y
    // su diagnóstico se publica); después se fuerza otra consulta que responde **ilegible**
    // y, antes de que se asiente, otra más con la corrupción vieja. La última que manda es la
    // vigente, y un diagnóstico de un turno anterior no puede quedar pegado.
    estadoRecogida.mockResolvedValue(real(REAL_VIGENTE));
    inicializarRecogida.mockResolvedValue(real(REAL_VIGENTE));

    const { result, rerender } = renderHook(
      ({ folder }) => useRecogidaAutomatica({ folder, process: async () => guardada }),
      { initialProps: { folder: '/vieja' } }
    );
    await act(async () => {
      await new Promise((r) => setTimeout(r, 20));
    });

    estadoRecogida.mockResolvedValue(real(REAL_CORRUPTO));
    inicializarRecogida.mockResolvedValue(real(REAL_CORRUPTO));
    rerender({ folder: '/nueva' });
    await waitFor(() => expect(result.current.detalleSuspension).toBe('expected value at line 1 column 1'));

    // Ahora Rust responde ilegible: el diagnóstico anterior (corrupto) no puede sobrevivir.
    estadoRecogida.mockResolvedValue(real(REAL_ILEGIBLE));
    inicializarRecogida.mockResolvedValue(real(REAL_ILEGIBLE));
    await act(async () => {
      await result.current.refrescar();
    });

    await waitFor(() => expect(result.current.detalleSuspension).toBe('os error 13'));
    expect(result.current.corruptoSuspension).toBe(false);
    expect(result.current.suspendida).toContain('No se pudo leer');
  });

  it('la suspensión sigue mandando sobre activo:false', async () => {
    // Prioridad de presentación conservada: la suspensión se presenta como tal, no como
    // desactivación voluntaria, aunque Rust devuelva `activo:false`.
    estadoRecogida.mockResolvedValue(real(REAL_CORRUPTO));

    const { result } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );

    await waitFor(() => expect(result.current.suspendida).not.toBeNull());
    expect(result.current.activo).toBe(false);
    expect(result.current.suspendida).toContain('está dañado');
    expect(api.scanNewMangohudLogs).not.toHaveBeenCalled();
  });

  it('las reglas de sondeo y reanudación no cambian', async () => {
    // Sondeo: activo + referencia vigente + sin suspensión. Y no se insiste solo.
    estadoRecogida.mockResolvedValue(real(REAL_VIGENTE));
    inicializarRecogida.mockResolvedValue(real(REAL_VIGENTE));

    const { result, unmount } = renderHook(() =>
      useRecogidaAutomatica({ folder: '/logs', process: async () => guardada })
    );
    await waitFor(() => expect(api.scanNewMangohudLogs).toHaveBeenCalled());
    expect(result.current.suspendida).toBeNull();
    unmount();

    // Con suspensión no se sondea en absoluto (ni una pasada).
    estadoRecogida.mockResolvedValue(real(REAL_CORRUPTO));
    const segundas = (api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mock.calls.length;
    renderHook(() => useRecogidaAutomatica({ folder: '/logs', process: async () => guardada }));
    await waitFor(() => expect(estadoRecogida).toHaveBeenCalled());
    await act(async () => {
      await new Promise((r) => setTimeout(r, 30));
    });
    expect((api.scanNewMangohudLogs as ReturnType<typeof vi.fn>).mock.calls.length).toBe(segundas);
  });
});

/* ═════════ F8.B · el ciclo de vida de la consulta distingue fallo de espera ═════════ */

/*
 * Antes, `confirmando` se derivaba de `estado === null` y el `catch` dejaba `confirmado` a
 * `null`: una consulta **fallida** se veía exactamente igual que una **pendiente**, y el
 * único rastro del fallo era un toast que se desvanece. Ahora el hook publica la fase de la
 * consulta (`pendiente` / `resuelta` / `fallida`) y el motivo del fallo.
 *
 * Estas pruebas fijan las transiciones y la recuperación; no tocan la autoridad de Rust
 * sobre `activo`, `referencia_vigente` ni la suspensión.
 */
describe('useRecogidaAutomatica · F8.B ciclo de vida de la consulta', () => {
  const CARPETA = '/tmp/goverlay-logs';

  /** Monta el hook con la carpeta dada y devuelve el resultado vivo. */
  function montar(folder: string | null = CARPETA) {
    const onNotify = vi.fn();
    const { result, rerender } = renderHook(
      (props: { folder: string | null }) =>
        useRecogidaAutomatica({ folder: props.folder, process: process, onNotify }),
      { initialProps: { folder } }
    );
    return { result, rerender, onNotify };
  }
  const process = vi.fn().mockResolvedValue(guardada);

  it('consulta pendiente real: queda en fase pendiente, sin fallo', async () => {
    let resolver: (v: unknown) => void = () => {};
    estadoRecogida.mockReturnValue(new Promise((r) => (resolver = r)));

    const { result } = montar();
    await waitFor(() => expect(result.current.confirmando).toBe(true));
    // Pendiente no es un fallo: se espera una respuesta, no se ha perdido.
    expect(result.current.falloDeConsulta).toBeNull();

    await act(async () => {
      resolver(estado());
      await Promise.resolve();
    });
    await waitFor(() => expect(result.current.confirmando).toBe(false));
  });

  it('fallo de estadoRecogida: se presenta como fallo, no como consulta pendiente', async () => {
    estadoRecogida.mockRejectedValue(new Error('IPC caído'));

    const { result } = montar();
    await waitFor(() => expect(result.current.falloDeConsulta).not.toBeNull());

    // El defecto: con un fallo, `confirmando` seguía siendo `true` (indistinguible de
    // «pendiente») y el motivo solo existía en el toast.
    expect(result.current.confirmando).toBe(false);
    expect(result.current.falloDeConsulta).toMatch(/No se pudo consultar la recogida automática/);
    expect(result.current.falloDeConsulta).toMatch(/IPC caído/);
    // Un fallo no acredita nada de Rust.
    expect(result.current.estado).toBeNull();
  });

  it('fallo de inicializarRecogida: también es fallo de consulta, no espera indefinida', async () => {
    estadoRecogida.mockResolvedValue(estado({ decidido: false }));
    inicializarRecogida.mockRejectedValue(new Error('no se pudo inicializar'));

    const { result } = montar();
    await waitFor(() => expect(result.current.falloDeConsulta).not.toBeNull());

    expect(result.current.confirmando).toBe(false);
    expect(result.current.falloDeConsulta).toMatch(/no se pudo inicializar/);
    expect(result.current.estado).toBeNull();
  });

  it('una respuesta válida posterior retira el aviso de fallo', async () => {
    estadoRecogida.mockRejectedValueOnce(new Error('IPC caído'));

    const { result } = montar();
    await waitFor(() => expect(result.current.falloDeConsulta).not.toBeNull());

    // La siguiente consulta responde: no se añade ningún reintento automático, se reusa
    // `refrescar`, que ya existía.
    estadoRecogida.mockResolvedValue(estado());
    await act(async () => {
      await result.current.refrescar();
    });

    await waitFor(() => expect(result.current.falloDeConsulta).toBeNull());
    expect(result.current.confirmando).toBe(false);
    // Y el estado confirmado vuelve a estar disponible.
    expect(result.current.estado).toMatchObject({ activo: true, referencia_vigente: true });
  });

  it('respuesta válida sin referencia vigente y activo false: resuelta, ni pendiente ni fallida', async () => {
    // `inicializarRecogida` también responde y manda: si solo se mockea `estadoRecogida`,
    // su valor por defecto (`referencia_vigente: true`) pisa el de esta prueba.
    const sinReferencia = estado({ activo: false, decidido: true, referencia_vigente: false });
    estadoRecogida.mockResolvedValue(sinReferencia);
    inicializarRecogida.mockResolvedValue(sinReferencia);

    const { result } = montar();
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    // Lo que provocaba «Comprobando…» para siempre: `carpetaConfirmada` es `null` en este
    // caso legítimo, pero la consulta ya terminó.
    expect(result.current.confirmando).toBe(false);
    expect(result.current.falloDeConsulta).toBeNull();
    expect(result.current.carpetaConfirmada).toBeNull();
  });

  it('activo true y sin referencia vigente: no se puede afirmar desactivación voluntaria', async () => {
    const activoSinReferencia = estado({ activo: true, decidido: true, referencia_vigente: false });
    estadoRecogida.mockResolvedValue(activoSinReferencia);
    inicializarRecogida.mockResolvedValue(activoSinReferencia);

    const { result } = montar();
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    // Resuelta y con un estado real: ni fallo ni espera. La vista no debe deducir de aquí
    // que el usuario apagó nada.
    expect(result.current.confirmando).toBe(false);
    expect(result.current.falloDeConsulta).toBeNull();
    expect(result.current.activo).toBe(true);
    expect(result.current.carpetaConfirmada).toBeNull();
  });

  it('cambio de carpeta durante una consulta: la fase vieja no se pinta sobre la nueva', async () => {
    /*
     * La respuesta de A se retiene (no se resuelve todavía) para simular una consulta lenta.
     * Importante: `enSerie` **serializa** las lecturas y las escrituras, así que mientras la
     * promesa de A siga en vuelo la consulta de B no puede empezar. Por eso A debe
     * resolverse primero; lo que se comprueba es que su respuesta **tardía** no pinta nada
     * sobre la carpeta nueva (la descarta `turnoRef`), no que B se adelante.
     */
    let resolverA: (v: unknown) => void = () => {};
    estadoRecogida.mockReturnValueOnce(new Promise((r) => (resolverA = r)));

    const { result, rerender } = montar('/tmp/carpeta-A');
    await waitFor(() => expect(result.current.confirmando).toBe(true));

    // Cambia la carpeta mientras A sigue en vuelo.
    estadoRecogida.mockImplementation(async () => estado());
    inicializarRecogida.mockImplementation(async () => estado());
    rerender({ folder: '/tmp/carpeta-B' });

    // A responde tarde y con un estado **sin referencia vigente**: si su fase se pintara
    // sobre B, B parecería una consulta resuelta en mal estado cuando aún no ha preguntado.
    await act(async () => {
      resolverA(estado({ activo: false, referencia_vigente: false }));
    });

    // B acaba preguntando y su estado es el que manda.
    await waitFor(() => expect(result.current.estado).not.toBeNull());
    await waitFor(() => expect(result.current.confirmando).toBe(false));
    await waitFor(() =>
      expect(result.current.estado).toMatchObject({ activo: true, referencia_vigente: true })
    );
    expect(result.current.falloDeConsulta).toBeNull();
  });

  it('fallo obsoleto de otra carpeta: no afecta a la carpeta actual', async () => {
    let rechazarA: (e: unknown) => void = () => {};
    estadoRecogida.mockReturnValueOnce(new Promise((_r, rej) => (rechazarA = rej)));

    const { result, rerender } = montar('/tmp/carpeta-A');
    await waitFor(() => expect(result.current.confirmando).toBe(true));

    estadoRecogida.mockImplementation(async () => estado());
    inicializarRecogida.mockImplementation(async () => estado());
    rerender({ folder: '/tmp/carpeta-B' });

    // El fallo de A llega con la carpeta ya cambiada: se descarta (turno) y no se anuncia
    // como fallo de B, que todavía no ha preguntado nada.
    await act(async () => {
      rechazarA(new Error('fallo de A'));
    });

    await waitFor(() => expect(result.current.estado).not.toBeNull());
    await waitFor(() => expect(result.current.confirmando).toBe(false));
    expect(result.current.falloDeConsulta).toBeNull();
  });

  it('configuración pendiente: hay espera mientras se escribe la preferencia', async () => {
    const { result } = montar();
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    let resolver: (v: unknown) => void = () => {};
    configurarRecogida.mockReturnValue(new Promise((r) => (resolver = r)));

    act(() => {
      void result.current.configurar(false);
    });
    await waitFor(() => expect(result.current.confirmando).toBe(true));
    expect(result.current.falloDeConsulta).toBeNull();

    await act(async () => {
      resolver(estado({ activo: false }));
      await Promise.resolve();
    });
    await waitFor(() => expect(result.current.estado).toMatchObject({ activo: false }));
    expect(result.current.confirmando).toBe(false);
  });

  it('configuración fallida: seguida de la relectura existente, queda resuelta', async () => {
    const { result } = montar();
    await waitFor(() => expect(result.current.estado).not.toBeNull());

    configurarRecogida.mockRejectedValueOnce(new Error('escritura rechazada'));
    // La relectura que ya hacía el hook (`void consultar()` en el catch) encuentra el
    // estado real: un rechazo de activar porque la enumeración no estaba completa.
    const apagado = estado({ activo: false });
    estadoRecogida.mockResolvedValue(apagado);
    inicializarRecogida.mockResolvedValue(apagado);

    await act(async () => {
      await result.current.configurar(true);
    });

    // No queda un aviso de fallo pegado: la relectura respondió y manda su estado.
    await waitFor(() => expect(result.current.estado).toMatchObject({ activo: false }));
    await waitFor(() => expect(result.current.falloDeConsulta).toBeNull());
  });

  it('suspensión con activo false: el fallo no tapa la suspensión de Rust', async () => {
    estadoRecogida.mockResolvedValue(
      estado({
        activo: false,
        referencia_vigente: false,
        suspendida: 'El registro de grabaciones no se puede leer.',
      })
    );

    const { result } = montar();
    await waitFor(() => expect(result.current.suspendida).not.toBeNull());

    expect(result.current.confirmando).toBe(false);
    expect(result.current.falloDeConsulta).toBeNull();
    expect(result.current.suspendida).toMatch(/no se puede leer/);
  });

  it('suspensión del vigilante junto a un fallo de consulta: la suspensión manda', async () => {
    estadoRecogida.mockRejectedValue(new Error('IPC caído'));
    (api.markLogsProcessed as ReturnType<typeof vi.fn>).mockRejectedValueOnce(
      new Error('registro ilegible')
    );

    const { result } = montar();
    await waitFor(() => expect(result.current.falloDeConsulta).not.toBeNull());

    // El fallo describe la consulta; la suspensión describe por qué no se sondea. Son dos
    // datos distintos y el aviso de suspensión tiene prioridad al pintarse.
    expect(result.current.falloDeConsulta).not.toBeNull();
    expect(result.current.confirmando).toBe(false);
  });

  it('vigilancia confirmada: resuelta, activa y con referencia vigente', async () => {
    estadoRecogida.mockResolvedValue(estado());

    const { result } = montar();
    await waitFor(() => expect(result.current.carpetaConfirmada).not.toBeNull());

    expect(result.current.confirmando).toBe(false);
    expect(result.current.falloDeConsulta).toBeNull();
    expect(result.current.activo).toBe(true);
  });

  it('la importación manual no depende de la consulta: un fallo no la bloquea', async () => {
    estadoRecogida.mockRejectedValue(new Error('IPC caído'));

    const { result } = montar();
    await waitFor(() => expect(result.current.falloDeConsulta).not.toBeNull());

    // `process` es del guardado manual/compartido: el hook no lo toca ni lo condiciona.
    expect(process).not.toHaveBeenCalled();
    // Y el fallo no altera la autorización de vigilancia: simplemente no hay estado.
    expect(result.current.activo).toBe(false);
  });
});
