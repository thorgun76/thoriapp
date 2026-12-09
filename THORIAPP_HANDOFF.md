# Traspaso de Thoriapp — sesión nueva

Documento de traspaso para una sesión nueva de PI (`/new`). **No sustituye** a los `AGENTS.md`
ni a `STATUS.md`: dice dónde mirar y qué no romper. Si algo discrepa, manda el código y, para
el estado histórico, `STATUS.md`.

- **Repositorio:** `/workspace/tauri-app` (Rust + React + TypeScript + Tauri 2).
- **HEAD al redactar:** `f58fb71` + el commit de cierre de 6.5.D.2 pendiente de hacer por el
  propietario.
- **Última fase cerrada:** **6.5.D.2** (2026-12-09).
- **Siguiente fase:** **6.5.D.3**, que **empieza con diagnóstico y no implementa nada todavía**.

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

- **6.5.A**, **6.5.B**, **6.5.C**, **6.5.D.1**, **6.5.D.2**.

Fases anteriores (1–5, 6.1–6.4.D) están documentadas en `STATUS.md` con su estado propio.

**Pendientes, en este orden:**

| Fase | Contenido |
|---|---|
| **6.5.D.3** | Convertir el modal de «Pruebas del juego» en una vista completa integrada. |
| **6.5.E.0** | Correcciones de cobertura de escáneres (**F19.1–F19.7**). Obligatoria antes de 6.5.E. |
| 6.5.E | Juegos no instalados y acceso a datos conservados. |
| 6.5.F | Limpieza UX/UI. |
| 6.5.G | Validación integral. |

## 5. 6.5.D.3 — punto de partida

**Principio fundamental: cambiar la presentación, no reconstruir la lógica.** Hoy «Pruebas del
juego» es una ventana modal; el objetivo es una vista integrada en la aplicación.

**Debe conservarse, sin reinterpretar:**

- Historial y ranking de grabaciones.
- Pestaña **Comparaciones guardadas** y sus **contadores**.
- Selección **individual (1+1)** y **por grupos (1+n)**.
- Evaluaciones (las de Rust, sin recalcular en TS).
- **Guardado individual** de comparaciones.
- Detalle de participantes y restauración de scroll y foco.
- Identidad y pertenencia resueltas por Rust.
- **Protecciones de navegación durante el guardado.**
- Sincronización con Dashboard por el evento existente.
- Borrados y confirmaciones existentes.

**Criterio de UX del propietario: menos es más.** Reducir ruido visual.

**La sesión nueva empieza con un diagnóstico de D.3. No implementar nada todavía.**

### Archivos y rutas reales relevantes

| Ruta | Papel |
|---|---|
| `src/components/PruebasJuego.tsx` | La superficie actual (modal). Guardado individual, pestañas, inventario, navegación protegida. |
| `src/components/PruebasJuego.test.tsx` | 85 pruebas: guardado, F25–F29, navegación, integración. |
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
| `src/App.tsx` | Marco; monta `PruebasJuego` como modal (~línea 2490) y decide vista. |
| `src/lib/api.ts` | Único puente IPC. |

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

### Deuda registrada en 6.5.E.0 — **conservar íntegra**

| Punto | Naturaleza |
|---|---|
| **F19.1** | Heroic y Lutris: instalaciones simultáneas. **Corrección obligatoria** antes de 6.5.E. |
| **F19.2** | Amazon y Sideload: no propagan todos los errores. **Corrección obligatoria.** |
| **F19.3** | Steam: confunde errores de acceso con ausencia; validación de VDF. **Corrección obligatoria.** |
| **F19.4** | Heronite: estados de ausencia/instalación. **Corrección obligatoria.** |
| **F19.5** | Seis advertencias del compilador (siete elementos sin usar). **Pendiente.** |
| **F19.6** | Posibles escaneos simultáneos o redundantes. **Diagnóstico pendiente; causa no confirmada.** |
| **F19.7** | Contador inconsistente de desinstalados de Heronite. **Sin confirmar.** |

No crear deuda nueva sin registrarla; no cerrar deuda sin evidencia.

## 9. Trabajo pendiente inmediato

1. **6.5.D.3 — diagnóstico** del paso de modal a vista integrada. Sin implementar.
2. **6.5.E.0** — correcciones F19.1–F19.7; las marcadas obligatorias son bloqueantes para
   6.5.E y para publicar.
3. Validación real con juegos no-Steam (pendiente de fases anteriores).
4. Trazabilidad de dependencias nuevas (F18-r9 lo detectó y no se automatizó).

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

1. Confirma `HEAD` y que el árbol está limpio tras el commit de cierre.
2. Lee `STATUS.md` **§6.5** (no el fichero completo) y `docs/planificacion-fases.md` para la
   frontera de D.3.
3. Usa `docs/CODE_MAP.md` antes de cualquier búsqueda amplia.
4. Presenta **diagnóstico y propuesta** de D.3 y **espera autorización**.
