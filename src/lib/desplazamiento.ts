/**
 * Desplaza un contenedor a una posición vertical.
 *
 * Existe porque `Element.scrollTo` **no está implementado en jsdom**: llamarlo directamente
 * lanza `TypeError: cuerpo?.scrollTo is not a function` en las pruebas, aunque en un navegador
 * real funcione. Aquí se usa `scrollTo` cuando existe y, si no, se asigna `scrollTop`, que sí
 * está soportado en ambos entornos.
 *
 * Es solo navegación de presentación: no guarda estado ni conoce el dominio.
 */
export function desplazar(elemento: HTMLElement | null | undefined, top: number): void {
  if (!elemento) return;
  if (typeof elemento.scrollTo === 'function') {
    elemento.scrollTo({ top });
    return;
  }
  elemento.scrollTop = top;
}

/** Devuelve la posición vertical actual del contenedor, o 0 si no hay contenedor. */
export function desplazamientoDe(elemento: HTMLElement | null | undefined): number {
  return elemento ? elemento.scrollTop : 0;
}
