import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api } from '../lib/api';
import type { ConfirmacionDeVistaPrevia } from '../lib/api';
import type {
  Benchmark,
  EvaluacionGlobal,
  FallaDeGrupo,
  GroupComparison,
  IdentidadParaFicha,
  LadoDeGrupo,
} from '../lib/types';

/**
 * Selección **explícita** de los dos grupos de una comparación de grupos.
 *
 * Antes la pantalla partía el historial en dos mitades por su cuenta (las antiguas contra
 * las recientes). Ese reparto automático no es una decisión del usuario y, peor, cambia
 * solo cuando se guarda una grabación nueva: el mismo par de pruebas pasaba a estar en
 * lados distintos sin que nadie lo pidiera. Aquí el usuario marca qué grabaciones son la
 * referencia y cuáles la candidata, y nada se elige por él.
 *
 * Lo que **no** se hace aquí:
 *
 * - No se decide identidad, elegibilidad ni suficiencia: eso es de Rust
 *   (`resolver_grupos_de_comparacion` y `stats::compare_groups`). La interfaz solo
 *   transporta el resultado y su código de error.
 * - No se persiste nada. La selección vive en memoria y se pierde al cerrar la ventana;
 *   un grupo guardado envejecería como una conclusión, y no lo es.
 * - No se reordena ni se reinterpreta lo que responde el backend.
 *
 * La deducción de qué grabaciones ya no existen la hace [`idsVigentes`] antes de pedir
 * nada: si una prueba seleccionada se borra, la selección se limpia en vez de mandar un
 * identificador que ya no está.
 */

/** Selección viva: dos listas de ids, en el orden en que se marcaron. */
export interface SeleccionDeGrupos {
  referencia: string[];
  candidata: string[];
}

const VACIA: SeleccionDeGrupos = { referencia: [], candidata: [] };

/**
 * Estado de la consulta de identidad, tal como lo tiene la superficie.
 *
 * [C.1.D.2 · R4] Lo mantiene la vista (es quien llama a `identidadesDelHistorial`); el
 * hook lo recibe para no confundir «esperando» con «la consulta falló».
 */
export type EstadoDeConsultaDeIdentidad = 'pendiente' | 'resuelta' | 'fallida';

/**
 * Qué pide una evaluación **explícita**.
 *
 * [C.1.D.2] El coordinador lo construye: si la composición es 1+1 se pide por el camino
 * individual (`compare_benchmarks_evaluada`); si no, por el de grupos
 * (`compare_benchmark_groups`). El hook no decide la cardinalidad: solo ejecuta lo que se
 * le pide, con el mismo ciclo de invalidación, generaciones y cerrojos para los dos.
 */
export type PeticionExplicita =
  | {
      camino: 'grupos';
    }
  | {
      camino: 'individual';
      /** La pareja **ordenada**: `antes` es la referencia y `despues` la candidata. */
      antesId: string;
      despuesId: string;
    };

/** Qué se puede afirmar del último intento de comparar. */
export type EstadoDeComparacion =
  | { tipo: 'sin_seleccion' }
  | { tipo: 'comparando' }
  /**
   * `filas` son las métricas por separado y `evaluacion` el estado global, **ambos**
   * calculados en Rust. Se guardan juntos porque un resultado sin su evaluación obligaría
   * a la interfaz a rehacer la agregación, que es justo lo que no debe hacer.
   */
  | {
      tipo: 'resultado';
      filas: GroupComparison[];
      evaluacion: EvaluacionGlobal | null;
    }
  /** El backend rechazó la selección con un **código**, no con un texto. */
  | { tipo: 'rechazada'; falla: FallaDeGrupo }
  /**
   * Vista previa **evaluada** del camino individual: comparación y evaluación juntas.
   *
   * [C.1.D.2] Se guardan como un bloque porque no existe una comparación sin evaluación: la
   * confirmación es lo que Rust devuelve y lo que hay que presentar y, si procede, guardar.
   */
  | { tipo: 'individual'; confirmacion: ConfirmacionDeVistaPrevia }
  /** El rechazo del camino individual, ya tipado (`ErrorDeEvaluacion`). */
  | { tipo: 'rechazada_individual'; error: unknown };

