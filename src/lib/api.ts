// ==================== WRAPPER TIPADO DE INVOKE ====================
// Único punto donde viven los nombres de los comandos Rust y sus tipos.
// Si un comando cambia en main.rs, se cambia aquí y el compilador avisa.

import { invoke } from '@tauri-apps/api/core';
import type {
  AnalisisComando,
  CambioAjuste,
  EstadoAjuste,
  ResultadoSerializacion,
} from './motorComando';
import type {
  OpcionesSteam,
  AntiCheatReport,
  Benchmark,
  JuegoDelHistorial,
  IdentidadParaFicha,
  BenchmarkComparison,
  CommunityRecommendation,
  FinishedLog,
  EstadoDeRecogida,
  Game,
  OrigenComando,
  GameEngine,
  GameInfo,
  GameRules,
  ResultadoDeGrupos,
  Hardware,
  ImportPreview,
  IdentidadDeJuego,
  PerfilParaUi,
  PerfilesBorrados,
  Profile,
  ProtonPulseSummary,
  RequirementsReport,
  RuntimeEnv,
  ShaderCache,
  SesionDeEjecucion,
  EstadoObservador,
  EstadoDeComparabilidad,
  ResultadoDeGuardado,
} from './types';

/** Forma cruda que devuelve el backend `scan_external_launchers`. */
export interface RawExternalGame {
  name: string;
  launcher: string;
  install_path: string;
  runner?: string;
  /** AppID de Steam si el juego de otro launcher es en realidad de Steam. */
  appid?: number | null;
  /** Clave con la que el launcher limpia/guarda su carátula en disco. */
  cover_key?: string | null;
  /**
   * Clave de identidad del juego, **calculada por Rust**.
   *
   * `null`/ausente = el juego no tiene identidad acreditada. El frontend no la recompone.
   */
  juego_id?: string | null;
  /**
   * Identidad acreditada del juego, construida por Rust.
   *
   * Se usa tal cual para devolvérsela al backend (guardar, cargar o borrar los perfiles del
   * juego). React no la recompone desde el AppID.
   */
  identidad?: IdentidadDeJuego;
}

/** Hardware tal cual lo entrega Rust (`HwInfo` con flatten de `Hardware`). */
export type HardwareResponse = Hardware;

/** Campos que espera `save_profile`; se envían planos y sin conversión de nombres. */
export interface SaveProfilePayload {
  name: string;
  appid: number;
  /**
   * Identidad acreditada del juego destino, **construida por Rust**.
   *
   * Es obligatoria: sin ella Rust rechaza el guardado, para que no se pueda crear un perfil
   * que después no se sabría a qué juego pertenece. Un juego sin identidad acreditada no
   * admite perfiles.
   */
  juego: IdentidadDeJuego;
  gameName: string;
  enabledParams: boolean[];
  selectedCommunityRecs: number[];
  selectedEngineRecs: number[];
  forceProton: boolean;
  /**
   * Campo heredado. Los modos experto/guiado ya no existen en la interfaz, pero el
   * `Profile` persistido lo tiene y no se migra: se sigue enviando (siempre `false`) para
   * que el formato guardado no cambie y los perfiles antiguos no se rompan al re-guardar.
   */
  expertMode?: boolean;
  manualCommand: string | null;
  useManualCommand: boolean;
  notes: string | null;
  /**
   * Comando **exacto** que el motor confirmó. Es lo que se guarda y lo que se enseña al
   * leer el perfil; sin él, la pestaña Perfiles lo reconstruía y podía salir otro texto.
   */
  command: string | null;
}

/**
 * De dónde procede la evidencia de que un juego tiene datos conservados (6.5.B.3).
 *
 * Llega en `snake_case` desde Rust (`#[serde(rename_all = "snake_case")]`), a diferencia
 * de los campos de `JuegoConDatos`, que van en `camelCase`. Es la serialización real, no
 * una convención supuesta: está comprobada contra el JSON que emite el backend.
 */
export type FuenteDeDatos = 'pruebas' | 'comparaciones' | 'perfiles';

/**
 * Qué se sabe de la relación entre un juego con datos y la biblioteca.
 *
 * `no_encontrado` **no** significa desinstalado: los escáneres devuelven una lista vacía
 * tanto si no hay nada instalado como si el lanzador falta o la lectura falló. `sin_evidencia`
 * existe para no convertir esa duda en una afirmación.
 */
export type EstadoDeInstalacion = 'instalado' | 'no_encontrado' | 'sin_evidencia';

/**
 * Un juego con datos conservados, con lo que hay de cada fuente.
 *
 * Lo resuelve Rust: `clave`, `identidad` e `idsDe*` ya vienen calculados con las reglas de
 * identidad del backend. El frontend **no** debe reimplementarlas ni agrupar por nombre.
 */
export interface JuegoConDatos {
  /** Clave de agrupación (`appid:<n>`, `name:<normalizado>`, `gaming:<clave>`, …). */
  clave: string;
  etiqueta: string;
  /** AppID **acreditado**. `null` cuando solo hay nombre o la evidencia es insuficiente. */
  appid: number | null;
  /** Identidad estructurada (`steam:…`, `heroic:…`, `lutris:…`), si consta. */
  identidad: string[] | null;
  /** Fuentes que conservan datos. Nunca vacía. */
  fuentes: FuenteDeDatos[];
  pruebas: number;
  comparaciones: number;
  perfiles: number;
  /** Ids de las grabaciones del historial. Longitud `pruebas`. */
  idsDePruebas: string[];
  /** Ids de las comparaciones guardadas asignadas. Longitud `comparaciones`. */
  idsDeComparaciones: string[];
  /** Ids de los perfiles agrupados. Longitud `perfiles`. */
  idsDePerfiles: string[];
  /** `false` cuando alguna fuente no permite afirmar de quién es el dato. */
  asignacionSegura: boolean;
  instalacion: EstadoDeInstalacion;
  /** Aviso ya en español cuando hay algo que el usuario deba saber. Vacío si no hay nada. */
  aviso: string;
}

