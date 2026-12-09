import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../lib/api';
import type {
  ConfirmacionDeVistaPrevia,
  ErrorDeEvaluacion,
  VariableEvaluada,
} from '../lib/api';
import type { BenchmarkComparison } from '../lib/types';
import { COMPARISONS_CHANGED_EVENT, notifyComparisonsChanged } from './useSavedComparisons';

/**
 * Identidad de un par de grabaciones.
 *
 * Se serializa el par completo en vez de concatenar con un separador: con `id|id`, el par
 * `("a|b", "c")` y el par `("a", "b|c")` darían la misma clave, y una colisión haría creer
 * que una comparación ya está guardada.
 */
export function claveDePar(baselineId: string, testId: string): string {
  return JSON.stringify([baselineId, testId]);
}

/**
 * Identidad de una **selección**: qué par y con qué variable declarada.
 *
 * Cambiar la variable cambia la selección, porque la evaluación es otra. Si no formara
 * parte de la clave, cambiar de variable mantendría una vista previa que ya no
 * corresponde.
 */
export function claveDeSeleccion(
  baselineId: string,
  testId: string,
  variable: VariableEvaluada | null
): string {
  return JSON.stringify([baselineId, testId, variable?.codigo ?? null]);
}

/** Vista previa aceptada, con la selección a la que corresponde. */
interface VistaPreviaAceptada {
  clave: string;
  confirmacion: ConfirmacionDeVistaPrevia;
}

/** Qué se sabe de un guardado cuya respuesta no llegó a verse. */
/**
 * Lo que se puede afirmar del último guardado cuando la respuesta IPC no llegó.
 *
 * - `desconocido`: no se pudo releer, o se releyó y **no** hay registro de ese par.
 * - `recuperado`: se releyó y **no** hay registro del par: el guardado no ocurrió (o no
 *   consta). Es el único caso en que el intento se puede reintentar sin duplicar.
 * - `par_existente`: hay una comparación guardada de **ese par**, pero encontrar el par
 *   **no** demuestra que sea el resultado de este intento. Puede ser una comparación
 *   anterior de las mismas dos pruebas. Se informa de que existe y no se afirma nada más.
 *
 * En ningún caso se declara «recuperada la evaluación exacta»: eso exigiría comparar
 * evaluaciones, que es una regla de dominio de Rust y no se reimplementa aquí.
 */
export type EstadoDelGuardadoPerdido =
  | { tipo: 'desconocido' }
  | { tipo: 'recuperado' }
  | { tipo: 'par_existente' };

/**
 * Compara automáticamente la prueba inicial con la final, y guarda solo lo que el motor
 * ha evaluado.
 *
 * Garantías de esta pieza, que son las que hacen segura la activación:
 *
 *  - **No hay comparación sin evaluación**: lo único que se pide es la vista previa
 *    evaluada, y lo único que se guarda es la confirmación que devolvió. No existe un
 *    estado intermedio con la comparación pero sin evaluación.
 *  - **La selección manda**: cada respuesta lleva la clave de la selección que la pidió.
 *    Una respuesta tardía de otro par (o de otra variable) se descarta, no se pinta.
 *  - **A→B→A** no puede colarse: cada petición incrementa un token, así que la respuesta
 *    de la primera A no se acepta al volver, aunque los identificadores coincidan.
 *  - **Un guardado por gesto**: la protección es síncrona (una referencia), no un
 *    `setState`. Dos clics en el mismo tick no pueden enviar dos guardados.
 *  - **Respuesta perdida ≠ fallo**: si el error es de transporte, se relee la lista y se
 *    busca el par; si el par está, el guardado ocurrió. Si no se puede saber, se conserva
 *    la incertidumbre y no se afirma que no se guardó.
 */
