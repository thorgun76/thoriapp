import { useEffect, useState } from 'react';
import { Gamepad2 } from 'lucide-react';
import type { JuegoConDatos } from '../lib/api';
import { coverUrl } from './GameCard';

/**
 * Tarjeta de un juego de la **biblioteca histórica** (6.5.E.1).
 *
 * Es una tarjeta aparte de `GameCard` a propósito. `GameCard` recibe un `Game` de la
 * biblioteca y depende de él para cuatro cosas que aquí **no existen ni se deben inventar**:
 * la carátula del lanzador en disco (`useLocalCover`), el badge del lanzador, la acción
 * «Optimizar» y la copia rápida del perfil. Fabricar un `Game` para reutilizarla inventaría
 * `launcher`, `installed` e `install_path`, que es justo lo que la auditoría de F18-r5
 * señaló como defecto.
 *
 * Lo que sí se reutiliza es la **estética** (las mismas clases del contenedor y del hueco de
 * carátula) y `coverUrl`, que solo necesita el AppID acreditado.
 *
 * Todo lo que se muestra viene resuelto por Rust: `etiqueta` y `pruebas` no se recalculan
 * aquí, y `appid` ya es el **acreditado** (`null` cuando solo hay nombre o la evidencia es
 * insuficiente), así que un `null` no pinta carátula en vez de inventar una.
 */
export function GameCardHistorica({
  juego,
  onVerPruebas,
}: {
  juego: JuegoConDatos;
  onVerPruebas: (juego: JuegoConDatos) => void;
}) {
  // `coverUrl` solo devuelve URL con AppID > 0: un juego externo, o uno agrupado por
  // nombre, se queda con el marcador en vez de pedir una carátula de Steam que no es suya.
  const src = coverUrl(juego.appid ?? undefined);

  // Se recuerda qué URL falló (no un booleano) para que al cambiar de juego la tarjeta no
  // arrastre el estado de la anterior: mismo criterio que `GameCard`.
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  useEffect(() => {
    setFailedSrc(null);
  }, [src]);

  const showCover = src !== null && failedSrc !== src;

  const etiquetaPruebas =
    juego.pruebas === 1 ? '1 prueba guardada' : `${juego.pruebas} pruebas guardadas`;

  return (
    <button
      type="button"
      onClick={() => onVerPruebas(juego)}
      title={juego.etiqueta}
      aria-label={`${juego.etiqueta}: ${etiquetaPruebas}. Ver pruebas`}
      className="group relative aspect-[3/4] rounded-xl bg-[var(--card)] border border-[var(--border)] hover:border-action/50 hover:scale-[1.02] transition-all motion-reduce:transform-none motion-reduce:transition-none overflow-hidden text-left"
    >
      {showCover ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          onError={() => setFailedSrc(src)}
          /* La escala de grises va **solo** en la imagen: la tarjeta entera conserva su
             color, su borde y su interacción, así que no se lee como deshabilitada. */
          className="absolute inset-0 w-full h-full object-cover grayscale"
        />
      ) : (
        <div className="absolute inset-0 flex items-center justify-center bg-gradient-to-br from-[var(--card)] to-[var(--bg)]">
          <Gamepad2 className="w-10 h-10 text-[var(--text-dim)] group-hover:text-[var(--action)] transition-colors" />
        </div>
      )}

      {showCover && (
        <div className="absolute inset-x-0 bottom-0 h-2/5 bg-gradient-to-t from-black/95 via-black/70 to-transparent" />
      )}

      {/* Invitación a la acción: es la única del contexto histórico. No hay «Optimizar»
          (el juego no está en la biblioteca) ni copia rápida de perfil. Decorativa y
          `aria-hidden`, como en `GameCard`: el clic cae en la tarjeta entera. */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 z-[5] flex items-center justify-center opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-visible:opacity-100 motion-reduce:transition-none"
      >
        <div className="absolute inset-0 bg-[var(--bg)]/45" />
        <span className="relative flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[var(--action)] text-[var(--bg)] text-xs font-bold shadow-lg shadow-black/40">
          Ver pruebas
        </span>
      </div>

      <div className="absolute inset-x-0 bottom-0 z-10 p-2.5">
        <p className="text-xs font-semibold text-white drop-shadow line-clamp-2">{juego.etiqueta}</p>
        <p className="text-[11px] text-[var(--text-dim)] mt-0.5">{etiquetaPruebas}</p>
      </div>
    </button>
  );
}