/**
 * Cómo fue el escaneo de biblioteca que acompaña a la biblioteca histórica (6.5.E.1).
 *
 * Existe porque `no_encontrado` **no** acredita una desinstalación: con la lectura a medias
 * un juego instalado puede aparecer en la lista. La cobertura permite advertirlo en vez de
 * presentar la ausencia como un hecho.
 *
 * Llega en `snake_case` desde Rust (`CoberturaIpc`, en `benchmarks.rs`).
 */
export type CoberturaDeBibliotecaIpc = 'completa' | 'parcial' | 'no_disponible';

/**
 * Cobertura de **una** fuente en el reescaneo integral (INC-06.B.2).
 *
 * Espejo de `CoberturaDeFuenteIpc` en `launchers.rs`, que serializa en `snake_case` y
 * conserva los **cinco** estados: `deshabilitado` (PUB-STEAM.2.A: el lanzador no está
 * soportado y no se miró) no es `ausente` ni un fallo de lectura. No es
 * `CoberturaDeBibliotecaIpc` (la de los históricos) ni la `CoberturaDeBiblioteca` interna
 * de `cobertura.rs`: son contratos distintos.
 */
export type CoberturaDeFuenteIpc =
  | 'ausente'
  | 'completa'
  | 'parcial'
  | 'no_disponible'
  | 'deshabilitado';

/**
 * Resultado de **una** fuente en el reescaneo integral (`ResultadoDeFuenteIpc<T>` en
 * `launchers.rs`): los juegos de esta consulta y su cobertura.
 *
 * `motivo` solo viene cuando la cobertura es `parcial` o `no_disponible` (`skip_serializing_if`
 * en Rust). En `parcial`/`no_disponible` puede haber juegos leídos a medias: quien consume
 * decide si los incorpora (la interfaz los descarta y conserva los aceptados anteriores).
 */
export interface ResultadoDeFuenteIpc<T> {
  juegos: T[];
  cobertura: CoberturaDeFuenteIpc;
  motivo?: string;
}

/**
 * Un juego de Steam tal como lo devuelve el reescaneo integral (`LibGame` en `steam.rs`).
 *
 * No trae `launcher` ni `install_path` (sí `install_dir`, la carpeta dentro de
 * `steamapps/common`); `identidad` y `juego_id` los calcula Rust.
 */
export interface JuegoSteamIpc {
  appid: number;
  name: string;
  install_dir?: string | null;
  identidad: IdentidadDeJuego;
  juego_id?: string | null;
}

/**
 * Respuesta de `reescaneo_de_biblioteca` (INC-06.B.2, `ReescaneoDeBiblioteca` en `launchers.rs`).
 *
 * Las **cuatro** fuentes por separado, cada una con su cobertura; sin campos combinados ni
 * lista única. Las externas usan `RawExternalGame`, la misma forma que `scan_external_launchers`
 * y `refresh_library` (`ExternalGame` en `launchers.rs`). El orden de cada lista lo fija Rust
 * dentro de su fuente; la interfaz no lo reordena ni deduce nada de él.
 */
export interface ReescaneoDeBibliotecaIpc {
  steam: ResultadoDeFuenteIpc<JuegoSteamIpc>;
  lutris: ResultadoDeFuenteIpc<RawExternalGame>;
  heroic: ResultadoDeFuenteIpc<RawExternalGame>;
  heronite: ResultadoDeFuenteIpc<RawExternalGame>;
}

/**
 * Respuesta de `juegos_historicos` (6.5.E.1): la selección de Rust y la cobertura de su
 * escaneo. Los dos campos salen de la **misma** consulta de biblioteca.
 */
export interface JuegosHistoricos {
  /** Grupos con grabaciones o comparaciones, `instalacion === 'no_encontrado'` y asignación segura. */
  juegos: JuegoConDatos[];
  cobertura: CoberturaDeBibliotecaIpc;
  /** [UX-08] IDs que Rust no pudo cubrir mediante una ficha disponible. */
  ids_sin_ficha: string[];
}

export interface JuegoVisibleParaComparaciones {
  appid: number;
  nombre: string;
  clave: string | null;
}

/** Motivo por el que la presentación de un juego no se pudo resolver. */
export type MotivoSinResolucion =
  | 'sin_datos'
  | 'ambigua'
  | 'contradictoria'
  | 'identidad_sin_resolver';

/**
 * Qué datos del inventario se presentan en la ficha de un juego abierto.
 *
 * [F18-r4] Lo decide **Rust** (`presentacion_de_juego`): el frontend no compara claves ni
 * normaliza nombres, porque eso sería un segundo motor de identidad. Esta resolución sirve
 * solo para **presentar**: no autoriza a comparar ni a borrar nada.
 */
export type PresentacionDeJuego =
  | {
      resuelta: {
        clave: string;
        pruebas: number;
        comparaciones: number;
        ids_de_pruebas: string[];
        ids_de_comparaciones: string[];
        /** `true` si la asociación es nominal: solo advierte, no autoriza. */
        por_nombre: boolean;
      };
    }
  /**
   * [F19] El juego no tiene grupo propio en el inventario, pero algunas comparaciones se
   * pueden presentar como **históricas**: ambos participantes conservaron la misma identidad
   * observada. No hay clave de identidad ni acreditación; el frontend debe decirlo así.
   */
  | {
      historica: {
        appid: number | null;
        ids_de_comparaciones: string[];
      };
    }
  | { sin_resolucion: { motivo: MotivoSinResolucion } };

/**
 * Clave de identidad de un juego de la biblioteca, **tal como la calculó Rust**.
 *
 * [F18] El modal de pruebas necesita algo más que el AppID: un juego de Heroic o Lutris no
 * tiene AppID de Steam y aun así puede tener pruebas y comparaciones. Se devuelve la clave
 * que ya trae el juego (`juego_id`) cuando existe, y `steam:<appid>` cuando es de Steam, cuyo
 * AppID **es** la identidad.
 *
 * Aquí no se normaliza ningún nombre ni se concatena nada nuevo: se elige entre dos formas
 * que Rust ya emitió. Con AppID 0 y sin `juego_id` no hay identidad que ofrecer y se devuelve
 * `null`, en vez de fabricar una clave falsa que podría coincidir con la de otro juego.
 */
