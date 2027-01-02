import { AlertTriangle, ExternalLink, ShieldAlert, ShieldCheck, ShieldQuestion } from 'lucide-react';
import { openExternal } from '../lib/links';
import { tierDescription, tierLabel, tierTextColor } from '../lib/format';
import { antiCheatsLabel, antiCheatVerdict, type AcSeverity } from '../lib/anticheat';
import { RequirementsCard } from './RequirementsCard';
import { SectionNav } from './SectionNav';
import { useIdioma } from '../i18n/ContextoIdioma';
import { ProtonPulseCard } from './ProtonPulseCard';
import type {
  AntiCheatInfo,
  Game,
  GameEngine,
  GameInfo,
  GameRules,
  ProtonPulseSummary,
  RequirementsReport,
} from '../lib/types';

interface CompatTabProps {
  current: Game;
  rules: GameRules;
  info: GameInfo;
  engine: GameEngine | null;
  /** Anti-cheat del juego; `null` si no hay dato. */
  antiCheat: AntiCheatInfo | null;
  /** Reportes de Proton Pulse filtrados por la GPU del equipo; `null` = sin datos. */
  protonPulse?: ProtonPulseSummary | null;
  protonPulseLoading?: boolean;
  /** Copia al portapapeles las opciones de lanzamiento de un reporte ajeno. */
  onCopyLaunchOptions?: (options: string) => void;
  /** Requisitos de Steam comparados con esta máquina; `null` mientras carga. */
  requirements?: RequirementsReport | null;
  requirementsLoading?: boolean;
  requirementsError?: string | null;
}

const AC_STYLES: Record<AcSeverity, { box: string; text: string; Icon: typeof ShieldCheck }> = {
  ok: {
    box: 'bg-[var(--compatible-bg)] border-compatible/30',
    text: 'text-[var(--compatible)]',
    Icon: ShieldCheck,
  },
  caution: {
    box: 'bg-[var(--caution-bg)] border-caution/40',
    text: 'text-[var(--caution)]',
    Icon: AlertTriangle,
  },
  blocked: {
    box: 'bg-[var(--error-bg)] border-error/40',
    text: 'text-[var(--error)]',
    Icon: ShieldAlert,
  },
  unknown: {
    box: 'bg-[var(--surface)] border-[var(--border)]',
    text: 'text-[var(--text-muted)]',
    Icon: ShieldQuestion,
  },
};

/** Aviso de anti-cheat: lo primero que hay que saber antes de configurar nada. */
function AntiCheatCard({ info }: { info: AntiCheatInfo | null }) {
  const { t } = useIdioma();
  const verdict = antiCheatVerdict(info, t);
  const { box, text, Icon } = AC_STYLES[verdict.severity];
  const cheats = antiCheatsLabel(info);

  return (
    <article className={`p-5 rounded-xl border ${box}`}>
      <div className="flex items-start gap-3">
        <Icon className={`w-5 h-5 mt-0.5 shrink-0 ${text}`} />
        <div className="min-w-0">
          <h3 className="text-base font-bold text-[var(--text)]">{t('sections.antiCheat')}</h3>
          <p className={`text-sm font-semibold ${text}`}>{verdict.label}</p>
          {cheats && <p className="text-xs text-[var(--text-muted)] mt-1">{t('antiCheat.uses', { cheats })}</p>}
          <p className="text-sm text-[var(--text-muted)] mt-2 leading-relaxed">{verdict.detail}</p>
          {verdict.advice && (
            <p className="text-sm text-[var(--text)] mt-2 leading-relaxed">{verdict.advice}</p>
          )}
          {info?.note && (
            <p className="text-xs text-[var(--text-muted)] mt-2 italic leading-relaxed">
              {t('antiCheat.lastChange', { note: info.note })}
            </p>
          )}
          {info?.reference && (
            <button
              onClick={() => openExternal(info.reference!)}
              className="mt-3 flex items-center gap-2 text-xs font-semibold text-[var(--action)] hover:underline"
            >
              <ExternalLink className="w-3.5 h-3.5" /> {t('antiCheat.source')}
            </button>
          )}
        </div>
      </div>
    </article>
  );
}

