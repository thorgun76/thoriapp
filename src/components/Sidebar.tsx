import { Home, Star, Activity, MonitorDot, Settings } from 'lucide-react';
import type { SidebarView, EstadoObservador } from '../lib/types';
import logo from '../assets/thoriapp-logo.png';
import { useIdioma } from '../i18n/ContextoIdioma';
import type { Translate } from '../i18n/recursos';

interface SidebarProps {
  sidebarView: SidebarView;
  /** true si hay un juego abierto (la biblioteca muestra la vista de juego). */
  hasCurrentGame: boolean;
  libraryCount?: number;
  profilesCount?: number;
  benchmarksCount?: number;
  onNavigate: (view: SidebarView) => void;
  /** Estado del observador de procesos, si la app ya lo ha consultado. */
  observador?: EstadoObservador | null;
  /** Una preferencia fallida no debe quedar oculta al abandonar Configuración. */
  avisoObservador?: boolean;
}

interface NavItem {
  view: SidebarView;
  label: string;
  icon: typeof Home;
  badge?: number;
}

/** Menú lateral: navegación y detección de juegos. */
export function Sidebar({
  sidebarView,
  hasCurrentGame,
  libraryCount,
  profilesCount,
  benchmarksCount,
  onNavigate,
  observador,
  avisoObservador,
}: SidebarProps) {
  const { t } = useIdioma();
  const items: NavItem[] = [
    { view: 'library', label: t('navigation.library'), icon: Home, badge: libraryCount },
    { view: 'profiles', label: t('navigation.profiles'), icon: Star, badge: profilesCount },
    { view: 'benchmarks', label: t('navigation.benchmarks'), icon: Activity, badge: benchmarksCount },
  ];

  return (
    <aside className="w-64 bg-[var(--surface)] border-r border-[var(--border)] flex flex-col">
      {/* Brand */}
      <div className="p-5 border-b border-[var(--border)]">
        <div className="flex items-center gap-2.5">
          <img
            src={logo}
            alt="Thoriapp"
            className="w-9 h-9 rounded-xl object-contain"
            draggable={false}
          />
          <div className="min-w-0">
            <h1 className="text-base font-bold leading-tight text-white">Thoriapp</h1>
            <p className="text-[11px] leading-4 text-[var(--text-muted)] whitespace-nowrap">{t('navigation.tagline')}</p>
          </div>
        </div>
      </div>

      {/* Navigation */}
      <div className="flex-1 min-h-0 overflow-y-auto p-3 space-y-6">
        <div>
          <p className="text-xs font-semibold text-[var(--text-dim)] uppercase tracking-wider px-3 mb-2">
            {t('navigation.workspace')}
          </p>
          <nav className="space-y-1">
            {items.map(({ view, label, icon: Icon, badge }) => {
              const active =
                view === 'library'
                  ? sidebarView === 'library' && !hasCurrentGame
                  : sidebarView === view;

              return (
                <button
                  key={view}
                  type="button"
                  aria-label={label}
                  aria-current={active ? 'page' : undefined}
                  aria-describedby={badge === undefined ? undefined : `sidebar-recuento-${view}`}
                  onClick={() => onNavigate(view)}
                  className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm transition-colors ${
                    active
                      ? 'bg-action/10 text-[var(--action)] border border-action/20'
                      : 'text-[var(--text-muted)] hover:bg-[var(--card)] hover:text-white'
                  }`}
                >
                  <Icon className="w-4 h-4" />
                  <span>{label}</span>
                  {badge !== undefined && (
                    <span id={`sidebar-recuento-${view}`} className="ml-auto text-xs bg-action/20 text-[var(--action)] px-2 py-0.5 rounded-full">
                      {view === 'library' ? t('library.count', { count: badge }) : badge}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </div>

      </div>

      {/* Footer: indicador de solo lectura y acceso global a Configuración. */}
      <div className="shrink-0 p-4 border-t border-[var(--border)] space-y-3">
        <div>
          <span className="flex items-center gap-1.5 text-xs font-medium text-[var(--text-muted)]">
            <MonitorDot className="w-3.5 h-3.5" />
            {t('observer.title')}
          </span>
          <p className="mt-1 text-xs text-[var(--text-dim)] leading-snug break-words">
            {observador ? textoEstado(observador, t) : t('observer.noData')}
          </p>
          {avisoObservador && (
            <p className="mt-1 text-xs text-[var(--text-muted)]">{t('observer.preferenceWarning')}</p>
          )}
        </div>
        <button
          type="button"
          aria-label={t('settings.title')}
          aria-current={sidebarView === 'settings' ? 'page' : undefined}
          onClick={() => onNavigate('settings')}
          className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm transition-colors ${
            sidebarView === 'settings'
              ? 'bg-action/10 text-[var(--action)] border border-action/20'
              : 'text-[var(--text-muted)] hover:bg-[var(--card)] hover:text-white'
          }`}
        >
          <Settings className="w-4 h-4" aria-hidden="true" />
          <span>{t('settings.title')}</span>
        </button>
      </div>
    </aside>
  );
}

/**
 * Texto del estado del observador.
 *
 * Todo lo que se decide aquí viene ya decidido por Rust: qué juegos se ven y con qué nombre
 * comercial. React no adivina nombres ni sustituye el juego observado por el seleccionado en
 * la interfaz, que no es evidencia de nada.
 */
function textoEstado(o: EstadoObservador, t: Translate): string {
  if (!o.activo) {
    return t('observer.off');
  }
  if (o.estado === 'sin_visibilidad') {
    return t('observer.noVisibility');
  }
  if (o.estado !== 'observando') {
    return t('observer.waiting');
  }
  const juegos = o.juegos ?? [];
  if (juegos.length === 0) {
    return t('observer.waiting');
  }
  // Varios juegos a la vez: se dicen todos, sin elegir uno y callar el resto.
  if (juegos.length > 1) {
    const nombres = juegos.map((j) => j.nombre ?? t('observer.unknownGame'));
    return t('observer.multiple', { names: nombres.join(', ') });
  }
  const unico = juegos[0];
  if (unico.nombre) {
    return t('observer.running', { name: unico.nombre });
  }
  // Se vio un juego pero no se pudo poner nombre: se dice tal cual. Solo aquí, cuando de
  // verdad no se puede identificar.
  return t('observer.unknownIdentity');
}
