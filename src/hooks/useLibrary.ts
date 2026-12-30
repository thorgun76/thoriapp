import { useCallback, useEffect, useRef, useState } from 'react';
import {
  api,
  type CoberturaDeFuenteIpc,
  type RawExternalGame,
  type ReescaneoDeBibliotecaIpc,
} from '../lib/api';
import type { Game } from '../lib/types';
import { dedupeAgainstSteam } from '../lib/dedupe';

/** Convierte lo que devuelve Rust en el `Game` que usa la UI. */
export function toGame(g: RawExternalGame): Game {
  return {
    // Los juegos externos suelen no tener AppID de Steam, pero Rust sí lo rellena
    // cuando el juego de Lutris/Heroic/Heronite es en realidad de Steam: sin esto
    // se perdía la carátula del CDN para esos casos.
    appid: g.appid ?? 0,
    name: g.name,
    installed: true,
    launcher: g.launcher,
    install_path: g.install_path,
    runner: g.runner,
    cover_key: g.cover_key ?? undefined,
    // La clave de identidad la calcula **Rust** y viaja hecha. El frontend no la compone:
    // si la compusiera aquí habría dos implementaciones del mismo contrato y podrían
    // discrepar (por ejemplo al cambiar el formato de `espacio`).
    juego_id: g.juego_id ?? undefined,
    identidad: g.identidad,
  };
}

/** Resumen tipo "3 de lutris, 1 de heroic" para los avisos. */
export function summarizeLaunchers(games: Game[]): string {
  const counts = games.reduce<Record<string, number>>((acc, game) => {
    const launcher = game.launcher || 'unknown';
    acc[launcher] = (acc[launcher] || 0) + 1;
    return acc;
  }, {});
  return Object.entries(counts)
    .map(([launcher, count]) => `${count} de ${launcher}`)
    .join(', ');
}

interface UseLibraryOptions {
  getHwTags: () => string[];
  /**
   * [INC-06.B.2.2] Ya no lo usa este hook: los avisos del reescaneo integral los emite
   * `App` a partir del resumen que devuelven las acciones. Se conserva en la firma para no
   * romper a los llamadores durante la transición.
   */
  onNotify?: (message: string) => void;
}

const SEARCH_DEBOUNCE_MS = 500;
const MIN_QUERY_LENGTH = 2;

/**
 * Biblioteca de juegos: estado del reescaneo integral y búsqueda en la Steam Store con
 * debounce.
 *
 * [INC-06.B.2.2] El escaneo de Steam y de launchers externos ya no vive aquí: la única vía
 * es `reescaneo_de_biblioteca` (IPC `reescaneoDeBiblioteca`), que `App` coordina y cuyo
 * resultado se aplica con `aplicarInstalado` o `registrarFalloInstalado`. La biblioteca que
 * se muestra (`library`, `externalGames`, `hiddenDuplicates`) es **derivada** del estado de
 * fuentes con la derivación común; este hook no guarda listas propias, no notifica por
 * escaneos, no programa escaneos y no tiene banderas de actividad: `scanningLaunchers` es de
 * `App`.
 *
 * `getHwTags` se pasa como getter (no como valor) para que los callbacks no se
 * recreen cada vez que cambia el hardware y no se disparen efectos de más.
 */
