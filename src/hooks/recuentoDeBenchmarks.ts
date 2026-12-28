import { useEffect, useState } from 'react';
import { api } from '../lib/api';
import type { Benchmark } from '../lib/types';

// Solo presentación: el total es la longitud del historial GLOBAL que devuelve Rust
// (incluida su política de retención), nunca la de una lista contextual.
// No se guarda una segunda colección ni se calcula un delta optimista.
type Observador = (total: number | undefined) => void;
const observadores = new Set<Observador>();
let enVuelo: Promise<Benchmark[]> | undefined;

function publicar(total: number | undefined) {
  for (const observar of observadores) observar(total);
}

/** Comparte exclusivamente la lectura global en vuelo con el contador lateral. */
export function leerHistorialGlobal(): Promise<Benchmark[]> {
  // Sin contador montado, el hook de historial conserva su comportamiento anterior.
  if (observadores.size === 0) return api.loadBenchmarks();
  if (enVuelo) return enVuelo;
  const solicitud = Promise.resolve().then(() => api.loadBenchmarks());
  enVuelo = solicitud;
  void solicitud.then(
    lista => {
      if (enVuelo !== solicitud) return;
      enVuelo = undefined;
      publicar(lista.length);
    },
    error => {
      if (enVuelo !== solicitud) return;
      enVuelo = undefined;
      publicar(undefined);
      console.warn('No se pudo actualizar el recuento de Benchmarks:', error);
    }
  );
  return solicitud;
}

/** Una escritura confirmada o de resultado incierto invalida cualquier lectura anterior. */
export function invalidarRecuentoDeBenchmarks() {
  enVuelo = undefined;
  if (observadores.size === 0) return;
  publicar(undefined);
  // Si el flujo de guardado/borrado también recarga el historial global, comparte
  // esta promesa. Si recarga el de un juego, hace falta esta única lectura global.
  void leerHistorialGlobal().catch(() => { /* el observador ya recibe estado desconocido */ });
}

/** Una sola suscripción en App, independiente de la vista y del juego seleccionado. */
export function useRecuentoDeBenchmarks(): number | undefined {
  const [total, setTotal] = useState<number>();
  useEffect(() => {
    observadores.add(setTotal);
    void leerHistorialGlobal().catch(() => { /* estado desconocido, no cero */ });
    return () => {
      observadores.delete(setTotal);
      // StrictMode desmonta y vuelve a montar los efectos en el mismo turno.
      // Comparte esa lectura; solo olvídala si realmente no queda consumidor.
      const pendiente = enVuelo;
      queueMicrotask(() => {
        if (observadores.size === 0 && enVuelo === pendiente) enVuelo = undefined;
      });
    };
  }, []);
  return total;
}
