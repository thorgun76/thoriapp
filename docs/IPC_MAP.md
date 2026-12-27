# Índice de comandos IPC

Frontera Rust ↔ interfaz de Thoriapp. **Completo pero sin firmas**: dice qué comando existe,
dónde se registra y qué método lo invoca, no cómo se usa. Consulta este fichero solo cuando
toques la frontera IPC; para navegar por funcionalidad usa `docs/CODE_MAP.md`.

**Recuentos verificados sobre el árbol de trabajo de INC-06.C.5** (cambios de 6.5.E.1 e INC-06
sin commitear sobre `bb7883b`; recuento rehecho en C.5). El código es la fuente de verdad: si
algo no coincide, gana el código y se corrige aquí en el mismo cambio.

| Concepto | Cifra | Definición exacta |
|---|---|---|
| Comandos **declarados** | **84** | Funciones con `#[tauri::command]` en `src-tauri/src/` |
| Comandos **registrados** | **84** | Entradas de `main.rs::generate_handler!` |
| Comandos **invocados desde TypeScript** | **81** | Nombres distintos pasados a `invoke(...)` en `src/lib/api.ts` |
| Registrados **sin invocación** TypeScript | **3** | Excepciones verificadas más abajo |
| Wrappers de `api.ts` **sin consumidor de aplicación** | **10** | Métodos de nivel superior de `api.ts` que ninguna otra parte de `src/` usa fuera de un comentario |

**Recuento sobre el código (INC-06.B.1-r1 · B27), verificado con dos métodos.** Declarados:
`#[tauri::command]` por fichero → `main.rs` 36, `benchmarks.rs` 26, `profiles.rs` 11,
`log_watcher.rs` 7, `anticheat.rs` 1, `preflight.rs` 1, `proton_pulse.rs` 1, `shaders.rs` 1 =
**84**. Registrados: entradas de `generate_handler!` → 36 de `main.rs` + 26 `benchmarks::` + 11
`profiles::` + 7 `log_watcher::` + 1 cada uno de `anticheat::`, `preflight::`,
`proton_pulse::`, `shaders::` = **84**; el mismo conjunto de nombres que los declarados.
Invocados: `src/lib/api.ts` tiene 81 llamadas `invoke(...)` con 81 nombres distintos → **81**.
Las cifras cuadran: **84 = 81 + 3** (las tres excepciones listadas abajo) y **81 llamadas =
81 comandos invocados**, ninguno invocado sin estar registrado. El incremento de 79/75 a 84/81
desde `5071755` son cinco comandos: `reescaneo_de_biblioteca` (INC-06.B.1, **con método desde
INC-06.B.2**: `api.reescaneoDeBiblioteca`) y los cuatro de 6.5.E.1 (`juegos_historicos`,
`load_benchmarks_historicos`, y los dos comandos históricos que ya tenían método).
**Corrección de INC-06.C.5 (C4-A02):** el recuento de B.1-r1 («80 invocados, 4 excepciones»,
con `reescaneo_de_biblioteca` como excepción sin método) describía solo el backend; con la
integración B.2 el comando tiene wrapper y deja de ser excepción.

**Corrección de un recuento anterior.** Durante C.1.D.5 se documentó «74 invocados, 5
excepciones» incluyendo `identidades_del_historial` entre ellas. Era **falso**: ese comando
**tiene wrapper** (`api.ts:565-566`) que invoca `'identidades_del_historial'`, y está
registrado en `main.rs`. El error vino de una regex que se detenía en el primer `>` de
`invoke<Record<string, IdentidadParaFicha>>(...)`, con genéricos anidados. El conjunto correcto
es **75 / 4**, verificado con dos métodos distintos.

**No se confunden dos cosas distintas**: que un comando **no tenga wrapper** en `api.ts` (**3**
casos: las tres excepciones listadas) no es lo mismo que un wrapper **sin consumidor** en la
aplicación (**10** casos, listados en la sección final). Los primeros nunca se invocan desde
TypeScript; los segundos existen y pueden invocarse, pero hoy ninguna pantalla los usa.

Un comando nuevo requiere tocar **tres** sitios: la función con `#[tauri::command]`, la lista
de `generate_handler!` en `main.rs`, y un método en `src/lib/api.ts`.

