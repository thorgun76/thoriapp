# Validación visual — comparación de grupos (5.4.2)

Guion para comprobar **en el equipo del usuario** lo que las pruebas automáticas no pueden
demostrar.

**Toda la validación es sintética y aislada.** No se usan, leen ni modifican las grabaciones
reales del usuario. Los datos que se comparan son los juegos ficticios de
`tests/fixtures-validacion-grupos/benchmarks.json`, cargados en un entorno con `HOME` y
`XDG_*` redirigidos.

## Qué demuestra y qué no

| Plano | Qué prueba | Qué **no** prueba |
|---|---|---|
| Dominio en Rust (`cargo test`) | La lógica real: identidad, elegibilidad, comparabilidad, veredictos. | Que la pantalla lo presente bien. |
| Frontend con dobles (`vitest`) | El **contrato** de la interfaz: consume los códigos de Rust y no los reinterpreta. | Nada del dominio: los dobles devuelven lo que dice el test. |
| Diagnósticos estáticos (`clippy`, `tsc`) | Que compila y no hay avisos del linter. | Comportamiento en ejecución. |
| **Este guion** | Que la pantalla, el IPC y el motor hacen lo correcto **sobre datos sintéticos**. | Que el motor detecte juegos reales. |

Un test de frontend en verde significa «dado este JSON, la pantalla responde así», **no** «la
aplicación calcula bien».

## Seguridad de los datos reales

Se comprueba de tres formas:

1. **Aislamiento**: `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`,
   `XDG_STATE_HOME` y `TMPDIR` apuntan al entorno temporal.
2. **Integridad antes/después** de las tres carpetas reales: SHA256, tamaño, mtime con
   nanosegundos y permisos.
3. **Vigilancia con `inotify`** de esas mismas tres carpetas mientras corre la app.

Las tres carpetas reales son, en el anfitrión:

```
$HOME_REAL/.config/thoriapp
$HOME_REAL/.cache/thoriapp
$HOME_REAL/.local/share/com.thoriapp.optimizer
```

## Infraestructura

Se **reutiliza** la de C.3 (`validacion-c3/scripts/`). No se modifica ninguno de sus
scripts ni se borra el entorno de evidencia anterior (`entorno-zYdHrgs3`).

### Por qué hacen falta envoltorios

C.3 aísla `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME` y `TMPDIR`, pero **no
`HOME`**. `steam_roots()` (`src-tauri/src/steam.rs:17`) construye sus rutas desde `$HOME`
(`.local/share/Steam`, `.steam/steam`, Flatpak). Sin redirigir `HOME`, la app leería la
biblioteca de Steam **real**. Se redirige (`00-extender-c3.sh`).

Pero dos scripts de C.3 también derivan sus rutas de `$HOME`:

```bash
CONFIG_REAL="$HOME/.config/thoriapp"
CACHE_REAL="$HOME/.cache/thoriapp"
DATA_REAL="$HOME/.local/share/com.thoriapp.optimizer"
```

Con `HOME` redirigido fotografiarían y vigilarían el árbol **aislado**: la integridad
saldría siempre «idéntica» y la vigilancia siempre «sin escrituras». La comprobación pasaría
siempre sin significar nada. Como los scripts de C.3 no aceptan un override, los envoltorios
`02-real.sh` y `06-real.sh` pasan el `HOME` real **solo a esa invocación**.

### Scripts

| Script | Origen | Función |
|---|---|---|
| `01-preparar-entorno.sh` | C.3 | Entorno XDG aislado (`mktemp -d`, `umask 077`) |
| `01-crear-entorno.sh` | propio | Lo invoca y devuelve **solo la ruta** del entorno |
| `00-extender-c3.sh` | propio | Añade `HOME` y `XDG_STATE_HOME` propios |
| `05-verificar-aislamiento.sh` | propio | Verifica el aislamiento **antes** de lanzar |
| `02-real.sh antes\|despues` | propio | Integridad de C.3 sobre el **HOME real** |
| `06-real.sh [--prueba]` | propio | Vigilancia de C.3 sobre el **HOME real** |
| `04-lanzar-aislado.sh` | C.3 | Aborta si hay instancia; no pisa fixtures |

> **`tail -1` no sirve para obtener el entorno.** `01-preparar-entorno.sh` informa dentro de
> un banner legible y su **última** línea es `./02-comprobar-integridad.sh antes`. Por eso
> existe `01-crear-entorno.sh`, que devuelve una única línea con la ruta real.