/**
 * Descarta los ids que ya no están en el historial y los que se repiten.
 *
 * Se aplica al leer la selección y también al comparar: una grabación borrada deja de
 * formar parte del grupo sin dejar un identificador colgando.
 */
export function idsVigentes(ids: string[], disponibles: Set<string>): string[] {
  const vistos = new Set<string>();
  const fuera: string[] = [];
  for (const id of ids) {
    if (!disponibles.has(id) || vistos.has(id)) continue;
    vistos.add(id);
    fuera.push(id);
  }
  return fuera;
}

/** La misma grabación no puede estar en los dos lados: se queda en el lado indicado. */
export function sinSolapar(
  seleccion: SeleccionDeGrupos,
  lado: LadoDeGrupo
): SeleccionDeGrupos {
  const otro: LadoDeGrupo = lado === 'referencia' ? 'candidata' : 'referencia';
  // La grabación se queda en el lado que se acaba de marcar: es del **otro** del que hay
  // que sacarla. Filtrar `lado` conservaría la que el usuario venía a quitar.
  const enEste = new Set(seleccion[lado]);
  return {
    ...seleccion,
    [otro]: seleccion[otro].filter((id) => !enEste.has(id)),
  } as SeleccionDeGrupos;
}

export interface ResultadoDeSeleccion {
  seleccion: SeleccionDeGrupos;
  /** Cambia de lado o entra/sale del grupo. */
  alternar: (id: string, lado: LadoDeGrupo) => void;
  /** Quita el id del grupo donde esté, sin importar el lado. */
  quitar: (id: string) => void;
  limpiar: () => void;
  /**
   * Descarta el resultado presentado **sin** limpiar la selección.
   *
   * [C.1.D.2 · U2] Es el gesto de «cerrar la tarjeta», que pertenece al dueño de la
   * evaluación. No borra las dudas de guardado: esas son del par.
   */
  descartarResultado: () => void;
  /** Void = todavía no hay respuesta; `null` explícito no existe: se usa el estado. */
  estado: EstadoDeComparacion;
  /**
   * ¿Hay una selección completa y **acreditada hoy** que se pueda comparar?
   *
   * [C.1.D.2] Es la condición del botón «Comparar». Exige acreditación vigente: durante
   * una recarga de identidades no se puede iniciar una comparación nueva.
   */
  /** ¿Hay una selección completa y **acreditada** ahora mismo? Sin acreditación no se inicia nada. */
  puedeComparar: boolean;
  /**
   * ¿Se está esperando la identidad de algo seleccionado?
   *
   * [C.1.D.2 · R4] Se deriva del estado **explícito** de la consulta, no de la ausencia de
   * fichas: «consultando» y «la consulta falló» son cosas distintas y la interfaz lo dice.
   */
  esperandoIdentidad: boolean;
  /**
   * Pide la evaluación de la selección actual. **Único** camino de evaluación.
   *
   * Devuelve `false` sin llamar a Rust si no hay selección completa o si ya hay una
   * evaluación en vuelo. Lo invoca el manejador del botón, nunca un efecto.
   */
  ejecutar: () => boolean;
  /**
   * Pide la evaluación con los argumentos que el coordinador decida.
   *
   * [C.1.D.2] Lo usa `useComparacionUnificada` para lanzar el camino **individual** desde
   * el mismo botón sin duplicar el ciclo de invalidación, generaciones y cerrojos.
   */
  ejecutarCon: (peticion: PeticionExplicita) => boolean;
  /** Hay una evaluación en vuelo. Sirve para deshabilitar «Comparar». */
  comparando: boolean;
  /** Hay un resultado vigente para la composición seleccionada hoy. */
  hayResultadoVigente: boolean;
  /** Id marcado y luego descartado por haber dejado de ser comparable. */
  descartados: string[];
}

/**
 * Hook compartido por las dos superficies que comparan grupos.
 *
 * Existe para que la ventana del juego y la pestaña de benchmarks no puedan dar dos
 * veredictos distintos de los mismos datos: la regla de selección y la de pedir la
 * comparación son una sola.
 */
