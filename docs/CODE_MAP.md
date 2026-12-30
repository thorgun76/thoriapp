# Mapa de código de Thoriapp

Índice de navegación. **No es documentación de comportamiento**: dice *dónde* está cada cosa
para no explorar el repositorio entero antes de empezar.

El **código es la fuente de verdad**. Si una entrada no coincide con el código, gana el código:
verifica y corrige el mapa en el mismo cambio.

---

## 0. Cómo usar este mapa

**Orden de consulta, del más barato al más caro:**

1. **¿Conoces la ruta o el símbolo?** Acceso directo. No abras este fichero.
2. **¿No sabes dónde está?** `## 1. Mapa de una ojeada` → una fila. Luego **solo la ficha**
   relevante de `## 2`.
3. **¿Necesitas responsabilidades, flujos o contratos?** `docs/ARCHITECTURE.md`.
4. **¿Necesitas el estado o por qué se decidió así?** `STATUS.md` **por búsqueda de sección**,
   nunca entero (≈205 KB: el fichero más caro del repositorio).
5. **PI Lens y RTK** cuando ahorren de verdad: `symbol_search` para saltar al símbolo,
   `module_report` antes de leer un módulo de más de 1000 líneas, `rtk read` para rangos.

**Localizar una ficha sin leer el fichero entero:**

```bash
rg -n '^## ' docs/CODE_MAP.md             # índice de secciones
rg -A 14 '^## Comparación de grupos' docs/CODE_MAP.md
```

**Convenciones.** Las fichas usan `ruta::símbolo` y **no llevan números de línea** a propósito:
un número desplazado miente en silencio; un símbolo renombrado falla a la vista. Los comandos
IPC se citan por su nombre registrado, sin el prefijo del módulo.

**Mantenimiento.** Actualiza la ficha en el mismo cambio que renombre, mueva o elimine una
ruta, símbolo o test que figure aquí, o que añada una funcionalidad. **No reproduzcas estado
ni decisiones**: eso vive en `STATUS.md`. Los comandos IPC tienen su propio índice
(`docs/IPC_MAP.md`); aquí solo se cita el que identifica la ficha. Recuentos verificados por
última vez sobre `85d640c`.

---

## 1. Mapa de una ojeada

| Necesito tocar… | Empieza en |
|---|---|
| Comando de lanzamiento (parsear, serializar, validar) | `launch_command.rs` |
| Catálogo de ajustes y qué hace cada uno | `catalogo_lanzadores.rs`, `engine.rs`, `rules.rs` |
| Bibliotecas, lanzadores externos, carátulas | `launchers.rs`, `steam.rs`, `covers.rs` |
| Perfiles guardados | `profiles.rs` |
| Métricas de una grabación MangoHud | `benchmarks.rs`, `mangohud.rs` |
| Comparación individual evaluada | `evaluacion.rs`, `presentacionEvaluacion.ts` |
| Comparación de grupos | `stats.rs`, `GroupComparisonCard.tsx` |
| Snapshot de configuración por prueba | `benchmarks.rs` (`SnapshotConfig`) |
| Diagnóstico de shaders | `shaders.rs`, `lib/shaders.ts` |
| Hardware, rankings de CPU/GPU | `hw.rs`, `cpu_rank.rs`, `gpu_rank.rs` |
| Anticheat, ProtonDB, requisitos | `anticheat.rs`, `steam.rs`, `requirements.rs` |
| Observador de sesiones | `sessions_service.rs`, `sessions.rs` |
| Persistencia, versiones y cerrojos | `benchmarks.rs`, `profiles.rs` |
| Diagnóstico y entorno de ejecución | `diagnostico_procesos.rs`, `preflight.rs` |

---

## 2. Fichas por funcionalidad

Cada ficha: **Rust → IPC → contrato TS → cliente → hook/UI → tests**.

---

## Motor de comandos

Motor no destructivo: preserva argumentos desconocidos, su orden, comillas y wrappers.

- **Rust**: `src-tauri/src/launch_command.rs` — `analyze`, `serialize`, `validate`,
  `MotivoRechazo`, `LANZADORES_PERMITIDOS`, `REGLAS_WRAPPER`, `CARACTERES_PROHIBIDOS`.
  `src-tauri/src/preflight.rs` — `KNOWN_WRAPPERS`, `find_binary`.
- **IPC**: `analyze_launch_command`, `serialize_launch_command`, `validate_launch_command`,
  `launch_command_states`, `launch_command_changes`, `launch_command_remove_segment`,
  `escape_launch_value`, `known_wrappers`. En `main.rs`.
- **Contrato TS**: `src/lib/types.ts::OrigenComando`. Tipos de análisis en `src/lib/api.ts`.
- **Cliente**: `api.analyzeLaunchCommand`, `launchCommandStates`, `launchCommandChanges`,
  `launchCommandRemoveSegment`, `serializeLaunchCommand`, `validateLaunchCommand`,
  `knownWrappers`.
- **Hook/UI**: `src/hooks/useComando.ts::usarComando` → `src/components/CommandBox.tsx`
  (`ArgumentosConservados.tsx`, `SectionNav.tsx`).
- **Lógica pura TS**: `src/lib/command.ts`, `src/lib/motorComando.ts`,
  `src/lib/comandoManual.ts`, `src/lib/secuenciaComando.ts`.
- **Tests**: `launch_command.rs::tests` · `preflight.rs::tests` ·
  `components/CommandBox.test.tsx`, `CommandBoxSteam.test.tsx`,
  `ArgumentosConservados.test.tsx` · `hooks/useComando.test.tsx` · `lib/command.test.ts`,
  `motorComando.test.ts`, `comandoManual.test.ts`, `secuenciaComando.test.ts`.

---

## Catálogo de ajustes y recomendaciones

- **Rust**: `src-tauri/src/catalogo_lanzadores.rs`, `src-tauri/src/engine.rs` (`SIGNATURES`),
  `src-tauri/src/rules.rs`, `src-tauri/src/requirements.rs`.
- **IPC**: `catalogo_de_ajustes`, `detect_engine`, `get_engine_recommendations`,
  `get_engine_recommendations_for_gpu`, `get_community_recommendations`, `get_rules`,
  `get_requirements`. En `main.rs`.
- **Contrato TS**: `src/lib/types.ts::Param`, `GameRules`, `GameEngine`,
  `CommunityRecommendation`.
- **Cliente**: `api.catalogoDeAjustes`, `detectEngine`, `getEngineRecommendations`,
  `getCommunityRecommendations`, `getRules`, `getRequirements`.
- **Hook/UI**: `src/hooks/useCatalogoDeAjustes.ts` → `src/components/OptimizeTab.tsx`,
  `TarjetaAjuste.tsx`, `OptimizationSummary.tsx`, `RequirementsCard.tsx`, `RankingCard.tsx`.
  `SectionNav.tsx` es la navegación por secciones de `OptimizeTab` y `CompatTab`.
  En 8.E.2.A.2, los consumidores traducen las etiquetas del índice y conservan sus IDs;
  el observer depende de los IDs, no del idioma. `GameTabs` localiza pestañas y ayudas;
  `App` localiza la navegación de la ficha. `BarreraDeErrores` usa un envoltorio funcional
  para localizar la presentación sin reiniciar la barrera de clase ni cambiar sus diagnósticos.
- **Lógica pura TS**: `src/lib/recommendations.ts`, `src/lib/ranking.ts`,
  `src/lib/umbrales.ts`.
- **Tests**: `catalogo_lanzadores.rs::pruebas` · `engine.rs::tests`, `rules.rs::tests`,
  `requirements.rs::tests` · `components/OptimizeTab.test.tsx`, `TarjetaAjuste.test.tsx`,
  `OptimizationSummary.test.tsx`, `RequirementsCard.test.tsx`, `RankingCard.test.tsx`,
  `SectionNav.test.tsx` · `lib/recommendations.test.ts`, `ranking.test.ts`,
  `umbrales.test.ts`.

---

## Biblioteca, lanzadores externos y carátulas

Unifica Steam, Lutris, Heroic y Heronite en un solo formato de juego.

- **Rust**: `src-tauri/src/launchers.rs`, `src-tauri/src/steam.rs`,
  `src-tauri/src/steam_launch.rs` (`localconfig.vdf`, **solo lectura**),
  `src-tauri/src/covers.rs` (INC-05: `steam_cover`, `steam_cover_in`, `steam_dirs`,
  `STEAM_COVER_FILES`, `subdirs_ordenados`, `steam_o_lutris` — arte local en
  `appcache/librarycache` bajo las tres raíces de Steam; esquema con hash `<appid>/<hash>/`,
  antiguo directo bajo `<appid>/` y **formato plano antiguo** `<appid>_<fichero>` en la raíz
  de `librarycache`; selección determinista: calidad del recurso en orden
  `library_capsule_2x.jpg` → `library_capsule.jpg` → `library_600x900.jpg`, subdirectorios
  ordenados por nombre (`subdirs_ordenados`) para desempatar; se conserva el fallback local
  preexistente de Lutris (`steam_o_lutris`) tras intentar la carátula de Steam **solo si
  Lutris está soportado**). SEG-09: `local_cover_segun` aplica la política central antes
  de ejecutar las consultas diferidas de `ConsultasCaratula`; `diagnose_segun` difiere las de
  `diagnose_steam`, `diagnose_lutris`, `diagnose_heroic` y `diagnose_heronite` hasta verificar
  el soporte. Las regresiones `covers.rs::tests::seg09_*` comprueban la frontera y el fallback.
- **IPC**: `scan_library`, `scan_external_launchers`, `refresh_library`,
  `reescaneo_de_biblioteca` (INC-06.B.1), `search_store`,
  `steam_launch_options`, `steam_launch_options_para_juego`,
  `get_local_cover`, `diagnose_covers`, `game_info`, `open_url`. En `main.rs`.
- **Contrato TS**: `src/lib/types.ts::Game`, `OpcionesSteam`, `GameInfo`,
  `LauncherFilter`, `BinaryInfo`.
- **Cliente**: `api.reescaneoDeBiblioteca` (única vía de la biblioteca instalada desde
  INC-06.B.2), `searchStore`, `steamLaunchOptions`, `steamLaunchOptionsParaJuego`,
  `getLocalCover`, `diagnoseCovers`, `gameInfo`, `openUrl`. Conservan wrapper **sin consumidor**
  en la interfaz `api.scanLibrary`, `scanExternalLaunchers`, `refreshLibrary` (y
  `inventarioDeDatos`): los comandos Rust siguen registrados con su firma intacta.
- **Cobertura de Steam (F19.3, en `steam.rs`)**: `parsear_vdf_documento` y `tokenizar_vdf`
  (lector VDF estructural; un bloque incompleto se conserva como `NodoVdf::BloqueIncompleto`
  y **no** se acredita), `NodoVdf::hijos_cualquiera`/`contenedor`, `bibliotecas_declaradas`,
  `localizar_bibliotecas_en`, y **`clasificar_ruta`**, que sustituye a cualquier
  `Path::exists()`: distingue **ausente** de **sin permiso** y nunca confunde un
  `PermissionDenied` con `NotFound`.
- **Hook/UI**: `src/hooks/useLibrary.ts` (`toGame`, `summarizeLaunchers`),
  `useLocalCover.ts` (`CoverRef`, descriptor mínimo: la histórica lo reutiliza sin
  fabricar un `Game`), `useSteamLaunch.ts` (`usarOpcionesSteam`), `useGameDetails.ts` →
  `src/components/LibraryView.tsx`, `GameHeaderControls.tsx`, `GameCard.tsx`, `GameBadges.tsx`,
  `GameTabs.tsx`, `AppidPicker.tsx`, `AvisoSteamDesincronizado.tsx`.