/**
 * Origen de la confirmación que se puede guardar.
 *
 * [C.1.D.2 · U1] Hay **dos** formas de que este hook tenga algo que guardar, y solo una está
 * activa en cada superficie:
 *
 *  - `propia` (por omisión): el hook **pide** la vista previa con su `comparar()`. Es el
 *    comportamiento histórico y lo siguen usando sus propias pruebas.
 *  - `externa`: la confirmación la produce **otro** propietario —el coordinador unificado—
 *    y se entrega aquí ya evaluada. El hook deja de pedir nada a Rust: no hay una segunda
 *    evaluación para alimentar el guardado.
 *
 * En las dos, lo que se guarda es **el mismo objeto** que se presenta: no se copia ni se
 * reinterpreta, así que la evaluación es una sola y no puede divergir de la mostrada.
 */
export interface ConfirmacionExterna {
  /** La confirmación evaluada, tal cual la devolvió Rust. `null` = no hay nada que guardar. */
  confirmacion: ConfirmacionDeVistaPrevia | null;
  /**
   * ¿Sigue siendo válida para el par de `antesId`/`despuesId`?
   *
   * Lo decide **el propietario de la evaluación**, que es quien conoce la composición
   * vigente. El hook no puede deducirlo: la confirmación no lleva la clave de selección con
   * la que se pidió.
   */
  vigente: boolean;
}