export function claveDeJuegoDeLaBiblioteca(juego: {
  appid: number;
  juego_id?: string;
}): string | null {
  if (juego.juego_id) return juego.juego_id;
  if (juego.appid > 0) return `steam:${juego.appid}`;
  return null;
}

/** Una comparación guardada, tal como la devuelve Rust. */
export interface SavedComparison {
  id: string;
  saved_at: string;
  game_name: string;
  before_fps: number;
  after_fps: number;
  fps_change_percent: number;
  comparison: BenchmarkComparison;
  /** Evaluación registrada al guardar. Ausente = no registrada (comparación histórica). */
  evaluacion?: EvaluacionPersistida | null;
  /**
   * Clasificación calculada por el backend al leer. Rust es la fuente de verdad: el
   * frontend la presenta, no la deduce.
   */
  estado_de_la_evaluacion?: EstadoDeLaEvaluacionLeida;
}

/**
 * Versión de la metodología de interpretación. Texto, no unión cerrada: un valor de una
 * versión futura (`v9`) tiene que poder conservarse tal cual.
 */
export type VersionDeInterpretacion = string;

/** Estado de una evaluación. Texto por el mismo motivo. */
export type CodigoDeEvaluacion = string;

/** Cómo se leyó la evaluación guardada. La decide el backend, no el frontend. */
export type EstadoDeLaEvaluacionLeida =
  | 'no_registrada'
  | 'soportada'
  | 'no_soportada'
  | 'malformada';

export type DireccionDeCambio = 'sube' | 'baja' | 'igual' | 'no_consta';

export type PreferenciaDeMetrica =
  | 'favor_de_candidata'
  | 'favor_de_referencia'
  | 'indistinto'
  | 'no_establecida';

export type CompatibilidadMetodologica = 'establecida' | 'no_establecida';

export interface IdDeBenchmark {
  id: string;
}

/** Apoyo estadístico de una grabación en una métrica (bloque A). */
export interface ApoyoDeMetrica {
  percentil?: {
    muestras: number;
    cola_nominal: number;
    observaciones_interpoladas: number;
    muestras_en_la_media?: number | null;
  } | null;
}

export interface EvaluacionDeMetrica {
  clave: string;
  antes?: number | null;
  despues?: number | null;
  diferencia?: number | null;
  diferencia_pct?: number | null;
  direccion: DireccionDeCambio;
  preferencia: PreferenciaDeMetrica;
  confianza?: CodigoDeEvaluacion | null;
  apoyo_referencia?: ApoyoDeMetrica | null;
  apoyo_candidata?: ApoyoDeMetrica | null;
  motivos?: CodigoDeEvaluacion[];
  limitaciones?: CodigoDeEvaluacion[];
}

export interface CondicionesDeComparacion {
  compatibilidad_metodologica: CompatibilidadMetodologica;
  margen_porcentaje?: number | null;
  ruido_combinado_porcentaje?: number | null;
  comandos_iguales?: boolean | null;
  variable_evaluada?: { codigo: string } | null;
  /**
   * Comparabilidad del hardware **declarado** por las dos grabaciones (C.1.C).
   *
   * Es la condición **efectiva** que calculó Rust, no lo que afirmó el llamador. Es
   * independiente de `compatibilidad_metodologica`: una cosa es cómo se calcularon las
   * cifras y otra en qué equipo se midieron.
   *
   * `null`/ausente significa **comprobación no registrada**: evaluaciones guardadas antes
   * de C.1.C, escritas cuando el campo todavía no existía. **No** es incompatibilidad ni un
   * `desconocido` evaluado, y no se rellena con el hardware actual.
   *
   * Que falte la instantánea **no** equivale a esto. Una evaluación V2 nueva sin
   * instantánea sí registra el campo, y lo que registra es `desconocido`: se evaluó la
   * condición y no se pudo acreditar. Los dos huecos se parecen y no son lo mismo — uno
   * dice «no consta que se comprobara», el otro «se comprobó y no se acreditó».
   */
  hardware_declarado?: EstadoDeComparabilidad | null;
}

/**
 * Declaración de qué variable de configuración se estaba midiendo.
 *
 * Opcional y **explícita**: si no se declara, la evaluación queda sin variable. No se
 * infiere del comando ni del nombre del perfil. Viaja **igual** en la vista previa y en
 * el guardado: si difieren, Rust rechaza el guardado por `significado_cambiado`.
 */
export interface VariableEvaluada {
  codigo: string;
}

/**
 * Lo que Rust devuelve al evaluar una comparación y lo que la interfaz debe devolver
 * intacto para guardarla.
 *
 * La comparación vivida **dentro** de la confirmación es deliberado: no existe un segundo
 * comando que devuelva la comparación sin evaluación.
 */
export interface ConfirmacionDeVistaPrevia {
  evaluacion: EvaluacionPersistida;
  comparacion: BenchmarkComparison;
}

/** Los cuatro motivos de rechazo que produce el motor. Códigos estables de `evaluacion.rs`. */
export type CodigoDeMotivoDeRechazo =
  | 'entradas_cambiadas'
  | 'significado_cambiado'
  | 'evaluacion_no_corresponde'
  | 'valor_no_persistible';

/**
 * Error del contrato IPC de comparación guardada.
 *
 * Tipado **por origen**: la interfaz elige qué hacer con el discriminante, nunca analizando
 * el texto de un mensaje. No es un formato en disco: los archivos no cambian.
 */
export type ErrorDeEvaluacion =
  | { tipo: 'confirmacion_rechazada'; motivo: CodigoDeMotivoDeRechazo | string }
  | { tipo: 'grabacion_inexistente'; mensaje: string }
  | { tipo: 'identificador_ambiguo'; mensaje: string }
  | { tipo: 'comparacion_ya_existente'; comparacion_id: string }
  // Rechazo de **dominio**: las dos grabaciones no se pueden comparar por su identidad.
  // No es un fallo de lectura ni de escritura. `mensaje` lo redacta Rust y las dos
  // superficies muestran ese texto; `situacion` es el código estable del motivo
  // (`identidad_pendiente`, `identidad_contradictoria`, `juegos_distintos`).
  | {
      tipo: 'identidad_no_comparable';
      situacion: string;
      mensaje: string;
    }
  | { tipo: 'lectura_fallida'; archivo: string; mensaje: string }
  | { tipo: 'escritura_fallida'; mensaje: string };