- **Biblioteca histórica (6.5.E.1 / UX-08 de 6.5.F)**: juegos de identidad segura que
  **conservan grabaciones o comparaciones** y la biblioteca no detecta. Un perfil solo no basta. Rust decide la selección (`benchmarks.rs::juegos_historicos_de`, pura) e
  `juegos_historicos` la envía con la cobertura de su escaneo (`CoberturaIpc`, derivada de
  `CoberturaDeBiblioteca` sin serializar el enum interno). El frontend **no** compara
  identidades: `LibraryView.tsx` → `GameCardHistorica.tsx`, y `App.tsx` cruza
  `idsDePruebas` por **id** con el historial (`PruebasHistoricas::proyectarPruebas`) para
  abrir `DetalleGrabacion` sin volver a pedir la grabación. `inventario_de_datos` no cambia
  de contrato: ambos comandos comparten `leer_inventario`.
  **UX-08**: `benchmarks.rs::ids_de_comparaciones_sin_ficha` calcula la cobertura de
  navegación usando las fichas visibles enviadas por `api.juegosHistoricos` y los IDs de las
  fichas históricas, con el resolver productivo de identidad. `juegos_historicos` devuelve
  `ids_sin_ficha` junto a juegos y cobertura; `App.tsx` conserva el contexto histórico al
  abrir otra ficha y refresca tras cambios de comparaciones cuando corresponde.
  `PruebasHistoricas.tsx` reutiliza `DashboardView.tsx` con IDs del juego; la misma vista
  sirve para «Comparaciones sin ficha» (IDs excepcionales, recuperación explícita tras
  error de inventario). No es un destino global del sidebar. `PruebasJuego.tsx` conserva
  la consulta contextual instalada. `LibraryView.tsx` ofrece Gestión de datos (Escape con
  retorno de foco y clic exterior en captura, sin ejecutar el borrado; regresiones
  `F4.B2.R1.01`–`R1.04` en `LibraryView.test.tsx` y `App.test.tsx`); `App.tsx`
  y `useSavedComparisons.ts` reutilizan confirmación y borrado global sin borrar grabaciones
  ni perfiles. El evento `thoriapp:comparisons-changed` coordina actualización de vistas.
  **Lectura por ids (6.5.E.1.r1 / A04)**: el inventario cuenta lo que hay **en disco**, pero
  `load_benchmarks` aplica `trim_history` antes de devolver. En un archivo legado con más
  grabaciones que `MAX_BENCHMARKS_PER_GAME`, los ids publicados no aparecían nunca. Por eso
  la vista histórica lee con `load_benchmarks_historicos`, que devuelve **exactamente** los
  ids pedidos sin recortar, sin reconstruir identidad y propagando el error de lectura. Si
  dos grabaciones comparten id devuelve ambas y `proyectarPruebas` las detecta. `App.tsx`
  pide los `idsDePruebas` **ya proyectados** (selección de un juego), no el inventario
  entero.
  **INC-05 (portadas históricas y nombre visible)**: se separa el **nombre normalizado para
  identidad** (`benchmarks.rs::norm_game_name`, clave de agrupación y comparación) de la
  **etiqueta visible** (`benchmarks.rs::display_game_name`: conserva mayúsculas, recorta
  espacios y quita los sufijos `.exe`/`.x86`/`.x86_64`/`.bin`, sin pasar a minúsculas), que es
  la que se muestra; el nombre normalizado queda solo para agrupar y comparar. La tarjeta
  `GameCardHistorica.tsx` reutiliza `useLocalCover` con `CoverRef` mínimo
  (`{ launcher: 'steam', appid, name }`): portada local de Steam → `coverUrl(appid)` →
  marcador, con `waitingLocal` en espera del disco y caída al CDN si falla la imagen local.
  `covers.rs::steam_cover`/`steam_cover_in` buscan en `appcache/librarycache` (esquema hash
  `<appid>/<hash>/`, antiguo directo `<appid>/` y formato plano `<appid>_<fichero>`).
  `useLocalCover.ts` protege frente a **respuestas IPC obsoletas** tras `clearCoverCache`
  mediante una **generación de caché** (`cacheVersion` incrementada por `clearCoverCache`,
  incluida en las dependencias del efecto y comprobada antes de fijar estado); la clave de
  caché incluye `launcher`/`cover_key`/`appid`/`name`.
- **Reescaneo integral (INC-06.B.1 + integración B.2)**: `launchers.rs::reescaneo_de_biblioteca`
  (comando Tauri en `main.rs`, que llama antes a `catalogo_lanzadores::actualizar()`) devuelve
  `ReescaneoDeBiblioteca`: las **cuatro** fuentes por separado (`steam`, `lutris`, `heroic`,
  `heronite`), cada una un `ResultadoDeFuenteIpc<T>` con `juegos`, `cobertura`
  (`CoberturaDeFuenteIpc`: `ausente`, `completa`, `parcial`, `no_disponible`, `deshabilitado`) y `motivo`
  opcional; sin campo combinado. La cobertura se traduce de `EstadoDeFuente`
  (`resultado_de_fuente_ipc`) y cada fuente se consulta con su lector productivo
  (`scan_library_en`, `scan_lutris_games_con_estado_con`, `scan_heroic_games_con_estado_con`,
  `heronite_scan_en`), todas con el `home` recibido por argumento: la resolución de candidatas
  de Lutris y Heroic está parametrizada (`localizar_lutris_en(home)`, `localizar_heroic_en(home)`;
  los envoltorios `localizar_lutris()`/`localizar_heroic()` delegan en ellas con `home_dir()`),
  y **la ruta productiva no escribe `HOME`**: `reescaneo_de_biblioteca_en_home` no toca
  variables de entorno ni usa el candado de pruebas. Queda una dependencia residual heredada
  del lector de Heronite: la expansión de `~/` en rutas de instalación
  (`expandir_ruta_con_tilde`, vía `estado_de_install_target`), que solo afecta a catálogos
  Heronite con rutas `~/...`. Aísla fallos por fuente y no convierte errores en ausencia. El orden y
  dedupe por lanzador se extrajeron de `scan_all_launchers` a `aplicar_orden_y_dedupe_externos`
  (única implementación, reutilizada por los dos). Contrato cubierto por
  `launchers.rs::pruebas_reescaneo_biblioteca_inc06b1` (R1–R17).

  **[PUB-STEAM.2.A] Política de soporte**: `launchers.rs::LANZADORES_SOPORTADOS` (`&["steam"]`)
  es el único lugar donde se decide qué lanzadores se consultan; `soportado` aplica esa
  política y `PoliticaDeSoporte`/`soportado_con` permiten inyectar otra en pruebas (sin
  globals mutables ni variables de entorno). Cada frontera productiva comprueba la política
  **antes** de localizar o leer la fuente y devuelve `EstadoDeFuente::Deshabilitado` (mapeado
  a `CoberturaDeFuenteIpc::Deshabilitado`, quinto estado del contrato) sin tocar el disco:
  `reescaneo_de_biblioteca_en_home_con_politica` (vía `leer_lutris_con_politica`,
  `leer_heroic_con_politica`, `leer_heronite_con_politica`),
  `scan_{lutris,heroic,heronite}_games_con_estado_segun`, `scan_{lutris,heroic,heronite}_games_segun`,
  `hay_alguna_biblioteca_segun` y `scan_all_launchers_segun`. Steam no pasa por la política.
  `EstadoDeFuente::Deshabilitado` no es ausencia ni fallo: no permite afirmar ausencia y
  `cobertura_de` no lo cuenta como fuente presente (la cobertura de Steam no se degrada).
  El inventario distingue los espacios afirmables (`ConsultaDeBiblioteca::espacios_afirmables`,
  `inventario_de_datos_conservados_en`): un juego externo de una fuente deshabilitada queda
  `SinEvidencia`, no `NoEncontrado`. En el frontend, `deshabilitado` no sustituye la lista
  aceptada y no marca `coberturaLimitada`; **[PUB-STEAM.2.C] queda fuera de `vacioConfirmado`**
  (ya no lo retira: el vacío se confirma sobre la biblioteca soportada). Pruebas:
  `pruebas_public_support` (A1–A4, A10, A11), `pruebas_cobertura` (A5–A6) y
  `pruebas_quinta_correccion` (A7–A9).
- **[PUB-STEAM.2.A.1] Correcciones de auditoría**:
  `catalogo_lanzadores.rs::leer_de_las_fuentes_en(home, politica)` es la frontera inyectable
  del camino de producción (`leer_de_las_fuentes` la llama con `HOME` y `soportado`): lee
  Steam **una sola vez** con `steam::scan_library_en` y decide por `steam.estado`
  (`Parcial`/`NoDisponible` → `Lectura::Fallo`, que conserva el último catálogo válido;
  `Completa`/`Ausente`/`Deshabilitado` → vacío legítimo), sin usar `hay_alguna_biblioteca`.
  `launchers.rs::scan_all_launchers_segun` propaga la política a `scan_lutris_games_segun`,
  `scan_heroic_games_segun` y `scan_heronite_games_segun`; los wrappers de API anterior sin
  uso productivo llevan `#[cfg_attr(not(test), allow(dead_code))]`. En `useLibrary.ts`,
  `sustituye` incluye `deshabilitado`: retira los juegos de la fuente del inventario activo
  sin afirmar ausencia ni borrar histórico. Pruebas: `pruebas_public_support_2a1` (A) y
  `pruebas_public_support` c1–c6 (C).
- **[PUB-STEAM.2.A.2] Garantía de cobertura de fuentes deshabilitadas**:
  `benchmarks.rs::ConsultaDeBiblioteca::espacios_afirmables` devuelve siempre el conjunto
  real (sin los espacios deshabilitados) cuando hay alguna fuente `Deshabilitado`
  (`tiene_deshabilitadas`), aunque la cobertura global sea `Parcial`/`NoDisponible`: el
  atajo `None` («todos los espacios») queda reservado a cuando no hay ninguna fuente
  deshabilitada. Así ninguna fuente deshabilitada permite `NoEncontrado` para sus juegos,
  sea cual sea el estado de Steam o de las demás fuentes.
  `consulta_de_biblioteca_con(steam, lutris, heroic, heronite)` es la frontera inyectable de
  `consultar_biblioteca` (mismo cálculo con los cuatro resultados de escaneo dados) que
  usan las regresiones g1–g6 de `pruebas_quinta_correccion`.
- **[PUB-STEAM.2.A.3] Evidencia consolidada**: auditoría externa favorable sobre el ZIP
  `/tmp/thoriapp-PUB-STEAM.2.A.3-auditoria.zip` (48 archivos + `MANIFEST.txt` + 22 en
  `auditoria/`). **[PUB-STEAM.2.A.4] Consolidación documental**: estado, decisión de producto e
  INC-03 preservado en `STATUS.md` §PUB-STEAM, `THORIAPP_HANDOFF.md` §1.4,
  `docs/planificacion-fases.md` §Estado de PUB-STEAM y el resto de documentos. Código y pruebas
  sin cambios (hashes idénticos a 2.A.3). Pendiente de commit del propietario y CI remoto.
- **[PUB-STEAM.2.C] Adaptación de interfaz al soporte de Steam** (consolidado `0138bc3`):
  `useLibrary.ts::derivaDeBiblioteca` expone `fuentesSoportadas` y evalúa `vacioConfirmado`
  sobre la biblioteca soportada (las fuentes `deshabilitado` quedan fuera); `App.tsx` resuelve
  `filtroEfectivo` antes de filtrar y pasa `launcherFilter={filtroEfectivo}` y
  `fuentesSoportadas` a `LibraryView.tsx`, que deriva sus filtros de plataforma de
  `fuentesSoportadas` (oculta la sección con una sola fuente soportada o ninguna). Seis
  archivos frontend, sin Rust, IPC, persistencia ni migraciones.
- **Integración del reescaneo integral (INC-06.B.2, B.2.1/B.2.2/r1/r2 — corrige C4-A02)**:
  `src/lib/api.ts::reescaneoDeBiblioteca` invoca el comando; `hooks/useLibrary.ts` define el
  estado de fuentes (`EstadoDeFuentes`, `FUENTES_INSTALADAS`), transiciones puras
  (`estadoInicialDeFuentes`, `aplicarReescaneo` —una respuesta válida puede actualizar unas
  fuentes y conservar otras: la lista aceptada de una fuente **se sustituye** solo con
  cobertura `completa` o `ausente`; `parcial` o `no_disponible` **conservan** su última lista
  aceptada—, `aplicarFalloIpc`, `aplicarFalloProcesamiento`, `aplicarFalloPreparacion`),
  publicación atómica (`PublicacionDeBiblioteca { estado, derivado, resumen }`,
  `publicarEstado`; una sola derivación **conjunta** `derivaDeBiblioteca` →
  `dedupeAgainstSteam` sobre las listas aceptadas de las cuatro fuentes) y
  `reescanearInstalado()` (pide el IPC). Los fallos de preparación, IPC o procesamiento
  **reutilizan la derivación válida anterior sin recalcularla** (`recomputar: false`) y
  publican el estado de fallo correspondiente (`falloIpc`, `falloProcesamiento` o
  `falloPreparacion`), con aviso persistente y sin `vacioConfirmado`. El **vacío confirmado**
  (`vacioConfirmado`) exige respuesta válida, al menos una fuente soportada, todas las
  soportadas con cobertura fiable (`completa` o `ausente`), ausencia de juegos visibles
  (`totalVisible === 0`) y ausencia de fallos que invaliden la confirmación; **[PUB-STEAM.2.C]
  las fuentes `deshabilitado` quedan fuera**. El derivado expone `fuentesSoportadas` (fuentes no
  `deshabilitado`, en orden de `FUENTES_INSTALADAS`). **[PUB-STEAM.2.C]** `App.tsx` resuelve el
  **filtro efectivo** (`launcherFilter` → `filtroEfectivo`, con fallback a `all` si
  `fuentesSoportadas.length <= 1` o la selección no es válida) **antes** de filtrar
  `filteredLib`/`filteredExternalGames`, y pasa `launcherFilter={filtroEfectivo}` y
  `fuentesSoportadas` a `LibraryView.tsx`, que oculta la sección de plataformas con
  `soportadas.length <= 1` y solo presenta la selección recibida. **`App.tsx` es el único coordinador** (`admitirManual`, `despachar`, `liberar`,
  `lanzarInstalado`, `lanzarHistorico`; refs `instaladoOcupado`, `generacionInstalado`,
  `generacionHistorico`, `intencionPendiente`; estado `scanningInstalado`): como mucho una
  operación de biblioteca en vuelo, admisión antes de efectos, desenlace histórico pendiente
  con prioridad, avisos (`AVISO_FALLO_IPC`, `AVISO_COBERTURA_LIMITADA`,
  `AVISO_FALLO_PROCESAMIENTO`) emitidos desde `App`. `LibraryView.tsx` recibe
  `avisoDeCobertura`, `vacioConfirmado`, `fuentesSoportadas` y la bandera de actividad; `Topbar.tsx` refleja la
  actividad. Pruebas `useLibrary.test.ts` y `App.test.tsx` (`[r2 · R1..R8]`, B47–B62;
  **[PUB-STEAM.2.C]** C.01/C.02: filtros derivados de `fuentesSoportadas`, filtro efectivo en
  `App`, `vacioConfirmado` sobre la biblioteca soportada).