export function useComparison(
  antesId?: string,
  despuesId?: string,
  onNotify?: (m: string) => void,
  variable?: VariableEvaluada | null,
  /**
   * Confirmación producida fuera, si el propietario de la evaluación es otro.
   *
   * Ausente = el hook evalúa por su cuenta (`propia`), que es lo que esperan sus pruebas.
   */
  externa?: ConfirmacionExterna
) {
  const variableElegida = variable ?? null;

  /**
   * `onNotify` en un ref, y no en las dependencias del efecto.
   *
   * [C3-13] El componente real lo recrea en cada render (`const notify = (m) => setToast(m)`).
   * Con el callback en las dependencias, **cualquier** render —incluido el que solo pinta el
   * propio aviso— reiniciaba el efecto: invalidaba la vista previa y repetía el IPC sin que la
   * selección hubiera cambiado. El ref conserva la identidad estable y sigue llamando siempre
   * a la versión más reciente, así que no se pierde nada.
   */
  const onNotifyRef = useRef(onNotify);
  onNotifyRef.current = onNotify;

  /** Última vista previa **aceptada**, con la selección a la que pertenece. */
  const [vistaPrevia, setVistaPrevia] = useState<VistaPreviaAceptada | null>(null);
  const [savedKeys, setSavedKeys] = useState<string[]>([]);
  const [saving, setSaving] = useState(false);
  /**
   * Duda de guardado, **indexada por par**.
   *
   * [C.1.D.2 · D3] Antes era un único `EstadoDelGuardadoPerdido | null` que colgaba del
   * ciclo de vida de la evaluación: `comparar()` y `clear()` lo ponían a `null`. Eso abría
   * un camino para eludir la protección: evaluar de nuevo la misma pareja (o cerrar y
   * reabrir la tarjeta) borraba la duda y volvía a ofrecer «Guardar», aunque no constara
   * que el intento anterior no se hubiera guardado.
   *
   * La duda es propiedad **del par**, no de una evaluación concreta: una evaluación nueva
   * no demuestra nada sobre el guardado anterior. Indexarla por par hace que sobreviva al
   * ciclo de la evaluación sin necesidad de bloquear el hook entero.
   */
  const [dudasPorPar, setDudasPorPar] = useState<Record<string, EstadoDelGuardadoPerdido>>({});

  /** Duda del par de la selección **vigente**, o `null`. */
  const parActual = antesId && despuesId ? claveDePar(antesId, despuesId) : null;
  const guardadoPerdido = parActual != null ? (dudasPorPar[parActual] ?? null) : null;

  /** Escribe la duda del par del intento. No toca las dudas de otros pares. */
  const marcarDuda = useCallback((par: string, estado: EstadoDelGuardadoPerdido) => {
    setDudasPorPar((actual) => ({ ...actual, [par]: estado }));
  }, []);

  /** Borra la duda de un par (solo cuando consta que se guardó, nunca al reevaluar). */
  const limpiarDuda = useCallback((par: string) => {
    setDudasPorPar((actual) => {
      if (!(par in actual)) return actual;
      const copia = { ...actual };
      delete copia[par];
      return copia;
    });
  }, []);

  /**
   * Token de la petición vigente. Es una referencia porque se comprueba **antes** de
   * aceptar la respuesta, sin esperar a un render.
   */
  const tokenVigente = useRef(0);

  /**
   * Token de la **relectura del listado**, independiente del de la vista previa.
   *
   * Dos relecturas pueden estar en vuelo a la vez (una al montar, otra al guardar) y
   * resolver fuera de orden: la más antigua, al llegar tarde, pisaría un listado más
   * reciente y `isSaved` volvería a decir que algo no está guardado cuando sí lo está.
   * Solo la relectura más nueva escribe.
   */
  const tokenListado = useRef(0);

  /**
   * [D.2.2-r2 · F27] Claves de pares cuyo guardado **confirmó el origen**.
   *
   * `isSaved` sale de releer la lista, y esa relectura puede fallar justo después de que el
   * origen confirmara la escritura. Sin esta evidencia, `isSaved` seguiría en `false` y el
   * mismo par se podría enviar otra vez, con riesgo de duplicado.
   *
   * No es una marca para siempre: cuando una lectura **fiable y más nueva** demuestra que la
   * comparación ya no está —el usuario la eliminó—, la evidencia de ese par se retira. Una
   * respuesta fuera de orden no puede borrarla, porque solo la relectura que gana el token
   * de listado (o el propio guardado confirmado) escribe aquí.
   */
  /**
   * [F27] Evidencia por par de que el origen **ya tiene** esa comparación.
   *
   * Tres estados, y ninguno se alcanza por suposición:
   *
   * - `escrito`: `save_comparison_evaluada` devolvió el registro completo. El contrato de
   *   Rust escribe de forma atómica y responde **después** de escribir, así que esto es un
   *   hecho, no una expectativa. Es el estado en el que se apoya `isSaved`.
   * - `visto`: una lectura lo encontró. También es un hecho, y desde ese momento ya no hace
   *   falta la evidencia: `savedKeys` lo cubre.
   * - `retirado`: una lectura posterior al contrato lo buscó y no lo encontró, habiéndolo
   *   visto antes. Se eliminó de verdad.
   *
   * Lo que **no** ocurre: retirar la evidencia por lecturas que no lo encuentran. Una
   * lectura que no ve la fila nunca ha demostrado nada —puede ser anterior a la escritura,
   * o una respuesta obsoleta— así que `escrito` no degrada por ausencia. La ausencia solo
   * vale como borrado cuando antes hubo presencia (`visto`).
   */
  const guardadosConfirmados = useRef<
    Map<string, 'escrito' | 'visto' | 'retirado'>
  >(new Map());
  /** Se incrementa al cambiar el conjunto, para que `isSaved` se recalcule. */
  const [, setVersionConfirmados] = useState(0);

  const anotarConfirmado = useCallback((par: string) => {
    if (guardadosConfirmados.current.has(par)) return;
    const siguiente = new Map(guardadosConfirmados.current);
    siguiente.set(par, 'escrito');
    guardadosConfirmados.current = siguiente;
    setVersionConfirmados((v) => v + 1);
  }, []);
  /** Cerrojo síncrono del guardado: dos clics no pueden entrar los dos. */
  const guardando = useRef(false);

  /**
   * Cerrojo síncrono de la comparación, por la misma razón que `guardando`.
   *
   * [C.1.D.2] El disparo ya no es un efecto que observa la selección: es un manejador.
   * Dos clics en el mismo tick entran los dos antes de que React re-renderice, así que el
   * estado de carga (`comparando`) no sirve de protección. Esta referencia sí.
   */
  const comparandoAhora = useRef(false);

  /** ¿Hay una evaluación en vuelo? Solo para la interfaz (`loading`). */
  const [comparando, setComparando] = useState(false);

  const claveActual =
    antesId && despuesId ? claveDeSeleccion(antesId, despuesId, variableElegida) : null;

  /**
   * Selección que el usuario pidió evaluar, o `null` si no ha pedido nada.
   *
   * [C.1.D.2] Es lo que convierte la comparación en una acción explícita: sin esta
   * petición **no se pide nada a Rust**, por mucho que cambien el historial o la selección.
   * `clave` permite descartarla cuando ya no describe la selección vigente.
   */
  const [peticion, setPeticion] = useState<{
    clave: string;
    antesId: string;
    despuesId: string;
  } | null>(null);

  /**
   * Confirmación que se puede guardar, si sigue siendo la vigente.
   *
   * [C.1.D.2 · U1] **Una sola fuente** por modo:
   *
   *  - `externa`: se toma la del coordinador, y solo si él la declara vigente para este par.
   *    El hook no evalúa ni fabrica nada.
   *  - `propia`: la de su vista previa, comparando la clave como siempre.
   *
   * No se mezclan: si hay `externa`, la vista previa ajena no puede colarse.
   */
  const confirmacion =
    externa !== undefined
      ? externa.vigente
        ? externa.confirmacion
        : null
      : vistaPrevia != null && vistaPrevia.clave === claveActual
        ? vistaPrevia.confirmacion
        : null;
  const comparison: BenchmarkComparison | null = confirmacion?.comparacion ?? null;

  /**
   * [C.1.D.2] Invalidación **sin** evaluación.
   *
   * Cambiar la selección efectiva (otro par, otra variable) o perderla deja obsoleta la
   * vista previa, y eso se resuelve en el mismo evento: `confirmacion` compara la clave y
   * devuelve `null` sola. Aquí solo se suelta la petición pendiente para que una respuesta
   * en vuelo no pueda aceptarse.
   *
   * Lo que **no** hace: pedir una comparación nueva. Es exactamente la diferencia con el
   * efecto que había antes. Tampoco invalida nada mientras la clave no cambie, que es lo
   * que pide la regla de «una actualización ajena a la selección no debe borrar un
   * resultado válido»: `claveActual` solo depende del par y la variable.
   */
  useEffect(() => {
    if (peticion == null) return;
    if (peticion.clave === claveActual) return;
    tokenVigente.current++;
    comparandoAhora.current = false;
    setComparando(false);
    setPeticion(null);
    setVistaPrevia(null);
    // [C.1.D.2 · D3] La duda de guardado **no** se borra aquí: es del par, no de esta
    // evaluación. Cambiar de selección no demuestra nada sobre un guardado anterior.
  }, [claveActual, peticion]);

  /**
   * Ejecuta la comparación de la selección actual. **Único** camino de evaluación.
   *
   * Devuelve `false` sin llamar a Rust si no hay par seleccionado o si ya hay una
   * evaluación en vuelo. La llamada la hace el manejador del botón «Comparar», nunca un
   * efecto que observe estado.
   */
  const comparar = useCallback(() => {
    if (!antesId || !despuesId) return false;
    if (comparandoAhora.current) return false;
    // [C.1.D.2 · R2] Con un guardado en vuelo no se inicia una evaluación. Son operaciones
    // incompatibles: el guardado está esperando su respuesta y el tratamiento de esa
    // respuesta no debe verse alterado por una evaluación lanzada a la vez.
    if (guardando.current) return false;

    const clave = claveDeSeleccion(antesId, despuesId, variableElegida);
    const token = ++tokenVigente.current;
    comparandoAhora.current = true;
    setComparando(true);
    setVistaPrevia(null);
    // [C.1.D.2 · D3] **No** se limpia la duda de guardado del par. Volver a evaluar la
    // misma pareja no demuestra que el intento anterior no se guardara: si se limpiara
    // aquí, reevaluar sería una forma de eludir la protección y volver a ofrecer «Guardar».
    setPeticion({ clave, antesId, despuesId });

    (async () => {
      try {
        const result = await api.compareBenchmarksEvaluada(antesId, despuesId, variableElegida);
        // Respuesta obsoleta: la petición de la que venía ya no es la vigente.
        if (token !== tokenVigente.current) return;
        setVistaPrevia({ clave, confirmacion: result });
      } catch (e) {
        // Un error obsoleto tampoco se pinta: ni toast ni resultado.
        if (token !== tokenVigente.current) return;
        onNotifyRef.current?.(`❌ ${mensajeDeErrorDeComparacion(e, 'No se pudo comparar')}`);
      } finally {
        // Solo la petición vigente libera el cerrojo: una antigua que termina tarde no
        // puede desbloquear una comparación más reciente.
        if (token === tokenVigente.current) {
          comparandoAhora.current = false;
          setComparando(false);
        }
      }
    })();

    return true;
  }, [antesId, despuesId, variableElegida]);

  /** Desmontaje: la respuesta que llegue después no se acepta. */
  useEffect(() => {
    return () => {
      tokenVigente.current++;
      comparandoAhora.current = false;
    };
  }, []);

  const refreshSaved = useCallback(async () => {
    const token = ++tokenListado.current;
    try {
      const list = await api.loadComparisons();
      // Una relectura más nueva ya ha resuelto (o está en vuelo): esta no escribe.
      // Tampoco retira evidencia de guardado: una respuesta fuera de orden no demuestra
      // nada sobre lo que la lectura más nueva ya sabe.
      if (token !== tokenListado.current) return list;
      const claves = list.map((item) =>
        claveDePar(item.comparison.baseline.id, item.comparison.test.id)
      );
      setSavedKeys(claves);
      // [F27] Lectura **fiable y ganadora**: lo que no aparezca aquí es que ya no está (el
      // usuario lo eliminó de forma legítima). Se retira la evidencia de esos pares para
      // que se puedan volver a guardar. Lo que sí aparece se reafirma.
      let cambio = false;
      const siguientes = new Map<string, 'escrito' | 'visto' | 'retirado'>();
      for (const [par, estado] of guardadosConfirmados.current) {
        if (claves.includes(par)) {
          // La lectura lo trae: la evidencia queda respaldada por la lista.
          if (estado !== 'visto') {
            siguientes.set(par, 'visto');
            cambio = true;
          } else {
            siguientes.set(par, estado);
          }
          continue;
        }
        if (estado === 'visto') {
          // Lo había encontrado una lectura anterior y ya no está: se eliminó de verdad.
          // No se conserva la marca: el gesto de guardar vuelve a estar disponible.
          cambio = true;
          continue;
        }
        // `escrito` (el origen lo confirmó) o `retirado`: una lectura que no lo ve no
        // demuestra nada nuevo. Se conserva tal cual.
        siguientes.set(par, estado);
      }
      if (cambio) {
        guardadosConfirmados.current = siguientes;
        setVersionConfirmados((v) => v + 1);
      }
      return list;
    } catch (e) {
      console.error('Error al leer las pruebas guardadas:', e);
      return null;
    }
  }, []);

  useEffect(() => {
    refreshSaved();
    const onChanged = () => {
      refreshSaved();
    };
    window.addEventListener(COMPARISONS_CHANGED_EVENT, onChanged);
    return () => window.removeEventListener(COMPARISONS_CHANGED_EVENT, onChanged);
  }, [refreshSaved]);

  /**
   * ¿Consta que este par ya está guardado?
   *
   * [F27] Dos pruebas independientes, y basta una: la lista releída, o la confirmación del
   * propio origen durante esta sesión. La segunda existe porque una relectura fallida no
   * puede hacer que un guardado confirmado parezca no guardado.
   */
  const claveDeLaComparacion = comparison
    ? claveDePar(comparison.baseline.id, comparison.test.id)
    : null;
  const isSaved =
    claveDeLaComparacion != null &&
    (savedKeys.includes(claveDeLaComparacion) ||
      (guardadosConfirmados.current.get(claveDeLaComparacion) ?? 'retirado') !== 'retirado');

  const save = useCallback(async () => {
    // Tres condiciones, todas comprobadas de forma síncrona: hay confirmación vigente, no
    // está ya guardada, y no hay otro guardado en curso.
    if (confirmacion == null || isSaved || guardando.current) return;
    // [C.1.D.2 · R2] La duda del par bloquea aquí, no solo en el botón. Si no consta que el
    // intento anterior no se guardó, repetirlo podría crear un duplicado.
    if (parActual != null && dudasPorPar[parActual] != null) return;

    guardando.current = true;
    setSaving(true);
    const claveDelIntento = claveActual;
    const tokenDelIntento = tokenVigente.current;
    const parDelIntento = claveDePar(
      confirmacion.comparacion.baseline.id,
      confirmacion.comparacion.test.id
    );

    try {
      // [F27] La respuesta es el `SavedComparison` que el origen ya escribió, no un acuse
      // vacío: `save_comparison_evaluada` escribe de forma atómica y responde **después**.
      // Se usa como confirmación —es el dato más fiable que existe sobre el par— en vez de
      // deducirla de relecturas que pueden ser anteriores u obsoletas.
      await api.saveComparisonEvaluada(confirmacion, variableElegida);
      // A partir de aquí este par no se puede volver a enviar aunque la relectura falle.
      anotarConfirmado(parDelIntento);
      // [C.1.D.2 · D3] Un guardado **confirmado** resolvió la duda de este par: aquí sí
      // se borra. Es el único sitio donde consta que no queda nada incierto.
      limpiarDuda(parDelIntento);
      // La respuesta puede llegar cuando el usuario ya ha cambiado de selección: en ese
      // caso se refresca la lista (el guardado ocurrió) pero no se toca la vista actual.
      onNotify?.('✓ Guardada en Comparaciones');
      await refreshSaved();
      if (tokenDelIntento === tokenVigente.current && claveDelIntento === claveActual) {
        notifyComparisonsChanged();
      }
    } catch (e) {
      if (!esErrorDeTransporte(e)) {
        // Error tipado desde el origen: se puede afirmar que no se guardó.
        onNotify?.(`❌ ${mensajeDeErrorDeComparacion(e, 'No se pudo guardar')}`);
        return;
      }

      // Transporte roto: no se sabe si el guardado ocurrió. Se relee la lista y se busca
      // **el par**, que es lo que decide el duplicado. No se usa el id de la comparación
      // como prueba: no se conoce antes de guardar.
      //
      // [C.1.D.2 · R1] Se separan dos cosas que antes iban juntas:
      //
      //  - **Registrar** la duda: pertenece al par del intento original y ocurre siempre,
      //    mientras el hook siga montado. Antes se exigía `tokenDelIntento` y
      //    `claveDelIntento`, así que cambiar de selección o cerrar la tarjeta durante el
      //    guardado hacía que la incertidumbre **real** nunca llegara a registrarse: volver
      //    a la pareja permitía reintentar un guardado cuyo resultado no constaba.
      //  - **Avisar**: el aviso es para la selección vigente. Si el usuario ya está en otra
      //    pareja, no se le contamina con la duda de una ajena; la duda queda registrada y
      //    se presentará cuando vuelva a esa pareja.
      const registrarDuda = (estado: EstadoDelGuardadoPerdido) => {
        marcarDuda(parDelIntento, estado);
      };

      /** ¿La selección visible sigue siendo la del intento? Solo decide si se avisa. */
      const seleccionSigueVisible = () =>
        tokenDelIntento === tokenVigente.current && claveDelIntento === claveActual;

      const avisarSiSigueVisible = (mensaje: string) => {
        if (seleccionSigueVisible()) onNotify?.(mensaje);
      };

      try {
        // Se relee **por el mismo camino** que el resto del listado: así esta lectura
        // también respeta el token y no puede pisar a una más reciente.
        const lista = await refreshSaved();
        if (lista == null) throw new Error('relectura fallida');
        const guardada = lista.some(
          (item) =>
            claveDePar(item.comparison.baseline.id, item.comparison.test.id) === parDelIntento
        );
        if (guardada) {
          // Existe **una** comparación de este par. No se puede afirmar que sea la de este
          // intento: pudo guardarse antes, o con otra variable. Se informa de lo que
          // consta —hay una guardada— y se deja el intento sin confirmar.
          registrarDuda({ tipo: 'par_existente' });
          avisarSiSigueVisible(
            '⚠ Ya hay una comparación guardada de estas dos pruebas, pero no se pudo confirmar si es la de este intento.'
          );
          notifyComparisonsChanged();
        } else {
          // La lista no la tiene... pero el guardado podría seguir en curso y aparecer
          // después. No se afirma que no se guardó.
          registrarDuda({ tipo: 'desconocido' });
          avisarSiSigueVisible(
            '⚠ No se pudo confirmar si se guardó. Vuelve a abrir la lista antes de intentarlo de nuevo.'
          );
        }
      } catch {
        registrarDuda({ tipo: 'desconocido' });
        avisarSiSigueVisible(
          '⚠ No se pudo confirmar si se guardó, y la lista no se pudo releer. No es seguro repetirlo.'
        );
      }
    } finally {
      guardando.current = false;
      setSaving(false);
    }
  }, [
    confirmacion,
    isSaved,
    variableElegida,
    onNotify,
    refreshSaved,
    anotarConfirmado,
    claveActual,
    // [C.1.D.2 · R2] La duda del par y el par vigente forman parte de la decisión de
    // guardar. Sin estas dependencias el manejador cerraba sobre un mapa obsoleto y podía
    // iniciar un guardado que la duda debía bloquear.
    dudasPorPar,
    parActual,
    marcarDuda,
    limpiarDuda,
  ]);

  /** Descarta la vista previa vigente (el usuario cierra la tarjeta). */
  const clear = useCallback(() => {
    tokenVigente.current++;
    comparandoAhora.current = false;
    setComparando(false);
    setPeticion(null);
    setVistaPrevia(null);
    // [C.1.D.2 · D3] Cerrar la tarjeta **no** absuelve una duda de guardado: si se
    // borrara, cerrar y volver a evaluar la misma pareja eludiría la protección.
  }, []);

  return {
    /** Comparación evaluada vigente, o `null`. Sin evaluación no hay comparación. */
    comparison,
    /**
     * [C.1.D.2] Pide la evaluación de la selección actual. Solo desde el botón.
     *
     * No es `setState` disfrazado: el manejador es el único que llama a Rust.
     */
    comparar,
    /** Hay una evaluación en vuelo. Sirve para deshabilitar «Comparar». */
    comparando,
    /**
     * Hay una evaluación vigente para la selección actual.
     *
     * Es la condición del botón «Comparar»: ya hay resultado, así que volver a pulsar no
     * aporta nada. `false` mientras la selección haya cambiado, porque la vista previa
     * se descarta por clave.
     */
    hayResultadoVigente: comparison != null && claveActual != null && peticion?.clave === claveActual,
    /** La evaluación que la interfaz debe presentar, o `null`. */
    evaluacion: confirmacion?.evaluacion ?? null,
    /** Lo que hay que devolver al guardar. */
    confirmacion,
    isSaved,
    saving,
    save,
    clear,
    /** Resultado de un guardado cuya respuesta se perdió. `null` = no hubo pérdida. */
    guardadoPerdido,
  };
}