**C.1.D.2 — dos comandos de comparación, un solo gesto.** La interfaz tiene **una** selección
y **un** botón «Comparar», pero hay dos comandos y no se sustituyen entre sí:
`compare_benchmarks_evaluada` (pareja **1+1**) y `compare_benchmark_groups` (composición
**mayor**). `useComparacionUnificada.operacionDeSeleccion` elige cuál según la cardinalidad;
una pareja nunca se manda al motor de grupos. El guardado solo existe para la pareja
(`save_comparison_evaluada`), y recibe la **confirmación exacta** ya presentada, no una
reevaluación. Contratos cubiertos por `benchmarks.rs::pruebas_contrato_selector_unificado`.

### main.rs (36)

| Comando | Método en `api.ts` |
|---|---|
| `get_hardware` | `getHardware` |
| `get_rules` | `getRules` |
| `get_requirements` | `getRequirements` |
| `scan_library` | `scanLibrary` |
| `search_store` | `searchStore` |
| `scan_external_launchers` | `scanExternalLaunchers` |
| `refresh_library` | `refreshLibrary` |
| `get_local_cover` | `getLocalCover` |
| `diagnose_covers` | `diagnoseCovers` |
| `steam_launch_options` | `steamLaunchOptions` |
| `steam_launch_options_para_juego` | `steamLaunchOptionsParaJuego` |
| `game_info` | `gameInfo` |
| `analyze_log` | **—** (excepción 1) |
| `open_url` | `openUrl` |
| `detect_engine` | `detectEngine` |
| `get_engine_recommendations` | **—** (excepción 2) |
| `get_engine_recommendations_for_gpu` | `getEngineRecommendations` |
| `get_community_recommendations` | `getCommunityRecommendations` |
| `catalogo_de_ajustes` | `catalogoDeAjustes` |
| `analyze_launch_command` | `analyzeLaunchCommand` |
| `serialize_launch_command` | `serializeLaunchCommand` |
| `validate_launch_command` | `validateLaunchCommand` |
| `launch_command_states` | `launchCommandStates` |
| `launch_command_changes` | `launchCommandChanges` |
| `launch_command_remove_segment` | `launchCommandRemoveSegment` |
| `escape_launch_value` | **—** (excepción 3) |
| `known_wrappers` | `knownWrappers` |
| `compare_benchmark_groups` | `compareBenchmarkGroups` |
| `estado_observador` | `estadoObservador` |
| `configurar_observador` | `configurarObservador` |
| `listar_sesiones` | `listarSesiones` |
| `sesion_de_benchmark` | `sesionDeBenchmark` |
| `asignar_juego_a_sesion` | `asignarJuegoASesion` |
| `fijar_pista_de_juego` | `fijarPistaDeJuego` |
| `fijar_configuracion_de_sesion` | `fijarConfiguracionDeSesion` |

### benchmarks.rs (26)

| Comando | Método en `api.ts` |
|---|---|
| `save_benchmark` | `saveBenchmark` |
| `load_benchmarks` | `loadBenchmarks` |
| `load_benchmarks_for_game` | `loadBenchmarksForGame` |
| `benchmarks_del_mismo_juego` | `benchmarksDelMismoJuego` |
| `juegos_del_historial` | `juegosDelHistorial` |
| `inventario_de_datos` | `inventarioDeDatos` |
| `juegos_historicos` | `juegosHistoricos` (UX-08: recibe fichas visibles, devuelve juegos, cobertura e IDs sin ficha) |
| `load_benchmarks_historicos` | `loadBenchmarksHistoricos` |
| `presentacion_de_juego` | `presentacionDeJuego` |
| `is_log_already_saved` | `isLogAlreadySaved` |
| `delete_benchmark` | `deleteBenchmark` |
| `delete_benchmarks_for_game` | `deleteBenchmarksForGame` |
| `delete_all_benchmarks` | `deleteAllBenchmarks` |
| `ultimo_comando_registrado` | `ultimoComandoRegistrado` |
| `analyze_mangohud_log_command` | `analyzeMangohudLog` |
| `detect_mangohud_log_path` | `detectMangohudLogPath` |
| `check_mangohud_installed` | `checkMangohudInstalled` |
| `get_mangohud_log_duration` | `getMangohudLogDuration` |
| `set_mangohud_log_duration` | `setMangohudLogDuration` |
| `restore_mangohud_conf` | `restoreMangohudConf` |
| `identidades_del_historial` | `identidadesDelHistorial` |
| `compare_benchmarks_evaluada` | `compareBenchmarksEvaluada` |
| `save_comparison_evaluada` | `saveComparisonEvaluada` |
| `load_comparisons` | `loadComparisons` |
| `delete_comparison` | `deleteComparison` |
| `delete_all_comparisons` | `deleteAllComparisons` |

