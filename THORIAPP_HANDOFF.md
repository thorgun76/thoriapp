# Traspaso de Thoriapp — sesión nueva

Documento de traspaso para una sesión nueva de PI (`/new`). **No sustituye** a los `AGENTS.md`
ni a `STATUS.md`: dice dónde mirar y qué no romper. Si algo discrepa, manda el código y, para
el estado histórico, `STATUS.md`.

- **Repositorio:** `/workspace/tauri-app` (Rust + React + TypeScript + Tauri 2).
- **Commit de implementación de 6.5.D.3:** **`19b4f8d`**, publicado en `main` y validado con
  **CI remoto verde**. **No es el HEAD permanente del repositorio**: habrá un **commit
  documental posterior** (este mismo traspaso) cuyo hash **no se conoce todavía y no debe
  inventarse**. Comprueba `git log` para situarte.
- **Última fase cerrada:** **6.5.D.3** (2026-12-10). Antes, **6.5.D.2** (2026-12-09).
- **6.5.D.3: CERRADA** — implementación + auditoría externa + validación integral en Docker,
  **commit `19b4f8d`**, push a `origin/main` y **CI remoto de GitHub Actions verde** (confirmado
  por el propietario; **no hay más evidencia de CI en este documento**).
- **Push desde el Linux anfitrión.** Hechos: el push **desde el contenedor solicitó
  autenticación** y no pudo completarse; el push **desde el Linux anfitrión funcionó**. Política:
  el **propietario publica desde el Linux anfitrión** y **no se introducen credenciales de Git
  en el entorno de implementación**. El contenedor **prepara y entrega**; no publica.
- **Siguiente fase:** **6.5.E.0** — correcciones de cobertura de escáneres **F19.1–F19.7**.
  **Obligatoria antes de 6.5.E.** **Comienza exclusivamente con diagnóstico y diseño: no hay
  autorización de implementación.**

## 1. Reglas de trabajo

Rigen los `AGENTS.md` ya cargados por PI:

| Fichero | Qué fija |
|---|---|
| `/home/node/.pi/agent/AGENTS.md` | Reglas generales: shell, diagnósticos, temporales, Git, límites. |
| `/workspace/AGENTS.md` | Entorno del contenedor: usuario, rutas, `NODE_ENV`, límites de validación. |
| `/workspace/tauri-app/AGENTS.md` | Arquitectura, reglas funcionales, documentación, validaciones, metodología. |

Lo esencial, sin repetirlo entero:

- **Rust es la fuente de verdad** de la lógica de negocio. React muestra y pide.
- **No dupliques reglas** entre frontend y backend.
- **Metodología:** antes de una fase, propuesta de alcance/diseño/riesgos/criterios y **espera
  autorización**. Al cerrar: validación completa, limitaciones documentadas, estado
  actualizado. **No avances a la fase siguiente.**
- **Git:** el propietario hace commits y push. Puedes consultar y **preparar con `git add`**
  cuando se autorice; **nunca** commit, push ni cambios de versión.
- **Contenedor ≠ equipo del usuario.** Las pruebas en Docker validan lógica y contratos, **no**
  la detección real de juegos.

## 2. Arquitectura en una página

- **Backend (`src-tauri/src/`)** — dominio y persistencia. Comandos Tauri expuestos a React.
- **Frontend (`src/`)** — `App.tsx` compone el marco y las vistas; `components/`, `hooks/` y
  `lib/`. `lib/api.ts` es el **único** puente con el backend (`invoke`).
- **Contratos persistidos** (disco, en el directorio de datos): `profiles.json`,
  `benchmarks.json`, `saved_comparisons.json`, `sessions.json`. Los formatos son contratos:
  no se cambian sin decisión de producto y migración.
- **Sin canales laterales:** la UI no lee ficheros ni `/proc`; pide por IPC.

Mapas de navegación, en este orden de utilidad:

