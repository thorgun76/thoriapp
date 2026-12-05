import { useCallback, useMemo, useRef } from 'react';
import type { Benchmark, IdentidadParaFicha } from '../lib/types';
import type {
  EstadoDeConsultaDeIdentidad,
  ResultadoDeSeleccion,
  SeleccionDeGrupos,
} from './useSeleccionDeGrupos';
import { useSeleccionDeGrupos } from './useSeleccionDeGrupos';

/**
 * Qué evaluación corresponde a una selección, según **cuántas** pruebas tiene cada lado.
 *
 * La cardinalidad es orquestación de **interfaz**: no decide si dos pruebas se pueden
 * comparar (eso es identidad, y lo resuelve Rust) ni qué significa el resultado (eso es
 * estadística, y también lo resuelve Rust). Decide **a qué comando** se le pregunta.
 *
 *  - `ninguna`: falta un lado, o alguno se repite. No se pregunta nada.
 *  - `individual`: exactamente una prueba por lado. Es la única forma en que una medición
 *    única se evalúa con el motor de comparación de dos grabaciones.
 *  - `grupos`: más de una en algún lado. Un conjunto no se evalúa como si fuera una pareja.
 *
 * La distinción importa porque los dos caminos **no** son intercambiables: con una prueba
 * por lado no hay repeticiones con las que estimar nada, así que evaluarlo como grupo sería
 * presentar una estadística que no existe. Y al revés: evaluar un conjunto como si fuera una
 * pareja perdería las repeticiones que el usuario sí ha aportado.
 */
export type OperacionDeSeleccion = 'ninguna' | 'individual' | 'grupos';

export function operacionDeSeleccion(seleccion: SeleccionDeGrupos): OperacionDeSeleccion {
  const { referencia, candidata } = seleccion;
  if (referencia.length === 0 || candidata.length === 0) return 'ninguna';
  if (referencia.length === 1 && candidata.length === 1) return 'individual';
  return 'grupos';
}

/**
 * ¿La evaluación individual de este par sigue describiendo la selección vigente?
 *
 * Se comprueba la **pareja exacta y orientada**, no la pertenencia: un par invertido, o una
 * selección más amplia que contenga esas dos pruebas, son otra composición y su evaluación
 * no es la de este resultado.
 */
export function parIndividualVigente(
  seleccion: SeleccionDeGrupos,
  antesId: string | null,
  despuesId: string | null
): boolean {
  if (antesId == null || despuesId == null) return false;
  return (
    seleccion.referencia.length === 1 &&
    seleccion.candidata.length === 1 &&
    seleccion.referencia[0] === antesId &&
    seleccion.candidata[0] === despuesId
  );
}

export interface OpcionesComparacionUnificada {
  /** Grabaciones del contexto que se van a poder marcar. */
  benchmarks: Benchmark[];
  /** Identidad resuelta por Rust. Gobierna qué es seleccionable. */
  identidades?: Record<string, IdentidadParaFicha> | null;
  /** Estado explícito de la consulta de identidad (R4). */
  consulta?: EstadoDeConsultaDeIdentidad;
  /**
   * Bloqueo externo: hay un **guardado en vuelo** en la superficie.
   *
   * [C.1.D.2] El guardado es del camino individual, pero bloquea **los dos** caminos: una
   * evaluación lanzada mientras se guarda alteraría el estado del que depende el
   * tratamiento de la respuesta del guardado, y el pendiente podría acabar asociado a otra
   * composición.
   */
  guardadoEnVuelo?: boolean;
}

export interface ComparacionUnificada {
  /** La selección y su seleccionador. Única fuente de verdad de lo marcado. */
  seleccion: ResultadoDeSeleccion;
  /** Qué camino correspondería **ahora** a la composición actual. Solo informa. */
  operacion: OperacionDeSeleccion;
  /** Pareja del camino individual, o `null` si la composición no es exactamente 1+1. */
  parIndividual: { antesId: string; despuesId: string } | null;
  /**
   * Pide la evaluación de la composición actual. **Único** gesto de evaluación.
   *
   * Devuelve `false` —sin llamar a Rust— si algún lado está vacío, si falta acreditación
   * vigente, si ya hay una evaluación o un guardado en vuelo, o si otra llamada en el mismo
   * tick ya lo pidió.
   */
  comparar: () => boolean;
  /** Hay una evaluación en vuelo (cualquiera de los dos caminos). */
  comparando: boolean;
  /** ¿Se puede ofrecer «Comparar» ahora mismo? */
  puedeComparar: boolean;
}