### profiles.rs (11)

`save_profile` → `saveProfile` · `load_profiles` → `loadProfiles` ·
`validar_carga_de_perfil` → `validarCargaDePerfil` · `update_profile` → `updateProfile` ·
`delete_profile` → `deleteProfile` · `borrar_perfiles_del_juego` →
`borrarPerfilesDelJuego` · `borrar_perfiles_sin_asociacion` → `borrarPerfilesSinAsociacion` · `reorder_profiles` → `reorderProfiles` ·
`export_profile` → `exportProfile` · `export_all_profiles` → `exportAllProfiles` ·
`import_profile_from_text` → `importProfileFromText` · `preview_import_profile` →
`previewImportProfile`.

**Forma de la respuesta** (donde estaba el defecto IPC-01/03): `load_profiles` y
`validar_carga_de_perfil` devuelven `PerfilParaUi` = `{ perfil, juego_id, id_ambiguo }`, mientras
que `save_profile` y `update_profile` devuelven un **`Profile` plano**
(`Result<Profile, String>` en Rust), **sin** envoltura. Tipar el guardado como `PerfilParaUi`
compila y revienta en ejecución al leer `guardado.perfil.id`. En TS: `api.saveProfile` y
`api.updateProfile` son `invoke<Profile>`.

`borrar_perfiles_del_juego` borra todos los perfiles de un juego en **una** transacción:
recibe la identidad estructurada y el **conjunto exacto** de ids confirmados (`idsConfirmados`
en TS, `ids_confirmados` en Rust) y aborta si el conjunto actual difiere —aunque tenga el
mismo tamaño—, si la solicitud trae ids repetidos o si llega vacía. La ambigüedad de ids se
evalúa solo sobre los perfiles de ese juego. Devuelve `PerfilesBorrados` con
`ids_eliminados`. `reorder_profiles` sigue existiendo en Rust pero la interfaz **ya no lo llama**: se
retiró el arrastre, y el orden de los perfiles dentro de un grupo es el de la colección.

### Otros módulos (11)

| Comando | Módulo | Método en `api.ts` |
|---|---|---|
| `scan_new_mangohud_logs` | `log_watcher.rs` | `scanNewMangohudLogs` |
| `list_mangohud_logs` | `log_watcher.rs` | `listMangohudLogs` |
| `mark_logs_processed` | `log_watcher.rs` | `markLogsProcessed` |
| `processed_logs_count` | `log_watcher.rs` | `processedLogsCount` |
| `estado_recogida` | `log_watcher.rs` | `estadoRecogida` |
| `configurar_recogida` | `log_watcher.rs` | `configurarRecogida` |
| `inicializar_recogida` | `log_watcher.rs` | `inicializarRecogida` |
| `get_shader_cache` | `shaders.rs` | `getShaderCache` |
| `get_anticheat_info` | `anticheat.rs` | `getAnticheatInfo` |
| `get_proton_pulse_reports` | `proton_pulse.rs` | `getProtonPulseReports` |
| `get_runtime_env_command` | `preflight.rs` | `getRuntimeEnv` |

### Recogida automática (C.1.D.1.C)

`forget_processed_logs` **se eliminó** (comando y método): borraba el registro de vistas y
cualquier llamada habría provocado una reimportación masiva. No tenía consumidores.

| Comando | Argumentos | Devuelve |
|---|---|---|
| `estado_recogida` | `folder?: string \| null` | `EstadoDeRecogida` |
| `inicializar_recogida` | `folder?: string \| null`, `heredada?: boolean \| null` | `EstadoDeRecogida` |
| `configurar_recogida` | `folder: string`, `activo: boolean` | `EstadoDeRecogida` |

