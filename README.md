# 🎮 Thoriapp — Optimizador de juegos para Linux

Aplicación de escritorio (Tauri 2 + React/TypeScript + Rust) para preparar, registrar y
comparar configuraciones de ejecución de juegos en Linux.

> **Versión**: 1.2.0
> **Estado**: fase 8 en curso; 8.E.1, 8.E.2.A y B cerradas (`34d171b`); ficha de juego, hardware y compatibilidad (8.E.2.C) en producción `32633b1`, CI verde confirmada; cierre documental condicionado a su CI; siguiente 8.E.2.D. Véase [STATUS.md](STATUS.md). Primera distribución pública aún no certificada.
> El observador de ejecución es **experimental, opcional y activado por defecto si no existe una preferencia explícita. Puede desactivarse en Configuración; se conserva la elección guardada. Si falla la lectura inicial, permanece apagado**.
> **Soporte público actual: exclusivamente Steam.** Heroic, Lutris y Heronite quedan
> temporalmente deshabilitados (véase [Compatibilidad de lanzadores](#-compatibilidad-de-lanzadores)).
> Ver [Limitaciones conocidas](#-limitaciones-conocidas).

## 📦 Instalación

Descarga o clona el proyecto completo. Para preparar y compilar desde fuentes en Linux,
necesitas Bash, Node.js en la versión exacta de `.node-version`, npm, Rust/Cargo y las
dependencias de compilación de Tauri 2 (incluidos WebKitGTK 4.1 y herramientas nativas).
Consulta los [requisitos de Tauri](https://v2.tauri.app/start/prerequisites/) para tu distribución.
La preparación y ejecución de Thoriapp se realizan como usuario sin privilegios; instala
manualmente cualquier requisito del sistema fuera del instalador de Thoriapp.

Desde la raíz del proyecto (donde está `package.json`):

```bash
bash install.sh
npm run tauri dev
```

El script verifica Node.js y los recursos de Tauri, y ejecuta `npm ci --include=dev`.
Esto reconstruye `node_modules` según `package-lock.json`, incluso con `NODE_ENV=production`;
no regenera iconos ni instala un paquete del sistema. Si falta un requisito o falla npm,
consulta el diagnóstico y corrige la causa antes de repetir `bash install.sh`. No utilices
`npm install` para reparar una instalación ni borres los datos de usuario. Para problemas
de permisos de caché npm, utiliza una caché propia escribible, sin elevar privilegios.

Para compilar el paquete distribuible después de preparar las dependencias:

```bash
npm run tauri build
```

Los lockfiles fijan las dependencias, pero no garantizan binarios idénticos entre sistemas.

## ✨ Qué hace

### Motor de comandos en Rust

El comando de lanzamiento lo compone **Rust**, no el frontend: precedencia de envoltorios,
marcador `%command%`, validación de argumentos y revisión del motor. La interfaz muestra el
comando resultante junto a la procedencia de cada parte, para que siempre se sepa qué se va a
ejecutar y por qué.

**Conservación de argumentos desconocidos**: los argumentos que Thoriapp no interpreta se
conservan literalmente y en su orden. Nada se descarta de forma silenciosa al reconstruir el
comando.

### Perfiles y restauración

Perfiles por juego con guardado, aplicación y **restauración** al estado anterior. Se comprueba
la integridad antes de aplicar; un dato ilegible se trata como ausente, nunca como un valor
inventado.

### Benchmarks e instantáneas de configuración

- Importación de grabaciones de **MangoHud** (CSV y resumen) con ventana temporal.
- **Instantáneas de configuración**: al guardar una prueba se congela la configuración con la
  que se hizo, con la procedencia de cada dato. A partir de ahí la prueba es histórica:
  renombrar un perfil o cambiar Steam **no** la modifica.
- Historial y comparaciones **aislados por juego**: no se mezclan juegos distintos.
- `ejecucion_verificada` queda vacío a propósito: tener Proton configurado no demuestra que la
  prueba se hiciera con Proton.

### Observador de ejecución — experimental y opcional

Detecta qué juego está corriendo leyendo `/proc` y correlacionándolo con el catálogo de
lanzadores soportados. Desde 8.D, **se activa por defecto solo si no existe una preferencia explícita**. Puede desactivarse en Configuración y se conserva la elección guardada. Si falla la lectura inicial, permanece apagado y se comunica el error. Mientras está desactivado, el observador no sondea `/proc`. Si falla el guardado de un cambio, se conserva su estado efectivo durante la ejecución, se informa del fallo y no se garantiza que se recupere tras reiniciar.

- Identidad **observada** y **comercial** por separado. Sin evidencia suficiente el resultado
  es «identidad desconocida», no una suposición.
- Asociación de grabaciones a sesiones con niveles de confianza, y **asignación manual** con
  prioridad sobre cualquier inferencia.
- No es necesario para registrar, importar, guardar o comparar benchmarks manuales; al desactivarlo puede limitarse su asociación automática a sesiones.
- Configuración permite también elegir Automático (sistema), Español o English. El cambio es inmediato para los textos localizados; la traducción general por módulos permanece pendiente.

## 🎮 Compatibilidad de lanzadores

**Soporte público actual: exclusivamente Steam.** Heroic, Lutris y Heronite están
**temporalmente deshabilitados**: Thoriapp no los escanea ni los ofrece como biblioteca
activa. Sus integraciones, pruebas y datos históricos se conservan, y no se elimina ni migra
ningún dato guardado. La política reside en Rust y **no hay opción de usuario** para reactivar
un lanzador deshabilitado; la reincorporación será individual tras resolver sus incidencias y
completar su validación.

Histórico de validación **en el equipo real** (CachyOS), correspondiente a las integraciones
conservadas — no implica soporte público actual:

| Lanzador | Juego | Resultado |
|---|---|---|
| Steam | Deskrawl, Palworld | Detección individual correcta |
| Heroic | Tattoo Tycoon | Detección individual correcta |
| Heronite | Eslabong | Detección individual correcta |
| Lutris (nativo) | Starsector | Nombre comercial correcto, estable 120 s |
| Lutris (Wine) | Star Valor | Detección individual correcta |

- **Simultaneidad validada**: Steam + Steam (Palworld + Deskrawl) y Lutris + Steam
  (Starsector + Deskrawl).
- Cierre de los seis juegos correcto; reiniciar Thoriapp no deja sesiones fantasma.

## ⚠️ Limitaciones conocidas

- **Soporte público actual solo Steam**: Heroic, Lutris y Heronite están deshabilitados. La
detección del observador y los datos históricos de juegos externos se conservan; un juego de
una fuente deshabilitada **no** se marca como no instalado.
- **Eslabong (Heronite) + Tattoo Tycoon (Heroic) simultáneos**: la detección es **incompleta**
  en ambos órdenes de lanzamiento. La causa exacta no está demostrada y la incidencia queda
  aplazada hasta la futura reincorporación de lanzadores externos. Reabrirla exige una
  captura nueva del diagnóstico con el observador activo en ese escenario: los registros
  existentes no bastan.
- El observador es **experimental**. La fase 5.3 se cerró con esta limitación declarada.
- La detección depende del catálogo de lanzadores: un juego que no esté en él y no aporte
  evidencia propia se queda como identidad desconocida.
- Una sesión observada **no acredita** la configuración realmente ejecutada.

## 🚀 Uso básico

1. Abre la app y elige juego.
2. Revisa las recomendaciones (compatibilidad y optimización están separadas).
3. Guarda un perfil con el comando que quieras usar.
4. Lanza el juego y graba con MangoHud.
5. Importa la grabación, guarda la prueba y compárala con las anteriores.

## 📋 Estructura del proyecto

- `src-tauri/` — backend Rust: motor de comandos, perfiles, benchmarks, observador.
- `src/` — frontend React/TypeScript.
- `tests/fixtures/mangohud/` — grabaciones reales usadas como fixtures (sin datos personales).
- `docs/` — documentación de arquitectura, decisiones y planificación.

El detalle de módulos, símbolos y tests está en `docs/ARCHITECTURE.md`, `docs/CODE_MAP.md` y
`docs/IPC_MAP.md`.

## 🧪 Comprobar el proyecto

```bash
# Desde la raíz, tras preparar dependencias
bash tests/install.test.sh
npx tsc --noEmit
npx vitest run
npm run build
npm audit --omit=dev
npm audit --include=dev    # informativa en CI; revisar salida y RC

# Rust
cd src-tauri
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --locked --bins
cargo clippy --locked --bins -- -D warnings
cargo audit --file Cargo.lock
```

Ejecuta y revisa ambas auditorías npm por separado: la de producción es bloqueante en CI y la
que incluye desarrollo es informativa. Un resultado sin hallazgos en producción no acredita
la seguridad de las herramientas de compilación o pruebas. Consulta
[dependencias y avisos de seguridad](src-tauri/SEGURIDAD-DEPENDENCIAS.md) para interpretar
los resultados y conocer las deudas pendientes. Las pruebas ignoradas históricas y las
limitaciones de validación se registran en `STATUS.md`.

## 📚 Documentación

- `STATUS.md` — estado por fase, decisiones y correcciones con su evidencia.
- `docs/ARCHITECTURE.md` — capas, flujos de datos y contratos persistidos.
- `docs/CODE_MAP.md` — dónde está cada funcionalidad: símbolos, IPC y tests.
- `docs/IPC_MAP.md` — índice completo de comandos IPC y su método en `api.ts`.
- `docs/sesiones-de-ejecucion.md` — contrato del observador y qué está garantizado.
- `docs/validacion-real.md` — protocolo de comprobación con juegos reales en el equipo.
- `docs/planificacion-fases.md` — frontera entre fases.
- `CHANGELOG.md` — cambios acumulados desde `v1.1.0`.

## 🗺️ Roadmap

Consulta [la planificación de fases](docs/planificacion-fases.md) y [el estado técnico](STATUS.md)
para conocer el avance y las limitaciones vigentes.

## 📄 Licencia

Licencia [MIT](LICENSE). Las dependencias y demás materiales de terceros conservan sus licencias respectivas.
