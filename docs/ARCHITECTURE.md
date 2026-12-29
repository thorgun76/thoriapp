# Arquitectura de Thoriapp

Cómo está montado el programa **hoy**, no cómo debería estarlo. Distingue lo que el código
**garantiza** de lo que solo **pretende**; donde no hay garantía, se dice.

Para *dónde* está cada cosa se consulta `docs/CODE_MAP.md`. Para el estado de cada fase,
`STATUS.md`. Aquí no hay roadmap ni historial.

---


## 1. Las tres capas

```
┌─────────────────────────────────────────────────────────────┐
│ React + TypeScript (src/)                                   │
│   Presenta, pide, guarda estado de interfaz.                │
│   NO decide reglas de negocio, NO lee disco, NO re-evalúa.  │
└───────────────────────────┬─────────────────────────────────┘
                            │  invoke('comando', args)  ·  src/lib/api.ts
                            │  ← única frontera de datos
┌───────────────────────────▼─────────────────────────────────┐
│ Rust (src-tauri/src/)                                       │
│   main.rs  → 84 comandos #[tauri::command] registrados      │
│   Dominio  → engine, rules, benchmarks, evaluacion, profiles│
│   Infra    → hw, proceso_linux, steam*, net, covers, log*   │
└───────────────────────────┬─────────────────────────────────┘
                            │  fs / proc / lspci / xdg-open / red
                        Sistema, Steam, MangoHud
```

**Un solo binario.** No existe `lib.rs`: los 33 módulos de producción se declaran con `mod`
en `src-tauri/src/main.rs` (más 2 módulos de pruebas). Rust no expone biblioteca reutilizable;
toda la superficie pública hacia la interfaz son los comandos.

**La frontera tiene una sola puerta.** Las llamadas al backend salen únicamente de
`src/lib/api.ts`. Ningún componente ni hook invoca `invoke` directamente — verificado: no hay
`invoke(` fuera de `api.ts` y sus pruebas.

### Qué puede hacer cada capa (implementado)

| | Rust | React |
|---|---|---|
| Leer/escribir disco | Sí, es el único | No |
| Leer `/proc`, `lspci`, `localconfig.vdf` | Sí | No |
| Decidir si una comparación es válida | Sí | No |
| Calcular umbrales, márgenes, percentiles | Sí | No |
| Formatear para pantalla | Solo donde ya está decidido (§5) | Sí |
| Conservar estado de la ventana (vista, selección) | No | Sí |
### Intención arquitectónica, no garantía

- **«React no decide»** se cumple en el *cálculo*. La antigua excepción —la partición
  «antes/después» por índice dentro de `BenchmarksView.tsx` y `PruebasJuego.tsx`— **ya no
  existe**: desde 5.4.2 la composición vive en `useComparacionUnificada.ts` /
  `useSeleccionDeGrupos.ts`, la cardinalidad y la validez las resuelve Rust
  (`resolver_grupos_de_comparacion`, `comparar_grupos_contextualizados`) y la interfaz solo
  muestra. `PruebasJuego.tsx` ya no particiona ninguna lista. Queda como **deuda de
  verificación** que la evaluación individual siga alimentándose de `parIndividual` (solo
  1+1) y nunca del primer miembro de una lista más larga; está cubierto por pruebas de
  C.1.D.2.
- **«No dupliques lógica»** se cumple: la regla de identidad de juego es única
  (`coinciden_por_identidad` en `benchmarks.rs`). Hasta 5.4.2.A el comando
  `compare_benchmark_groups` comparaba `game_name` crudo — una segunda regla que divergía;
  ya resuelve con `mismo_juego` y `buscar_unico`, como el resto del módulo.

---

## 2. Flujos principales

### 2.1 Abrir la biblioteca y un juego

```
reescaneo_de_biblioteca                      (launchers.rs; comando en main.rs)
  → api.reescaneoDeBiblioteca
  → App (coordinación: admisión, una operación en vuelo, generaciones)
  → useLibrary: toGame() por fuente → aplicarReescaneo / aplicarFallo*
       → PublicacionDeBiblioteca { estado, derivado, resumen } (una derivación)
  → LibraryView (GameCard, GameCardHistorica)
  → al elegir: game_info, get_rules, get_requirements, steam_launch_options
  → useGameDetails → ficha: GameTabs + GameHeaderControls → OptimizeTab / CompatTab
```

Sin persistencia: se recalcula en cada arranque y en cada reescaneo manual. Los comandos
heredados `scan_library`, `scan_external_launchers` y `refresh_library` siguen registrados con su
firma, pero la interfaz ya no los invoca (desde INC-06.B.2 la única vía es
`reescaneo_de_biblioteca`). **Coordinación (INC-06.B.2.2)**: `App` es el único coordinador —como
mucho una operación de biblioteca en vuelo (instalada o histórica), admisión **antes** de
cualquier efecto, generaciones que invalidan respuestas obsoletas, y como mucho una intención
pendiente (la histórica tiene prioridad). **Publicación (B.2.2-r2 · B54/B61)**: `useLibrary`
guarda una única `PublicacionDeBiblioteca { estado, derivado, resumen }` en estado React y ref
que avanzan juntas; hay una sola derivación, **conjunta** sobre las listas aceptadas de las
cuatro fuentes (`derivaDeBiblioteca` → `dedupeAgainstSteam`), y el resumen sale de ella. Una
respuesta válida puede actualizar unas fuentes y conservar otras; la derivación conjunta se
recalcula siempre sobre el resultado combinado de la respuesta.
**Fallo (IPC, preparación o procesamiento)** [B41-B, B54, B58-A, B60, B61]:
`useLibrary` **conserva** la última lista aceptada de las cuatro fuentes, su última cobertura y la
**derivación válida anterior**, y **publica** el estado de fallo correspondiente
(`falloIpc`, `falloProcesamiento` o `falloPreparacion`) en una nueva `PublicacionDeBiblioteca`
cuya derivación no se recalcula (`recomputar: false`, se reutiliza la anterior y solo se ajustan
aviso y vacío confirmado; **no** se vuelve a ejecutar `dedupeAgainstSteam`), con un **aviso
neutro persistente** (`AVISO_FALLO_IPC` o `AVISO_FALLO_PROCESAMIENTO`, según el caso) y
**revoca `vacioConfirmado`**. **Cobertura**: cada fuente llega con la suya
(`CoberturaDeFuenteIpc`); la lista aceptada de una fuente **se sustituye** solo con `completa`
o `ausente`, mientras que `parcial` y `no_disponible` **conservan** su última lista aceptada y
muestran aviso (`AVISO_COBERTURA_LIMITADA`). El **vacío confirmado** (`vacioConfirmado`) exige
respuesta válida, al menos **una fuente soportada**, todas las soportadas con cobertura fiable
(`completa` o `ausente`), ausencia de juegos (`totalVisible === 0`) y ningún fallo pendiente
(`falloIpc`, `falloProcesamiento`, `falloPreparacion`) que lo invalide. **[PUB-STEAM.2.C] Las
fuentes `deshabilitado` quedan fuera de la comprobación y no impiden confirmar el vacío de la
biblioteca soportada.** El derivado expone además `fuentesSoportadas` (las fuentes que no están
`deshabilitado`, en el orden de `FUENTES_INSTALADAS`; vacío mientras no hay respuesta válida o
si todas están deshabilitadas): la interfaz deriva de ahí sus filtros de plataforma sin duplicar
la política de Rust. **`App` resuelve el filtro efectivo antes de filtrar los juegos**
(`fuentesSoportadas.length > 1` y selección válida; si no, `all`) y `LibraryView` solo presenta
la selección recibida, ocultando la sección de plataformas con una sola fuente soportada o
ninguna.

