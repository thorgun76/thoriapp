import { useState } from 'react';
import { ArrowDownAZ, ArrowUpAZ, Filter, Gamepad2, Home, RefreshCw, Stethoscope } from 'lucide-react';
import { api } from '../lib/api';
import type { Game, LauncherFilter } from '../lib/types';
import { matchesSearch } from '../lib/format';
import { GameCard } from './GameCard';

const matchesQuery = (g: Game, query: string) => matchesSearch(g.name, query);

/**
 * Orden de la rejilla. Solo alfabético: la biblioteca no trae horas jugadas ni
 * fecha de la última partida, así que ordenar por «recientes» o «más jugados»
 * sería inventarse datos. El nombre se compara sin acentos ni mayúsculas para
 * que «Á» quede junto a «A» y no al final.
 */
export type SortOrder = 'az' | 'za';

export function sortGames(games: Game[], order: SortOrder): Game[] {
  const collator = new Intl.Collator('es', { sensitivity: 'base', numeric: true });
  return [...games].sort((a, b) => {
    const cmp = collator.compare(a.name, b.name);
    return order === 'az' ? cmp : -cmp;
  });
}

/** Juegos de Steam filtrados por texto y launcher. */
export function filterSteamGames(library: Game[], query: string, launcherFilter: LauncherFilter) {
  return library.filter(
    (g) => matchesQuery(g, query) && (launcherFilter === 'all' || launcherFilter === 'steam')
  );
}

/** Juegos de launchers externos (Lutris/Heroic/HeroNite) filtrados. */
export function filterExternalGames(
  externalGames: Game[],
  query: string,
  launcherFilter: LauncherFilter
) {
  return externalGames.filter(
    (g) => matchesQuery(g, query) && (launcherFilter === 'all' || g.launcher === launcherFilter)
  );
}

/** Contadores por launcher, calculados ANTES de filtrar para que no cambien. */
export function countByLauncher(library: Game[], externalGames: Game[]) {
  const count = (launcher: string) => externalGames.filter((g) => g.launcher === launcher).length;
  return {
    steam: library.length,
    lutris: count('lutris'),
    heroic: count('heroic'),
    heronite: count('heronite'),
  };
}

export type LauncherCounts = ReturnType<typeof countByLauncher>;

interface LibraryViewProps {
  games: Game[];
  counts: LauncherCounts;
  launcherFilter: LauncherFilter;
  externalCount: number;
  /** Copias de juegos que ya están en Steam y por eso no se listan. */
  hiddenDuplicates?: number;
  /** Hay texto escrito en el buscador global (sin contar espacios). */
  queryActive?: boolean;
  /**
   * Juegos detectados en total, **sin** aplicar búsqueda, plataforma ni la visibilidad de
   * launchers externos. Sirve para no decir «no hay juegos instalados» cuando sí los hay:
   * es lo único que distingue un vacío real de uno producido por la vista.
   *
   * `LibraryView` no lo recalcula: el filtrado es de `App`.
   */
  detectedTotal?: number;
  /** Juegos de Heronite desinstalados: siguen en su library.json y se ocultan. */
  heroniteUninstalled?: number;
  showExternalGames: boolean;
  scanningLaunchers: boolean;
  onFilterChange: (filter: LauncherFilter) => void;
  onToggleExternal: () => void;
  onRescan: () => void;
  onOpenGame: (game: Game) => void;
  /** Comando del perfil guardado de cada juego (por appid); los demás no lo tienen. */
  /**
   * Comando rápido por **clave de identidad del juego** (`juego_id`, la que calcula Rust),
   * no por AppID: todos los juegos externos comparten el AppID 0 y compartirían comando.
   */
  quickCommands?: Record<string, string>;
  onCopyCommand?: (command: string) => void;
}