`EstadoDeRecogida` **no** lleva `#[serde(rename_all)]`: el JSON usa los nombres del struct,
`activo`, `decidido`, `referencia_vigente`, `suspendida`, más los opcionales **`detalle`** y
**`corrupto`** (C.1.D.4), ambos con `skip_serializing_if` —ausentes cuando no hay suspensión,
lo que los hace distinguibles de una cadena vacía—. El tipo TypeScript declara el nombre
**serializado** (`referencia_vigente`), no una traducción a camelCase: un alias ocultaría una
divergencia futura en vez de exponerla. **La decisión es de Rust**: el frontend consume estos
campos, no deduce ninguno a partir de `localStorage`.

**Inicializar no es configurar.** `inicializar_recogida` aplica la preferencia heredada de
otra versión (`heredada`: `null` = no había clave, `true`/`false` = elección explícita) **solo**
si Rust no tiene decisión propia, y establece referencia si va a quedar activa. Es lo que se
llama al arrancar y al cambiar de carpeta. `configurar_recogida` es la orden explícita del
usuario y no transporta la preferencia heredada.

Tabla de decisión de `inicializar_recogida`:

| Decisión en Rust | `heredada` | Resultado |
|---|---|---|
| ninguna | `null` | activo (por defecto) |
| ninguna | `true` | activo |
| ninguna | `false` | inactivo (se respeta) |
| cualquiera | cualquiera | prevalece la de Rust |

- Si ya hay referencia vigente para la carpeta, **no se resiembra** (permite recuperar lo
  grabado con la app cerrada estando activa).
- Una transición `false → true` en `configurar_recogida` **sí** establece referencia nueva:
  excluye lo grabado durante el periodo apagado.
- Ante estado corrupto o ilegible devuelve `suspendida` con el motivo y **no sobrescribe**
  nada. No existe comando de restablecimiento: el archivo se preserva y el análisis manual
  sigue disponible.

### Contrato de retorno de `save_benchmark` (C.1.D.1.B)

El **nombre del comando y sus argumentos no cambian**. Lo que cambió es lo que **devuelve**:
el contrato anterior devolvía un `Benchmark` en caso de éxito, sin distinguir explícitamente los
resultados de negocio que ahora representa `ResultadoDeGuardado`. No hay comandos nuevos, así
que el recuento global de arriba **no se toca**.

- **Rust es la autoridad del resultado.** El comando
  `benchmarks::save_benchmark(benchmark, profile_id, game_name, appid, launch_command,
  origen_comando, steam_command, notes, contexto)` devuelve
  `Result<ResultadoDeGuardado, String>`. El frontend **no deduce** el desenlace ni lo
  reimplementa: `api.saveBenchmark` lo devuelve tal cual, sin transformarlo.
- **Discriminado por `estado`**, con `#[serde(tag = "estado", rename_all = "snake_case")]`
  en Rust y una unión discriminada equivalente en `types.ts`. Los campos van en `snake_case`.
- **Errores técnicos separados de los resultados terminales.** Un fallo de E/S, de lectura o
  de validación viaja como `Err(String)` —en TypeScript, rechazo de la promesa— y **no** es un
  cuarto estado. Los tres estados son desenlaces de negocio:

| `estado` | Campos exactos | Qué significa |
|---|---|---|
| `guardada` | `grabacion: Benchmark`, `expulsadas: GrabacionExpulsada[]`, `total_tras_guardar: number` | Persistida y presente en el historial tras aplicar la retención. |
| `duplicada` | `existente: Benchmark` | Esa misma ruta ya estaba guardada. No se escribió, no se numeró ni se recortó nada. |
| `fuera_de_retencion` | *(sin campos)* | Grabación válida cuya fecha la deja fuera de las más recientes de su clave. No se escribió, no se numeró ni se recortó nada. |

- **`expulsadas` son expulsiones reales** de su propia clave: puede haber **más de una** si la
  clave ya venía con exceso. Cada `GrabacionExpulsada` lleva `id`, `number` (`Option<u32>`),
  `game_name` y `timestamp`.