### 2.2 Analizar un comando y guardar un perfil

```
CommandBox (texto de Steam)
  → api.analyzeLaunchCommand → analyze_launch_command        (main.rs → launch_command.rs)
       parsea preservando argumentos, orden, comillas y wrappers
  → api.launchCommandStates / catalogoDeAjustes              (catalogo de ajustes)
  → el usuario cambia ajustes
  → api.serializeLaunchCommand / launchCommandChanges        (launch_command.rs)
  → api.saveProfile → save_profile → profiles.json
```

El **motor de comandos es no destructivo por contrato**: `launch_command.rs` distingue
segmentos conocidos, desconocidos y wrappers, y `ArgumentosConservados` los muestra. La
interfaz no reconstruye el comando.

**Formas de respuesta de los comandos de perfil** (aquí se originó IPC-01/03): hay **dos**
formas distintas y no son intercambiables.

| Comando | Devuelve | Por qué |
|---|---|---|
| `save_profile`, `update_profile` | **`Profile` plano** (`Result<Profile, String>`) | Es el perfil persistido tal cual; Rust no añade metadatos derivados al guardar. |
| `load_profiles`, `validar_carga_de_perfil` | `PerfilParaUi` (`{ perfil, juego_id, id_ambiguo }`) | Quien lee necesita la clave canónica y la marca de ambigüedad, que **solo** Rust calcula. |

Asumir `PerfilParaUi` en el guardado compilaba y reventaba en ejecución (`guardado.perfil.id`
sobre un perfil plano) *después* de que Rust hubiera escrito: el perfil quedaba guardado, el
diálogo abierto y sin aviso. El frontend **no** fabrica la envoltura ni busca el perfil por
nombre/appid: usa el `id` y el `name` exactos que devuelve Rust.

### 2.3 Medir y comparar (el flujo más largo)

```
MangoHud escribe CSV + _summary.csv en disco
  → detect_mangohud_log_path / scan_new_mangohud_logs      (benchmarks.rs, log_watcher.rs)
  → analyze_mangohud_log / analyze_mangohud_log_command    (benchmarks.rs, mangohud.rs)
       métricas propias + ResumenOriginal como fuente separada (nunca decide)
  → save_benchmark → benchmarks.json  (con SnapshotConfig inmutable por prueba)

Comparación (C.1.D.2: **una** selección, **un** botón, **un** coordinador):
  SelectorDeGrupos (compartido por BenchmarksView y PruebasJuego)
  → gesto explícito «Comparar» (onComparar → useComparacionUnificada.comparar)
       marcar pruebas NO evalúa: ningún efecto observa el estado para pedir nada
  → despacho por CARDINALIDAD (operacionDeSeleccion):
      1+1 → compare_benchmarks_evaluada  → comparacion_entre → evaluar (evaluacion.rs)
      1+n → compare_benchmark_groups
              → resolver_grupos_de_comparacion (5.4.2.A: identidad y validación)
              → stats::compare_groups (bootstrap de medianas) → contextualizar_grupo
              → stats::evaluar_conjunto (5.4.2.D: estado global por códigos)
  → un solo ciclo de invalidación (clave de composición + generación)
       una respuesta solo se presenta si su clave y su generación siguen vigentes
  → presentación: ComparisonResultCard (individual) / GroupComparisonCard (grupos)
  → guardado SOLO en la pareja 1+1: save_comparison_evaluada
       se entrega la confirmación EXACTA ya presentada (ConfirmacionExterna), sin reevaluar
       → Rust recalcula, comprueba y escribe saved_comparisons.json

Detalle individual (C.1.D.3: **consultar no es seleccionar**), fuera del flujo anterior:
  RankingCard / SavedComparisonDetail → onOpenDetalle(bench)
  → copia de lectura { bench, contexto }  (NO el id rebuscado en la colección viva)
  → DetalleGrabacion  (presentación pura: sin IPC propio, sin efectos)
       ├─ snapshot persistido → InstantaneaCard en modo soloRegistrado
       │    (apaga sesion_de_benchmark: sessions.json es estado vivo y puede haberse
       │     recortado; la ficha solo enseña sesion_id y asociacion_sesion persistidos)
       └─ métricas / muestras / metodología / trazabilidad / notas, ya guardadas
  → ninguna llamada a compare_benchmarks_evaluada ni a identidades_del_historial
```

La decisión de **a qué comando** preguntar según la cardinalidad es orquestación de
interfaz; qué es comparable, qué se puede afirmar y con qué cifras lo decide Rust. El
resultado de grupos **no** se persiste (ni la selección). Ver §6.

---

## 3. Fuentes de verdad por dominio

Regla general: **Rust decide, React muestra**. Donde la tabla dice «Rust», la interfaz no
puede re-derivar el dato.

