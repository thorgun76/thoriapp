import { useIdioma } from '../i18n/ContextoIdioma';
import type { Hardware } from '../lib/types';
import type { PerfilesDelJuegoProps } from './PerfilesDelJuego';
import { PerfilesDelJuego } from './PerfilesDelJuego';

interface GameHeaderControlsProps {
  hardware: Hardware | null;
  hardwareLoading?: boolean;
  hardwareError?: string | null;
  perfiles: PerfilesDelJuegoProps;
}

/**
 * Franja de controles de la cabecera de la ficha, fuera de su navegación sticky.
 * El hardware conserva los datos detectados y se consulta bajo demanda; al abrirlo
 * ocupa su propia fila, nunca una columna de las secciones de compatibilidad/ajustes.
 */
export function GameHeaderControls({ hardware, hardwareLoading, hardwareError, perfiles }: GameHeaderControlsProps) {
  const { t, language } = useIdioma();
  const ram = hardware?.ram_gb;
  const ramVisible = ram == null ? t('hardware.noData') : `${new Intl.NumberFormat(language, {
    minimumFractionDigits: 1, maximumFractionDigits: 1, useGrouping: false,
  }).format(ram)} GB`;
  return (
    <section
      aria-label={t('hardware.controls')}
      className="mb-4 flex min-w-0 flex-wrap items-start gap-2"
    >
      <div className="min-w-0 flex-[1_1_28rem]">
        <PerfilesDelJuego {...perfiles} />
      </div>

      {hardwareError ? (
        <p role="status" className="text-xs text-[var(--text-muted)] break-words min-w-0">
          {t('hardware.error', { detail: hardwareError })}
        </p>
      ) : hardwareLoading ? (
        <p role="status" className="text-xs text-[var(--text-muted)]">{t('hardware.loading')}</p>
      ) : hardwareLoading === false && !hardware ? (
        <p role="status" className="text-xs text-[var(--text-muted)]">{t('hardware.unavailable')}</p>
      ) : null}

      {hardware && (
        <details className="min-w-0 max-w-full rounded-xl bg-[var(--surface)] border border-[var(--border)] open:basis-full">
          <summary className="cursor-pointer rounded-xl px-3 py-2 text-sm font-semibold text-[var(--text)] hover:bg-[var(--card-hover)]">
            {t('hardware.title')}
          </summary>
          <dl className="grid grid-cols-1 gap-x-6 gap-y-2 border-t border-[var(--border)] p-3 text-sm sm:grid-cols-2 lg:grid-cols-3">
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">{t('hardware.system')}</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.distro || t('hardware.noData')}</dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">{t('hardware.graphics')}</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.gpu || t('hardware.noData')}</dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">CPU</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.cpu || t('hardware.noData')}</dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">RAM</dt>
              <dd className="break-words font-semibold text-[var(--text)]">
                {ramVisible}
              </dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">Kernel</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.kernel || t('hardware.noData')}</dd>
            </div>
            {hardware.ntsync && (
              <div className="min-w-0">
                <dt className="text-[var(--text-muted)]">NTSYNC</dt>
                <dd className="font-semibold text-[var(--compatible)]">{t('hardware.available')}</dd>
              </div>
            )}
          </dl>
        </details>
      )}
    </section>
  );
}