/**
 * Coordinador **único** de la comparación bajo demanda, compartido por las dos superficies.
 *
 * Existe para que Benchmarks y «Mis pruebas» no puedan discrepar en **cuándo** se evalúa ni
 * en **por qué camino**: la decisión de cardinalidad, el gesto que la dispara y la
 * invalidación viven en un solo sitio. Compone los mecanismos que ya existían
 * (`useSeleccionDeGrupos` para la selección, la acreditación y la invalidación;
 * `useComparison` para el ciclo de guardado) y **no** es un tercer motor: no decide
 * identidad, ni comparabilidad, ni evaluación, ni veredicto.
 *
 * Por qué el ciclo de evaluación individual vive en `useSeleccionDeGrupos` y no aquí: si el
 * camino individual llevara su propio contador de generación, una respuesta tardía suya
 * podría aceptarse sobre una composición que ya es de grupos (y al revés). Con una sola
 * clave de composición y una sola generación, cambiar de cardinalidad invalida **de hecho**
 * la evaluación anterior, en vez de solo ocultarla.
 *
 * `useComparison` sigue montado por la superficie que **guarda** (Benchmarks) y se alimenta
 * de `parIndividual`: nunca recibe un miembro suelto de una lista más larga, porque la
 * pareja solo existe cuando la cardinalidad es exactamente 1+1.
 */
export function useComparacionUnificada({
  benchmarks,
  identidades,
  consulta = 'resuelta',
  guardadoEnVuelo = false,
}: OpcionesComparacionUnificada): ComparacionUnificada {
  const seleccion = useSeleccionDeGrupos(benchmarks, identidades, consulta);

  const operacion = useMemo(
    () => operacionDeSeleccion(seleccion.seleccion),
    [seleccion.seleccion]
  );

  /**
   * Pareja del camino individual, **solo** cuando la composición es exactamente 1+1.
   *
   * [C.1.D.2] Nunca se toma el primer miembro de una lista más larga: eso evaluaría una
   * pareja distinta de la seleccionada y la tarjeta la presentaría como suya.
   */
  const parIndividual = useMemo(() => {
    if (operacion !== 'individual') return null;
    return {
      antesId: seleccion.seleccion.referencia[0],
      despuesId: seleccion.seleccion.candidata[0],
    };
  }, [operacion, seleccion.seleccion]);

  /** Cerrojo síncrono del gesto: dos clics en el mismo tick no pueden pedir dos cosas. */
  const pidiendoAhora = useRef(false);

  const puedeComparar =
    operacion !== 'ninguna' && seleccion.puedeComparar && !guardadoEnVuelo;

  const comparar = useCallback(() => {
    if (operacion === 'ninguna') return false;
    // [C.1.D.2 · R2] Con un guardado en vuelo no se inicia **ninguna** evaluación.
    if (guardadoEnVuelo) return false;
    // El cerrojo del hook cubre la evaluación; este, el gesto completo (incluida la
    // decisión de cardinalidad). Así dos clics no pueden despachar caminos distintos.
    if (pidiendoAhora.current) return false;
    pidiendoAhora.current = true;
    try {
      if (operacion === 'individual' && parIndividual != null) {
        return seleccion.ejecutarCon({
          camino: 'individual',
          antesId: parIndividual.antesId,
          despuesId: parIndividual.despuesId,
        });
      }
      // [C.1.D.2] Nunca se usa el IPC de grupos para una selección 1+1 desde aquí: ese caso
      // lo cubre la rama anterior. Si llegara aquí con 1+1 sería un defecto de la decisión,
      // no un caso a resolver por aproximación.
      return seleccion.ejecutarCon({ camino: 'grupos' });
    } finally {
      pidiendoAhora.current = false;
    }
  }, [operacion, parIndividual, guardadoEnVuelo, seleccion]);

  return {
    seleccion,
    operacion,
    parIndividual,
    comparar,
    comparando: seleccion.comparando,
    puedeComparar,
  };
}
