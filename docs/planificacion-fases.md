# Planificación de fases — requisitos registrados

### 8.E.2.C — Ficha de juego, hardware y compatibilidad (2027-01-02)

**Estado vigente:** 8.0–8.D, 8.E.1, 8.E.2.A y 8.E.2.B oficialmente cerradas (B: `34d171b`, CI verde confirmada por el propietario). 8.E.2.C acreditada técnica y funcionalmente; producción `32633b1`, CI verde confirmada por el propietario el 2027-01-02. Cierre oficial de C condicionado a integración exacta, auditoría, publicación y CI documental verde. 8.E permanece abierta; siguiente módulo D: perfiles, una vez acreditado el cierre de C.

- Base `34d171b83311f3d197ab5f51cce42a6788cad77b`; C.2 + R1: 26 rutas bajo src/, +1047/−193; 219 → 344 claves por idioma, 48 pruebas frontend adicionales. Localización de hardware, requisitos, compatibilidad, ProtonDB, anti-cheat, Proton Pulse, vinculación AppID, avisos propios y formatos de presentación. Requisitos recomendados desplegables, informativos, sin evaluación adicional; ejecución desconocida no equivale a Proton requerido. Se preservan veredictos Rust, RAM opcional (SEG-06), marcadores de bloqueo, nombres, AppID, comandos y datos externos originales. No se traducen heurísticamente mensajes libres del backend ni se modifica el dominio.
- C.1: 320 fuentes de 331 rutas, 11 imágenes excluidas; manifiesto 327/327. El ejecutor comunicó eliminación accidental de las 11 imágenes por cwd incorrecto y restauración no autorizada mediante git restore; huellas iniciales/finales declaradas idénticas. Auditoría independiente de 320/320 fuentes favorable; los bytes excluidos no estaban disponibles para contraste independiente. Incidente operativo, no defecto de Thoriapp. Prohibir eliminación para exclusiones, lectura/escritura simultánea y limitar operaciones mecánicas a 120 s, no suites/build.
- C.3: integración exacta, TypeScript y build RC=0; Vitest inicial 2640/2641. R1 corrige dos consultas de nombre accesible en App.test.tsx (+2/−2), sin retirar aserciones ni alterar producción; focalizada 1/1 y suite integral 2641/2641 en 111 archivos (126,36 s), RC=0. Auditoría independiente favorable de los parches, fuentes y logs. No se requiere R2. TypeScript/build conservados de C.3, no reejecutados tras R1.
- Validación acumulada: 2641 frontend, 2296 Rust y 23 Bash dinámicas = 4960 distintas, más un control estático; 36 ignoradas históricas Rust. Rust (2/4/default), Clippy, Bash y auditorías conservados de 8.D por invariancia, no nuevas ejecuciones locales. CI de producción confirmada por el propietario, sin logs nuevos de CI. VR-8E-C 15/15 comunicadas por el propietario, con dudas de comprobación aclaradas mediante tres capturas de 7 Days to Die; requisitos recomendados desplegados sin veredicto, hardware en inglés, compatibilidad, anti-cheat y Proton Pulse observados. No se acredita reproducción real de hardware desconocido, fallos IPC ni nueva compilación de producción real.
- Reserva: el resumen positivo de requisitos mínimos coexiste con CPU/GPU de comparación manual en la captura; no demuestra regresión de C ni certifica evaluación completa del hardware. Conservar como limitación observada para evaluación en el alcance pertinente, sin cambiar criterios Rust ni reabrir SEG-06. Textos originales de Steam/Rust y catálogo, perfiles, comandos y optimización aún pueden aparecer en español; no son por sí mismos defectos de C. No se certifica preparación pública.
- Continuidad: D perfiles; E optimización/comandos; F acciones de pruebas/utilidades; 8.F–8.J reservadas. Un parche integral por módulo, recopilación solo si necesaria, integración exacta, suite integral y validación real agrupada; subdividir solo por riesgo objetivo. Rust, IPC, persistencia, permisos, dependencias, versiones, mínimo privilegio y Steam exclusivo invariantes. MF-002 parcial y privacidad aplazada; MF-001 integrada en MF-004; MF-003/004 no autorizadas. DEP-01–04, INC-03 residual, F19.1/F19.6 y validación empírica C–F conservan su estado.
- Evidencias SHA-256: `8.E.2.C.1-recopilacion-ficha.zip` `4b3b4b1c3f7d32e8c29b9252b81c4c89659e343ba54b0dc2fc079d77cee6ec66`; `8.E.2.C.2-parche-ficha.zip` `07fca6e34a765479d98b3f0a858dac70dc31c63ff1d08024eb75f2239b992cb8`; `8.E.2.C.3-integracion-ficha.zip` `7c993bd9896444814dd608fe1c0e8305299639b329ebd679f07cb9a01de37242`; `8.E.2.C.3.R1-integracion.zip` `57d6d3d47b6fe3a47ad30f4a65197c65c955c4158ea211e1fabe6a60784282a2`; `8.E.2.C.3.R1-parche.zip` `2c083171c009cdbf96be35d13764d464f93855bd48282beaeca37fb76bdc968b`; 423/423 huellas internas de cinco paquetes auditadas.

### 8.E.2.B — Biblioteca instalada e histórica (2026-12-30)

**Registro histórico:** B oficialmente cerrada mediante `34d171b`, CI verde confirmada por el propietario; producción `0fe3b36`. La cabecera de C prevalece.

- Base `4836862ab166d1fefe4fb190da3bb8a4cad21f82`; B.2 y R1: 23 rutas modificadas y tres nuevas, +688/−213 previstos y contrastados con el estado previo al commit; hash completo, padre y contenido del commit de producción pendientes de contraste en la integración documental. 122 → 219 claves por idioma. LibraryView, tarjetas instaladas e históricas, useLibrary, avisos de App, recuentos, pluralización, estados vacíos y de carga, cobertura, accesibilidad y controles contextuales de PruebasHistoricas/DashboardView. Avisos semánticos traducidos al presentar; «Juegos no detectados» no acredita desinstalación. Se mantienen nombres, AppID, búsqueda, ordenación, identidad, carátulas, coordinación de biblioteca y autoridad de Rust. Contenido interno de benchmarks/comparaciones reservado a sus fases.
- B.1: 317 fuentes de 328 rutas, 11 imágenes excluidas; manifiesto 324/324. Incidente del ejecutor: lectura y escritura del mismo EXCLUIDOS.txt, crecimiento temporal de 276 GiB según informe; archivo eliminado tras comprobar ausencia de procesos, espacio recuperado y 328/328 huellas iniciales/finales correctas según ejecutor. No es un defecto de Thoriapp. Prohibir lectura/escritura simultánea y limitar operaciones mecánicas susceptibles de bloqueo a 120 s, no suites/build.
- B.3: integración exacta de 25 rutas, manifiesto 40/40, 331/331 huellas finales según ejecutor, TypeScript y build RC=0. Vitest inicial 2592/2593: prueba preexistente s52 de useBenchmarks dependiente del cambio de segundo; aislada 57/57. R1 modifica únicamente esa prueba, reutilizando una expectativa y copia independiente para el mock; no altera producción ni debilita aserciones. Suite final 2593/2593 en 111 archivos, 126,72 s; no se requiere R2. TypeScript/build conservados de B.3, no reejecutados tras R1.
- Evidencias: `8.E.2.B.1-recopilacion-biblioteca.zip` SHA-256 `bf6f4e2ac6005d08fe3694d46aae5fdb239485fbcfdd3c024b2082dd12d6ad6a`; `8.E.2.B.3-integracion-biblioteca.zip` SHA-256 `17fca667894243c81e0a2b183cb689ead68dec0afce79415639f03c6fb2cded7`; `8.E.2.B.3.R1-integracion.zip` SHA-256 `267266adfb5cf921862c250a9ceb74b5e48e5f066b95f6ad3bf9dc0541750402`, manifiesto 9/9. Auditorías independientes favorables registradas en la conversación.
- Validación acumulada: 2593 frontend, 2296 Rust, 23 Bash dinámicas = 4912 pruebas distintas, más un control estático; 36 ignoradas históricas Rust. Rust (2/4/default), Clippy, Bash y auditorías se conservan de 8.D por invariancia, no nuevas ejecuciones locales. CI productiva confirmada por el propietario, sin logs nuevos de CI. VR-8E-B 13/13 en CachyOS comunicadas por el propietario, sin observaciones. No se provocaron fallos IPC ni cobertura parcial para validación real; no se acredita nueva compilación de producción real ni preparación pública.
- Continuidad: un parche integral por módulo, recopilación solo si necesaria, integración exacta por DeepSeek, suite integral, validación real agrupada, sin aprobaciones intermedias innecesarias; subdividir solo por riesgo objetivo. C ficha/hardware/compatibilidad; D perfiles; E optimización/comandos; F acciones de pruebas/utilidades. 8.F–8.J reservadas. Sin cambios de Rust, IPC, dependencias, persistencia, permisos, versiones ni política Steam exclusiva. Mínimo privilegio obligatorio. MF-002 parcial y privacidad aplazada; MF-001 integrada en MF-004, MF-003/004 no autorizadas. DEP-01–04, INC-03 residual, F19.1/F19.6 y validación empírica C–F conservan su estado.

### 8.E.1 y 8.E.2.A — Auditoría, navegación y mensajes comunes (2026-12-30)

**Registro histórico (2026-12-30):** cierre de 8.E.1 y 8.E.2.A acreditado mediante `4836862`, CI verde confirmada por el propietario. La cabecera de C prevalece. 8.0–8.D cerradas; cierre documental de 8.D `1dd5cc3`, CI verde confirmada por el propietario. 8.E.1 auditoría y diseño completados técnicamente. 8.E.2.A consolidada en producción mediante `b48d34e`, CI verde confirmada por el propietario. En aquel momento B era la siguiente actuación; véase el registro vigente de B.

- 8.E.1: recopilación de 317 fuentes de 328 rutas rastreadas (11 imágenes binarias excluidas), auditoría e inventario modular de 109 archivos TS/TSX; 7462 registros AST candidatos, no equivalentes a traducciones ni clasificación semántica exhaustiva. Diseño incremental sin dependencias nuevas, recursos tipados locales y separación entre presentación y dominio. Completar revisión semántica por módulo.
- 8.E.2.A: Sidebar/Topbar, pestañas e índices contextuales, cabecera de ficha, barrera de errores, confirmaciones y avisos propios de App. 33 a 122 claves por idioma; mensajes diferidos con parámetros originales, acciones con identidad estable, temporizador de 3500 ms independiente del idioma y deduplicación. A.3.3 auditada sin cambios adicionales. R1 de A.1 corrige VIS-8E.01 (salto de eslogan inglés); R1 de A.2 corrige exclusivamente dos defectos de pruebas (perfil inicial y retorno de afterEach). No se requiere otro R1/R2 en el alcance acreditado.
- Base `1dd5cc387c8e6e10e9bceeb42ee25981f09a3049`; producción `b48d34e`, 22 rutas modificadas, +1012/−201; propietario confirma push, árbol limpio, CI verde y comprobación previa de 328 huellas. Evidencia final `8.E.2.A.3.2-integracion-avisos.zip`, SHA-256 `a6ce520ebae4a73874ee38354d9e43aecfbd8b0e9986c03aea6d8ed0bf2edf08`, manifiesto 57/57, 524 focalizadas incluidas en la suite completa, TypeScript y build RC=0. Auditorías independientes favorables de los incrementos y correcciones.
- Validación acumulada: 2580 frontend (110 archivos, cero fallidas), 2296 Rust y 23 Bash dinámicas = 4899 pruebas distintas; un control estático adicional. Rust (36 ignoradas históricas, 2/4/default), Clippy, Bash y auditorías se conservan de 8.D por invariancia, no son nuevas ejecuciones locales. CI confirmada por el propietario, sin logs de CI nuevos. VR en CachyOS: A.1 11/12 inicialmente, defecto visual corregido y confirmado por el propietario (sin desglose individual de R1); A.2 10/10; A.3.1 8/8 tras aclarar que el botón de carga pertenece a D y verificar el diálogo con captura; A.3.2 5/5. No se certifica una nueva compilación de producción real ni preparación pública.
- Continuidad: un parche integral por módulo funcional, una integración y suite integral por módulo, validación real agrupada; subdividir solo por riesgo objetivo. B biblioteca instalada e histórica (pluralización, cobertura, estados vacíos, terminología juegos no detectados); C ficha/hardware/compatibilidad; D perfiles; E optimización/comandos; F acciones de pruebas/utilidades. Mantener 8.F–8.J reservadas, Rust como autoridad, identificadores, comandos, rutas, datos originales y ordenación/búsqueda técnica intactos. Formatos regionales solo de presentación. No nuevas dependencias, migraciones, permisos ni versiones. MF-002 parcialmente implementada; privacidad aplazada; MF-001 integrada en MF-004, MF-003/004 no autorizadas. DEP-01–04, INC-03 residual, F19.1/F19.6 y validación empírica C–F pendientes según alcance anterior. Steam exclusivo y mínimo privilegio obligatorios.

### 8.D — Configuración y preferencia del observador (2026-12-29)

**Registro histórico:** 8.D oficialmente cerrada mediante `1dd5cc3`, CI verde confirmada por el propietario el 2026-12-29. Véase la cabecera de 8.E para el estado vigente.

- Alcance acreditado: acceso inferior a Configuración, navegación/guardas y foco, selector exclusivo auto/es/en, cambio inmediato y persistencia de idioma. Localización limitada a Configuración, acceso lateral e indicador. Gestión de datos y MangoHud permanecen en sus ubicaciones.
- MF-002 parcialmente implementada según ampliación autorizada: observador activo por defecto solo sin preferencia explícita, respeto de valores guardados, apagado ante error inicial de lectura, estado confirmado por Rust, solicitudes coordinadas y errores visibles con reintento. El fallo de guardado no revierte el estado efectivo durante la ejecución; no se afirma persistencia. Evaluación y comunicación de garantías de privacidad aplazadas. Steam exclusivo y lógica de detección conservados.
- R1 exclusivamente de pruebas; R2 resuelve VIS-8D.01/02 sin alterar la lógica del observador. Validación acumulada: 4884 pruebas distintas (2565 frontend, 2296 Rust, 23 Bash dinámicas), un control estático y 42/42 comprobaciones reales en CachyOS. CI productiva verde confirmada por el propietario; detalle, evidencias y reservas en STATUS.md y THORIAPP_HANDOFF.md.
- Se preservan DEP-01–04, INC-03 residual, F19.1/F19.6, validación empírica estadística C–F, mínimo privilegio y las demás deudas. No se certifica preparación pública. No se autorizan nuevas fases ni cambios de datos históricos.

- Traspaso a 8.E: una vez acreditada la CI documental, auditar el código actualizado y los textos candidatos por módulos, definir un orden y criterios de aceptación antes de implementar. Reutilizar la infraestructura local tipada existente; no duplicar lógica de dominio en React, no traducir identificadores, comandos ni datos originales, no migrar historia ni anticipar 8.F–8.J. No iniciar automáticamente la implementación. La presente cabecera prevalece sobre estados y planes históricos anteriores, en particular sobre el antiguo valor por defecto del observador y el alcance anterior de MF-002.

### 8.C — Infraestructura i18n y arranque (2026-12-29)

**Registro histórico:** 8.0 cerrada mediante `fc50386`; 8.A y 8.B oficialmente cerradas mediante `fe627b4`. 8.C acreditada mediante producción `ebd63d3` y oficialmente cerrada mediante `44e1b5f`, con CI verde de ambos commits confirmada por el propietario el 2026-12-29. El alcance y las limitaciones de 8.C se registran a continuación; el estado posterior de 8.D figura en la cabecera vigente.

- Implementación: 14 rutas (8 modificadas, 6 nuevas), +579/−20; `src/i18n/recursos.ts` define tres claves de arranque ES/EN y parámetros tipados; `idioma.ts` resuelve `auto`/`es`/`en`, prioriza las preferencias válidas de WebKit y usa inglés como respaldo. Clave exclusiva `thoriapp.language.preference`; estados de persistencia `saved`, `default`, `invalid`, `unavailable`. Fallos de almacenamiento no bloquean i18n ni se presentan como guardado confirmado. Una instancia por arranque, `ProveedorIdioma`/`useIdioma` con `useSyncExternalStore`, actualización reactiva y evento `languagechange`; atributo `lang` antes de React, mensajes de carga/error localizados, diagnóstico de consola conservado y noscript bilingüe. UX-06 intacta. En 8.C aún no había selector de idioma; la interfaz existente conservaba textos en español hasta su localización por módulos. Sin cambios de Rust, IPC, catálogo, datos históricos, observador, consultas Steam, versiones, dependencias, CSP ni permisos.
- Plan original de 8.D (histórico, sustituido por la ampliación y la implementación recogidas en la cabecera vigente): auditar navegación, guardas de cambios pendientes, foco y control actual del observador; integrar Configuración con engranaje al pie de la barra lateral, radios exclusivos Automático (sistema)/Español/English y reutilizar el Toggle corporativo trasladando solo el control; conservar indicador lateral y autoridad Rust, solicitudes no solapadas, errores visibles, observador opcional apagado por defecto. No trasladar Gestión de datos ni MangoHud. No anticipar 8.E ni otras fases. Mantener Steam exclusivo, mínimo privilegio, DEP-01–04, validación empírica C–F, INC-03 residual, F19.1/F19.6 y mejoras futuras en sus estados aprobados. MF-002 solo autorizada en la reubicación del control. La cabecera de 8.D recoge la política vigente.