export function useLibrary({ onNotify }: UseLibraryOptions) {
  void onNotify;
  // [INC-06.B.2.2-r2 · B54] Única publicación vigente: un estado React y una ref de la
  // **misma** publicación completa (estado aceptado, derivación ya calculada y resumen).
  // No hay estado/ref separados para fuentes y derivación: `fuentes` y `derivado` salen de
  // aquí. La ref avanza solo en la misma transición que el estado React.
  const [publicacion, setPublicacion] = useState<PublicacionDeBiblioteca>(() =>
    publicarEstado(estadoInicialDeFuentes())
  );
  const publicacionRef = useRef<PublicacionDeBiblioteca>(publicacion);
  // `fuentes` publicadas (las de la ref/estado vigentes).
  const fuentes = publicacion.estado;
  const derivado = publicacion.derivado;

  /**
   * Publica una transición ya calculada: ref y estado React avanzan con la **misma**
   * publicación coherente. No se llama si el cálculo del estado, la derivación o el resumen
   * ha lanzado (la publicación vigente no cambia).
   */
  const publicarFuentes = useCallback((siguiente: PublicacionDeBiblioteca) => {
    publicacionRef.current = siguiente;
    setPublicacion(siguiente);
    return siguiente.resumen;
  }, []);

  const reescanearInstalado = useCallback(() => api.reescaneoDeBiblioteca(), []);

  /**
   * Aplica una respuesta válida: todo se calcula (estado, derivación, resumen) **antes** de
   * publicar. Si la conversión, la derivación o el resumen lanzan, nada queda a medias.
   */
  const aplicarInstalado = useCallback(
    (r: ReescaneoDeBibliotecaIpc): ResumenInstalado => {
      const siguiente = aplicarReescaneo(publicacionRef.current.estado, r);
      return publicarFuentes(publicarEstado(siguiente));
    },
    [publicarFuentes]
  );

  /**
   * [B41-A] Rechazo del IPC: conserva las listas y la última cobertura. Conserva también la
   * derivación válida anterior y solo ajusta los metadatos de fallo y aviso (B54).
   */
  const registrarFalloInstalado = useCallback((): ResumenInstalado => {
    const vigente = publicacionRef.current;
    const siguiente = aplicarFalloIpc(vigente.estado);
    return publicarFuentes(
      publicarEstado(siguiente, { derivado: vigente.derivado, recomputar: false })
    );
  }, [publicarFuentes]);

  /**
   * [INC-06.B.2.2-r1 · B41-B / B53 / B60] Fallo de procesamiento antes de publicar: la
   * respuesta llegó pero no se pudo convertir o derivar. Conserva las cuatro listas, la
   * última cobertura y el último resultado derivado válido; no repite la derivación que
   * acaba de fallar (solo ajusta los metadatos de fallo, aviso y vacío confirmado), y marca
   * el fallo de forma distinta a `falloIpc`.
   */
  const registrarFalloProcesamiento = useCallback((): ResumenInstalado => {
    const vigente = publicacionRef.current;
    const siguiente = aplicarFalloProcesamiento(vigente.estado);
    return publicarFuentes(
      publicarEstado(siguiente, { derivado: vigente.derivado, recomputar: false })
    );
  }, [publicarFuentes]);

  /**
   * [B41-B / B58-A / B61] Fallo de preparación (p. ej. `clearCoverCache` lanza antes de
   * invocar el IPC): no se atribuye al IPC ni afirma que Rust respondiera. Conserva los
   * datos y la última cobertura válida, revoca el vacío confirmado y deja un aviso coherente
   * con que no se pudo completar la actualización. [B61] Reutiliza la derivación válida
   * anterior y solo ajusta los metadatos de fallo, aviso y vacío confirmado: no vuelve a
   * ejecutar `dedupeAgainstSteam` porque los datos aceptados no han cambiado.
   */
  const registrarFalloPreparacion = useCallback((): ResumenInstalado => {
    const vigente = publicacionRef.current;
    const siguiente = aplicarFalloPreparacion(vigente.estado);
    return publicarFuentes(
      publicarEstado(siguiente, { derivado: vigente.derivado, recomputar: false })
    );
  }, [publicarFuentes]);

  // Búsqueda en la store
  const [query, setQuery] = useState('');
  const [suggestions, setSuggestions] = useState<Game[]>([]);
  const [showSug, setShowSug] = useState(false);
  const searchTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Evita setState tras desmontar (búsqueda).
  const mountedRef = useRef(true);
  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      if (searchTimeoutRef.current) clearTimeout(searchTimeoutRef.current);
    };
  }, []);

  /** Búsqueda inmediata en la Steam Store. */
  const search = useCallback(async (term: string) => {
    if (!term.trim() || term.length < MIN_QUERY_LENGTH) return;
    try {
      const results = await api.searchStore(term);
      if (!mountedRef.current) return;
      setSuggestions(results);
      setShowSug(true);
    } catch (e) {
      console.error(e);
    }
  }, []);

  /** Cambio en el input de búsqueda: actualiza el texto y aplica debounce. */
  const handleQueryChange = useCallback(
    (value: string) => {
      setQuery(value);
      if (searchTimeoutRef.current) clearTimeout(searchTimeoutRef.current);
      if (value.length < MIN_QUERY_LENGTH) {
        setSuggestions([]);
        setShowSug(false);
        return;
      }
      searchTimeoutRef.current = setTimeout(() => search(value), SEARCH_DEBOUNCE_MS);
    },
    [search]
  );

  /** Limpia el input y el desplegable (al abrir un juego). Identidad estable. */
  const clearSearch = useCallback(() => {
    setQuery('');
    setSuggestions([]);
    setShowSug(false);
  }, []);

  // [UX-08] La consulta histórica puede arrancar al liberar un reescaneo, antes de
  // que React vuelva a renderizar. Leer la publicación vigente, no el cierre anterior.
  const juegosDisponibles = useCallback((): Game[] => [
    ...publicacionRef.current.estado.aceptado.steam,
    ...publicacionRef.current.derivado.externosVisibles,
  ], []);

  return {
    juegosDisponibles,
    // datos derivados del estado de fuentes (única fuente de verdad)
    library: fuentes.aceptado.steam,
    externalGames: derivado.externosVisibles,
    /** Cuántas copias de juegos ya presentes en Steam se han ocultado. */
    hiddenDuplicates: derivado.duplicadosOcultos,
    /** Contadores por fuente sobre lo aprobado y visible (misma derivación que el total). */
    counts: derivado.porLauncher,
    /** Derivación completa (externos aceptados, visibles, contadores, aviso, vacío). */
    derivado,
    // búsqueda
    query,
    suggestions,
    showSug,
    setShowSug,
    search,
    clearSearch,
    handleQueryChange,
    // [INC-06.B.2.1] estado y acciones del reescaneo integral
    fuentes,
    reescanearInstalado,
    aplicarInstalado,
    registrarFalloInstalado,
    registrarFalloProcesamiento,
    registrarFalloPreparacion,
  };
}