1. `docs/CODE_MAP.md` — dónde está cada funcionalidad (símbolos, IPC, tests).
2. `docs/ARCHITECTURE.md` — capas y flujos; tabla de fuentes de verdad por dominio.
3. `docs/IPC_MAP.md` — índice comando IPC → método de `api.ts`.

## 3. Fuentes de verdad por dominio

Extraído de `docs/ARCHITECTURE.md` §fuentes de verdad. **React nunca decide esto.**

| Dominio | Autoridad |
|---|---|
| Comando de lanzamiento | `launch_command.rs` |
| Ajustes y su efecto | `catalogo_lanzadores.rs`, `engine.rs`, `rules.rs` |
| Perfiles guardados | `profiles.rs` + `profiles.json` |
| Identidad de perfil y de juego | `profiles.rs` (`IdentidadDeJuego`) |
| Métricas de una grabación | `benchmarks.rs` (`analyze_mangohud_log`) |
| Identidad de juego (comparaciones) | `coinciden_por_identidad` (`benchmarks.rs`) |
| **Evaluación de una comparación** | **`evaluacion.rs`** → `saved_comparisons.json` |
| Estadística de grupos | `stats.rs` (no se persiste) |
| Comparabilidad de un grupo | `contextualizar_grupo` + `comparabilidad_global` |
| Pertenencia de datos a un juego | `presentacionDeJuego` (Rust resuelve y el frontend obedece) |
| Sesiones | `sessions.rs`, `sessions_service.rs` |

Del frontend, y **solo** presentación: `presentacionEvaluacion.ts` (cómo se muestra una
evaluación) y `operacionDeSeleccion` en `useComparacionUnificada.ts` (qué operación pedir según
la cardinalidad 1+1 / 1+n).

## 4. Estado de las fases

**Cerradas — no reabrir sin evidencia de una regresión funcional:**

- **6.5.A**, **6.5.B**, **6.5.C**, **6.5.D.1**, **6.5.D.2**, **6.5.D.3**.

**6.5.D.3 quedó cerrada oficialmente** el **2026-12-10**: subvista integrada de «Pruebas del
juego», commit **`19b4f8d`**, push desde el Linux anfitrión y **CI remoto verde**. **No
reabrirla** sin evidencia de una regresión funcional.

Fases anteriores (1–5, 6.1–6.4.D) están documentadas en `STATUS.md` con su estado propio.

**Pendientes, en este orden:**

| Fase | Contenido |
|---|---|
| **6.5.E.0** | Correcciones de cobertura de escáneres (**F19.1–F19.7**). **Obligatoria antes de 6.5.E.** **Comienza exclusivamente con diagnóstico y diseño, sin autorización de implementación.** |
| 6.5.E | Juegos no instalados y acceso a datos conservados. |
| 6.5.F | Limpieza UX/UI. |
| 6.5.G | Validación integral. |

## 5. 6.5.D.3 — de modal a subvista integrada (**CERRADA**)

**Estado: cerrada oficialmente el 2026-12-10.** Implementada, auditada externamente y validada.
**Commit de implementación `19b4f8d`**, publicado en `main` y **CI remoto de GitHub Actions
verde**, confirmado por el propietario. **No reabrirla ni reinterpretarla.**

**Principio que se respetó: cambiar la presentación, no reconstruir la lógica.** «Pruebas del
juego» dejó de ser una ventana modal y es una **subvista integrada en el área principal**. Se
conservan la **ficha del juego, el sidebar y la barra superior**, y la estructura visual y
funcional previa. La vista sustituye a la ficha sin desmontarla; el marco sigue en pie.

**Conservado sin reinterpretar:**

