import type { Hardware } from '../lib/types';
import type { PerfilesDelJuegoProps } from './PerfilesDelJuego';
import { PerfilesDelJuego } from './PerfilesDelJuego';

interface GameHeaderControlsProps {
  hardware: Hardware | null;
  perfiles: PerfilesDelJuegoProps;
}

/**
 * Franja de controles de la cabecera de la ficha, fuera de su navegación sticky.
 * El hardware conserva los datos detectados y se consulta bajo demanda; al abrirlo
 * ocupa su propia fila, nunca una columna de las secciones de compatibilidad/ajustes.
 */
export function GameHeaderControls({ hardware, perfiles }: GameHeaderControlsProps) {
  return (
    <section
      aria-label="Controles de la ficha del juego"
      className="mb-4 flex min-w-0 flex-wrap items-start gap-2"
    >
      <div className="min-w-0 flex-[1_1_28rem]">
        <PerfilesDelJuego {...perfiles} />
      </div>

      {hardware && (
        <details className="min-w-0 max-w-full rounded-xl bg-[var(--surface)] border border-[var(--border)] open:basis-full">
          <summary className="cursor-pointer rounded-xl px-3 py-2 text-sm font-semibold text-[var(--text)] hover:bg-[var(--card-hover)]">
            Tu hardware
          </summary>
          <dl className="grid grid-cols-1 gap-x-6 gap-y-2 border-t border-[var(--border)] p-3 text-sm sm:grid-cols-2 lg:grid-cols-3">
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">Sistema</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.distro}</dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">Gráficos</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.gpu}</dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">CPU</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.cpu}</dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">RAM</dt>
              <dd className="break-words font-semibold text-[var(--text)]">
                {hardware.ram_gb == null ? 'Sin dato' : `${hardware.ram_gb.toFixed(1)} GB`}
              </dd>
            </div>
            <div className="min-w-0">
              <dt className="text-[var(--text-muted)]">Kernel</dt>
              <dd className="break-words font-semibold text-[var(--text)]">{hardware.kernel}</dd>
            </div>
            {hardware.ntsync && (
              <div className="min-w-0">
                <dt className="text-[var(--text-muted)]">NTSYNC</dt>
                <dd className="font-semibold text-[var(--compatible)]">✓ Disponible</dd>
              </div>
            )}
          </dl>
        </details>
      )}
    </section>
  );
}