export interface EvaluacionPersistida {
  metodologia_interpretacion: VersionDeInterpretacion;
  evaluada_en: string;
  referencia: IdDeBenchmark;
  candidata: IdDeBenchmark;
  estado: CodigoDeEvaluacion;
  confianza: CodigoDeEvaluacion;
  metricas?: EvaluacionDeMetrica[];
  motivos?: CodigoDeEvaluacion[];
  limitaciones?: CodigoDeEvaluacion[];
  condiciones: CondicionesDeComparacion;
}

/** update_profile reutiliza los mismos campos salvo appid y gameName, que no cambia. */
/** Argumentos de save_benchmark: el propio benchmark ya calculado + metadatos. */
/**
 * Lo que la interfaz sabe de la configuración **de un juego concreto** al guardar.
 *
 * Todos los campos son opcionales: si el juego abierto no es el de la grabación se manda
 * `correspondeAlJuego: false` y el backend registra la configuración como desconocida.
 */
export interface ContextoDeCaptura {
  /** AppID real del juego de la prueba (no el `0` de las reglas genéricas). */
  appidReal?: number | null;
  comandoConfirmado?: string | null;
  revisionMotor?: number | null;
  opcionesSteam?: string | null;
  perfilId?: string | null;
  perfilNombre?: string | null;
  cambiosSinGuardar?: boolean | null;
  modoProton?: boolean | null;
  correspondeAlJuego: boolean;
}

export interface SaveBenchmarkPayload {
  benchmark: Benchmark;
  profileId: string;
  gameName: string;
  appid: number;
  launchCommand: string;
  /**
   * De dónde salió el comando. Se guarda con la prueba para poder auditarla después.
   * Opcional: si falta, el backend asume `desconocido`.
   */
  origenComando?: OrigenComando;
  /**
   * Opciones que **Steam** tenía configuradas (`localconfig.vdf`) al guardar la prueba.
   *
   * Es lo que de verdad se ejecutó, así que es el dato que responde «¿con qué argumento
   * hice esta prueba?». `launchCommand` es lo que Thoriapp proponía en su editor y puede
   * no coincidir. `null`/`undefined` = no se pudo leer; `''` es un dato real («sin
   * opciones»). Nunca se inventa.
   */
  steamCommand?: string | null;
  /**
   * Contexto de captura para la instantánea histórica (subfase 5.2).
   *
   * Va vacío cuando el editor tenía abierto otro juego que el de la grabación: es
   * preferible registrar la configuración como desconocida a atribuirle la de otro juego.
   */
  contexto?: ContextoDeCaptura | null;
  notes: string | null;
}

export type UpdateProfilePayload = Omit<SaveProfilePayload, 'appid' | 'gameName'>;