- **Lógica pura TS**: `src/lib/gameView.ts`, `src/lib/appid.ts`,
  `src/lib/appidOverride.ts`, `src/lib/dedupe.ts`, `src/lib/links.ts`,
  `src/lib/navigation.ts`.
- **Tests**: `launchers.rs::tests`, `pruebas_lutris_yml`, `pruebas_adaptadores_reales`,
  `pruebas_integracion_adaptadores` · `steam.rs::tests`, `pruebas_escaneo_steam`,
  **`pruebas_f193`** y **`pruebas_f193_r2`** (cobertura de Steam, F19.3),
  `pruebas_cobertura_inc06a`, `pruebas_heronite_f194`, `pruebas_heroic_f192`,
  `pruebas_reescaneo_biblioteca_inc06b1` (INC-06.B.1), `steam_launch.rs::tests`,
  `covers.rs::tests` · `components/LibraryView.test.tsx`, `GameCard.test.tsx`,
  `GameCardHistorica.test.tsx`, `PruebasHistoricas.test.tsx`,
  `GameHeaderControls.test.tsx`, `GameBadges.test.tsx`, `GameTabs.test.tsx`,
  `AppidPicker.test.tsx`, `AvisoSteamDesincronizado.test.tsx` · `hooks/useLibrary.test.ts`,
  `useLocalCover.test.ts`, `useSteamLaunch.test.tsx`, `useGameDetails.test.ts` ·
  `lib/gameView.test.ts`, `appid.test.ts`, `appidOverride.test.ts`, `dedupe.test.ts`,
  `navigation.test.ts`.

---

## Perfiles de configuración

- **Rust**: `src-tauri/src/profiles.rs` (`PROFILE_SCHEMA_VERSION`, `get_profiles_file`).
- **IPC**: `save_profile`, `load_profiles`, `validar_carga_de_perfil`, `update_profile`,
  `delete_profile`, `borrar_perfiles_del_juego`, `borrar_perfiles_sin_asociacion`, `reorder_profiles`, `export_profile`,
  `export_all_profiles`, `import_profile_from_text`, `preview_import_profile`. En
  `profiles.rs`.
- **Identidad**: `IdentidadDeJuego` (enumeración) y `PerfilParaUi` (DTO). `juego_id` e
  `id_ambiguo` los calcula Rust y **no** se persisten.
- **Contrato de retorno de cada comando**: `load_profiles` y `validar_carga_de_perfil`
  devuelven `PerfilParaUi` (`{ perfil, juego_id, id_ambiguo }`); `save_profile` y
  `update_profile` devuelven **`Profile` plano** (`Result<Profile, String>`), sin envoltura.
  `api.saveProfile`/`api.updateProfile` están tipados como `Profile` por eso. Asumir
  `PerfilParaUi` en el guardado compilaba y reventaba en ejecución con
  `guardado.perfil.id` (`undefined is not an object`) *después* de que Rust hubiera escrito:
  el perfil quedaba guardado, el diálogo abierto y sin aviso. `identidad_de_juego_de_biblioteca`
  construye la identidad de un juego de la biblioteca; `ExternalGame` y `steam::LibGame`
  llevan `juego_id` **y** `identidad` (la forma estructurada), de modo que el frontend no
  recompone ninguna clave.
- **Borrado colectivo**: `borrar_perfiles_del_juego` recibe la identidad estructurada y el
  **conjunto exacto** de ids confirmados; dentro de `transaccion_perfiles` exige igualdad de
  conjuntos (no de tamaño), rechaza ids repetidos en la solicitud y conjuntos vacíos, limita
  la comprobación de ambigüedad a los perfiles de ese juego y no toca los sin asociación.
  Devuelve `PerfilesBorrados` con `ids_eliminados`.
- **Comandos por posición**: `useProfiles.profileCommands` es `Array<string | null>` indexado
  por posición en `profiles`, no un `Record` por id: dos perfiles históricos pueden compartir
  id y el índice por id mostraba en una fila el comando de su gemelo. `quickCommandFor`,
  `PerfilesTab` y `App.posicionDePerfil` leen por posición.
- **Contrato TS**: `src/lib/types.ts::Profile`, `PerfilParaUi`, `IdentidadDeJuego`,
  `PerfilesBorrados`, `ImportPreview`, `ImportedProfilePreview`.
- **Cliente**: `api.loadProfiles`, `saveProfile`, `updateProfile`, `deleteProfile`,
  `borrarPerfilesDelJuego`, `borrarPerfilesSinAsociacion`, `validarCargaDePerfil`, `reorderProfiles`, `exportProfile`,
  `exportAllProfiles`, `importProfileFromText`, `previewImportProfile`.
- **Agrupación**: `src/lib/gameView.ts::agruparPerfilesPorJuego` (grupos por identidad
  derivada por Rust; los perfiles sin identidad van a «Perfiles sin asociación»). El
  lanzador del grupo sale de esa identidad (`lanzadorDeIdentidad`, con `lanzadorDePerfil`
  solo como dato declarado para los históricos): `Steam · 2 perfiles`.
- **Presentación de un grupo**: `gameView.ts::resumenDeGrupo`, `recuentoDePerfiles`,
  `lanzadorDeIdentidad`, `lanzadorDePerfil` y `textosDeBorradoDeGrupo` (concordancia
  singular/plural sobre el recuento de la instantánea confirmada).
- **Guardado (F29/F30)**: `useProfiles.save` devuelve `ResultadoDeGuardado`
  (`guardado: Profile | null` / `recargaFallida` / `error`), no un perfil o `null`: un fallo
  posterior de recarga no se presenta como fallo de guardado. El orden es guardar → cerrar
  el diálogo → avisar; `App.saveProfile` emite el aviso, no el hook.
  `esPerfilDevuelto` valida la respuesta del IPC en ejecución (`unknown`) antes de leer nada:
  una respuesta sin `id` devuelve `error` en vez de lanzar, y el mensaje pide comprobar la
  lista **antes** de repetir, porque lo más probable es que el guardado sí se confirmara.
  `App` pinta el error dentro del diálogo (`SaveProfileModal.errorDelGuardado`), no solo en la
  notificación, que sale por debajo del fondo desenfocado.
- **Hook/UI**: `src/hooks/useProfiles.ts` → `src/components/PerfilesTab.tsx` (grupos
  en cuadrícula adaptable con el mismo `max-w-6xl` que `LibraryView` y vista contextual
  de gestión; el botón de retorno y el acceso lateral a Perfiles (`solicitudRaiz`)
  comparten transición, con foco y scroll de `App.contenidoRef`; `CaratulaDePerfiles` usa
  `useLocalCover` y `coverUrl` solo con identidad Steam acreditada, con marcador neutro si no hay imagen; sin arrastre; menú contextual con
  estado controlado, un solo abierto y
  **clic exterior escuchado en `document`** — fase de captura, registrado solo mientras hay un
  menú abierto y retirado en la limpieza del efecto; el disparador y su menú van marcados con
  `data-menu-de-grupo` para que su propio gesto no se procese dos veces. Escuchar el clic en el
  contenedor de la pestaña dejaba el menú abierto al pulsar fuera de él, F31-A),
  `PerfilesDelJuego.tsx` (6.5.F.4.B.2: selector y acciones explícitas en la franja de
  cabecera `GameHeaderControls.tsx`, inmediatamente después de la navegación sticky de
  `App`; hardware en `details/summary` nativo, sin columna lateral de ajustes; conserva
  callbacks, estados locales al ocultar la ficha y guardas de INC-01),
  `SaveProfileModal.tsx`, `ImportPreviewDialog.tsx`, `MenuRestablecer.tsx`.
- **Tests**: `profiles.rs::tests` · `components/PerfilesTab.test.tsx`
  (UX-05 `F4.B1.R01`–`R13`, refinamiento `F4.B1.R1.01`–`03`, además de las
  regresiones existentes),
  `App.test.tsx` (`F4.B1.R1.04`, recorrido desde el sidebar; `F4.B2.R04`–`R05`,
  ubicación y conservación de controles al entrar y volver de Pruebas del juego),
  `GameHeaderControls.test.tsx` (`F4.B2.R01`–`R03`, hardware),
  `PerfilesDelJuego.test.tsx` (`F4.B2.R06`, restauración y motor ocupado),
  `SaveProfileModal.test.tsx`, `ImportPreviewDialog.test.tsx`,
  `MenuRestablecer.test.tsx` · `hooks/useProfiles.test.ts` ·
  `lib/regresionPerfiles.test.ts`, `lib/identidadDePerfiles.test.ts`.

---

## Benchmarks y métricas

Ingesta de CSV de MangoHud y cálculo de métricas propias. Historial por juego.

- **Rust**: `src-tauri/src/benchmarks.rs` (`analyze_mangohud_log`, `Benchmark`,
  `MuestrasTemporales`, `ApoyoDeMetricas`, `ApoyoDePercentil`, `ContabilidadDeMuestras`,
  `noise_percent`, `combined_noise`, `shader_stutter`, `MetodologiaCalculo`).
  **Persistencia del guardado (C.1.D.1.B)**: `ResultadoDeGuardado` (`Guardada` /
  `Duplicada` / `FueraDeRetencion`), `benchmark_de_esa_ruta`, `ruta_de_origen`,
  `MAX_BENCHMARKS_PER_GAME`.
  `src-tauri/src/mangohud.rs` (`MetadatosDeGrabacion`),
  `src-tauri/src/log_watcher.rs`, `src-tauri/src/log_watcher_state.rs`.
  **Recogida automática (C.1.D.1.C)**: `log_watcher_state.rs` (`WatchState` con `seen` /
  `activo: Option<bool>` / `carpeta`, `ErrorDeEstado`, `save` atómica), `log_watcher.rs`
  (`scan_folder_detallado`, `ruta_normalizada`, `CERROJO_RECOGIDA`, `EstadoDeRecogida`,
  núcleos `*_en(&Path, …)` de cada comando).
  **`benchmarks.rs` es multi-dominio y tiene ~10 900 líneas: no lo leas entero, ve por
  símbolo** (`symbol_search`, `read_symbol`).
- **IPC**: `analyze_mangohud_log_command`, `save_benchmark`, `load_benchmarks`,
  `load_benchmarks_for_game`, `is_log_already_saved`, `delete_benchmark`,
  `delete_benchmarks_for_game`, `delete_all_benchmarks`, `ultimo_comando_registrado`,
  `detect_mangohud_log_path`, `check_mangohud_installed`, `get_mangohud_log_duration`,
  `set_mangohud_log_duration`, `restore_mangohud_conf`; más `scan_new_mangohud_logs`,
  `list_mangohud_logs`, `mark_logs_processed`, `processed_logs_count`,
  **`estado_recogida`**, **`inicializar_recogida`**, **`configurar_recogida`** (en
  `log_watcher.rs`). `restablecer_recogida` **se retiró** en la corrección de C.1.D.1.C: un
  estado corrupto se preserva y suspende la recogida automática, sin comando que lo
  reemplace; el análisis manual sigue disponible. `forget_processed_logs` **se eliminó** en C.1.D.1.C: borraba el
  registro entero y permitía una reimportación masiva, y no tenía ningún consumidor.
- **Contrato TS**: `src/lib/types.ts::Benchmark`, `MuestrasTemporales`, `SnapshotConfig`,
  **`ResultadoDeGuardado`** (espeja el enum Rust, `#[serde(tag = "estado")]`);
  `src/lib/api.ts::SaveBenchmarkPayload`. **El desenlace del guardado lo decide Rust**: el
  frontend lo consume, no lo deduce.
- **Cliente**: `api.loadBenchmarks`, `loadBenchmarksForGame`, `analyzeMangohudLog`,
  `saveBenchmark`, `isLogAlreadySaved`, `deleteBenchmark`, `deleteBenchmarksForGame`,
  `deleteAllBenchmarks`, `ultimoComandoRegistrado`, `detectMangohudLogPath`,
  `checkMangohudInstalled`, `getMangohudLogDuration`, `setMangohudLogDuration`,
  `restoreMangohudConf`, `scanNewMangohudLogs`, `listMangohudLogs`, `markLogsProcessed`,
  `processedLogsCount`, **`estadoRecogida`, `inicializarRecogida`, `configurarRecogida`**.
  `forgetProcessedLogs` **se eliminó** (ver arriba). `isLogAlreadySaved` **permanece
  disponible por compatibilidad**, pero **no se usa como comprobación previa en el flujo de
  guardado auditado**: quien decide el duplicado es la transacción en Rust.