### 8.A–8.B — Diagnóstico y diseño de internacionalización (2026-12-29)

**Registro histórico:** 8.0 oficialmente cerrada mediante `fc50386`, CI verde confirmada por el propietario. 8.A: diagnóstico favorable en el alcance examinado, con reservas; 8.B: diseño general aprobado expresamente por el propietario el 2026-12-29. 8.B.1 fue la consolidación exclusivamente documental, publicada mediante `fe627b4` con CI verde confirmada por el propietario. En aquel momento no se había implementado i18n; véase la cabecera de 8.D para el estado vigente.

- Base de auditoría `fc50386cc08e603639f445125437709d40eead21`, padre `1d88c16331f0e8c4715db9b252185ba1766dc6f1`. Paquete `8.A.1-recopilacion-i18n.zip`, SHA-256 `c2d3daedfbc5e80faa713cca6bd184fddad6a102444a9c56684a7fac5eef7dd2`: 318 rutas, 297 fuentes, 21 exclusiones (11 binarios, 10 documentos), 333 hashes internos. Auditoría de recopilación favorable con reservas: escritura temporal accidental comunicada y subsanada, comando original no conservado; búsqueda con retroreferencia sustituida por índices auxiliares; privacidad de fixtures no revisada exhaustivamente. Inventario auxiliar de 23.340 ubicaciones candidatas en 259 rutas, no número de traducciones ni clasificación exhaustiva; completar por módulos. No se repiten suites ni se atribuyen recuentos anteriores a esta base.
- Diseño aprobado: infraestructura local propia, pequeña y tipada en TypeScript, React Context e Intl, sin nuevas dependencias i18n. Preferencia `auto`/`es`/`en` en localStorage, idioma efectivo `es`/`en`, inglés como respaldo; detección inicial mediante preferencias del navegador, pendiente de acreditar correspondencia con Linux/WebKit en desarrollo y producción. Cambio inmediato sin reinicio, incluso presentación memorizada; tratamiento de almacenamiento inaccesible sin afirmar persistencia. Resolver idioma antes del montaje React, actualizar atributo lang y accesibilidad; fallback estático bilingüe noscript. Preservar arranque corporativo y CSP.
- Diseño original de Configuración (histórico; política del observador y alcance MF-002 sustituidos en 8.D): engranaje al pie de la barra lateral, destino integrado en navegación y guardas existentes, radios exclusivos Automático (sistema)/Español/English; reutilizar Toggle corporativo para el observador, trasladar solo su control y conservar indicador lateral. Estado confirmado por Rust, solicitudes no solapadas y errores visibles; preservar política, persistencia, intervalos y observador opcional apagado por defecto. No trasladar Gestión de datos ni MangoHud, ni activar otros lanzadores. MF-002 solo autorizada en la reubicación del control, resto aplazado.
- Rust conserva autoridad de dominio. Reutilizar códigos de evaluación y errores tipados existentes; separar prosa funcional de detalles diagnósticos originales, parámetros tipados y códigos estables. Una única fuente técnica games.json, traducciones descriptivas vinculadas inequívocamente y comprobadas; preservar posiciones de enabled_params, valores, reglas, AppID, comandos, rutas, nombres y respuestas externas. Mantener inicialmente consultas Steam existentes; no confundir idioma con región comercial. Formatos regionales solo en presentación. Preservar narrativa histórica, métricas, metodología y códigos desconocidos; no recalcular ni reescribir datos al cambiar idioma. Nuevas conclusiones localizables a partir de semántica Rust; cualquier extensión persistida requiere diseño específico y autorización previa, no se autoriza migración retrospectiva.
- Riesgos R01–R12: catálogo posicional, arranque previo a React, preferencia, formatos frente a dominio, errores IPC, historial, memorización, accesibilidad, fuentes externas, navegación, estado del observador y cobertura/parametrización de traducciones. No se consideran resueltos. Criterios de validación: paridad de claves/parámetros ES/EN, formatos y plurales, arranque y preferencia, invariancia de dominio y comandos, compatibilidad histórica, navegación y foco, observador confirmado, documentación bilingüe, funcionamiento local sin nuevos servicios ni permisos, suites oficiales y regresiones, matriz Rust 2/4/default si se afecta persistencia o concurrencia, validación real en CachyOS y CI verde.
- Secuencia aprobada: 8.C infraestructura y arranque; 8.D Configuración; 8.E frontend por módulos; 8.F Rust/IPC; 8.G catálogo y recomendaciones; 8.H benchmarks e historial; 8.I documentación bilingüe; 8.J validación integral y cierre. Diseñar contratos concretos antes de modificar cada bloque, integrar y auditar progresivamente. No se autoriza un parche monolítico ni cambios ajenos.
- Se mantienen 6.5.G cerrada (`1d88c16`), última producción `bdfb981`, fase 7 reservada no completada, fases 9–10 pendientes, Steam exclusivo, mínimo privilegio, DEP-01–04 y validación empírica estadística C–F antes de distribuir, INC-03 residual y F19.1/F19.6 aplazadas según decisiones vigentes; MF-001 integrada en MF-004, MF-003/04 y resto de MF-002 no autorizados. Se conservan las demás reservas y deudas del HANDOFF. No se certifica preparación pública. Esta cabecera prevalece sobre referencias históricas anteriores.

### 8.0 — Apertura de la fase 8: internacionalización (2026-12-29)

**Registro histórico de 8.0 (estado en aquel momento; véase cabecera de 8.D):** 6.5.G y su corrección residual oficialmente cerradas en el alcance acreditado mediante `1d88c16` (CI verde confirmada por el propietario el 2026-12-29). La fase 8 está autorizada por el propietario; 8.0 fue exclusivamente documental y quedó oficialmente cerrada mediante `fc50386`, CI verde confirmada por el propietario. Siguiente actuación tras consolidar 8.0: 8.A, auditoría de fuentes e inventario de textos traducibles; 8.B, diseño y criterios de aceptación antes de autorizar implementación. No se ha implementado i18n.

La fase 7 permanece reservada, sin alcance original recuperado en la consulta documental y del historial Git realizada (incluido `6c9195b`); por decisión del propietario no se ejecutará antes de la primera publicación. No se declara completada ni se renumeran las fases. Fases 9 y 10 pendientes, sin autorización de inicio.

Alcance de fase 8: español e inglés, arquitectura extensible, detección del idioma del sistema, preferencia persistente y selección de idioma, traducción de interfaz, errores, advertencias, tooltips, evaluaciones, catálogo y documentación bilingüe. Traducción local sin servicios externos. Preservar comandos, argumentos, identificadores, AppID, rutas, nombres de juegos, salidas de herramientas y datos históricos originales. Auditar el uso de identificadores semánticos estables y parámetros tipados antes de diseñar cambios; Rust conserva la autoridad de dominio. No se aprueban dependencias, migraciones ni cambios de contratos por esta apertura.

En aquel momento se conservaban Steam como único lanzador público, mínimo privilegio, observador opcional apagado por defecto (política sustituida en 8.D), DEP-01–04 abiertas y validación empírica estadística C–F pendientes antes de distribuir, INC-03 residual aplazada, F19.1/F19.6 aplazadas hasta después de la primera publicación, MF-001 integrada en MF-004 y MF-002–04 sin autorización de investigación o implementación. Se mantienen las demás deudas y reservas de §§9–10 del HANDOFF. No se certifica preparación pública. Las referencias históricas a cierre condicionado de 6.5.G o a fases no iniciadas se interpretan según la fecha de su registro; esta cabecera prevalece.

### 6.5.G — Consolidación y dictamen final residual (2026-12-29)

**Estado de cierre: 6.5.G oficialmente cerrada mediante `1d88c16`, CI verde confirmada por el propietario.** Las referencias de intervenciones anteriores reflejan su evolución histórica; la cabecera y la matriz GR de `STATUS.md` prevalecen para la continuidad.

| Bloque | Dictamen de evaluación | Evidencia principal |
|---|---|---|
| 6.5.G.A | Diagnóstico y planificación completados; criterios originales completos no localizados | A.1 y B.R.1 |
| 6.5.G.B | Auditoría transversal favorable en el alcance documentado; B.R.3 validada | B.1.A/B.2.A, D.1–4, B.R.1–3 y producción `bdfb981` |
| 6.5.G.C | Validación integral residual favorable por continuidad de evidencias | SJ-01–16, F.4/F.5, VIS y GR-01–16 en STATUS.md |
| 6.5.G.D | Cerrada oficialmente | `73d8e2c`, CI verde del propietario |
| 6.5.G.F | Cerrada oficialmente | `ffba186`, CI verde del propietario |
| 6.5.G.E | Cerrada oficialmente en alcance | GR-17/18 acreditados; `1d88c16`, CI verde |

- La matriz GR-01–GR-18 es una reconstrucción residual explícita, no el plan original. Se conserva el alcance de seguridad y soporte exclusivo de Steam; no se extiende a auditoría avanzada ni a preparación pública.
- No se repiten suites locales completas: última base integral F.4 `dbb844e`, 4823 pruebas distintas más un control estático; B.R.3 (`bdfb981`, CI verde del propietario) tiene 8/8 frontend, URL 10/10, reglas 12/12, TypeScript/Clippy correctos y VR 6/6. No se extrapolan recuentos ni se acredita beneficio del ajuste de audio.
- DEP-01–04 abiertas y tratamiento antes de distribución pública (fase 10); validación empírica de la metodología estadística C–F aplazada expresamente hasta antes de distribuir (fase 10); INC-03 abierta con alcance residual aplazado; F19.1/F19.6 aplazadas por el propietario hasta después de la primera publicación, defectos no corregidos. MF-001 integrada en MF-004; En aquel cierre, MF-002–04 seguían como propuestas no autorizadas para investigación/implementación (MF-002 fue parcialmente autorizada e implementada después, en 8.D). Se conservan las demás limitaciones y deudas de HANDOFF §§9–10 (clasificación heurística y ambigüedad de identidad, agrupación externa pendiente, cobertura parcial, F27, deuda de formato, Clippy --all-targets y VDF, entre otras). En el cierre de 6.5.G se mantuvieron Steam como único lanzador público, mínimo privilegio y observador opcional apagado por defecto (esta última política fue sustituida en 8.D). No ampliar el catálogo de optimizaciones ni iniciar otra actuación automáticamente.

Cierre oficial de 6.5.G y de su corrección residual acreditado mediante `1d88c16`, publicado y con CI verde confirmada por el propietario. La fase 8 está autorizada; véase cabecera vigente. No se certifica preparación pública.

### 6.5.G.D.4.F — Validación conjunta y consolidación de seguridad (2026-12-29)

- Base `dbb844eb124108cb3ac2e42ae93623dc19838e94`, CI verde confirmada por el propietario. SEG-04 oficialmente cerrada mediante `dbb844e`; SEG-01, 02, 04, 05, 06, 07, 08 y 09 oficialmente cerradas; SEG-03 sin defecto acreditado (instrucciones informativas, no ejecución privilegiada). Catálogo 9/9 evaluado y 8/8 intervenciones con defecto cerradas. D.4.F.6: conformidad conjunta técnica y funcional, SJ-01–SJ-16 conformes en el alcance evaluado, con reservas. D.4.F.7: consolidación exclusivamente documental; D.4.F y D.4 oficialmente cerradas mediante `73d8e2c`, con CI verde confirmada por el propietario.
- F.4/F.4.A: 2510 frontend/105 archivos, 2290 Rust superadas/0 fallidas/36 ignoradas en 2, 4 y default; 23 Bash dinámicas y un control estático. Total 4823 distintas; TypeScript, build y Clippy RC=0; 318/318 hashes conservados, 25 controles SEG-04 vigentes sin repetir. Auditoría independiente favorable con reservas (véase STATUS.md).
- Validación real comunicada por el propietario: desarrollo 8/8 y producción 5/5 complementarias en CachyOS, compilación de producción correcta, sin observaciones. 13/13 acumuladas en dos rondas; sin log final completo ni hash Git separado de F.5.B.
- Auditorías F.4: npm producción cero (RC=0), desarrollo ocho paquetes (5 críticos, 3 moderados; RC=1), 16 GHSA idénticos a SEG-04, dos registros indirectos adicionales (`execa`, `@vitejs/plugin-react`); `npm ci` informa seis y la causa exacta de la variación no se acredita. Cargo audit local cero vulnerabilidades notificadas y ocho advertencias (RC=0; estricto RC=1), base RustSec con no rastreados. DEP-01–04 abiertas. Detalle y límites en `src-tauri/SEGURIDAD-DEPENDENCIAS.md` y STATUS.md.
- No se modifica código ni política de seguridad. No se reabren SEG ni fases cerradas. DEP-01–04, INC-03 residual, F19.1/F19.6 y mejoras futuras conservan sus estados. 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); evaluar la siguiente actuación tras acreditar el cierre y obtener autorización del propietario. No se certifica preparación pública.

### 6.5.G.D.4.E — SEG-04: auditoría y documentación de dependencias (2026-12-29)

- Base `8e51a402c7ee7dc083110290c0226523a57f0d39`; implementación `f9ba39e`, CI verde confirmada por el propietario. Integración y auditoría independiente favorables; SEG-04 oficialmente cerrada mediante `dbb844e`, CI verde confirmada por el propietario. SEG-06 oficialmente cerrada mediante `8e51a40`, CI verde confirmada por el propietario.
- E.1: con Node 22.23.4, npm 10.9.9 y `NODE_ENV=production`, `npm audit` hereda `omit=dev`; auditoría de producción RC=0, cero hallazgos; `npm audit --include=dev` RC=1, seis paquetes afectados (cuatro críticos, dos moderados), 16 referencias GHSA directas. Causa de la discrepancia actual acreditada; los registros históricos ausentes impiden certificar cada ejecución anterior. Los seis paquetes tienen `dev: true`; no equivale a ausencia de riesgo en desarrollo o cadena de suministro.
- E.2–E.4: nuevo `npm run audit:js:dev`, auditoría informativa CI explícita con `continue-on-error: true`, documentación central `src-tauri/SEGURIDAD-DEPENDENCIAS.md`, README y AGENTS sincronizados. Cinco rutas, diff real +259/−41 (parche +266/−48 por siete líneas comunes; contenido final idéntico). Política de bloqueo, dependencias, lockfiles, versiones, código de aplicación y exclusiones intactos. Un fallo de servicio en el paso informativo también sigue siendo no bloqueante, pero visible.
- E.3/E.4.A: 25/25 controles focalizados en Docker y en reconstrucción independiente (18 escenarios dinámicos con dobles y siete controles estáticos; no duplicar recuento). Auditorías npm reales reproducen cero en producción y seis incluyendo desarrollo, JSON semánticamente iguales a E.1.A, RC=0/1, stderr vacío. 22/22 hashes base y post, cinco fuentes finales idénticas. CI de implementación verde según propietario; no se aportan recuentos nuevos de suites ni logs de CI. No se repiten compilaciones, suites funcionales, matriz de concurrencia ni validación real de aplicación: no hay cambios de comportamiento de aplicación. Se conservan las 4823 pruebas funcionales y Bash dinámicas previamente acreditadas en SEG-06, más su control estático, separadas de los 25 controles SEG-04.
- Cargo: última auditoría E.1.A, RC=0, cero vulnerabilidades y ocho advertencias permitidas; contraste estricto RC=1. DEP-02: GLib 0.18.5 (`RUSTSEC-2024-0429`), corregido desde 0.20.0; no se identifica consumidor externo de VariantStrIter/array_iter_str en búsqueda estática Linux (306 fuentes locales más código propio; 17 coincidencias internas). No prueba ausencia universal de exposición. DEP-03: chrono 0.4.45 y proc-macro-error 1.0.4 sin mantenimiento. DEP-04: cinco versiones retiradas (field-offset 0.3.6, pin-project-lite 0.2.17, serde/serde_core/serde_derive 1.0.229); motivos no acreditados. Sin inspección binaria exhaustiva. Vite/tinypool y demás herramientas conservan riesgos residuales según el documento central.
- Evidencias: `6.5.G.D.4.E.1.A-recopilacion-SEG04.zip` (`f963ef653ffe8ee6161b3374eddb97afb4f7f88462946d22291f9c97a822a463`), `6.5.G.D.4.E.1.C-complemento-SEG04.zip` (`d2ed5c26d0a341d6a4b477698283430fcbbbf801fc719d9540b46a4ca7a05a90`), `6.5.G.D.4.E.2-parche-SEG04.zip` (`c12dff8e252dda1f4a981d48f8784794db78bd3bbcecfa8ef7ea24ee0d127ad8`), `6.5.G.D.4.E.3-integracion-SEG04.zip` (`5408e7fc837d3bcda23961d352b49b78937e1250d06c1fd04d145a8552e0e3ac`); SHA-256, 316/316 huellas internas verificadas en E.4.A. Desviación E.1.A: metadata online tras fallo offline, lockfiles intactos; registros históricos incompletos. Sin R1.
- DEP-01–04 permanecen abiertas y requieren tratamiento antes de distribución pública (fase 10). SEG-03 sin defecto acreditado. La actuación posterior D.4.F está acreditada técnicamente y funcionalmente; cierre oficial mediante `73d8e2c`, CI verde confirmada por el propietario; 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). No se certifica preparación pública.

