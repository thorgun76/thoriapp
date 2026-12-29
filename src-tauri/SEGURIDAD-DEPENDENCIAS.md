# Dependencias y avisos de seguridad

## Alcance y estado

Referencia técnica de SEG-04 (6.5.G.D.4.E). Instantánea de auditoría del
**2026-12-29 UTC**, base Git `8e51a402c7ee7dc083110290c0226523a57f0d39`.
La fecha identifica las consultas, no una garantía de vigencia futura. DEP-01 a
DEP-04 permanecen abiertas y requieren tratamiento antes de la distribución pública.
No se certifica la preparación pública ni se modifica la resolución de dependencias.

Entorno de recopilación: Docker, Debian 12, usuario sin privilegios, target
`x86_64-unknown-linux-gnu`, Node 22.23.4, npm 10.9.9, Rust/Cargo 1.100.0,
cargo-audit 0.23.0. `NODE_ENV=production`, `omit=dev`, `include` vacío;
registro npm oficial. Cargo audit consultó una copia de la base RustSec con 1695
avisos, identificada en las evidencias por el commit
`9cf119a0fb78a6366f6b65fe71e6a8bdee3d52e8` (2026-12-28).

Lockfiles auditados (SHA-256):

- `package-lock.json`: `ea244d834fe025afc32712af120429f674d773cf40a3f64e9d05f7121b550bba`.
- `src-tauri/Cargo.lock`: `6bb275bc8f66f5a64467ef7de6b696edba732a50558327c2e5ac00dce4fb61fe`.

La auditoría de dependencias informa sobre versiones y avisos conocidos por las
bases consultadas; no demuestra seguridad universal, presencia en el artefacto
final ni alcanzabilidad de todas las funciones. Distinguir vulnerabilidad,
metavulnerabilidad, aviso de mantenimiento, API no sólida (`unsound`) y versión
retirada (`yanked`). Un RC=0 no elimina los riesgos residuales.

## Procedimiento de comprobación

Desde la raíz, con las herramientas del proyecto ya disponibles:

```bash
npm run audit:js       # npm audit --omit=dev: producción
npm run audit:js:dev   # npm audit --include=dev: incluye desarrollo
npm run audit:rust     # cd src-tauri && cargo audit
```

`npm run audit` conserva su contrato histórico: JS de producción y, si supera
ese paso, Rust. No incluye desarrollo; no sustituye los tres controles separados.
Para evidencias, ejecutar los comandos individualmente y conservar stdout, stderr,
RC originales, fecha, versiones, configuración efectiva y hashes de lockfiles:

```bash
npm audit --omit=dev --json
npm audit --include=dev --json
(cd src-tauri && cargo audit --file Cargo.lock --json)
```

Comprobar el alcance efectivo (en particular `NODE_ENV`, `omit`, `include`,
registro y `audit-level`); no introducir configuraciones contradictorias ni
exclusiones para obtener resultados favorables. En npm, `--include=dev` prevalece
sobre la omisión de desarrollo. Una respuesta inválida, un error de red o una
base de avisos inaccesible no acreditan cero vulnerabilidades. Un RC distinto de
cero tampoco identifica por sí solo si hay hallazgos o un fallo operativo:
examinar las salidas originales. En caso de problemas de permisos con la caché
npm, usar una caché temporal exclusiva del usuario; no elevar privilegios.

### Política de CI (`.github/workflows/verify.yml`)

| Control | Política |
|---|---|
| `npm audit --omit=dev` | Bloqueante. |
| `npm audit --include=dev` | Informativo, `continue-on-error: true` en el paso. |
| `cargo audit --file Cargo.lock` | Bloqueante ante vulnerabilidades; advertencias visibles no bloqueantes por sí solas. |

El paso npm informativo conserva la salida y el resultado original del comando,
sin `|| true`, pero no hace fallar por sí solo el trabajo. No distingue de forma
automática hallazgos de fallos operativos; ambos requieren revisar el log. Como
antes, puede omitirse si falla un paso bloqueante anterior. La política no es
una aceptación del riesgo ni un requisito de publicación satisfecho. Las auditorías
Cargo aportadas muestran `ignore=[]`; no se añaden exclusiones individuales ni
se modifica el criterio de severidad. `cargo audit --deny warnings` puede usarse
como contraste diagnóstico, no como nuevo requisito de CI. Las bases de avisos
cambian con el tiempo: registrar su identidad cuando esté disponible y no exigir
que los recuentos históricos se repitan para considerar válida una nueva consulta.