// ==================== [INC-06.B.2.1] Estado de fuentes y transiciones puras ====================
//
// Contrato del reescaneo integral (`reescaneo_de_biblioteca`, INC-06.B.1) del lado del
// frontend. Estas funciones son **puras**: no tocan React, no notifican y no leen el reloj
// ni el entorno. La coordinación (exclusión, generaciones, intenciones pendientes y la
// bandera de actividad) es de `App` (INC-06.B.2.2).
//
// La regla de aplicación es la aprobada en B.18:
//   - `completa` o `ausente`: sustituye la lista aceptada de esa fuente (aunque venga vacía).
//   - `deshabilitado`: [PUB-STEAM.2.A.1] el lanzador no se consultó, así que **retira** sus
//     juegos del inventario **activo** (se sustituye la lista aceptada por `[]`). No afirma
//     que estén desinstalados (`ausente` sí es una afirmación de ausencia) y no toca ningún
//     dato histórico: perfiles, benchmarks, comparaciones y sesiones viven en Rust y aquí
//     no se pisan. El inventario activo solo debe mostrar lo que se ha escaneado de verdad.
//   - `parcial` o `no_disponible`: conserva la lista aceptada anterior; sus `juegos` no se
//     incorporan (pueden estar leídos a medias).
//   - Un rechazo IPC conserva las cuatro listas y la última cobertura, y marca `falloIpc`.
//   - Una respuesta válida posterior actualiza la cobertura de las cuatro y limpia `falloIpc`.

/** Las cuatro fuentes del reescaneo integral, en el orden aprobado para concatenar externas. */
export type FuenteInstalada = 'steam' | 'lutris' | 'heroic' | 'heronite';
export const FUENTES_INSTALADAS: readonly FuenteInstalada[] = ['steam', 'lutris', 'heroic', 'heronite'];
const FUENTES_EXTERNAS = ['lutris', 'heroic', 'heronite'] as const;