- **Hook/UI**: `src/hooks/useBenchmarks.ts` (`MismoJuego`, `MAX_BENCHMARKS_PER_GAME`),
  `useMangoHud.ts`, `useLogWatcher.ts` → `src/components/BenchmarksView.tsx`,
  `PruebasJuego.tsx`, `PruebaN.tsx`, `GraficoTemporal.tsx`, `DashboardView.tsx`.
  La vista global de Benchmarks se centra en `App.tsx` con `max-w-6xl mx-auto`,
  como Biblioteca y Perfiles, sin cambiar el contenedor de Pruebas del juego
  (`App.test.tsx`, `F4.B2.R1.05`).
  Los grupos de duración y descarte de arranque se adaptan al ancho de su tarjeta
  (`src/index.css`, clases `benchmark-recording-*`): cuatro opciones por grupo cuando
  caben, dos o una en anchos menores; sin cambios de lógica (`F4.B2.R1.1.01`).
  **Recogida automática global (C.1.D.1.C)**: `useRecogidaAutomatica.ts` (dueño único,
  montado en `App.tsx`; expone `preferenciaHeredada`, `AUTO_RECOGER_KEY`),
  `useBenchmarksConContexto.ts` (`useDependenciasDeGuardado`, `useBenchmarksConContexto`,
  `ContextoDelJuegoAbierto`) y `src/lib/warmup.ts` (`WARMUP_OPTIONS`, `DEFAULT_WARMUP`,
  `WARMUP_STORAGE_KEY`, `leerWarmup`). `BenchmarksView` **no** monta el vigilante: recibe
  `recogida` y `guardado` como props.
  **Dueño único del marcado (B2/B3)**: `src/hooks/registroDeMarcas.ts` (`RegistroDeMarcas`,
  singleton `registroDeMarcas`, `clasificarFallo`, `PREFIJO_FALLO_REGISTRO`,
  `MotivoDeSuspension`). El guardado manual (`useBenchmarks`) y el automático
  (`useLogWatcher`) marcan por el mismo objeto: `marcar` es idempotente y serializada,
  `reintentarPendientes` recupera sin reanalizar y `puedeLeerse` **no** levanta la
  suspensión (una lectura correcta no acredita la escritura). `useLogWatcher` corre su
  intervalo también con la recogida apagada o suspendida por marca, para poder reintentar;
  solo se detiene ante un `estadoGlobalRoto` que declare Rust.
- **Lógica pura TS**: `src/lib/noise.ts`, `src/lib/estabilidad.ts`,
  `src/lib/pruebaLabel.ts`, `src/lib/duracion.ts`.
- **Tests**: `benchmarks.rs::tests`, `pruebas_quinta_correccion`, `pruebas_aislamiento` ·
  `mangohud.rs::tests`, `log_watcher.rs::tests`, `log_watcher.rs::pruebas_recogida`,
  `log_watcher_state.rs::tests` ·
  `components/BenchmarksView.test.tsx`, `PruebasJuego.test.tsx`, `PruebaN.test.tsx`,
  `GraficoTemporal.test.tsx`, `DashboardView.test.tsx` · `hooks/useBenchmarks.test.tsx`,
  `useMangoHud.test.ts`, `useLogWatcher.test.tsx`, **`useRecogidaAutomatica.test.tsx`**,
  **`recogida.integracion.test.tsx`** (regresiones integradas B1–B6: monta los hooks reales
  con IPC simulado) ·
  `lib/noise.test.ts`, `estabilidad.test.ts`, `pruebaLabel.test.ts`, `duracion.test.ts` ·
  fixtures reales en `tests/fixtures/mangohud/` (no se modifican).

---

## Comparación individual evaluada

Dos grabaciones, cinco dimensiones inseparables. Es la superficie de confianza mejor
documentada: motor puro en Rust, sin recálculo en la interfaz.

- **Rust**: `src-tauri/src/evaluacion.rs` — `evaluar`, `condiciones_de`,
  `ConfirmacionDeVistaPrevia`, `comprobar_confirmacion`, `MotivoDeRechazo`,
  `MIN_TIE_PERCENT`, `METODOLOGIA_INTERPRETACION` y los códigos `CONFIANZA_*`
  (en `benchmarks.rs`: `comparacion_entre`, `coinciden_por_identidad`, `mismo_juego`,
  `evidencia_de_identidad_guardada`, `causa_de_identidad`).
- **IPC**: `compare_benchmarks_evaluada`, `save_comparison_evaluada` (en `benchmarks.rs`).
- **Contrato TS**: `src/lib/api.ts::EvaluacionPersistida`, `EvaluacionDeMetrica`,
  `SavedComparison`; `src/lib/types.ts::BenchmarkComparison`.
- **Cliente**: `api.compareBenchmarksEvaluada`, `saveComparisonEvaluada`.
- **Hook/UI**: `src/hooks/useComparison.ts` (`claveDePar`, `claveDeSeleccion`) →
  `src/lib/presentacionEvaluacion.ts` (`presentarEvaluacion`, `tituloDeCabecera`) →
  `src/components/BenchmarksView.tsx`, `PruebasJuego.tsx`.
- **Lógica pura TS**: `src/lib/etiquetas.ts`.
- **Resuelto en C.1.D.4 (presentación)**: la guía rápida decía que «se comparan siempre las
  dos últimas» y que cada grabación «se guarda sola», cuando la selección es explícita.
  Ahora describe el flujo real de C.1.D.2 (se elige, y se evalúa al pulsar «Comparar»).
  Los participantes se nombran por su papel —«Referencia» / «Candidata»— y no por un orden
  temporal que el registro no afirma: `etiquetas.ts` deriva del número persistente.
- **Motivos de comparabilidad en la tarjeta de resultado (C.1.D.4)**: `presentarEvaluacion`
  ya exponía `modelo.motivos` (`EtiquetaDeCodigo[]`); `motivoDeDescriptiva`
  (`SavedComparisonDetail.tsx`, exportada) los traduce en una sola función, reutilizada por
  `ComparisonResultCard.tsx`. El bloque se muestra cuando el veredicto es
  `sin_veredicto` + `solo_descriptiva` **y** hay motivos —no por la mera ausencia de
  ganadora, que también ocurre en `mixto` y en `datos_insuficientes`—. Los motivos son de
  Rust; TypeScript no los clasifica ni los inventa.
- **Tests**: `evaluacion.rs::pruebas`, `::pruebas_c2`, `::pruebas_c3_20` (en
  `src-tauri/src/evaluacion/`) · `benchmarks.rs::tests` · `hooks/useComparison.test.tsx` ·
  `lib/presentacionEvaluacion.test.ts`, `sinReinterpretacion.test.ts`,
  `regresionesC3.test.ts` · coherencia entre vistas: `components/matrizCoherencia.test.tsx`,
  `consistencia.test.tsx`, `verdict.test.tsx`.

---

## Detalle individual de una grabación (C.1.D.3)

Lectura **de una** grabación guardada, sin compararla con nada. Es la superficie que separa
consultar de seleccionar: abrirla no dispara evaluación, no cambia la pareja elegida y no
toca el disco.

- **Componente**: `src/components/DetalleGrabacion.tsx` — presentación pura. Props
  `bench`, `procedencia` (`'historial'` \| `'comparacion_guardada'`), `identidad?`,
  `estadoIdentidad?` (`'pendiente'` \| `'resuelta'` \| `'fallida'`), `onCopy?`, `onVolver`.
  No tiene IPC propio ni efectos: no consulta nada por su cuenta. Monta `InstantaneaCard`
  en modo `soloRegistrado`.
- **Bloques** (`data-testid`): `detalle-general`, `detalle-metricas`, `detalle-muestras`,
  `detalle-contabilidad`, `detalle-apoyo`, `detalle-trazabilidad`, `detalle-notas`.
  Desde 6.4.D las tres métricas protagonistas y la fluidez **no** viven dentro del bloque de
  secundarias, que se titula **«Métricas adicionales»** para no repetir lo ya visible.
- **Bloque desplegable (`Bloque`, 6.4.D · F03)**: el `<button>` de la cabecera cubre **las dos
  líneas** —título y `resumen`—; el resumen (`detalle-muestras-resumen` en
  «Muestras y metodología») se pinta **dentro** del botón, no en un `<p>` hermano. Antes, pulsar
  el resumen no hacía nada. Contratos: un **único** `<button>` nativo por cabecera,
  `aria-expanded`, `aria-controls`, contenido desplegado **fuera** del botón (se puede
  seleccionar texto sin cerrar) y los bloques **sin** resumen conservan su cabecera de una
  línea. **Hover: `hover:bg-[var(--card-hover)]`** (6.4.D · F04), el mismo token en todas las
  cabeceras desplegables; `--bg` es más oscuro que la tarjeta y oscurecía al pasar el ratón.
- **Modo registrado**: `src/components/InstantaneaCard.tsx::soloRegistrado`. Apaga la
  consulta de `sesion_de_benchmark` (incluso al desplegar) y sustituye la sección de sesión
  por `TextoDeSesionRegistrada`: solo enseña `sesion_id` y `asociacion_sesion` persistidos.
  Sin el flag, el comportamiento es el de siempre (5.3).
  **6.4.D**: `SavedComparisonDetail` pasa el flag **explícitamente** en **ambas**
  configuraciones históricas (`soloRegistrado`, junto a `onCopy`). Sin él, una comparación
  **guardada** consultaría la sesión viva al desplegar y mostraría estado actual en lugar de lo
  persistido. Lo fija una prueba que espía `sesion_de_benchmark` y comprueba que **no se llama**
  al expandir.
- **Accesos**: `RankingCard.tsx::onOpenDetalle` (historial de Benchmarks y Pruebas del
  juego, botón `abrir-detalle-<id>`) · `SavedComparisonDetail.tsx::onOpenDetalle`
  (participantes de una comparación guardada, botón `abrir-detalle-participante-<id>`).
- **Estado**: copia de lectura (`{ bench, … }`), **nunca** el `id` rebuscado en la colección
  viva. En `DashboardView` la ficha se decide **antes** de `loading`/`error`/`selected`, para
  que una recarga o un fallo de lectura no la cierre.
- **Escape**: sin listener propio. La prioridad la resuelven los **tres** contenedores
  (`BenchmarksView`, `PruebasJuego`, `DashboardView`): confirmación > ficha > ventana. En
  `DashboardView` una confirmación abierta gana (`useConfirm` ya la cierra), y la ficha no
  arrastra el cierre de la comparación guardada.
- **Navegación (C.1.D.3 · F2)**: la posición se captura **en el manejador que abre**
  (`abrirDetalle` en `BenchmarksView`/`PruebasJuego`, `onOpenDetalle` en `DashboardView`),
  **antes** de cambiar el estado, con el DOM aún en su estado previo. Medirla en un efecto
  posterior llega tarde: el contenido ya se sustituyó y el navegador pudo recortarla. El
  efecto solo desplaza al inicio y, al volver, restaura la posición y devuelve el foco con
  `preventScroll`. Hay **dos propietarios distintos** del scroll: `App.tsx:1406`
  (`main > div.flex-1.overflow-y-auto`) para Benchmarks y Comparaciones (pantalla renombrada
  en 6.4.D: «Mis pruebas» → **«Comparaciones»**; el **identificador interno de navegación y
  los comentarios de código se conservan**, solo cambia la superficie visible), y el cuerpo de la
  ventana de `PruebasJuego` (`div.flex-1.overflow-y-auto`, con `cuerpoRef`) para Pruebas del
  juego. Si el acceso de origen desapareció, el foco va a la primera grabación de la lista o
  al contenedor. El desplazamiento se aplica con `src/lib/desplazamiento.ts::desplazar`
  (jsdom no implementa `Element.scrollTo`) y se lee con `desplazamientoDe`.
- **Correspondencia identidad/colección (C.1.D.3 · F4)**: `identidadPedida` (ref) guarda el
  mapa **junto a la `appid` y los `id` de la colección que se envió a Rust**. Al abrir solo se
  acepta la identidad si coincide con la colección vigente; si no, la ficha se presenta como
  `pendiente` y sin identidad. Es procedencia, no recálculo: la pertenencia la decide Rust.
- **Contexto (C.1.D.3 · F4)**: un cambio explícito de `currentAppid`/`appid` cierra la ficha;
  una actualización del historial del **mismo** juego no la toca. La ficha capturada conserva
  el `estadoIdentidad` del momento de abrir; no se reconstruye identidad en TS.
- **Comando y trazabilidad (C.1.D.3 · F3)**: el comando de Thoriapp (`launch_command`, con su
  procedencia según `origen_comando` y `sufijoOrigen`) y las opciones de Steam
  (`steam_command`) se presentan **separados**. No se usa `textoComando` aquí: prioriza Steam
  y ocultaría `launch_command` cuando ambos existen.
- **Métricas de fluidez (C.1.D.3 · F5)**: bloque `detalle-fluidez` con `spikes_per_min`,
  `pct_over_33ms`, `jitter_ms` y `worst_frame_ms`. Un `0` registrado es `0`; la ausencia es
  «no consta».