/**
 * ¿El fallo puede ser de transporte, es decir, podría el guardado haber ocurrido?
 *
 * Los errores del contrato (`ErrorDeEvaluacion`) llevan `tipo` y **afirman** un resultado
 * del origen: si llegó un rechazo, el guardado no ocurrió. Un error de invocación (IPC
 * caído, ventana cerrada, timeout) no dice nada sobre el disco.
 */
function esErrorDeTransporte(e: unknown): boolean {
  return !esErrorDeEvaluacion(e);
}

function esErrorDeEvaluacion(e: unknown): e is ErrorDeEvaluacion {
  if (typeof e !== 'object' || e == null) return false;
  const tipo = (e as { tipo?: unknown }).tipo;
  return (
    tipo === 'confirmacion_rechazada' ||
    tipo === 'grabacion_inexistente' ||
    tipo === 'identificador_ambiguo' ||
    tipo === 'comparacion_ya_existente' ||
    tipo === 'identidad_no_comparable' ||
    tipo === 'lectura_fallida' ||
    tipo === 'escritura_fallida'
  );
}

/**
 * Mensaje para el usuario a partir del **discriminante**, no del texto libre.
 *
 * Un `confirmacion_rechazada` por obsolescencia no es un error del usuario: es que los
 * datos cambiaron, y lo que toca es repetir la vista previa.
 */
