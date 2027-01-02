# Traspaso operativo de Thoriapp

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

- Configuración integrada en la navegación y guardas de cambios pendientes de `App`, con foco al entrar, engranaje al pie de la barra lateral, radios exclusivos Automático (sistema)/Español/English y cambio inmediato mediante la infraestructura de 8.C. La preferencia usa `thoriapp.language.preference`; se distinguen errores de persistencia y preferencias inválidas, con reintento explícito. Se localizan Configuración, su acceso lateral y el indicador del observador, no la interfaz general. Se mantiene la resolución `auto`/`es`/`en` con respaldo inglés. Gestión de datos y MangoHud permanecen en sus ubicaciones.
- MF-002: ampliación expresamente autorizada por el propietario en 8.D. El observador sigue siendo experimental y opcional; se activa por defecto solo si falta una preferencia explícita. Los valores guardados `true` y `false` se respetan. Ante error de lectura inicial permanece apagado y se comunica el error. El campo existente `observador_activo: Option<bool>` de sesiones se conserva; no se cambia el esquema ni se migran datos. Rust conserva la autoridad del estado y serializa las operaciones de preferencia. Un cambio se aplica en memoria y se intenta persistir; si falla, no se revierte el estado efectivo durante esa ejecución, se devuelve el error estructurado `guardado` y se conserva la advertencia hasta confirmar el guardado. No se afirma persistencia ante fallo. `estado_observador` incorpora `error_preferencia`; `configurar_observador` conserva el booleano en éxito. No se modifica la frontera Steam ni el motor de detección.
- Una única instancia de `useObservador` en `App` coordina consultas periódicas, exclusión de cambios y reconciliación con Rust incluso tras un fallo IPC. No publica optimistamente el valor solicitado ni mantiene un estado antiguo como vigente ante fallo de lectura. Toggle corporativo trasladado a Configuración, carril verde existente, indicador informativo en Sidebar; control bloqueado mientras el estado es desconocido o hay una operación en curso. Explicación funcional y consecuencias bilingües; errores visibles y reintento de la preferencia efectiva sin invertirla. El observador apagado no sondea `/proc`; los benchmarks manuales siguen disponibles, con posibles limitaciones de asociación automática de sesiones.
- R1 corrige exclusivamente pruebas de `App.test.tsx`: fixture incompleto de reglas y aislamiento de mocks que afectaban cuatro casos (C06.5, C06.9, C06.10 y 6.5.A.2); no modifica código productivo. R2 corrige VIS-8D.01 (encabezado de Idioma dentro de una tarjeta homogénea, `fieldset` etiquetado mediante `aria-labelledby`) y VIS-8D.02 (mensaje transitorio en región estable `role="status"`/`sr-only`, sin destello ni cambio de altura; errores visibles conservados). No se altera el Toggle ni su lógica. No se requiere R3.

- Base `44e1b5ffd8c0406ac3ddffa9c400a0b7d7f0a8a8`, padre `ebd63d3c4e36fec5bb4ed20746fa9d8160ad174f`; implementación acumulada 17 rutas modificadas y cuatro nuevas, +1241/−379 (diff real del índice previo a `36fcd1b`). La previsión inicial de líneas se rectificó comprobando 328/328 huellas tanto del árbol como del índice Git y ausencia de cambios sin staging. Integraciones exactas, auditorías independientes favorables de R1 y R2. Paquetes de evidencias: `8.D.4-integracion-configuracion.zip` SHA-256 `b006659ebf56a75b4b8e14f6278e103cfff58ef412f428b792d2ce015e76f5ed`; `8.D.5.R1-integracion-configuracion.zip` SHA-256 `c65bc75fe69896194764951744dc0f392af7e4f54b503633dd7622f9812f58e1`; `8.D.6.R2-integracion-visual.zip` SHA-256 `88c4f5e837f6411e8d89764e73e43a259811a4fb50a013a60992074866f66b94`. R2: 328/328 previas y posteriores, 326/326 invariantes, dos fuentes idénticas a las autorizadas; sin cambios de Rust, dependencias o scripts respecto a R1.

- Validación automatizada acumulada: R2 frontend 2565/2565 (110 archivos; 15/15 SettingsView y 250/250 focalizadas incluidas), TypeScript y build RC=0. R1 Rust 2296 superadas, 0 fallidas, 36 ignoradas históricas, en 2 hilos, 4 hilos y paralelismo predeterminado; Clippy estricto de binarios RC=0. 8.D.4: 23 regresiones dinámicas Bash y un control estático. Total 4884 pruebas distintas, más un control estático, sin sumar las repeticiones de las suites ni las focalizadas. Rust, Bash, Clippy y auditorías no se repiten en R2 por integridad de las rutas invariantes. CI productiva `36fcd1b` confirmada por el propietario, sin logs nuevos de CI.
- Dependencias: npm producción RC=0, cero vulnerabilidades; npm desarrollo RC=1 informativo, ocho paquetes afectados (cinco críticos y tres moderados). Cargo audit RC=0, ocho avisos permitidos: dos sin mantenimiento (`chrono`, `proc-macro-error`), uno de solidez de memoria (`glib`) y cinco retirados (`field-offset`, `pin-project-lite`, `serde`, `serde_core`, `serde_derive`); no todos son yanked. DEP-01–04 abiertas, sin actualizaciones ni cambios de lockfiles.

- Validación real en CachyOS (2026-12-29), comunicada por el propietario: VR-8D desarrollo 28/28 (9 presentación/navegación y guardas; 5 idioma; 9 observador, detección Steam y persistencia de activado/desactivado; 5 integridad y continuidad de datos/ubicaciones/cierre). Tras esa ronda, el propietario comunicó dos defectos visuales, abordados en R2. VR-R2 6/6: encabezado dentro de la tarjeta, alineación y estilo homogéneos, ausencia del destello de «Applying preference…», altura estable, Toggle e indicador sincronizados y presentación correcta en ambos idiomas. VR-8D-P producción 8/8: compilación, arranque corporativo sin blanco ni destellos, diseño R2, idioma inmediato y persistente tras reinicio, observador sin destello y funcional, biblioteca/perfiles/historial conservados, Configuración e idioma sin Internet y cierre/reapertura correctos. Las 42/42 comprobaciones son acumuladas en tres rondas, no una sola ejecución; las dos observaciones iniciales quedaron corregidas. Sin observaciones pendientes en las dos últimas rondas.

- Reservas: activación sin preferencia explícita y fallos de lectura/guardado cubiertos por pruebas automatizadas, no por reproducción real de esos casos. No se aporta nuevo log completo de compilación de producción ni captura posterior a R2; la geometría y ausencia del destello se acreditan por confirmación del propietario en WebKit real, no por JSDOM. La verificación de funcionamiento local sin Internet se limita al alcance comprobado. MF-002 parcialmente implementada; la evaluación de comunicaciones de red y dependencias y la comunicación de garantías absolutas de privacidad permanecen aplazadas, sin autorización para desarrollarlas. No se certifica ausencia universal de comunicaciones o telemetría ni preparación pública. No hay migraciones, cambios de versión, nuevas dependencias, ampliaciones de permisos ni cambios de CSP. Se mantienen Steam exclusivo, mínimo privilegio, DEP-01–04, INC-03 residual, F19.1/F19.6, validación empírica estadística C–F y las demás reservas de fases anteriores. MF-001 integrada en MF-004; MF-003 y MF-004 sin autorización de implementación.

- Traspaso a 8.E: una vez acreditada la CI documental, auditar el código actualizado y los textos candidatos por módulos, definir un orden y criterios de aceptación antes de implementar. Reutilizar la infraestructura local tipada existente; no duplicar lógica de dominio en React, no traducir identificadores, comandos ni datos originales, no migrar historia ni anticipar 8.F–8.J. No iniciar automáticamente la implementación. La presente cabecera prevalece sobre estados y planes históricos anteriores, en particular sobre el antiguo valor por defecto del observador y el alcance anterior de MF-002.

### 8.C — Infraestructura i18n y arranque (2026-12-29)

**Registro histórico:** 8.0 cerrada mediante `fc50386`; 8.A y 8.B oficialmente cerradas mediante `fe627b4`. 8.C acreditada mediante producción `ebd63d3` y oficialmente cerrada mediante `44e1b5f`, con CI verde de ambos commits confirmada por el propietario el 2026-12-29. El alcance y las limitaciones de 8.C se registran a continuación; el estado posterior de 8.D figura en la cabecera vigente.

- Implementación: 14 rutas (8 modificadas, 6 nuevas), +579/−20; `src/i18n/recursos.ts` define tres claves de arranque ES/EN y parámetros tipados; `idioma.ts` resuelve `auto`/`es`/`en`, prioriza las preferencias válidas de WebKit y usa inglés como respaldo. Clave exclusiva `thoriapp.language.preference`; estados de persistencia `saved`, `default`, `invalid`, `unavailable`. Fallos de almacenamiento no bloquean i18n ni se presentan como guardado confirmado. Una instancia por arranque, `ProveedorIdioma`/`useIdioma` con `useSyncExternalStore`, actualización reactiva y evento `languagechange`; atributo `lang` antes de React, mensajes de carga/error localizados, diagnóstico de consola conservado y noscript bilingüe. UX-06 intacta. En 8.C aún no había selector de idioma; la interfaz existente conservaba textos en español hasta su localización por módulos. Sin cambios de Rust, IPC, catálogo, datos históricos, observador, consultas Steam, versiones, dependencias, CSP ni permisos.
- Base de integración `fe627b4dad9c960d998b76adf366d5ebd9c3099d`, padre `fc50386cc08e603639f445125437709d40eead21`, continuidad exclusivamente documental. Parche `8.C.3-parche-i18n.zip` SHA-256 `b969ca569495e047f28df6c984829bd0b6115c60c3f7f6786735e83791dacd2c`; evidencias `8.C.4-integracion-i18n.zip` SHA-256 `0e061fbec55bc6872e28dc9e5aba471d557ee7148d26a4a70cf32465affdc55a`. Auditoría independiente favorable: 30/30 y 43/43 huellas internas, 302/302 base, 14/14 finales, 294/294 invariantes; 310/318 rutas rastreadas intactas y seis nuevas autorizadas. Sin R1.
- Validación automatizada en Docker: 2546 frontend (108 archivos, 54/54 focalizadas incluidas), 2291 Rust superadas, 0 fallidas, 36 ignoradas históricas, 23 regresiones dinámicas Bash y un control estático: 4860 pruebas distintas más un control estático. TypeScript, build, Clippy estricto y diff check RC=0. Sin matriz Rust 2/4 ni cargo fmt global: no se modifican mecanismos Rust de concurrencia o persistencia. CI de producción confirmada por el propietario, sin logs nuevos de CI.
- Auditorías: npm producción RC=0, cero vulnerabilidades; desarrollo RC=1 informativo, ocho paquetes afectados (cinco críticos, tres moderados), incluidos `execa` y `@vitejs/plugin-react` omitidos en el resumen del ejecutor. Cargo audit RC=0, ocho avisos permitidos: dos sin mantenimiento (`chrono`, `proc-macro-error`), uno de solidez de memoria (`glib`) y cinco versiones retiradas (`field-offset`, `pin-project-lite`, `serde`, `serde_core`, `serde_derive`); no son todos yanked como indicaba el informe. DEP-01–04 abiertas, lockfiles intactos.
- Validación real en CachyOS (2026-12-29): VR-8C desarrollo 8/8 (arranque sin blanco, imagen/animación/duración, biblioteca, ficha, perfiles, historial, navegación, cierre/reapertura); 8.C.5.B cinco criterios favorables (detección automática inglés, prioridad explícita español, persistencia tras reinicio, recuperación de auto, detección automática español). Capturas de WebKit revisadas: `en-US` → `en` con clave ausente; preferencia `es` recuperada tras reinicio pese a `en-US`; eliminación de la clave restaura `en`; proceso temporal con locale español → `es-ES` y `es` sin preferencia. No se altera permanentemente la configuración regional. VR-8C-P producción 6/6 comunicadas por el propietario (compilación, arranque, presentación, datos, funcionamiento local sin Internet, cierre/reapertura). 19/19 criterios acumulados en distintas rondas, no una sola ejecución. Sin observaciones.
- Reservas: correspondencia regional y recuperación de localStorage acreditadas directamente en desarrollo; no se habilita inspector en producción ni se afirma verificación directa de su `lang`. Escritura mediante API propia, cambio reactivo y fallos de almacenamiento cubiertos por pruebas automatizadas; la prueba real escribe la clave directamente. Tolerancia a almacenamiento inaccesible limitada a i18n, no a todos los módulos históricos. No se aporta log completo de compilación real. Se mantienen los riesgos restantes de 8.B y la validación integral de 8.J; no se certifica preparación pública.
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

- Última implementación: `bdfb981`, CI verde confirmada por el propietario el 2026-12-29. Base precedente `73d8e2c01ef7a7ed5b20d852b97d65d6b9f55867`, último cierre documental de seguridad con CI verde confirmada por el propietario. El hash completo, el padre, las dos rutas de producción y el inventario íntegro de 318 archivos esperados de `bdfb981` se comprueban antes de integrar este parche documental; la auditoría de ChatGPT no sustituye la lectura del repositorio real.
- 6.5.G.A: diagnóstico/planificación completados; B: auditoría transversal en el alcance documentado y evaluación residual completadas; C: validación integral residual favorable por continuidad de evidencias; D: seguridad oficialmente cerrada (`73d8e2c`); F: VIS-01–04 oficialmente cerradas (`ffba186`); E: dictamen final favorable en alcance, con reservas. No se han recuperado los criterios originales completos de A, B, C y E: GR-01–GR-18 es una matriz residual reconstruida por ChatGPT, no una recuperación literal ni una auditoría exhaustiva de toda la aplicación. La matriz y las evidencias están en `STATUS.md`, cabecera de 6.5.G.
- B.R.3: retirada de la fuente de PulseAudio en CS2 (AppID 730), recomendación heurística opcional con descripción prudente; variable, valor, posición, resto del catálogo y allowlist conservados. No se retira la recomendación completa porque perfiles antiguos reconstruyen argumentos por posiciones de `enabled_params`. Nueva regresión Rust `url_fuentes_del_catalogo_son_admitidas`, sin cambio de código Rust productivo. Diff efectivo +21/−4, dos archivos. Vitest 8/8; Rust URL 10/10 (incluida la nueva prueba) y reglas 12/12; TypeScript y Clippy estricto RC=0. VR-B.R.3 6/6 en CachyOS (cinco controles del propietario y comprobación específica mediante captura de CS2, sin necesidad de instalarlo). No se acredita beneficio del ajuste durante una partida. CI verde de `bdfb981` confirmada por el propietario, sin logs/recuentos de CI nuevos.
- Reserva B.R.3: `logs/rcs.txt` conserva RC=101 y RC=0 de URL; el ejecutor explica el primer RC como invocación desde la raíz sin Cargo.toml, corregida al ejecutar en `src-tauri`. No se conserva el log del primer intento (sobrescrito); explicación no verificable independientemente. Resultado final 10/10 verificado en el log. El numstat autorizado inicialmente indicaba +22/−5; el real +21/−4 corresponde a una línea común y fuentes idénticas. No se requiere R1 ni reapertura SEG-02.
- C: se conservan 2510 pruebas frontend (105 archivos), 2290 Rust superadas/0 fallidas/36 ignoradas en cada uno de 2/4/default y 23 Bash dinámicas (4823 distintas) más un control estático, sobre la base F.4 `dbb844e`; 25 controles SEG-04 adicionales sin sumarlos. F.4: los 318 hashes inicial/post-instalación/final son idénticos; las tres matrices Rust tienen las mismas 2326 identidades y estados. Entre F.4 y `73d8e2c`, las listas de 318 hashes solo difieren en seis documentos. B.R.3 introduce las dos modificaciones arriba indicadas; no se repiten suites locales completas ni se recalculan recuentos sobre `bdfb981`. Se aprovecha la CI de producción confirmada por el propietario según su configuración vigente y la validación focalizada posterior.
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

### 6.5.F.2 — Navegación y desplazamiento

- UX-02: retornos contextuales inequívocos, cabecera persistente de ficha y navegación agrupada en Pruebas del juego; controles locales diferenciados. UX-03: retorno persistente en comparaciones largas, sin contenedor de scroll adicional. Se conservan destinos, guardas de guardado y restauración de foco y desplazamiento.
- B3: validación real VR-F2.4 8/8 comunicada por el propietario; restauración de ficha, pestaña, posición y foco, historial y comparación. No se acreditó un defecto del mecanismo original ni se requirió reescribirlo. La reserva histórica de B3 queda superada.
- Integración final C.6.1: 15 archivos frontend y pruebas, +540/−252; 697/697 pruebas focalizadas (incluidas en 2430/2430 frontend, 100 archivos), TypeScript y build correctos según evidencia de integración auditada previamente. Paquete `6.5.F.2.C.6.1-integracion.zip`, SHA-256 `54e2ce28f55e6d75cdf90022ce85f77747eee6f82327ddc8b1e6fef231352e7b`. CI de producción confirmada por el propietario. No se repiten pruebas en el cierre documental.
- Validación real: VR-F2.1 inicial 7/7 y aprobación visual general R1; VR-F2.2 inicial 8/8, aprobación visual general R1 y R2 7/7; VR-F2.3 6/6, VR-F2.4 8/8, VR-F2.5 8/8. Los refinamientos R1 tienen aprobación visual general, no confirmación individual de los 5 y 6 casos respectivamente. No se presenta el agregado nominal 55/55 como recuento de comprobaciones individuales.
- Antecedente C.3: fallo intermitente en `GameCardHistorica.test.tsx`, prueba de CDN tras fallo de decodificación local; aislado 17/17 y repetición completa 2426/2426. C.6.1 sin reproducción comunicada. No se reabre INC-05. Avisos pi-lens registrados, sin corrección fuera de alcance.
- F.3 (UX-07) cerrada oficialmente (`543a854`): bloque visual retirado y textos simplificados, detección interna y observador conservados. F.3 bis (UX-08 de 6.5.F) cerrada oficialmente (`e6b169c`). F.4 (UX-05) cerrada oficialmente (`5ad8129`). F.5 cerrada oficialmente (`6541810`); F.C cerrada oficialmente (`55998f5`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). MF-001–004, DEP-01–04, F19.1/F19.6 y residual de INC-03 sin cambios.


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