- **Contrato TS**: `src/lib/types.ts::Benchmark` incluye `sesion_id` y `asociacion_sesion`
  (`string`, no unión cerrada: un valor futuro se conserva y no acredita).
- **Lo que NO hace**: no usa `estabilidadDe`/`estabilidadLabel`/`smoothLabel`/`smoothScore`,
  no clasifica el rendimiento, no emite veredictos, no dibuja gráficas ni `ShaderStutterCard`,
  no añade avisos por duración corta y no recalcula ninguna métrica.
- **Tests**: `components/DetalleGrabacion.test.tsx` (incluye `F03 el resumen pertenece al
  control de la cabecera`) · `components/InstantaneaCard.test.tsx`
  (`soloRegistrado`) · `components/RankingCard.test.tsx` · `components/PruebasJuego.test.tsx`
  · `components/BenchmarksView.test.tsx` · `components/DashboardView.test.tsx` ·
  contrato serde: `benchmarks.rs::tests::la_trazabilidad_de_sesion_se_serializa_con_su_forma_exacta`,
  `::una_grabacion_sin_sesion_deja_la_asociacion_ausente_y_no_inventada`,
  `::una_grabacion_anterior_a_la_trazabilidad_de_sesion_se_sigue_leyendo`,
  `::una_asociacion_futura_se_conserva_y_no_acredita`.

---

## Comparación de grupos

Resumen estadístico de varias grabaciones por lado. **No persistida y no metodológicamente
validada** — ver `docs/ARCHITECTURE.md` §6.

- **Rust**: `src-tauri/src/stats.rs` — `compare_groups`, `GroupComparison`, `Metric`,
  `MIN_RUNS`, `PERCENTILE_NOISE_FLOOR_PERCENT`. Único consumidor: `main.rs`.
- **IPC**: `compare_benchmark_groups` (en `main.rs`, no en `benchmarks.rs`). Valida la
  selección con `benchmarks::resolver_grupos_de_comparacion`: identificadores únicos
  (`buscar_unico`), sin repetidos ni solapados entre grupos, y `mismo_juego` sobre **todas**
  las parejas (internas de cada grupo y cruzadas). Una selección inválida devuelve
  `FallaDeGrupo`, con discriminante tipado (5.4.2.A).
- **Contrato TS**: `src/lib/types.ts::GroupComparison` (por métrica) y
  `ResultadoDeGrupos` / `EvaluacionGlobal` (métricas + estado global).
- **Evaluación del conjunto (5.4.2.D)**: `stats.rs::evaluar_conjunto` decide
  `EstadoGlobal` — `favorable`, `desfavorable`, `mixto`, `parcial`, `no_concluyente`,
  `datos_insuficientes`. Solo los dos primeros permiten ganadora (`permite_ganadora`). Un
  mixto nunca la tiene; un parcial tampoco (se concluyó con parte); una métrica no
  comparable **no** suma a favor. Las pérdidas (`concluyentes_en_contra`) se conservan
  aunque el global no concluya. **No hay puntuaciones compuestas.**
- **El 0,1 % low no decide** (`Metric::decide_ganadora`): se mide, se muestra y conserva sus
  pérdidas, pero no entra en las listas que coronan; viaja en
  `EvaluacionGlobal.sin_peso_en_el_conjunto` y la tarjeta explica por qué. Su elegibilidad
  definitiva queda **pendiente de 5.4.3**; no se le transfieren umbrales individuales.
- **Identidad y atribución segura (5.4.3.C.1.A)**: la pertenencia de una grabación a un
  juego se resuelve en **una sola** función pura, `evidencia_de_identidad_guardada`
  (`benchmarks.rs`), y con la **misma** regla al guardar y al leer. Devuelve `Identidad`
  (`appid` efectivo, `nombre`, `calidad`, `procedencia`, `appid_observado`, `asociacion`,
  `pertenencia`).
  - **Dos dimensiones distintas**, y confundirlas fue el defecto de la primera versión:
    - `CalidadDeIdentidad` (`Acreditada` | `Probable` | `Desconocida` | `Contradictoria`)
      dice **de dónde salió** el AppID.
    - `Pertenencia` (`Acreditada` | `PorNombre` | `Pendiente` | `Desconocida` |
      `Contradictoria`) dice **qué se puede hacer** con él. Es la que decide.
  - `PorNombre` es la identidad **legítima sin AppID**: juegos externos a Steam y
    grabaciones históricas. `Pendiente` (hay AppID pero no consta que sea suya) y
    `Desconocida` (hubo un intento fallido de identificar) **no** son lo mismo.
  - `mismo_juego` exige `Acreditada` o `PorNombre` en **ambos** lados. `Pendiente` no
    compara **ni por AppID ni cayendo a nombre**. `acredita_appid` se usa donde la
    comparación depende del número.
  - `juego_coincide` usa `permite_mostrar_en_ficha` (todo menos contradictorio): la Prueba 1
    con identidad `Probable` **se ve** en su ficha. Es la recuperación real, y **no** exige
    reescribir `benchmarks.json`.
  - `juego_borrable_en_bloque` autoriza solo `Acreditada` (compara por AppID) o `PorNombre`
    (compara por nombre, sin tolerancia a prefijos). Nunca cae a nombre para `Pendiente` ni
    para un AppID inferido. El borrado **individual** por id sigue disponible.
  - `Identidad::autoriza_borrado_masivo` y `acredita` quedan como API de contrato, usadas por
    las pruebas del alcance del borrado.
  - Solo se **promueve** a AppID de juego lo que acredita (`acredita_appid`). El AppID
    observado sin acreditar se conserva como `Probable`: la prueba se ve, no se declara
    confirmada, y su fichero **no** se reescribe.
  - La **asociación** se persiste en `Benchmark::asociacion_sesion` (`Option<String>`,
    `#[serde(default, skip_serializing_if)]`, texto de `Asociacion::como_texto`). Un texto
    desconocido se lee como no acreditado (`asociacion_desde_texto`): un archivo de una
    versión futura no puede inventar una verificación.
  - `save_benchmark` resuelve en este orden: atribución (**una** lectura de la sesión, que
    viaja con su instantánea) → identidad **con esa evidencia** → `asignar_numero` →
    snapshot → persistir → comprobar que sobrevivió al recorte → `anotar_grabacion`. La
    evidencia de sesión entra en la identidad **antes** de numerar porque en una grabación
    nueva `snapshot` es `None`; si no, la serie se abría bajo `name:` en vez de `appid:`.
  - `sessions_service::asociar_grabacion_con_sesion` devuelve id **y** sesión de la **misma**
    lectura; `asociar_grabacion` se conserva como envoltorio. Declara `Ambigua` solo cuando
    **empatan** a la fuerza máxima; una candidata estrictamente superior descarta la
    ambigüedad de las inferiores.
  - `asignar_numero` traslada el **techo** del contador `name:` al `appid:` al promover,
    solo cuando la identidad lo acredita. No fusiona claves dudosas, no renumera y no
    reutiliza números.
  - La evidencia de identidad de una sesión la aporta `sessions::evidencia_de_identidad`:
    AppID coincidente, AppID que contradice, o nombre observado normalizado. Un nombre
    genérico (`wine`, `proton`, `steam`, `gamescope`, `lutris`) o de menos de
    `MIN_CARACTERES_NOMBRE_EVIDENCIA` (3) **no** es evidencia. No se usa la tolerancia de
    prefijo de `nombres_compatibles`, que es de presentación.
  - `sessions::decidir_asociacion` comprueba la **identidad primero**. Una sesión **abierta**
    puede acreditar usando `ultima_observacion` (la última vez que se **vio vivo** el
    proceso): no se inventa fecha de cierre ni se usa la hora actual.
    `VisibilidadPerdida` no cuenta como ejecución observada. Sin duración, `0`, negativa o
    no finita → `Probable`.
  - `get_benchmarks_dir` admite `THORIAPP_BENCHMARKS_DIR` **solo bajo `cfg(test)`**, para que
    las regresiones de persistencia no toquen el historial del usuario.
  - `save_benchmark` es el comando IPC y solo **delega** en `save_benchmark_con(servicio, …)`,
    que es el cuerpo real del guardado con el servicio de sesiones como dependencia
    explícita. Producción pasa el servicio global; las pruebas, uno aislado con su
    `sessions.json` en temporal. No hay contenedor de dependencias ni bus de eventos.
  - `identidades_del_historial` (IPC) devuelve `HashMap<String, IdentidadParaFicha>`: la
    pertenencia de cada grabación **resuelta en Rust**, con `se_muestra`, `comparable`,
    `aviso` y `explicacion`. Es la **única** fuente de comparabilidad en TypeScript: la
    consultan `PruebasJuego` y `BenchmarksView`, y de ella comen `RankingCard`
    (`clasificar`) y `SelectorDeGrupos` (vía `useSeleccionDeGrupos`). Respuesta ausente,
    vacía o fallida ⇒ nada comparable. TypeScript no reimplementa la política.
  - `SituacionDeIdentidad` (`Pendiente`, `Contradictoria`, `JuegosDistintos`) con
    `codigo()` y `mensaje()`: el motivo de un rechazo se decide en Rust y viaja tipado.
    `ErrorDeEvaluacion::IdentidadNoComparable { situacion, mensaje }` lo lleva por IPC;
    `lectura_fallida` queda solo para lecturas que fallan de verdad.
    `FallaDeGrupo::IdentidadIncompatible` añade `situacion` y `mensaje` con el mismo texto
    para las dos superficies.
  - `save_benchmark_con` **no** figura en `main.rs` (no es un comando): solo el comando
    público está en el `invoke_handler`.
  - `Pertenencia` se decide así en la rama con AppID principal: `ObservadoEnProceso`,
    `ConfirmadoPorUsuario` y `DeclaradoPorUsuario` → `Acreditada`; `Inferido` y cualquier otra
    procedencia → `Pendiente` (visible, no comparable, no borrable en bloque); `Desconocido`
    → `Acreditada` **solo** si la grabación es histórica (sin instantánea).
  - Un `asociacion_sesion` presente pero **ilegible** cuenta como asociación dudosa
    (`Pendiente`), no como ausencia de intento.
  - `asignar_numero(data, benchmark, identidad_resuelta)` recibe la identidad ya resuelta
    **antes** de construir la instantánea; no la re-deduce.
  - `identidad_sin_instantanea` resuelve una grabación nueva que tuvo un intento de asociación
    no acreditado **sin** la excepción de compatibilidad histórica.
  - La homonimia se mira en el AppID principal **y** en el observado del snapshot.
  - `asignar_numero` solo traslada el techo `name:` → `appid:` si la grabación lo acredita y
    la serie antigua lo demuestra: **todas** sus identidades conocidas coinciden, o ninguna
    lleva AppID y no hay otro AppID bajo ese nombre. Los contadores ajenos no intervienen.
- **Agrupación por juego**: `benchmarks_del_mismo_juego` (IPC) decide con `juego_coincide`
  qué grabaciones forman el grupo de la más reciente. La interfaz **no** reimplementa la
  identidad: `todasDelMismoJuego` se retiró por ser una segunda política más estricta
  (partía «Deskrawl» / «Deskrawl: Idle ARPG» y descartaba pruebas sin AppID).
- **Elección de juego para comparar**: `juegos_del_historial` (IPC) agrupa el historial en
  juegos con la **misma** `juego_coincide`, de la actividad más reciente a la más antigua.
  Alimenta el desplegable de `SelectorDeGrupos` en la pestaña general de Benchmarks; al
  cambiar de juego se limpia selección y resultado. Solo se pinta si hay más de un juego.
- **Pruebas permanentes de los fixtures** sobre
  `tests/fixtures-validacion-grupos/benchmarks.json`:
  - `pruebas_fixtures_validacion_visual`: recorre la lectura de producción (`trim_history`)
    y falla si algún juego excede `MAX_BENCHMARKS_PER_GAME`, si una fecha es imposible o si
    falta un grupo documentado.
  - `pruebas_fixtures_estados_documentados`: reproduce `compare_benchmark_groups` **entera**,
    `contextualizar_grupo` incluido, y fija el estado de cada escenario. Una prueba aparte
    (`saltarse_la_contextualizacion_daria_un_estado_falso`) existe porque la versión
    anterior se saltaba ese paso: las filas llegaban sin condiciones de comparabilidad, el
    conjunto se daba por acreditado y BETA salía `Favorable` cuando la app decía `Parcial`.
- **Cadena única (5.4.2.E)**: `benchmarks::comparar_grupos_contextualizados` — agrupa las tres
  métricas, llama a `contextualizar_grupo` en cada fila y a `evaluar_conjunto`. La usan el
  IPC `compare_benchmark_groups` y las pruebas de los fixtures, así que no hay dos versiones
  de la secuencia. `benchmarks::columna` lee los valores por métrica en un solo sitio.
  Una prueba que duplicara la cadena podía saltarse la contextualización; eso fue
  exactamente el origen del falso `Favorable` de BETA.
  - **Invariante de la lista de condiciones**: `la_contextualizacion_emite_las_cuatro_condiciones_una_vez`
    (`pruebas_grupos_a`) comprueba que `contextualizar_grupo` emite las **cuatro** condiciones
    **sin repetir ninguna**. Es la garantía del *constructor*.
  - **Garantía defensiva del *validador***: `comparabilidad_global` exige cada condición de
    `CONDICIONES_OBLIGATORIAS` exactamente una vez, sin sobrantes. Las pruebas directas viven
    en `stats::pruebas_comparabilidad_estructural`: duplicadas, ausente-sustituida,
    duplicada-de-más, las cuatro correctas, orden invertido, precedencia de `Incompatible` y
    que una estructura incorrecta **no corone ganadora**. Cuatro copias de una condición
    fallan las cuatro primeras.