### 6.5.G.D.4.D — SEG-06: integridad de los requisitos de hardware (2026-12-28)

- Base `f50a08e6432cea8bcf51e7fd70ebc592c660201f`; producción `7e9bfce`, CI verde confirmada por el propietario. SEG-06 validada técnica y funcionalmente; oficialmente cerrada mediante `8e51a40`, CI verde confirmada por el propietario.
- Rust conserva RAM desconocida como `Option<f32>` desde la detección hasta Machine e IPC; se rechazan MemTotal ausente, ilegible, inválido o ambiguo. Un requisito mínimo de RAM evaluable con RAM desconocida produce Unknown y evita un cumplimiento global no acreditado, salvo incumplimiento acreditado que conserva prioridad. Márgenes existentes y evaluación de otros componentes intactos. TypeScript admite `number | null`; cabecera muestra «Sin dato». Benchmarks conserva el contrato opcional y la procedencia; sin migraciones, cambios de esquema, dependencias ni versiones. Ocho archivos, +378/−27; 13 regresiones Rust y tres frontend.
- D.3: 2510 frontend (105 archivos), 2290 Rust superadas, 0 fallidas, 36 ignoradas históricas; 23 regresiones dinámicas Bash = 4823 pruebas distintas, más un control estático. Focalizadas: 13/13 SEG-06 Rust, 16/16 hardware, 50/50 requisitos y 75/75 frontend (incluidas en las suites). Build y Clippy estricto RC=0; TypeScript RC=0 comunicado sin log independiente; npm audit de producción 0 vulnerabilidades, cargo audit ocho avisos conocidos. Sin cargo fmt global ni matriz Rust 2/4: no se modifican mecanismos de persistencia o concurrencia. DEP-01–04 abiertas.
- D.4.B: validación real en CachyOS, 8/8 comunicadas por el propietario (arranque, hardware, RAM, compatibilidad, evaluación, otros componentes, historial y nueva grabación). Tres capturas revisadas: 31.3 GB en hardware y requisitos de 7 Days to Die (8 GB requeridos, Cumple); Prueba 19 muestra 31.25587 GiB durante grabación y 31.25587 al analizar, con procedencia del sistema para este último valor. Las capturas acreditan presentación con RAM conocida, no un fallo real de lectura ni por sí solas la antigüedad de la grabación. RAM desconocida cubierta por pruebas sintéticas.
- Evidencias: `6.5.G.D.4.D.2-parche-SEG06.zip` (SHA-256 `a353b94275569aa0adc4bad4f423e8311055b6b97522771b2a2ee52a86f810da`), `6.5.G.D.4.D.3-integracion-SEG06.zip` (SHA-256 `cce6d4675dca4c685970d62e2cdabc2bc9d3c33be84efd454e7d9b52ca10ff0f`). Auditoría D.4.A favorable: 28/28 y 32/32 hashes internos, ocho fuentes y diff idénticos; sin R1. La afirmación del manifiesto sobre tipo RAM previo estable es imprecisa: antes era f32.
- A01–A16 acreditados en sus planos correspondientes; la siguiente actuación histórica D.4.E (SEG-04) se registra arriba. D.4.F, validación conjunta, acreditada; cierre oficial mediante `73d8e2c`, CI verde confirmada por el propietario. No se certifica preparación pública.

### 6.5.G.D.4.C — SEG-05: instalación reproducible y no destructiva (2026-12-28)

- Base `81783751b3c89a0792f6b7b067aa8ce06c61ee76`; implementación `3bcd5cc6af838c774593c246189a8e7ae761d4f0`, publicada con CI verde confirmada por el propietario. SEG-05 oficialmente cerrada mediante `f50a08e`, CI verde confirmada por el propietario.
- `install.sh` rechaza UID/EUID cero, exige la versión exacta de `.node-version`, comprueba archivos requeridos y los iconos declarados en `bundle.icon` antes de ejecutar `npm ci --include=dev`. Sin regeneración de iconos ni limpieza de caché por el script. npm reconstruye `node_modules`; no se garantiza reproducibilidad binaria absoluta ni ausencia universal de efectos de scripts de dependencias. Se retiran `generate-icons.py` e `INSTALACION_RAPIDA.md`, se centralizan instrucciones en README y se incorpora `LICENSE` (MIT, Copyright (c) 2026 ThorGSM). Regresiones Bash en CI; AGENTS y CODE_MAP sincronizados. Nueve rutas, +214/−243; sin cambios de lógica Rust/React, lockfiles, versiones ni dependencias.
- Evidencias: `6.5.G.D.4.C.3-parche.zip` (SHA-256 `beaabe299cc80e8cd67aeb270897dc1090c5ed32eac77b7359e8c21cccf2d855`) y `6.5.G.D.4.C.4-integracion.zip` (SHA-256 `2fe0b1d452c0c35182de2ff0bb65c7d61c1a68b8afde9c6a4c40badf31f2a4c2`). Auditoría C.5.1 favorable: 22/22 y 30/30 hashes internos, siete archivos finales idénticos; sin R1. Integración registrada: 39/39 hashes base y post, solo nueve rutas autorizadas.
- Docker: dos instalaciones con Node 22.23.4, npm 10.9.9, NODE_ENV=production, usuario sin privilegios, 312 paquetes por ejecución y 318 fuentes preservadas. TypeScript, build, Clippy estricto RC=0; frontend 2507/2507 (105 archivos), Rust 2277 superadas, 0 fallidas, 36 ignoradas históricas; total funcional 4784, más 23 regresiones dinámicas Bash = 4807; un control estático adicional (24/24 controles SEG-05). Sin matriz Rust 2/4 por ausencia de cambios de persistencia o concurrencia.
- C.5.2, CachyOS (2026-12-28): 10/10 comprobaciones registradas. Rechazo de Node 22.24.0, selección temporal de Node 22.23.4 verificado por SHA-256 en directorio personal (npm 10.9.9), sin sustituir el Node global; ejecución sin privilegios, dos instalaciones de 312 paquetes, 11/11 hashes (package.json, package-lock.json, Cargo.lock y ocho iconos) idénticos desde antes de la segunda instalación hasta la comprobación final, Git sin cambios inesperados. El propietario confirma arranque en desarrollo, compilación y arranque de producción, biblioteca, carátulas, perfiles e historial conservados. No se aportó log completo de compilación de producción; se registra confirmación expresa del propietario.
- En aquella validación DEP-01 seguía abierta: las instalaciones en Docker y CachyOS notifican seis vulnerabilidades (dos moderadas, cuatro críticas); npm audit de producción en Docker devuelve cero. En aquella intervención no se acreditó la causa ni el alcance de desarrollo; E.1 de SEG-04 acredita la discrepancia actual, no cada ejecución histórica. Cargo audit RC=0 con ocho avisos conocidos. Sin actualización de dependencias ni `npm audit fix`.
- C.6.B: prototipo `thoriapp-benchmark-prototipo-v2.html`, ignorado y nunca versionado, archivado reversiblemente fuera del repositorio por el propietario; SHA-256 `e724db351fd9e489a802894d968cd527e8260060f7ce67cf710ac6ed257d7854` coincidente en origen y copia antes de retirar el original. Ausencia en el workspace confirmada en C.6.C.1. Se conserva regla de exclusión.
- La siguiente actuación histórica fue D.4.D (SEG-06), ya implementada y validada; su consolidación se registra arriba. D.4.E (SEG-04) oficialmente cerrada mediante `dbb844e`; D.4.F oficialmente cerrada mediante `73d8e2c`, CI verde confirmada por el propietario. No se certifica preparación pública.

### 6.5.G.D.4.B — SEG-09: frontera de lanzadores externos (2026-12-28)

- Base `ffba18609793159944d93d732fd27e69fc550dfa`; producción `c8a6fbc`, CI verde confirmada por el propietario. SEG-09 oficialmente cerrada mediante `8178375`, con CI verde confirmada por el propietario.
- `covers.rs` aplica la política central de soporte antes de consultar carátulas; rechaza lanzadores desconocidos y deshabilitados, condiciona el fallback de Lutris a su soporte y limita el diagnóstico a fuentes admitidas. Steam sigue siendo el único lanzador soportado. El fallback hacia Lutris queda inactivo; se conservan las alternativas existentes de CDN e imagen, las implementaciones externas y los datos históricos. Sin cambios de frontend, IPC, persistencia, permisos, dependencias ni política central.
- Integración B.2 + R1 exacta: `src-tauri/src/covers.rs` (+310/−41) y `docs/CODE_MAP.md` (+5/−1), total +315/−42. Siete regresiones nuevas, tres pruebas adaptadas y ninguna retirada; 41 pruebas de carátulas. R1 corrige exclusivamente `clippy::type_complexity` mediante alias de tipo privado (+3/−1), sin excepciones ni cambios funcionales.
- Evidencias: `6.5.G.D.4.B.2-integracion.zip` (SHA-256 `8265bb43f4a307a45a8d0a09e5daec547c4a03d15bc9a5c2fcb19fb948e8cbf6`) y `6.5.G.D.4.B.2.R1-integracion.zip` (SHA-256 `5ed863dcabf6d7e32eb6bb5fa8b6f61feebb324d6a32ec143aba488d308f430d`). Auditorías independientes favorables de integridad, fuentes y resultados; el bloqueo de Clippy en B.2 queda resuelto en R1.
- Validación acumulada: frontend 2507/2507 (105 archivos), TypeScript, build y npm audit de producción (0 vulnerabilidades) de B.2; cargo audit de B.2 RC=0, ocho avisos conocidos sin cambios. R1: Rust 2277 superadas, 0 fallidas, 36 ignoradas históricas; 41/41 focalizadas, 7/7 regresiones SEG-09; Clippy estricto RC=0. Total 4784 sin duplicar suites. No se repiten frontend ni auditorías en R1; no se ejecuta matriz Rust 2/4 por ausencia de cambios de persistencia o concurrencia.
- Validación real B.3, CachyOS, 2026-12-28, comunicada por el propietario: VR-SEG09.01 arranque, .02 Mi biblioteca, .03 reescaneo, .04 juegos no detectados, .05 perfiles, .06 diagnóstico de carátulas, .07 integridad del historial: 7/7 OK, sin observaciones. No se adjuntó captura del diagnóstico; se acepta la confirmación del propietario junto a las regresiones de ausencia de acceso.
- Alcance del cierre: frontera de carátulas y diagnóstico de lanzadores deshabilitados. No se acredita explotación previa ni aislamiento universal de archivos o red. Antes de reactivar lanzadores externos se deberán evaluar sus lecturas locales, resolución de rutas, límites de recursos y destinos de red. No se reabren PUB-STEAM, INC-05 ni INC-07; INC-03 residual sigue aplazado. No se certifica preparación pública.
- D.4.A: recopilación, auditoría y priorización completadas; orden aprobado SEG-09 → SEG-05 → SEG-06 → SEG-04. D.4.B: SEG-09 cerrada mediante `8178375` con CI verde. El diagnóstico de SEG-05 dio lugar a D.4.C, cuya validación y consolidación se registran arriba. D.4.D (SEG-06) cerrada mediante `8e51a40` con CI verde; D.4.E (SEG-04) oficialmente cerrada mediante `dbb844e`; D.4.F oficialmente cerrada mediante `73d8e2c`, CI verde confirmada por el propietario.
- Hallazgos originales de D.4.A: SEG-05 (abordada en D.4.C), discrepancia `npm install`/`npm ci`, falta de control de versión Node y regeneración de iconos versionados en el instalador; SEG-06, RAM desconocida convertida en cero y posible falso incumplimiento de requisitos; SEG-04, documentación de dependencias desactualizada (dos avisos documentados frente a ocho registrados) y justificación de alcanzabilidad insuficiente. No se autoriza cambio de dependencias.

### 6.5.G.F — Refinamiento visual complementario (2026-12-28)

- Base `69a7d97`; producción `17e6cd0`, CI verde confirmada por el propietario. VIS-01: alternativa visible hasta confirmar carga de carátula, conservando prioridad local/CDN y caché. VIS-02: recuento global de grabaciones independiente del contexto, actualizado tras escrituras y protegido frente a respuestas obsoletas. VIS-03: recuento de instalados independiente de búsqueda y filtros. VIS-04: retirada del recuento redundante de Topbar. Contadores laterales coherentes; sin presentar cero desconocido como confirmado.
- Integración exacta de 17 archivos frontend (+400/−122; 14 modificados y tres nuevos), sin cambios de Rust, IPC, persistencia ni dependencias. Evidencia `6.5.G.F.B-integracion.zip`, SHA-256 `5bd75933a1054d2610a0164b1d71837f936d5ebcf5ce82109a73babd676375dc`. Auditoría independiente favorable registrada en la conversación: 87/87 hashes del paquete y 67/67 fuentes posteriores coincidentes; sin R1.
- Frontend 2507/2507 (105 archivos), incluidas 568 focalizadas y diez nuevas regresiones; Rust 2270 superadas, 0 fallidas, 36 ignoradas (paralelismo predeterminado); total 4777 sin duplicar suites. TypeScript, build y Clippy estricto RC=0; npm audit de producción 0 vulnerabilidades; cargo audit RC=0 con ocho avisos preexistentes. No se repitió matriz Rust 2/4 ni cargo fmt en esta intervención de frontend.
- Validación real D en CachyOS comunicada por el propietario: VR-01 arranques de desarrollo, VR-02 carátulas normales, VR-03 reescaneo, VR-04 navegación, VR-05 perfiles y biblioteca histórica, VR-06 contadores iniciales, VR-07 búsqueda, VR-08 cabecera, VR-09 historial contextual, VR-10 nueva grabación, VR-11 producción y VR-12 estética: 12/12 OK, sin observaciones. No se acredita la causa original exacta de Spacewar ni ausencia universal de fallos intermitentes. No se repiten pruebas funcionales en la consolidación documental.
- VIS-01–04 y 6.5.G.F oficialmente cerradas mediante `ffba186`, con CI verde confirmada por el propietario. La evaluación de seguridad posterior se recoge en 6.5.G.D.4; 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). No se certifica preparación pública.

### 6.5.G.D.3 — SEG-08 (2026-12-28)

- Base `d341a7e`; producción `a1fe0bf`, CI verde confirmada por el propietario. Retirados el comando IPC heredado `analyze_log`, su registro y el módulo exclusivo `src-tauri/src/log.rs`, sin consumidores ejecutables identificados. Eliminación de superficie innecesaria de lectura de archivos sin límite explícito; no se acredita explotación previa ni protección general de todas las lecturas.
- Integración exacta de nueve archivos (+52/−113): retirada del IPC, correcciones de comentarios y mapas técnicos, y una regresión del contrato TypeScript vigente. 85 → 84 comandos registrados, 84 declaraciones, 82 invocaciones distintas en `api.ts` y dos excepciones conservadas (`escape_launch_value`, `get_engine_recommendations`). `analyze_mangohud_log_command`, lógica de Benchmarks, persistencia, capacidades y dependencias intactas.
- Evidencia `6.5.G.D.3.B.1-integracion.zip`, SHA-256 `2ebab9dfeb8d05c6428204d498bd803b6da7b955481ecf2a5d91d743389c84c6`. Auditoría independiente favorable registrada en la conversación: 69/69 hashes y 33/33 fuentes posteriores coincidentes con el parche autorizado; sin R1.
- Rust 2270 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado); frontend 2497/2497 (104 archivos), incluidas 240 focalizadas; total 4767 sin duplicar suites. TypeScript, build y Clippy estricto RC=0; npm audit de producción 0 vulnerabilidades. Cargo audit RC=0 con ocho avisos informativos idénticos en base y post, Cargo.lock intacto; no se introducen nuevos avisos por SEG-08. Formato global RC=1 por deuda histórica: 40 → 39 archivos con discrepancias, solo desaparece log.rs; ninguna nueva.
- Validación real D.3.C en CachyOS comunicada por el propietario: arranque, historial existente, detalle de grabación, nueva grabación Steam/MangoHud, análisis vigente, persistencia y reapertura, 7/7 sin observaciones. No se repiten pruebas funcionales en la consolidación documental.
- SEG-08 oficialmente cerrada mediante `69a7d97`, con CI verde confirmada por el propietario. No se certifica preparación pública.

### 6.5.G.D.2 — SEG-02 (2026-12-27)

- Base `5d7575d`; producción `5d41026`, CI verde confirmada por el propietario. Sustitución de `host_matches` por `validar_url_externa` con `tauri::Url`; HTTPS, siete dominios originales, puerto efectivo 443, sin credenciales ni autoridades ambiguas. `xdg-open` recibe la URL analizada, sin shell. No se controla el destino final de redirecciones externas.
- Un archivo Rust (`src-tauri/src/main.rs`, +95/−66); Cargo.toml y Cargo.lock intactos. Evidencia `6.5.G.D.2.A-integracion.zip`, SHA-256 `758b8a8e1184ca7cdeabb0c419937917d05504e3ac6867fdd3068575667e9aa0`. Auditoría independiente favorable registrada en la conversación.
- Rust 2270 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado), incluidas 8/8 regresiones de URL; frontend 2496/2496 (104 archivos); total 4766 sin duplicar suites. Clippy estricto, TypeScript y build RC=0; npm audit de producción 0 vulnerabilidades; cargo audit RC=0 con siete avisos preexistentes. Formato global RC=1 por deuda histórica, sin discrepancias nuevas.
- Validación real D.2.B comunicada por el propietario: arranque, ProtonDB desde Compatibilidad e indicador, fuente de Optimización, documentación MangoHud, Arch Wiki y estabilidad posterior: 7/7. No se realizaron pruebas reales de URLs maliciosas; rechazo cubierto por pruebas automatizadas.
- SEG-02 oficialmente cerrada mediante `d341a7e`, con CI verde confirmada por el propietario. No se repiten pruebas funcionales. El enlace de PulseAudio (`www.freedesktop.org`) quedó fuera de la allowlist en SEG-02; defecto funcional diferenciado corregido en B.R.3 (`bdfb981`, CI verde confirmada por el propietario), sin ampliar la allowlist.