/** Rejilla de juegos instalados con filtros por plataforma. */
export function LibraryView({
  games,
  counts,
  launcherFilter,
  externalCount,
  hiddenDuplicates = 0,
  // `heroniteUninstalled` se sigue aceptando (App lo pasa) pero ya no se pinta: el
  // recuento de juegos desinstalados de Heronite era ruido en la cabecera.
  heroniteUninstalled: _heroniteUninstalled,
  showExternalGames,
  scanningLaunchers,
  onFilterChange,
  onToggleExternal,
  onRescan,
  onOpenGame,
  quickCommands = {},
  onCopyCommand,
  queryActive = false,
  detectedTotal = 0,
}: LibraryViewProps) {
  // Diagnóstico de carátulas: muestra en un modal qué archivos hay realmente en
  // cada launcher, para depurar sin adivinar nombres.
  const [diagnostic, setDiagnostic] = useState<string | null>(null);
  const [sortOrder, setSortOrder] = useState<SortOrder>('az');
  const shown = sortGames(games, sortOrder);

  // Por qué la rejilla está vacía. `games` llega ya filtrada, así que la longitud sola no
  // distingue los casos: hay que decir la causa con el contexto que pasa `App`. El orden
  // importa — el vacío real manda sobre cualquier filtro, porque no depende de ellos.
  const motivoVacio =
    detectedTotal === 0
      ? ({
          titulo: 'No se encontraron juegos',
          detalle:
            'Thoriapp no ha detectado ningún juego instalado. Re-escanea si has instalado alguno con la app abierta.',
        } as const)
      : queryActive && launcherFilter !== 'all'
        ? ({
            titulo: 'Ningún juego coincide',
            detalle:
              'Quita la búsqueda o cambia el filtro de plataforma para ver los juegos detectados.',
          } as const)
        : queryActive
          ? ({ titulo: 'Ningún juego coincide', detalle: 'Prueba con otro texto en el buscador.' } as const)
          : launcherFilter !== 'all'
            ? ({
                titulo: 'Ningún juego coincide',
                detalle:
                  'El filtro de plataforma no deja ningún juego a la vista. Cámbialo para ver los demás.',
              } as const)
            : ({
                titulo: 'Ningún juego coincide',
                detalle:
                  'Los juegos detectados son de launchers externos y ahora están ocultos. Muéstralos para verlos.',
              } as const);

  const runDiagnostic = async () => {
    try {
      setDiagnostic(await api.diagnoseCovers());
    } catch (e) {
      setDiagnostic(`Error: ${String(e)}`);
    }
  };

  const filters: { key: LauncherFilter; label: string; activeClass: string }[] = [
    {
      key: 'all',
      label: `Todos (${counts.steam + counts.lutris + counts.heroic + counts.heronite})`,
      activeClass: 'bg-[var(--action)] text-[var(--action-fg)]',
    },
    {
      key: 'steam',
      label: `Steam (${counts.steam})`,
      activeClass: 'bg-[#1b2838] text-white shadow-lg shadow-[#1b2838]/20',
    },
    {
      key: 'lutris',
      label: `Lutris (${counts.lutris})`,
      activeClass: 'bg-[#f97316] text-white shadow-lg shadow-[#f97316]/20',
    },
    {
      key: 'heroic',
      label: `Heroic (${counts.heroic})`,
      activeClass: 'bg-[#3b82f6] text-white shadow-lg shadow-[#3b82f6]/20',
    },
    {
      key: 'heronite',
      label: `Heronite (${counts.heronite})`,
      activeClass: 'bg-[#a855f7] text-white shadow-lg shadow-[#a855f7]/20',
    },
  ];

  return (
    <div className="max-w-6xl mx-auto">
      <div className="flex flex-wrap items-start justify-between gap-3 mb-4">
        <div className="min-w-0">
          <p className="text-xs text-[var(--text-muted)] mb-2">Biblioteca</p>
          <h2 className="text-2xl font-bold">Juegos instalados</h2>
          {hiddenDuplicates > 0 && (
            // Transparencia: el usuario ve sus launchers y podría pensar que la
            // app ha perdido juegos. Se explica que es intencionado.
            <p className="text-xs text-[var(--text-dim)] mt-1">
              {hiddenDuplicates === 1
                ? '1 juego ya está en Steam, así que no se repite desde otro launcher'
                : `${hiddenDuplicates} juegos ya están en Steam, así que no se repiten desde otros launchers`}
            </p>
          )}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          {externalCount > 0 && (
            <button
              onClick={onToggleExternal}
              className={`px-4 py-2 rounded-lg text-sm font-semibold transition-colors flex items-center gap-2 ${
                showExternalGames
                  ? 'bg-action/10 text-[var(--action)] border border-action/30'
                  : 'bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)]'
              }`}
            >
              <Gamepad2 className="w-4 h-4" />
              {showExternalGames ? 'Ocultar' : 'Mostrar'} launchers externos ({externalCount})
            </button>
          )}
          <button
            onClick={onRescan}
            disabled={scanningLaunchers}
            className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors flex items-center gap-2 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {scanningLaunchers ? (
              <>
                <div className="w-4 h-4 border-2 border-text-muted/30 border-t-[var(--text-muted)] rounded-full animate-spin"></div>
                Escaneando...
              </>
            ) : (
              <>
                <RefreshCw className="w-4 h-4" />
                Re-escanear
              </>
            )}
          </button>
          <button
            onClick={runDiagnostic}
            title="Ver qué carpetas de carátulas se están leyendo"
            aria-label="Ver qué carpetas de carátulas se están leyendo"
            className="px-3 py-2 rounded-lg text-sm bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors flex items-center gap-2"
          >
            <Stethoscope className="w-4 h-4" aria-hidden="true" />
          </button>
        </div>
      </div>

      {/* FILTROS POR LAUNCHER + ORDEN: una sola zona de controles.
          Antes el panel de filtros ocupaba una franja entera con su propio borde, título y
          rejilla de cinco botones, y el orden flotaba en otra fila más abajo. Juntos ocupan
          una línea y dejan el contenido más arriba. En ventanas estrechas hacen wrap. */}
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 mb-4">
        <div className="flex flex-wrap items-center gap-1.5 min-w-0">
          <Filter className="w-4 h-4 text-[var(--action)] shrink-0" aria-hidden="true" />
          <span className="text-xs font-semibold text-[var(--text-muted)] mr-1">Plataforma</span>
          {filters.map((f) => (
            <button
              key={f.key}
              onClick={() => onFilterChange(f.key)}
              aria-pressed={launcherFilter === f.key}
              className={`px-3 py-1.5 rounded-lg text-xs font-semibold transition-colors ${
                launcherFilter === f.key
                  ? f.activeClass
                  : 'bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:border-action/50'
              }`}
            >
              {f.label}
            </button>
          ))}
        </div>

        {games.length > 1 && (
          <div className="flex items-center gap-2 sm:ml-auto">
            <span className="text-xs text-[var(--text-muted)]">Ordenar</span>
            <div className="flex rounded-lg border border-[var(--border)] overflow-hidden">
              {([
                { key: 'az' as const, label: 'A-Z', Icon: ArrowDownAZ, title: 'Nombre, de la A a la Z' },
                { key: 'za' as const, label: 'Z-A', Icon: ArrowUpAZ, title: 'Nombre, de la Z a la A' },
              ]).map(({ key, label, Icon, title }) => (
                <button
                  key={key}
                  onClick={() => setSortOrder(key)}
                  title={title}
                  aria-pressed={sortOrder === key}
                  className={`flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold transition-colors ${
                    sortOrder === key
                      ? 'bg-action/15 text-[var(--action)]'
                      : 'bg-[var(--surface)] text-[var(--text-muted)] hover:bg-[var(--card-hover)]'
                  }`}
                >
                  <Icon className="w-3.5 h-3.5" aria-hidden="true" />
                  {label}
                </button>
              ))}
            </div>
          </div>
        )}
      </div>

      {games.length === 0 ? (
        <div className="text-center py-16">
          <Home className="w-12 h-12 text-[var(--text-dim)] mx-auto mb-4" />
          <p className="text-[var(--text-muted)]">{motivoVacio.titulo}</p>
          <p className="text-xs text-[var(--text-dim)] mt-2">{motivoVacio.detalle}</p>
        </div>
      ) : (
        <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4">
          {shown.map((g) => (
            <GameCard
              key={`${g.launcher || 'steam'}-${g.appid || g.name}`}
              game={g}
              onOpen={onOpenGame}
              quickCommand={g.juego_id ? (quickCommands[g.juego_id] ?? null) : null}
              onCopyCommand={onCopyCommand}
            />
          ))}
        </div>
      )}

      {diagnostic !== null && (
        <div
          className="fixed inset-0 z-50 bg-black/60 flex items-center justify-center p-6"
          onClick={() => setDiagnostic(null)}
        >
          <div
            className="bg-[var(--surface)] border border-[var(--border)] rounded-xl max-w-3xl w-full max-h-[80vh] flex flex-col"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between p-4 border-b border-[var(--border)]">
              <h3 className="font-semibold">Diagnóstico de carátulas</h3>
              <button
                onClick={() => setDiagnostic(null)}
                className="px-3 py-1 rounded-lg text-sm bg-[var(--card)] border border-[var(--border)] hover:bg-[var(--card-hover)]"
              >
                Cerrar
              </button>
            </div>
            <pre className="p-4 text-xs overflow-auto whitespace-pre-wrap text-[var(--text-muted)] font-mono">
              {diagnostic}
            </pre>
          </div>
        </div>
      )}
    </div>
  );
}