> **6.5.E CERRADA OFICIALMENTE el 2026-12-24.** Commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**. ChatGPT aprueba oficialmente el cierre global tras la auditoría independiente favorable de 6.5.E.C; matriz E2-A01–E2-A08: 8/8. **6.5.E.2 evaluada y descartada por innecesariedad técnica, sin implementación.** 6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); la última actuación evaluada es 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera). MF-001 integrada en MF-004; MF-002–004 registradas como propuestas futuras, sin autorización de implementación. No se certifica la preparación pública.

> **6.5.E.1: CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, `docs: consolidar cierre técnico de 6.5.E.1 e INC-09`, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow **Verificación #58**, 2 min 56 s; auditoría documental R1 aprobada). Evaluación de cierre 2026-12-23: matriz **E1-01–E1-12 (12/12) conforme**; validación real integrada **VR-E1 8/8** (CachyOS, base `36e3807`); auditorías independientes favorables de `/tmp/6.5.E.1-evaluacion-residual.zip` (SHA-256 `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`) y `/tmp/6.5.E.1-cobertura-residual.zip` (SHA-256 `dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`); validación automatizada previa sobre la base `36e3807` (no reejecutada ahora): Rust 2263 superadas / 0 fallidas / 36 ignoradas (2, 4 y paralelismo predeterminado), frontend 2421, total 4684; CI verde confirmada por el propietario. **INC-09: CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario; una pulsación de `Shift+F2` con dos juegos abiertos → dos CSV independientes, ~177 ms de separación entre nacimientos; sin duplicación, pérdida ni atribución incorrecta acreditadas; MangoHud no investigado; criterio funcional aprobado: un juego bajo condiciones controladas; ejecución/grabación simultánea de varios juegos no representativa ni requisito; se conservan integridad de datos y atribución correcta; sin gestión avanzada de grabaciones simultáneas, sin descartar grabaciones automáticamente y sin restricciones artificiales). **INC-03 permanece ABIERTA con todo su alcance residual aplazado hasta la futura reincorporación de lanzadores externos** (no bloquea el avance dentro del alcance público exclusivo de Steam; no se declara resuelta). **INC-05 CERRADA OFICIALMENTE el 2026-12-23** (commit de producción **`c1f11a7`** y cierre documental **`36e3807`**, ambos publicados en `main`, sincronizados con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente INC-05.C.3 aprobada y validación real INC-05.D **8/8**; no queda ninguna formalización documental pendiente). **PUB-STEAM.3: CERRADA OFICIALMENTE el 2026-12-23** (CI verde de `6bf19d8` confirmada por el propietario; VR-01–VR-04 32/32). **INC-04: CERRADA OFICIALMENTE el 2026-12-23 por no reproducción** (commit de evaluación `5b8565e`, CI verde confirmada por el propietario; 14/14 comprobaciones reales; auditoría documental INC-04.E.2 aprobada). **INC-07 no se reabre.** **6.5.E CERRADA OFICIALMENTE el 2026-12-24 (`8df3123`, CI verde confirmada por el propietario); última actuación evaluada: 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); DEP-01 a DEP-04 pendientes; F19.1 y F19.6 aplazadas; MF-001, MF-002 y MF-003 sin autorización de implementación**. No se certifica la preparación pública. Las referencias anteriores a resultado parcial, evaluación pendiente, publicación pendiente o fase abierta describen el estado histórico previo a esta actualización. Véase §1.1 y `STATUS.md` §6.5.E.1.

Documento de **traspaso operativo** para una sesión nueva de PI (`/new`). Dice **dónde mirar,
qué está abierto y qué no se rompe**. **No es un historial**: el historial vive en `STATUS.md`
y no se duplica aquí. Si algo discrepa, **manda el código**; para lo histórico, `STATUS.md`.

- **Referencia histórica de cierre: INC-09**, el 2026-12-23, por ausencia de defecto acreditado en Thoriapp (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario). **Subfase histórica cerrada oficialmente: 6.5.E.1**, el 2026-12-23 (mismo commit `478ab5c`, CI verde confirmada por el propietario). Antes: **INC-05**, el 2026-12-23 (commit de producción `c1f11a7` y cierre documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario). Antes: **INC-04**, el 2026-12-23, por no reproducción del defecto original en la implementación vigente (commit de evaluación `5b8565e`, CI verde confirmada por el propietario). **Último subbloque PUB-STEAM cerrado oficialmente: PUB-STEAM.3**, el 2026-12-23, con CI verde de `6bf19d8` confirmada por el propietario. MF-002 registrada, sin implementación.
- **Repositorio:** `/workspace/tauri-app` (Rust + React + TypeScript + Tauri 2).
- **Intervención cerrada oficialmente antes de PUB-STEAM.3:** **INC-07** (atribución de grabaciones sin
  identidad acreditada), **CERRADA OFICIALMENTE el 2026-12-23** por certificación de ChatGPT.
  Commit de consolidación **`95f9ff9ae71d7cb2de458282167bc20e5693cd4d`** (`fix: corregir la
  atribución de grabaciones y consolidar INC-07`), publicado en `main` y sincronizado con
  `origin/main`, con **CI verde confirmada por el propietario**. Es la **intervención cerrada oficialmente antes de PUB-STEAM.3**; **PUB-STEAM.2.C permanece cerrado oficialmente**. 14 archivos consolidados (10 de código/pruebas y 4 documentos). **Evidencias
  conservadas:** Rust **2247 superadas / 0 fallidas / 36 ignoradas**; Clippy estricto RC=0;
  `cargo audit` RC=0 (7 avisos preexistentes); `npm run build` RC=0; `git diff --check` RC=0;
  validación real auditada V01–V03 (117 registros, seis grabaciones acreditadas de seis, cero
  errores de persistencia, defecto original no reproducido). **NO se reabre.**
- **Subbloque PUB-STEAM cerrado antes de PUB-STEAM.3:** **PUB-STEAM.2.C** (adaptación de interfaz al
  soporte exclusivo de Steam), **consolidado en
  `0138bc3e83bea72e7be69a05fb5a822cfe826127`** (`feat: adaptar la interfaz al soporte de Steam
  (PUB-STEAM.2.C)`), publicado en `main` por el propietario, con **CI técnica remota verde
  confirmada por el propietario**. Seis archivos, **sin cambios de Rust, contratos IPC,
  persistencia, dependencias ni migraciones**: `src/App.tsx`, `src/App.test.tsx`,
  `src/hooks/useLibrary.ts`, `src/hooks/useLibrary.test.ts`,
  `src/components/LibraryView.tsx`, `src/components/LibraryView.test.tsx` (**+560/−55**).
  **Validación técnica integral:** frontend **2411 aprobadas en 100 archivos**, Rust **2198
  aprobadas / 0 fallidas / 33 ignoradas**, total **4609**; TypeScript, build, Clippy,
  `git diff --check` y auditorías RC=0 (`npm audit` 0 vulnerabilidades; `cargo audit` 7
  advertencias conocidas). **Validación real del propietario en CachyOS: 8/8** (C.V01–C.V08,
  sin observaciones). **Su consolidación documental se publicó en `ed1354b`**
  (`docs: consolidar PUB-STEAM.2.C y preparar traspaso a PUB-STEAM.3`), **con CI documental
  verde confirmada por el propietario: PUB-STEAM.2.C está OFICIALMENTE CERRADO** y es el
  **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3**. **No se declara preparada la primera versión
  pública.** Véase 1.4.2.
- **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Validación en CachyOS; C.1–C.8 conformes en el alcance evaluado.
  La ronda original parcial queda documentada en 1.4.3. No se declara preparada la primera versión pública.
  **Estado vigente de INC-07 (2026-12-23): CERRADA OFICIALMENTE** por certificación de ChatGPT,
  con commit de consolidación **`95f9ff9`** publicado en `main`, sincronizado con
  `origin/main` y con **CI verde confirmada por el propietario** (véase 1.5). **intervención cerrada oficialmente antes de PUB-STEAM.3.** **No se reabre.**
  Un arreglo localizado de INC-07 en `sessions.rs` y `sessions_service.rs` pasó las pruebas
  automáticas pero **falló en la validación real**; el propietario lo **revirtió** (`git restore`,
  sin commit). **No se conserva ni se recupera.** La causa exacta del fallo **no está demostrada**.
  La rectificación estructural posterior (R2.A → R2.C.3, patrón **R2.A.1 → R2.C.3**) queda
  **integrada y auditada**; véase 1.5 para el detalle y las limitaciones.
- **Bloques cerrados anteriores:** **PUB-STEAM.2.B** (frontera Steam del
  observador de sesiones), **consolidado en `c52f8d6f612d769f2bdc982acd4d7c509f2ab954`**
  (`feat: simplificar frontera Steam del observador (PUB-STEAM.2.B)`), publicado en `main`
  por el propietario, con **CI remoto verde confirmado por el propietario**. Único archivo:
  `src-tauri/src/sessions_service.rs` (**+934/−4**; 248 líneas de producción y 686 de
  pruebas; 15 pruebas nuevas en `pruebas_frontera_de_soporte`, 2198 superadas / 0 fallidas /
  33 ignoradas con 2, 4 y paralelismo predeterminado; Clippy, `cargo audit` —7 advertencias
  conocidas— y `git diff --check` favorables). **Consolidación documental de 2.B: publicada en
  `9b78c2b`** (`docs: cerrar PUB-STEAM.2.B y preparar traspaso a 2.C`).
- **Bloque cerrado anterior:** **PUB-STEAM.2.A** (soporte público exclusivo de Steam;
  política de soporte centralizada en Rust), **cerrado en su alcance técnico** con el commit
  de consolidación **`ac1ed7e9d35edab1d9471144e5ed37a93ec2d58e`** (`feat: consolidar
  PUB-STEAM.2.A y limitar el soporte inicial a Steam`), realizado y publicado por el
  propietario, con **CI remoto verde confirmado por el propietario**. 17 archivos consolidados
  (8 de código/pruebas + 9 documentos). **Validación local:** Rust 2183 superadas, 0 fallidas,
  33 ignoradas (2, 4 y paralelismo predeterminado); frontend 2392 en 100 archivos; total 4575;
  Clippy, TypeScript, build y auditorías RC=0. **Cierre documental de PUB-STEAM.2.A:
  publicado en `e991d8f`** (intervención 2.A.5, `docs: cerrar oficialmente PUB-STEAM.2.A y
  preparar traspaso a 2.B`).
- **Bloque cerrado anterior:** **INC-01** (guardado y continuación desde el diálogo
  de cambios pendientes, unificación visual de los diálogos y aislamiento del foco),
  **RESUELTA técnica y funcionalmente** y **consolidada en `2fbe44a`** (`fix: resolver INC-01 y
  unificar guardado y aislamiento del foco`), commit del propietario con **CI remoto verde
  confirmado por el propietario**; **validación real definitiva G.11: 9/9**; **47 regresiones
  dirigidas `[INC-01.Rxx]`**; **80 entradas** de auditoría (72 archivos + 8 directorios).
  **Cierre documental de INC-01: publicado en `6ce15ea`** (`docs: cerrar oficialmente INC-01 y
  actualizar el traspaso`).
- **Bloque cerrado anterior:** **INC-08** (navegación desde la biblioteca histórica),
  **CERRADA el 2026-12-16**: commit de consolidación **`c19285c`** (`fix: corregir
  navegación desde la biblioteca histórica (INC-08)`), realizado y publicado (push) por el
  propietario, con **CI remoto verde confirmado por el propietario**; validación técnica
  integral y validación real **7/7** aprobadas; **18 regresiones `[INC-08.Rxx]`**.
  **Cierre documental definitivo de INC-08: `5dafdd1`**
  (`docs: cerrar oficialmente INC-08 y preparar traspaso a INC-01`).
- **Bloque cerrado anterior:** **INC-06** (reescaneo integral de la biblioteca),
  **CERRADA el 2026-12-15**: commit de consolidación **`20e86e5`** (`feat: implementar
  biblioteca histórica y consolidar reescaneo integral INC-06`), realizado y publicado (push)
  por el propietario, con **CI remoto verde confirmado por el propietario**; 21 archivos
  consolidados. **Cierre documental definitivo de INC-06: `e9bb5ac`**
  (`docs: cerrar oficialmente INC-06 y preparar traspaso a INC-08`), **publicado y con CI
  remoto verde confirmado por el propietario**. No confundas `20e86e5` (consolidación de
  código, pruebas y documentación) con `e9bb5ac` (cierre documental).
- **Cierre documental de INC-08:** **completado y publicado en `5dafdd1`**
  (`docs: cerrar oficialmente INC-08 y preparar traspaso a INC-01`). **No confundir** el commit
  de consolidación **`c19285c`** (ya publicado, CI verde) con el commit documental `5dafdd1`.
- **Cierre documental de INC-01:** **completado y publicado en `6ce15ea`**
  (`docs: cerrar oficialmente INC-01 y actualizar el traspaso`). **No confundir** la
  consolidación **`2fbe44a`** (código, pruebas y CI verde) con el commit documental `6ce15ea`.
- **INC-02 (continuidad de sesiones de ejecución): CERRADA oficialmente.** RESUELTA técnica y
  funcionalmente y consolidada en **`fd97dd8`** (`fix: corregir la continuidad de sesiones de
  ejecución (INC-02)`), commit del propietario con **CI remoto verde confirmado por el
  propietario**; **validación real 9/9** (E.00–E.08); **nueve nuevas pruebas Rust**; **131
  pruebas** en `pruebas_reparacion_transaccional`; auditorías externas de código y evidencias
  aprobadas. **Cierre documental de INC-02: publicado en `c721217`** (`docs: cerrar
  oficialmente INC-02 y actualizar el traspaso`). **No reabrir.**
- **Última fase cerrada definitivamente:** **6.5.E.0** (2026-12-13): commit de consolidación
  **`6a83ea7`** (push del propietario y CI remoto verde) y **cierre documental definitivo
  `bb7883b`** (con CI verde acreditado por el propietario).
- **Fase cerrada anterior:** **6.5.D.3** (2026-12-10), commit **`19b4f8d`**.
- **Subfase histórica cerrada oficialmente: 6.5.E.1** (2026-12-23, commit de consolidación
  documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el
  propietario; auditoría documental R1 aprobada). **Fase CERRADA OFICIALMENTE el 2026-12-24:** **6.5.E** (commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8) — **6.5.E.1**
  (biblioteca histórica) **CERRADA OFICIALMENTE el 2026-12-23** (matriz E1-01–E1-12 conforme;
  VR-E1 8/8; auditorías independientes favorables); **INC-06 cerrada** (véase arriba); **INC-08 cerrada**
  (véase arriba); **INC-01 RESUELTA** y consolidada en `2fbe44a` (CI remoto verde confirmado
  por el propietario), con cierre documental `6ce15ea`; **INC-02 CERRADA oficialmente** y
  consolidada en `fd97dd8` (CI remoto verde confirmado por el propietario), con cierre
  documental publicado en `c721217`. Estado consolidado en el apartado
  1.1; el historial detallado está en `STATUS.md` (§6.5.E.1, §INC-06, §INC-08, §INC-01,
  §INC-02). **INC-09 CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, publicado y con CI verde confirmada por el propietario). **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)**.
- **HEAD de partida de la consolidación documental vigente:** `36e380787e9435ef7ad50b614bcc65e8d69ab7c1`
  (`36e3807`, `docs: cerrar oficialmente INC-05 y consolidar traspaso`), `main`, sincronizado con
  `origin/main`, limpio. **El HEAD de partida es solo una referencia histórica**: comprueba
  `git log` / `git status` antes de situarte.
- **Cualquier hash posterior puede existir.** No inventes hashes ni asumas que `36e3807` es el
  HEAD actual: comprueba `git log` / `git status` antes de situarte. Las referencias de este
  documento **pueden haber quedado atrás** por commits documentales posteriores: confirma el
  `HEAD` real.

## 1. Estado actual

La cabecera 8.E es la referencia operativa vigente. La tabla conserva los cierres históricos y las deudas abiertas; sus filas de planificación anteriores no determinan la siguiente actuación.

