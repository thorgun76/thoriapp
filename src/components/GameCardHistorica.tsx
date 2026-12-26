import { useEffect, useState } from 'react';
import { Gamepad2 } from 'lucide-react';
import type { JuegoConDatos } from '../lib/api';
import { useLocalCover } from '../hooks/useLocalCover';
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
 * [INC-05] Sí se reutiliza la **resolución de la carátula local** mediante `useLocalCover`,
 * pero con un descriptor mínimo (`CoverRef`) construido con lo que la evidencia sí acredita
 * —AppID de Steam y etiqueta—: no se rellena `launcher`, `installed` ni `install_path`, y
 * el tipo `Game` no se instancia en ningún momento.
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
  // [INC-05] La carátula del launcher (Steam), primero: si el juego conserva arte
  // local en `appcache/librarycache` es la que el usuario ve. Solo cuando `appid`
  // está acreditado se pide; con `null` no se consulta el disco.
  const coverRef = juego.appid
    ? { launcher: 'steam', appid: juego.appid, name: juego.etiqueta }
    : null;
  const localCover = useLocalCover(coverRef);
  // Mientras se consulta el disco no se pinta el CDN para no cambiar de imagen de
  // golpe cuando llega la local (mismo criterio que `GameCard`).
  const waitingLocal = localCover === undefined;

  // Orden: carátula local de Steam -> `coverUrl(appid)` -> marcador. `coverUrl` solo
  // devuelve URL con AppID > 0: un juego externo, o uno agrupado por nombre, se queda
  // con el marcador en vez de pedir una carátula de Steam que no es suya.
  const cdn = coverUrl(juego.appid ?? undefined);
  const [failedSources, setFailedSources] = useState<string[]>([]);
  useEffect(() => {
    setFailedSources([]);
  }, [localCover, cdn]);
  const src = waitingLocal ? null : [localCover, cdn].find(
    (candidate): candidate is string => !!candidate && !failedSources.includes(candidate)
  ) ?? null;
  const showCover = src !== null;

  const etiquetaPruebas =
    juego.pruebas === 1 ? '1 prueba guardada' : `${juego.pruebas} pruebas guardadas`;
  const etiquetaComparaciones = juego.comparaciones === 1
    ? '1 comparación guardada'
    : `${juego.comparaciones} comparaciones guardadas`;
  const resumen = [
    juego.pruebas > 0 ? etiquetaPruebas : null,
    juego.comparaciones > 0 ? etiquetaComparaciones : null,
  ].filter(Boolean).join(' · ') || etiquetaPruebas;

  return (
    <button
      type="button"
      onClick={() => onVerPruebas(juego)}
      title={juego.etiqueta}
      aria-label={`${juego.etiqueta}: ${resumen}. Ver pruebas`}
      className="group relative aspect-[3/4] rounded-xl bg-[var(--card)] border border-[var(--border)] hover:border-action/50 hover:scale-[1.02] transition-all motion-reduce:transform-none motion-reduce:transition-none overflow-hidden text-left"
    >
      {showCover ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          onError={() => { if (src) setFailedSources(old => [...old, src]); }}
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
        <p className="text-[11px] text-[var(--text-dim)] mt-0.5">{resumen}</p>
      </div>
    </button>
  );
}
