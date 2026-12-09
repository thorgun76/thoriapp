import { useCallback, useEffect, useRef, useState } from 'react';
import type { Benchmark } from '../lib/types';
import { desplazar, desplazamientoDe } from '../lib/desplazamiento';

/**
 * Coordinación del detalle individual de un participante de una comparación guardada.
 *
 * Extraído de `DashboardView` (C.1.D.3 · F2/F4) sin cambiar ninguna garantía. Las cuatro que
 * conserva, y que son la razón de que esto sea un hook y no tres líneas repetidas:
 *
 *  1. **Se abre por copia, no por `id`.** Los participantes de una comparación guardada no
 *     se rebuscan en el historial vivo: la comparación es autosuficiente (sobrevive al
 *     borrado de sus grabaciones) y reclasificarlos contra el historial sería inventar una
 *     identidad que no es la que se guardó. Por eso, si la colección se recarga, falla o la
 *     comparación desaparece, lo que se está leyendo no cambia ni se vacía.
 *  2. **El desplazamiento se mide ANTES de cambiar el estado.** En un efecto posterior el
 *     contenido ya se ha sustituido y la medida llega tarde.
 *  3. **Escape cierra solo la ficha** y una confirmación abierta tiene prioridad.
 *  4. **Al volver se restaura el desplazamiento y luego el foco**, en ese orden, para que
 *     enfocar no arrastre el contenedor y anule la posición restaurada.
 *
 * El contenedor que desplaza **lo elige el consumidor**: no hay un scroller común. En
 * `DashboardView` es el `main .overflow-y-auto` de `App.tsx` (compartido por varias vistas);
 * en la ficha de un juego puede ser el `div` propio del modal. Darlo por supuesto restauraría
 * la posición en el contenedor equivocado.
 *
 * `origenDelFoco` decide a dónde vuelve el foco al cerrar con Escape o con «volver» cuando
 * la fila de origen ya no existe (por ejemplo, se borró la comparación). Si devuelve `null`
 * no se inventa un destino.
 */
export interface DetalleDeParticipante {
  /** Participante en detalle, o `null` si no hay ninguno abierto. */
  abierto: { bench: Benchmark; procedencia: 'comparacion_guardada' } | null;
  /**
   * Abre el detalle de `bench`, recordando de dónde se abrió.
   *
   * `testidDeOrigen` es el `data-testid` del control que abre la ficha; se usa para devolver
   * el foco a ese mismo botón al volver. Es estable y no depende de que la fila siga en la
   * colección.
   */
  abrir: (bench: Benchmark, testidDeOrigen: string) => void;
  /** Cierra la ficha y restaura desplazamiento y foco. */
  cerrar: () => void;
}