| Elemento | Estado |
|---|---|
| **8.D — Configuración** | **Acreditada técnica y funcionalmente** (producción `36fcd1b`, CI verde confirmada, 42/42 controles reales). Cierre oficial `1dd5cc3`, CI verde confirmada. MF-002 parcialmente implementada; privacidad aplazada. |
| **PUB-STEAM (2.A–2.A.5)** | **CERRADA en su alcance técnico el 2026-12-20.** Commit de consolidación **`ac1ed7e9d35edab1d9471144e5ed37a93ec2d58e`** (`feat: consolidar PUB-STEAM.2.A y limitar el soporte inicial a Steam`), push del propietario y **CI remoto verde confirmado por el propietario**. **Decisión de producto:** soporte público exclusivo de Steam; Heroic, Lutris y Heronite temporalmente deshabilitados. **2.A.5:** cierre documental en `e991d8f`. Véase 1.4. |
| **PUB-STEAM.2.C** | **CERRADA oficialmente** (alcance técnico el 2026-12-21; cierre oficial con la CI documental verde de `ed1354b`, confirmada por el propietario). Commit de consolidación **`0138bc3e83bea72e7be69a05fb5a822cfe826127`** (`feat: adaptar la interfaz al soporte de Steam (PUB-STEAM.2.C)`), publicado en `main` por el propietario y **CI técnica remota verde confirmada por el propietario**. **Seis archivos frontend** (sin Rust, IPC, persistencia, dependencias ni migraciones): filtros de plataforma derivados de `fuentesSoportadas` (ocultos con una sola fuente soportada o ninguna), filtro efectivo resuelto en `App` antes de filtrar y fallback a `all`, `vacioConfirmado` sobre la biblioteca **soportada** (las fuentes `deshabilitado` quedan fuera). **Frontend 2411 aprobadas en 100 archivos**, Rust **2198 / 33 ignoradas / 0 fallidas**, total **4609**; Clippy, TypeScript, build, `git diff --check` y auditorías RC=0. **Validación real del propietario: 8/8** (C.V01–C.V08). **Consolidación documental publicada en `ed1354b`** (`docs: consolidar PUB-STEAM.2.C y preparar traspaso a PUB-STEAM.3`), con **CI documental verde confirmada por el propietario**. Es el **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3** (la **intervención cerrada oficialmente antes de PUB-STEAM.3** es **INC-07**, `95f9ff9`, 2026-12-23). Véase 1.4.2. |
| **PUB-STEAM.3** | **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** C.1–C.8 conformes en el alcance evaluado; evidencias y límites en 1.4.3 y STATUS.md. No se declara preparada la primera versión pública. |
| **PUB-STEAM.2.B** | **CERRADA en su alcance técnico el 2026-12-21.** Commit de consolidación **`c52f8d6f612d769f2bdc982acd4d7c509f2ab954`** (`feat: simplificar frontera Steam del observador (PUB-STEAM.2.B)`), publicado en `main` por el propietario y **CI remoto verde confirmado por el propietario**. **Solución definitiva S.1.R1:** solo `src-tauri/src/sessions_service.rs` (**+934/−4**; 248 líneas de producción y 686 de pruebas). **Rust 2198 superadas / 0 fallidas / 33 ignoradas** (2, 4 y predeterminado); Clippy y `cargo audit` (7 advertencias conocidas) RC=0; `git diff --check` favorable. **Arquitectura A–F inicial descartada** por complejidad y regresión real de atribución Steam. **Validación real acotada del propietario** (PoE2; Eslabong excluido; coexistencia) — **no es certificación integral**. **Consolidación documental: publicada en `9b78c2b`** (`docs: cerrar PUB-STEAM.2.B y preparar traspaso a 2.C`). Véase 1.4.1. |
| **6.5.E.0** | **CERRADA el 2026-12-13.** Commit de consolidación `6a83ea7`, push del propietario y **CI remoto verde**; **cierre documental definitivo `bb7883b`** (CI verde acreditado por el propietario). Auditoría documental aprobada. |
| **F19.2** | **Cerrada en el alcance aprobado.** Consolidación `6e32479`. Validación integral local superada; CI remoto verde. |
| **F19.3** | **Cerrada en el alcance aprobado.** Consolidación `0c7752a`. Auditoría r2 aprobada por ChatGPT. Validación integral local superada; CI remoto verde. |
| **F19.4** | **Cerrada en el alcance aprobado.** Consolidación `fdf7170`. **Validación real del propietario: 11/11**; CI remoto verde. |
| **F19.6** | **APLAZADA por decisión del propietario hasta después de publicar.** Diagnóstico hecho más **evidencia empírica** (5 escaneos al arrancar en desarrollo, 3.º y 4.º solapados). **Defecto no corregido**. Deuda no bloqueante. |
| **F19.7** | **Cerrada en el alcance aprobado.** Consolidación `389bf32`. Implementada, auditada sin correcciones y validada en el equipo (**12/12**); CI remoto verde. |
| **F19.1** | **APLAZADA por decisión del propietario hasta después de la primera publicación.** Diagnóstico técnico y evidencias hechos; **dos diseños rechazados por el auditor**; **ninguna implementación**. **Defecto no corregido**; deuda **no bloqueante**. |
| **F19.5** | **Cerrada en el alcance aprobado.** Consolidación `e733803`. Implementada, validada técnicamente y auditada externamente sin correcciones; CI remoto verde. |
| **INC-06** | **CERRADA oficialmente el 2026-12-15.** Commit de consolidación `20e86e5`, push del propietario y **CI remoto verde** confirmado por el propietario; **cierre documental definitivo `e9bb5ac`**, publicado y con CI remoto verde; validación técnica, real y documental aprobadas; 21 archivos consolidados. |
| **INC-08** | **CERRADA oficialmente el 2026-12-16.** Commit de consolidación `c19285c`, push del propietario y **CI remoto verde** confirmado por el propietario; validación técnica y real (7/7) aprobadas; 18 regresiones `[INC-08.Rxx]`. **Cierre documental definitivo `5dafdd1`**, publicado. |
| **INC-01** | **CERRADA oficialmente.** **RESUELTA técnica y funcionalmente; consolidada en `2fbe44a`** (`fix: resolver INC-01 y unificar guardado y aislamiento del foco`), push del propietario y **CI remoto verde** confirmado por el propietario; validación real definitiva **G.11 9/9**; **47 regresiones `[INC-01.Rxx]`**; auditoría integral aprobada. **Cierre documental definitivo `6ce15ea`**, publicado. |
| **INC-02** | **CERRADA oficialmente.** **RESUELTA técnica y funcionalmente; consolidada en `fd97dd8`** (`fix: corregir la continuidad de sesiones de ejecución (INC-02)`), push del propietario y **CI remoto verde confirmado por el propietario**; **validación real 9/9** (E.00–E.08); **nueve nuevas pruebas Rust**; **131 pruebas** en `pruebas_reparacion_transaccional`; auditorías externas aprobadas. **Cierre documental publicado en `c721217`.** **No reabrir.** |
| **6.5.E** | **CERRADA OFICIALMENTE el 2026-12-24.** Commit de consolidación documental y acreditación del cierre `8df3123`, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8. 6.5.E.1 **CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario; auditoría documental R1 aprobada); INC-06, INC-08, INC-01, INC-02 **e INC-09 cerradas oficialmente**; **6.5.E.2 descartada por innecesariedad técnica, sin implementación**. |
| **Actuación histórica anterior a fase 8** | **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)). **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`). **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación `95f9ff9`, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**): es la **intervención cerrada oficialmente antes de PUB-STEAM.3**. **PUB-STEAM.2.C permanece cerrado oficialmente.** **PUB-STEAM.3 cerrada oficialmente.** Véase 1.5 y 1.4.3. **No iniciar ninguna intervención por iniciativa propia.** |
| **Secuencia consolidada de subfases** | **6.5.F — Limpieza UX/UI** (cerrada oficialmente (`55998f5`); F.1 cerrada; F.2 cerrada (`5bc2bf2`); F.3 cerrada (`543a854`); F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`)). Después, **6.5.G — Validación integral** (acreditada en alcance; cierre condicionado; véase cabecera). |
| **Deudas abiertas** | **F19.1 y F19.6** (aplazadas hasta después de la primera publicación, defectos no corregidos), **DEP-01 a DEP-04** (dependencias, tratamiento antes de distribución pública), **INC-03** (abierta con alcance residual aplazado, véase 1.2) y **validación empírica de metodología estadística** (antes de distribución pública, fase 10). INC-09 está cerrada oficialmente mediante `478ab5c`, con CI verde confirmada por el propietario; no se reabre. **INC-01/02/04/05/06/07/08/09 no están en esta lista: cerradas oficialmente** (no se reabren); **ocho de las nueve incidencias (INC-01, INC-02, INC-04, INC-05, INC-06, INC-07, INC-08 e INC-09) están cerradas oficialmente y solo INC-03 permanece abierta**. **INC-04 oficialmente cerrada el 2026-12-23 por no reproducción**; **INC-07 oficialmente cerrada el 2026-12-23** (no se reabre). **INC-05 oficialmente cerrada el 2026-12-23** (commit de producción **`c1f11a7`**, CI verde confirmada por el propietario; no se reabre). **MF-001** es una referencia histórica integrada en MF-004, no una incidencia ni una implementación autorizada. |

### 1.1 6.5.E — 6.5.E.1, INC-06, INC-08, INC-01 e INC-02

- **6.5.E.1 — Biblioteca histórica**: **implementada** y auditada (r1, r2). Selección e identidad
  bajo **autoridad de Rust** (`juegos_historicos_de`); lectura por **ids exactos** sin recorte
  (`trim_history`) y sin modificar las grabaciones persistidas (`load_benchmarks_historicos`;
  el lector común puede crear copias defensivas de archivos corruptos vía `copiar_danado`, por lo
  que no se afirma ausencia absoluta de efectos sobre el sistema de archivos ante corrupción);
  conservación de grabaciones históricas por encima del límite habitual; propagación de errores;
  tratamiento conservador de duplicados e identificadores ausentes; protección frente a
  respuestas asíncronas obsoletas; **vista histórica separada** de las acciones de juegos
  instalados (`GameCardHistorica`, `PruebasHistoricas`); Rust conserva la autoridad sobre
  identidad y pertenencia.
  **Estado: CERRADA OFICIALMENTE el 2026-12-23** (evaluación de cierre 2026-12-23; commit de
  consolidación documental y acreditación del cierre **`478ab5c`**, publicado en `main`,
  sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow
  Verificación #58, 2 min 56 s; auditoría documental R1 aprobada). **Matriz E1-01–E1-12 conforme** (E1-01 selección
  de juegos históricos; E1-02 exclusión de instalados; E1-03 transición desinstalación/
  reinstalación; E1-04 portadas y nombres históricos; E1-05 acceso a grabaciones históricas;
  E1-06 navegación entre bibliotecas; E1-07 reescaneo y actualización; E1-08 identidad y
  atribución; E1-09 guardado y protección de cambios pendientes; E1-10 conservación de datos
  históricos; E1-11 lectura histórica e integridad — auditoría técnica; E1-12 validación real
  integrada). Los identificadores E1-xx son anclas de evaluación definidas por ChatGPT, no
  criterios originales numerados. **Validación real integrada VR-E1 8/8** (2026-12-23, CachyOS,
  base `36e3807`, propietario; comunicación directa del propietario a ChatGPT, sin capturas ni
  registros inventados): VR-E1.01 biblioteca instalada OK; .02 biblioteca histórica OK; .03
  consulta de grabación OK; .04 abrir un juego instalado OK; .05 crear cambios pendientes OK; .06
  cancelar la navegación OK; .07 confirmar el descarte OK; .08 comprobación final OK.
  **Validación automatizada previa** (base `36e3807`, no reejecutada): Rust 2263 superadas / 0
  fallidas / 36 ignoradas (2, 4 y paralelismo predeterminado), frontend 2421, total 4684; CI verde
  confirmada por el propietario. **Paquetes auditados:**
  `/tmp/6.5.E.1-evaluacion-residual.zip` (361211 bytes, SHA-256
  `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`), auditoría favorable con
  observaciones; `/tmp/6.5.E.1-cobertura-residual.zip` (510690 bytes, SHA-256
  `dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`), auditoría técnica
  aprobada con observaciones no bloqueantes. **Precisión conservada:** la prueba existente de
  petición vacía no acredita específicamente una petición vacía con archivo corrupto (la
  implementación comprueba el estado del archivo incluso en esa situación); la cobertura de
  errores de permisos existe en el lector común mediante
  `s51_archivo_sin_permisos_es_error_no_lista_vacia`. Las observaciones no bloqueantes no
  requieren nuevas pruebas ni cambios de producción. **INC-03 permanece abierta con todo su
  alcance residual aplazado** (no bloquea el avance dentro del alcance público exclusivo de
  Steam). **6.5.E.2 descartada por innecesariedad técnica, sin implementación**.
- **INC-08 — Navegación desde la biblioteca histórica**: **CERRADA oficialmente el
  2026-12-16** (commit de consolidación **`c19285c`**, push del propietario y **CI remoto
  verde** confirmado; validación técnica integral y validación real **7/7** aprobadas;
  diagnóstico, diseño, implementación y auditoría externa aprobados). Pulsar **«Mi
  biblioteca»** desde la biblioteca histórica reutiliza `volverAInstalados()` dentro del
  destino de `abandonarFicha()` (`v === 'library' && historicoVisibleRef.current`). Preserva
  bloqueo de navegación, cambios pendientes, coordinación de biblioteca, generaciones,
  descarte de respuestas obsoletas, cancelación de solicitudes, búsqueda/orden y destinos
  internos. Sin cambios en Rust, IPC, persistencia, identidad ni el coordinador de INC-06.
  **18 regresiones `[INC-08.Rxx]`**; frontend 99 archivos / 2301 pruebas (2 workers, 4 workers
  y predeterminado); Rust 2140 superadas / 33 ignoradas / 0 fallidas (2, 4 y predeterminado);
  TypeScript, build, Clippy y `git diff --check` satisfactorios; `npm audit --omit=dev` 0;
  `cargo audit` 7 advertencias conocidas. **DEP-01 no está resuelta.** Historial, reservas y
  limitaciones de auditoría: `STATUS.md` §INC-08. **Cierre documental definitivo `5dafdd1`**,
  publicado.
- **INC-01 — Diálogo de cambios pendientes: guardar y continuar**: **CERRADA oficialmente**;
  **RESUELTA técnica y funcionalmente**; **consolidada en `2fbe44a`** (`fix: resolver INC-01 y
  unificar guardado y aislamiento del foco`), push del propietario y **CI remoto verde
  confirmado por el propietario**; **cierre documental definitivo `6ce15ea`** (`docs: cerrar
  oficialmente INC-01 y actualizar el traspaso`), publicado. Diagnóstico del guardado y la continuación con y sin perfil cargado;
  **un único sistema de guardado** que reutiliza los mecanismos existentes; guardado y
  continuación en las **tres rutas de navegación afectadas**; creación mediante el modal
  existente y actualización del perfil cargado; navegación **solo tras guardado confirmado y
  vigente**; protección frente a cancelación, fallo, obsolescencia, desactualización y
  acciones concurrentes; conservación de cambios posteriores a una instantánea persistida;
  prevención de duplicados involuntarios; tratamiento de la incertidumbre de persistencia sin
  asumir que un fallo de transporte implica ausencia de escritura; corrección de la referencia
  inicial ante ediciones tempranas de comando y Proton; **unificación visual de los tres
  diálogos afectados** y eliminación del botón **Cancelar duplicado**; **aislamiento del fondo
  (`inert`) y navegación por teclado**; extracción del hook compartido **`useTrampaDeFoco`**
  entre `ConfirmDialog` y `SaveProfileModal`. Sin cambios en Rust, IPC, formatos persistidos,
  identidad de juegos ni el coordinador de INC-06. **47 regresiones `[INC-01.Rxx]`**;
  validación real definitiva **G.11 9/9**; auditoría integral **H.2 aprobada**; **80 entradas**
  de auditoría (`/tmp/thoriapp-inc01-h1-auditoria.zip`). Historial y limitaciones:
  `STATUS.md` §INC-01. **Cierre documental definitivo `6ce15ea`**, publicado.
- **INC-02 — Continuidad de sesiones de ejecución**: **RESUELTA técnica y funcionalmente** y
  **consolidada en `fd97dd8`** (`fix: corregir la continuidad de sesiones de ejecución
  (INC-02)`), push del propietario y **CI remoto verde confirmado por el propietario**.
  Reproducción real del defecto con **Path of Exile 2**: sesiones de ejecuciones anteriores
  permanecían incorrectamente abiertas; la causa estaba en `data_actualizada` de
  `sessions_service.rs`, que confundía la **identidad del juego** con la **continuidad de una
  ejecución concreta** (la identidad comercial o el AppID no acreditan continuidad por sí
  solos). Continuidad basada en identidad compatible **y** coincidencia acreditada del árbol
  de ejecución; conservación del tratamiento de ausencias y cierre tras las pasadas
  correspondientes (`PASADAS_SIN_VERLO`); protección de sesiones insertadas concurrentemente
  durante el escaneo; tratamiento conservador de relaciones ambiguas (sin publicación
  positiva, adopción ni cierre indebido; exclusión temporal de los grupos ambiguos de la
  creación de nuevas sesiones); pérdida global de visibilidad conservada. Sin cambios en
  esquema de persistencia, IPC, frontend, asociación de grabaciones ni autoridad de Rust.
  **Único archivo de código modificado: `src-tauri/src/sessions_service.rs`** (1649
  inserciones, 178 eliminaciones); **nueve nuevas pruebas Rust**; **131 pruebas** en
  `pruebas_reparacion_transaccional`; auditorías externas de código y evidencias aprobadas.
  **Validación real 9/9** (E.00–E.08; Path of Exile 2 y PlateUp!) y complementaria con
  Heronite: **Slay the Spire 2**. Validación integral: frontend 2384; Rust 2149 superadas, 0
  fallidas, 33 ignoradas (2 hilos, 4 hilos y predeterminado; mismo conjunto); total **4533**
  distintas; incremento respecto a INC-01: **9 pruebas Rust**. **Cierre documental pendiente
  de publicación de este cambio**; su commit aún no existe y su hash no se inventa. Historial,
  limitaciones y hallazgos pendientes: `STATUS.md` §INC-02.
