import { Activity, Copy, Users } from 'lucide-react';
import type { ProtonPulseSummary } from '../lib/types';
import { useIdioma } from '../i18n/ContextoIdioma';
import { translator, type Language, type Translate } from '../i18n/recursos';
import { tierLabel } from '../lib/format';

/**
 * Reportes reales de Proton Pulse para ESTE juego y filtrados por la GPU del equipo.
 *
 * Es distinto de la tabla genérica de la comunidad: allí dice «RADV suele ir bien en
 * AMD» sin saber qué juego; aquí son usuarios que lanzaron este juego con una tarjeta
 * del mismo vendor, con su versión de Proton y sus opciones de lanzamiento.
 *
 * Reglas de presentación:
 *   - Sin datos (`null`) no se pinta nada: una tarjeta vacía se lee como un fallo.
 *   - Nunca se dice «funciona en tu GPU» con un reporte suelto: se dan los números.
 *   - Las opciones de otros se muestran tal cual, con un botón para copiarlas, y se
 *     avisa de que son de otra persona: no son una recomendación de la app.
 */

const RATING_STYLE: Record<string, string> = {
  // Mismos metales que la etiqueta de la cabecera (GameBadges.tierColor).
  platinum: 'text-platinum',
  gold: 'text-[var(--caution)]',
  silver: 'text-silver',
  bronze: 'text-bronze',
  borked: 'text-[var(--error)]',
};

/** Cuántos reportes se listan: los demás sobran y alargan la tarjeta. */
const MAX_SHOWN = 4;

function ratingWord(rating: string, t: Translate): string {
  switch (rating.toLowerCase()) {
    case 'platinum': case 'gold': case 'silver': case 'bronze':
      return tierLabel(rating, t);
    case 'borked': return t('pulse.borked');
    default: return rating;
  }
}

function ratingStyle(rating: string): string {
  const key = rating.toLowerCase();
  return Object.prototype.hasOwnProperty.call(RATING_STYLE, key)
    ? RATING_STYLE[key] : 'text-[var(--text-muted)]';
}

function vendorLabel(vendor: string | null): string | null {
  switch (vendor) {
    case 'amd': return 'AMD';
    case 'nvidia': return 'NVIDIA';
    case 'intel': return 'Intel';
    default: return vendor || null;
  }
}

/** Frase del veredicto. Sin un mínimo de reportes no se afirma nada. */
export function protonPulseHeadline(summary: ProtonPulseSummary, language: Language = 'es'): string {
  const t = translator(language);
  const vendor = vendorLabel(summary.vendor);
  const context = vendor ? t('pulse.vendorContext', { vendor }) : t('pulse.generalContext');

  if (summary.matching === 0) {
    return t('pulse.none', { context });
  }
  if (summary.matching < 2) {
    return t('pulse.anecdote', { count: summary.matching, context });
  }
  if (summary.borked > summary.matching / 2) {
    return t('pulse.majorityBorked', { context });
  }
  if (summary.good === summary.matching) {
    return t('pulse.allGood', { count: summary.matching, context });
  }
  return t('pulse.mixed', { good: new Intl.NumberFormat(language).format(summary.good), count: summary.matching, context });
}

export function ProtonPulseCard({
  summary,
  loading,
  onCopyOptions,
}: {
  summary: ProtonPulseSummary | null;
  loading?: boolean;
  onCopyOptions: (options: string) => void;
}) {
  const { t, language } = useIdioma();
  if (loading) {
    return (
      <article className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
        <h3 className="text-base font-bold text-[var(--text)]">{t('pulse.title')}</h3>
        <p className="text-sm text-[var(--text-muted)] mt-1">{t('pulse.loading')}</p>
      </article>
    );
  }

  // Sin reportes no se inventa una tarjeta: muchos juegos no están en Proton Pulse
  // y eso no es un problema que haya que anunciar en cada ficha.
  if (!summary) return null;

  const shown = summary.reports.slice(0, MAX_SHOWN);
  const vendorWord = vendorLabel(summary.vendor);

  return (
    <article className="p-5 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
      <div className="flex items-start gap-3">
        <Users className="w-5 h-5 mt-0.5 shrink-0 text-[var(--action)]" />
        <div className="min-w-0 flex-1">
          <h3 className="text-base font-bold text-[var(--text)]">{t('pulse.title')}</h3>
          <p className="text-sm font-semibold text-[var(--action)] mt-0.5">
            {protonPulseHeadline(summary, language)}
          </p>
          <p className="text-xs text-[var(--text-muted)] mt-1 leading-relaxed">
            {t(summary.total === 1 ? 'pulse.totalOne' : 'pulse.totalMany', { count: summary.total })}
            {vendorWord ? t('pulse.matching', { count: summary.matching, vendor: vendorWord }) : ''}
            {summary.same_family > 0 && vendorWord
              ? t('pulse.sameFamily', { count: summary.same_family })
              : ''}
            {summary.borked > 0 ? t('pulse.notStarting', { count: summary.borked }) : ''}
          </p>

          <ul className="mt-3 space-y-3">
            {shown.map((r, i) => (
              <li key={`${r.gpu}-${i}`} className="text-xs">
                <div className="flex items-start gap-2">
                  <Activity
                    className={`w-3.5 h-3.5 mt-0.5 shrink-0 ${
                      ratingStyle(r.rating)
                    }`}
                  />
                  <div className="min-w-0 flex-1">
                    <p className="text-[var(--text)] leading-relaxed">
                      <span
                        className={`font-semibold ${
                          ratingStyle(r.rating)
                        }`}
                      >
                        {ratingWord(r.rating, t)}
                      </span>{' '}
                      · {r.gpu}
                      {r.proton_version && (
                        <span className="text-[var(--text-muted)]"> · Proton {r.proton_version}</span>
                      )}
                    </p>
                    {r.launch_options && (
                      <div className="mt-1 flex items-start gap-2">
                        <code className="flex-1 min-w-0 break-all font-mono text-[11px] text-[var(--compatible)] bg-[var(--bg)] rounded px-2 py-1 border border-[var(--border)]">
                          {r.launch_options}
                        </code>
                        <button
                          onClick={() => onCopyOptions(r.launch_options!)}
                          title={t('pulse.copyOptions')}
                          aria-label={t('pulse.copyOptions')}
                          className="shrink-0 p-1 rounded text-[var(--text-muted)] hover:text-[var(--action)] hover:bg-[var(--card-hover)]"
                        >
                          <Copy className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    )}
                  </div>
                </div>
              </li>
            ))}
          </ul>

          <p className="text-[11px] text-[var(--text-muted)] mt-3 leading-relaxed">
            {t('pulse.disclaimer')}
          </p>
        </div>
      </div>
    </article>
  );
}