- **Presentación**: `GroupComparisonCard` pinta el código del conjunto y las métricas; el
  intervalo es por métrica. `textoVeredicto` es la única redacción por métrica, y
  `textoDescartes` dice **cuántas grabaciones se descartaron y por qué** usando
  `presentadas`, `validas` y `exclusiones` del contrato Rust: «faltan datos» y «se
  descartó un dato no válido» son cosas distintas. Devuelve **frases sueltas que se pintan a
  la vista** bajo el veredicto de la fila. Antes viajaba solo en el `title` del `tr`, así que
  el dato existía en el DOM pero no en pantalla: GAMMA parecía no informar del descarte. La
  prueba lo exige **visible** (`getByText`), no como atributo, tras comprobarse que la
  anterior leía `getAttribute('title')` y daba por buena una fila sin texto.
- **Cliente**: `api.compareBenchmarkGroups`.
- **Selección explícita (5.4.2.C)**: `src/hooks/useSeleccionDeGrupos.ts` — hook **único**
  compartido por las dos superficies. Mantiene la selección en memoria, impide que una
  grabación esté en los dos grupos (`sinSolapar`), descarta ids borrados (`idsVigentes`),
  invalida el resultado al cambiar selección o historial y descarta respuestas tardías
  (A→B→A) comparando la clave vigente. **No persiste nada.**
  La partición automática por mitades se retiró: sin selección válida **no se llama** al
  backend.
- **C.1.D.2 — selector unificado.** Desde C.1.D.2 hay **una** selección, **un** botón y
  **un** coordinador para las dos superficies. `hooks/useSeleccionUnificada` no existe: la
  unificación vive en `useSeleccionDeGrupos` (selección + ciclo de evaluación) y en
  `hooks/useComparacionUnificada.ts` (despacho por cardinalidad):
  - `operacionDeSeleccion(seleccion)` → `'individual' | 'grupos' | 'ninguna'`. **Función
    pura**: decide a qué comando se pregunta según cuántas pruebas haya por lado. Es
    orquestación de interfaz, no comparabilidad.
  - `useComparacionUnificada({ benchmarks, identidades, consulta, guardadoEnVuelo })`
    devuelve `{ seleccion, operacion, parIndividual, comparar, puedeComparar }`. `comparar`
    es el **único** gesto de evaluación y va a `ejecutarCon` (un solo ciclo de generación y
    cerrojo para los dos caminos).
  - `hooks/useSeleccionIndividual.ts` **se retiró** (sin consumidores): su evaluación vive en
    `ejecutarCon`, para que generaciones y cerrojos sean los mismos en los dos caminos.
  - Presentación separada: `components/ComparisonResultCard.tsx` (tarjeta individual,
    extraída de `BenchmarksView`) y `components/comparisonRows.ts` (filas de métrica
    compartidas). `BenchmarksView` las reexporta para no romper importaciones existentes.
  - **Cambio observado ≠ veredicto (6.4.D · UX-02)**: cada fila de `comparisonRows` declara
    `higherIsBetter`; `BenchmarksView` lo usa **tal cual** —sin inventar orientación— para
    pintar la **dirección descriptiva** del número en la columna «Cambio observado»
    (`data-cambio-direccion`, tokens `--cambio-favorable` / `--cambio-desfavorable`). La
    columna «Resultado» **sigue viniendo de Rust** (`preferencia`). Los colores describen la
    dirección del número y **no son evidencia de mejora estadística**: una fila puede mostrar
    cambio favorable y resultado desfavorable, y es correcto. **Orientación no booleana,
    `change` cero o no finito ⇒ neutro** (F02), sin color.
  - El guardado solo existe en la pareja 1+1: `useComparison` recibe la confirmación ya
    presentada mediante `ConfirmacionExterna { confirmacion, vigente }` (fuente **única**, sin
    reevaluar) y conserva su ciclo de dudas por par, cerrojo síncrono, relectura y
    protección de duplicados.
- **Hook/UI**: `SelectorDeGrupos.tsx` (selector, usa «Prueba N») →
  `GroupComparisonCard.tsx`, montado desde `BenchmarksView.tsx` y `PruebasJuego.tsx`.
  El texto de estado sin evaluación se decide en `textoDeSeleccionSinEvaluar` (F3): vacía,
  incompleta y completa-pendiente-de-comparar son tres mensajes distintos.
  `GroupComparisonCard` cuenta las grabaciones con `presentadas` —lo que el usuario eligió—
  y **no** con `validas` de una métrica (F1); el aviso de `MIN_RUNS` sigue mirando `validas`.
  `useSeleccionDeGrupos(benchmarks, identidades)` solo deja seleccionar lo que Rust declara
  `comparable === true`; el resto se ve, con el motivo, pero sin botones activos. `alternar`
  rechaza añadir un id no elegible y el estado interno se purga ante **pérdida confirmada**
  (ausente del historial o declarada no comparable), nunca durante una recarga.
  - Las vistas vacían el mapa de identidades **antes** de pedir el nuevo: sin identidad
    vigente no hay comparación posible. En `useComparison`, `identidad_no_comparable` es
    error de **dominio** (se muestra el texto de Rust) y no dispara la recuperación por
    relectura, que queda para fallos de transporte.
- **Puntos de entrada múltiples**: `GroupComparisonCard` se renderiza desde **dos** vistas
  (`BenchmarksView` y `PruebasJuego`, esta última montada por `App.tsx`). Cualquier cambio de
  contrato afecta a las dos.
- **Tests**: `stats.rs::tests` (incluye 5.4.2.D: contradictorios, parciales,
  insuficientes, comparabilidad desconocida, ausencia y códigos) · `stats/stats_b3.rs`
  (validación matemática de 5.4.3.B.1.b: enumeración exacta del bootstrap, cuantiles
  interpolados, asimetría de `pct_change`, convergencia Monte Carlo, respeto de `MIN_RUNS`;
  y piloto de rendimiento `piloto_b1c`, **ignorado por defecto**) · `stats/infra_experimental.rs`
  (armazón experimental 5.4.3.B.1.a: identidad de celda, semillas derivadas, resultados
  versionados, reanudación y límites, recuperación de un último registro cortado con
  evidencia en `<fichero>.danado`; **sin experimentos**, los aportan B.2/B.3/B.9) ·
  `stats/stats_b2.rs` (experimentación masiva 5.4.3.B.2, **bajo `cfg(test)`**: referencias
  analíticas independientes de la ruta de producción, familias sintéticas —iid, AR(1),
  picos, ráfagas, prefijos—, celdas de B4/B5/B6 y de veredictos V1–V8, `calcular_celda` y
  `ejecutar_fase` como ejecutores, y la contabilidad en cuatro conceptos separados —bases
  lógicas, generaciones físicas, regeneraciones intencionadas y reutilización real de
  datos—; los 6 tests `#[ignore]` son las corridas definitivas y de comprobación real, que
  **no** se ejecutan por defecto) · `stats/stats_b3.rs::pruebas_b3d_definitivo`
  (experimentación definitiva 5.4.3.B.3, **bajo `cfg(test)` y `#[ignore]`**; cinco puntos de
  entrada `b3d_b9a_contaminacion_definitivo`, `b3d_b9b_heterogeneidad_definitivo`,
  `b3d_b9c_inversion_definitivo`, `b3d_global_definitivo` y `b3d_factorial_definitivo`, que
  escriben en `THORIAPP_B3D_DIR`; **no** se ejecutan por defecto y **no** son parte de la
  suite de CI. Resultados y cifras de referencia en `docs/evidencia-estadistica-b3-b4.md`)
  · `benchmarks.rs::pruebas_grupos_a` (entrada de la puerta:
  identidad, ids ambiguos/repetidos/solapados, grupos vacíos, incompatibilidad fuera de la
  primera posición) · `benchmarks.rs::pruebas_grupos_b` (comparabilidad, variable declarada,
  ausencia, serialización del error) · `benchmarks.rs::pruebas_identidad_real` (fixture del
  caso real de CachyOS: Prueba 1 pendiente y Prueba 2 acreditada; motivo tipado, texto que
  nombra la prueba y distinción frente a juegos distintos) ·
  `hooks/useSeleccionDeGrupos.test.tsx` (selector: duplicados, borrado de una seleccionada,
  cambio de juego, respuesta tardía A→B→A, error tipado) ·
  `hooks/useComparacionUnificada.test.tsx` (C.1.D.2: tabla de cardinalidad, pareja
  invertida, selección más amplia, transiciones 1+1↔1+2, una petición por clic, rechazo
  individual como `rechazada_individual`, A→B→A obsoleto, identidad pendiente, guardado en
  vuelo) · `components/ComparacionUnificadaIntegracion.test.tsx` (integración real de
  `BenchmarksView` + `SelectorDeGrupos` + hooks; solo se simula el IPC: U1 guardado de la
  confirmación exacta, U2 cierre en su dueño, U3 cerrojo de guardado, respuesta perdida,
  duda por par) · `components/SelectorDeGrupos.test.tsx` (F3: 1+2, 1+1, incompleta, vacía,
  identidad pendiente y vuelta a incompleta) ·
  `benchmarks.rs::pruebas_contrato_selector_unificado` (7: sobre, omisión de opcionales,
  códigos de métrica, identidad de cinco campos, ida y vuelta) ·
  `components/GroupComparisonCard.test.tsx`, `PruebasJuego.test.tsx`,
  `RankingCard.test.tsx` y `lib/ranking.test.ts` (sin comparables no hay ganadora ni
  porcentajes).
  **No hay test del comando IPC.**

---

## Snapshots de configuración e instantáneas

Fotografía inmutable por prueba: identidad, configuración y entorno declarado.

- **Rust**: `src-tauri/src/benchmarks.rs` — `SnapshotConfig`, `IdentidadInstantanea`,
  `ConfigInstantanea`, `EntornoInstantanea`, `HardwareDeLaGrabacion`, `ResumenOriginal`,
  `ConProcedencia`, `Procedencia`, `SNAPSHOT_SCHEMA_VERSION`. Detección del entorno actual en
  `src-tauri/src/hw.rs::detect`.
- **Procedencia de la configuración (C.1.B)**: en `benchmarks.rs` —
  `Temporalidad`, `OrigenDeLaConfiguracion`, `JuegoDeLaConfiguracion`,
  `ConfiguracionDeThoriapp`, `configuracion_de_thoriapp` (única fuente de qué configuración
  se registra), `foto_de_sesion_utilizable`, `ventana_de_la_grabacion`, `fin_de_la_grabacion`,
  `temporalidad_de_la_configuracion`, `procedencia_del_comando`, `opciones_de_steam`
  (`Procedencia::LeidoDeSteam` + fecha de la lectura de **este** guardado),
  `comando_de_la_foto` (recupera el comando de la foto ya seleccionada, sin política nueva) y
  `construir_snapshot`. La foto almacenada es `sessions::ConfiguracionCapturada`, que incluye
  `modo_proton` y `cambios_sin_guardar` (`Option<ConProcedencia<bool>>`, `serde(default)`:
  ausente = desconocido, nunca `false`). `revision_motor` queda deliberadamente en `None`.
- **IPC**: dentro de `save_benchmark` / `load_benchmarks`; no hay comando propio. La foto de
  sesión entra por `fijar_configuracion_de_sesion` (ver más abajo).
- **Contrato TS**: `src/lib/types.ts::SnapshotConfig`, `IdentidadInstantanea`,
  `ConfigInstantanea`, `EntornoInstantanea`, `HardwareDeLaGrabacion`, `ResumenOriginal`,
  `ConProcedencia`, `Procedencia`, `Temporalidad`.
- **Hook/UI**: `src/hooks/useBenchmarks.ts` (`avisoDeOrigen`: traduce el origen del comando,
  y usa el resultado **persistido** por el backend, no lo que envió React) →
  `src/components/InstantaneaCard.tsx` (`textoDeTemporalidad`; la fecha que se muestra es la
  de **adquisición** del comando, no la de construcción de la instantánea).
- **Tests**: `components/InstantaneaCard.test.tsx` · `hw.rs::tests`, `mangohud.rs::tests` ·
  `benchmarks.rs::pruebas_persistencia` (regresiones `c1b_*`: recuperación del comando desde
  la foto, comando de editor posterior, foto de otro juego, recuento de Proton y cambios sin
  guardar, fecha de la lectura de Steam y no-refechado del valor histórico) ·
  guardas de datos: `src/lib/hardwareData.test.ts` (valida `src-tauri/games.json` contra los
  tags de `hw.rs`) y `src/lib/origen.test.ts` (valida `sufijoOrigen`/`textoComando` de
  `BenchmarksView`) **sin módulo fuente propio** — no borrar como «huérfanos» ·
  interpretación de métricas en `docs/mangohud-summary.md`.

