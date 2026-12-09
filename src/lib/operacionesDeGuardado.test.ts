import { describe, expect, it, vi } from 'vitest';
import {
  CerrojoDeGuardado,
  clasificarRespuesta,
  contextoVigente,
  ejecutarEscritura,
} from './operacionesDeGuardado';
import type { ContextoDeOperacion } from './operacionesDeGuardado';

/**
 * Persistencia, vigencia y autorización para continuar (6.5.A.1.a, F02/F03/F08/F09).
 *
 * Se ejercita **la misma** `ejecutarEscritura` que usa `App.tsx`: no hay una copia en el
 * test. La persistencia se controla con promesas que resuelven cuando el test decide, que
 * es lo que permite colocar la edición o el cierre *mientras* la escritura está en vuelo.
 */

/** Promesa que el test resuelve a mano. */
function diferida<T>() {
  let resolver!: (v: T) => void;
  let rechazar!: (e: unknown) => void;
  const promesa = new Promise<T>((res, rej) => {
    resolver = res;
    rechazar = rej;
  });
  return { promesa, resolver, rechazar };
}

const CTX_A: ContextoDeOperacion = { instancia: 1, perfilId: 'perfil-A', tokenPerfil: 1 };
const CTX_B: ContextoDeOperacion = { instancia: 2, perfilId: 'perfil-A', tokenPerfil: 1 };

describe('P01 · la actualización llega a la persistencia exactamente una vez', () => {
  it('updateProfileInStore equivalente se llama 1 vez y el resultado es guardado', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const persistir = vi.fn(async () => ({ id: 'perfil-A' }));

    const resultado = await ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir: () => persistir(),
      alPersistir: () => {},
    });

    expect(persistir).toHaveBeenCalledTimes(1);
    expect(resultado).toBe('guardado');
  });
});

describe('P04 · dos solicitudes simultáneas producen una sola escritura', () => {
  it('la segunda se rechaza sin llegar a persistir', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const enVuelo = diferida<{ id: string }>();
    const persistir = vi.fn(() => enVuelo.promesa);

    const primera = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir,
      alPersistir: () => {},
    });
    // Mientras la primera está en vuelo, entra la segunda.
    const segunda = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir,
      alPersistir: () => {},
    });

    await expect(segunda).resolves.toBe('rechazado');
    enVuelo.resolver({ id: 'perfil-A' });
    await expect(primera).resolves.toBe('guardado');

    expect(persistir).toHaveBeenCalledTimes(1);
  });
});

describe('P05 · crear y actualizar no producen escrituras incompatibles', () => {
  it('comparten el mismo cerrojo: la creación se rechaza mientras se actualiza', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const enVuelo = diferida<{ id: string }>();

    const actualizacion = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      alPersistir: () => {},
    });
    // La creación usa el mismo cerrojo, no uno propio.
    const creacion = await cerrojo.conCerrojo(async () => ({ id: 'nuevo' }));

    expect(creacion.ejecutada).toBe(false);
    enVuelo.resolver({ id: 'perfil-A' });
    await expect(actualizacion).resolves.toBe('guardado');
  });
});

describe('P06 · un fallo libera el bloqueo y permite reintentar', () => {
  it('devuelve fallido y el cerrojo queda libre', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const persistir = vi.fn(async (): Promise<{ id: string } | null> => null);

    const primero = await ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir,
      alPersistir: () => {},
    });
    expect(primero).toBe('fallido');
    expect(cerrojo.ocupado).toBe(false);

    // El reintento sí se ejecuta.
    persistir.mockResolvedValueOnce({ id: 'perfil-A' });
    const reintento = await ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir,
      alPersistir: () => {},
    });
    expect(reintento).toBe('guardado');
    expect(cerrojo.ocupado).toBe(false);
  });
});

