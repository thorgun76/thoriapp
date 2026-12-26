import {
  useState,
  useEffect,
  useLayoutEffect,
  useMemo,
  useCallback,
  useRef,
  lazy,
  Suspense,
} from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { ListChecks, Pencil, Save, Trash2 } from 'lucide-react';
// Vistas pesadas que solo se montan al cambiar de sección: se cargan bajo
// demanda para que el arranque no pague por ellas (BenchmarksView sola pesa
// ~58 KB de código fuente).
const BenchmarksView = lazy(() =>
  import('./components/BenchmarksView').then((m) => ({ default: m.BenchmarksView }))
);
const DashboardView = lazy(() =>
  import('./components/DashboardView').then((m) => ({ default: m.DashboardView }))
);
// Se abre desde la ficha del juego: se carga al pulsar «Pruebas del juego», no antes.
const PruebasJuego = lazy(() =>
  import('./components/PruebasJuego').then((m) => ({ default: m.PruebasJuego }))
);
import { Sidebar } from './components/Sidebar';
import { BibliotecaHistoricaView, LibraryView } from './components/LibraryView';
import type { EstadoBibliotecaHistorica } from './components/LibraryView';
import { PruebasHistoricas, proyectarPruebas } from './components/PruebasHistoricas';
import { DetalleGrabacion } from './components/DetalleGrabacion';
// Mismo resolutor de carátula que usa la Biblioteca: no se construye una URL nueva aquí.
import { coverUrl } from './components/GameCard';
import { SaveProfileModal } from './components/SaveProfileModal';
import { ImportPreviewDialog } from './components/ImportPreviewDialog';
import { CommandBox } from './components/CommandBox';
import { GameTabs } from './components/GameTabs';
import { OptimizationSummary } from './components/OptimizationSummary';
import { GameSidebar } from './components/GameSidebar';
import { PerfilesTab } from './components/PerfilesTab';
import { Topbar } from './components/Topbar';
import { CompatTab } from './components/CompatTab';
import { OptimizeTab } from './components/OptimizeTab';
import { api, claveDeJuegoDeLaBiblioteca } from './lib/api';
import type { JuegoConDatos, ReescaneoDeBibliotecaIpc } from './lib/api';

/**
 * Carpeta vigilada por la recogida automática.
 *
 * Clave **distinta** de `mangohud_log_path`, que era la ruta del análisis manual: si
 * compartieran clave, elegir un CSV a mano cambiaría la carpeta que se vigila.
 */
const CARPETA_VIGILADA_KEY = 'mangohud_carpeta_vigilada';
import type {
  Benchmark,
  EstadoObservador,
  Game,
  IdentidadDeJuego,
  LauncherFilter,
  PerfilParaUi,
  Param,
  Profile,
  SidebarView,
  SubvistaDeJuego,
  View,
} from './lib/types';
import { useCatalogoDeAjustes } from './hooks/useCatalogoDeAjustes';
import { useHardware } from './hooks/useHardware';
import {
  useLibrary,
  FUENTES_INSTALADAS,
  type FuenteInstalada,
  type ResumenInstalado,
} from './hooks/useLibrary';
import { clearCoverCache } from './hooks/useLocalCover';
import { useProfiles } from './hooks/useProfiles';
import { useGameDetails } from './hooks/useGameDetails';
import { useRuntimeEnv } from './hooks/useRuntimeEnv';
import { useRecogidaAutomatica } from './hooks/useRecogidaAutomatica';
import { leerWarmup } from './lib/warmup';
import { useBenchmarksConContexto } from './hooks/useBenchmarksConContexto';
import { usarOpcionesSteam } from './hooks/useSteamLaunch';
import {
  claveJuego,
  comandoManualDe,
  editandoAMano,
} from './lib/comandoManual';
import { useConfirm, useToast } from './hooks/useConfirm';
import { COMPARISONS_CHANGED_EVENT, eliminarTodasLasComparaciones } from './hooks/useSavedComparisons';
import { desplazar, desplazamientoDe } from './lib/desplazamiento';
import { ArgumentosConservados } from './components/ArgumentosConservados';
import { BarreraDeErrores } from './components/BarreraDeErrores';
import { ConfirmDialog } from './components/ConfirmDialog';
import type { AccionRestablecer } from './components/MenuRestablecer';
import { missingReason, recommendationStatus } from './lib/recommendations';
import { checkManualCommand } from './lib/command';
import { usarComando } from './hooks/useComando';
import { conPedidos, estaEncendido as ajusteEncendido } from './lib/motorComando';
import { matchesSearch } from './lib/format';
import { viewForOpenedGame } from './lib/navigation';
import {
  hayCambiosRespectoA,
  isDirty,
  quickCommandFor,
  recallTab,
  rememberTab,
  siguienteReferenciaInicial,
  snapshotOf,
  summarizeImpacts,
} from './lib/gameView';
import { deniedReason, isDenied } from './lib/anticheat';
import {
  CerrojoDeGuardado,
  contextoVigente,
  ejecutarEscritura,
  type ContextoDeOperacion,
  type ResultadoPersistencia,
} from './lib/operacionesDeGuardado';

/**
 * Continuación pendiente de un «Guardar y continuar».
 *
 * Su **identidad** (el objeto) es lo que distingue la intención original de cualquier otra
 * que haya podido sustituirla: se captura al empezar la operación y solo esa misma se
 * consume o se descarta al volver.
 */
interface IntencionDeNavegacion {
  contexto: ContextoDeOperacion;
  continuar: () => void;
}

/**
 * Hueco mientras se descarga una vista cargada bajo demanda (`lazy`).
 *
 * Sin esto, el primer cambio a «Mis pruebas» o «Benchmarks» enseñaría un salto en
 * blanco mientras llega el trozo de código.
 */
function ViewLoading({ label }: { label: string }) {

  return (
    <div className="flex items-center justify-center h-64">
      <div className="text-center">
        <div className="w-10 h-10 border-4 border-action/30 border-t-[var(--action)] rounded-full animate-spin mx-auto mb-3"></div>
        <p className="text-sm text-[var(--text-muted)]">{label}</p>
      </div>
    </div>
  );
}

// Abre el diálogo de archivo, lee el JSON y se lo pasa al backend.
// (El navegador no expone la ruta real del archivo: hay que leer el contenido.)
const pickProfileFile = (onContent: (content: string, fileName: string) => void) => {
  const input = document.createElement('input');
  input.type = 'file';
  input.accept = '.json';
  input.onchange = async (e) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    // El nombre se pasa para poder enseñarlo en el cuadro de vista previa.
    if (file) onContent(await file.text(), file.name);
  };
  input.click();
};

