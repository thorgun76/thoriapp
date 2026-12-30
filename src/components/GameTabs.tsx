import { ShieldCheck, Zap, type LucideIcon } from 'lucide-react';
import type { View } from '../lib/types';
import { useIdioma } from '../i18n/ContextoIdioma';
import type { TranslationKey } from '../i18n/recursos';

/** Las dos pestañas que existen dentro de un juego. */
export type GameTab = Extract<View, 'compatibility' | 'recommendations'>;

interface TabDef {
  id: GameTab;
  label: Extract<TranslationKey, 'gameTabs.compatibility' | 'gameTabs.optimization'>;
  hint: Extract<TranslationKey, 'gameTabs.compatibilityHint' | 'gameTabs.optimizationHint'>;
  Icon: LucideIcon;
}

/**
 * Definición de las pestañas, en el orden en que se pintan.
 *
 * Se declaran aquí y no dentro del componente para que el test pueda comprobar
 * que cada pestaña existe sin depender del marcado.
 */
export const GAME_TABS: TabDef[] = [
  {
    id: 'compatibility',
    label: 'gameTabs.compatibility',
    hint: 'gameTabs.compatibilityHint',
    Icon: ShieldCheck,
  },
  {
    id: 'recommendations',
    label: 'gameTabs.optimization',
    hint: 'gameTabs.optimizationHint',
    Icon: Zap,
  },
];

/**
 * Selector compacto de la cabecera persistente de la ficha.
 * Conserva la semántica y las tres señales de selección (fondo, borde y título).
 * Los resúmenes siguen disponibles al lector de pantalla y como ayuda al pasar el ratón.
 */
export function GameTabs({
  view,
  onSelect,
}: {
  /** Pestaña activa. */
  view: View;
  onSelect: (tab: GameTab) => void;
}) {
  const { t } = useIdioma();
  return (
    <div
      className="flex flex-wrap items-center gap-2 min-w-0 max-w-full"
      role="tablist"
      aria-label={t('gameTabs.label')}
    >
      {GAME_TABS.map(({ id, label, hint, Icon }) => {
        const active = view === id;
        return (
          <button
            key={id}
            role="tab"
            type="button"
            aria-selected={active}
            onClick={() => onSelect(id)}
            title={t(hint)}
            className={`group flex min-w-0 max-w-full items-center justify-center gap-1.5 px-3 py-1.5 rounded-lg border-2 text-left cursor-pointer transition-colors duration-200 motion-reduce:transition-none focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:ring-action focus-visible:ring-offset-[var(--bg)] ${
              active
                ? 'bg-action/10 border-action'
                : 'bg-[var(--surface)] border-[var(--border)] hover:border-action/40 hover:bg-[var(--card-hover)]'
            }`}
          >
            <span
              className={`hidden sm:flex items-center justify-center w-5 h-5 rounded shrink-0 transition-colors duration-200 motion-reduce:transition-none ${
                active
                  ? 'bg-action text-[var(--bg)]'
                  : 'bg-action/15 text-[var(--action)] group-hover:bg-action/25'
              }`}
            >
              <Icon className="w-4 h-4" aria-hidden="true" />
            </span>
            <span className="min-w-0">
              <span
                className={`block text-sm font-semibold leading-tight break-words ${
                  active ? 'text-white' : 'text-[var(--text)]'
                }`}
              >
                {t(label)}
              </span>
              <span className="sr-only">{t(hint)}</span>
            </span>
          </button>
        );
      })}
    </div>
  );
}