export function useDetalleDeParticipante({
  scroller,
  origenDelFoco,
  bloqueadoPorConfirmacion = false,
  gestionaEscape = true,
}: {
  /**
   * Devuelve el contenedor que desplaza la superficie. Se llama en el momento de la
   * medición para que el consumidor pueda resolverlo con `querySelector`.
   */
  scroller: () => HTMLElement | null;
  /** Destino alternativo del foco cuando la fila de origen ya no está. `null` = ninguno. */
  origenDelFoco?: () => HTMLElement | null;
  /** Una confirmación abierta tiene prioridad sobre Escape. */
  bloqueadoPorConfirmacion?: boolean;
  /**
   * `false` cuando el consumidor ya tiene **su propia** pila de niveles de Escape.
   *
   * Este listener vive en `window`, y `stopPropagation` no impide que otro listener del
   * mismo `window` se ejecute. En el modal de pruebas (6.5.D.1) hay cuatro niveles
   * —confirmación, detalle de participante, detalle de la comparación y modal— y el orden
   * lo decide un único listener allí. Si este hook registrara el suyo, un Escape cerraría a
   * la vez el participante y el modal entero. Con `false`, el hook solo aporta el estado y
   * la restauración de scroll y foco; el cierre lo ordena el consumidor llamando a `cerrar`.
   */
  gestionaEscape?: boolean;
}): DetalleDeParticipante {
  const [abierto, setAbierto] = useState<{
    bench: Benchmark;
    procedencia: 'comparacion_guardada';
  } | null>(null);

  const desplazamientoPrevio = useRef<number | null>(null);
  const testidDeOrigen = useRef<string | null>(null);

  // [F24] Las funciones del consumidor se leen a través de una referencia **estable**.
  //
  // Los consumidores las pasan inline (`scroller: () => cuerpoRef.current`), así que su
  // identidad cambia en cada render. Si el efecto de apertura dependiera de ellas, cada
  // render del padre lo volvería a ejecutar y repetiría `desplazar(..., 0)`: el usuario
  // desplazado dentro de una ficha abierta volvía al principio al desplegar una sección,
  // porque el renderizado de fondo de `App.tsx` (estado del observador, cada 5 s) llega
  // igualmente. Guardarlas en una referencia rompe esa dependencia sin congelar su
  // comportamiento: se sigue llamando a la última versión, siempre actualizada.
  const scrollerRef = useRef(scroller);
  scrollerRef.current = scroller;
  const origenDelFocoRef = useRef(origenDelFoco);
  origenDelFocoRef.current = origenDelFoco;

  const abrir = useCallback((bench: Benchmark, testidDeOrigenAqui: string) => {
    // Se recuerda de dónde se abrió para poder devolver ahí el foco al volver.
    testidDeOrigen.current = testidDeOrigenAqui;
    // [C.1.D.3 · F2] La posición se mide **antes** de cambiar el estado, con el DOM todavía
    // en su estado previo; medirla en un efecto posterior llegaría tarde.
    desplazamientoPrevio.current = desplazamientoDe(scrollerRef.current());
    setAbierto({ bench, procedencia: 'comparacion_guardada' });
    // Sin dependencias: la referencia del consumidor se lee de `scrollerRef`, que siempre
    // tiene la última versión. La identidad de `abrir` no cambia entre renders.
  }, []);

  const cerrar = useCallback(() => {
    setAbierto(null);
  }, []);

  // Al presentar la ficha se sube a una posición de lectura coherente: si se abrió desde el
  // final de una lista larga, mantener ese desplazamiento dejaría la ficha cortada arriba.
  //
  // [C.1.D.3 · F2] La **captura** no se hace aquí sino en `abrir`, antes de cambiar el
  // estado: en este efecto el contenido anterior ya se ha sustituido.
  useEffect(() => {
    if (abierto) {
      // [F24] El desplazamiento inicial pertenece a la **apertura**, no a cada render.
      // Este efecto solo se ejecuta cuando `abierto` cambia de falsy a truthy porque sus
      // dependencias ya no incluyen las funciones del consumidor: sin esto, un renderizado
      // posterior con callbacks nuevos repetía la subida al principio.
      desplazar(scrollerRef.current(), 0);
      return;
    }
    // Al volver, se restaura el desplazamiento y luego el foco, para que enfocar no arrastre
    // el contenedor y anule la posición restaurada.
    const previo = desplazamientoPrevio.current;
    if (previo === null) return;
    desplazamientoPrevio.current = null;
    const contenedor = scrollerRef.current();
    desplazar(contenedor, previo);
    const testid = testidDeOrigen.current;
    testidDeOrigen.current = null;
    const origen = testid
      ? document.querySelector<HTMLElement>(`[data-testid="${testid}"]`)
      : null;
    // Si la fila desapareció (por ejemplo, se borró la comparación), el foco va a un destino
    // coherente que decide el consumidor —no a uno inventado aquí—.
    const destino = origen ?? origenDelFocoRef.current?.() ?? null;
    if (destino) destino.focus({ preventScroll: true });
    else contenedor?.focus({ preventScroll: true });
    // Solo `abierto`: la transición de apertura/cierre. Las funciones del consumidor se leen
    // por referencia y no pueden reiniciar el efecto.
  }, [abierto]);

  /**
   * Escape cierra **solo** la ficha. Una confirmación abierta tiene prioridad: mientras haya
   * una, este manejador no hace nada, porque `useConfirm` ya la cierra por su cuenta.
   * No se toca la comparación guardada ni la selección vigente.
   */
  useEffect(() => {
    if (!gestionaEscape) return;
    if (!abierto) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      if (bloqueadoPorConfirmacion) return;
      setAbierto(null);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [abierto, bloqueadoPorConfirmacion, gestionaEscape]);

  return { abierto, abrir, cerrar };
}
