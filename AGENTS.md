# Thoriapp

Optimizador de juegos para Linux: Rust + React + TypeScript + Tauri 2.

Aquí se fija **cómo se trabaja**; qué hace cada módulo está en la documentación y el código.

## Arquitectura

- **Rust es la fuente de verdad** de la lógica de negocio: comandos, perfiles, integridad,
  benchmarks, identidad de ejecuciones. React muestra y pide; no decide.
- No dupliques lógica entre frontend y backend: si la regla existe en Rust, el frontend la
  consume.
- Separa dominio, infraestructura e interfaz: ficheros, `/proc`, Steam y lanzadores no se
  filtran al dominio.
- Respeta los contratos existentes: `Procedencia`, `OrigenAppId`, firmas de comandos Tauri y
  formatos en disco.
- Preserva el comportamiento actual. Cambiarlo es una decisión de producto: se autoriza.
- No introduzcas abstracciones que no resuelvan un problema presente.

## Internacionalización (i18n)

- Diseño general aprobado el 2026-12-29: español e inglés, recursos locales tipados, sin nuevas dependencias i18n; preferencia auto/es/en, respaldo inglés, cambio inmediato. No introducir una segunda infraestructura de traducción ni servicios remotos.
- Separar textos de presentación y dominio; usar códigos semánticos estables y parámetros tipados, nunca prosa traducida como clave o condición de negocio. Rust decide; React presenta. Conservar detalles diagnósticos originales.
- Preservar comandos, argumentos, variables, rutas, identificadores, AppID, nombres de juegos, salidas externas, valores y posiciones del catálogo y datos históricos. No recalcular ni reescribir historial por idioma. Cambios de contratos persistidos requieren diseño y autorización específicos.
- Localizar formatos solo en presentación, considerar arranque previo a React, accesibilidad, plurales y textos largos. Verificar paridad de claves y parámetros e invariancia funcional entre idiomas. No ampliar permisos ni CSP.
- Configuración integrada en navegación y guardas existentes; selector exclusivo de idioma y Toggle del observador con estado confirmado por Rust, indicador lateral informativo y observador opcional activo por defecto solo sin preferencia explícita. Respeta valores guardados; ante error de lectura inicial mantén el observador apagado y comunica el error. No publiques estados optimistas ni afirmes persistencia ante fallo. No ampliar el alcance a otras preferencias sin autorización.
- Aplicar progresivamente según planificación 8.C–8.J; estas reglas no certifican implementación ni autorizan migraciones.

## Reglas funcionales

Decisiones aprobadas; no se relajan sin autorización.

- **Comandos**: importación y restauración no destructivas; se preservan los argumentos
  desconocidos, su orden, las comillas y los wrappers.
- **Steam**: no se modifica automáticamente. `localconfig.vdf` se lee, nunca se escribe.
- **Perfiles y benchmarks**: son independientes. Los snapshots históricos son **inmutables**:
  no se reconstruyen con el estado actual.
- **Datos**: distingue **declarado**, **inferido** y **observado**; una inferencia no es un
  hecho verificado. No inventes métricas ni conviertas un dato ausente en cero. Más FPS no es
  siempre mejor.
- **Observador de sesiones**: experimental, opcional y **activo por defecto desde 8.D solo si falta preferencia explícita**. Respeta valores guardados; ante error de lectura inicial permanece apagado y comunica el error. Apagado, el observador no sondea `/proc`. Los benchmarks manuales no dependen de él. Rust confirma el estado y comunica fallos de guardado sin revertir el estado efectivo en memoria; no se afirma persistencia ante fallo. La evaluación de privacidad de MF-002 permanece aplazada. Se preservan las correcciones de topología,
  identidad y continuidad: se agrupa por instancia, no por nombre, y la pista del frontend no
  es evidencia de identidad.

## Documentación

Consulta por secciones. **No leas `STATUS.md` completo por rutina**: localiza la parte que
necesites.

| Fichero | Contenido |
|---|---|
| `STATUS.md` | Estado, correcciones con su evidencia y deuda técnica. |
| `docs/ARCHITECTURE.md` | Capas, flujos, fuente de verdad por dominio, contratos persistidos. |
| `docs/CODE_MAP.md` | Dónde está cada funcionalidad: símbolos, IPC y tests. |
| `docs/IPC_MAP.md` | Índice completo de comandos IPC → método de `api.ts`. |
| `docs/planificacion-fases.md` | Roadmap y frontera entre fases. |
| `docs/sesiones-de-ejecucion.md` | Arquitectura del observador y garantías. |
| `docs/validacion-real.md` | Protocolo con juegos reales en el equipo. |
| `docs/mangohud-summary.md` | Interpretación de métricas. |
| `README.md` / `CHANGELOG.md` | Uso e historial de versiones. |

Este fichero no repite el roadmap ni el historial.

## Navegación

Antes de un `rg` amplio o de leer un módulo entero, `docs/CODE_MAP.md` dice qué fichero y qué
símbolo. Si el mapa y el código discrepan, manda el código: corrige el mapa en el mismo cambio
en que renombres, muevas o añadas rutas, símbolos, comandos IPC o tests.

Eficiencia (sin que cueste corrección, seguridad ni fiabilidad):

- Ajusta la profundidad del análisis al alcance y al riesgo real de la tarea.
- Si conoces el símbolo, ve a él directamente; no busques lo que ya sabes dónde está.
- Consulta solo las secciones documentales que necesites.
- Evita exploraciones amplias y leer módulos grandes de principio a fin.
- No repitas búsquedas, lecturas ni comprobaciones ya hechas sin justificación.
- Reutiliza la evidencia válida mientras sus condiciones no cambien.
- Tests focalizados durante el desarrollo; suite completa al cerrar, según `## Validaciones`.
- Informes concisos: no repitas instrucciones ni evidencia ya presentada.