| Dominio | Fuente de verdad | Vive en | ¿Solo lectura para React? |
|---|---|---|---|
| Comando de lanzamiento | `launch_command.rs` | memoria | Sí |
| Catálogo de ajustes y su efecto | `catalogo_lanzadores.rs`, `engine.rs`, `rules.rs` | memoria | Sí |
| Perfiles guardados | `profiles.rs` + `profiles.json` | disco | Sí |
| Identidad de un perfil y del juego | `profiles.rs` (`IdentidadDeJuego`, `identidad_de_juego_de_biblioteca`) | disco | Sí |
| Clave canónica del juego (`juego_id`) e id ambiguo | `profiles.rs` (`para_ui`, `PerfilParaUi`) | derivado | Sí |
| Métricas de una grabación | `benchmarks.rs` (`analyze_mangohud_log`) | `benchmarks.json` | Sí |
| Identidad de juego | `coinciden_por_identidad` (`benchmarks.rs`) | — | Sí |
| Evaluación de una comparación | `evaluacion.rs` | `saved_comparisons.json` | Sí |
| Estadística de grupos | `stats.rs` | **no se persiste** | Sí |
| Comparabilidad de un grupo | `contextualizar_grupo` (`benchmarks.rs`) + `comparabilidad_global` (`stats.rs`) | — | Sí |
| Asociación de sesión e impedimentos | `sessions.rs` (`evaluar_asociacion`) | `sessions.json` | Sí |
| Pertenencia topológica y exclusividad | `sessions_service.rs` (`mismo_arbol`, `es_grupo_de_la_sesion`, `grupo_exclusivo_de`) | — | Sí |
| Desenlace del guardado de un benchmark | `benchmarks.rs` (`ResultadoDeGuardado`) | `benchmarks.json` | Sí |
| Hardware de la grabación | `mangohud.rs` (transcribe el CSV) | `benchmarks.json` | Sí |
| Hardware actual | `hw.rs` (`detect()`) | memoria | Sí |
| Presentación de una evaluación | `presentacionEvaluacion.ts` | memoria | **Es del frontend** |
| Operación a pedir según cardinalidad (1+1 / 1+n) | `useComparacionUnificada.ts` (`operacionDeSeleccion`) | memoria | **Es del frontend** |
| Selección de la biblioteca histórica (6.5.E.1) | `benchmarks.rs` (`juegos_historicos_de`, pura) | derivado | Sí |
| Biblioteca instalada tras el reescaneo (INC-06.B.2) | `launchers.rs` (`reescaneo_de_biblioteca`) → `useLibrary` (`EstadoDeFuentes`) | memoria; sin persistencia | Rust escanea y clasifica la cobertura; **`App` coordina**; `useLibrary` aplica y deriva (única `derivaDeBiblioteca`) |
| **Lanzadores soportados (PUB-STEAM)** | **`launchers.rs::LANZADORES_SOPORTADOS`** (`&["steam"]`) | memoria | Sí — el frontend **no** duplica la política |

**Política de soporte (PUB-STEAM).** La primera publicación pública soporta **solo Steam**;
Heroic, Lutris y Heronite quedan **temporalmente deshabilitados** conservando implementaciones,
pruebas, documentación y datos históricos (sin borrar integraciones ni migrar formatos). La
política vive en `launchers.rs::LANZADORES_SOPORTADOS` y se aplica antes de localizar o leer la
fuente; `EstadoDeFuente::Deshabilitado` no es ausencia ni fallo y no degrada la cobertura de
Steam; una fuente deshabilitada **nunca** permite `NoEncontrado` para sus juegos. No hay opción
de usuario para reactivar lanzadores.

**Dos bloques de hardware independientes, a propósito.** `hardware_grabacion` (lo que escribió
MangoHud) y `entorno` (lo detectado al analizar) no se rellenan mutuamente. Si difieren, la
interfaz avisa y no corrige nada.

**Heronite 2.2.0: `{}` es «catálogo sin entradas» (INC-06.C.1).** Los catálogos de tienda de
Heronite se escriben como objeto vacío `{}` al quedar sin instalaciones (escritura acreditada
para GOG, Amazon y Epic; lectura acreditada para Sideload). `launchers.rs` acepta `{}` solo en
las **cuatro rutas exactas** de catálogo bajo el `data_dir` del escaneo
(`es_catalogo_heronite_vacio_autorizado(data_dir, path)`: `store_cache/gog_library.json`,
`store_cache/nile_library.json`, `store_cache/legendary_library.json`,
`sideload_apps/library.json`), con un único predicado y un único punto de excepción; sin
contexto de `data_dir`, en otras rutas o con cualquier otra forma (`{"games":null}`, `[]`,
escalares, objetos no vacíos sin clave reconocida) la estructura sigue rechazada. Un catálogo
vacío acredita ausencia de entradas en ese catálogo, **no ausencia física de ejecutables**. La
excepción no altera el filtrado de instalación, la cobertura ni la degradación ante JSON
corrupto o archivo ilegible. Referencia: <https://github.com/RafaelGoulartB/Heronite>, versión
instalada 2.2.0 (`v2.2.0`, SHA `98c02f333db25e9047c0986691f7488964e8949b`), revisión auditada
`f02fcc2`.

**«No detectado» no es «desinstalado».** La biblioteca histórica selecciona en Rust con tres
condiciones acumulativas sobre el inventario: `pruebas >= 1`,
`instalacion == NoEncontrado` y `asignacion_segura`. `NoEncontrado` solo dice que la
biblioteca se pudo leer y el juego no estaba; un lanzador ausente, una lectura parcial o un
permiso denegado producen lo mismo. Por eso el IPC devuelve junto a la lista la **cobertura
del escaneo del que salió** (`CoberturaIpc`, derivada de `CoberturaDeBiblioteca`) y la vista
advierte cuando no fue completa. `SinEvidencia` nunca entra: sin clave estructurada no hay
nada que buscar, y afirmar una ausencia sería convertir un fallo en un hecho.

**La pertenencia de la lista no se reconstruye en React.** `juego.idsDePruebas` lo calcula
Rust; el frontend solo proyecta esos ids exactos sobre el historial ya leído
(`proyectarPruebas`). Un id repetido en la petición no duplica filas y uno repetido en el
historial no se pinta —no se elige uno al azar—; las discrepancias se dicen en vez de
cuadrar el contador por la fuerza.