### 6.5.G.D.1 — SEG-01 y SEG-07 (2026-12-27)

- Base de intervención `55998f5` (cierre oficial de 6.5.F con CI verde confirmada por el propietario). 6.5.G iniciada: A, diagnóstico y planificación; B, auditoría transversal en curso; D.1, corrección prioritaria de seguridad del arranque. C, validación integral, y E, evaluación final, pendientes.
- SEG-01: verificar los cuatro UID de `/proc/self/status` antes de adquirir el cerrojo o escribir durante el arranque; rechazar UID cero, identidad ausente, ambigua o inválida y errores de lectura, con salida 1. SEG-07: conservar el descriptor de `flock`; distinguir contención (salida 0) de error (salida 1), reintentar interrupciones. Sin nuevas dependencias.
- D.1 y R1: dos archivos Rust, +163/−74 respecto a la base. R1 corrige formato de pruebas, adapta y refuerza S51 y añade tres regresiones de cerrojo (contención/liberación, error de directorio y error de apertura). Sin cambios de producción en R1. Evidencia `6.5.G.D.1.A.R1-integracion.zip`, SHA-256 `3f0607e173bf94c661ef0a3dc267a546a3edcb0ed37f96a31fe47efb32fc8f35`.
- Auditoría independiente favorable; frontend 2496/2496 (104 archivos), Rust 2270 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado); total 4766 sin duplicar suites. TypeScript, build y Clippy estricto RC=0; npm audit de producción 0 vulnerabilidades; cargo audit RC=0 con siete avisos permitidos. Formato global RC=1 por deuda histórica, sin discrepancias nuevas respecto a la base. Avisos tardíos del analizador en `stats_b2.rs` no modificado; causa exacta no acreditada.
- Validación real D.1.B comunicada por el propietario: VR-01 arranque normal, VR-02 pantalla inicial, VR-03 rechazo de segunda instancia, VR-04 primera instancia operativa, VR-05 cierre, VR-06 reapertura, VR-07 error de adquisición con salida 1: 7/7. No se aportaron transcripciones de terminal; se registra confirmación del propietario. No se ejecutó como root; identidad privilegiada cubierta por pruebas sintéticas. No se reprodujeron `EINTR`, `ENOLCK` ni ausencia de directorio de configuración en ejecución real.
- Producción `7410f3b`, CI verde confirmada por el propietario. SEG-01 y SEG-07 oficialmente cerradas mediante `5d7575d`, con CI verde confirmada por el propietario. No se repiten pruebas funcionales en el cierre.

**Continuidad de 6.5.G:** B/C/E evaluadas favorablemente en alcance con reservas; cierre oficial condicionado (véase cabecera). SEG-01, SEG-02, SEG-04, SEG-05, SEG-06, SEG-07, SEG-08 y SEG-09 oficialmente cerradas (SEG-04: `dbb844e`, CI verde confirmada por el propietario). SEG-03 sin defecto acreditado. D.4.F.6 conforme; D.4.F y D.4 oficialmente cerradas mediante `73d8e2c`, CI verde confirmada por el propietario. Mantener mínimo privilegio, Steam como único lanzador público, MF-001 integrada en MF-004, MF-002–004 aplazadas, DEP-01–04, F19.1/F19.6 e INC-03 residual. No iniciar automáticamente otra actuación. No se certifica preparación pública.

> **6.5.F — acreditación final (2026-12-27).** Producción `803e6fb`, CI verde confirmada por el propietario. Cierre oficial `55998f5`, CI verde confirmada por el propietario. 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera). No se certifica preparación pública.

### 6.5.F.C — Validación final y cierre

- UX-01–UX-08 acreditadas; F.5 cerrada oficialmente mediante `6541810` con CI verde confirmada por el propietario.
- Base de auditoría `6541810`; validación integral inicial: 2492 frontend y 2266 Rust superadas, 36 ignoradas; validación real general 30/30 en CachyOS comunicada por el propietario.
- C.3 bis: eliminación colectiva exclusivamente del grupo sin asociación, con confirmación de IDs, cancelación por Escape y transacción Rust que verifica conjunto exacto, duplicados y colisiones externas. C.3 ter: retorno lateral desde detalle histórico de Benchmarks, conservando desplazamiento y foco mediante el mecanismo existente.
- Integración de 11 archivos (+187/−22); R1 resuelve E0505 trasladando el predicado al closure transaccional. Evidencia `6.5.F.C.3-bis-ter.C.R1-evidencias.zip`, SHA-256 `b943a32d4dab5c35aca69f1a682afd3f9a559b84a5eb2c49e9ccb6d44f69fc14`.
- Validación final: TypeScript, build y Clippy estricto RC=0; frontend 2496/2496 (104 archivos); Rust 2267 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado). Total 4763 sin duplicar suites; npm audit 0 vulnerabilidades, cargo audit RC=0 con siete avisos conocidos permitidos.
- Validación real específica del propietario en CachyOS: VR-TER 6/6, VR-BIS 11/11, sin observaciones. Total final 47/47 entre ambas rondas, no una única ejecución sobre la misma base. Producción `803e6fb` con CI verde confirmada por el propietario.
- Cierre oficial de F acreditado mediante `55998f5` con CI verde. 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); MF-001 integrada en MF-004, MF-002–004 pendientes de estudio, DEP-01–04, F19.1/F19.6 e INC-03 residual sin cambios. No se certifica preparación pública.

> **6.5.F.5 — UX-06: cierre oficial.** Producción `6ab0d28`, cierre documental `6541810`, ambos con CI verde confirmada por el propietario.

> **6.5.F.4 — UX-05: cierre oficial.** Producción `522b567`, cierre documental `5ad8129`, ambos con CI verde confirmada por el propietario.

> **6.5.F.3 bis — UX-08 (6.5.F): cierre oficial (2026-12-26).** Producción `2b7767e1d354becb28ffe0a518bb03544a8249e3`, cierre documental `e6b169ce8ab6db281d029059fbb4e7f8c44060dd`, ambos con CI verde confirmada por el propietario.

> **6.5.F.3 — UX-07: cierre oficial (2026-12-24).** Producción `eab33c5e24e6d9f03b9bade2058008d5a7c979f4`, cierre documental `543a854`, ambos publicados con CI verde confirmada por el propietario.

> **6.5.F.2 — UX-02, UX-03 y B3: cierre oficial.** Producción `ce0e222`, cierre documental `5bc2bf2`, ambos publicados con CI verde confirmada por el propietario. F2-A01–F2-A12 conformes; B3 validada 8/8.

> **6.5.F.1 — UX-01 y UX-04: acreditación técnica (2026-12-24).** Producción `af938c62e290d05f38740fde33b99ae4e1768d03`, publicada en main con CI verde confirmada por el propietario. Auditoría independiente favorable; 56/56 pruebas focalizadas (incluidas en las 2421/2421 de frontend), TypeScript y build correctos. VR-F1.1 8/8 y VR-F1.2 5/5 en CachyOS, comunicadas por el propietario y capturas revisadas. Cierre oficial acreditado mediante `cb5855a`, publicado y con CI verde confirmada por el propietario. No se certifica preparación pública.

## 6.5.F — Plan aprobado y estado vigente

### 6.5.F.3 — Simplificación de la barra lateral

- UX-07: eliminado el bloque «Tu entorno Linux / CachyOS» sin sustitución; detección interna, observador, IPC, persistencia y navegación de F.2 conservados. Título «Detección de juegos», sin descripción redundante; estados «Esperando a que inicies un juego», «En ejecución: [nombre]» y «Detección desactivada». Estados especiales conservados.
- Integración C.1 y refinamiento D.R1 auditados favorablemente; tres archivos frontend (+54/−34). Evidencia final `6.5.F.3.D.R1-integracion.zip`, SHA-256 `17af5eec15349bef289228cf2289015ca6b423a3160aa05b9e9e6ad0c5fc7b36`. Pruebas focalizadas C.1 208/208; D.R1 22/22; suite final frontend 2433/2433, Rust 2263 superadas, 0 fallidas, 36 ignoradas; TypeScript, build y check correctos. CI de producción confirmada por el propietario.
- VR-F3 6/6 comunicadas por el propietario mediante formulario; captura posterior acredita el texto definitivo con Path of Exile 2. Matriz F3-A01–F3-A15 conforme. Sin nuevas pruebas en el cierre documental.

### 6.5.F.5 — UX-06: Arranque corporativo

- A.1: diagnóstico del destello blanco inicial en desarrollo (~4–5 s); B.1/R1: fondo coherente `#0B0E15`, imagen WebP corporativa de 640 × 640 (145292 bytes), entrada ligera y barrera de errores React. Una sola ventana Tauri, sin cambios de código Rust, lógica de negocio, persistencia ni dependencias.
- C.3: presentación independiente del montaje React; el propietario autorizó primero 2500 ms y después 2000 ms, sustituyendo el criterio inicial de no retrasar el arranque. Tamaño máximo 480 px, límites 80vw/80vh, fade-in de 350 ms ease-out tras carga válida de imagen, incluido en la presentación; sin fade-out. `prefers-reduced-motion` desactiva la animación. Retirada tras montaje y mínimo cumplido, o inmediatamente ante los errores contemplados. Dos frames ofrecen oportunidad de pintura, no garantía del compositor.
- Producción `6ab0d2806b9653d875f71579f3361d742d1555a2` (base `5ad8129`, 12 rutas, +351/−10), CI verde confirmada por el propietario. Evidencia final `6.5.F.5.C.3.F.2-integracion.zip`, SHA-256 `eae04f0cc8444e6ec73f56a85dcadb12858610e094f64c373f152ad0b6ab38bb`. TypeScript y build RC=0; frontend 2492/2492 en 104 archivos, 18/18 focalizadas (15 específicas UX-06 incluidas). Rust 2266 superadas, 36 ignoradas, 0 fallidas acreditadas previamente; total 4758 sin duplicar pruebas. Clippy estricto RC=0 comunicado; avisos del analizador en Rust no modificado, causa exacta no acreditada. `cargo test --bins` sí activa cfg(test) en los binarios. No se repiten pruebas en este cierre documental.
- Validación real comunicada por el propietario en CachyOS: C.3.D.4 estética 5/5; C.3.E cinco arranques de producción (~3 s); C.3.F.4 cinco arranques definitivos (~0,5 s iniciales + 2 s de presentación = 2,5 s), 7/7 criterios, sin blanco ni parpadeos, fade-in aprobado, funcionamiento y cierre correctos. Tiempos estimados visualmente, no medición instrumental. Reducción de movimiento verificada por código/pruebas, no gráficamente. Una carga de imagen que nunca finalice puede mantener la capa activa; supuesto no observado, sin corrección autorizada en este bloque.
- F.5 cerrada oficialmente (`6541810`); F.C cerrada oficialmente (`55998f5`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). No se certifica preparación pública ni se alteran mejoras aplazadas.

### 6.5.F.4 — UX-05: Perfiles y ficha de juego

- A.1/A.2: recopilación, auditoría y diseño; B.1/R1/R1.1: cuadrícula adaptable de Perfiles por juego, carátulas, nombre y recuento, acceso contextual, perfiles sin asociación diferenciados y retorno a la cuadrícula. Se conservan gestión, exportación, eliminación y guardas de cambios pendientes.
- B.2: controles de perfiles y hardware en cabecera, retirada de GameSidebar; selección explícita y carga diferenciadas. B.2.R1: cierre de Gestión de datos por Escape o clic exterior, confirmación de borrado conservada y ancho centrado de Benchmarks. B.2.R1.1: consultas CSS de contenedor y protección de texto en opciones de grabación; sin cambios de lógica, Rust, IPC, identidad, persistencia ni dependencias.
- Producción `522b56757e97cd08fcb1237ddba0303d76ae0472` (base `e6b169ce8ab6db281d029059fbb4e7f8c44060dd`): 17 rutas sin detección de renombrados, +1248/−571; CI verde confirmada por el propietario. Evidencia final `6.5.F.4.B.2.R1.1-integracion.zip`, SHA-256 `23eb4781052957424469c1ac943059b781e67021ecf23c5b27a382b539256bf1`. Frontend 2477/2477 en 100 archivos, 29 regresiones nuevas y 47 INC-01 incluidas; TypeScript y build RC=0, sin excepciones no controladas.
- C.1: `6.5.F.4.C.1-validacion-integral.zip`, SHA-256 `294a95b2b3b5e31a111d50d3c4d64bea005076dcd725ac10b29f3da04bae6cb8`. Rust 2266 superadas, 36 ignoradas, 0 fallidas en cada ejecución (2, 4 y paralelismo predeterminado; misma suite); Clippy estricto RC=0, npm audit 0 vulnerabilidades, cargo audit RC=0 con 7 avisos conocidos permitidos, sin nuevos avisos. Auditoría independiente favorable registrada en la conversación; no se reejecutan pruebas en este cierre documental.
- Validación real en CachyOS comunicada por el propietario: B.1 15/15, B.1.R1 6/6, B.2 14/14, B.2.R1 4/5 inicialmente; R1.1 supera las tres comprobaciones de anchura y resuelve el criterio adaptable pendiente (40/40 acumuladas, sin sumar las tres comprobaciones como criterios nuevos). La prueba estructural no mide geometría; la comprobación real en WebKit acredita el comportamiento observado.
- F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`). F.C cerrada oficialmente (`55998f5`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). No se certifica preparación pública ni se alteran mejoras aplazadas.

### 6.5.F.3 bis — UX-08 (6.5.F): Comparaciones contextuales por juego

- Propuesta aprobada el 2026-12-24; implementación acreditada el 2026-12-26. Retirados acceso, contador y destino global de Comparaciones del sidebar; las comparaciones de juegos instalados se consultan en Pruebas del juego. En Juegos no detectados, las fichas históricas admiten grabaciones o comparaciones, incluso sin grabaciones, con identidad segura y estado NoEncontrado. NoEncontrado no acredita desinstalación física. Rust determina la cobertura por IDs; el frontend no reconstruye identidad.
- «Comparaciones sin ficha» aparece cuando quedan IDs sin ruta contextual acreditada; ante error de inventario se ofrece recuperación explícita sin atribuir identidades. `DashboardView` se reutiliza solo en contexto histórico o excepcional. Borrado individual conservado; borrado global en Mi biblioteca → Gestión de datos, con confirmación, sin borrar grabaciones ni perfiles. Su futura reubicación en Configuración queda como criterio de continuidad, no implementación aprobada ni ampliación de MF-002. Sin cambios de persistencia ni del motor de comparación.
- A.1/A.2.1: auditoría y diseño; B.1/R1: retirada transitoria del acceso lateral y corrección de mocks incompletos. B.2/R1: retirada del acceso provisional, cobertura histórica y corrección de regresión INC-08.R13, conservando el contexto histórico, guardas de cambios pendientes y retornos. INC-08.R13 intacta y superada; no se reabren fases anteriores.
- Producción `2b7767e1d354becb28ffe0a518bb03544a8249e3` (base `7ebdf7e`, 21 archivos, +829/−275); CI verde comunicada por el propietario. Evidencia final `6.5.F.3-bis.B.2.R1-integracion.zip`, SHA-256 `00c260dffa8b5362092c7b9dbbb964402c12a172744317d76e4362d8e4d52fb0`. Auditoría independiente favorable; frontend 2448/2448 en 100 archivos (569/569 focalizadas), Rust 2266 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado), 4/4 específicas UX-08; TypeScript, build y Clippy estricto RC=0, npm audit 0 vulnerabilidades, cargo audit RC=0 con 7 avisos permitidos. Sin excepciones frontend no controladas.
- VR-UX08-B1 7/7 y VR-UX08-B2 10/10 comunicadas por el propietario (17/17 acumuladas en dos etapas); capturas de la vista histórica y excepcional acreditan tres comparaciones conservadas de Deskrawl sin ficha disponible acreditada, no la causa de esa ausencia. Confirmación de borrado global cancelada; no se exige borrado real. Las pruebas Docker con fixtures no sustituyen validación real ni acreditan cobertura universal. Sin nuevas pruebas en este cierre documental. UX-08 de 6.5.F no es UX-08 de 6.4.D.
- F.3 bis cerrada oficialmente (`e6b169c`), con CI verde confirmada por el propietario. F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`). F.C cerrada oficialmente (`55998f5`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). Mejoras futuras no autorizadas para implementación: MF-001 integrada en MF-004; MF-002, MF-003 y MF-004 pendientes de estudio. Política global de mínimo privilegio obligatoria según `docs/MEJORAS_FUTURAS.md`.

