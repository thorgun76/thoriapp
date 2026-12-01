import { estabilidadDe } from './estabilidad';
import type { Benchmark } from './types';

/**
 * Clasificación de las grabaciones **de un mismo juego**.
 *
 * ## Por qué no se ordena por FPS medios
 *
 * Ordenar por FPS medios premia bajar los ajustes hasta que el promedio sube, aunque el
 * juego vaya a tirones: es justo el caso en que un promedio engaña. La experiencia se
 * parece mucho más al **1 % low** (los FPS del peor 1 % de las imágenes) que al promedio.
 *
 * ## Por qué no se ordena por el índice de estabilidad
 *
 * Porque es un cociente sobre el propio promedio y no premia más FPS: un juego clavado a
 * 30 FPS da casi 100/100 y ganaría siempre frente a otro a 90 FPS con algún tirón.
 *
 * ## El criterio
 *
 * Cascada de desempate, con métricas reales de MangoHud (no hay puntuación inventada):
 *
 *   1. **1 % low** — la que mejor representa «va fluido de verdad».
 *   2. **FPS medios** — entre dos con el mismo 1 % low, más FPS es mejor.
 *   3. **Estabilidad** — desempate final: con los mismos lows, la más pareja.
 *
 * Comparar el 1 % low solo tiene sentido **dentro del mismo juego**: entre juegos distintos
 * los valores absolutos no son comparables. Por eso esto vive en la ficha del juego y no
 * en un ranking global.
 *
 * ## Esto es un historial ordenado, no un veredicto
 *
 * El orden es **descriptivo**: dice qué grabación dio el 1 % low más alto, nada más. No
 * declara ninguna ganadora, ni una configuración mejor, ni un porcentaje contra la primera.
 * Esas conclusiones salen de una **evaluación de Rust** (`Veredicto`), que aquí no se
 * consulta ni se imita: dos grabaciones sueltas no formaron una comparación.
 */

/** Datos de una grabación ya preparados para la tabla. */
export interface EntradaRanking {
  bench: Benchmark;
  /** FPS del peor 1 % de las imágenes. Criterio principal. */
  low1: number;
  /** FPS medios. Primer desempate. */
  fps: number;
  /** Índice de estabilidad 0-100, o `null` si no se puede calcular. Desempate final. */
  estabilidad: number | null;
  /**
   * Identidad acreditada para comparar, **tal como la resolvió Rust**.
   *
   * Lo decide Rust (`IdentidadParaFicha.comparable`); aquí no se deduce ni se mezcla con
   * cuántas grabaciones haya. Ausente o sin entrada = no consta, y no se presume `true`.
   *
   * Es un dato **de identidad**, no de posición: una grabación acreditada lo sigue siendo
   * aunque sea la única del historial.
   */
  comparable: boolean;
  /**
   * Número de posición descriptivo (1 = 1 % low más alto), o `0` cuando la grabación no
   * tiene identidad acreditada y por tanto no recibe posición.
   */
  puesto: number;
}

/** Ordena `a` antes que `b` según la cascada de criterios. */
function comparar(a: EntradaRanking, b: EntradaRanking): number {
  // 1 % low, descendente.
  if (b.low1 !== a.low1) return b.low1 - a.low1;
  // FPS medios, descendente.
  if (b.fps !== a.fps) return b.fps - a.fps;
  // Estabilidad, descendente. Sin dato va al final, no al principio: 0 significaría
  // «pésima» cuando en realidad es «no medida».
  const estA = a.estabilidad ?? -1;
  const estB = b.estabilidad ?? -1;
  if (estB !== estA) return estB - estA;
  // A igualdad de todo, la más reciente primero. El desempate es estable y predecible.
  return b.bench.timestamp.localeCompare(a.bench.timestamp);
}

/** Número máximo de grabaciones que se clasifican (el backend conserva 10 por juego). */
export const MAX_RANKING = 10;

/**
 * Clasifica las grabaciones de un juego de mejor a peor.
 *
 * Devuelve como mucho {@link MAX_RANKING} entradas. No ordena por FPS medios a propósito:
 * ver la cabecera del módulo.
 */
export function clasificar(
  benchmarks: Benchmark[],
  maximo = MAX_RANKING,
  /**
   * Qué grabaciones son comparables, tal como lo resolvió Rust.
   *
   * **Ausente o sin entrada** = no consta que sea comparable, así que **no** se asume
   * `true`. Una respuesta incompleta o una consulta fallida no autoriza a declarar
   * ganadores: el resultado es que nadie compite hasta que la información llegue.
   */
  comparables?: ReadonlyMap<string, boolean> | null,
): EntradaRanking[] {
  const entradas: EntradaRanking[] = benchmarks
    // Una grabación sin 1 % low no se puede clasificar por el criterio principal; se deja
    // fuera en vez de relegarla al final con un 0 que no significa nada.
    .filter((b) => Number.isFinite(b.fps_1_percent_low) && b.fps_1_percent_low > 0)
    .map((bench) => ({
      bench,
      low1: bench.fps_1_percent_low,
      fps: bench.avg_fps,
      estabilidad: estabilidadDe(bench),
      puesto: 0,
      // Ausencia de la clave ⇒ no comparable. Nunca al revés.
      comparable: comparables?.get(bench.id) === true,
    }));

  entradas.sort(comparar);

  // Solo las grabaciones con identidad acreditada reciben posición; el resto se conserva
  // para poder enseñarlas con sus métricas y su aviso, **sin** número de posición.
  //
  // `comparable` **no** depende de cuántas haya: es la identidad que resolvió Rust. Antes se
  // sobrescribía con «hay al menos dos», y eso hacía que una única grabación acreditada
  // pareciera pendiente y que dos pendientes parecieran acreditadas.
  const acreditadas = entradas.filter((e) => e.comparable).slice(0, maximo);

  const posiciones = new Map<string, number>();
  acreditadas.forEach((e, i) => {
    posiciones.set(e.bench.id, i + 1);
  });

  // El tope se aplica al **total**, no solo a las acreditadas: si no, una lista de 14
  // grabaciones pendientes devolvería las 14 y rompería el límite del historial.
  return entradas.slice(0, maximo).map((e) => {
    const puesto = posiciones.get(e.bench.id);
    if (puesto == null) {
      // Sin identidad acreditada: se muestra, pero sin posición ni comparación.
      return { ...e, puesto: 0 };
    }
    return { ...e, puesto };
  });
}

/**
 * Texto del criterio de **ordenación**, para no repetirlo en cada interfaz.
 *
 * Describe el orden, no un veredicto: este historial no decide qué configuración es mejor.
 */
export const CRITERIO_RANKING =
  'Ordenado por 1 % low. Las cifras no determinan por sí solas qué configuración es mejor.';
