/**
 * Preferencia de calentamiento (segundos que se descartan al inicio de la grabación).
 *
 * Vive aparte porque la necesitan dos sitios: la ventana de pruebas (para pintarla y
 * cambiarla) y la recogida automática (para aplicar la misma). Si cada una leyera su propia
 * copia, una grabación recogida sola podría descartar un tramo distinto del que el usuario
 * ve configurado, y dos pruebas del mismo juego dejarían de ser comparables.
 */

export const WARMUP_OPTIONS = [
  { seconds: 0, label: 'Nada', note: 'Todo cuenta' },
  { seconds: 10, label: '10 s', note: 'Recomendado' },
  { seconds: 15, label: '15 s', note: 'Cargas lentas' },
  { seconds: 30, label: '30 s', note: 'Muy estricto' },
];

export const DEFAULT_WARMUP = 10;
export const WARMUP_STORAGE_KEY = 'mangohud_warmup_seconds';

/**
 * Lee la preferencia guardada, **validándola**.
 *
 * Solo se aceptan valores ofrecidos por la interfaz. Un número suelto en el almacén (otra
 * versión, una edición a mano) no se usa a ciegas: una grabación con un calentamiento que
 * el usuario no eligió daría métricas que parecen suyas y no lo son.
 */
export function leerWarmup(storage: Pick<Storage, 'getItem'>): number {
  const raw = storage.getItem(WARMUP_STORAGE_KEY);
  const guardado = raw === null ? Number.NaN : Number(raw);
  return WARMUP_OPTIONS.some((o) => o.seconds === guardado) ? guardado : DEFAULT_WARMUP;
}