/** Pestaña "Compatibilidad": datos de ProtonDB, nativo/Proton y cuello de botella. */
export function CompatTab({
  current,
  rules,
  info,
  engine,
  antiCheat,
  protonPulse = null,
  protonPulseLoading = false,
  onCopyLaunchOptions,
  requirements = null,
  requirementsLoading = false,
  requirementsError = null,
}: CompatTabProps) {
  const { t, language } = useIdioma();
  const showPulse = protonPulseLoading || protonPulse != null;
  // Índice de la pestaña: se arma con los bloques que realmente se pintan, para
  // no ofrecer saltos a secciones que no existen en este juego.
  const sections = [
    { id: 'sec-requisitos', label: t('sections.requirements') },
    { id: 'sec-anticheat', label: t('sections.antiCheat') },
    ...(showPulse ? [{ id: 'sec-protonpulse', label: t('sections.gpuReports') }] : []),
    { id: 'sec-info', label: t('sections.information') },
  ];

  return (
    <div className="space-y-4">
                        <SectionNav sections={sections} />

                        {/* Antes que anti-cheat y antes que ProtonDB: si el equipo no
                            llega al mínimo, lo demás es secundario. */}
                        <section id="sec-requisitos" className="scroll-mt-4">
                          <RequirementsCard
                            report={requirements}
                            loading={requirementsLoading}
                            error={requirementsError}
                          />
                        </section>

                        {/* Va antes de los ajustes: si el anti-cheat bloquea, no sirven de nada. */}
                        <section id="sec-anticheat" className="scroll-mt-4">
                          <AntiCheatCard info={antiCheat} />
                        </section>

                        {/* Después del anti-cheat (si bloquea, estos reportes no
                            importan) pero antes del bloque de información: aquí sí
                            hay hardware concreto del que hablar. */}
                        {showPulse && (
                          <section id="sec-protonpulse" className="scroll-mt-4">
                            <ProtonPulseCard
                              summary={protonPulse}
                              loading={protonPulseLoading}
                              onCopyOptions={(o) => onCopyLaunchOptions?.(o)}
                            />
                          </section>
                        )}

                        <article id="sec-info" className="scroll-mt-4 p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
                          <h3 className="text-base font-bold mb-3 text-[var(--text)]">{t('compat.gameInfo')}</h3>
                          <div className="space-y-3">
                            <div className="flex justify-between text-sm">
                              <span className="text-[var(--text-muted)]">{t('compat.name')}</span>
                              <strong className="text-[var(--text)]">{info.name || current.name}</strong>
                            </div>
                            <div className="flex justify-between text-sm">
                              <span className="text-[var(--text-muted)]">AppID</span>
                              <strong className="text-[var(--text)]">{current.appid}</strong>
                            </div>
                            <div className="flex justify-between text-sm">
                              <span className="text-[var(--text-muted)]">{t('compat.execution')}</span>
                              <strong className={info.native === true ? 'text-[var(--compatible)]' : info.native === false ? 'text-[var(--caution)]' : 'text-[var(--text-muted)]'}>
                                {t(info.native === true ? 'compat.native' : info.native === false ? 'compat.requiresProton' : 'compat.unknownExecution')}
                              </strong>
                            </div>
                            {engine && (
                              <div className="flex justify-between text-sm">
                                <span className="text-[var(--text-muted)]">{t('compat.graphicsApi')}</span>
                                <strong className="text-[var(--text)]">{engine.api.toUpperCase()}</strong>
                              </div>
                            )}
                          </div>
                          {!!info.errors?.length && (
                            <details className="mt-3 text-xs text-[var(--text-muted)]">
                              <summary className="cursor-pointer">{t('compat.infoErrors')}</summary>
                              <ul className="mt-1 space-y-1 break-words">
                                {info.errors.map((error, i) => <li key={i}>{error}</li>)}
                              </ul>
                            </details>
                          )}
                        </article>

                        {info.tier && (
                          <article className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
                            <h3 className="text-base font-bold mb-3 text-[var(--text)]">{t('compat.protondb')}</h3>
                            <div className="space-y-3">
                              <div className="flex justify-between text-sm">
                                <span className="text-[var(--text-muted)]">{t('compat.tier')}</span>
                                <strong
                                  className="font-bold"
                                  style={{ color: tierTextColor(info.tier) }}
                                >
                                  {tierLabel(info.tier, t)}
                                </strong>
                              </div>
                              {/* Un tier solo no dice si hay que tocar algo: se explica. */}
                              <p className="text-xs text-[var(--text-muted)] leading-relaxed">
                                {tierDescription(info.tier, t) ?? t('proton.unknownTier')}
                              </p>
                              {info.tier.toLowerCase() === 'borked' && (
                                <p className="flex items-start gap-2 text-xs text-[var(--caution)] leading-relaxed">
                                  <AlertTriangle className="w-3.5 h-3.5 mt-0.5 shrink-0" />
                                  {t('compat.borkedWarning')}
                                </p>
                              )}
                              {typeof info.total === 'number' && (
                                <div className="flex justify-between text-sm">
                                  <span className="text-[var(--text-muted)]">{t('compat.reports')}</span>
                                  <strong className="text-[var(--text)]">{new Intl.NumberFormat(language).format(info.total)}</strong>
                                </div>
                              )}
                              {info.confidence && (
                                <div className="flex justify-between text-sm">
                                  <span className="text-[var(--text-muted)]">{t('compat.confidence')}</span>
                                  <strong className="text-[var(--text)]">
                                    {info.confidence.toLowerCase() === 'strong' ? t('compat.confidenceStrong') :
                                     info.confidence.toLowerCase() === 'moderate' ? t('compat.confidenceModerate') :
                                     info.confidence.toLowerCase() === 'weak' ? t('compat.confidenceWeak') :
                                     info.confidence}
                                  </strong>
                                </div>
                              )}
                            </div>
                            <button
                              onClick={() => openExternal(`https://www.protondb.com/app/${current.appid}`)}
                              className="mt-4 w-full flex items-center justify-center gap-2 px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--action)] text-[var(--action-fg)] hover:bg-[var(--action-hover)] transition-colors"
                            >
                              <ExternalLink className="w-4 h-4" /> {t('compat.viewProtondb')}
                            </button>
                          </article>
                        )}

                        <article className="p-4 rounded-xl bg-[var(--surface)] border border-[var(--border)]">
                          <h3 className="text-base font-bold mb-3 text-[var(--text)]">{t('compat.bottleneck')}</h3>
                          <p className="text-sm text-[var(--text-muted)] mb-3">{rules.bottleneck}</p>
                          <p className="text-sm text-[var(--text)]">{rules.summary}</p>
                        </article>
    </div>
  );
}
