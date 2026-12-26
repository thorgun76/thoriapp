import { useEffect, useRef, useState } from 'react';
import { ArrowDownAZ, ArrowLeft, ArrowUpAZ, Archive, Filter, Gamepad2, Home, RefreshCw, Stethoscope } from 'lucide-react';
import { api } from '../lib/api';
import type { CoberturaDeBibliotecaIpc, JuegoConDatos } from '../lib/api';
import type { Game, LauncherFilter } from '../lib/types';
import type { FuenteInstalada } from '../hooks/useLibrary';
import { matchesSearch } from '../lib/format';
import { GameCard } from './GameCard';
import { GameCardHistorica } from './GameCardHistorica';

const matchesQuery = (g: Game, query: string) => matchesSearch(g.name, query);

/**
 * Juegos históricos filtrados por el **buscador de la sección**.
 *
 * Se reutiliza `matchesSearch`, la misma comparación sin acentos que usa la biblioteca
 * instalada, pero sobre `etiqueta`, que es el nombre que resolvió Rust. No hay filtro por
 * plataforma: el inventario no trae un lanzador fiable para un juego ausente, y ofrecer ese
 * filtro obligaría a deducirlo del nombre o inventarlo.
 */
export function filterJuegosHistoricos(juegos: JuegoConDatos[], query: string): JuegoConDatos[] {
  if (!query.trim()) return juegos;
  return juegos.filter((j) => matchesSearch(j.etiqueta, query));
}

/** Mismo orden alfabético que la rejilla instalada, sobre `etiqueta`. */
export function sortJuegosHistoricos(juegos: JuegoConDatos[], order: SortOrder): JuegoConDatos[] {
  const collator = new Intl.Collator('es', { sensitivity: 'base', numeric: true });
  return [...juegos].sort((a, b) => {
    const cmp = collator.compare(a.etiqueta, b.etiqueta);
    return order === 'az' ? cmp : -cmp;
  });
}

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
  showExternalGames: boolean;
  /**
   * [INC-06.B.2.2] Reescaneo integral en vuelo (bandera de `App`): deshabilita «Re-escanear»
   * y muestra «Escaneando...» en el botón. La barra superior es la que anuncia el escaneo.
   */
  scanningLaunchers: boolean;
  /**
   * [INC-06.B.2.2] Aviso persistente de cobertura limitada o de fallo IPC, calculado por la
   * derivación común (`derivaDeBiblioteca` en `useLibrary`). `null` si no hay nada que decir.
   */
  avisoDeCobertura?: string | null;
  /**
   * [INC-06.B.2.2 / PUB-STEAM.2.C] El último resultado válido acreditó que la biblioteca
   * **soportada** está vacía (al menos una fuente soportada, todas completas o ausentes,
   * cero visibles y ningún fallo posterior). Solo con esto se puede decir «no se encontraron
   * juegos»; sin ello (p. ej. carga inicial pendiente, cobertura limitada o fallo) el vacío
   * no afirma ausencia.
   */
  vacioConfirmado?: boolean;
  /**
   * [PUB-STEAM.2.C] Fuentes soportadas según la cobertura de la última respuesta válida
   * (`derivaDeBiblioteca` en `useLibrary`). La vista **no** supone cuáles están soportadas:
   * deriva de aquí sus filtros de plataforma. Vacío mientras no haya respuesta válida o si
   * todas las fuentes están deshabilitadas.
   */
  fuentesSoportadas?: FuenteInstalada[];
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
  /**
   * [6.5.E.1] Pide la biblioteca histórica. `App` es la única que arranca la petición:
   * aquí solo se avisa del clic, para que no haya dos puntos de lanzamiento ni peticiones
   * al montar la vista.
   */
  onVerNoInstalados?: () => void;
  /** [UX-08] Abre la confirmación global; no borra directamente desde la rejilla. */
  onEliminarTodasLasComparaciones?: () => void;
}