- Historial y ranking de grabaciones.
- Pestaña **Comparaciones guardadas** y sus **contadores**.
- Selección **individual (1+1)** y **por grupos (1+n)**.
- Evaluaciones (las de Rust, sin recalcular en TS).
- **Guardado individual** de comparaciones.
- Detalle de participantes y restauración de scroll y foco.
- Identidad y pertenencia resueltas por Rust.
- **Protección centralizada de la navegación** durante operaciones pendientes.
- Sincronización con Dashboard por el evento existente.
- Borrados y confirmaciones existentes.

**No se modificaron los contratos IPC públicos ni los formatos persistidos.**

**Criterio de UX del propietario: menos es más.**

### Saneamiento CL-01 a CL-09

Nueve correcciones locales: campo `fuentes` retirado de `ConsultaDeBiblioteca` (CL-01),
`es_fallo` a `#[cfg(test)]` (CL-02), `combinar` marcado para pruebas **sin conectar a
producción** (CL-03), visibilidad de auxiliares de lanzadores ajustada (CL-04, CL-05),
`steam_roots()` eliminada (CL-06), `ids.contains(&esperada)` (CL-07),
`resolver_con_datos_cargados` de 8 a 6 argumentos (CL-08) y excepción documentada sobre
`fuentes_consultadas` (CL-09). **Deuda de Clippy reducida de 8 errores a 0.**

### F18-r5 — alcance real

Acredita **solo** que la identidad estructurada del juego llega a la capa de API al abrir la
subvista, con el contrato `{ appid: 730, nombre: 'Juego A', clave: 'steam:730' }` comprobado en
**todas** las peticiones observadas. El montaje se acredita por el `tablist` exclusivo
(`aria-label="Contenido de las pruebas del juego"`).

**F18-r5 acredita la propagación de la identidad estructurada durante la apertura de la
subvista.** `PruebasJuego.test.tsx` aporta cobertura funcional de contadores, guardado y
actualización del inventario. **Estas pruebas no garantizan todos los órdenes asíncronos
posibles ni la ausencia absoluta de bucles.**

### Validación

Validación visual aprobada por el propietario. **Manual B: 7/8.** **Manual C: 8/8.** **Total
15/16, cero fallos.** **B3 pendiente** (scroll de la ficha), no bloqueante y **no aprobada**.
**F18-r5 ×10** correctas. **`App.test.tsx` 39/39.** **Vitest 2130/2130 en 97 archivos.** **Rust
1930 correctas, 33 ignoradas, 0 fallos** con 2, 4 y paralelismo predeterminado. **TypeScript
correcto. Build correcto. Clippy 0. `git diff --check` limpio. `cargo audit` 0 con 7 avisos
permitidos.** **Validación integral en Docker aprobada.** **GitHub Actions: verde** en el
commit de implementación `19b4f8d`, según confirmación del propietario.

**`npm ci` falla** por el caché global `/home/node/.npm/_cacache`. Se resuelve con **caché
alternativa bajo `/tmp`**; **nunca** con `sudo` ni cambiando permisos globales.

### Archivos y rutas reales relevantes

| Ruta | Papel |
|---|---|
| `src/components/PruebasJuego.tsx` | **La subvista integrada.** Guardado individual, pestañas, inventario, navegación protegida. |
| `src/components/PruebasJuego.test.tsx` | 85 pruebas: guardado, F25–F29, navegación, integración. **Cobertura funcional de contadores, guardado y actualización del inventario; no de todos los órdenes asíncronos.** |
| `src/App.tsx` | Marco; monta la subvista en el área principal y decide qué se pinta. |
| `src/hooks/useComparison.ts` | Persistencia de una pareja: evaluación, `save`, `isSaved`, evidencia F27. |
| `src/hooks/useComparacionUnificada.ts` | Coordinador único; elige operación por cardinalidad. |
| `src/hooks/useSeleccionDeGrupos.ts` | Selección y **acreditación** (`puedeComparar`) para 1+n. |
| `src/components/SelectorDeGrupos.tsx` | Selector compartido (Pruebas y Benchmarks). |
| `src/components/ListaDeComparaciones.tsx` | Lista de comparaciones guardadas. |
| `src/components/SavedComparisonDetail.tsx` | Detalle de una comparación guardada con su evaluación. |
| `src/components/RankingCard.tsx` | Historial/ranking y borrados. |
| `src/components/DetalleGrabacion.tsx` | Detalle de una grabación. |
| `src/components/DashboardView.tsx` | «Comparaciones»: lista global. |
| `src/components/BenchmarksView.tsx` | Vista de Benchmarks; usa `useComparison` en variante propia. |
| `src/hooks/useSavedComparisons.ts` | Colección guardada y evento entre pantallas. |
| `src/lib/api.ts` | Único puente IPC. |
| `src-tauri/src/cobertura.rs` | Contrato de cobertura de fuentes; alberga las **tres excepciones `dead_code`**. |

