import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api } from '../lib/api';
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
  | { tipo: 'rechazada'; falla: FallaDeGrupo };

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
  /** Void = todavía no hay respuesta; `null` explícito no existe: se usa el estado. */
  estado: EstadoDeComparacion;
  /** ¿Hay algo que comparar? Sin selección válida no se llama al backend. */
  puedeComparar: boolean;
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
  identidades?: Record<string, IdentidadParaFicha> | null
): ResultadoDeSeleccion {
  const [seleccion, setSeleccion] = useState<SeleccionDeGrupos>(VACIA);
  const [estado, setEstado] = useState<EstadoDeComparacion>({
    tipo: 'sin_seleccion',
  });

  // Seleccionables = existen **y** Rust las declara comparables. Ausencia ⇒ no.
  const disponibles = useMemo(() => {
    const s = new Set<string>();
    for (const b of benchmarks) {
      if (identidades?.[b.id]?.comparable === true) s.add(b.id);
    }
    return s;
  }, [benchmarks, identidades]);

  // Sólo los ids que existen hoy. Si se borra una grabación seleccionada, deja de contar
  // sin esperar a que el usuario toque nada.
  const referencia = useMemo(
    () => idsVigentes(seleccion.referencia, disponibles),
    [seleccion.referencia, disponibles]
  );
  const candidata = useMemo(
    () => idsVigentes(seleccion.candidata, disponibles),
    [seleccion.candidata, disponibles]
  );

  // Los que estuvieron marcados y ya no valen: se dice cuáles, para no quitarlos en
  // silencio. No se recuerda lo ya olvidado.
  const descartados = useMemo(() => {
    const fuera = new Set<string>();
    for (const id of [...seleccion.referencia, ...seleccion.candidata]) {
      if (!disponibles.has(id)) fuera.add(id);
    }
    return [...fuera];
  }, [seleccion, disponibles]);

  /**
   * Lo que ya no puede seguir marcado, según evidencia **actual**.
   *
   * `pierdenComparabilidad` = existe en el historial y Rust dice que no es comparable.
   * `desaparecidos` = ya no está en el historial.
   *
   * Se distinguen de «todavía no hay identidades»: con el mapa vacío durante una recarga
   * `noAutorizados` contendría todo, pero no se ha confirmado que nada haya perdido la
   * comparabilidad, así que **no** se purga.
   */
  const confirmadosNoElegibles = useMemo(() => {
    const enHistorial = new Set(benchmarks.map((b) => b.id));
    const fuera = new Set<string>();
    for (const id of [...seleccion.referencia, ...seleccion.candidata]) {
      if (!enHistorial.has(id)) {
        fuera.add(id);
        continue;
      }
      // Hay respuesta de Rust para esa grabación y dice que no es comparable.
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
   * Clave que invalida resultados anteriores.
   *
   * Incluye la selección **vigente** y la lista de grabaciones disponibles: cambiar de
   * juego (otro historial) o borrar una prueba cambia la clave y con ella el resultado.
   * Se serializa con `JSON.stringify` para que dos ids no puedan confundirse al unirse.
   */
  const clave = useMemo(
    () => JSON.stringify([referencia, candidata, benchmarks.map((b) => b.id)]),
    [referencia, candidata, benchmarks]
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

  const puedeComparar = referencia.length > 0 && candidata.length > 0;

  useEffect(() => {
    // Cada pasada por el effect abre una generación nueva, aunque la clave sea la misma.
    generacion.current += 1;
    const mia = generacion.current;

    if (!puedeComparar) {
      setEstado({ tipo: 'sin_seleccion' });
      return;
    }

    setEstado({ tipo: 'comparando' });

    // Una respuesta solo se atiende si su generación sigue siendo la vigente. Así se
    // descartan tanto las de una selección distinta como las de la **misma** selección
    // pedida dos veces (A→B→A), que la clave por sí sola no distingue.
    const vigente = () => generacion.current === mia;

    (async () => {
      try {
        const r = await api.compareBenchmarkGroups(referencia, candidata);
        if (!vigente()) return;
        // La evaluación llega ya decidida; aquí solo se transporta junto a las métricas.
        setEstado({
          tipo: 'resultado',
          filas: r.metricas,
          evaluacion: r.evaluacion ?? null,
        });
      } catch (e) {
        if (!vigente()) return;
        // El error llega **tipado**: se lee su discriminante, no el texto del mensaje.
        const falla = e as FallaDeGrupo;
        setEstado({ tipo: 'rechazada', falla });
      }
    })();
    // `clave` resume la selección vigente y el historial: es la única dependencia real.
    // Incluir `referencia`/`candidata` (arrays nuevos en cada render) volvería a lanzar el
    // effect en bucle aunque nada hubiera cambiado.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [clave]);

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

  return {
    seleccion: { referencia, candidata },
    alternar,
    quitar,
    limpiar,
    estado,
    puedeComparar,
    descartados,
  };
}

export type { LadoDeGrupo };