## Preparación de los fixtures

Ruta de producción, fijada por `get_benchmarks_dir()` en `src-tauri/src/benchmarks.rs`:

```
$XDG_CONFIG_HOME/thoriapp/benchmarks/benchmarks.json
```

En el entorno aislado: `<entorno>/config/thoriapp/benchmarks/benchmarks.json`.

**El lanzador de C.3 no admite `THORIAPP_C3_FIXTURES`**: usa la ruta fija
`$AQUI/fixtures` y exige que existan `benchmarks.json` y `saved_comparisons.json`. Por eso
los fixtures se preparan **directamente en el destino aislado antes de lanzar**
(`cp -n`, nunca sobrescribe) y no se tocan ni los originales del proyecto ni los de C.3.

### Límite de historial

`MAX_BENCHMARKS_PER_GAME = 10`. La app recorta al **leer** (`load_benchmarks` →
`trim_history`), así que un archivo con más de 10 grabaciones por juego se ve recortado.
Los fixtures actuales caben: ningún juego pasa de 10 y el recorte no se lleva nada. Eso lo
vigila una prueba permanente (`pruebas_fixtures_validacion_visual`).

## Fixtures: composición

**26 grabaciones** en cinco juegos, cada grupo en su propio juego:

| Juego | AppID | Grabaciones | Metodología | Escenario |
|---|---|---|---|---|
| `SINTETICO ALFA` | 900001 | 6 | `v2` + instantánea | Mixto (1 % empeora, 0,1 % no concluyente) |
| `SINTETICO BETA` | 900002 | 6 | `v2` + instantánea | Favorable con pérdida del 0,1 % |
| `SINTETICO GAMMA` | 900003 | 6 | `v2` + instantánea | Parcial (un valor no positivo) |
| `SINTETICO DELTA` | 900004 | 2 | `v2` + instantánea | Datos insuficientes (1 vs 1) |
| `SINTETICO EPSILON` | 900005 | 6 | **sin declarar** y **sin instantánea** | Comparabilidad desconocida con mejoras concluyentes |

Declarar `metodologia_calculo` **no basta**. `contextualizar_grupo` evalúa **cuatro**
condiciones y `Favorable` exige las cuatro acreditadas: metodología, comando, hardware
**declarado** y esquema de instantánea. Las dos últimas salen de `snapshot`, así que sin
instantánea quedan **desconocidas** y el conjunto nunca puede ser favorable. BETA trae
instantánea y las acredita todas; EPSILON no trae ninguna de las dos, y por eso su
comparabilidad es desconocida aunque sus métricas mejoren con claridad.

### Correspondencia «Prueba N» ↔ identificador interno

La interfaz nombra cada grabación con su campo `number`: «Prueba 7». Esta es la tabla exacta:

| Juego | Referencia | Candidata |
|---|---|---|
| ALFA | Prueba 1, 2, 3 | Prueba 4, 5, 6 |
| BETA | Prueba 11, 12, 13 | Prueba 14, 15, 16 |
| GAMMA | Prueba 21, 22, 23 | Prueba 24, 25, 26 |
| DELTA | Prueba 27 | Prueba 28 |
| EPSILON | Prueba 31, 32, 33 | Prueba 34, 35, 36 |

Los identificadores internos (`g1-ref-0`, `g1-cand-0`, …) no se ven en la interfaz; solo
sirven para esta documentación y las pruebas.

### Por qué estos valores producen esos estados

`compare_groups` concluye solo si **todo** el intervalo bootstrap queda fuera del margen:
**3 %** para el promedio y **8 %** para los percentiles (`floor_percent`). Por debajo de
`MIN_RUNS = 3` grabaciones válidas por lado devuelve `DatosInsuficientes`.

Verificado con el motor y la cadena de producción (no estimado):

| Escenario | Veredictos | Estado global |
|---|---|---|
| Mixto (ALFA) | avg mejora (+20 %); 1 % empeora (−12 %); 0,1 % no concluyente (0 %) | `Mixto` — **sin ganadora** |
| Favorable (BETA) | avg y 1 % mejoran; 0,1 % empeora | `Favorable` — 0,1 % en `sin_peso_en_el_conjunto` |
| Parcial (GAMMA) | avg mejora; 1 % con una no positiva → 2 válidas | `Parcial` — sin ganadora |
| Insuficiente (DELTA) | 1 por lado | `DatosInsuficientes` |
| Desconocida (EPSILON) | avg +20 % y 1 % +24 %, ambas **concluyentes** | `Parcial`, comparabilidad `Desconocida`, **sin ganadora** |