---

## Diagnóstico de shaders

- **Rust**: `src-tauri/src/shaders.rs` — `get_shader_cache`, `ShaderCache`.
  Ventana y umbral en `benchmarks.rs` (`SHADER_WINDOW_SECONDS`,
  `SIGNIFICANT_SHADER_PENALTY`, `ShaderStutter`).
- **IPC**: `get_shader_cache` (en `shaders.rs`).
- **Cliente**: `api.getShaderCache`.
- **Hook/UI**: `src/hooks/useShaderCache.ts` → `src/components/ShaderStutterCard.tsx`.
- **Lógica pura TS**: `src/lib/shaders.ts`.
- **Tests**: `shaders.rs::tests` · `components/ShaderStutterCard.test.tsx` ·
  `lib/shaders.test.ts`.

---

## Hardware y rankings

Dos fuentes que **no se mezclan**: lo que registró MangoHud y lo detectado al analizar.

- **Rust**: `src-tauri/src/hw.rs` (`Hardware`, `Vendor`, `detect`),
  `src-tauri/src/cpu_rank.rs` (`CPUS`), `src-tauri/src/gpu_rank.rs` (`GPUS`).
- **IPC**: `get_hardware` (en `main.rs`).
- **Contrato TS**: `src/lib/types.ts::Hardware`, `HardwareResponse`.
- **SEG-06**: `hw.rs::ram_desde_meminfo` valida `MemTotal` (kB positivos, sin
  ambigüedad); `Hardware.ram_gb` es `Option<f32>` y viaja como `number | null`.
  `GameHeaderControls.tsx` muestra «Sin dato» si falta RAM; `benchmarks.rs::ram_para_instantanea`
  conserva ausencia y procedencia sin cambiar el esquema histórico.
- **Cliente**: `api.getHardware`.
- **Hook/UI**: `src/hooks/useHardware.ts` → `src/components/DashboardView.tsx`,
  `RankingCard.tsx`, `GameCard.tsx`.
- **Lógica pura TS**: `src/lib/ranking.ts`, `src/lib/format.ts`.
- **Tests**: `hw.rs::tests`, `cpu_rank.rs::tests`, `gpu_rank.rs::tests` ·
  `components/DashboardView.test.tsx`, `RankingCard.test.tsx` · `lib/ranking.test.ts`,
  `format.test.ts`, `hardwareData.test.ts` (guarda de `games.json`, ver *Snapshots*).

---

## Anticheat, ProtonDB y requisitos

- **Rust**: `src-tauri/src/anticheat.rs`, `src-tauri/src/proton_pulse.rs`,
  `src-tauri/src/requirements.rs`, `src-tauri/src/net.rs` (`MAX_RESPONSE_BYTES`,
  `MAX_CATALOG_BYTES`).
- **IPC**: `get_anticheat_info` (en `anticheat.rs`), `get_proton_pulse_reports`
  (en `proton_pulse.rs`), `get_requirements` (en `main.rs`).
- **Cliente**: `api.getAnticheatInfo`, `getProtonPulseReports`, `getRequirements`.
- **Hook/UI**: `src/hooks/useGameDetails.ts` → `src/components/CompatTab.tsx`,
  `ProtonPulseCard.tsx`, `RequirementsCard.tsx`.
- **SEG-06**: `Machine.ram_gb` opcional; `evaluate` mantiene márgenes existentes,
  emite `Unknown` si el mínimo de RAM es evaluable pero falta la RAM del equipo,
  e impide confirmar el mínimo global salvo que exista un `Fail` acreditado.
  Regresiones `seg06_*` en `hw.rs`, `requirements.rs`, `benchmarks.rs` y
  `[SEG-06]` en `GameHeaderControls.test.tsx` y `RequirementsCard.test.tsx`.
- **Lógica pura TS**: `src/lib/anticheat.ts`.
- **Tests**: `anticheat.rs::tests`, `proton_pulse.rs::tests`, `requirements.rs::tests`,
  `net.rs::tests` · `components/CompatTab.test.tsx`, `ProtonPulseCard.test.tsx`,
  `RequirementsCard.test.tsx` · `lib/anticheat.test.ts`. El test
  `anticheat::tests::manual_descarga_y_busca_appids_reales` está `#[ignore]`: usa red real.

---

## Observador de sesiones

Experimental, **activado por defecto si no hay preferencia explícita (8.D)**; apagado ante
error de lectura inicial. Único componente que lee `/proc` de forma continua.
Arquitectura y garantías: `docs/sesiones-de-ejecucion.md`.

- **Rust**: `src-tauri/src/sessions_service.rs` (`ServicioDeSesiones`, `servicio`,
  `servicio_en`, `EstadoDelObservador`, `ruta_por_defecto`, `CERROJO_DE_PASADAS`,
  `CERROJO_SESIONES`, `refrescar_cobertura_de`, `sesion_refrescable`, `grupo_exclusivo_de`,
  `asociar_en`, `asociar_en_el_estado`, `mismo_arbol`, `grupo_de_la_ejecucion`),
  `src-tauri/src/sessions.rs` (`SesionDeEjecucion`, `IdentidadDeSesion`, `RasgosDeProceso`,
  `EvidenciaProceso`, `OrigenAppId`, `decidir_asociacion`, **`evaluar_asociacion`**, `Asociacion`,
  **`Impedimento`**, **`Evaluacion`**, `SESSIONS_SCHEMA_VERSION`),
  `src-tauri/src/proceso_linux.rs`, `src-tauri/src/evidencia_proceso.rs`,
  `src-tauri/src/diagnostico_procesos.rs` (`VARIABLE`),
  `src-tauri/src/fixtures_procesos.rs` (topologías de `/proc` de prueba).
- **Refresco bajo demanda (C.1.D.1.B)**: `benchmarks.rs::merece_una_observacion`,
  `ventana_para_asociar`; `sessions_service.rs::refrescar_cobertura_de`.
  **Frontera de soporte del observador (PUB-STEAM.2.B, S.1.R1)**: en `sessions_service.rs`,
  `lanzador_declarado_del_grupo`, `es_hijo_de_la_cadena_de_steam`, `grupo_admitido`,
  `politica_de_soporte` (`politica_inyectada` `#[cfg(test)]` vía `soportado_con`),
  `ResultadoDeData::grupos_no_admitidos`. Se aplica en creación (`paso()`, solo crea si
  `grupo_admitido`), continuidad y refresco (`refrescar_cobertura_de`, `data_actualizada`:
  un grupo propio excluido se conserva intacto y no cuenta como ausencia). Clasificación
  **heurística**: envoltorios `lutris`/`heroic`/`umu`/`heronite` → lanzador externo; si no,
  AppID positivo no contradictorio → `steam`; el resto, `externo` solo si sus padres tienen un
  eslabón de Steam. No exige `SteamClientLaunch`. Pruebas:
  `sessions_service.rs::pruebas_frontera_de_soporte` (15).
  **`evaluar_asociacion` es la autoridad única** de asociación e impedimento; toda regla nueva
  del observador delega en ella. Un escaneo solo se hace si el impedimento es
  `Impedimento::CoberturaTemporal`; cualquier otro se abstiene sin escanear.
- **IPC**: `estado_observador`, `configurar_observador`, `listar_sesiones`,
  `sesion_de_benchmark`, `asignar_juego_a_sesion`, `fijar_pista_de_juego`,
  `fijar_configuracion_de_sesion`. Todos en `main.rs`. Este último lleva la foto completa:
  `comando`, `procedencia`, `perfil`, `opciones_steam`, `appid`, `game_name`, y —desde
  C.1.B— `modo_proton` y `cambios_sin_guardar` (`Option<bool>`; `None` = no consta, no se
  convierte en `false`).
- **Cliente**: `api.estadoObservador`, `configurarObservador`, `listarSesiones`,
  `sesionDeBenchmark`, `asignarJuegoASesion`, `fijarPistaDeJuego`,
  `fijarConfiguracionDeSesion`.
- **Hook/UI** (8.D): `src/hooks/useObservador.ts` coordina consulta, cambio y reconciliación
  en `App.tsx`; `SettingsView.tsx` controla la preferencia y `Sidebar.tsx` conserva el indicador.
  `estado_observador` incluye `error_preferencia`; `configurar_observador` rechaza el IPC
  si no se guarda, aunque se aplique en memoria. Otros consumidores directos: `src/App.tsx`
  (`fijarConfiguracionDeSesion`), `src/components/InstantaneaCard.tsx`
  (`sesionDeBenchmark`), `src/components/BenchmarksView.tsx` (`fijarPistaDeJuego`).

- **Tests**: `sessions.rs::tests`, `sessions_service.rs::tests`, `pruebas_id_de_sesion`,
  `pruebas_continuidad_de_sesion`, **`pruebas_reparacion_transaccional`** (C1–C34: guardado
  transaccional, refresco bajo demanda, exclusividad de atribución, contadores de escaneo),
  **`pruebas_frontera_de_soporte`** (PUB-STEAM.2.B: frontera Steam del observador) ·
  `proceso_linux.rs::tests`, `pruebas_topologia_real` · `evidencia_proceso.rs` (6 módulos) ·
  `diagnostico_procesos.rs::pruebas`.
- **Antes de tocar concurrencia**: respeta el orden de cerrojos
  `CERROJO_BENCHMARKS → CERROJO_DE_PASADAS → CERROJO_SESIONES → CACHE/configuracion`
  (`docs/ARCHITECTURE.md` §7). El inverso interbloquea.

## Recogida automática: ciclo de consulta y avisos (C.1.D.4)

- **Rust**: `log_watcher.rs` — `EstadoDeRecogida` (campos `activo`, `decidido`,
  `referencia_vigente`, `suspendida`, y los opcionales **`detalle`** y **`corrupto`**),
  `estado_recogida`, `inicializar_recogida`, `configurar_recogida`; `log_watcher_state.rs`.
- **Contrato TS**: `src/lib/types.ts::EstadoDeRecogida`, con los nombres **serializados** de
  Rust (`referencia_vigente`, no `referenciaVigente`) y los opcionales como `detalle?` y
  `corrupto?`: ausentes significa «no hay suspensión», no cadena vacía ni `false`.
- **Ciclo de consulta**: `src/hooks/useRecogidaAutomatica.ts` modela el sondeo con un valor
  único `{ carpeta, fase, motivo }` —fase `pendiente` | `fallida` | `resuelta`—, más el reposo.
  Un valor único impide combinaciones contradictorias que sí eran representables con banderas
  sueltas. **Fallida no es desactivada**: el aviso de fallo es persistente y no presenta la
  recogida como apagada por el usuario. El ciclo se serializa (`enSerie`) para que una
  respuesta antigua no pise a una nueva.
- **UI**: `src/components/BenchmarksView.tsx` — el mensaje de usuario sale de `suspendida`
  (español, sin códigos del sistema); `detalle` se muestra aparte, dentro de un desplegable
  «Ver detalle técnico». Su indicador visual usa `--action` y el `group` va en el `<details>`
  —cuyo `open` alimenta el selector `group-open:`—, no en el `<summary>`.
- **Tests**: `hooks/useRecogidaAutomatica.test.tsx` (fases, serialización, fallo persistente)
  · `components/BenchmarksView.test.tsx` (rotulado, desplegable, ausencia de estado React) ·
  `log_watcher.rs::tests`.

---

## Persistencia, versiones y cerrojos

No hay comando propio: cada operación escribe a través de su módulo dueño.

- **Rust**: `benchmarks.rs` — `get_benchmarks_dir`, `get_benchmarks_file`,
  `SavedComparisonsData`, `ErrorDatos`, `escribir_atomico`, `CERROJO_BENCHMARKS`,
  `CERROJO_COMPARACIONES`, `BENCHMARKS_SCHEMA_VERSION`, `COMPARISONS_SCHEMA_VERSION`,
  **`ResultadoDeGuardado`**, **`ruta_de_origen`**, **`benchmark_de_esa_ruta`**.
  `profiles.rs` — `get_profiles_dir`, `get_profiles_file`.
  `sessions_service.rs::ruta_por_defecto`, `CERROJO_DE_PASADAS`, `CERROJO_SESIONES`.
  `log_watcher_state.rs::state_file`.
- **Guardado de un benchmark**: la detección de duplicados por ruta y el recorte por retención
  (`MAX_BENCHMARKS_PER_GAME = 10`) ocurren **dentro** de la sección crítica, sobre el estado
  releído. Un rechazo no escribe, no numera y no recorta.
- **Alcance de la retención (C.1.D.4)**: la retención es **por historial** (`game_key`, que
  usa `app_id` y cae al nombre normalizado) y afecta **solo a grabaciones**. Se conserva el
  conjunto de las 10 más recientes de esa clave; los demás historiales no se tocan.
- **Las comparaciones guardadas no tienen retención**: `saved_comparisons.json` solo pierde
  una entrada si el usuario la borra (`delete_comparison`, `delete_all_comparisons`). La
  retención de 10 grabaciones no lo recorta, y la presentación no sugiere lo contrario.