## Validaciones

La referencia es `.github/workflows/verify.yml`. Si cambias un comando allí, cámbialo aquí.

```bash
# Desde la raíz del proyecto (donde está package.json)
npm ci --include=dev        # si faltan devDependencies
bash tests/install.test.sh   # regresiones del instalador
npx tsc --noEmit
npx vitest run
npm run build               # genera dist/, que Rust necesita para compilar
npm audit --omit=dev
npm audit --include=dev    # informativa en CI; revisar salida y RC
git diff --check
```

```bash
# Desde src-tauri/ (donde está Cargo.toml)
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --locked --bins
cargo clippy --locked --bins -- -D warnings
cargo audit --file Cargo.lock
```

- `--locked` detecta un `Cargo.lock` desincronizado.
- `dist/` tiene que existir de verdad: `tauri-build` entra en pánico sin él. No se versiona.
- El CI usa `--bins`. El código de pruebas tiene deuda de Clippy registrada en `STATUS.md`: no
  la amplíes.
- Node: la versión de `.node-version`. No la repitas a mano.
- `npm audit --include=dev` incluye desarrollo de forma explícita; `npm audit` sin flags
  puede omitirlo con `NODE_ENV=production`. Captura el RC original de ambas auditorías,
  distingue hallazgos de fallos del servicio y no conviertas una auditoría fallida en cero
  vulnerabilidades. En CI, producción bloquea; el paso incluyendo desarrollo es informativo.
- **No cambies una dependencia para callar un aviso** sin analizarlo y justificarlo.
- Consulta `src-tauri/SEGURIDAD-DEPENDENCIAS.md` para los avisos, alcance y deudas vigentes.

Tres planos que no se sustituyen: **pruebas con fixtures** (rápidas, no demuestran nada del
equipo), **diagnósticos estáticos** (informan, no demuestran) y **validación real** (la única
que prueba la detección con juegos reales). Un fixture en verde no es «validado en el equipo».

## Metodología

Antes de una fase: consulta roadmap y estado, inspecciona la arquitectura y propón **alcance,
diseño, riesgos y criterios de aceptación**. **Espera autorización**: una propuesta registrada
no es permiso para implementarla.

Durante: pruebas específicas del área tocada y sin ampliar el alcance por iniciativa propia.

Al cerrar: validación completa, **limitaciones documentadas** y estado actualizado.

Después: **no avances a la fase siguiente**. Para y espera.

### Metodología eficiente

- Tras aprobar **diagnóstico y diseño**, agrupa **implementación, pruebas focalizadas y ZIP**
  en un solo encargo. No fragmentes en rondas que solo añaden ceremonia.
- **Suite integral y CI verde al cerrar bloques importantes.**
- **Cambios sensibles de persistencia o concurrencia:** valida con **2 hilos, 4 hilos y
  paralelismo predeterminado**.
- **Skills por necesidad, no por rutina:**
  - `durable-data-contracts` — persistencia, identidad histórica y contratos.
  - `statistical-evidence` — métricas y evaluaciones estadísticas.
  - `evidence-based-closure` — auditorías y cierres relevantes.
  - Skills de `pi-lens` — cuando la navegación o el análisis estructural lo justifiquen.
- **Mantén la sesión de PI** durante las correcciones de un mismo bloque. Considera `/new` al
  cambiar de dominio o tras actualizar instrucciones, **bajo control del propietario**.

## Simplicidad y publicación

- Objetivo: **primera versión pública estable, sencilla y útil**. Fecha objetivo del
  propietario: **2026-12-20** — **orientativa, no una garantía ni un compromiso de calidad**.
- **Ampliaciones funcionales congeladas hasta publicar.**
- Los **escáneres son auxiliares**, no un gestor universal de bibliotecas.
- **Solución mínima segura, funcional y mantenible** para los casos habituales soportados.
- **No** añadas rutas hipotéticas, recuperación avanzada, abstracciones ni optimizaciones **sin
  necesidad demostrada**.
- **No sacrifiques** seguridad, identidad, integridad de datos ni cobertura para cumplir plazos.
- **No reabras fases cerradas** sin evidencia de defecto.

## Auditoría externa

- **Un ZIP por intervención** en `/tmp`, con los archivos completos pertinentes en sus rutas
  originales.
- **Manifiesto** con HEAD, rama, estado Git inicial y final, fecha, inventario y **SHA-256**.
- Incluye **diffs y registros pertinentes**, sin duplicar evidencias innecesariamente.
- **Verifica integridad, hashes y correspondencia con los archivos finales.**
- **Comunica ruta, tamaño y SHA-256 del ZIP.**
- **Sin credenciales, datos personales ni artefactos innecesarios.**
- **La recopilación no autoriza cambios ni el cierre de fases.**

## Temporales y evidencias

- Los temporales de diagnóstico, auditoría y validación van **bajo `/tmp`**, preferentemente
  creados con `mktemp`.
- **No se acumulan** copias de código, experimentos, registros ni ZIP de auditoría en
  `/workspace` ni en la raíz del repositorio.
- Los temporales propios de una intervención se limpian **selectivamente** cuando el
  propietario confirme la **recepción y verificación** de sus evidencias.
- **Respaldos, evidencias históricas y archivos ajenos no se eliminan** sin autorización
  expresa.
- **Sin limpiezas globales ni destructivas**, y **sin `sudo`** ni cambios de permisos para
  resolver problemas ordinarios de validación.
