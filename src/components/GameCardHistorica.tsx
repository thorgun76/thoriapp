import { Gamepad2 } from 'lucide-react';
import type { JuegoConDatos } from '../lib/api';
import { useLocalCover } from '../hooks/useLocalCover';
import { useCaratulaVisible } from '../hooks/useCaratulaVisible';
import { coverUrl } from './GameCard';
import { useIdioma } from '../i18n/ContextoIdioma';
import { recuentoPruebas, recuentoComparaciones } from '../i18n/biblioteca';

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
  const { t } = useIdioma();
  // [INC-05] La carátula del launcher (Steam), primero: si el juego conserva arte
  // local en `appcache/librarycache` es la que el usuario ve. Solo cuando `appid`
  // está acreditado se pide; con `null` no se consulta el disco.
  const coverRef = juego.appid
    ? { launcher: 'steam', appid: juego.appid, name: juego.etiqueta }
    : null;
  const localCover = useLocalCover(coverRef);
  // Solo se prueba el CDN si Rust acreditó un AppID positivo.
  const { src, visible: showCover, ref, onLoad, onError } = useCaratulaVisible(localCover, coverUrl(juego.appid ?? undefined));

  const etiquetaPruebas = recuentoPruebas(t, juego.pruebas);
  const etiquetaComparaciones = recuentoComparaciones(t, juego.comparaciones);
  const resumen = [
    juego.pruebas > 0 ? etiquetaPruebas : null,
    juego.comparaciones > 0 ? etiquetaComparaciones : null,
  ].filter(Boolean).join(' · ') || etiquetaPruebas;

  return (
    <button
      type="button"
      onClick={() => onVerPruebas(juego)}
      title={juego.etiqueta}
      aria-label={t('library.historyCardLabel', { name: juego.etiqueta, summary: resumen })}
      className="group relative aspect-[3/4] rounded-xl bg-[var(--card)] border border-[var(--border)] hover:border-action/50 hover:scale-[1.02] transition-all motion-reduce:transform-none motion-reduce:transition-none overflow-hidden text-left"
    >
      {!showCover && (
        <div aria-hidden="true" data-caratula="alternativa" className="absolute inset-0 flex items-center justify-center bg-gradient-to-br from-[var(--card)] to-[var(--bg)]">
          <Gamepad2 className="w-10 h-10 text-[var(--text-dim)] group-hover:text-[var(--action)] transition-colors" />
        </div>
      )}
      {src && (
        <img
          key={src}
          ref={ref}
          src={src}
          alt=""
          loading="lazy"
          onLoad={onLoad}
          onError={onError}
          style={{ visibility: showCover ? 'visible' : 'hidden' }}
          /* La escala de grises va **solo** en la imagen: la tarjeta entera conserva su
             color, su borde y su interacción, así que no se lee como deshabilitada. */
          className="absolute inset-0 w-full h-full object-cover grayscale"
        />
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
          {t('library.viewBenchmarks')}
        </span>
      </div>

      <div className="absolute inset-x-0 bottom-0 z-10 p-2.5">
        <p className="text-xs font-semibold text-white drop-shadow line-clamp-2">{juego.etiqueta}</p>
        <p className="text-[11px] text-[var(--text-dim)] mt-0.5">{resumen}</p>
      </div>
    </button>
  );
}