- **`total_tras_guardar`** son las grabaciones de esa clave que quedan en el historial.
- **Wrapper**: `api.saveBenchmark(p: SaveBenchmarkPayload)` invoca `save_benchmark` y se tipa
  como `invoke<ResultadoDeGuardado>`. Envía `benchmark`, `profileId`, `gameName`, `appid`,
  `launchCommand`, `origenComando` (por defecto `'desconocido'`), `steamCommand` (por defecto
  `null`), `notes` y `contexto` (por defecto `null`). El desenlace lo decide Rust; el wrapper no
  lo reinterpreta.

### Contrato de cobertura de `reescaneo_de_biblioteca` (PUB-STEAM.2.A)

> **PUB-STEAM.2.B** (frontera Steam del observador) no cambia la firma ni el contrato de ningún
> comando IPC: actúa dentro de `sessions_service.rs` sobre la creación, continuidad y refresco de
> sesiones.

El comando y su firma no cambian. El estado de cada fuente (`CoberturaDeFuenteIpc` en Rust /
`CoberturaDeFuenteIpc` en `src/lib/api.ts`) admite un **quinto valor**, `deshabilitado`,
además de `completa`, `parcial`, `ausente` y `no_disponible`. `deshabilitado` significa que la
fuente **no se ha consultado por política** (`launchers.rs::LANZADORES_SOPORTADOS` = `&["steam"]`):
no prueba ausencia ni desinstalación, no es fallo de lectura y **no degrada** la cobertura de
Steam. En `useLibrary.ts`, `deshabilitado` retira la fuente del inventario activo sin afirmar
ausencia ni borrar el histórico. El frontend **no** duplica la política; esta reside en Rust.

### Excepciones verificadas

| Comando | Estado | Comprobación |
|---|---|---|
| `analyze_log` | Registrado, **sin método**. Su lógica la cubre `analyze_mangohud_log_command`; se menciona en un comentario de `hooks/useBenchmarks.ts`. Vía heredada. | `rg 'analyze_log'` en `src/` solo da comentarios |
| `get_engine_recommendations` | Registrado, **sin método**. El frontend usa la variante `_for_gpu`. | `api.ts` solo invoca `get_engine_recommendations_for_gpu` |
| `escape_launch_value` | Registrado, **sin método ni consumidor**. Wrapper de `launch_command`. | `rg 'escape_launch_value'` en `src/` → 0 |

**Sólo hay tres excepciones.** `reescaneo_de_biblioteca` **ya no es excepción** desde
INC-06.B.2: `api.ts` lo invoca en `reescaneoDeBiblioteca` y `useLibrary` (`reescanearInstalado`)
lo pide, coordinado por `App`. `identidades_del_historial` **no** es una de ellas: tiene
wrapper (`identidadesDelHistorial`, `api.ts:565-566`), invoca el comando con ese mismo nombre y
consta en la tabla de `benchmarks.rs` de arriba.

**Métodos de `api.ts` declarados sin consumidor** (no son comandos; 10 tras INC-06.B.2):
`asignarJuegoASesion`, `inventarioDeDatos`, `knownWrappers`, `listarSesiones`, `listMangohudLogs`,
`processedLogsCount`, `refreshLibrary`, `scanExternalLaunchers`, `scanLibrary`,
`validateLaunchCommand`. Verificado con `rg` sobre `src/` (sin pruebas ni comentarios): 0 usos
reales en cada caso. `scanExternalLaunchers` aparece sólo en un comentario de
`hooks/useLibrary.ts` y no cuenta como consumidor. Ya **no** los consumen `scanLibrary`,
`scanExternalLaunchers`, `refreshLibrary` ni `inventarioDeDatos`: la biblioteca instalada se
pide con `reescaneoDeBiblioteca` (los comandos Rust antiguos siguen registrados y con su firma
intacta). **La retirada de los wrappers heredados no se ha hecho** y no forma parte de esta
consolidación.

---

## 6.5.F.C.3 bis-ter — contratos y navegación

- `borrar_perfiles_sin_asociacion(ids_confirmados)` → `api.borrarPerfilesSinAsociacion(idsConfirmados)` devuelve `PerfilesSinAsociacionBorrados` (`eliminados`, `restantes`, `ids_eliminados`), sin `juego_id`. Comparte `borrar_grupo_de_perfiles` y `transaccion_perfiles` con el comando de juego; Rust selecciona `juego_id().is_none()` y rechaza conjunto distinto, vacío, duplicados y colisiones externas. El contrato de juego permanece separado.