/**
 * Estado de la biblioteca histórica. `listo` con `juegos: []` significa «no hay ninguno»,
 * que es distinto de `inactivo` (nadie lo ha pedido) y de `error` (no se pudo leer).
 */
export type EstadoBibliotecaHistorica =
  | { estado: 'inactivo' }
  | { estado: 'cargando' }
  | {
      estado: 'listo';
      juegos: JuegoConDatos[];
      cobertura: CoberturaDeBibliotecaIpc;
      /** IDs sin ficha en esta consulta; los aporta Rust. */
      idsSinFicha?: string[];
    }
  | { estado: 'error'; mensaje: string };

/** Texto de la advertencia de cobertura. `null` cuando no hay nada que advertir. */
export function avisoDeCobertura(c: CoberturaDeBibliotecaIpc): string | null {
  switch (c) {
    case 'completa':
      return null;
    case 'parcial':
      return 'No se pudo consultar toda la biblioteca. Algunos juegos podrían seguir instalados.';
    case 'no_disponible':
      return 'No se pudo consultar la biblioteca. Estos juegos conservan sus pruebas, pero no se puede confirmar que falten.';
  }
}

/**
 * Vista de la biblioteca histórica (juegos no detectados que conservan pruebas).
 *
 * [6.5.E.1.r1 / A01, A05] Es una **vista propia**, no una sección dentro de la rejilla
 * instalada: `App` la monta en lugar de `LibraryView`, nunca a la vez. Antes vivía bajo la
 * rejilla con un botón que la desplegaba, así que las dos rejillas coexistían y el botón
 * quedaba al final de la lista, inalcanzable con muchos juegos o con la biblioteca vacía.
 *
 * Mantiene su propio estado de búsqueda y orden: al volver de las pruebas de un juego se
 * vuelve a montar con el contexto que `App` conserva en `historicosContexto`.
 *
 * No pide nada al montarse salvo que no haya resultados: `App` es la única que arranca la
 * petición y decide cuándo.
 */