- **IPC**: `load_comparisons`, `delete_comparison`, `delete_all_comparisons` (en
  `benchmarks.rs`).
- **Contrato TS**: `SavedComparison`, `ComparacionLeida`, `EstadoDeLaEvaluacionLeida`.
- **Cliente**: `api.loadComparisons`, `deleteComparison`, `deleteAllComparisons`.
- **Hook/UI**: `src/hooks/useSavedComparisons.ts` (`COMPARISONS_CHANGED_EVENT`,
  `notifyComparisonsChanged`) → `src/components/SavedComparisonDetail.tsx`.
- **Tests**: `benchmarks.rs::pruebas_aislamiento` · `profiles.rs::tests` ·
  `sessions_service.rs::pruebas_reparacion_transaccional` · `log_watcher_state.rs::tests` ·
  `stats/stats_b2.rs::pruebas_manifiesto_real` (aislamiento B4: `DirectorioDePrueba`,
  directorios exclusivos por invocación, limpieza RAII) ·
  `components/SavedComparisonDetail.test.tsx`, `comandoRegistrado.test.tsx` (prueba
  `SavedComparisonDetail`, `diffComandos`, `tokenizarComando`) · `lib/api.test.ts`.
- **Antes de tocar un formato persistido**: contrato completo en
  `docs/ARCHITECTURE.md` §4.

---

## Diagnóstico, entorno y arranque

- **Rust**: `src-tauri/src/main.rs` (setup, un solo binario, sin `lib.rs`),
  `src-tauri/src/preflight.rs` (`get_runtime_env_command`),
  `src-tauri/src/diagnostico_procesos.rs`, `src-tauri/src/test_entorno.rs`.
- **IPC**: `get_runtime_env_command` (en `preflight.rs`).
- **Contrato TS**: `src/lib/types.ts::RuntimeEnv`.
- **Cliente**: `api.getRuntimeEnv`.
- **Hook/UI**: `src/hooks/useRuntimeEnv.ts` → `src/components/Topbar.tsx`, `App.tsx`.
- **Lógica pura TS**: `src/lib/preflight.ts`.
- **Tests**: `preflight.rs::tests`, `test_entorno.rs::tests`,
  `diagnostico_procesos.rs::pruebas` · `lib/preflight.test.ts`.

---

## Presentación transversal

Afecta a todas las vistas; no pertenece a una funcionalidad.

- **Modelo único**: `src/lib/presentacionEvaluacion.ts` — `presentarEvaluacion`,
  `presentarGuardada`, `estadoDeEvaluacionGuardada`, `tituloDeCabecera`,
  `ModeloDePresentacion`.
- **Etiquetas sin interpretar**: `src/lib/etiquetas.ts`.
- **Fechas de guardado (C.1.D.4)**: `src/lib/format.ts` — `parseFechaLocal`,
  `formatearFechaDeGuardado`, `hayFechaDeGuardado` y `textoDeFechaDeGuardado`. Esta última
  compone rótulo y valor **de una vez**, para que una fecha inválida no se lea como si fuera
  una fecha («Guardada el Fecha de guardado no disponible»). El formato es local, estable, y
  una fecha ausente o inválida se declara como tal: nunca se convierte en cero.
- **Consumidores**: `BenchmarksView.tsx`, `SavedComparisonDetail.tsx`, `DashboardView.tsx`,
  `RankingCard.tsx`, `ComparisonResultCard.tsx`.
- **Envoltorio de errores y UI base**: `src/components/BarreraDeErrores.tsx`,
  `Toggle.tsx`, `ConfirmDialog.tsx`, `Topbar.tsx`, `Sidebar.tsx`; hooks `useConfirm.ts`.
  8.E.2.A.3.1: las confirmaciones de App guardan mensajes diferidos tipados y se
  presentan con el traductor vigente; las cadenas de consumidores aún no localizados
  se conservan. La clave de las acciones traducibles no depende del idioma.
  8.E.2.A.3.2: App resuelve los avisos propios en el render; `useToast` conserva
  el plazo del aviso y deduplica por clave y parámetros, sin depender del idioma.
  Las cadenas de otros productores se conservan hasta localizar sus módulos.
  `Sidebar.tsx` y `Topbar.tsx` los monta `src/App.tsx`; no tienen hook ni comando propio.
- **Arranque corporativo (UX-06)**: `index.html` (fondo y recurso inicial), `src/startup.ts`
  (carga del frontend y fallo de módulos), `src/main.tsx` (montaje),
  `src/presentacionArranque.ts` (capa independiente, fade-in CSS de 350 ms desde la carga (sin animación con movimiento reducido),
  mínimo 2000 ms tras carga y
  oportunidad de pintura, retirada al cumplirse mínimo y montaje, o ante error),
  `src/components/BarreraDeArranque.tsx` (fallo de render principal),
  `src/assets/thoriapp-startup.webp`; fondo nativo en `src-tauri/tauri.conf.json`.
  Tests: `src/startup.test.ts`, `src/startup.estatico.test.ts`,
  `src/presentacionArranque.test.ts`, `src/components/BarreraDeArranque.test.tsx`.
- **Infraestructura i18n (8.C)**: `src/i18n/recursos.ts` (claves y parámetros tipados,
  recursos ES/EN e interpolación de texto; `count` numérico con formato regional), `src/i18n/idioma.ts` (preferencia local
  `auto`/`es`/`en`, resolución, estado de persistencia y atributo lang),
  `src/i18n/ContextoIdioma.tsx` (`ProveedorIdioma`, `useIdioma`, actualización reactiva).
  `startup.ts` crea una única instancia antes de importar `main.tsx`, que la entrega
  al proveedor; `BarreraDeArranque` localiza el aviso visible. Tests:
  `src/i18n/idioma.test.ts`, `src/i18n/ContextoIdioma.test.tsx`, `src/main.test.tsx`
  y regresiones de arranque.
  8.D amplía los recursos para Configuración, su acceso lateral y el indicador del observador.
  `SettingsView.tsx` usa radios nativos y el Toggle corporativo; las pruebas se encuentran en
  `SettingsView.test.tsx`, `useObservador.test.tsx`, `Sidebar.test.tsx` y `App.test.tsx`.
  8.E.2.A.1 localiza las etiquetas propias de navegación de `Sidebar.tsx` y el buscador y
  escaneo de `Topbar.tsx`, con regresiones ES/EN/ES en sus tests y en `App.test.tsx`.
  Los destinos, recuentos, datos de hardware, nombres de juegos y actividad de escaneo se conservan.
  Los demás módulos se localizan en intervenciones posteriores.
- **Tests transversales**: `components/matrizCoherencia.test.tsx`,
  `consistencia.test.tsx`, `verdict.test.tsx`, `responsive.test.tsx`,
  `regresionPantallaNegra.test.tsx`, `regresionesResiduales.test.tsx`,
  `BarreraDeErrores.test.tsx`, `Toggle.test.tsx`, `Sidebar.test.tsx`, `Topbar.test.tsx` ·
  `lib/presentacionEvaluacion.test.ts`, `sinReinterpretacion.test.ts` · `src/build.test.ts`.
- **Coherencia de textos (C.1.D.4)**: `components/coherenciaTextos.test.tsx` comprueba de
  forma transversal que las vistas no reintroducen la terminología temporal ni las promesas
  de retención retiradas · `components/comandoRegistrado.test.tsx` cubre el texto de
  procedencia del comando asociado · `lib/pruebaLabel.test.ts` y `lib/pruebaLabel.ts` fijan
  el rótulo de prueba.

---

## 3. Comandos IPC

**84 comandos declarados, 84 registrados y 82 invocados desde `api.ts`; 2 registrados sin
invocación TypeScript** (SEG-08); **10 wrappers sin consumidor de aplicación** (inventario anterior de INC-06.C.5). Índice completo con la
correspondencia comando → método, el módulo dueño, las excepciones verificadas y el significado
de cada cifra: **`docs/IPC_MAP.md`**.

Aquí solo lo que hace falta para orientarse: registrar un comando nuevo exige **tres** sitios
(`#[tauri::command]`, `generate_handler!` en `main.rs`, método en `src/lib/api.ts`); y el módulo
dueño de cada comando se indica en su ficha de §2.

---

## 4. Contratos persistidos

Puntero: detalle, garantías y límites en `docs/ARCHITECTURE.md` §4. Aquí solo el símbolo raíz.

| Fichero | Módulo dueño | Símbolo raíz |
|---|---|---|
| `benchmarks.json` | `benchmarks.rs` | `BenchmarksData` |
| `saved_comparisons.json` | `benchmarks.rs` | `SavedComparisonsData` |
| `sessions.json` | `sessions_service.rs` | servicio de sesiones |
| `profiles.json` | `profiles.rs` | `Vec<Profile>` |
| `watch_state.json` | `log_watcher_state.rs` | `WatchState` |

El guardado de un benchmark **no** es un contrato persistido nuevo: `ResultadoDeGuardado` es el
valor de retorno del IPC `save_benchmark`, no un fichero.

---

## 5. Tests

**Colocados junto al código, sin directorio central.** 81 ficheros TS; `#[cfg(test)]` en 31
módulos Rust.

| Ámbito | Dónde | Notas |
|---|---|---|
| Componentes React | `src/components/*.test.tsx` (43) | Junto al componente |
| Hooks | `src/hooks/*.test.ts(x)` (10) | — |
| Lógica pura TS | `src/lib/*.test.ts` (27) | — |
| Guardas de datos | `src/lib/hardwareData.test.ts`, `src/lib/origen.test.ts` | **Sin módulo fuente**: validan un JSON y funciones de un componente |
| Build | `src/build.test.ts` | Único no colocado |
| Módulos Rust | `mod tests` / `mod pruebas` dentro del propio `.rs` | 31 módulos |
| Motor de evaluación | `src-tauri/src/evaluacion/pruebas*.rs` | `pruebas`, `pruebas_c2`, `pruebas_c3_20` |
| Fixtures reales | `tests/fixtures/mangohud/` | No se modifican ni se borran |

**Ejecutar:** los comandos están en `AGENTS.md` § Validaciones; no se repiten aquí.

**Qué no demuestran:** un fixture en verde no prueba la detección en el equipo real. Ver
`docs/validacion-real.md`.

---

## 6. Trampas de navegación

- **`benchmarks.rs` (~10 900 líneas, 458 funciones) es multi-dominio**: métricas, snapshots,
  comparaciones, MangoHud y persistencia. Ve siempre por símbolo.
- **`sessions_service.rs` (~7 700 líneas)** es un singleton con estado en disco; sus pruebas
  usan `servicio_en` para aislarse. La mayoría de su tamaño son pruebas. La lógica de sesiones
  (asociación, impedimento) vive en `sessions.rs`; **no dupliques sus reglas** aquí.
- **`launch_command.rs` (~4 500 líneas)** tiene el parseo concentrado; los comandos de
  `main.rs` solo lo envuelven.
- **`compare_benchmark_groups` vive en `main.rs`**, no en `benchmarks.rs` como el resto de
  comandos de medición.
- **`fixtures_procesos.rs`** no es producción: son topologías de `/proc` de prueba.

## 6.5.F.C.3 bis-ter — contratos y navegación

- `borrar_perfiles_sin_asociacion(ids_confirmados)` → `api.borrarPerfilesSinAsociacion(idsConfirmados)` devuelve `PerfilesSinAsociacionBorrados` (`eliminados`, `restantes`, `ids_eliminados`), sin `juego_id`. Comparte `borrar_grupo_de_perfiles` y `transaccion_perfiles` con el comando de juego; Rust selecciona `juego_id().is_none()` y rechaza conjunto distinto, vacío, duplicados y colisiones externas. El contrato de juego permanece separado.
- `App.tsx`: `solicitudRaizDeBenchmarks` aumenta tras navegación lateral aceptada; `BenchmarksView` recibe `solicitudRaiz` y cierra `detalle`, reutilizando restauración de foco y desplazamiento. Regresiones en `App.test.tsx`, `BenchmarksView.test.tsx`, `PerfilesTab.test.tsx`, `useProfiles.test.ts` y `profiles.rs` (`borrar_sin_asociacion_protege_grupo_y_colisiones`).

## Preparación de dependencias

- `install.sh`: validación sin privilegios, versión exacta de `.node-version`, iconos de
  `src-tauri/tauri.conf.json` e instalación mediante `npm ci --include=dev`.
- `tests/install.test.sh`: regresiones aisladas del instalador; ejecutadas también en CI.
- `README.md`: instrucciones de preparación y compilación desde fuentes.

- **8.E.2.B — Biblioteca bilingüe**: `useLibrary` publica claves de aviso estables; `LibraryView` resuelve el idioma al presentar. `i18n/biblioteca.ts` forma recuentos y avisos diferidos a partir del resumen aceptado (sin recalcular cobertura), manteniendo firma independiente del idioma. Tarjetas, controles y accesos históricos localizados; identidad, filtros, ordenación, carátulas e IPC conservados. `biblioteca.test.ts` y regresiones de App/componentes comprueban paridad, incertidumbre, pluralización y cambio reactivo. El contenido interno de benchmarks/comparaciones y los diagnósticos originales quedan para sus fases correspondientes.