// Nombre apto para un archivo: el nombre del juego puede traer `/`, `:` o `.`
// ("Elden Ring: Nightreign"), y una barra convertiría el nombre en una carpeta.
const fileSafeName = (s: string) => s.replace(/[/\\:*?"<>|]/g, '-').trim();

/**
 * [D3-F1] Aviso único para las salidas externas bloqueadas por un guardado en curso.
 *
 * Mismo texto que ya usa `PruebasJuego` para sus propias salidas (`avisarBloqueado`): es
 * la misma situación y no debe sonar distinta según por dónde se intente salir.
 */
const BLOQUEO_POR_GUARDADO = 'Espera a que termine el guardado.';

// ==================== COMPONENTE PRINCIPAL ====================
function App() {
  // Estados principales
  const [sidebarView, setSidebarView] = useState<SidebarView>('library');
  /**
   * Estado del observador de procesos (subfase 5.3). Se consulta cada pocos segundos: es
   * barato (un comando síncrono sobre un estado en memoria) y no depende de la pantalla.
   */
  const [estadoObservador, setEstadoObservador] = useState<EstadoObservador | null>(null);
  useEffect(() => {
    let vivo = true;
    const leer = () => {
      api
        .estadoObservador()
        .then((e) => {
          if (vivo) setEstadoObservador(e);
        })
        .catch(() => {
          // Sin backend (tests, web) el interruptor se queda sin datos en vez de mentir.
        });
    };
    leer();
    const t = setInterval(leer, 5000);
    return () => {
      vivo = false;
      clearInterval(t);
    };
  }, []);
  const cambiarObservador = async (activo: boolean) => {
    try {
      await api.configurarObservador(activo);
      setEstadoObservador(await api.estadoObservador());
    } catch {
      // Si falla, se deja el estado anterior: el interruptor no debe mentir.
    }
  };
  /**
   * Ventana «Pruebas de este juego», abierta desde las acciones rápidas de la ficha.
   *
   * Es el historial del juego abierto, no el global: comparar 1 % lows entre juegos
   * distintos no significa nada. Aquí solo se consulta y se borra; para medir se lleva a
   * la pestaña Benchmarks, que sí sabe capturar y analizar.
   */
  /**
   * Subvista del área principal cuando hay un juego abierto.
   *
   * [6.5.D.3] «Pruebas del juego» dejó de ser un modal: pasa a ser una subvista más de
   * «Mi biblioteca», junto a la ficha. La ficha **no se desmonta**: se oculta con `hidden`
   * mientras dura la subvista, para conservar sus estados locales (pestaña del motor,
   * ediciones sin guardar del formulario, posición de desplazamiento).
   */
  const [subvistaDeJuego, setSubvistaDeJuego] = useState<SubvistaDeJuego>('ficha');
  /**
   * [6.5.E.1] Estado de la biblioteca histórica (juegos no detectados con pruebas).
   *
   * Arranca en `inactivo`: **no se pide nada al iniciar la app**. La petición la dispara el
   * botón de «Mi biblioteca», y solo él, así que hay un único punto de lanzamiento.
   */
  const [historicos, setHistoricos] = useState<EstadoBibliotecaHistorica>({ estado: 'inactivo' });
  const [comparacionesSinFicha, setComparacionesSinFicha] = useState<{ ids: string[] | null } | null>(null);
  const posicionSinFicha = useRef<number | null>(null);
  /**
   * [6.5.E.1] Juego histórico abierto y las grabaciones ya cruzadas por id.
   *
   * Se guardan las pruebas resueltas y no un identificador del juego: `DetalleGrabacion`
   * recibe la grabación completa y nunca la vuelve a pedir por id. Volver a la rejilla no
   * pide nada al backend.
   */
  const [historicoAbierto, setHistoricoAbierto] = useState<{
    juego: JuegoConDatos;
    /**
     * [6.5.E.1.r1 / A03] Identidad de **esta** apertura, no del juego.
     *
     * Identificar la respuesta por `juego.clave` no bastaba: abrir el mismo juego dos veces
     * hace que la respuesta de la primera apertura pase el filtro de la segunda. Con un
     * número que solo crece, una respuesta vieja —de error o de éxito— no puede escribir
     * sobre una apertura posterior aunque sea el mismo juego.
     */
    apertura: number;
    pruebas: Benchmark[];
    faltan: number;
    duplicados: string[];
    cargando: boolean;
    error: string | null;
    detalle: Benchmark | null;
  } | null>(null);
  /**
   * [6.5.E.1.r1 / A02 / INC-06.B.2.2] Exclusión histórica y numeración de peticiones.
   *
   * Antes eran `peticionHistorica` (número) y `peticionHistoricaEnVuelo` (cerrojo). Ahora
   * las cubren la exclusión única de biblioteca (`instaladoOcupado`) y la numeración
   * `generacionHistorico`, compartidas con el reescaneo integral.
   */
  /**
   * [6.5.E.1.r1 / A01] ¿Se está mostrando la biblioteca histórica?
   *
   * Es la **autoridad de navegación** de esta pantalla: instalados, históricos, pruebas
   * históricas y detalle son cuatro vistas excluyentes, y `App` decide cuál se monta. Antes
   * la sección vivía dentro de la rejilla instalada y ambas coexistían.
   */
  const [historicoVisible, setHistoricoVisible] = useState(false);
  /**
   * [6.5.E.1.r2] Espejo de `historicoVisible` legible desde el `finally` de la petición.
   *
   * El `finally` corre en una clausura vieja, así que el estado de React que ve puede estar
   * desfasado. Para decidir si hay que completar una reentrada pendiente hay que leer el
   * valor **actual**, y eso exige un ref. Se mantiene sincronizado en el único sitio que lo
   * cambia.
   */
  const historicoVisibleRef = useRef(false);
  // El inventario se refresca al volver de una gestión histórica que haya cambiado datos.
  // No se escanea al montar ni se añade un segundo punto de lanzamiento.
  const historicoComparacionesCambiadas = useRef(false);
  useEffect(() => {
    const marcarCambio = () => {
      if (historicoVisibleRef.current) historicoComparacionesCambiadas.current = true;
    };
    window.addEventListener(COMPARISONS_CHANGED_EVENT, marcarCambio);
    return () => window.removeEventListener(COMPARISONS_CHANGED_EVENT, marcarCambio);
  }, []);
  // [INC-06.B.2.2] `pedirJuegosHistoricosRef` desaparece: la reentrada pendiente la despacha
  // `liberar` a través de `despacharRef`, con el estado vigente.
  /**
   * [6.5.E.1.r1 / A05] Buscador y orden de la biblioteca histórica.
   *
   * Viven en `App` y no en el componente para sobrevivir a ir a las pruebas de un juego y
   * volver: desmontar la rejilla no debe borrar el contexto de búsqueda ni de orden.
   */
  const [historicosContexto, setHistoricosContexto] = useState<{
    query: string;
    orden: 'az' | 'za';
  }>({ query: '', orden: 'az' });
  /**
   * [6.5.E.1.r1 / A03] Número de apertura de pruebas históricas, monótono.
   *
   * Se incrementa al abrir **y** al cerrar: cerrar invalida la respuesta que estuviera en
   * vuelo, para que no escriba sobre una vista que ya no existe.
   */
  const aperturaHistorica = useRef(0);

  /**
   * [D3-F1] ¿Hay un guardado de comparación en vuelo dentro de Pruebas del juego?
   *
   * El modal impedía físicamente tocar el menú lateral y el buscador; sin él, esas rutas
   * quedarían accesibles y podrían desmontar la vista a mitad de una escritura. App no
   * decide **cuándo** hay guardado: se lo comunica `PruebasJuego`, que es quien tiene el
   * cerrojo síncrono. Aquí solo se bloquean las salidas que invalidarían la operación.
   *
   * Se mantiene en un **ref** y no en un `useState` a propósito: `setState` no surte efecto
   * hasta el siguiente render, así que entre el clic que inicia el guardado y ese render el
   * estado todavía diría «libre» y una salida podría colarse. El ref se actualiza en el
   * mismo tick que el cerrojo de `PruebasJuego`, que sigue siendo la única autoridad.
   */
  const bloqueoDeNavegacion = useRef(false);
  /**
   * [INC-01.C.3 · H06] ¿Hay un guardado de perfil en vuelo que una salida invalidaría?
   *
   * El cerrojo de escritura solo impide **otra escritura**; no impide abandonar la ficha,
   * cambiar de juego ni cargar otro perfil. En una continuación de «Guardar y continuar»
   * eso abriría una ventana: se escribiría el perfil de una ficha que ya no está y la
   * respuesta llegaría a otra. Este ref es la protección localizada de ese flujo —no
   * duplica el cerrojo de persistencia ni toca la comparación de D3-A4— y se consulta en las
   * mismas salidas que ya respeta la vigilancia de D3-F1.
   *
   * Solo cubre el guardado de una **continuación**: un guardado normal («Guardar perfil»,
   * «Actualizar») conserva su semántica propia (`obsoleto`, `desactualizado`) y puede
   * cerrarse la ficha con la escritura en vuelo (C06.7/C06.8/C06.9).
   */
  const guardadoConContinuacion = useRef(false);

  /**
   * [INC-01.B] Destino que espera a que se cree un perfil desde el diálogo de cambios
   * pendientes.
   *
   * Sin perfil cargado no hay nada que actualizar, así que «Guardar y continuar» abre el
   * diálogo de siempre (`SaveProfileModal`) y la navegación queda **pendiente** aquí hasta
   * que la creación confirme. No es una cola ni una máquina de estados: es una intención de
   * un solo uso, con **identidad propia** (el objeto), atada al contexto de la ficha que la
   * encoló y consumida una sola vez.
   *
   * La identidad es lo que distingue la intención original de cualquier otra que haya
   * podido sustituirla: `saveProfile` se lleva la referencia al empezar y, al volver, solo
   * la consume si sigue siendo **esa misma**, no otra con los mismos valores.
   */
  const intencionDeNavegacion = useRef<IntencionDeNavegacion | null>(null);
  /**
   * [INC-01.B] Registra la intención de continuar **si** el estado está en condiciones de
   * guardar (juego con identidad acreditada y caja del comando sin pendientes).
   *
   * Las tres rutas sin perfil (breadcrumb, cambio de juego, carga de perfil) preparan la
   * misma continuación: esto evita que cada una repita el mismo trío de comprobaciones y que
   * alguna acabe aceptando algo que otra rechaza. Devuelve la intención creada o `null` si
   * no se puede guardar (dejando el aviso correspondiente).
   */
  const registrarIntencionDeNavegacion = (
    continuar: () => void
  ): IntencionDeNavegacion | null => {
    const motivo = motivoNoGuardable();
    if (motivo) {
      setToast(motivo);
      return null;
    }
    if (identidadDelJuego(current!).tipo === 'sin_identidad') {
      setToast(
        'Este juego no tiene una identidad acreditada, así que no se puede guardar un ' +
          'perfil suyo: no habría forma de saber a qué juego pertenece.'
      );
      return null;
    }
    const intencion: IntencionDeNavegacion = {
      contexto: {
        instancia: instanciaDeFicha,
        perfilId: perfilCargado?.id ?? null,
        tokenPerfil: tokenDePerfil.current,
      },
      continuar,
    };
    // Una sola intención a la vez: el gesto nuevo sustituye a la anterior. La sustitución
    // es segura porque `saveProfile` compara **identidad**, no el contenido: una operación
    // antigua verá que su intención ya no está y no la consumirá ni la descartará.
    intencionDeNavegacion.current = intencion;
    return intencion;
  };
  /**
   * [INC-01.B] Descarta la continuación pendiente, sea cual sea.
   *
   * Se usa en los gestos que invalidan cualquier continuación viva (cancelar, sustituir,
   * cerrar la ficha). Un fallo recuperable **no** la descarta: el diálogo sigue abierto y
   * el reintento conserva el derecho a continuar.
   */
  const descartarIntencionDeNavegacion = () => {
    intencionDeNavegacion.current = null;
  };
  /**
   * [INC-01.C.6] Descarta la continuación **solo si** sigue siendo la intención capturada.
   *
   * La identidad se compara con la **referencia de la intención original**, no con el
   * contexto: `registrarIntencionDeNavegacion` y `saveProfile` construyen dos objetos de
   * contexto independientes, así que compararlos por igualdad de referencias nunca
   * coincidía. Una respuesta antigua solo puede descartar la intención que ella misma se
   * llevó al empezar, jamás otra posterior.
   */
  const descartarIntencionSiEs = (intencion: IntencionDeNavegacion | null) => {
    if (intencion !== null && intencionDeNavegacion.current === intencion) {
      intencionDeNavegacion.current = null;
    }
  };
  /**
   * [INC-01.B] ¿Sigue siendo **esta** la intención vigente y su contexto el actual?
   *
   * Compara identidad (el objeto) y, además, que el contexto con el que se creó siga
   * describiendo la ficha en pantalla: una intención de A → B → A no puede ejecutarse por
   * la vuelta de A si la que quedó viva es otra.
   */
  const intencionSigueVigente = (
    intencion: IntencionDeNavegacion | null,
    contextoAlEmpezar: ContextoDeOperacion
  ): boolean =>
    intencion !== null &&
    intencion === intencionDeNavegacion.current &&
    contextoVigente(intencion.contexto, contextoAlEmpezar) &&
    contextoVigente(intencion.contexto, vigenteRef.current);
  /** [D3-A3] Botón turquesa de acceso: es donde vuelve el foco al regresar de las pruebas. */
  const botonDePruebasRef = useRef<HTMLButtonElement | null>(null);
  /** [D3-A3] Posición de la ficha antes de entrar en las pruebas, para devolverla. */
  const desplazamientoDeLaFicha = useRef<number | null>(null);
  /** [D3-A2] Contenedor que desplaza de verdad en `App` (ver su comentario en el JSX). */
  const contenidoRef = useRef<HTMLDivElement | null>(null);
  /** Inicio común del contenido de Compatibilidad/Optimización, no otro scroller. */
  const seccionesDeJuegoRef = useRef<HTMLDivElement | null>(null);
  const [view, setView] = useState<View>('recommendations');
  // Hardware: detectado una sola vez por su propio hook (ver src/hooks/useHardware.ts)
  const { hw } = useHardware();
  // Estado real de la maquina (wrappers instalados, capa Vulkan, Flatpak...) para
  // avisar antes de que el comando falle al lanzar el juego.
  const runtimeEnv = useRuntimeEnv();
  const [showExternalGames, setShowExternalGames] = useState(true);
  // Juego abierto: reglas, ProtonDB, motor y recomendaciones (useGameDetails)
  const {
    current,
    rules,
    info,
    antiCheat,
    requirements,
    requirementsLoading,
    requirementsError,
    protonPulse,
    protonPulseLoading,
    engine,
    engineRecommendations,
    communityRecommendations,
    loading: gameLoading,
    error: gameError,
    openGame: loadGameDetails,
    closeGame,
    linkAppid,
  } = useGameDetails({ getHwTags: () => hw?.tags || [], getGpuName: () => hw?.gpu || null });

  // Estados de selección
  const [selectedCommunityRecs, setSelectedCommunityRecs] = useState<Set<number>>(new Set());
  const [selectedEngineRecs, setSelectedEngineRecs] = useState<Set<number>>(new Set());

  // Estados de UI
  const [copied, setCopied] = useState(false);
  // showUnavailable siempre es false (no hay control en la UI para cambiarlo)
  const showUnavailable = false;
  const { toast, setToast } = useToast(3500);
  const { confirmState, ask, close } = useConfirm();
  const [launcherFilter, setLauncherFilter] = useState<LauncherFilter>('all');

  // Biblioteca + busqueda: estado del reescaneo integral (INC-06.B.2.2) y debounce del
  // buscador. El escaneo (Steam y launchers externos) lo coordina `App` más abajo con
  // `reescanearInstalado`/`aplicarInstalado`/`registrarFalloInstalado`; aquí no hay avisos
  // ni bandera de actividad.
  const {
    library,
    externalGames,
    juegosDisponibles,
    hiddenDuplicates,
    counts: launcherCounts,
    derivado,
    query,
    suggestions,
    showSug,
    setShowSug,
    clearSearch,
    handleQueryChange,
    reescanearInstalado,
    aplicarInstalado,
    registrarFalloInstalado,
    registrarFalloProcesamiento,
    registrarFalloPreparacion,
  } = useLibrary({ getHwTags: () => hw?.tags || [] });

  // ==================== [INC-06.B.2.2] Coordinación del reescaneo integral ====================
  //
  // `App` es el único coordinador: decide admisión, exclusion, generaciones e intenciones
  // pendientes; `useLibrary` solo aplica (y deriva) cuando se le entrega una respuesta. Hay
  // como mucho **una** operación de biblioteca en vuelo (instalados o históricos), y el
  // cerrojo es un ref síncrono (`instaladoOcupado`) para que dos clics en el mismo tick no
  // se cuelen antes del render.
  //
  // - `instaladoOcupado`: hay una operación de biblioteca en vuelo (la que sea).
  // - `generacionInstalado` / `generacionHistorico`: numeran cada operación. Cambiar de
  //   generación invalida la respuesta en vuelo de ese tipo, que se descarta al llegar.
  // - `intencionPendiente`: como mucho una intención admitida esperando turno
  //   ('manual' | 'historicos' | null).
  // - `scanningInstalado` (estado): bandera visible de actividad; solo la activan el
  //   arranque y el reescaneo manual, y solo la apaga `liberar`.
  //
  // [INC-06.B.2.2-r1 · B51/B52] Admisión **antes** de efectos: `admitirManual()` decide si
  // una pulsación manual es admisible sin tocar nada (ni generaciones, ni caché, ni
  // inventario histórico, ni la intención pendiente). Solo un manual admitido (arranca ya
  // o queda pendiente) produce efectos. La intención histórica vigente tiene prioridad:
  // un manual pendiente nunca la sustituye, y una nueva entrada en históricos sí sustituye
  // a un manual pendiente.
  const instaladoOcupado = useRef(false);
  const generacionInstalado = useRef(0);
  const generacionHistorico = useRef(0);
  /** Generación de la última consulta histórica lanzada; su respuesta es vigente si no cambió. */
  const generacionHistoricoVigente = useRef(0);
  const intencionPendiente = useRef<'manual' | 'historicos' | null>(null);
  const [scanningInstalado, setScanningInstalado] = useState(false);
  /** Montado: se sigue en efectos y promesas para no publicar tras desmontar. */
  const montadoRef = useRef(true);
  /** La carga inicial de instalados se pidió una vez (StrictMode no la repite). */
  const cargaIniciada = useRef(false);
  /**
   * Últimos parámetros admitidos de una operación instalada, para identificar cuál terminó
   * cuando su `finally` libera. No es una cola: solo guarda el número de generación.
   */
  const generacionEnVuelo = useRef<'inicial' | 'manual' | 'historico' | null>(null);

  // Las acciones se referencian entre sí (dispatch ↔ lanzadores ↔ liberar) y desde el
  // `finally` de una promesa antigua: se guardan las versiones vigentes en refs, como
  // `pedirJuegosHistoricosRef`. No son un estado de React.
  const despacharRef = useRef<(d: 'manual' | 'historicos', desdeLiberacion?: boolean) => boolean>(() => false);
  const notificarInstaladoRef = useRef<(r: ResumenInstalado, esInicial: boolean) => void>(() => {});
  // El toast vive en un hook que se recrea en cada render: se lee por ref desde el flujo
  // asíncrono para que las funciones coordinadoras sigan siendo estables.
  const setToastRef = useRef(setToast);
  setToastRef.current = setToast;
  // [B58-D] Notificador único tolerante a fallos: si el toast lanza al notificar (aunque se
  // haya aplicado ya el resultado), la excepción se absorbe aquí, **después** de aplicar,
  // para que no revierta datos, no registre un fallo y no impida liberar el cerrojo.
  const notificarToast = useCallback((texto: string) => {
    try {
      setToastRef.current(texto);
    } catch {
      // B58-D: fallo de notificación posterior a aplicar; se absorbe.
    }
  }, []);
  // Las operaciones que arrancan de `liberar` (asíncrono) también se leen por ref: así todas
  // las funciones coordinadoras tienen identidad estable y ningún efecto las re-ejecuta.
  const lanzarInstaladoRef = useRef<(tipo: 'inicial' | 'manual') => void>(() => {});
  const liberarRef = useRef<(gen: number, tipo: 'instalado' | 'historico') => void>(() => {});
  /** [B51] Invalidación del inventario histórico al empezar un manual admitido (identidad estable por ref). */
  const invalidarInventarioHistoricoRef = useRef<() => void>(() => {});

  /**
   * Aviso breve a partir del resumen **síncrono** que devuelve `useLibrary` al aplicar (B33,
   * B36): nunca se cuentan los juegos de la respuesta cruda ni se filtra Steam.
   */
  const textoDeResultado = (r: ResumenInstalado): string => {
    const total = r.totalVisible;
    const desglose = FUENTES_INSTALADAS.filter((f) => r.porLauncher[f] > 0)
      .map((f: FuenteInstalada) => `${r.porLauncher[f]} de ${f}`)
      .join(', ');
    const cuerpo =
      total > 0
        ? `${total} juegos (${desglose || '0 de steam'})`
        : 'no se encontró ningún juego instalado';
    if (r.falloIpc) return '❌ No se pudo actualizar la biblioteca';
    // [INC-06.B.2.2-r1 · B41-B/B58-A] Neutro: no afirma que se actualizara.
    if (r.falloProcesamiento || r.falloPreparacion) {
      return 'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.';
    }
    if (r.coberturaLimitada) {
      return `⚠️ Biblioteca actualizada parcialmente: ${cuerpo}. Algunos juegos podrían faltar o no estar actualizados.`;
    }
    return `✓ Biblioteca actualizada: ${cuerpo}`;
  };

  const notificarInstalado = useCallback((r: ResumenInstalado, esInicial: boolean) => {
    // B41-C: un fallo al notificar ocurre después de aplicar; no se revierte nada ni se
    // registra como fallo del IPC o de procesamiento.
    try {
      if (esInicial) {
        // Arranque correcto en silencio (también con biblioteca confirmada vacía). Con
        // cobertura limitada se informa una vez sin afirmar cobertura completa; el aviso
        // persistente de la vista sigue puesto mientras dure la limitación. Un fallo en el
        // arranque sí avisa (error IPC neutro o fallo de procesamiento/preparación).
        if (r.falloIpc) notificarToast('❌ No se pudo actualizar la biblioteca');
        else if (r.falloProcesamiento || r.falloPreparacion) {
          notificarToast(
            'No se pudo procesar la actualización de la biblioteca. Se muestran los últimos datos disponibles.'
          );
        } else if (r.coberturaLimitada) {
          notificarToast('⚠️ No se pudo consultar toda la biblioteca. Algunos juegos podrían faltar.');
        }
        return;
      }
      notificarToast(textoDeResultado(r));
    } catch {
      // Un notificador que lanza no puede tumbar el `finally` ni la liberación.
    }
  }, [notificarToast]);
  notificarInstaladoRef.current = notificarInstalado;

  /**
   * B41-A: rechazo del IPC. Conserva las cuatro listas y la última cobertura, registra el
   * fallo (aviso persistente) y, si es una operación manual visible, avisa. Devuelve el
   * resumen aplicado.
   */
  const notificarSinFallar = useCallback((r: ResumenInstalado, esInicial: boolean) => {
    // B58-D: el notificador puede lanzar; ya está protegido en `notificarInstalado`, y
    // aquí se envuelve de nuevo para que ninguna ruta de fallo tumbe la liberación.
    try {
      notificarInstaladoRef.current(r, esInicial);
    } catch {
      // absorbido
    }
  }, []);

  const registrarFalloConAviso = useCallback(
    (esInicial: boolean) => {
      const r = registrarFalloInstalado();
      notificarSinFallar(r, esInicial);
      return r;
    },
    [registrarFalloInstalado, notificarSinFallar]
  );

  /**
   * [B41-B / B53 / B60] Fallo de procesamiento antes de publicar: registra el fallo
   * persistente (conservando la derivación anterior, sin repetirla) y avisa de forma neutra.
   */
  const registrarFalloDeProcesamiento = useCallback(
    (esInicial: boolean) => {
      const r = registrarFalloProcesamiento();
      notificarSinFallar(r, esInicial);
      return r;
    },
    [registrarFalloProcesamiento, notificarSinFallar]
  );

  /**
   * [B58-A] Fallo de preparación (antes de invocar el IPC): no se atribuye al IPC.
   */
  const registrarFalloDePreparacion = useCallback(
    (esInicial: boolean) => {
      const r = registrarFalloPreparacion();
      notificarSinFallar(r, esInicial);
      return r;
    },
    [registrarFalloPreparacion, notificarSinFallar]
  );

  /** Apunta la actividad visible (solo instalados: arranque o manual). */
  const marcarActividad = useCallback((tipo: 'inicial' | 'manual') => {
    if (!montadoRef.current) return;
    if (tipo === 'inicial' || tipo === 'manual') {
      try {
        setScanningInstalado(true);
      } catch {
        // sin efecto visible
      }
    }
  }, []);

  /**
   * Lanza una operación de instalados (`inicial` o `manual`). Precondición: el cerrojo está
   * libre y la admisión ya está decidida. Toda la operación va en un `try/finally` externo
   * (B39): cualquier excepción síncrona —preparar, invocar, convertir, derivar o notificar—
   * pasa por `finally` y libera el cerrojo.
   */
  const lanzarInstalado = useCallback((tipo: 'inicial' | 'manual') => {
    instaladoOcupado.current = true;
    generacionEnVuelo.current = tipo === 'inicial' ? 'inicial' : 'manual';
    const gen = ++generacionInstalado.current;
    marcarActividad(tipo);
    const esInicial = tipo === 'inicial';
    void (async () => {
      try {
        // [B40 / B51] El manual admitido empieza de verdad: invalida el inventario
        // histórico (los instalados pueden cambiar) y limpia la caché de carátulas una sola
        // vez. Solo aquí: ni el arranque, ni los históricos, ni una pulsación ignorada o
        // una intención sustituida llegan a este punto.
        if (!esInicial) {
          invalidarInventarioHistoricoRef.current();
          try {
            clearCoverCache();
          } catch {
            // B58-A: fallo de preparación; no se atribuye al IPC ni se invoca `reescanear`.
            if (!montadoRef.current) return;
            if (gen !== generacionInstalado.current) return;
            registrarFalloDePreparacion(esInicial);
            return;
          }
        }
        let r: ReescaneoDeBibliotecaIpc;
        try {
          r = await reescanearInstalado();
        } catch {
          // B41-A: rechazo del IPC (o excepción síncrona al invocar).
          if (!montadoRef.current) return;
          if (gen !== generacionInstalado.current) return;
          registrarFalloConAviso(esInicial);
          return;
        }
        if (!montadoRef.current) return;
        if (gen !== generacionInstalado.current) return; // invalidada: se descarta
        // B41-B / B53 / B60: procesar (convertir, derivar, aplicar) puede lanzar antes de
        // publicar. Un fallo de procesamiento NO es un fallo de IPC.
        let resumen: ResumenInstalado;
        try {
          resumen = aplicarInstalado(r);
        } catch {
          registrarFalloDeProcesamiento(esInicial);
          return;
        }
        notificarInstaladoRef.current(resumen, esInicial);
      } finally {
        // B38/B39: liberación garantizada, también si se ha desmontado.
        liberarRef.current(gen, 'instalado');
      }
    })();
  }, [marcarActividad, reescanearInstalado, aplicarInstalado, registrarFalloDeProcesamiento, registrarFalloDePreparacion, registrarFalloConAviso]);
  lanzarInstaladoRef.current = lanzarInstalado;

  /**
   * Lanza la consulta de históricos. Precondición: cerrojo libre, admisión decidida.
   * La petición histórica no toca `scanningInstalado` (B32) ni la biblioteca instalada.
   */
  const lanzarHistoricoRef = useRef<() => void>(() => {});
  const lanzarHistorico = useCallback(() => {
    instaladoOcupado.current = true;
    generacionEnVuelo.current = 'historico';
    const gen = ++generacionHistorico.current;
    generacionHistoricoVigente.current = gen;
    void (async () => {
      try {
        if (!montadoRef.current) return;
        setHistoricos({ estado: 'cargando' });
        const r = await api.juegosHistoricos(juegosDisponibles().map((juego) => ({
          appid: juego.appid,
          nombre: juego.name,
          clave: claveDeJuegoDeLaBiblioteca(juego),
        })));
        if (!montadoRef.current) return;
        if (gen !== generacionHistoricoVigente.current) return;
        if (!Array.isArray(r.ids_sin_ficha)) throw new Error('No se pudo comprobar la cobertura de comparaciones.');
        setHistoricos({ estado: 'listo', juegos: r.juegos, cobertura: r.cobertura, idsSinFicha: r.ids_sin_ficha });
      } catch (e) {
        if (!montadoRef.current) return;
        if (gen !== generacionHistoricoVigente.current) return;
        setHistoricos({
          estado: 'error',
          mensaje: e instanceof Error ? e.message : String(e),
        });
      } finally {
        liberarRef.current(gen, 'historico');
      }
    })();
  }, [juegosDisponibles]);
  lanzarHistoricoRef.current = lanzarHistorico;

  /**
   * Único lugar que apaga el cerrojo (B35). Al hacerlo, si hay una intención pendiente
   * admitida, se despacha **una** vez: la intención pendiente solo existe si su tipo sigue
   * vigente (una entrada en históricos se deduplica si ya hay una histórica en vuelo; un
   * manual pendiente solo se registra con una operación histórica en vuelo). Una operación
   * invalidada que termina libera el cerrojo y despacha lo que siga pendiente; si no hay
   * nada pendiente, no arranca nada.
   */
  const liberar = useCallback((gen: number, tipo: 'instalado' | 'historico') => {
    // El cerrojo se libera siempre, aunque no se esté montado: no hay nadie más que lo use.
    // La operación que termina lo posee si `instaladoOcupado` sigue marcado: `liberar` es su
    // único lugar de liberación y solo se libera o se reasigna dentro de `despachar` (que
    // marca de nuevo), nunca se deja libre mientras otra operación esté en vuelo.
    if (!instaladoOcupado.current) return;
    instaladoOcupado.current = false;
    generacionEnVuelo.current = null;
    if (!montadoRef.current) return;
    if (tipo === 'instalado') {
      // La actividad visible solo se apaga cuando termina el trabajo de instalados vigente.
      if (gen === generacionInstalado.current) {
        try {
          setScanningInstalado(false);
        } catch {
          // sin efecto
        }
      }
    }
    const pendiente = intencionPendiente.current;
    if (!pendiente) return;
    intencionPendiente.current = null;
    // `despachar` decide si la intención sigue siendo válida y arranca o no (admisión
    // antes de efectos, también aquí: B51/B52). Una histórica pendiente que llegue aquí
    // arranca: no había nada en vuelo por construcción.
    despacharRef.current(pendiente, true);
  }, []);

  /**
   * [B51/B52] ¿Es admisible una pulsación manual ahora mismo? **Sin efectos**: solo lee el
   * cerrojo y el tipo en vuelo.
   * - En vuelo un instalado (inicial o manual): no (se ignora; nunca se encola otro manual).
   * - Libre: sí (arranca ya).
   * - En vuelo un histórico: la decisión final (pendiente o ignorada por prioridad de la
   *   histórica vigente) la toma `despachar`, que es el único punto de admisión.
   */
  const admitirManual = useCallback((): boolean => {
    if (!instaladoOcupado.current) return true;
    const enVuelo = generacionEnVuelo.current;
    if (enVuelo === 'inicial' || enVuelo === 'manual') return false;
    // En vuelo hay una operación histórica en curso: el manual puede quedar pendiente.
    return true;
  }, []);

  /**
   * Admite y arranca una intención de biblioteca (`manual` o `historicos`). Única entrada
   * de la exclusión: decide admisión **antes** de cualquier efecto (B40/B51) y nunca deja
   * dos operaciones en vuelo. Devuelve si la intención se admitió (arranca o queda
   * pendiente); una intención no admitida no produce ningún efecto.
   */
  const despachar = useCallback((d: 'manual' | 'historicos', desdeLiberacion = false): boolean => {
    if (d === 'manual') {
      if (!desdeLiberacion && !admitirManual()) return false;
      if (instaladoOcupado.current) {
        // En vuelo hay una operación histórica: la intención histórica vigente (en vuelo o
        // pendiente) tiene prioridad. Un manual solo queda pendiente si no la hay; una
        // pulsación repetida no duplica la intención.
        const enVuelo = generacionEnVuelo.current;
        const historicoVigente =
          enVuelo === 'historico' && generacionHistoricoVigente.current === generacionHistorico.current;
        if (historicoVigente || intencionPendiente.current === 'historicos') return false;
        intencionPendiente.current = 'manual';
        return true;
      }
      intencionPendiente.current = null;
      lanzarInstaladoRef.current('manual');
      return true;
    }
    // d === 'historicos'
    if (instaladoOcupado.current) {
      const enVuelo = generacionEnVuelo.current;
      if (
        enVuelo === 'historico' &&
        generacionHistoricoVigente.current === generacionHistorico.current &&
        intencionPendiente.current === null
      ) {
        // Ya hay una histórica vigente en vuelo y nada pendiente: dos clics seguidos no
        // lanzan dos peticiones.
        return true;
      }
      // La intención histórica tiene prioridad y sustituye a un manual pendiente (B52).
      intencionPendiente.current = 'historicos';
      return true;
    }
    intencionPendiente.current = null;
    lanzarHistoricoRef.current();
    return true;
  }, [admitirManual]);
  despacharRef.current = despachar;
  liberarRef.current = liberar;

  // Perfiles: carga, comandos reconstruidos, guardar/borrar/reordenar/import-export
  const {
    profiles,
    profileCommands,
    loadAll: loadAllProfiles,
    copyCommand: copyProfileCommand,
    save: saveProfileInStore,
    remove: removeProfile,
    importFromText: importProfilesFromText,
    confirmImport,
    cancelImport,
    pendingImport,
    exportAll: exportAllProfiles,
    exportOne: exportProfile,
    update: updateProfileInStore,
    profilesForGame,
    derivado: derivadoDePerfiles,
    identidades: identidadesDePerfiles,
    removeAllOfGame,
    estadoDeLectura,
    reintentarLectura,
  } = useProfiles({
    getHwTags: () => hw?.tags || [],
    getGpuName: () => hw?.gpu || null,
    onNotify: setToast,
  });

  // Fase 3: Toggle para forzar Proton en juegos nativos
  const [forceProton, setForceProton] = useState(false);

  // Fase 4: Editor manual del comando.
  //
  // El comando manual es **por juego**, no global. Guardarlo en un único estado hacía que
  // traer el comando de Steam para Palworld lo mostrara también en todos los demás juegos,
  // que es un fallo de datos: cada juego tiene su propia línea de lanzamiento en Steam.
  // Se indexa por la clave del juego, que ya distingue un AppID de 0 (juego sin vincular)
  // y de un id no numérico (Lutris/Heroic).
  const [manualCommands, setManualCommands] = useState<Record<string, string>>({});
  // Qué juegos están con el editor manual activo. También por juego: activarlo en uno no
  // debe activarlo en el resto.
  const [manualEditingKeys, setManualEditingKeys] = useState<Record<string, boolean>>({});

  const clave = claveJuego(current);
  const manualCommand = comandoManualDe(manualCommands, clave);
  const useManualCommand = editandoAMano(manualEditingKeys, clave);

  const setManualCommand = (valor: string) =>
    setManualCommands((prev) => ({ ...prev, [clave]: valor }));
  const setUseManualCommand = (valor: boolean) =>
    setManualEditingKeys((prev) => ({ ...prev, [clave]: valor }));

  // Nombre del archivo que se está importando, solo para enseñarlo en la vista previa.
  const [importFileName, setImportFileName] = useState<string>('perfiles.json');

  // Instantánea del último estado guardado como perfil: sirve para avisar de que
  // hay cambios sin guardar cuando el usuario cierra la vista del juego.
  const [savedSnapshot, setSavedSnapshot] = useState<ReturnType<typeof snapshotOf> | null>(null);

  /**
   * Referencia inicial de la ficha abierta: de dónde partió la configuración.
   *
   * Se ata a la **instancia de ficha**, no al comando: el comando cambia con cada edición
   * confirmada, y si formara parte de la clave la referencia se reemplazaría por el estado
   * ya editado — bastaría una modificación para que el punto de partida fuera el trabajo
   * sin guardar y ninguna pérdida se detectara—.
   *
   * `null` mientras no hay captura válida. No la mueven ni cargar, ni guardar, ni borrar
   * perfiles: la configuración guardada vive en `savedSnapshot`, y `inicial` es lo que
   * impide que borrar un perfil convierta en referencia algo que nadie ha persistido.
   */
  const [referenciaInicial, setReferenciaInicial] = useState<{
    instancia: number;
    instantanea: ReturnType<typeof snapshotOf>;
    /**
     * `true` cuando la captura se hizo con el motor ya confirmado.
     *
     * Una captura provisional (primera edición mientras el motor arrancaba) no es el punto
     * de partida real y se refina en cuanto llega la confirmación; una definitiva no se
     * vuelve a tocar.
     */
    definitiva: boolean;
  } | null>(null);

  /**
   * Identidad de la **instancia** de ficha que se está viendo.
   *
   * Sigue al juego abierto, no a su identidad: cerrar y volver a abrir el mismo juego es
   * una instancia nueva. Es lo que permite descartar respuestas de una operación que
   * empezó en otra ficha aunque sea «el mismo juego».
   */
  const [instanciaDeFicha, setInstanciaDeFicha] = useState(0);
  /**
   * Perfil cargado en el editor, si lo hay.
   *
   * Es **identidad**, no estado de configuración: qué perfil está cargado se guarda aquí;
   * qué comando hay, lo dice el motor. `savedSnapshot` sigue siendo la instantánea con la
   * que se comparan los cambios sin guardar.
   *
   * Nunca significa «Steam está usando esto»: cargar un perfil solo cambia Thoriapp.
   */
  const [perfilCargado, setPerfilCargado] = useState<{ id: string; nombre: string } | null>(
    null
  );

  /**
   * Estado vigente para las respuestas asíncronas.
   *
   * Una promesa captura los valores del render que la creó; al volver, esos valores ya no
   * describen la pantalla. Se lee esta referencia —siempre recién asignada— y no el cierre
   * léxico, que es lo que hace fiable saber si una respuesta sigue siendo de esta ficha.
   */
  /**
   * Token que cambia con **cada** cambio de perfil cargado.
   *
   * Comparar solo instancia y `perfilId` no bastaba: A → B → A en la misma ficha produce un
   * contexto idéntico al inicial, así que una respuesta de la operación de la primera A se
   * consideraba vigente y podía fijar una referencia ya caducada. El token distingue «el
   * mismo perfil de antes» de «el mismo perfil otra vez».
   */
  const tokenDePerfil = useRef(0);
  const perfilAnterior = useRef<string | null>(null);
  if (perfilAnterior.current !== (perfilCargado?.id ?? null)) {
    perfilAnterior.current = perfilCargado?.id ?? null;
    tokenDePerfil.current += 1;
  }

  const vigenteRef = useRef({
    instancia: 0,
    perfilId: null as string | null,
    tokenPerfil: 0,
  });
  vigenteRef.current = {
    instancia: instanciaDeFicha,
    perfilId: perfilCargado?.id ?? null,
    tokenPerfil: tokenDePerfil.current,
  };
  /**
   * Perfil que hay que cargar en cuanto el juego termine de abrirse.
   *
   * Cargar depende del juego abierto (el motor analiza con el appid abierto), así que no se
   * puede adelantar. Se guarda aquí y un efecto lo aplica cuando `current` ya es el juego
   * del perfil; si la apertura falla, el pendiente se descarta y no se carga nada.
   */

  /**
   * La instantánea la fija quien carga o guarda, no este efecto: aquí solo se limpia.
   * Se declara antes para poder usarlo al cambiar de juego.
   */

  // Fase 5: Perfiles (estado y comandos los gestiona useProfiles)
  const [showSaveProfileModal, setShowSaveProfileModal] = useState(false);
  const [newProfileName, setNewProfileName] = useState('');
  const [newProfileNotes, setNewProfileNotes] = useState('');

  // Fase 6: Benchmarks
  /**
   * Carpeta que se vigila para la recogida automática.
   *
   * Es **distinta** de la ruta de análisis manual (`BenchmarksView.logPath`): elegir un CSV
   * a mano no cambia qué carpeta se vigila, y viceversa. Se recuerda entre sesiones.
   *
   * Arranca en `null` —«todavía no se sabe»— y la resuelve la detección o el usuario. **No**
   * se inventa una ruta provisional: sondear una carpeta supuesta activaría una referencia
   * sobre un sitio que quizá no es el bueno.
   */
  const [carpetaVigilada, setCarpetaVigilada] = useState<string | null>(() =>
    localStorage.getItem(CARPETA_VIGILADA_KEY)
  );


  // ==================== EFECTOS ====================
  // [INC-06.B.2.2] Arranque y StrictMode (B34). El montaje real (setup) marca `montado`,
  // y la limpieza (cleanup) solo desmarca y olvida la intención pendiente: **no** incrementa
  // generaciones ni libera el cerrojo, para que una operación de arranque aún en vuelo no
  // se publique tras el cleanup pero tampoco se duplique en el segundo setup. `cargaIniciada`
  // garantiza una sola carga inicial. Si al segundo setup la operación de arranque sigue en
  // vuelo, no se lanza otra: su `liberar` despachará lo que quede pendiente.
  useEffect(() => {
    montadoRef.current = true;
    if (!cargaIniciada.current) {
      cargaIniciada.current = true;
      lanzarInstalado('inicial');
    }
    return () => {
      montadoRef.current = false;
      intencionPendiente.current = null;
    };
  }, []);

  // Los comandos de los perfiles dependen de los tags de hardware: si el
  // hardware llega DESPUÉS de la primera carga, hay que reconstruirlos.
  useEffect(() => {
    if (hw?.tags?.length) loadAllProfiles();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hw?.tags?.join(',') ?? '']);

  // Detección automática de la carpeta de logs.
  //
  // Solo se aplica si el usuario **no** ha elegido una carpeta mientras tanto: una respuesta
  // que llega tarde no puede pisar una elección posterior. Se comprueba contra el estado más
  // reciente mediante una referencia, porque el `await` cierra sobre el valor de arranque.
  useEffect(() => {
    let vigente = true;
    const detectLogPath = async () => {
      try {
        const detectada = await api.detectMangohudLogPath();
        if (!vigente || !detectada) return;
        setCarpetaVigilada((actual) => {
          if (actual) return actual; // el usuario ya eligió: manda su elección
          localStorage.setItem(CARPETA_VIGILADA_KEY, detectada);
          return detectada;
        });
      } catch (e) {
        console.error('Error detectando la carpeta de MangoHud:', e);
      }
    };

    void detectLogPath();
    return () => {
      vigente = false;
    };
  }, []);

  /** Elección explícita de carpeta vigilada: sirve para detectar y para escribir una ruta. */
  const elegirCarpetaVigilada = useCallback((nueva: string) => {
    setCarpetaVigilada(nueva || null);
    if (nueva) localStorage.setItem(CARPETA_VIGILADA_KEY, nueva);
    else localStorage.removeItem(CARPETA_VIGILADA_KEY);
  }, []);

  // openGame delega en useGameDetails y reinicia la selección de esta vista
  /**
   * [D3-A3] Vuelve de la subvista de pruebas a la ficha conservando el sitio.
   *
   * Volver no es abandonar: la ficha siguió montada (oculta), así que conserva su estado.
   * Lo que `hidden` sí pierde es la posición de desplazamiento del contenedor y el foco,
   * porque ambos son del DOM y no del componente. Se restauran aquí, en el orden correcto:
   * primero la posición y después el foco con `preventScroll`, que si no la anularía.
   */
  const volverALaFicha = () => {
    setSubvistaDeJuego('ficha');
    // En el siguiente commit la ficha ya está visible y el contenedor tiene su altura.
    requestAnimationFrame(() => {
      const contenedor = contenidoRef.current;
      const posicion = desplazamientoDeLaFicha.current;
      desplazamientoDeLaFicha.current = null;
      if (contenedor && posicion !== null) contenedor.scrollTop = posicion;
      botonDePruebasRef.current?.focus({ preventScroll: true });
    });
  };

  /**
   * [D3-A1] Continuación efectiva de una apertura de juego.
   *
   * Abrir un juego tiene que hacer dos cosas distintas: cambiar el contexto (lo hace
   * `abrir`) y dejar la interfaz en un sitio donde ese contexto se vea. Antes de 6.5.D.3.4
   * lo segundo vivía solo en `onPickSuggestion` y solo en su rama inmediata: si la apertura
   * pasaba por el diálogo —«Descartar y cambiar» o «Guardar y continuar»—, el juego quedaba
   * seleccionado pero la sección no cambiaba y la búsqueda no se limpiaba.
   *
   * Se llama desde los **dos** sitios que dan por completada una apertura: la rama
   * inmediata de `pedirAbrirJuego` y el `onConfirm` del diálogo. Nadie de fuera tiene que
   * recordar invocarla, que era el defecto que dejaba ramas a medias.
   */
  const fijarDestinoDeApertura = () => {
    // [INC-08.R13 / UX-08] Abrir desde el buscador no abandona el contexto histórico.
    // La ficha instalada lo oculta; el breadcrumb recupera el contexto que sigue vigente.
    setSidebarView(viewForOpenedGame(sidebarView));
    // Entrar en un juego siempre deja la ficha delante, nunca la subvista de pruebas de
    // otro juego.
    setSubvistaDeJuego('ficha');
    clearSearch();
  };

  /**
   * Abre un juego, avisando antes si se van a perder cambios sin guardar.
   *
   * Es el único camino de apertura: si hubiera dos (uno que pregunta y otro que no), el
   * que no pregunta acabaría usándose. Cambiar de juego descarta la configuración actual
   * igual que cargar un perfil, así que se trata igual.
   *
   * Completa **todas** las aperturas aceptadas, ella misma: la inmediata, la del `onConfirm`
   * del diálogo y la de volver al mismo juego. No devuelve nada que el llamador tenga que
   * interpretar; antes devolvía un booleano que decía «navega tú», y esa era justo la forma
   * de que una rama acabara navegando y otra no.
   *
   * [D3-A4] La protección de guardado en vuelo vive **aquí dentro**, no en cada llamador.
   * Antes la comprobaban dos de las tres salidas (`onNavigate` y `onPickSuggestion`) y la
   * tercera (`onOpenGame`, la tarjeta de la biblioteca) no: por ahí se podía abrir otro
   * juego con una escritura pendiente y desmontar la vista a mitad. Al centralizarla, no
   * hay camino de apertura que pueda olvidarla.
   */
  const pedirAbrirJuego = (g: Game): void => {
    // [D3-A4] Se consulta el ref y no un estado: `setState` no surte efecto hasta el render
    // siguiente y dejaría una ventana en la que el cerrojo parecería libre.
    if (bloqueoDeNavegacion.current) {
      setToast(BLOQUEO_POR_GUARDADO);
      return;
    }
    // [INC-01.C.3 · H06] Un guardado de perfil en vuelo tampoco admite abrir otro juego: el
    // cerrojo de persistencia solo impide otra escritura, no que la ficha cambie debajo.
    if (guardadoConContinuacion.current) {
      setToast(BLOQUEO_POR_GUARDADO);
      return;
    }
    // Se comparan identidades, no AppIDs: con appid todos los juegos externos son 0 y
    // cambiar de uno a otro no se detectaba como cambio. Sin identidad, nunca son iguales.
    const claveActual = current ? claveDeJuego(current) : null;
    const claveNueva = claveDeJuego(g);
    const mismoJuego = claveActual !== null && claveActual === claveNueva;
    // Se compara contra la referencia de la ficha (`guardada` si la hay, si no `inicial`),
    // no solo contra el perfil guardado: sin perfil cargado `savedSnapshot` es `null` y
    // eso hacía que cambiar de juego descartara en silencio lo que había en el editor.
    // [D3-A3] Elegir el juego que ya está abierto no es abrirlo: es volver a su ficha.
    // Volver a pasar por `abrir` reiniciaría la configuración del motor, la selección y el
    // perfil cargado, descartando en silencio ediciones pendientes sin llegar a preguntar
    // (la pregunta solo cubre el cambio de juego).
    //
    // Y volver a la ficha no es solo cambiar de subvista: `volverALaFicha` es quien
    // restaura el desplazamiento y el foco que se capturaron al entrar en las pruebas.
    // Fijar el destino a secas dejaba esos dos datos sin aplicar y, peor, obsoletos.
    if (mismoJuego) {
      // La búsqueda se limpia aquí porque es el gesto que se acaba de hacer (elegir una
      // sugerencia); `volverALaFicha` solo se ocupa de la posición y el foco.
      clearSearch();
      volverALaFicha();
      return;
    }
    if (current && hayCambiosRespectoA(instantaneaActual, referencia)) {
      ask({
        title: 'Cambiar de juego',
        message:
          'Tienes cambios sin guardar en el juego actual. Cambia de juego para descartarlos ' +
          'o vuelve a guardar el perfil antes.',
        // [INC-01.E.2] Los tres cuadros de cambios comparten contrato: tres acciones en el
        // orden Descartar · Seguir editando · Guardar y continuar y ningún botón por
        // defecto que signifique lo mismo que una de ellas.
        confirmLabel: 'Seguir editando',
        variant: 'cambios',
        sinCancelar: true,
        sinConfirmar: true,
        accionesExtra: [
          {
            label: 'Descartar',
            icon: Trash2,
            onSelect: () => {
              // Descartar cierra toda continuación pendiente y abre el juego.
              intencionDeNavegacion.current = null;
              void abrir(g).then(fijarDestinoDeApertura);
            },
          },
          {
            label: 'Seguir editando',
            icon: Pencil,
            // La salida segura recibe el foco inicial: un clic o un Intro por inercia no
            // puede descartar trabajo.
            autoFocus: true,
            // [INC-01.E.7] Este diálogo todavía no ha registrado ninguna intención
            // propia (solo «Guardar y continuar» lo hace): no toca `intencionDeNavegacion`.
            onSelect: () => {},
          },
          {
            label: 'Guardar y continuar',
            icon: Save,
            onSelect: () => {
              if (perfilCargado) {
                // [INC-01.C.6] Con perfil cargado: actualiza protegiendo la salida y solo
                // abre el juego con resultado `guardado`. El cerrojo lo toma
                // `guardarEnPerfilCargado` y la intención no interviene en esta rama.
                void actualizarYContinuar(() => void abrir(g).then(fijarDestinoDeApertura));
                return;
              }
              // [INC-01.B] Sin perfil cargado: se crea uno con el diálogo de siempre y la
              // apertura queda pendiente hasta que la creación confirme. Los requisitos
              // (identidad acreditada y caja del comando sin pendientes) y el registro de
              // la intención son los mismos que en las otras dos rutas de salida.
              if (
                !registrarIntencionDeNavegacion(
                  () => void abrir(g).then(fijarDestinoDeApertura)
                )
              ) {
                return;
              }
              setErrorDelGuardado(null);
              setShowSaveProfileModal(true);
            },
          },
        ],
      });
      // La apertura la completa la acción «Descartar» o la continuación; aquí no se navega
      // todavía.
      return;
    }
    // [D3-A1] Apertura aceptada sin preguntar: se completa aquí mismo, de modo que el
    // llamador no tenga que acordarse de navegar después.
    void abrir(g);
    fijarDestinoDeApertura();
  };

  const abrir = async (g: Game) => {
    setSelectedCommunityRecs(new Set());
    setSelectedEngineRecs(new Set());
    setForceProton(false);
    // Sin perfil guardado todavía: no hay cambios que perder.
    setSavedSnapshot(null);
    // Instancia nueva: cerrar y reabrir el **mismo** juego no reutiliza la ficha anterior.
    // Lo que venga de una operación de la instancia previa se descarta al llegar.
    setInstanciaDeFicha((n) => n + 1);
    // El perfil cargado era del juego anterior: la identidad no viaja entre juegos.
    setPerfilCargado(null);
    // Reabrir un juego en la pestaña donde se quedó, en vez de siempre en
    // «Optimización» (quien revisa el anti-cheat lo agradece).
    setView(recallTab(g.appid ?? 0));
    await loadGameDetails(g);
  };

  /**
   * Cierra la ficha invalidando en el acto las operaciones en vuelo.
   *
   * `closeGame` del hook limpia el juego, pero no tocaba la instancia: una respuesta de
   * guardado que llegara justo después se consideraba vigente y podía fijar una referencia
   * de una ficha ya cerrada. Incrementar la instancia aquí hace que esa respuesta se
   * descarte aunque no se abra ningún otro juego inmediatamente.
   */
  const cerrarFicha = () => {
    setInstanciaDeFicha((n) => n + 1);
    setSavedSnapshot(null);
    setPerfilCargado(null);
    // [INC-01.B] Cerrar la ficha invalida cualquier continuación pendiente: una respuesta
    // que llegue después describe una ficha que ya no está y no puede navegar.
    intencionDeNavegacion.current = null;
    // [D3-A3] Se abandona el contexto de la ficha: una posición capturada ya no describe
    // ningún sitio al que volver y aplicarla más tarde desplazaría la vista a un punto
    // arbitrario. Se descarta en vez de arrastrarla.
    desplazamientoDeLaFicha.current = null;
    closeGame();
  };

  /**
   * Salir de la ficha sin perder trabajo por accidente.
   *
   * Es el único camino de salida que descarta la ficha: si hubiera dos (uno que pregunta y
   * otro que no), el que no pregunta acabaría usándose. Misma pregunta que abrir un juego o
   * cargar un perfil, porque las tres cosas descartan la configuración actual.
   *
   * Las salidas (`destino`) son las de la interfaz: el sidebar, el breadcrumb y «Gestionar
   * perfiles». La navegación se hace **dentro** del destino y no antes: con cambios, quien
   * decide es el diálogo, y cancelar tiene que dejar al usuario donde estaba.
   */
  const abandonarFicha = (destino: () => void) => {
    // [INC-01.C.3 · H06] Mientras hay un guardado de perfil en vuelo, una salida que
    // abandona la ficha cambiaría el contexto a mitad de la escritura: la respuesta llegaría
    // a otra ficha o a otro perfil. Se consulta el **ref** (efecto inmediato), no un estado
    // que no surte efecto hasta el render siguiente.
    if (guardadoConContinuacion.current) {
      setToast(BLOQUEO_POR_GUARDADO);
      return;
    }
    // Se compara contra la referencia de la ficha (`guardada` si la hay, si no `inicial`):
    // `savedSnapshot` solo no basta, porque sin perfil cargado es `null` y salir descartaría
    // en silencio lo que hay en el editor.
    const hayCambios = current && hayCambiosRespectoA(instantaneaActual, referencia);
    if (!hayCambios) {
      destino();
      return;
    }
    // [INC-01.B] Sin perfil cargado, «Guardar y continuar» también se ofrece: abre el
    // diálogo de guardado de siempre y la navegación se completa al confirmarse la
    // creación de un perfil que describe justo lo que hay en pantalla.
    const prepararContinuacion = (): void => {
      if (!registrarIntencionDeNavegacion(destino)) return;
      setErrorDelGuardado(null);
      setShowSaveProfileModal(true);
    };
    ask({
      title: 'Cambios sin guardar',
      // Solo cambian los textos según haya o no un perfil donde guardar: el criterio de si
      // hay cambios es el de siempre y los botones son los mismos tres en los tres cuadros.
      message: perfilCargado
        ? 'Has modificado la configuración del juego. ¿Quieres guardar los cambios antes de salir?'
        : 'Si sales ahora, perderás las modificaciones realizadas en esta configuración.',
      // [INC-01.E.2] Tres acciones explícitas en el orden Descartar · Seguir editando ·
      // Guardar y continuar. Sen`sinCancelar`/`sinConfirmar` no hay ningún botón por
      // defecto que signifique lo mismo que una de ellas.
      confirmLabel: 'Seguir editando',
      variant: 'cambios',
      sinCancelar: true,
      sinConfirmar: true,
      accionesExtra: [
        {
          label: 'Descartar',
          icon: Trash2,
          onSelect: () => {
            // Descartar cierra toda continuación pendiente: se va a salir sin guardar.
            intencionDeNavegacion.current = null;
            destino();
          },
        },
        {
          label: 'Seguir editando',
          icon: Pencil,
          // La salida segura recibe el foco inicial: un clic o un Intro por inercia no
          // puede descartar trabajo.
          autoFocus: true,
          // [INC-01.E.7] Sin intención propia que limpiar: este diálogo aún no ha
          // registrado ninguna.
          onSelect: () => {},
        },
        {
          label: 'Guardar y continuar',
          icon: Save,
          onSelect: () => {
            if (perfilCargado) {
              // [INC-01.C.6] Actualiza protegiendo la salida y solo navega con `guardado`:
              // un `obsoleto` se escribió en otra ficha y un `desactualizado` dejó
              // ediciones posteriores sin guardar. En ambos casos salir descartaría algo
              // que el usuario no ha decidido perder.
              void actualizarYContinuar(destino);
              return;
            }
            // [INC-01.B] Sin perfil cargado no hay nada que actualizar: la continuación crea
            // uno nuevo con el diálogo de siempre y solo navega si la creación confirma y
            // la configuración sigue siendo la enviada.
            prepararContinuacion();
          },
        },
      ],
    });
  };

  /** Cambia de pestaña y la recuerda para este juego. */
  const selectView = (next: View) => {
    setView(next);
    if (next === 'compatibility' || next === 'recommendations') {
      rememberTab(current?.appid ?? 0, next);
      // [6.5.F.2] La pestaña ahora se elige desde la cabecera persistente, incluso
      // por encima del comando o desde el final de una lista. Llevar a su inicio
      // mantiene visible el destino sin arrastrar la posición de la otra pestaña.
      // El nodo es común a ambas y scroll-padding reserva la cabecera; no se
      // cambia el foco ni se introduce un segundo propietario del scroll.
      seccionesDeJuegoRef.current?.scrollIntoView?.({ block: 'start', behavior: 'auto' });
    }
  };

  const getStatusOptions = () => ({ hwTags: hw?.tags || [], forceProton });

  // Anti-cheat denegado = sin comando. Se calcula aquí y no dentro de `launchLine`
  // para que la caja del comando, el portapapeles, el guardado de perfil y la
  // pestaña de benchmarks usen el MISMO criterio.
  const blockedByAnticheat = isDenied(antiCheat);
  const blockedMessage = blockedByAnticheat ? deniedReason(antiCheat) : '';

  const missing = (p: Param): string | null =>
    missingReason(p, { isNative: info?.native === true, ...getStatusOptions() });

  const getRecommendationStatus = (p: Param): string =>
    recommendationStatus(p, getStatusOptions());

  /**
   * Pide encender o apagar un ajuste.
   *
   * No compone el comando: le pide al motor que lo haga y adopta lo que confirme. Si el
   * motor no puede (hay un conflicto, la sintaxis no cuadra), el comando no cambia y se
   * ve el motivo.
   */
  const toggleRule = (index: number) => {
    if (!rules) return;
    // Primera edición de la ficha: se asegura la referencia antes de tocar el motor, por
    // si todavía está arrancando y la captura normal no ha llegado.
    primeraEdicion(instantaneaActual);
    const param = rules.params[index];
    if (missing(param)) return;

    const estado = motor.revision.estados.find((e) => e.indice === index) ?? null;
    // `parcial` está puesto aunque el toggle no se lea como «activo»: pulsarlo apaga lo
    // que Thoriapp sí controla, que es lo que el usuario espera.
    const estaPuesto = estado?.estado === 'activo' || estado?.estado === 'parcial';
    motor.fijarAjuste(index, !estaPuesto);
  };

  /**
   * Índice del catálogo efectivo de una recomendación, **según el motor**.
   *
   * Aquí se calculaba `params.length + indexOf`, y estaba mal: `catalogo_efectivo` en Rust
   * salta las recomendaciones vacías, `%command%` y las que ya están en el perfil del juego.
   * El perfil genérico ya trae `PROTON_LOCAL_SHADER_CACHE=1` y `mangohud`, así que desde la
   * primera descartada todos los índices se desplazaban y el toggle escribía en otro ajuste.
   * Era el `WINE_FULLSCREEN_FSR=1` que parecía no responder.
   *
   * Ahora el mapa viene de Rust (`catalogo_de_ajustes`), que es quien decide esos saltos.
   */
  const indiceDeRecomendacion = (texto: string): number =>
    indicesDelMotor.get(texto.trim()) ?? -1;

  /**
   * ¿La recomendación está ya puesta en el comando?
   *
   * Se pregunta al motor, no a un `Set` local: el estado que vale es el del comando
   * confirmado. Con una copia en React, desactivar una recomendación que se importó de Steam
   * no la quitaba del comando y la tarjeta seguía diciendo que estaba activa.
   */
  const recomendacionPuesta = (texto: string): boolean => {
    const indice = indiceDeRecomendacion(texto);
    if (indice < 0) return false;
    const estado = motor.revision.estados.find((e) => e.indice === indice);
    return estado?.estado === 'activo' || estado?.estado === 'parcial';
  };

  const toggleCommunityRec = (index: number) => {
    const texto = communityRecommendations[index]?.parameter;
    if (texto) {
      // La recomendación se aplica en el motor, como cualquier otro ajuste: es lo que hace
      // que el comando de arriba la recoja.
      const indice = indiceDeRecomendacion(texto);
      // Sin índice no hay ajuste que tocar. Inventar uno (el `-1` de antes) hacía que el
      // toggle no respondiera sin decir por qué.
      if (indice < 0) return;
      primeraEdicion(instantaneaActual);
      motor.fijarAjuste(indice, !recomendacionPuesta(texto));
      return;
    }
    const newSet = new Set(selectedCommunityRecs);
    if (newSet.has(index)) {
      newSet.delete(index);
    } else {
      newSet.add(index);
    }
    setSelectedCommunityRecs(newSet);
  };

  const toggleEngineRec = (index: number) => {
    const texto = engineRecommendations[index];
    if (texto) {
      const indice = indiceDeRecomendacion(texto);
      // Sin índice no hay ajuste que tocar. Inventar uno (el `-1` de antes) hacía que el
      // toggle no respondiera sin decir por qué.
      if (indice < 0) return;
      primeraEdicion(instantaneaActual);
      motor.fijarAjuste(indice, !recomendacionPuesta(texto));
      return;
    }
    const newSet = new Set(selectedEngineRecs);
    if (newSet.has(index)) {
      newSet.delete(index);
    } else {
      newSet.add(index);
    }
    setSelectedEngineRecs(newSet);
  };

  /**
   * Piezas del comando, en el orden en que se montan. Devuelve también las del
   * modo manual no: ahí el texto lo pone el usuario y no se puede trocear sin
   * inventarse qué es cada cosa.
   */
  /**
   * Problema detectado en el comando manual, o `''` si está bien o no aplica.
   *
   * Se calcula aparte para no repetir la comprobación en `launchLine`, en la caja
   * del comando y al guardar el perfil: las tres tienen que decir lo mismo.
   */
  const manualCommandProblem = useMemo(() => {
    if (!useManualCommand) return '';
    const text = manualCommand.trim();
    if (!text) return '';
    const check = checkManualCommand(text);
    return check.safe ? '' : check.reason;
  }, [useManualCommand, manualCommand]);


  /**
   * El motor de comandos es la fuente de verdad.
   *
   * Sustituye al montaje a mano que había aquí (`commandParts` + `joinCommand`), que era
   * justo lo que impedía seguir editando después de importar: al pasar a «modo manual» el
   * texto dejaba de venir de los toggles.
   *
   * `rules` es la señal de «el juego ya está cargado»: antes de eso analizar contra un
   * catálogo vacío diría que no reconoce nada y se perderían los ajustes reales.
   */
  /**
   * Texto del que parte el motor al abrir un juego.
   *
   * `%command%` es el punto de partida limpio: los ajustes se encienden desde los toggles,
   * y lo que añada el usuario se conserva a partir de ahí. Un perfil guardado se carga
   * por su acción explícita, no por el mero hecho de abrir el juego: así abrir la ficha no
   * sobrescribe lo que haya en Steam sin decirlo.
   */
  const comandoInicial = rules === null ? null : '%command%';

  /**
   * Argumentos que se ofrecen como recomendación (motor y hardware) y que no están en
   * `rules.params`. Van al motor como catálogo efectivo: así activarlas es una operación
   * del motor y el comando de arriba las recoge. Antes solo se marcaban en un `Set` local y
   * el comando no cambiaba nunca.
   *
   * Se deduplica por texto porque dos fuentes pueden recomendar lo mismo (`engine` y
   * `hardware`); dos definiciones con el mismo valor hacen que el motor lo vea ambiguo y
   * activar una apagaría la otra.
   */
  const recomendacionesVisibles = useMemo(() => {
    const vistas = new Set<string>();
    const salida: string[] = [];
    for (const rec of engineRecommendations) {
      const texto = rec.trim();
      if (!texto || vistas.has(texto)) continue;
      vistas.add(texto);
      salida.push(texto);
    }
    for (const rec of communityRecommendations) {
      const texto = rec.parameter.trim();
      if (!texto || vistas.has(texto)) continue;
      vistas.add(texto);
      salida.push(texto);
    }
    return salida;
  }, [engineRecommendations, communityRecommendations]);

  // El mapa de índices tiene que salir del motor (ver el hook): calcularlo aquí con
  // `params.length + indexOf` desplazaba todo lo que iba detrás de una recomendación
  // descartada, y los toggles escribían en otro ajuste.
  const indicesDelMotor = useCatalogoDeAjustes(current?.appid, recomendacionesVisibles);

  const motor = usarComando(
    current?.appid,
    rules?.params ?? [],
    comandoInicial,
    rules !== null,
    recomendacionesVisibles,
  );

  /**
   * Ajustes encendidos, **derivados del motor**.
   *
   * Antes era un `useState` que la UI mantenía por su cuenta; eso es lo que permitía que
   * los toggles y el comando se desincronizaran (el fallo original: importabas de Steam,
   * `enabled` no cambiaba y los toggles movían un array que ya no se usaba).
   *
   * Ahora el motor dice qué está puesto; esto solo lo aplana para el resto de la UI.
   */
  const enabled = useMemo<boolean[]>(() => {
    const total = rules?.params.length ?? 0;
    const lista = new Array(total).fill(false);
    for (const estado of motor.revision.estados) {
      if (estado.indice < total) lista[estado.indice] = ajusteEncendido(estado);
    }
    return lista;
    // `motor.revision.estados` es la única entrada: si cambia, cambian los toggles.
  }, [rules?.params.length, motor.revision.estados]);

  /**
   * El comando que se pinta, se copia y se guarda.
   *
   * Sale **solo** del motor: es lo último que confirmó. Nunca se compone en React a partir
   * de los toggles, que es lo que hacía que el texto y los controles pudieran no
   * corresponderse.
   */
  const launchLine = (): string => {
    if (blockedByAnticheat) return blockedMessage;
    return motor.comando;
  };

  /**
   * Lo que Steam tiene configurado para este juego.
   *
   * Solo lectura: la app nunca escribe en `localconfig.vdf` (Steam reescribe
   * `LaunchOptions` al cerrarse). Si Steam responde con otro comando, se ofrece traerlo al
   * editor; no se aplica solo. La lectura se hace una vez por juego: togglear no la
   * repite.
   */
  const steam = usarOpcionesSteam(current?.appid, {
    importado: motor.originalImportado,
    actual: motor.comando,
  });



  /**
   * Relación del comando actual con Steam.
   *
   * Se distinguen cinco casos porque «no coincide» no siempre es un problema:
   *
   * - `steam_cambiado`: Steam tiene algo distinto de lo que se importó. Eso sí es un aviso
   *   naranja, porque alguien lo cambió por fuera.
   * - `local`: el usuario tocó ajustes. Es lo normal y no debe mirar como un error: por eso
   *   va en morado, no en naranja.
   * - `sincronizado`: coincide con Steam tal cual.
   * - `pendiente`: se está leyendo. `desconocido`: no se pudo leer, no se afirma nada.
   */
  const sincronizacion = useMemo<
    { tipo: 'sincronizado' | 'local' | 'steam_cambiado' | 'desconocido' | 'pendiente' }
  >(() => {
    if (steam.estado === 'cargando') return { tipo: 'pendiente' };
    if (steam.estado !== 'ok' || !steam.opciones) return { tipo: 'desconocido' };

    const enSteam = steam.opciones.opciones.trim();
    const actual = motor.comando.trim();
    const importado = motor.originalImportado?.trim() ?? null;

    // Steam sigue teniendo lo mismo que se importó, y el usuario lo ha cambiado aquí.
    if (importado !== null && enSteam === importado && actual !== enSteam) {
      return { tipo: 'local' };
    }
    if (enSteam === actual) return { tipo: 'sincronizado' };
    // Steam cambió respecto a lo que se importó: esto no lo ha hecho el usuario aquí.
    if (importado !== null && enSteam !== importado) return { tipo: 'steam_cambiado' };
    // Sin importación previa no se puede saber quién cambió qué.
    return { tipo: 'steam_cambiado' };
  }, [steam.estado, steam.opciones, motor.comando, motor.originalImportado]);

  /**
   * Acciones del menú de restablecimiento.
   *
   * Se construyen aquí, con la disponibilidad real de cada una: lo que todavía no se puede
   * hacer sale deshabilitado con el motivo, en vez de desaparecer o de fingir que funciona.
   */
  /**
   * Instantánea de la configuración actual, para comparar con la del perfil cargado.
   *
   * Sale del motor (`enabled` se deriva de `motor.revision.estados`), no de los toggles:
   * así volver manualmente al estado guardado hace que el aviso desaparezca solo.
   */
  const instantaneaActual = snapshotOf({
    enabled,
    selectedCommunityRecs,
    selectedEngineRecs,
    forceProton,
    manualCommand,
    useManualCommand,
    // El comando literal entra en la comparación: dos configuraciones con los mismos
    // toggles y textos distintos (argumentos desconocidos) sí son cambios.
    comando: motor.revision.comando,
  });

  /**
   * Instantánea **vigente** de la configuración, no la del render que lanzó la operación.
   *
   * Una promesa configurada con `instantaneaActual` captura el valor del cierre léxico: al
   * volver, ya no describe la pantalla. Comparar contra esa captura hacía que una edición
   * hecha mientras el guardado estaba en vuelo pasara por «sin cambios» y se autorizara a
   * navegar, descartándola sin preguntar.
   */
  const instantaneaVigenteRef = useRef(instantaneaActual);
  instantaneaVigenteRef.current = instantaneaActual;
  /**
   * ¿El motor aún tiene ajustes pedidos sin confirmar?
   *
   * Mientras los haya, `motor.revision.estados` describe el estado **anterior**: dar por
   * buena la instantánea sería autorizar a continuar con un comando que el motor todavía no
   * ha reconocido. Se consulta al terminar, igual que el resto de la vigencia.
   */
  const motorPendienteRef = useRef(false);
  motorPendienteRef.current =
    motor.ajustesPendientes !== null && motor.ajustesPendientes.size > 0;

  /**
   * Hay cambios sin guardar respecto a la instantánea del perfil cargado.
   *
   * Se compara **estado contra estado**, no «si se ha pulsado un toggle»: volver a mano al
   * valor guardado hace que el aviso desaparezca, y eso es lo que espera cualquiera.
   */
  const hasUnsavedChanges = isDirty(instantaneaActual, savedSnapshot);

  /**
   * El motor ya describió esta ficha: hay comando confirmado y nada en vuelo.
   *
   * No basta con que `rules` o `info` estén: esos datos no dicen nada del comando. Es la
   * puerta para **capturar**; no incluye el texto del comando, que es lo que se quiere
   * medir.
   */
  const motorHaConfirmado =
    !motor.cargando &&
    motor.ajustesPendientes === null &&
    motor.revision.analisis !== null &&
    motor.revision.comando.trim() !== '';

  /**
   * Captura de la referencia inicial.
   *
   * La clave es **solo la instancia de ficha**. Antes incluía el comando, y como toda
   * edición confirmada cambia el comando, la referencia se sustituía por el estado ya
   * editado: el punto de partida pasaba a ser el trabajo sin guardar y la pérdida dejaba de
   * detectarse. Con la instancia como única clave, la primera captura válida es definitiva
   * para esa ficha y no la mueve nada de lo que haga el usuario después.
   *
   * `capturarSiempreRef`: la fuerza aunque la ficha no esté aún capturada de forma estable.
   * Lo usa la primera edición, para que un toggle pulsado mientras el motor termina de
   * arrancar no se pierda por llegar antes que la captura.
   */
  const capturarSiempreRef = useRef(false);

  useEffect(() => {
    if (!current) return;
    const capturar = capturarSiempreRef.current || motorHaConfirmado;
    if (!capturar) return;
    // La decisión de capturar, refinar o no tocar nada vive en `siguienteReferenciaInicial`:
    // es la misma regla que se prueba directamente, sin depender de montar toda la vista.
    setReferenciaInicial((previa) =>
      siguienteReferenciaInicial(previa, {
        instancia: instanciaDeFicha,
        instantanea: instantaneaActual,
        capturar,
        definitiva: motorHaConfirmado,
      }),
    );
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [current, instanciaDeFicha, motorHaConfirmado, instantaneaActual]);

  /**
   * La primera edición de la ficha asegura que hay referencia antes de que el motor la
   * confirme.
   *
   * `instantaneaActual` todavía es la previa a la edición en el render en que se dispara el
   * toggle, así que capturarla aquí es correcto: describe lo que había en pantalla.
   */
  const primeraEdicion = (estado: ReturnType<typeof snapshotOf>) => {
    if (!current) return;
    const hayCaptura =
      referenciaInicial !== null && referenciaInicial.instancia === instanciaDeFicha;
    if (hayCaptura) return;
    setReferenciaInicial((previa) =>
      siguienteReferenciaInicial(previa, {
        instancia: instanciaDeFicha,
        instantanea: estado,
        capturar: true,
        // Provisional: el motor todavía puede estar arrancando.
        definitiva: false,
      }),
    );
  };

  /**
   * Referencia viva de la comparación de la ficha abierta.
   *
   * La configuración guardada es `savedSnapshot`, que ya es la única fuente de verdad de
   * «lo persistido»: `hasUnsavedChanges` compara contra ella y el observador la usa tal
   * cual. Aquí solo se le añade el respaldo de la referencia inicial para cuando no hay
   * nada guardado, que es justo el caso que `savedSnapshot` no cubre.
   */
  const referencia =
    referenciaInicial && current && referenciaInicial.instancia === instanciaDeFicha
      ? { inicial: referenciaInicial.instantanea, guardada: savedSnapshot }
      : null;

  /**
   * ¿Sigue la ficha que empezó la operación siendo la que está en pantalla?
   *
   * Se consulta `vigenteRef`, que se reasigna en cada render, y **no** el estado capturado
   * en el cierre léxico de la promesa: un cierre congela el valor del render que creó la
   * operación, así que al volver de un `await` comparaba contra el pasado y siempre salía
   * cierto. La regla vive en `operacionVigente` para poder probarla directamente.
   */
  const operacionSigueVigente = (contexto: ContextoDeOperacion): boolean =>
    // Se usa `contextoVigente`, no `operacionVigente`: esta última compara solo instancia y
    // perfil, así que A → B → A en la misma ficha pasaba por la misma operación y una
    // respuesta caducada se daba por vigente. `contextoVigente` incluye el token de perfil.
    contextoVigente(contexto, vigenteRef.current);

  /**
   * La configuración vigente se le manda al observador para que, si hay un juego vivo, la
   * guarde con su instante. No es evidencia de nada: la sesión la marca como **posterior al
   * arranque**, porque cuando el observador ve el proceso el juego ya lleva rato corriendo.
   *
   * Se manda a propósito al cambiar de perfil o al editar el comando, que es justo el
   * momento en que la memoria podría quedarse con lo anterior. Un fallo no puede romper el
   * cambio de perfil: el observador se queda con lo último que supo.
   */
  useEffect(() => {
    const comando = motor.comando.trim();
    // La foto lleva **su** juego (C.1.B): sin él era global y la primera sesión que se
    // detectara se la quedaba, aunque fuera de otro juego. Con el motor sin confirmar o sin
    // ficha abierta no hay identidad, y la foto se guarda sin juego: no se aplicará a
    // ninguna sesión, en vez de aplicarse a la equivocada.
    const juego =
      current && !motor.cargando && motor.ajustesPendientes === null ? current : null;
    api
      .fijarConfiguracionDeSesion({
        comando: comando === '' ? null : comando,
        // El código que `main.rs` entiende. Antes se mandaba «Thoriapp», que no era ninguna
        // procedencia válida y se guardaba como desconocida.
        procedencia: comando === '' ? null : 'motor_rust',
        perfil: perfilCargado?.nombre ?? null,
        opcionesSteam: steam.opciones?.opciones || null,
        appid: juego?.appid ?? null,
        gameName: juego?.name ?? null,
        // Modo Proton **configurado**, no observado (C.1.B). Se manda el estado del toggle
        // tal cual: es un hecho declarado de este instante y no se deduce del proceso.
        modoProton: forceProton,
        // Cambios sin guardar respecto al perfil cargado. Sin perfil no hay con qué
        // comparar, así que no consta.
        cambiosSinGuardar: perfilCargado ? hasUnsavedChanges : null,
      })
      .catch(() => {
        // Sin backend no hay observador al que contarle nada.
      });
    // `juego` cambia al cambiar de ficha: la dependencia es explícita a propósito, para que
    // cambiar de juego vuelva a mandar la configuración del nuevo.
  }, [
    motor.comando,
    perfilCargado?.nombre,
    steam.opciones?.opciones,
    current,
    motor.cargando,
    motor.ajustesPendientes,
    // El toggle de Proton y los cambios sin guardar forman parte de la foto: cambiarlos la
    // renueva **aunque el comando siga idéntico**. Sin estas dependencias, activar Proton
    // no se registraba hasta que además cambiara otra cosa (C.1.B).
    forceProton,
    hasUnsavedChanges,
  ]);

  /**
   * Por qué no se puede guardar ahora mismo, o `null` si sí se puede.
   *
   * Guardar mientras el motor tiene una operación en vuelo escribiría una versión que el
   * usuario ya no está viendo (o una que nunca se confirmó). Es preferible esperar a una
   * fracción de segundo que a guardar un comando equivocado.
   */
  const motivoNoGuardable = (): string | null => {
    if (!current) return 'No hay ningún juego abierto.';
    if (blockedByAnticheat) return 'No se guardan perfiles de juegos bloqueados por el anti-cheat';
    if (motor.cargando || motor.ajustesPendientes !== null) {
      return 'El motor todavía está aplicando un cambio. Espera a que termine.';
    }
    return null;
  };

  /**
   * Perfiles del juego abierto, derivados de la colección única de `useProfiles`.
   *
   * No es una segunda fuente: si se mantuviera una lista aparte, borrar en la biblioteca
   * global dejaría el perfil en el sidebar (o al revés).
   *
   * Se filtra por la clave de identidad que calcula Rust, no por AppID: con AppID todos
   * los juegos externos valen 0 y la ficha de uno listaba los perfiles de otro.
   */
  /**
   * Clave canónica del juego, **la que calcula Rust**. Aquí no se compone ninguna.
   *
   * Steam y los lanzadores externos llegan igual: el backend envía `juego_id` ya derivado
   * de la identidad estructurada, de modo que un juego y sus perfiles no puedan discrepar
   * sobre qué juego son. Si el juego no tiene identidad acreditada, `juego_id` no viene.
   *
   * Devuelve `null` en ese caso. `null` nunca se considera igual a `null`: dos juegos sin
   * identidad son dos incógnitas distintas, que es justo lo que antes los confundía a todos
   * bajo el AppID 0.
   */
  const claveDeJuego = (juego: Game): string | null => juego.juego_id ?? null;

  /**
   * Identidad acreditada del juego, **construida por Rust** y recibida hecha.
   *
   * React no la recompone: si no viene, el juego no tiene identidad acreditada y se dice
   * `sin_identidad` explícito, nunca «appid 0», para que no pueda confundirse con otro.
   */
  const identidadDelJuego = (juego: Game): IdentidadDeJuego =>
    juego.identidad ?? { tipo: 'sin_identidad' };

  const perfilesDelJuego = profilesForGame(current ? claveDeJuego(current) : null);

  const accionesRestablecer = useMemo<AccionRestablecer[]>(() => {
    const hayImportado = motor.originalImportado !== null;
    return [
      {
        id: 'original',
        titulo: 'Restaurar comando importado',
        detalle: 'Vuelve al texto exacto que se trajo de Steam, con sus ajustes originales.',
        disponible: hayImportado,
        motivoNoDisponible: 'Todavía no se ha importado ningún comando de Steam.',
      },
      {
        id: 'perfil',
        titulo: 'Restaurar perfil cargado',
        detalle: perfilCargado
          ? `Vuelve a «${perfilCargado.nombre}» desde su última versión guardada.`
          : 'Carga los ajustes de un perfil que hayas guardado.',
        // Restaurar es la **misma** operación que cargar, no una ruta aparte: si hubiera
        // dos formas de generar el comando podrían dar resultados distintos.
        disponible:
          perfilCargado !== null &&
          perfilesDelJuego.some((p) => p.id === perfilCargado.id) &&
          hasUnsavedChanges,
        motivoNoDisponible:
          perfilCargado === null
            ? 'No hay ningún perfil cargado. Elígelo en «Perfiles del juego».'
            : !perfilesDelJuego.some((p) => p.id === perfilCargado.id)
              ? 'Ese perfil ya no existe.'
              : 'No hay cambios sin guardar: ya estás en el perfil guardado.',
      },
      {
        id: 'limpiar',
        titulo: 'Limpiar todos los argumentos',
        detalle: 'Quita los ajustes de Thoriapp y deja el comando base.',
        disponible: motor.comando !== '',
        motivoNoDisponible: 'Todavía no hay comando cargado.',
      },
    ];
  }, [
    motor.originalImportado,
    motor.comando,
    perfilCargado,
    perfilesDelJuego,
    hasUnsavedChanges,
  ]);

  /**
   * Ejecuta una acción del menú.
   *
   * Las que descartan trabajo piden confirmación: restaurar el importado pierde lo que el
   * usuario haya cambiado, y limpiar se lleva todos los ajustes. Sin el aviso, un clic
   * accidental borra el comando que estaba probando.
   */
  const ejecutarRestablecer = (id: string) => {
    if (id === 'original') {
      const yaEsOriginal = motor.comando === motor.originalImportado;
      if (yaEsOriginal) return;
      ask({
        title: 'Restaurar el comando importado',
        message:
          'Se perderán los cambios que hayas hecho con los controles desde que trajiste el comando de Steam. Steam no se modifica.',
        confirmLabel: 'Restaurar original',
        tone: 'primary',
        onConfirm: () => {
          void motor.restaurarImportado();
          setToast('Comando original importado restaurado');
        },
      });
      return;
    }
    if (id === 'perfil' && perfilCargado) {
      const actual = perfilesDelJuego.find((p) => p.id === perfilCargado.id);
      if (!actual) return;
      // Se reutiliza la carga normal: así la confirmación, la validación y el respaldo del
      // motor son exactamente los mismos que al pulsar «Cargar perfil».
      pedirCargarPerfil(actual);
      return;
    }
    if (id === 'limpiar') {
      const hayAjustes = motor.revision.estados.some(ajusteEncendido);
      if (!hayAjustes) return;
      ask({
        title: 'Limpiar todos los argumentos',
        message:
          'Se quitarán todos los ajustes de Thoriapp. Los argumentos propios del juego que no gestiona la app se conservan.',
        confirmLabel: 'Limpiar',
        tone: 'danger',
        onConfirm: () => {
          void motor.limpiarAjustes();
          setToast('Ajustes limpiados');
        },
      });
    }
  };


  const copyCmd = async () => {
    if (blockedByAnticheat) {
      setToast('Comando no generado: anti-cheat denegado');
      return;
    }
    try {
      await navigator.clipboard.writeText(launchLine());
      setCopied(true);
      setToast('Comando copiado: ' + launchLine());
      setTimeout(() => setCopied(false), 2000);
    } catch (e) { console.error(e); }
  };

  /**
   * Copia las opciones de lanzamiento de un reporte de Proton Pulse. Es el texto de
   * otra persona: se copia tal cual y se dice de dónde sale, sin fusionarlo con el
   * comando actual (mezclar dos `%command%` produce un comando que no arranca).
   */
  const copyLaunchOptions = async (options: string) => {
    try {
      await navigator.clipboard.writeText(options);
      setToast('Opciones de otro usuario copiadas: ' + options);
    } catch (e) { console.error(e); }
  };

  const impactColor = (impact: string) => {
    const colors: Record<string, string> = {
      alto: 'text-green-400 bg-green-500/10 border-green-500/30',
      medio: 'text-blue-400 bg-blue-500/10 border-blue-500/30',
      bajo: 'text-gray-400 bg-gray-500/10 border-gray-500/30',
      medicion: 'text-cyan-400 bg-cyan-500/10 border-cyan-500/30',
      dudoso: 'text-orange-400 bg-orange-500/10 border-orange-500/30',
      evitar: 'text-red-400 bg-red-500/10 border-red-500/30'
    };
    return colors[impact] || colors.bajo;
  };

  const evidenceLabel = (evidence: string) => {
    const labels: Record<string, string> = {
      medido: '✓ Medido',
      documentado: '📄 Documentado',
      heuristica: '⚠ Heurística',
      reportado: '📊 Reportado'
    };
    return labels[evidence] || labels.heuristica;
  };

  // [INC-06.B.2.2] Contadores por launcher: `launcherCounts` sale de la derivación común de
  // `useLibrary` (Steam aceptado + externos visibles por lanzador tras dedupe), no se
  // recuenta aquí.

  // [PUB-STEAM.2.C] Selección efectiva de plataforma, calculada **antes** del filtrado real
  // de juegos. Si el filtro guardado apunta a una fuente que dejó de estar soportada (p. ej.
  // pasó a `deshabilitado`), se trata como `all` tanto para filtrar como para presentar.
  // Con una sola fuente soportada (o ninguna) la sección de filtros está oculta: la
  // selección efectiva es `all`. Sin estados ni efectos: valor calculado por render.
  const fuentesSoportadas = derivado.fuentesSoportadas;
  const filtroEfectivo: LauncherFilter =
    fuentesSoportadas.length > 1 &&
    launcherFilter !== 'all' &&
    fuentesSoportadas.includes(launcherFilter as FuenteInstalada)
      ? launcherFilter
      : 'all';

  // NUEVO: Filtrar por launcher
  const filteredLib = library.filter(g => {
    const matchesQuery = matchesSearch(g.name, query);
    const matchesLauncher = filtroEfectivo === 'all' || filtroEfectivo === 'steam';
    return matchesQuery && matchesLauncher;
  });

  const filteredExternalGames = externalGames.filter(g => {
    const matchesQuery = matchesSearch(g.name, query);
    const matchesLauncher = filtroEfectivo === 'all' || g.launcher === filtroEfectivo;
    return matchesQuery && matchesLauncher;
  });

  const combinedLibrary = showExternalGames
    ? [...filteredLib, ...filteredExternalGames]
    : filteredLib;

  // Total real de la biblioteca (sin filtrar), para el contador de arriba.
  const libraryTotal = showExternalGames ? library.length + externalGames.length : library.length;

  /**
   * Payload del perfil tal como está ahora.
   *
   * El comando es **el que confirmó el motor**, literal: es lo único que garantiza que el
   * perfil diga lo mismo que la caja del comando. Reconstruirlo desde `enabled` perdería
   * los argumentos que Thoriapp no conoce y podría reordenar el resto.
   */
  /**
   * Identidad acreditada del juego abierto, **construida por Rust**.
   *
   * El frontend no la compone: si el juego trae `juego_id`/`identidad` de Rust se usan tal
   * cual, y si es de Steam la identidad es su AppID real. Un juego sin identidad
   * (`sin_identidad`) no puede guardar perfiles: se avisa, no se inventa una.
   */
  /**
   * Clave de identidad de un juego de la biblioteca, tal como la calcula Rust.
   *
   * Es la misma que la de sus perfiles (`juego_id`), así que sirve para emparejar juego y
   * perfil sin comparar AppIDs. Devuelve `null` cuando el juego **no tiene identidad
   * acreditada**; `null` **nunca** se considera igual a `null`, que es justo lo que antes
   * hacía `(g.appid ?? 0) === (otro.appid ?? 0)` con todos los juegos externos.
   */
  const payloadPerfil = (nombre: string, notas: string | null) => ({
    name: nombre,
    appid: current!.appid,
    gameName: current!.name,
    juego: identidadDelJuego(current!),
    // Array plano y completo del tamaño de params: cualquier hueco se serializaría como
    // `null` y Rust rechazaría el perfil.
    enabledParams: rules ? rules.params.map((_, i) => enabled[i] === true) : [],
    selectedCommunityRecs: Array.from(selectedCommunityRecs),
    selectedEngineRecs: Array.from(selectedEngineRecs),
    forceProton,
    manualCommand: manualCommand || null,
    useManualCommand,
    notes: notas,
    command: motor.revision.comando,
  });

  /** Marca el estado actual como «lo guardado». */
  const fijarComoGuardado = (instantanea: ReturnType<typeof snapshotOf> = instantaneaActual) =>
    setSavedSnapshot(instantanea);

  /**
   * Actualiza el perfil cargado sin cambiar su identidad.
   *
   * Conserva `id` y `created_at` (los pone Rust); solo cambia lo que se ha editado. Si no
   * hay perfil cargado no hace nada y lo dice: crear un perfil es otra acción, y hacerlo
   * aquí sobrescribiría en silencio, que es justo lo que no debe pasar.
   *
   * ## Qué se guarda y contra qué se compara
   *
   * La instantánea que hace de «lo guardado» se captura **antes** de enviar nada, y es la
   * misma que viaja en el payload. Antes se volvía a leer al terminar, así que una edición
   * hecha mientras el guardado estaba en vuelo quedaba marcada como guardada sin haberlo
   * estado nunca. Esa captura es la que se fija como `guardada` al confirmar.
   *
   * ## Concurrencia
   *
   * El bloqueo vive aquí y no en cada llamante: es la única forma de que «un guardado a la
   * vez» valga también para las rutas que aún no lo tienen. Los llamantes que ya lo
   * tomaban fuera siguen funcionando, porque la comprobación es la misma.
   *
   * ## Respuestas obsoletas
   *
   * Se anota la instancia de ficha y el perfil al empezar. Si al volver ya no son los
   * vigentes —cerrar, abrir otro juego, reabrir el mismo, cambiar o eliminar el perfil—,
   * la respuesta se descarta: no toca `savedSnapshot` ni la referencia, porque describen
   * una ficha que ya no está en pantalla.
   *
   * ## Resultado
   *
   * No devuelve un booleano: «se persistió» y «puedes continuar con la intención que
   * tenías» son cosas distintas. Un guardado que se persistió pero cuya ficha ya no está
   * en pantalla es un éxito de escritura y a la vez un **no** para navegar: continuar
   * cerraría un juego que el usuario abrió después. Confundirlos hacía justo eso.
   */
  const guardarEnPerfilCargado = async (): Promise<ResultadoPersistencia> => {
    const motivo = motivoNoGuardable();
    if (motivo) {
      setToast(motivo);
      return 'fallido';
    }
    if (!perfilCargado) {
      setToast('No hay un perfil cargado: usa «Guardar perfil» para crear uno nuevo');
      return 'fallido';
    }
    const original = profiles.find((p) => p.id === perfilCargado.id);
    if (!original) {
      setToast('El perfil cargado ya no existe; guárdalo como uno nuevo');
      return 'fallido';
    }

    // Lo que se envía y lo que quedará como referencia son lo **mismo**: si se calcularan
    // por separado, una edición entre medias los haría discrepar y se creería guardado algo
    // que nunca se escribió.
    const instantaneaEnviada = instantaneaActual;
    const contextoAlGuardar: ContextoDeOperacion = {
      instancia: instanciaDeFicha,
      perfilId: perfilCargado.id,
      tokenPerfil: tokenDePerfil.current,
    };

    // La adquisición y la liberación viven **aquí**, no en los llamantes. Antes los
    // llamantes lo tomaban y esta función lo comprobaba al entrar: se rechazaba a sí misma
    // y `updateProfileInStore` no llegaba a llamarse en ninguna de las tres rutas.
    const resultadoEscritura = await ejecutarEscritura({
      cerrojo: cerrojo.current,
      contextoAlEmpezar: contextoAlGuardar,
      // Se consulta **al terminar**, no se captura al empezar: es el punto de F03.
      contextoVigente: () => vigenteRef.current,
      // Se consulta la instantánea **vigente** al terminar (no la capturada al empezar) y se
      // exige que el motor no tenga nada pendiente de confirmar.
      instantaneaSinCambios: () =>
        !motorPendienteRef.current &&
        !hayCambiosRespectoA(instantaneaVigenteRef.current, {
          inicial: instantaneaEnviada,
          guardada: instantaneaEnviada,
        }),
      persistir: async () => {
        setGuardando(true);
        try {
          // La identidad va en el payload: Rust comprueba con ella que el perfil pertenece al
          // juego abierto antes de tocarlo, así que actualizar sobre el perfil de otro juego se
          // rechaza en el origen y no por un filtro de la interfaz.
          return await updateProfileInStore(
          original.id,
          {
            juego: identidadDelJuego(current!),
            name: original.name,
            enabledParams: instantaneaEnviada.enabledParams,
            selectedCommunityRecs: instantaneaEnviada.selectedCommunityRecs,
            selectedEngineRecs: instantaneaEnviada.selectedEngineRecs,
            forceProton: instantaneaEnviada.forceProton,
            manualCommand: instantaneaEnviada.manualCommand || null,
            useManualCommand: instantaneaEnviada.useManualCommand,
            notes: original.notes ?? null,
            command: instantaneaEnviada.comando ?? '',
          },
            original.name
          );
        } finally {
          setGuardando(false);
        }
      },
      // Solo se fija la instantánea **enviada**, no la actual: lo editado después no se ha
      // guardado. Se aplica únicamente cuando la escritura ocurrió y la ficha es la vigente.
      alPersistir: () => fijarComoGuardado(instantaneaEnviada),
    });

    // División explícita de las tres preguntas:
    //  - `rechazado`: ya había otra escritura en curso; no se persistió nada.
    //  - `fallido`: no hay confirmación de escritura. Puede ser que no llegara a producirse
    //    (validación previa, error de Rust conocido) **o** que no se haya podido confirmar
    //    (respuesta IPC irreconocible, excepción del puente): en ese segundo caso lo escrito
    //    puede existir. Por eso no se afirma «no se escribió» ni se reintenta ni se navega.
    //  - `obsoleto`: se escribió, pero la ficha o el perfil ya son otros; no se toca nada.
    //  - `desactualizado`: se escribió, pero hay ediciones posteriores sin guardar.
    //  - `guardado`: se escribió y el editor sigue mostrando justo eso.
    return resultadoEscritura;
  };

  /**
   * [INC-01.C.6] «Guardar y continuar» con perfil cargado: actualiza protegiendo la salida
   * mientras la escritura está en vuelo y solo ejecuta `continuar` con `guardado`.
   *
   * Reutiliza `guardarEnPerfilCargado()` sin duplicar la persistencia ni tocar el cerrojo.
   * La protección (`guardadoConContinuacion`) se adquiere antes de empezar y se libera en
   * `finally`: antes de ejecutar el destino autorizado, y también ante fallo, excepción,
   * obsolescencia o desactualización. La adquisición tiene guarda: si ya hay una protección
   * activa, esta invocación retorna sin adquirir ni liberar la de la otra.
   *
   * Un guardado normal (sin continuación) no pasa por aquí y conserva su comportamiento.
   */
  const actualizarYContinuar = async (continuar: () => void): Promise<void> => {
    // Ya hay una continuación en vuelo: no se adquiere otra protección ni se navega. La
    // guarda retorna antes del `try/finally`, así que esta invocación no libera la ajena.
    if (guardadoConContinuacion.current) return;
    // Se marca la protección antes de cualquier espera; la escritura no empieza hasta aquí.
    guardadoConContinuacion.current = true;
    let resultado: ResultadoPersistencia;
    try {
      resultado = await guardarEnPerfilCargado();
    } catch (e) {
      const detalle = e instanceof Error ? e.message : String(e);
      setToast(`No se pudo guardar el perfil: ${detalle}`);
      return;
    } finally {
      // Se libera aquí: el destino solo se ejecuta con la protección ya suelta y el resto
      // de resultados (fallo, excepción, `obsoleto`, `desactualizado`) la sueltan igual.
      guardadoConContinuacion.current = false;
    }
    // Solo se navega con `guardado`. `obsoleto` se escribió en otra ficha y `desactualizado`
    // dejó ediciones posteriores sin guardar: en ambos casos continuar descartaría algo que
    // el usuario no ha decidido perder.
    if (resultado === 'guardado') continuar();
  };

  /**
   * Cerrojo único de escritura de perfiles, compartido por crear y actualizar.
   *
   * Es un objeto con estado, no un `ref` suelto: así la adquisición y la liberación son
   * las mismas para todas las operaciones y no hay dos cerrojos que puedan discrepar.
   * Sustituye al antiguo `guardadoEnCurso`, que duplicaba esa responsabilidad.
   */
  const cerrojo = useRef(new CerrojoDeGuardado());
  /** Hay un guardado de verdad en marcha: el diálogo bloquea sus botones. */
  const [guardando, setGuardando] = useState(false);
  /**
   * Error del último intento, para pintarlo **dentro** del diálogo.
   *
   * El fallo se avisaba solo con `setToast`, que sale por debajo del fondo desenfocado del
   * diálogo: el usuario veía que no pasaba nada y podía repetir el guardado. El diálogo se
   * queda abierto con los campos intactos y aquí queda dicho por qué.
   */
  const [errorDelGuardado, setErrorDelGuardado] = useState<string | null>(null);

  /**
   * Guarda desde el modal de «Guardar perfil».
   *
   * Con un perfil cargado y su mismo nombre se **actualiza**; en cualquier otro caso se crea
   * uno nuevo. Nunca sobrescribe un perfil distinto sin que el usuario lo haya pedido: el
   * único que se actualiza es el que está cargado.
   *
   * Orden deliberado: primero se confirma el guardado, **después** se cierra el diálogo, se
   * recarga la colección y solo entonces se anuncia el éxito. Cerrar depende de que Rust
   * confirme; si falla el guardado, el diálogo se queda abierto con los campos intactos para
   * poder reintentar. Un fallo posterior de recarga **no** es un fallo de guardado: lo
   * guardado se conserva y se dice, sin incitar a repetirlo.
   *
   * ## Resultado (INC-01.B)
   *
   * Devuelve el resultado de la **creación**, con los mismos cinco valores que la
   * actualización (`ResultadoPersistencia`), en lugar de `void`: quien encadena una
   * continuación (el diálogo de cambios pendientes) necesita saber si se persistió y si la
   * configuración sigue siendo la enviada para no cerrar la ficha con ediciones a medias.
   *
   * - `guardado`: se persistió, la ficha sigue siendo la misma y nada cambió después. Solo
   *   este resultado autoriza a continuar.
   * - `desactualizado`: se persistió, pero hay ediciones posteriores sin guardar. El perfil
   *   nuevo queda cargado (lo escrito existe), el modal **sigue abierto** y reintentable,
   *   pero **no** se navega.
   * - `obsoleto`: se persistió, pero la ficha o el perfil ya son otros. No se toca nada de
   *   la ficha actual ni se navega.
   * - `rechazado`: ya había otra escritura en curso; no se persistió nada.
   * - `fallido`: no hay confirmación de escritura. Puede ser que no llegara a producirse o
   *   que no se haya podido confirmar (respuesta IPC irreconocible o excepción del puente),
   *   así que **no** se afirma que no exista: el modal se queda abierto para reintentar y no
   *   se navega.
   */
  const saveProfile = async (): Promise<ResultadoPersistencia> => {
    if (!current || !newProfileName.trim()) return 'fallido';
    const motivo = motivoNoGuardable();
    if (motivo) {
      setToast(motivo);
      return 'fallido';
    }
    if (identidadDelJuego(current).tipo === 'sin_identidad') {
      setToast(
        'Este juego no tiene una identidad acreditada, así que no se puede guardar un ' +
          'perfil suyo: no habría forma de saber a qué juego pertenece.'
      );
      return 'fallido';
    }

    const nombreGuardado = newProfileName;
    const payload = payloadPerfil(nombreGuardado, newProfileNotes || null);
    // La ficha a la que pertenece este perfil se anota al empezar. Si al volver la ficha es
    // otra, la respuesta no puede asignar el perfil recién creado a la que está en pantalla.
    const contextoAlCrear: ContextoDeOperacion = {
      instancia: instanciaDeFicha,
      perfilId: perfilCargado?.id ?? null,
      tokenPerfil: tokenDePerfil.current,
    };

    // [INC-01.C.6] La intención concreta que este intento va a servir, capturada **antes**
    // de cualquier espera: es la que se consulta y la única que este intento puede consumir
    // o descartar. No se lee `intencionDeNavegacion.current` al volver: en ese momento
    // podría ser otra y la respuesta vieja acabaría sirviendo (o tirando) a la de otro
    // intento. Un guardado normal sin intención no puede adquirir una durante su ejecución.
    const intencion = intencionDeNavegacion.current;

    // La instantánea que viaja en el payload, capturada **antes** de persistir: es lo que
    // se comprobará al volver, no lo que haya entonces en el editor.
    const instantaneaEnviada = instantaneaActual;
    const mismoPayload = (enviada: typeof instantaneaEnviada) =>
      !hayCambiosRespectoA(enviada, {
        inicial: instantaneaEnviada,
        guardada: instantaneaEnviada,
      });

    setErrorDelGuardado(null);
    // Se reutiliza la **misma** operación compartida que la actualización: mismo cerrojo,
    // misma consulta de vigencia, mismos cinco resultados. Sin decisiones duplicadas.
    let resultado: Awaited<ReturnType<typeof saveProfileInStore>> | undefined;
    const resultadoEscritura = await ejecutarEscritura({
      cerrojo: cerrojo.current,
      contextoAlEmpezar: contextoAlCrear,
      contextoVigente: () => vigenteRef.current,
      // Una creación no fija referencia guardada, pero sí exige que la configuración siga
      // siendo la que se envió y que el motor no tenga ajustes sin confirmar.
      // Se consulta la instantánea **vigente** al terminar, no la capturada al empezar: el
      // cierre léxico sobre `instantaneaActual` describía el render que lanzó la operación,
      // así que una edición posterior no invalidaba la respuesta (D02). Es la misma
      // comprobación que usa la actualización.
      instantaneaSinCambios: () =>
        !motorPendienteRef.current && mismoPayload(instantaneaVigenteRef.current),
      persistir: async () => {
        setGuardando(true);
        // [INC-01.C.3 · H06] Solo se bloquea la salida si este guardado es el de una
        // continuación: es el único flujo en el que una navegación a mitad dejaría la
        // intención colgada y la respuesta llegando a otra ficha.
        guardadoConContinuacion.current = intencionSigueVigente(intencion, contextoAlCrear);
        try {
          resultado = await saveProfileInStore(payload, nombreGuardado);
          return resultado;
        } finally {
          setGuardando(false);
          guardadoConContinuacion.current = false;
        }
      },
      alPersistir: () => {},
    });

    if (resultadoEscritura === 'rechazado') {
      // Ya había otra escritura en curso: no se ha creado nada y no se toca el diálogo.
      setToast('Hay otro guardado en curso; inténtalo de nuevo en un momento');
      // [INC-01.B] La intención pendiente se conserva: este intento no llegó a escribir y
      // el usuario puede reintentar desde el mismo diálogo, que sigue abierto.
      return 'rechazado';
    }

    // El fallo se informa **antes** que la vigencia: sin confirmación de escritura no se
    // puede anunciar éxito aunque la ficha haya cambiado de por medio. `persistir` devuelve
    // un objeto (no `null`) también al fallar, así que el fallo se mira en su campo.
    // Tras `ejecutarEscritura`, `resultado` solo puede faltar si `persistir` no llegó a
    // ejecutarse, cosa que ya se ha descartado con `rechazado`.
    //
    // `guardado: null` (useProfiles.save no reconoce el perfil devuelto) es **fallido**: no
    // hay perfil confirmado que adoptar, y contarlo como éxito marcaría como guardado algo
    // de lo que no consta seguridad. Ojo: el perfil **puede** haberse escrito igualmente; por
    // eso no se afirma lo contrario ni se navega. Se resuelve aquí, en el consumidor de
    // creación, sin tocar el mecanismo compartido.
    const creado = resultado;
    if (!creado || !creado.guardado) {
      // [INC-01.B] Un fallo **no** descarta la continuación: el diálogo sigue abierto con
      // los campos intactos para reintentar, y la intención cubre justo eso. Solo se
      // consumirá con un `guardado` vigente; si el usuario cancela o cierra la ficha, los
      // demás caminos la descartan.
      const detalle = creado?.error ?? 'error desconocido';
      // El modal solo se toca si esta operación sigue siendo la de la ficha en pantalla: una
      // respuesta vieja no puede pintar su error ni limpiar un modal de otra operación.
      if (operacionSigueVigente(contextoAlCrear)) {
        setErrorDelGuardado(detalle);
        setToast(`Error al guardar perfil: ${detalle}`);
      } else {
        setToast(`Error al guardar perfil: ${detalle}`);
      }
      return 'fallido';
    }

    // Se persistió, pero la ficha ya no es la de la operación: no se adopta como perfil
    // cargado de otra ficha, no se marca nada como guardado ahí y no se cierra su modal.
    if (!operacionSigueVigente(contextoAlCrear)) {
      // La intención de **esta** operación ya no podrá consumirse (su contexto no es el
      // vigente). Solo se descarta si sigue siendo la suya: una intención posterior de otra
      // ficha no la puede tirar una respuesta vieja.
      descartarIntencionSiEs(intencion);
      setToast(
        `Perfil "${nombreGuardado}" creado, pero la ficha abierta ya no es la misma: ` +
          'ábrelo desde sus perfiles para cargarlo.'
      );
      return 'obsoleto';
    }

    // Se usa el perfil **exacto** que devolvió Rust, con su id definitivo. Antes se
    // recargaba la lista y se buscaba «mismo appid y mismo nombre», lo que confundía dos
    // perfiles homónimos y no distinguía dos juegos externos (ambos con appid 0).
    //
    // Guardar con otro nombre deja de ser el perfil cargado: el que está en el editor ahora
    // es el nuevo. Así «Restaurar perfil cargado» apunta a lo que se ve.
    setPerfilCargado({ id: creado.guardado.id, nombre: creado.guardado.name });

    // [INC-01.B] Se fija la instantánea **enviada**, no la vigente: lo editado mientras el
    // guardado estaba en vuelo no viajó en el payload y no puede quedar marcado como
    // guardado. Con la vigente, una edición posterior se habría creído persistida; con la
    // enviada, el editor la sigue viendo como cambio pendiente y no se navega con ella a
    // medias.
    fijarComoGuardado(instantaneaEnviada);

    // El éxito se anuncia **después** de cerrar. Antes se emitía desde el hook, antes de
    // recargar: la notificación salía por debajo del fondo desenfocado del diálogo.
    const avisoDeExito = creado.recargaFallida
      ? `Perfil "${nombreGuardado}" guardado, pero la lista no se pudo actualizar. ` +
          'Vuelve a abrir la pestaña de perfiles para verlo; no hace falta guardarlo otra vez.'
      : `Perfil "${nombreGuardado}" guardado`;

    // [INC-01.B] Solo se cierra el diálogo y se limpian sus campos cuando la escritura
    // ocurrió **y** la configuración es la enviada. Un `desactualizado` dejó ediciones
    // posteriores sin guardar: lo que hay en pantalla ya no es lo que se guardó, así que el
    // diálogo sigue abierto y reintentable —el perfil nuevo ya se adoptó arriba— y no se
    // navega. Antes se cerraba y se limpiaba también en `desactualizado`, de modo que el
    // usuario perdía la edición posterior sin que se la hubiera guardado.
    if (resultadoEscritura !== 'guardado') {
      // Solo se descarta **esta** intención; la respuesta no es dueña de otra posterior.
      descartarIntencionSiEs(intencion);
      setToast(avisoDeExito);
      return 'desactualizado';
    }

    setShowSaveProfileModal(false);
    setNewProfileName('');
    setNewProfileNotes('');
    setErrorDelGuardado(null);
    setToast(avisoDeExito);

    // Resultado vigente comprobado más arriba: la escritura ocurrió, la ficha y el perfil
    // siguen siendo los de la operación y nada cambió después. Es lo único que autoriza a
    // continuar con la intención **capturada al empezar**, que se consume una sola vez y
    // solo si sigue siendo la vigente y su contexto sigue siendo el actual.
    if (intencionSigueVigente(intencion, contextoAlCrear)) {
      descartarIntencionSiEs(intencion);
      intencion!.continuar();
    } else if (intencion !== null) {
      // La intención es de este intento pero ya no está viva o su contexto no describe la
      // ficha: no se ejecuta y no se deja viva. Solo se descarta la suya.
      descartarIntencionSiEs(intencion);
    }
    return 'guardado';
  };

  /**
   * Comando copiable de cada juego de la biblioteca, tomado de sus perfiles
   * guardados: permite copiar desde la tarjeta sin abrir la vista.
   */
  /**
   * Comando rápido por juego, indexado por su clave de identidad (la de Rust).
   *
   * Antes se indexaba por AppID, así que todos los juegos externos compartían la entrada 0
   * y la tarjeta de uno copiaba el comando del perfil de otro.
   */
  const quickCommands = useMemo(() => {
    // Las claves van **por posición**, igual que `derivado`: con ids repetidos un índice
    // por id mezclaba el comando de un perfil con el del gemelo.
    const clavesPorPerfil = derivadoDePerfiles.map((d) => d.juego_id);

    const map: Record<string, string> = {};
    for (const clave of clavesPorPerfil) {
      if (!clave || map[clave]) continue;
      const command = quickCommandFor(clave, profiles, profileCommands, clavesPorPerfil);
      if (command) map[clave] = command;
    }
    return map;
  }, [profiles, profileCommands, derivadoDePerfiles]);

  /**
   * Posición del perfil en la colección, **por identidad del registro**.
   *
   * No se busca por `id`: dos perfiles históricos pueden compartirlo y entonces se leería el
   * comando del gemelo. Se compara por referencia al objeto recibido y, si no está (Rust
   * devolvió una copia), por coincidencia exacta de los campos que identifican el registro.
   */
  /**
   * Carátula por clave de juego, tomada **solo** de la biblioteca ya cargada.
   *
   * No hay consulta nueva ni se inventa una URL: si la biblioteca no tiene ese juego, la
   * clave no aparece y la ficha del perfil pinta un hueco neutro. Se empareja por la clave
   * que calcula Rust (`juego_id`), que es la misma que llevan los perfiles; en Steam, por el
   * AppID, que es su identidad.
   */
  const caratulasDePerfiles = useMemo(() => {
    const mapa: Record<string, string | null> = {};
    for (const g of [...library, ...externalGames]) {
      const clave = g.juego_id ?? (g.appid ? `steam:${g.appid}` : null);
      if (!clave) continue;
      const url = coverUrl(g.appid);
      if (url) mapa[clave] = url;
    }
    return mapa;
  }, [library, externalGames]);

  const posicionDePerfil = (perfil: Profile): number => {
    const directa = profiles.indexOf(perfil);
    if (directa >= 0) return directa;
    return profiles.findIndex(
      (p) =>
        p.id === perfil.id &&
        p.name === perfil.name &&
        p.created_at === perfil.created_at &&
        p.updated_at === perfil.updated_at
    );
  };

  /**
   * [6.5.E.1 / INC-06.B.2.2] Entra en la biblioteca histórica y pide el inventario.
   *
   * Único punto de lanzamiento: la navegación es inmediata; la petición la admite y coordina
   * `despachar('historicos')` (exclusión con el reescaneo instalado, como mucho una
   * intención pendiente, una sola petición en vuelo). Si ya hay una petición histórica en
   * vuelo, no se duplica; si hay un reescaneo instalado en vuelo, queda pendiente y se
   * lanzará al liberarse.
   */
  const pedirJuegosHistoricos = () => {
    historicoComparacionesCambiadas.current = false;
    setComparacionesSinFicha(null);
    setHistoricoVisible(true);
    historicoVisibleRef.current = true;
    // [INC-06.B.2.2] La vista muestra carga mientras la consulta está admitida, aunque
    // todavía espere turno detrás de un reescaneo instalado en vuelo.
    setHistoricos({ estado: 'cargando' });
    despacharRef.current('historicos');
  };

  /**
   * [6.5.E.1.r2 / INC-06.B.2.2] Invalida el inventario histórico: deja de ser un resultado
   * usable y su petición en vuelo, si la hay, se descarta al llegar (se incrementa la
   * generación y se deja terminar). Si había una intención histórica pendiente, se olvida.
   * **No** toca la biblioteca instalada ni su generación.
   */
  const invalidarInventarioHistorico = () => {
    // Invalida la consulta en vuelo (si la hay) sin tocar el cerrojo: se dejará terminar y
    // su respuesta o error se descartarán al llegar.
    generacionHistoricoVigente.current = 0;
    if (historicos.estado !== 'inactivo') setHistoricos({ estado: 'inactivo' });
  };
  invalidarInventarioHistoricoRef.current = invalidarInventarioHistorico;

  /**
   * [6.5.E.1.r1 / A05] Vuelve de la biblioteca histórica a la instalada.
   *
   * No borra los resultados ya cargados: al reentrar se muestran sin repetir el escaneo, y
   * el buscador y el orden se conservan porque viven en `historicosContexto`. Lo que sí se
   * cierra es el juego abierto, para no volver a una vista que ya no se está mirando.
   */
  const volverAInstalados = () => {
    aperturaHistorica.current += 1;
    setHistoricoAbierto(null);
    setComparacionesSinFicha(null);
    posicionSinFicha.current = null;
    setHistoricoVisible(false);
    historicoVisibleRef.current = false;
    // [INC-06.B.2.2] Salir de la vista histórica invalida la petición en vuelo (su respuesta
    // se descartará) y **cancela** una histórica pendiente que aún no haya arrancado.
    generacionHistoricoVigente.current = 0;
    if (intencionPendiente.current === 'historicos') intencionPendiente.current = null;
    // [6.5.E.1.r2] Volver a la rejilla instalada puede cambiar el conjunto instalado (el
    // usuario pudo instalar o desinstalar algo mientras estaba aquí), así que el inventario
    // histórico deja de valer. La petición en vuelo, si la hay, se deja terminar y se descarta.
    invalidarInventarioHistorico();
  };

  // [UX-08] Cerrar la ficha instalada recupera la histórica, si sigue activa.
  // Si cambiaron comparaciones mientras estaba cubierta, volver a la lista con
  // un inventario vigente, sin reutilizar IDs de una consulta anterior.
  const cerrarFichaYVolverALaBiblioteca = () => {
    cerrarFicha();
    if (!historicoVisibleRef.current || !historicoComparacionesCambiadas.current) return;
    aperturaHistorica.current += 1;
    setHistoricoAbierto(null);
    posicionSinFicha.current = null;
    pedirJuegosHistoricos();
  };

  /**
   * [6.5.E.1.r1 / A05] Vuelve de las pruebas de un juego histórico a la **lista** histórica.
   *
   * No es lo mismo que «Volver a instalados»: aquí se sigue dentro de la biblioteca
   * histórica y hay que conservar su búsqueda y su orden, que viven en `historicosContexto`.
   * Solo se cierra el juego abierto, invalidando su respuesta si siguiera en vuelo.
   */
  const volverALaListaHistorica = () => {
    aperturaHistorica.current += 1;
    setHistoricoAbierto(null);
    if (historicoComparacionesCambiadas.current) pedirJuegosHistoricos();
  };

  /**
   * [6.5.E.1] Abre las pruebas de un juego histórico.
   *
   * Los ids que pintó Rust se cruzan aquí con una lectura del historial completo, igual
   * que `PruebasJuego` cruza los de comparaciones: no se reconstruye la pertenencia. Si la
   * lectura falla se abre igualmente la vista con el error, para no dejar el clic sin
   * respuesta.
   */
  const abrirPruebasHistoricas = async (juego: JuegoConDatos) => {
    // [A03] Cada apertura tiene su número. Es lo que distingue «esta apertura» de «el mismo
    // juego abierto antes», que `juego.clave` no puede distinguir.
    const apertura = ++aperturaHistorica.current;
    setHistoricoAbierto({
      juego,
      apertura,
      pruebas: [],
      faltan: 0,
      duplicados: [],
      cargando: juego.idsDePruebas.length > 0,
      error: null,
      detalle: null,
    });
    // Una comparación puede sobrevivir a todas sus grabaciones del historial.
    if (juego.idsDePruebas.length === 0) return;
    try {
      // [A04] Se leen **por los ids exactos** que publicó Rust, sin recortar: el lector
      // habitual aplica `trim_history` y, en archivos legados, no devolvería grabaciones
      // que el inventario sí cuenta.
      const historial = await api.loadBenchmarksHistoricos(juego.idsDePruebas);
      const { pruebas, faltan, duplicados } = proyectarPruebas(
        juego.idsDePruebas,
        historial
      );
      setHistoricoAbierto((prev) =>
        prev && prev.apertura === apertura
          ? { ...prev, pruebas, faltan, duplicados, cargando: false }
          : prev
      );
    } catch (e) {
      const mensaje = e instanceof Error ? e.message : String(e);
      setHistoricoAbierto((prev) =>
        prev && prev.apertura === apertura
          ? { ...prev, cargando: false, error: mensaje }
          : prev
      );
    }
  };

  const copyQuickCommand = async (command: string) => {
    try {
      await navigator.clipboard.writeText(command);
      setToast('Comando copiado: ' + command);
    } catch (e) {
      console.error(e);
      setToast('No se pudo copiar el comando');
    }
  };

  /**
   * Instantánea de un perfil guardado, en el mismo formato que la actual.
   *
   * El comando se compara **también**: dos configuraciones pueden tener los mismos toggles y
   * comandos distintos (argumentos que Thoriapp no conoce), y en ese caso hay cambios.
   * Comparar solo los toggles daba «guardado» a un comando distinto.
   *
   * El comando es un argumento **obligatorio** y no `p.command`: los perfiles antiguos no
   * guardan el comando literal y son válidos, así que `p.command` puede ser `null` aunque el
   * perfil sí se haya cargado. Comparar contra ese `null` hacía que la ficha naciera «con
   * cambios» y pidiera confirmación para salir sin haber tocado nada. Lo que hay que recordar
   * es el comando que el motor confirmó al cargar, que es el que de verdad quedó aplicado.
   */
  const instantaneaDePerfil = (p: Profile, comandoConfirmado: string) =>
    snapshotOf({
      enabled: p.enabled_params ?? [],
      selectedCommunityRecs: new Set(p.selected_community_recs ?? []),
      selectedEngineRecs: new Set(p.selected_engine_recs ?? []),
      forceProton: p.force_proton,
      manualCommand: p.manual_command ?? '',
      useManualCommand: p.use_manual_command,
      comando: comandoConfirmado,
    });



  /**
   * Carga un perfil en el juego abierto.
   *
   * Es la operación de restauración: la misma que usa «Restaurar perfil cargado» y la que
   * usará el menú de restablecimiento, para no tener tres rutas que puedan divergir.
   *
   * Orden que importa:
   * 1. el perfil tiene que ser de **este** juego;
   * 2. se pide al motor que analice su comando (`motor.cargarPerfil`) y se espera;
   * 3. **solo si el motor confirmó** se actualizan identidad, `savedSnapshot` y Proton.
   *
   * Si el motor falla no se toca nada: ni comando, ni toggles, ni el perfil cargado
   * anterior, ni la instantánea. Es lo que hace la carga atómica desde fuera.
   */
  const cargarPerfilEnJuego = async (perfil: Profile) => {
    if (!current) return false;

    // Rust es quien decide si este perfil se puede cargar en este juego: comprueba el id
    // (incluido que no esté repetido), la identidad del perfil, la del juego destino y que
    // ambas coincidan. Antes se comparaba `perfil.appid === current.appid`, que dejaba pasar
    // cualquier perfil de otro juego externo porque todos compartían el appid 0.
    let validado: PerfilParaUi;
    try {
      validado = await api.validarCargaDePerfil(perfil.id, identidadDelJuego(current));
    } catch (e) {
      // Un rechazo **no** toca el perfil cargado ni la configuración de ajustes: se avisa y
      // se deja todo como estaba.
      const detalle = typeof e === 'string' ? e : e instanceof Error ? e.message : String(e);
      setToast(detalle);
      return false;
    }
    // A partir de aquí se usa el perfil que Rust confirmó, no el que se pasó.
    const perfilValidado = validado.perfil;

    // El comando del perfil: el literal si lo guardó, o el reconstruido por
    // `useProfiles` para los perfiles antiguos. No se reconstruye aquí: habría una segunda
    // forma de generar el mismo comando y ambas podrían discrepar.
    //
    // El comando reconstruido se busca por **posición**, no por id: con ids repetidos el
    // índice por id devolvía el comando del gemelo y se aplicaba el perfil equivocado.
    const posicion = posicionDePerfil(perfilValidado);
    const reconstruido = posicion >= 0 ? profileCommands[posicion] : undefined;
    const comando = (perfilValidado.command ?? reconstruido ?? '').trim();
    if (!comando) {
      setToast('Este perfil no tiene un comando que se pueda aplicar');
      return false;
    }

    // Un perfil sin comando guardado se reconstruye desde sus ajustes: se dice, porque el
    // texto resultante no es necesariamente el que se guardó (el orden puede cambiar).
    if (!perfilValidado.command) {
      setToast(
        `Perfil antiguo: el comando de «${perfilValidado.name}» se reconstruye desde sus ajustes`
      );
    }

    const confirmado = await motor.cargarPerfil(comando);
    if (confirmado === null) {
      // `motor.fallo` ya está puesto: el aviso de error lo pinta la barrera del motor.
      setToast('No se pudo cargar el perfil; la configuración anterior sigue igual');
      return false;
    }

    // El modo Proton se restaura como cualquier otro campo del perfil.
    setForceProton(perfilValidado.force_proton);
    setPerfilCargado({ id: perfilValidado.id, nombre: perfilValidado.name });
    // La instantánea de referencia pasa a ser la del perfil: cargarlo no es un cambio sin
    // guardar, es volver a lo guardado.
    setSavedSnapshot(instantaneaDePerfil(perfilValidado, confirmado));
    setToast(`Perfil «${perfilValidado.name}» cargado. Steam no se ha modificado.`);
    return true;
  };

  /**
   * Punto único para «cargar este perfil», con la protección de cambios sin guardar.
   *
   * Seleccionar en el desplegable no pasa por aquí: solo pulsar «Cargar» (o una acción
   * equivalente) puede descartar algo, y por eso pregunta.
   */
  const pedirCargarPerfil = (perfil: Profile) => {
    // [INC-01.C.3 · H06] Cargar otro perfil con un guardado en vuelo cambiaría el perfil
    // cargado a mitad de la escritura; se bloquea igual que las salidas de la ficha.
    if (guardadoConContinuacion.current) {
      setToast(BLOQUEO_POR_GUARDADO);
      return;
    }
    const yaEsElMismo = perfilCargado?.id === perfil.id;
    // Misma pregunta que al cambiar de juego: la referencia de la ficha, no solo el perfil
    // guardado. Sin perfil cargado, cargar otro descartaba en silencio el editor.
    const hayCambios = hayCambiosRespectoA(instantaneaActual, referencia) && !yaEsElMismo;
    if (!hayCambios) {
      void cargarPerfilEnJuego(perfil);
      return;
    }
    ask({
      title: `Cargar «${perfil.name}»`,
      message:
        'Tienes cambios sin guardar en la configuración actual. Puedes guardarlos en su ' +
        'perfil antes de cargar este, descartarlos, o cancelar y seguir como estabas. ' +
        'Steam no se modifica en ningún caso.',
      // [INC-01.E.2] Tres acciones explícitas en el orden Descartar · Seguir editando ·
      // Guardar y continuar. Sen`sinCancelar`/`sinConfirmar` no hay ningún botón por
      // defecto que signifique lo mismo que una de ellas.
      confirmLabel: 'Seguir editando',
      variant: 'cambios',
      sinCancelar: true,
      sinConfirmar: true,
      accionesExtra: [
        {
          label: 'Descartar',
          icon: Trash2,
          onSelect: () => {
            // Descartar cierra toda continuación pendiente: se carga sin guardar.
            intencionDeNavegacion.current = null;
            void cargarPerfilEnJuego(perfil);
          },
        },
        {
          label: 'Seguir editando',
          icon: Pencil,
          // La salida segura recibe el foco inicial: un clic o un Intro por inercia no
          // puede descartar trabajo.
          autoFocus: true,
          // [INC-01.E.7] Sin intención propia que limpiar: este diálogo aún no ha
          // registrado ninguna.
          onSelect: () => {},
        },
        {
          label: 'Guardar y continuar',
          icon: Save,
          onSelect: () => {
            if (perfilCargado) {
              // [INC-01.C.6] Con perfil cargado: actualiza protegiendo la salida y solo
              // carga el perfil pedido con resultado `guardado`.
              void actualizarYContinuar(() => void cargarPerfilEnJuego(perfil));
              return;
            }
            // [INC-01.B] Sin perfil cargado: se crea uno nuevo con el diálogo de siempre y
            // la carga queda pendiente hasta que la creación confirme y la configuración
            // siga siendo la enviada. Mismos requisitos y registro que las otras rutas.
            if (
              !registrarIntencionDeNavegacion(() => void cargarPerfilEnJuego(perfil))
            ) {
              return;
            }
            setErrorDelGuardado(null);
            setShowSaveProfileModal(true);
          },
        },
      ],
    });
  };

  /** Resumen de impactos para el encabezado de la vista de juego. */
  const impacts = rules
    ? summarizeImpacts(rules.params, enabled)
    : { count: 0, worst: null, label: 'Sin ajustes activos', tone: 'none' as const };

  const loadProfile = (profile: Profile) => copyProfileCommand(profile);

  /**
   * Retira la referencia al perfil cargado **solo si** el que se borró es ese.
   *
   * Se suelta la identidad (`perfilCargado`) y su instantánea de comparación, porque ya no
   * existe nada guardado con lo que comparar. **No** se tocan los ajustes del editor: el
   * usuario sigue viendo lo que tenía, no se restauran valores por defecto y no se descarta
   * nada sin que él lo decida. Cargar o borrar un perfil nunca modifica Steam.
   *
   * Se retira **solo** `guardada`. `inicial` sigue en pie: la configuración que quedó en el
   * editor no se ha persistido nunca, así que sigue habiendo trabajo vivo que proteger
   * (si no hay nada que la distinga, la comparación cae en `inicial` y sigue funcionando).
   */
  const soltarReferenciaAlPerfil = (idsBorrados: string[]) => {
    if (!perfilCargado) return;
    if (!idsBorrados.includes(perfilCargado.id)) return;
    setPerfilCargado(null);
    // Se retira **solo** lo guardado. `inicial` sigue en pie: la configuración que quedó en
    // el editor no se ha persistido nunca, así que la comparación vuelve a la referencia
    // inicial en vez de desaparecer.
    setSavedSnapshot(null);
  };

  const deleteProfile = async (profileId: string) => {
    const ok = await removeProfile(profileId);
    // Solo si Rust aceptó el borrado: ante rechazo no se toca ninguna referencia.
    if (ok !== null) soltarReferenciaAlPerfil([profileId]);
  };

  /**
   * Borrado colectivo: usa el **conjunto de ids que devuelve Rust**, no el que se pidió.
   *
   * Si se borró el perfil cargado, se retira su referencia conservando los ajustes del
   * editor; si el grupo borrado es otro, la referencia queda intacta.
   */
  const borrarGrupoDePerfiles = async (
    juego: import('./lib/types').IdentidadDeJuego,
    idsConfirmados: string[]
  ) => {
    const resultado = await removeAllOfGame(juego, idsConfirmados);
    if (resultado) soltarReferenciaAlPerfil(resultado.ids_eliminados);
    return resultado;
  };

  // ==================== RENDER ====================
  /**
   * Contexto que la interfaz puede atribuir a una grabación. Se calcula una vez y lo
   * comparten la ventana de pruebas y la recogida automática: si cada una lo dedujera por
   * su cuenta, una de las dos podría acabar atribuyendo a una grabación el perfil de otro
   * juego (lo que C.1.B prohíbe).
   */
  const contextoAtribuible =
    current && !motor.cargando && motor.ajustesPendientes === null
      ? {
          appid: current.appid,
          gameName: current.name,
          perfilId: perfilCargado?.id ?? null,
          perfilNombre: perfilCargado?.nombre ?? null,
          comando: motor.revision.comando,
          modoProton: forceProton,
        }
      : null;

  /**
   * Guardado compartido: lo usan la vista de pruebas y la recogida automática. Es **una**
   * instancia, así que un guardado hecho a mano y uno automático pasan por el mismo flujo y
   * no pueden discrepar sobre duplicados ni sobre a qué juego pertenece la grabación.
   */
  const guardado = useBenchmarksConContexto({
    currentAppid: current?.appid,
    currentGameName: current?.name,
    currentLaunchCommand: launchLine(),
    hayJuegoAbierto: !!current,
    revisionMotor: null,
    cambiosSinGuardar: hasUnsavedChanges,
    contextoDelJuegoAbierto: contextoAtribuible,
    onNotify: setToast,
  });

  /**
   * Recogida automática **global**.
   *
   * Vive aquí y no en `BenchmarksView` para que cambiar de pantalla no la apague: antes el
   * vigilante se desmontaba al navegar y con él se perdían los reintentos y la última
   * grabación. Rust decide si hay que sondear (preferencia, carpeta y referencia), así que
   * el frontend no mantiene una segunda idea sobre qué carpeta está vigente.
   *
   * La preferencia efectiva se pasa como `folder`: es la carpeta **vigilada**, no el CSV
   * que el usuario haya elegido a mano para analizarlo, que no cambia lo que se vigila.
   */
  const recogida = useRecogidaAutomatica({
    folder: carpetaVigilada,
    // Mismo calentamiento que el usuario tiene configurado en la ventana de pruebas, leído
    // con la misma validación: una grabación recogida sola no puede descartar otro tramo.
    // `automatica`: los fallos reintentables no se avisan desde el guardado; el vigilante
    // emite un único aviso definitivo al agotar los intentos (C1). La vía manual conserva
    // sus avisos inmediatos.
    process: (log, setup) =>
      guardado.analyze(log.path, '', leerWarmup(localStorage), setup, 'automatica'),
    onNotify: setToast,
  });
  // [INC-01.E.7] Aislamiento modal: mientras SaveProfileModal está abierto, Sidebar y
  // <main> quedan `inert` (no enfocables ni accionables por teclado o ratón) y el modal,
  // que vive fuera de este contenedor, sigue siendo el único interactivo. El atributo se
  // escribe en el nodo (sin depender del tipado de React 18 para `inert`) y en un layout
  // effect, para que no quede una ventana de interacción entre el render y el atributo.
  // [INC-01.G.8] El mismo aislamiento se aplica mientras hay un ConfirmDialog abierto
  // (`confirmState`), y se conserva en la transición ConfirmDialog → SaveProfileModal:
  // ambos se renderizan fuera de este envoltorio.
  const fondoRef = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const fondo = fondoRef.current;
    if (!fondo) return;
    if (showSaveProfileModal || !!confirmState) fondo.setAttribute('inert', '');
    else fondo.removeAttribute('inert');
  }, [showSaveProfileModal, confirmState]);

  // [UX-08] El borrado global solo se ofrece en gestión de datos de la biblioteca.
  const pedirEliminarTodasLasComparaciones = () => ask({
    title: 'Eliminar todas las comparaciones',
    message: 'Se eliminarán todas las comparaciones guardadas. No se borrarán las grabaciones ni los perfiles. Esta acción no se puede deshacer.',
    confirmLabel: 'Eliminar todas',
    onConfirm: () => { void eliminarTodasLasComparaciones(setToast); },
  });

  const abrirComparacionesSinFicha = (ids: string[] | null) => {
    posicionSinFicha.current = desplazamientoDe(contenidoRef.current);
    setComparacionesSinFicha({ ids });
  };
  const volverDeComparacionesSinFicha = () => {
    setComparacionesSinFicha(null);
    if (historicoComparacionesCambiadas.current) pedirJuegosHistoricos();
  };
  useLayoutEffect(() => {
    // La ficha instalada tiene prioridad: no desplazar ni enfocar desde una vista oculta.
    if (current || sidebarView !== 'library') return;
    if (comparacionesSinFicha) desplazar(contenidoRef.current, 0);
    else if (posicionSinFicha.current !== null && historicoVisible && !historicoAbierto && historicos.estado !== 'cargando') {
      desplazar(contenidoRef.current, posicionSinFicha.current);
      posicionSinFicha.current = null;
      const destino = contenidoRef.current?.querySelector<HTMLElement>('[data-testid="comparaciones-sin-ficha"]')
        ?? contenidoRef.current?.querySelector<HTMLElement>('button');
      destino?.focus({ preventScroll: true });
    }
  }, [current, sidebarView, comparacionesSinFicha, historicoVisible, historicoAbierto, historicos.estado]);

  // [UX-08] Las entradas del sidebar mantienen las guardas de navegación existentes.
  // [D3-F1] Se consulta el ref, no el estado: evita desmontar Pruebas del juego
  // mientras el guardado de una comparación está en vuelo, incluso antes del render.
  const navegarSeccion = (v: SidebarView) => {
    if (bloqueoDeNavegacion.current) { setToast(BLOQUEO_POR_GUARDADO); return; }
    // [6.5.E.1.r1 / A01] Salir de la biblioteca por la barra lateral **invalida** el
    // contexto histórico: al volver se entra en la rejilla instalada, no en una vista
    // que el usuario ya había abandonado. El caché de resultados se conserva (reentrar
    // no escanea), pero la vista abierta y el juego abierto se cierran. Pulsar
    // «Mi biblioteca» estando ya en ella no debe cerrar nada.
    if (v !== 'library') {
      aperturaHistorica.current += 1;
      setHistoricoAbierto(null);
      setComparacionesSinFicha(null);
      posicionSinFicha.current = null;
      setHistoricoVisible(false);
      historicoVisibleRef.current = false;
      // [INC-06.B.2.2] Igual que «Volver a instalados»: se invalida la histórica en
      // vuelo y se cancela una histórica pendiente.
      generacionHistoricoVigente.current = 0;
      if (intencionPendiente.current === 'historicos') intencionPendiente.current = null;
      // [6.5.E.1.r2] Abandonar la biblioteca por la barra lateral invalida también
      // el inventario: al volver se consulta de nuevo, no se resucita la vista
      // abandonada ni su resultado.
      invalidarInventarioHistorico();
      // [INC-06.B.2.2] Si había un reescaneo manual esperando turno, abandonar la
      // biblioteca lo cancela: no se ejecuta un reescaneo que el usuario ya no espera.
      if (intencionPendiente.current === 'manual') intencionPendiente.current = null;
    }
    abandonarFicha(() => {
      // [INC-08] Pulsar «Mi biblioteca» estando ya en la biblioteca no cambia de sección
      // (el estado ya es `library`), así que el bloque de arriba no puede limpiar el
      // contexto histórico: la vista histórica seguiría montada. Se reutiliza «Volver a
      // instalados», que es exactamente la transición que se pide, y se consulta el ref
      // porque el destino puede diferirse (diálogo de cambios pendientes) y el estado
      // capturado en el cierre podría estar obsoleto.
      if (v === 'library' && historicoVisibleRef.current) {
        volverAInstalados();
      }

      setSidebarView(v);
      setSubvistaDeJuego('ficha');
      cerrarFicha();
    });
  };

  return (
    <div className="h-screen flex bg-[var(--bg)] text-[var(--text)] overflow-hidden">
      {/* Contenedor de layout: replica el reparto flex del root (Sidebar `w-64` + main
          `flex-1`) para que el envoltorio no altere dimensiones ni scroll. */}
      <div ref={fondoRef} className="flex flex-1 min-w-0">
      <Sidebar
        sidebarView={sidebarView}
        hasCurrentGame={!!current}
        profilesCount={profiles.length}
        onNavigate={navegarSeccion}
        observador={estadoObservador}
        onCambiarObservador={cambiarObservador}
      />

      {/* MAIN CONTENT */}
      <main className="flex-1 flex flex-col overflow-hidden">
        <Topbar
          query={query}
          suggestions={suggestions}
          showSuggestions={showSug}
          gameCount={libraryTotal}
          matchedCount={combinedLibrary.length}
          scanningLaunchers={scanningInstalado || historicos.estado === 'cargando'}
          hardware={hw}
          onQueryChange={handleQueryChange}
          onFocus={() => suggestions.length > 0 && setShowSug(true)}
          onBlur={() => setTimeout(() => setShowSug(false), 200)}
          // La vista de juego solo se pinta dentro de la biblioteca: si se busca desde
          // pruebas, perfiles o benchmarks hay que volver a ella o el clic no hace nada.
          /*
            [D3-F6] El buscador es la otra salida externa. Antes cambiaba la sección *antes*
            de pedir el juego; si `pedirAbrirJuego` acababa cancelando (cambios sin guardar),
            la vista ya había saltado y el juego abierto seguía siendo el anterior. Ahora se
            pide primero y solo se navega si la apertura sigue adelante.
          */
          // [D3-A1] El llamador no decide nada: protecciones, apertura y destino los resuelve
          // `pedirAbrirJuego`. Antes cada llamador tenía que acordarse de navegar después.
          onPickSuggestion={(g) => pedirAbrirJuego(g)}
        />

        {/* Content */}
        {/* [D3-A2] Este `div` es el propietario efectivo del desplazamiento vertical de las
            vistas integradas: ningún ancestro acota la altura de la vista de pruebas, así
            que el scroll ocurre aquí y no en su cuerpo. */}
        <div
          ref={contenidoRef}
          className={`flex-1 overflow-y-auto${
            // [6.5.F.2] Reserva para el retorno sticky de las comparaciones: al tabular,
            // el navegador puede llevar el foco por debajo de la barra. No es padding de
            // layout y no cambia scrollTop ni las restauraciones explícitas.
            sidebarView === 'library' && subvistaDeJuego === 'pruebas'
              // La cabecera de Pruebas reúne ahora todos los retornos y puede envolver.
              ? ' scroll-pt-56 md:scroll-pt-44 xl:scroll-pt-28'
              : sidebarView === 'library' && !current && (historicoAbierto || comparacionesSinFicha)
                ? ' scroll-pt-14'
                : sidebarView === 'library' && current && !gameLoading && !gameError && rules && info && subvistaDeJuego === 'ficha'
                  // La cabecera compacta puede envolver controles según el ancho y los
                  // cambios sin guardar. Reserva conservadora; también afecta a los
                  // saltos de SectionNav, sin modificar ese componente ni su observer.
                  ? ' scroll-pt-40 md:scroll-pt-28 xl:scroll-pt-16'
                  : ''
          }`}
        >
          <AnimatePresence mode="wait">
            {/* LIBRARY VIEW — [6.5.E.1.r1 / A01] Solo se monta cuando **no** está abierta la
                biblioteca histórica ni sus pruebas: son vistas excluyentes, no secciones
                apiladas. Antes la histórica vivía dentro de esta y las dos rejillas
                convivían. */}
            {sidebarView === 'library' && !current && !historicoVisible && !historicoAbierto && (
              <motion.div key="library" initial={false} animate={{ opacity: 1 }} exit={{ opacity: 0 }} className="p-4 lg:p-6 xl:p-8">
                <LibraryView
                  games={combinedLibrary}
                  counts={launcherCounts}
                  launcherFilter={filtroEfectivo}
                  externalCount={externalGames.length}
                  hiddenDuplicates={hiddenDuplicates}
                  // La vista recibe `games` ya filtrada, así que necesita saber si el vacío
                  // viene de la búsqueda, de la plataforma o de que no hay nada instalado.
                  // `detectedTotal` es lo detectado **sin** aplicar visibilidad de launchers:
                  // con los externos ocultos, `libraryTotal` sería 0 y se diría «no hay
                  // juegos instalados» aunque sí los hubiera.
                  queryActive={query.trim() !== ''}
                  detectedTotal={library.length + externalGames.length}
                  showExternalGames={showExternalGames}
                  scanningLaunchers={scanningInstalado}
                  avisoDeCobertura={derivado.avisoDeCobertura}
                  vacioConfirmado={derivado.vacioConfirmado}
                  fuentesSoportadas={derivado.fuentesSoportadas}
                  onFilterChange={setLauncherFilter}
                  onToggleExternal={() => setShowExternalGames(!showExternalGames)}
                  // [6.5.E.1.r2] Un reescaneo puede haber instalado o desinstalado juegos,
                  // así que el inventario histórico queda obsoleto. Se invalida **aquí**,
                  // en el punto local que ya envuelve el reescaneo, sin tocar
                  // `rescanExternal` ni su comportamiento.
                  onRescan={() => {
                    // [INC-06.B.2.2-r1 · B51] Admisión antes de efectos: una pulsación
                    // ignorada no invalida el inventario histórico, no limpia la caché de
                    // carátulas ni cambia intenciones pendientes. La invalidación del
                    // inventario y la limpieza de caché ocurren cuando el manual admitido
                    // empieza de verdad (`lanzarInstalado`).
                    despacharRef.current('manual');
                  }}
                  onOpenGame={pedirAbrirJuego}
                  quickCommands={quickCommands}
                  onCopyCommand={copyQuickCommand}
                  /* [6.5.E.1] La biblioteca histórica solo avisa del clic: la petición la
                     arranca `pedirJuegosHistoricos`, que es el único punto de lanzamiento. */
                  onVerNoInstalados={pedirJuegosHistoricos}
                  onEliminarTodasLasComparaciones={pedirEliminarTodasLasComparaciones}
                />
              </motion.div>
            )}

            {/* [6.5.E.1.r1 / A01, A05] Biblioteca histórica como vista propia, con vuelta
                explícita a instalados. No coexiste con la rejilla instalada. */}
            {sidebarView === 'library' &&
              !current &&
              historicoVisible &&
              !historicoAbierto && (
                <motion.div
                  key="biblioteca-historica"
                  initial={false}
                  animate={{ opacity: 1 }}
                  exit={{ opacity: 0 }}
                  className="p-4 lg:p-6 xl:p-8"
                >
                  {comparacionesSinFicha ? (
                    <Suspense fallback={<ViewLoading label="Cargando comparaciones…" />}>
                      <DashboardView contexto={{
                        titulo: 'Comparaciones sin ficha',
                        tipo: 'sin_ficha',
                        ids: comparacionesSinFicha.ids,
                        onVolver: volverDeComparacionesSinFicha,
                      }} />
                    </Suspense>
                  ) : <BibliotecaHistoricaView
                    estado={historicos}
                    query={historicosContexto.query}
                    sortOrder={historicosContexto.orden}
                    onQueryChange={(q) =>
                      setHistoricosContexto((prev) => ({ ...prev, query: q }))
                    }
                    onSortOrderChange={(orden) =>
                      setHistoricosContexto((prev) => ({ ...prev, orden }))
                    }
                    onVolver={volverAInstalados}
                    onAbrir={abrirPruebasHistoricas}
                    onReintentar={pedirJuegosHistoricos}
                    onAbrirSinFicha={abrirComparacionesSinFicha}
                  />}
                </motion.div>
              )}

            {/* [6.5.E.1] Pruebas de un juego que la biblioteca no detecta. Sustituye a la
                biblioteca mientras dura, igual que la ficha oculta la rejilla: no se monta
                ningún contexto instalado (`current` no se toca). */}
            {sidebarView === 'library' && !current && historicoAbierto && (
              <motion.div
                key="pruebas-historicas"
                initial={false}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                className="p-4 lg:p-6 xl:p-8"
              >
                <div className="max-w-6xl mx-auto">
                  {historicoAbierto.detalle ? (
                    /* Se reutiliza el detalle de siempre con la grabación completa: no se
                       vuelve a pedir por id y se conservan comando, configuración, métricas
                       y la copia del comando. Sin «Medir» ni «Optimizar».

                       `identidad` y `estadoIdentidad` se omiten: esta superficie no
                       consulta la ficha de identidad, así que no puede declarar
                       `pendiente` ni `resuelta`. El detalle ya enseña la evidencia
                       registrada que trae la propia grabación. */
                    <DetalleGrabacion
                      bench={historicoAbierto.detalle}
                      procedencia="historial"
                      onCopy={copyQuickCommand}
                      onVolver={() =>
                        setHistoricoAbierto((prev) =>
                          prev ? { ...prev, detalle: null } : prev
                        )
                      }
                    />
                  ) : (
                    <PruebasHistoricas
                      juego={historicoAbierto.juego}
                      pruebas={historicoAbierto.pruebas}
                      faltan={historicoAbierto.faltan}
                      duplicados={historicoAbierto.duplicados}
                      cargando={historicoAbierto.cargando}
                      error={historicoAbierto.error}
                      onAbrirDetalle={(b) =>
                        setHistoricoAbierto((prev) => (prev ? { ...prev, detalle: b } : prev))
                      }
                      onVolver={volverALaListaHistorica}
                    />
                  )}
                </div>
              </motion.div>
            )}

            {/* Cargando el juego (sobre todo los que vienen del buscador) */}
            {sidebarView === 'library' && current && gameLoading && (
              <motion.div
                key="game-loading"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                className="p-4 lg:p-6 xl:p-8 flex items-center justify-center h-64"
              >
                <div className="text-center">
                  <div className="w-12 h-12 border-4 border-action/30 border-t-[var(--action)] rounded-full animate-spin mx-auto mb-4"></div>
                  <p className="text-[var(--text-muted)]">Cargando {current.name}…</p>
                </div>
              </motion.div>
            )}

            {/* No se pudieron cargar las reglas: se avisa y se ofrece volver */}
            {sidebarView === 'library' && current && !gameLoading && gameError && (
              <motion.div
                key="game-error"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                className="p-4 lg:p-6 xl:p-8"
              >
                <div className="max-w-lg mx-auto p-6 rounded-xl bg-error/10 border-2 border-error/40">
                  <h3 className="text-base font-bold text-[var(--error)] mb-2">
                    No se pudo abrir {current.name}
                  </h3>
                  <p className="text-sm text-[var(--text-muted)] mb-4">{gameError}</p>
                  <button
                    onClick={cerrarFichaYVolverALaBiblioteca}
                    className="px-4 py-2 rounded-lg text-sm font-semibold bg-[var(--surface)] text-[var(--text)] border border-[var(--border)] hover:bg-[var(--card-hover)] transition-colors"
                  >
                    Volver a la biblioteca
                  </button>
                </div>
              </motion.div>
            )}

            {/* GAME VIEW */}
            {sidebarView === 'library' && current && !gameLoading && !gameError && rules && info && (
              // Un fallo al pintar la ficha no puede dejar la ventana en negro: la
              // barrera enseña el error y el resto de la app sigue usable.
              <BarreraDeErrores zona={`la ficha de ${current.name}`} onReintentar={() => current && void abrir(current)}>
              {/*
                [6.5.D.3 · D3-F2] La ficha **sigue montada** cuando se abre «Pruebas del
                juego»: solo se oculta con `hidden`. Desmontarla perdería sus estados locales
                —pestaña del motor, borradores del formulario, posición de desplazamiento— y
                volver a ella no sería volver, sino abrirla de nuevo. `hidden` la saca del
                árbol de accesibilidad y de la tabulación, así que no recibe foco ni eventos
                mientras la subvista está delante.
              */}
              <div hidden={subvistaDeJuego === 'pruebas'}>
              <motion.div key="game" initial={false} animate={{ opacity: 1 }} exit={{ opacity: 0 }} className="p-4 lg:p-6 xl:p-8">
                <div className="max-w-6xl mx-auto">
                  {/* [6.5.F.2] Una única cabecera de ficha, dentro del mismo scroller.
                      Conserva las transiciones originales; al quedar oculta con la ficha
                      tampoco añade controles accesibles durante las pruebas. */}
                  <nav
                    aria-label="Navegación de la ficha del juego"
                    className="sticky top-0 z-10 mb-4 flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 bg-[var(--bg)] py-2 border-b border-[var(--border)]"
                  >
                    <p className="flex min-w-0 flex-[1_1_12rem] items-center text-xs text-[var(--text-muted)]">
                      <button
                        onClick={() => abandonarFicha(cerrarFichaYVolverALaBiblioteca)}
                        className="shrink-0 hover:text-[var(--action)] hover:underline transition-colors"
                      >
                        ← Biblioteca
                      </button>
                      <span aria-hidden="true" className="mx-2 h-4 shrink-0 border-l border-[var(--border)]" />
                      <strong className="min-w-0 truncate text-white" title={`Juego: ${current.name}`}>{current.name}</strong>
                    </p>
                    {hasUnsavedChanges && (
                      <span
                        className="flex shrink-0 items-center gap-1.5 text-xs font-semibold text-[var(--caution)]"
                        title="Has cambiado ajustes desde el último perfil guardado"
                      >
                        <span className="w-2 h-2 rounded-full bg-[var(--caution)]" />
                        Cambios sin guardar
                      </span>
                    )}
                    <GameTabs view={view} onSelect={selectView} />
                    <button
                      ref={botonDePruebasRef}
                      onClick={() => {
                        // [D3-A3] Se mide **antes** de cambiar el estado, con el DOM aún en
                        // su sitio; después el contenido cambia y la posición se recorta.
                        // El contenedor con scroll es el de App, no la ficha.
                        desplazamientoDeLaFicha.current =
                          contenidoRef.current?.scrollTop ?? null;
                        setSubvistaDeJuego('pruebas');
                      }}
                      className="ml-auto flex max-w-full shrink-0 items-center justify-center gap-2 px-3 py-1.5 rounded-lg text-sm font-semibold bg-[var(--pruebas)] text-[var(--bg)] border border-[var(--pruebas)] hover:bg-[var(--pruebas-hover)] hover:border-[var(--pruebas-hover)] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--pruebas)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--bg)]"
                    >
                      <ListChecks className="w-4 h-4" aria-hidden="true" /> Pruebas del juego
                    </button>
                  </nav>

                  <CommandBox
                    gameName={current.name}
                    launchCommand={launchLine()}
                    // Bloqueado por anti-cheat: se oculta cualquier opción activa
                    // para no sugerir que el comando existe.
                    activeCount={
                      blockedByAnticheat ? 0 : motor.revision.estados.filter(ajusteEncendido).length
                    }
                    blocked={blockedByAnticheat}
                    blockedReason={blockedMessage}
                    copied={copied}
                    manualEditing={useManualCommand}
                    manualCommand={manualCommand}
                    manualCommandError={manualCommandProblem}
                    info={info}
                    // Un juego de Lutris puede tener el AppID resuelto por
                    // nombre: la etiqueta de ProtonDB enlaza con esa ficha.
                    appid={info.appid ?? current.appid}
                    // Elegir el juego a mano solo tiene sentido sin AppID: con él
                    // lo que falta es el nivel, no la identidad.
                    onLinkAppid={
                      current.appid === 0
                        ? (id) => {
                            void linkAppid(current, id);
                            setToast('Juego vinculado con su ficha de Steam');
                          }
                        : undefined
                    }
                    env={runtimeEnv}
                    launcher={current.launcher}
                    preparandoProton={forceProton}
                    // Todo lo visual sale del motor: procedencia, chips de ajustes
                    // reconocidos y el original guardado. Nada se deduce en React.
                    procedencia={motor.revision.procedencia}
                    perfilCargado={perfilCargado?.nombre ?? null}
                    cambiosSinGuardar={hasUnsavedChanges}
                    // El valor sale del motor (`e.valor`), no de `rules.params[e.indice]`:
                    // las recomendaciones no están en `params`, así que aquel acceso daba
                    // `undefined` y el chip acababa enseñando el índice interno («9»).
                    ajustesActivos={motor.revision.estados
                      .filter(ajusteEncendido)
                      .map((e) => ({ valor: e.valor, estado: e.estado }))}
                    comandoImportado={motor.originalImportado}
                    sincronizacion={sincronizacion}
                    actualizando={motor.cargando}
                    fallo={motor.fallo}
                    accionesRestablecer={accionesRestablecer}
                    onRestablecer={ejecutarRestablecer}
                    onCopy={copyCmd}
                    onSaveProfile={() => {
                      // Un error de un intento anterior no debe recibir al usuario al
                      // reabrir el diálogo.
                      setErrorDelGuardado(null);
                      // [INC-01.B] Abrir el diálogo a secas no es una continuación: no hay
                      // destino esperando y una intención vieja no puede sobrevivir a este gesto.
                      descartarIntencionDeNavegacion();
                      setShowSaveProfileModal(true);
                    }}
                    // Confirmar es el único camino: el texto pasa por el motor, que valida
                    // y actualiza la revisión confirmada; los ajustes se re-sincronizan
                    // solos porque el motor es la única fuente. Cancelar no llega aquí.
                    onConfirmarEdicion={(valor) => {
                      // [INC-01.E.2] Esta ruta también edita la configuración: si el motor
                      // aún no ha confirmado, `instantaneaActual` describe el estado de
                      // partida y es lo que hay que conservar como referencia de la ficha.
                      // Sin esto, una edición temprana desaparecía de la comparación y
                      // cargar otro perfil o cambiar de juego la descartaba en silencio.
                      primeraEdicion(instantaneaActual);
                      setManualCommand(valor);
                      setUseManualCommand(true);
                      void motor.importar(valor);
                    }}
                    // Steam ya puede tener otro comando: se ofrece traerlo, sin tocar
                    // Steam ni sobrescribir el editor por nuestra cuenta.
                    steamOpciones={
                      sincronizacion.tipo === 'steam_cambiado' ? steam.opciones : null
                    }
                    onImportarDeSteam={() => {
                      if (!steam.opciones) return;
                      // Se importa al motor, **sin** pasar a modo manual: es justo lo
                      // que rompía la edición visual. Los ajustes reconocidos quedan
                      // activos y lo desconocido se conserva.
                      void motor.importar(steam.opciones.opciones);
                      setToast('Comando de Steam traído a Thoriapp (Steam no se ha modificado)');
                    }}
                  />

                  {/* Argumentos que Thoriapp no entiende: se enseñan y se pueden quitar
                      uno a uno. Van justo debajo del comando porque son parte de él, no un
                      ajuste. */}
                  <ArgumentosConservados
                    segmentos={motor.revision.analisis?.segmentos ?? []}
                    deshabilitado={motor.cargando}
                    onQuitar={(indice) => void motor.quitarSegmento(indice)}
                  />

                  {/* Resumen del perfil: qué se está tocando y con qué respaldo.
                      Va a todo el ancho y después de las pestañas, para que la
                      columna estrecha de la derecha no lo aplaste. */}
                  <OptimizationSummary
                    summary={rules.summary}
                    impacts={impacts}
                    engine={engine?.name}
                    appid={current.appid}
                    reports={info.total}
                  />

                  {/* Content según tab seleccionado. El nodo permanece al cambiar de pestaña. */}
                  <div ref={seccionesDeJuegoRef} id="secciones-del-juego" className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                    {/* Main Column */}
                    <div className="lg:col-span-2">
                      {/* TAB: COMPATIBILIDAD */}
                      {view === 'compatibility' && (
                        <CompatTab
                          current={current}
                          rules={rules}
                          info={info}
                          antiCheat={antiCheat}
                          protonPulse={protonPulse}
                          protonPulseLoading={protonPulseLoading}
                          onCopyLaunchOptions={copyLaunchOptions}
                          engine={engine}
                          requirements={requirements}
                          requirementsLoading={requirementsLoading}
                          requirementsError={requirementsError}
                        />
                      )}

                      {/* TAB: OPTIMIZACIÓN */}
                      {view === 'recommendations' && (
                        <OptimizeTab
                          rules={rules}
                          info={info}
                          engine={engine}
                          engineRecommendations={engineRecommendations}
                          communityRecommendations={communityRecommendations}
                          enabled={enabled}
                          // Lo pedido se adelanta mientras el motor responde: sin esto el
                          // toggle no se movía hasta volver el IPC (se veía como pestañeo).
                          estadosMotor={conPedidos(motor.revision.estados, motor.ajustesPendientes)}
                          // Solo los ajustes en vuelo pintan su punto de progreso: antes se
                          // marcaban todos y parpadeaba la lista entera en cada pulsación.
                          enVuelo={motor.ajustesPendientes}
                          // El estado de las recomendaciones lo dice el motor: el `Set`
                          // local solo servía para guardar el perfil, no para el comando.
                          recomendacionesPuestas={(texto) => recomendacionPuesta(texto)}
                          selectedCommunityRecs={selectedCommunityRecs}
                          selectedEngineRecs={selectedEngineRecs}
                          forceProton={forceProton}
                          showUnavailable={showUnavailable}
                          onToggleRule={toggleRule}
                          onToggleCommunityRec={toggleCommunityRec}
                          onToggleEngineRec={toggleEngineRec}
                          onToggleProton={() => {
                            // [INC-01.E.2] Mismo motivo que en el editor de comando: el
                            // interruptor de Proton modifica la configuración y puede
                            // pulsarse antes de que el motor confirme.
                            primeraEdicion(instantaneaActual);
                            setForceProton(!forceProton);
                          }}
                          missing={missing}
                          getRecommendationStatus={getRecommendationStatus}
                          impactColor={impactColor}
                          evidenceLabel={evidenceLabel}
                        />
                      )}

                    </div>

                    {/* Sidebar Column */}
                    <GameSidebar
                      hardware={hw}
                      perfiles={{
                        // Derivados de la colección única por appid exacto: no hay una
                        // segunda lista que pueda desincronizarse de la biblioteca global.
                        perfiles: perfilesDelJuego,
                        cargadoId: perfilCargado?.id ?? null,
                        cargadoNombre: perfilCargado?.nombre ?? null,
                        sinGuardar: hasUnsavedChanges,
                        ocupado: motor.cargando,
                        onCargar: pedirCargarPerfil,
                        onRestaurarCargado: () => {
                          // La misma operación que cargarlo: no hay una segunda ruta.
                          const actual = perfilesDelJuego.find((p) => p.id === perfilCargado?.id);
                          if (actual) void cargarPerfilEnJuego(actual);
                        },
                        onGestionar: () => {
                          abandonarFicha(() => {
                            setSidebarView('profiles');
                            cerrarFicha();
                          });
                        },
                      }}
                      onMeasurePerformance={() => {
                        setSidebarView('benchmarks');
                        setToast('Graba con MangoHud y analiza aquí el resultado');
                      }}
                    />
                  </div>
                </div>
              </motion.div>
              </div>

              {/*
                [6.5.D.3] «Pruebas del juego» como subvista del área principal, no como
                modal. Solo existe con un juego abierto y con identidad de vista resuelta
                (`rules` e `info`), que es el mismo requisito que la ficha: sin ese contexto
                Rust no podría resolver la pertenencia de las grabaciones.

                El contenedor copia las convenciones de anchura y espaciado de la ficha
                (`max-w-6xl` y el mismo relleno) para que entrar y volver no cambie de
                escala ni mueva el contenido lateralmente.
              */}
              {subvistaDeJuego === 'pruebas' && (
                <motion.div key="pruebas-de-juego" initial={false} animate={{ opacity: 1 }} exit={{ opacity: 0 }} className="p-4 lg:p-6 xl:p-8">
                  <div className="max-w-6xl mx-auto">
                    {/* [6.5.D.3] Se conserva `fallback={null}`: la subvista se abre sobre contenido ya
                        visible (la ficha), y un texto de carga intermitente distraería más que ayudar. */}
                    <Suspense fallback={null}>
                      <PruebasJuego
                        appid={current.appid}
                        gameName={current.name}
                        /*
                          [F18-r5] La clave estructurada que calculó Rust viaja hasta el IPC.
                          Sin ella, un juego cuyo grupo está identificado por lanzador
                          (`heroic:…`, `lutris:…`) no se podía encontrar, y un juego nominal
                          como Palworld tampoco: Rust recibiría solo el nombre y el AppID, que
                          no bastan cuando el grupo no tiene AppID.

                          No se calcula aquí: se transporta la que ya trae el juego de la
                          biblioteca.
                        */
                        claveDeJuego={claveDeJuegoDeLaBiblioteca(current)}
                        onClose={volverALaFicha}
                        onMedir={() => {
                          // Sale de las pruebas hacia otra sección: no se restaura el sitio
                          // de la ficha (no se va a ella), así que no pasa por `volverALaFicha`.
                          // La posición medida al entrar se descarta en vez de aplicarse luego.
                          desplazamientoDeLaFicha.current = null;
                          setSubvistaDeJuego('ficha');
                          setSidebarView('benchmarks');
                          setToast('Graba con MangoHud y analiza aquí el resultado');
                        }}
                        /*
                          [D3-F1] App no decide cuándo hay un guardado en vuelo: se lo dice
                          `PruebasJuego`, que es quien tiene el cerrojo síncrono. Sin esto, el
                          menú lateral y el buscador quedarían accesibles durante la escritura
                          y podrían desmontar la vista a mitad de la operación.
                        */
                        onBloqueoDeNavegacion={(bloqueado) => { bloqueoDeNavegacion.current = bloqueado; }}
                        // [D3-A2] El contenedor que desplaza de verdad: esta vista no tiene
                        // scroll propio, así que la posición se mide y se devuelve sobre él.
                        contenedorDesplazamiento={contenidoRef}
                      />
                    </Suspense>
                  </div>
                </motion.div>
              )}
              </BarreraDeErrores>
            )}

            {/* PROFILES VIEW */}
            {sidebarView === 'profiles' && (
              <motion.div key="profiles" initial={false} animate={{ opacity: 1 }} exit={{ opacity: 0 }} className="p-4 lg:p-6 xl:p-8">
                <PerfilesTab
                  // La colección única: la biblioteca global no tiene lista propia.
                  profiles={profiles}
                  profileCommands={profileCommands}
                  // F22: la lectura tiene estado propio; un fallo no se pinta como vacío.
                  // Identidad por **posición**: los ids pueden repetirse en colecciones
                  // históricas, así que no se indexa por id.
                  claves={derivadoDePerfiles.map((d) => d.juego_id)}
                  identidades={identidadesDePerfiles}
                  idsAmbiguos={derivadoDePerfiles.map((d) => d.id_ambiguo)}
                  caratulas={caratulasDePerfiles}
                  onBorrarGrupo={(juego, idsConfirmados) => borrarGrupoDePerfiles(juego, idsConfirmados)}
                  estadoDeLectura={estadoDeLectura.tipo}
                  errorDeLectura={estadoDeLectura.tipo === 'error' ? estadoDeLectura.mensaje : null}
                  onReintentarLectura={() => void reintentarLectura()}
                  onCopy={loadProfile}
                  onExport={(profile) =>
                    ask({
                      title: 'Exportar perfil',
                      message: `Se guardará «${profile.name}» en un archivo .json dentro de tu carpeta personal.`,
                      confirmLabel: 'Exportar',
                      tone: 'primary',
                      input: {
                        label: 'Ruta del archivo',
                        defaultValue: `~/Descargas/${fileSafeName(profile.game_name)}_${fileSafeName(profile.name)}.json`,
                        onSubmit: (path) => exportProfile(profile.id, path),
                      },
                    })
                  }
                  onDelete={(profile) =>
                    ask({
                      title: 'Eliminar perfil',
                      message: `Se eliminará «${profile.name}». Esta acción no se puede deshacer.`,
                      confirmLabel: 'Eliminar',
                      onConfirm: () => deleteProfile(profile.id),
                    })
                  }
                  onImportar={() =>
                    pickProfileFile((content, fileName) => {
                      setImportFileName(fileName);
                      importProfilesFromText(content);
                    })
                  }
                  onExportarTodos={() =>
                    ask({
                      title: 'Exportar todos los perfiles',
                      message:
                        'Escribe la ruta del archivo .json donde se guardarán. ' +
                        'Se permite cualquier carpeta dentro de tu carpeta personal (menos las de configuración, como ~/.config).',
                      confirmLabel: 'Exportar',
                      tone: 'primary',
                      input: {
                        label: 'Ruta del archivo',
                        defaultValue: '~/Descargas/thoriapp_perfiles_backup.json',
                        onSubmit: exportAllProfiles,
                      },
                    })
                  }
                />
              </motion.div>
            )}

            {/* BENCHMARKS VIEW */}
            {sidebarView === 'benchmarks' && (
              <motion.div key="benchmarks" initial={false} animate={{ opacity: 1 }} exit={{ opacity: 0 }} className="p-4 lg:p-6 xl:p-8">
                <div>
                  <Suspense fallback={<ViewLoading label="Cargando benchmarks…" />}>
                    <BenchmarksView
                      currentAppid={current?.appid}
                      currentGameName={current?.name}
                      currentLaunchCommand={launchLine()}
                      // El perfil que el usuario tiene cargado, no el que se arrastraba en
                      // la lista (ese ya no existe fuera de la pestaña de perfiles).
                      currentProfileName={perfilCargado?.nombre}
                      // Sin juego abierto no hay comando que registrar: la vista lo avisa
                      // en vez de guardar una prueba con un comando inventado.
                      hayJuegoAbierto={!!current}
                      // Instantánea (subfase 5.2): la configuración que la vista puede
                      // atribuir a una grabación. Solo la del juego abierto, y solo si el
                      // motor tiene un comando **confirmado** (no uno pendiente).
                      // El motor no publica un número de revisión estable: se pasa `null`
                      // antes que inventar un contador que no garantizaría nada.
                      revisionMotor={null}
                      cambiosSinGuardar={hasUnsavedChanges}
                      contextoDelJuegoAbierto={
                        current && !motor.cargando && motor.ajustesPendientes === null
                          ? {
                              appid: current.appid,
                              gameName: current.name,
                              perfilId: perfilCargado?.id ?? null,
                              perfilNombre: perfilCargado?.nombre ?? null,
                              comando: motor.revision.comando,
                              modoProton: forceProton,
                            }
                          : null
                      }
                      carpetaVigilada={carpetaVigilada}
                      onCarpetaVigiladaChange={elegirCarpetaVigilada}
                      // Estado **confirmado** por Rust; la vista no mantiene el suyo.
                      // [T5] El detalle técnico viaja aparte del motivo: la vista lo enseña
                      // en un desplegable, nunca como la explicación principal.
                      recogida={{
                        ...recogida,
                        detalle: recogida.detalleSuspension,
                        corrupto: recogida.corruptoSuspension,
                      }}
                      // Un solo guardado: lo que recoja sola la app aparece en el historial
                      // sin recargar, y a mano y automático no pueden discrepar.
                      guardado={guardado}
                    />
                  </Suspense>
                </div>
              </motion.div>
            )}

          </AnimatePresence>
        </div>
      </main>
      </div>

      {/* Toast */}
      <AnimatePresence>
        {toast && (
          <motion.div
            initial={{ opacity: 0, y: 50 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 50 }}
            className="fixed bottom-6 right-6 z-50 px-5 py-3 rounded-xl bg-[var(--surface)] border-2 border-[var(--action)] shadow-xl shadow-action/20 text-sm font-semibold text-white"
          >
            {toast}
          </motion.div>
        )}
      </AnimatePresence>

      {/* Diálogos propios: el nativo del sistema rompería el estilo de la app */}
      {confirmState && <ConfirmDialog state={confirmState} onClose={close} />}

      {/* Vista previa de importación: el archivo no se escribe hasta que se confirma */}
      {pendingImport && (
        <ImportPreviewDialog
          preview={pendingImport.preview}
          fileName={importFileName}
          onConfirm={confirmImport}
          onCancel={cancelImport}
        />
      )}

      <SaveProfileModal
        open={showSaveProfileModal}
        name={newProfileName}
        notes={newProfileNotes}
        onNameChange={setNewProfileName}
        onNotesChange={setNewProfileNotes}
        onCancel={() => {
          setShowSaveProfileModal(false);
          // Cancelar descarta el intento: el error mostrado ya no describe nada de lo que
          // hay en pantalla.
          setErrorDelGuardado(null);
          // [INC-01.B] Cancelar tampoco deja una continuación viva: sin creación confirmada
          // no hay nada que continuar, y el destino quedaría colgado.
          descartarIntencionDeNavegacion();
        }}
        onSave={() => {
          void saveProfile();
        }}
        guardando={guardando}
        errorDelGuardado={errorDelGuardado}
        perfilCargado={perfilCargado?.nombre ?? null}
        onUpdate={() => {
          // Actualiza el perfil cargado sin salir del diálogo hasta saber si fue bien.
          void (async () => {
            // El cerrojo y el indicador `guardando` los gestiona la operación compartida.
            setErrorDelGuardado(null);
            // Contexto de **esta** operación: sus efectos sobre el modal solo se aplican si
            // la ficha y el perfil siguen siendo los mismos al volver (D01).
            const contextoAlAbrir: ContextoDeOperacion = {
              instancia: instanciaDeFicha,
              perfilId: perfilCargado?.id ?? null,
              tokenPerfil: tokenDePerfil.current,
            };
            let resultado: ResultadoPersistencia;
            try {
              resultado = await guardarEnPerfilCargado();
            } catch (e) {
              // Una excepción no cierra el diálogo ni descarta los campos: se informa dentro
              // del propio modal, que es donde el usuario está mirando, y se puede reintentar.
              // Igual que el resultado, el error solo se pinta si la operación sigue siendo
              // la vigente: uno antiguo no puede escribir en el modal de otra operación.
              const detalle = e instanceof Error ? e.message : String(e);
              if (operacionSigueVigente(contextoAlAbrir)) {
                setErrorDelGuardado(detalle);
              }
              setToast(`Error al actualizar perfil: ${detalle}`);
              return;
            }
            // Los efectos sobre el modal pertenecen **solo** a la operación vigente. Una
            // respuesta obsoleta describe otra ficha u otro perfil: no puede cerrar este
            // diálogo ni descartar sus campos, aunque la escritura sí se produjera.
            //
            // Antes `'obsoleto'` entraba aquí: una respuesta antigua cerraba y limpiaba el
            // modal de la operación en curso (D01).
            if (resultado === 'obsoleto') {
              setToast(
                'El perfil se actualizó, pero la ficha o el perfil abiertos ya son otros: ' +
                  'no se toca el diálogo actual.'
              );
              return;
            }

            // Solo se cierra con los resultados de **esta** operación que implican que la
            // escritura describe lo que hay en pantalla. Un `rechazado` (ya había otra
            // escritura), un `fallido` o un `desactualizado` —se escribió, pero hay
            // ediciones posteriores sin guardar— dejan el modal abierto, con sus campos
            // intactos, para reintentar: cerrarlo en `desactualizado` haría creer que en
            // pantalla queda lo guardado, y no es así.
            if (resultado === 'guardado') {
              setShowSaveProfileModal(false);
              setNewProfileName('');
              setNewProfileNotes('');
              setErrorDelGuardado(null);
            }
          })();
        }}
      />
    </div>
  );
}

export default App;