export function useSeleccionDeGrupos(
  benchmarks: Benchmark[],
  /**
   * Identidad resuelta por Rust (`identidadesDelHistorial`).
   *
   * Solo se puede seleccionar lo que Rust declara `comparable === true`. Una respuesta
   * ausente, incompleta o fallida deja la grabación **no** seleccionable: no se asume
   * `true` cuando falta el dato.
   */
  identidades?: Record<string, IdentidadParaFicha> | null,
  /**
   * Estado **explícito** de la consulta de identidad.
   *
   * [C.1.D.2 · R4] Antes el hook solo recibía el mapa, así que «no hay ficha» era
   * indistinguible entre tres situaciones muy distintas: una recarga en curso, una
   * consulta que **falló**, y una respuesta que omitió una identidad esperada. Las tres
   * dejaban el mapa sin la entrada, de modo que una consulta fallida se presentaba
   * indefinidamente como «consultando…».
   *
   *  - `pendiente`: hay consulta en vuelo. No se acredita nada y no se afirma pérdida.
   *  - `resuelta`: Rust contestó; lo que falte en el mapa es **respuesta**, no espera.
   *  - `fallida`: la consulta falló. No acredita y **no** destruye por sí sola una
   *    selección anterior: solo impide iniciar o guardar.
   */
  consulta: EstadoDeConsultaDeIdentidad = 'resuelta'
): ResultadoDeSeleccion {
  const [seleccion, setSeleccion] = useState<SeleccionDeGrupos>(VACIA);
  const [estado, setEstado] = useState<EstadoDeComparacion>({
    tipo: 'sin_seleccion',
  });

  /** Hay una evaluación en vuelo (para la interfaz). */
  const [comparando, setComparando] = useState(false);

  // Seleccionables = existen **y** Rust las declara comparables. Ausencia ⇒ no.
  const disponibles = useMemo(() => {
    const s = new Set<string>();
    for (const b of benchmarks) {
      if (identidades?.[b.id]?.comparable === true) s.add(b.id);
    }
    return s;
  }, [benchmarks, identidades]);

  /**
   * ¿Hay **respuesta de identidad** para todos los miembros de la selección?
   *
   * [C.1.D.2 · D1] Distingue «acreditado» de «todavía no sé»:
   *
   *  - `null`/`undefined` en el mapa = **no hay ficha**: respuesta incompleta. **No** es
   *    una pérdida de elegibilidad y no autoriza a purgar nada.
   *  - ficha con `comparable !== true` = **pérdida confirmada** por Rust.
   *
   * Sin esta distinción, un mapa vacío durante una recarga se leía como «nada es
   * comparable» y destruía la selección y el resultado, que es el defecto D1.
   *
   * [C.1.D.2 · R4] Durante una consulta `pendiente` la falta de ficha es espera, no
   * respuesta: no acredita. Con la consulta `fallida` o `resuelta`, la falta de ficha es
   * una respuesta (negativa) y tampoco acredita. En los tres casos el resultado es el
   * mismo —sin acreditación—, pero lo que la interfaz **dice** es distinto, y por eso el
   * estado de la consulta se recibe aparte.
   */
  const hayRespuestaParaTodo = useMemo(() => {
    const ids = [...seleccion.referencia, ...seleccion.candidata];
    if (ids.length === 0) return true;
    // Una consulta en vuelo (o fallida) no es respuesta: ninguna identidad consta.
    if (consulta !== 'resuelta') return false;
    return ids.every((id) => identidades?.[id] != null);
  }, [seleccion, identidades, consulta]);

  /**
   * **Selección del usuario**, filtrada solo por lo que está **confirmado**: la grabación
   * desapareció del historial o Rust dice que ya no es comparable.
   *
   * [C.1.D.2 · D1] Deliberadamente **no** se filtra por `disponibles`. Filtrar por
   * acreditación actual era lo que hacía desaparecer la selección durante una recarga.
   * Una recarga pendiente no es evidencia de nada, así que no quita nada de la vista.
   */
  const referencia = useMemo(() => {
    const enHistorial = new Set(benchmarks.map((b) => b.id));
    return seleccion.referencia.filter((id) => {
      if (!enHistorial.has(id)) return false;
      const ficha = identidades?.[id];
      return ficha == null || ficha.comparable === true;
    });
  }, [seleccion.referencia, benchmarks, identidades]);

  const candidata = useMemo(() => {
    const enHistorial = new Set(benchmarks.map((b) => b.id));
    return seleccion.candidata.filter((id) => {
      if (!enHistorial.has(id)) return false;
      const ficha = identidades?.[id];
      return ficha == null || ficha.comparable === true;
    });
  }, [seleccion.candidata, benchmarks, identidades]);

  /**
   * Descartes **confirmados**, nunca los que solo esperan respuesta.
   *
   * [C.1.D.2 · D1] Durante una recarga el mapa está vacío, pero eso no confirma que la
   * grabación haya dejado de ser comparable: no se anuncia como descartada.
   */
  const descartados = useMemo(() => {
    const enHistorial = new Set(benchmarks.map((b) => b.id));
    const fuera = new Set<string>();
    for (const id of [...seleccion.referencia, ...seleccion.candidata]) {
      if (!enHistorial.has(id)) {
        fuera.add(id);
        continue;
      }
      const ficha = identidades?.[id];
      if (ficha != null && ficha.comparable !== true) fuera.add(id);
    }
    return [...fuera];
  }, [seleccion, benchmarks, identidades]);

  /**
   * Lo que ya no puede seguir marcado, según evidencia **definitiva**.
   *
   * `existe en el historial y Rust dice que no es comparable`, o `ya no está en el
   * historial`. Una ficha ausente **no** entra aquí: es recarga, no pérdida.
   */
  const confirmadosNoElegibles = useMemo(() => {
    const enHistorial = new Set(benchmarks.map((b) => b.id));
    const fuera = new Set<string>();
    for (const id of [...seleccion.referencia, ...seleccion.candidata]) {
      if (!enHistorial.has(id)) {
        fuera.add(id);
        continue;
      }
      const ficha = identidades?.[id];
      if (ficha != null && ficha.comparable !== true) fuera.add(id);
    }
    return fuera;
  }, [seleccion, benchmarks, identidades]);

  /**
   * Purga el estado interno de lo que dejó de ser elegible.
   *
   * La selección efectiva (`referencia`/`candidata`) ya se filtra al leer, pero el estado
   * interno conservaba el id: al recuperar la comparabilidad volvía a aparecer marcado, sin
   * que el usuario lo hubiera pedido. Aquí se olvida de verdad.
   *
   * Solo ante **pérdida confirmada**. Una recarga en curso no borra selecciones válidas.
   */
  useEffect(() => {
    if (confirmadosNoElegibles.size === 0) return;
    setSeleccion((actual) => {
      const referencia = actual.referencia.filter(
        (x) => !confirmadosNoElegibles.has(x)
      );
      const candidata = actual.candidata.filter(
        (x) => !confirmadosNoElegibles.has(x)
      );
      if (
        referencia.length === actual.referencia.length &&
        candidata.length === actual.candidata.length
      ) {
        return actual;
      }
      return { referencia, candidata };
    });
  }, [confirmadosNoElegibles]);

  /**
   * Clave de **la composición seleccionada**.
   *
   * [C.1.D.2] Ya no incluye el historial completo. Antes sí, y eso hacía dos cosas malas:
   * re-evaluar cuando se guardaba una grabación ajena a los grupos, e invalidar un
   * resultado válido por un cambio que no lo tocaba. La composición seleccionada es lo
   * único que el resultado representa.
   */
  const clave = useMemo(
    () => JSON.stringify([referencia, candidata]),
    [referencia, candidata]
  );

  /**
   * Generación de la solicitud vigente.
   *
   * Comparar solo la clave **no basta**: en A→B→A la tercera selección tiene exactamente
   * la misma clave que la primera, así que una respuesta tardía de la primera pasaría el
   * filtro y pisaría el resultado de la actual. Un contador que solo avanza distingue
   * **solicitudes**, no contenidos: cada petición se queda con el número que había al
   * lanzarse y solo se acepta si sigue siendo el vigente al volver.
   */
  const generacion = useRef(0);

  /** Cerrojo síncrono: dos clics en el mismo tick no pueden lanzar dos evaluaciones. */
  const ejecutandoAhora = useRef(false);

  /** Composición que el usuario pidió evaluar, o `null` si no ha pedido nada. */
  const [peticion, setPeticion] = useState<{ clave: string } | null>(null);

  /**
   * ¿Hay **acreditación vigente** para toda la selección?
   *
   * [C.1.D.2 · D1] No basta con que el id aparezca en `disponibles`: hace falta que haya
   * **respuesta** para cada miembro, y que esa respuesta lo acredite. Una ficha ausente es
   * recarga pendiente, no elegibilidad. Se comprueban las dos cosas para que una ficha
   * antigua tampoco sirva de autorización: la acreditación se deriva del mapa de identidad
   * **actual**, que la vista reemplaza en cada consulta.
   */
  const seleccionAcreditada =
    referencia.length > 0 &&
    candidata.length > 0 &&
    hayRespuestaParaTodo &&
    referencia.every((id) => disponibles.has(id)) &&
    candidata.every((id) => disponibles.has(id));

  const puedeComparar = seleccionAcreditada && !comparando;

  /**
   * ¿Se está esperando la identidad de algo seleccionado?
   *
   * [C.1.D.2 · R4] Se deriva del estado **explícito** de la consulta, no de la ausencia de
   * fichas: «consultando» y «la consulta falló» son cosas distintas y la interfaz las dice
   * de forma distinta. Sin selección no hay nada que esperar.
   */
  const esperandoIdentidad =
    consulta === 'pendiente' && (referencia.length > 0 || candidata.length > 0);

  /**
   * Invalidación **sin** evaluación, y conservación de lo que sigue vigente.
   *
   * Cambiar la composición seleccionada deja obsoleto el resultado que ya no la
   * representa; se vuelve a `sin_seleccion` y **no** se pide nada. Si la composición no
   * cambia, aquí no se toca nada: un resultado válido sobrevive a una actualización ajena
   * (incluida una recarga de identidades, que no cambia la composición).
   */
  useEffect(() => {
    if (peticion != null && peticion.clave !== clave) {
      generacion.current += 1;
      ejecutandoAhora.current = false;
      setComparando(false);
      setPeticion(null);
      // [C.1.D.2 · D2] El estado expuesto no puede seguir siendo el de la composición
      // anterior. Se oculta **al instante**, no cuando llegue otra respuesta, y **sin**
      // lanzar una evaluación nueva.
      setEstado({ tipo: 'sin_seleccion' });
    }
  }, [clave, peticion]);

  /**
   * Cuando la selección deja de estar **completa**, el estado lo dice.
   *
   * [C.1.D.2 · D1] Solo se mira que haya algo en los dos lados, **no** la acreditación.
   * Antes se exigía acreditación y por eso una recarga de identidades borraba un resultado
   * que seguía representando la composición vigente. `puedeComparar` es la condición que
   * sí exige acreditación, y es la que gobierna si se puede **iniciar** algo o guardar.
   *
   * Solo cambia la presentación del estado; no lanza ninguna petición.
   */
  useEffect(() => {
    if (referencia.length === 0 || candidata.length === 0) {
      setEstado((actual) =>
        actual.tipo === 'sin_seleccion' ? actual : { tipo: 'sin_seleccion' }
      );
    }
  }, [referencia, candidata]);

  /**
   * Ejecuta la evaluación que se le pide. **Único** camino de evaluación del selector.
   *
   * Todo se comprueba de forma síncrona antes de tocar la red: hay selección completa y
   * acreditada, y no hay otro intento en curso. Lo invoca el manejador del botón
   * «Comparar» de cada superficie, nunca un efecto que observe el estado.
   *
   * [C.1.D.2] Dos caminos, **un solo** ciclo de invalidación:
   *
   *  - `grupos`: `compare_benchmark_groups` con la selección entera.
   *  - `individual`: `compare_benchmarks_evaluada` con **la pareja 1+1**. Se pide aquí, y
   *    no en `useComparison`, para que generaciones, cerrojos y clave de composición sean
   *    los mismos; si cada camino llevara su propio token, una respuesta tardía de uno
   *    podría presentarse sobre la composición vigente del otro.
   *
   * En los dos, la respuesta solo se acepta si su generación sigue vigente: así se
   * descartan las de otra composición y las de la **misma** composición pedida dos veces
   * (A→B→A), que la clave por sí sola no distingue.
   */
  /**
   * ¿Se puede iniciar **esta** petición ahora mismo?
   *
   * [C.1.D.2] Las tres condiciones se nombran juntas para que el camino de ejecución se lea
   * como lo que es —«se comprueba, se congela y se pide»— y no como una cadena de salidas
   * tempranas donde es fácil que una se pierda al añadir otro camino.
   *
   *  - Hay selección completa y **acreditada** hoy.
   *  - No hay otro intento en curso (cerrojo síncrono).
   *  - El camino individual exige una pareja **exacta**: nunca se entrega el primer miembro
   *    de una lista más larga, porque eso evaluaría otra cosa que la seleccionada y la
   *    tarjeta lo presentaría como si fuera suya.
   */
  const puedeIniciar = useCallback(
    (camino: PeticionExplicita['camino']) =>
      seleccionAcreditada &&
      !ejecutandoAhora.current &&
      (camino === 'grupos' || (referencia.length === 1 && candidata.length === 1)),
    [seleccionAcreditada, referencia, candidata]
  );

  const ejecutarCon = useCallback(
    (peticionExplicita: PeticionExplicita) => {
      if (!puedeIniciar(peticionExplicita.camino)) return false;

      const refDelIntento = referencia;
      const candDelIntento = candidata;
      const claveDelIntento = clave;

      generacion.current += 1;
      const mia = generacion.current;
      ejecutandoAhora.current = true;
      setComparando(true);
      setPeticion({ clave: claveDelIntento });
      setEstado({ tipo: 'comparando' });

      const vigente = () => generacion.current === mia;

      (async () => {
        try {
          if (peticionExplicita.camino === 'individual') {
            const r = await api.compareBenchmarksEvaluada(
              peticionExplicita.antesId,
              peticionExplicita.despuesId,
              null
            );
            if (!vigente()) return;
            // La vista previa evaluada trae comparación **y** evaluación: se guardan
            // juntas, igual que en el camino de grupos. Sin evaluación no hay comparación.
            setEstado({
              tipo: 'individual',
              confirmacion: r,
            });
            return;
          }

          const r = await api.compareBenchmarkGroups(refDelIntento, candDelIntento);
          if (!vigente()) return;
          // La evaluación llega ya decidida; aquí solo se transporta junto a las métricas.
          setEstado({
            tipo: 'resultado',
            filas: r.metricas,
            evaluacion: r.evaluacion ?? null,
          });
        } catch (e) {
          // Un error obsoleto no se pinta.
          if (!vigente()) return;
          // El error llega **tipado**: se lee su discriminante, no el texto del mensaje.
          if (peticionExplicita.camino === 'individual') {
            setEstado({ tipo: 'rechazada_individual', error: e });
            return;
          }
          const falla = e as FallaDeGrupo;
          setEstado({ tipo: 'rechazada', falla });
        } finally {
          // Solo el intento vigente libera el cerrojo: uno antiguo que termina tarde no
          // puede desbloquear una comparación más reciente.
          if (generacion.current === mia) {
            ejecutandoAhora.current = false;
            setComparando(false);
          }
        }
      })();

      return true;
    },
    [puedeIniciar, clave]
  );

  /** Atajo del camino de grupos: lo que usa el botón cuando la cardinalidad no es 1+1. */
  const ejecutar = useCallback(
    () => ejecutarCon({ camino: 'grupos' }),
    [ejecutarCon]
  );

  /** Desmontaje: la respuesta que llegue después no se acepta ni se pinta. */
  useEffect(() => {
    return () => {
      generacion.current += 1;
      ejecutandoAhora.current = false;
    };
  }, []);

  const alternar = useCallback(
    (id: string, lado: LadoDeGrupo) => {
      setSeleccion((actual) => {
        const yaEstaba = actual[lado].includes(id);
        // Quitar siempre se permite: sacar algo nunca puede autorizar una comparación.
        // Añadir exige que **hoy** sea elegible. Sin esta comprobación, marcar un id no
        // autorizado lo metía en el estado interno y reaparecía al volverse comparable.
        if (!yaEstaba && !disponibles.has(id)) return actual;
        const enEseLado = yaEstaba
          ? actual[lado].filter((x) => x !== id)
          : [...actual[lado], id];
        return sinSolapar({ ...actual, [lado]: enEseLado }, lado);
      });
    },
    [disponibles]
  );

  const quitar = useCallback((id: string) => {
    setSeleccion((actual) => ({
      referencia: actual.referencia.filter((x) => x !== id),
      candidata: actual.candidata.filter((x) => x !== id),
    }));
  }, []);

  const limpiar = useCallback(() => setSeleccion(VACIA), []);

  /**
   * Descarta el resultado **sin** tocar la selección.
   *
   * [C.1.D.2 · U2] Cerrar la tarjeta tiene que cerrar el resultado que se está pintando, y
   * quien lo pinta es este hook, no `useComparison`. Antes se llamaba a `clear()` del hook de
   * guardado, que limpia **su** estado: la tarjeta seguía ahí porque su dueño no se había
   * enterado.
   *
   * Lo que hace: suelta la petición (para que una respuesta en vuelo no se acepte al
   * llegar) e invalida la generación, así que lo presentado deja de ser vigente en el mismo
   * evento y no reaparece en un render posterior. La selección **se conserva**: cerrar una
   * tarjeta no es deseleccionar, y volver a pulsar «Comparar» produce un resultado nuevo.
   *
   * Lo que **no** hace: borrar dudas de guardado. Esas son del par, viven en el otro hook y
   * no dependen de que se esté mostrando el resultado.
   */
  const descartarResultado = useCallback(() => {
    generacion.current += 1;
    ejecutandoAhora.current = false;
    setComparando(false);
    setPeticion(null);
    setEstado({ tipo: 'sin_seleccion' });
  }, []);

  // [C.1.D.2 · R6] El estado que ven los consumidores no puede representar una composición
  // distinta de la vigente. La limpieza ocurría en un efecto, así que entre el cambio de
  // composición y su ejecución `estado` seguía siendo el resultado —o el error— de la
  // anterior: un render mostraba una evaluación que ya no correspondía a lo seleccionado.
  // Se filtra aquí, en un punto único, en lugar de repetir la comprobación en cada consumo.
  //
  // [C.1.D.2 · R6 ampliado] Se filtran **resultados y rechazos**. Antes solo se filtraba
  // `resultado`, así que un `rechazada` de una composición anterior sobrevivía hasta que el
  // efecto de limpieza llegaba a ejecutarse. Un aviso es también una afirmación sobre lo
  // seleccionado: si describe otra composición, no se puede presentar.
  const vigenteParaLaClave = peticion != null && peticion.clave === clave;
  const estadoVisible: EstadoDeComparacion =
    (estado.tipo === 'resultado' ||
      estado.tipo === 'individual' ||
      estado.tipo === 'rechazada' ||
      estado.tipo === 'rechazada_individual') &&
    !vigenteParaLaClave
      ? { tipo: 'sin_seleccion' }
      : estado;

  return {
    seleccion: { referencia, candidata },
    alternar,
    quitar,
    limpiar,
    descartarResultado,
    estado: estadoVisible,
    puedeComparar,
    esperandoIdentidad,
    ejecutar,
    ejecutarCon,
    comparando,
    hayResultadoVigente:
      (estado.tipo === 'resultado' || estado.tipo === 'individual') && vigenteParaLaClave,
    descartados,
  };
}

export type { LadoDeGrupo };