**El lector de la vista histórica no recorta.** El inventario cuenta lo que hay **en disco**,
pero `load_benchmarks` aplica `trim_history` antes de devolver. En un archivo legado con más
grabaciones que `MAX_BENCHMARKS_PER_GAME` esa asimetría publicaba ids que el lector habitual
nunca entregaba, y la vista los daba por desaparecidos. La vista histórica lee por tanto con
`load_benchmarks_historicos`, que devuelve **exactamente** los ids pedidos, sin recortar, sin
reconstruir identidad (no mira nombre, AppID ni `game_key`) y propagando el error de lectura:
un archivo corrupto falla y no se convierte en historial vacío. `trim_history`, `game_key`,
`load_benchmarks` e `inventario_de_datos` conservan su comportamiento; el ajuste es del
lector, no de la política de retención.

**Comparabilidad: la ausencia de evidencia no acredita.** `comparabilidad_global` exige la
lista **completa** de las cuatro condiciones (`CONDICIONES_DE_COMPARABILIDAD`). Una lista
vacía o corta significa que `contextualizar_grupo` no se ejecutó o no terminó, y devuelve
`Desconocido`, nunca `Compatible`. Solo una condición `Incompatible` manda antes: ya hay
evidencia suficiente para negar la comparación aunque falten las demás. Sin esto, una fila
sin contextualizar se daba por acreditada y podía coronar ganadora global; era una convención
de llamadas y no una garantía del tipo.

**Identidad, vida y pertenencia son tres decisiones distintas.** `evaluar_asociacion`
(`sessions.rs`) es la autoridad de **asociación y sus impedimentos**: decide si una sesión y una
grabación se corresponden y por qué no, si es que no. **No** decide pertenencia topológica ni
exclusividad entre sesiones: eso se comprueba en `sessions_service.rs` (`mismo_arbol`,
`es_grupo_de_la_sesion`, `grupo_exclusivo_de`). Y ninguna de las dos cosas es la **vida del
proceso**, que se consulta aparte. Confundir los tres planos causó la adopción de procesos de
otra ejecución del mismo AppID.

**La completitud se comprueba por conjunto, no por longitud.** `comparabilidad_global` exige
que **cada** condición de `CONDICIONES_OBLIGATORIAS` aparezca **exactamente una vez** y en
estado compatible, y que la lista no tenga ninguna condición de más. Contar elementos no
bastaba: cuatro copias de `MetodologiaDeCalculo` tienen la longitud correcta y no dicen nada
de las otras tres. La garantía vive en la función que decide, no en quien la llama; una lista
vacía, incompleta, duplicada o con una condición sobrante no acredita.

La precedencia se mantiene: una `Incompatible` explícita manda **antes** de mirar la forma de
la lista, porque ya hay evidencia para negar la comparación. Hay dos garantías, y no sobra:

1. **Defensiva**, en `comparabilidad_global`: valida el conjunto de condiciones.
2. **Constructiva**, `la_contextualizacion_emite_las_cuatro_condiciones_una_vez` en
   `benchmarks.rs`: fija que `contextualizar_grupo`, único sitio que asigna `comparabilidad`,
   emite las cuatro una sola vez.

**Una sola cadena.** `benchmarks::comparar_grupos_contextualizados` reúne las tres métricas,
la contextualización y la evaluación global. La llaman el IPC y las pruebas: la secuencia no
se escribe dos veces, así que no puede haber una versión que se salte un paso.

**Procedencia.** Todo dato relevante viaja como `ConProcedencia<T>` + `Procedencia`: se sabe
si es declarado, inferido, observado o desconocido. Un hueco se queda en «no consta»; nunca se
rellena con el estado de hoy.

---

### 3.x Contrato serializado de `EstadoDeRecogida` (IPC)

`estado_recogida`, `inicializar_recogida` y `configurar_recogida` devuelven el **mismo**
struct, `EstadoDeRecogida` (`log_watcher.rs`). Deriva `Serialize` **sin**
`#[serde(rename_all)]`, así que el JSON usa los nombres del struct: `activo`, `decidido`,
**`referencia_vigente`**, `suspendida`.

**Campos opcionales (C.1.D.4).** El contrato incorpora `detalle` y `corrupto`, ambos
`Option` con `#[serde(skip_serializing_if = "Option::is_none")]`. La ausencia es, por tanto,
**distinguible de una cadena vacía**, y es la que corresponde cuando no hay suspensión:

| Campo | Tipo | Qué es |
|---|---|---|
| `detalle` | `Option<String>` | Causa técnica literal (E/S, lector de JSON). Nunca es la explicación principal y **no** sustituye a `suspendida`. |
| `corrupto` | `Option<bool>` | El registro se leyó y su contenido no es válido, frente a «no se pudo leer». |

Quién decide `corrupto` es **Rust**, que fue quien abrió el archivo: el frontend no clasifica
el error a partir del texto. `suspendida` sigue siendo el mensaje **de usuario**, en español y
sin códigos del sistema; `detalle` viaja en segundo plano dentro de un desplegable.

`api.ts` no transforma respuestas, de modo que la interfaz TypeScript debe declarar el nombre
serializado, no una traducción a camelCase. Un alias o una conversión ocultarían cualquier
divergencia futura entre ambos lados en vez de exponerla.

**Defecto corregido (C.1.D.1.C)**: el tipo declaraba `referenciaVigente`. Rust nunca emitió
ese campo, así que la comprobación era `undefined` — falsa siempre. Consecuencia: no se
sondeaba nunca y, como `carpetaConfirmada` exige la referencia, la interfaz se quedaba
indefinidamente en «Comprobando la carpeta vigilada…». El registro estaba intacto; el fallo
era de lectura del contrato.

**Por qué las pruebas no lo vieron**: los mocks se construían a partir del tipo de
TypeScript, de modo que ambas partes coincidían entre sí. Las regresiones de contrato usan
ahora el **JSON literal** capturado del backend real:

```json
{"activo":true,"decidido":true,"referencia_vigente":true,"suspendida":null}
```

**Alcance auditado**: los tres IPC anteriores y `FinishedLog` (`path`, `program`,
`timestamp` — sin campos ambivalentes, tipo correcto en ambos lados). En el resto solo
aparecen structs con `camelCase` explícito (`JuegoDelHistorial`, `ContextoDeCaptura`) o con
campos de una sola palabra, donde el atributo es inocuo y el tipo TypeScript coincide.

## 4. Contratos persistidos

Todos bajo `dirs::config_dir()/thoriapp/`. La versión es una constante en Rust; el frontend no
la interpreta.