Referencias: [npm audit (v10)](https://docs.npmjs.com/cli/v10/commands/npm-audit),
[configuración npm (omit/include)](https://docs.npmjs.com/cli/v10/using-npm/config),
[RustSec](https://rustsec.org/), [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit),
[sintaxis de GitHub Actions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax).

## DEP-01 — npm: discrepancia y avisos de desarrollo

### Instantánea posterior F.4/F.4.A — 2026-12-29

Base `dbb844eb124108cb3ac2e42ae93623dc19838e94`, Node 22.23.4, npm 10.9.9,
`NODE_ENV=production`. Lockfiles idénticos a SEG-04. Resultados originales de F.4:

| Consulta | RC | Resultado |
|---|---:|---|
| `npm audit --omit=dev --json` | 0 | 0 hallazgos |
| `npm audit --include=dev --json` | 1 | 8 paquetes afectados: 5 críticos, 3 moderados |

La comparación independiente del JSON con la tabla de avisos de E.1 de este
documento acredita coincidencia exacta de los 16 identificadores GHSA (sin
nuevos ni desaparecidos). Los ocho paquetes tienen `dev: true` en el lockfile.
Además de los seis registros de E.1 aparecen dos registros indirectos, sin aviso
GHSA propio:

| Paquete adicional | Versión | Severidad npm | Relación `via` |
|---|---|---|---|
| execa | 8.0.1 | Crítica | cross-spawn |
| @vitejs/plugin-react | 4.7.0 | Moderada | vite |

Los seis registros anteriores conservan sus severidades máximas de paquete.
`npm ci --include=dev` informa seis paquetes en F.4; no se ha acreditado la
causa exacta de la variación de seis a ocho en el cálculo posterior de npm.
No equivale a dos avisos GHSA nuevos, ni demuestra ausencia de riesgo de
desarrollo o cadena de suministro. La clasificación `dev` no certifica por sí
sola ausencia de exposición en el artefacto final. No se cambian dependencias,
lockfiles, exclusiones ni política de bloqueo. DEP-01 permanece abierta.

Cargo audit 0.23.0 en F.4, con `--no-fetch` en ambas ejecuciones: 1695 avisos,
481 dependencias, RC=0 y cero vulnerabilidades notificadas con las ocho
advertencias conocidas de DEP-02–04; contraste `--deny warnings` RC=1. HEAD
local de RustSec `9cf119a0fb78a6366f6b65fe71e6a8bdee3d52e8` idéntico antes y
después; se observaron archivos no rastreados en la base. No se certifica
una copia limpia exacta del commit ni actualización remota en F.4.

Evidencia: `6.5.G.D.4.F.4-validacion-conjunta-seguridad.zip`, SHA-256
`6cc5364b719c55d360bf2a19f0201951c4e2a46a5b45ff1210fd2f7c1746ed39`
(59/59 huellas internas verificadas), en particular `auditorias/` y
`versiones-entorno.txt`. La conformidad conjunta de F.6 no resuelve DEP-01–04.

### Instantánea histórica E.1/E.3 (SEG-04)

| Consulta registrada | RC | Resultado |
|---|---:|---|
| `npm audit --omit=dev --json` | 0 | 0 hallazgos |
| `npm audit --json` | 0 | 0 hallazgos; `omit=dev` efectivo |
| `npm audit --include=dev --json` | 1 | 6 paquetes afectados: 4 críticos, 2 moderados |

Las dos consultas explícitas se repitieron con el mismo resultado. Con los mismos
lockfiles, la inclusión explícita de desarrollo explica la discrepancia actual:
`NODE_ENV=production` omite desarrollo por defecto. Los registros históricos son
consistentes con esta explicación, pero faltan algunos logs y no se acredita el
alcance efectivo de todas las ejecuciones anteriores. No se ha demostrado una
relación causal con los errores de permisos de caché. No son falsos positivos
demostrados. DEP-01 no queda resuelta por corregir el procedimiento.

Los seis paquetes tienen `dev: true` en el lockfile. Los seis registros de npm
agrupan 16 referencias directas a GHSA y relaciones de metavulnerabilidad; no
son necesariamente seis defectos independientes ni cuatro vulnerabilidades
críticas directamente explotables en la aplicación Linux distribuida.

| Paquete y versión | Severidad máxima de npm | Cadena representativa desde Thoriapp |
|---|---|---|
| cross-spawn 7.0.6 | Crítica | vitest → execa → cross-spawn |
| esbuild 0.21.5 | Moderada | vite → esbuild |
| tinypool 0.8.4 | Crítica | vitest → tinypool |
| vite 5.4.21 | Crítica | vite (directa); también vitest/vite-node → vite |
| vite-node 1.6.1 | Moderada | vitest → vite-node → vite (metavulnerabilidad) |
| vitest 1.6.1 | Crítica | vitest (directa); también afectada por dependencias |

### Avisos directos y evaluación de exposición

Severidades de esta tabla según el JSON de npm de la instantánea, no
una nueva puntuación propia. Enlaces al aviso correspondiente. Las condiciones
se resumen para el alcance Linux, sin certificar ausencia absoluta de riesgo.

| Paquete / aviso | Severidad | Condición y evaluación |
|---|---|---|
| cross-spawn [GHSA-ghv9-86vm-4v8m](https://github.com/advisories/GHSA-ghv9-86vm-4v8m) | Crítica | Inyección de comandos al ejecutar archivos por lotes en Windows. Ruta específica de Windows. |
| cross-spawn [GHSA-m6qr-m48x-3xhh](https://github.com/advisories/GHSA-m6qr-m48x-3xhh) | Alta | Inyección de argumentos en Windows. Ruta específica de Windows. |
| cross-spawn [GHSA-w3gc-668g-rf8f](https://github.com/advisories/GHSA-w3gc-668g-rf8f) | Alta | Inyección de comandos en Windows. Ruta específica de Windows. |
| esbuild [GHSA-67mh-4wv8-2f99](https://github.com/advisories/GHSA-67mh-4wv8-2f99) | Moderada | Peticiones y lectura desde otros orígenes contra el servidor propio de esbuild. No se identifica su activación en Thoriapp. |
| tinypool [GHSA-5gmw-xhrv-c9v3](https://github.com/advisories/GHSA-5gmw-xhrv-c9v3) | Crítica | Opciones de workers afectadas en presencia de contaminación de prototipos. Workers utilizados; entrada atacante no acreditada. |
| tinypool [GHSA-85c8-ppgw-ccpr](https://github.com/advisories/GHSA-85c8-ppgw-ccpr) | Crítica | Riesgo condicionado al tratamiento de opciones de `run()` con contaminación de prototipos. Exposición explotable indeterminada. |
| vite [GHSA-4w7w-66w2-5vf9](https://github.com/advisories/GHSA-4w7w-66w2-5vf9) | Moderada | Acceso indebido a archivos en manejo de mapas de dependencias optimizadas. Riesgo potencial en desarrollo. |
| vite [GHSA-v6wh-96g9-6wx3](https://github.com/advisories/GHSA-v6wh-96g9-6wx3) | Moderada | Exposición de credenciales en Windows mediante el editor. Ruta específica de Windows. |
| vite [GHSA-698v-4r3x-3vcv](https://github.com/advisories/GHSA-698v-4r3x-3vcv) | Moderada | Escape de argumentos del editor en Windows. Ruta específica de Windows. |
| vite [GHSA-r825-w8mm-5pxw](https://github.com/advisories/GHSA-r825-w8mm-5pxw) | Moderada | Interpretación insegura de argumentos de ciertos editores. Riesgo condicionado; configuración efectiva de editores no acreditada. |
| vite [GHSA-587h-7wmj-h5pm](https://github.com/advisories/GHSA-587h-7wmj-h5pm) | Alta | Omisión de comprobaciones de existencia en Windows. Ruta específica de Windows. |
| vite [GHSA-9jrq-w75r-8gcw](https://github.com/advisories/GHSA-9jrq-w75r-8gcw) | Baja | Scripts entre orígenes a través de middleware. Riesgo potencial condicionado al servidor. |
| vite [GHSA-rq7h-c2jc-7f22](https://github.com/advisories/GHSA-rq7h-c2jc-7f22) | Moderada | Acceso a archivos fuera del alcance permitido en sistemas no Windows. Riesgo potencial en Linux. |
| vite [GHSA-fx2h-pf6j-xcff](https://github.com/advisories/GHSA-fx2h-pf6j-xcff) | Moderada | Omisión de restricciones mediante rutas alternativas en Windows. Ruta específica de Windows. |
| vite [GHSA-p4f5-76q4-ffq7](https://github.com/advisories/GHSA-p4f5-76q4-ffq7) | Crítica | Ejecución de código en servidor de desarrollo expuesto a la red. Exposición externa no identificada por defecto; no se acredita ausencia universal. |
| vitest [GHSA-5xrq-8626-4rwp](https://github.com/advisories/GHSA-5xrq-8626-4rwp) | Crítica | Lectura y ejecución de archivos cuando el servidor UI/API afectado está escuchando. Activación habitual no identificada. |

### Contexto del proyecto y límites

- `package.json`, `vite.config.ts` y `src-tauri/tauri.conf.json`: Vite sirve el
  desarrollo (puerto 1420, `strictPort: true`, sin `host` explícito; `devUrl`
  en localhost); en producción se configura `frontendDist: ../dist`. Vite 5.4.21
  resuelve el host no especificado como localhost. No se acredita protección
  universal frente a accesos desde el navegador ni ante configuraciones externas.
- `esbuild` se usa para transformar/compilar y minificar; no se ha identificado
  la llamada al servidor propio afectado. `cross-spawn` comprueba la plataforma
  antes de sus rutas específicas de Windows.
- Vitest 1.6.1 tiene `api: false` y `ui: false` por defecto; scripts y configuración
  versionada no activan esas opciones. Usa workers de tinypool y el pool `threads`
  por defecto. No se ha acreditado la condición atacante de los avisos de tinypool.
- La ausencia de una opción en la configuración versionada no acredita todas las
  ejecuciones posibles. No se realizaron pruebas de explotación ni inspección
  binaria o exhaustiva del bundle distribuible.

Riesgo residual: herramientas de desarrollo/compilación y pruebas de la cadena
de suministro, en particular Vite y sus consumidores. Mantener el servidor de
desarrollo sin exposición de red innecesaria y no activar API/UI de pruebas sin
una evaluación específica; esto no corrige los avisos. Evaluar actualizaciones
compatibles y repetir auditorías y pruebas antes de la distribución pública.
No aplicar automáticamente las sugerencias de actualización mayor del registro.

## DEP-02 a DEP-04 — Rust

En la instantánea, cargo-audit 0.23.0 inspeccionó 481 entradas de dependencias
según su salida. Auditoría habitual RC=0: cero vulnerabilidades clasificadas
como tales y ocho avisos. Contraste con `--deny warnings`, misma base de avisos:
RC=1 y los mismos ocho avisos. `ignore=[]` en ambas salidas. El número de entradas
del lockfile no es un recuento de crates presentes en el ejecutable.

| Deuda | Crate | Versión | Clasificación | Referencia |
|---|---|---|---|---|
| DEP-02 | glib | 0.18.5 | unsound | [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html) |
| DEP-03 | chrono | 0.4.45 | unmaintained | [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) |
| DEP-03 | proc-macro-error | 1.0.4 | unmaintained | [RUSTSEC-2024-0370](https://rustsec.org/advisories/RUSTSEC-2024-0370.html) |
| DEP-04 | field-offset | 0.3.6 | yanked | [crates.io](https://crates.io/crates/field-offset/0.3.6) |
| DEP-04 | pin-project-lite | 0.2.17 | yanked | [crates.io](https://crates.io/crates/pin-project-lite/0.2.17) |
| DEP-04 | serde | 1.0.229 | yanked | [crates.io](https://crates.io/crates/serde/1.0.229) |
| DEP-04 | serde_core | 1.0.229 | yanked | [crates.io](https://crates.io/crates/serde_core/1.0.229) |
| DEP-04 | serde_derive | 1.0.229 | yanked | [crates.io](https://crates.io/crates/serde_derive/1.0.229) |

### DEP-02 — GLib

`thoriapp → tauri → muda/tao/tauri-runtime-wry (entre otras rutas) →
gtk/atk → glib`. El aviso afecta a los métodos `next`, `nth`, `last`,
`next_back` y `nth_back` de `VariantStrIter`; su función interna `impl_get`
incurre en comportamiento indefinido por el tratamiento de un argumento de salida
mutado desde C. Puede causar desreferenciación de puntero nulo. La corrección
indicada por RustSec comienza en **glib 0.20.0**, no en 0.19.

En E.1.C, la búsqueda por `VariantStrIter` y `array_iter_str` sobre 306 fuentes
locales de crates del grafo Linux (307 entradas incluyendo el workspace) y el
código propio registró 17 coincidencias, todas en GLib: 10 de código no-test,
una de documentación y seis de pruebas. Incluye la reexportación pública dentro de GLib en
`glib/src/lib.rs`; no se identificaron consumidores externos. Se aportaron las
fuentes completas `variant_iter.rs`, `variant.rs`, `lib.rs` de GLib 0.18.5.
La evidencia favorece que no se haya identificado una ruta de ejecución del código
afectado en el alcance estático examinado, no una demostración de inalcanzabilidad
universal. No se dispone de las fuentes completas de todos los crates examinados
ni de un análisis de enlace exhaustivo. La ausencia de importación propia no basta.
Evaluar una actualización compatible de la pila Tauri/GTK y conservar DEP-02 abierta.

### DEP-03 — Mantenimiento

- `chrono` es directa y se usa en `benchmarks.rs`, `sessions_service.rs`,
  `diagnostico_captura.rs` y `profiles.rs` (fechas, identificadores temporales,
  UTC/local y pruebas). Sustituirla requiere diseño y compatibilidad temporal y de
  datos históricos, no una sustitución mecánica.
- `proc-macro-error` participa en la compilación por `glib-macros` y `gtk3-macros`.
  Su contexto principal de compilación no elimina el riesgo de cadena de suministro.
  No se certifica su ausencia binaria por mera clasificación del grafo.
- Los avisos de mantenimiento no ofrecen una versión corregida del mismo crate
  en la instantánea. Evaluar alternativas y evolución de las dependencias superiores.

### DEP-04 — Retiradas de versiones

`field-offset` llega por GTK; `pin-project-lite` por infraestructura asíncrona
(incluidas rutas de GLib/futures); `serde` es directa, y `serde_core` y
`serde_derive` se resuelven por Serde y sus consumidores. La retirada no equivale
por sí sola a una vulnerabilidad demostrada. No se han acreditado los motivos
exactos de las cinco retiradas ni la fecha exacta de aparición del octavo aviso
(`field-offset`), ya documentado durante SEG-08. Evaluar versiones compatibles y
motivos de retirada; preservar los formatos persistidos en cambios de Serde.

## Trazabilidad y obligaciones pendientes

Evidencias de E.1 (paquetes de auditoría, no artefactos de distribución):

- `6.5.G.D.4.E.1.A-recopilacion-SEG04.zip`, SHA-256
  `f963ef653ffe8ee6161b3374eddb97afb4f7f88462946d22291f9c97a822a463` (182 huellas internas).
- `6.5.G.D.4.E.1.C-complemento-SEG04.zip`, SHA-256
  `d2ed5c26d0a341d6a4b477698283430fcbbbf801fc719d9540b46a4ca7a05a90` (76 huellas internas).

Limitaciones: faltan logs históricos de D.3.10 y el paquete integral de E.0;
la consulta Cargo metadata offline inicial falló y el ejecutor la repitió online
con `--locked` (desviación registrada; hashes del lockfile sin cambios). No se
repitieron las suites funcionales ni se certificó exposición en el binario final.
Los resultados de búsqueda de dependencias son evidencia aportada por el ejecutor,
no una auditoría de todas sus implementaciones. No se ha determinado la causa de
las retiradas de crates. Mantener DEP-01–04 abiertas, evaluar su tratamiento antes
de publicar y conservar sus limitaciones en STATUS.md. El cierre documental de
SEG-04 no las cierra. D.4.F y D.4 oficialmente cerradas en su alcance mediante `73d8e2c`, CI verde confirmada por el propietario; no sustituye la evaluación de preparación pública.

## Historial

- **2026-11:** `rusqlite` 0.32 → 0.41 corrigió RUSTSEC-2026-0459 (`libsqlite3-sys`
  con un CVE de SQLite). Según el registro histórico, lo usaba `launchers.rs`
  para leer la base de datos de Lutris; la API utilizada no cambió y no fue
  necesario modificar el código en aquella intervención.