/**
 * Lo que el frontend sabe de la biblioteca instalada.
 *
 * - `aceptado`: último resultado **aceptado** por fuente (lo que se muestra).
 * - `ultima`: cobertura de la **última respuesta válida**, de las cuatro fuentes a la vez;
 *   `null` mientras no haya habido ninguna. Es lo que decide el aviso y el vacío confirmado.
 * - `falloIpc`: el último intento instalado fue rechazado por el IPC.
 */
export interface EstadoDeFuentes {
  aceptado: Record<FuenteInstalada, Game[]>;
  ultima: Record<FuenteInstalada, CoberturaDeFuenteIpc> | null;
  falloIpc: boolean;
  /**
   * [INC-06.B.2.2-r1 · B41-B / B53] La última respuesta llegó pero no se pudo procesar
   * (convertir o derivar) antes de publicar. Distinto de `falloIpc`.
   */
  falloProcesamiento: boolean;
  /**
   * [INC-06.B.2.2-r1 · B58-A] Falló la preparación de un reescaneo manual (p. ej. la
   * limpieza de caché) antes de invocar el IPC. No es un fallo del IPC.
   */
  falloPreparacion: boolean;
}

/**
 * Resumen síncrono de los datos **aceptados** de un `EstadoDeFuentes`.
 *
 * Se calcula siempre con `derivaDeBiblioteca` (misma deduplicación, mismos contadores,
 * mismo vacío confirmado), nunca a partir de la respuesta cruda: una respuesta parcial no
 * puede contar los juegos que se han descartado.
 */
export interface ResumenInstalado {
  /** Juegos de Steam aceptados. */
  steam: number;
  /** Juegos externos visibles tras `dedupeAgainstSteam`. */
  externosVisibles: number;
  /** Contadores por fuente: Steam aceptado y externos visibles por lanzador. */
  porLauncher: Record<FuenteInstalada, number>;
  /** `steam + externosVisibles`. */
  totalVisible: number;
  /**
   * Verdadero solo si hay respuesta válida, al menos una fuente soportada, todas las
   * soportadas acreditaron ausencia o biblioteca completa, no hay nada visible y no hubo
   * fallo IPC, de procesamiento ni de preparación. Las fuentes `deshabilitado` quedan fuera.
   */
  vacioConfirmado: boolean;
  /** Alguna de las cuatro fuentes quedó `parcial` o `no_disponible` en la última respuesta válida. */
  coberturaLimitada: boolean;
  falloIpc: boolean;
  /** [B41-B] Fallo de procesamiento antes de publicar (distinto de `falloIpc`). */
  falloProcesamiento: boolean;
  /** [B58-A] Fallo de preparación antes de invocar el IPC. */
  falloPreparacion: boolean;
  /** Externos aceptados antes de deduplicar contra Steam (aviso de la carga inicial). */
  externosAceptados: number;
}

/** Derivación común: deduplica una sola vez y calcula contadores, vacío y aviso. */
export interface DerivadoDeBiblioteca {
  /** Externos aceptados concatenados en orden de fuente (`lutris`, `heroic`, `heronite`). */
  externosAceptados: Game[];
  /** Externos aceptados que no están en Steam (dedupe por appid y título). */
  externosVisibles: Game[];
  /** Externos ocultos por estar ya en Steam. */
  duplicadosOcultos: number;
  /** Contadores por fuente sobre lo visible (Steam aceptado + externos visibles). */
  porLauncher: Record<FuenteInstalada, number>;
  totalVisible: number;
  /**
   * Vacío confirmado de la biblioteca **soportada**: hay respuesta válida, al menos una
   * fuente soportada, todas las soportadas tienen cobertura completa o ausente, total
   * visible cero y ningún fallo (IPC, procesamiento ni preparación). Las fuentes
   * `deshabilitado` quedan fuera de la comprobación.
   */
  vacioConfirmado: boolean;
  coberturaLimitada: boolean;
  /**
   * Fuentes soportadas según la cobertura de la última respuesta válida: las que no están
   * `deshabilitado`, en el orden de `FUENTES_INSTALADAS`. Vacío mientras no haya respuesta
   * válida (el soporte aún no se conoce) o si todas están deshabilitadas.
   *
   * [PUB-STEAM.2.C] La interfaz deriva de aquí sus filtros de plataforma en vez de
   * suponer qué lanzadores están soportados.
   */
  fuentesSoportadas: FuenteInstalada[];
  /** Aviso persistente de cobertura limitada, fallo IPC o fallo de procesamiento; `null` si no hay nada que decir. */
  avisoDeCobertura: AvisoBibliotecaInstalada | null;
}

