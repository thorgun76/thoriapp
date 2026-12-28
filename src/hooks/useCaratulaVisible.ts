import { useCallback, useState } from 'react';

type Estado = {
  local: string | null | undefined;
  cdn: string | null;
  fallidas: string[];
  cargada: string | null;
};

/** La URL es una candidata; solo una carga confirmada por el navegador es una imagen visible. */
export function useCaratulaVisible(local: string | null | undefined, cdn: string | null) {
  const [estado, setEstado] = useState<Estado>(() => ({ local, cdn, fallidas: [], cargada: null }));
  // Reiniciar antes del commit de una fuente nueva, no en un efecto posterior que
  // podría borrar un onError temprano (p. ej. una respuesta fallida en caché).
  const cambiaronFuentes = estado.local !== local || estado.cdn !== cdn;
  const vigente = cambiaronFuentes ? { local, cdn, fallidas: [], cargada: null } : estado;
  if (cambiaronFuentes) setEstado(vigente);

  // La consulta local conserva prioridad. No se anticipa el CDN mientras está pendiente.
  const src = local === undefined ? null : [local, cdn].find(
    (url): url is string => !!url && !vigente.fallidas.includes(url)
  ) ?? null;
  const visible = src !== null && vigente.cargada === src;

  const confirmar = useCallback((url: string) => {
    setEstado(anterior => {
      if (anterior.local !== local || anterior.cdn !== cdn ||
          anterior.fallidas.includes(url) || anterior.cargada === url) return anterior;
      return { ...anterior, cargada: url };
    });
  }, [local, cdn]);

  // Un nodo distinto para cada URL (key={src} en el consumidor) impide reutilizar
  // la imagen cargada de la fuente anterior. El ref cubre una carga ya completada
  // en caché; el evento load cubre la carga normal y lazy.
  const ref = useCallback((imagen: HTMLImageElement | null) => {
    if (src && imagen?.complete && imagen.naturalWidth > 0) confirmar(src);
  }, [src, confirmar]);
  const onLoad = () => { if (src) confirmar(src); };
  const onError = () => {
    if (!src) return;
    setEstado(anterior => {
      if (anterior.local !== local || anterior.cdn !== cdn || anterior.fallidas.includes(src)) return anterior;
      return { ...anterior, fallidas: [...anterior.fallidas, src], cargada: null };
    });
  };

  return { src, visible, ref, onLoad, onError };
}