export const api = {
  // ---------- Hardware ----------
  getHardware: () => invoke<HardwareResponse>('get_hardware'),

  // ---------- Biblioteca ----------
  scanLibrary: () => invoke<Game[]>('scan_library'),
  scanExternalLaunchers: () => invoke<RawExternalGame[]>('scan_external_launchers'),
  /**
   * Igual que `scanExternalLaunchers`, pero además invalida la caché de catálogo del
   * motor de procesos: un juego recién instalado se reconoce sin esperar la
   * revalidación periódica. Es el botón de actualizar biblioteca.
   */
  refreshLibrary: () => invoke<RawExternalGame[]>('refresh_library'),
  /**
   * Reescaneo integral (INC-06.B.2): las cuatro fuentes con su cobertura. Sustituye a la
   * pareja `scan_external_launchers`/`refresh_library` en la interfaz cuando se conecte el
   * nuevo flujo; los comandos anteriores se conservan.
   */
  reescaneoDeBiblioteca: () => invoke<ReescaneoDeBibliotecaIpc>('reescaneo_de_biblioteca'),
  searchStore: (term: string) => invoke<Game[]>('search_store', { term }),

  /**
   * Opciones de lanzamiento que Steam tiene configuradas para un juego.
   *
   * Solo lectura. Devuelve `null` cuando no se puede saber (sin Steam, sin
   * `localconfig.vdf`, o el juego no aparece), que es **distinto** de Steam tenerlas
   * vacías (`opciones: ''`).
   */
  steamLaunchOptions: (appid: number) =>
    invoke<OpcionesSteam | null>('steam_launch_options', { appid }),

  /**
   * Analiza un comando y devuelve su modelo estructurado.
   *
   * El resultado se reenvía tal cual a `serializeLaunchCommand` y
   * `launchCommandStates`: el análisis y el comando del que sale tienen que ser los
   * mismos, o los índices apuntarían a otro sitio.
   */
  analyzeLaunchCommand: (command: string, appid: number, extras: string[] = []) =>
    invoke<AnalisisComando>('analyze_launch_command', { command, appid, extras }),

  /**
   * Estado de cada ajuste del catálogo respecto al comando (activo, inactivo, parcial,
   * ambiguo, conflicto). La UI lo pinta sin deducir nada.
   */
  launchCommandStates: (analisis: AnalisisComando, appid: number, extras: string[] = []) =>
    invoke<EstadoAjuste[]>('launch_command_states', { analisis, appid, extras }),

  /**
   * Catálogo efectivo con el índice real de cada ajuste.
   *
   * La interfaz **no** puede calcular estos índices por su cuenta: el catálogo del motor
   * salta las recomendaciones que ya están en el perfil del juego, y ese salto no se ve
   * desde aquí. Calcular `params.length + indexOf` desplazaba todos los índices posteriores
   * y el toggle escribía en otro ajuste.
   */
  catalogoDeAjustes: (appid: number, extras: string[] = []) =>
    invoke<{ indice: number; valor: string }[]>('catalogo_de_ajustes', { appid, extras }),

  /**
   * Traduce «quiero estos ajustes» a los cambios concretos, decidiendo en Rust qué sobra
   * y qué falta. TS no implementa esta comparación.
   */
  launchCommandChanges: (
    analisis: AnalisisComando,
    appid: number,
    activos: number[],
    extras: string[] = [],
  ) => invoke<CambioAjuste[]>('launch_command_changes', { analisis, appid, activos, extras }),

  /** Quita un argumento conservado, si el motor considera seguro hacerlo. */
  launchCommandRemoveSegment: (analisis: AnalisisComando, indice: number) =>
    invoke<ResultadoSerializacion>('launch_command_remove_segment', { analisis, indice }),

  /**
   * Aplica los cambios sobre el comando original.
   *
   * No lanza excepción cuando el motor no puede: devuelve `aplicado: false` con el motivo
   * y el comando original intacto, para poder conservar el último estado bueno.
   */
  serializeLaunchCommand: (
    analisis: AnalisisComando,
    appid: number,
    cambios: CambioAjuste[],
    extras: string[] = [],
  ) =>
    invoke<ResultadoSerializacion>('serialize_launch_command', {
      analisis,
      appid,
      cambios,
      extras,
    }),

  /**
   * Valida un comando para lanzar. Solo gramática y reglas soportadas por Thoriapp: no
   * garantiza que el juego arranque.
   */
  validateLaunchCommand: (command: string) =>
    invoke<null>('validate_launch_command', { command }),

  /**
   * Envoltorios conocidos por el sistema y por el catálogo.
   *
   * Rust es la única fuente de verdad desde la fase 2: el frontend pregunta en vez de
   * mantener una copia que se pueda quedar corta (ese fue el bug de `prime-run`,
   * `vkbasalt`, `obs-gamecapture`, `game-performance` y `scx_lavd`, que acababan DETRÁS de
   * `%command%` como si fueran argumentos del juego).
   */
  knownWrappers: () => invoke<string[]>('known_wrappers'),

  /**
   * Igual que `steamLaunchOptions`, pero para una grabación.
   *
   * El AppID de un CSV de MangoHud llega a 0 (el fichero no lo trae), así que el backend lo
   * resuelve por nombre contra la biblioteca instalada de Steam. Devuelve `null` solo
   * cuando no se puede saber nada.
   */
  steamLaunchOptionsParaJuego: (juego: { appid?: number | null; gameName?: string | null }) =>
    invoke<OpcionesSteam | null>('steam_launch_options_para_juego', {
      appid: juego.appid || null,
      gameName: juego.gameName || null,
    }),

  /**
   * Carátula que el launcher guarda en disco (Lutris, Heroic, Heronite),
   * devuelta como data URI base64 lista para un <img>. `null` si no tiene.
   */
  getLocalCover: (
    launcher: string,
    appid?: number | null,
    key?: string | null,
    runner?: string | null
  ) =>
    invoke<string | null>('get_local_cover', {
      launcher,
      appid: appid ?? null,
      key: key ?? null,
      runner: runner ?? null,
    }),

  /** Texto de diagnóstico: qué carpetas de carátulas existen y qué archivos hay. */
  diagnoseCovers: () => invoke<string>('diagnose_covers'),

  // ---------- Juego / reglas ----------
  getRules: (appid: number) => invoke<GameRules>('get_rules', { appid }),
  /**
   * Requisitos de Steam frente al hardware de esta máquina. `installPath` solo
   * sirve para medir el espacio libre en la partición correcta.
   */
  getRequirements: (appid: number, installPath?: string | null) =>
    invoke<RequirementsReport>('get_requirements', {
      appid,
      installPath: installPath ?? null,
    }),
  gameInfo: (appid: number) => invoke<GameInfo>('game_info', { appid }),
  detectEngine: (appid: number, gameName: string, installPath?: string | null) =>
    invoke<GameEngine | null>('detect_engine', {
      appid,
      gameName,
      installPath: installPath ?? null,
    }),
  /**
   * Parámetros recomendados para el motor, ya filtrados por la GPU.
   *
   * El nombre de la GPU es obligatorio en la práctica: sin él no se sabe si la
   * tarjeta aguanta ray tracing y los parámetros que lo activan (`VKD3D_CONFIG=dxr`)
   * se quedan fuera. Pasar `null` es la opción segura, no la completa.
   */
  getEngineRecommendations: (engine: GameEngine, gpuName?: string | null) =>
    invoke<string[]>('get_engine_recommendations_for_gpu', {
      engine,
      gpuName: gpuName ?? null,
    }),
  getCommunityRecommendations: (hwTags: string[]) =>
    invoke<CommunityRecommendation[]>('get_community_recommendations', { hwTags }),

  // ---------- Perfiles ----------
  /**
   * Todos los perfiles, con su identidad derivada por Rust.
   *
   * Devuelve `PerfilParaUi` y no `Profile[]` porque el frontend necesita `juego_id` (la
   * clave canónica que calcula Rust) y `id_ambiguo` para no operar sobre un id repetido.
   * Los dos son derivados: no se guardan en disco.
   */
  loadProfiles: () => invoke<PerfilParaUi[]>('load_profiles'),
  /**
   * Rust recibe los campos como argumentos planos. Pasar el objeto anidado bajo
   * una sola clave hace que Tauri no encuentre `name` ni el resto y devuelva
   * «invalid args», así que los campos se envían aplanados uno a uno.
   */
  saveProfile: (p: SaveProfilePayload) =>
    invoke<Profile>('save_profile', {
      juego: p.juego,
      name: p.name,
      appid: p.appid,
      gameName: p.gameName,
      enabledParams: p.enabledParams,
      selectedCommunityRecs: p.selectedCommunityRecs,
      selectedEngineRecs: p.selectedEngineRecs,
      forceProton: p.forceProton,
      // Heredado: el formato persistido lo conserva y siempre va en `false`.
      expertMode: p.expertMode ?? false,
      manualCommand: p.manualCommand,
      useManualCommand: p.useManualCommand,
      notes: p.notes,
      command: p.command,
    }),
  updateProfile: (profileId: string, p: UpdateProfilePayload) =>
    invoke<Profile>('update_profile', {
      profileId,
      juego: p.juego,
      name: p.name,
      enabledParams: p.enabledParams,
      selectedCommunityRecs: p.selectedCommunityRecs,
      selectedEngineRecs: p.selectedEngineRecs,
      forceProton: p.forceProton,
      // Heredado: el formato persistido lo conserva y siempre va en `false`.
      expertMode: p.expertMode ?? false,
      manualCommand: p.manualCommand,
      useManualCommand: p.useManualCommand,
      notes: p.notes,
      command: p.command,
    }),
  /**
   * Comprueba en Rust que un perfil se puede cargar en este juego y devuelve el perfil
   * validado. Es la puerta de la carga: el frontend no decide por su cuenta si el perfil es
   * de este juego, si es ambiguo o si tiene identidad.
   */
  /**
   * Borra **todos** los perfiles de un juego, en una sola transacción de Rust.
   *
   * Se envía la identidad **estructurada** (no una clave ni un appid) y cuántos perfiles se
   * le mostraron al usuario al confirmar: Rust comprueba dentro de la misma transacción que
   * el conjunto sigue coincidiendo y aborta si cambió. Devuelve lo que borró de verdad.
   */
  /**
   * Borra todos los perfiles de un juego.
   *
   * `idsConfirmados` es el conjunto **exacto** que el usuario vio al confirmar, no un
   * recuento: Rust aborta si el conjunto actual difiere, aunque tenga el mismo tamaño.
   */
  borrarPerfilesSinAsociacion: (idsConfirmados: string[]) =>
    invoke<Omit<PerfilesBorrados, 'juego_id'>>('borrar_perfiles_sin_asociacion', { idsConfirmados }),
  borrarPerfilesDelJuego: (juego: IdentidadDeJuego, idsConfirmados: string[]) =>
    invoke<PerfilesBorrados>('borrar_perfiles_del_juego', { juego, idsConfirmados }),

  validarCargaDePerfil: (profileId: string, juego: IdentidadDeJuego) =>
    invoke<PerfilParaUi>('validar_carga_de_perfil', { profileId, juego }),
  deleteProfile: (profileId: string) => invoke<void>('delete_profile', { profileId }),
  reorderProfiles: (profileIds: string[]) => invoke<void>('reorder_profiles', { profileIds }),
  exportProfile: (profileId: string, path: string) =>
    invoke<string>('export_profile', { profileId, path }),
  exportAllProfiles: (path: string) => invoke<string>('export_all_profiles', { path }),
  importProfileFromText: (content: string) =>
    invoke<Profile[]>('import_profile_from_text', { content }),
  /**
   * Mira qué se importaría, SIN escribir nada.
   *
   * Se llama antes de `importProfileFromText` para poder enseñar el resultado y
   * que el usuario confirme. La importación real solo corre si acepta.
   */
  previewImportProfile: (content: string) =>
    invoke<ImportPreview>('preview_import_profile', { content }),

  // ---------- Pruebas de rendimiento ----------
  loadBenchmarks: () => invoke<Benchmark[]>('load_benchmarks'),
  /**
   * Grabaciones de un juego.
   *
   * `gameName` hace falta de verdad: las grabaciones antiguas tienen `appid: 0` (MangoHud
   * no escribe el AppID en su CSV) y solo se identifican por nombre. Mandando solo el
   * appid, la ventana «Pruebas del juego» decía que no había pruebas aunque las hubiera.
   */
  loadBenchmarksForGame: (juego: { appid: number; gameName?: string }) =>
    invoke<Benchmark[]>('load_benchmarks_for_game', {
      appid: juego.appid,
      gameName: juego.gameName ?? null,
    }),

  /**
   * Grabaciones que Rust considera **del mismo juego** que la más reciente.
   *
   * La pestaña general enseña el historial de todos los juegos y hay que comparar dentro
   * de uno. El grupo lo decide Rust con la regla única del módulo: deducirlo aquí sería
   * una segunda política de identidad, y más estricta (partiría «Deskrawl» y
   * «Deskrawl: Idle ARPG», o descartaría pruebas antiguas sin AppID).
   */
  benchmarksDelMismoJuego: (historial: Benchmark[]) =>
    invoke<Benchmark[]>('benchmarks_del_mismo_juego', { historial }),

  /**
   * Juegos del historial, cada uno con sus grabaciones.
   *
   * Lo agrupa Rust con la **misma** regla de identidad del resto del módulo. Deducir aquí
   * los juegos sería una segunda política, y más estricta: partiría «Deskrawl» y
   * «Deskrawl: Idle ARPG», o dejaría fuera pruebas antiguas sin AppID.
   */
  juegosDelHistorial: (historial: Benchmark[]) =>
    invoke<JuegoDelHistorial[]>('juegos_del_historial', { historial }),
  /**
   * Identidad efectiva de cada grabación, por `id`, resuelta en Rust.
   *
   * Existe para que la ficha pueda avisar de una identidad pendiente sin reimplementar la
   * política en TypeScript y sin reescribir `benchmarks.json`.
   */
  identidadesDelHistorial: (historial: Benchmark[]) =>
    invoke<Record<string, IdentidadParaFicha>>('identidades_del_historial', { historial }),
  analyzeMangohudLog: (logPath: string, warmupSeconds: number) =>
    invoke<Benchmark>('analyze_mangohud_log_command', { logPath, warmupSeconds }),
  saveBenchmark: (p: SaveBenchmarkPayload) =>
    // Devuelve el **desenlace del guardado**, no la grabación: Rust distingue guardada,
    // duplicada y fuera de retención (`ResultadoDeGuardado`). Un fallo técnico llega como
    // rechazo de la promesa, no como un cuarto estado. El wrapper no transforma nada.
    invoke<ResultadoDeGuardado>('save_benchmark', {
      benchmark: p.benchmark,
      profileId: p.profileId,
      gameName: p.gameName,
      appid: p.appid,
      launchCommand: p.launchCommand,
      origenComando: p.origenComando ?? 'desconocido',
      steamCommand: p.steamCommand ?? null,
      notes: p.notes,
      contexto: p.contexto ?? null,
    }),
  /**
   * Último comando registrado de verdad en una prueba de este juego.
   *
   * Se usa cuando la grabación es de un juego que no está abierto: sin esto, la prueba se
   * guardaría sin comando aunque Thoriapp lo tuviera apuntado de antes. `null` = no hay
   * dato; no se inventa.
   *
   * El nombre hace falta porque `appid` llega a 0 al analizar un CSV (MangoHud no lo
   * escribe en el fichero): el nombre del juego es la única identidad disponible.
   */
  ultimoComandoRegistrado: (juego: { appid: number; gameName: string }) =>
    invoke<string | null>('ultimo_comando_registrado', {
      appid: juego.appid || null,
      gameName: juego.gameName || null,
    }),
  deleteBenchmark: (benchmarkId: string) => invoke<void>('delete_benchmark', { benchmarkId }),
  /**
   * Borra solo el historial de un juego.
   *
   * `deleteAllBenchmarks` vacía la lista entera: desde la ficha de un juego eso se
   * llevaría por delante las pruebas de todos los demás. Devuelve cuántas se borraron.
   */
  deleteBenchmarksForGame: (juego: { appid: number; gameName: string }) =>
    invoke<number>('delete_benchmarks_for_game', {
      appid: juego.appid || 0,
      gameName: juego.gameName || '',
    }),
  deleteAllBenchmarks: () => invoke<void>('delete_all_benchmarks'),
  /**
   * Vista previa **evaluada** de dos grabaciones: el único camino a una comparación
   * individual. Devuelve la evaluación y la comparación juntas.
   *
   * Rechaza con `ErrorDeEvaluacion` si un identificador falta o es ambiguo.
   */
  compareBenchmarksEvaluada: (
    baselineId: string,
    testId: string,
    variable: VariableEvaluada | null,
  ) =>
    invoke<ConfirmacionDeVistaPrevia>('compare_benchmarks_evaluada', {
      baselineId,
      testId,
      variable,
    }),
  /**
   * Guarda una comparación **con la evaluación confirmada**. Rust relee, recalcula y
   * comprueba que la confirmación sigue siendo válida antes de escribir.
   *
   * `variable` tiene que ser la misma con la que se pidió la vista previa; si no, se
   * rechaza con `significado_cambiado`.
   */
  saveComparisonEvaluada: (
    confirmacion: ConfirmacionDeVistaPrevia,
    variable: VariableEvaluada | null,
  ) =>
    invoke<SavedComparison>('save_comparison_evaluada', { confirmacion, variable }),

  // ---------- Utilidades ----------
  openUrl: (url: string) => invoke<void>('open_url', { url }),
  detectMangohudLogPath: () => invoke<string>('detect_mangohud_log_path'),
  checkMangohudInstalled: () => invoke<boolean>('check_mangohud_installed'),
  /** Qué wrappers, capas Vulkan y sandbox hay de verdad en la máquina. */
  getRuntimeEnv: () => invoke<RuntimeEnv>('get_runtime_env_command'),
  /** Anti-cheat del juego según AreWeAntiCheatYet (caché de 24 h en el backend). */
  getAnticheatInfo: (appid: number) => invoke<AntiCheatReport>('get_anticheat_info', { appid }),
  /**
   * Reportes de Proton Pulse de ESTE juego, filtrados por la GPU del equipo.
   *
   * `null` = el juego no tiene reportes (o es de otro launcher, sin appid). El
   * filtro por hardware se hace en Rust a partir del nombre de la GPU: pasar
   * `null` deja todos los vendors mezclados, que es lo que NO se quiere.
   */
  getProtonPulseReports: (appid: number, gpu?: string | null) =>
    invoke<ProtonPulseSummary | null>('get_proton_pulse_reports', {
      appid,
      gpu: gpu ?? null,
    }),
  /** Caché de shaders del juego en disco (solo recorre directorios, no lanza nada). */
  getShaderCache: (appid: number) => invoke<ShaderCache>('get_shader_cache', { appid }),
  getMangohudLogDuration: () => invoke<number>('get_mangohud_log_duration'),
  setMangohudLogDuration: (seconds: number) =>
    invoke<number>('set_mangohud_log_duration', { seconds }),
  /** Deshace el último cambio de log_duration desde la copia .thoriapp.bak. */
  restoreMangohudConf: () => invoke<number>('restore_mangohud_conf'),
  /**
   * Compara dos grupos de grabaciones.
   *
   * Devuelve **las métricas y la evaluación del conjunto**: el estado global
   * (`favorable`, `mixto`, `parcial`…) lo decide Rust y esta capa solo lo transporta.
   * Reconstruirlo aquí a partir de los números sería duplicar la autoridad del veredicto.
   *
   * `variable` es la que **declara** el usuario. Sin declaración queda desconocida; no se
   * infiere del comando ni del perfil. Rechaza con `FallaDeGrupo`, que trae el
   * discriminante tipado (no hay que analizar el texto).
   */
  compareBenchmarkGroups: (
    antesIds: string[],
    despuesIds: string[],
    variable?: { codigo: string } | null
  ) =>
    invoke<ResultadoDeGrupos>('compare_benchmark_groups', {
      antesIds,
      despuesIds,
      variable: variable ?? null,
    }),
  /** ¿Esta ruta de CSV ya está guardada en el historial? */
  isLogAlreadySaved: (logPath: string) =>
    invoke<boolean>('is_log_already_saved', { logPath }),
  /** Grabaciones nuevas (ya cerradas) que Thoriapp todavía no conoce. */
  scanNewMangohudLogs: (folder: string) =>
    invoke<FinishedLog[]>('scan_new_mangohud_logs', { folder }),
  /** Todas las grabaciones cerradas de la carpeta, procesadas o no. */
  listMangohudLogs: (folder: string) =>
    invoke<FinishedLog[]>('list_mangohud_logs', { folder }),
  markLogsProcessed: (paths: string[]) =>
    invoke<void>('mark_logs_processed', { paths }),
  processedLogsCount: () => invoke<number>('processed_logs_count'),
  /** Estado de la recogida automática para esta carpeta. No escribe nada. */
  estadoRecogida: (folder: string | null) =>
    invoke<EstadoDeRecogida>('estado_recogida', { folder }),
  /**
   * Decide la preferencia la **primera** vez (inicialización / migración).
   *
   * `heredada` es la clave de `localStorage` de versiones anteriores: `null` = no había
   * clave, `true`/`false` = elección explícita. Rust la aplica **solo** si todavía no tiene
   * una decisión persistida; si la tiene, la suya prevalece.
   *
   * No es lo mismo que `configurarRecogida`: aquello es una orden del usuario, esto es
   * arrancar sabiendo lo que había antes.
   */
  inicializarRecogida: (folder: string | null, heredada: boolean | null) =>
    invoke<EstadoDeRecogida>('inicializar_recogida', { folder, heredada }),
  /**
   * Enciende o apaga la recogida: orden **explícita** del usuario.
   *
   * Rust decide la referencia (qué grabaciones ya existían) y la persiste antes de que se
   * empiece a sondear. Reactivar tras apagar excluye lo grabado durante el periodo apagado;
   * reiniciar con la recogida activa no resiembra.
   */
  configurarRecogida: (folder: string, activo: boolean) =>
    invoke<EstadoDeRecogida>('configurar_recogida', { folder, activo }),
  loadComparisons: () => invoke<SavedComparison[]>('load_comparisons'),
  /**
   * Juegos con datos conservados, resueltos por Rust (6.5.B.3).
   *
   * Reúne historial, comparaciones guardadas y perfiles, e incluye los registros que no se
   * pudieron asignar (`asignacionSegura: false`), para que ninguno quede inalcanzable.
   */
  inventarioDeDatos: () => invoke<JuegoConDatos[]>('inventario_de_datos'),
  /**
   * [6.5.E.1 / UX-08] Juegos **no detectados** que conservan grabaciones o comparaciones.
   *
   * La selección la decide Rust (`juegos_historicos_de`); el frontend no filtra ni compara
   * identidades. `cobertura` describe el escaneo del que salió la lista: `parcial` avisa de
   * que un juego instalado podría estar ahí, `no_disponible` de que no se pudo mirar.
   *
   * Realiza **un** escaneo de biblioteca. No se llama al arrancar.
   */
  juegosHistoricos: (juegosVisibles: JuegoVisibleParaComparaciones[]) =>
    invoke<JuegosHistoricos>('juegos_historicos', { juegosVisibles }),
  /**
   * [6.5.E.1.r1 / A04] Grabaciones **concretas** del historial de un grupo histórico.
   *
   * La biblioteca cuenta lo que hay en disco, pero `load_benchmarks` recorta con
   * `trim_history` antes de devolver. En un archivo legado con más grabaciones que el límite
   * de retención, los ids que publica el inventario no aparecerían nunca y la vista los daría
   * por desaparecidos. Este lector devuelve exactamente los ids pedidos, **sin recortar**.
   *
   * No resuelve identidad: los ids vienen ya decididos por Rust (`idsDePruebas`). Si dos
   * grabaciones persistidas comparten id, devuelve **ambas**; `proyectarPruebas` detecta la
   * inconsistencia y no la pinta. Propaga el error de lectura: nunca devuelve `[]` ante un
   * archivo corrupto. No escribe ni escanea.
   */
  loadBenchmarksHistoricos: (ids: string[]) =>
    invoke<Benchmark[]>('load_benchmarks_historicos', { ids }),
  /** [F18-r4] Resolución de presentación del juego abierto. La decide Rust. */
  presentacionDeJuego: (args: {
    appid: number;
    nombre: string;
    clave: string | null;
  }) => invoke<PresentacionDeJuego>('presentacion_de_juego', args),
  deleteComparison: (comparisonId: string) =>
    invoke<void>('delete_comparison', { comparisonId }),
  deleteAllComparisons: () => invoke<void>('delete_all_comparisons'),
  // ---- Sesiones de ejecución (subfase 5.3) ----
  /** Qué está haciendo el observador de procesos, y su coste medido. */
  estadoObservador: () => invoke<EstadoObservador>('estado_observador'),
  /** Aplica el cambio en memoria; rechaza con ErrorPreferenciaObservador si no se guardó.
   * Consultar estadoObservador después, incluso si falla el IPC. */
  configurarObservador: (activo: boolean) =>
    invoke<boolean>('configurar_observador', { activo }),
  listarSesiones: () => invoke<SesionDeEjecucion[]>('listar_sesiones'),
  /** Sesión de una prueba guardada, si sigue existiendo. `null` es una respuesta válida. */
  sesionDeBenchmark: (benchmarkId: string) =>
    invoke<SesionDeEjecucion | null>('sesion_de_benchmark', { benchmarkId }),
  /** Asigna a mano el juego de una sesión que no se pudo identificar. */
  asignarJuegoASesion: (sesionId: string, appid: number, nombre: string) =>
    invoke<void>('asignar_juego_a_sesion', { sesionId, appid, nombre }),
  /** Qué juego mirar en `/proc`. No es evidencia de identidad. */
  fijarPistaDeJuego: (nombre: string | null) =>
    invoke<void>('fijar_pista_de_juego', { nombre }),
  /** Guarda la configuración vigente para capturarla con su instante si hay juego vivo. */
  fijarConfiguracionDeSesion: (cfg: {
    comando: string | null;
    procedencia: string | null;
    perfil: string | null;
    opcionesSteam: string | null;
    // Juego al que pertenece la foto (C.1.B). `null` = no hay ficha abierta o el motor aún
    // no ha confirmado: la configuración se guarda sin identidad y no se aplica a ninguna
    // sesión, en vez de aplicarse a la primera que aparezca.
    appid?: number | null;
    gameName?: string | null;
    // Modo «Probar con Proton» **configurado** (C.1.B): es lo que el toggle dice, no lo que
    // el proceso demuestre. `null`/ausente = no consta; nunca se convierte en `false`.
    modoProton?: boolean | null;
    // ¿Había cambios sin guardar respecto al perfil cargado? `null`/ausente = no consta.
    cambiosSinGuardar?: boolean | null;
  }) => invoke<void>('fijar_configuracion_de_sesion', cfg),
};

export type Api = typeof api;