function mensajeDeErrorDeComparacion(e: unknown, prefijo: string): string {
  if (!esErrorDeEvaluacion(e)) {
    return typeof e === 'string' ? `${prefijo}: ${e}` : `${prefijo}: ${String(e)}`;
  }
  switch (e.tipo) {
    case 'confirmacion_rechazada':
      if (e.motivo === 'entradas_cambiadas' || e.motivo === 'evaluacion_no_corresponde') {
        return 'La vista previa ya no corresponde a los datos actuales. Vuelve a comparar antes de guardar; no se guardó nada.';
      }
      if (e.motivo === 'significado_cambiado') {
        // Los datos son los mismos: lo que cambió son las reglas con las que se
        // interpretan (por ejemplo, una evaluación V1 cuando la vigente es V2). Reintentar
        // la misma confirmación volvería a fallar, así que la salida es pedir una
        // evaluación nueva repitiendo la comparación. Se dice sin hablar de «recálculo»,
        // que sonaría a que el problema son los datos.
        return 'La evaluación guardada se hizo con una interpretación que ya no está vigente. Vuelve a comparar para obtener una evaluación actual; no se guardó nada.';
      }
      return `${prefijo}: la confirmación no coincide con el recálculo (${e.motivo}). No se guardó nada.`;
    case 'grabacion_inexistente':
      return `${prefijo}: alguna de las dos grabaciones ya no existe.`;
    case 'identificador_ambiguo':
      return `${prefijo}: el identificador corresponde a varias grabaciones, así que no se puede saber cuál evaluar.`;
    case 'comparacion_ya_existente':
      return 'Esta comparación ya está guardada en Comparaciones.';
    case 'identidad_no_comparable':
      // El motivo lo redacta Rust, que distingue «no está acreditada» de «es otro juego».
      // Aquí no se deduce nada del texto: se muestra tal cual y no se reescribe el prefijo
      // como si fuera un fallo de lectura, porque el archivo está intacto.
      return e.mensaje;
    case 'lectura_fallida':
      return `${prefijo}: no se pudo leer ${e.archivo}.`;
    case 'escritura_fallida':
      return `${prefijo}: no se pudo escribir. ${e.mensaje}`;
  }
}

/**
 * ¿Se puede ofrecer el botón de guardar?
 *
 * Con el resultado en duda no se ofrece. Cubre dos casos distintos:
 *
 * - `desconocido`: no consta si se guardó. Repetir podría chocar con el duplicado.
 * - `par_existente`: hay una guardada de estas dos pruebas. No se sabe si es la de este
 *   intento, así que repetir añadiría una segunda comparación del mismo par sin que el
 *   usuario haya podido distinguirlas.
 */
export function puedeGuardar(estado: {
  confirmacion: ConfirmacionDeVistaPrevia | null;
  isSaved: boolean;
  saving: boolean;
  guardadoPerdido: EstadoDelGuardadoPerdido | null;
}): boolean {
  if (estado.confirmacion == null) return false;
  if (estado.saving) return false;
  if (estado.guardadoPerdido != null) return false;
  return !estado.isSaved;
}