- **INC-06 — Reescaneo integral de la biblioteca**: **CERRADA oficialmente el 2026-12-15**
  con el commit de consolidación **`20e86e5`** (`feat: implementar biblioteca histórica y
  consolidar reescaneo integral INC-06`), push del propietario y **CI remoto verde** confirmado
  por el propietario; **cierre documental definitivo `e9bb5ac`** (`docs: cerrar oficialmente
  INC-06 y preparar traspaso a INC-08`), **publicado y con CI remoto verde confirmado por el
  propietario**; validación técnica, real y documental aprobadas; **21 archivos consolidados**;
  **DEP-01 a DEP-04 permanecen abiertas**.
  - Diagnóstico (INC-06.C, solo lectura): el reescaneo manual solo actualizaba fuentes externas
    (Steam no se reflejaba sin reiniciar) y Heronite 2.2.0 aparecía con 0 juegos por sus
    catálogos vacíos `{}`.
  - **A**: cobertura y tratamiento de errores (`cobertura.rs`).
  - **B.1**: IPC `reescaneo_de_biblioteca` — cuatro fuentes independientes (`steam`, `lutris`,
    `heroic`, `heronite`), cada una con `juegos`, `cobertura` y `motivo`.
  - **B.2** (B.2.1, B.2.2, r1/r2): `api.reescaneoDeBiblioteca`; `App` es el único coordinador
    (admisión antes de efectos, una operación de biblioteca en vuelo, generaciones, intención
    pendiente); `useLibrary` publica **atómicamente** (una sola `PublicacionDeBiblioteca
    { estado, derivado, resumen }`, una sola derivación); ante fallo (IPC, preparación,
    procesamiento) **conserva la última lista aceptada** con aviso neutro persistente; avisos de
    cobertura; `AVISO_FALLO_IPC`, `AVISO_COBERTURA_LIMITADA`, `AVISO_FALLO_PROCESAMIENTO`.
  - **C.1** (C.1, r1, revisión r2): compatibilidad acreditada con **Heronite 2.2.0**. Un único
    predicado `es_catalogo_heronite_vacio_autorizado(data_dir, path)` acepta `{}` solo en las
    cuatro rutas exactas de catálogo bajo el `data_dir` del escaneo y solo con contexto de
    `data_dir`. Véase la referencia externa abajo.
  - **C.2**: validación real del propietario — desinstalación y reinstalación de Steam detectadas
    por reescaneo manual **sin reiniciar**; 8/8 comprobaciones; resultados reales: **Steam 10,
    Lutris 8, Heroic 1, Heronite 12** juegos, las cuatro con cobertura **completa** y sin motivo
    de degradación.
  - **C.3**: validación integral local — 99 archivos / 2283 pruebas frontend; Rust 2140
    superadas, 0 fallidas, 33 ignoradas (2 hilos, 4 hilos y predeterminada); clippy limpio;
    `npm audit --omit=dev` 0; `cargo audit` 7 avisos conocidos; `git diff --check` limpio.
  - **C.4**: ZIP de consolidación auditado favorablemente por ChatGPT (93 archivos, 92/92
    huellas). **C.5** (con r1 y r2): consolidación documental. **C.6**: cierre oficial
    (traspaso a INC-08), publicado en **`e9bb5ac`** (`docs: cerrar oficialmente INC-06 y
    preparar traspaso a INC-08`) con CI remoto verde confirmado por el propietario.

**Referencia externa Heronite:** <https://github.com/RafaelGoulartB/Heronite>, versión instalada
**2.2.0**, etiqueta `v2.2.0`, SHA `98c02f333db25e9047c0986691f7488964e8949b`; revisión de
referencia auditada **`f02fcc2`**; los nueve archivos relevantes comparados por el propietario
sin diferencias entre ambas. **Escritura** de `{}` acreditada para **GOG, Amazon y Epic**;
**lectura** de `{}` acreditada para **Sideload**. Aceptación **restringida a las cuatro rutas
conocidas**. **Un catálogo vacío no acredita ausencia física de ejecutables.**

### 1.2 Incidencias pendientes (6.5.E, no resueltas)

| Ref. | Contenido |
|---|---|
| **INC-03** | Detección y grabaciones de Dungeons And Dynasties. **Abierta; todo su alcance residual aplazado hasta la futura reincorporación de lanzadores externos; no bloquea el avance dentro del alcance público exclusivo de Steam; no se declara resuelta.** |
| **INC-04** | Exclusión de juegos instalados de la biblioteca histórica. **CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en la implementación vigente.** Fundamentos: auditoría estática independiente de ChatGPT (INC-04.A.2); INC-04.A.3 **6/6** e INC-04.A.4 **8/8** comprobaciones reales = **14/14** favorables; sin modificación del código de producción; sin causa raíz original demostrada; sin atribuir la desaparición del defecto a ningún commit concreto; auditoría documental **INC-04.E.2 aprobada**; commit de evaluación **`5b8565e`**, publicado y con **CI verde confirmada por el propietario** (véase 1.2.1). **No se reabre.** |
| **INC-05** | Portadas históricas y nombre visible. **CERRADA OFICIALMENTE el 2026-12-23** (commit de producción **`c1f11a7`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**). Corrección implementada: `covers.rs` portada local de Steam (esquemas hash `<appid>/<hash>/`, directo y plano antiguo; fallbacks preexistentes conservados); `GameCardHistorica` reutiliza `useLocalCover` con `CoverRef` mínimo; `display_game_name` separa la etiqueta visible de `norm_game_name`; regresiones de decodificación, invalidación de caché y respuestas IPC obsoletas corregidas. Fundamentos: auditoría independiente **INC-05.C.3 aprobada**; validación automatizada (2263 Rust, 2421 Vitest, Clippy `-D warnings`, tsc, build; `npm audit` 0 vulnerabilidades; `cargo audit` 7 avisos permitidos preexistentes); validación real **INC-05.D 8/8** del propietario el 2026-12-23 (Deskrawl, AppID 4623570; D.1.1–D.1.3, D.2.1–D.2.4, D.3.1). **Cierre documental `36e3807`** (`docs: cerrar oficialmente INC-05 y consolidar traspaso`), publicado y con CI verde confirmada por el propietario; no queda ninguna formalización documental pendiente. No se reabre. |
| **INC-07** | Atribución de grabaciones sin identidad acreditada. **CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación **`95f9ff9`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**): **intervención cerrada oficialmente antes de PUB-STEAM.3**; **no se reabre**. Historia conservada: el intento D0 fue rechazado y retirado; un arreglo localizado posterior en `sessions.rs` y `sessions_service.rs` pasó las pruebas automáticas pero **falló en la validación real** y fue **revertido por el propietario** (`git restore`, sin commit), no se conserva. La rectificación estructural **R1.4 → R2.C.3** está **integrada, auditada y validada en entorno real** (V01–V03, 117 registros, seis grabaciones de seis, cero errores de persistencia; defecto original no reproducido; véase 1.5). No se autorizan atribuciones retrospectivas ni inferencias débiles de identidad. |
| **INC-09** | Recogida automática, **prioridad baja**. **CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow Verificación #58). Una sola pulsación de `Shift+F2` con ambos juegos abiertos produjo **dos CSV independientes** con nacimientos separados ~**177 ms**; **no hay evidencia de que Thoriapp duplicara un solo CSV**; sin duplicación, pérdida ni atribución incorrecta acreditadas. **El mecanismo interno no está demostrado** (MangoHud no investigado). **Criterio funcional aprobado:** un juego bajo condiciones controladas; la ejecución/grabación simultánea de varios juegos no es representativa ni requisito funcional de la primera versión pública. Se conservan integridad de datos y atribución correcta; sin gestión avanzada de grabaciones simultáneas, sin descarte automático y sin restricciones artificiales. |

**INC-08 no figura en esta lista**: está **CERRADA oficialmente el 2026-12-16** (commit de
consolidación `c19285c`, CI remoto verde; véase 1.1). Su cierre documental ya está
**publicado en `5dafdd1`**.

**INC-01 no figura en esta lista**: está **CERRADA oficialmente**, con consolidación
**`2fbe44a`** (CI remoto verde confirmado por el propietario) y cierre documental
definitivo **`6ce15ea`** (véase 1.1).

**INC-02 no figura en esta lista**: está **CERRADA oficialmente**; **RESUELTA técnica y
funcionalmente** y consolidada en **`fd97dd8`** (CI remoto verde confirmado por el
propietario), con **cierre documental publicado en `c721217`** (véase 1.1). **No está
pendiente de corrección de código ni de documentación.** **No reabrir.**

**INC-03 sigue abierta con alcance residual aplazado** (no cerrada): el tratamiento del riesgo
compartido del observador en PUB-STEAM.2.B **no cierra INC-03**. Se conservan las evidencias de
diagnóstico, los defectos concretos no corregidos, la contaminación de proceso acreditada
históricamente, las limitaciones de la atribución heurística, los diseños estudiados y no
implementados **INC-03.C.1–C.5** y la ausencia de esquema v2 de sesiones. Al reincorporar
lanzadores externos habrá que reevaluar catálogo, observador e identidad.

### 1.2.1 INC-04 — CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original

**Estado vigente: CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original
en la implementación vigente.** ChatGPT aprobó técnicamente el cierre y el propietario lo
formalizó con la publicación del commit de evaluación **`5b8565e`**
(`docs: consolidar evaluación de INC-04 por no reproducción`), con **CI remota verde
confirmada por el propietario**. **Sin modificación del código de producción**; **sin causa
raíz original demostrada**; **sin atribuir la desaparición del defecto a ningún commit
concreto**; **auditoría documental INC-04.E.2 aprobada**. **No se inventa** el hash de la
futura formalización documental. **No se ha desarrollado ni aplicado un parche**; **no se han
ejecutado nuevas suites de pruebas de producción** durante la intervención documental.
**No se reabre.**

- **INC-04.A.1 — recopilación:** paquete `/tmp/INC-04.A.1-recopilacion.zip` (SHA-256
  `e7cca9f00c28f2f79dcc1c9743b0b9bb9e4e8cf3a9ef69966b86be2f66790c13`), **281 archivos** del
  repositorio recopilados y **288 hashes internos** verificados.
- **INC-04.A.2 — auditoría estática independiente de ChatGPT:** el selector
  `juegos_historicos_de` excluye los juegos clasificados como instalados; la selección
  histórica y la identidad corresponden a Rust; el frontend presenta la selección recibida;
  **no se ha acreditado un defecto** en el coordinador de biblioteca ni en la navegación; la
  semántica vigente de cobertura parcial permite clasificar como no encontrados juegos cuya
  ausencia física no está acreditada; **esa limitación no se ha demostrado como causa** del
  defecto original de INC-04.
- **INC-04.A.3 — validación real habitual del propietario: 6/6** (arranque y biblioteca
  instalada; juegos instalados con grabaciones; acceso a biblioteca histórica; exclusión
  correcta de juegos instalados; comprobación de avisos de cobertura; reescaneo y nueva
  consulta histórica).
- **INC-04.A.4 — validación real de transición del propietario con Deskrawl (AppID 4623570):
  8/8** (estado inicial instalado y exclusión del histórico; desinstalación mediante Steam;
  reescaneo; aparición en la biblioteca histórica; conservación y acceso a la grabación;
  reinstalación mediante Steam; reescaneo; regreso a instalados, exclusión del histórico y
  conservación de la grabación). ChatGPT inspeccionó **tres capturas del propietario**
  (biblioteca histórica; historial de Deskrawl; detalle de la grabación en solo lectura).
  Grabación conservada: fecha **23/12/2026, 14:08:21**, media **40,9 FPS**, AppID **4623570**.

**Balance:** **14/14** comprobaciones reales superadas según confirmación del propietario
(6/6 + 8/8). **INC-04 CERRADA OFICIALMENTE el 2026-12-23 por no reproducción** del defecto
original en la implementación vigente. **No se atribuye** la desaparición del defecto a ningún
commit ni corrección concreta. **Sin modificación del código de producción** y **sin causa raíz
original demostrada**.

**Observaciones registradas para evaluar en INC-05 (sin afirmar causa común):** ausencia de
portada histórica y nombre `deskrawl` en minúsculas; la pertenencia «no consta» observada en
el detalle histórico **no demuestra por sí sola un defecto de atribución**.

**Limitaciones que se conservan:** la cobertura parcial **no acredita** ausencia física ni
desinstalación; «juegos no detectados» **no equivale necesariamente** a juegos desinstalados;
no se certifica el comportamiento ante todos los fallos de escaneo; se conserva la
**semántica vigente sin modificaciones**; no se demuestra una **causa raíz** del defecto
original de INC-04; **la pertenencia «no consta» no demuestra por sí sola un defecto de
atribución**. **No se reabre INC-07 ni PUB-STEAM. No se certifica la preparación
pública.** Las capturas de INC-04.A.4 fueron inspeccionadas por ChatGPT y **no se disponen
de ellas en este contenedor**; no se inventan archivos de evidencias.

**INC-05 está oficialmente cerrada el 2026-12-23** (commit de producción `c1f11a7` y cierre
documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario; no queda
ninguna formalización documental pendiente; no se reabre).
**INC-03 permanece abierta con todo su alcance residual aplazado. INC-09 está CERRADA
OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit de
consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde
confirmada por el propietario; no se reabre). **6.5.E.1 está CERRADA OFICIALMENTE el 2026-12-23**
(mismo commit `478ab5c`, publicado y con CI verde confirmada por el propietario; auditoría
documental R1 aprobada).

**6.5.E.2 descartada por innecesariedad técnica, sin implementación**.

### 1.3 Orden inmediato

**Orden vigente:** acreditar la consolidación documental de 8.E.2.C y continuar con 8.E.2.D conforme a la cabecera. No reabrir fases cerradas sin evidencia de defecto. La secuencia siguiente se conserva como registro histórico anterior a fase 8.

1. **Evaluación de prioridades pendientes y autorización del propietario antes de iniciar otra intervención.** **INC-07 está CERRADA
   OFICIALMENTE el 2026-12-23** (commit de consolidación `95f9ff9`, publicado en `main`,
   sincronizado con `origin/main`, **CI verde confirmada por el propietario**): es la **intervención cerrada oficialmente antes de PUB-STEAM.3** y **no se reabre**. Véase 1.5 y 1.4.3.
2. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase 1.4.3. **No se certifica la preparación pública.**
3. **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)). **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`). **INC-03 permanece abierta con todo su alcance residual aplazado** (no bloquea
   el avance dentro del alcance público exclusivo de Steam; no se declara resuelta). **INC-09 no
   está pendiente: CERRADA OFICIALMENTE el 2026-12-23** por ausencia de defecto acreditado en
   Thoriapp (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y
   con CI verde confirmada por el propietario). **INC-07 no está pendiente: cerrada oficialmente.**
   **INC-04 no está pendiente: oficialmente cerrada el 2026-12-23 por no reproducción.** **INC-05
   no está pendiente: oficialmente cerrada el 2026-12-23** (commit de producción `c1f11a7` y
   cierre documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario; no
   queda ninguna formalización documental pendiente). **6.5.E.1 está CERRADA OFICIALMENTE el
   2026-12-23** (commit de consolidación documental y acreditación del cierre `478ab5c`,
   publicado y con CI verde confirmada por el propietario; auditoría documental R1 aprobada).
4. 6.5.G cerrada oficialmente (`1d88c16`, CI verde confirmada por el propietario). Fase 7 reservada; fase 8 autorizada. Consolidar 8.0 y continuar con 8.A, auditoría de fuentes, sin implementar antes del diseño y autorización correspondientes.
5. **Cierre documental de INC-08** — **completado y publicado**: `5dafdd1`. No reabrir.
6. **Cierre documental de INC-06** — **completado y publicado**: `e9bb5ac`, con CI remoto verde
   confirmado por el propietario. No reabrir.
7. **Cierre documental de INC-01** — **completado y publicado**: `6ce15ea`. No reabrir.
8. **Cierre documental de INC-02** — **completado y publicado**: `c721217`. No reabrir.
9. **Consolidación documental de PUB-STEAM.2.B** — **realizada en este cambio**; su commit
   documental aún no existe y su hash no se inventa. No confundir con la consolidación
   técnica `c52f8d6`.

**Observación de procedimiento (C4-A01, no corregida):** el script de validación de INC-06.C.3
captura los códigos de salida originales pero **no interrumpe automáticamente la secuencia ante
un fallo inesperado**. No se modificó el script ni se repitió la validación. **C4-A02** (CODE_MAP
describía INC-06.B.1 como «solo backend») quedó corregida en C.5.

**6.5.E.0 está cerrada.** Las cinco intervenciones del alcance aprobado lo están; **el CI
remoto verde sobre `6a83ea7` acredita el commit de consolidación** y **`bb7883b` es su cierre
documental definitivo, ya publicado y con CI verde acreditado por el propietario**. Ese CI **no
acredita por sí solo** la **validación real** del propietario ni la **detección real** de
juegos. **F19.1 y F19.6 siguen aplazadas y sus defectos no están corregidos.**

El **cierre oficial de E.0** se autorizó el **2026-12-13** y **ya está publicado** (`bb7883b`).

**INC-06 está CERRADA oficialmente el 2026-12-15**: el commit de consolidación **`20e86e5`**
(`feat: implementar biblioteca histórica y consolidar reescaneo integral INC-06`) reunió
**código, pruebas y documentación** de 6.5.E.1 e INC-06 (21 archivos), fue publicado por el
propietario y tiene **CI remoto verde confirmado por el propietario**. Evidencias definitivas:
Rust **2140 superadas, 33 ignoradas** (2 hilos, 4 hilos y predeterminado); frontend **99
archivos, 2283 pruebas**; **Clippy correcto**; DEP-01 a DEP-04 abiertas. Su **cierre
`e9bb5ac`**, exclusivamente documental, también está **publicado y con CI remoto verde
confirmado por el propietario**. **Nada de INC-06 queda pendiente de commit ni de push.**

### 1.4 PUB-STEAM — soporte público exclusivo de Steam (decisión de producto)

**Decisión (2026-12-20).** La primera publicación pública de Thoriapp **soporta exclusivamente
Steam**. **Heroic, Lutris y Heronite quedan temporalmente deshabilitados**, conservando
implementaciones, pruebas, documentación técnica y datos históricos. **No se eliminan
integraciones ni se migran formatos persistidos.** Su reincorporación será **individual**,
después de resolver sus incidencias y completar validación técnica y real. La **política
central reside en Rust** (`launchers.rs::LANZADORES_SOPORTADOS`); **no existe opción de usuario**
para reactivar lanzadores deshabilitados.

| Intervención | Contenido |
|---|---|
| **PUB-STEAM.1 y 1.B** | Auditoría y diseño |
| **PUB-STEAM.2.A** | Política de soporte y fronteras de escaneo |
| **PUB-STEAM.2.A.1** | Correcciones de auditoría: catálogo, inventario activo y propagación de política |
| **PUB-STEAM.2.A.2** | Garantía de cobertura de fuentes deshabilitadas |
| **PUB-STEAM.2.A.3** | Auditoría externa consolidada favorable |
| **PUB-STEAM.2.A.4** | Consolidación documental |
| **PUB-STEAM.2.A.5** | **Cierre oficial documental** de PUB-STEAM.2.A (`e991d8f`) |
| **PUB-STEAM.2.B (S.1.R1)** | Observador de sesiones: **frontera de soporte Steam** en `sessions_service.rs`. `c52f8d6` |

**Estado: PUB-STEAM.2.A OFICIALMENTE CERRADO en su alcance técnico** el 2026-12-20:
commit de consolidación **`ac1ed7e9d35edab1d9471144e5ed37a93ec2d58e`**
(`feat: consolidar PUB-STEAM.2.A y limitar el soporte inicial a Steam`), realizado y
publicado por el propietario, con **CI remoto verde confirmado por el propietario**. 17
archivos consolidados (8 de código/pruebas + 9 documentos).

**Resultados de validación local (2.A):** Rust **2183 superadas, 0 fallidas, 33 ignoradas** (2 hilos,
4 hilos y paralelismo predeterminado); frontend **2392 pruebas en 100 archivos**; total **4575
pruebas**; Clippy, TypeScript, build y auditorías con **RC=0** según las evidencias
disponibles; `npm ci` con caché global **RC=243** y con caché alternativa **RC=0**; **DEP-01
reproducida** (seis vulnerabilidades en `npm ci` frente a cero en `npm audit --omit=dev`);
**DEP-02 a DEP-04 abiertas**. **Limitación:** no se conservó hash contemporáneo del estado frontend
posterior a 2.A.1; la vigencia de la evidencia frontend de 2.A.1 se apoya en la cronología de
los logs y en que 2.A.2 solo tocó `benchmarks.rs` y `docs/CODE_MAP.md`.

**Alcance consolidado:** política centralizada de soporte en Rust
(`launchers.rs::LANZADORES_SOPORTADOS` = `&["steam"]`); **Steam como único lanzador con soporte
activo previsto para la primera versión pública**; implementaciones y pruebas de Lutris,
Heroic y Heronite **conservadas**; datos históricos externos **conservados**; **sin cambios de
esquema ni migraciones** (ningún formato persistido cambia; `SESSIONS_SCHEMA_VERSION` no
cambia).

**INC-03 (abierta; alcance residual aplazado, por la decisión Steam, hasta la futura reincorporación de lanzadores externos).** Evidencias de diagnóstico
consolidadas, sin repetir investigaciones: **Dungeons And Dynasties** (Heronite) → el observador
detectó una sesión, MangoHud produjo grabaciones identificadas como **`msedgewebview2`**, se
conservaron y **no se acreditó** que correspondieran al ejecutable principal del juego (no se
atribuyen automáticamente); **Eslabong aislado (D2)** → detección, grabación y asociación
verificadas; **Slay the Spire 2 → Eslabong (D3)** → contaminación acreditada, el árbol
persistido incorporó **cuatro instancias de Eslabong**, predicado inicial exacto y envoltorio
compartido **no acreditados**; **Lutris / Star Valor (D4)** → validación complementaria
positiva, **no** certificación general del lanzador. C.1–C.5 se conservan como **diseño
estudiado y no implementado**; **no se introduce esquema v2**. **Deshabilitar escáneres no
elimina por sí solo la contaminación de sesiones**; la frontera Steam de PUB-STEAM.2.B
**reduce la admisión de grupos externos**, pero **no cierra INC-03**: sigue **abierta con
alcance residual aplazado** (no cerrada; no bloquea el avance dentro del alcance público
exclusivo de Steam; no se declara resuelta). Se conservan las evidencias de diagnóstico, los defectos concretos no corregidos, la
contaminación de proceso acreditada históricamente, las limitaciones de la atribución
heurística, los diseños estudiados y no implementados **INC-03.C.1–C.5** y la ausencia de
esquema v2; al reincorporar lanzadores externos habrá que reevaluar catálogo, observador e
identidad.

### 1.4.1 PUB-STEAM.2.B — frontera Steam del observador (consolidación documental)

**Estado:** **CERRADA en su alcance técnico** el 2026-12-21. Commit de consolidación
**`c52f8d6f612d769f2bdc982acd4d7c509f2ab954`** (`feat: simplificar frontera Steam del observador
(PUB-STEAM.2.B)`), publicado en `main` por el propietario con **CI remoto verde confirmado por el
propietario**. **Consolidación documental publicada en `9b78c2b`**
(`docs: cerrar PUB-STEAM.2.B y preparar traspaso a 2.C`).

**Arquitectura inicial descartada.** El primer diseño de 2.B (contrato de **procedencia** A–F en
`sessions_service.rs`, `sessions.rs`, `proceso_linux.rs` y `benchmarks.rs`) se **descartó**: su
coste (≈941 líneas de producción y ≈3 930 de pruebas) no se justificaba y **producía una
regresión real de atribución Steam**. Las sesiones persistidas con `hijo_de_steam: null`
declaban de ser refrescables y la asociación quedaba **`no_comprobable`**; además exigía
`SteamClientLaunch=1`, ausente en lanzamientos reales (fixtures `PALWORLD_REAL_5_3`).

**Solución definitiva S.1.R1.** **Un solo archivo**: `src-tauri/src/sessions_service.rs`
(**+934/−4**: 248 líneas de producción y 686 de pruebas). Reutiliza la política central
`launchers::soportado`/`LANZADORES_SOPORTADOS` (`soportado_con`/`PoliticaDeSoporte` inyectable en
pruebas; producción usa solo la política central). Clasifica **heurísticamente** el lanzador
del grupo: envoltorios `lutris`/`heroic`/`umu`/`heronite` → lanzador externo; si no, AppID
positivo no contradictorio → `steam`; el resto, `externo`, admitido solo si sus padres tienen un
eslabón de Steam (`reaper`, `steamwebhelper`, `/steam/`, `steam-launch-wrapper`,
`steam-runtime-launcher`). **Un AppID positivo no es prueba autónoma de Steam**: queda anulado
si hay indicios externos, pero **puede determinar Steam cuando no los hay**. **No exige
`SteamClientLaunch`**. Aplica la
frontera de forma coherente en **creación** (`paso()`), **continuidad** y **refresco**
(`refrescar_cobertura_de`, `data_actualizada`). Una **exclusión de política no es ausencia**
(`grupos_no_admitidos`; sesión intacta, sin fecha/claves/árbol, `pasadas_sin_verlo` intacto).
Las ambigüedades **INC-02 se resuelven antes** de evaluar la política. Preserva atribución
previa legítima y el guardado independiente de benchmarks; **sin cambios** en `sessions.rs`,
`benchmarks.rs`, `proceso_linux.rs`, `evidencia_proceso.rs`, histórico ni esquema. No se
recupera la arquitectura A–F ni se amplía el clasificador.

**Validación técnica.** Rust **2198 superadas / 0 fallidas / 33 ignoradas** con **2, 4 y
paralelismo predeterminado**; `cargo clippy --locked --bins -- -D warnings` RC=0;
`cargo audit --file Cargo.lock` RC=0 (**7 advertencias conocidas**, p. ej. `serde_derive`
1.0.229 yanked); `git diff --check` limpio. **15 pruebas nuevas** en
`pruebas_frontera_de_soporte` (Steam nativo y Proton sin `SteamClientLaunch`; Heroic, Lutris y
Heronite aislados; Heroic con AppID positivo; grabación externa con AppID 0; coexistencia
Steam+Heronite; INC-02 ambiguo sin refresco ni duplicado; sesión histórica sin `hijo_de_steam`
por el servicio real de asociación; exclusión de política no es ausencia; grupo propio excluido
sin refresco; PoE2-like con AppID 0; política permisiva inyectada; observador apagado). Las
pruebas preexistentes de Starsector/Heroic se adaptaron **solo** inyectando la política
permisiva que ya asumían, sin tocar sus aserciones.

**Validación real acotada del propietario (no es certificación integral):** **PoE2 detectado**,
grabación **atribuida al historial** y **terminación correcta**; **Eslabong excluido**;
**coexistencia PoE2/Eslabong correcta**. **Heroic y Flatpak no se validaron realmente** en esta
intervención. La validación integral corresponde a PUB-STEAM.3: cerrada oficialmente el 2026-12-23 (véase 1.4.3).

**Clasificación heurística y limitaciones pendientes.** La clasificación de lanzador
(Steam vs Heroic/Lutris/Heronite) y la atribución por **AppID, ruta y nombre** siguen siendo
**heurísticas**, documentadas como limitación conocida. No se detecta una colisión de AppID
**entre grupos nuevos** sin sesión previa (comportamiento de HEAD). **INC-03** (riesgo
compartido del observador) sigue **abierta con alcance residual aplazado**, no cerrada; el diseño
INC-03.C.1–C.5 no se implementa y no hay esquema v2.

**Evidencias conservadas:** ZIP de preservación y auditorías en `/tmp`
(`PUB-STEAM-2.B.S.1-preservacion-previo.zip`, `PUB-STEAM-2.B.S.1-auditoria-…zip`,
`PUB-STEAM-2.B.S.1.R1-auditoria-…zip`) **no se eliminan**.

**Limitaciones pendientes (2.A, vigentes):** lectura parcial inicial del catálogo devuelve
`Fallo` y no usa el subconjunto leído; las fuentes habilitadas con cobertura parcial pueden
conservar limitaciones preexistentes en el inventario; **INC-04 oficialmente cerrada el 2026-12-23 por no
reproducción** (véase 1.2.1); `vacioConfirmado` ya
revisado en **PUB-STEAM.2.C** para el alcance soportado; sin protección suficiente del observador frente a procesos
externos (la frontera 2.B la reduce, no la cierra); queda la atribución nominal heurística de
grabaciones externas; la reincorporación futura exige validar **catálogo** y **observador**, no
solo la constante de soporte.

**Hoja de ruta:** **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase 1.4.3.
**6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**.
**6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`, publicado en `main`, sincronizado con `origin/main` y con CI verde confirmada por el propietario).
**6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario);
**INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit `478ab5c`); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)**.
**INC-03 abierta con todo su alcance residual aplazado**; **INC-05 oficialmente cerrada el 2026-12-23** (commit de producción
`c1f11a7` y cierre documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario; véase 1.2.1);
**INC-04 oficialmente cerrada el 2026-12-23 por no
reproducción** (commit de evaluación `5b8565e`, CI verde confirmada por el propietario; véase
1.2.1); INC-01/02/06/07/08 no se reabren.
**No se declara preparada la
primera versión pública.** **INC-03 abierta con alcance residual aplazado, no cerrada**; el diseño
INC-03.C.1–C.5 **no está implementado** y **no se ha introducido la versión 2 del esquema de
sesiones**. Se conservan todas las incidencias, deudas técnicas y limitaciones pendientes, y
las obligaciones de validación futura al reactivar otros lanzadores (catálogo y observador).

**Antecedentes de deudas UX añadidas para 6.5.F (criterios originales; UX-06 acreditada en F.5 con mínimo autorizado de 2000 ms y UX-07 cerrada en F.3):** **UX-06** (arranque visual: quitar el
destello/pantalla blanca inicial, imagen corporativa, diagnosticar primero la solución más
sencilla, sin retraso artificial) y **UX-07** (retirar el bloque «Tu entorno Linux / CachyOS»
conservando la detección interna, sin sustituirlo por otro bloque innecesario, sin alterar el
observador).

### 1.4.2 PUB-STEAM.2.C — adaptación de interfaz (consolidación documental)

**Estado:** **CERRADA oficialmente** (alcance técnico el 2026-12-21; cierre oficial con la CI
documental verde de `ed1354b`, confirmada por el propietario). Commit de consolidación
**`0138bc3e83bea72e7be69a05fb5a822cfe826127`** (`feat: adaptar la interfaz al soporte de Steam
(PUB-STEAM.2.C)`), publicado en `main` por el propietario con **CI técnica remota verde confirmada por
el propietario**. **Consolidación documental publicada en `ed1354b`**
(`docs: consolidar PUB-STEAM.2.C y preparar traspaso a PUB-STEAM.3`), con **CI documental verde
confirmada por el propietario**. Es el **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3** (la **intervención cerrada oficialmente antes de PUB-STEAM.3** es **INC-07**, consolidada en `95f9ff9`, 2026-12-23).

**Alcance funcional acreditado.** **C.01 — simplificación de los filtros de plataformas de la
biblioteca instalada:** los filtros de plataforma se derivan de las **fuentes soportadas**
según la cobertura IPC existente (`DerivadoDeBiblioteca.fuentesSoportadas`, en el orden de
`FUENTES_INSTALADAS`; vacío mientras no hay respuesta válida o si todas están deshabilitadas),
**sin duplicar la política de Rust en TypeScript**; la sección de plataformas se oculta cuando
existe **una sola** fuente compatible o **ninguna** confirmada; la **selección efectiva** del
filtro se resuelve en `App` **antes** de filtrar los juegos, con **fallback a `all`** cuando la
selección deja de ser válida o no corresponde mostrar filtros; `LibraryView` solo presenta la
selección recibida. **C.02 — corrección de `vacioConfirmado`:** se exige respuesta válida, al
menos una fuente soportada, todas las soportadas con cobertura completa o ausente, cero
visibles y ningún fallo (IPC, procesamiento ni preparación); las fuentes `deshabilitado` quedan
**fuera** de la comprobación (no impiden confirmar el vacío de las compatibles). Se conserva la
distinción entre fuentes **deshabilitadas, ausentes y fallidas**; se adapta el mensaje de
biblioteca instalada vacía; se conservan la biblioteca histórica y los datos anteriores. **Sin
cambios de Rust, contratos IPC, persistencia, dependencias ni migraciones.**

**Archivos de la implementación final (r1):** `src/App.tsx`, `src/App.test.tsx`,
`src/hooks/useLibrary.ts`, `src/hooks/useLibrary.test.ts`, `src/components/LibraryView.tsx`,
`src/components/LibraryView.test.tsx` (**+560/−55**).

**Evidencias acreditadas.** Auditoría independiente favorable de r1; pruebas focalizadas
**278/278**; **validación real del propietario en CachyOS: 8/8** (C.V01 biblioteca instalada,
C.V02 simplificación visual, C.V03 búsqueda, C.V04 ordenación, C.V05 reescaneo, C.V06
navegación, C.V07 biblioteca histórica, C.V08 datos anteriores), sin observaciones;
**validación técnica integral:** `npm ci --include=dev` RC=0, TypeScript RC=0, **Vitest 2411
aprobadas / 100 archivos / 0 fallidas**, build RC=0, `npm audit --omit=dev` RC=0 (0
vulnerabilidades), `npm audit` completo RC=0 (0 vulnerabilidades), Rust **2198 aprobadas / 33
ignoradas / 0 fallidas**, Clippy RC=0, `cargo audit` RC=0 (7 advertencias permitidas, sin
nuevas exclusiones), `git diff --check` RC=0; total **4609 pruebas aprobadas**. ZIP de
implementación r1 `/tmp/PUB-STEAM-2.C-adaptacion-interfaz-r1.zip` (SHA-256
`41b966d9bf699b1f5ddbd0df592a0a9aa1faf54cf6bbbfdf544c18a3a17152a1`); ZIP de validación
integral `/tmp/PUB-STEAM-2.C-validacion-integral-r1.zip` (SHA-256
`25aff5fd598267dc0e21bd7d64b26a8dbd86a5f677f036986c45f4775da7608b`). Auditoría independiente
de evidencias: **18/18** hashes coincidentes y **6/6** hashes de archivos fuente coincidentes
con r1.

**Limitaciones conservadas (no son defectos corregidos ni certificaciones inexistentes):** el
primer `npm ci` falló por permisos de la caché compartida y la validación se completó con una
caché temporal exclusiva del usuario `node` (la reparación permanente de la caché compartida
queda fuera del alcance); el log de `npm ci` mostró inicialmente 6 vulnerabilidades (2
moderadas y 4 críticas) mientras ambas auditorías explícitas posteriores devolvieron 0, sin
determinarse la causa ni modificarse dependencias; OpenGrep presentó cobertura incompleta (sin
hallazgo concreto acreditado y sin ser comprobación obligatoria del workflow); Biome sobre
`App.tsx` da 12 errores, 7 advertencias y 4 informativos, coincidentes en severidad, categoría
y mensaje con HEAD anterior (no se corrigieron diagnósticos preexistentes); el primer `cargo
test` fue interrumpido por el timeout de la herramienta y se repitió completo con RC=0; el
estado vacío se validó con pruebas automatizadas, no con una comprobación real específica; no
se exigió matriz de 2/4 hilos porque la intervención no modifica persistencia, concurrencia ni
código Rust.

**Siguiente actuación registrada entonces:** 8.A — auditoría de fuentes e inventario i18n tras consolidar 8.0 (ya cerrada); véase cabecera 8.D para continuidad.
**INC-07 está CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación **`95f9ff9`**,
publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**);
es la **intervención cerrada oficialmente antes de PUB-STEAM.3** (véase 1.5). **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **No se certifica la preparación pública.**
### 1.4.3 PUB-STEAM.3 — cierre oficial

**PUB-STEAM.3: CERRADA OFICIALMENTE el 2026-12-23; CI verde de `6bf19d8` confirmada por el propietario.** Base `b32ddcd`; VR-01–VR-04: 32/32, sin incidencias funcionales comunicadas. INC-07 no se reabre; **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario). 6.5.E.2 queda descartada sin implementación; no se certifica la preparación pública. Véase STATUS.md para la matriz VR y sus límites. MF-002 registrada sin implementación.

**Antecedentes históricos (ronda original):**

**Estado histórico sobre `ed1354b`:** ronda real en CachyOS completada con resultado parcial.
En ese momento quedaban pendientes la validación técnica integral y la CI de cierre;
no equivalía a cierre oficial ni a preparación pública.