export function BibliotecaHistoricaView({
  estado,
  query,
  sortOrder,
  onQueryChange,
  onSortOrderChange,
  onVolver,
  onAbrir,
  onReintentar,
  onAbrirSinFicha,
}: {
  estado: EstadoBibliotecaHistorica;
  query: string;
  sortOrder: SortOrder;
  onQueryChange: (query: string) => void;
  onSortOrderChange: (order: SortOrder) => void;
  onVolver: () => void;
  onAbrir: (juego: JuegoConDatos) => void;
  onReintentar: () => void;
  /** null es recuperación explícita cuando no se pudo comprobar la cobertura. */
  onAbrirSinFicha?: (ids: string[] | null) => void;
}) {
  const visibles =
    estado.estado === 'listo'
      ? sortJuegosHistoricos(filterJuegosHistoricos(estado.juegos, query), sortOrder)
      : [];

  const aviso = estado.estado === 'listo' ? avisoDeCobertura(estado.cobertura) : null;

  return (
    <section aria-labelledby="no-instalados">
      <div className="flex flex-wrap items-start justify-between gap-3 mb-5">
        <div className="min-w-0">
          <h2 id="no-instalados" className="text-2xl font-bold">
            Juegos no detectados
          </h2>
          <p className="text-xs text-[var(--text-dim)] mt-1">
            Juegos que conservan grabaciones o comparaciones y no aparecen en tu biblioteca.
          </p>
        </div>
        <button
          type="button"
          onClick={onVolver}
          className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors flex items-center gap-2"
        >
          <ArrowLeft className="w-4 h-4" aria-hidden="true" />
          Volver a instalados
        </button>
      </div>

      {estado.estado === 'cargando' && (
        <p className="text-sm text-[var(--text-dim)]">Buscando juegos no detectados…</p>
      )}

      {estado.estado === 'error' && (
        <div className="space-y-3">
          <p
            role="alert"
            className="p-3 rounded-lg bg-[var(--caution-bg)] border border-[var(--caution)] text-sm"
          >
            No se pudieron consultar los juegos no detectados: {estado.mensaje}
          </p>
          <button
            type="button"
            onClick={onReintentar}
            className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)]"
          >
            Reintentar
          </button>
          {onAbrirSinFicha && (
            <button type="button" onClick={() => onAbrirSinFicha(null)}
              data-testid="comparaciones-sin-ficha"
              className="ml-2 px-4 py-2 rounded-lg text-sm font-semibold border border-[var(--border)] hover:border-action/50">
              Consultar comparaciones sin cobertura verificada
            </button>
          )}
        </div>
      )}

      {estado.estado === 'listo' && !!estado.idsSinFicha?.length && onAbrirSinFicha && (
        <div className="mb-4">
          <button type="button" data-testid="comparaciones-sin-ficha"
            onClick={() => onAbrirSinFicha(estado.idsSinFicha!)}
            className="px-4 py-2 rounded-lg text-sm font-semibold border border-[var(--border)] hover:border-action/50">
            Comparaciones sin ficha ({estado.idsSinFicha.length})
          </button>
          <p className="text-xs text-[var(--text-dim)] mt-1">Datos conservados sin una ficha disponible acreditada.</p>
        </div>
      )}
      {aviso && (
        <p className="p-3 mb-4 rounded-lg bg-[var(--caution-bg)] border border-[var(--caution)] text-sm">
          {aviso}
        </p>
      )}

      {estado.estado === 'listo' && (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center gap-2">
            <input
              type="search"
              value={query}
              onChange={(e) => onQueryChange(e.target.value)}
              placeholder="Buscar entre los no detectados"
              aria-label="Buscar entre los juegos no detectados"
              className="flex-1 min-w-[12rem] px-3 py-2 rounded-lg text-sm bg-[var(--surface)] border border-[var(--border)]"
            />
            <button
              type="button"
              onClick={() => onSortOrderChange(sortOrder === 'az' ? 'za' : 'az')}
              className="px-3 py-2 rounded-lg text-sm bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] flex items-center gap-1.5"
              aria-label={sortOrder === 'az' ? 'Ordenar de la Z a la A' : 'Ordenar de la A a la Z'}
            >
              {sortOrder === 'az' ? (
                <ArrowDownAZ className="w-4 h-4" aria-hidden="true" />
              ) : (
                <ArrowUpAZ className="w-4 h-4" aria-hidden="true" />
              )}
              {sortOrder === 'az' ? 'A–Z' : 'Z–A'}
            </button>
          </div>

          {visibles.length === 0 ? (
            <div className="text-center py-10">
              <Archive className="w-10 h-10 text-[var(--text-dim)] mx-auto mb-3" />
              <p className="text-[var(--text-muted)]">
                {estado.juegos.length === 0
                  ? 'No hay juegos pendientes de la biblioteca que conserven grabaciones o comparaciones.'
                  : 'Ningún juego coincide con la búsqueda.'}
              </p>
            </div>
          ) : (
            <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4">
              {visibles.map((j) => (
                <GameCardHistorica key={j.clave} juego={j} onVerPruebas={onAbrir} />
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}

/** Rejilla de juegos instalados con filtros por plataforma. */
export function LibraryView({
  games,
  counts,
  launcherFilter,
  externalCount,
  hiddenDuplicates = 0,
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
  avisoDeCobertura = null,
  vacioConfirmado = false,
  fuentesSoportadas,
  onVerNoInstalados,
  onEliminarTodasLasComparaciones,
}: LibraryViewProps) {
  // Diagnóstico de carátulas: muestra en un modal qué archivos hay realmente en
  // cada launcher, para depurar sin adivinar nombres.
  const [diagnostic, setDiagnostic] = useState<string | null>(null);
  const [sortOrder, setSortOrder] = useState<SortOrder>('az');
  const [gestionAbierta, setGestionAbierta] = useState(false);
  const gestionRaizRef = useRef<HTMLDivElement>(null);
  const gestionBotonRef = useRef<HTMLButtonElement>(null);

  // Mismo patrón de cierre que los menús de Perfiles: el clic consumado se
  // escucha en captura para incluir la cabecera y el sidebar, sin cancelar
  // la acción del control exterior. Escape devuelve el foco al disparador.
  useEffect(() => {
    if (!gestionAbierta) return;
    const alPulsarFuera = (e: MouseEvent) => {
      const raiz = gestionRaizRef.current;
      if (raiz && e.target instanceof Node && !raiz.contains(e.target)) {
        setGestionAbierta(false);
      }
    };
    const alPulsarTecla = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || e.defaultPrevented) return;
      const raiz = gestionRaizRef.current;
      if (!raiz) return;
      setGestionAbierta(false);
      // Si otro control abrió un diálogo, su Escape y su foco tienen prioridad.
      if (raiz.closest('[inert]')) return;
      e.stopPropagation();
      gestionBotonRef.current?.focus();
    };
    document.addEventListener('click', alPulsarFuera, true);
    document.addEventListener('keydown', alPulsarTecla);
    return () => {
      document.removeEventListener('click', alPulsarFuera, true);
      document.removeEventListener('keydown', alPulsarTecla);
    };
  }, [gestionAbierta]);
  const shown = sortGames(games, sortOrder);

  // [PUB-STEAM.2.C] Filtros de plataforma derivados de las fuentes **soportadas** según la
  // última respuesta válida. La vista no supone qué lanzadores están soportados: si aún no
  // hay respuesta válida la lista llega vacía y no se ofrece ningún filtro.
  const soportadas = fuentesSoportadas ?? [];
  // Con una sola fuente soportada no hay nada que filtrar: se oculta toda la sección.
  const mostrarFiltros = soportadas.length > 1;
  // La **selección efectiva** la calcula `App` antes de filtrar los juegos y llega ya
  // resuelta en `launcherFilter`: aquí solo se presenta, sin volver a deducirla.

  // Por qué la rejilla está vacía. `games` llega ya filtrada, así que la longitud sola no
  // distingue los casos: hay que decir la causa con el contexto que pasa `App`. El orden
  // importa — el vacío real manda sobre cualquier filtro, porque no depende de ellos.
  // Se calcula con una función y no con una cadena de ternarios: hay cinco causas y el orden
  // importa. El vacío confirmado (la última respuesta acreditó ausencia de juegos en las
  // cuatro fuentes) manda sobre cualquier filtro, porque no depende de ellos. Sin vacío
  // confirmado no se afirma que no haya juegos instalados: puede faltar la carga inicial,
  // haber cobertura limitada o un fallo. El resto del orden es el de siempre.
  const motivoVacio = (): { titulo: string; detalle: string } => {
    if (detectedTotal === 0) {
      if (vacioConfirmado) {
        return {
          titulo: 'No se encontraron juegos',
          detalle:
            'No se han detectado juegos instalados en las plataformas compatibles. Re-escanea si has instalado alguno con la app abierta.',
        };
      }
      if (avisoDeCobertura !== null) {
        return {
          titulo: 'No hay juegos que mostrar',
          detalle:
            'La última consulta de la biblioteca no se pudo completar del todo. Re-escanea para volver a intentarlo.',
        };
      }
      return {
        titulo: 'No hay juegos que mostrar',
        detalle: 'La biblioteca todavía no está disponible.',
      };
    }
    if (queryActive && launcherFilter !== 'all') {
      return {
        titulo: 'Ningún juego coincide',
        detalle:
          'Quita la búsqueda o cambia el filtro de plataforma para ver los juegos detectados.',
      };
    }
    if (queryActive) {
      return { titulo: 'Ningún juego coincide', detalle: 'Prueba con otro texto en el buscador.' };
    }
    if (launcherFilter !== 'all') {
      return {
        titulo: 'Ningún juego coincide',
        detalle:
          'El filtro de plataforma no deja ningún juego a la vista. Cámbialo para ver los demás.',
      };
    }
    return {
      titulo: 'Ningún juego coincide',
      detalle:
        'Los juegos detectados son de launchers externos y ahora están ocultos. Muéstralos para verlos.',
    };
  };

  const runDiagnostic = async () => {
    try {
      setDiagnostic(await api.diagnoseCovers());
    } catch (e) {
      setDiagnostic(`Error: ${String(e)}`);
    }
  };

  // [PUB-STEAM.2.C] Etiqueta y color de cada fuente. Se conservan los cuatro lanzadores
  // (incluidos los externos) para reincorporarlos sin tocar la vista: la lista de filtros
  // visibles se decide por `fuentesSoportadas`, no por esta tabla.
  const ETIQUETAS_DE_FUENTE: Record<
    FuenteInstalada,
    { label: string; activeClass: string }
  > = {
    steam: {
      label: `Steam (${counts.steam})`,
      activeClass: 'bg-[#1b2838] text-white shadow-lg shadow-[#1b2838]/20',
    },
    lutris: {
      label: `Lutris (${counts.lutris})`,
      activeClass: 'bg-[#f97316] text-white shadow-lg shadow-[#f97316]/20',
    },
    heroic: {
      label: `Heroic (${counts.heroic})`,
      activeClass: 'bg-[#3b82f6] text-white shadow-lg shadow-[#3b82f6]/20',
    },
    heronite: {
      label: `Heronite (${counts.heronite})`,
      activeClass: 'bg-[#a855f7] text-white shadow-lg shadow-[#a855f7]/20',
    },
  };

  const filters: { key: LauncherFilter; label: string; activeClass: string }[] = [
    {
      key: 'all',
      label: `Todos (${counts.steam + counts.lutris + counts.heroic + counts.heronite})`,
      activeClass: 'bg-[var(--action)] text-[var(--action-fg)]',
    },
    // Solo las fuentes soportadas, en el orden de `FUENTES_INSTALADAS`. Una fuente
    // soportada con cero juegos conserva su filtro.
    ...soportadas.map((f) => ({ key: f as LauncherFilter, ...ETIQUETAS_DE_FUENTE[f] })),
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
          {avisoDeCobertura !== null && (
            <p role="status" className="text-xs text-[var(--caution)] mt-1">
              {avisoDeCobertura}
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
          {onEliminarTodasLasComparaciones && (
            <div ref={gestionRaizRef} className="relative">
              <button ref={gestionBotonRef} type="button" aria-expanded={gestionAbierta}
                onClick={() => setGestionAbierta((v) => !v)}
                className="px-3 py-2 rounded-lg text-sm text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)]">
                Gestión de datos
              </button>
              {gestionAbierta && (
                <div className="absolute right-0 top-full mt-1 z-20 w-64 p-2 rounded-lg bg-[var(--surface)] border border-[var(--border)] shadow-lg">
                  <button type="button" onClick={() => {
                    setGestionAbierta(false);
                    onEliminarTodasLasComparaciones();
                  }} className="w-full text-left px-3 py-2 text-sm text-[var(--error)] rounded hover:bg-error/10">
                    Eliminar todas las comparaciones
                  </button>
                </div>
              )}
            </div>
          )}
      {/* [6.5.E.1.r1 / A01] El acceso a los no detectados vive en la **cabecera** de la
          biblioteca, no al final de la rejilla: con muchos juegos o con la biblioteca vacía
          quedaba fuera de alcance. No añade sección en la barra lateral ni filtros de
          plataforma; sigue siendo una consulta sobre el inventario propio. */}
      {onVerNoInstalados && (
        <button
          type="button"
          onClick={onVerNoInstalados}
          className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors flex items-center gap-2"
        >
          <Archive className="w-4 h-4" aria-hidden="true" />
          Ver no instalados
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
        {mostrarFiltros && (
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
        )}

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
          <p className="text-[var(--text-muted)]">{motivoVacio().titulo}</p>
          <p className="text-xs text-[var(--text-dim)] mt-2">{motivoVacio().detalle}</p>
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