| Fichero | Dueño | Constante de versión | Raíz | Notas |
|---|---|---|---|---|
| `benchmarks/benchmarks.json` | `benchmarks.rs` | `BENCHMARKS_SCHEMA_VERSION` | `BenchmarksData` | Historial por juego, máx. `MAX_BENCHMARKS_PER_GAME` |
| `benchmarks/saved_comparisons.json` | `benchmarks.rs` | `COMPARISONS_SCHEMA_VERSION` | `SavedComparisonsData` | Comparaciones evaluadas inmutables |
| `benchmarks/sessions.json` | `sessions_service.rs` | `SESSIONS_SCHEMA_VERSION` | servicio de sesiones | Observador; solo se escribe si está encendido |
| `profiles/profiles.json` | `profiles.rs` | `PROFILE_SCHEMA_VERSION` | lista de `Profile` | — |
| `watch_state.json` | `log_watcher_state.rs` | — (sin constante) | `WatchState` | Rutas ya procesadas, preferencia (`activo: Option<bool>`) y referencia de carpeta |
| snapshot por prueba | `benchmarks.rs` | `SNAPSHOT_SCHEMA_VERSION` | `SnapshotConfig` | Inmutable; no se reconstruye |

**Garantías implementadas sobre estos ficheros:**

- **Guarda de desenlace del guardado (C.1.D.1.B)**: el guardado de un benchmark devuelve
  `ResultadoDeGuardado` con tres desenlaces **terminales** — `Guardada`, `Duplicada`,
  `FueraDeRetencion` — y los errores técnicos viajan como `Err`, aparte. La detección de
  duplicados es **por ruta normalizada** (`ruta_de_origen`) y ocurre **dentro** de la sección
  crítica; nunca por métricas, `id` ni contenido. La retención
  (`MAX_BENCHMARKS_PER_GAME = 10`) se planifica **antes** de consumir numeración, y un rechazo
  no escribe, no numera y no recorta. Un historial ilegible **no** se sobrescribe: la carga es
  estricta. Las `expulsadas` que llegan al frontend son las reales. Sin migraciones,
  renumeración ni deduplicación por contenido.
  - **La retención es por historial, y solo afecta a grabaciones.** La clave histórica
    (`game_key`) agrupa por `app_id` y cae al nombre normalizado cuando no lo hay. Al superar
    el límite se conserva el **conjunto de grabaciones más recientes** de esa clave; no hay
    una «11.ª que expulse exactamente la más antigua» como regla. Los demás historiales no se
    tocan.
  - **Las comparaciones guardadas son independientes de esa retención.** `saved_comparisons.json`
    **no** se recorta: una comparación guardada solo desaparece si la borra el usuario. El
    límite de 10 no se le aplica, y la presentación lo dice así para no sugerir un borrado
    automático que no existe.
- **Escritura atómica**: `.tmp` + `rename` + `sync_dir`. Un corte deja el fichero anterior
  íntegro o el nuevo completo, no una mezcla.