| Bloque | Escenario | Resultado |
|---|---|---|
| **C.1** | Arranque y biblioteca | **6/6 OK.** Pantalla blanca inicial de ~5 s en modo desarrollo; es **UX-06**, ya conocida, **no se reabre.** |
| **C.2** | Hero Siege | **8/8 OK.** **No se certifica** ejecución nativa ni con Proton: la evidencia es contradictoria. |
| **C.3** | PoE 2 aislado | **Parcial.** Correctos: detección, sesión, grabación y terminación. **Fallan:** acreditación de AppID de la grabación, asociación verificada y acceso desde el historial del juego. |
| **C.4** | Steam simultáneo | **Parcial.** Hero Siege y PoE 2 mantienen **sesiones independientes**; Hero Siege se atribuye correctamente; **PoE 2 solo queda en Benchmarks.** |
| **C.5** | Exclusión de Heroic, Lutris y Heronite | **9/9 OK.** |
| **C.6** | Coexistencia de Steam con los tres lanzadores externos | **10/10 OK.** |
| **C.7** | Observador apagado | **7/7 OK.** Una grabación manual de Hero Siege aparece **pendiente** en su historial, **sin AppID acreditado** y excluida de comparaciones. Reactivación correcta. |
| **C.8** | Persistencia e historial | **8/8 OK.** |

**Balance:** **seis bloques superados y dos parciales**. **No se observó pérdida de grabaciones ni
atribuciones falsas** en los escenarios probados.

**Intervención posterior sobre INC-07 (revertida).** Un arreglo localizado en `sessions.rs` y
`sessions_service.rs` (seleccionar y completar el nombre observado mediante evidencia de
ejecución) **pasó las pruebas automáticas** pero **falló en la validación real**. El propietario
lo **revirtió** con `git restore`, **sin commit**; no se conserva ni se recupera. Evidencia
posterior del propietario: sesiones **`ses_20261222125436`** (AppID 2694490, `nombre_observado`
null, sin grabaciones vinculadas) y **`ses_20261222132911`** (AppID 2694490, `nombre_observado`
null, sin grabaciones vinculadas, pese a contener evidencia «ejecuta PathOfExileSteam»). **La
causa exacta no está demostrada** y no se presentan hipótesis como hechos. No se autorizan
atribuciones retrospectivas ni inferencias débiles.

**INC-09 (CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp; commit `478ab5c`, publicado y con CI verde confirmada por el propietario).** Una sola pulsación
de `Shift+F2` con ambos juegos abiertos produjo **dos CSV independientes** con nacimientos
separados ~**177 ms**. **No hay evidencia de que Thoriapp duplicara un solo CSV**; **el mecanismo
interno no está demostrado** (MangoHud no investigado). Sin duplicación, pérdida ni atribución
incorrecta acreditadas. Obligaciones de integridad de datos y atribución correcta conservadas.

**Última actuación evaluada:** **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)). **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`).
**INC-07 está CERRADA OFICIALMENTE el 2026-12-23** (commit `95f9ff9`, publicado en `main`,
sincronizado con `origin/main`, **CI verde confirmada por el propietario**; véase 1.5); es la
**intervención cerrada oficialmente antes de PUB-STEAM.3** y **no se reabre**. **PUB-STEAM.2.C permanece cerrado oficialmente.**
**No reabrir** bloques cerrados ni repetir comprobaciones ya superadas salvo impacto demostrado
de cambios posteriores. **No se certifica la preparación pública.**

### 1.5 INC-07.A.5.2.B — Rectificación estructural de identidad (R1.4 → R2.C.3) y cobertura

**Estado vigente (2026-12-23): CERRADA OFICIALMENTE.** Certificación de cierre oficial de
ChatGPT el **2026-12-23**. Commit de consolidación
**`95f9ff9ae71d7cb2de458282167bc20e5693cd4d`** (`fix: corregir la atribución de grabaciones y
consolidar INC-07`), publicado en `main` y **sincronizado con `origin/main`**, con **CI verde
confirmada por el propietario**. Es la **intervención cerrada oficialmente antes de PUB-STEAM.3**;
**PUB-STEAM.2.C permanece cerrado oficialmente**. La
rectificación estructural de identidad del observador de sesiones se completó en el patrón
**R1.4 → R2.A → R2.A.1 → R2.B → R2.C → R2.C.1 → R2.C.2 → R2.C.3**, con **integración exacta**
del último paquete preparado por ChatGPT y **auditoría técnica y validación real por ChatGPT**.
**INC-07 no se reabre. No se declara preparada la primera versión pública.**

#### Qué quedó integrado (R1.4 → R2.C.3)

- **R1.4 — cierre diagnóstico mediante `tauri::RunEvent::Exit`.** Corrige la causa raíz: el
  código tras `.run(...)` en `main()` nunca se ejecutaba (`tao::EventLoop::run` no retorna). Se
  sustituye por `.build(...).run(|_app_handle, evento| { if matches!(evento, tauri::RunEvent::Exit) {
  diagnostico_captura::cerrar_captura(); } })`. **Validación real del cierre superada.**
  **NO reabrir.**
- **R2.C.3 — conservación de la evidencia contextual del ejecutable.** Parche preparado por
  ChatGPT (`R2.C.3-chatgpt.zip`, 91031 B, SHA-256
  `a9836738f930f0e3347e0481c2fbc0c23de1dcd711c08f9560747828d83a63c1`), integrado **exactamente**
  por DeepSeek (`INC-07.A.5.2.B.R2.C.3-integracion.zip`, 501659 B, SHA-256
  `f0f5f84019973666b2ffd4a4c7ab3445600a6e94fc37aa48e52c9653a1ac0a0d`). Cuatro ficheros
  modificados (`evidencia_proceso.rs`, `proceso_linux.rs`, `regresion_inc07_a52b_r2a.rs`,
  `regresion_inc07_a52b_r2c1_arranque.rs`); `cmp` idéntico contra los fuentes suministrados.
  - **Exclusión de ejecutables del sistema** como representantes ilegítimos.
  - **Selección contextual conservadora bajo Wine** (preloader Wine, `comm` exacto y único,
    ruta Windows no de sistema, primer candidato ejecutado).
  - Evidencia contextual **transitoria** (`#[serde(skip)]`), sin rutas.
  - **Sin cambios en los contratos de persistencia ni IPC**; **sin modificación de las
    expectativas históricas**. Cero constructores literales externos de
    `EvidenciaDeArgumentos`; sin efecto en contratos de igualdad/serialización observados.

#### Validación integral (medida; sintética + estática)

Rust **2247 superadas, 0 fallidas, 36 ignoradas** con **2 hilos**, **4 hilos** y **paralelismo
predeterminado** (idéntico resultado). Las **tres pruebas ignoradas específicas de R1** superadas
**aisladamente** (`r11_guardado_real_sin_escritura_diagnostica_bajo_cerrojos`,
`r13_guardado_con_observador_activo`, `r13_refresco_activo_emite_escaneo_y_refresco`). **Clippy
estricto RC=0**; **cargo audit RC=0** (0 vulnerabilidades, 7 avisos preexistentes); **npm run
build RC=0**; **git diff --check RC=0**. **Almacenes persistidos intactos** durante la validación
automatizada. Incluye las cuatro pruebas nombradas de R2.C.3 y los controles históricos de Star
Valor, Deskrawl, Wine y Proton.

#### Validación real auditada por ChatGPT (2026-12-23; evidencia real, no ejecutada aquí)

Los JSONL de la validación real **no están disponibles en el contenedor**; los datos que siguen
proceden de la auditoría externa de ChatGPT y **no se han inspeccionado localmente**.

| Escenario | Registros JSON | Comprobaciones clave |
|---|---|---|
| **V01** PoE 2 aislado | 25 | Identidad `PathOfExileSteam`; AppID 2694490 acreditado; una grabación guardada y anotada; cierre diagnóstico correcto. SHA-256 `poe2-aislado.jsonl`: `3cd57d62ef843df13ae0f3e5693acadc4d322b1605a3434111dba927908ef726`. |
| **V02** Hero Siege aislado | 26 | AppID 269210 acreditado; una grabación guardada y anotada; cierre diagnóstico correcto. SHA-256 `hero-siege-aislado.jsonl`: `da521084e845cd9639c3809497aec04956be63b92cef4dbe150e224262a61624`. |
| **V03** Coexistencia | 66 | 46 eventos de escaneo; dos sesiones diferenciadas; PoE2 mantiene `PathOfExileSteam` en sus 40 observaciones; `lsass` clasificado como auxiliar; Hero Siege mantiene su identidad observada en 34 apariciones; cuatro grabaciones acreditadas y anotadas (dos por juego); las cuatro asociaciones inicialmente probables pasan a verificadas tras refresco; sin errores de persistencia; cierre correcto sin descartes ni pendientes; 11/11 comprobaciones visuales superadas. SHA-256 `coexistencia.jsonl`: `84ed4eb8f7fe62905a2cae259eecbd1c21ba4bb3e6d6038a6d2e2a22d172217b`. |

**Agregado:** tres escenarios reales superados; **117 registros JSON válidos**; **seis
grabaciones acreditadas de seis**; **cero errores de persistencia**; **defecto original de
atribución no reproducido**.

#### Límites y decisiones vigentes

- **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación `95f9ff9`, publicado en
  `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**); **no se
  reabre**. Es la **intervención cerrada oficialmente antes de PUB-STEAM.3**.
- **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **PUB-STEAM.2.C permanece cerrado oficialmente.**
- **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp**
  (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI
  verde confirmada por el propietario; prioridad baja; no se reabre). El propietario observa que **`Shift+F2` activa MangoHud en ambos juegos cuando
  coexisten**; las ventanas temporales coincidentes de las grabaciones **corroboran el
  comportamiento observado**, pero **no constituyen una auditoría interna de MangoHud** (no
  investigado). **Criterio funcional aprobado:** un juego bajo condiciones controladas; la
  ejecución/grabación simultánea de varios juegos no es representativa ni requisito funcional.
  Se conservan integridad de datos y atribución correcta. **No se amplía el alcance** para
  gestionar grabaciones simultáneas.
- **No se afirma** que la ruta original del `lsass` histórico esté demostrada. **No se realiza**
  atribución retrospectiva ni migración de grabaciones antiguas.
- **No se declara preparada la primera versión pública.**
- Las fiestas sintéticas de PoE 2 / `lsass` **no** son la topología real del equipo; un fixture en
  verde no demuestra detección real.

#### Trazabilidad histórica (estados anteriores, superados)

Lo que sigue **describe estados ya superados** y se conserva solo como historia; **no es el
estado vigente**.

- **R2.A** sustituyó la cobertura por fixtures que recorren la transformación real de argumentos.
  **R2.A.1** reescribió `regresion_inc07_a52b_r2a.rs` con topología sintética (`reaper` 2999,
  `lsass.exe` 3002, `PathOfExileSteam.exe` 3001): **5 superadas / 5 fallidas** (rc=101), las cinco
  por la misma causa (el representante elegido era el auxiliar `lsass`). Entregas:
  `INC-07.A.5.2.B.R2.A.1-cobertura.zip` (SHA-256 `710053e3…`) y su corrección documental
  `R2.A.1-cobertura-R2.zip` (SHA-256 `dde3e01e…`).
- **Hecho confirmado por R2.A/R2.A.1 (solo diagnóstico):** `de_argumentos` conservaba `install_dir`
  y nombres de fichero y descartaba la ruta completa, de modo que la comprobación estructural no
  podía distinguir el auxiliar del juego y el empate se resolvía por orden. **No se añadió `lsass`
  a ninguna lista negra** (el mecanismo correcto es estructural, no de lista) y **no hay
  excepciones para PoE 2**.
- **Discrepancia histórica de hashes de `main.rs`** (causa no establecida): el manifiesto de R2.A
  registró un inicial `0874c04c…` que no corresponde a ningún fichero disponible; la versión de
  `HEAD` (`b7165eb`) era `10367b75…`. Queda **pendiente para el propietario**; no se inventa una
  explicación.
- **Arreglo localizado previo (revertido):** un arreglo en `sessions.rs` y `sessions_service.rs`
  pasó las pruebas automáticas pero **falló en la validación real**; el propietario lo **revirtió**
  (`git restore`, sin commit). **No se conserva ni se recupera.**
- **D0 (rechazado y retirado):** el primer intento de INC-07 no se recupera.

**Nota de procedimiento.** Esta intervención es **exclusivamente documental** (formalización del
cierre oficial y traspaso a la evaluación formal de PUB-STEAM.3): no se modificó código Rust,
frontend, pruebas, fixtures, persistencia, dependencias, versiones ni CI. No se ejecutaron
formateadores. No se realizó staging, commit, push ni etiquetas. Estado Git al cerrar: `HEAD`
en `95f9ff9`, rama `main` sincronizada con `origin/main`, árbol de trabajo limpio, índice limpio
y sin stash.

## 2. Reglas de trabajo

**`src-tauri/1` (sin rastrear, 9.7 MiB, 2026-12-21).** Fichero regular UTF-8, **JSON Lines**
(216 líneas, 497 procesos por escaneo). Lo produce el diagnóstico opt-in del observador
(`diagnostico_procesos.rs`, variable `THORIAPP_DIAGNOSTICO_PROCESOS=<ruta>`) cuando se apunta
a `src-tauri/1` desde ese directorio; contiene notas `escaneo`, `paso`, `paso-ya-observando` y
`paso-sin-grupos` del equipo del propietario en esa fecha (procesos reales de su `/proc`, AppID
2694490 y sesión `PathOfExileSteam`). **No se trackea ni se elimina**; puede conservarse como
evidencia temporal fuera de Git o retirarse por decisión del propietario.

Rigen los `AGENTS.md` que PI ya carga:

| Fichero | Qué fija |
|---|---|
| `/home/node/.pi/agent/AGENTS.md` | Reglas generales: shell, diagnósticos, temporales, Git, límites. |
| `/workspace/AGENTS.md` | Entorno del contenedor: usuario, rutas, `NODE_ENV`, límites de validación. |
| `/workspace/tauri-app/AGENTS.md` | Arquitectura, reglas funcionales, documentación, validaciones, metodología, simplicidad y publicación, auditoría externa. |

Lo esencial, sin repetirlo entero:

- **Rust es la fuente de verdad** de la lógica de negocio. React muestra y pide.
- **No dupliques reglas** entre frontend y backend.
- **Antes de una fase:** alcance, diseño, riesgos y criterios; **espera autorización**. Una
  propuesta registrada **no** es permiso para implementarla.
- **Al cerrar:** validación completa, limitaciones documentadas y estado actualizado.
- **No avances a la fase siguiente.** Para y espera.

## 3. Política de Git

- El **propietario** controla Git: hace commits y publica.
- **Rutas:** repositorio dentro de Docker `/workspace/tauri-app`; repositorio desde el anfitrión
  **CachyOS** `$HOME/Descargas/linux-gaming-optimizer/workspace/tauri-app` (el mismo volumen).
  Contenedor: `pi-coding-agent` (imagen operativa **`pi-agent:1.10.0`**, PI **1.10.0**; la sesión
  de PI se abre con `docker exec -it`).
- **Entorno operativo vigente (2026-12-16):** intervención de infraestructura independiente de
  Thoriapp, sin cambios en el código del proyecto. PI **1.10.0** sobre `pi-agent:1.10.0` en
  `pi-coding-agent`; usuario **node** (UID/GID 1000); Compose con `init: true` y
  `entrypoint: ["sleep", "infinity"]`; PI se ejecuta con `docker exec -it` y el alias
  `pi-thoriapp` **no cambió**. Herramientas, recuperación de sesiones, seis extensiones y siete
  skills comprobadas; **pi-lens** validado con `/lens-health`, `/lens-tdi` y
  `ast_grep_outline`; DeepSeek Flash High y Pro High validados por el propietario.
  Parada del contenedor definitivo: **0.117 s** frente a **10.120 s** de la arquitectura
  anterior; **ExitCode 143**, `OOMKilled` **false**.
  **Pendiente:** comprobar el **apagado completo del anfitrión**; **cerrar PI con `/quit` antes
  de apagar**; **no se ha certificado exhaustivamente el funcionamiento de todas las
  extensiones**. Detalle de infraestructura en los documentos del anfitrión
  `~/mi-proyecto-pi/ACTUALIZAR-PI.md` y `~/mi-proyecto-pi/ENVIRONMENT.md` (no se duplican aquí).
- Los **commits pueden hacerse desde Docker o desde el anfitrión**. El **push a GitHub se hace
  desde el anfitrión**, donde está configurada la autenticación:
  ```bash
  cd "$HOME/Descargas/linux-gaming-optimizer/workspace/tauri-app"
  git log -1 --oneline
  git status -sb
  git push origin main
  ```
- **No se hace push desde Docker ni se configuran credenciales de GitHub en el contenedor.**
- El agente (PI / DeepSeek) **consulta** (`status`, `log`, `diff`, `show`) y **prepara con
  `git add`** solo cuando se autorice; **nunca** ejecuta `commit`, `push`, etiquetas ni cambios
  de versión.
- Al cerrar un bloque: comunica **archivos preparados**, **mensaje de commit propuesto** y
  **comprobaciones ejecutadas**, y espera confirmación.

## 4. Simplicidad y publicación

- Objetivo: **primera versión pública estable, sencilla y útil**. Fecha objetivo del
  propietario: **2026-12-20** — **orientativa, no una garantía**.
- **Ampliaciones funcionales congeladas** hasta publicar.
- Los **escáneres son auxiliares**, no un gestor universal de bibliotecas.
- **Solución mínima segura, funcional y mantenible** para los casos habituales soportados.
- **No** añadir rutas hipotéticas, recuperación avanzada, abstracciones ni optimizaciones **sin
  necesidad demostrada**.
- **No** sacrificar seguridad, identidad, integridad de datos ni cobertura para cumplir plazos.
- **No reabrir fases cerradas** sin evidencia de defecto.

## 5. Arquitectura en una página

- **Backend (`src-tauri/src/`)** — dominio y persistencia; comandos Tauri expuestos a React.
- **Frontend (`src/`)** — `App.tsx` compone marco y vistas; `components/`, `hooks/`, `lib/`.
  `lib/api.ts` es el **único** puente con el backend (`invoke`).
- **Contratos persistidos** (directorio de datos): `profiles.json`, `benchmarks.json`,
  `saved_comparisons.json`, `sessions.json`. No se cambian sin decisión de producto y migración.
- **Sin canales laterales:** la UI no lee ficheros ni `/proc`; pide por IPC.

Navegación: `docs/CODE_MAP.md` (símbolos, IPC, tests) → `docs/ARCHITECTURE.md` (capas,
fuentes de verdad) → `docs/IPC_MAP.md` (IPC → `api.ts`).

## 6. Fuentes de verdad por dominio

**React nunca decide esto.**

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
| Grupos de comparación (cardinalidad) | `resolver_grupos_de_comparacion` (`benchmarks.rs`); el frontend **obedece** |
| Pertenencia de datos a un juego | `presentacionDeJuego` (Rust resuelve; el frontend obedezca) |
| Sesiones | `sessions.rs`, `sessions_service.rs` |
| **Lanzadores soportados (política de soporte)** | **`launchers.rs::LANZADORES_SOPORTADOS`** (`&["steam"]`); el frontend **no** duplica política |

Del frontend, y **solo** presentación: `presentacionEvaluacion.ts` (cómo se muestra una
evaluación) y `operacionDeSeleccion` en `useComparacionUnificada.ts` (qué operación pedir según
la cardinalidad 1+1 / 1+n).

## 7. Invariantes que **deben** conservarse

- **Comando de lanzamiento:** importación y restauración **no destructivas**; se preservan
  argumentos desconocidos, su orden, las comillas y los wrappers.
- **Steam:** **no se modifica automáticamente**. `localconfig.vdf` se lee, **nunca** se escribe.
- **Perfiles y benchmarks:** independientes. Los **snapshots históricos son inmutables**: no se
  reconstruyen con el estado actual.
- **Datos:** distinguir **declarado**, **inferido** y **observado**. Una inferencia no es un
  hecho verificado. **No inventar métricas ni convertir un dato ausente en cero.**
- **Más FPS no es siempre mejor.**
- **Observador de sesiones:** experimental, opcional, **activo por defecto desde 8.D solo si falta preferencia explícita**. Respeta las preferencias guardadas; ante error de lectura inicial permanece apagado y comunica el error. Apagado, el observador no sondea `/proc`. Los benchmarks manuales no dependen de él. Rust confirma el estado y comunica fallos de guardado sin afirmar persistencia ni revertir el estado efectivo en memoria. Se agrupa por **instancia**, no por nombre; la
  pista del frontend **no** es evidencia de identidad.
- **Pertenencia de datos a un juego:** la resuelve **Rust**; el frontend **cruza por
  identificador**, nunca por nombre. Sin ids inventados ni inserciones optimistas.
- **Evaluaciones:** las calcula y persiste Rust de forma **atómica** con la comparación. El
  frontend **no reinterpreta** ni recalcula.
- **Duplicados:** `save_comparison_evaluada` rechaza el mismo par; la UI no debe ofrecer guardar
  algo que consta guardado.
- **Incertidumbre de transporte ≠ error tipado.** Un fallo de IPC no permite afirmar que no se
  guardó; un `ErrorDeEvaluacion` sí.
- **Formato persistido:** cualquier cambio exige versión, migración y preservación de campos
  desconocidos.
- **Cobertura de escáneres:** `PermissionDenied` **nunca** se confunde con `NotFound`; un
  fichero truncado no acredita entradas incompletas.
- **Política de soporte (PUB-STEAM):** la decide **Rust**; `EstadoDeFuente::Deshabilitado` no
  es ausencia ni fallo, no permite afirmar ausencia y no degrada la cobertura de Steam; una
  fuente deshabilitada **nunca** permite `NoEncontrado` para sus juegos. No hay opción de
  usuario para reactivarla; no se borran datos históricos ni se migran formatos.

## 8. Decisiones de UX aprobadas (6.5.D.2)

- El gesto de guardar vive **dentro del resultado** de la comparación individual.
- Tras guardar, **se permanece en el resultado**: no hay salto automático de pestaña.
- Se muestra «Guardada en Comparaciones» y se impide repetir sin motivo.
- Contador de la pestaña y Dashboard se actualizan **sin recarga manual**.
- **Generales:** nada de botones «Ver» extra, ni modales adicionales, ni mensajes redundantes.
- Las **comparaciones de grupos no se guardan**.
- Durante un guardado pendiente se bloquea la navegación que lo invalidaría; se restaura al
  terminar. **No se añaden diálogos de confirmación nuevos.**
- **Criterio del propietario: menos es más.**

## 9. Limitaciones vigentes

- **Eslabong (Heronite) + Tattoo Tycoon (Heroic) simultáneos:** detección incompleta en ambos
  órdenes. **Incidencia independiente, aplazada y sin causa demostrada.** No se declara
  resuelta ni se reabre sin **captura nueva del diagnóstico**. **No confundirla con F19.1**
  (Heroic y Lutris simultáneos) ni darla por corregida al tocar cobertura.
- **Metodología estadística (C–F):** validación empírica **aplazada por decisión expresa**. No
  acredita validez con juegos reales; se resuelve **antes de la distribución pública** (fase 10).
- **Validación real:** las pruebas del contenedor **no** demuestran detección real en el equipo.
- **B3 — scroll de la ficha:** validada en 6.5.F.2 (VR-F2.4 8/8), sin defecto previo demostrado. Detalle en `STATUS.md` §6.5.F.2.
- **F27 — limitación aceptada (no reabrir):** una escritura confirmada que nunca se observa
  puede dejar **temporalmente bloqueado** el guardado del mismo par **en esa instancia del
  hook**. Aceptada por el auditor, no bloqueante. Detalle en `STATUS.md`.
- **`npm ci` falla** por el caché global `/home/node/.npm/_cacache`. Se resuelve con **caché
  alternativa bajo `/tmp`**; **nunca** con `sudo` ni cambiando permisos globales.
- **Agrupación de procesos (hallazgo de INC-02, pendiente de evaluación independiente):** se
  observaron procesos antiguos y auxiliares en los árboles de lanzamiento de **PlateUp! por
  Heroic** y de **Slay the Spire 2 por Heronite**; ambas sesiones terminaron correctamente. La
  posible agrupación excesiva **no está declarada corregida**; no se ha acreditado su causa,
  antigüedad ni relación causal con INC-02. Detalle en `STATUS.md` §INC-02.
- **Ambigüedad de continuidad (INC-02):** el tratamiento conservador de continuidades
  ambiguas **puede mantener sesiones sin resolución mientras persista la ambigüedad**. No se
  ha realizado una medición específica del coste de rendimiento de la corrección.
- **DEP-01 permanece abierta:** E.1 acreditó la discrepancia de alcance por `NODE_ENV=production`
  y `omit=dev`. F.4: `npm ci` informa seis, auditoría explícita de desarrollo ocho paquetes
  (cinco críticos, tres moderados), producción cero; mismos 16 GHSA y dos registros indirectos
  adicionales. Causa exacta de la variación de seis a ocho no acreditada. Detalle en §10 y
  `src-tauri/SEGURIDAD-DEPENDENCIAS.md`.
- **PUB-STEAM (soporte público solo Steam):** Heroic, Lutris y Heronite **deshabilitados**
  temporalmente (implementaciones, pruebas y datos históricos conservados). Con **2.B
  (S.1.R1)** el observador admite solo grupos de Steam: la frontera se aplica en creación,
  continuidad y refresco y una exclusión de política **no cuenta como ausencia**. Siguen
  abiertas: la **clasificación heurística** de lanzador y la atribución por AppID/ruta/nombre;
  la colisión de AppID **entre grupos nuevos** (sin sesión previa) no se detecta; **INC-03**
  **abierta con alcance residual aplazado y no cerrada**; sin protección suficiente frente a procesos externos;
  lectura parcial inicial del catálogo devuelve `Fallo` sin usar el subconjunto leído;
  cobertura parcial de fuentes habilitadas; **INC-04 oficialmente cerrada el 2026-12-23 por no
  reproducción** (véase 1.2.1); `vacioConfirmado` ya revisado
  en **PUB-STEAM.2.C** para el alcance soportado (el estado vacío se validó con pruebas
  automatizadas, no con una comprobación real específica); la reincorporación exige validar
  **catálogo** y **observador**.
  **Validación real acotada del propietario en 2.B** (PoE2, Eslabong excluido, coexistencia)
  **no es certificación integral**: **Heroic y Flatpak no se validaron realmente** en 2.B.
  **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase 1.4.3. **No se declara preparada la primera versión pública.**
  **INC-07: CERRADA OFICIALMENTE el 2026-12-23** (commit `95f9ff9`, publicado en
  `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**): es la
  **intervención cerrada oficialmente antes de PUB-STEAM.3** y **no se reabre**; antes del **D0 rechazado y retirado**, un arreglo
  localizado posterior **pasó las pruebas automáticas pero falló en la validación real** y fue
  **revertido** (`git restore`, sin commit); **su causa exacta no está demostrada**. **INC-09**:
  **CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit
  de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde
  confirmada por el propietario). Historia: una pulsación de `Shift+F2` con dos juegos abiertos
  produjo **dos CSV independientes** (~177 ms de separación en sus nacimientos) y **no hay
  evidencia de duplicación por Thoriapp**; el mecanismo interno **no está demostrado**
  (MangoHud no investigado). Criterio funcional aprobado: un juego bajo condiciones controladas.
  Detalle en 1.4, 1.4.1, 1.4.3 y `STATUS.md` §PUB-STEAM.3.