export const AVISO_FALLO_IPC =
  'library.scanIpcWarning';
export const AVISO_COBERTURA_LIMITADA =
  'library.scanCoverageWarning';
/**
 * [B41-B / B53 / B58-A] Aviso persistente de un fallo antes de publicar (procesamiento o
 * preparación). Neutro: no afirma que la biblioteca se actualizara.
 */
export const AVISO_FALLO_PROCESAMIENTO =
  'library.scanProcessingWarning';

/** Identificador de presentación estable, independiente del idioma y de la transición. */
export type AvisoBibliotecaInstalada =
  | typeof AVISO_FALLO_IPC
  | typeof AVISO_COBERTURA_LIMITADA
  | typeof AVISO_FALLO_PROCESAMIENTO;

/** Estado inicial: nada aceptado, ninguna consulta hecha, sin fallo. */
export function estadoInicialDeFuentes(): EstadoDeFuentes {
  return {
    aceptado: { steam: [], lutris: [], heroic: [], heronite: [] },
    ultima: null,
    falloIpc: false,
    falloProcesamiento: false,
    falloPreparacion: false,
  };
}

/** ¿Sustituye esta cobertura la lista aceptada de su fuente? */
function sustituye(cobertura: CoberturaDeFuenteIpc): boolean {
  // [PUB-STEAM.2.A.1] `deshabilitado` sustituye por vacío: una fuente que no se consultó no
  // aporta juegos al inventario activo. Distinto de `ausente` (sí afirma que no hay juegos).
  return cobertura === 'completa' || cobertura === 'ausente' || cobertura === 'deshabilitado';
}

/** Convierte un juego de Steam del reescaneo (`LibGame`) al `Game` que usa la UI. */
function juegoSteamDesdeIpc(g: ReescaneoDeBibliotecaIpc['steam']['juegos'][number]): Game {
  return {
    appid: g.appid,
    name: g.name,
    installed: true,
    launcher: 'steam',
    juego_id: g.juego_id ?? undefined,
    identidad: g.identidad,
  };
}

/**
 * Única transición de datos de una respuesta válida del reescaneo integral.
 *
 * Devuelve un estado nuevo; no modifica `p`. La conversión de cada fuente que sustituye se
 * hace antes de publicar nada: quien aplica (ver `aplicarRespuestaInstalada`) calcula el
 * siguiente estado y su resumen antes de publicarlos.
 */
export function aplicarReescaneo(p: EstadoDeFuentes, r: ReescaneoDeBibliotecaIpc): EstadoDeFuentes {
  const aceptado: Record<FuenteInstalada, Game[]> = {
    steam: p.aceptado.steam,
    lutris: p.aceptado.lutris,
    heroic: p.aceptado.heroic,
    heronite: p.aceptado.heronite,
  };
  if (sustituye(r.steam.cobertura)) aceptado.steam = r.steam.juegos.map(juegoSteamDesdeIpc);
  for (const f of FUENTES_EXTERNAS) {
    if (sustituye(r[f].cobertura)) aceptado[f] = r[f].juegos.map(toGame);
  }
  const ultima: Record<FuenteInstalada, CoberturaDeFuenteIpc> = {
    steam: r.steam.cobertura,
    lutris: r.lutris.cobertura,
    heroic: r.heroic.cobertura,
    heronite: r.heronite.cobertura,
  };
  return { aceptado, ultima, falloIpc: false, falloProcesamiento: false, falloPreparacion: false };
}

/**
 * Rechazo del IPC: conserva las cuatro listas aceptadas y la última cobertura, y marca
 * `falloIpc`. Nunca convierte un fallo de transporte en ausencia.
 */