- **Recogida automática global (C.1.D.1.C)**: el vigilante es **uno solo y global**, vive en
  `App.tsx` (`useRecogidaAutomatica`) y **no** depende de que se abra `BenchmarksView`. Está
  **activada por defecto** para quien nunca decidió (`activo: Option<bool>`; `None` = nunca
  decidido, no «apagado»). Desactivar es explícito y persistente.
  - **Inicializar no es configurar**: son dos comandos distintos. `inicializar_recogida`
    arranca sabiendo lo que había antes (no ejecuta una orden del usuario) y
    `configurar_recogida` es la orden explícita. Mezclarlos hacía que una instalación nueva
    pulsara el interruptor sin haberse inicializado nunca.
  - **Transferencia de la preferencia anterior**: `localStorage['mangohud_auto_recoger']`
    distingue ausencia (`null` → «nunca decidido»), `'1'` y `'0'` (apagado explícito). Se manda
    a `inicializar_recogida` como `heredada`. Rust decide con esta tabla, y **su decisión
    prevalece**:

    | Decisión en Rust | Clave heredada | Resultado |
    |---|---|---|
    | ninguna | ausente | activo (por defecto) |
    | ninguna | `'1'` | activo |
    | ninguna | `'0'` | inactivo (se respeta) |
    | cualquiera | cualquiera | la de Rust |

    La clave heredada **solo se retira cuando Rust confirma que la decisión quedó
    persistida** (`decidido`). Una respuesta suspendida, un error o una enumeración incompleta
    **no** acreditan la migración, así que la clave se conserva para reintentarla.
  - **Inicialización sin importación masiva**: al activar por primera vez, o al cambiar de
    carpeta, Rust siembra la carpeta **marcando sin analizar** lo que ya existe, y guarda la
    referencia de carpeta junto con la preferencia en **una sola** escritura atómica antes de
    habilitar el sondeo. Si **ya hay referencia vigente para esa carpeta, no se resiembra**:
    eso es lo que permite recuperar lo grabado con la app cerrada estando activa.
  - **Reactivar ≠ reiniciar**: una transición `false → true` es una reactivación y **sí**
    establece referencia nueva, de modo que lo grabado durante el periodo apagado queda
    **excluido**; reiniciar con la recogida ya activa **no** resiembra. Antes no se
    distinguían y el periodo apagado se importaba de golpe.
  - **Persistencia atómica y lectura estricta**: `save` usa `escribir_atomico`. `load`
    distingue cuatro estados y **no** los confunde: ausente (`Ok(None)`), válido,
    **corrupto** (`ErrorDeEstado::Corrupto`) e **ilegible** (`ErrorDeEstado::Ilegible`). Ante
    corrupto o ilegible la recogida **se suspende** y **no se sobrescribe** el archivo. No hay
    comando que lo reemplace: se preserva el archivo y el análisis **manual** sigue
    disponible. La deserialización exige el campo `seen`, así que un JSON ajeno
    (`{"otra": 1}`) se trata como corrupto en vez de leerse como «estado vacío» —lo que
    autorizaría una reimportación masiva—; el formato antiguo (solo `seen`) sí se acepta.
  - **Enumeración incompleta**: si la carpeta no se puede leer entera (entrada ilegible o
    nombre no UTF-8), `scan_folder_detallado` lo informa y **no** se establece referencia:
    mejor no activar que activar importando de más.
  - **`MAX_REMEMBERED` eliminado**: ya no hay tope de 500 ni desalojo automático. El registro
    crece con las rutas vistas; **no** se poda ni caduca. Se documenta como limitación.
  - **Conservación de marcas**: las rutas se guardan normalizadas (`ruta_normalizada`:
    canonicaliza y, si la ruta ya no existe, recorta sin fallar), de modo que la misma ruta
    escrita de otra forma no se reanaliza. Establecer referencia **acumula**
    (`establecer_referencia`): cambiar de carpeta **no** borra las marcas anteriores. Antes
    `reemplazar_rutas` hacía `seen.clear()` y las perdía, así que volver a una carpeta anterior
    reanalizaba su historial.
  - **Lock independiente**: `CERROJO_RECOGIDA` protege las operaciones sobre
    `watch_state.json` y **no** es `CERROJO_BENCHMARKS`. No hay inversión de orden entre
    ambos: ninguno se toma dentro del otro, y no se sostiene el lock durante análisis, IPC ni
    guardados de benchmark.
  - **Sin atomicidad conjunta**: el guardado del benchmark (`benchmarks.json`) y la marca en
    `watch_state.json` son **dos escrituras independientes**, cada una atómica por separado.
    No se promete atomicidad entre ambas. Si falla el marcado tras un guardado confirmado, el
    benchmark **ya está guardado**; el frontend reintenta **solo el marcado**, sin volver a
    analizar, hasta `MAX_INTENTOS`.
  - **Reintentos limitados**: `MAX_INTENTOS = 3` en `useLogWatcher`. Un fallo no terminal no
    marca la grabación. Al agotarse, se emite **un solo** aviso (`{ definitivo: true }`) y no
    se repite en cada sondeo de 5 s.
  - **Un fallo de marcado sí detiene el lote (B1)**: si la marca de una candidata queda
    pendiente, las siguientes **no se analizan**. Analizar más grabaciones sobre un registro
    que no acepta escrituras solo ampliaría lo que hay que reintentar. La recogida queda
    suspendida hasta que una **escritura** (no una lectura) vuelva a funcionar.
  - **Un solo dueño del marcado (B2/B3)**: `registroDeMarcas` (`src/hooks/registroDeMarcas.ts`)
    es el único que escribe marcas, tanto desde el guardado manual como desde el automático.
    `marcar` es idempotente y serializada, y `reintentarPendientes` recupera **solo** la
    marca: nunca reanaliza ni vuelve a guardar. Una ruta con desenlace terminal ya escrito no
    es «nueva» aunque la marca se hubiera escrito tarde (`yaMarcada`), así que no se
    reanaliza.
  - **Recuperación con la recogida apagada**: el intervalo de sondeo sigue corriendo con la
    recogida apagada o suspendida por marca, porque reintentar la marca no depende de la
    autorización para recoger. Solo se detiene ante un estado global roto declarado por Rust.
  - **Contemporaneidad (B5)**: la configuración del juego abierto solo se atribuye a una
    grabación si hay evidencia temporal (`capturaContemporanea`, margen 60 s) comparando la
    hora de grabación con la del guardado. Que coincidan AppID y nombre **no** basta: son
    compatibles con una grabación de hace días.
  - **El origen del comando es un contrato cerrado con cuatro variantes (R03)**:
    `OrigenComando` es `instantanea`, `comando_actual`, `historico` y `desconocido`, y el
    enum de Rust y el tipo de TypeScript tienen **exactamente** esas cuatro. `historico`
    faltaba en Rust aunque el frontend ya lo emitía y el cuerpo de `save_benchmark` ya lo
    contemplaba en su comentario: serde rechazaba **los argumentos** del IPC con «unknown
    variant `historico`» antes de entrar en el cuerpo. El guardado manual funcionaba (no
    pasa por esa rama) y la recogida automática agotaba sus tres intentos sin aviso visible,
    porque C1 no anuncia fallos técnicos en automático. La variante no se rebaja a
    `comando_actual` ni a `desconocido`: una referencia del historial de pruebas no es
    evidencia contemporánea de esta grabación, y la etiqueta lo dice. Los registros
    anteriores conservan su significado (sin campo → `desconocido`) y una variante inventada
    sigue rechazándose.
  - **La vista pinta el estado confirmado, con prioridad explícita (R11)**: las
    presentaciones se evalúan en este orden y **el orden es el contrato**, porque las
    condiciones no son excluyentes entre sí:

    1. **Suspendida** por un problema del registro. Depende solo de que `recogida.suspendida`
       traiga motivo, **nunca de `activo`**: cuando el registro no se puede leer, Rust
       devuelve `activo:false` con el motivo, y atar el aviso a `activo` mostraba «Desactivado»
       mientras la recogida estaba detenida para proteger el registro. Cubre también la
       suspensión por **escritura de marcas**, que el coordinador publica en el mismo campo
       con su propio texto; en ningún caso se reescribe el motivo ni se afirma «dañado» si el
       backend no lo dijo. Mientras dura, no se muestra ningún aviso que prometa guardado
       automático (ni «Vigilando la carpeta», ni el de «no hay ningún juego abierto»).
    2. **Carpeta pendiente de confirmación**: hay carpeta elegida y Rust todavía no confirmó
       esa vigilancia (`carpetaConfirmada` ausente). Se dice «Comprobando la carpeta
       vigilada…»: no se anuncia vigilancia efectiva sobre algo que aún se está comprobando.
       `carpetaConfirmada` exige además `referencia_vigente`: sin referencia, Rust no
       considera que haya nada que vigilar, así que publicarla como confirmada prometería
       una vigilancia inexistente.
    3. **Vigilancia efectiva**: activa, sin suspensión y con carpeta confirmada por Rust. Es
       el **único** caso que muestra «Vigilando la carpeta» y el único que habilita el aviso
       de «no hay ningún juego abierto», que promete guardar la prueba.
    4. **Desactivada voluntariamente**: apagada y sin suspensión. Texto de «Desactivado».

    La vista nunca deduce el estado por su cuenta: `carpetaConfirmada` y `confirmando` son
    información de **presentación** derivada del estado que el coordinador ya tenía, no un
    estado de negocio nuevo; la autorización para sondear sigue siendo la de siempre.
  - **La explicación no cita ninguna ruta**: el texto de «Guardar las grabaciones
    automáticamente» es textual («Graba con Shift + F2 dentro del juego. Cuando esta opción
    está activa, Thoriapp recoge las grabaciones al finalizar.») y conserva la aclaración de
    que no arranca grabaciones ni modifica MangoHud. Cada ruta se lee en **su** campo: la
    carpeta vigilada en el de la recogida automática y el CSV o carpeta del análisis manual
    en `logPath`. Interpolar cualquiera de las dos en el párrafo fue el defecto de las
    capturas de CachyOS: se enseñaba la ruta manual aunque se vigilara otra.
  - **Los avisos dependen del origen (C1)**: `analyze` acepta `origen` (`'manual'` por
    defecto). Un fallo técnico reintentable **no** se anuncia desde el guardado cuando el
    origen es automático; lo cuenta una sola vez el vigilante al agotar `MAX_INTENTOS`. Los
    desenlaces de negocio (`duplicada`, `fuera_de_retencion`) se avisan igual en ambos
    orígenes: son resultado, no reintento.
  - **Los motivos de suspensión no se confunden (C3)**: `MotivoDeSuspension` distingue
    `lectura` (no se puede leer el registro, o Rust lo declara corrupto) de `escritura` (se
    lee pero no acepta marcas). Solo un fallo de **escritura** se reanuda, y solo cuando una
    marca se ha persistido de verdad. Un registro corrupto no se reanuda aquí: lo decide Rust.
  - **La recuperación no necesita carpeta (C2)**: el reintento de marcas pendientes corre sin
    carpeta vigilada y con la recogida apagada. No habilita el análisis: sin autorización para
    recoger, `checkNow` sale antes de enumerar.
  - **Una marca que nace después del efecto (C2 residual)**: sin carpeta no se establece
    temporizador salvo que ya haya pendientes, pero `hayPendientes` **no** puede ser una
    dependencia del efecto: la marca puede nacer más tarde (un guardado manual con la recogida
    apagada o sin carpeta) y un efecto ya montado no se reevaluaría nunca. El efecto se rearma
    con el aviso que `registroDeMarcas` ya emitía (`suscribir`), contando **el tamaño de la
    lista pendiente**, no el número de avisos: rearmarse con cualquier aviso reinstalaba el
    intervalo en bucle, porque `checkNow` avisa al suspender y al reanudar. Sin pendientes no
    hay temporizador, así que no genera IPC de más; y con carpeta se sondea como siempre. El
    `onSuspender`/`onReanudar` no dispara el rearme: solo el cambio del conjunto pendiente.
  - **Autorización después de la espera (C5)**: la generación se captura **antes** de esperar
    la recuperación de marcas. Si durante esa espera cambia la carpeta o se apaga la recogida,
    la pasada deja de estar vigente y muere sin analizar; el guardado ya iniciado no se
    cancela y su marca no se pierde.
  - **Identidad por ruta**: la identidad de las rutas es textual/canónica. Dos rutas que
    apunten al mismo archivo por vías distintas que no canonicalicen igual se tratarán como
    distintas; y una ruta borrada y recreada se considera vista.