- **INC-07 CERRADA OFICIALMENTE el 2026-12-23 (no se reabre):** atribución de grabaciones sin
  identidad acreditada; ver §1.2 y §1.5. Commit de consolidación **`95f9ff9`**, publicado en
  `main`, sincronizado con `origin/main`, con **CI verde confirmada por el propietario**; es la
  **intervención cerrada oficialmente antes de PUB-STEAM.3**. La
  rectificación estructural **R1.4 → R2.C.3** está integrada, auditada y validada en entorno real
  (**V01–V03, 117 registros, seis grabaciones de seis, cero errores de persistencia; defecto
  original no reproducido**). **No se reabre.** El arreglo localizado
  anterior **revertido no se conserva**; las limitaciones históricas declaradas se conservan.
  **INC-09**: CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp
  (commit `478ab5c`, publicado y con CI verde confirmada por el propietario), con **prioridad
  baja**; no se reabre; `Shift+F2` activa MangoHud en ambos juegos cuando coexisten (observación del
  propietario, sin auditoría interna de MangoHud). **MF-001** (diagnóstico avanzado de las causas de stuttering) está integrada en MF-004 como referencia histórica, sin autorización de implementación.

## 10. Deuda vigente

### UX/UI para 6.5.F (**cerrada oficialmente (`55998f5`)**)

| Ref. | Contenido |
|---|---|
| **UX-01** | **Implementada y acreditada en F.1** (`af938c6`): cuadrícula adaptable, dimensiones uniformes y comportamiento conservado. VR-F1.1 8/8. |
| **UX-02** | **Acreditada en F.2** (`ce0e222`): retornos contextuales y navegación agrupada; cierre oficial de F.2 (`5bc2bf2`). |
| **UX-03** | **Acreditada en F.2** (`ce0e222`): navegación persistente en comparaciones largas; VR-F2.3 6/6; cierre oficial de F.2 (`5bc2bf2`). |
| **UX-04** | **Implementada y acreditada en F.1** (`af938c6`): «Eliminar todos los perfiles», confirmación y protecciones intactas. VR-F1.2 5/5. |
| **UX-05** | **Rediseño visual de Perfiles**: explorar una **cuadrícula adaptable** con carátulas similares a **Mi biblioteca**, con el **nombre del juego** y el **número de perfiles guardados** debajo de la carátula (singular y plural adecuados). Priorizar la **reutilización de componentes visuales existentes**; estudiar un **menú contextual** para las acciones de gestión y mantener el acceso a los perfiles individuales. Conservar las funciones actuales de gestión, exportación y eliminación. Los **perfiles sin asociación** van en un grupo diferenciado, **sin inventar identidades ni asociaciones**. **El diseño detallado debe auditarse y aprobarse antes de implementar**; no se autorizan cambios en persistencia, identidad, Rust ni IPC para esta propuesta. **Implementada en F.4 (`522b567`); cerrada oficialmente (`5ad8129`).** |
| **UX-06** | **Arranque visual**: eliminar el **destello o pantalla blanca inicial**; utilizar una **imagen corporativa de Thoriapp**; **diagnosticar primero la solución más sencilla**; criterio inicial sin retraso artificial sustituido por autorización del propietario de 2000 ms de presentación con fade-in de 350 ms. **Cerrada oficialmente en F.5 (`6541810`).** |
| **UX-07** | **Simplificación de barra lateral**: retirar el bloque visual **«Tu entorno Linux / CachyOS»**; **conservar internamente la detección del entorno**; **no** sustituirlo por otro bloque innecesario; **no alterar** el funcionamiento del observador. **Cerrada oficialmente en F.3 (`543a854`).** |
| **UX-08 (6.5.F)** | Comparaciones contextuales por juego: F.3 bis, cerrada oficialmente (`e6b169c`). |

### Dependencias (**antes de la distribución pública**)

| Ref. | Contenido |
|---|---|
| **DEP-01** | **ABIERTA.** E.1/E.3 acreditaron `NODE_ENV=production` y `omit=dev` como causa de la discrepancia de alcance (seis paquetes incluyendo desarrollo). F.4/F.4.A: ocho paquetes de desarrollo (cinco críticos, tres moderados), mismos 16 GHSA, dos registros indirectos adicionales; producción cero. Causa exacta de la variación 6→8 no acreditada. Procedimiento corregido en `f9ba39e`; dependencias sin corregir. |
| **DEP-02** | `glib` 0.18.5, `unsound`, `RUSTSEC-2024-0429`. **Abierta.** |
| **DEP-03** | `chrono` y `proc-macro-error`, sin mantenimiento. **Abierta.** |
| **DEP-04** | **ABIERTA.** Cinco versiones retiradas: `field-offset` 0.3.6, `pin-project-lite` 0.2.17, `serde`, `serde_core`, `serde_derive` 1.0.229. Motivos no acreditados. |

**Histórico de DEP-01 (diagnóstico de alcance en E.1/E.3; instantánea más reciente en F.4/F.4.A, arriba):** en la validación de D.3.10,
`02-npm-ci-cache-alt.log` informa de las **seis** vulnerabilidades y `07-npm-audit-completo.log`,
posterior, informa de **cero**, **sin cambios de lockfile**. **Reproducida en la validación
integral de E.0** sobre `e733803`: `npm ci --include=dev` notifica **seis** (2 moderadas, 1 alta,
3 críticas), mientras `npm audit --omit=dev` y `npm audit` completa informan de **cero**. **La
causa no está acreditada**: **no** son «falsos positivos» demostrados y las dependencias **no
están acreditadas como libres de riesgo**. **No declararla resuelta**. **No ejecutar
`npm audit fix`** sin analizarlo. **Reproducida de nuevo en INC-02.F** (2026-12-18): `npm ci`
(información de instalación) notifica **seis** (cuatro críticas y dos moderadas) mientras
`npm audit` y `npm audit --omit=dev` informan de **cero**; la distribución de severidades es
distinta de la anterior. Sin cambios de lockfile.

`cargo audit` en E.0: **exit 0** con **siete avisos conocidos** (DEP-02, DEP-03, DEP-04), **sin
nuevas incidencias**. **DEP-02/03/04 permanecen abiertas** y deben tratarse **antes de la
distribución pública** (fase 10).

### Escáneres — E.0 (F19.x)

| Punto | Naturaleza |
|---|---|
| **F19.1** | Heroic y Lutris: instalaciones simultáneas. **APLAZADA hasta después de la primera publicación.** Diagnóstico y evidencias hechos; **dos diseños rechazados por el auditor**; **defecto no corregido**. |
| **F19.2** | Amazon y Sideload: propagación de errores. **Cerrada en el alcance aprobado (`6e32479`)**; CI remoto verde. |
| **F19.3** | Steam: acceso frente a ausencia; VDF. **Cerrada en el alcance aprobado (`0c7752a`)**; CI remoto verde. |
| **F19.4** | Heronite: estados de ausencia/instalación. **Cerrada en el alcance aprobado (`fdf7170`)**; **validación real del propietario 11/11**; CI remoto verde. |
| **F19.5** | Advertencias de elementos sin utilizar. **Cerrada en el alcance aprobado (`e733803`)**; implementada, validada y auditada externamente sin correcciones; CI remoto verde. |
| **F19.6** | Posibles escaneos redundantes. **Doble escaneo externo demostrado estáticamente** en `refresh_library`, más **evidencia empírica del propietario** (5 escaneos al arrancar en desarrollo, 3.º y 4.º solapados; origen exacto de cada uno **sin acreditar**). **APLAZADA hasta después de publicar**; el defecto **no está corregido**. |
| **F19.7** | Contador de desinstalados de Heronite. **Cerrada en el alcance aprobado (`389bf32`)**; implementada, auditada sin correcciones y validada en el equipo (12/12). Contador eliminado de Rust a React, incluido el comando IPC. |

#### Decisiones de diseño **aprobadas** para F19.x (**no reinterpretar**)