## Orden de escenarios

Se ejecuta en la pestaña **Benchmarks** (no en «Mis pruebas»), con la app abierta y el
desplegable de juego visible. Una captura por escenario en `$ENTORNO/capturas/`.

| # | Escenario | Selección visible | Resultado esperado |
|---|---|---|---|
| 1 | Desplegable de juego | Nada | Aparece «Juego» encima de Referencia/Candidata, con los 5 juegos y su número de pruebas. |
| 2 | Preselección por actividad reciente | Nada | El juego preseleccionado es **DELTA** (Prueba 28 es la más reciente), no ALFA. |
| 3 | Aislamiento entre juegos | Elegir ALFA | Solo se ofrecen las Pruebas 1–6 de ALFA. No aparecen BETA, GAMMA, DELTA ni EPSILON. |
| 4 | Selección explícita | ALFA: Prueba 1 → Referencia; Prueba 4 → Candidata | Nada se compara hasta marcar ambos lados. Quitar una marca y volver a comprobar. |
| 5 | Cambio de juego limpia | Con marcas en ALFA, cambiar a BETA | Las marcas desaparecen y vuelven las Pruebas 11–16. Volver a ALFA: **no** reaparecen. |
| 6 | Mixto | ALFA: Ref. Prueba 1,2,3 · Cand. Prueba 4,5,6 | **Mixto**, sin ganadora. 60→72 mejora; 50→44 (−12 %) empeora; **40→40 (0 %) no concluyente**. |
| 7 | 0,1 % no decide, con pérdida visible | BETA: Ref. Prueba 11,12,13 · Cand. Prueba 14,15,16 | **Favorable**; la fila del 0,1 % low dice **empeora** y explica que no decide el conjunto. |
| 8 | Parcial | GAMMA: Ref. Prueba 21,22,23 · Cand. Prueba 24,25,26 | **Parcial**, diciendo qué quedó pendiente. Sin ganadora. |
| 9 | Datos insuficientes | DELTA: Ref. Prueba 27 · Cand. Prueba 28 | «Datos insuficientes». Ni ceros ni «sin cambios». |
| 10 | Comparabilidad desconocida | EPSILON: Ref. Prueba 31,32,33 · Cand. Prueba 34,35,36 | **Mejoras concluyentes** (60→72 y 50→62) y aun así **sin ganadora**: falta información y no se afirma compatibilidad. |
| 11 | Rechazo entre juegos | Intentar mezclar: con ALFA elegido, no debe ofrecerse ninguna Prueba de otro juego | **Visual**: es imposible mezclarlos: el desplegable solo muestra un juego a la vez. **Técnico**: el backend rechaza la mezcla (`identidad_incompatible`), comprobado en pruebas. |
| 12 | Cuatro conceptos de variación | Cualquier resultado de ALFA o BETA | Margen exigido, ruido intra-grabación, variación entre grabaciones e intervalo 95 % aparecen **por separado**. Los ausentes, como «—». |

> **Cómo se comprueba el rechazo entre juegos.** Visualmente, que **no se pueda** mezclar
> (el desplegable filtra). Técnicamente, que el backend rechace la mezcla. No se puede
> provocar la mezcla desde la interfaz, y eso es lo correcto: se verifica en las pruebas de
> dominio (`juegos_distintos_se_rechazan_por_identidad`), no forzando la pantalla.

## Qué anotar de cada paso

- Escenario, selección visible («Prueba N») y estado global.
- Si coincidía con lo esperado; captura cuando **no**.
- Cualquier texto que afirme más de lo que los datos sostienen.
- Si el estado global corona a una candidata en los escenarios 6, 8, 9 o 10, es un **fallo**.

## Cuarta ronda: lo que se comprobó (hecho)

Ya ejecutada y **superada**. Se recompiló solo el frontend (`npm run build` + empaquetado):
el motor no cambió, así que no hizo falta tocar Rust. Binario de 14 MB con fecha 28/11 17:38
y bundle `useSeleccionDeGrupos-DMoZLcJm.js`.