export function aplicarFalloIpc(p: EstadoDeFuentes): EstadoDeFuentes {
  return { aceptado: p.aceptado, ultima: p.ultima, falloIpc: true, falloProcesamiento: false, falloPreparacion: false };
}

/**
 * [B41-B / B53] Fallo de procesamiento antes de publicar: conserva las listas y la última
 * cobertura, y marca `falloProcesamiento` (no `falloIpc`). El vacío confirmado deja de
 * valer: no se puede afirmar ausencia cuando la última respuesta no se pudo procesar.
 */
export function aplicarFalloProcesamiento(p: EstadoDeFuentes): EstadoDeFuentes {
  return { aceptado: p.aceptado, ultima: p.ultima, falloIpc: false, falloProcesamiento: true, falloPreparacion: false };
}

/**
 * [B58-A] Fallo de preparación antes de invocar el IPC: conserva las listas y la última
 * cobertura, revoca el vacío confirmado y deja un aviso coherente con que no se pudo
 * completar la actualización.
 */
export function aplicarFalloPreparacion(p: EstadoDeFuentes): EstadoDeFuentes {
  return { aceptado: p.aceptado, ultima: p.ultima, falloIpc: false, falloProcesamiento: false, falloPreparacion: true };
}

/**
 * [B54] Publicación atómica de una transición: el estado aceptado, la derivación ya
 * calculada y el resumen correspondiente, todo junto. El render consume `derivado` tal cual.
 */
export interface PublicacionDeBiblioteca {
  estado: EstadoDeFuentes;
  derivado: DerivadoDeBiblioteca;
  resumen: ResumenInstalado;
}

/**
 * [B54] Indica cómo obtener la derivación de una transición:
 * - ausente o `{ recomputar: true }`: se calcula ahora con `derivaDeBiblioteca`.
 * - `{ derivado, recomputar: false }`: la transición solo cambia metadatos de fallo; se
 *   reutiliza la derivación válida anterior y solo se ajustan aviso y vacío confirmado,
 *   sin volver a ejecutar la derivación que acaba de fallar (B60).
 */
export type OpcionesDeDerivacion =
  | undefined
  | { recomputar: true }
  | { derivado: DerivadoDeBiblioteca; recomputar: false };

/** Ajusta los metadatos dependientes del fallo sobre una derivación válida anterior (B54). */
function derivadoConFallo(
  p: EstadoDeFuentes,
  d: DerivadoDeBiblioteca
): DerivadoDeBiblioteca {
  let avisoDeCobertura: AvisoBibliotecaInstalada | null = null;
  if (p.falloIpc) avisoDeCobertura = AVISO_FALLO_IPC;
  else if (p.falloProcesamiento || p.falloPreparacion) avisoDeCobertura = AVISO_FALLO_PROCESAMIENTO;
  else if (d.coberturaLimitada) avisoDeCobertura = AVISO_COBERTURA_LIMITADA;
  const vacioConfirmado =
    d.vacioConfirmado && !p.falloIpc && !p.falloProcesamiento && !p.falloPreparacion;
  return { ...d, avisoDeCobertura, vacioConfirmado };
}

/**
 * [B54] Calcula la publicación completa (estado, derivación, resumen) **antes** de publicar.
 * Con `recomputar !== false` deriva con `derivaDeBiblioteca` una única vez; el resumen sale
 * de esa misma derivación, nunca de una segunda deduplicación.
 */
export function publicarEstado(
  p: EstadoDeFuentes,
  opciones?: OpcionesDeDerivacion
): PublicacionDeBiblioteca {
  if (opciones && opciones.recomputar === false && opciones.derivado) {
    const derivado = derivadoConFallo(p, opciones.derivado);
    return { estado: p, derivado, resumen: resumenDeDerivado(p, derivado) };
  }
  const derivado = derivaDeBiblioteca(p);
  return { estado: p, derivado, resumen: resumenDeDerivado(p, derivado) };
}

