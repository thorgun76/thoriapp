/**
 * Cerrojo y vigencia de las operaciones de guardado de perfiles.
 *
 * Vive fuera de `App.tsx` para que la comprobación sea la misma que se ejecuta de verdad:
 * los consumidores llaman a este módulo, no a una copia.
 */

/** Contexto de la ficha en el momento en que empezó una operación. */
export interface ContextoDeOperacion {
  /** Instancia de ficha: cerrar y reabrir el mismo juego crea una nueva. */
  instancia: number;
  /** Perfil cargado al empezar, o `null`. */
  perfilId: string | null;
  /**
   * Token del perfil cargado: cambia con **cada** cambio, aunque se vuelva al mismo.
   *
   * Sin él, A → B → A en la misma ficha produce un contexto idéntico al de la operación
   * original y una respuesta vieja pasaría por vigente.
   */
  tokenPerfil: number;
}

/**
 * Resultado de un guardado.
 *
 * Tres cosas distintas que antes iban mezcladas en un booleano:
 *
 * - `guardado`: se persistió y la operación sigue siendo la vigente. Autoriza continuar.
 * - `desactualizado`: se persistió, pero el contexto o el contenido cambiaron. **No**
 *   autoriza continuar: se escribiría lo que había, no lo que hay.
 * - `obsoleto`: la respuesta llegó cuando la ficha o el perfil ya eran otros. No toca
 *   ninguna referencia y no autoriza nada.
 * - `rechazado`: ya había un guardado en curso.
 * - `fallido`: no se persistió.
 */
export type ResultadoPersistencia =
  | 'guardado'
  | 'desactualizado'
  | 'obsoleto'
  | 'rechazado'
  | 'fallido';

/**
 * Cerrojo de un solo uso compartido por todas las operaciones que escriben perfiles.
 *
 * No hay dos cerrojos: crear y actualizar compiten por este, que es lo que impide que dos
 * escrituras simultáneas dejen la colección en un estado incoherente.
 *
 * La adquisición y la liberación viven **aquí**, en la operación compartida, y no en cada
 * llamante. Antes los llamantes lo tomaban y la función lo comprobaba al entrar: se
 * rechazaba a sí misma y la persistencia no llegaba a llamarse nunca.
 */
export class CerrojoDeGuardado {
  private tomado = false;
  /** Intentos rechazados por estar tomado. Diagnóstico, no control de flujo. */
  rechazos = 0;

  get ocupado(): boolean {
    return this.tomado;
  }

  /**
   * Ejecuta `operacion` con el cerrojo tomado.
   *
   * Devuelve `rechazado` sin ejecutar nada si ya estaba tomado. El cerrojo se libera en
   * `finally`, así que un fallo o una excepción no lo dejan bloqueado para siempre.
   */
  async conCerrojo<T>(
    operacion: () => Promise<T>,
  ): Promise<{ ejecutada: true; valor: T } | { ejecutada: false; valor: null }> {
    if (this.tomado) {
      this.rechazos += 1;
      return { ejecutada: false, valor: null };
    }
    this.tomado = true;
    try {
      return { ejecutada: true, valor: await operacion() };
    } finally {
      this.tomado = false;
    }
  }
}

/**
 * ¿La operación sigue describiendo la ficha en pantalla?
 */
export function contextoVigente(
  origen: ContextoDeOperacion,
  actual: ContextoDeOperacion,
): boolean {
  return (
    origen.instancia === actual.instancia &&
    origen.perfilId === actual.perfilId &&
    origen.tokenPerfil === actual.tokenPerfil
  );
}

/**
 * Clasifica una respuesta ya persistida.
 *
 * Separa tres preguntas que no son la misma:
 *
 * 1. **Persistencia**: ¿el motor escribió? (lo decide quien llama, antes de esto).
 * 2. **Vigencia del contexto**: ¿la ficha y el perfil siguen siendo los de la operación?
 * 3. **Autorización para continuar**: ¿lo persistido describe lo que hay ahora en pantalla?
 *
 * Se comprueba la **tercera** además de la segunda. Si el usuario editó mientras el
 * guardado estaba en vuelo, se escribió la instantánea enviada —correcto—, pero la
 * configuración actual ya no es esa: continuar navegando descartaría la edición posterior
 * sin preguntar.
 */
export function clasificarRespuesta(estado: {
  contextoVigente: boolean;
  /** La instantánea actual sigue siendo la que se envió. */
  instantaneaSinCambios: boolean;
}): ResultadoPersistencia {
  if (!estado.contextoVigente) return 'obsoleto';
  if (!estado.instantaneaSinCambios) return 'desactualizado';
  return 'guardado';
}

// ==================== OPERACIÓN COMPARTIDA ====================

/** Lo que hace falta para ejecutar una escritura de perfiles. */
export interface ContextoDeEscritura {
  /** Instantánea que se envía; es también la que quedará como referencia guardada. */
  instantaneaEnviada: unknown;
  contexto: ContextoDeOperacion;
}

/**
 * Ejecuta una escritura de perfiles con el cerrojo tomado y clasifica el resultado.
 *
 * Es la implementación que usan **de verdad** los consumidores: `App.tsx` no tiene una
 * copia de esta lógica. `persistir` es el único punto que toca Rust.
 *
 * Las tres preguntas se contestan por separado:
 *
 * - ¿Se escribió?  → lo dice `persistir` (su resultado nulo es un fallo).
 * - ¿Sigue siendo esta ficha? → `contextoVigente`, con el contexto **vigente** recibido.
 * - ¿Puede continuar la acción destructiva? → solo si además nada cambió en el editor.
 */
export async function ejecutarEscritura<T>(parametros: {
  cerrojo: CerrojoDeGuardado;
  contextoAlEmpezar: ContextoDeOperacion;
  /** Se consulta **al terminar**, no se captura al empezar. */
  contextoVigente: () => ContextoDeOperacion;
  /** ¿La instantánea actual sigue siendo la que se envió? */
  instantaneaSinCambios: () => boolean;
  persistir: () => Promise<T | null>;
  /** Se aplica solo si el resultado es `guardado` o `desactualizado`. */
  alPersistir: () => void;
}): Promise<ResultadoPersistencia> {
  const intento = await parametros.cerrojo.conCerrojo(parametros.persistir);
  if (!intento.ejecutada) return 'rechazado';
  if (intento.valor === null || intento.valor === undefined) return 'fallido';

  const sigueVigente = contextoVigente(parametros.contextoAlEmpezar, parametros.contextoVigente());
  if (!sigueVigente) return 'obsoleto';

  parametros.alPersistir();
  return clasificarRespuesta({
    contextoVigente: true,
    instantaneaSinCambios: parametros.instantaneaSinCambios(),
  });
}