| # | Selección | Resultado observado |
|---|---|---|
| 1 | **GAMMA** — Ref. 21,22,23 · Cand. 24,25,26 | «Faltan grabaciones» **y debajo, a la vista**: «En la candidata se descartó 1 de 3 (1 porque el valor no era un valor positivo)». Sin tooltip. |
| 2 | GAMMA (mismo) | Global **parcial**, sin ganadora; intervalo del 1 % low y variación entre grabaciones como «—». |
| 3 | BETA (11-13 vs 14-16) | Sin regresión: sigue **favorable**, con la pérdida del 0,1 % visible y sin avisos de descarte indebidos. |

### Cómo repetirla si hiciera falta

Solo se necesita si una auditoría encuentra un defecto que invalide la evidencia:

```bash
cd /home/thor/Descargas/linux-gaming-optimizer/workspace/tauri-app
npm run build
npx tauri build
ls -l src-tauri/target/release/thoriapp   # comprobar fecha y tamaño
```

El texto debe salir del contrato: cambia si cambian los recuentos. Algo fijo que no responda
a los datos sería un defecto nuevo.

### Estado

**Validación visual superada en las cuatro rondas.** Cada escenario se comprobó al menos
una vez en pantalla sobre un binario de producción, con un entorno aislado. Queda pendiente
el cierre formal: revisión humana, commit, push y CI verde.

**Qué es y qué no es esta validación.** Es la aplicación **real de producción** ejecutada
sobre **fixtures sintéticos**. No es validación con videojuegos reales: no se ha jugado
ninguna partida ni se ha medido hardware real. La detección real se rige por
`docs/validacion-real.md`, que es otro protocolo y no se ha ejecutado.

Marcas de evidencia: **observado** = visto en pantalla en CachyOS; **automatizado** =
motor, contrato o pruebas en Docker; **inferencia** = razonamiento sin comprobación directa;
**pendiente** = no comprobado.

### Las cuatro rondas

| Ronda | Entorno | Alcance | Resultado |
|---|---|---|---|
| 1.ª | — | Recorrido inicial | **Falló**: el selector ofrecía un solo juego y se veían 21 de 29 grabaciones |
| 2.ª | `entorno-NZ4Sg8P7` | Los 12 escenarios | **Falló**: BETA salía parcial (fixture sin instantánea) y ALFA estaba mal descrito |
| 3.ª | `entorno-P3CGj1s8` | Los 12 escenarios | BETA, ALFA y EPSILON **observados correctos**; **GAMMA** mostró «faltan grabaciones» sin el descarte |
| 4.ª | `entorno-Igi5vnjB` | GAMMA + control BETA | **GAMMA observado correcto**; BETA sin regresión |

La cuarta ronda se limitó a GAMMA y BETA por el alcance localizado de la corrección. Los
demás escenarios **no se volvieron a ejecutar** sobre el último binario: su evidencia es de
la ronda en que se observaron.

### Balance visual acumulado

| Escenario | Qué se observó en pantalla | Ronda |
|---|---|---|
| ALFA | Mixto sin ganadora; 0,1 % no concluyente (0 %) | 2.ª y 3.ª |
| ALFA | Margen, ruido intragrabación, variación entre grabaciones e intervalo bootstrap **diferenciados** (3 %, 2,4 %, 2,5 %/2,1 %, IC 14,6–25,6 %) | 3.ª |
| BETA | Favorable con la pérdida del 0,1 % (−25 %) **visible** y aclaración de que no decide | 3.ª y 4.ª |
| GAMMA | Descarte y motivo **a la vista**: «En la candidata se descartó 1 de 3 (1 porque el valor no era un valor positivo)» | 4.ª |
| GAMMA | Intervalo del 1 % low y variación entre grabaciones como «—» | 3.ª y 4.ª |
| DELTA | Datos insuficientes (1 vs 1) | 2.ª |
| EPSILON | Comparabilidad desconocida, mejoras concluyentes y **sin ganadora** | 3.ª |
| Selector | Selección explícita, separación entre juegos y limpieza al cambiar de juego | 2.ª |

### Defectos encontrados y corregidos