## 6. Contratos e invariantes que **deben** conservarse

- **Comando de lanzamiento:** importación y restauración **no destructivas**; se preservan
  argumentos desconocidos, su orden, las comillas y los wrappers.
- **Steam:** **no se modifica automáticamente**. `localconfig.vdf` se lee, **nunca** se escribe.
- **Perfiles y benchmarks:** son independientes. Los **snapshots históricos son inmutables**:
  no se reconstruyen con el estado actual.
- **Datos:** distinguir **declarado**, **inferido** y **observado**. Una inferencia no es un
  hecho verificado. **No inventar métricas ni convertir un dato ausente en cero.**
- **Más FPS no es siempre mejor.**
- **Observador de sesiones:** experimental, opcional, **apagado por defecto**; apagado, no lee
  `/proc`. Los benchmarks no dependen de él. Se agrupa por **instancia**, no por nombre.
- **Pertenencia de datos a un juego:** la resuelve **Rust**; el frontend **cruza por
  identificador**, nunca por nombre de juego. Sin ids inventados ni inserciones optimistas.
- **Evaluaciones:** las calcula y persiste Rust de forma **atómica** con la comparación. El
  frontend **no reinterpreta** ni recalcula.
- **Duplicados:** `save_comparison_evaluada` rechaza el mismo par; la UI no debe ofrecer
  guardar algo que consta guardado.
- **Incertidumbre de transporte ≠ error tipado.** Un fallo de IPC no permite afirmar que no se
  guardó; un `ErrorDeEvaluacion` sí.
- **Formato persistido:** cualquier cambio exige versión, migración y preservación de campos
  desconocidos.

## 7. Decisiones de UX aprobadas (6.5.D.2)

- El gesto de guardar vive **dentro del resultado** de la comparación individual.
- Tras guardar, **se permanece en el resultado**: no hay salto automático de pestaña.
- Se muestra «Guardada en Comparaciones» y se impide repetir sin motivo.
- Contador de la pestaña y Dashboard se actualizan **sin recarga manual**.
- **Generales:** nada de botones «Ver» extra, ni modales adicionales, ni mensajes redundantes.
- Las **comparaciones de grupos no se guardan** (no se amplió el tipo persistible).
- Durante un guardado pendiente se bloquea la navegación que lo invalidaría; se restaura al
  terminar. **No se añaden diálogos de confirmación nuevos.**

## 8. Limitaciones conocidas

### Aceptada de F27 (no reabrir)

Si una **escritura confirmada** nunca llega a observarse en una lectura satisfactoria, el hook
**conserva la evidencia** para evitar duplicados. Un **borrado legítimo anterior** a esa
observación puede dejar **temporalmente bloqueado** el guardado del mismo par **en esa
instancia del hook**. Aceptada por el auditor. **No bloqueante.**

### Vigente de fases anteriores

- **Eslabong (Heronite) + Tattoo Tycoon (Heroic) simultáneos:** detección incompleta en ambos
  órdenes. Causa **no demostrada**; incidencia **aplazada**, no bloquea la siguiente fase. **No
  se declara resuelta** ni se reabre sin una captura nueva del diagnóstico.