- **Preservación de campos desconocidos**: `SavedComparisonsData` guarda el JSON original de
  cada comparación y los campos raíz que no entiende, y los reemite. Un campo de una versión
  futura no se pierde al reescribir.
- **Versión futura detectada**: `ErrorDatos::VersionFutura` bloquea la lectura en lugar de
  degradar. Los mensajes dicen qué **no** ha ocurrido.
- **Cerrojos entre comandos**: `CERROJO_BENCHMARKS` → `CERROJO_COMPARACIONES`, siempre en ese
  orden. Evitan pisarse entre sí dentro del proceso.
- **Conflicto de esquema en Lectura ≠ escritura**: cargar nunca escribe.

**Lo que no está garantizado:** los cerrojos son de proceso (`Mutex`). Dos instancias de la app
sobre el mismo `config_dir` no están coordinadas — deuda de fase 9. La escritura atómica protege
el fichero, no coordina escritores. Y no hay atomicidad entre el guardado del benchmark y los
efectos sobre sesiones: es la misma operación funcional, pero no una transacción única.

---

## 5. Límites entre capas

1. **React no recalcula umbrales, márgenes ni veredictos.** El modelo único de presentación es
   `presentacionEvaluacion.ts`; `quienFavorece` sale de `estado`, nunca de una comparación de
   números hecha en la interfaz.
2. **Rust no formatea para la interfaz**, con una excepción con deuda registrada:
   `BenchmarkComparison.conclusion` sigue siendo texto redactado en español. La comparación
   de **grupos** ya no la tiene: desde 5.4.2.B/D emite códigos semánticos
   (`Veredicto`, `EstadoGlobal`, `Metric::codigo`) y la redacción vive en el frontend.
3. **Lo ausente no se convierte en cero ni en valor por defecto.** Desde 5.4.2.B la
   comparación de grupos cumple esto con `Option`: mediana, cambio e intervalo viajan como
   ausencia y se serializan omitiendo la clave.
4. **Errores de lectura se clasifican en Rust** (`ErrorDatos`, `EstadoDeLaEvaluacionLeida`) y
   viajan ya clasificados; el frontend no distingue «no hay» de «no se pudo leer» adivinando.
5. **La persistencia no se reconstruye desde el estado actual.** Un snapshot histórico es
   inmutable; volver a pulsar «guardar» no lo refresca.
6. **El layout no es fuente de verdad de nada.** Desde 6.3 el marco (`App.tsx`) solo resuelve
   padding adaptable y anchuras; la navegación sigue siendo `sidebarView` en `App` y cada
   pantalla conserva su montaje. **El scroll principal tiene un único propietario**
   (`main > div.flex-1.overflow-y-auto`), del que dependen **dos** componentes —`BenchmarksView`
   y `DashboardView`— para conservar posición y foco al abrir y cerrar una ficha;
   `PruebasJuego` **no** lo usa: tiene su propio cuerpo con `cuerpoRef` dentro del overlay.
   El selector `'main .overflow-y-auto'` busca **descendientes**, no la ruta exacta: un wrapper
   intermedio por sí solo no lo invalida. El riesgo aparece si (a) el scroller deja de ser
   descendiente de `main`, (b) se introduce **otro** `.overflow-y-auto` que se resuelve antes
   o compite por la misma consulta, o (c) cambia el **propietario efectivo** del desplazamiento
   —quién captura y restaura la posición—. En esos casos la restauración falla **sin error
   visible**, porque el selector devuelve `null` o el nodo equivocado en silencio. Detalle en
   `docs/CODE_MAP.md` (ficha de detalle de grabación).

---

## 6. Las tres superficies de confianza

No son intercambiables y no afirman lo mismo. La interfaz las muestra juntas; conviene no
confundirlas al leerla.