| Defecto | Causa | Corrección | Evidencia |
|---|---|---|---|
| El selector ofrecía un solo juego | Fechas imposibles en los fixtures y **ninguna forma de cambiar de juego** | `juegos_del_historial` en Rust; desplegable sobre Referencia/Candidata | Observado |
| Se veían 21 de 29 grabaciones | `MAX_BENCHMARKS_PER_GAME = 10` recortando al leer | Fixtures por debajo del límite; prueba permanente | Observado |
| **BETA salía parcial** | Fixture sin `snapshot`: hardware y esquema quedaban desconocidos. Declarar metodología **no basta** | Instantánea en el fixture | Observado |
| **La prueba de BETA no lo detectaba** | Llamaba a `compare_groups` + `evaluar_conjunto` **sin** `contextualizar_grupo` | Cadena única `comparar_grupos_contextualizados` | Automatizado |
| El guion decía que el 0,1 % de ALFA empeoraba | 40→40 es 0 %: **no concluyente**, no «empeora» | Documentación corregida | Observado |
| **Comparabilidad vacía se acreditaba** | `comparabilidad_global` devolvía `Compatible` con lista vacía, y una prueba lo fijaba | Lista incompleta ⇒ `Desconocido`; `Incompatible` sigue mandando antes | Automatizado |
| **GAMMA no mostraba el descarte** | `textoDescartes` solo viajaba en el `title` de la fila: el dato estaba en el DOM, no en pantalla | Se pinta a la vista bajo el veredicto | Observado (4.ª) |
| La prueba del descarte era vacua | Leía `getAttribute('title')`: verificaba un atributo, no que se viera | Exige texto visible; prueba con el JSON real del motor | Automatizado |

### Garantías verificadas sin pantalla (Docker)

| Comprobación | Resultado |
|---|---|
| GAMMA: 3 presentadas, 2 válidas, 1 descarte `no_positivo` | Verificado por la cadena de producción |
| La contextualización emite **las cuatro** condiciones, una sola vez | Verificado; duplicar una hace fallar la prueba |
| Sin contextualizar no hay ganadora | Verificado; 4 pruebas fallan si se retira la defensa |
| El aviso del descarte se pinta a la vista | Verificado; 2 pruebas fallan si se retira el renderizado |
| ALFA `Mixto`, BETA `Favorable`, GAMMA `Parcial`, DELTA `DatosInsuficientes` | Verificado |
| EPSILON: mejoras concluyentes y aun así sin ganadora | Verificado |
| Juegos distintos se rechazan por identidad | Verificado |
| Cambiar de juego limpia la selección y no la restaura al volver | Verificado |
| A→B→A descarta la respuesta obsoleta | Verificado; `generacion` monótona, no solo la clave |

### Integridad de los datos reales

Las cuatro rondas superaron su comprobación. En la cuarta: instantánea inicial 17:41:29,
vigilancia desde 17:41:51, autocomprobación `PRUEBA OK`, `Watches established` confirmado,
app cerrada antes de la instantánea final de 17:46:04, vigilancia cerrada a las ~17:46:10 y
**cero eventos**. Las tres carpetas reales —`.config/thoriapp`, `.cache/thoriapp` y
`.local/share/com.thoriapp.optimizer`— idénticas en SHA256, tamaño, mtime en nanosegundos y
permisos. Registro: `vigilancia-20261128T174151.log`.

**Incidente de preparación (4.ª ronda).** El verificador detectó que `HOME` apuntaba al
directorio real y que `XDG_STATE_HOME` no estaba definida. Se corrigió la preparación **antes**
de lanzar la aplicación y la segunda ejecución pasó todas las comprobaciones. Es evidencia de
que la barrera preventiva funciona: no hubo ejecución insegura de Thoriapp.

### Limitaciones

- La validación visual **no usa videojuegos reales**: son fixtures sintéticos en la app de
  producción.
- La vigilancia cubre las carpetas vigiladas y una **ventana** concreta: no es recursiva, no
  identifica PID y la comprobación de instancias es de un momento dado. **No** se afirma
  aislamiento absoluto.
- Cero eventos es un resultado válido, no prueba de que ningún proceso escribiera en otro sitio.
- Los estados se verificaron con motor e IPC; el tramo WebKit→píxel solo se comprobó en las
  capturas del host.
- `cargo fmt --check` no está limpio por deuda preexistente en código de pruebas; el alcance
  exacto está en `STATUS.md`.
- El cerrojo de instancia del lanzador de C.3 no distingue el `HOME` real con `HOME`
  redirigido; se comprueba aparte con `pgrep`.