**6.5.F.1 — UX-01 y UX-04: acreditación técnica (2026-12-24).** Producción `af938c62e290d05f38740fde33b99ae4e1768d03`, publicada en main con CI verde confirmada por el propietario. Auditoría independiente favorable; 56/56 pruebas focalizadas (incluidas en las 2421/2421 de frontend), TypeScript y build correctos. VR-F1.1 8/8 y VR-F1.2 5/5 en CachyOS, comunicadas por el propietario y capturas revisadas. Cierre oficial acreditado mediante `cb5855a`, publicado y con CI verde confirmada por el propietario. No se certifica preparación pública.

| Subbloque | Alcance y estado |
|---|---|
| F.0 | Evaluación, auditoría y plan aprobados |
| F.1 | UX-01 y UX-04: cerradas oficialmente (`cb5855a`) |
| F.2 | UX-02 y UX-03: cerradas oficialmente (`5bc2bf2`); B3 validada (8/8) |
| F.3 | UX-07: cerrada oficialmente (`543a854`) |
| F.3 bis | UX-08 (6.5.F): cerrada oficialmente (`e6b169c`) |
| F.4 | UX-05: cerrada oficialmente (`5ad8129`) |
| F.5 | UX-06: cerrada oficialmente (`6541810`) |
| F.C | Validación final acreditada; CI documental pendiente |

F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); F.C cerrada oficialmente (`55998f5`). No ampliar alcance a MF-001–004, DEP-01–04, F19.1/F19.6 ni residual de INC-03. 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera).

> **6.5.E CERRADA OFICIALMENTE el 2026-12-24.** Commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**. ChatGPT aprueba oficialmente el cierre global tras la auditoría independiente favorable de 6.5.E.C. **6.5.E.2 evaluada y descartada por innecesariedad técnica, sin implementación** (matriz E2-A01–E2-A08: 8/8). 6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); la última actuación evaluada es 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera). MF-001 integrada en MF-004; MF-002–004 registradas como propuestas futuras, sin autorización de implementación. No se certifica la preparación pública.

> **6.5.E.1: CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, `docs: consolidar cierre técnico de 6.5.E.1 e INC-09`, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow **Verificación #58**, 2 min 56 s; auditoría documental R1 aprobada). Evaluación de cierre 2026-12-23: matriz **E1-01–E1-12 (12/12) conforme**; validación real integrada **VR-E1 8/8** (2026-12-23, CachyOS, base `36e3807`, propietario); auditorías independientes favorables de `/tmp/6.5.E.1-evaluacion-residual.zip` (SHA-256 `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`) y `/tmp/6.5.E.1-cobertura-residual.zip` (SHA-256 `dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`); validación automatizada previa sobre la base `36e3807` (no reejecutada ahora): Rust 2263 superadas / 0 fallidas / 36 ignoradas (2, 4 y paralelismo predeterminado), frontend 2421, total 4684; CI verde confirmada por el propietario. **INC-09: CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario; prioridad baja; una pulsación de `Shift+F2` con dos juegos abiertos → dos CSV independientes, ~177 ms de separación entre nacimientos; sin duplicación, pérdida ni atribución incorrecta acreditadas; MangoHud no investigado; criterio funcional aprobado: un juego bajo condiciones controladas; ejecución/grabación simultánea de varios juegos no representativa ni requisito; se conservan integridad de datos y atribución correcta). **INC-03 permanece abierta con todo su alcance residual aplazado hasta la futura reincorporación de lanzadores externos** (no bloquea el avance dentro del alcance público exclusivo de Steam; no se declara resuelta). **INC-05 CERRADA OFICIALMENTE el 2026-12-23** (commit de producción **`c1f11a7`** y cierre documental **`36e3807`**, ambos publicados en `main`, sincronizados con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente INC-05.C.3 aprobada y validación real INC-05.D **8/8** del propietario; no queda ninguna formalización documental pendiente). **PUB-STEAM.3: CERRADA OFICIALMENTE el 2026-12-23** (CI verde de `6bf19d8` confirmada por el propietario; VR-01–VR-04 32/32). **INC-04: CERRADA OFICIALMENTE el 2026-12-23 por no reproducción** (commit de evaluación `5b8565e`, CI verde confirmada por el propietario; 14/14 comprobaciones reales; auditoría documental INC-04.E.2 aprobada). **INC-07 no se reabre.** **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); DEP-01 a DEP-04 pendientes; F19.1 y F19.6 aplazadas; MF-001, MF-002 y MF-003 sin autorización de implementación**. No se certifica la preparación pública. Las referencias anteriores a resultado parcial, evaluación pendiente, publicación pendiente o fase abierta describen el estado histórico previo a esta actualización.

Este documento existe para que una sesión nueva recupere los requisitos sin depender del
historial de conversación. **Nada de lo de aquí está implementado salvo donde se diga
explícitamente.** Registrar una propuesta no es autorización para hacerla.

Estado a fecha de este documento: subfases 1–5.1, 5.2 y 5.3 cerradas. **5.4 queda funcional y
técnicamente completada**: 5.4.0, **5.4.1** y **5.4.2 cerrada en A–E**; **5.4.3**: A, B.1–B.4 y
**C.1.A–C.1.D cerradas** (C.1.D.5 consolidó la documentación). Queda pendiente **solo** la
aceptación final y el CI del commit de consolidación.

**6.5.E.0 (auditoría de escáneres) está CERRADA** el **2026-12-13**: commit de consolidación
**`6a83ea7`**, publicado y con **CI remoto verde** confirmado por el propietario; cierre
documental definitivo `bb7883b` (CI verde acreditado por el propietario). **F19.2,
F19.3, F19.4, F19.5 y F19.7 quedaron cerradas** dentro del alcance aprobado. **F19.1 y F19.6
quedan aplazadas** por decisión del propietario y **no están corregidas**. **6.5.E: CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`, publicado en `main`, sincronizado con `origin/main` y con CI verde confirmada por el propietario; véase §6.5.E vigente más abajo): **6.5.E.1 CERRADA OFICIALMENTE el
2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**,
publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**;
matriz E1-01–E1-12 12/12 conforme; VR-E1 8/8; auditorías independientes favorables; auditoría
documental R1 aprobada); **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto
acreditado en Thoriapp** (mismo commit `478ab5c`); **INC-06** con aceptación técnica local y
real, **CERRADA oficialmente el 2026-12-15** con el commit de consolidación `20e86e5` (push del
propietario y CI remoto verde); **INC-08 CERRADA oficialmente el 2026-12-16** con el commit de
consolidación `c19285c` (push del propietario y CI remoto verde); **INC-01 RESUELTA** técnica
y funcionalmente y consolidada en **`2fbe44a`** (push del propietario y **CI remoto verde
confirmado por el propietario**); **cierre documental definitivo de INC-01 publicado en
`6ce15ea`**; **INC-02 CERRADA oficialmente**: resuelta técnica y funcionalmente y consolidada en **`fd97dd8`**
(`fix: corregir la continuidad de sesiones de ejecución (INC-02)`), push del propietario y
**CI remoto verde confirmado por el propietario**; **cierre documental de INC-02 publicado en
`c721217`**; **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)**. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).**
**6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**; 6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera).
**INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación **`95f9ff9`**, publicado
en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**;
certificación de cierre oficial de ChatGPT el 2026-12-23): es la **intervención cerrada oficialmente antes de PUB-STEAM.3** y no se reabre; **PUB-STEAM.2.C permanece cerrado oficialmente**. **No autorizar
automáticamente ninguna implementación.**

**La validación empírica de la metodología estadística designada como C–F está aplazada por
decisión expresa** del usuario y ChatGPT. Ese aplazamiento **deja de bloquear** el cierre
funcional y técnico de la fase 5, pero **no acredita la validez empírica de la metodología con
juegos reales** ni declara C–F ejecutada o validada. Su definición, criterios de aceptación y
ejecución deberán resolverse **antes de la distribución pública de Thoriapp en la fase 10**, o
antes si afecta a contratos funcionales o interpretativos necesarios para otras fases. **La
definición desglosada de cada letra no consta en el repositorio** y aquí no se inventa.

**Estado histórico superado:** en aquel momento las fases 6 a 10 no estaban empezadas. Véase cabecera vigente.

> **Registro histórico del cierre de 5.3 con una limitación conocida.** El observador era experimental y opcional,
> apagado por defecto (política sustituida en 8.D). Validado individualmente en Steam, Heroic, Heronite y Lutris, y en
> simultáneo en Steam + Steam y Lutris + Steam. La simultaneidad **Heroic + Heronite** no está
> garantizada; la causa exacta no está demostrada y la incidencia queda aplazada, **sin
> bloquear 5.4**. Reabrirla exige una captura nueva del diagnóstico en ese escenario: los
> registros existentes no bastan.

## Frontera entre 5.4 y la fase 6

La fase 6 se decidió que sea **un rediseño integral de la experiencia de usuario**, no una
limpieza estética. Eso obliga a separar con nitidez qué es fiabilidad de datos y qué es
presentación, porque lo primero no puede plegarse a lo segundo.

### Reservado para 5.4 — fiabilidad de los datos

> **Estado tras C.1.D.5.** Los cuatro sub-bloques que siguen constan **cerrados** con commit y
> CI verde acreditados: C.1.D.1.C `320d364`, C.1.D.2 `1424900`, C.1.D.3 `23a5026` y C.1.D.4
> `5071755`. Los textos se conservan como registro de lo que se **pidió** en cada uno; los
> puntos que cada bloque dejó fuera de su alcance siguen registrados en `STATUS.md`.

**Sub-bloques de C.1.D — cerrados** (registro de los requisitos que los originaron):

- **C.1.D.1.C** — auditar persistencia y recuperación del watcher; evaluar la preferencia de
  activar por defecto el guardado automático sin provocar importaciones iniciales inesperadas;
  discrepancia entre la duración mostrada por Thoriapp y una configuración de MangoHud
  modificada externamente; indicador de grabación ausente en el diseño horizontal de MangoHud
  (observado en 0.8.4-1+; **no imponer un diseño al usuario**).
- **C.1.D.2** — eliminar comparaciones automáticas y avisos de identidad derivados de
  comparaciones no solicitadas. **Implementada** (selector unificado compartido por Benchmarks
  y PruebasJuego, evaluación solo bajo demanda, despacho 1+1 / grupos, guardado de la
  confirmación exacta presentada, correcciones F1 y F3). **Implementada y validada
  funcionalmente**: F1 y F3 validados visualmente en CachyOS (F3 el 05/12/2026, con selección
  1+2, botón habilitado y el mensaje correcto sin evaluación automática). **Cerrada** en
  `1424900` con CI verde. Ver `STATUS.md`.
- **C.1.D.3 — detalle individual de una grabación.** **Cerrada** en `23a5026` con auditoría,
  validación real y CI verde; ver `STATUS.md` §5.4.3.C.1.D.3. Ficha de **una** grabación, accesible
  desde el historial de Benchmarks, las «Pruebas del juego» y **ambos** participantes de una
  comparación guardada. La frontera con D.4 es deliberada: **D.3 enseña lo que consta de una
  grabación** (identidad, métricas guardadas, muestras y metodología, configuración y hardware
  registrados, trazabilidad, notas completas) **sin tocar `saved_at` ni el orden del listado**;
  eso, con la guía rápida, es D.4.
- **D.4** — claridad de identidad pendiente y numeración histórica; revisión de avisos
  de guardado y errores demasiado técnicos; puntuación redundante en el aviso de guardado con
  expulsión y comando no registrado. **D.4 recoge además** (trasladado desde C.1.D.2): la
  fecha que se muestra en «Mis pruebas» es la de la grabación candidata
  (`comparison.test.timestamp`), no la del guardado (`saved_at`, que existe y está bien
  escrito pero no se consume), y de ahí el orden del listado y el «última hace N días»; y la
  guía rápida reservada a esa fase.

Todo esto toca **cómo se mide y qué se puede afirmar**, no cómo se pinta:

1. **Fiabilidad estadística**: tamaños de muestra, dispersión, cuándo una serie de pruebas
   justifica una conclusión.
2. **Identificación de diferencias reales de hardware**: hoy dos nombres de la misma GPU
   (`AMD Radeon RX 6600` y `RADV NAVI23`) producen una diferencia de hardware falsa.
3. **Distinción entre muestras periódicas y frames**: MangoHud muestrea a intervalos; una
   muestra no es un fotograma. Hoy se usa «frames» para las dos cosas.
4. **Diagnóstico de shaders basado en evidencias**: hoy se afirma la causa sin evidencia
   suficiente. Debe presentarse como hipótesis cuando no la haya.
5. **Coherencia de las conclusiones**: la misma regla en todas las pantallas.
6. **Márgenes de ruido e incertidumbre**: hoy existe `noise_percent`, pero falta revisar si
   los márgenes son coherentes con las muestras reales.

**Restricción vigente**: las fórmulas estadísticas actuales **no se tocan** hasta que 5.4 se
autorice expresamente, y entonces se versiona la metodología para no romper el histórico.

### Reservado para la fase 6 — presentación, navegación, usabilidad y automatización

Recogido en la sección siguiente.

### Estado de la fase 6

- **6.1 y 6.2 — cerradas** (estructura y sistema de diseño / contraste y escala tipográfica).
- **6.3 — layout y navegación: CERRADA.** Validada en el equipo, con commit y CI verde.
  Resolvió el **marco** de la fase, no su contenido: padding adaptable en `App.tsx`
  (`p-4 lg:p-6 xl:p-8`), ancho fluido en Benchmarks y Mis pruebas, eliminación del padding
  duplicado de `DashboardView`, icono `Activity` para Benchmarks y aclaración del subtítulo
  del observador. Detalle y evidencias en `STATUS.md` §6.3. **No rediseñó ninguna pantalla
  individual.**
- **6.4.A — CERRADA.** Validada en el equipo, con commit y CI verde. Resolvió el **interior**
  de Biblioteca y de la ficha: zona de control única en los filtros, anchura contenida y
  rejilla adaptable conservadas, jerarquía y densidad de la ficha, reducción de halos y de
  dimensiones de controles, eliminación de la redundancia visual de parámetros AMD (solo
  presentación) y retirada de la prop muerta `activeParts`. Añadió F01 (estados vacíos
  diferenciados), F02 (comentario obsoleto), F03 (`z-50` en el aviso flotante) y aceptó F04
  sin cambios adicionales. Detalle y evidencias en `STATUS.md` §6.4.A. **No rediseñó la
  navegación ni tocó Rust.**
- **6.4.C — Benchmarks (UX/UI): implementación y validación real completadas (45/45:
  33 anteriores + 7 funcionales + 1 de desplazamiento + 4 finales); pendiente de commit
  selectivo y push del usuario, CI verde y cierre oficial.** No se declara cerrada
  oficialmente. Resolvió el
  **interior** de Benchmarks sin tocar la navegación global: compactación del formulario de
  grabación, eliminación del scroll interno del historial (queda el scroll principal),
  distribución adaptable en tres escalones, tipografía conforme al sistema, guía rápida
  plegable y accesible, y uniformidad del selector de grupos (conservado sin cambios respecto
  a HEAD). Añadió F01–F05, F01-A, UX-01/UX-02 (panel «Comando» explícito, validado) y
  UX-03 a UX-06 (compactación de tarjetas, índices distinguibles, interruptores unificados y
  valor técnico destacado, con aprobación visual del usuario) y UX-07 (acciones de Steam con
  nombres que dicen qué hacen). Detalle y evidencias en `STATUS.md` §6.4.C. **No tocó
  Rust, IPC, hooks, persistencia ni comparaciones.**
- **6.4.B — identidad de perfiles e integridad: CERRADA.** HEAD de cierre `21c07a5`, CI en
  verde y repositorio limpio. Resolvió la identidad de perfiles acreditada por Rust, la
  persistencia versionada y la gestión de perfiles (F19–F33, O01, IPC-01–03 y F31-A). Detalle
  y evidencias en `STATUS.md` §6.4.B.
- **6.4.D — Benchmarks: datos, terminología y jerarquía: implementación, validación real y
  auditoría aceptadas técnica, funcional y visualmente; pendiente de commit selectivo y push
  del usuario, CI final y cierre oficial.** No se declara cerrada oficialmente y **no se
  documenta CI verde: no hay evidencia**. Resolvió el **interior** de Benchmarks, Comparaciones
  y el detalle de grabación sin tocar Rust: jerarquía de métricas y barras alineadas, cambio
  observado diferenciado del veredicto (con verde/rojo suaves **solo descriptivos**), botón
  «Guardar comparación» compacto, detalles grupales desplegables, renombrado visible de «Mis
  pruebas» a «Comparaciones» con el **identificador interno de navegación conservado**, listado
  centrado, acciones nativas de abrir y eliminar, tarjetas guardadas sin elementos competitivos
  y con series plata/violeta, `soloRegistrado` explícito en ambas configuraciones históricas
  (sin consultar sesiones vivas), y cabeceras desplegables con superficie pulsable completa y
  hover coherente. Añadió F01 (distribución compacta del equipo, aceptada por validación
  visual), F02 (orientación desconocida ⇒ neutro), F03 (resumen dentro del botón) y F04
  (`--card-hover` en «Configuración registrada»). Detalle y evidencias en `STATUS.md` §6.4.D.
  **No tocó Rust, IPC, persistencia, metodología, umbrales, dependencias ni versión.**

### Estado de 6.5.E.0 — Auditoría de escáneres (F19.x)

**6.5.E.0 está CERRADA** el **2026-12-13**, con el commit de consolidación **`6a83ea7`**
publicado y **CI remoto verde** confirmado por el propietario (cierre documental definitivo
`bb7883b`, CI verde acreditado por el propietario). Las intervenciones del alcance
aprobado están cerradas; **F19.1 y F19.6 quedan aplazadas**, sin corregir.

| Intervención | Estado |
|---|---|
| **F19.2** — Amazon y Sideload: propagación de errores | **Cerrada en el alcance aprobado** (consolidación `6e32479`). |
| **F19.3** — Steam: acceso frente a ausencia; VDF | **Cerrada en el alcance aprobado** (consolidación `0c7752a`). Auditoría r2 aprobada. |
| **F19.4** — Heronite: estados de ausencia/instalación | **Cerrada en el alcance aprobado** (consolidación `fdf7170`). **Validación real del propietario 11/11.** |
| **F19.6** — Doble escaneo externo en `refresh_library` | **APLAZADA** por decisión del propietario hasta después de publicar. **Defecto no corregido.** |
| **F19.7** — Contador de desinstalados de Heronite | **Cerrada en el alcance aprobado** (consolidación `389bf32`). **Validación real del propietario 12/12.** |
| **F19.1** — Heroic y Lutris: instalaciones simultáneas | **APLAZADA** por decisión del propietario hasta después de la primera publicación. **Defecto no corregido**; dos diseños **rechazados por el auditor**. |
| **F19.5** — Advertencias de elementos sin utilizar | **Cerrada en el alcance aprobado** (consolidación `e733803`). |

**Deudas abiertas:** **F19.1 y F19.6** (aplazadas, defectos no corregidos) y **DEP-01 a
DEP-04** (dependencias), pendientes **antes de la distribución pública**. **6.5.E: CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`, CI verde confirmada por el propietario)
(véase §6.5.E vigente más abajo).

