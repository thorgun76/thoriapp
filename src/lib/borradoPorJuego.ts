import type { Benchmark, IdentidadParaFicha } from './types';
import { etiquetaPrueba } from './pruebaLabel';

/**
 * Texto de la confirmación del **borrado masivo por juego**.
 *
 * # Por qué no se anuncia una cantidad
 *
 * El motor Rust decide qué grabaciones entran en el borrado en bloque con
 * `juego_borrable_en_bloque`, que exige **dos** condiciones: que la pertenencia sea
 * `Acreditada` o `PorNombre`, y —en el caso acreditado— que su AppID coincida con el del
 * juego abierto. La ficha que resuelve `identidadesDelHistorial` sí trae `pertenencia`, pero
 * **no** trae el AppID efectivo de cada grabación, así que con lo que llega al frontend no se
 * puede reproducir esa segunda condición sin volver a implementar el predicado.
 *
 * Duplicarlo aquí sería una segunda política de identidad en TypeScript, más estricta o más
 * laxa que la de Rust, y la confirmación podría prometer un borrado que el motor no hace —o
 * callar uno que sí hace—. El caso real que motivó esta corrección fue exactamente ese: el
 * diálogo anunciaba «las 3 grabaciones» y el motor borraba 2, porque la Prueba 1 tenía la
 * identidad pendiente.
 *
 * Por eso el mensaje **no afirma cantidades**: describe el criterio real («cuya pertenencia
 * esté acreditada») y lo que se conserva. Cuando Rust sí dice de una grabación concreta que
 * su pertenencia es `pendiente`, se nombra: es un dato resuelto por Rust, no una deducción
 * del frontend.
 *
 * Las comparaciones guardadas se conservan porque `delete_benchmarks_for_game` no toca
 * `saved_comparisons.json`; las de otros juegos, porque el comando filtra por juego.
 */
export function mensajeBorradoPorJuego(
  gameName: string,
  benchmarks: readonly Benchmark[],
  identidades: Record<string, IdentidadParaFicha>,
): string {
  // Solo `pendiente`: es la que el motor deja fuera por identidad no acreditada y la que se
  // puede nombrar sin adivinar. (`por_nombre` sí entra en el borrado; `desconocida` y
  // `contradictoria` no se anuncian aquí porque el motor no expone con qué AppID se
  // compararían, y enumerarlas sin el conteo real volvería a prometer de más.)
  const pendientes = benchmarks.filter(
    (b) => identidades[b.id]?.pertenencia === 'pendiente',
  );

  let conservadas = '';
  if (pendientes.length === 1) {
    conservadas = ` ${etiquetaPrueba(pendientes[0])} se conservará porque su identidad está pendiente de confirmar.`;
  } else if (pendientes.length > 1) {
    conservadas = ` Se conservarán ${etiquetaPrueba(pendientes[0])} y ${pendientes.length - 1} más porque su identidad está pendiente de confirmar.`;
  }

  return (
    `Se eliminarán las grabaciones de ${gameName} cuya pertenencia a este juego esté acreditada.` +
    conservadas +
    ' Las comparaciones que hayas guardado en «Comparaciones» se conservan, y las grabaciones de otros juegos no se tocan.'
  );
}