- **Simultaneidad Heroic + Heronite** (5.3): limitación de la fase de sesiones.
- **Metodología estadística (C–F):** validación empírica **aplazada por decisión expresa**. No
  bloquea el cierre, **no acredita** validez con juegos reales, y debe resolverse **antes de la
  distribución pública (fase 10)**.
- **Validación real:** las pruebas del contenedor no demuestran detección de juegos en el equipo.
- **B3 — Restauración del scroll de la ficha: pendiente de validación manual.** No se pudo
  comprobar satisfactoriamente el escenario de desplazamiento de la ficha. **No existe un fallo
  de restauración demostrado.** **Limitación no bloqueante.** **No declararla resuelta.**

### Deuda UX/UI para 6.5.F (**no bloqueante, no implementada**)

| Ref. | Contenido |
|---|---|
| **UX-01** | Diálogos con **tres acciones** («Cambiar de juego»): revisar **alineación, alturas y espaciado** de los botones. **Sin cambiar comportamiento.** |
| **UX-02** | Hoy hay **dos botones «Volver»** con destinos distintos. Propuesta: **«Volver a la ficha»** y **«Volver al historial»**. Revisar comparaciones y participantes. |
| **UX-03** | **Accesibilidad de la navegación de retorno** en detalles largos de comparaciones. Se planteó una navegación compacta persistente; **el diseño definitivo no está aprobado**. |

### Deuda de dependencias (**antes de la distribución pública**)

| Ref. | Contenido |
|---|---|
| **DEP-01** | **Dependencias npm de desarrollo:** **seis vulnerabilidades** (3 críticas, 1 alta, 2 moderadas). **NO resuelta.** |
| **DEP-02** | `glib` 0.18.5, `unsound`, `RUSTSEC-2024-0429`. |
| **DEP-03** | `chrono` y `proc-macro-error`, sin mantenimiento. |
| **DEP-04** | Versiones **retiradas** de `pin-project-lite`, `serde`, `serde_core`, `serde_derive`. |

**DEP-01 tiene una discrepancia sin explicar:** en la validación de D.3.10,
`02-npm-ci-cache-alt.log` informa de las **seis** vulnerabilidades y `07-npm-audit-completo.log`,
posterior, informa de **cero**. **No hubo cambios de lockfile.** No declararla resuelta ni
"arreglada" sin determinar la causa. **No ejecutar `npm audit fix`.**

### Deuda registrada en 6.5.E.0 — **conservar íntegra**

| Punto | Naturaleza |
|---|---|
| **F19.1** | Heroic y Lutris: instalaciones simultáneas. **Corrección obligatoria** antes de 6.5.E. |
| **F19.2** | Amazon y Sideload: no propagan todos los errores. **Corrección obligatoria.** |
| **F19.3** | Steam: confunde errores de acceso con ausencia; validación de VDF. **Corrección obligatoria.** |
| **F19.4** | Heronite: estados de ausencia/instalación. **Corrección obligatoria.** |
| **F19.5** | Seis advertencias del compilador (siete elementos sin usar). **Parcialmente saneada en D.3; NO cerrada.** De 8 errores de Clippy a 0, pero quedan **tres excepciones `dead_code` temporales** (véase abajo). |
| **F19.6** | Posibles escaneos simultáneos o redundantes. **Diagnóstico pendiente; causa no confirmada.** |
| **F19.7** | Contador inconsistente de desinstalados de Heronite. **Sin confirmar.** |

#### F19.5 — las tres excepciones `dead_code` (**temporales**)

En `src-tauri/src/cobertura.rs`:

| Símbolo | Atributo | Retirada |
|---|---|---|
| `EstadoDeFuente::etiqueta` (`:59`) | `#[allow(dead_code)]` | Revisar en **E.0** si llega a usarse. |
| `ResultadoDeEscaneo::combinar` (`:137`) | `#[cfg_attr(not(test), allow(dead_code))]` | **F19.1**, con integración productiva. |
| `ResultadoDeEscaneo::fuentes_consultadas` (`:81`) | `#[cfg_attr(not(test), allow(dead_code))]` | **F19.1**, con integración productiva. |

**`combinar` sigue sin conectar a producción**: es la pieza que combina la cobertura de varias
fuentes. **No cerrar F19.5 suprimiendo estas excepciones** si con ello se destruyen contratos
necesarios: el cierre real exige **conectarla**, no silenciarla.

#### Limitaciones que **no** son F19.1

La **detección simultánea Heroic/Heronite** (Eslabong + Tattoo Tycoon) sigue **aplazada, sin
causa demostrada y sin resolver**. **No confundirla con F19.1** (instalaciones simultáneas de
Heroic y Lutris) ni darla por corregida al tocar cobertura.

No crear deuda nueva sin registrarla; no cerrar deuda sin evidencia.

## 9. Trabajo pendiente inmediato

1. **6.5.E.0 — diagnóstico y diseño**, sin implementar. **Obligatoria antes de 6.5.E** y
   bloqueante para publicar en lo que corresponda a **F19.1–F19.7**. Incluye **conectar
   `combinar` a producción** y revisar/retirar las tres excepciones de **F19.5**.
   **No hay autorización de implementación.**
2. **Aprobación del propietario** del diagnóstico y del diseño de 6.5.E.0 antes de tocar código.
3. **Deuda de dependencias** (DEP-01…DEP-04) antes de la distribución pública, incluida la
   **discrepancia sin explicar de DEP-01**.
4. **Deuda UX/UI** (UX-01…UX-03) en 6.5.F; **B3** (scroll de la ficha) pendiente y no aprobada.
5. Validación real con juegos no-Steam (pendiente de fases anteriores).
6. Trazabilidad de dependencias nuevas (F18-r9 lo detectó y no se automatizó).

## 10. Procedimiento de validación

Referencia: `.github/workflows/verify.yml`. Si cambia un comando allí, cámbialo también en
`AGENTS.md`.

```bash
# Raíz del proyecto (donde está package.json)
npm ci --include=dev        # NODE_ENV=production omite devDependencies
npx tsc --noEmit
npx vitest run
npm run build               # genera dist/, que Rust necesita para compilar
npm audit --omit=dev
git diff --check
```

```bash
# Desde src-tauri/ (donde está Cargo.toml)
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --locked --bins
cargo clippy --locked --bins -- -D warnings
cargo audit --file Cargo.lock
```

- Durante el desarrollo: **pruebas focalizadas**. Al cerrar fase: **suite completa**.
- `dist/` debe existir de verdad: `tauri-build` entra en pánico sin él. No se versiona.
- **Tres planos que no se sustituyen:** pruebas con fixtures (rápidas, no demuestran nada del
  equipo), diagnósticos estáticos (informan, no demuestran) y **validación real** (la única que
  prueba la detección con juegos reales).
- **Un fixture en verde no es «validado en el equipo».**
- `lens_diagnostics` necesita **rutas absolutas**; `inconclusive` **no** es limpio.

## 11. Para empezar

1. Confirma `HEAD` y el estado del árbol con `git log`/`git status`. El commit de
   implementación de D.3 es **`19b4f8d`**; puede haber **commits documentales posteriores**.
2. Lee `STATUS.md` **§6.5** (no el fichero completo) y `docs/planificacion-fases.md` para la
   **frontera de 6.5.E.0**.
3. Usa `docs/CODE_MAP.md` antes de cualquier búsqueda amplia.
4. Presenta **diagnóstico y propuesta de 6.5.E.0 — F19.1–F19.7** y **espera autorización**
   antes de implementar nada.