### Estado de 6.5.E — 6.5.E.1, INC-06, INC-08, INC-01 e INC-02 (vigente)

**6.5.E: CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre `8df3123`, publicado en `main`, sincronizado con `origin/main` y con CI verde confirmada por el propietario).

El objetivo «Juegos no instalados y datos conservados» está satisfecho dentro del soporte exclusivo de Steam. El propietario autorizó el 2026-12-24 el descarte de 6.5.E.2 sin implementación y la consolidación 6.5.E.C (véase STATUS.md §6.5.E.C). E.2 se conserva como referencia histórica, no como fase pendiente. La última actuación evaluada es 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera). 6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). Las propuestas MF-001–004 figuran en `docs/MEJORAS_FUTURAS.md` (MF-001 integrada en MF-004), sin fase ni compromiso de implementación.

- **6.5.E.1 — Biblioteca histórica**: **CERRADA OFICIALMENTE el 2026-12-23** (commit de
  consolidación documental y acreditación del cierre **`478ab5c`**, publicado en `main`,
  sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow
  Verificación #58, 2 min 56 s; auditoría documental R1 aprobada). **Implementada** y auditada
  (r1, r2). Selección e
  identidad bajo autoridad de Rust; lectura histórica por ids exactos, sin recorte
  (`trim_history`) ni modificación de las grabaciones persistidas (el lector común puede crear
  copias defensivas de archivos corruptos vía `copiar_danado`: no se afirma ausencia absoluta de
  efectos sobre el sistema de archivos ante corrupción); conservación de grabaciones históricas
  por encima del límite habitual; propagación de errores; tratamiento conservador de duplicados
  e identificadores ausentes; protección frente a respuestas asíncronas obsoletas; vista
  histórica separada de las acciones de juegos instalados; Rust conserva la autoridad sobre
  identidad y pertenencia.
  **Estado: CERRADA OFICIALMENTE el 2026-12-23** (evaluación de cierre 2026-12-23). **Matriz E1-01–E1-12 (12/12)
  conforme** (anclas de evaluación definidas por ChatGPT; no son criterios originales
  numerados); **validación real integrada VR-E1 8/8** (2026-12-23, CachyOS, base `36e3807`,
  propietario; comunicación directa a ChatGPT, sin capturas ni registros inventados);
  validación automatizada previa sobre la base `36e3807` (no reejecutada): Rust 2263 superadas /
  0 fallidas / 36 ignoradas (2, 4 y paralelismo predeterminado), frontend 2421, total 4684; CI
  verde confirmada por el propietario. Paquetes auditados:
  `/tmp/6.5.E.1-evaluacion-residual.zip` (361211 bytes, SHA-256
  `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`) y
  `/tmp/6.5.E.1-cobertura-residual.zip` (510690 bytes, SHA-256
  `dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`), ambos favorables con
  observaciones no bloqueantes. Precisión conservada: la prueba existente de petición vacía no
  acredita específicamente una petición vacía con archivo corrupto; la cobertura de errores de
  permisos existe en el lector común mediante `s51_archivo_sin_permisos_es_error_no_lista_vacia`.
  **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**. **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (`8df3123`). **INC-03 permanece abierta con todo su
  alcance residual aplazado** (no bloquea el avance dentro del alcance público exclusivo de
  Steam).
- **INC-06 — Reescaneo integral de la biblioteca**: **CERRADA oficialmente el 2026-12-15**
  con el commit de consolidación **`20e86e5`** (`feat: implementar biblioteca histórica y
  consolidar reescaneo integral INC-06`), push del propietario y **CI remoto verde**
  confirmado por el propietario; validación técnica, real y documental aprobadas; 21 archivos
  consolidados. Bloques A, B.1, B.2 (con r1/r2), C.1 (con r1 y revisión r2, compatibilidad con
  Heronite 2.2.0), C.2 (validación real del propietario), C.3 (validación integral local),
  C.4 (consolidación auditada), C.5 (consolidación documental) y C.6 (cierre oficial).
  Detalle en `STATUS.md` §INC-06.
- **INC-01 — Diálogo de cambios pendientes: guardar y continuar**: **CERRADA oficialmente**:
  consolidada en **`2fbe44a`** (`fix: resolver INC-01 y unificar guardado y aislamiento del
  foco`), push del propietario y **CI remoto verde** confirmado por el propietario; validación
  real definitiva **G.11 9/9**; **47 regresiones `[INC-01.Rxx]`**; auditoría integral
  aprobada; **cierre documental definitivo `6ce15ea`** (publicado). Detalle en `STATUS.md`
  §INC-01.
- **INC-02 — Continuidad de sesiones de ejecución**: **RESUELTA técnica y funcionalmente** y
  **consolidada en `fd97dd8`** (`fix: corregir la continuidad de sesiones de ejecución
  (INC-02)`), push del propietario y **CI remoto verde confirmado por el propietario**;
  reproducción real del defecto con **Path of Exile 2** (sesiones de ejecuciones anteriores
  que permanecían abiertas: se confundía identidad del juego con continuidad de una ejecución
  concreta); continuidad basada en identidad compatible **y** coincidencia acreditada del
  árbol de ejecución; conservación del tratamiento de ausencias y cierre tras las pasadas
  correspondientes; protección de sesiones insertadas concurrentemente; tratamiento
  conservador de relaciones ambiguas (sin publicación positiva, adopción ni cierre indebido;
  exclusión temporal de los grupos ambiguos de la creación de sesiones); pérdida global de
  visibilidad conservada; sin cambios en esquema, IPC, frontend, asociación de grabaciones ni
  autoridad de Rust. **Único archivo de código modificado: `src-tauri/src/sessions_service.rs`**
  (1649 inserciones, 178 eliminaciones); **nueve nuevas pruebas Rust**; **131 pruebas** en
  `pruebas_reparacion_transaccional`; auditorías externas de código y evidencias aprobadas;
  **validación real 9/9** (E.00–E.08; Path of Exile 2 y PlateUp!; complementaria con
  Heronite: Slay the Spire 2); validación integral: frontend 2384, Rust 2149 superadas / 0
  fallidas / 33 ignoradas (2, 4 y predeterminado), total **4533** distintas. **Cierre
  documental publicado en `c721217`**. Detalle en `STATUS.md`
  §INC-02.
- **Incidencias pendientes, no resueltas**: INC-03 (detección y grabaciones de Dungeons And
  Dynasties; **abierta con alcance residual aplazado hasta la futura reincorporación de
  lanzadores externos**; no se declara resuelta; se conservan evidencias de diagnóstico,
  defectos concretos no corregidos, contaminación de proceso acreditada históricamente,
  limitaciones de la atribución heurística, diseños estudiados y no implementados INC-03.C.1–C.5
  y ausencia de esquema v2; al reincorporar lanzadores externos, reevaluar catálogo, observador
  e identidad) e **INC-09 — recogida automática, prioridad baja: CERRADA OFICIALMENTE el 2026-12-23 por
  ausencia de defecto acreditado en Thoriapp** (commit de consolidación documental y
  acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario;
  una pulsación de `Shift+F2` con dos juegos abiertos → dos CSV independientes, ~177 ms de
  separación entre nacimientos; sin duplicación, pérdida ni atribución incorrecta acreditadas;
  MangoHud no investigado; criterio funcional aprobado: un juego bajo condiciones controladas;
  ejecución/grabación simultánea de varios juegos no representativa ni requisito; se conservan
  integridad de datos y atribución correcta; sin gestión avanzada de grabaciones simultáneas,
  sin descarte automático y sin restricciones artificiales). **INC-05 — portadas
  históricas y nombre visible: CERRADA OFICIALMENTE el 2026-12-23** (commit de producción
  **`c1f11a7`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por
  el propietario**; auditoría independiente INC-05.C.3 aprobada; validación automatizada 2263
  Rust / 2421 Vitest / Clippy / tsc / build, `npm audit` 0 vulnerabilidades y validación real
  INC-05.D **8/8** del propietario el 2026-12-23 con Deskrawl, AppID 4623570; sin dependencias
  nuevas, sin migraciones y sin modificaciones retrospectivas de datos; documentación de cierre
  consolidada en el commit `36e3807` (`docs: cerrar oficialmente INC-05 y consolidar traspaso`),
  publicado y con CI verde confirmada por el propietario; no queda ninguna formalización
  documental pendiente; véase `STATUS.md` §INC-05). **INC-04 —
  exclusión de juegos instalados de la biblioteca histórica: CERRADA OFICIALMENTE el
  2026-12-23 por no reproducción del defecto original en la implementación vigente**
  (auditoría estática independiente de ChatGPT INC-04.A.2 + validación real del propietario
  INC-04.A.3 6/6 e INC-04.A.4 8/8 = **14/14**; sin modificación del código de producción; sin
  causa raíz original demostrada; sin atribuir la desaparición del defecto a ningún commit
  concreto; auditoría documental INC-04.E.2 aprobada; commit de evaluación **`5b8565e`**,
  publicado y con **CI verde confirmada por el propietario**; véase `STATUS.md` §INC-04).
  **INC-05 no se reabre.**
  **INC-07 — atribución de grabaciones sin identidad acreditada: CERRADA OFICIALMENTE el
  2026-12-23** (commit de consolidación **`95f9ff9`**, publicado en `main`, sincronizado con
  `origin/main`, **CI verde confirmada por el propietario**; certificación de cierre oficial de
  ChatGPT el 2026-12-23): **intervención cerrada oficialmente antes de PUB-STEAM.3**; no se reabre. Historia
  conservada: el intento D0 fue rechazado y retirado; un arreglo localizado posterior pasó las
  pruebas automáticas pero **falló en la validación real** y fue revertido por el propietario
  con `git restore`, sin commit; su causa exacta no está demostrada. La rectificación
  estructural conserva la **evidencia contextual del ejecutable**, **excluye ejecutables del
  sistema** como representantes ilegítimos y aplica **selección contextual conservadora bajo
  Wine**, sin cambios en persistencia ni IPC; validación integral Rust 2247 superadas / 0
  fallidas / 36 ignoradas (2, 4 y paralelismo predeterminado); validación real auditada por
  ChatGPT V01–V03 (117 registros, seis grabaciones acreditadas de seis, cero errores de
  persistencia, defecto original no reproducido). **MF-001** (diagnóstico avanzado de las causas
  de stuttering) sigue como **mejora futura** en `docs/MEJORAS_FUTURAS.md`, sin compromiso.
- **INC-08 — Navegación desde la biblioteca histórica**: **CERRADA oficialmente el
  2026-12-16** con el commit de consolidación **`c19285c`** (`fix: corregir navegación desde la
  biblioteca histórica (INC-08)`), push del propietario y **CI remoto verde** confirmado por el
  propietario; diagnóstico, diseño, implementación y auditoría externa aprobados; validación
  técnica integral aprobada; validación real **7/7** (V01–V07); **18 regresiones
  `[INC-08.Rxx]`**; frontend 99 archivos / 2301 pruebas; Rust 2140 superadas, 33 ignoradas y cero
  fallos (2, 4 y paralelismo predeterminado); TypeScript, build, Clippy y `git diff --check`
  satisfactorios; `npm audit --omit=dev` 0; `cargo audit` 7 advertencias conocidas. Detalle y
  reservas de auditoría en `STATUS.md` §INC-08.
- **Última intervención evaluada:** **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**. **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (`8df3123`). Véase §PUB-STEAM.3. **INC-07
  CERRADA OFICIALMENTE el 2026-12-23** (`95f9ff9`, **CI verde confirmada por el propietario**):
  **intervención cerrada oficialmente antes de PUB-STEAM.3**; no se reabre. **No autorizar automáticamente
  ninguna implementación** ni iniciar F.3 antes del cierre de F.2. **INC-03 sigue
  abierta con todo su alcance residual aplazado** (no cerrada). **INC-09 CERRADA OFICIALMENTE el
  2026-12-23** (commit `478ab5c`, publicado y con CI verde confirmada por el propietario).
  **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, publicado y con CI verde
  confirmada por el propietario).
- **6.5.E.2 descartada por innecesariedad técnica, sin implementación**. **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera).**
- **F19.1 y F19.6 continúan aplazadas** y **DEP-01 a DEP-04 permanecen abiertas**.

### Estado de PUB-STEAM — soporte público exclusivo de Steam (vigente)

**Decisión de producto:** la primera publicación pública de Thoriapp **soporta exclusivamente
Steam**. **Heroic, Lutris y Heronite quedan temporalmente deshabilitados**, conservando sus
implementaciones, pruebas, documentación técnica y datos históricos. **No se eliminan
integraciones ni se migran formatos persistidos.** Su reincorporación será **individual**,
después de resolver sus incidencias y completar validación técnica y real. La **política
central reside en Rust** (`launchers.rs::LANZADORES_SOPORTADOS`) y **no existe opción de usuario**
para reactivar lanzadores deshabilitados.

| Intervención | Contenido | Estado |
|---|---|---|
| **PUB-STEAM.1 y 1.B** | Auditoría y diseño | Estudiado |
| **PUB-STEAM.2.A** | Política de soporte y fronteras de escaneo (`LANZADORES_SOPORTADOS`, `EstadoDeFuente::Deshabilitado`, `espacios_afirmables`) | Implementado y validado localmente |
| **PUB-STEAM.2.A.1** | Correcciones de auditoría: catálogo (`leer_de_las_fuentes_en`), inventario activo (`useLibrary.ts`) y propagación de política (`scan_all_launchers_segun`) | Implementado y validado localmente |
| **PUB-STEAM.2.A.2** | Garantía de cobertura de fuentes deshabilitadas (`tiene_deshabilitadas`, `consulta_de_biblioteca_con`) | Implementado y validado localmente |
| **PUB-STEAM.2.A.3** | Auditoría externa consolidada favorable (ZIP `/tmp/thoriapp-PUB-STEAM.2.A.3-auditoria.zip`) | Auditoría favorable |
| **PUB-STEAM.2.A.4** | Consolidación documental | Documentado |
| **PUB-STEAM.2.A.5** | **Cierre oficial documental** de PUB-STEAM.2.A | Cerrado (documentación) |
| **PUB-STEAM.2.B (S.1.R1)** | Frontera Steam del observador en `sessions_service.rs` (creación, continuidad, refresco); clasificación heurística (un AppID positivo puede determinar Steam si no hay indicios externos); no exige `SteamClientLaunch`; exclusión de política no es ausencia; 15 pruebas nuevas; +934/−4 | **Implementado y validado localmente; consolidado `c52f8d6`** (CI remoto verde) |
| **PUB-STEAM.2.C** | Adaptación de interfaz: filtros de plataforma derivados de `fuentesSoportadas` (ocultos con una sola fuente o ninguna); filtro efectivo en `App` antes de filtrar (fallback a `all`); `vacioConfirmado` sobre la biblioteca soportada; mensaje de vacío adaptado; seis archivos frontend, sin Rust (+560/−55) | **Implementado y validado técnicamente; consolidado `0138bc3`** (CI remoto verde); validación real del propietario 8/8; consolidación documental publicada en `ed1354b` con **CI documental verde confirmada por el propietario**: **OFICIALMENTE CERRADA**, subbloque PUB-STEAM cerrado antes de PUB-STEAM.3 |
| **PUB-STEAM.3** | Validación real integral y CI | **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** C.1–C.8 conformes en el alcance evaluado. La ronda de 2026-12-22 con resultado parcial y «PUB-STEAM.3 permanece ABIERTO» es estado histórico superado. |