| Superficie | Qué calcula | Qué **sí** afirma | Qué **no** afirma |
|---|---|---|---|
| Grabación suelta (descriptiva) | Métricas de un CSV | Cómo fue esa partida | Nada comparativo |
| Comparación individual evaluada (`evaluacion.rs`) | Dos grabaciones, cinco dimensiones separables | Si el cambio está dentro del margen **operativo** | Reproducibilidad entre partidas |
| Comparación de grupos (`stats.rs`) | Mediana de n por lado, bootstrap, IC 95 % | Si el intervalo de las medianas observadas supera un suelo por métrica | **Metodología validada**, comparabilidad, ni que el grupo sea homogéneo |

**Sobre la comparación de grupos, explícitamente: no está metodológicamente validada.** Lo que
hoy está implementado es un bootstrap de la diferencia de medianas con semilla fija y un suelo
por métrica; no hay criterio de elegibilidad del percentil 1 % (aplazado a 5.4.3), no se
comprueba hardware, software ni variable evaluada, y la partición de grupos la decide el
frontend. El intervalo describe la dispersión de las grabaciones que entraron, no la
variabilidad entre partidas del mismo experimento.

**Ruido no es margen.** `noise_percent` mide variación **dentro** de una grabación y alimenta
el margen de la comparación individual (`combined_noise`). El margen de grupos es un **suelo
fijo por métrica**, independiente de ese ruido. Son dos cantidades distintas y no deben
presentarse como la misma.

---

## 7. Observador de sesiones

Experimental, **activado por defecto desde 8.D si no hay una preferencia explícita**, opcional.
Un error de lectura inicial lo mantiene apagado; se respeta la preferencia guardada. Apagado, no lee `/proc`. Los benchmarks no
dependen de él. Arquitectura, decisiones y garantías en `docs/sesiones-de-ejecucion.md`;
aquí solo su posición:

- Configuración controla la preferencia mediante los IPC existentes; el lateral solo muestra
  el estado confirmado. El coordinador de App serializa consultas y cambios. Un fallo de
  guardado se comunica sin revertir el estado en memoria; el aviso de Rust persiste hasta
  confirmar un guardado. No cambia el esquema de sesiones ni el sondeo.
- Es el **único** componente que lee `/proc` de forma continua.
- Corre como servicio con estado compartido (`sessions_service.rs`), sondeando a intervalos
  fijos según su estado.
- Agrupa por **instancia de proceso**, no por nombre; la pista de juego que envía el frontend
  no es evidencia de identidad.
- Escribe `sessions.json` periódicamente y **también cuando los bytes no cambian**, lo que
  actualiza el `mtime`. Deuda conocida y registrada en `STATUS.md`.
- **Riesgo compartido del observador (INC-03).** Deshabilitar escáneres de lanzadores externos
  **no elimina por sí solo** la contaminación de sesiones (evidencia D3: la sesión de Slay the
  Spire 2 incorporó cuatro instancias de Eslabong). **PUB-STEAM.2.B** añadió una **frontera de
  soporte Steam** en `sessions_service.rs` (creación, continuidad y refresco): admite grupos
  clasificados heurísticamente como Steam (lanzador no externo y AppID positivo no
  contradictorio) o, en su defecto, con un eslabón de Steam en su cadena de
  padres; una exclusión de política **no cuenta como ausencia**. Con ello se reduce la
  contaminación por procesos externos, pero **INC-03 permanece abierto y parcialmente
  aplazado**; las conclusiones de C.1–C.5 se conservan como **diseño estudiado y no
  implementado** y **no se introduce esquema v2**.

### Concurrencia y cerrojos (C.1.D.1.B)

El orden de adquisición es **fijo y acíclico**:

```text
CERROJO_BENCHMARKS → CERROJO_DE_PASADAS → CERROJO_SESIONES → CACHE / configuracion
```

- `CERROJO_DE_PASADAS` es **global**, no por instancia: lo que protege es el almacén,
  identificado por su ruta, y dos servicios distintos pueden apuntar al mismo `sessions.json`.
- Las pasadas se **serializan**, y la transacción trabaja sobre el **estado releído**, no sobre
  una copia previa. Eso es lo que impide la pérdida de anotaciones e identidad por escrituras
  concurrentes.
- El **escaneo** de `/proc` ocurre **fuera** de `CERROJO_SESIONES`; las comprobaciones
  puntuales de vida del proceso ocurren **dentro**.
- **Prohibido el camino inverso**: nadie que sostenga `CACHE` o `configuracion` pide
  `CERROJO_SESIONES`.

### Tres conceptos separados

**Identidad del juego** (qué juego es), **vida del proceso** (sigue existiendo) y **pertenencia
a una ejecución** (es *esta* partida) son decisiones distintas. Confundirlas causó la adopción
de procesos de otra ejecución del mismo AppID; la adopción exige ahora `es_grupo_de_la_sesion`
**y** `mismo_arbol`.

### Refresco bajo demanda y exclusividad

Cuando la asociación es `Probable` **solo** por cobertura temporal insuficiente y resoluble, se
refresca la evidencia observando ahora. `evaluar_asociacion` (`sessions.rs`) es la **autoridad
única**: el refresco no reimplementa la regla. Un grupo solo se atribuye si es el único
compatible con la sesión **y** no lo es con ninguna otra sesión **abierta**; las decisiones se
toman antes de mutar nada, así que no dependen del orden. Ante ambigüedad, cierre concurrente o
fallo de persistencia, **se abstiene**.

**Límites explícitos.** No es una garantía universal de ausencia de carreras: los cerrojos son
**intraproceso**, el refresco no se ha medido bajo contención real, `mismo_arbol` acepta
solapamiento de un solo miembro y una sesión cerrada compatible no bloquea el refresco. La
marca de cobertura se toma al **comenzar** la observación; la prueba automatizada no distingue
antes/después del escaneo (resolución de segundos) y el orden se sostiene por auditoría del
código.

---

## 8. Dónde NO mirar

- `src-tauri/target/`, `dist/`, `node_modules/`, `.vite-cache/` — generados.
- `tests/fixtures/mangohud/` — grabaciones reales; **no se modifican ni se borran**.
- `src-tauri/src/fixtures_procesos.rs` — topologías de `/proc` de prueba, no código de
  producción.
- `thoriapp-benchmark-prototipo-v2.html` — prototipo histórico no versionado, archivado fuera del repositorio; no forma parte del build. Se conserva su regla de exclusión en `.gitignore`.