- **F19.1 —** resolver la **coexistencia** de Heroic y Lutris **sin una identidad universal**
  de juego. **Ante ambigüedad, no asociar automáticamente datos históricos**: es preferible
  dejar el dato sin asignar que atribuirlo mal.

  **Estado: APLAZADA hasta después de la primera publicación.** Los escáneres **seleccionan la
  primera instalación encontrada**, priorizando la **nativa sobre la Flatpak**; con ambas
  versiones coexistiendo, **la segunda puede quedar sin consultar**. **No confundir con el uso
  simultáneo de lanzadores diferentes**, que funciona, ni con el soporte nativo o Flatpak por
  separado, que se mantiene **íntegro**. **No corregido**; deuda **no bloqueante** para E.0.

  **Decisiones de producto conservadas al retomarla:** priorizar la **detección de juegos
  diferentes**; **no** construir un gestor avanzado de copias del mismo juego; **no**
  identificar de forma universal; **no** fusionar juegos distintos por **nombre** ni por
  **identificador local**; **no** asociar automáticamente datos históricos **ambiguos**;
  **Rust como autoridad**; **resolver el diseño de identidad antes de implementar**.

  **Diseños rechazados por el auditor — no confundirlos con pérdidas de datos demostradas:**

  - *Primero:* espacios de identidad **incompatibles** con `ESPACIOS_DE_IDENTIDAD`, **riesgo
    de pérdida de asociaciones históricas**, consumidores de identidad **insuficientemente
    contemplados**.
  - *Segundo:* identificadores locales que pueden **cambiar de propietario** al instalar o
    desinstalar una segunda versión; **atribución incorrecta** de perfiles y benchmarks;
    descubrimiento por `exists()` que **no distingue ausencia de inaccesibilidad**;
    **deduplicación por nombre insuficiente**; protección de asociaciones históricas **no
    resuelta transversalmente**.

  **Evidencias:** `thoriapp-f19.1-diagnostico.zip`, **891340 bytes**, SHA-256
  `b324df8fd0f7b41df384977861cd521b140a2de64274531a064a2b701764b52f`, HEAD de referencia
  `389bf32`, **24 archivos**.

  **Excepciones que se mantienen:** `ResultadoDeEscaneo::combinar` y
  `ResultadoDeEscaneo::fuentes_consultadas` **conservan** su excepción `dead_code` mientras
  F19.1 siga aplazada. **No eliminar esos contratos ni introducir usos artificiales** para
  silenciar advertencias. `EstadoDeFuente::etiqueta` **ya no existe**: F19.5 eliminó ese método
  por carecer de cualquier consumidor, junto con su atributo `dead_code`.
- **F19.4 —** **Heronite nativo**, **sin rutas hipotéticas**. Solo instalación nativa: el
  **Flatpak de Heronite no es soporte acreditado ni requisito** de esta intervención.
  **Implementada:** ausencia, inaccesibilidad y cobertura completa/parcial se distinguen;
  los identificadores no utilizables para `GamesConfig` se rechazan. **Validación real del
  propietario: 11/11** (comunicada por él, no ejecutada por PI); **no amplía el soporte a
  Flatpak**. **No reabrir** estas decisiones al abordar F19.6/F19.7.
- **F19.6 —** **eliminar el doble escaneo demostrado**, **sin introducir una nueva caché**.
  **Evidencia empírica del propietario:** en el arranque en modo desarrollo, **sin
  interacción manual**, un registro de **840 líneas** mostró **cinco escaneos completos de
  lanzadores externos**, con el **tercero y el cuarto solapados**. Los cinco devolvieron
  **resultados consistentes** (**8 juegos de Lutris, 1 de Heroic y 12 de Heronite**). Se
  observó además una **elevada verbosidad** de los registros individuales. **No se ha
  acreditado el origen exacto de cada uno de los cinco escaneos**: **no se atribuyen todos a
  `refresh_library`**.
  **Aplazada hasta después de publicar** por decisión del propietario: beneficio de
  rendimiento **no cuantificado**, arquitectura del catálogo sensible, cobertura determinista
  **insuficientemente acreditada** en los diseños propuestos, y prioridad de estabilidad y
  publicación. **Al retomarla: identificar los disparadores, medir el coste real y distinguir
  el comportamiento en desarrollo y en producción.** Deuda **no bloqueante**; **no dar el
  defecto por corregido**.
- **F19.7 —** **eliminar el contador** **conservando los filtros de juegos**. **Implementada:** se eliminó el contador **de Rust a React, incluido el comando IPC**; **se conservan detección, clasificación, cobertura y filtros**. **No reabrir** esta decisión.
- **F19.1 —** antes de diseñar, **conserva** las decisiones ya aprobadas: **coexistencia de Heroic y Lutris**, **identidad multiinstalación** y **tratamiento conservador de las ambigüedades**.

No ampliar estas decisiones por iniciativa propia: cambiarlas es una decisión de producto.

#### Las dos excepciones `dead_code` de `cobertura.rs` (**temporales**)

**Eran tres; F19.5 retiró la primera** por no tener ningún consumidor.

| Símbolo | Atributo | Retirada |
|---|---|---|
| `ResultadoDeEscaneo::combinar` (`:127`)|`#[cfg_attr(not(test), allow(dead_code))]`|**F19.1**, con integración productiva. |
| `ResultadoDeEscaneo::fuentes_consultadas` (`:71`)|`#[cfg_attr(not(test), allow(dead_code))]`|**F19.1**, con integración productiva. |

Ambas **conservan atributos, contratos y pruebas**; sus pruebas pasan.

**`combinar` sigue sin conectar a producción**, y **eso no es deuda de F19.5**: la
**integración productiva pertenece a F19.1**, aplazada hasta después de la primera
publicación. **F19.5 se cierra por saneamiento**, no por conectar esos contratos. **No cerrar
F19.5 suprimiendo estas excepciones** si con ello se destruyen contratos necesarios, y **no
introducir usos artificiales**.

**Deuda restante de Clippy en pruebas:** **126 diagnósticos** en `--all-targets`
(**21 → 20 `dead_code`**). Es **deuda preexistente registrada**; `AGENTS.md` prohíbe
**ampliarla**, no exige saldarla. **No se modifican los requisitos de CI**: `--all-targets`
**no es un requisito obligatorio** y **sigue dando exit 101** por esta deuda. **El CI remoto
verde de E.0 no lo ejecutó como requisito**: acredita los comandos de `.github/workflows/verify.yml`,
**no `--all-targets`**.

**Compilación histórica (evidencia de E.0, posterior a F19.5).** Durante la auditoría original
de F19.5 **no se hizo compilación histórica**: su antigüedad se apoyaba en **evidencia
estática**. Durante la validación integral de E.0 (2026-12-13) sí se compiló **`c3b099d`**
(anterior a F19.5) en un worktree auxiliar, con
`cargo clippy --locked --all-targets -- -D warnings`:

| Referencia | Diagnósticos | `dead_code` |
|---|---:|---:|
| `c3b099d` | 127 | 21 |
| `e733803` | 126 | 20 |

Comparación por **fichero y mensaje completo conservando multiplicidades**: **un diagnóstico
eliminado** (`launchers.rs`, helper de pruebas `escribir_bajo`), **cero nuevos**. **El hecho
histórico de F19.5 no se reescribe**: la compilación es evidencia **posterior de E.0**.

### Otras deudas

- **`shaders.rs` conserva un lector VDF independiente** (y su propio `steam_roots()`),
  duplicando `steam.rs`. **No ampliar ahora el alcance**: unificarlo es una refactorización con
  pruebas propias.
- **Prueba de Heronite que modifica `HOME`:** la **deuda específica del candado duplicado
  de `HOME`** queda **resuelta** por la intervención auditada de F19.4: se sustituyó el candado
  privado por el mecanismo compartido de `test_entorno` y se restaura `HOME` **antes** de
  borrar el directorio temporal. **No** se afirma que se hayan eliminado todas las posibles
  carreras de entorno del proyecto.
- **Trazabilidad de dependencias nuevas:** F18-r9 lo detectó y no se automatizó.

No crear deuda nueva sin registrarla; no cerrar deuda sin evidencia.

## 11. Validación real y auditoría ZIP

- **Tres planos que no se sustituyen:** pruebas con fixtures (rápidas, no demuestran nada del
  equipo), diagnósticos estáticos (informan, no demuestran) y **validación real** (la única que
  prueba la detección con juegos reales). **Un fixture en verde no es «validado en el equipo».**
- **Auditoría externa:** **un ZIP por intervención** en `/tmp`, con los archivos completos
  pertinentes en sus rutas originales y un **manifiesto** (HEAD, rama, estado Git inicial y
  final, fecha, inventario, SHA-256), más diffs y registros pertinentes. **Verifica integridad,
  hashes y correspondencia con los archivos finales**, y **comunica ruta, tamaño y SHA-256**.
  **Sin credenciales, datos personales ni artefactos innecesarios.** **La recopilación no
  autoriza cambios ni cierre de fases.**
- **La recopilación exclusivamente mecánica de ZIP utiliza Flash High**, salvo necesidad
  justificada («High» de razonamiento). Empaquetar, listar y verificar hashes no requiere
  razonamiento profundo; reservarlo para el análisis reduce coste sin perder calidad.
- **Temporales y evidencias:** aplicar la sección «Temporales y evidencias» de AGENTS.md.
  Utilizar `/tmp`, evitar acumulaciones en `/workspace` y en la raíz del repositorio, y limpiar
  selectivamente los temporales propios tras la confirmación de recepción y verificación por el
  propietario.

## 12. Procedimiento de validación

Referencia: `.github/workflows/verify.yml`. Si cambias un comando allí, cámbialo en `AGENTS.md`.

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
- **Captura el `$?` del comando original**, no el de un `grep` o `tee` de la tubería.
- **Cambios sensibles de persistencia o concurrencia:** valida con **2 hilos, 4 hilos y
  paralelismo predeterminado**.
- `dist/` debe existir de verdad: `tauri-build` entra en pánico sin él. No se versiona.
- `lens_diagnostics` necesita **rutas absolutas**; `inconclusive` **no** es limpio.

## 13. Para empezar

1. Confirma `HEAD` y el árbol con `git log` / `git status`. **No asumas ningún hash
   histórico**: los hashes de consolidación citados en este documento pueden haber quedado
   atrás por commits documentales posteriores. Comprueba siempre el `HEAD` real.
2. Lee primero la cabecera vigente y la matriz GR de `STATUS.md`, `docs/planificacion-fases.md`, `docs/validacion-real.md` y `docs/MEJORAS_FUTURAS.md`; consulta las secciones históricas pertinentes según el alcance. 6.5.G cerrada mediante `1d88c16`, CI verde confirmada por el propietario. Verifica la consolidación de 8.E.2.C antes de iniciar 8.E.2.D. No implementes sin diagnóstico, diseño y autorización.
3. Usa `docs/CODE_MAP.md` antes de cualquier búsqueda amplia.
4. **6.5.E.0 está CERRADA** (2026-12-13, commit de consolidación `6a83ea7`, push del
   propietario y **CI remoto verde**; cierre documental definitivo `bb7883b`, ya publicado). **F19.2, F19.3, F19.4, F19.5 y F19.7 quedaron cerradas**
   en el alcance aprobado; **F19.4 (11/11) y F19.7 (12/12)** tienen además **validación real
   del propietario**. **No repitas la validación integral** de E.0 sin motivo.
5. **6.5.E: CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con CI verde confirmada por el propietario; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8) (véase 1.1): **6.5.E.1** (biblioteca histórica)
   implementada, auditada (r1, r2) y **CERRADA OFICIALMENTE el 2026-12-23** (commit de
   consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde
   confirmada por el propietario; auditoría documental R1 aprobada); **INC-09 CERRADA
   OFICIALMENTE el 2026-12-23** (mismo commit `478ab5c`);
   **INC-06** (reescaneo integral) **CERRADA oficialmente el 2026-12-15** (commit de
   consolidación `20e86e5`, push del propietario y CI remoto verde); **INC-08** (navegación
   desde la biblioteca histórica) **CERRADA oficialmente el 2026-12-16** (commit de
   consolidación `c19285c`, push del propietario y CI remoto verde; cierre documental
   `5dafdd1`); **INC-01 CERRADA oficialmente** (consolidada en **`2fbe44a`**, CI remoto verde
   confirmado por el propietario; validación real definitiva **G.11 9/9**; cierre documental
   definitivo **`6ce15ea`**); **INC-02 CERRADA oficialmente**: resuelta técnica y
   funcionalmente y consolidada en **`fd97dd8`** (CI remoto verde confirmado por el
   propietario; validación real **9/9**), con **cierre documental publicado en `c721217`**.
   **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase 1.4.3.
   **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit `95f9ff9`, publicado en
   `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**; véase 1.5):
   es la **intervención cerrada oficialmente antes de PUB-STEAM.3** y **no se reabre**. **PUB-STEAM.2.C permanece cerrado oficialmente.** **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**. **No implementes ni corrijas por iniciativa propia.**
6. **Deudas abiertas que no deben darse por corregidas:** **F19.1 y F19.6** (aplazadas por el
   propietario; **sus defectos siguen sin corregir**), **DEP-01 a DEP-04** (dependencias, con
   **DEP-01 con discrepancia de alcance explicada, variación 6→8 caracterizada sin causa exacta acreditada, vulnerabilidades pendientes**) y la incidencia **INC-03** (abierta con todo su alcance
   residual aplazado) (1.2) y la deuda de **Clippy en `--all-targets`**, que **sigue fuera de
   los requisitos de CI**. **INC-07 no figura: oficialmente cerrada el 2026-12-23** (no se
   reabre). **INC-04 no figura: oficialmente cerrada el 2026-12-23 por no reproducción** (no se
   reabre). **INC-09 no figura: CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, no se
   reabre). DEP-01–04 y la validación empírica estadística requieren tratamiento antes de la **distribución pública**; F19.1/F19.6 conservan el aplazamiento hasta después de la primera publicación, e INC-03 su alcance residual aplazado. Se añaden el
   **hallazgo de agrupación de procesos** (PlateUp!/Heroic y Slay the Spire 2/Heronite,
   pendiente de evaluación independiente) y el **coste no medido** del tratamiento de
   ambigüedad de INC-02 (§9).
7. **INC-06 está cerrada también documentalmente**: la consolidación del árbol (código, pruebas
   y documentación) está publicada en **`20e86e5`** y el cierre documental en **`e9bb5ac`**, ambos
   con CI remoto verde confirmado por el propietario. **No queda nada de INC-06 por commitear ni
   publicar.** **INC-08 está CERRADA** con el commit de consolidación **`c19285c`** (publicado,
   CI remoto verde) y su **cierre documental `5dafdd1` publicado**. **INC-01 está CERRADA**
   con el commit de consolidación **`2fbe44a`** (publicado, CI remoto verde) y el **cierre
   documental `6ce15ea` publicado**. **INC-02 está CERRADA oficialmente** y consolidada en
   **`fd97dd8`** (publicado, CI remoto verde), con **cierre documental publicado en
   `c721217`**. **PUB-STEAM.2.C** está **CERRADA en su alcance técnico** con consolidación
   **`0138bc3`** (publicado, CI técnica remota verde) y su consolidación documental **publicada
   en `ed1354b`**, con **CI documental verde confirmada por el propietario: PUB-STEAM.2.C
   OFICIALMENTE CERRADO** y **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3**.
   **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase 1.4.3.
   **INC-07 está CERRADA OFICIALMENTE el 2026-12-23**: consolidación **`95f9ff9`** (publicado
   en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**); es la
   **intervención cerrada oficialmente antes de PUB-STEAM.3**.
   **PUB-STEAM.2.B** está **CERRADA en su alcance
   técnico** con consolidación **`c52f8d6`** y consolidación documental **`9b78c2b`**, y fue el
   **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3** hasta el cierre de PUB-STEAM.2.C. No
   confundas `20e86e5` (consolidación de INC-06), `e9bb5ac` (cierre documental de INC-06),
   `5dafdd1` (cierre documental de INC-08), `bb7883b` (cierre documental de 6.5.E.0),
   `c19285c` (consolidación de INC-08), `2fbe44a` (consolidación de INC-01), `6ce15ea`
   (cierre documental de INC-01), `fd97dd8` (consolidación de INC-02), `c721217` (cierre
   documental de INC-02), `ac1ed7e` (consolidación de PUB-STEAM.2.A), `e991d8f` (cierre
   documental de PUB-STEAM.2.A), `c52f8d6` (consolidación de PUB-STEAM.2.B), `9b78c2b`
   (consolidación documental de PUB-STEAM.2.B), `0138bc3` (consolidación de PUB-STEAM.2.C),
   `ed1354b` (consolidación documental de PUB-STEAM.2.C) ni `95f9ff9` (consolidación de
   INC-07) entre sí.
8. **Entorno operativo actualizado el 2026-12-16** (véase §3): PI 1.10.0, imagen
   `pi-agent:1.10.0`, contenedor `pi-coding-agent`, `init: true` y
   `entrypoint: ["sleep", "infinity"]`, PI mediante `docker exec -it`. **Sigue pendiente** la
   comprobación del apagado completo del anfitrión y la certificación exhaustiva de todas las
   extensiones; **cierra PI con `/quit` antes de apagar**.

---

**Referencias:** `STATUS.md` (historial y estado detallado), `docs/ARCHITECTURE.md`,
`docs/CODE_MAP.md`, `docs/IPC_MAP.md`, `docs/planificacion-fases.md`,
`docs/sesiones-de-ejecucion.md`, `docs/validacion-real.md`, `docs/MEJORAS_FUTURAS.md`,
`AGENTS.md`.

## 14. Mejoras futuras (registro de propuestas)

**MF-003 — Diagnóstico y optimización inteligente del sistema:** registrada el 2026-12-24 en `docs/MEJORAS_FUTURAS.md`, sin fase asignada ni autorización de implementación. MF-001 integrada en MF-004. MF-002 parcialmente implementada en 8.D (`36fcd1b`); permanece aplazada la evaluación y comunicación de garantías de privacidad.

**`docs/MEJORAS_FUTURAS.md` es la fuente única de propuestas de evolución no comprometidas.**

- **Debe consultarse cuando el propietario pregunte por mejoras futuras**: es la referencia
  permanente de las propuestas existentes; no las dupliques en otros documentos ni las
  inferas de `STATUS.md`, `docs/planificacion-fases.md` o las incidencias.
- **Debe actualizarse cuando el propietario autorice registrar una nueva propuesta**, con su
  entrada (referencia `MF-00x`, título, área, estado, horizonte).
- Una propuesta registrada **no es una incidencia ni una tarea aprobada**, **no amplía
  automáticamente el alcance actual** y **requiere diagnóstico, evaluación y autorización
  expresa** antes de implementarse. Se mantiene entre versiones y conversaciones.
- Registrar o leer propuestas **no autoriza** a investigarlas, diseñarlas ni a abrir una
  intervención sobre ellas, y **no altera** prioridades, fases cerradas ni el estado de
  PUB-STEAM.3.
- El registro **no se prioriza en el roadmap**: su horizonte es informativo.