**Estado: PUB-STEAM.2.A OFICIALMENTE CERRADO en su alcance técnico** el 2026-12-20: commit de
consolidación **`ac1ed7e9d35edab1d9471144e5ed37a93ec2d58e`** (`feat: consolidar PUB-STEAM.2.A y
limitar el soporte inicial a Steam`), realizado y publicado por el propietario, con **CI remoto
verde confirmado por el propietario**. 17 archivos consolidados (8 de código/pruebas + 9
documentos). **Alcance:** política centralizada de soporte en Rust
(`launchers.rs::LANZADORES_SOPORTADOS` = `&["steam"]`); **Steam como único lanzador con soporte
activo previsto para la primera versión pública**; implementaciones y pruebas de Lutris,
Heroic y Heronite **conservadas**; datos históricos externos **conservados**; **sin cambios de
esquema ni migraciones** (ningún formato persistido cambia; `SESSIONS_SCHEMA_VERSION` no
cambia). **No se declara preparada la primera versión pública.**

**Resultados de validación local (2.A):** Rust **2183 superadas, 0 fallidas, 33 ignoradas**
(validado con 2 hilos, 4 hilos y paralelismo predeterminado); frontend **2392 pruebas en 100
archivos**; total **4575 pruebas**. Clippy, TypeScript, build y auditorías con **RC=0** según
las evidencias disponibles. `npm ci --include=dev` con caché global del entorno **RC=243**
(EACCES); con caché alternativa **RC=0**. **DEP-01 reproducida**: `npm ci` notifica seis
vulnerabilidades (2 moderate, 4 critical) frente a cero en `npm audit --omit=dev`.
**DEP-02 a DEP-04 abiertas.**

**PUB-STEAM.2.B — frontera Steam del observador (S.1.R1).** **CERRADA en su alcance técnico el
2026-12-21**, commit de consolidación **`c52f8d6f612d769f2bdc982acd4d7c509f2ab954`**, publicado
en `main` con **CI remoto verde confirmado por el propietario**. La arquitectura inicial A–F de
2.B se **descartó** (complejidad y regresión real de atribución Steam: sesiones con
`hijo_de_steam: null` dejaban de ser refrescables y la asociación pasaba a `no_comprobable`;
exigía `SteamClientLaunch=1`). **Solución definitiva:** solo `src-tauri/src/sessions_service.rs`
(**+934/−4**; 248 líneas de producción, 686 de pruebas); 15 pruebas nuevas;
Rust **2198 superadas / 0 fallidas / 33 ignoradas** (2, 4 y predeterminado); Clippy RC=0;
`cargo audit` RC=0 (7 advertencias conocidas); `git diff --check` limpio. **Validación real
acotada del propietario:** PoE2 detectado, grabación atribuida al historial y terminación
correcta; Eslabong excluido; coexistencia correcta. **No es certificación integral**:
Heroic y Flatpak **no** se validaron realmente en 2.B; la validación integral de PUB-STEAM.3 es
cerrada oficialmente el 2026-12-23. Siguen
vigentes la **clasificación heurística** y las limitaciones de INC-03 (abierta con alcance
residual aplazado, no cerrada).

**Limitación registrada:** no se conservó un hash contemporáneo del estado frontend posterior
a 2.A.1; la vigencia de la evidencia frontend de 2.A.1 se apoya en la cronología de los logs y
en que 2.A.2 solo tocó `benchmarks.rs` y `docs/CODE_MAP.md`.

**PUB-STEAM.2.C — adaptación de interfaz.** **CERRADA en su alcance técnico el 2026-12-21**,
commit de consolidación **`0138bc3e83bea72e7be69a05fb5a822cfe826127`**, publicado en `main` con
**CI remoto verde confirmado por el propietario**. C.01: filtros de plataforma derivados de
`fuentesSoportadas` (ocultos con una sola fuente o ninguna), filtro efectivo en `App` antes de
filtrar y fallback a `all`. C.02: `vacioConfirmado` sobre la biblioteca soportada (las fuentes
`deshabilitado` no lo impiden). **Seis archivos frontend, sin cambios de Rust, IPC, persistencia,
dependencias ni migraciones.** Pruebas focalizadas 278/278; **validación real del propietario en
CachyOS: 8/8** (C.V01–C.V08); validación técnica integral **4609** pruebas (frontend 2411, Rust
2198), RC=0. **PUB-STEAM.2.C OFICIALMENTE CERRADA** (2026-12-22): **consolidación documental
publicada en `ed1354b`** (`docs: consolidar PUB-STEAM.2.C y
preparar traspaso a PUB-STEAM.3`), con **CI documental verde confirmada por el propietario**; es el
**subbloque PUB-STEAM cerrado antes de PUB-STEAM.3**. Véase `STATUS.md` §PUB-STEAM.2.C.

**PUB-STEAM.3: CERRADA OFICIALMENTE el 2026-12-23; CI verde de `6bf19d8` confirmada por el propietario.** Base `b32ddcd`; VR-01–VR-04: 32/32, sin incidencias funcionales comunicadas. INC-07 no se reabre; **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit `478ab5c`, publicado y con CI verde confirmada por el propietario; prioridad baja). 6.5.E.2 queda descartada sin implementación; no se certifica la preparación pública.

**Antecedentes históricos:** La ronda de validación real del propietario en CachyOS está **completada**
sobre `ed1354b`: **seis bloques superados** (C.1 arranque/biblioteca 6/6; C.2 Hero Siege 8/8;
C.5 exclusión de Heroic, Lutris y Heronite 9/9; C.6 coexistencia de Steam con los tres lanzadores
externos 10/10; C.7 observador apagado 7/7; C.8 persistencia e historial 8/8) y **dos
parciales** (**C.3 PoE 2 aislado**: fallan la acreditación de AppID de la grabación, la
asociación verificada y el acceso desde el historial del juego; **C.4 Steam simultáneo**: Hero
Siege se atribuye correctamente, PoE 2 solo queda en Benchmarks). **No hubo pérdida de
grabaciones ni atribuciones falsas en los escenarios probados.** **No se certifica** ejecución
nativa ni con Proton de Hero Siege (evidencia contradictoria); la pantalla blanca inicial de
~5 s en desarrollo es **UX-06**, ya conocida, y **no se reabre**. **En aquel momento quedaban
pendientes la validación técnica integral y la CI de cierre.** Un arreglo
localizado de **INC-07** en `sessions.rs` y `sessions_service.rs` pasó las pruebas automáticas
pero **falló en la validación real** y fue **revertido** por el propietario (`git restore`, sin
commit); **su causa exacta no está demostrada**. **INC-07 CERRADA OFICIALMENTE el 2026-12-23**
(commit de consolidación **`95f9ff9`**, publicado en `main`, sincronizado con `origin/main`,
**CI verde confirmada por el propietario**): **intervención cerrada oficialmente antes de PUB-STEAM.3**; no se
reabre. **INC-09**: **CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en
Thoriapp** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado
y con CI verde confirmada por el propietario), **prioridad baja**: una pulsación de `Shift+F2` con
dos juegos abiertos produjo dos CSV independientes (~177 ms de separación), **no hay evidencia
de que Thoriapp duplicara un solo CSV** y el mecanismo interno de MangoHud no está demostrado
ni investigado. **Criterio funcional aprobado:** un juego bajo condiciones controladas; la
ejecución/grabación simultánea de varios juegos no es representativa ni requisito funcional. Se
conservan integridad de datos y atribución correcta. Véase `STATUS.md` §PUB-STEAM.3 y §INC-07.

**Hoja de ruta:** **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**; 6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre `8df3123`, publicado en `main`, sincronizado con `origin/main` y con CI verde confirmada por el propietario). **INC-07 CERRADA
OFICIALMENTE el 2026-12-23** (commit de consolidación `95f9ff9`, publicado en `main`,
sincronizado con `origin/main`, **CI verde confirmada por el propietario**): **intervención cerrada oficialmente antes de PUB-STEAM.3**; no se reabre. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario); **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit `478ab5c`); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)**.
Se conservan las incidencias y deudas anteriores: **INC-03 abierta con todo su alcance residual aplazado**; **INC-09 CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, no se reabre); **INC-05 CERRADA OFICIALMENTE el 2026-12-23** (commit de producción `c1f11a7` y cierre documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario; no queda ninguna formalización documental pendiente; véase `STATUS.md` §INC-05); **INC-04 oficialmente cerrada el 2026-12-23 por no reproducción** (commit de evaluación `5b8565e`, CI verde confirmada por el propietario; véase `STATUS.md` §INC-04); **INC-07 oficialmente cerrada el 2026-12-23** (no se reabre); **INC-01/02/06/08** no se reabren. **MF-001** (diagnóstico avanzado de las causas de stuttering) está integrada en MF-004 como referencia histórica, sin autorización de implementación. **INC-03 abierta con todo su alcance residual aplazado, no cerrada**; el diseño
**INC-03.C.1–C.5 no está implementado**; **no se ha introducido la versión 2 del esquema de
sesiones**; **UX-06 y UX-07** cerradas oficialmente (`6541810` y `543a854`, respectivamente). Se conservan las limitaciones conocidas
de PUB-STEAM.2.A y las obligaciones de validación futura al reactivar otros lanzadores
(catálogo y observador).

#### F19.4 — Heronite (**cerrada en el alcance aprobado; consolidación `fdf7170`**)

**Alcance: escáner exclusivamente nativo de Heronite.** Solo `.local/share/heronite`. El
**Flatpak de Heronite no se acredita** ni se presenta como soporte: ampliarlo sería una
decisión de producto posterior con su propia validación.

**Qué resolvió.** La distinción entre **ausencia**, **inaccesibilidad** y **cobertura completa o
parcial**; la **validación estructural de los catálogos** (clave ausente, `null` o escalar son
fallo, no «catálogo vacío»); la **separación entre entradas inválidas y exclusiones
legítimas**; el **rechazo de identificadores no utilizables** para `GamesConfig` (vacíos, `.`,
`..`, separadores, absolutos, `NUL`), registrando el fallo sin normalizar ni inventar; y la
**centralización de ambas API de escaneo** en un único recorrido. Se sustituyó el **candado
privado de `HOME`** por el mecanismo compartido y la **restauración de `HOME` se hace antes de
borrar el directorio temporal**.

**Validación.** **17 pruebas focalizadas superadas**; **2018 pruebas superadas, 0 fallidas y 33
ignoradas** con **2 hilos, 4 hilos y paralelismo predeterminado**; **Clippy** (`-D warnings`) y
**`git diff --check`** satisfactorios; **`PermissionDenied` real acreditado** con fixtures
aislados. **Auditoría externa del código y los registros completada.**

**Limitaciones pendientes.** Validación integral y CI remoto de E.0 —**superados**: la
validación integral local fue favorable y el CI remoto quedó verde sobre `6a83ea7`—;
comportamiento **preexistente** de la metadata auxiliar y de los archivos de exclusiones;
**`hay_alguna_biblioteca` conserva su comportamiento anterior**; advertencias de compilación de
pruebas (**F19.5**, cerrada en el alcance aprobado). **Observación menor no bloqueante:** T11
restaura permisos antes de las aserciones, pero no garantiza la restauración si el escáner entra
en pánico.

**La deuda específica del candado duplicado de `HOME` queda resuelta** por esta intervención
auditada. **No se afirma** que se hayan eliminado todas las posibles carreras de entorno del
proyecto.

---

## Requisitos registrados para la fase 6 (NO implementados)

> **Nota de vigencia tras 6.3.** Los requisitos de esta sección siguen **sin implementar en su
> mayor parte**: 6.3 solo abordó el layout global y la navegación lateral. Lo que 6.3 sí
> resolvió se anota en el reparto de 6.4.A–D que figura al final de la sección.

### Historial de benchmarks

**Dos vistas del mismo historial (aclarado al cerrar 5.3).** Benchmarks no es solo la ficha
 de un juego. Se quieren dos puertas de entrada al **mismo** almacenamiento, la **misma**
 lógica de dominio y los **mismos** servicios; nunca dos estados paralelos ni copias de datos.

- **Centro general de benchmarks**: historial de **todos** los juegos.
- **Historial dentro de la ficha de cada juego**: historial **exclusivamente** de ese juego.
- **Selector de juegos** en el historial general.
- **Componentes reutilizables** entre ambas vistas (lista, tarjeta de prueba, cabecera de
  alcance, diálogo de borrado).
- **Acceso a comparaciones e informes desde ambas vistas sin duplicar datos.**
- **Sin filtro por juego forzado en la pestaña general.**

> Estado al cerrar 5.3: la pestaña general **ya** enseña todos los juegos cuando no hay
> ninguno abierto y se limita a uno cuando lo hay. Lo que faltaba era que el texto dijera la
> verdad; eso ya está corregido. Lo de arriba es el rediseño, y es de fase 6.

- Historial compacto en **formato tabla**.
- **Eliminación del scroll interno** de la lista.
- **Selección manual** de benchmarks mediante checkboxes.
- **Comparación personalizada A vs. B**, con selección explícita de **referencia y candidata**
  (son papeles, no identificadores: la referencia no tiene por qué ser la más antigua).
- **Comparación rápida de las dos últimas pruebas**.
- **Comparaciones avanzadas por grupos**.
- **Filtros, búsqueda y ordenación**.
- **Identificación del perfil utilizado** en cada prueba.
- **Acciones destructivas con confirmación y alcance explícito.**

### Navegación y experiencia de usuario

- **Separar resumen, historial, comparación y grabación** en zonas distintas.
- **Evitar pantallas verticales interminables.**
- **Eliminar botones importantes escondidos tras el scroll.**
- **Reducir ruido visual e información redundante.**
- **Mostrar la información técnica avanzada bajo demanda.**
- **Mejorar contraste, jerarquía visual y accesibilidad.**

Pendientes visuales ya detectados que caen aquí (registrados, sin tocar):

- Decimales excesivos en memoria: `31.258648` en vez de `31,3 GiB`.
- «Frames» para muestras periódicas de MangoHud (el arreglo de fondo es de 5.4; el término
  visible, de aquí).
- Diagnóstico de shaders demasiado categórico (fondo en 5.4).
- Etiqueta «Planificador de CPU».
- El formulario de benchmarks es demasiado alto y «Analizar y guardar» queda lejos.
- Aprovechamiento del espacio horizontal.
- **Selector de juego con fondo blanco y texto casi ilegible en tema oscuro**, confirmado por
  captura real. La revisión UX global sigue siendo de esta fase; no se corrige aquí.

### Asistente de benchmarks

- **Guiar al usuario desde la preparación hasta los resultados.**
- Permitir medir: la **configuración actual de Steam**, una **configuración base**, una
  **recomendada** o un **perfil personalizado**.
- **Explicar que `%command%` sin argumentos adicionales puede constituir una prueba base
  válida** (no es un comando «vacío» ni un error).
- **No confundir una configuración desconocida con una configuración vacía.** Es la misma
  regla de siempre: ausencia de evidencia no es evidencia de ausencia.
- **Mostrar claramente qué configuración se pretende evaluar y qué se ha podido verificar
  realmente.** Lo configurado no es lo verificado.
- **Guiar durante la apertura del juego y la grabación con MangoHud.**
- **Detectar y analizar las grabaciones automáticamente** cuando sea posible.
- **Guardar automáticamente cuando exista autorización del usuario.**
- **Evitar grabaciones duplicadas.**
- **Mantener la importación manual.**

### Simplificación de comparaciones

- **Evitar el doble guardado obligatorio**: hoy hay que guardar la grabación y después
  guardar la comparación con otro botón.
- **Generar las comparaciones a partir de las pruebas seleccionadas.**
- **Guardar una comparación como informe debe ser opcional.**
- **Mostrar el estado del proceso de benchmark de forma persistente** cuando exista evidencia
  suficiente.

### Deuda visual diferida desde C.1.D.4 (NO corregida)

C.1.D.4 corrigió **textos y coherencia**, no el sistema visual. Lo que salió de esa ronda y
queda **explícitamente para la fase 6**, sin corregir ahora:

- **Contraste general de textos secundarios.** Solo se corrigió el caso concreto del detalle
  técnico; el resto de textos secundarios no se ha medido. Un contraste puntual aprobado no
  acredita el conjunto.
- **Criterio visual común de controles interactivos y desplegables.** Cada superficie resolvió
  su indicador a su manera. Falta una regla única de color, peso, foco y rotación.
- **Códigos técnicos de evaluación poco legibles.** Un motivo desconocido se muestra por su
  código. Es honesto —no se inventa una traducción— pero no es legible para un usuario.
- **Jerarquía y densidad de las comparaciones.** La tarjeta de resultado acumula bloques y la
  jerarquía no está resuelta.
- **Tablas comprimidas en ventanas estrechas.** El desbordamiento horizontal está contenido,
  no resuelto.
- **Navegación interna de «Mis pruebas».** No hay atajos ni filtros; se recorre la lista.
- **Redundancias visuales y precisión de métricas.** Hay datos repetidos entre bloques, y la
  presentación de métricas no distingue con suficiente claridad lo declarado, lo inferido y lo
  observado.

**C.1.D.5 fue la consolidación de la fase 5, no el inicio del rediseño visual.** Se completó
como **consolidación documental**; no abrió la fase 6. Estos puntos
pertenecen a la fase 6 y no bloquean ese cierre.

---

## Reparto de la fase 6.4 (A–D) — registrado, NO implementado