/**
 * Derivación común de la biblioteca a partir de un estado.
 *
 * `dedupeAgainstSteam` se ejecuta **una vez** y de su resultado salen a la vez los externos
 * visibles, los duplicados ocultos, los contadores por lanzador, el total visible y el vacío
 * confirmado. No ordena nada: el orden por fuente de Rust se conserva tal cual.
 */
export function derivaDeBiblioteca(p: EstadoDeFuentes): DerivadoDeBiblioteca {
  const externosAceptados = [
    ...p.aceptado.lutris,
    ...p.aceptado.heroic,
    ...p.aceptado.heronite,
  ];
  const externosVisibles = dedupeAgainstSteam(p.aceptado.steam, externosAceptados);
  const porLauncher: Record<FuenteInstalada, number> = {
    steam: p.aceptado.steam.length,
    lutris: 0,
    heroic: 0,
    heronite: 0,
  };
  for (const g of externosVisibles) {
    const l = g.launcher;
    if (l === 'lutris' || l === 'heroic' || l === 'heronite') porLauncher[l] += 1;
  }
  const coberturaLimitada =
    p.ultima !== null &&
    FUENTES_INSTALADAS.some(
      (f) => p.ultima![f] === 'parcial' || p.ultima![f] === 'no_disponible'
    );
  // [PUB-STEAM.2.C] Fuentes soportadas según la última respuesta válida: las que no están
  // `deshabilitado`. Mientras no haya respuesta válida (`ultima === null`) el soporte aún no
  // se conoce y la lista queda vacía: la interfaz no ofrece filtros por suposición.
  const fuentesSoportadas =
    p.ultima === null
      ? []
      : FUENTES_INSTALADAS.filter((f) => p.ultima![f] !== 'deshabilitado');
  const totalVisible = porLauncher.steam + externosVisibles.length;
  // [PUB-STEAM.2.C] Vacío confirmado de la biblioteca **soportada**. Las fuentes
  // `deshabilitado` (lanzador no soportado) quedan fuera de la comprobación: no se
  // consultaron, pero tampoco son ausentes ni completas. Lo que sí se exige es que haya
  // al menos una fuente soportada: sin ninguna, no hay biblioteca soportada que confirmar
  // como vacía.
  const vacioConfirmado =
    p.ultima !== null &&
    fuentesSoportadas.length > 0 &&
    !p.falloIpc &&
    !p.falloProcesamiento &&
    !p.falloPreparacion &&
    !coberturaLimitada &&
    totalVisible === 0;
  let avisoDeCobertura: AvisoBibliotecaInstalada | null = null;
  if (p.falloIpc) avisoDeCobertura = AVISO_FALLO_IPC;
  else if (p.falloProcesamiento || p.falloPreparacion) avisoDeCobertura = AVISO_FALLO_PROCESAMIENTO;
  else if (coberturaLimitada) avisoDeCobertura = AVISO_COBERTURA_LIMITADA;
  return {
    externosAceptados,
    externosVisibles,
    duplicadosOcultos: externosAceptados.length - externosVisibles.length,
    porLauncher,
    totalVisible,
    vacioConfirmado,
    coberturaLimitada,
    fuentesSoportadas,
    avisoDeCobertura,
  };
}

/** Resumen síncrono a partir de una derivación **ya calculada** (una sola deduplicación). */
export function resumenDeDerivado(p: EstadoDeFuentes, d: DerivadoDeBiblioteca): ResumenInstalado {
  return {
    steam: d.porLauncher.steam,
    externosVisibles: d.externosVisibles.length,
    porLauncher: d.porLauncher,
    totalVisible: d.totalVisible,
    vacioConfirmado: d.vacioConfirmado,
    coberturaLimitada: d.coberturaLimitada,
    falloIpc: p.falloIpc,
    falloProcesamiento: p.falloProcesamiento,
    falloPreparacion: p.falloPreparacion,
    externosAceptados: d.externosAceptados.length,
  };
}

/** Resumen síncrono de los datos aceptados, calculado con la derivación común. */
export function resumenDeEstado(p: EstadoDeFuentes): ResumenInstalado {
  return resumenDeDerivado(p, derivaDeBiblioteca(p));
}