describe('P07 · una excepción libera el bloqueo', () => {
  it('propaga el error y deja el cerrojo libre', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const persistir = vi.fn(async (): Promise<{ id: string } | null> => {
      throw new Error('IPC caído');
    });

    await expect(
      ejecutarEscritura({
        cerrojo,
        contextoAlEmpezar: CTX_A,
        contextoVigente: () => CTX_A,
        instantaneaSinCambios: () => true,
        persistir,
        alPersistir: () => {},
      })
    ).rejects.toThrow('IPC caído');

    // La excepción no deja el cerrojo bloqueado para siempre.
    expect(cerrojo.ocupado).toBe(false);
    const siguiente = await cerrojo.conCerrojo(async () => 'ok');
    expect(siguiente.ejecutada).toBe(true);
  });
});

describe('P08 · una edición posterior al inicio no se considera guardada', () => {
  it('persiste, pero devuelve desactualizado y no autoriza continuar', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const persistir = vi.fn(async () => ({ id: 'perfil-A' }));
    const alPersistir = vi.fn();
    let editado = false;

    const resultado = await ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      // La instantánea cambió después de enviarse.
      instantaneaSinCambios: () => !editado,
      persistir: async () => {
        const r = await persistir();
        editado = true;
        return r;
      },
      alPersistir,
    });

    expect(persistir).toHaveBeenCalledTimes(1);
    expect(alPersistir).toHaveBeenCalledTimes(1);
    expect(resultado).toBe('desactualizado');
    // `desactualizado` no autoriza la acción destructiva: solo `guardado` lo hace.
    expect(resultado).not.toBe('guardado');
  });
});

describe('P14 · un guardado correcto sin modificaciones posteriores permite continuar', () => {
  it('devuelve guardado', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const resultado = await ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => CTX_A,
      instantaneaSinCambios: () => true,
      persistir: async () => ({ id: 'perfil-A' }),
      alPersistir: () => {},
    });
    expect(resultado).toBe('guardado');
  });
});

describe('P09 · cerrar la ficha invalida la respuesta anterior', () => {
  it('devuelve obsoleto y no aplica nada', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const alPersistir = vi.fn();
    const enVuelo = diferida<{ id: string }>();
    // Cerrar incrementa la instancia: el contexto vigente ya no es el de la operación.
    let vigente: ContextoDeOperacion = CTX_A;

    const respuesta = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => vigente,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      alPersistir,
    });

    vigente = { instancia: 2, perfilId: null, tokenPerfil: 9 }; // cerrarFicha()
    enVuelo.resolver({ id: 'perfil-A' });

    await expect(respuesta).resolves.toBe('obsoleto');
    // La escritura ocurrió, pero no se fija ninguna referencia en la ficha cerrada.
    expect(alPersistir).not.toHaveBeenCalled();
  });
});

describe('P10 · cerrar y reabrir el mismo juego invalida la respuesta anterior', () => {
  it('aunque el perfil vuelva a ser el mismo, la instancia distinta lo descarta', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const alPersistir = vi.fn();
    const enVuelo = diferida<{ id: string }>();
    let vigente: ContextoDeOperacion = CTX_A;

    const respuesta = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => vigente,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      alPersistir,
    });

    // Cerrar y reabrir el mismo juego: mismo perfil, instancia nueva.
    vigente = { instancia: 7, perfilId: 'perfil-A', tokenPerfil: 9 };
    enVuelo.resolver({ id: 'perfil-A' });

    await expect(respuesta).resolves.toBe('obsoleto');
    expect(alPersistir).not.toHaveBeenCalled();
  });
});

describe('P11 · cambiar o eliminar el perfil invalida la respuesta anterior', () => {
  it('eliminar el perfil cargado (perfilId null) invalida', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const alPersistir = vi.fn();
    const enVuelo = diferida<{ id: string }>();
    let vigente: ContextoDeOperacion = CTX_A;

    const respuesta = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => vigente,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      alPersistir,
    });

    vigente = { instancia: 1, perfilId: null, tokenPerfil: 9 };
    enVuelo.resolver({ id: 'perfil-A' });

    await expect(respuesta).resolves.toBe('obsoleto');
    expect(alPersistir).not.toHaveBeenCalled();
  });

  it('cambiar a otro perfil invalida', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const enVuelo = diferida<{ id: string }>();
    let vigente: ContextoDeOperacion = CTX_A;

    const respuesta = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => vigente,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      alPersistir: () => {},
    });

    vigente = { instancia: 1, perfilId: 'perfil-C', tokenPerfil: 9 };
    enVuelo.resolver({ id: 'perfil-A' });

    await expect(respuesta).resolves.toBe('obsoleto');
  });
});