6.3 dejó resuelto el marco (padding, anchura de las superficies mayores, navegación lateral).
Lo que sigue es **el interior de las pantallas** y se reserva a 6.4. Ninguno de estos puntos
está implementado; se registran para que no se pierdan y para que una sesión nueva sepa dónde
cae cada deuda ya existente.

### 6.4.A — Biblioteca y ficha de juego: jerarquía, densidad y halos

> **Implementado y visualmente validado; pendiente de commit, publicación y CI verde.** Ver
> `STATUS.md` §6.4.A. Lo que queda aquí son los restos que no entraron en el alcance.

- **Jerarquía y densidad de la ficha de juego.** La columna principal acumula bloque sobre
  bloque sin una jerarquía resuelta. *(Abordado: halos, rellenos y escala tipográfica
  reducidos; no reestructurado.)*
- **Halos y decoración** de las tarjetas de la ficha: evaluar si el resplandor aporta o
  distrae. *(Resuelto: el halo del comando baja de 56 px a 20 px de desenfoque y las pestañas
  pierden resplandor y degradado.)*
- **Jerarquía y densidad de la Biblioteca**: agrupación de tarjetas, filtros por lanzador y
  peso visual de la parrilla. *(Resuelto: filtros y orden en una sola franja con `flex-wrap`;
  cuadrícula de 2 a 6 columnas y `max-w-6xl` conservados.)*
- **Pendiente de verificar en 6.4.A:** complejidad ciclomática de `LibraryView` (16 → 22) por
  la cascada de estados vacíos de F01. Se acepta en esta fase; conviene revisarla si la
  pantalla crece.

### 6.4.B — Perfiles: distribución

> **Estado: implementado y con validación real parcial; sin commit.** No cerrada: falta
> validar **F31-A** en el equipo, el commit y el CI en verde. Lo implementado se detalla en
> `STATUS.md` (§6.4.B): identidad acreditada por Rust, colección de perfiles versionada (v1 se
> sigue leyendo), compatibilidad histórica y respaldo, agrupación por juego, «Perfiles sin
> asociación», borrado colectivo transaccional, contratos IPC reales (`save_profile` /
> `update_profile` → `Profile` plano; lectura → `PerfilParaUi`), Steam de solo lectura,
> correcciones F25–F33/O01 e IPC-01–03, y la deuda aceptada (`reorder_profiles` sin uso, O02
> preexistente, `esPerfilDevuelto` con validación parcial, `App` sin montaje en pruebas).

- **Distribución de la pantalla de Perfiles.** Hoy conserva `max-w-4xl`; comprobar si sobra
  espacio y cómo repartir la rejilla de tarjetas de perfil sin estirarlas de forma
  desproporcionada.
- **Reordenación y densidad** de la lista de perfiles.
- **Retirada de los botones «Cargar en el juego» y «Abrir juego»** — preferencia expresa del
  usuario. **No ejecutada.** Antes de retirarlos hay que auditar sus callbacks y comprobar que
  **no se pierde funcionalidad necesaria**: la **carga de perfiles desde la ficha del juego**
  debe seguir siendo posible, y no debe introducirse **escritura automática** de la
  configuración de Steam (sigue siendo de solo lectura; el usuario copia a mano).

### 6.4.C — Benchmarks: navegación interna y comparación

> **Estado: implementación y validación real completadas — 45/45 en CachyOS** (22/22 del
> rediseño + 11/11 de UX-01/UX-02 + 7 funcionales de UX-03 a UX-06 + 1 del desplazamiento de
> Proton con dos capturas + 4 comprobaciones finales: navegación neutra de Juegos, resaltado
> conservado en Compatibilidad, importación desde Steam y copia para pegar en Steam).
> **No quedan incidencias funcionales abiertas dentro del alcance.** Pendiente **commit
> selectivo y push del usuario, CI verde, actualización externa de `THORIAPP_HANDOFF.md` y
> cierre oficial**; la fase **no se declara cerrada** hasta entonces. Detalle en `STATUS.md`
> §6.4.C.
>
> **Ejecutado:** compactación del formulario de grabación; retirada del scroll interno del
> historial (`max-h-[500px]`) conservando la restauración de posición y foco; distribución
> adaptable del historial en tres escalones (base, `lg`, `2xl`); tipografía conforme al sistema
> de diseño; guía rápida plegable y accesible; selector de grupos conservado **sin cambios**
> respecto a HEAD. F01–F05 y F01-A corregidas.
>
> **UX-01/UX-02 (posterior a la validación 22/22):** el comando registrado deja de ser un
> tooltip implícito (hover/foco) y pasa a un botón explícito «Comando» que abre un panel de
> disclosure accesible. **Auditadas y validadas en el equipo: 11/11.** Acumulado con el
> rediseño: **33/33**.
>
> **UX-03/UX-04/UX-05 (posteriores a las 33/33):** una sola fila de chips en `TarjetaAjuste`
> con el tipo acreditado solo cuando lo está; etiquetas del índice distinguibles («Probar con
> Proton» / «Ajustes de Proton»); e indicador claro unificado en todos los interruptores, con
> carril propio (`#8B6BDF`) para sostener el 3:1 y carril verde para el observador. La
> atenuación del estado parcial vive en el **alfa del carril**, no en el botón: con `opacity`
> se atenuaban también el indicador y el anillo de foco.
>
> **UX-06 (posterior):** el valor técnico de la tarjeta (`mangohud`, `PROTON_ENABLE_WAYLAND=1`)
> pasa a un verde suave semántico, `--text-code: #8BCDB5`, en `text-xs` monoespaciada. Solo ese
> `<code>`: no se generaliza al resto de la aplicación.
>
> **UX-03, UX-05 y UX-06 tienen aprobación visual del usuario**; las 33/33 no las cubrían, sí
> las 7 funcionales adicionales. El estado **parcial** del interruptor queda como **N/A en
> validación visual** (solo reproducible duplicando a mano un token del catálogo; no se provoca
> un comando artificial), con cobertura automatizada conservada.
>
> **UX-04 — resolución definitiva (opción B, decisión UX aprobada).** Dos capturas reales
> acreditaron que «Probar con Proton» y «Ajustes de Proton» **desplazan correctamente a
> posiciones distintas y correctas**: no existía defecto de desplazamiento. Que el resaltado no
> se vea —la barra sale de la zona visible al desplazarse— sostiene la decisión, pero **no se
> presenta como causa acreditada**, porque las capturas prueban el desplazamiento, no el motivo
> de la percepción. La barra de Juegos pasa a **índice de accesos rápidos sin resaltado
> permanente**: `SectionNav` acepta `resaltarActiva` (`true` por defecto); en Juegos va en
> `false`, sin `aria-current`, sin `IntersectionObserver` y sin actualizar el estado al pulsar.
> `CompatTab` conserva el comportamiento predeterminado. **No** se añadieron `sticky`,
> `scroll-mt-20`, temporizadores ni listeners. **Validado en el equipo**: cuatro entradas
> neutras con destino correcto, y Compatibilidad con su resaltado anterior.
>
> **UX-07:** «Importar desde Steam» y «Copiar para pegar en Steam» (icono `Copy`), implementada,
> auditada favorablemente y **validada en el equipo**: textos correctos, icono correcto,
> importación funcional y contenido copiado correcto.
>
> **No ejecutado (fuera del alcance aprobado):** separación en pestañas Grabar / Historial /
> Comparar —se mantiene la página continua con las zonas diferenciadas—, agrupación del
> historial por juego, filtros, búsqueda, ordenación y paginación, y rediseño de las tarjetas de
> comparación. La tabla de comparación con rejilla fija (`min-w-[520px]`) sigue sin tocar.

- **Navegación interna Grabar / Historial / Comparar**: separar resumen, historial,
  comparación y grabación en zonas distintas.
- **Extensión horizontal del formulario** de grabación: hoy ocupa una franja vertical estrecha
  y el botón «Analizar y guardar» queda lejos del campo que lo alimenta. Reservar ancho del
  contenedor por encima de 1280 px para extenderlo y reducir esa distancia.
- **Selector de juego de Benchmarks — revisión de contraste y legibilidad.** Hubo un defecto
  histórico de fondo claro con texto oscuro que rompía el tema; **la última captura muestra
  fondo gris oscuro**, así que el estado actual del color es coherente. Queda revisar
  contraste, legibilidad y coherencia visual con el resto de desplegables, sin dar por hecho
  el estado observado por captura única.
- **Scroll interno del historial de grabaciones** (`max-h-[500px]`) — **RESUELTO en 6.4.C.**
  Se usaba el scroll principal de la aplicación, retirando el límite artificial de altura que
  provocaba dos barras verticales en la misma pantalla. La retirada del límite **no tocó** la
  restauración de posición y foco, que sigue funcionando igual al abrir y cerrar una ficha
  (comprobado en la validación real, V02 y V04).
- **Tabla de comparación con rejilla fija** (`min-w-[520px]`): el desbordamiento horizontal
  está contenido, no resuelto.
- **Densidad** de la lista de grabaciones y de las tarjetas de resultado.
- **Presentación y usabilidad de la selección manual y de las comparaciones.** Conviene
  dejarlo explícito para no confundir alcance: la **selección manual de benchmarks**, las
  **comparaciones individuales** y las **comparaciones de grupos** **ya están implementadas**
  y funcionando. Lo pendiente en 6.4.C **no es reimplementarlas**, sino mejorar cómo se
  presentan y cómo se usan: terminología **Prueba N**, referencia y candidata explícitas, y —si
  procede— filtros, búsqueda y ordenación sobre el historial existente.

#### Mejoras futuras acordadas para el historial de Benchmarks (NO implementadas)

Fuera del alcance de 6.4.C; **no autorizan implementación** mientras no se abran como fase.

1. **Agrupación del historial de grabaciones por juego**, siguiendo el concepto visual de
   agrupación de Perfiles. Debe apoyarse en la **identidad acreditada por Rust**, nunca en una
   agrupación basada exclusivamente en nombres.
2. **Navegación por teclado más cómoda en historiales extensos**, aprovechando esa futura
   agrupación. Hoy todos los controles son accesibles con Tab y Shift+Tab y **no hay ningún
   defecto bloqueante demostrado**: es una mejora de comodidad, no la corrección de un fallo.

### 6.4.D — Mis pruebas: datos y terminología (**ejecutada; pendiente de commit, push y CI final**)

> Observaciones **conservadas** tras 6.4.A. La implementación está **aceptada** técnica,
> funcional y visualmente; no se declara cerrada oficialmente. El estado de cada punto se marca
> abajo. Evidencias en `STATUS.md` §6.4.D.

- **Distribución interna de los datos** de las comparaciones guardadas. — **HECHO en 6.4.D:**
  métricas y barras alineadas, y distribución compacta de la información del equipo en el
  detalle de grabación.
- **Separación excesiva entre etiquetas y valores** en las tarjetas. — **HECHO en 6.4.D:**
  la etiqueta va sobre el valor, sin la distancia que obligaba a recorrer la tarjeta con la
  vista.
- **Estética excesivamente competitiva** (medallas, halos, jerarquías de podio) frente al tono
  descriptivo que el resto de la app mantiene. — **HECHO en 6.4.D:** eliminados los elementos
  competitivos redundantes en las comparaciones guardadas.
- **Códigos técnicos de evaluación poco legibles**: un motivo desconocido se muestra por su
  código. — **HECHO en 6.4.D:** el código se presenta como desplegable reconocible, con su
  explicación al lado.
- **Posible renombrado de «Mis pruebas» a «Comparaciones».** Es semánticamente más preciso
  —la pantalla guarda comparaciones, no grabaciones—, pero se aplazó en 6.3 a propósito: el
  cambio arrastra seis textos de `BenchmarksView` («Guardar en Mis pruebas», avisos de borrado
  y de guardado) y el título de la propia pantalla, que son superficie de 6.4. Debe hacerse
  junto con la jerarquía de los cuatro conceptos (grabación, prueba, comparación, informe).
  — **HECHO en 6.4.D:** renombrado visible aplicado y coherente en títulos, avisos de guardado
  y de borrado, y botones. El **identificador interno de navegación se conserva**, de modo que
  enlaces, estado y restauración de posición no cambian. Los comentarios internos del código que
  aún dicen «Mis pruebas» son andamiaje, no superficie visible, y **no se tocaron** en una
  intervención de documentación.
- **Navegación interna de «Mis pruebas»**: hoy no hay atajos ni filtros; se recorre la lista.
  — **NO ejecutado.** 6.4.D no añadió atajos ni filtros; la navegación por teclado se limita a
  Tab y Shift+Tab, con las acciones de abrir y eliminar **independientes**.
- **Redundancias visuales y precisión de métricas**: datos repetidos entre bloques y escasa
  distinción entre lo declarado, lo inferido y lo observado. — **HECHO en 6.4.D:** retiradas las
  repeticiones entre bloques y conservadas las procedencias, con declarado, inferido y observado
  distinguidos. El verde y el rojo suaves de la tabla individual son **dirección descriptiva del
  cambio observado**, no veredicto ni evidencia de mejora.
- **Accesibilidad de `DashboardView.tsx:451`**: un `<div role="button" tabIndex={0}>` que actúa
  como elemento pulsable. **Es una observación preexistente pendiente de diagnóstico, no un
  defecto confirmado ni un bloqueante de 6.3**: no se ha verificado qué pierde respecto a un
  `<button>` real —foco, activación con teclado, semántica, comportamiento con lector de
  pantalla—, y el analizador solo sugiere el cambio. Antes de tocarlo hay que diagnosticarlo y
  comprobar los tests de interacción que dependan de ese nodo.

### Principios de UX

- La aplicación **guía** al usuario; no le obliga a aprender su funcionamiento interno.
- Un principiante **no necesita** conocimientos previos de Proton, MangoHud ni argumentos de
  lanzamiento.
- El usuario avanzado **conserva** el acceso a las opciones y a las evidencias técnicas.
- **Automatizar tareas repetitivas con autorización.**
- **No sacrificar la fiabilidad de los datos para simplificar la interfaz.**
- **Reutilizar la arquitectura y funcionalidades existentes** siempre que se pueda.

---

## Reglas permanentes que la fase 6 no puede romper

Estas ya están implementadas y son anteriores a cualquier rediseño:

- **Ausencia de evidencia nunca se convierte en evidencia de ausencia.**
- **Lo configurado no es lo verificado.** El histórico se marca con `posterior_al_arranque`.
- **Procedencia siempre visible**: no se presenta un dato inferido como observado.
- **Una sola regla de identidad de juego** en todo el módulo (AppID manda sobre nombre).
- **Nada de estados paralelos**: el motor Rust es la única fuente de verdad del comando.
- **Ningún interruptor que parezca hacer algo y no lo haga.**
- **Las acciones destructivas respetan el alcance anunciado**, también para las pruebas
  antiguas sin AppID.
- El formato persistido de perfiles y los benchmarks históricos **no se reescriben**.

---

## Fases 7–10 — planificación registrada (fase 8 en curso)

La fase 7 queda reservada sin ejecución prevista antes de publicar; la fase 8 está autorizada desde el 2026-12-29. Las fases 9 y 10 conservan sus requisitos originales y no están autorizadas.

Plan aprobado de fase 8: 8.0 apertura, 8.A auditoría e inventario, 8.B diseño y 8.C infraestructura y arranque (cerradas); 8.D Configuración (cerrada `1dd5cc3`); 8.E frontend por módulos (A y B cerradas; C en producción `32633b1`, siguiente D tras cierre documental de C); 8.F Rust/IPC; 8.G catálogo y recomendaciones; 8.H benchmarks e historial; 8.I documentación bilingüe; 8.J validación integral y cierre. 8.E en curso; 8.F–8.J todavía no iniciadas.

### Fase 8 — Internacionalización (i18n)

- Español e inglés.
- Arquitectura de traducciones extensible.
- Detección del idioma del sistema.
- Preferencia de idioma persistente.
- Traducción de interfaz, errores, advertencias, tooltips y evaluaciones.
- Documentación bilingüe.
- **No se traducen** comandos, identificadores ni datos originales: el comando que se
  ejecuta y el que se muestra tienen que seguir siendo el mismo texto, y los valores
  registrados (nombres de juego, AppID, rutas, salidas de herramientas) se conservan tal cual.

Consecuencia de diseño ya registrada para 5.4.1.B: los estados y motivos de una evaluación
persistida usan **identificadores semánticos estables** (no frases en español) y parámetros
tipados. Una decisión se guarda como significado, no como una frase ya traducida.

### Fase 9 — Seguridad y hardening

- Modelo de amenazas.
- Inyección de comandos y argumentos.
- Validación de entradas e importaciones.
- Permisos IPC, capabilities y CSP de Tauri.
- Principio de mínimo privilegio.
- Path traversal y enlaces simbólicos.
- Seguridad de archivos y escrituras.
- Privacidad de registros y variables de entorno.
- Auditoría de dependencias y cadena de suministro.
- Pruebas de seguridad, fuzzing y análisis estático.

**La fase 9 es una auditoría avanzada, no una autorización para posponer vulnerabilidades
conocidas hasta entonces.** Un defecto de seguridad conocido se trata cuando aparece; la
fase 9 no es una excusa para dejarlo abierto.

### Fase 10 — Distribución pública

- Empaquetado e instaladores.
- Integridad y autenticidad de artefactos.
- Publicación de releases.
- Documentación de instalación.
- Licencias y avisos de terceros.
- Guías de contribución y comunicación de vulnerabilidades.