describe('P12 · volver de B a A no rehabilita una operación antigua', () => {
  it('el contexto de A tras volver no hace válida la respuesta de la operación antigua', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const alPersistir = vi.fn();
    const enVuelo = diferida<{ id: string }>();
    let vigente: ContextoDeOperacion = CTX_A; // operación lanzada en A (instancia 1)

    const respuesta = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => vigente,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      alPersistir,
    });

    // A → B → A. Volver a A no restaura la instancia de la operación: cerrar y abrir
    // siempre crea una instancia nueva, así que nunca se recupera la 1.
    vigente = CTX_B;
    vigente = { instancia: 3, perfilId: 'perfil-A', tokenPerfil: 9 };
    enVuelo.resolver({ id: 'perfil-A' });

    await expect(respuesta).resolves.toBe('obsoleto');
    expect(alPersistir).not.toHaveBeenCalled();
  });
});

describe('P13 · crear en una ficha y cambiar antes de la respuesta no contamina', () => {
  it('la creación persistida de la ficha anterior no se adopta en la nueva', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const enVuelo = diferida<{ id: string }>();
    let vigente: ContextoDeOperacion = CTX_A;
    const perfilesCargados: string[] = [];

    const creacion = ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => vigente,
      instantaneaSinCambios: () => true,
      persistir: () => enVuelo.promesa,
      // `setPerfilCargado` del perfil recién creado.
      alPersistir: () => perfilesCargados.push('nuevo'),
    });

    vigente = { instancia: 2, perfilId: null, tokenPerfil: 9 }; // otra ficha
    enVuelo.resolver({ id: 'nuevo' });

    await expect(creacion).resolves.toBe('obsoleto');
    expect(perfilesCargados).toEqual([]);
  });
});

describe('P02/P03 · persistir aunque la intención de continuar sea inválida', () => {
  it('la escritura ocurre siempre; solo la autorización depende de la vigencia', async () => {
    const cerrojo = new CerrojoDeGuardado();
    const persistir = vi.fn(async () => ({ id: 'perfil-A' }));
    const enVueloCtx: ContextoDeOperacion = CTX_A;

    const resultado = await ejecutarEscritura({
      cerrojo,
      contextoAlEmpezar: CTX_A,
      contextoVigente: () => enVueloCtx,
      instantaneaSinCambios: () => true,
      persistir,
      alPersistir: () => {},
    });

    // Se persistió (la intención de cambiar de juego no impide guardar) y además se
    // autoriza, porque la ficha sigue siendo la misma en el momento de volver.
    expect(persistir).toHaveBeenCalledTimes(1);
    expect(resultado).toBe('guardado');
  });
});

describe('clasificarRespuesta y contextoVigente', () => {
  it('clasificarRespuesta distingue obsoleto, desactualizado y guardado', () => {
    expect(clasificarRespuesta({ contextoVigente: false, instantaneaSinCambios: true })).toBe(
      'obsoleto'
    );
    expect(clasificarRespuesta({ contextoVigente: true, instantaneaSinCambios: false })).toBe(
      'desactualizado'
    );
    expect(clasificarRespuesta({ contextoVigente: true, instantaneaSinCambios: true })).toBe(
      'guardado'
    );
  });

  it('contextoVigente compara instancia y perfil', () => {
    expect(contextoVigente(CTX_A, { instancia: 1, perfilId: 'perfil-A', tokenPerfil: 1 })).toBe(true);
    expect(contextoVigente(CTX_A, { instancia: 2, perfilId: 'perfil-A', tokenPerfil: 1 })).toBe(false);
    expect(contextoVigente(CTX_A, { instancia: 1, perfilId: null, tokenPerfil: 1 })).toBe(false);
  });
});
