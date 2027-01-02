# Estado del proyecto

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

### 6.5.G — Evaluación final residual (B.R.1–3, C y E) y consolidación (2026-12-29)

**Estado de cierre: 6.5.G oficialmente cerrada mediante `1d88c16`, CI verde confirmada por el propietario.** La evaluación no certifica preparación pública ni sustituye las fases reservadas de distribución y seguridad avanzada.

- Última implementación: `bdfb981`, CI verde confirmada por el propietario el 2026-12-29. Base precedente `73d8e2c01ef7a7ed5b20d852b97d65d6b9f55867`, último cierre documental de seguridad con CI verde confirmada por el propietario. El hash completo, el padre, las dos rutas de producción y el inventario íntegro de 318 archivos esperados de `bdfb981` se comprueban antes de integrar este parche documental; la auditoría de ChatGPT no sustituye la lectura del repositorio real.
- 6.5.G.A: diagnóstico/planificación completados; B: auditoría transversal en el alcance documentado y evaluación residual completadas; C: validación integral residual favorable por continuidad de evidencias; D: seguridad oficialmente cerrada (`73d8e2c`); F: VIS-01–04 oficialmente cerradas (`ffba186`); E: dictamen final favorable en alcance, con reservas. No se han recuperado los criterios originales completos de A, B, C y E: GR-01–GR-18 es una matriz residual reconstruida por ChatGPT, no una recuperación literal ni una auditoría exhaustiva de toda la aplicación. La matriz y las evidencias están en `STATUS.md`, cabecera de 6.5.G.
- B.R.3: retirada de la fuente de PulseAudio en CS2 (AppID 730), recomendación heurística opcional con descripción prudente; variable, valor, posición, resto del catálogo y allowlist conservados. No se retira la recomendación completa porque perfiles antiguos reconstruyen argumentos por posiciones de `enabled_params`. Nueva regresión Rust `url_fuentes_del_catalogo_son_admitidas`, sin cambio de código Rust productivo. Diff efectivo +21/−4, dos archivos. Vitest 8/8; Rust URL 10/10 (incluida la nueva prueba) y reglas 12/12; TypeScript y Clippy estricto RC=0. VR-B.R.3 6/6 en CachyOS (cinco controles del propietario y comprobación específica mediante captura de CS2, sin necesidad de instalarlo). No se acredita beneficio del ajuste durante una partida. CI verde de `bdfb981` confirmada por el propietario, sin logs/recuentos de CI nuevos.
- Reserva B.R.3: `logs/rcs.txt` conserva RC=101 y RC=0 de URL; el ejecutor explica el primer RC como invocación desde la raíz sin Cargo.toml, corregida al ejecutar en `src-tauri`. No se conserva el log del primer intento (sobrescrito); explicación no verificable independientemente. Resultado final 10/10 verificado en el log. El numstat autorizado inicialmente indicaba +22/−5; el real +21/−4 corresponde a una línea común y fuentes idénticas. No se requiere R1 ni reapertura SEG-02.
- C: se conservan 2510 pruebas frontend (105 archivos), 2290 Rust superadas/0 fallidas/36 ignoradas en cada uno de 2/4/default y 23 Bash dinámicas (4823 distintas) más un control estático, sobre la base F.4 `dbb844e`; 25 controles SEG-04 adicionales sin sumarlos. F.4: los 318 hashes inicial/post-instalación/final son idénticos; las tres matrices Rust tienen las mismas 2326 identidades y estados. Entre F.4 y `73d8e2c`, las listas de 318 hashes solo difieren en seis documentos. B.R.3 introduce las dos modificaciones arriba indicadas; no se repiten suites locales completas ni se recalculan recuentos sobre `bdfb981`. Se aprovecha la CI de producción confirmada por el propietario según su configuración vigente y la validación focalizada posterior.
- Evidencias reexaminadas: diez ZIP íntegros, 732 comprobaciones SHA-256 de entradas declaradas (no 732 pruebas ni archivos de repositorio distintos). A.1 manifiesta solo las 12 fuentes; las restantes huellas corresponden a sus respectivos manifiestos. Los 26 archivos vigentes de B.R.1 coinciden con el inventario de `73d8e2c`; los seis documentos de F.7.B coinciden byte a byte; los dos archivos post B.R.3 coinciden con el parche autorizado. 17 paquetes históricos priorizados no estaban en `/tmp` según B.R.1; no se inventan evidencias ni se presupone que su ausencia invalide los cierres acreditados anteriormente. Se conserva la trazabilidad documental de los cierres históricos.
- Auditorías de dependencias: F.4 npm producción RC=0, desarrollo RC=1 con ocho paquetes, mismos 16 GHSA de SEG-04; causa exacta de variación seis/ocho no acreditada. Cargo audit local RC=0 con ocho avisos, estricto RC=1; base RustSec local con no rastreados, sin actualización. No se afirman resultados nuevos de auditorías sobre `bdfb981` ni ausencia universal de exposición.
- Validaciones reales reutilizadas por alcance: 6.5.E.1 8/8 integrada, INC-07 6/6 grabaciones, PUB-STEAM.3 32/32, 6.5.F.C 47/47, 6.5.G.F 12/12, SEG-05 10/10, SEG-06 8/8 y F.5/F.5.B 13/13 (8 desarrollo + 5 complementarias producción), B.R.3 6/6. Son comprobaciones en diferentes bases y rondas, no un total agregado de casos independientes. La validación empírica estadística sigue pendiente conforme al aplazamiento expreso.

8.0.A: paquete `8.0.A-recopilacion-documental.zip`, 438631 bytes, SHA-256 `3aef721659ea47111d25395bc18450b6c8aa20a834e2d6ad3bbc0e300de17937`. 8.0.B: auditoría independiente favorable (21/21 huellas internas, 12/12 base, HANDOFF y MEJORAS_FUTURAS idénticos a fuentes del proyecto). Evidencia Git coherente, sin acceso directo al repositorio; imprecisiones menores del manifiesto sobre fecha relativa de autorización y tamaños, sin efecto en integridad. No se ejecutan nuevas suites ni validaciones reales.

#### Matriz residual GR-01–GR-18 (reconstruida, no criterios originales)

| ID | Criterio | Evidencias y límites | Dictamen |
|---|---|---|---|
| GR-01 | Integridad y trazabilidad Git | A.1, B.R.1, F.2/F.4, F.7.B y B.R.3: 318 rutas, 302 originales de F.2 verificados; seis documentos cambiados hasta 73d8e2c y dos fuentes esperadas en bdfb981. Comprobación íntegra en la integración. | Conforme documentalmente; base real condicionada |
| GR-02 | Planificación y criterios | A.1, B.1.A, B.2.A, B.R.1 y extractos históricos. No localizada matriz original A/B/C/E; se explicita la reconstrucción residual. | Evaluado con reserva documental |
| GR-03 | Autoridad Rust y contrato IPC | AGENTS, ARCHITECTURE, CODE_MAP, IPC_MAP; D.3/SEG-08, SJ-06, PUB-STEAM y controles de comandos/perfiles ya acreditados. Se conserva reconstrucción posicional antigua sin introducir lógica nueva. | Conforme en alcance |
| GR-04 | Persistencia e integridad histórica | 6.5.E.1: E1-01–12 y VR-E1 8/8; 6.5.F.C, SJ-09/11 y pruebas de persistencia e histórico. B.R.3 conserva posiciones/valor; VR-04 confirma acceso a perfiles, no un inventario empírico de todos los perfiles antiguos. | Conforme en alcance |
| GR-05 | Identidad y atribución | INC-07: V01–V03, 117 registros JSON válidos y 6/6 grabaciones acreditadas; INC-01/02 cerradas, PUB-STEAM.3 y SEG-09. No se infiere identidad donde falta evidencia. | Conforme con límites conocidos |
| GR-06 | Frontera exclusiva Steam | PUB-STEAM.3 32/32, SJ-08/09 y SEG-09; fuentes externas deshabilitadas, histórico preservado; no acredita aislamiento universal. | Conforme en alcance |
| GR-07 | Mínimo privilegio | B.1.A, SEG-01/03/05/07, SJ-02–04/07/12; pruebas sintéticas UID y validaciones reales no privilegiadas. No se ejecutó la aplicación como root. | Conforme en alcance |
| GR-08 | Seguridad conjunta | Catálogo SEG 9/9 evaluado, 8/8 defectos cerrados; SEG-03 sin defecto acreditado; SJ-01–16; CI verde de cierre 73d8e2c. Redirecciones externas y exposición universal no certificadas. | Conforme con reservas |
| GR-09 | Instalación y compilación | SEG-05; F.4: 23 controles Bash dinámicos + uno estático, npm ci con caché temporal, 318/318 integridad, TypeScript/build/Clippy RC=0; F.5.B 5/5 complementarias en producción según propietario. No se acredita reproducibilidad binaria. | Conforme con reservas |
| GR-10 | Dependencias y política CI | SEG-04 25/25, SJ-13/14; F.4 npm producción cero, dev ocho (5 críticos/3 moderados, mismos 16 GHSA), Rust cero vulnerabilidades notificadas/ocho avisos, estricto RC=1; reservas de base RustSec y variación npm 6→8. DEP-01–04 abiertas. | Conforme en procedimiento, no riesgo resuelto |
| GR-11 | Concurrencia y regresiones | F.4: mismas 2326 identidades Rust en 2/4/default, 2290 superadas y 36 ignoradas históricas; B.R.3 no cambia concurrencia ni persistencia. | Conforme en alcance |
| GR-12 | UX/UI y navegación | 6.5.F.C 47/47 acumuladas; 6.5.G.F 12/12, VIS-01–04 cerradas; VR-B.R.3 6/6. No se repiten validaciones acreditadas. | Conforme en alcance |
| GR-13 | Hardware y requisitos | SEG-06 y SJ-10/11; VR 8/8 de SEG-06, RAM conocida real y RAM desconocida mediante regresiones; no se simula fallo real. | Conforme en alcance |
| GR-14 | Coherencia de enlaces externos | SEG-02, B.R.3, URL 10/10, nueva regresión de fuentes del catálogo y VR-03/06; allowlist intacta, se conserva ajuste opcional, sin garantía de beneficio. Reserva RC=101. | Conforme con reserva |
| GR-15 | Cobertura funcional integral | F.4 4823 pruebas distintas y F.5/F.5.B 13/13 acumuladas; 6.5.F.C/PUB-STEAM.3/VIS vigentes por alcance y trazabilidad; B.R.3 focalizada y CI bdfb981 comunicada. No se certifica cobertura universal ni preparación pública. | Conforme en alcance, continuidad condicionada a base |
| GR-16 | Deudas y aplazamientos | HANDOFF §§9–10, MEJORAS_FUTURAS, documento central de dependencias. Se conservan DEP, INC-03, F19, validación empírica, reservas y mejoras sin autorización. | Conforme documentalmente |
| GR-17 | Consolidación documental | Parche de siete documentos, exclusivamente documental, comprobaciones pre/post y auditoría independiente posterior a integración. | Conforme; integración y auditoría previas al cierre `1d88c16` |
| GR-18 | Cierre oficial y CI final | Publicación de esta consolidación, CI verde confirmada por propietario y aprobación de cierre. | Conforme; `1d88c16`, CI y cierre confirmados por el propietario |

#### Evidencias examinadas (verificación de integridad, no nueva ejecución de pruebas)

| Paquete examinado | Huellas verificadas | SHA-256 exterior |
|---|---:|---|
| `6.5.G.A.1-evidencias.zip` | 12/12 | `2b80fa21a1af814d5c3b07d1ccec6cf3cc89207791721d1a1b21d1a7316fd515` |
| `6.5.G.B.1.A-fuentes-seguridad.zip` | 172/172 | `089ca4c375d492995632d20a3507f9c1c40cd1e43eb49316e3d6dc283ad715c9` |
| `6.5.G.B.2.A-evidencias.zip` | 39/39 | `33844e3f5ceb2719221cf6420aa9e83ba84dc7de6c1fc5ba56e6318ba1f0bfca` |
| `6.5.G.B.R.1-recopilacion-residual.zip` | 51/51 | `6e876af7e407d9191fab93cdd245e55bad49ce84e98dfe461d8b60ce674df2af` |
| `6.5.G.B.R.3-integracion-pulseaudio.zip` | 15/15 | `44ec80027d027bd68c7bc7cfa88970bb8953491ee77dd719c4207e1549faa8de` |
| `6.5.G.B.R.3-parche-pulseaudio.zip` | 6/6 | `9dd6e479bdb4f2cc451f09c24814a2ba75b9b6970b097fa8f9612d429472caed` |
| `6.5.G.D.4.F.2-recopilacion-seguridad.zip` | 338/338 | `d2c931645f100b3318d80c2e2c6f20446eea399f19959efd0c5e0b1d7cad9f69` |
| `6.5.G.D.4.F.4-validacion-conjunta-seguridad.zip` | 59/59 | `6cc5364b719c55d360bf2a19f0201951c4e2a46a5b45ff1210fd2f7c1746ed39` |
| `6.5.G.D.4.F.7-parche-documental.zip` | 10/10 | `aef503dc8d288f0c765345b99e8c57f2e40ec7c9dccca3f13c60409fbdf18cc5` |
| `6.5.G.D.4.F.7.B-integracion-documental.zip` | 30/30 | `709798a85608178b5ea6e02c5c0db2c0a15415b1669e577ef6bba0e6cd3a7f7b` |

#### Reservas y continuidad

DEP-01–04 abiertas y tratamiento antes de distribución pública (fase 10); validación empírica de la metodología estadística C–F aplazada expresamente hasta antes de distribuir (fase 10); INC-03 abierta con alcance residual aplazado; F19.1/F19.6 aplazadas por el propietario hasta después de la primera publicación, defectos no corregidos. MF-001 integrada en MF-004; En aquel cierre, MF-002–04 seguían como propuestas no autorizadas para investigación/implementación (MF-002 fue parcialmente autorizada e implementada después, en 8.D). Se conservan las demás limitaciones y deudas de HANDOFF §§9–10 (clasificación heurística y ambigüedad de identidad, agrupación externa pendiente, cobertura parcial, F27, deuda de formato, Clippy --all-targets y VDF, entre otras). En el cierre de 6.5.G se mantuvieron Steam como único lanzador público, mínimo privilegio y observador opcional apagado por defecto (esta última política fue sustituida en 8.D). No ampliar el catálogo de optimizaciones ni iniciar otra actuación automáticamente.

**Dictamen E:** favorable al cierre de 6.5.G en su alcance documentado; no se identifica necesidad de repetir suites o validaciones reales sin cambios pertinentes, ni de reabrir fases. Cierre oficial de 6.5.G y de su corrección residual acreditado mediante `1d88c16`, publicado y con CI verde confirmada por el propietario. No se certifica preparación pública.

### 6.5.G.D.4.F — Validación conjunta y consolidación de seguridad (2026-12-29)

- Base `dbb844eb124108cb3ac2e42ae93623dc19838e94`, CI verde confirmada por el propietario. SEG-04 oficialmente cerrada mediante `dbb844e`; SEG-01, 02, 04, 05, 06, 07, 08 y 09 oficialmente cerradas; SEG-03 sin defecto acreditado (instrucciones informativas, no ejecución privilegiada). Catálogo 9/9 evaluado y 8/8 intervenciones con defecto cerradas. D.4.F.6: conformidad conjunta técnica y funcional, SJ-01–SJ-16 conformes en el alcance evaluado, con reservas. D.4.F.7: consolidación exclusivamente documental; D.4.F y D.4 oficialmente cerradas mediante `73d8e2c`, con CI verde confirmada por el propietario.
- F.4/F.4.A, Docker sin privilegios: TypeScript, build y Clippy estricto RC=0; frontend 2510/2510 (105 archivos); Rust 2290 superadas, 0 fallidas, 36 ignoradas históricas en cada ejecución (2, 4 y paralelismo predeterminado), mismas 2326 identidades/resultados; Bash 23 regresiones dinámicas y un control estático superados. Total 4823 pruebas funcionales y dinámicas distintas. Se conservan por vigencia los 25 controles SEG-04 acreditados previamente (no se repiten ni se suman al total). Instalación con Node 22.23.4/npm 10.9.9: caché compartida RC=243 (EACCES/EEXIST), caché temporal RC=0; 312 paquetes instalados; 318/318 hashes rastreados idénticos antes, después de instalar y al terminar.
- F.5/F.5.B, CachyOS: propietario confirma 8/8 en desarrollo y 5/5 complementarias en producción, compilación de producción correcta y ninguna observación. Total 13/13 comprobaciones acumuladas, no 13 escenarios independientes. Base comunicada en F.5: `dbb844e`; F.5.B confirma el modo producción y su resultado, sin hash Git separado ni log final completo de compilación. La captura intermedia acredita build frontend y compilación Rust en curso, no el resultado final ni procedencia binaria. No se afirma una nueva grabación en producción: se comprueba la conservación de la grabación anterior.
- F.4: npm producción RC=0, cero hallazgos; incluyendo desarrollo RC=1, ocho paquetes (cinco críticos, tres moderados), todos `dev: true`, los mismos 16 identificadores GHSA de SEG-04. Registros indirectos adicionales: `execa` 8.0.1 vía `cross-spawn` y `@vitejs/plugin-react` 4.7.0 vía `vite`. `npm ci` informa seis; causa exacta de la variación del cálculo no acreditada. Cargo audit local `--no-fetch`: RC=0, cero vulnerabilidades notificadas, ocho advertencias conocidas; contraste `--deny warnings` RC=1. Base RustSec `9cf119a0fb78a6366f6b65fe71e6a8bdee3d52e8`, 1695 avisos, 481 dependencias, HEAD idéntico; archivos no rastreados impiden acreditar copia limpia exacta. DEP-01–04 abiertas, sin cambios de dependencias, lockfiles, versiones, exclusiones ni política de bloqueo.
- Evidencias: `6.5.G.D.4.F.2-recopilacion-seguridad.zip` (SHA-256 `d2c931645f100b3318d80c2e2c6f20446eea399f19959efd0c5e0b1d7cad9f69`, 338/338 huellas); `6.5.G.D.4.F.4-validacion-conjunta-seguridad.zip` (SHA-256 `6cc5364b719c55d360bf2a19f0201951c4e2a46a5b45ff1210fd2f7c1746ed39`, 59/59 huellas). Auditoría independiente favorable: 302/302 originales de F.2 coinciden con F.4; 16 exclusiones reales respaldadas por inventarios de F.4, no por inspección de sus bytes en F.2. `games.json` incluido pese a figurar en exclusiones. F.4.A: dos advertencias React `act(async...)` sin await, sin fallo de pruebas ni antigüedad acreditada; el ejecutor continuó las auditorías Rust tras discrepancia npm, contra condición de parada; evidencias aceptadas sin cambios inesperados.
- En F.4 no se acreditó un defecto nuevo de seguridad ni procedió reabrir SEG. El enlace PulseAudio se corrigió posteriormente en B.R.3 sin ampliar la allowlist. No se certifica ausencia universal de exposición ni preparación pública. Se mantienen las limitaciones de redirecciones externas, reproducibilidad no binaria, aislamiento no universal de lanzadores y clasificación heurística, así como mínimo privilegio y soporte público exclusivo Steam. INC-03 residual, F19.1/F19.6, validación empírica estadística y MF-002–04 permanecen en sus estados previos; MF-001 integrada en MF-004. DEP-01–04 requieren tratamiento antes de distribución pública (fase 10). 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); no iniciar automáticamente otra actuación.

#### F.6 — Matriz de aceptación conjunta

| ID | Criterio y evidencia principal | Dictamen |
|---|---|---|
| SJ-01 | Base, huellas F.2/F.4 y Git inicial/final | Conforme |
| SJ-02 | Orden de UID, cerrojo y escrituras en main.rs; regresiones UID | Conforme |
| SJ-03 | Descriptor de flock, regresiones de contención y errores; VR-SJ-02/VR-P02 | Conforme |
| SJ-04 | Mínimo privilegio en rutas revisadas e instalación; VR-SJ-01/VR-P01 | Conforme en alcance |
| SJ-05 | Validador Rust HTTPS/allowlist/puerto/credenciales y xdg-open sin shell; ocho regresiones URL; VR-SJ-05/VR-P04 | Conforme |
| SJ-06 | Retirada de analyze_log, contrato vigente y capacidades revisadas; regresiones IPC | Conforme |
| SJ-07 | Fundamentos de SEG-03 conservados: sudo informativo, sin ejecución privilegiada acreditada | Conforme |
| SJ-08 | Política central Steam en catálogo, observador y carátulas; regresiones SEG-09/PUB-STEAM; VR-SJ-03/VR-P03 | Conforme |
| SJ-09 | Histórico conservado, sin reactivar fuentes deshabilitadas; pruebas existentes y VR-SJ-04/08, VR-P03/05 | Conforme |
| SJ-10 | RAM opcional, Unknown y presentación; regresiones SEG-06 y VR-SJ-06 con RAM conocida | Conforme |
| SJ-11 | RAM histórica y procedencia; pruebas de contrato y VR-SJ-07/08, VR-P05 | Conforme |
| SJ-12 | Instalador sin privilegios, 24 controles Bash y validación real SEG-05 previa vigente | Conforme |
| SJ-13 | Instalación, integridad de archivos, alcances npm explícitos y auditoría Rust | Conforme con reservas |
| SJ-14 | Política de CI intacta, cinco archivos SEG-04 vigentes en base F.4, 25 controles previos | Conforme |
| SJ-15 | 4823 pruebas distintas, matriz Rust 2/4/default, TypeScript, build y Clippy | Conforme |
| SJ-16 | Validación real complementaria 8/8 + 5/5 comunicada por el propietario | Conforme |

No se han realizado pruebas de explotación, ejecución real como root, auditoría exhaustiva de módulos/dependencias ni inspección binaria exhaustiva. Las pruebas sintéticas no acreditan un fallo real de lectura de RAM; las comprobaciones reales no sustituyen la auditoría estática ni prueban cobertura universal.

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

> **6.5.E.1: CERRADA OFICIALMENTE el 2026-12-23.** Commit de consolidación documental y acreditación del cierre **`478ab5c`** (`docs: consolidar cierre técnico de 6.5.E.1 e INC-09`), publicado en `main`, sincronizado con `origin/main`, con **CI verde confirmada por el propietario** (workflow **Verificación #58**, duración **2 min 56 s**, comprobada visualmente por ChatGPT mediante captura de GitHub Actions). Evaluación de cierre 2026-12-23: **matriz E1-01–E1-12 (12/12) conforme**; **validación real integrada VR-E1 8/8** (2026-12-23, CachyOS, base `36e3807`, ejecutada por el propietario); auditorías independientes favorables de `/tmp/6.5.E.1-evaluacion-residual.zip` (SHA-256 `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`) y `/tmp/6.5.E.1-cobertura-residual.zip` (SHA-256 `dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`); validación automatizada previa sobre la base `36e3807` (no reejecutada ahora): Rust 2263 superadas / 0 fallidas / 36 ignoradas (2 hilos, 4 hilos y paralelismo predeterminado), frontend 2421 superadas, total 4684; CI verde confirmada por el propietario. **INC-09: CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit de consolidación y acreditación del cierre **`478ab5c`**, publicado y con **CI verde confirmada por el propietario**): una pulsación de `Shift+F2` con dos juegos abiertos produjo dos CSV independientes (diferencia temporal aproximada entre nacimientos 177 ms), sin evidencia de duplicación de un mismo CSV por Thoriapp, sin pérdida de datos ni atribución incorrecta acreditada y sin mecanismo interno de MangoHud demostrado ni investigado; Thoriapp está orientada a medir el rendimiento de un juego bajo condiciones controladas y la ejecución/grabación simultánea de múltiples juegos no es escenario representativo ni requisito funcional de la primera versión pública, manteniéndose las obligaciones de integridad de datos y atribución correcta (sin gestión avanzada de grabaciones simultáneas, sin descartar grabaciones automáticamente y sin restricciones artificiales). **INC-03 permanece ABIERTA con todo su alcance residual APLAZADO hasta la futura reincorporación de lanzadores externos** (no bloquea el avance dentro del alcance público exclusivo de Steam; no se declara resuelta). **INC-07 no se reabre.** **6.5.E CERRADA OFICIALMENTE el 2026-12-24 (`8df3123`, CI verde confirmada por el propietario); última actuación evaluada: 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)**; no se certifica la preparación pública. Las referencias anteriores a resultado parcial, evaluación pendiente y publicación pendiente describen el estado histórico previo a esta actualización. Véase la evaluación de cierre en STATUS.md.

Última actualización: **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main`, con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada). Antes: **cierre oficial de 6.5.E.1 y de INC-09 el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow Verificación #58), con **INC-03 abierta y todo su alcance residual aplazado**; antes: **consolidación documental del cierre técnico aprobado de 6.5.E.1 y de INC-09 (2026-12-23)**; antes: **cierre oficial de INC-05 (2026-12-23)**: commit de producción **`c1f11a7`** y cierre documental **`36e3807`** (`docs: cerrar oficialmente INC-05 y consolidar traspaso`), ambos publicados y con **CI verde confirmada por el propietario**; antes: **cierre oficial de INC-04 (2026-12-23) por no reproducción del defecto original en la implementación vigente**; commit de evaluación **`5b8565e`** (`docs: consolidar evaluación de INC-04 por no reproducción`), publicado en `main` y sincronizado con `origin/main`, y **CI remota verde confirmada por el propietario**. Antes: **cierre oficial de PUB-STEAM.3 (2026-12-23), 32/32; CI verde de `6bf19d8` confirmada por el propietario**. Antes: **cierre oficial de INC-07 (2026-12-23)**: el propietario confirma **CI verde** del commit de consolidación **`95f9ff9`**, publicado en `main` y sincronizado con `origin/main`, y ChatGPT certifica el **cierre oficial de INC-07**; **INC-07 es la intervención cerrada oficialmente antes de PUB-STEAM.3** (**PUB-STEAM.2.C permanece cerrado oficialmente**); traspaso a la **evaluación formal de cierre de PUB-STEAM.3**. Antes: consolidación documental previa al cierre de INC-07 (integrada R1.4 → R2.C.3, auditada y validada en entorno real por ChatGPT, 2026-12-23); antes: cierre oficial de PUB-STEAM.2.C (CI documental verde de `ed1354b` confirmada por el propietario, 2026-12-22); antes: validación real de PUB-STEAM.3 consolidada y preparación del traspaso a INC-07 (2026-12-22); antes: consolidación documental de PUB-STEAM.2.C (2026-12-21); antes: consolidación documental de PUB-STEAM.2.B (2026-12-21).
Última intervención cerrada oficialmente: **INC-09** (2026-12-23, por ausencia de defecto acreditado en Thoriapp; commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario). **Última subfase cerrada oficialmente: 6.5.E.1** (2026-12-23; mismo commit **`478ab5c`**, CI verde confirmada por el propietario). Antes: **INC-05** (2026-12-23; commit de producción `c1f11a7` y cierre documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario). Antes: **INC-04** (2026-12-23, por no reproducción; commit de evaluación `5b8565e`, CI verde confirmada por el propietario). **Último subbloque PUB-STEAM cerrado oficialmente: PUB-STEAM.3** (2026-12-23, `6bf19d8`, CI verde confirmada por el propietario). Última subfase cerrada oficialmente: **6.5.E.1** (2026-12-23, commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario). Última fase cerrada definitivamente: **6.5.E.0** (commit de consolidación `6a83ea7`). **Subbloque PUB-STEAM cerrado antes de PUB-STEAM.3: PUB-STEAM.2.C** (`0138bc3`, consolidación documental `ed1354b` con CI documental verde confirmada por el propietario); antes, **PUB-STEAM.2.B** (`c52f8d6`, consolidación documental `9b78c2b`), **INC-02** (resuelta y consolidada en `fd97dd8`, cierre documental `c721217`). **Intervención cerrada oficialmente antes de PUB-STEAM.3: INC-07** (`95f9ff9`, CI verde confirmada por el propietario, 2026-12-23). **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario). **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit **`478ab5c`**). **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).**
Precedentes cerrados: **INC-05** (cierre oficial el 2026-12-23; commit de producción `c1f11a7` y cierre documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario), **INC-04** (cierre oficial el 2026-12-23 por no reproducción; commit de evaluación `5b8565e`, CI verde confirmada por el propietario), **PUB-STEAM.3** (cierre oficial el 2026-12-23; `6bf19d8`, CI verde confirmada por el propietario), **PUB-STEAM.2.C** (consolidación `0138bc3`, consolidación documental `ed1354b` con CI documental verde), **INC-02** (consolidación `fd97dd8`, cierre documental `c721217`), **PUB-STEAM.2.B** (consolidación `c52f8d6`, consolidación documental `9b78c2b`), **PUB-STEAM.2.A** (consolidación `ac1ed7e`, cierre documental `e991d8f`), **INC-01** (consolidación `2fbe44a`, cierre documental `6ce15ea`), **INC-08** (consolidación `c19285c`, cierre documental `5dafdd1`) e **INC-06** (consolidación `20e86e5`, cierre documental `e9bb5ac`).

> **PUB-STEAM (2026-12-21): soporte público exclusivo de Steam.** Heroic, Lutris y Heronite quedan **temporalmente deshabilitados**, conservando implementaciones, pruebas, documentación técnica y datos históricos. La política central reside en Rust (`launchers.rs::LANZADORES_SOPORTADOS`); no hay opción de usuario para reactivarlos. **PUB-STEAM.2.A OFICIALMENTE CERRADO en su alcance técnico** (commit de consolidación `ac1ed7e9d35edab1d9471144e5ed37a93ec2d58e`, CI remoto verde confirmado por el propietario; cierre documental `e991d8f`). **PUB-STEAM.2.B CERRADA en su alcance técnico** (commit de consolidación `c52f8d6`, CI remoto verde confirmado por el propietario; consolidación documental `9b78c2b`): frontera Steam del observador en `sessions_service.rs` (S.1.R1, +934/−4). **PUB-STEAM.2.C OFICIALMENTE CERRADA** (consolidación `0138bc3`, CI remoto verde confirmado por el propietario; **consolidación documental publicada en `ed1354b` con CI documental verde confirmada por el propietario**): adaptación de interfaz (filtros de plataforma simplificados, filtro efectivo en `App`, `vacioConfirmado` sobre la biblioteca soportada), seis archivos frontend sin Rust; **validación real del propietario: 8/8** (C.V01–C.V08); es el **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3** (la intervención cerrada oficialmente antes de PUB-STEAM.3 es **INC-07**, `95f9ff9`, 2026-12-23). **Validación real acotada del propietario en 2.B** (PoE2, Eslabong excluido, coexistencia; **no** certificación integral; Heroic y Flatpak no validados realmente). **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación **`95f9ff9`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**; certificación de cierre oficial de ChatGPT el 2026-12-23): es la **intervención cerrada oficialmente antes de PUB-STEAM.3** y no se reabre. **Evaluación de prioridades pendientes y autorización del propietario antes de iniciar otra intervención.** **No se declara PUB-STEAM completo ni preparada la primera versión pública.** Véase §PUB-STEAM, §PUB-STEAM.2.B, §PUB-STEAM.2.C, §PUB-STEAM.3 e §INC-07.

> **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8): **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**, workflow Verificación #58; matriz E1-01–E1-12 12/12, VR-E1 8/8, auditorías independientes favorables), **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **INC-06 CERRADA oficialmente el 2026-12-15** (commit de consolidación `20e86e5`, push del propietario y CI remoto verde confirmado por el propietario). **INC-08 CERRADA oficialmente el 2026-12-16** (commit de consolidación `c19285c`, `fix: corregir navegación desde la biblioteca histórica (INC-08)`, push del propietario y CI remoto verde confirmado por el propietario; cierre documental definitivo `5dafdd1`). **INC-01 CERRADA oficialmente**: consolidada en `2fbe44a` (`fix: resolver INC-01 y unificar guardado y aislamiento del foco`), push del propietario y CI remoto verde confirmado por el propietario; validación real definitiva **G.11 9/9**; cierre documental definitivo `6ce15ea`. **INC-02 CERRADA oficialmente**; consolidada en `fd97dd8` (`fix: corregir la continuidad de sesiones de ejecución (INC-02)`), push del propietario y **CI remoto verde confirmado por el propietario**; **validación real 9/9** (E.00–E.08); **su cierre documental fue publicado en `c721217`**. **INC-07 CERRADA OFICIALMENTE el 2026-12-23**: commit de consolidación **`95f9ff9`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; es la **intervención cerrada oficialmente antes de PUB-STEAM.3**. **INC-04 CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en la implementación vigente** (14/14 comprobaciones reales; commit de evaluación **`5b8565e`**, **CI verde confirmada por el propietario**; véase §INC-04). **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **INC-05 CERRADA OFICIALMENTE el 2026-12-23** (auditoría independiente INC-05.C.3 aprobada y validación real INC-05.D **8/8** del propietario; commit de producción **`c1f11a7`** y cierre documental **`36e3807`** (`docs: cerrar oficialmente INC-05 y consolidar traspaso`), **ambos publicados y con CI verde confirmada por el propietario**; véase §INC-05); fue la última intervención cerrada oficialmente antes de INC-09. **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario; matriz E1-01–E1-12 12/12 conforme, VR-E1 8/8, auditorías independientes favorables). **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit **`478ab5c`**). Incidencias: **INC-03 abierta con todo su alcance residual aplazado hasta la futura reincorporación de lanzadores externos** (no bloquea el avance dentro del alcance público exclusivo de Steam; no se declara resuelta). **Ocho de las nueve incidencias (INC-01, INC-02, INC-04, INC-05, INC-06, INC-07, INC-08 e INC-09) están oficialmente cerradas.** (D0 de INC-07 rechazado y retirado; un arreglo localizado pasó las pruebas automáticas pero **falló en la validación real y fue revertido** por el propietario con `git restore`, sin commit; su causa exacta no está demostrada). **MF-001** sigue como mejora futura en `docs/MEJORAS_FUTURAS.md`. F19.1 y F19.6 aplazadas; DEP-01 a DEP-04 abiertas. **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)**. Véase §INC-07, §INC-02, §INC-01, §INC-08, §6.5.E.1 e §INC-06.

> **6.5.E.0 CERRADA el 2026-12-13.** Auditada externamente en su consolidación documental,
> **publicada** en `origin/main` con el commit de consolidación **`6a83ea7`** y **CI remoto
> verde confirmado por el propietario**. **F19.2** (`6e32479`), **F19.3** (`0c7752a`),
> **F19.4** (`fdf7170`), **F19.5** (`e733803`) y **F19.7** (`389bf32`) quedan **cerradas
> dentro del alcance aprobado**. **Validaciones reales del propietario: F19.4 11/11 y F19.7
> 12/12.** **Validación integral local completada con resultados favorables.**
> **F19.1 queda APLAZADA** por decisión del propietario hasta después de la primera
> publicación: diagnóstico técnico realizado, dos diseños evaluados y **rechazados por el
> auditor**, **ninguna implementación**. El **defecto de descubrimiento no está corregido** y
> se acepta como **deuda no bloqueante**. **F19.6 también queda aplazada**, no corregida.
> **DEP-01 a DEP-04 permanecen abiertas.** La **siguiente fase es 6.5.E**, **todavía no
> iniciada**. Véase §6.5.E.0.

> **6.5.D.3 CERRADA.** La conversión del modal «Pruebas del juego» en **subvista integrada**
> está implementada, auditada, validada y **publicada**. Commit de implementación
> **`19b4f8d`** en `main`, sincronizado con `origin/main`; **CI remoto de GitHub Actions verde**
> según confirmación del propietario. Diseño general de E.0 aprobado; la implementación de
> F19.1–F19.7 se ejecuta por intervenciones. Véase §6.5.D.3 y §6.5.E.0.
>
> **Cierre de 6.5.D.2.** Las fases **6.5.A, 6.5.B, 6.5.C, 6.5.D.1 y 6.5.D.2 quedan
> cerradas**: implementación, auditoría externa de código aprobada, validación manual del
> propietario (**8/8**) y revisión final **D.2.2-r3**. La deuda de escáneres sigue registrada
> en **§6.5.E.0**. El traspaso a una nueva sesión está en **`THORIAPP_HANDOFF.md`**.
> La documentación anterior de las fases 5 y 6.1–6.4.D se conserva íntegra más abajo.
(partiendo de `5071755`). Los bloques **C.1.A, C.1.B, C.1.C, C.1.D.1.A–C, C.1.D.2, C.1.D.3 y
C.1.D.4 están cerrados**: implementación, auditoría/validación acreditada y commit con CI
verde.

**La fase 5 queda funcional y técnicamente completada**, pendiente únicamente de la
**aceptación final** y del **CI del commit de consolidación**.

La validación empírica de la metodología estadística designada como **C–F** queda **aplazada
por decisión expresa** del usuario y ChatGPT: **deja de bloquear** este cierre, pero **no se
declara ejecutada ni validada** y deberá resolverse **antes de la distribución pública (fase
10)** o antes si afecta a contratos funcionales o interpretativos de otras fases (véase «5.4.3
— validación empírica C–F»). **El aplazamiento no acredita la validez empírica de la
metodología.** La limitación de 5.3 (simultaneidad Heroic + Heronite) continúa abierta.

**Convención de estado de este documento.** Son tres cosas distintas y se nombran por
separado, sin dar por hecha la siguiente:

| Nivel | Significa |
|---|---|
| **Implementado** | El código existe y está commiteado. |
| **Validación acreditada** | Hay pruebas y/o validación real documentadas para ese bloque. |
| **Cerrado oficialmente** | Lo anterior **más** commit y CI verde acreditados. |

## Fases

| Fase | Estado |
|---|---|
| 1 — Motor de comandos | Cerrada |
| 1.1 — Precedencia de wrappers | Cerrada |
| 2 — Catálogo y ajustes | Cerrada |
| 3 — Perfiles y Steam | Cerrada |
| 4 — Integridad de perfiles | Cerrada y verificada por el usuario |
| **5.1 — Almacenamiento e integridad** | **Cerrada** |
| **5.2 — Instantáneas de configuración** | **Cerrada** (incluye metadatos de MangoHud) |
| **5.3 — Captura temprana y evidencias de ejecución** | **Cerrada con limitación conocida.** El observador era **experimental y opcional, apagado por defecto en 5.3** (política sustituida en 8.D; véase cabecera vigente). Compatibilidad **individual validada en el equipo** en Steam, Heroic, Heronite y Lutris (Wine); simultaneidad validada en **Steam + Steam** (Palworld + Deskrawl) y **Lutris + Steam** (Starsector + Deskrawl). **Heroic + Heronite no garantizada** (ver «Limitación conocida»). |
| 5.4 — Calidad de comparación | **Funcional y técnicamente completada; pendiente de aceptación final y CI del commit de consolidación (C.1.D.5).** 5.4.0 (auditoría estadística) **cerrada**. 5.4.1 dividida en A/B/C; **bloque A cerrado**, **bloque B cerrado** (persistencia de evaluaciones); **C.1 cerrado** (motor puro desconectado de producción); **C.2 cerrado** (integración y persistencia atómica); **C.3 cerrada** (presentación y activación) dentro del alcance acordado, validada en el equipo con datos sintéticos. **5.4.2 (fiabilidad de la comparación de grupos) cerrada en A–E**, con validación visual en cuatro rondas sobre fixtures sintéticos. **5.4.3**: A (auditoría estadística), B.1 (infraestructura experimental), **B.2 (experimentación masiva)**, **B.3 (experimentación definitiva)** y **B.4 (consolidación)** cerradas; **C.1.A (identidad y atribución)**, **C.1.B (configuración registrada y trazabilidad)** y **C.1.C (gate de hardware)** cerradas con validación real; **C.1.D.1.A–C, C.1.D.2, C.1.D.3 y C.1.D.4 cerradas** con commit y CI verde. **La validación empírica de la metodología estadística (C–F) está aplazada por decisión expresa**: no bloquea este cierre, **no se declara ejecutada ni validada** y debe resolverse antes de la distribución pública (fase 10) o antes si afecta a contratos funcionales o interpretativos de otras fases. La metodología **no está validada con juegos reales**. |
| 6 — Rediseño visual | **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8); la última actuación evaluada es 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera) (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)). 6.1, 6.2, 6.3, 6.4.A–D y **6.5.A, 6.5.B, 6.5.C, 6.5.D.1, 6.5.D.2 y 6.5.D.3** cerradas; **6.5.D.3 cerrada con commit `19b4f8d`, push desde el Linux anfitrión y CI remoto verde** (véase §6.5). A continuación: **6.5.E.0**, obligatoria antes de 6.5.E, **CERRADA el 2026-12-13** (commit de consolidación `6a83ea7`, push del propietario y CI remoto verde): **cinco intervenciones cerradas en el alcance aprobado** (F19.2, F19.3, F19.4, F19.5 y F19.7), **F19.1 y F19.6 aplazadas** por decisión del propietario y **no corregidas**, **validación integral local completada**. Detalle histórico:  6.1, 6.2, **6.3 (layout y navegación)**, **6.4.A (Biblioteca y ficha de juego)** y **6.4.B (identidad de perfiles e integridad, HEAD de cierre `21c07a5`)** cerradas, con CI verde y repositorio limpio. **6.4.C (Benchmarks: UX/UI)**: implementación auditada y validación real del rediseño superada, **pendiente de commit, publicación y CI verde** — no se declara cerrada. **6.4.D (Benchmarks: datos, terminología y jerarquía)**: implementación, validación real y auditoría **aceptadas** técnica, funcional y visualmente; **pendiente de commit, push y CI final** — no se declara cerrada. Ver §6.3, §6.4.A, §6.4.B, §6.4.C y §6.4.D. |
| 7 — (reservada) | Pendiente |
| **8 — Internacionalización (i18n)** | **Pendiente, no empezada.** Registrada en `docs/planificacion-fases.md`. |
| **9 — Seguridad y hardening** | **Pendiente, no empezada.** Auditoría avanzada; **no** autoriza a posponer vulnerabilidades conocidas. |
| **10 — Distribución pública** | **Pendiente, no empezada.** |

## 6.3 — Layout y navegación (**CERRADA**)

**Estado:** no cerrada. El código está implementado y auditado, y la validación real en
CachyOS está confirmada por el usuario; falta el commit, su publicación y el CI verde. Este
bloque no declara cierre definitivo.

**Alcance:** evolución mínima del layout global y de la navegación lateral. **No** es un
rediseño de pantallas: la jerarquía, densidad y distribución internas de cada pantalla se
reservan a 6.4.A–D.

### Cambios aplicados

- **Padding adaptable** — `p-8` → `p-4 lg:p-6 xl:p-8` en los **siete** contenedores de
  `App.tsx`: `library`, `game-loading`, `game-error`, `game`, `profiles`, `benchmarks` y
  `tests`. Valores por ventana: **16 px** por debajo de 1024, **24 px** entre 1024 y 1279,
  **32 px** desde 1280. El breakpoint es el de Tailwind sobre la **ventana**, no sobre el
  contenedor; la sidebar sigue consumiendo 256 px fijos. Se evitó `sm:p-6` a propósito (empieza
  en 640 px y no cumple la distribución aprobada).
- **Ancho fluido** — se retiró el techo `max-w-4xl` de **Benchmarks** (`App.tsx`) y de
  **DashboardView** (detalle de participante y vista de lista). El contenido de ambas es
  rejilla y lista fluidas, no prosa larga, de modo que el ancho disponible se aprovecha en vez
  de quedar como margen muerto. **La validación real acredita ausencia de regresiones
  bloqueantes, no que la distribución interna esté resuelta:** con más ancho quedan a la vista
  oportunidades de mejora —extensión horizontal del formulario de grabación, separación entre
  etiquetas y valores, y densidad de las tarjetas—, reservadas a 6.4.C y 6.4.D.
- **Padding redundante eliminado** — `DashboardView` añadía su propio `p-4 sm:p-8` a la vista
  de lista y `p-8` a los estados de error y vacío. Sumado al de `App`, daba **48–64 px** por
  lado. Ahora el padding exterior procede solo de `App.tsx`.
- **Límites conservados** — se mantienen `max-w-6xl` en **Biblioteca** y en la **ficha de
  juego** (esta última contiene una rejilla `lg:grid-cols-3`), `max-w-4xl` en **Perfiles** y
  en los estados vacío/error de Mis pruebas, y `max-w-5xl` en **`SavedComparisonDetail`**. No
  se eliminaron los techos de anchura en bloque: se discriminó por tipo de contenido, porque
  el techo de legibilidad es correcto para prosa y contraproducente para tablas y rejillas.
- **Icono `Activity`** para **Benchmarks**; `TrendingUp` se conserva en **Mis pruebas**. Antes
  ambas entradas compartían `TrendingUp`, así que dos destinos distintos tenían el mismo
  glifo. No se reutilizó `BarChart3` porque ya se usa dentro de ambas pantallas y habría
  vuelto a duplicar glifos entre destinos.
- **Subtítulo del observador** — bajo «Observar procesos» se añadió la línea
  «Detecta juegos en ejecución.», que dice **para qué sirve** el interruptor; el estado
  dinámico, que dice **si hay juego**, se conserva íntegro y ocupa su propia línea. De paso, el
  estado pasó de `text-[11px]` a `text-xs` (12 px), en línea con la escala tipográfica de 6.2.
- **Comentario CSS de especificidad** — corregido en `index.css`. El comentario afirmaba que
  `:is(#root, body)` aportaba una clase y dejaba el selector en `(0,2,1)`; el valor real es
  **`(1,1,0)`**: `#root` aporta un ID (1,0,0), `:where()` aporta 0 y `:focus-visible` aporta
  (0,1,0). **Solo se corrigió el comentario**: el selector y sus propiedades no cambiaron,
  porque no hay defecto demostrado en el foco.

### Contratos preservados

- **Propietario del scroll principal**: `App.tsx` sigue siendo `<main>` → `div.flex-1.overflow-y-auto`.
  Misma posición en el árbol, misma clase. No se introdujo contexto de scroll ni wrapper.
- **Consumidores del selector `'main .overflow-y-auto'`**: son **dos componentes directos**,
  `BenchmarksView` (captura en el manejador y restauración en efecto) y `DashboardView`
  (ídem). **`PruebasJuego` no lo consume**: tiene su propio `cuerpoRef` y su scroll
  independiente dentro del overlay.
- **Navegación, montaje y propietarios de estado** sin cambios: `sidebarView` sigue en `App`,
  cada sección conserva sus condiciones de render y sus `key`, y por tanto su montaje y
  desmontaje. `useRecogidaAutomatica` sigue en `App`, global e independiente de la sección
  visible; las comparaciones siguen siendo bajo demanda.
- **Recogida automática vs. observador de procesos**: son mecanismos **independientes**. El
  interruptor del pie de la sidebar controla el observador de sesiones (`/proc`); la recogida
  automática de grabaciones se configura dentro de **Benchmarks**. El subtítulo añadido no
  cambia esa relación ni sugiere ninguna dependencia.

### Validación

**Automatizada** (ejecutada una vez cada una sobre la implementación final):

| Comprobación | Resultado |
|---|---|
| `npx tsc --noEmit` | sin errores, exit 0 |
| `npx vitest run` | **1724/1724 pruebas**, **91/91 archivos**, exit 0 |
| `npm run build` | 1924 módulos, exit 0 |
| `git diff --check` | exit 0 |

No se añadieron, modificaron ni desactivaron pruebas. No se repitieron las suites Rust
locales: el alcance de 6.3 es exclusivamente de presentación y no toca Rust, IPC, persistencia
ni metodología. La CI completa sigue siendo obligatoria para el cierre.

**Real (CachyOS, equipo del usuario):** siete capturas revisadas por ChatGPT y **diez
comprobaciones funcionales y visuales** confirmadas por el usuario, todas satisfactorias:
Benchmarks maximizado; Mis pruebas maximizado; Biblioteca y ficha en ventana reducida; nuevo
icono de Benchmarks; subtítulo y estado del observador visibles; ventana estrecha de
aproximadamente 900 × 700; activación y desactivación del observador; restauración de scroll y
foco en Benchmarks; restauración de scroll y foco en Mis pruebas; navegación mediante Tab.

**Qué acredita cada plano:** las pruebas automáticas acreditan lógica y contratos en jsdom,
que **no hace maquetación**; la validación real acredita cómo se ve y se comporta la app en
ese equipo. Ningún resultado automático demuestra por sí solo el aspecto visual.

### No modificado

Rust, IPC, persistencia, metodología estadística, dependencias, `tailwind.config.js`,
`tauri.conf.json`, tests existentes y el resto de componentes de pantalla. No se introdujeron
router, contexto de React, wrappers adicionales, listeners de `resize` ni sidebar plegable.

## 6.4.A — Biblioteca y ficha de juego (**CERRADA**)

**Estado:** no cerrada. El código está implementado y auditado por diff
(`05c0fbe1…cf089` sobre `c808cca`), y la validación visual real en CachyOS está confirmada
por el usuario mediante capturas y vídeo. Falta el commit, su publicación y el CI verde.

**Alcance:** el **interior** de Biblioteca y de la ficha de juego —jerarquía, densidad y
halos—, que 6.3 dejó expresamente reservado a 6.4.A–D. **No** rediseña la navegación ni el
marco global, y **no** toca Rust, IPC ni persistencia.

### Cambios aplicados

- **Biblioteca — zona de control única.** Los filtros de plataforma y el selector A-Z/Z-A
eran dos bloques apilados; ahora comparten **una sola franja** con `flex-wrap`, plasmas a la
izquierda y orden a la derecha (`sm:ml-auto`). Al estrecharse la ventana, el orden pasa a una
segunda línea en vez de comprimirse. No se añadieron filtros, búsquedas ni órdenes nuevos.
- **Biblioteca — anchura y rejilla conservadas.** Se mantienen `max-w-6xl` con distribución
centrada, los breakpoints de la rejilla (2/3/4/5/6 columnas) y el tope de 6 columnas. La
cuadrícula sigue siendo adaptable: no se pasó a ancho completo ni se añadieron variantes.
- **Biblioteca — cabecera y accesibilidad.** La cabecera pasa a `flex-wrap` con `min-w-0`
para que el título ceda antes que los contadores en ventanas estrechas. Los filtros exponen
`aria-pressed`, el botón de diagnóstico de carátulas tiene nombre accesible explícito y su
icono queda `aria-hidden`.
- **Ficha — jerarquía y densidad.** Se redujeron halos y dimensiones excesivas: halo del
`CommandBox` de `56px` a `20px` de desenfoque, títulos de `3xl` a `2xl`, relleno `p-6`→`p-5`
y `p-5`→`p-4` en las cuatro secciones de Optimización, los paneles laterales y los cuatro
contenedores de Compatibilidad. El botón «Copiar comando» deja de ocupar todo el ancho
(`flex-1`→ancho de contenido) y la fila de acciones pasa a `flex-wrap`.
- **Ficha — pestañas sin halo.** `GameTabs` pierde el resplandor y el degradado; el estado
activo se marca con `bg-action/10` + `border-action`. Los contenedores de icono pasan de
`w-16` a `w-10`, el glifo de `w-8` a `w-5` y el título de `text-xl` a `text-base`. Se
conservan `role`, `aria-selected`, los callbacks, el orden y el foco.
- **Ficha — redundancia visual de parámetros (AMD).** En las recomendaciones de hardware el
título y el valor coincidían (`OptimizeTab.tsx` llamaba a `paramSintetico` con el mismo
texto en ambos campos) y `TarjetaAjuste` los pintaba dos veces, en `h5` y en `code`. Ahora el
valor se pinta **una sola vez** cuando `titulo === param.value`. **Solo cambia la
presentación:** no se tocaron `CommunityRecommendation`, `Param`, `games.json` ni `engine.rs`,
ni los datos ni el IPC. Los parámetros de `games.json`, que tienen título propio, siguen
mostrando ambos.
- **Retirada de `activeParts`.** Era una prop de `CommandBox` que resumía las piezas del
comando en una fila «Incluye». Se comprobó que **ningún consumidor de producción la pasaba**
(`App.tsx` nunca la enviaba) y se retiró con su fila, sus estilos y sus títulos. Las garantías
que cubrían sus pruebas (valor literal en vez de índice interno, estabilidad de altura) se
migraron a `ajustesActivos`, que es el dato vivo del motor.

### Correcciones posteriores a la validación visual (F01–F04)

- **F01 — estados vacíos diferenciados.** `LibraryView` recibía `games` **ya filtrada** y no
sabía si el vacío venía de la búsqueda, del filtro o de que no hubiera nada instalado; el
mensaje afirmaba «No hay juegos instalados» aunque hubiera juegos. Ahora recibe dos props
explícitas —`queryActive` y `detectedTotal`— y distingue cinco casos: biblioteca vacía,
búsqueda sin coincidencias, filtro sin resultados, búsqueda y filtro combinados, y juegos
existentes ocultos por la opción de ocultar launchers externos. **El vacío real tiene
prioridad** y no depende de ningún filtro. El filtrado sigue siendo de `App`/Rust: la vista
no lo duplica.
- **F02 — comentario obsoleto eliminado.** Quedó un bloque JSDoc sin declaración asociada
que describía la prop `activeParts` ya retirada. Eliminado. El comentario vigente que
documenta la reserva de altura de los ajustes activos se conserva.
- **F03 — superposición de notificaciones.** Los distintivos de plataforma de las tarjetas
(`z-10`) quedaban por encima del aviso flotante, que era el único de su clase **sin**
`z-index`. Se añadió `z-50`, que ya era el valor del toast compartido de
`ConfirmDialog.tsx`. No se tocaron las tarjetas; los modales (`z-50` con orden posterior y
`z-[60]`) conservan su prioridad. Ver la limitación visual pendiente más abajo.
- **F04 — microsaltos al alternar MangoHud: aceptado sin cambios.** La aparición y
desaparición del aviso de discrepancias con Steam está acreditada por código:
`CommandBox.tsx` compara `steam.opciones.trim() !== launchCommand.trim()` y monta o desmonta
`AvisoSteamDesincronizado` (~100–130 px) dentro de la caja del comando, por encima de la zona
de interacción. Con `mangohud %command%` ya en Steam, activar MangoHud iguala ambos comandos
(aviso fuera) y desactivarlo los vuelve a separar (aviso dentro). ChatGPT confirma que la barra
cambia de tamaño y posición mientras pestañas y paneles laterales se mantienen estables, y
que el sidebar izquierdo no se ve afectado. **No se introduce** `overflow-anchor`,
compensación manual de scroll, reservas adicionales de altura ni cambios de navegación.

### Contratos preservados y autoridad de Rust

- **Rust sigue siendo la fuente de verdad.** No se modificó `src-tauri/` (`git status
--short -- src-tauri/` vacío): ni comandos, ni perfiles, ni integridad, ni benchmarks, ni el
observador de sesiones. Los cambios son de presentación y de contrato de props de React.
- **Propietario del scroll principal** sin cambios: `App.tsx` sigue siendo `<main>` →
`div.flex-1.overflow-y-auto`, y `'main .overflow-y-auto'` resuelve a **un único** elemento,
como en 6.3. `PruebasJuego` conserva su `cuerpoRef`.
- **Contratos de ficha y Biblioteca:** ninguna firma de comando Tauri, `Procedencia`,
`OrigenAppId`, `LaunchOptions` ni formato en disco cambiados. `localconfig.vdf` se sigue
leyendo y **nunca** escribiendo.
- **No modificado:** `App.tsx` en lo relativo a navegación y estado (solo recibe las dos props
de F01 y la clase de F03), `index.css`, `BenchmarksView`, `DashboardView`, Perfiles, Mis
pruebas, dependencias y configuración.

### Validación

**Automatizada** (sobre la implementación final):

| Comprobación | Resultado |
|---|---|
| `npx tsc --noEmit` | **sin errores**, exit 0 |
| `npx vitest run` | **1736/1736 pruebas**, **91/91 archivos**, exit 0 |
| `npm run build` | ✓ construido, exit 0 |
| `git diff --check` | sin salida, exit 0 |

Las **7 pruebas nuevas** de `LibraryView.test.tsx` cubren los cinco escenarios de F01 más la
prioridad del vacío real y el caso de consulta en blanco. `regresionPantallaNegra.test.tsx`
(7 pruebas) se ejecutó **dentro** de los 91 archivos. No se debilitó ninguna prueba ni se
redujo cobertura. No se repitieron las suites Rust: el alcance no toca Rust.

**Real (CachyOS, equipo del usuario):** capturas y vídeo revisados; valoración estética
favorable. Confirma la compactación de la Biblioteca, la jerarquía de la ficha y la
desaparición de la redundancia AMD.

**Qué acredita cada plano:** las pruebas automáticas acreditan lógica y contratos en jsdom,
que **no hace maquetación**; la validación real acredita cómo se ve en ese equipo. Ningún
resultado automático demuestra por sí solo el aspecto visual.

### Limitaciones declaradas (no garantías)

- **F04 no tiene causa única demostrada.** No se ha demostrado la ausencia absoluta de
microsaltos; se acepta el comportamiento observado sin corrección adicional.
- **La instrumentación preparada para F04 no produjo registros recuperables**, así que la
magnitud exacta del desplazamiento y el reparto entre «cambio legítimo de altura» y
«desplazamiento de la posición de interacción» **no están medidos**; lo que hay es evidencia
visual y el mecanismo acreditado por código.
- **La aceptación visual de F03 está pendiente.** El `z-50` es coherente con la escala existente
y con el orden de capas comprobado, pero no se ha verificado en pantalla con un aviso activo.
- **`query.trim() !== ''` no tiene prueba unitaria propia**: vive en `App.tsx`, que no tiene
arnés de pruebas. Su equivalencia con `matchesSearch` sí está fijada en `format.test.ts`.
- **Deuda de linter preexistente**, no introducida por 6.4.A y no corregida por estar fuera
de alcance: en `CommandBox.tsx`, ternarios anidados, `aria-label` sobre un `div` y seis
`<button>` sin `type` (verificados también presentes en `HEAD`); en `GameCard.tsx:93/139`,
ternario anidado y `role="button"`; en `DashboardView.tsx:451`, el `role="button"` de 6.4.D.
Complejidad ciclomática de `LibraryView` de 16 a 22 por la cascada de estados vacíos.

## 6.4.B — Identidad de perfiles e integridad (**CERRADA**; HEAD de cierre `21c07a5`, CI verde)

**6.4.B.1.B (integración funcional), la simplificación visual y las correcciones F25–F33/O01 e
IPC-01–03** están implementadas sobre `487a8b5`. **No se declara cerrada la fase**: falta
validar F31-A en el equipo, el commit y el CI en verde.

- **F19/F20 — identidad estructurada.** `ExternalGame` (6 puntos de construcción) y
  `steam::LibGame` (2) llevan `identidad: IdentidadDeJuego` **además** de `juego_id`, las dos
  calculadas con `identidad_de_juego_de_biblioteca`, el mismo contrato que los perfiles. React
  ya no compone claves ni identidades: `claveDeJuego`/`identidadDelJuego` solo leen lo que
  envía Rust. Se retiró el respaldo `steam:${appid}` de `LibraryView`.
- **F21 — duplicados históricos.** `derivado` e `identidades` se indexan **por posición** y no
  por `id`: con ids repetidos, un índice por id sobrescribía un perfil con su gemelo. Igual en
  `quickCommandFor` (`clavesPorPerfil` pasa a ser un array posicional).
- **F22 — lectura.** `useProfiles` expone `estadoDeLectura` (`cargando`/`disponible`/`error`).
  Un fallo de lectura ya no se pinta como «no tienes perfiles» ni permite guardar encima; hay
  reintento sin escribir.
- **F23 — acciones retiradas.** Fuera «Cargar en el juego» y «Abrir juego», con
  `abrirJuegoDesdePerfil`, `abrirJuegoYCargarPerfil` y `perfilPendiente`. Cargar un perfil se
  hace desde la ficha del juego.
- **Simplificación visual.** `PerfilesTab` pinta grupos desplegables por identidad acreditada
  (nombre del juego, lanzador, nº de perfiles, menú de tres puntos) y un grupo final
  «Perfiles sin asociación». Se retiró el arrastre (`dnd-kit`) y `SortableProfile.tsx`.
- **Borrado colectivo.** `borrar_perfiles_del_juego(juego, confirmados)` en `profiles.rs`:
  una transacción, comparación por identidad estructurada, rechazo de ids ambiguos, aborta si
  el conjunto cambió, no toca los históricos sin asociación. Devuelve `PerfilesBorrados`.

### Ajuste F25–F28 (auditoría del paquete anterior)

- **F25 — conjunto exacto.** `borrar_perfiles_del_juego(juego, ids_confirmados)` sustituye el
  recuento por el conjunto de ids. Dentro de `transaccion_perfiles` se exige **igualdad de
  conjuntos**, no de tamaños: sustituir un perfil por otro manteniendo la cantidad aborta.
  Se rechazan ids repetidos en la solicitud y conjuntos vacíos. La ambigüedad se evalúa
  **solo sobre los perfiles de ese juego**, así que duplicados ajenos no bloquean un grupo
  inequívoco. La interfaz captura la instantánea al abrir el diálogo y no la recalcula.
  `PerfilesBorrados` devuelve además `ids_eliminados`.
- **F26 — comandos por posición.** `profileCommands` deja de ser `Record<id, string>` y pasa a
  ser `Array<string | null>` por posición: con `Object.fromEntries` dos perfiles del mismo id
  se pisaban y una fila mostraba el comando del gemelo. Los perfiles con id ambiguo ven
  desactivadas «Exportar» y «Eliminar» con el motivo a la vista; la exportación completa
  sigue disponible.
- **F27 — referencia al perfil cargado.** `remove` devuelve el id borrado o `null`; antes no
  devolvía nada y un rechazo era indistinguible de un éxito. `borrarGrupoDePerfiles` suelta
  la referencia con los `ids_eliminados` que devuelve Rust, conservando ajustes, instantánea
  de cambios sin guardar y sin tocar Steam. Ante rechazo no se modifica nada.
- **F28 — presentación.** Carátula solo cuando la asociación es inequívoca (tomada de la
  biblioteca por `juego_id`, sin consultas nuevas) y hueco neutro si no. Notas, fechas y
  versión efectiva cuando existen. Comando **literal** diferenciado del reconstruido.
  Recuento en el grupo sin asociación y bloqueo visible de operaciones ambiguas.

**Validación (ocho comandos, todos con código 0):** `cargo test --bins` **1804/0/33** en
`--test-threads=2`, `=4` y por defecto; `clippy -D warnings`; `tsc`; `vitest` **1756** pruebas
en 92 ficheros; `npm run build`; `git diff --check`.

**Validación:** `cargo test --bins` 1797/0/33 ignoradas en `--test-threads=2`, `=4` y por
defecto; `clippy -D warnings`, `tsc --noEmit`, `vitest run` (1747 pruebas, 92 ficheros),
`npm run build` y `git diff --check`: todos con código de salida 0.

### Correcciones de la validación real (F29–F33, O01, IPC-01–03)

Todo lo siguiente está **implementado sobre el frontend**; Rust no cambió en esta tanda
(hashes byte-idénticos al paquete auditado).

- **F29 — el diálogo de guardado no se cerraba.** Causa acreditada: `save()` mezclaba
  persistir y releer, de modo que un fallo de **recarga** era indistinguible de un rechazo de
  Rust; y `loadAll` se tragaba sus errores, así que el fallo de recarga no era observable.
  `useProfiles.save` devuelve ahora `ResultadoDeGuardado` (`guardado` / `recargaFallida` /
  `error`), `loadAll` devuelve `boolean`, y el orden es guardar → confirmar → cerrar →
  recargar → avisar. Un fallo posterior de recarga no se presenta como fallo de guardado.
- **F30 — la notificación no se veía.** El aviso lo emitía el hook **antes** de recargar, y se
  pintaba bajo el fondo desenfocado del diálogo (ambos `z-50`). Ahora lo emite `App` después de
  cerrar. Sin escalar z-index globales.
- **IPC-01/IPC-03 — `save_profile` no devuelve `PerfilParaUi`.** El contrato real de Rust es
  `Result<Profile, String>`: un perfil **plano**. `api.saveProfile` estaba tipado como
  `PerfilParaUi` (`{ perfil, juego_id, id_ambiguo }`) y `App` hacía `resultado.guardado.perfil.id`,
  así que tras guardar bien lanzaba `TypeError: undefined is not an object`: el perfil aparecía
  en Perfiles, el diálogo seguía abierto y no había aviso. Corregido el tipo a `Profile` en
  `save_profile` **y** `update_profile` (este último tenía el mismo defecto, latente porque solo
  se evaluaba su verdad/falsedad). El contrato de Rust **no se tocó**: no se fabrica ninguna
  envoltura ni se busca el perfil por nombre/appid.
- **IPC-02 — `update_profile`.** Misma corrección de contrato; el perfil cargado se fija con el
  `id`/`name` exactos que devuelve Rust.
- **`esPerfilDevuelto`.** El IPC no está tipado en ejecución: una respuesta sin `id` de tipo
  cadena devuelve `error` en vez de lanzar, y el mensaje pide comprobar la lista **antes** de
  repetir, porque lo probable es que el guardado sí se confirmara.
- **F31 — menú contextual.** Era un `<details>`/`<summary>` nativo, con estado fuera de React:
  la confirmación no lo cerraba, cancelar tampoco y podían estar varios abiertos. Pasó a estado
  controlado y exclusivo (`menuAbierto`), con cierre al elegir, al cancelar, con Escape y por
  clic exterior, y foco gestionado.
  - **F31-A (último defecto, pendiente de validación real).** El clic exterior se escuchaba en
    el `onClick` del contenedor de la pestaña, así que pulsar en la barra lateral, la cabecera
    o cualquier otra zona **no** lo cerraba. Ahora se escucha `click` en el **documento** en fase
    de captura, registrado solo mientras hay un menú abierto y retirado en la limpieza del
    efecto (sin listeners acumulados, sin interferir con otros controles). El disparador queda
    marcado con `data-menu-de-grupo` para que su propio gesto no se procese dos veces.
  - **F31-B / F31-C** (Escape y cancelación): validados en el equipo.
- **F32 — concordancia.** `textosDeBorradoDeGrupo`: «¿Eliminar el perfil de «X»?» / «¿Eliminar
  los N perfiles de «X»?», «Eliminar 1 perfil» / «Eliminar N perfiles», siempre sobre el
  recuento de la instantánea confirmada. Validado en el equipo.
- **F33 — lanzador del grupo.** `Steam · 2 perfiles`. El lanzador sale de la **identidad
  acreditada por Rust** (`lanzadorDeIdentidad`), con el `launcher` declarado solo como respaldo
  para los históricos sin identidad; Heroic conserva su espacio (`Heroic · epic`). Validado.
- **O01 — carátula alternativa.** Sin carátula se pinta una alternativa neutra con icono
  (`ImageOff`; `FileText` para sin asociación) en las mismas dimensiones, sin consultas nuevas.
  Validado en el equipo.

**Validación real comunicada por el usuario (CachyOS):** F29, F30, IPC-01, IPC-02, IPC-03,
F31-B, F31-C, F32, F33 y O01. **Pendiente: F31-A.**

### Contratos preservados

- **Identidad acreditada por Rust**: `IdentidadDeJuego` (`Steam`/`Externo`/`SinIdentidad`). Una
  inferencia no es un hecho verificado: el frontend no compone claves ni identidades.
- **Colección de perfiles versionada**: colección v2 (`perfiles`) frente a v1 (`profiles`); la
  clave se renombra a propósito para que una build anterior falle en la deserialización en vez
  de leer los perfiles que entiende y perder la identidad en silencio. La colección v1 se sigue
  leyendo y solo se convierte al escribir.
- **Compatibilidad histórica y respaldo**: los perfiles v1 se conservan, se exportan y se
  re-guardan sin migrarse; no se acreditan automáticamente.
- **Contratos IPC reales**: `save_profile` e `update_profile` → `Profile` **plano**
  (`Result<Profile, String>`). Lectura (`load_profiles`, `validar_carga_de_perfil`) →
  `PerfilParaUi`.
- **Agrupación por juego** con la identidad derivada por Rust; **perfiles sin asociación** en un
  grupo final propio, que no ofrece borrado colectivo.
- **Borrado colectivo transaccional**: `borrar_perfiles_del_juego` con el conjunto exacto de
  ids dentro de una transacción; igualdad de conjuntos (no de tamaño), rechazo de ids ambiguos
  y de conjuntos vacíos. Devolución con `ids_eliminados`. Sin cambios.
- **Steam de solo lectura**: `localconfig.vdf` se lee, nunca se escribe.

**Limitaciones y deuda registrada:**
- `reorder_profiles` sigue existiendo en Rust pero **la interfaz ya no lo llama**. Retirar el
  contrato no está autorizado; queda como deuda explícita.
- El borrado colectivo se **bloquea** si hay ids ambiguos: no se renumera ni se repara nada.
- Los perfiles históricos sin identidad se conservan y se exportan, pero no se reasocian.
- Deuda de linter preexistente en `CommandBox.tsx`, `GameCard.tsx` y `DashboardView.tsx`
  (byte-idénticos a `487a8b5`): fuera de alcance de este bloque.
- **F31-A pendiente de validación real** en el equipo. Hasta entonces no se declara cerrada la
  fase.
- **O02 — comportamiento preexistente.** Cargar un perfil, cambiar de pestaña y volver pierde
  los ajustes del editor. Es anterior a 6.4.B (`openGame` resetea `rules`/`engine` y `abrir()`
  limpia `selectedCommunityRecs`, `selectedEngineRecs`, `forceProton` y `savedSnapshot`). El
  borrado **sí** conserva los ajustes: retirar la referencia no los toca (comprobado con
  pruebas). Queda **pendiente de diagnóstico futuro**; no se ha corregido.
- **Validación parcial de `esPerfilDevuelto`.** Cubre una respuesta sin `id` utilizable, no una
  respuesta con `id` y el resto de campos corruptos; eso lo detecta la recarga posterior.
  Además, restaurar el tipo antiguo no hace fallar las pruebas (el guard lo impide en
  ejecución), así que la cobertura de esa regresión concreta es indirecta.
- **`App` no se monta en las pruebas.** Requiere Tauri (X/Wry). El flujo de guardado se prueba
  en `useProfiles` y en un consumidor que reproduce el gesto de `App` con el mismo orden; el
  riesgo residual es que `App` cambie de orden sin cambiar el hook.
- **`api.test.ts`** solo comprueba que las funciones existen, no el contrato de retorno.

## 6.4.C — Benchmarks: UX/UI (**implementación y validación real completadas: 45 comprobaciones; pendiente de commit, push, CI verde y cierre oficial**)

**Estado:** implementación terminada y auditoría estática final aprobada para el rediseño y
para UX-01/UX-02. **Validación real acreditada por el usuario: 33/33** — 22/22 del rediseño de
Benchmarks y **11/11 de UX-01 y UX-02** (panel «Comando»).

Sobre esas 33 hay **7 comprobaciones funcionales adicionales** (UX-03 a UX-06), **1 de
desplazamiento de Proton** acreditada con dos capturas y **4 comprobaciones finales**
(navegación neutra de Juegos, resaltado conservado en Compatibilidad, importación desde Steam y
copia para pegar en Steam). **Total: 45 comprobaciones reales superadas.**

**UX-03, UX-05 y UX-06 tienen aprobación visual; UX-04 y UX-07 están validadas en el equipo.**
El índice de Juegos es un **índice de accesos rápidos sin resaltado permanente**, por decisión
UX aprobada, **no** porque el desplazamiento fallara.

**El estado parcial del interruptor se registra como N/A en validación visual**, por decisión
de ChatGPT: solo se alcanza duplicando a mano un token del catálogo, y no se provoca un comando
artificial. Su cobertura automatizada se conserva.

**No quedan incidencias funcionales abiertas dentro del alcance de 6.4.C.** **No se declara
cerrada oficialmente la fase**: pendientes **commit selectivo y push del usuario, CI verde,
actualización externa de `THORIAPP_HANDOFF.md` y cierre oficial**. Base `21c07a5`, versión
`1.2.0`. No adelanta 6.4.D.

### Alcance ejecutado

Intervención **exclusivamente de presentación** en `BenchmarksView.tsx` y su prueba. No se
tocaron Rust, IPC, hooks, persistencia, identidad, retención, numeración, comparabilidad,
dependencias, lockfiles ni versión.

- **Compactación del formulario de grabación.** Rejilla de dos columnas en `sm` para duración y
  calentamiento (cuatro opciones cada uno: `DURATION_OPTIONS` 30/60/90/120 s; `WARMUP_OPTIONS`
  0/10/15/30 s), con notas y botón de análisis en su propia fila y al ancho del contenedor. Se
  reduce el recorrido vertical **sin reducir** el tamaño de letra para ganar densidad.
- **Eliminación del scroll vertical interno del historial.** Fuera
  `max-h-[500px] overflow-y-auto pr-1`; la lista crece con el contenido y usa el **scroll
  principal de la aplicación**. Se retiró el límite de altura, **no** la restauración de
  posición y foco.
- **Scroll principal, posición y foco conservados.** El propietario sigue siendo único
  (`main > div.flex-1.overflow-y-auto`, `App.tsx`), consultado con el mismo selector
  `'main .overflow-y-auto'` en las cuatro referencias de la vista. La posición se captura en el
  manejador que abre la ficha y se restaura al volver, con `preventScroll` para el foco.
  Comprobado en la validación real (V02 y V04).
- **Distribución adaptable del historial en tres escalones.** Rejilla de **tres columnas
  explícitas** hasta `2xl`:
  - base (< 1024 px): identidad `col-span-3` (fila 1); las tres métricas, una por columna
    (fila 2); acciones `col-span-3` (fila 3).
  - `lg` (1024–1535 px): identidad `col-span-2` y acciones en la columna 3 de la misma fila;
    las tres métricas una por columna debajo.
  - `2xl` (≥ 1536 px): cinco columnas, un hijo por columna, en una sola fila.

  El escalón intermedio va en `lg` y no en `md` porque los breakpoints de Tailwind miden el
  **viewport**, no el contenedor: la sidebar fija (`w-64`) más el padding de `App`
  (`p-4 lg:p-6 xl:p-8`) y el de la tarjeta restan ~296–320 px, de modo que con `md` no hay
  sitio para las acciones junto a la identidad.
- **Tipografía conforme al sistema de diseño.** Los `text-[11px]` del historial pasan a
  `text-xs` (12 px); los valores se mantienen en `text-sm` con `tabular-nums`. La compactación
  se logra por distribución, **no** reduciendo por debajo de los tamaños consolidados.
- **Diferenciación visual de recogida manual y automática.** La ruta de log manual y la carpeta
  vigilada se presentan como dos controles distintos y etiquetados (V01).
- **Guía rápida plegable y accesible.** `<details>` cerrado por defecto, contenido adaptable y
  operativo con Enter y Espacio (V05).
- **`SelectorDeGrupos` conservado sin modificaciones respecto a HEAD.** Se probó un ajuste
  local y se **revirtió**: el fichero es byte-idéntico a `21c07a5`
  (`git diff HEAD --quiet -- src/components/SelectorDeGrupos.tsx` → 0). Conserva `--bg`,
  `colorScheme: 'dark'` y el componente nativo.

### Correcciones F01–F05 y F01-A

- **F01 — distribución sin escalón declarado.** Una rejilla de cinco columnas atada a `xl:` se
  activaba cuando el hueco real no la admitía, y por debajo no había distribución declarada:
  cada hijo caía en su propia fila. Se sustituyó por tres escalones explícitos.
- **F02 — tamaños de letra fuera del sistema.** `text-[11px]` → `text-xs` en todo el historial.
- **F03 — uniformidad del selector.** `SelectorDeGrupos` revertido a HEAD (ver arriba).
- **F04 — guía en dos columnas estrechas.** `grid-cols-2` → `grid-cols-1 sm:grid-cols-2`.
- **F05 — cobertura.** Cinco pruebas nuevas sobre el mecanismo real: cuatro opciones en cada
  grupo (`setMangohudLogDuration` simulado), estado `Analizando…` deshabilitado, independencia
  bidireccional de rutas, guía dependiente de `<details>` y declaración de rejilla base. Se
  adaptó **un** localizador en `regresionesResiduales.test.tsx` (`article` → `('details,
  article')`) sin cambiar ninguna aserción.
- **F01-A — columnas implícitas (auditoría estática).** La fila declaraba **dos** columnas entre
  `md` y `2xl` mientras la identidad pedía `col-span-3`: el navegador creaba una columna
  implícita y las tres métricas no se repartían una por columna. Corregido con tres columnas
  explícitas en todos los escalones, posiciones de fila y columna declaradas y
  restablecimiento en `2xl`; comentario reescrito para describir las clases reales y aclarar
  que los breakpoints miden el viewport. Se amplió la prueba de distribución **existente** (sin
  duplicarla) para comprobar los tres escalones.
- **Corrección residual (esta consolidación).** Un comentario de JSX decía «desde `md`» para la
  posición intermedia de las acciones cuando las clases usan `lg`. Corregido **solo el
  comentario**: ni clases, ni lógica, ni JSX, ni pruebas.

### UX-01/UX-02 — el comando registrado, explícito y sin hover

**Diagnóstico.** El usuario observó que al llevar el ratón de «Prueba N» a «Copiar» el panel
desaparecía antes de poder pulsarlo. Causas acreditadas por lectura de código, en
`PruebaN.tsx` (byte-idéntico a `21c07a5`: **defecto preexistente, no regresión de 6.4.C**):

1. **Hueco físico de 6 px** entre el activador y el panel (`absolute top-full mt-1.5`) sin
   ningún puente: al cruzar ese espacio el puntero dejaba de estar sobre la raíz.
2. **`pointer-events-none` activo también con el ratón encima.** La visibilidad por hover era
   CSS (`group-hover`, `group-focus-within`) y no tocaba el estado de React, así que el botón
   «Copiar» quedaba inerte aunque se llegara a él. El clic sí funcionaba porque ponía
   `abierto = true` y retiraba la clase.
3. **Doble mecanismo de apertura** (CSS implícito + estado de clic), con `aria-expanded`
   reflejando sólo el clic.
4. **`role="tooltip"` sobre un panel con un botón** dentro: semántica inadecuada.

**Diseño aprobado.** Sustituir el tooltip implícito por un **disclosure** explícito:

- El número pasa a **texto informativo**, sin subrayado punteado ni interacción oculta.
- Botón **«Comando»** con icono `Terminal` y color de acción del tema. **Sustituye** al
  activador anterior: no añade una parada de Tab.
- Panel con `aria-expanded` y `aria-controls`; sin `role="tooltip"`.
- **Sólo** se abre con el botón: ni hover ni foco. Eliminadas las clases `group-hover` y
  `group-focus-within`, sin pseudo-elementos puente, temporizadores ni listeners de ratón
  nuevos.
- Cerrado, el panel **no está en el DOM**: no deja controles invisibles en el recorrido de Tab.
- Escape cierra y **devuelve el foco** al botón; clic exterior cierra; `Enter`/`Espacio` son
  la activación nativa.

**Consumidores.** `BenchmarksView` (historial) y `SavedComparisonDetail` (participantes) usan
el mismo componente, así que el patrón nuevo llega a los dos con un solo cambio. La variante
`compacto` de `DashboardView` no se tocó: sólo pinta el número, sin botón.

**Contratos de datos preservados.** Comando registrado original, procedencia y trazabilidad,
transformación para copiar sin prefijos de presentación (`Steam:` / `Comando:`), callback
`onCopy`, comandos largos, comillas y variables, «Comando no registrado» y variantes sin
botón «Copiar». Nada se reconstruye ni se infiere.

**Estado:** implementada, auditada y **validada en el equipo (11/11)**. Las 22/22 anteriores
siguen siendo válidas para el rediseño previamente auditado; estas 11/11 lo son para esta
interacción. **Acumulado: 33/33.**

### UX-03, UX-04 y UX-05 — compactación, índices y unificación de interruptores

**UX-03 — una sola fila de chips en `TarjetaAjuste`.** El chip de tipo («variable»,
«envoltorio», «argumento») vivía en una segunda fila junto al valor técnico, y cuando el título
ya era el valor —recomendaciones de hardware, `title === value`— esa fila quedaba con un único
chip diminuto: la línea «argumento / variable / envoltorio» que reportó el usuario. Ahora los
chips están en la primera línea con el nombre y el estado, y el valor técnico va en su propia
línea **solo si difiere** del nombre. Desaparece la fila residual y el `line-clamp-2` de la
descripción. `flex-wrap` deja que los chips caigan solos en ventanas estrechas.

**Procedencia de la etiqueta.** `paramSintetico` **deriva** el `kind` del texto para las
recomendaciones de motor y hardware; no lo lee del catálogo. Presentarlo como clasificación
acreditada era afirmar un dato no leído. Se resolvió **solo en presentación**, con una prop
explícita `tipoAcreditado` que los cuatro puntos sintéticos pasan en `false`. No se tocaron
`paramSintetico`, `kind`, `value` ni ninguna descripción. Se descartó reescribir `kind` a
`config` como mecanismo de ocultación: habría cambiado datos funcionales para un problema
visual. El fallback genérico «ajuste» se retira porque no distinguía nada.

**UX-04 — dos entradas «Proton» en el índice.** `sections` declaraba dos entradas con la
misma etiqueta y `id` distintos: el interruptor del modo (`sec-proton`) y la lista de
variables (`sec-proton-ajustes`). **No era duplicación de componente**, sino dos bloques
distintos con la misma palabra. Se renombraron las etiquetas a «Probar con Proton» y «Ajustes
de Proton», tomadas del `h3` de cada bloque. `id`, condiciones, destinos e
`IntersectionObserver` intactos; `SectionNav` no se tocó.

**UX-05 — indicador claro en todos los interruptores.** 6.2 había elegido un indicador oscuro
en activo y parcial porque el claro daba 2,27:1 sobre `--action`. Aquella medición era correcta
y sigue siéndolo, así que la solución no fue ignorarla: se introdujo un **carril propio del
interruptor** con más profundidad y se unificó el indicador claro.

**Tabla corregida.** La anterior usaba `#353D4D` como valor de `--border`, que **no es el
real**: `--border` es `#2A3347`. Todas las cifras de esta tabla son **cálculo** sobre los
valores de `index.css`, componiendo el alfa donde corresponde; **no son medición en pantalla**.

Fondos reales de los consumidores: `--surface` `#171D2A` (tarjetas de ajustes) y `--card`
`#1C2333`.

| Combinación | Fondo real | Contraste |
|---|---|---|
| Indicador `#E8EAF2` sobre carril violeta `#8B6BDF` | `#171D2A` | **3,32:1** |
| Indicador sobre carril del observador `#16836D` | `#171D2A` | **3,88:1** |
| Indicador sobre carril apagado `--border` `#2A3347` | `#171D2A` | **10,51:1** |
| Indicador sobre parcial (alfa 80 % → `#745BBB`) | `#171D2A` | **4,42:1** |
| Indicador sobre parcial (alfa 80 % → `#755DBD`) | `#1C2333` | **4,31:1** |
| Carril parcial vs su fondo | `#171D2A` | **3,18:1** |
| Carril parcial vs su fondo | `#1C2333` | **3,03:1** |
| *(descartado)* indicador sobre `--action` `#A78BFA` | `#171D2A` | 2,27:1 — por eso no se usa para interruptores |

El umbral aplicado es **3:1 de objeto gráfico** (WCAG 1.4.11), no 4,5:1 de texto. **No se
declara conformidad WCAG global.** `--action`, `--action-fg` y los colores de botones **no se
tocaron**.

**Corrección del parcial (hallazgo de la auditoría).** La primera implementación atenuaba el
parcial con `opacity-80` **en el botón entero**. Esa opacidad no distinguía carril de
indicador: atenuaba también el indicador y el anillo de foco, y los ratios publicados no
contemplaban esa composición. Ahora la atenuación va **en el alfa del propio carril**
(`--toggle-on-parcial: rgba(139, 107, 223, 0.8)`), así que el indicador y el anillo quedan
opacos y el carril conserva su tono atenuado. El parcial sigue distinguiéndose del activo
pleno (carril más claro, `aria-checked="mixed"`), y el tratamiento de `disabled` no cambia.

El 80 % se mantiene: al 60 % el carril caía a 2,27:1 frente al fondo y se desdibujaba.

Se reutilizó `Toggle.tsx` en las dos copias a mano (`OptimizeTab`, «Probar con Proton»;
`Sidebar`, «Observar procesos»), que además **no tenían `disabled` ni anillo de foco**. El
observador conserva su identidad verde mediante una prop `carrilActivo`; sus colores en
hexadecimal (`#38C9A3`, `#353D4D`) pasan a tokens. Callbacks, `aria-checked`, `role="switch"`
y nombres accesibles preservados. Consumidores verificados: `TarjetaAjuste`, `BenchmarksView`
y `LibraryView`.

**Estado:** implementadas; auditoría estática favorable en lo formal, con la corrección del
parcial ya aplicada. **Aprobación visual del usuario: UX-03, UX-05 y UX-06.** El estado
**parcial** queda como **N/A en validación visual** (solo reproducible duplicando a mano un
token del catálogo; no se provoca un comando artificial), con su cobertura automatizada
conservada. Los 33/33 no las cubrían; sí lo hacen las 7 funcionales adicionales.

### UX-06 — el valor técnico se lee

El valor que va al comando (`mangohud`, `PROTON_ENABLE_WAYLAND=1`) se pintaba con
`--text-dim`, el gris de lo secundario: era el dato más útil de la tarjeta y el que peor se
leía. Ahora usa un token semántico propio, **`--text-code: #8BCDB5`**, un verde suave.

Alcance deliberadamente estrecho: **solo el `<code>` del valor** en `TarjetaAjuste`. No se
aplica a todos los `<code>` de la aplicación, y **títulos, descripciones, etiquetas, estados y
advertencias conservan su color**. Tipografía: `text-xs` (12 px, escala del sistema, no un
`text-[11px]` suelto), `font-mono`, peso normal. Sin adornos: ni fondo, ni borde, ni botón de
copia. La condición `!valorRepetido` se conserva, así que el valor sigue sin duplicarse cuando
coincide con el título y no aparece una fila vacía.

Contrastes calculados: **9,23:1** sobre `--surface` `#171D2A` y **8,60:1** sobre `--card`
`#1C2333`.

**Estado:** implementada; **aprobación visual del usuario**.

### UX-04 — resolución definitiva: índice de accesos rápidos

**Diagnóstico cerrado con evidencia real.** El usuario aportó **dos capturas** tomadas después
de pulsar cada entrada Proton. Acreditan que:

- «Probar con Proton» desplaza correctamente a su bloque.
- «Ajustes de Proton» desplaza correctamente a su bloque.
- Las posiciones finales **son distintas y correctas**.
- La barra de navegación **sale de la zona visible** al desplazarse.

**No existe un defecto de desplazamiento.** La hipótesis anterior —que el usuario no percibiera
cambio porque el resaltado volvía a la entrada superior— describía un comportamiento real del
observer, comprobado con geometría simulada, pero **no era la causa del desplazamiento**. Ambas
entradas siempre llevaron a su bloque.

**Lo que explica la percepción — sin presentarlo como causa acreditada.** El único indicio de
posición era el resaltado, y la barra desaparece de la vista justo cuando el usuario se desplaza.
Un resaltado que no se puede ver no informa de nada. Esto es lo que sostiene la decisión de
diseño; **las capturas acreditan que el desplazamiento es correcto, no el motivo de la
percepción**. No se afirma una causa no medida.

**Decisión aprobada (opción B).** Convertir la barra de Juegos en un **índice de accesos
rápidos sin resaltado permanente**. Se conservan etiquetas, `id`, condiciones de aparición,
destinos, `scrollIntoView({ behavior: 'smooth', block: 'start' })`, los márgenes actuales, la
distribución adaptable, el hover, el foco visible y la activación por teclado.

**Implementación.** `SectionNav` acepta una prop opcional `resaltarActiva`, **`true` por
defecto**. Con `false`: estilo neutro en todas las entradas, sin `aria-current`, **sin crear
`IntersectionObserver`** y sin actualizar el estado activo al pulsar. `OptimizeTab` pasa
`resaltarActiva={false}`; **`CompatTab` no se tocó** y conserva el modo predeterminado.

Deliberadamente **no** se aplicaron: barra fija (`sticky`), `scroll-mt-20`, temporizadores,
guardias temporales ni listeners adicionales. Tampoco se rediseñó el algoritmo del observer
para otros consumidores.

**Validación real (usuario).** Juegos: las cuatro entradas tienen **apariencia neutra** y
llevan a su destino. Compatibilidad: **conserva el resaltado y el funcionamiento anterior**. Es
la cuarta de las comprobaciones finales.

**Estado:** implementado y **validado en el equipo**.

### UX-07 — acciones de Steam con nombres que dicen qué hacen

«Traer a Thoriapp» no decía de dónde, y «Copiar el de Thoriapp para pegar en Steam» describía
un recorrido en vez de la acción. Ahora:

- **«Importar desde Steam»** (icono `ArrowDownToLine`, descarga/importación).
- **«Copiar para pegar en Steam»** (icono `Copy`, el mismo que usa «Copiar comando»; antes
  llevaba `RefreshCw`, que sugería refrescar).

Conservados: callbacks, condiciones de aparición, procedencia del comando, contenido copiado
exacto, estados de disponibilidad, colores, jerarquía y el aviso **«Thoriapp no modifica Steam
por su cuenta»**. Los nombres accesibles son exactamente las etiquetas nuevas (los iconos van
como `aria-hidden`). Sin cambios en Rust ni en la lógica de importación o generación de
comando.

**Estado:** implementada, **auditada estáticamente por ChatGPT (favorable)** y **validada en el
equipo**: «Importar desde Steam» con texto correcto e importación funcional; «Copiar para pegar
en Steam» con texto, icono y contenido copiado correctos.

### Contratos funcionales preservados

- Guardado **transaccional** y variantes de `ResultadoDeGuardado` intactas; el desenlace lo
  decide Rust.
- **Independencia** de las rutas manual y automática, comprobada en ambas direcciones.
- **Retención** de 10 por juego y **numeración monótona** sin tocar.
- Identidad **acreditada/pendiente** sin cambios; `localconfig.vdf` sigue siendo de solo
  lectura.
- **Recogida automática global** gobernada por `App`; `BenchmarksView` sigue sin montar el
  vigilante.
- Comparaciones guardadas **independientes**; evaluación **explícita**, sin evaluación
  automática al seleccionar.
- **Detalle de solo lectura**; posición y foco restaurados al volver.
- `data-testid` y `aria-label` conservados.

### Evidencias por plano

- **Automatizado (ejecutado en esta intervención):** `npx tsc --noEmit` 0 · `npx vitest run`
  **1884 pruebas en 92 ficheros** · focalizadas: `OptimizeTab` **59**, `SectionNav` **14**,
  `TarjetaAjuste` **36**, `Sidebar` **19**, `Toggle` **18**, `BenchmarksView` **103**,
  `SavedComparisonDetail` **81**, `regresionesResiduales` **66**, `PruebaN` **19**,
  `LibraryView` **13**, `CompatTab` **5**, `AvisoSteamDesincronizado` **9**,
  `CommandBoxSteam` **9** · `npm run build` 0 · `git diff --check` 0. **Rust no se repitió
  localmente**: el alcance es exclusivamente frontend y documental; `src-tauri/`, IPC y
  dependencias no se tocaron.
  Las **15** pruebas nuevas respecto a las 1869 anteriores cubren el modo sin resaltado de
  `SectionNav` (10) y el índice de Juegos en `OptimizeTab` (5).
- **Auditoría estática:** aprobada por ChatGPT sobre `thoriapp-f6.4c-f01a-final.tar.gz`
  (SHA-256 `887012018ed541a4cda741db8e6ad54cbf29ec4296839f41f429f8db36f7e0e3`). De ella salió
  F01-A.
- **Validación real (CachyOS, comunicada por el usuario): 45/45.** 22/22 del rediseño, 11/11
  de UX-01/UX-02 (33/33 acumuladas), **7 funcionales** de UX-03 a UX-06, **1** de desplazamiento
  de Proton con dos capturas y **4 comprobaciones finales**: Juegos con las cuatro entradas
  neutras y con destino correcto; Compatibilidad con el resaltado y el funcionamiento anterior
  conservados; «Importar desde Steam» con texto correcto e importación funcional; «Copiar para
  pegar en Steam» con texto, icono y contenido copiado correctos. V01 formulario 4/4 · V02
  historial 6/6 (barra única, compacto maximizado, correcto a ~1200 y ~900 px, sin
  superposiciones) · V03 comparaciones 4/4 (selector integrado en el tema oscuro, opciones
  legibles, sin evaluación automática) · V04 navegación y accesibilidad 4/4 (detalle,
  recuperación de posición, Escape, foco visible sin atrapamiento) · V05 guía rápida 4/4
  (cerrada, apertura y cierre, contenido adaptable, Enter y Espacio).

### Limitaciones registradas

- **El índice sin resaltado está validado en el equipo.** Las pruebas acreditan además que no
  se emite `aria-current`, que no se crea `IntersectionObserver` y que el destino y los
  argumentos de scroll no cambian. La **apariencia neutra** y el destino correcto de las cuatro
  entradas los confirmó el usuario en pantalla, no las pruebas.
- **Las acciones de UX-07 están validadas en el equipo.** La auditoría fue estática; el texto,
  el icono, el contenido copiado y la importación los confirmó el usuario.
- **El estado parcial del interruptor no se valida visualmente (N/A).** Solo se alcanza
  duplicando a mano un token del catálogo en «Editar comando manualmente»; se decidió no
  provocar ese comando artificialmente. La cobertura automatizada se conserva.
- **Meseta de medición:** las 45 comprobaciones son las que el usuario ha comunicado. No se
  afirman fechas ni resultados de CI no medidos.
- **jsdom no aplica CSS**: las pruebas acreditan la **coherencia de las declaraciones** de
  rejilla, no el renderizado. Tampoco activa `<summary>` nativo. Ambas cosas las cubre la
  validación real, no las pruebas.
- **La detección simultánea de Eslabong (Heronite) y Tattoo Tycoon (Heroic)** sigue incompleta
  en ambos órdenes. Incidencia **aplazada** de 5.3, ajena a 6.4.C: no bloquea y no se declara
  resuelta.
- **Deuda de linter en el código de pruebas Rust**: no se ha ampliado.

### Mejoras futuras acordadas (fuera del alcance de 6.4.C, NO implementadas)

1. **Agrupar el historial de grabaciones por juego**, siguiendo el concepto visual de agrupación
   de Perfiles. Debe usar la **identidad acreditada por Rust**, nunca una agrupación basada
   exclusivamente en nombres.
2. **Estudiar una navegación por teclado más cómoda en historiales extensos**, aprovechando esa
   futura agrupación. Hoy todos los controles son accesibles con Tab y Shift+Tab y **no hay
   ningún defecto bloqueante demostrado**.
3. **Auditar el contenido y la vigencia de las recomendaciones de optimización**: que las
   recomendaciones sigan correspondiendo a ajustes existentes y a prácticas vigentes. No se ha
   hecho revisión de contenido.
4. **Revisar la terminología del riesgo** para que los términos empleados describan con
   precisión lo que se sabe y lo que no.
5. **Defecto estructural del observer de `SectionNav` en el modo con resaltado**, sin impacto
   real acreditado en Compatibilidad: el desempate `sort` por `top` elige la sección más alta
   visible, de modo que con dos bloques contiguos y un `scroll-mt` pequeño la marca puede
   volver a la anterior. Se documenta, **no se corrige**, para no cambiar el comportamiento de
   quien ya lo usa.

---

## 6.4.D — Benchmarks: datos, terminología y jerarquía (**implementación, validación real y auditoría aceptadas; pendiente de commit, push y CI final**)

**Estado:** implementación terminada. **Aceptada técnica, funcional y visualmente** por el
usuario y por ChatGPT. **No se declara cerrada oficialmente**: pendientes **commit selectivo y
push del usuario, CI verde, actualización externa de `THORIAPP_HANDOFF.md` y cierre oficial**.
**No se documenta CI verde: no hay evidencia de CI para este trabajo.** Base `1afb55a1`, versión
`1.2.0`.

**Ningún defecto bloqueante conocido dentro del alcance autorizado.** El guardado de resultados
grupales **no es una regresión de 6.4.D** (§«Guardado grupal»).

### Naturaleza del cambio

Intervención **exclusivamente de presentación y de terminología visible**, en el frontend. **No**
se tocaron Rust, IPC, persistencia, contratos, esquemas, metodología, umbrales, `MIN_RUNS`,
identidad de juegos, numeración de grabaciones, retención, snapshots, evaluación histórica,
selección explícita, recogida global, lógica de comparación, perfiles, biblioteca, formulario de
grabación, dependencias ni versión. **Rust sigue siendo la autoridad de la lógica de negocio**:
el rediseño consume lo que Rust decide y no reimplementa ninguna regla.

### Alcance ejecutado — resultados individuales

- **Jerarquía visual de métricas.** Las tres protagonistas y la fluidez dejan de compartir bloque
  con métricas secundarias; el bloque de secundarias pasa a llamarse «Métricas adicionales» para
  no repetir lo que ya se ve arriba.
- **Barras alineadas y series con color coherente.** La barra de cada métrica usa el mismo token
  de serie que su origen; el color **identifica la serie**, no el resultado.
- **Botón «Guardar comparación» compacto y centrado.** Deja de ocupar el ancho completo de la
  tarjeta; se centra con un ancho acotado, sin cambiar su texto, su estado ni su acción.
- **Cambios observados diferenciados de los veredictos.** En la tabla individual, la columna
  «Cambio observado» y la columna «Resultado» son conceptos distintos y así se rotulan. El
  **cambio observado** es **dirección descriptiva del número**, calculada con el
  `higherIsBetter` **que ya existía** en cada fila de `comparisonRows`; **no** es una evaluación.
  El **veredicto** sigue viniendo de Rust (`preferencia`).
- **Verde y rojo suaves, exclusivamente descriptivos, en la tabla individual.** Dos tokens
  nuevos (`--cambio-favorable` `#6EE7B7`, `--cambio-desfavorable` `#FCA5A5`) distinguen la
  **dirección** del cambio. **Los colores descriptivos no son evidencia de mejora estadística**
  ni un veredicto: la misma fila puede mostrar un cambio «favorable» y un resultado
  desfavorable, y eso es correcto. Se reservan para esta tabla; el resto de la app mantiene los
  colores de veredicto acreditados.
- **Dirección desconocida, cambio cero o no finito: neutro.** Si la orientación no está
  declarada, el cambio es `0` o no es finito, no se inventa dirección ni se pinta color. Ver
  **F02**.
- **Evaluación, advertencias, valores y metodología originales conservados.** El rediseño no
  recalcula ni reinterpreta nada: cambia la presentación de lo que Rust ya entregaba.

### Alcance ejecutado — resultados grupales

- **Medianas y diferencias observadas con mayor legibilidad**, e **intervalos visibles** en el
  criterio. Es presentación: no se reconstruye ningún intervalo ni se recalcula ninguna mediana.
- **Detalles del criterio desplegables y alineados.** El control «Ver/Ocultar detalle del
  criterio» se coloca bajo el nombre de la métrica, con `aria-expanded`/`aria-controls`,
  chevron y foco visible. Se eliminó una rejilla que reservaba una columna vacía con
  `aria-hidden`, que dejaba un hueco sin función.
- **Veredictos, limitaciones, descartes y advertencias conservados.** Sin cambios en la
  **evaluación grupal**: mismos criterios, mismos textos de limitación, mismos descartes.

### Alcance ejecutado — comparaciones

- **Renombrado visible de «Mis pruebas» a «Comparaciones».** La pantalla guarda comparaciones,
  no grabaciones. **El identificador interno de navegación se conserva**, de modo que enlaces,
  estado y restauración de posición siguen funcionando igual.
- **Listado centrado con `max-w-[61rem]`**, el mismo ancho que Perfiles: en un monitor grande la
  lista ya no se estira hasta el borde. En ventanas estrechas el contenido sigue siendo fluido.
- **Orden cronológico y fechas originales conservados.**
- **Acciones nativas independientes para abrir y eliminar.** Cada fila ofrece dos controles
  propios, alcanzables por separado con Tab. Implementado con controles nativos, no con
  `div role="button"` ni con listeners globales.
- **Textos de eliminación individual y colectiva coherentes** entre sí y con el nuevo nombre de
  la pantalla. **Sin cambios en los contratos de borrado**: quién puede borrar qué sigue
  decidiéndolo Rust; aquí solo cambian los textos.

### Alcance ejecutado — comparaciones guardadas

- **Eliminación de elementos competitivos redundantes** (medallas, halos y jerarquías de podio)
  para dejar el tono descriptivo que mantiene el resto de la app.
- **Métricas y barras alineadas.**
- **Códigos técnicos reconocibles como desplegable.** Un motivo de evaluación se presenta con
  su código **y** su explicación, no como una cadena opaca.
- **Gráficas con series plata y violeta** (`--serie-referencia`, `--serie-candidata`). Se
  retiraron los colores sueltos (`#38bdf8`, `#f59e0b`). **Verde y rojo quedan reservados a los
  veredictos acreditados**; el color de serie identifica la serie y nada más.
- **Marcadores de picos conservados**, incluidos los desplazamientos fuera de escala.
- **Configuración comparada sin títulos redundantes.** El título y el subtítulo ya visibles en
  el control de la vista no se repiten dentro de cada bloque.
- **Un único desplegable por configuración registrada.** Se retiró el envoltorio
  `ConfiguracionRegistrada`, que anidaba una tarjeta por configuración.
- **`soloRegistrado` explícito en ambas configuraciones históricas.** Es una corrección
  necesaria: sin ese flag, `InstantaneaCard` consulta la sesión viva (`sesion_de_benchmark`) al
  desplegar, y una comparación **guardada** mostraría estado actual en lugar de lo persistido.
  Con el flag, **no se consultan sesiones vivas desde esas configuraciones** y se lee solo lo
  guardado. Hay prueba que lo fija.
- **Evaluaciones originales conservadas**, y **comparaciones antiguas sin evaluación registrada
  conservadas como tales**: no se rellenan, no se reconstruyen con el estado actual y no se
  marcan como evaluadas.
- **Comandos exactos y procedencias preservados** (argumentos, orden, comillas y wrappers).

### Alcance ejecutado — detalle de grabación

- **Identidad y métricas principales con jerarquía clara**; **fluidez** visible sin desplegar.
- **Resumen metodológico accesible**: muestras analizadas y versión de metodología se leen con
  el bloque cerrado.
- **Métricas adicionales y percentiles organizados**; **configuración y trazabilidad
  accesibles**.
- **Distribución compacta de la información del equipo.** Ver **F01**.
- **Procedencias, valores y contexto histórico conservados.** Se distingue lo **declarado**, lo
  **inferido** y lo **observado**, y se mantiene la diferencia entre datos de la grabación y
  datos del análisis. Ningún campo ni procedencia se pierde al compactar.
- **Acceso desde historial y desde comparación guardada.**
- **Restauración de foco, posición y navegación** al volver, conservada.
- **Cabeceras desplegables con superficie pulsable completa.** Ver **F03**.
- **Hover coherente entre desplegables.** Ver **F04**.

### Hallazgos finales de auditoría

#### F01 — Distribución del equipo

La solución implementada usa **cuadrículas internas compactas** (`repeat(auto-fit,
minmax(15rem, 1fr))`) para los dos bloques de equipo, **en lugar de la distribución inicialmente
propuesta de ambos bloques en paralelo**. **Aceptada expresamente por el usuario mediante
validación visual.** No requiere modificaciones adicionales.

La procedencia común de un bloque se muestra **una vez** en su cabecera, y se sigue mostrando
por fila la excepción que no coincide. No se pierde ningún campo ni ninguna procedencia.

#### F02 — Orientación desconocida

Corrección **defensiva** en `BenchmarksView.tsx` (cálculo del cambio observado): una orientación
**no booleana** produce un cambio descriptivo **neutro**, en vez de deducir una dirección del
signo del número.

**Fallo reproducido antes de corregir** y prueba posterior superada. La prueba de regresión se
**corrigió** para usar cambios **finitos y distintos de cero, positivos y negativos**: la
anterior lo daba por bueno con `change: 0`, donde el neutro salía por otra rama y ocultaba el
defecto. No se eliminó ninguna aserción; se reforzó.

**Limitación declarada:** **no se ha demostrado que este supuesto sea alcanzable en
producción**, porque `comparisonRows.ts` declara `higherIsBetter` como `boolean` obligatorio. La
corrección se aplica por prudencia, no porque se haya observado el caso.

#### F03 — Superficie pulsable

El resumen de «Muestras y metodología» se pintaba en un `<p>` **fuera** del `<button>` que
gobierna el desplegable, así que pulsar el resumen no hacía nada: solo respondía la línea del
título.

Se integra como **segunda línea dentro del mismo botón**, que ahora cubre las dos líneas de la
cabecera. Se conservan `aria-expanded`, `aria-controls`, el contenido desplegado **fuera** del
botón (se puede seleccionar texto sin cerrar), el estado inicial plegado, la apertura por clic,
Enter y Espacio, y la apariencia de los bloques **sin** resumen. No se añadió un segundo botón,
ni `onClick` en la `section`, ni listeners globales, ni mediciones del DOM.

**Fallo reproducido antes de corregir.** **Seis pruebas añadidas**;
`DetalleGrabacion.test.tsx`: **60/60**. **Validación real posterior: 5/5.**

#### F04 — Coherencia del hover

`InstantaneaCard.tsx`: sustitución **exclusiva** de `hover:bg-[var(--bg)]` por
`hover:bg-[var(--card-hover)]` en el botón principal de «Configuración registrada».

**Causa:** `--bg` (`#0B0E15`) es **más oscuro** que el fondo de la tarjeta (`--surface`,
`#171D2A`), así que el hover oscurecía; los desplegables de `DetalleGrabacion` usan
`--card-hover` (`#222940`), que aclara.

**Consumidores revisados:** `BenchmarksView`, `DetalleGrabacion` y `SavedComparisonDetail`
(**ambos** participantes). Sin cambios funcionales. `InstantaneaCard.test.tsx`: **50/50**.
**Validación visual real confirmada por el usuario.**

**No se interviene en otros botones secundarios sin evidencia.** En particular,
`DetalleGrabacion.tsx:675` conserva `hover:bg-[var(--bg)]`: es un botón secundario con borde y
fondo propios, no una cabecera desplegable, y no se ha acreditado defecto alguno.

### Guardado grupal (posible funcionalidad futura, **NO implementada ni asignada**)

El usuario observó que **no aparece botón de guardado para resultados grupales**. La integración
actual ofrece guardado **en la rama individual**.

**No se considera una regresión de 6.4.D.** Se registra como **posible funcionalidad futura**,
que **requeriría un diagnóstico específico de contratos y persistencia** (qué se guardaría, con
qué identidad y en qué formato versionado). **No se implementa ni se asigna automáticamente a
ninguna fase.**

### Evidencias reales

Rondas **independientes**; **no se suman** porque comprueban cosas distintas y algunas se
solapan.

- **Validación inicial:** **19 superadas**, **1 no aplicable**, **16 pendientes** en aquel
  momento.
- **Validación visual posterior: 8/8** — (1) distribución de datos del equipo y MangoHud;
  (2) colores descriptivos; (3) botón «Guardar comparación»; (4) alineación del criterio
  grupal; (5) códigos técnicos; (6) «Configuración registrada» con un clic; (7) gráficas
  plata/violeta; (8) configuración comparada sin títulos duplicados.
- **Validación funcional final: 21/21** tras resolver F03 — comparaciones individuales y
  grupales 4/4; listado de Comparaciones 4/4; comparaciones guardadas 5/5; detalle de grabación
  4/4; adaptación y accesibilidad 4/4. Confirmados expresamente: cerrar resultado y volver a
  comparar; conservación de métricas, advertencias y veredictos; desplegables del criterio
  grupal; guardado individual de comparación; orden y fechas; navegación Tab independiente para
  abrir y eliminar; cancelación de borrado individual y colectivo; evaluación histórica moderna
  conservada; comparación antigua sin evaluación registrada; apertura independiente de
  configuraciones; visualización y copia de comandos; gráficas avanzadas y sus modos; métricas
  adicionales y percentiles; configuración, trazabilidad y notas; acceso desde ambos contextos;
  volver y Escape, foco y posición; ventana maximizada; ventana de ~1200 px; ventana de ~900 px;
  foco visible y uso mediante teclado.
- **Validación real de F03: 5/5** — pulsar el título abre; pulsar el resumen abre y cierra;
  foco y hover abarcan toda la cabecera; pulsar o seleccionar texto del contenido no cierra el
  bloque; los demás desplegables conservan su funcionamiento.
- **Validación real de F04:** confirmada — «Configuración registrada» **aclara** su fondo al
  pasar el ratón, de forma coherente con los demás desplegables.

**En los borrados se validó la cancelación, no se ejecutaron borrados reales.** **No se
guardaron comparaciones grupales.** **No se declara conformidad WCAG global**: la validación
cubre foco visible y uso con teclado, no una auditoría de accesibilidad completa.

Limitación de método vigente: **jsdom no aplica CSS**, así que los colores, el contraste, las
dimensiones y la alineación **no quedan acreditados** por las pruebas; eso lo cubren las
capturas y la validación visual en WebKitGTK.

### Evidencias automatizadas

**Última suite completa, posterior a F03:**

- **1939 pruebas frontend en 92 archivos**, `npx vitest run` exit 0. Incremento de **55**
  pruebas desde las **1884** de 6.4.C.
- `BenchmarksView.test.tsx`: **113/113** tras F02. `DetalleGrabacion.test.tsx`: **60/60** tras
  F03.
- `npx tsc --noEmit` exit 0 · `npm run build` exit 0 · `git diff --check` exit 0.

**Validación focalizada posterior a F04:**

- `npx tsc --noEmit` exit 0 · `InstantaneaCard.test.tsx` **50/50** exit 0 · `npm run build`
  exit 0 · `git diff --check` exit 0.

**La suite completa no se repitió después de F04**, por tratarse de una única clase CSS. **Las
1939 pruebas corresponden al estado posterior a F03, no al posterior a F04.** Ninguna de estas
cifras procede de una ejecución independiente de ChatGPT.

### Límites y decisiones conservadas

- **Rust es la autoridad** de la lógica de negocio: el frontend presenta y pide, no decide.
- **Sin cambios** en Rust, IPC, persistencia, contratos, metodología, umbrales, dependencias ni
  versión.
- **H4/groupRows**: **no se interviene.** Se evaluó y se **rechazó como defecto**; es
  non-bloqueante.
- **H2 residual del selector** (`#38bdf8` en la UI de selección de `BenchmarksView`): **fuera
  del alcance** de 6.4.D.
- **Deudas previamente aceptadas: conservadas**, no reabiertas.
- **No se reabren fases anteriores y no se inicia 6.5.** Sin refactorizaciones.

---

## 5.4.3 — Validez estadística (**en curso: A, B.1–B.4 y C.1.A–C.1.D cerradas; C–F pendientes**)

Objetivo: comprobar si las decisiones estadísticas de comparación de grupos y de benchmarks
están justificadas, o si el motor decide con márgenes y umbrales que nadie ha validado.

### 5.4.3.A — Auditoría estadística (**cerrada técnicamente**)

Auditoría **de solo lectura**, sin cambios de código de producción. Produjo el inventario de
hallazgos H1–H13 que guía los bloques siguientes. Los que quedan abiertos están registrados
como hallazgos, **no** como defectos corregidos.

| ID | Hallazgo | Gravedad |
|---|---|---|
| H1 | El intervalo de confianza **es** el veredicto, y `MIN_RUNS = 3` no tiene validación | Alta |
| H2 | El 1 % low se declara elegible sin criterio de estabilidad | Alta |
| H3 | No se comprueba el hardware en el veredicto individual | Alta — **cerrado en C.1.C**
(`da5c598`); véase «5.4.3.C.1.C» |
| H13 | `pct_change` es **asimétrica** (+100 % vs −50 %) mientras los márgenes son simétricos | Alta |
| H4 | El margen individual usa ruido **intragrabación** como si fuera entregrabaciones | Media |
| H5 | La frontera de 9500 muestras para el **0,1 % low** no está justificada | Media |
| H6 | `ApoyoDePercentil` no alimenta la elegibilidad | Media |
| H10 | `low01Reliability` en TypeScript está **muerto**; 10000 frente a 9500 | Media |
| H11a | La versión de metodología no cubre las reglas de decisión | Media |
| H11b | El contrato IPC no está versionado | Media |
| H8 | `total_frames` es un nombre engañoso | Baja |
| H12 | `_summary.csv` frente a `avg_fps` | Baja |

Hallazgos **retirados** tras revisión crítica: H7 y cuatro sub-afirmaciones de A.2. H13 se
matizó: la asimetría es una propiedad matemática real, pero «ningún par de efectos es
opuesto» era **falso** (±50 % sí lo son); lo que falta es **simetría general**, no que todo
par carezca de opuesto. Una asimetría matemática **no** demuestra por sí sola que los
márgenes actuales sean incorrectos: eso lo decide la evaluación experimental.

### 5.4.3.B.1 — Infraestructura experimental y validación matemática (**cerrada**)

Sin cambios de producción salvo una corrección de compilación preexistente. **No** se han
ejecutado experimentos masivos: la matriz de B1 **no se ha corrido**.

**Qué se construyó** (`stats/stats_b3.rs`, `stats/infra_experimental.rs`, ambos
`#[cfg(test)]`; `src-tauri` es un *crate* binario, así que `tests/`/`benches/` no pueden
importar funciones privadas):

- **Identidad de celda inequívoca**: `IdDeCelda` con clave=valor separada por `|`, con
  escapes (`\\`, `\p`, `\e`) para que la codificación no colisione.
- **Semillas reproducibles**: semilla maestra + derivación determinista por celda, con
  **FNV-1a propio**. `DefaultHasher` **no** es estable entre ejecuciones y no sirve aquí.
- **Resultados versionados** con dos constantes separadas (`VERSION_INFRAESTRUCTURA`,
  `VERSION_METODOLOGIA_EXPERIMENTAL`): cambiar el formato no invalida resultados de otra
  metodología. La reanudación **rechaza** configuración, metodología o versión incompatibles.
- **Procedencia** registrada: commit, árbol sucio, huella del código y versión de `rustc`.
  La huella **incluye los ficheros sin seguimiento**, así que no depende solo del commit.
- **Límites** de celdas, de tiempo y de comparaciones. El de comparaciones se consulta
  **dentro** de la celda (`Control::permitir`), y el resumen declara el exceso temporal.
- **Resultados estructurados** en TSV, con marca de fin de registro y `sync_all` por celda:
  los resultados parciales sobreviven a una interrupción.
- **Reanudación** que no repite celdas completadas ni las duplica.

**Validación matemática (B3) con oráculo independiente.** 12 pruebas comparan el motor de
producción contra un enumerador exhaustivo del espacio completo, no contra una réplica de la
misma fórmula. Resultados destacados:

- Mediana bootstrap con n=3: exactamente **7/27, 13/27, 7/27**.
- El intervalo de producción coincide con el oráculo exacto hasta **6 decimales**
  (`bajo=0.000000 alto=13.793103`), con tolerancia del 5 % del **rango real** (≈0,69 puntos),
  por debajo del hueco discreto más pequeño. La tolerancia se fijó sobre el soporte real
  (0…13,79 %, 9 valores discretos), **no** sobre un ±250 supuesto.
- Con dos grupos el soporte **colapsa a 7 valores, no 9**.
- `percentile` interpola: P50 de [10, 20] = 15,0, que no es un valor observado.
- Se respeta `MIN_RUNS`: n=1 y n=2 dan insuficiencia y **no** intervalo.

**Interrupción externa.** `i17` lanza el binario de pruebas como proceso **hijo**, espera a
que escriba ≥2 celdas, lo mata con `SIGKILL` y verifica que lo escrito sobrevive, que al
relanzar solo se ejecuta lo que faltaba y que el total es el esperado: **ni pérdida ni
duplicado**.

**Recuperación del último registro incompleto.** Una escritura cortada deja la última línea
sin marca de fin. Se elige **recuperación explícita** frente a escritura atómica por
temporal+renombrado, porque el fichero es *append-only* y renombrar por celda reescribiría el
fichero entero en cada adición. La recuperación es **de lectura** sobre el original:

- Las celdas anteriores **siguen siendo válidas** y se conservan.
- La celda a medio escribir **no** cuenta como completada.
- El registro dañado se conserva como **evidencia** en `<fichero>.danado`, en modo *append*
  (varias recuperaciones se acumulan en vez de sobrescribirse).
- Un registro roto **en medio** del fichero sigue siendo **corrupción** y se rechaza
  (`i18`): aceptarlo ocultaría pérdida de datos. Las comprobaciones de corrupción previas
  **no** se han debilitado.
- `asegurar_fin_de_linea` evita que un `append` se **pegue** a una última línea sin salto y
  produzca una línea híbrida. Fue un defecto real encontrado por las pruebas, no previsto.

**Ruta persistente verificada.** `THORIAPP_EXPERIMENTOS_DIR` se ejercitó con una tarea
ficticia pequeña sobre el volumen de Docker (`/workspace/experimentos-persistentes-b1`),
comprobando escritura, cierre, reapertura desde disco y reanudación. Control negativo: la
misma prueba **falla** con `/tmp` y pasa con el volumen, así que valida la ruta en lugar de
omitirse en silencio. Fuera del repositorio Git, fuera de los datos reales de Thoriapp y de
`/tmp`.

**Corrección preexistente de `engine.rs`.** `engine_es_conocido` estaba bajo
`#[cfg(debug_assertions)]` pero la invocaba una prueba, así que `cargo test --release` **no
compilaba** en `HEAD` limpio. Corrección mínima:
`#[cfg(any(debug_assertions, test))]`. El bloque de aviso de producción sigue bajo
`debug_assertions`, de modo que el comportamiento del binario no cambia; verificado además
con `nm`, que **no encuentra** el símbolo en el binario release. Es deuda **preexistente e
independiente de la metodología estadística**.

**Piloto de coste (release real).** 350 comparaciones, 50 por tamaño (n = 3, 4, 5, 8, 10, 20,
30), un trabajador: **0,433 s**, ≈808 comparaciones/s, y **≈13×** más rápido que debug
(0,433 s frente a 5,637 s). Es una **aceleración observada**; no se ha aislado su causa, y
atribuirla a la ordenación sería una hipótesis no verificada.

**Estimación de coste:** **0,61 h** para la matriz básica de B1 (51 celdas por tamaño × 5000
repeticiones sobre 7 tamaños). Es una **extrapolación** a partir de los microsegundos medidos
por comparación, **no una duración medida**. B2, B8 y B9 **no** se extrapolan: sus celdas no
están definidas y se desconoce cuánto cómputo reutilizan.

**31 pruebas nuevas:** 12 de validación matemática (`stats_b3.rs`) y 19 de infraestructura
(`infra_experimental.rs`, i01–i19 más un auxiliar ignorado).

### Limitaciones de 5.4.3 (declaradas, no garantías)

- **La metodología estadística no está validada.** B.1 solo construye el instrumento y
  verifica su aritmética. No hay experimentos masivos ni validación con **juegos reales**.
- Los hallazgos de 5.4.3.A siguen **abiertos**: no se ha cambiado ninguna fórmula, umbral,
  criterio de elegibilidad ni veredicto.
- B1 se estima a partir de mediciones puntuales en un contenedor, **un solo núcleo**. No hay
  datos de escalado paralelo y la contribución de la distribución de los datos al coste no
  se ha aislado.
- El coste medido **no** representa el equipo del usuario: Docker no tiene acceso al hardware
  del anfitrión.
- `sync_all` más marca de fin **detectan** una escritura cortada; no la previenen. **No** se
  promete nada ante cortes de energía: solo se ha ejercitado `SIGKILL` sobre el proceso, no
  `SIGTERM` ni un corte del sistema.
- Los **53 avisos de Clippy** con `--tests` son deuda preexistente **aceptada** en este
  bloque: no se corrigieron y no bloquean, porque el CI usa `--bins`.
- **Los criterios operativos de aceptación** de cada bloque experimental se fijarán **antes**
  de ejecutarlo y no se ajustarán a posteriori. Para los veredictos de mejora o
  empeoramiento, un efecto verdadero **exactamente igual al margen** pertenece a la frontera
  que no justifica una conclusión estricta más allá del margen. Esa clasificación es
  **independiente** de la cobertura del intervalo y de la tasa de falsos positivos bajo
  igualdad: son cantidades distintas y no se sustituyen entre sí.

## 5.4.3.B.2 — Experimentación masiva (**cerrada**)

Cierre del bloque experimental. **Termina la experimentación de B.2**; los experimentos
masivos no se extienden a nuevas celdas ni se regeneran los definitivos. La verificación
local completa ha pasado (§ *Verificación final*): **B.2 está validada** y pendiente de
commit y de pasar el CI. Las decisiones de producto (fórmulas, márgenes, umbrales,
elegibilidad) **no** se toman aquí: quedan para la fase D.

### Evidencia definitiva

Todo es sintético (fixtures generados por el laboratorio), no mediciones de juegos reales.
Los TSV viven fuera del repositorio, en el volumen persistente.

| Bloque | SHA-256 | Contenido | Aprovechable |
|---|---|---|---|
| B4 | `71dc8e0c…40cd0` | 24 celdas, 46.001 réplicas, 296.005.000 filas, pico 8.024 KiB | Sí |
| B5 | `f3d03054…1a8fc` | 22 celdas, 42.001 réplicas, 656.209.500 filas, pico 10.548 KiB | Sí |
| B6 | `9c7aa04a…9dc0d8` | 10 celdas, 20.000 réplicas, 370.898.000 filas, pico 10.680 KiB | Sí |
| Veredictos V2 | `471b9066…52c69` | 9 celdas, 16.001 evaluaciones, 304.018.999 filas | **Sustituida** para V2 |
| V2 corregido | `48063de9…8ace` | 2000 evaluaciones, 38.000.000 filas, 3,38 s | Sí, definitiva |

**El V8 definitivo histórico y el de B.2.e.4 no son la misma cosa.** En el V8 de la corrida
definitiva, el campo `elegibilidad_01_codigo` se emitía con una semántica que **no**
distinguía los motivos y podía leerse como elegible donde la evaluación no lo era: es un
**campo incorrecto**, no un resultado estadístico incorrecto. Los recuentos de
`elegibilidad_01_elegibles` / `no_elegibles` de esa corrida siguen siendo válidos; el que no
es reutilizable es el código agregado. En B.2.e.4 el mismo campo ya es un código **de celda**
(0 = todas elegibles, 1 = alguna no elegible, 2 = alguna sin apoyo constatable, 3 = no
evaluada) y coincide con los recuentos. El nombre engaña en ambos; el valor solo es válido
en B.2.e.4.

Ruta de v2 definitiva y veredictos:
`/workspace/experimentos-persistentes-b1-definitiva-v2/b2d/definitiva/`.
Ruta de V2 corregido:
`/workspace/experimentos-persistentes-b1-v2-corregida-b2e5/b2d/v2-definitivo-b2e5/v2-definitivo.tsv`,
con su `CRITERIO-PREVIO.md` y `MANIFIESTO-AUXILIAR.md` en el directorio padre.

**Conservar los hashes no equivale a declarar los datos válidos.** La clasificación es
campo a campo (§ *Clasificación de la evidencia*).

### Metodología y procedencia

Semilla maestra `1110270976`; semilla de celda por FNV-1a sobre (clave, valor); semilla de
serie mezclando **réplica y lado**; semilla de sesión mezclando **propósito** en la entrada
de la función, no con `XOR` posterior. Huella de código y commit se escriben en la cabecera
de cada TSV junto a `arbol_sucio`.

### Bases lógicas frente a generaciones físicas

Cuatro conceptos que **no** se suman entre sí, y que antes se confundían en un solo nombre:

- **Base lógica**: realización independiente del diseño. En una celda emparejada hay **una**
  por réplica aunque se materialice dos veces.
- **Generación física**: invocación real al generador. **Siempre dos por réplica**, un lado
  cada una.
- **Regeneración intencionada**: la misma semilla usada a propósito para producir el lado
  «después» de una base ya generada. **No** es una colisión accidental.
- **Reutilización real de datos**: filas que ya existían y no se vuelven a generar (los
  prefijos).

En B.2.e.4 (matriz reducida): **65 bases lógicas y 74 generaciones físicas**; 2001
regeneraciones intencionadas (V7 2000 + V8 determinista 1) y 12.000 prefijos reutilizados.
Las colisiones accidentales de estado de semilla fueron **0**.

Los campos `conta_bases_logicas`, `conta_generaciones_fisicas`,
`conta_regeneraciones_intencionadas` y `conta_reutilizacion_datos` los emite el ejecutor.
`conta_realizaciones_base` se conserva como alias de bases lógicas.

### Clasificación de la evidencia

- **Aprovechable**: B4, B5, B6 y las celdas V1, V3–V8 de los veredictos definitivos. Sus
  resultados estadísticos son correctos.
- **Aprovechable con reservas**: en B.2.e.4, el campo `conta_realizaciones_base` de las
  celdas emparejadas (V7, V8 determinista) — el **valor** era correcto, la **etiqueta**
  («no genera una segunda») no. Corregida la etiqueta, no el dato.
- **Sustituida por evidencia corregida**: V2. La ejecución definitiva anterior derivaba los
  dos factores de sesión con `XOR` y quedaban acoplados; daba SD 5,5695 %. Se sustituye por
  el V2 corregido.
- **No reutilizable en campos concretos**: la enumeración de estados de semilla previa a
  B.2.e.5 **omitía el flujo regenerado**, así que una colisión real en el lado «después» de
  una celda emparejada habría pasado inadvertida. El recuento de flujos de B4/B5/B6 no
  cambia; lo que cambia es la cobertura de la comprobación.
- **Consumo histórico desconocido**: el gasto sintético de las pruebas de B.2 ejecutadas
  antes de B.2.e.3 **no** es reconstruible: los registros no se conservaron y el tamaño no
  se deduce del código con fiabilidad. No se declara «cero».

### Conclusiones estadísticas

Hipótesis originales **conservadas sin cambios de estado**:

- **H2** (alta): el 1 % low se declara elegible **sin** criterio propio de estabilidad. La
  regla vigente es de tamaño de muestra; sigue sin validarse estadísticamente.
- **H4** (media): el margen individual usa ruido **intragrabación** como si fuera
  entregrabaciones. El experimento caracteriza el estimador; **no** demuestra que la
  sustitución sea correcta.
- **H5** (media): la frontera de 9500 muestras es **operativa**, no un mínimo estadístico
  validado. Pertenecer a la frontera no equivale a validez estadística.
- **H6** (media): el soporte nominal (cuántas muestras hay) **no** es información estadística
  efectiva. Se extiende a las muestras descartadas.

**V2 corregido** (escenario nulo sintético: efecto verdadero 0 %, sigma de sesión 0,03,
2000 evaluaciones de 9500 muestras por lado):

| Métrica | Media | SD observada | SD teórica |
|---|---|---|---|
| `avg_fps` | +0,0272 % | **4,2098 %** | 4,2484 % |
| `fps_1_percent_low` | +0,0290 % | 4,2212 % | 4,2484 % |
| `fps_0_1_percent_low` | +0,0270 % | 4,2231 % | 4,2484 % |

Veredictos: **280 mejora, 248 empeora, 1472 sin_cambio, 0 mixto**. Es decir,
**528 de 2000 son direccionales** aunque el efecto verdadero es nulo.

**Qué no se puede concluir de esto:** el 26,4 % **no** es una tasa universal de falsos
positivos en juegos reales; depende del margen, del ruido y del escenario sintético. Una SD
compatible **no demuestra independencia estadística**: solo es coherente con el modelo.

**V2 mide sensibilidad a la variabilidad entre sesiones**, no la insuficiencia del umbral de
9500 muestras. La celda usa 9500 muestras por lado por estar en la frontera operativa, pero
la dispersión que mide (SD ≈ 4,2 %) proviene de los factores de sesión, no del tamaño de
muestra. Un experimento que aislara el efecto del umbral tendría que variar `n` manteniendo
el resto fijo, y eso **no** se ha hecho: **H5 sigue abierta por falta de evidencia directa**,
no porque V2 la contradiga.

Quedan sin decidir, a propósito, los cambios de fórmula, margen, umbral y elegibilidad.

### Limitaciones declaradas

- Toda la evidencia es **sintética**. No valida la detección con juegos reales.
- La tolerancia de **tres errores estándar** sobre la SD es una regla **aproximada**, no un
  intervalo exacto: supone normalidad asintótica de la SD estimada y que la incertidumbre
  dominante es la de Monte Carlo. Con N=2000 es razonable, pero no es una garantía.
- **Referencias simuladas frente a poblacionales en B6.** Hay dos cosas distintas: la
  referencia simulada (realizaciones generadas con semilla propia, disponibles para picos y
  ráfagas) y la referencia poblacional analítica (forma cerrada, **ausente** para picos y
  ráfagas). Cuando B6 declara `referencia_cuantil_disponible = 0` significa «no existe forma
  cerrada», **no** «la cobertura observada es cero». Cobertura no aplicable y cobertura
  medida igual a cero son estados distintos y no se representan igual.
- La convergencia de la SD con la teoría es una comprobación de **integración**, no de
  independencia ni de precisión del estimador en producción.
- Cobertura de escenarios **no estacionarios** limitada: las familias con tendencia y los
  cambios de régimen están representados, pero no se ha barrido su espacio de parámetros.
- `conta_unidad` es una etiqueta numérica sin validación cruzada en el lector.
- El código se ejecutó con `arbol_sucio` verdadero en algunas corridas; la reproducibilidad
  depende de que el árbol no cambie.

### Verificación final

Una sola ejecución de cada suite, secuencial, sin `--skip` y sin ejecutar los tests
ignorados.

| Comprobación | Resultado |
|---|---|
| `cargo test --locked --bins -- --test-threads=1` | **1340 pasan, 0 fallan, 9 ignorados** (15,45 s) |
| `cargo clippy --locked --bins -- -D warnings` | Limpio, exit 0 |
| `cargo audit --file Cargo.lock` | Exit 0; los **3 avisos preexistentes** (`chrono`, `proc-macro-error`, `glib`), sin exclusiones |
| `npx vitest run` | **1253 tests, 82 archivos**, todos pasan (11,31 s) |
| `npx tsc --noEmit` | Limpio |
| `npm run build` | Genera `dist/` |
| `npm audit --omit=dev` | 0 vulnerabilidades |
| `git diff --check` | Limpio |

Los dos tests de integración portables —`integracion_b5_controles_reducidos_persisten_y_se_releen`
e `integracion_b6_controles_reducidos_persisten_y_se_releen`— **pasan dentro de la suite**
completa. Ambos usan un directorio temporal aislado por proceso en lugar de rutas absolutas
del entorno, de modo que ya no pueden reanudar desde un TSV histórico y dar por bueno un
resultado sin generar nada.

**Corrección del presupuesto local de B6.** Al ejecutar el test B6 contra un directorio
limpio por primera vez, afloró que solo se persistían 4 de sus 6 celdas. La causa no era el
cálculo sino el presupuesto: `Control` es **global** a la ejecución y cada serie de
referencia simulada consume una unidad, con `SERIES_DE_REFERENCIA_POR_CELDA = 200`.
`b6-picos-k25` y `b6-rafagas` necesitan 201 unidades cada una (1 de inicio + 200 de
referencia). Con `max_comparaciones = 200` la quinta celda agotaba el presupuesto, la
referencia quedaba incompleta y la celda se descartaba como incompleta. El test ahora fija
un presupuesto **local** de 406 (6 inicios + 200 + 200) sin tocar `limites_de_comprobacion`,
sin reducir las referencias y sin marcar el test como ignorado; además comprueba de forma
explícita que las 6 celdas se persisten antes de mirar ninguna métrica.

**Desviación documentada.** El test dirigido de B6 se ejecutó **tres veces** en lugar de
una: las dos primeras fallaron por defectos del propio código de la comprobación (una
aserción que comparaba claves `IdDeCelda` con ids cortos, y un proceso interrumpido antes de
arrancar), no por el ejecutor. La corrida válida es la tercera. Se registra como desviación
del procedimiento, no como cumplimiento de la autorización de ejecución única.

**Consumo sintético.** La suite completa consume **≈5,43 M de filas** estimadas, de las que
≈3,99 M corresponden al test B6 (3,8 M son las 400 series de referencia de picos y ráfagas).
El consumo histórico anterior a B.2.e.3 sigue siendo **desconocido** y no se declara cero.

**Integridad.** Los SHA-256 de la evidencia histórica se verificaron tras la verificación y
coinciden con los registrados: B4 `71dc8e0c…`, B5 `f3d03054…`, B6 `9c7aa04a…`, veredictos
`471b9066…`, v1 `eb1e90e0…`, B.2.e.4 (`b5` `bc2e10c3…`, `veredictos` `92d97c8f…`) y V2
corregido `48063de9…`. Las pruebas no escribieron en esos directorios.

## 5.4.3.B.3–B.4 — Experimentación definitiva y consolidación (**ejecutada; documentada**)

Cinco bloques sintéticos ejecutados **una sola vez** cada uno, con evidencia persistente
fuera del repositorio, y una consolidación **de solo lectura**. **La metodología estadística
sigue sin validar con juegos reales**: estos resultados miden el motor con fixtures, no el
comportamiento del equipo del usuario.

Detalle completo —diseño, huellas, contabilidad, cifras corregidas, integración de B.2,
matriz de hallazgos, limitaciones, candidatos no aprobados y propuesta escalonada de
validación real— en **`docs/evidencia-estadistica-b3-b4.md`**.

**Contabilidad definitiva (separada del consumo histórico):** 507 celdas, 1.935.000 réplicas,
2.070.000 llamadas, 10.350.000.000 iteraciones bootstrap, 45.100.000 grabaciones,
47.680.000 escalares, 2.808,34 s. El presupuesto escalar histórico (límite 5.000) fue
**excedido** en B.3.c.3 (≈81.798, 16,4×) y está aceptado; no se suma a la definitiva.

**Resultados corregidos que importan:**
- Las falsas conclusiones se recuentan con **un margen y sus propios recuentos**: M3 sobre
  `avg_*`, M8 sobre `pct_*`. Con esa separación, M8 es **menor** que M3 en todas las filas
  (n=3: 3,72 % frente a 6,18 %; n=30: 0,49 % frente a 1,18 %).
- Los errores direccionales se restringen a `|efecto| > margen`: incondicionales **≤0,92 %**
  e **inferiores al 1 %** en todos los tamaños, y **del orden del 0,25 % o menos** con el
  margen de percentiles (máximo agregado por tamaño ≈**0,248 %**). El motor rara vez se
  equivoca de dirección; su coste está en los veredictos que no emite.
- **n=5 no es óptimo ni n=3 es defendible como decisión aprobada.** n=5 reduce las falsas
  conclusiones (M3: 6,18 % → 1,62 %) pero presenta **menor potencia agregada** en este diseño
  (M3: 22,04 % → 18,42 %; M8: 28,95 % → 25,51 %). Es un candidato prometedor, nada más.
- La **frontera** (`|efecto| = margen`) es la categoría con más falsas conclusiones en ambos
  márgenes, pero los veredictos son **direccionalmente correctos**. Es una cuestión de política
  de margen, no un defecto demostrado del criterio.
- **B9-C**: el 100 % de las conclusiones bilaterales invierte el signo correctamente, sin
  contradicciones direccionales. El residuo de inversión es 0,0 **a la precisión persistida**,
  lo que no demuestra invertibilidad exacta de todo el motor.
- **B5**: la variabilidad **entre sesiones** (σ=0,1 → 4,12 FPS, **8,02 %** relativo) domina
  sobre cualquier error intragrabación (<0,5 %) y no se reduce alargando la grabación.
- **V7**: un deterioro de cola sin cambio poblacional del FPS medio se declara `empeora` en
  **ese escenario sintético** (2.000/2.000), no como probabilidad universal.
- **V2 corregido**: 528/2000 (26,4 %) direccionales bajo efecto poblacional nulo. Su media del
  cambio (+3,91 %) y su desviación estándar (4,21 %) son cantidades distintas.

**Ninguna decisión de producto se ha tomado aquí.** `MIN_RUNS`, márgenes, elegibilidad y
veredictos quedan **como están**; los cambios son candidatos no aprobados.

> **Estado de H3 (actualizado en la consolidación).** Cuando se ejecutó B.3–B.4, H3 seguía
> abierto y se declaró bloqueante: este bloque experimental **no** podía resolverlo. Se
> resolvió después, de forma independiente, en **C.1.C** (`da5c598`, CI verde); el gate de
> comparabilidad de hardware está documentado en «5.4.3.C.1.C». La declaración anterior se
> conserva como registro histórico del estado en que se cerró B.3–B.4, no como estado vigente.

## 5.4.3.C.1.D.1.B — Guardado transaccional, sesiones y concurrencia (**cerrada**, `e9363b0`, CI verde)

Bloque de fiabilidad de la **persistencia de benchmarks** y del **observador de sesiones**.
Implementación, auditoría técnica y validación real terminadas; commit `e9363b0` con **CI verde**
acreditado por el usuario. No se ha modificado la versión (v1.2.0) ni ningún formato persistido.

### Guardado transaccional de benchmarks

- **Rust es la autoridad del resultado.** El guardado devuelve `ResultadoDeGuardado`, con tres
  desenlaces **terminales**: `Guardada { grabacion, expulsadas, total_tras_guardar }`,
  `Duplicada { existente }` y `FueraDeRetencion`. El frontend no deduce el desenlace: lo lee.
- **Errores técnicos separados de los terminales.** Un fallo de E/S, de lectura o de validación
  sale como `Err`; no es un cuarto estado y no se disfraza de rechazo.
- **Duplicados por ruta dentro de la sección crítica.** El criterio único es `ruta_de_origen`
  (la ruta del CSV normalizada) y se evalúa **ya con el cerrojo tomado**, sobre el estado
  releído. No se compara por métricas, ni por `id`, ni por contenido: dos grabaciones distintas
  en la misma zona dan cifras casi idénticas, y no se guardan hashes.
- **Carga estricta del historial.** Si el historial no se puede leer, no se escribe encima: se
  devuelve el error en lugar de partir de un estado vacío.
- **Retención máxima de diez** grabaciones por clave histórica de juego
  (`MAX_BENCHMARKS_PER_GAME = 10`).
- **La retención se planifica antes de consumir numeración.** Se decide qué se expulsaría
  *antes* de asignar número, para que un rechazo no queme un número.
- **Las expulsiones que viajan al frontend son las reales.** `expulsadas` refleja lo que de
  verdad se retiró, que puede ser más de una si la clave ya venía con exceso.
- **Rechazo sin efectos** sobre el historial de benchmarks: no escribe el historial, no consume
  numeración, no recorta y no anota una grabación guardada. **No implica** que nada se haya
  escrito: el refresco de evidencia de sesiones puede haberse persistido de forma
  independiente, porque no forma parte de la misma transacción.
- **Valores numéricos no persistibles** (no finitos) se rechazan antes de escribir.
- **Escritura atómica** (`.tmp` + `rename` + `sync_dir`): la escritura temporal seguida de
  `rename` da **sustitución atómica** del archivo —quien lo lea ve el anterior o el nuevo,
  nunca uno a medias—. La sincronización del directorio es de **mejor esfuerzo** y `sync_dir`
  no es portable (en plataformas donde no se puede abrir el directorio como archivo no hace
  nada). **No se garantiza durabilidad absoluta ante un corte eléctrico**: el `fsync` del
  temporal reduce el riesgo, pero no convierte la operación en una transacción con un punto de
  confirmación recuperable. **Límite**: protege el fichero, no coordina dos instancias de la app sobre el
  mismo `config_dir` (deuda de fase 9; los cerrojos son de proceso).
- **Las comparaciones guardadas son independientes** del historial de grabaciones: recortar
  benchmarks no altera `saved_comparisons.json`.
- **Sin migraciones, renumeración ni deduplicación por contenido.** No se reescribe historial
  antiguo ni se fusionan grabaciones parecidas.

### Integración frontend

- El frontend **consume el resultado tipado** de Rust (`ResultadoDeGuardado` en `types.ts`).
- La **comprobación previa de duplicados deja de ser autoridad** del guardado. El IPC
  `is_log_already_saved` **permanece disponible por compatibilidad**, pero **se ha retirado del
  flujo de guardado auditado**: ya no se consulta antes de guardar, y quien decide el duplicado
  es la transacción en Rust, dentro de la sección crítica. Antes el precheck podía discrepar de
  la decisión real.
- Los **avisos derivan del resultado real**: guardado con expulsión, duplicado o fuera de
  retención.
- Las **notas se conservan** ante rechazo o error, y se limpian **solo tras guardado exitoso**.
- **Éxito de persistencia y fallo posterior de actualización del historial se distinguen**: que
  el historial no se refresque no convierte un guardado correcto en un fallo de guardado.
- El **callback del watcher se adapta a los resultados terminales** en lugar de interpretar
  códigos de error.
- **No se afirma que C.1.D.1.C esté completa ni que toda la persistencia del watcher esté
  reparada.** El alcance es el guardado, no la persistencia completa del watcher.

## 5.4.3.C.1.D.1.C — Recogida automática global, segura y persistente (**cerrada**, `320d364`, CI verde)

Bloque de fiabilidad de la **recogida automática de grabaciones**. Implementación y batería de
validación terminadas; commit `320d364` con **CI verde** acreditado por el usuario. No se ha
modificado la versión (v1.2.0) ni ningún formato persistido. Las cuatro notas de «Estado» que
siguen en esta sección son **históricas** y describen rondas intermedias de la misma
tanda; no son el estado vigente del bloque.

### Qué cambió

- **Propiedad global del vigilante**: el sondeo ya **no** vive en `BenchmarksView`. Lo gobierna
  `App.tsx` mediante `useRecogidaAutomatica`, así que la recogida funciona sin abrir la
  pestaña de benchmarks y no se pierde al navegar.
- **Activada por defecto**: `WatchState.activo: Option<bool>` distingue *nunca decidido*
  (`None`) de *apagado explícito* (`Some(false)`). Quien nunca tocó el interruptor recoge;
  quien lo apagó, no.
- **Inicializar y configurar son comandos distintos** (corrección tras auditoría): antes una
  instalación nueva pulsaba el interruptor sin haberse inicializado nunca. Ahora
  `inicializar_recogida` arranca sabiendo lo que había y `configurar_recogida` es la orden
  explícita.
- **Transferencia de la preferencia anterior**: `localStorage['mangohud_auto_recoger']` se lee
  como ausencia / `'1'` / `'0'` y se envía como `heredada`. Rust decide: sin decisión y clave
  ausente → activo; `'1'` → activo; `'0'` → inactivo; **con decisión, prevalece la de Rust**.
  La clave **solo se retira cuando Rust confirma** que la decisión quedó persistida: una
  respuesta suspendida, un error o una enumeración incompleta **no** acreditan la migración.
  Una desactivación heredada se persiste **aunque no haya carpeta válida**.
- **Inicialización sin importación masiva**: al activar por primera vez o al cambiar de
  carpeta, Rust **siembra** marcando sin analizar lo que ya existe, y escribe referencia y
  preferencia en **una sola** escritura atómica antes de habilitar el sondeo. **Si ya hay
  referencia vigente no se resiembra**: así se recupera lo grabado con la app cerrada.
- **Reactivar ≠ reiniciar**: una transición `false → true` es explícita y **sí** establece
  referencia nueva, de modo que lo grabado durante el periodo apagado queda **excluido**;
  reiniciar con la recogida activa **no** resiembra. Antes no se distinguían y el periodo
  apagado se importaba de golpe.
- **Desactivar / cambiar de carpeta**: desactivar es explícito y persistente y la coordinadora
  deja de sondear; una pasada ya iniciada puede terminar y su guardado no se cancela, pero sus
  resultados de carpeta vieja se descartan (`carpetaRef` + **generación de ciclo de vida**, que
  cubre también A → B → A: comparar solo el texto de la carpeta no bastaba). Cambiar de
  carpeta **acumula** marcas (`establecer_referencia`), no las borra.
- **Persistencia atómica y lectura estricta**: `save` usa `escribir_atomico`; `load` distingue
  ausente, válido, **corrupto** e **ilegible**. Ante corrupto/ilegible la recogida **se
  suspende** y **no se sobrescribe** el archivo.
- **`MAX_REMEMBERED` eliminado**: sin tope de 500 ni desalojo automático. El registro crece sin
  poda (ver limitaciones).
- **`forget_processed_logs` eliminado**: comando y método de `api.ts`. Borraba el registro y
  habilitaba una reimportación masiva; no tenía consumidores.
- **`restablecer_recogida` retirado** (corrección tras auditoría): un comando que reconstruye
  el estado no podía conservar lo que no sabe. Un estado corrupto o ilegible **se preserva**,
  la recogida automática **se suspende** y el **análisis manual sigue disponible**. Además, la
  deserialización exige el campo `seen`: un JSON ajeno (`{"otra": 1}`) se trata como corrupto
  en vez de leerse como estado vacío, que autorizaría una reimportación masiva; el formato
  antiguo (solo `seen`) sigue aceptándose.
- **Marcado tras guardado manual**: analizar un CSV a mano **también** marca la grabación. Antes
  solo marcaba la recogida automática, así que el archivo analizado a mano reaparecía cada 5 s.
  El marcado es posterior al guardado y su fallo **no** invalida el guardado. `save_benchmark`
  **no** se ha tocado.
- **Carpeta vigilada ≠ ruta manual**: `BenchmarksView` tenía una sola ruta y propagaba la
  elección de análisis manual a `App`, de modo que elegir un CSV cambiaba en silencio la
  carpeta vigilada. Ahora son dos estados independientes (`carpetaVigilada` en `App`,
  `logPath` en la vista).
- **Arranque sin ruta supuesta**: `App` ya no inventa una ruta provisional (`/tmp/MangoHud`):
  arranca en `null` y no se siembra referencia hasta resolver carpeta. Una detección
  asíncrona que llegue tarde **no** pisa una elección posterior del usuario.
- **Rust decide el sondeo**: `scan_new_mangohud_logs_en` no devuelve candidatos sin decisión,
  con la recogida apagada, sin referencia, con referencia de otra carpeta o con estado
  corrupto. El cerrojo **no** se mantiene durante análisis ni guardado.
- **Lock independiente**: `CERROJO_RECOGIDA` para `watch_state.json`, distinto de
  `CERROJO_BENCHMARKS`; ninguno se toma dentro del otro y no se sostiene durante análisis, IPC
  ni guardados.
- **Un solo dueño del marcado (B2/B3)**: `src/hooks/registroDeMarcas.ts`
  (`registroDeMarcas`) es el único que escribe marcas, tanto desde el guardado manual
  (`useBenchmarks`) como desde el automático (`useLogWatcher`). `marcar` es idempotente y
  serializada: un desenlace no produce dos escrituras ni hay dos listas de pendientes.
- **Reintentos limitados y exclusivos del marcado**: `MAX_INTENTOS = 3`. Un fallo de marcado
  tras un guardado confirmado queda pendiente en el registro: se reintenta **solo la marca**,
  sin reanalizar, y se conserva aunque cambie la carpeta o se desactive. La recuperación
  corre incluso con la recogida apagada, porque no depende de la autorización para recoger.
  No hay cola persistente.
- **Un fallo de marcado detiene el lote (B1)**: las candidatas siguientes **no se analizan**
  mientras haya una marca pendiente; el lote se corta y la recogida queda suspendida.
- **Suspensión solo ante fallo global**: un fallo de carpeta es transitorio y no suspende; un
  fallo del **registro** sí (contrato tipado mínimo: prefijo `registro:` frente a buscar
  palabras en el mensaje). Al suspenderse no se repite el aviso cada 5 s. Solo una
  **escritura** correcta levanta la suspensión: que una lectura funcione no acredita que la
  escritura se haya recuperado. El análisis manual sigue disponible.
- **Contexto temporal del juego abierto (B5)**: la configuración y el comando del juego
  abierto solo se atribuyen a una grabación con evidencia temporal
  (`capturaContemporanea`, margen de 60 s). Coincidir en AppID y nombre no basta.
- **Separación manual/automática con flujo compartido**: `useBenchmarksConContexto` da el
  mismo `analyze`/lista a la recogida automática y a la vista, de modo que un guardado
  automático **aparece en el historial visible** sin recargar, y ambas vías no discrepan.

### Limitaciones declaradas (no garantías)

- **Sin atomicidad conjunta**: `benchmarks.json` y `watch_state.json` son dos escrituras
  independientes, cada una atómica por separado. Si falla el marcado tras un guardado
  confirmado, el benchmark **ya está guardado**; lo que queda pendiente es la marca.
- **Identidad por ruta**: la identidad es textual/canónica. El registro crece sin poda ni
  caducidad: no hay hashes, base de datos ni limpieza automática.
- **Sin comando de restablecimiento**: un registro corrupto solo se puede resolver fuera de la
  app. Es deliberado: antes se reconstruía un estado que no se puede demostrar.
- **Restablecer tras un registro ilegible pierde la referencia**: la siguiente activación
  siembra la carpeta entera. Es el precio de recuperar el control.
- **El registro es un singleton de módulo**: las pruebas que lo tocan deben llamar a
  `registroDeMarcas.reiniciar()` en su `beforeEach`; si no, las rutas marcadas sobreviven de
  una prueba a la siguiente y una grabación aparece como ya vista.

### Corrección del contrato IPC `EstadoDeRecogida` (R13, evidencia de V1 en CachyOS)

**Síntoma real**: en CachyOS la interfaz permanecía indefinidamente en «Comprobando la
carpeta vigilada…», con el registro persistente intacto (`activo:true`, carpeta habitual,
38 marcas).

**Causa acreditada**: divergencia de nombre de campo entre la serialización de Rust y el
tipo de TypeScript.

| Lado | Nombre |
|---|---|
| Rust `EstadoDeRecogida` (sin `rename_all`) | `referencia_vigente` |
| TypeScript `EstadoDeRecogida` | `referenciaVigente` |

La consulta directa desde el inspector WebKit devolvía
`{"activo":true,"decidido":true,"referencia_vigente":true,"suspendida":null}`. Como
`api.ts` no transforma respuestas, `estado.referenciaVigente` era `undefined`, es decir
falso: `sondear` nunca se cumplía y `carpetaConfirmada` siempre era `null`.

**Por qué las pruebas no lo detectaron**: los mocks derivaban del **tipo de TypeScript**, no
del JSON del backend. Tipo y fixture coincidían entre sí; la divergencia con Rust quedaba
fuera del alcance de la prueba.

**Corrección**: se mantiene la serialización de Rust como autoridad y se adapta el tipo y sus
tres consumidores a `referencia_vigente`, sin alias ni valores por defecto. Fixtures y mocks
migrados. No se modificó Rust, ni la lógica de autorización, ni la persistencia.

**Regresiones**: 6 pruebas nuevas de contrato con el **JSON literal** del backend real
(vigente autoriza y confirma carpeta; no vigente no autoriza; desactivada no sondea;
suspendida con `activo:false` publica el motivo; inicialización y configuración coherentes;
las claves del JSON son las del struct). Acreditado que 2 de ellas fallan con el código
anterior y pasan con el corregido. Se conservan las regresiones de presentación.

**Estado (ronda histórica)**: en esta ronda C.1.D.1.C seguía pendiente de cierre. El contenedor no puede acreditar el
comportamiento real; queda confirmar en V2 que el sondeo arranca y la grabación entra en el
historial.

### Simplificación final de presentación (R12, auditoría de `ui-verificada`)

La auditoría confirmó que la **suspensión R11 ya se representa bien**; esa corrección no se
tocó. Tres ajustes de presentación, sin estados, infraestructura ni componentes nuevos:

1. **La explicación no interpola ninguna ruta.** Antes nombraba `carpetaVigilada`; ahora el
   párrafo es textual y cada ruta se lee en su propio campo. Se conserva la aclaración de que
   Thoriapp no arranca grabaciones ni modifica MangoHud. Añadido `data-testid` al párrafo: el
   texto se parte en varios nodos JSX y no era localizable por texto.
2. **`carpetaConfirmada` exige `referenciaVigente`.** Antes bastaba con que `estado` no fuera
   `null`; sin referencia vigente Rust no considera que haya nada que vigilar, así que
   publicarla como confirmada prometía una vigilancia inexistente. `sondear` y la
   autorización **no** se tocaron: el cambio es solo de lo que se publica para presentación.
3. **El aviso «no hay ningún juego abierto» depende de `vigilandoDeVerdad`.** Ese aviso
   promete que la grabación se guardará; con la recogida suspendida o sin confirmar, la
   promesa era falsa.

**Regresiones**: 3 del componente adaptadas al texto simplificado (fallaban antes de corregir)
y 2 del coordinador (referencia vigente publica la carpeta; **sin** referencia vigente no la
publica). Se acreditó que esta última falla al revertir la condición y pasa al restaurarla.
Se conservan las pruebas de suspensión con `activo:false` y de suspensión por escritura.

**Estado (ronda histórica)**: en esta ronda C.1.D.1.C seguía pendiente de cierre. Rust sin cambios; validación real final
pendiente en CachyOS.

### Corrección residual de presentación (R12, auditoría de `ui-final`)

La auditoría del paquete anterior encontró dos incumplimientos reales. Ambos eran **de la
corrección**, no del código previo: la regresión que escribí no probaba el escenario real.

**1. La suspensión seguía dependiendo de `activo`.** `recogidaSuspendida` era
`autoRecoger && suspendida !== null`, y el aviso vivía dentro de la rama `autoRecoger`. Como
Rust devuelve `activo:false` cuando el registro no se puede leer, **seguía mostrándose
«Desactivado»** en el caso de R11 exactamente igual que antes. La regresión anterior usaba
`activo:true`, un valor que Rust no produce en ese escenario, así que pasaba sin acreditar
nada. Ahora la suspensión se evalúa **primero y sin mirar `activo`**, y las presentaciones
tienen prioridad explícita: suspendida → carpeta pendiente → vigilancia efectiva →
desactivada. Durante la suspensión no se pintan avisos que prometan guardado automático.

**2. Se anunciaba como vigilada la carpeta elegida, no la confirmada.** `App.tsx` pasaba
`carpetaVigilada` desde su estado editable, que existe antes de que Rust confirme nada. El
coordinador ya sabía la diferencia (`estado` es `null` si la respuesta no es de la carpeta
actual), pero no la exponía. Se añaden dos campos de **presentación** derivados de ese
estado ya existente —`carpetaConfirmada` y `confirmando`— sin tocar autorización, detección,
persistencia ni IPC. Solo con `carpetaConfirmada` se muestra «Vigilando la carpeta»; mientras
se confirma, «Comprobando la carpeta vigilada…».

**3. Suspensión por escritura de marcas**: ya llegaba a la vista. El coordinador publica ese
motivo en el mismo campo `suspendida` (`onSuspender('escritura')`), así que la corrección del
punto 1 la cubre sin infraestructura nueva. Antes se pintaba como vigilancia activa porque el
`activo` seguía siendo `true`.

**Regresiones**: 5 nuevas (activo:false con motivo; prioridad sobre desactivación; carpeta
confirmada; carpeta en transición; suspensión por escritura). Se comprobó que **4 fallaban
antes** de corregir el código y pasan después. Se adaptaron dos pruebas previas que afirmaban
vigilancia sin carpeta confirmada, porque ese era justo el comportamiento incorrecto.

**Estado (ronda histórica)**: en esta ronda C.1.D.1.C seguía pendiente de cierre. Rust sin cambios; validación real final
pendiente en CachyOS.

### Corrección final de interfaz (R12): ruta explicada y recogida suspendida

Dos defectos de presentación acreditados con capturas y con R11. No tocan Rust, ni el
contrato IPC, ni el guardado, ni las marcas: solo lo que la vista dice y cómo lo dice.

**1. Se explicaba la ruta equivocada.** El texto de «Guardar las grabaciones automáticamente»
mostraba `logPath`, que es el CSV elegido para el **análisis manual**, mientras que la
recogida vigila `carpetaVigilada`. Con un CSV abierto a mano, la explicación enseñaba
`7DaysToDie_2026-12-03_15-42-18.csv` aunque la carpeta vigilada fuera `goverlay/logs`. Ahora
se nombra `carpetaVigilada`, y sin carpeta confirmada se dice «la carpeta de MangoHud» en
lugar de presentar una provisional como vigilada. Las dos rutas siguen siendo independientes
y la detección automática de la carpeta no se ha tocado.

**2. Suspendida se pintaba como desactivada.** Con el registro ilegible durante R11, la vista
caía en la rama de apagado (`activo` no se cumple) y mostraba el texto ordinario de
«Desactivado». La protección fue correcta —no se sobrescribió el registro ni se alteraron
historial ni comparaciones—, pero el usuario no podía saber que la causa era una avería y no
su elección. La vista recibe ahora `suspendida` y pinta un aviso propio con el motivo que da
el backend, más la frase de que el guardado manual sigue disponible. **No se afirma
«dañado»** salvo que el backend lo diga: `ErrorDeEstado` distingue `Ilegible` de `Corrupto` y
el mensaje se muestra tal cual. Sin botones de reparación, sin persistencia nueva y sin
estado propio en la vista.

**Regresiones**: 4 en `BenchmarksView.test.tsx` (ruta vigilada frente a manual; sin carpeta
confirmada no se finge vigilancia; suspensión con motivo real sin pintar «desactivada»;
desactivada voluntaria sin aviso de suspensión). Se comprobó que la primera **falla** con el
código anterior y pasa con la corrección.

**Estado (ronda histórica)**: en esta ronda C.1.D.1.C seguía pendiente de cierre. Validado en contenedor; la validación
real de R03 y de estas dos correcciones queda para la sesión en CachyOS.

### R03 — el contrato `OrigenComando` estaba roto entre Rust y TypeScript

**Causa raíz acreditada por la validación real en CachyOS.** Las trazas
`[C1D1C-DIAG]` capturaron tres errores técnicos idénticos:

```text
invalid args `origenComando` for command `save_benchmark`: unknown variant `historico`,
expected one of `instantanea`, `comando_actual`, `desconocido`
```

`src/lib/types.ts` declara `OrigenComando` con **cuatro** variantes (`history` incluida) y
`useBenchmarks.ts` la asigna cuando recupera el comando del historial de pruebas del juego.
`benchmarks.rs` declaraba **tres**. El rechazo es de **deserialización de argumentos IPC**:
serde falla antes de entrar en el cuerpo de `save_benchmark`, así que no se escribe nada y no
hay ningún desenlace. Encaja con todo lo observado: el análisis Rust aislado y el guardado
manual funcionan (el manual no pasa por esa rama), la grabación se ve como nueva en cada
sondeo, y los tres intentos se consumen sin aviso visible porque C1 silencia los fallos
técnicos en origen automático.

**Corrección.** Se añade `Historico` al enum Rust (serialización `snake_case`), que es la
variante que el contrato ya describía: el comentario de la recuperación de comando en
`benchmarks.rs` ya hablaba de `Historico` y decía que «ya viene marcado y no se toca». No se
rebaja a `comando_actual` ni a `desconocido`: una referencia del historial no es evidencia
contemporánea de esta grabación, y la interfaz ya la etiqueta como tal
(`sufijoOrigen`, `avisoDeOrigen`). La lógica que consume el origen no se toca: `editor_posterior`
compara por igualdad con `ComandoActual`, así que `Historico` no gana a la foto de sesión ni
se reclasifica; la igualdad canónica de `evaluacion.rs` compara por igualdad y no hace `match`
exhaustivo. Los registros antiguos conservan su significado y no se reescriben.

**Instrumentación retirada.** Las 24 trazas `[C1D1C-DIAG]` y `docs/diagnostico-r03.md` se
eliminaron tras capturar la causa. No queda infraestructura de logging.

**Estado: corregido y validado en contenedor, pendiente de validación real.** R03 **no** se
declara superada: falta repetir la grabación de 60 s en CachyOS y comprobar que la grabación
entra en el historial.

### Ajuste residual C2/C3 y validación automatizada completa

- **C2 residual — la marca que nace después del efecto.** Defecto **reproducido**: sin carpeta
  vigilada el efecto no establecía intervalo cuando no había pendientes, y al nacer la marca
  después (guardado manual + fallo de marcado) no se reevaluaba nunca: la marca quedaba
  pendiente para siempre aunque la escritura volviera a funcionar. Corrección mínima: el
  efecto se rearma con el aviso que `registroDeMarcas` ya tenía (`suscribir`), contando **el
  tamaño de la lista pendiente**. Contar los avisos era un error propio, detectado al
  ejecutar: `checkNow` avisa al suspender y el rearme reinstalaba el intervalo en bucle. No
  hay temporizador nuevo ni capa nueva, no hay IPC sin pendientes y no se autoriza análisis
  sin carpeta. Control cruzado: sin `rearme` la regresión falla (`1 > 1`); con él, recupera.
- **C3 reforzado.** La regresión del registro corrupto ahora **acredita la escritura**: marca
  real, `markLogsProcessed` llamado una vez con la ruta, `yaMarcada` verdadero, sin
  pendientes y con grabaciones disponibles. Y una prueba nueva comprueba que un fallo de
  **escritura** posterior no rebautiza una suspensión de **lectura** sin resolver: la
  suspensión sigue diciendo «corrupto», no «No se pudo registrar», y no se analiza ni se
  guarda.

**Estado del bloque: implementado y validado en contenedor, pendiente de auditoría final,
validación real y CI.** No se declara cierre.

### Validación automatizada completa (solo contenedor)

Seis suites Rust, secuenciales, dos por modalidad — `--test-threads=2`, `--test-threads=4` y
secuencial —: **1667 aprobadas, 0 fallidas, 33 ignoradas** en las seis, salida 0, entre 5 y
12 s. Frontend `npx vitest run`: **1411/1411 en 85 ficheros**, salida 0. `npx tsc --noEmit`
sin salida; `npm run build` correcto (2.61 s); `cargo clippy --locked --bins -- -D warnings`
sin avisos; `npm audit --omit=dev`: 0 vulnerabilidades; `git diff --check` sin salida.

Un intento de la primera suite falló por **error de invocación** (`--test-threads` sin `--`),
no por una prueba: se corrigió el comando y se repitieron las seis, según el protocolo de
«detenerse y conservar evidencia».

**Nada de esto demuestra la detección con juegos reales** ni el funcionamiento real de
MangoHud en CachyOS: es evidencia de contenedor. La validación real sigue pendiente.

### Ajuste focalizado C1–C5 (tras auditoría externa)

Correcciones sobre la consolidación, sin capas ni mecanismos nuevos:

- **C1 — avisos según origen.** `analyze` acepta `origen: 'manual' | 'automatica'` (por
  defecto `manual`, que conserva el contrato anterior). En automático, un fallo técnico
  reintentable ya no se anuncia desde el guardado: el vigilante da un único aviso definitivo.
  La regresión contabiliza **todos** los avisos, no los que casan con un texto.
- **C2 — recuperación sin carpeta.** El reintento de marcas pendientes corre con la recogida
  apagada y sin carpeta vigilada. No habilita el análisis.
- **C3 — motivos de suspensión.** `MotivoDeSuspension` distingue `lectura` de `escritura`.
  Una lectura correcta no reanuda; un registro corrupto no se reanuda aunque una escritura
  funcione.
- **C4 — mensajes veraces.** Retirada la afirmación «No se ha modificado nada en disco» (no
  es acreditable desde el vigilante). El aviso de marca pendiente se enuncia según el
  desenlace (`guardada` / `duplicada` / `fuera_de_retencion`) y no anuncia un guardado que no
  ocurrió. Corregido el comentario que decía que `localStorage` no distinguía ausencia de
  apagado explícito: sí lo hace (`null` frente a `'0'`).
- **C5 — autorización después de la espera.** La generación se captura antes de esperar la
  recuperación. Reproducido con regresión: una pasada antigua analizaba con la autorización
  vieja si la carpeta cambiaba durante la espera; ahora muere sin analizar, sin cancelar el
  guardado en curso ni perder su marca.

### Validación ejecutada en esta ronda (solo contenedor)

- `npx tsc --noEmit` limpio; `npm run build` correcto; `git diff --check` limpio;
  `npm audit --omit=dev` sin vulnerabilidades.
- `npx vitest run`: **1399/1399** en 85 ficheros.
- `cargo clippy --locked --bins -- -D warnings` sin avisos; `cargo test --locked --bins`:
  **1667/1667**, 33 ignoradas.
- Regresiones integradas (`src/hooks/recogida.integracion.test.tsx`): **26/26**.
- Suites focalizadas afectadas: **150/150** en 5 ficheros.
- **Nada de esto demuestra la detección con juegos reales** en el equipo del usuario: es
  evidencia de contenedor. La validación real sigue pendiente.

### Sesiones y concurrencia

**Pérdida de anotaciones e identidad por actualizaciones concurrentes.** Se reprodujo y se
reparó: una pasada del observador podía **sobrescribir anotaciones o identidad confirmada
persistidas concurrentemente** por otras operaciones, al escribir sobre un estado leído antes.
Ahora las pasadas se **serializan** y la transacción trabaja sobre el **estado actualizado**, no
sobre una copia previa.

**Orden de adquisición de cerrojos** (acíclico, y se prohíbe el inverso):

```text
CERROJO_BENCHMARKS → CERROJO_DE_PASADAS → CERROJO_SESIONES → CACHE / configuracion
```

`CERROJO_ALMACEN` existe solo en pruebas. Nadie que sostenga `CACHE` o `configuracion` pide
`CERROJO_SESIONES`.

**Exploración fuera del cerrojo de persistencia.** El escaneo de `/proc` ocurre **fuera** de
`CERROJO_SESIONES`; las comprobaciones puntuales de vida del proceso ocurren **dentro**. Así no
se mantiene el cerrojo durante una lectura larga del sistema de ficheros.

**Adopción de procesos de otra ejecución del mismo AppID.** Un proceso de una segunda ejecución
del mismo juego podía adoptarse como continuación de la primera. La adopción exige ahora
`es_grupo_de_la_sesion` **y** `mismo_arbol` (el árbol topológico del lanzamiento), no solo que
coincida el AppID.

**Tres conceptos que se mantienen separados:** identidad del juego (qué juego es), vida del
proceso (sigue existiendo) y pertenencia a una ejecución (es *esta* partida). Confundirlos fue
la causa de los defectos anteriores.

**Refresco de evidencia bajo demanda.** Cuando una asociación es `Probable` **solo** por
cobertura temporal insuficiente —y eso es resoluble observando ahora— se refresca la evidencia.
Reutiliza `evaluar_asociacion`, la **autoridad única** de asociación e impedimento: no duplica
la regla. Si el impedimento es otro (visibilidad perdida, arranque desconocido, duración
desconocida, ya `Verificada`), **no se escanea**. La evidencia temporal es **real**: no se
amplían márgenes ni se inventa continuidad. `MARGEN_ASOCIACION_SEGUNDOS` no cambia.

**La marca de cobertura se toma al comenzar la observación**, antes del escaneo, de modo que
ningún proceso recibe cobertura posterior al instante en que se empezó a mirar. La prueba
automatizada **no distingue** antes/después del escaneo (resolución de segundos); el orden se
sostiene por auditoría directa del código.

**Exclusividad de atribución entre sesiones abiertas.** Un grupo solo se atribuye si es el
único compatible con la sesión **y** no es compatible con ninguna otra sesión **abierta**,
incluidas las que no necesitan refresco. La decisión se toma antes de mutar nada, así que no
depende del orden del vector.

**Comportamiento conservador ante ambigüedad y errores.** Ante varios grupos compatibles, grupo
compartido, cierre concurrente o fallo de persistencia, **se abstiene**: no acredita y deja la
sesión como estaba.

**Límite de los efectos independientes.** Las anotaciones de sesión y el guardado del benchmark
no forman una transacción única: si el guardado se rechaza o falla después, los efectos ya
aplicados sobre sesiones pueden haberse producido. **No hay garantía de atomicidad entre ambos.**

**Lo que esto NO garantiza.** No es una garantía universal de ausencia de carreras: los
cerrojos son **intraproceso**, y el refresco no se ha medido bajo contención real. Tampoco es
identidad perfecta: `mismo_arbol` acepta solapamiento de un solo miembro, y una sesión cerrada
compatible no bloquea el refresco (intencionado).

### Infraestructura de pruebas estadísticas (B4)

- **Carrera reproducida:** invocaciones concurrentes de la infraestructura B4 compartían la
  misma ruta temporal y se pisaban.
- **Directorios exclusivos por invocación** (`create_dir` exclusivo) y **limpieza RAII**
  (`DirectorioDePrueba`), que borra también al salir por error.
- **Regresiones de concurrencia y de salida anticipada** añadidas.
- **Sin cambios en producción estadística, metodología, umbrales ni resultados experimentales:**
  es aislamiento de pruebas, no de cálculo.

### Validación automatizada consolidada

Resultados de la **última validación integral** de este bloque (no es una ejecución nueva ni la
CI del futuro commit):

- Rust: **1635 superadas, 33 ignoradas, 0 fallos** en cada ejecución; 5 ejecuciones con 2 hilos,
  3 con 4 hilos y 3 con paralelismo predeterminado. Total acumulado **17 985 pruebas superadas**.
- Vitest: **1359 pruebas en 83 archivos**, correcto. `tsc --noEmit`, build de frontend, Clippy
  estricto y `git diff --check`: correctos.
- Los cinco TSV estadísticos conservan sus SHA-256 consolidados.

Las 33 ignoradas **no son un aprobado**: son exclusiones deliberadas y justificadas que no
cuentan como evidencia de lo que excluyen.

### Validación real en CachyOS

Realizada por el usuario y supervisada externamente, sobre una **copia experimental aislada**.
**12 de 12 escenarios funcionales aprobados**: historial, guardado manual, duplicado manual,
recogida automática, duplicado entre automática y manual, retención, rechazo fuera de retención,
fallo controlado de escritura, recuperación y reintento, persistencia tras reiniciar, integridad
y apertura de comparaciones modernas e históricas, e integridad de datos originales y respaldo.

Evidencia relevante (Deskrawl, AppID 4623570):

- Pruebas acreditadas **5 a 14** antes de comprobar la retención. La Prueba 15 se guardó y se
  expulsó **exclusivamente** la Prueba 5; el historial global quedó 24 → 24 sin tocar otras
  grabaciones.
- Reintento de la Prueba 5 antigua: **rechazo específico fuera de retención**, historial
  idéntico byte a byte.
- Fallo de escritura controlado mediante directorio en la ruta temporal: error **EISDIR**,
  historial intacto. Retirado el bloqueo, se guardó como **Prueba 16** y se expulsó
  exclusivamente la Prueba 6. Numeración **sin saltos** tras rechazo y fallo.
- Historial definitivo acreditado de Deskrawl: **pruebas 7 a 16**; cinco grabaciones pendientes de
  identidad conservadas.
- Tras reiniciar: 24 grabaciones intactas y **siete comparaciones** conservadas.
- Palworld 12/13 histórica abierta **sin reconstruir** evaluación moderna. 7DaysToDie 3/5 moderna
  abierta con evaluación estructurada conservada (+1,7 %, «Sin cambio — No concluyente»).
- Datos originales y respaldo verificados por manifiestos SHA-256, sin diferencias.

SHA-256 finales: `benchmarks.json` `0be2deec5541fe530b81d6dcfa3a2cece678fb7125817d1771fd14634a8655e1`;
`saved_comparisons.json` `8b40fa133f6c6b10732329e737b47981a5408b3e2848ded25895d98d7b3a6947`.

**Límites de esta validación:** las seis nuevas grabaciones acreditadas (10–15) y la 16 se
guardaron **después** de las correcciones de identidad; eso **no demuestra** que todas
necesitaran el refresco bajo demanda. **No se verificaron visualmente todas las transiciones de
limpieza de notas**: la Prueba 16 conserva las notas del intento fallido, y existe cobertura
automatizada de las transiciones.

### Deuda registrada

> Estado tras la consolidación C.1.D.5: los apartados de esta lista que eran **trabajo
> pendiente de los bloques C.1.D** están **cumplidos** en los commits `e9363b0`, `320d364`,
> `1424900`, `23a5026` y `5071755`. Lo que sigue abierto son los **puntos concretos que cada
> bloque dejó explícitamente fuera de su alcance**, no el bloque entero.

- **C.1.D.1.C — cumplida como bloque.** Quedan fuera de su alcance, registrados y **no
  corregidos**: la discrepancia entre la duración mostrada por Thoriapp y una configuración de
  MangoHud modificada externamente; y el indicador de grabación ausente en el diseño
  horizontal de MangoHud (observado en 0.8.4-1+; **no imponer un diseño al usuario**).
- **C.1.D.2 — cumplida como bloque.** Eliminadas las comparaciones automáticas y los avisos de
  identidad derivados de comparaciones no solicitadas.
- **C.1.D.3 y D.4 — cumplidas como bloques.** Quedan para la **fase 6**, por decisión de
  alcance: el criterio visual común de controles, el contraste general de textos secundarios,
  la legibilidad de los códigos técnicos de evaluación, la jerarquía y densidad de las
  comparaciones y la navegación interna de «Mis pruebas».

**Fase 6:** selector de juego con fondo blanco y texto casi ilegible en tema oscuro (confirmado
por captura real). La revisión UX global sigue en su fase.

Se **conservan** las limitaciones técnicas ya auditadas (ver «Limitaciones conocidas»); no se
convierten en tareas autorizadas por este bloque.

### Estado del cierre

**C.1.A cerrada.** Implementación y validación completadas; commit `390734a` con **CI verde**
acreditado por el usuario.

## 5.4.3.C.1.A — Identidad y atribución segura (**cerrada**, `390734a`, CI verde)

Resuelve la causa raíz de las incidencias reales I1–I3 de C.0/C.1: la aplicación usaba **dos
políticas de identidad divergentes** y la atribución de una grabación a una sesión se decidía
solo por proximidad temporal.

Una **revisión externa rechazó la primera implementación** con diez defectos, y una segunda
revisión aceptó esas diez correcciones pero abrió otra ronda sobre seis puntos (inyección del
servicio, prueba integral de guardado, contadores, procedencia, asociaciones dudosas y
presentación). Esta sección describe el estado **corregido dos veces**.

### Corrección tras la revisión externa

| # | Defecto | Corrección |
|---|---|---|
| 1 | La identidad se resolvía con `benchmark.snapshot`, que en una grabación **nueva** es `None`: el AppID observado no llegaba a la numeración | `identidad_con_asociacion` recibe la evidencia de la sesión (`Atribucion`) e incorpora el AppID observado **antes** de `asignar_numero`, sin inventar instantáneas ni procedencias |
| 2 | `mismo_juego` solo rechazaba `Contradictoria`: una identidad **probable** autorizaba comparar, incluso cayendo a nombre | Dimensión nueva `Pertenencia` (`Acreditada`, `PorNombre`, `Pendiente`, `Desconocida`, `Contradictoria`). `mismo_juego` exige `Acreditada` o `PorNombre` en **ambos** lados; `Pendiente` no compare ni por AppID ni por nombre |
| 3 | `decidir_asociacion` devolvía `Probable` siempre que `cerrada_en` fuera `None`: no se podía acreditar mientras el usuario seguía jugando | Se usa la última observación **real** del proceso (`ultima_observacion`). No se fabrica fecha de cierre ni se usa la hora actual. `VisibilidadPerdida` **no** cuenta como ejecución observada. Sin duración, `0`, negativa o no finita → `Probable` |
| 4 | Se devolvía `Probable` por falta de `inicio_del_proceso` **antes** de comprobar la identidad | La identidad se comprueba primero. Sin evidencia identitaria → `NoComprobable` |
| 5 | `autoriza_borrado_masivo` incluía `Desconocida`, que mezclaba «externo a Steam» con «AppID inferido» | `Pertenencia::PorNombre` (legítima, borrable) se separa de `Desconocida`/`Pendiente` (no borrable). `juego_borrable_en_bloque` no cae a nombre para dudosas. Se conserva el borrado individual por id |
| 6 | `atribuir_a_sesion` hacía dos lecturas (`asociar_grabacion` + `sesion_por_id`) | `asociar_grabacion_con_sesion` devuelve id **y** sesión de la **misma** lectura. La anotación en la sesión va después de persistir y solo si la grabación sobrevivió al recorte |
| 7 | La promoción del AppID dejaba la serie por nombre separada de la del AppID | `asignar_numero` traslada el techo del contador `name:` al `appid:` cuando hay evidencia suficiente. No se fusionan claves dudosas, no se renumera, no se reutilizan números |
| 8 | El informe anterior afirmaba que recuperar la Prueba 1 exigía reescribir `benchmarks.json` | Es **falso**: `juego_coincide` usa el AppID efectivo de una identidad `Probable`, así que la Prueba 1 se ve **sin tocar el archivo**. Corregido aquí y cubierto por regresión con el fixture exacto |
| 9 | Cualquier `appid != 0` se presentaba como `DeclaradoPorUsuario` | Se conserva la procedencia **real** de la instantánea; si no consta, `Desconocido`. Un AppID inferido no se usa como identidad |
| 10 | Las 16 pruebas nuevas no cubrían el flujo real | Regresiones nuevas sobre `save_benchmark` con directorio aislado (`THORIAPP_BENCHMARKS_DIR`, solo en pruebas) y sobre `decidir_asociacion`, más las de numeración |

### Segunda ronda de corrección

| Punto | Problema | Corrección |
|---|---|---|
| 1 | `save_benchmark` solo podía probarse con el servicio **global**, apuntando a la ruta real del usuario | Se extrae `save_benchmark_con(servicio, ...)`: el cuerpo real del guardado con la dependencia explícita. El comando IPC sigue igual y **producción usa el servicio global**. Las pruebas inyectan un servicio aislado con su `sessions.json` en temporal |
| 2 | No existía una prueba del guardado de extremo a extremo | Regresión integral que recorre **el mismo** flujo y comprueba en disco: promoción del AppID, número posterior a la identidad, coherencia con la instantánea, `ObservadoEnProceso`, asociación, enlace a la sesión, presencia en el historial y anotación **posterior** a persistir. Más dos casos negativos: fallo de escritura sin anotación huérfana, y grabación descartada por el recorte |
| 3 | `asignar_numero` decía «evidencia suficiente» pero la condición real era `benchmark.appid != 0` | Se exige pertenencia `acreditada` **y** que la serie antigua demuestre ser del mismo juego (alguna prueba suya con ese AppID, o nombre sin competencia: ni otra prueba ni otro contador de AppID distinto). Con homónimos **no se fusiona** |
| 4 | Un AppID principal no nulo se acreditaba siempre; `resolver_appid` inventaba `DeclaradoPorUsuario` | Se distingue fuente real (`ObservadoEnProceso`, `ConfirmadoPorUsuario`, `DeclaradoPorUsuario`) de `Inferido` (queda `Probable`, no acredita) y de `Desconocido` (**compatibilidad histórica**: se sigue comparando, sin inventar origen). No se reetiqueta lo ya guardado |
| 5 | `Probable` y `UnicaSesionDelJuego` caían a `PorNombre` y autorizaban comparar y borrar en bloque | Esas dos pasan a `Pertenencia::Pendiente`. Un juego externo o una grabación histórica **sin intento de asociación** siguen siendo `PorNombre`: no se exige el observador para guardar |
| 6 | Un nombre observado genérico (`wine`, `proton`) descartaba la sesión aunque el nombre comercial constara | Se admite el nombre comercial como forma válida, sin ampliar heurísticas de prefijo ni añadir detección de procesos |
| 7 | La interfaz no explicaba por qué una grabación no se compara | `identidades_del_historial` (IPC) resuelve la pertenencia **en Rust**. La ficha muestra «Identidad pendiente de confirmar» y una frase explicativa. TypeScript no reimplementa política |

La Prueba 1 histórica **se ve** en la ficha de 7 Days to Die sin reescribir `benchmarks.json`:
la identidad se calcula al leer.

### Tercera ronda: política de pertenencia y contadores

La segunda revisión aceptó la inyección, el orden del guardado y las pruebas integrales, y
señaló cuatro puntos que seguían contradiciendo la política acordada.

| Punto | Problema | Corrección |
|---|---|---|
| 1 | Una identidad `Inferido` quedaba `Probable` pero `PorNombre`, y `mismo_juego` acepta `PorNombre`: una inferencia **sí** autorizaba comparar y borrar en bloque cayendo a nombre | Pasa a `Pertenencia::Pendiente`. La visibilidad se conserva (`juego_coincide` no la oculta). Un juego externo legítimo llega por la rama sin AppID y sigue siendo `PorNombre` |
| 1b | `asociacion_sesion` con **texto no reconocido** se leía como «sin intento de asociación» | Se distingue campo ausente (ausencia legítima) de campo presente e ilegible (`Pendiente`) |
| 2 | La rama `else` acreditaba cualquier procedencia no respaldada: `ConfiguradoEnThoriapp`, `Desconocido`, etc. | Solo acreditan `ObservadoEnProceso`, `ConfirmadoPorUsuario` y `DeclaradoPorUsuario`. `Desconocido` acredita **solo** si el registro es histórico (sin instantánea), que es el estado en que lo dejaron las versiones anteriores. Un registro nuevo sin evidencia queda `Probable`/`Pendiente` |
| 3a | `otro_appid_en_contadores` trataba cualquier contador ajeno como homonimia | Los contadores no guardan el nombre, así que no se usan. Un juego distinto con su propio contador ya no bloquea la herencia del techo propio |
| 3b | `mismo_appid_en_historial \|\| …` trasladaba una serie mixta por una sola coincidencia | Solo se traslada si **todas** las identidades conocidas de la serie coinciden, o si **ninguna** tiene AppID y no hay otro AppID bajo el mismo nombre |
| 4 | El aviso no decía a qué prueba se refería | Se antepone `etiquetaPrueba(b)` («Prueba 1:»), reutilizando el helper existente |

Dos defectos más, localizados en el punto mismo donde se decide:

| Punto | Problema | Corrección |
|---|---|---|
| 5 | `asignar_numero` volvía a deducir la identidad con `evidencia_de_identidad_guardada`, pero se llamaba **antes** de construir la instantánea: una grabación nueva sin instantánea se parecía a un registro histórico y heredaba la excepción de compatibilidad | `asignar_numero` recibe la identidad **ya resuelta** (`identidad_previa`) y no la re-deduce. Además, `identidad_con_asociacion` no aplica la excepción histórica cuando hubo un intento de asociación que no acreditó (`identidad_sin_instantanea`). Sin intento de asociar —juego externo, grabación sin sesión— se conserva el contrato por nombre |
| 6 | `otro_appid_bajo_el_mismo_nombre` solo miraba `snapshot.identidad.appid_real`: un homónimo histórico con AppID **principal** distinto y sin instantánea pasaba desapercibido | Se consultan **ambos** campos, el principal y el observado. Si discrepan se miran los dos, sin ocultar la contradicción |

Regresiones específicas, incluido el flujo real de `save_benchmark_con`:
`el_guardado_real_no_concede_la_excepcion_historica_a_una_grabacion_nueva` (con CSV y sesión
para que exista una asociación `probable` de verdad) y
`un_homonimo_historico_sin_instantanea_tambien_bloquea_la_vinculacion`. Se comprobó que
reintroducir cada defecto hace fallar la suya.

### Coherencia de las superficies y errores tipados

La validación en el equipo real (CachyOS) confirmó que la identidad, la atribución, la
numeración y la persistencia funcionan, y descubrió tres defectos **en quien consume** esos
datos, no en quien los resuelve. Rust ya publicaba `comparable` por grabación; las pantallas
no lo miraban.

| Punto | Problema | Corrección |
|---|---|---|
| 7 | `clasificar` solo filtraba por 1 % low válido: declaraba ganadora y calculaba porcentajes contra una grabación que el propio aviso decía no comparable | `clasificar` recibe el mapa de comparables resuelto por Rust. Sin entrada **no** se asume comparable. Puesto, ganadora y porcentaje solo para comparables, y con menos de dos no hay ganadora |
| 8 | `SelectorDeGrupos` pintaba `Ref.`/`Cand.` para todas las filas y dejaba montar un grupo con una prueba pendiente | El hook de selección filtra por `comparable === true`; las filas siguen visibles, los botones se deshabilitan y el motivo lo redacta Rust. Las selecciones que dejan de ser comparables se retiran |
| 9 | Un rechazo de identidad llegaba como `lectura_fallida`: la ficha decía «no se pudo leer benchmarks.json» con el fichero intacto y legible | `ErrorDeEvaluacion::IdentidadNoComparable` con código estable (`identidad_pendiente`, `identidad_contradictoria`, `juegos_distintos`) y texto redactado en Rust. `lectura_fallida` queda solo para lecturas que fallan de verdad |
| 10 | `FallaDeGrupo::IdentidadIncompatible` se traducía a un mensaje fijo «no son del mismo juego», también cuando la causa era una identidad pendiente | La falla lleva `situacion` y `mensaje`; la interfaz muestra el texto de Rust y no deduce el motivo del código de causa |
| 11 | La pestaña Benchmarks no consultaba la identidad: la prueba pendiente no llevaba aviso allí y la ficha y la pestaña podían discrepar | `BenchmarksView` usa `identidadesDelHistorial`, la misma fuente que la ficha del juego. Respuesta ausente, incompleta o fallida ⇒ nada comparable |

Regresiones del caso real (fixture con la Prueba 1 sin AppID en el fichero, instantánea
`251570` y sin `asociacion_sesion`, frente a la Prueba 2 acreditada), en
`pruebas_identidad_real`: las dos se conservan y se muestran, solo una es comparable, el
rechazo llega como `identidad_pendiente` nombrando la prueba, y dos juegos distintos siguen
distinguiéndose. Se comprobó que reintroducir el defecto 9 hace fallar su regresión.

Tres defectos más, localizados al revisar el contrato **frontend**:

| Punto | Problema | Corrección |
|---|---|---|
| 12 | `identidad_no_comparable` no existía en el tipo `ErrorDeEvaluacion` ni en `esErrorDeEvaluacion`: un rechazo de **dominio** se clasificaba como fallo de transporte, se mostraba `[object Object]` y el guardado disparaba la recuperación por relectura | Variante añadida a `api.ts` y al discriminante; `mensajeDeErrorDeComparacion` devuelve el texto de Rust. Queda como error de dominio: **no** se relee la lista buscando el par |
| 13 | `alternar` no comprobaba nada: metía en el estado interno un id no autorizado, que reaparecía marcado al volverse comparable | `alternar` solo añade lo que está en `disponibles` (quitar siempre se permite). El estado interno se purga ante **pérdida confirmada** (ausente del historial o declarada no comparable por Rust), no durante una recarga |
| 14 | Al cambiar de historial, el mapa de identidades **anterior** seguía en el estado: entre el cambio y la respuesta nueva, autorizaba comparaciones del juego actual. `vigente = false` solo descartaba la respuesta tardía | El mapa se vacía **antes** de pedir el nuevo, en `PruebasJuego` y en `BenchmarksView`. Sin identidad vigente no se compara nada |

Se comprobó que reintroducir cada defecto hace fallar su regresión (12: mensaje y
recuperación; 14: botones que quedaban habilitados con el mapa anterior).

### 5.4.3.C.1.A — Cierre funcional (**cerrada, pendiente solo de commit y publicación**)

Validación real en CachyOS, aceptada:

- Recuperación de la Prueba 1 de 7 Days to Die **sin modificar el fichero original**: el SHA
  del historial es idéntico antes y después de consultar la grabación histórica.
- Guardado de la Prueba 2 con el juego todavía abierto: AppID principal `251570`,
  `asociacion_sesion = "verificada"`, `appid_procedencia = "observado_en_proceso"`.
- Numeración consecutiva correcta.
- Ambas grabaciones visibles en la ficha del juego y en la pestaña Benchmarks.
- La Prueba 1 histórica se muestra con identidad pendiente.
- Sin falsa ganadora y sin porcentajes comparativos indebidos.
- `Ref.` y `Cand.` deshabilitados para la Prueba 1; la Prueba 2 se selecciona normalmente.
- Las seis comprobaciones visuales finales, superadas.

El **rechazo tipado se observó en el anfitrión**: al entrar en la pestaña Benchmarks aparece
«La Prueba 1 tiene identidad pendiente de confirmar, así que no se puede utilizar en
comparaciones.» Es el texto de Rust, mostrado como error de dominio (no como fallo de
lectura), lo que confirma el contrato extremo a extremo entre Rust y React.

Resultados automatizados: Rust 1465 pasan / 0 fallan / 32 ignoradas; TypeScript 1268 en 82
ficheros; 2733 en total. Clippy sin incidencias, typecheck y build correctos, cinco TSV de
evidencia con SHA intactos.

**Adaptación estructural aceptada en `stats_b3.rs`**: una sola línea,
`asociacion_sesion: None,`, en la fixture `benchmark_sintetico`. El campo es obligatorio en
`Benchmark`, así que sin ella el crate no compila. Justifica el cambio de SHA del código
experimental; **no** se repiten experimentos. `stats_b2.rs` lleva la misma línea por el mismo
motivo, y `evaluacion.rs` incorpora el campo a `mismo_benchmark`, que es comportamiento de
C.1.A: la calidad de la asociación decide si dos ejecuciones son la misma.

Limitaciones aceptadas de C.1.A:

- Sin confirmación manual de la identidad histórica.
- Sin migración ni reescritura automática de grabaciones antiguas.
- Los homónimos históricos sin evidencia suficiente son indetectables.
- Deuda de pruebas directas del comando IPC.
- El nuevo rechazo tipado está validado automáticamente y **observado** en el anfitrión, pero
  no se provocó seleccionando a mano: la interfaz impide la selección inválida.
- Deuda visual reservada para Fase 6.

En esa ronda seguían abiertas C.1.B, C.1.C, C.1.D y H3; **las cuatro están cerradas**
(C.1.C/H3 en `da5c598`, C.1.B en `a72a517`, C.1.D en `e9363b0`–`5071755`).

> Nota de consolidación: la incidencia descrita a continuación se corrigió en
> **C.1.D.2** (comparaciones solo bajo demanda) y su texto se conserva como registro
> histórico de la auditoría de C.1.D.

#### Incidencia registrada para C.1.D (no corregida)

Al entrar en la pestaña **Benchmarks** sin pulsar ningún botón aparece el aviso de rechazo
por identidad pendiente. Es decir, se **intenta una comparación que el usuario no ha
solicitado**. La protección de identidad funciona —rechaza y explica el motivo—, pero la
interfaz no debería iniciar esa comparación ni, por tanto, mostrar un error que nadie ha
provocado.

La causa exacta **no está diagnosticada**. Queda apuntada junto a las otras dos
incoherencias ya conocidas de esa pantalla:

1. La guía rápida afirma que cada grabación «se guarda sola y se compara con la anterior» y
   que «se comparan siempre las dos últimas», cuando la selección de grupos es explícita.
2. La recogida automática se describe como automática en un sitio y explícita en otro.

C.1.D tendrá que comprobar que entrar en Benchmarks **no** provoca comparaciones no
solicitadas ni notificaciones de error innecesarias.

Regresiones añadidas sobre los **consumidores reales**, no solo sobre la clasificación:
`el_resolutor_de_grupos_rechaza_una_identidad_pendiente`, `la_comparacion_rechaza_una_identidad_pendiente`,
`un_contador_ajeno_no_impide_heredar_el_techo_propio`,
`una_serie_contradictoria_no_se_translada_por_una_coincidencia`.
Se comprobó que reintroducir el defecto (inferido → `PorNombre`) hace **fallar tres** de ellas.

### Demostración de que las regresiones detectan los defectos

Cada defecto se **reintrodujo** sobre el código corregido y se comprobó que las regresiones
fallan. Se retiró después; el árbol final no contiene ninguna marca `REGRESION`.

| Defecto reintroducido | Efecto observado |
|---|---|
| 1 — identidad sin evidencia de sesión | fallan `grabacion_nueva_sin_snapshot_resuelve_identidad_desde_la_sesion` y `asociacion_probable_no_promueve_appid` |
| 2 — `mismo_juego` solo rechaza contradicción | fallan 3 (`identidad_pendiente_no_compara…`, `asociacion_ambigua…`, `prueba_1_historica…`) |
| 3 — sesión abierta nunca acredita | falla `sesion_abierta_con_observacion_viva_acredita` |
| 4 — arranque antes que identidad | falla `sin_arranque_y_sin_identidad_no_se_atribuye` |
| 5 — borrado masivo cae a nombre | fallan 3 (incluida `appid_inferido_no_elude_el_borrado_por_nombre`) |

La primera versión de la regresión del **defecto 4 no lo detectaba**: usaba un AppID que
contradecía, y esa rama sale antes del bloque reordenado. Se reescribió con una sesión sin
evidencia identitaria (envoltorio + grabación sin AppID); con ella, el orden antiguo devuelve
`Probable` y la prueba falla. Se corrigió la prueba, no el código.

### Contrato de datos

`Benchmark::asociacion_sesion: Option<String>` con `#[serde(default)]`: los archivos
existentes se leen sin el campo y sin migración. Un texto desconocido se interpreta como **no
acreditado**, de modo que un archivo escrito por una versión futura no puede inventar una
verificación.

### Comportamiento que se conserva a propósito

`trim_history` recorta por la clave **histórica** (`appid:` o `name:`), no por la efectiva: si
recortara por la efectiva, la Prueba 1 podría desaparecer al acumularse diez pruebas nuevas del
mismo juego. El borrado masivo usa la identidad efectiva pero solo para lo **acreditado** o
**legítimamente nominal**.

### Prueba 1 histórica (caso real)

Fixture exacto: `appid=0`, `game_name="7DaysToDie"`, `number=1`,
`snapshot.identidad.appid_real=251570`, `appid_procedencia=observado_en_proceso`,
`sesion_id="ses_20261130145652"`, `asociacion_sesion` ausente. Comportamiento verificado:

- **visible** en la ficha de AppID 251570 (identidad `Probable`, `Pendiente`);
- **no comparable** por esa asociación histórica;
- **excluida** del borrado masivo;
- **ID, número, métricas y snapshot intactos**, y consultarla no escribe nada.

La ficha del juego muestra «Identidad pendiente de confirmar» con la frase «La grabación está
conservada, pero todavía no se puede utilizar en comparaciones», sin presentarla como
corrupta ni inválida estadísticamente. No se ha implementado el flujo de confirmación manual.

### Validación automática ejecutada (este entorno, no el equipo del usuario)

| Comprobación | Resultado |
|---|---|
| `cargo test --locked --bins` | **1465 pasan**, 0 fallan, 32 ignorados |
| `cargo clippy --locked --bins -- -D warnings` | sin incidencias |
| `npx tsc --noEmit` | limpio |
| `npx vitest run` | 82 ficheros, **1256 pasan** |
| `npm run build` | correcto |
| `npm audit --omit=dev` | 0 vulnerabilidades |
| `cargo audit` | 3 avisos permitidos y ya registrados |
| `git diff --check` | limpio |
| TSV definitivos y `stats_b3.rs` | sin cambios (solo el campo nuevo en dos fixtures) |

### Limitaciones (no es un cierre)

- **No hay validación real.** Todo es fixture y compilación; la detección real y el caso de la
  Prueba 1 en el equipo del usuario no se han comprobado y no pueden comprobarse aquí.
- **Colisiones históricas de contadores**: si dos juegos homónimos nunca dejaron rastro
  distinguible (ni prueba ni contador con AppID), la vinculación es indetectable y se hereda
  el techo. Se prefiere no repetir números antes que duplicar numeración, y **no se renumera**
  nada antiguo. No hay migración que lo repare.
- **Registros históricos con snapshot**: la compatibilidad se apoya en que un registro
  anterior a C.1.A **no tiene instantánea**. Un archivo antiguo que sí tuviera instantánea sin
  `appid_procedencia` quedaría como pendiente, no acreditado. No se ha observado ese caso y no
  se migra nada para cubrirlo.
- **Un AppID principal `Inferido` deja la grabación en `PorNombre`**, no en `Acreditada`: se
  sigue viendo y comparando como un juego externo, pero no se compara por AppID.
- **La asociación no se recalcula sobre lo ya guardado**: las grabaciones sin
  `asociacion_sesion` se leen como no acreditadas. Recuperarlas exige volver a guardarlas; no
  se reescriben archivos existentes.
- **Los contadores históricos no se fusionan retroactivamente**: el traslado actúa al numerar
  una grabación nueva, no repara historiales ya inconsistentes. Las colisiones históricas
  irresolubles se conservan y no se renumeran.
- **C1.B (configuración registrada y trazabilidad) queda cerrada** (ver «5.4.3.C.1.B»).
  En esa ronda, **C1.C (hardware) y C1.D (recogida automática) seguían abiertas** y **H3
  (identidad de hardware)** pendiente de intervención independiente. **Después se cerró:**
  C.1.C/H3 en «5.4.3.C.1.C» (`da5c598`) y C.1.D en «5.4.3.C.1.D» (`e9363b0`–`5071755`).
- No se ha tocado `MIN_RUNS`, márgenes, umbrales ni la metodología estadística.

## 5.4.3.C.1.B — Configuración registrada y trazabilidad (**cerrada**, `a72a517`, CI verde)

Qué configuración consta en cada prueba, de dónde salió y con qué fecha. Cierra la pregunta
que dejó abierta C.1.A: una grabación podía mostrar un comando que **no** era el suyo, y no
había forma de distinguir lo confirmado, lo leído de Steam y lo meramente configurado.

### Alcance final

Se distinguen **tres** fuentes de configuración, y cada una conserva su procedencia y su
fecha de adquisición por separado:

| Fuente | Qué afirma | Qué **no** afirma |
|---|---|---|
| `comando_confirmado` (`motor_rust`) | Lo que el motor de Rust confirmó, con su instante | Que se ejecutara tal cual |
| `opciones_steam` (`leido_de_steam`) | Lo que Steam tenía en opciones de lanzamiento | Que fueran los argumentos realmente ejecutados |
| Foto de sesión observada | La configuración vista por el observador | Que siguiera activa durante toda la grabación |

Regla que gobierna todo el bloque: **una lectura posterior no demuestra el estado durante la
grabación**. Por eso `ejecucion_verificada` queda en `null` siempre: configurar Proton no
prueba que se usara.

### Validación real (CachyOS)

**Prueba 3** (`bench_20261201113352387`) expuso tres inconsistencias: `launch_command` vacío
con `origen_comando: desconocido` pese a existir comando confirmado; `modo_proton` perdido; y
`opciones_steam.capturado_en` nulo. Las tres se diagnosticaron sobre el código y los datos
persistidos, y se corrigieron.

**Prueba 5** (`bench_20261201122239897`, 7 Days to Die, AppID `251570`) confirma las tres
correcciones con datos persistidos reales:

- `launch_command: mangohud %command%` con `origen_comando: instantanea`.
- `comando_confirmado` = `mangohud %command%`, `motor_rust`, capturado `12:14:33`.
- `modo_proton` = `true`, `configurado_en_thoriapp`, capturado `12:14:33`.
- `opciones_steam` = `leido_de_steam`, capturado `12:22:39` (el instante del guardado).
- `asociacion_sesion: verificada`, `appid_procedencia: observado_en_proceso`,
  sesión `ses_20261201121625`.
- `temporalidad: desconocida`, `posterior_a_la_grabacion: false`,
  `ejecucion_verificada: null`, `revision_motor: null`, `cambios_sin_guardar: null`.

Cronología: configuración `12:14:33` → sesión `12:16:25` → grabación `12:20:45`–`12:21:45` →
guardado `12:22:39`. La configuración se capturó **antes** del inicio de la grabación, así
que `temporalidad: desconocida` es la respuesta correcta, no un defecto: no hay foto tomada
dentro de la ventana.

### Correcciones realizadas

- **A — Coherencia del comando registrado.** Al guardar sin ficha abierta, el editor no tenía
  comando y `launch_command` quedaba vacío aunque la foto de sesión sí lo tuviera. Ahora, si
  el comando entrante está vacío —o su origen es `ComandoActual`, leído al guardar y por
  tanto posiblemente posterior a la grabación— y existe una foto válida del **mismo** juego,
  se recupera y `origen_comando` pasa a `Instantanea`. No se introduce una política nueva de
  prioridad: se reutiliza `foto_de_sesion_utilizable`, la misma función que decide qué
  configuración entra en la instantánea, para que registro e instantánea no puedan discrepar.
  La confirmación del frontend se construye con el resultado **persistido** devuelto por el
  backend, no con los valores que React envió.
- **B — Modo Proton y cambios sin guardar.** `ConfiguracionCapturada` incorpora exactamente
  dos campos opcionales, `modo_proton` y `cambios_sin_guardar`, propagados desde React por
  `fijar_configuracion_de_sesion` y copiados de la foto seleccionada a la instantánea. El
  toggle de Proton renueva la foto **aunque el comando sea idéntico**. El modo configurado no
  se rellena nunca desde el proceso observado: son hechos distintos.
- **C — Fecha de la lectura de Steam.** La lectura acreditada durante el guardado registra su
  fecha con `ConProcedencia::con_fecha`. Solo se fecha cuando la lectura de **ese** guardado
  trajo un valor: un dato que ya venía persistido de una prueba anterior no se presenta como
  leído hoy. Un intento de lectura fallido tampoco fecha nada. La primera versión usaba «se
  intentó leer» en lugar de «se leyó», y la regresión de valor histórico lo detectó.

### Compatibilidad histórica

Los dos campos nuevos llevan `#[serde(default)]`: una sesión guardada antes de C.1.B se lee
sin ellos y ambos quedan en `None`, que significa **desconocido**. No se convierte lo ausente
en `false`. No se migra ni se reescribe nada: las instantáneas históricas son inmutables y no
se reconstruyen. `revision_motor` sigue en `None` de forma deliberada: copiarlo exigiría
decidir qué revisión del motor corresponde a una foto, y esa decisión no se ha tomado.

### Limitaciones de procedencia y temporalidad

- **`revision_motor` permanece desconocida.** La foto de sesión la guarda en `None`. No es un
  hueco por descuido: no se ha establecido qué revisión del motor debe constar en una foto de
  configuración, así que no se inventa.
- **`cambios_sin_guardar` tiene cobertura automatizada, pero no queda confirmado por una
  grabación real.** En la Prueba 5 el valor es `null`, coherente con el flujo, pero no
  demuestra la propagación en el anfitrión.
- **La procedencia no es ejecución.** `comando_confirmado` describe lo que el motor confirmó
  y `opciones_steam` lo que Steam tenía: ninguno de los dos prueba los argumentos realmente
  ejecutados, ni que la configuración siguiera activa durante toda la grabación. No se afirma
  lo contrario en ningún punto de la interfaz.
- **`temporalidad: desconocida` es una respuesta legítima**, no un fallo pendiente: sin
  ventana que contenga la captura, no se afirma nada.

### Observaciones residuales de auditoría (**no resueltas**)

Registradas para revisión; no se afirma que estén corregidas:

- Posible divergencia del comando de origen **histórico** respecto a la foto seleccionada.
- Recálculo del criterio de intento de lectura de Steam.
- Posibilidad de seleccionar un contexto de configuración vacío.

### Incidencias pendientes de C.1.D (**no se interviene aquí**)

- Guardado duplicado del mismo CSV y riesgo para la independencia estadística.
- Aviso falso de eliminación por alcanzar diez pruebas, reproducido de nuevo al guardar la
  Prueba 5.
- Acceso al detalle individual de pruebas históricas.
- «Mis pruebas» solo muestra comparaciones.
- Guía de guardado automático incoherente con la opción desactivada.
- Comparación automática y avisos sin una selección explícita de grupos.

La Prueba 4 duplicada la eliminó el usuario manualmente. La numeración monotónica de la
Prueba 5 es correcta. Las incidencias **visuales** quedan registradas para la Fase 6.

### Observación de documentación (no introducida por C.1.B)

`docs/IPC_MAP.md` declara «74 comandos, 74 registrados, 70 expuestos» verificados sobre
`85d640c`. El recuento real del árbol es **77 comandos, 77 registrados y 73 expuestos** en
`src/lib/api.ts`, y ya era así en `HEAD` antes de esta fase: C.1.B **no añade ningún
comando**, solo parámetros a `fijar_configuracion_de_sesion`. No se corrige aquí porque
queda fuera del alcance autorizado; queda registrado para actualizarlo con su commit propio.

### Validación automatizada

Rust **1500** pasan / 0 fallan / **32 ignoradas**; TypeScript **1277** en **82** ficheros;
**2777** pruebas superadas en total. Clippy `--locked --bins -- -D warnings` sin incidencias,
`tsc --noEmit`, `vitest`, `npm run build` y `git diff --check` correctos. Los cinco TSV de
evidencia conservan su SHA-256: `be24d270…`, `5fb2835b…`, `98d86400…`, `81088da6…` y
`7071090e…`.

**Adaptación estructural aceptada en `stats_b3.rs`**: se mantiene la excepción autorizada
—una línea de campo más el import—, que mapea `posterior_a_la_grabacion: true` a
`Temporalidad::PosteriorALaGrabacion`. No se amplía.

### Lo que esta fase **no** demuestra

- No demuestra la detección de juegos en el anfitrión: eso es validación real, y aquí solo se
  usa como evidencia la que el usuario aportó.
- No demuestra que la configuración estuviera activa durante la grabación.
- **No cierra por sí mismo C.1.C (hardware), C.1.D (recogida automática) ni H3.** C.1.C y su
  gate se cerraron después en `da5c598`, y C.1.D en `e9363b0`–`5071755`.

## 5.4.3.C.1.C — Gate de comparabilidad de hardware (H3) (**cerrada**, `da5c598`, CI verde)

Cierra el hallazgo **H3** de la auditoría A: el veredicto no comprobaba el hardware, así que
dos grabaciones de equipos distintos podían producir una conclusión interpretativa. **No
cambia ninguna fórmula, ningún margen, ningún umbral ni ningún formato persistido.**

### Contrato

- **Rust es la autoridad de la comparabilidad.** El frontend no clasifica ni reimplementa la
  regla: recibe el estado y los motivos ya decididos (`src-tauri/src/stats.rs`,
  `src-tauri/src/evaluacion.rs`).
- **El hardware procede de la grabación, no del sistema actual.** Fuente única:
  `snapshot.hardware_grabacion`, leída por `evaluacion::hardware_declarado`. Lo que se detecta
  al abrir la aplicación **no dice qué equipo grabó**, y no se usa para rellenar el hueco.
- **Tres estados** (`stats::EstadoDeComparabilidad`): `Compatible`, `Incompatible` y
  `Desconocido`. `Desconocido` no es un tercer valor intermedio de conveniencia: es «no consta».
- **Normalización conservadora.** `benchmarks::estado_de_hardware` compara **cada** grabación
  contra todas las demás (no solo las consecutivas) y decide con este orden:
  1. alguna pareja difiere de forma inequívoca → `Incompatible`;
  2. en otro caso, alguna ausente o indeterminada → `Desconocido`;
  3. solo con CPU **y** GPU conocidas y coincidentes en todas las parejas → `Compatible`.

  Dos campos ausentes **nunca** producen `Compatible`: antes se comparaban como cadenas vacías
  y dos huecos coincidían, que era afirmar lo que no se había medido.
  `evaluacion::conservador` combina la condición recibida con la recomputada quedándose con la
  **más severa** (`Incompatible` > `Desconocido` > `Compatible`): una condición de fuera no
  puede elevar a `Compatible` lo que las grabaciones no acreditan, ni relajar una más
  restrictiva.
- **Incompatible o Desconocido impiden conclusiones interpretativas**, favorables y
  desfavorables, **conservando las magnitudes descriptivas**. En la evaluación individual, sin
  `permiso_interpretativo` (que exige compatibilidad metodológica establecida **y** hardware
  compatible) no se publica ninguna preferencia, tampoco dentro de cada métrica; la magnitud,
  la dirección observada y los descartes se conservan, porque describir no es decidir. En
  grupos, `stats::veredicto_publicable` degrada `Mejora`/`Empeora` a `NoConcluyente` y
  `evaluar_conjunto` no cuenta esas métricas a favor ni en contra.
- **Individual y grupos son coherentes.** `veredicto_publicable` es la **única** vía del
  veredicto publicable por métrica en ambas superficies; una misma métrica no sale concluyente
  en una pantalla y no concluyente en otra.
- **`VersionDeInterpretacion` V2 y preservación de históricos V1.** Las evaluaciones nuevas se
  escriben con `evaluacion::METODOLOGIA_INTERPRETACION` (= `VersionDeInterpretacion::V2`). Las
  evaluaciones persistidas con V1 **se conservan como están**: no se reinterpretan ni se
  reescriben con las reglas nuevas.
- **`Desconocido` conserva su otro sentido.** Una grabación histórica sin instantánea no se
  reinterpreta como incompatible ni como compatible por omisión.

### Motivos expuestos

`evaluacion::codigos::HARDWARE_INCOMPATIBLE` (`hardware_incompatible`) y
`evaluacion::codigos::HARDWARE_NO_ACREDITADO` (`hardware_no_acreditado`). Los motivos los
produce Rust; TypeScript solo los traduce (véase C.1.D.4).

### Verificación acreditada

Commit `da5c598`, **CI verde** acreditado por el usuario. La batería `c1c_h3_*` de
`src-tauri/src/evaluacion/pruebas.rs` cubre hardware compatible (conserva el veredicto),
incompatible (bloquea mejora y empeoramiento) e histórico/ausente, en las **dos** superficies
públicas.

### Lo que este gate **no** garantiza

- **No valida la metodología estadística**: dice *si* puede publicarse una conclusión, no si
  la conclusión es correcta. Eso sigue dependiendo de C–F.
- **No corrige los nombres de GPU** que la propia planificación de 5.4 describe como falsa
  diferencia de hardware (`AMD Radeon RX 6600` frente a `RADV NAVI23`). La normalización
  actual detecta coincidencia o discrepancia de modelos identificados; dos denominaciones del
  mismo equipo pueden seguir dando `Incompatible`. Es deuda de la fase 5.4, no de este gate.
- **No recupera el hardware de grabaciones antiguas** que no lo registraron: quedan
  `Desconocido` y, por tanto, sin conclusión interpretativa. No hay migración ni reescritura.
- **`Incompatible` en un solo par basta** para inhabilitar la interpretación, aunque el resto
  coincida. Es la lectura conservadora deliberada, no un equilibrio de evidencias.

### 5.4.3 — validación empírica C–F (**aplazada por decisión expresa; no ejecutada**)

**Decisión de producto.** El usuario y ChatGPT han decidido, de forma explícita, **aplazar** la
validación empírica específica de la metodología estadística designada como **C–F**. No se ha
decidido por omisión ni por falta de tiempo: es una decisión registrada, con condiciones y
consecuencias.

**Qué significa exactamente el aplazamiento:**

- La fase 5 queda **funcional y técnicamente completada**. C–F **deja de bloquear** ese cierre.
- **No acredita la validez empírica de la metodología con juegos reales.** La metodología sigue
  sin estar validada empíricamente; lo aplazado es la comprobación, no la obligación.
- **No se declara ejecutado ni validado.** C–F sigue siendo trabajo **pendiente**.
- Su **definición, criterios de aceptación y ejecución** deben resolverse **antes de la
  distribución pública de Thoriapp en la fase 10**, o **antes** si llega a afectar a contratos
  funcionales o interpretativos necesarios para otras fases.
- **La experimentación sintética de B.1–B.4 conserva su valor y sus limitaciones** tal como
  están documentadas. Un aplazamiento no la degrada ni la convierte en validación real.
- **Las validaciones funcionales con juegos reales no la sustituyen.** Acreditan otra cosa.
- **Todas las deudas estadísticas y limitaciones conocidas permanecen registradas** (§5.4.3,
  matriz de hallazgos y §8 de `docs/evidencia-estadistica-b3-b4.md`).
- **No se modifica la metodología**: fórmulas, umbrales, `MIN_RUNS`, márgenes y criterios
  interpretativos quedan intactos.

> **Distinción que este documento mantiene.** Los **resultados experimentales** de B.1–B.4 son
> evidencia de su momento y no se reescriben. La **decisión de aplazar C–F** es una decisión de
> producto **posterior** y de otra naturaleza: no aporta ni retira evidencia empírica.

**Lo que consta con precisión:** la sigla `C–F` aparece únicamente en `STATUS.md` (fila de la
fase 5.4: «la metodología estadística aún no está validada con juegos reales») y en
`docs/evidencia-estadistica-b3-b4.md` §6.7. **No existe en el repositorio una definición
desglosada de qué contiene cada letra.** No se inventa aquí: enumerarla sería fabricar
requisitos.

**Lo que sí se puede afirmar, porque está documentado:**

- La fase 5.4.3 tiene **A** (auditoría estadística), **B.1–B.4** experimentación y
  consolidación, y **C.1.A–C.1.D** (fiabilidad de datos de la comparación). Todas cerradas.
- **La metodología estadística no está validada con juegos reales.** Toda la evidencia de
  B.1–B.4 es **sintética** (`docs/evidencia-estadistica-b3-b4.md` §6.1). Que 5.4.3 no esté
  cerrada es un hecho, no una impresión.
- `docs/evidencia-estadistica-b3-b4.md` §8 contiene una **propuesta escalonada de validación
  real** (dos rondas, 6 y 10 grabaciones) que **no se ha ejecutado** y que el propio documento
  declara competencia del usuario en su equipo.
- **Las validaciones reales con 7 Days to Die, Palworld, Deskrawl y Starsector** pertenecen a
  **5.3** y a bloques de identidad, recogida y persistencia. Acreditan detección de juegos,
  topología, identidad y persistencia; **no acreditan** los objetivos estadísticos de 5.4.3
  —tamaños de muestra, dispersión, márgenes, elegibilidad de percentiles ni validez de
  `MIN_RUNS`—.

**Candidatos metodológicos no aprobados.** `MIN_RUNS`, márgenes, umbrales, elegibilidad,
fórmulas y semillas **no se han tocado**. Los candidatos de
`docs/evidencia-estadistica-b3-b4.md` §7 siguen sin implementar.

**Estado de C–F:** **aplazada por decisión expresa** (arriba), **no cerrada**. Su ejecución se
exige antes de la distribución pública (fase 10), o antes si afecta a contratos funcionales o
interpretativos de otras fases. La fase 5 **no queda bloqueada** por C–F.

## 5.4.2 — Fiabilidad de la comparación de grupos (**cerrada A–E**)

Comparar grupos de grabaciones, no dos partidas sueltas. Cuatro subfases aprobadas y una
validación visual en cuatro rondas sobre la aplicación real de producción.

### Qué se decidió

- **A — Entrada de la comparación.** Resolución inequívoca de identificadores (`buscar_unico`)
  e identidad de juego reutilizada (`mismo_juego`), validando **todas** las parejas. Los fallos
  viajan **tipados** (`FallaDeGrupo`), no como texto que el frontend analice.
- **B — Contrato.** La ausencia se representa con `None`/`null`, nunca con un cero ficticio.
  La comparabilidad tiene **tres** estados: desconocido no es compatible. Se separan el ruido
  intragrabación, la variabilidad entre grabaciones, el margen práctico y la incertidumbre del
  bootstrap: son cuatro cosas distintas y se presentan por separado.
- **C — Selección.** Un único hook compartido (`useSeleccionDeGrupos`), selección explícita y
  descarte de respuestas obsoletas con una `generacion` monótona, que distingue **A→B→A** (la
  clave por sí sola no lo hace). Sin persistencia.
- **D — Veredicto.** Rust decide elegibilidad, suficiencia, comparabilidad y estado global;
  React presenta códigos. Hay favorable, desfavorable, mixto, parcial, no concluyente e
  insuficiente. No hay ganadora con comparabilidad desconocida o incompatible, y las pérdidas
  observadas se conservan siempre.
- **E — Validación integral.** Comprobación visual, integridad de los datos reales y cierre.

### Defectos encontrados y corregidos

| Defecto | Causa raíz | Corrección |
|---|---|---|
| BETA salía parcial | Fixture sin `snapshot`: hardware y esquema quedaban desconocidos. Declarar la metodología **no basta** | Instantánea en el fixture |
| La prueba de BETA no lo detectaba | Reproducía la secuencia **sin `contextualizar_grupo`**, paso que el IPC sí da | Cadena única `comparar_grupos_contextualizados` |
| Comparabilidad vacía se acreditaba | `comparabilidad_global` devolvía `Compatible` con lista vacía; una prueba lo fijaba como garantía | Lista incompleta ⇒ `Desconocido`; `Incompatible` sigue mandando |
| Cuatro condiciones duplicadas acreditaban | La completitud se medía **por longitud**: cuatro copias de una condición pasaban el corte | `comparabilidad_global` exige cada condición obligatoria **exactamente una vez**, sin sobrantes. No alcanzable por el constructor, pero la garantía pasa a vivir en quien decide |
| El selector ofrecía un solo juego | Fechas imposibles en los fixtures y **ninguna forma de cambiar de juego** | `juegos_del_historial` + desplegable |
| GAMMA no mostraba el descarte | El texto solo viajaba en el `title` de la fila: estaba en el DOM, no en pantalla | Se pinta a la vista bajo el veredicto |
| La prueba del descarte era vacua | Leía `getAttribute('title')`, no la visibilidad | Exige texto visible, con el JSON real del motor |

### Evidencia

- **Observada** (CachyOS, cuatro rondas, entornos aislados): ALFA mixto; BETA favorable con la
  pérdida visible; GAMMA con el descarte y el motivo a la vista; DELTA insuficiente; EPSILON
  parcial sin ganadora; selector y limpieza al cambiar de juego. Integridad de las tres
  carpetas reales idéntica en las cuatro rondas, con cero escrituras vigiladas.
- **Automatizada** (Docker): **2420 pruebas superadas** — 1167 Rust (1 ignorada) y 1253 de
  frontend. Duplicar una condición de comparabilidad hace fallar la prueba del constructor
  **y** cuatro de las directas; volver a la comprobación por longitud las rompe igual;
  retirar la defensa de la lista incompleta rompe 4; retirar el renderizado visible rompe 2.
- **El endurecimiento final se validó con pruebas automatizadas, no con una quinta ronda
  visual.** No cambia ningún resultado observable: los cinco escenarios sintéticos conservan
  sus estados (12/12 de `pruebas_fixtures_estados_documentados`) y la interfaz no se tocó.
- **Inferencia**: ninguna que sostenga un estado. Lo que no se comprobó en pantalla está
  marcado como tal en `docs/validacion-visual-grupos.md`.

### Limitaciones que se conservan

- La validación visual usa **fixtures sintéticos** en la app real: **no** es validación con
  videojuegos reales.
- La vigilancia no es recursiva, no identifica PID y comprueba instancias en un momento dado.
  **No** se afirma aislamiento absoluto.
- `cargo fmt --check` no está limpio por deuda **preexistente**: 24 archivos ajenos a esta
  fase. Verificado por **contenido**, no por cantidad de diferencias: en cada uno,
  `rustfmt` sobre la versión de `8883220` ya difiere de esa versión, así que el desajuste es
  anterior. `stats.rs` —el único que esta fase modificó— queda **sin diferencias**. No se
  reformateó código ajeno para taparlo.
- `sessions_service.rs` reaparece modificado por reflujo de `rustfmt` tras ejecutar la
  comprobación. Se demuestra que es cosmético (aplicar `rustfmt` a la versión de `HEAD`
  reproduce el árbol actual byte a byte) y se restaura a `HEAD`. **No forma parte del
  commit.**
- Tres avisos de `cargo audit` (`chrono`, `proc-macro-error`, `glib`) están permitidos y son
  anteriores a esta fase.

### Deuda reservada para 5.4.3

Validación estadística adicional; criterios de elegibilidad de percentiles (incluido si el
0,1 % low debe condicionar la elegibilidad, hoy decidido como «no decide»); justificación
empírica de márgenes y umbrales; limitaciones metodológicas de la comparación de grupos.

### Deuda reservada para fase 6 (UX/UI)

Contraste del desplegable de juegos; «Antes/Después» → «Referencia/Candidata»; separar Cambio
y Veredicto; columnas comprimidas; saltos de línea entre cifra y «%»; mejorar el recuento y
los motivos de descarte; separar la comparación individual de la de grupos; jerarquía de los
cuatro conceptos; redacción de mensajes técnicos; artefactos gráficos en capturas largas
(sin causa demostrada).

## 5.4.1.C.1 — motor de interpretación (**cerrado**)

Motor **puro** que traduce el contrato numérico de B (`BenchmarkComparison`) en el
semántico (`EvaluacionPersistida`): qué se puede afirmar de una comparación y con qué
apoyo. Sin reloj, sin disco, sin IPC y **sin conectar a producción**: el módulo se
registra con `#[cfg(test)] mod evaluacion;` y no lo referencia ningún camino de ejecución.

### Qué hace

- `evaluar(&BenchmarkComparison, &CondicionesDeComparacion) -> EvaluacionDeComparacion`.
  Sin `Result`: todo caso admitido tiene representación. Lo que falta es «no consta»,
  nunca cero.
- `condiciones_de(&BenchmarkComparison, Option<VariableEvaluada>)
  -> CondicionesDeComparacion`. Aplica el margen **`max(5 %, ruido combinado)`** y
  distingue tres cosas: ruido original **ausente** (`None`), **estimación con suelo**
  (el margen no baja de 5 %) y **margen aplicado** (lo que se guarda).

### Distinciones que el motor mantiene separadas

magnitud · dirección · apoyo · elegibilidad · preferencia · participación. Una métrica
puede tener magnitud y dirección observadas y **no** ser elegible: se registra y no decide.

Los niveles de **confianza** son un vocabulario cerrado y propio —`no_concluyente`,
`observada`, `insuficiente`—, **distinto** del de estado. Un estado dice *qué* cambió; la
confianza dice *qué lo sostiene*. Escribir `mejora` en el campo `confianza` es un error.

Códigos emitidos, sobre el campo `limitaciones`/`motivos` **existente** de B (sin campos ni
estados nuevos): `participo`, `dentro_del_margen`, `favorece_candidata`,
`favorece_referencia`, `sin_datos`, `valor_no_valido`, `no_elegible`, `apoyo_no_consta`,
`apoyo_insuficiente`, `evaluacion_parcial`, `perdida_observada_sin_evaluar`,
`cobertura_insuficiente_para_conclusion_global`, `sin_metricas_medibles`,
`compatibilidad_no_establecida`, `sin_margen`.

### Correcciones aplicadas durante la revisión final de C.1

1. **Un llamador podía fabricar compatibilidad.** `evaluar` aceptaba
   `CompatibilidadMetodologica::Establecida` para dos grabaciones sin metodología
   declarada y producía `mejora`. Ahora la compatibilidad se toma de los **benchmarks** y
   gana siempre el criterio más conservador: una condición externa no puede afirmar una
   comparabilidad que las grabaciones no establecen.
2. **`sin_cambio` sin margen.** Sin margen no se juzgó nada; el estado vacío caía en
   `sin_cambio`, que afirma que todo quedó dentro de un margen inexistente. Ahora es
   `datos_insuficientes` con motivo `sin_margen`.
3. **Preferencia superviviente a `solo_descriptiva`.** El estado decía «descriptiva»
   mientras cada métrica conservaba `FavorDeCandidata`: un ganador alcanzable por
   cualquier consumidor. Ahora la preferencia se neutraliza en las métricas.
4. **Ruido medido de cero confundido con ausente.** Se colapsaba `Some(0.0)` a `None`.
   Un 0 medido dice «no se detectó variación»; `None` dice «no se estimó».
5. **Participación derivada de la preferencia.** Una métrica dentro del margen participa
   (es la razón de `sin_cambio`) sin favorecer a nadie. `participo` se registra aparte.
6. **La confianza contenía códigos de estado.** `confianza` llevaba `mejora`,
   `sin_cambio`, `solo_descriptiva` o `datos_insuficientes`: el estado repetido. Ahora usa
   solo niveles de confianza. Además, superar el margen y ser elegible **no** dan confianza
   alta: como mucho, `observada` (se midió por encima del ruido de muestreo), que no es
   reproducibilidad demostrada.
7. **Una métrica excluida conservaba `favorece_referencia`.** El campo `preferencia` se
   neutralizaba, pero el motivo de preferencia ya se había añadido: el motivo afirmaba por
   la puerta de atrás lo que el campo negaba. Ahora se retiran los dos a la vez. La misma
   contradicción existía en `solo_descriptiva` (se retiraba `participo`, no `favorece_*`) y
   se ha corregido también. La métrica excluida conserva magnitud, dirección numérica y
   motivo de exclusión, pero no favorece a nadie.
8. **Fórmula de ruido duplicada.** El motor replicaba la cuadratura de
   `combined_noise`. Ahora la reutiliza directamente (`pub(crate)`). El valor combinado
   que se registra es el que devuelve esa función, con su suelo `MIN_NOISE`; el margen,
   en cambio, tiene su propio suelo del 5 %. Por eso 0/0 registra `3.0` de ruido y `5.0`
   de margen: no es una contradicción, son dos suelos distintos.
   Nota: `combined_noise` filtra `> 0`, así que no puede distinguir «0 medido» de
   «ausente»; esa distinción se resuelve en `condiciones_de` mirando los valores
   originales, sin tocar la función.

### Validación ejecutada

- `cargo test --locked --bins`: **991 aprobadas, 0 fallidas, 1 ignorada** (`--list`: 992).
  La ignorada es `anticheat::tests::manual_descarga_y_busca_appids_reales`, previa y manual.
- Inventario de pruebas frente a `ec32935` (`git worktree`, conteo real): **953 → 992**,
  **+39, 0 eliminadas**, las 39 de `evaluacion::`. No se modificó ninguna prueba anterior.
- `cargo clippy --locked --bins -- -D warnings`: **exit 0**.
- `cargo clippy --locked --bins --tests`: **exit 0**, **0 avisos en `evaluacion.rs`**.
  Quedan **53** avisos, todos de deuda previa acumulada (20 `benchmarks.rs`,
  12 `evidencia_proceso.rs`, 6 `launch_command.rs`, 4 `profiles.rs`, 3 `hw.rs`, 2 `net.rs`,
  2 `fixtures_procesos.rs` y 1 en `steam.rs`, `steam_launch.rs`, `sessions_service.rs` y
  `proceso_linux.rs`). Ninguno corresponde a `combined_noise` ni a los módulos
  experimentales de 5.4.3.B.1 (`stats/stats_b3.rs`, `stats/infra_experimental.rs`).
  La deuda registrada **no se amplió**; no se añadió ningún `#[allow]` nuevo.

#### 5.4.3.B.1 — deuda aceptada

- **Los 53 avisos de Clippy sobre `--tests` son deuda técnica pendiente y aceptada.** El
  CI compila con `--bins`, así que no bloquean; corregirlos no está autorizado. Al cerrar
  B.1. se comprobó que los ficheros tocados por el bloque no aportan ninguno.
- **Criterios de aceptación de bloques posteriores**: se fijan **antes** de ejecutar cada
  bloque experimental, y no se ajustan a posteriori a los resultados observados. Para los
  veredictos de mejora o empeoramiento, un efecto verdadero **exactamente igual al margen**
  pertenece a la frontera que no justifica una conclusión estricta más allá del margen. Esa
  clasificación es **independiente** de la cobertura del intervalo y de la tasa de falsos
  positivos bajo igualdad: son cantidades distintas y no se sustituyen entre sí.
- **Corrección de `engine.rs`** (`#[cfg(any(debug_assertions, test))]`): deuda preexistente
  **independiente de la metodología estadística**. Sin ella `cargo test --release` no
  compilaba. No altera el binario de producción: el bloque de aviso sigue bajo
  `debug_assertions` y el símbolo no aparece en el binario release.
- `npx tsc --noEmit`: exit 0. `npx vitest run`: **1058 aprobadas**, igual que en B.
- `npm run build`: exit 0. `npm audit --omit=dev`: 0 vulnerabilidades.
- `cargo audit --file Cargo.lock`: exit 0 con **3 avisos visibles**: `chrono`
  (RUSTSEC-2026-0543, unmaintained), `proc-macro-error` (RUSTSEC-2024-0370, unmaintained) y
  `glib` (RUSTSEC-2024-0429, unsound). No hay `audit.toml`, `deny.toml` ni exclusiones:
  el exit 0 viene de que son avisos y no vulnerabilidades, no de silenciarlos.
- `git diff --check`: exit 0. `rustfmt --check` en los dos ficheros nuevos: limpio.
- **Desconexión comprobada dinámicamente**, no por búsqueda de texto: `nm -C` sobre el
  binario de producción no contiene `thoriapp::evaluacion::`. Además, mutar
  `MIN_TIE_PERCENT` de 5 a 99 hace **fallar 4 pruebas**, lo que demuestra que la suite
  ejercita el motor de verdad (fichero restaurado e idéntico).
- **Reutilización del ruido comprobada por prueba**
  (`c1_el_motor_reutiliza_la_misma_funcion_de_ruido`): para nueve pares de entrada, lo que
  el motor registra coincide con `benchmarks::combined_noise`, y el margen con
  `max(combinado, 5 %)`.
- **Confianza y preferencia comprobadas por prueba**: `c1_la_confianza_usa_solo_codigos_de_confianza`
  (recorre los seis estados y exige un nivel de confianza, nunca el estado),
  `c1_una_metrica_excluida_no_favorece_a_nadie` y
  `c1_los_estados_sin_veredicto_no_favorecen_ni_fingen_confianza` (ningún estado sin
  veredicto deja preferencia ni por campo ni por motivo).
- **Compatibilidad con B comprobada por prueba** (`c1_la_evaluacion_parcial_es_soportada_por_b`):
  una evaluación parcial real sigue siendo `es_soportada()` y `corresponde_a()`, y conserva
  sus códigos tras la vuelta a disco. `es_soportada` valida solo versión y estado; los
  motivos y limitaciones son códigos abiertos por diseño, así que **C.2 no necesita
  adaptar nada** de la clasificación.

  **Matiz importante:** que `es_soportada()` sea `true` **no** garantiza la validez
  semántica de todos los campos. Solo comprueba la versión de metodología y que el estado
  esté en el vocabulario conocido; **no** valida `confianza`, `motivos`, `limitaciones` ni
  las métricas. Por eso los dos defectos anteriores (confianza con códigos de estado y
  preferencia contradictoria) pasaban `es_soportada()` sin objeción. La coherencia interna
  la garantizan las pruebas del motor, no el clasificador. **C.2 no debe ampliar el
  clasificador**; si en el futuro se quiere validar esa coherencia al leer de disco, es una
  decisión aparte y no se toma aquí.

### Limitaciones que se conservan (no las introduce C.1)

- Superar el margen **no** es una mejora reproducible ni significación validada: solo que
  las dos grabaciones midieron distinto más allá del ruido de muestreo.
- Un ruido de cero **no** demuestra ausencia de variabilidad real.
- La elegibilidad del 0,1 % low reutiliza el criterio operativo de `low01Reliability`
  (frontera real **9500** muestras: 9499 no, 9500 sí). Es un criterio operativo, **no** un
  mínimo estadístico validado.
- **No existe** criterio validado de elegibilidad para el 1 % low: decide cuando sus
  valores constan. Su revisión es 5.4.3.
- El ruido combinado **no** se duplica: el motor llama a `benchmarks::combined_noise`, que
  pasó de `fn` a `pub(crate)` (cambio de visibilidad de una línea, sin tocar fórmula,
  entradas ni resultados).
- D1 (`save_comparison` guarda `evaluacion: None`), D2, D3 y D9 **siguen abiertos**: son
  C.2/C.3.

### Cierre

C.1 queda **cerrado** con aprobación explícita. El motor es lógica pura: no se ha tocado la
persistencia (`save_comparison` sigue guardando `evaluacion: None`) ni se ha conectado a
producción. La única modificación fuera del módulo es el cambio de visibilidad de
`combined_noise` (`fn` → `pub(crate)`) y el registro `#[cfg(test)] mod evaluacion;`.

**Recuento de pruebas**

| Plano | Aprobadas |
|---|---|
| Rust (`cargo test --locked --bins`) | **991** |
| TypeScript (`vitest`) | **1058** |
| **Total** | **2049** |

- **39 pruebas nuevas** respecto a B (`ec32935`), todas de `evaluacion::`.
- **Cero eliminadas.** Inventario: 953 → 992 registradas.
- **Una ignorada preexistente**: `anticheat::tests::manual_descarga_y_busca_appids_reales`
  (prueba manual con red, ya estaba así en B).
- **42 avisos de Clippy en código de pruebas**, todos de deuda previa; ninguno en
  `evaluacion.rs` y sin ningún `#[allow]` añadido. `--bins` limpio con `-D warnings`.
- **Tres avisos de `cargo audit`** (`chrono` RUSTSEC-2026-0543, `proc-macro-error`
  RUSTSEC-2024-0370, `glib` RUSTSEC-2024-0429), visibles y **sin exclusiones** ni
  `audit.toml`: el exit 0 refleja que son avisos y no vulnerabilidades.

**Estado del motor**: puro y **desconectado de producción**, comprobado sobre el binario
(`nm -C` no contiene `thoriapp::evaluacion::`) y por el registro `#[cfg(test)]`.

### Pendiente para C.2 y C.3

- **Activación coherente** de evaluación, persistencia y presentación: que
  `save_comparison` calcule y persista la evaluación en la **misma escritura**, con
  `evaluada_en` e ids, sin confiar en el frontend.
- **Correspondencia entre vista previa confirmada y evaluación guardada**: lo que el
  usuario ve antes de guardar debe ser lo que queda en disco.
- **Coherencia semántica de las evaluaciones generadas**: hoy la garantizan las pruebas del
  motor; al activar la persistencia hay que asegurar que sigue habiendo **una** fuente de
  verdad y no dos intérpretes en desacuerdo (D2).
- **Distinción entre evaluación soportada y evaluación semánticamente válida**:
  `es_soportada()` solo valida versión de metodología y vocabulario del estado; **no**
  valida `confianza`, `motivos`, `limitaciones` ni métricas. No debe presentarse como
  garantía de corrección semántica.
- **Presentación de la confianza observada sin afirmar reproducibilidad**: `observada` dice
  que se midió por encima del ruido de muestreo, no que el resultado se reproduzca.

### Limitaciones metodológicas (pendientes de 5.4.3)

- Superar el margen **no** es mejora reproducible ni significación validada.
- Un ruido de cero **no** demuestra ausencia de variabilidad real.
- La elegibilidad del 0,1 % low reutiliza el criterio operativo de `low01Reliability`
  (frontera 9500 muestras): es operativo, **no** un mínimo estadístico validado.
- **No existe** criterio validado de elegibilidad para el 1 % low.
- D1, D2, D3 y D9 siguen abiertos: son C.2/C.3.

## 5.4.1.C.2 — integración y persistencia atómica (**cerrado**)

Ruta interna que genera la evaluación en Rust y la guarda **en la misma escritura atómica**
que la comparación, con confirmación de la vista previa. **No está conectada a ningún
comando IPC**: `main.rs` no se ha tocado y el binario de producción no contiene ningún
símbolo nuevo. La activación es C.3.

### Qué se ha añadido

- `evaluacion::ConfirmacionDeVistaPrevia { comparacion, evaluacion }`: la confirmación no
  es una huella ni un testigo, son **los dos objetos** que Rust generó. React los devuelve
  como **expectativa**; nunca son datos autoritativos.
- `evaluacion::comprobar_confirmacion(&confirmada, &recalculada) -> Result<(), MotivoDeRechazo>`
  con cuatro motivos: `valor_no_persistible`, `evaluacion_no_corresponde`,
  `entradas_cambiadas`, `significado_cambiado`.
- `benchmarks::vista_previa_evaluada`: vista previa **real**, con las mismas funciones que
  el guardado (`comparacion_entre` + `evaluar_comparacion`) y búsqueda **inequívoca**.
- `benchmarks::comparacion_entre`: única función que construye la comparación;
  `comparar_en` (comandos antiguos) y la vista previa desembocan en ella, así que no hay
  dos formas de comparar.
- `benchmarks::buscar_unico`: exige que un identificador corresponda a **exactamente un**
  registro; dos o más lo rechazan. Es más estricta que `find` y solo la usa la ruta nueva.
- `benchmarks::evaluar_comparacion`: **único** punto donde se aplica la metodología; sella
  `evaluada_en` e ids.
- `benchmarks::comprobar_coherencia`: verificación estructural antes de escribir. **No**
  recalcula el veredicto; comprueba vocabulario de confianza, concordancia
  preferencia/motivos, excluidas sin preferencia y compatibilidad. No amplía
  `es_soportada()`.
- `benchmarks::guardar_comparacion_evaluada(rutas, confirmacion, variable)`.
- `benchmarks::adquirir_cerrojos`: orden único `CERROJO_BENCHMARKS` →
  `CERROJO_COMPARACIONES`.
- Extracciones sin duplicar lógica: `comparar_en` (usada por `compare_benchmarks` y por la
  ruta nueva) y `try_load_benchmarks_data_de`.

### Por qué la confirmación son dos objetos y no un hash

El estado global no identifica una comparación: dos `mejora` pueden diferir en métricas,
margen, preferencias y limitaciones. Y la evaluación sola no basta: hay cambios en las
entradas (comando, procedencia) que **no** alteran el veredicto y sí alteran lo que se
guardaría. Hay prueba de ambos casos
(`c2_cambio_de_entradas_que_conserva_la_misma_evaluacion_se_rechaza`).

`evaluada_en` queda **fuera** de la igualdad de significado: es el instante del registro, no
lo que se afirma. No hay tolerancias numéricas.

### La igualdad se corrigió: la forma serializada perdía información

La primera versión comparaba la **forma serializada** para evitar que `NaN != NaN` hiciera
imposible guardar. Al revisarla se comprobó que ese mecanismo **funde casos distintos**:
`serde_json` serializa `NaN`, `+inf` y `-inf` **los tres como `null`**, y `null` es también
lo que produce un valor ausente. Cuatro entradas distintas —tres no finitas y «no consta»—
tenían la misma representación, así que dos confirmaciones diferentes se habrían aceptado
como iguales.

Ahora la igualdad es **campo por campo**: los `f64` se comparan por bits (`to_bits`, función
total, y `NaN` coincide consigo mismo), los opcionales distinguen **ausente** de
**presente**, y el resto usa su propia igualdad. Se cubren los dos riesgos opuestos: no
colapsar lo distinto y no rechazar lo idéntico.

Queda una diferencia real entre Rust y JavaScript que **no** se puede resolver en el
mecanismo: `JSON.stringify` convierte `-0` en `0` y pierde precisión por encima de 2⁵³. Por
eso no se confía en la representación de React: la decisión se toma sobre lo que Rust
recalcula. Una confirmación que sobreviva al viaje con diferencias de redondeo no coincide
con la recalculada y se rechaza, que es el lado seguro.

### Los valores no finitos se rechazan antes de escribir

Un `f64` no finito en un campo **obligatorio** se serializa como `null` y el archivo deja
de poder leerse (`invalid type: null, expected f64`): no es un problema de presentación, es
un archivo escrito que se pierde. `save_benchmark` **no** sanea esos valores (0
comprobaciones `is_finite`). La ruta evaluada sí: `comprobar_confirmacion` devuelve
`valor_no_persistible`. El análisis real filtra no finitos, así que un valor así solo puede
llegar de datos históricos o de un llamador que se equivoque; el guardado no lo propaga.

### Cerrojos

Se toman **los dos**, una sola vez, antes de leer, y cubren lectura, evaluación,
comprobación y escritura. Si la confirmación falla, **no se escribe nada**. Ninguna función
llamada bajo ellos toma cerrojo (`load_*`, `save_*`, `comparar_en`: 0 apariciones), así que
no hay adquisición recursiva. No se mantiene ningún cerrojo entre viajes de IPC.

### Contradicción de la auditoría previa sobre `save_benchmark` — resuelta

La afirmación anterior de que `save_benchmark` «solo añade» era **incorrecta**. Recibe un
`Benchmark` completo, con su `id`, del llamador y hace `push` **sin comprobar unicidad**. El
`id` se genera con resolución de **segundo** (`bench_{timestamp}`), así que dos análisis en
el mismo segundo producen el mismo id. Consecuencia: **puede haber ids duplicados** y
`find` se queda con el primero. Queda registrado como comportamiento real con prueba
(`c2_save_benchmark_no_garantiza_ids_unicos`, `c2_con_ids_repetidos_se_toma_la_primera`).
No se ha cambiado: deduplicar sería alterar el contrato de B.

La ruta evaluada **no hereda** esa ambigüedad: `buscar_unico` rechaza un identificador que
corresponda a dos registros, tenga el contenido idéntico o distinto, sin escribir nada. Los
duplicados **ajenos** a la comparación pedida no la bloquean (si no, un duplicado antiguo de
otro juego impediría comparar cualquier cosa).

Deuda técnica **independiente**: el generador de ids tiene resolución de segundo y
`save_benchmark` no comprueba unicidad. La ruta evaluada lo rodea, no lo arregla.

### Validación ejecutada

- `cargo test --locked --bins`: **1042 aprobadas, 0 fallidas, 1 ignorada** (la manual de
  anticheat, preexistente). **+51** respecto a C.1 (991 → 1042). **0 pruebas eliminadas.**
- `cargo clippy --locked --bins -- -D warnings`: **exit 0**.
- `cargo clippy --locked --bins --tests`: **42 avisos, exactamente la deuda previa**;
  **0 en `evaluacion*` y 0 en la zona nueva de `benchmarks.rs`**. Sin `#[allow]`.
- `rustfmt --check` en los ficheros de `evaluacion`: limpio. No se reformateó nada ajeno.
- `cargo build --locked --bins`: exit 0. `cargo audit`: exit 0, los mismos **3 avisos**.
- Frontend **sin cambios**: `tsc` exit 0, `vitest` **1058**, `build` exit 0, `npm audit` 0.
- `git diff --check`: exit 0.
- **Ruta inactiva comprobada dinámicamente**: `nm -C target/debug/thoriapp` no contiene
  `thoriapp::evaluacion`, `guardar_comparacion_evaluada` ni `adquirir_cerrojos` (0).
  `main.rs` sin cambios: ningún comando IPC nuevo.

### Contrato de transporte (serialización por IPC)

`ConfirmacionDeVistaPrevia` deriva `Serialize`/`Deserialize` porque viajará por IPC en C.3.
**No es un cambio de esquema persistido**: no se escribe en ningún archivo en esa forma, y
el archivo de comparaciones sigue con su versión y sus campos.

El viaje se prueba **de verdad**, no simulado: Rust → JSON → `JSON.parse` +
`JSON.stringify` en Node → deserialización Rust → confirmación → persistencia. Si Node no
está disponible, la prueba **falla** en vez de omitirse, porque el viaje es justamente lo
que se prueba (`c2_transporte_por_node_conserva_la_confirmacion`,
`c2_transporte_conserva_valores_normales`).

El resultado es el que importa para decidir el diseño:

- **Datos normales**: se conservan **bit a bit**. FPS con decimales (`59.94`, `143.98`), el
  clásico `0.1 + 0.2`, porcentajes con muchos decimales, `2.5`, cero real y
  `total_frames` (144 000 — siete órdenes de magnitud por debajo de 2⁵³). Una vista previa
  **sin modificar se confirma y se guarda** después del viaje.
- **Extremos sintéticos**: `-0.0` pierde el signo y un entero por encima de 2⁵³ pierde
  precisión. Ninguna medición real los produce; si llegaran, la igualdad canónica los
  detecta y la confirmación se **rechaza** (el lado seguro). El límite exacto 2⁵³ sí se
  conserva.

**No hay problema de transporte con datos normales**, así que no se ha cambiado el diseño:
ni tolerancias, ni huellas, ni testigos. La pérdida de precisión solo aparece en casos que
la aplicación no genera.

### Limitaciones que se conservan

- La ruta nueva **no está conectada**: `save_comparison` sigue guardando
  `evaluacion: None` (D1). C.3 es quien la activa.
- `es_soportada()` **no** valida la coherencia semántica completa; `comprobar_coherencia`
  sí comprueba lo estructural, pero sigue siendo una comprobación de invariantes, no una
  segunda interpretación.
- Los cerrojos son **intraproceso**: dos instancias de la aplicación no se protegen entre
  sí (fase 9).
- Sigue sin criterio validado de elegibilidad del 1 % low ni significación validada
  (5.4.3). Superar el margen no es una mejora reproducible.
- D2 (dos intérpretes) y D9 (ganador por signo en `TablaMetricas`) siguen abiertos: C.3.

**Recuento**: Rust **1042** + TypeScript **1058** = **2100** aprobadas.

### Cierre

C.2 se **cierra** con la aprobación oficial tras dos rondas de revisión. El criterio del
cierre es que la ruta interna generada por Rust quede **demostrada y sin activar**:

- La confirmación es **conjunta** (comparación + evaluación) y la vista previa que la
  produce usa las mismas funciones que el guardado.
- Un rechazo **no toca ningún archivo** (contenido y `mtime` idénticos).
- La persistencia es **una sola escritura atómica** con la comparación y su evaluación, y
  lo guardado sale del **recálculo**, nunca del llamador.
- La igualdad de significado **no pierde información** (corregida tras detectar el colapso
  de `NaN`/`±inf`/ausente en la forma serializada) y el contrato de transporte se verificó
  con un viaje real por Node.
- Los identificadores ambiguos se **rechazan** en la ruta nueva.
- La ruta está **inactiva**: `main.rs` sin cambios, 0 símbolos nuevos en el binario, ningún
  comando IPC (`nm` y `git diff` como evidencia).

**Lo que C.2 no cierra**: la activación es C.3 (`save_comparison` sigue guardando
`evaluacion: None`, D1); el generador de ids con resolución de segundo y la falta de
comprobación de unicidad en `save_benchmark` quedan como **deuda técnica independiente**;
la coherencia semántica completa y los criterios de 5.4.3 y 9 siguen abiertos.

### Correspondencia con la auditoría de C.2

La primera revisión añadió **18** pruebas sobre las 25 comunicadas (43). La segunda añadió
**8** más (51 en total): contrato de transporte (3), fallo de escritura (1), rechazo sin
tocar archivos (1), no finitos opcionales/obligatorios (3).

| Punto | Qué se añadió | Pruebas |
|---|---|---|
| 1. Igualdad sin pérdida | no finitos distintos entre sí y de ausente, `0.0`/`-0.0`, `None`/`Some(0)`, finitos distintos, regresión del colapso serializado, rechazo de `valor_no_persistible`, **cobertura de todos los campos** | 7 |
| 2. Identificadores ambiguos | duplicado distinto, duplicado idéntico, ausente, único, duplicados ajenos | 5 |
| 3. Vista previa real | flujo completo vista previa → JSON → confirmación → guardado, `evaluada_en` como instante del guardado | 2 |
| 4. Concurrencia | guardados concurrentes sin interbloqueo, lectura concurrente con guardado | 2 |
| 5. Persistencia | lo persistido viene del recálculo, margen registrado | 2 |
| 1b. Contrato de transporte | viaje real por Node (vista previa completa y valores normales), extremos sintéticos | 3 |
| 4b. Fallo de escritura | `rename` fallido no deja registro parcial ni `.tmp` | 1 |
| 4c. Rechazo sin efectos | contenido **y `mtime`** intactos en los dos archivos | 1 |
| 1c. No finitos | obligatorio → archivo ilegible; opcional → se vuelve ausente; los dos se rechazan antes de escribir | 3 |

Las pruebas de la **cobertura de campos** y de la **igualdad de no finitos** encontraron
defectos reales en la primera versión (colapso de `NaN`/`±inf`/ausente), que se corrigieron.

Una prueba de concurrencia escrita para esta revisión **se interbloqueó**: tomaba los dos
cerrojos en el hilo padre y los retenía mientras los hilos hijos intentaban adquirirlos
(`Mutex` no es reentrante). El defecto era de la prueba, no del código; se corrigió y ahora
cada hilo toma los suyos.

## 5.4.1.C.3 — presentación y activación del motor (**implementado, sin cerrar**)

C.3 activa el motor de C.1 y la persistencia de C.2 sobre la interfaz real: **una sola
fuente de verdad** (`evaluar_comparacion`), **un solo modelo de presentación** y **ningún
intérprete en frontend**. Se entrega como bloque C.3.a–d. **No se declara cerrado**: falta
la validación real en el equipo (ver «Limitaciones»).

### Qué se ha activado

Dos comandos IPC sustituyen a los antiguos, sin ruta alternativa:

| Antes | Ahora |
|---|---|
| `compare_benchmarks` | `compare_benchmarks_evaluada(baseline_id, test_id, variable)` |
| `save_comparison` | `save_comparison_evaluada(confirmacion, variable)` |

- La comparación **no existe sin evaluación**: la vista previa devuelve
  `ConfirmacionDeVistaPrevia` (comparación + evaluación) y el guardado **solo** acepta esa
  confirmación. No hay un estado intermedio con la comparación pero sin evaluación.
- El guardado **recalcula** y compara con la confirmación (C.2). Lo persistido sale del
  recálculo, nunca del llamador.
- Los comandos antiguos están **retirados** de `main.rs` y de `api.ts`.

### Contrato de errores tipados

`ErrorDeEvaluacion` es **contrato IPC**, no formato en disco: viaja con
`#[serde(tag = "tipo", rename_all = "snake_case")]` y seis variantes —
`confirmacion_rechazada { motivo }`, `grabacion_inexistente`, `identificador_ambiguo`,
`comparacion_ya_existente { comparacion_id }`, `lectura_fallida { archivo, mensaje }` y
`escritura_fallida { mensaje }`.

El frontend decide por **discriminante**, nunca por el texto:

- `confirmacion_rechazada` con motivo `entradas_cambiadas` o `evaluacion_no_corresponde`
  significa «los datos cambiaron, repite la vista previa» — no un error del usuario.
- `comparacion_ya_existente` **no** es un fallo: es que ya estaba guardada.
- Un error de **transporte** (IPC caído, timeout) no es `ErrorDeEvaluacion`: no afirma nada
  sobre el disco. Se relee la lista y se busca **el par**; si el par está, el guardado
  ocurrió; si no se puede saber, se conserva la incertidumbre (`desconocido`) y **no se
  ofrece volver a guardar**, porque repetir podría chocar con el duplicado sin que el
  usuario sepa cuál es el estado real.

`MotivoDeRechazo::codigo()` ya existía en C.1 y se **reutiliza**; los discriminantes nuevos
son operativos (qué hacer), no metodológicos (qué se puede afirmar).

### Un solo modelo de presentación

`src/lib/presentacionEvaluacion.ts` es la **única** función que decide qué se enseña, y la
consumen las tres vistas: `BenchmarksView` (vista previa y recién guardada),
`SavedComparisonDetail` (detalle) y `DashboardView` (listado). Retirados
`lib/interpretacion.ts`, `lib/evaluacionGuardada.ts` y toda tabla de estados propia.

Reglas que la forma del modelo hace difíciles de incumplir:

- **`quienFavorece` solo copia `estado`**: es `null` salvo `mejora` o `empeora`. `mixto`,
  `sin_cambio`, `datos_insuficientes` y `solo_descriptiva` **no tienen ganadora**, aunque
  alguna métrica suba un 20 %.
- **`MetricaPresentada` no tiene `mejor` / `peor` / `esMejora`**: quien pinta no puede
  deducir un veredicto de un número porque el número no tiene esa forma.
- **Estabilidad es descriptiva** y solo se calcula de lo medido (`estabilidad.ts`, fuera del
  motor). Rust no tiene clave de estabilidad: no se evalúa, no se persiste, no da ganadora.
  El texto de la vista lo dice explícitamente.
- **Ruido combinado ≠ margen aplicado**: son dos campos distintos. El margen es
  `max(5 %, ruido)`; confundirlos haría creer que un ruido del 3 % basta para afirmar algo.
- **`sin_cambio` no es equivalencia**, y observado no es reproducibilidad (los códigos de
  confianza se presentan como son: `provisional`, `observada`, `no_concluyente`,
  `insuficiente`).
- **`conclusion` y `within_noise`** se conservan con su formato y significado, pero **no son
  fuente de interpretación**: nadie decide nada a partir de ellos.

### Cuatro estados, no dos

`estadoDeEvaluacionGuardada` distingue `no_registrada` (histórica), `soportada`,
`no_soportada` (metodología de otra versión: se conserva y se dice) y `malformada`
(registro truncado). El respaldo del frontend solo actúa si el campo de Rust no viene; la
clasificación de Rust manda siempre. `presentarGuardada` **no lanza**: un registro ilegible
se presenta como `malformada`, sin romper la pantalla ni inventar narrativa.

Las comparaciones **históricas** conservan sus datos y su narrativa original identificada
como histórica; **no** se les genera veredicto nuevo.

### Concurrencia en React

`useComparison` garantiza, con pruebas:

- **Invalidación inmediata** al cambiar de selección (par o variable).
- **Respuestas obsoletas descartadas**, incluido **A→B→A**: un token creciente impide que la
  respuesta de la primera A se acepte al volver, aunque los ids coincidan.
- **Protección síncrona** (`useRef`) contra el doble guardado: dos clics en el mismo tick
  envían **un** guardado.
- Las **relecturas fuera de orden** no pisan lo reciente.

### Validación ejecutada

| Comprobación | Resultado |
|---|---|
| `cargo test --locked --bins` | **1052 passed, 1 ignored** |
| `cargo clippy --locked --bins -- -D warnings` | limpio |
| `cargo clippy --locked --all-targets` | 42 avisos, **los mismos** que antes del cambio (deuda registrada, no ampliada) |
| `npx tsc --noEmit` | limpio |
| `npx vitest run` | **1074 passed**, 78 ficheros |
| `npm run build` | OK |
| `npm audit --omit=dev` | 0 vulnerabilidades |
| `cargo audit --file Cargo.lock` | 3 avisos preexistentes, ya registrados |
| `git diff --check` | limpio |
| `Cargo.toml` / `Cargo.lock` | **sin cambios** |

### Inventario de pruebas de C.3

**Nuevas (TS)**: `presentacionEvaluacion.test.ts` (32), `useComparison.test.tsx` (23).
**Nuevas (Rust)**: módulo `pruebas_c3_activacion` (11), serialización del contrato de
errores y no-dependencia del texto incluidas. **Reescritas**: `verdict.test.tsx` (18),
`consistencia.test.tsx` (30), `SavedComparisonDetail.test.tsx` (66),
`sinReinterpretacion.test.ts` (12), `DashboardView.test.tsx` (14).
**Retiradas**: `interpretacion.test.ts` y `evaluacionGuardada.test.ts`, porque el módulo que
probaban **ya no existe**; su cobertura semántica vive ahora en `presentacionEvaluacion.test.ts`
y su guardia estructural en `sinReinterpretacion.test.ts`. Ninguna se retiró para tapar un
fallo.

**Total TS: 78 ficheros, 1095 pruebas. Rust: 1053 + 1 ignorada.**

Las pruebas que debían detectar un defecto se verificaron **inyectándolo**: se rompió el
guardia y se comprobó que la prueba fallaba (relecturas fuera de orden; discriminante de
`FallaDeBusqueda`; presentación sin cobertura global).

### Correcciones tras la revisión de solo lectura

| # | Defecto | Corrección |
|---|---|---|
| 1 | `es_ambiguous` clasificaba por `.contains()` del mensaje | `FallaDeBusqueda { NoEncontrada, Ambigua }` devuelto por `buscar_unico`; `match` en `resolver_unico`; `es_ambiguous` eliminada. Pruebas: el texto cambia, el discriminante no. |
| 2 | `guardadoPerdido='recuperado'` se declaraba con solo el par de ids | Estado nuevo `par_existente`: hay una prueba guardada de ese par, pero **no** se confirma que sea la del intento. Sin par o relectura fallida → `desconocido`. `puedeGuardar` bloquea cualquier duda. **No** se añadió una segunda igualdad de dominio en TS: se retiró `evaluacionCorrespondeA`, que quedó sin consumidores. |
| 3 | `evaluacionCorrespondeA` era código muerto | **Eliminada** con su prueba (la autorización no permitía usarla para confirmar la evaluación). |
| 4 | Sin prueba de relecturas fuera de orden | Añadido token al listado (`tokenListado`) y prueba con promesas diferidas que resuelve la vieja después de la nueva. La relectura del guardado perdido pasa por el mismo camino: ya no esquiva el token. |
| 5 | Sin prueba de respuesta tardía de guardado | Pruebas con promesas diferidas: fallo tardío de un guardado anterior no contamina la selección nueva; A→B→A en vuelo; la selección nueva pide su propia vista previa. |
| 6 | **Evaluación parcial presentada como victoria global** | Nuevo veredicto `cambio_parcial`; `quienFavorece: null` y `tono: neutro` cuando no hay cobertura global. La cobertura consume los códigos del motor y cuenta `indistinto` como evaluada, sin recalcular umbrales. `tituloDeCabecera` y la fila de «Mis pruebas» dicen «en parte de las métricas». Regresiones con el caso **real ejecutado** (0,1 % low a −50 % no elegible → parcial; el mismo caso con 20 000 muestras → `mixto`). |

### Limitaciones de esta entrega

- **`MockRuntime` de Tauri descartado como evidencia.** Se añadió la dev-feature `test` y se
  escribieron pruebas de transporte real. En este proyecto **la ACL de la app rechaza los
  comandos propios en el binario de test** («not allowed. Plugin not found») antes de
  llegar al comando: el viaje mide el arnés, no el contrato de C.3. Se **retiraron** las
  pruebas y la feature (`Cargo.toml` y `Cargo.lock` vuelven a HEAD) en vez de presentar un
  verde que no demuestra lo que dice. **Consecuencia**: el transporte IPC real de los
  comandos nuevos **no está cubierto por pruebas automáticas**; lo cubre el protocolo manual
  en CachyOS.
- **Niveles de evidencia**: dobles de frontend (Vitest), Rust por dentro (`cargo test`) y
  viaje JSON por Node (C.2). **Ninguno demuestra la detección real ni el comportamiento en el
  equipo del usuario**; eso exige la validación manual.
- **Xvfb disponible** en el contenedor, pero **no se arrancó la app**: sin pantalla real no se
  valida nada visual, y arrancar Tauri aquí no probaría la interfaz del usuario.
- El 1 % low **sigue sin criterio de elegibilidad validado**; la elegibilidad del 0,1 % low
  reutiliza la frontera operativa de `low01Reliability` (9500 muestras), que es operativa y
  no estadística. Pendiente de 5.4.3.
- La detección simultánea Heronite + Heroic sigue **aplazada** y no la toca C.3.
- **Cobertura de concurrencia acotada a dobles**: las pruebas controlan el orden de las
  promesas del módulo `api`, no el temporizado real de WebKitGTK. Que el hook descarte
  respuestas obsoletas **no garantiza** que la interfaz real no muestre nunca un parpadeo.

### Correcciones de presentación (inventario reconciliado C3-01…C3-26)

Bloque de presentación dentro de C.3: **no toca el motor** (C.1), la confirmación (C.2), la
persistencia (B) ni la metodología (A). `git diff` sobre `evaluacion.rs` muestra **solo** el
`mod` de pruebas de C3-20; en `benchmarks.rs` no cambia ninguna fórmula, umbral ni el motor de
grupos.

**Procedencia de los identificadores.** Las descripciones de **C3-01 a C3-09** proceden de
las observaciones de la validación real anterior y las aportó el responsable del proyecto al
autorizar este bloque; **C3-14 a C3-26** se observaron al revisar la presentación. Ninguna
de las dos listas estaba escrita en el repositorio: las descripciones de C3-01 a C3-09 se
incorporan aquí **desde esa aportación**, no reconstruidas de memoria. C3-04 se marca como
corregida solo después de comprobar que la narrativa original **existe** en los datos y viaja
hasta la interfaz (ver más abajo).

**Estado de cada fila.** *Implementada* = el defecto está corregido en el código y hay una
prueba que lo detecta. *Validada en CachyOS* = además se ha visto corregido en el equipo
real. **Ninguna fila de esta tabla está validada en CachyOS todavía**: ese es precisamente el
paso pendiente, y por eso C.3 no se cierra.

| Id | Defecto observado (descripción aportada) | Corrección implementada | Referencias | Evidencia | Estado |
|---|---|---|---|---|---|
| C3-01 | Evaluación malformada confundida con histórica en Dashboard y detalle guardado | `presentarGuardada` conserva la clasificación de Rust (`malformada`/`no_soportada`) en vez de degradarla a `no_registrada`; ambas vistas consumen el mismo modelo | C3-15 (misma causa: la clasificación se perdía al presentar) | `regresionesC3.test.ts` (C3-15/C3-01) | Implementada |
| C3-02 | Colores y preferencias visuales sin evaluación válida | El color de cada métrica sale de `metricas[].preferencia` del modelo; sin evaluación válida no hay preferencia y no hay color de mejora | C3-14, C3-21 (misma causa raíz: el color se decidía por el signo) | `SavedComparisonDetail.test.tsx` (dos pruebas de color/preferencia) | Implementada |
| C3-03 | Estabilidad presentada con colores de preferencia, pese a ser descriptiva | La estabilidad es una fila **descriptiva** explícita: ni color de preferencia ni preferencia en el modelo | C3-08, C3-16, C3-21 | `BenchmarksView`/`DetailsTable`: `estado='descriptiva'`; matriz de coherencia | Implementada |
| C3-04 | Narrativa histórica original no visible; pendiente de verificar su existencia y conservación | **Verificado antes de tocar nada**: `conclusion` existe (`types.ts:557`), la genera Rust (`texto_comparacion`, `benchmarks.rs:3425`), se persiste y **ningún componente la mostraba**. Se añade `narrativaOriginal` al modelo y el bloque «Lo que decía esta prueba» la enseña **tal cual**; si falta, no se fabrica | — | `regresionesC3.test.ts` (no se fabrica / se devuelve sin reescribir / en blanco no cuenta) | Implementada |
| C3-05 | Detalle guardado de evaluación parcial con conclusión global favorable, contradictoria con Dashboard | El veredicto parcial no anuncia ganador global (`quienFavorece: null`); ambas superficies parten del mismo modelo, así que no pueden contradecirse | C3-18 (contador), C3-24 (estados) | `matrizCoherencia.test.tsx`, escenario «mejora parcial con pérdida» en las tres superficies | Implementada |
| C3-06 | Motivos y limitaciones insuficientemente visibles | Bloque propio de motivos y limitaciones en el detalle, antes de «Mejor resultado observado», con el texto de la etiqueta y el código técnico como información secundaria | C3-25 (el apoyo que explica una exclusión) | `SavedComparisonDetail.test.tsx` | Implementada |
| C3-07 | Evaluación no soportada mostrando preferencias y afirmaciones de comparabilidad | `presentarEvaluacion(..., estado)` neutraliza métricas y anula `compatibilidad` cuando el estado es `no_soportada`/`malformada` | C3-14 (misma corrección), C3-02 | `regresionesC3.test.ts`: **demostrado** que falla al revertir y pasa al restaurar | Implementada |
| C3-08 | Estabilidad histórica etiquetada «Fluidez»/«Muy fluido» y expresada como porcentaje | Índice propio 0-100 con sufijo `/100`; rótulos «Muy regular»… «Muy irregular»; se retiró todo «Fluidez» | C3-03, C3-19 (redondeo del índice) | `BenchmarksView.test.tsx`, matriz | Implementada |
| C3-09 | Textos de ayuda obsoletos («Te diremos quién gana y qué hacer», «Máxima precisión» para dos minutos) | «Más duración» en lugar de «Máxima precisión»; la descripción ya no promete un veredicto | — | `BenchmarksView.test.tsx` | Implementada |
| C3-10 | La interfaz no permite seleccionar dos grabaciones: compara las dos últimas | Sin cambios: es **deuda funcional** de la fase 6, fuera del alcance autorizado | C3-12 (el texto que la describía mal) | `README.md` del paquete de validación | **Deuda**, no se toca |
| C3-11 | La selección automática puede formar un par de juegos distintos y el rechazo llega como aviso efímero | Sin cambios en el fondo: **Rust ya protege** (`comparacion_entre`). Es mejora de interfaz | — | — | **Deuda**, no se toca |
| C3-12 | «Comparar dos grabaciones cualesquiera», que la app no permite | El texto describe lo que ocurre: las dos últimas, sin elección manual | C3-10 | `BenchmarksView.test.tsx` | Implementada |
| C3-14 | Evaluación ilegible que conservaba preferencias y comparabilidad escritas | `neutralizarMetricas()` anula preferencia, confianza y estado evaluado; `compatibilidad: null` | C3-07, C3-02 | `regresionesC3.test.ts` (reversión demostrada) | Implementada |
| C3-15 | `presentarGuardada` perdía `malformada`/`no_soportada` | Ver C3-01 | C3-01 | `regresionesC3.test.ts` | Implementada |
| C3-16 | Las métricas descriptivas afirmaban «Más alto = mejor» | Las cuatro filas descriptivas ya no afirman preferencia; las evaluables nombran dirección, no «mejor» | C3-03, C3-08 | `BenchmarksView.test.tsx` | Implementada |
| C3-17 | Ruido combinado y margen aplicado yuxtapuestos | «Ruido combinado estimado: ±X %» y «Margen aplicado por la evaluación: Y» en líneas separadas; se dice que el ruido **no** es un intervalo de confianza | C3-23 | `BenchmarksView.test.tsx` | Implementada |
| C3-18 | El contador contaba indistintas como «con preferencia» | `cobertura.conPreferencia` e `indistintas` separados; el texto no afirma preferencia no emitida | C3-05, C3-24 | `regresionesC3.test.ts` | Implementada |
| C3-19 | El índice de estabilidad se enseñaba con decimales de máquina | Redondeado con `formatearCifra`, sin alterar el dato | C3-08, C3-22 | `BenchmarksView.test.tsx` | Implementada |
| C3-21 | Color y «Mejor/Peor» decididos por el signo en React | `DetailsTable` y `TablaMetricas` usan la preferencia del modelo; dos pruebas: con preferencia y sin ella | C3-02, C3-03 | `SavedComparisonDetail.test.tsx` | Implementada |
| C3-22 | `-0.0 pts` / `+0.0 %`: cero con signo tras redondear | `formatearCifra` normaliza **el resultado del redondeo**; `formatearDiferencia` no pone signo al cero; ausentes y no finitos devuelven `null` | C3-19 | `regresionesC3.test.ts`: **demostrado** que falla al revertir | Implementada |
| C3-23 | «Dentro del ruido» sin que el resultado lo sostenga | `estadoDeEvidencia()` distingue sin repeticiones / no concluyente / hay veredicto, leyendo solo `verdict` y los recuentos. Sin umbrales nuevos | C3-17 | `BenchmarksView.test.tsx` | Implementada |
| C3-24 | Dirección y preferencia colapsadas en una columna | Cuatro estados (`con_preferencia`, `indistinta`, `no_evaluada`, `descriptiva`) y columna «Evaluación» | C3-05, C3-18, C3-25 | `regresionesC3.test.ts`, matriz | Implementada |
| C3-25 | El apoyo declarado se descartaba | `apoyo` por lado en el modelo; la ausencia es ausencia, no un cero | C3-06, C3-24 | `regresionesC3.test.ts` | Implementada |
| C3-26 | Se atribuía la falta de serie temporal a que la prueba era anterior | Texto neutral que no atribuye procedencia | — | `GraficoTemporal.test.tsx` | Implementada |

### Qué significa «implementada» aquí

Toda la evidencia de esta tabla es **estática o con dobles**: pruebas de Rust por dentro,
pruebas de Vitest sobre el árbol de React y una reversión controlada que demuestra que las
regresiones detectan su defecto. **No demuestra cómo se ve la corrección en el equipo del
usuario**, porque el contenedor no tiene pantalla ni los datos reales. La columna de
validación en CachyOS queda vacía a propósito.

### Matriz de coherencia — y por qué no bastó

`src/components/matrizCoherencia.test.tsx`: 8 escenarios × 4 comprobaciones, 32 pruebas.
**La validación real la desmintió en tres escenarios.** Su auditoría está más abajo; aquí
queda la conclusión: una matriz que construye sus propios fixtures no prueba la interfaz,
prueba que el fixture y el modelo coinciden.

### Validación real en CachyOS (ronda del 27/11/2026) — **parcial, con defectos residuales**

Entorno aislado `entorno-SVYvTcEy`. Frontend y ejecutable release compilados. La primera
comprobación de assets falló y, tras `cargo clean --release -p thoriapp` y recompilación, el
script 03 encontró los 14 blobs dentro del ejecutable; el control negativo del verificador
pasó. Vigilancia iniciada a las 17:46:59 UTC, **registro sin eventos**, comprobación final
**INTEGRIDAD OK**: las tres carpetas reales conservan SHA-256, tamaño, mtime en nanosegundos
y modo.

| Escenario | Resultado real |
|---|---|
| SIN_CAMBIO · COMPLETA_MEJORA · COMPLETA_EMPEORA · MIXTO | Resultado principal correcto, con defectos residuales de texto |
| PARCIAL_PERDIDA | **No superado**: veredicto global incorrecto en el detalle guardado |
| Histórica | Narrativa recuperada; texto explicativo mejorable |
| Malformada | **No superado**: clasificación incorrecta en el detalle guardado |
| No soportada | **No superado**: interpretación residual indebida |

Los cinco escenarios con resultado principal correcto **no** son validación integral de sus
componentes: sus defectos residuales son D, E, F, G, H e I.

**Comportamientos verificados en el equipo y que no se pueden romper**: guardado de
SIN_CAMBIO; SIN_CAMBIO sin ganador ni preferencias; contador que separa evaluadas de
indistintas; MEJORA favorece a Prueba 2; EMPEORA favorece a Prueba 1; MIXTO conserva
preferencias opuestas sin ganador; PARCIAL neutral en vista previa y Dashboard; la pérdida del
50 % en el 0,1 % low excluido no se presenta como preferencia desfavorable; estabilidad y
frametime descriptivos; el aviso de falta de repeticiones no afirma «dentro del ruido»;
Dashboard distingue histórica, malformada y no soportada; la narrativa original se muestra;
no aparece `-0 pts`; la guía ya no promete selección manual.

### Auditoría de las pruebas automatizadas (por qué no detectaron los defectos)

| # | Pregunta | Respuesta verificada |
|---|---|---|
| 1 | Componentes que renderiza | `ComparisonResultCard`, `SavedComparisonDetail` y `DashboardView`: los reales. El problema no es *qué* renderiza, sino **con qué datos**. |
| 2 | ¿Mismos datos que el IPC? | **No.** `bench()` y `evaluacion()` se escriben a mano en la prueba. `metrica()` inventa `apoyo = {percentil:{muestras:9000}}`, una forma que no coincide con la que devuelve Rust. |
| 3 | ¿Mocks fieles de `estado_de_la_evaluacion`? | **No.** La matriz pasa `estadoDeclarado` solo a `presentarGuardada`, pero `SavedComparisonDetail` **nunca recibe esa clasificación** (su prop no existe). Las pruebas no podían detectar el defecto B porque no ejercitan el camino real de la prop. |
| 4 | ¿Modelo o texto renderizado? | Las tres comprobaciones de texto sí leen el DOM. Pero el escenario parcial **no tenía prohibida** la frase «rinde mejor que la anterior», así que el titular incorrecto pasaba. |
| 5 | ¿Detecta ausencia de ganador pero no titular erróneo? | **Sí, exactamente eso.** `esperaGanador` mira `modelo.quienFavorece`; el titular del detalle sale de `m.titulo` despachado por `estado`, que el modelo deja en `'mejora'` también en el parcial. La matriz comprobaba el modelo, no el `<h*>` del detalle. |
| 6 | ¿Caminos no alcanzados? | **Sí**: la línea 362 usa `textoDe(document.body)`, el cuerpo entero del documento, no el contenedor del escenario. Un render anterior puede satisfacer o romper la aserción por azar. |
| 7 | ¿Fixtures semánticamente iguales a CachyOS? | **No.** El fixture parcial usa `estado:'mejora'` con **todas** las métricas con preferencia y sin `perdida_observada_sin_evaluar`; el caso real tiene 0,1 % low a −50 % excluido y ese motivo. El fixture **codificaba el mismo defecto** que debía detectar. |

**Conclusión de la auditoría**: la matriz era un test de coherencia del *modelo*, no de la
*pantalla*. Los defectos A, B, C, D y E viven por debajo del modelo (en componentes que
despachan por campos crudos del registro) o en fixtures que reproducen el defecto.

### Defectos residuales confirmados en el equipo

Las correcciones de esta tabla están **implementadas**; ninguna está **validada en CachyOS**
todavía salvo las que figuran en «comportamientos verificados» arriba. Diagnóstico completo,
sin implementar: pendiente de autorización.

| Id | Defecto | Causa raíz | Archivo / línea | Se relaciona con |
|---|---|---|---|---|
| **A** | PARCIAL_PERDIDA: el detalle dice «Mejora · rinde mejor que la anterior» mientras Dashboard y vista previa dicen «en parte» | El detalle despacha por `m.titulo` (`'mejora'`) en vez de por `m.veredicto.tipo` (`'cambio_parcial'`). `presentarEvaluacion` **sí** produce `cambio_parcial`, pero el switch `case 'mejora'` lo ignora | `SavedComparisonDetail.tsx:508` (`switch (m.titulo)`), `:596-598` | C3-05, C3-18 |
| **B** | MALFORMADA: el detalle dice «Evaluación original no registrada» y afirma procedencia histórica | `SavedComparisonDetail` **no tiene prop** `estado_de_la_evaluacion`; llama `presentarGuardada({evaluacion, comparison})` sin la clasificación, así que un registro ilegible se clasifica como ausente. El Dashboard sí la recibe | `SavedComparisonDetail.tsx:1206-1208`; `DashboardView.tsx:182-189` no la pasa | C3-01, C3-15 |
| **C** | NO SOPORTADA: «sin apoyo declarado», «tal como se evaluaron», «compatibilidad no registrada», «sin preferencia establecida», «(mejora)» | `neutralizarMetricas` anula datos correctamente, pero las tres tablas/etiquetas se renderizan igual que en una evaluación legible y afirman ausencias; `detalle` del veredicto filtra `ev.estado` crudo (`(mejora)`) | `SavedComparisonDetail.tsx:508-520`, `:401`, `:1125`, `:1130`, `:1156` | C3-07, C3-14 |
| **D** | Motivos y limitaciones en códigos crudos, duplicados entre paréntesis | Faltan traducciones para `no_elegible`, `apoyo_insuficiente`, `perdida_observada_sin_evaluar`, `evaluacion_parcial`; el render añade el código entre paréntesis cuando no hay texto | `SavedComparisonDetail.tsx` (bloque motivos/limitaciones, ≈`:1330`); `lib/etiquetas.ts` | C3-06, C3-25 |
| **E** | Detalle: «Margen estimado: ±3.0 % (ruido combinado)» | `textoDeMargen` etiqueta `comparison.noise_percent` como *margen*; el ruido y el margen son conceptos distintos y el detalle no lee `condiciones.ruido_combinado_porcentaje` ni `margen_porcentaje` | `SavedComparisonDetail.tsx:624-630` | C3-17 |
| **F** | «se guardó antes de que Thoriapp registrara la configuración» sin evidencia | Texto fijo que afirma procedencia histórica ante cualquier ausencia de instantánea, incluida la de un registro sintético | `InstantaneaCard.tsx:158`; `SavedComparisonDetail.tsx:506` | C3-26 (mismo patrón) |
| **G** | Guía: «+16.7 % de FPS y, si la Fluidez se mantiene, gana la nueva grabación 🎉» | Texto de ejemplo que reintroduce la fórmula prohibida: FPS deciden, estabilidad condiciona | `BenchmarksView.tsx:1817` | C3-08, C3-09, C3-16 |
| **H** | Tabla «Métricas tal como se evaluaron» mezcla dirección y preferencia | Usa `m.preferencia` crudo en vez de `m.estado`; una indistinta se pinta «sube · indistinto», confundible con no evaluada | `SavedComparisonDetail.tsx:1150-1158` | C3-24, C3-21 |
| **I** | Estabilidad: «77 → 76, diferencia 0 pts»; barras con escalas distintas | `decimals: 0` redondea los extremos pero `delta = despues - antes` se calcula **sin redondear**: dos redondeos independientes. Además el detalle escala las barras con `v/max` (relativa) y la vista previa con `score` (absoluta 0-100) | `SavedComparisonDetail.tsx:298-301`, `:103-106`; `BenchmarksView.tsx:1581` | C3-19, C3-22 |
| **J** | La narrativa original aparece en comparaciones recién guardadas y puede afirmar una mejora que la evaluación actual no sostiene | `narrativaOriginal` se muestra sin separar visualmente «narrativa antigua» / «evaluación registrada» / «resultado actual» | `SavedComparisonDetail.tsx` (bloque narrativa) | C3-04 |

**Punto E, matiz verificado antes de clasificarlo**: la escala de barras **sí** difiere entre
superficies (relativa frente a absoluta). Es un defecto real de coherencia, no un artefacto de
captura. Se propone unificar en la escala absoluta 0-100 que ya usa la vista previa, sin tocar
`estabilidadDe`.

### Correcciones de los defectos residuales A–J (**implementadas; validación en CachyOS pendiente**)

Autorizadas tras aceptar la auditoría. Regla: **primero la prueba que reproduce el defecto,
después la corrección**. La suite es `src/components/regresionesResiduales.test.tsx`
(**39 pruebas**) y renderiza los componentes reales por el camino Dashboard → tarjeta →
detalle, consultando dentro del contenedor de cada `render`.

#### Fixture de transporte generada por Rust

La fixture **no se escribe a mano ni la clasifica la prueba**.
`src/test/fixtures/comparaciones_transporte.json` es la salida del **lector y serializador
reales** de Rust (`try_load_saved_data_de` + la clasificación de `load_comparisons`),
aplicados a `saved_comparisons.json` de CachyOS. Se generó con un test temporal de
`benchmarks.rs`, ya retirado, y **sin modificar código de producción**.

Equivalencia comprobada contra la fixture real: 5 de 7 son **idénticas** campo a campo
(`estado_de_la_evaluacion` aparte). Las dos restantes:

- `Malformada` **difiere solo en `evaluacion`**: en disco es un objeto con `condiciones`
  corrupto; en el transporte llega **`null`**, porque Rust aparta el registro ilegible. Esta
  es exactamente la diferencia que una clasificación manual podía perder, y de hecho la
  primera versión de la suite lo hacía.
- `PARCIAL_CON_NARRATIVA` es **derivada**: `PARCIAL_PERDIDA` con `id`, `game_name` y
  `conclusion` cambiados. Hace falta porque ninguna comparación real tiene a la vez
  narrativa y evaluación soportada, y J exige ese caso. La evaluación es idéntica.

Fixture **versionable dentro del repo**, sin rutas personales ni grabaciones reales.
Procedencia y regeneración: `src/test/fixtures/README.md`.

#### Tabla de defectos

| Id | Defecto confirmado | Corrección | Prueba (componente real) |
|---|---|---|---|
| **A** | El detalle despachaba por `m.titulo` (=`mejora`) y afirmaba «rinde mejor que la anterior» en una parcial | Despacho por `m.veredicto.tipo`; `cambio_parcial` → «Mejora en parte de las métricas» | «no afirma que rinde mejor», «solo en parte de las métricas», «pérdida del 50 % visible» |
| **B** | El detalle no recibía la clasificación; la ilegible se pintaba como no registrada | Prop `estadoDeLaEvaluacion` propagada hasta `presentarGuardada` | «dice que no se puede leer», «no dice no registrada» |
| **C** | La tabla nombraba ausencias y citaba el estado crudo `(mejora)` | `evaluacionInterpretable()` en el modelo | «no afirma falta de apoyo», «no filtra el estado crudo» |
| **D** | Cada motivo salía dos veces: `no_elegible (no_elegible)` | Traducciones; **códigos conocidos accesibles** en un plegado `codigos-tecnicos` y desconocidos marcados | «conserva los códigos conocidos como información técnica secundaria», «apoyo por lado cuando consta» |
| **E** | `textoDeMargen` rotulaba `noise_percent` como **«Margen estimado: ±3.0 % (ruido combinado…)»** — verificado en el código y en la captura real | Dos campos con nombre propio: **«Ruido combinado»** y **«Margen aplicado»** (`modelo.margenAplicado`); ninguno se reconstruye | «métricas avanzadas no rotulan el ruido como margen» (abre el plegado y comprueba el texto), «los dos valores son distintos» |
| **F** | «se guardó antes de que Thoriapp registrara…» afirmaba una fecha que no consta | Texto neutral | «no atribuye a prueba anterior», «no afirma cuándo se guardó» |
| **G** | La guía enseñaba «+16.7 % de FPS y, si la Fluidez se mantiene, gana la nueva 🎉» | Ejemplo ajustado a la regla real: margen, resto de métricas, mixto/parcial | «la guía práctica no declara ganador por FPS y estabilidad» |
| **H** | `TablaMetricasGuardadas` usaba `preferencia` cruda; dirección y elegibilidad se confundían | Dirección, elegibilidad, evaluación y preferencia separadas | «una métrica que baja puede no tener preferencia», «evaluada e indistinta ≠ no evaluada» |
| **I** | Extremos redondeados y diferencia restada de los originales; barras relativas al máximo | Diferencia **de los valores originales** y precisión visual coherente; barras 0-100 (`escalaAbsoluta`) | «el ancho de la barra es el índice, no la proporción» |
| **J** | La narrativa se mostraba igual con o sin evaluación | Rótulo según `interpretable`, que ahora es `false` también para la histórica | «con soportada es relato», «sin evaluación es lo único que consta», «nunca como resultado actual» |

#### Evidencia de reversión controlada

| Defecto revertido | Resultado |
|---|---|
| A (quitar el bloque `cambio_parcial`) | **2 pruebas fallan**: «no afirma que rinde mejor», «solo en parte de las métricas» |
| B (no pasar `estadoDeLaEvaluacion`) | **1 falla**: «dice que no se puede leer» |
| E (volver a rotular «Margen estimado») | **1 falla**: «métricas avanzadas no rotulan el ruido como margen» |
| J (`interpretable` = `true` para histórica) | **1 falla**: «sin evaluación estructurada se identifica como lo único que consta» |

| **G** (restaurar «…y, si la Fluidez se mantiene, gana la nueva grabación 🎉») | **2 fallan** |
| **I** (volver a restar cifras redondeadas) | **3 fallan** |

Restaurado cada vez: 39/39.

#### Última comprobación puntual (antes de la validación real)

- **G era un falso positivo.** La prueba buscaba el bloque de la guía y **retornaba sin
  fallar si no lo encontraba**, así que no podía detectar nada. Ahora prepara el render de
  `BenchmarksView` (la guía es contenido estático, se pinta siempre), **afirma que la guía y
  el ejemplo existen**, comprueba el texto correcto y la ausencia de la regla falsa, y falla
  si no se renderizan. Demostrado: restaurar el texto defectuoso hace fallar 2 pruebas.
- **I: la diferencia se calculaba de cifras redondeadas.** `diferencia()` restaba
  `Math.round(despues) - Math.round(antes)`, lo contrario de lo que debe hacer. Ahora resta
  los **valores originales** (`toPrecision(12)` para limpiar el ruido de coma flotante) y
  elige la precisión por magnitud, para que el número sea el real y no un cero por redondeo.
  Demostrado: volver a la estrategia anterior hace fallar 3 pruebas.
  - `76,6 → 77,4` (ambos se pintan «77»): antes «0 pts», ahora «+0.8 pts».
  - `62,49 → 62,51` (se pintan «62 → 63»): antes «0 pts», ahora «+0.02 pts».
  - `73,1 → 62,4`: antes «−11 pts» (redondeos), ahora «−10.7 pts» (originales).
- **H: prueba sobre el componente real.** Se distingue dirección (el −50 % medido),
  elegibilidad y preferencia: una métrica **indistinta** no puede llevar `no_elegible` ni
  `apoyo_insuficiente`, y una **excluida** se pinta sin «sin diferencia apreciable» y sin
  «Favorece a».
- **Fixtures**: documentadas en `src/test/fixtures/README.md` (procedencia sintética, método,
  las dos diferencias y regeneración). **El archivo sigue sin rastrear**: no está disponible
  en un clon limpio ni en CI hasta que se añada al staging autorizado.

**Reconciliación de la línea base (corrige el informe anterior).** La cifra «8 fallan / 10
pasan» era **incoherente**: la tabla sumaba 9. La salida real de la primera ejecución de la
suite de 18 pruebas fue **9 fallos / 9 éxitos**, y los 9 son A(2), B(2), C(2), D(1), F(2). El
recuento no se modifica retrospectivamente: se declara el error del informe y se sustituye
por la salida medida.

**E no «pasaba ya»**: el informe anterior afirmaba que E no se reproducía. **Era falso.** La
prueba antigua miraba la cabecera y no abría el plegado de métricas avanzadas, que es donde
estaba «Margen estimado». Al abrirlo, el defecto aparece. La corrección se hizo en esta ronda.

**Nuevo defecto destapado por la prueba de I**: la etiqueta de estabilidad mostraba `77`
(valor redondeado a 0 decimales) y la barra medía `76,67 %` (valor sin redondear). Dos
lecturas del mismo dato en la misma línea. Corregido usando la cifra visible.

#### Portabilidad

La suite importa la fixture con ruta relativa (`../test/fixtures/…`), **dentro del repo**.
Comprobado con el paquete `validacion-c3` **ausente**: la suite pasa 27/27. Ninguna prueba
depende de rutas absolutas, del paquete externo ni de este contenedor. GitHub Actions ejecuta
`npx vitest run` sobre el checkout, que contiene la fixture.

#### Limitaciones

- No recorren el IPC ni WebKitGTK: el objeto se pasa como prop. Que Rust serialice esto lo
  cubre `cargo test` y la fixture generada.
- Los dobles sustituyen `useSavedComparisons` (acceso a datos), no los componentes.
- ~~La prueba de G busca la guía en el DOM y, si no se pinta sin medida seleccionada, no
  falla.~~ **Corregido**: la prueba afirma que la guía existe y falla si no se renderiza.

**No se puede reconstruir con certeza el estado anterior.** La cifra «1052 Rust / 1074 Vitest»
de `STATUS.md:511-516` salió de mezclar filas y no es un resultado de ejecución fiable; la
cifra «1074 Rust / 1099 Vitest» de un informe oral tampoco se puede verificar, porque
`pruebas_c3_20.rs` **no existe en HEAD** y no hay ninguna instantánea ejecutable anterior en
el repositorio. **Lo que sí está verificado**: hoy hay 1072 pruebas Rust definidas y 1169 de
Vitest; en la ronda de implementación se **añadieron** 18 de C3-20 y 20 de
`pruebas_c3_activacion`, y en esta 18 de regresión; ninguna prueba se eliminó.


### Tercera validación real (27/11/2026) — incidencias 3.1–3.8

Entorno del responsable: `/home/thor/thoriapp-validacion-c3/entorno-Q2BSZQdI`. C.3 **sigue
abierta**: no hay staging, commit ni cambio de versión (1.2.0). No se tocó el motor Rust,
las fórmulas, los umbrales, la elegibilidad, la persistencia, la confirmación de C.2, el
motor de grupos ni la feature `float_roundtrip`.

| # | Código | Causa concreta | Corrección |
|---|---|---|---|
| 3.1 | C3-19 | `CompareMeter` usaba `max = Math.max(base, test)` → escala **relativa**: 73 se pintaba al 100 % y 62 al 84,9 %. | `escalaAbsoluta={100}` en estabilidad del previsualizador; FPS medios siguen relativos. |
| 3.2 | C3-19 | Precisión de la estabilidad redondeada a entero en las cifras mientras la diferencia iba con decimales. | `precisionMostrada={1}` y diferencia calculada desde los **valores originales**. |
| 3.3 | C3-24 | La columna «Dirección» concatenaba dirección y preferencia («sube · a favor de la nueva»). | Dos columnas: **Dirección** (hecho medido) y **Preferencia** (juicio del motor). |
| 3.4 | C3-25 | Las limitaciones globales no nombraban la métrica afectada. | Sección «A qué métrica afecta» con el apoyo por lado registrado (`apoyo_referencia`/`apoyo_candidata`). |
| 3.5 | C3-07/14/17 | `margenAplicado` se leía de `condiciones` sin mirar si la metodología era interpretable → «Margen aplicado ±5 %» bajo «no soportada». | `margenAplicado` y `ruidoCombinado` se anulan en estados no interpretables; **el valor sigue en disco**. |
| 3.6 | C3-06 | Con evaluación ilegible se afirmaba «No consta en la evaluación», es decir, se hablaba de su contenido. | «Evaluación no interpretable con esta versión»; el dato medido se sigue mostrando. |
| 3.7 | C3-04 | «lo que no consta es la conclusión que se mostró entonces» + «Conclusión guardada de esta prueba». | «No se reconstruye un veredicto moderno» + «Texto original que sí consta en esta prueba». Narrativa intacta. |
| 3.8 | C3-05 | La balanza se pintaba siempre; con `sinGanadora: ''` quedaba un icono sin texto. | El bloque no se pinta sin mensaje; se conserva donde sí lo hay. |

#### Pruebas de regresión

`src/components/regresionesResiduales.test.tsx` pasa de **39 a 53** pruebas sobre las
superficies reales (la fixture de transporte, el componente y el DOM renderizado).

Comprobado que **detectan el defecto** revirtiendo cada corrección:

| Reversión | Resultado |
|---|---|
| 3.5 a `margenAplicado` sin filtrar por estado | **1 falla**: «Margen aplicado: ±5.0 %» visible |
| 3.8 a pintar la balanza siempre | **1 falla**: balanza sin mensaje |
| 3.3 a una sola columna «Dirección» | **1 falla**: cabecera «Preferencia» ausente |
| 3.6 a `ev == null` sin mirar interpretabilidad | **2 fallan**: «No consta en la evaluación» |
| 3.7 a los rótulos anteriores | **1 falla**: «Conclusión guardada de esta prueba» |
| 3.1/3.2 a escala relativa (sesión anterior) | **1 falla**: 73/62 sobre escala relativa |

Restaurado cada vez: **53/53**.

#### Validación técnica

Solo frontend y pruebas (no se tocó Rust, así que no se repitió su suite):

- `npx tsc --noEmit` → **0 errores**
- `npx vitest run` → **1204 pruebas, 81 archivos, todo en verde**
- `npm run build` → correcto
- `git diff --check` → sin problemas

Referencia Rust no repetida en esta ronda: 1071 pasadas + 1 ignorada. Los **3 avisos de
`cargo audit`** siguen preexistentes y pendientes de evaluación.

#### Limitaciones de esta evidencia

- Las pruebas pasan el objeto como prop: **no** ejercitan el IPC real ni WebKitGTK. Que Rust
  serialice estas estructuras lo cubre `cargo test` y la fixture generada desde Rust.
- Son pruebas de **contenido renderizado**, no de aspecto visual: no detectan que una columna
  quede estrecha o que un color no contraste.
- Sigue sin demostrarse nada sobre la **detección real con juegos** en el equipo del usuario:
  eso solo lo prueba la validación real.
- `src/test/` (fixtures de transporte) **sigue sin rastrear**; se incluirá en el staging.

#### Deuda registrada para la fase 6

- **UX**: dentro del detalle de una comparación, pulsar **«Mis pruebas»** no vuelve a la
  lista. Registrado, no corregido: excede el alcance de C.3.
- **Precisión decimal de la estabilidad** unificada en historial, vista previa, tarjetas y
  tablas. Hoy el detalle guardado usa un decimal y la vista previa muestra índices enteros.
- **Presentación de las limitaciones y del apoyo por métrica en la vista previa**: el
  detalle guardado ya nombra la métrica afectada y su apoyo; la vista previa sigue con
  explicaciones genéricas.
- **Organización visual de dirección, elegibilidad, evaluación y preferencia**: la tabla del
  detalle guardado ya las separa en columnas; falta darles sitio propio (columnas o
  bloques) en el resto de la pantalla.

### Cuarta validación real (27/11/2026)

Entorno del responsable: `/home/thor/thoriapp-validacion-c3/entorno-xl2OEREe`.

**Protocolo.** Frontend: 1912 módulos, compilación en 2,38 s. Compilación release: 1 min 28 s.
Ejecutable generado a las 21:49:20 UTC. Verificador de frontend superado; **14 blobs**
integrados en el ejecutable. Control negativo superado. Instantánea inicial creada;
vigilancia iniciada a las 21:50:59 UTC con *watches established*. Integridad final a las
21:55:28 UTC: **INTEGRIDAD OK**, las tres carpetas idénticas en SHA-256, tamaño, mtime ns y
modo, incluida WebKitGTK. Registro de vigilancia **sin eventos**; vigilancia finalizada
hacia las 21:55:34 UTC.

**Resultados por escenario.**

| Escenario | Verificado | Pendiente |
|---|---|---|
| **PARCIAL_PERDIDA** | Barras de estabilidad absolutas sobre 100 con 73,3 y 61,7 visibles; veredicto parcial neutral; sin ganador global; 0,1 % low −50 % no evaluada; guardado correcto; detalle con dirección y preferencia en columnas separadas; «A qué métrica afecta» identifica el 0,1 % low con 2000 muestras por lado; balanza vacía eliminada; ruido combinado ±3 % y margen aplicado 5 % separados | Tabla y texto descriptivo de la vista previa con índices enteros; el detalle muestra 73 → 62 con −11,7 pts; limitaciones de la vista previa genéricas; elegibilidad y estado de evaluación sin columnas propias |
| **NO SOPORTADA** | Clasificación correcta; sin ganador ni corona; datos medidos conservados; 5 % incompatible retirado; frametime como no interpretable; dirección y preferencia separadas | El margen decía «no consta en el registro» aunque existe en las condiciones de la v9 |
| **HISTÓRICA** | Narrativa original conservada; contradicción de cabecera eliminada; sin veredicto moderno; sin ganador ni corona | La tabla decía «Evaluación no interpretable con esta versión» sin existir evaluación |

#### Correcciones semánticas de la cuarta ronda

**A — estados de evaluación distintos.** El modelo expone `estadoDeLectura` con cuatro
valores tipados (`soportada`, `no_soportada`, `malformada`, `ausente`) y un único
discriminante `esLegible()`. Antes un solo booleano colapsaba la ausencia con la
incompatibilidad. Rótulos reales verificados en el render:

| Estado | Rótulo en la tabla |
|---|---|
| `ausente` | «Sin evaluación registrada: solo se muestran las cifras medidas» |
| `malformada` | «El registro de la evaluación no se puede leer» |
| `no_soportada` | «Evaluación de una metodología que esta versión no interpreta» |
| `soportada` | Presentación del contrato (`Favorece a «Prueba 2»`, `No evaluada: apoyo insuficiente`) |

**B — margen no interpretable.** `textoDeMargenAplicado` y `textoDeRuido` distinguen tres
situaciones: valor legible, valor que **existe pero no se interpreta** («no se interpreta con
esta versión») y ausencia real («no consta en el registro»). El dato persistido no se toca:
la fixture conserva `margen_porcentaje: 5.0` y una prueba lo afirma.

**C — procedencia del apoyo: verificado, sin cambios.** Las 2000 muestras por lado proceden
de `apoyo_referencia.percentil.muestras` / `apoyo_candidata.percentil.muestras`. No se
confundió con el total de la grabación: `muestras` es `n` (`benchmarks.rs:1017`,
`cola_nominal = n·(1−p)`). Para el 0,1 % la `cola_nominal` es 2, es decir, **n no es el apoyo
efectivo de la cola** (2000·0,02 = 40). El rótulo actual dice «muestras», que es lo que el
contrato declara, y no se inventa nada cuando el apoyo no consta.

#### Evidencia de regresión (correcciones A y B)

`regresionesResiduales.test.tsx`: **53 → 63 pruebas**. Los cuatro estados se comprueban sobre
el componente real y se verifica que los tres no legibles dicen textos **distintos entre sí**.

| Reversión | Resultado |
|---|---|
| A: rótulo único «Evaluación no interpretable con esta versión» | **3 fallan** (ausente, no soportada, malformada) |
| A: los tres estados con el mismo texto | **1 falla**: los rótulos coinciden entre estados |
| B: «no consta en el registro» para el margen ilegible | **1 falla** |

Restaurado cada vez: **63/63**.

#### Validación técnica

Solo frontend y pruebas (no se tocó Rust): `npx tsc --noEmit` → 0 · `npx vitest run` →
**1214 pruebas, 81 archivos, verde** · `npm run build` → correcto · `git diff --check` → OK.
Rust no repetido (referencia 1071 + 1 ignorada). Los 3 avisos de `cargo audit` siguen
pendientes de evaluación.

**Estas correcciones A y B no se han validado todavía en CachyOS.** La validación real
correspondiente llegará en la siguiente ronda dirigida, limitada a los componentes tocados.

#### Limitaciones de esta evidencia

- Las pruebas pasan el objeto como prop: no recorren IPC real ni WebKitGTK.
- Son pruebas de contenido renderizado, no de aspecto visual.
- Nada de esto demuestra la detección real con juegos en el equipo del usuario.
- `src/test/` (fixtures de transporte) **sigue sin rastrear**.

#### Incidencias 3.2 y 3.4: no cerradas del todo

La semántica y la procedencia de los datos son correctas (la diferencia se calcula desde
valores originales; el apoyo y la métrica afectada salen del contrato). Lo que queda es
**presentación**: la vista previa sigue con índices enteros y limitaciones genéricas. No son
defectos cosméticos aislados, pero tampoco de interpretación del contrato: se trasladan como
deuda de fase 6 sin declararlas resueltas.

### Quinta validación real (27/11/2026)

Entorno del responsable: `/home/thor/thoriapp-validacion-c3/entorno-FtLDuUYl`.

**Protocolo.** Compilación frontend y Rust release correctas. Verificador de frontend: **14
blobs** presentes en el ejecutable y control negativo superado. Integridad antes/después OK en
las tres carpetas reales (SHA-256, tamaño, mtime ns y modo). Vigilancia iniciada a las
22:06:53, **sin eventos registrados**; integridad final a las 22:11:19. Aislamiento validado
dentro del alcance del protocolo, **sin garantías absolutas**.

**Resultados.** PARCIAL_PERDIDA, MALFORMADA, NO SOPORTADA e HISTÓRICA superan los criterios
semánticos de la ronda. Único fallo residual: en HISTÓRICA, «Margen aplicado: no se interpreta
con esta versión», cuando la evaluación está **ausente** y lo correcto es «no consta en el
registro».

#### Causa del fallo y por qué las pruebas B no lo vieron

`textoDeMargenAplicado` usaba `!esLegible(lectura)` como condición de «no se interpreta».
`esLegible` responde a la pregunta «¿se puede leer?», que es `false` también cuando **no hay
nada que leer**. Colapsaba así los tres estados no legibles en un único texto, justo el error
que la corrección A había separado en las tablas.

Las pruebas de B cubrían solo `no_soportada` y `soportada`; **ninguna abría el panel de
métricas avanzadas en la comparación histórica**. La prueba de A que toca la histórica leía
la tabla, no el margen.

Corregido con un `switch` sobre `modelo.estadoDeLectura`, sin tocar el modelo ni la
procedencia: `soportada`/`ausente` → valor o «no consta»; `malformada`/`no_soportada` → «no se
interpreta con esta versión». El **mismo defecto latente** existía en `textoDeRuido` y se
corrigió igual, porque `noise_percent` nulo en una histórica tampoco es «no interpretable».

#### Evidencia de regresión (quinta ronda)

`regresionesResiduales.test.tsx`: **63 → 66 pruebas**. Suite nueva «B (quinta ronda)» sobre el
componente real, abriendo el panel de métricas avanzadas.

| Comprobación | Antes de corregir | Después |
|---|---|---|
| HISTÓRICA dice «no consta en el registro» | **falla** (decía «no se interpreta…») | pasa |
| HISTÓRICA no anuncia ruido no interpretable | **falla** | pasa |
| Los cuatro estados dan su texto propio | **falla** | pasa |

Restaurado cada vez: **66/66**. Los otros tres estados se comprueban en la misma suite
(soportada → `±5.0 %`; no soportada y malformada → «no se interpreta con esta versión»), y
sus pruebas previas siguen pasando sin cambios.

---

### Sexta validación real y cierre de C.3 (27/11/2026)

Entorno del responsable: `/home/thor/thoriapp-validacion-c3/entorno-a8tbLkg6`.

**Protocolo.** Compilación frontend y Rust release correctas. Verificación de los **14 blobs**
integrados en el ejecutable superada; control negativo superado. Integridad antes/después
correcta en las tres carpetas reales (SHA-256, tamaño, mtime ns y modo). Registro de
vigilancia iniciado a las **22:19:45 UTC, sin eventos de escritura registrados**; comprobación
final de integridad a las **22:22:48 UTC**.

**Alcance real de esta evidencia.** La vigilancia confirma que **no se registraron eventos de
escritura** durante la ventana observada, y la comparación de integridad confirma que las tres
carpetas quedaron idénticas entre la instantánea inicial y la final. No es un mecanismo de
aislamiento hermético ni garantiza la ausencia de escrituras que no llegasen a registrarse:
acota el comportamiento observado en esa ventana, nada más.

**Resultado.** HISTÓRICA muestra «no consta en el registro» tanto en **margen aplicado** como
en **ruido combinado**. Con esto se cierra el último fallo residual de la quinta ronda y C.3
queda **cerrada dentro del alcance acordado**.

### C.3 — cierre oficial

Cerrada el 27/11/2026 tras seis rondas de validación real en el equipo con datos sintéticos.

| Concepto | Valor |
|---|---|
| Pruebas Rust | **1071 superadas + 1 ignorada** (1072 definidas) |
| Pruebas TypeScript | **1217 superadas** (81 archivos) |
| **Total** | **2288 pruebas superadas** |
| De ellas, regresión residual | **66** (incluidas en el total de TypeScript) |
| `cargo clippy -- -D warnings` | Sin hallazgos |
| `npm audit --omit=dev` | 0 vulnerabilidades |
| `cargo audit` | **3 avisos preexistentes**, pendientes de evaluación |

**Pendiente, no declarado corregido:**

- **C3-10** — la interfaz no permite elegir dos grabaciones (deuda funcional).
- **C3-11** — la selección automática puede formar un par entre juegos distintos; Rust ya
  protege (`comparacion_entre`). Mejora de interfaz.
- **3.2** — precisión decimal unificada de estabilidad: la semántica es correcta, queda la
  presentación.
- **3.4** — presentación de limitaciones y apoyo en la vista previa.
- **Validación con juegos reales**: **no ejecutada**. Todo lo validado usa datos sintéticos
  sobre el ejecutable real. La detección con juegos reales sigue sin demostrarse en C.3.

**Deudas de fase 6** (no implementadas): ver «Deuda registrada para la fase 6».

## Auditoría de cierre de C.3

### Evidencia por nivel

| Nivel | Alcance | Qué demuestra | Qué **no** demuestra |
|---|---|---|---|
| **Automatizado** | 1217 pruebas de Vitest (81 archivos); 1071 Rust + 1 ignorada; clippy limpio | Contratos, regresiones, contenido renderizado | Aspecto visual, IPC real, WebKitGTK, detección de juegos |
| **Real con datos sintéticos** | 5 rondas en CachyOS (entornos `SVYvTcEy`, `Q2BSZQdI`, `xl2OEREe`, `FtLDuUYl` y el inicial) | Presentación correcta sobre el ejecutable real con fixtures | Comportamiento con juegos reales |
| **Pendiente con juegos reales** | Protocolo de `docs/validacion-real.md` | — | **No ejecutado**: la limitación de Eslabong/Tattoo Tycoon sigue abierta |

### Inventario C3-01 a C3-26

Implementadas: C3-01, 02, 03, 04, 05, 06, 07, 08, 09, 12, 13, 14, 15, 16, 17, 18, 19, 20,
21, 22, 23, 24, 25, 26 y C3-ISO-1 (alcance evaluado).
**Deuda, no tocada**: C3-10 (no se pueden elegir dos grabaciones) y C3-11 (par automático entre
juegos distintos; Rust ya protege).

Las incidencias 3.1–3.8 de la tercera ronda y A/B/C de la cuarta están en sus secciones. **3.2
y 3.4 no se declaran cerradas**: semántica y procedencia son correctas, queda la presentación
visual, trasladada a fase 6.

### Validación técnica de cierre

- `npx tsc --noEmit` → **0 errores**
- `npx vitest run` → **1217 pruebas, 81 archivos, verde**
- `npm run build` → correcto
- `npm audit --omit=dev` → **0 vulnerabilidades**
- `cargo test --locked --bins` → **1071 pasadas + 1 ignorada** (1072 definidas)
- `cargo clippy --locked --bins -- -D warnings` → **sin hallazgos**
- `cargo audit --file Cargo.lock` → **3 avisos preexistentes** (abajo)
- `git diff --check` → sin problemas

### Avisos de auditoría (pendientes de evaluación, no introducidos en C.3)

| Crate | Tipo | Estado |
|---|---|---|
| `chrono` | sin mantenimiento | Sin actualización disponible |
| `proc-macro-error` | sin mantenimiento | Sin actualización disponible |
| `glib` | `Iterator`/`DoubleEndedIterator` de `VariantStrIter` no sólidos | Actualizar a ≥0.20.0 (con parche) |

### Archivos

**Modificados** (26 archivos, entre ellos): `STATUS.md`, `src-tauri/Cargo.toml` (solo
`features = ["float_roundtrip"]`), `src-tauri/src/{benchmarks,evaluacion,main}.rs`,
`src-tauri/src/evaluacion/pruebas_c2.rs`, `BenchmarksView.tsx`, `SavedComparisonDetail.tsx`,
`presentacionEvaluacion` (nuevo), `interpretacion.ts` (eliminado), `evaluacionGuardada.ts`
(eliminado).

**Eliminados**: `src/lib/evaluacionGuardada.ts` y `.test.ts`, `src/lib/interpretacion.ts`.
Motivo: su lógica y su clasificación se consolidaron en `presentacionEvaluacion.ts`, que es
ahora el único modelo de presentación. La cobertura se conservó: `presentacionEvaluacion.test.ts`
tiene 32 pruebas e incluye los cuatro estados.

**No rastreados que deben entrar en el commit**: `src/test/` (fixture de transporte y su
README), `regresionesResiduales.test.tsx`, `matrizCoherencia.test.tsx`,
`presentacionEvaluacion.ts` y `.test.ts`, `etiquetas.ts`, `regresionesC3.test.ts`,
`useComparison.test.tsx`, `src-tauri/src/evaluacion/pruebas_c3_20.rs`.

**`Cargo.lock`**: sin cambios.

### Trazas e instrumentación

Sin `traza_c3`, `console.log`, `dbg!` ni archivos temporales. `diagnostico_procesos.rs` es
preexistente (v1.2.0) y es funcionalidad, no instrumentación. Se corrigió un comentario de
`BenchmarksView.tsx` que remitía a `interpretacion.ts`, ya eliminado.

### Protocolo de validación real reducido (para después de corregir)

No hace falta repetir los ocho escenarios completos. Basta con:

1. **PARCIAL_PERDIDA** (A, D, H, I) — abrir `SINTETICO PARCIAL_PERDIDA` desde el Dashboard:
   - Titular **«Mejora en parte de las métricas»**, no «Mejora».
   - **No** debe aparecer «rinde mejor que la anterior» ni «Mejor resultado observado».
   - Fila del **0,1 % low**: −50.0 %, sin «Favorece a» y sin preferencia.
   - FPS medios y 1 % low **conservan** su «Favorece a Prueba 2».
   - Límites en castellano; **ningún** `codigo (codigo)` duplicado.
   - Estabilidad: 73 → 62 con **−11 pts**, y las barras sobre escala 0-100.
2. **MALFORMADA** (B) — abrir `SINTETICO Malformada`:
   - El detalle debe coincidir con el listado: **no legible / no compatible**, **no** «Mejora».
   - **No** debe decir «Evaluación original no registrada» (eso es histórico, no ilegible).
3. **NO SOPORTADA** (C) — abrir `SINTETICO No soportada`:
   - **Sin** «sin apoyo declarado», «Métricas tal como se evaluaron», «compatibilidad no
     registrada», «sin preferencia establecida» ni «(mejora)».
   - Las cifras medidas **sí** se muestran.
4. **Histórica y narrativa** (F, J) — abrir `SINTETICO Historica`:
   - Rótulo «Conclusión guardada …, sin evaluación estructurada».
   - En COMPLETA_MEJORA, la narrativa pasa a «Texto original de la medición» con la nota de
     que el resultado vigente es el de la evaluación.
   - Ninguna superficie dice «se guardó antes de que Thoriapp registrara…».
5. **Guía rápida** (G): el ejemplo ya no concluye «gana la nueva» por más FPS y estabilidad.
6. **COMPLETA_MEJORA** (control positivo) — debe seguir diciendo «Mejora» con su ganadora.
   **MIXTO** y **SIN_CAMBIO** no cambian de significado: se comprueba por pruebas
   automatizadas (`matrizCoherencia.test.tsx`), no hace falta repetirlos a mano.

**Aislamiento**: mismo protocolo (entorno nuevo, cerrojo `instancia.lock`, sin tocar ACL ni
CSP). **Al cerrar**: `02-comprobar-integridad.sh` sobre las tres carpetas, con `sha256sum` y
`stat`.

### Instrumentación retirada

Se retiró la traza temporal de C.3: `traza_c3.rs`, el comando `traza_c3_frontend`, su
invocación en `useComparison.ts` y `BenchmarksView.tsx`, el mock de las pruebas y el `export`
del lanzador aislado. **Se conservan**: los mecanismos normales de diagnóstico de la app, las
4 regresiones de C3-13, las 18 de C3-20 (inventario reconciliado: 9 + 6 + 3) y
`float_roundtrip`.

### Validación ejecutada

`npx tsc --noEmit` · `npx vitest run` (1151) · `npm run build` · `npm audit --omit=dev` (0) ·
`cargo test --locked --bins` (1071 pasan, 1 ignorada) · `cargo clippy --locked --bins -- -D
warnings` (limpio) · `cargo audit` (3 avisos **preexistentes**, no evaluados aquí: `chrono` y `proc-macro-error`
«unmaintained», `glib` con `Unsoundness` en `VariantStrIter`; `cargo audit` los etiqueta
«allowed warnings» por su configuración, lo que **no** equivale a que el proyecto los haya
aceptado: no hay política explícita registrada) · `git diff --check`.

C3 permanece **implementada y pendiente de validación real final**. No se cierra.

## C3-ISO-1 — aislamiento de la validación (**cerrada dentro del alcance evaluado**)

Incidencia abierta al detectar alteraciones en los datos reales durante la validación manual
de C.3. **Cerrada** tras repetir la comprobación con un entorno aislado nuevo y vigilancia
con `inotify` real.

### Lo que se corrigió

| ID | Defecto | Corrección |
|---|---|---|
| I-1 | `paso()` del observador reescribe `sessions.json` en cada pasada aunque no cambie nada | **No corregido**: deuda registrada (ver «Deuda técnica registrada»), ajena a esta fase |
| I-2 | El cerrojo de instancia vive en `XDG_CONFIG_HOME`, así que el entorno aislado **no ve** una instancia normal | Lanzador `04`: aborta si hay una instancia de Thoriapp en marcha, comprobando por nombre y por `/proc/*/exe` |
| I-3 | Script `02`: `sort` en C y `comm` en la locale del usuario; rutas con TAB y saltos de línea partían el registro; `ENLACE`/`AUSENTE` se colaban como rutas | Instantáneas con campos **separados por NUL** y **clase explícita** por registro; `LC_ALL=C` fijado para todo el script; `sort -z` y `comm -z` |
| I-4 | Excluir la caché de WebKit del veredicto de aislamiento | **Rechazado** por decisión de producto: la caché cuenta igual que los datos |

### Evidencia de la comprobación controlada (CachyOS, 27/11)

| Comprobación | Resultado |
|---|---|
| Entorno nuevo | `/home/thor/thoriapp-validacion-c3/entorno-RuPS3pst` |
| Instancias de Thoriapp antes del arranque | Ninguna detectada |
| `inotify` | `inotify-tools` 4.26.291-1.1, con `PRUEBA OK` sobre inotify real |
| Vigilancia | Establecida **antes** de arrancar la app |
| Ejecución aislada y cierre | Normal |
| Log de vigilancia | **Sin eventos** |
| Integridad | **`INTEGRIDAD OK`**: las tres carpetas idénticas (sha256, tamaño, mtime ns y modo) |
| Instantáneas del intento anterior | Fecha de modificación y tamaño **conservados** |

Las pruebas de detección del script corregido se ejecutaron antes de la validación real:
archivos nuevos, eliminados, modificados, enlaces, rutas ausentes, nombres con tabulador y
salto de línea, y **dos archivos que intercambian su contenido conservando tamaño, permisos y
mtime** (ambos cambios detectados). Locales: `C`, `C.utf8` y `POSIX`; `es_ES.UTF-8` **no se
ejecutó** porque no existe en el entorno de pruebas.

### Limitaciones que se conservan

- **La vigilancia no es recursiva.** Cubre las tres carpetas reales, un nivel de cada una. No
  desciende a `WebKitCache`: generaríamos un evento por acceso a la caché y llenaríamos el
  disco. Una escritura en un subdirectorio **no registrado por nombre de archivo** no se vería
  en el log, aunque sí cambiaría la instantánea de integridad.
- **Las alteraciones del primer intento no se pueden atribuir retrospectivamente.** La
  vigilancia empezó después; no hay registro de qué proceso escribió entre las 12:57 y las
  16:24. Que la repetición saliera limpia **no demuestra** qué pasó entonces, y no se afirma
  que hubiera una ejecución no aislada.
- **La comprobación de instancias es puntual**, no continua: es una foto antes del arranque y
  no impide que otra instancia se abra después.
- **`inotifywait` no identifica el PID** que provoca un evento. Atribuirlo exige
  `fanotify`/`auditd` con root, fuera del alcance de este protocolo.

Ni los entornos ni las evidencias de las dos rondas se han eliminado.

## Cierre de 5.3 — validación real y limitación conocida

La fase se **cierra** con una limitación declarada, tras la ronda de validación en el equipo
(CachyOS). El observador queda como funcionalidad **experimental y opcional, apagada por
defecto**: no se lee `/proc` si el usuario no lo pide.

### Validado en el equipo real

| Comprobación | Resultado |
|---|---|
| Tattoo Tycoon (Heroic), Eslabong (Heronite), Deskrawl y Palworld (Steam), Star Valor (Lutris/Wine) — individual | Detección correcta |
| Starsector (Lutris, nativo) — individual | Nombre comercial correcto, estable 120 s, cierre correcto |
| Cierre de los seis juegos | Correcto |
| Palworld + Deskrawl (Steam + Steam) | Correcto, sin duplicados |
| Starsector + Deskrawl (Lutris + Steam) | Correcto |
| Cierre independiente de juegos | Correcto en los escenarios probados |
| Reinicio de Thoriapp | Sin sesiones fantasma |

### Limitación conocida

**La detección simultánea de Eslabong (Heronite) y Tattoo Tycoon (Heroic) es incompleta en
ambos órdenes de lanzamiento.** La causa exacta **no está demostrada** y la incidencia se
**aplaza** a una revisión futura: no bloquea 5.4.

Lo que sí se descartó, con datos: la fusión de las dos ejecuciones que llegó a atribuirse al
`systemd` compartido era un artefacto del fixture. Los árboles reales tienen raíces separadas
(procesos huérfanos adoptados por init) y con las topologías y catálogos reales el pipeline
forma dos grupos independientes. Por eso **no** se cambió `elegir_principal_con_catalogo`, no
se relajó `dentro_del_juego` y no se añadió ninguna excepción por nombre de proceso.

**Limitación del diagnóstico existente:** los registros disponibles no cubren una pasada con
ambas ejecuciones completas y sus catálogos simultáneos, así que no permiten aislar el punto
exacto de pérdida. Reabrir esto exige **capturar una nueva pasada** con el observador activo en
ese escenario, no más análisis sobre los datos actuales.

### Garantías de integridad de benchmarks (auditadas)

Comprobadas en el código y en los tests, porque el observador no puede ser imprescindible:

1. **No es imprescindible** para registrar, importar, guardar o comparar. Sin sesión, el
   benchmark se guarda con `sesion_id: None` y `snapshot` se construye igual: la sesión se pasa
   como `Option<&SesionDeEjecucion>` (`construir_snapshot`).
2. **Una detección incompleta no provoca asociaciones incorrectas.** `corresponde_al_juego:
   false` deja la configuración en `None`; la inferencia por nombre tiene procedencia propia
   (`Inferido`) y nunca se presenta como observación. Tests `s53f_*` de aislamiento.
3. **La asociación manual tiene prioridad.** `asignar_juego` escribe
   `OrigenAppId::ConfimadoPorUsuario`, por encima de cualquier inferencia.
4. **Una sesión observada no acredita la configuración ejecutada.** `ejecucion_verificada`
   queda en `None` por diseño, y la procedencia `VerificadoEnEjecucion` sigue sin usarse: nada
   afirma el efecto de una optimización.
5. **Los snapshots históricos son inmutables.** Se construyen una vez, al guardar el benchmark,
   y nunca se reconstruyen desde el estado actual; renombrar un perfil o cambiar Steam no los
   toca.
6. **Desactivar el observador no impide usar Thoriapp.** Arranca apagado
   (`instalacion_nueva_arranca_con_el_observador_apagado`) y `paso()` devuelve `Apagado` sin
   tocar `/proc`.

## Novena corrección de 5.3 — segunda auditoría: incidencias A y B

Segunda auditoría independiente sobre el código con la octava corrección ya aplicada. Se
investigaron dos incidencias sin tocar el contrato de identidad ni añadir heurísticas.

### Incidencia B — el nombre observado salía de un proceso ajeno (corregida)

El diagnóstico midió `Heronite-x86_64` como nombre observado en Tattoo Tycoon, Eslabong y
Starsector, incluso cuando el nombre comercial era correcto. Se localizaron dos orígenes, los
dos medidos y los dos corregidos:

1. `armar_grupo_con_catalogo` recogía `ejecutable_del_juego` de **todos** los miembros en orden
   de aparición, y quien consumía el grupo tomaba `.first()`. Ahora el nombre del
   **representante** va primero; el resto se conserva detrás como contexto.
2. `sesion_de_grupo` usaba la `pista` del frontend como respaldo de `nombre_observado`, aunque
   la pista está declarada «no evidencia de identidad». Se eliminó el respaldo **y el
   parámetro**, para que no pueda reintroducirse por descuido.

El nombre comercial confirmado ya prevalecía en el estado publicado (`take().or_else(…)`, nunca
se pisa); ahora hay un test que lo fija con el caso real de Starsector.

### Incidencia A — la simultaneidad Heroic + Heronite: **no se reproduce**

La primera reproducción era **falsa** y así se documenta, porque el error es instructivo:

- pasaba `None` como catálogo, cuando ambos juegos **sí** están en catálogo y por separado
  funcionan;
- inventaba un `systemd` común del que colgaban las dos ejecuciones.

Los árboles reales no comparten raíz: son procesos **huérfanos adoptados por init**
(`ppid = 1`). El `systemd` común era una invención del fixture, y de ahí salía la fusión que se
creía observar. Con las topologías reales (`ESLABONG_TOPOLOGIA_REAL` + `TATTOO_TOPOLOGIA_REAL`)
y los dos catálogos reales a la vez, el resultado es **dos grupos independientes**.

La causa de que la primera reproducción muriera en `elegir_principal_con_catalogo` era el
`None`: sin índice no hay `confirma()` que pueda confirmar nada. No había defecto que corregir
ahí.

Conclusión: **no se cambia `elegir_principal_con_catalogo`**, no se relaja `dentro_del_juego` y
no se toca el contrato de identidad desconocida. Tampoco se añade `heronite-rs` a la lista de
infraestructura: es una excepción por nombre sin necesidad demostrada, y el criterio «el hijo
inmediato es el juego» no distingue un lanzador persistente de un envoltorio exclusivo.

### Verificación

- `cargo test --bins`: **894 pasan, 0 fallan, 1 ignorado**.
- `cargo clippy --bins` y `cargo check --bins`: sin errores.
- `npx tsc --noEmit`: limpio.

### Límite explícito

Esto es reproducción **simulada** con fixtures reales; no demuestra que la simultaneidad
funcione en el equipo. La fase **sigue abierta** hasta la revalidación real.

## Octava corrección de 5.3 — el defecto de entrada (auditoría independiente)

La séptima corrección se validó en el equipo y **falló**: Tattoo Tycoon, Eslabong y Palworld
seguían duplicándose, y las tres pruebas simultáneas fallaron. Una auditoría independiente del
código, con el diagnóstico real de 367 registros, encontró un defecto que ninguna prueba
anterior podía ver.

### P0 — producción y pruebas no ejecutaban el mismo pipeline

En `proceso_linux.rs`, el bucle por `/proc` descartaba los procesos que no pasaban el
prefiltro con `continue`, y `topologia.push(...)` estaba **después** de ese `continue`. Solo
había una llamada a `topologia.push` en todo el fichero.

Consecuencia: **la topología de producción contenía únicamente los candidatos**. Los eslabones
descartados (`python3`, `reaper`, `srt-bwrap`) no estaban, así que la cadena se cortaba y un
mismo lanzamiento salía en dos grupos. El camino de pruebas, en cambio, llamaba a
`agrupar_con_topologia(&validos, procesos)` con la topología **completa**: probaba un pipeline
que producción no ejecutaba. Esa divergencia es la razón exacta de que 885 tests pasaran
mientras el equipo fallaba.

Era, además, una violación del contrato aprobado: los descartados deben conservarse como
eslabones topológicos sin poder acreditar ejecución. El comentario del código decía una cosa y
la implementación hacía otra.

Correcciones:

1. **Topología barata**: `rasgos_de_topologia` lee solo `/proc/<pid>/stat` y el nombre del
   ejecutable. Se construye para **todos** los procesos observados, **antes** del prefiltro.
   Sin argumentos, sin entorno, sin `cwd`: no encarece la pasada.
2. **Un solo criterio de prefiltro**: `puede_ser_juego` decide sobre rasgos ya leídos y lo usan
   **ambos** caminos. `parece_juego` —la versión paralela leída de `/proc`— se eliminó para que
   no puedan volver a divergir.
3. Los descartados siguen sin ser miembros ni representantes: no llevan evidencia de juego.

### P2 — continuidad de identidad confundida con continuidad de instancia

En `sessions_service.rs` el refresco del árbol aceptaba cualquier clave de la sesión que
siguiera viva en `/proc` (`|| self.sigue_vivo(c)`), sin comprobar que perteneciera al grupo
actual. Eso da continuidad sin demostrar pertenencia: un proceso vivo de otra partida, o un
auxiliar superviviente, bastaba para adoptar el grupo actual. Es la vía por la que un juego
podía cambiar de ejecución sin cerrar sesión.

Ahora la coincidencia tiene que ser con un proceso **de este grupo**. Pertenecer al árbol es
topología; seguir vivo no dice de quién.

### P1 y P3 tras corregir la entrada

- **P1** (infraestructura sobre información incompleta): era consecuencia de P0. Con la
  topología completa, `es_infraestructura` distingue bien: los `systemd` de usuario no son
  miembros y el `systemd-inhibit` del lanzamiento sí es su ancla. No se cambió la heurística.
- **P3** (separación por AppID): se midió con las cuatro cadenas reales (Palworld, Deskrawl,
  Tattoo Tycoon, Eslabong) y **no fragmenta** ningún lanzamiento: ningún grupo queda formado
  solo por envoltorios sin ejecución acreditada. Se deja como está; ya se había intentado
  heredar el AppID y se revirtió por una razón medida.

### Verificación

- `los_descartados_siguen_siendo_eslabones_de_la_cadena` — sobre el camino de producción
  (`escanear_desde_con_catalogo`): el envoltorio y el juego quedan juntos y el `python3`
  descartado no es miembro.
- `la_infraestructura_compartida_no_une_ejecuciones_distintas`.
- `un_eslabon_sin_appid_no_forma_grupo_propio` — las cuatro cadenas reales.
- `una_coincidencia_de_nombre_no_adopta_procesos_de_otra_ejecucion` — P2.

Comprobaciones: `cargo test --bins` **889 passed, 0 failed, 1 ignored**; `clippy --bins` 0
errores (1 aviso preexistente de 9 argumentos); `tsc --noEmit` limpio; `vitest` **1027
passed**.

Se conserva lo ya validado en el equipo: Starsector estable, Deskrawl individual correcto,
Star Valor correcto y el cierre correcto de los seis juegos.

### Límites

- **Sigue sin ser validación real.** Falta reejecutar el protocolo en CachyOS, sobre todo las
  tres combinaciones simultáneas, que son las que fallaron.
- No se ha corregido el volcado de diagnóstico (campos del enriquecimiento), que sigue como
  trabajo futuro: no es causa de ningún defecto observado, pero dificulta auditar.
- Que el `cwd` pueda acreditar por sí solo en un árbol sin AppID ni catálogo no está medido
  con datos reales.

## Séptima corrección de 5.3 — duplicaciones y el bucle de Starsector

Segunda validación real en CachyOS, sobre `diag_ciclo_vida.json` (1327 registros, 626
escaneos). Lo que sigue sale de esos datos, no de fixtures.

### Lo que ya funcionaba y se conserva

El ciclo de vida quedó validado: `ses_20261126121612` (Tattoo Tycoon) terminó con
`evidencia_proceso: terminada`, `vivos_de_la_ejecucion: []`, `arbol_del_lanzamiento: []`,
`cerrada_en 12:44:14` y `pasadas_sin_verlo: 3`. Dolphin, Steam y Heroic siguieron abiertos sin
mantenerla, reiniciar Thoriapp no la resucitó, y los seis juegos desaparecen al cerrarse.
Star Valor (Lutris/Wine) entra correcto. Nada de esto se ha tocado.

### A y B: el ascenso topológico daba raíces distintas al mismo lanzamiento

Causa exacta, reconstruida con las cadenas del diagnóstico:

| Juego | Candidato | `ppid` | Raíz antigua | Por qué |
|---|---|---|---|---|
| Palworld (reg. 1219) | `426782` wine64-preloader | 426674 | **426577** | se paraba en `426577`, que era genérico |
| Palworld | `426577` systemd-inhibit | 426576 | **426576** | su propio padre no era genérico, subía uno más |
| Deskrawl (reg. 1089) | `421933` wine-preloader | 421927 | **421894** | se paraba en `pv-adverb` |
| Deskrawl | `421894` pv-adverb | 421818 | **3355** | subía hasta el `systemd` de usuario |

Dos raíces distintas con el **mismo** AppID → dos grupos → dos sesiones. Por eso Deskrawl y
Palworld se duplicaban aunque compartieran AppID: el `(raíz, AppID)` no era la explicación,
la asimetría de la raíz sí.

`raiz_en_topologia` subía mientras el nodo *actual* no fuese genérico y devolvía `actual`, así
que cada eslabón se paraba donde le tocaba. Ahora se sube siempre hasta el **eslabón propio
más alto**, el primero por debajo de la infraestructura, de modo que toda la cadena obtiene
el mismo nodo.

Qué es infraestructura se decide por estructura, no por nombre: un genérico **con hijos no
genéricos** encabeza una ejecución concreta y es su ancla (el `systemd-inhibit` que Steam
lanza para un juego); un genérico cuyos hijos son todos genéricos encabeza varias y no une
nada (el `systemd` de usuario). Los `systemd` de usuario ya no entran en el grupo del juego y
PID 1 no se usa como raíz unificadora.

Esto **también era B**: `pv-adverb` y `wine-preloader` acaban siendo representantes de grupos
separados en lugar de quedar unidos al árbol del juego. No estaba resuelto por la corrección
de C.

### C: el intérprete nativo no acreditaba ejecución

Regresión real de Starsector (registros 1249-1262): escaneo con 1 grupo → sesión CREADA →
×3 NO duplicada → CREADA otra vez con el **mismo PID y el mismo `starttime`** → ×2 NO
duplicada. El bucle «Juego detectado → buscando juego → juego detectado» no era visual.

Cadena demostrada: `java` no es auxiliar ni genérico, pero `ejecuta_de_verdad` es `null` (no
es un `.exe`) → `tiene_evidencia_de_juego` miraba `ejecutable_del_juego`, `appid_del_entorno`,
`appid_de_argumentos` y `carpeta_declarada`, y **no el `cwd`** → `false` →
`vivos_de_la_ejecucion` vacío → `solapa_el_juego` no reconoce la instancia → sesión nueva.
La asimetría con `claves_del_juego_de`, que **sí** caía al representante, era el resto del
defecto.

Se admitió el `cwd` con la condición estricta acordada: solo si existe una relación
verificable con una carpeta conocida (la que el proceso declara, la de `install_dirs` del
grupo, o la que la correlación del catálogo dejó escrita al abrir la sesión). No se admite
por parecido de nombres, y la pertenencia al directorio no convierte en ejecutable del juego a
cualquier proceso que pase por ahí. No hay excepción para Java ni para Starsector.

### Verificación

Fixtures nuevos fieles a las cadenas reales (`PALWORLD_REAL_5_3`), con los `ppid` del
diagnóstico y no `ppid: 1` como los antiguos; eso último es lo que hacía que las regresiones
pasaran mientras producción fallaba.

- `palworld_real_5_3_da_un_solo_grupo` — un lanzamiento, un grupo.
- `palworld_real_5_3_no_mete_los_systemd_en_el_grupo_del_juego`.
- `dos_lanzamientos_bajo_el_mismo_systemd_no_se_fusionan` — dos ejecuciones con ancestro
  común conservan grupos distintos. **Este test encontró un defecto real en el primer intento
  de arreglo**: la regla «más de una rama» fusionaba ambas. Se corrigió la regla, no el test.
- `regresion_starsector_siete_pasadas_conservan_una_sola_sesion` — las siete pasadas del
  diagnóstico, con PID y `starttime` constantes, comprobando también que
  `vivos_de_la_ejecucion` no queda vacío y que la evidencia es `Observada` en todas.

Comprobaciones: `cargo test --bins` **885 passed, 0 failed, 1 ignored**; `clippy --bins` 0
errores (1 aviso preexistente de 9 argumentos); `tsc --noEmit` limpio; `vitest` **1027
passed (75 ficheros)**.

### Límites y trabajo futuro

- **Nada de esto es validación real.** Falta reejecutar el protocolo en CachyOS con los seis
  juegos y comprobar que ningún juego se duplica.
- El volcado de diagnóstico muestra `candidatos` con `ejecuta_de_verdad`, `steam_app_id` y
  `wine_prefix` a `null` y `recorrido_del_ejecutable` vacío aunque las decisiones posteriores
  usen prefijo e identidad: parece registrarse **antes** del enriquecimiento. Queda como
  trabajo futuro, junto con alinear los nombres de campos anidados; no se ha tocado en esta
  ronda para no ampliar el alcance.
- Que dos juegos compartan un `systemd` de usuario y se lancen por la misma cadena de
  `systemd` (no mediante `systemd-inhibit`) no está cubierto por datos reales: el criterio
  estructural lo separa, pero no se ha medido.
- Mejoras marginales pendientes: revisar si `es_ancestro_generico` necesita `srt-logger` y
  otros helpers de Steam, y si el tope de 64 saltos del ascenso conviene hacerlo configurable.

## Sexta corrección de 5.3 — la sesión se sostenía con un auxiliar

La validación real en CachyOS **falló** y contradijo las pruebas automáticas. Esto es lo que
demostró el diagnóstico frente a lo que decían los fixtures.

### Estado de los bloques según la validación real

| Bloque | Estado real | Qué se vio |
|---|---|---|
| **A** — un grupo por juego | ❌ **No pasa** | Eslabong ×2 grupos, Tattoo ×2, Palworld ×3. Un juego abrió sesión llamada `steam` con AppID 1623730. |
| **B** — auxiliares no abren sesión | ❌ **No pasa** | `systemd-inhibit` y `pv-adverb` seguían creando sesiones en producción. |
| **C** — continuidad de sesión | ❌ **No pasa** | Sesión de Tattoo Tycoon `OBSERVADA` durante horas con el juego cerrado. |
| D — IDs únicos | ✅ Correcto | Se vieron sufijos `_2`, `_3`. |
| E — Wine/Proton | ✅ Correcto | `bajo_proton` solo con Proton. |
| F — ejecutable de Heroic | ✅ Correcto | `exec=/home/jugador/Games/Heroic/TattooTycoon/Tattoo Tycoon.exe`. |

### La causa raíz de C (y su relación con A y B)

La sesión residual `ses_20261126121612` (Tattoo Tycoon, PID 327412) tenía 13 claves en
`vivos_de_la_ejecucion`. De esos 13 procesos solo sobrevivían dos, y **ninguno era el juego**:
`dolphin` (PID 16137) y `srt-logger` (PID 127349). Tres defectos encadenados:

1. **`claves_de_la_ejecucion` guardaba todos los miembros del grupo**, sin filtrar. La
   pertenencia topológica se estaba usando como evidencia de ejecución.
2. **`paso()` decidía la vida con `.any()` sobre esa lista**, así que un auxiliar vivo bastaba
   para poner `pasadas_sin_verlo` a 0 en cada pasada. Se medían 465–491 procesos y **0 grupos**
   en los escaneos 69/72/222/225 y la sesión seguía publicándose como `OBSERVADA`.
3. **El ciclo de vida no consultaba el escaneo**: miraba `/proc` por su cuenta, así que «el
   escaneo no ve ningún juego» no podía cerrar nada.

A esto se sumaba un defecto independiente: **`stat()` descartaba el campo de estado de
`/proc/<pid>/stat`** con `let _ =`. Un proceso terminado y no recogido conserva su `starttime`,
así que constaba vivo indefinidamente. Se reprodujo con un fork/zombi real: `estado='Z'` y
`sigue_vivo()` devolvía `true`.

### La corrección: cuatro conceptos separados

Se separó lo que estaba mezclado en un solo campo:

- **Topología** → `miembros` del grupo.
- **Identidad del juego** → `identidad` (AppID, nombre, carpeta).
- **Continuidad de instancia** → `arbol_del_lanzamiento` (nuevo campo, `serde(default)`).
- **Ejecución activa** → `vivos_de_la_ejecucion`, ahora **solo** con procesos que acreditan.

`acredita_ejecucion` exige `ejecuta_de_verdad == Some(true)` o ser representante con evidencia
propia, y **nunca** admite auxiliares ni ancestros genéricos. Ni el AppID, ni el catálogo, ni el
prefijo de Wine bastan por separado. No se añadió ninguna lista negra de `dolphin` ni de
`srt-logger`: el defecto era estructural.

`paso()` ahora escanea **antes** de decidir el ciclo de vida y exige que el escaneo vea el
juego. Un escaneo válido con 0 grupos cierra por el ciclo normal; sin visibilidad no se cierra
nada. `ultima_observacion` solo avanza cuando se ve el juego.

Las **sesiones persistidas se revalidan al cargar**: las listas contaminadas escritas por
versiones anteriores no se usan como prueba. Si el escaneo no ve el juego, la sesión pasa a
`VisibilidadPerdida` (no se cierra de golpe, no se borra nada, no se tocan IDs ni fechas).

`EstadoDeLaClave` distingue ahora cinco casos: vivo, terminado, PID reutilizado, zombi e
inaccesible. `Z`, `X` y `x` no acreditan vida; «no lo veo» no es «terminó».

### Pruebas con los datos reales

Se añadió el árbol **real** de Tattoo Tycoon (9 procesos: `umu-run`, `python3`, `heroic`,
`wine-preloader`, `wine64-preloader`, `pv-adverb`, `dolphin` 16137 y `srt-logger` 127349), no
un fixture simplificado. Regresiones nuevas, todas por el pipeline completo:

- `el_juego_se_cierra_y_dolphin_y_srt_logger_no_mantienen_la_sesion` — el contador progresa y
  la sesión termina; comprueba explícitamente que ni 16137 ni 127349 están en la ejecución.
- `ultima_observacion_no_avanza_por_un_auxiliar_superviviente`.
- `una_sesion_persistida_contaminada_no_revive_al_reiniciar` — siembra el disco con la lista
  contaminada y verifica que no se publica `Observando` ni se inventa un cierre.
- `una_sesion_persistida_valida_se_recupera_al_reiniciar` — conserva id, fecha y snapshot.
- Más las 7 del bloque C, que siguen verdes (los 4 fallos intermedios eran reales y se
  corrigieron sin aflojar la regla).

### Verificación

- `cargo test --bins`: **881 passed, 0 failed, 1 ignored**.
- `cargo clippy --bins`: 0 errores (1 aviso preexistente de 9 argumentos).
- `npx tsc --noEmit`: limpio. `npx vitest run`: **1027 passed (75 ficheros)**.

### Límites que siguen abiertos

- **A no se declara resuelto.** El agrupador sigue separando por `(raíz, AppID)`. Que dos
  grupos de Palworld (`systemd-inhibit`/`pv-adverb`/`wine-preloader`) fueran además rechazados
  al crear sesión por la corrección de B no demuestra que la agrupación sea correcta. Hace
  falta reejecutar el protocolo real con el árbol de Palworld completo y comparar.
- **B necesita confirmación real**: los tests dicen que un auxiliar no abre sesión, pero eso ya
  lo decían antes y en producción sí ocurría. Solo el equipo lo dirá.
- Nada de esto sustituye al protocolo de validación real de 5.3.

## 5.3 — Topología, clasificación, IDs y Wine/Proton (ronda de corrección)

Causa raíz de la duplicación: `agrupar_por_padre` agrupaba por **padre inmediato** y solo
veía los procesos que habían pasado el filtro. Al descartar un eslabón intermedio, el árbol se
partía en varios grupos con la misma identidad, y cada grupo abría su propia sesión. No era un
problema de nombres ni de AppID: era topología perdida.

### Qué se corrigió

- **Topología separada de elegibilidad** (`agrupar_con_topologia`): se guarda la relación
  PID/PPID de **todos** los procesos observados y se agrupa subiendo por esa topología. Un
  proceso descartado sigue sirviendo de puente sin ser miembro, ni puntuar, ni representar.
  Índice por PID, sin recorrido cuadrático. Se corta en ancestros genéricos (systemd, escritorio,
  lanzadores) para no fusionar dos juegos distintos por su abuelo común.
- **Clasificación**: el prefijo de Wine **ya no confirma** que un proceso sea el juego, solo lo
  admite. Era la causa del falso positivo de `pv-adverb` (252630), que abría una sesión falsa
  de Tattoo Tycoon antes de que arrancara nada.
- **IDs únicos** (`id_de_sesion`): dos sesiones del mismo segundo ya no comparten identificador.
  El primero conserva el formato histórico `ses_<timestamp>`; los siguientes llevan sufijo
  `_2`, `_3`… No se reescribe ningún id guardado.
- **Wine vs Proton**: `bajo_proton` significa ahora Proton **específicamente**; el campo nuevo
  `bajo_compatibilidad` responde «ejecuta un binario Windows bajo Wine *o* Proton», que es lo
  que necesita la detección. Star Valor (Lutris + Wine) deja de aparecer como Proton.
- **Heroic**: si `install.executable` viene vacío, se complementa desde
  `store_cache/legendary_library.json` emparejando por **id de Epic exacto**, nunca por título.
- **Diagnósticos**: `raiz_calculada` ya se rellena (antes siempre `None` aunque la cadena estaba
  calculada); los descartes llevan su `ancestros`, para poder explicar dónde se rompió el árbol.
- **Continuidad de sesión (bloque C, faltaba)**: la sesión se identificaba por la clave del
  **representante** (`pid@starttime`), pero esa clave identifica un *proceso*, no una
  *ejecución*. En Deskrawl el representante pasó de `210465` a `210612` dentro de la misma
  partida y eso abrió **dos sesiones** de una sola ejecución. Ahora la sesión guarda
  `vivos_de_la_ejecucion` (todas las claves de su grupo) y la continuidad se decide por
  cualquiera de ellas: si el representante cambia pero el proceso del juego o un envoltorio de
  la misma ejecución sigue, la sesión es la misma. La comparación **no** usa la lista entera a
  secas —un envoltorio sobrevive de una partida a la siguiente y fusionaría ejecuciones
  distintas—, y `starttime` sigue distinguiendo un PID reutilizado. Campo con
  `#[serde(default)]`: las sesiones ya guardadas no se migran ni se reescriben.

### Verificación

Se añadieron los tres árboles reales capturados en CachyOS como fixtures
(`ESLABONG_TOPOLOGIA_REAL`, `TATTOO_TOPOLOGIA_REAL`, `PALWORLD_TOPOLOGIA_REAL`) y sus pruebas
exigen **un solo grupo** cada uno, que el envoltorio suelto no sea representante, que los falsos
positivos del arranque no abran sesión y que dos instancias del mismo juego sigan siendo dos
grupos. Para el bloque C hay siete pruebas por el pipeline de producción (cambio de
representante, desaparición del representante, conservación de id/instante/instantánea/
grabaciones, PID reutilizado, cierre y reapertura, dos instancias y pérdida temporal de
visibilidad). El bloque F se verifica de extremo a extremo: el ejecutable de
`legendary_library.json` llega al `EntradaDeCatalogo` y el `IndiceDelCatalogo` del observador lo
reconoce. 877 pruebas Rust y 1027 de TypeScript en verde; `clippy` sin errores.

### Límites honestos

- Esto está demostrado con los **árboles capturados**, no con el juego corriendo ahora mismo.
  El protocolo real de 5 s sigue pendiente en el equipo.
- La fusión se apoya en la topología observada en **una** pasada. Un proceso cuyo padre no se
  ve (namespace distinto, permisos) puede seguir partiendo el árbol; el diagnóstico ya lo deja
  ver con `ancestros` y `raiz_calculada`.
- Lutris no se ha tocado: sus dos casos validados siguen cubiertos por sus pruebas.

## 5.3 — Corrección del pipeline multi-lanzador

Corrección del fallo que dejaba fuera a los juegos externos. **Pendiente de validación real en
CachyOS**: lo que sigue está probado con fixtures de datos reales, no con el equipo del usuario.

### Causa raíz

El pipeline tenía **dos mundos desconectados**. El catálogo de lanzadores (Steam + Lutris +
Heroic/UMU) estaba completo y la correlación por carpeta, prefijo de Wine y ejecutable
funcionaba —hay pruebas de ello—, pero **nunca llegaba a consultarse**:

1. **El prefiltro de `/proc` solo admitía evidencia de Steam**: ruta de Proton, ruta dentro de
   `steamapps/common`, `.exe` en la línea de comandos o `comm` con extensión. Un juego de Lutris
   o Heronite no cumple ninguna, así que se descartaba antes de que nadie mirase el catálogo.
2. **`escanear_desde`** volvía a filtrar por lo mismo (nombre, AppID, `steamapps/common`).
3. **`armar_grupo`** exigía nombre, AppID o carpeta de Steam para aceptar un grupo.
4. **`elegir_principal`** solo aceptaba como representante a un proceso con rol
   `EjecutableDelJuego`, y ese rol solo se concedía con evidencia de Steam.
5. **`resolver_identidad`** solo consultaba la biblioteca de Steam; el catálogo únicamente
   rellenaba el nombre comercial, nunca decidía la identidad.

Los tres juegos externos se perdían en el eslabón 1, y los que hubieran pasado habrían muerto en
el 2, el 3 o el 4. No era un catálogo roto: era un catálogo al que no se preguntaba.

### Por qué las pruebas no lo detectaron

Las pruebas existentes del catálogo construían los `EntradaDeCatalogo` y los `RasgosDeProceso` a
mano y llamaban directamente a `correlacionar_con_el_catalogo`. Probaban el eslabón 8 de la
cadena y saltaban el 2. Es el mismo error que el fixture anterior de Deskrawl: datos ideales que
la producción nunca genera. Ahora los tests de integración recorren el prefiltro real.

### Qué se corrigió

| Pieza | Corrección |
|---|---|
| `IndiceDelCatalogo` (`proceso_linux.rs`) | Huella del catálogo construida **una vez por pasada** desde la caché compartida. Nada de SQLite ni YAML por proceso. |
| `parece_juego` | El catálogo se consulta **antes** de decidir, y su evidencia se admite antes de la lista de procesos del sistema. |
| `escanear_desde_con_catalogo` | El filtro y la formación de grupos aceptan la evidencia del catálogo. |
| `elegir_principal_con_catalogo` / `repartir_papeles_con_catalogo` | Un juego externo puede llegar a `EjecutableDelJuego`, que es la regla dura para representar la sesión. |
| `resolver_identidad_con_catalogo` | Nueva vía 5b-bis por **directorio de trabajo**, 5a carpeta declarada, 5b prefijo de Wine, 5c ejecutable. Identidad sin AppID. |
| `appid_consensuado` | AppID `0` es **ausencia**, no identidad. Dos ceros coincidentes tampoco identifican. |
| `RasgosDeProceso::cwd` | Nuevo campo, leído de `/proc/<pid>/cwd`, para los juegos que arrancan por intérprete. |
| `WINEPREFIX` | Añadido a `VARIABLES_PERMITIDAS`; se normaliza y se usa solo como evidencia de correlación. |

### El caso de los intérpretes (Starsector)

El árbol real es `lutris-wrapper` (python) → `starsector.sh` (bash) → `java`. Ninguno de los tres
nombra el juego ni lleva variables del lanzador. La única evidencia es que **trabajan en la
carpeta del juego**, así que el catálogo aporta esa carpeta y la clasificación por estructura
decide quién representa la sesión: el `java` que ejecuta la clase del juego.

Sin listas de nombres: nada de `java`, `Starsector` ni `StarfarerLauncher` codificados.

### Protección contra el efecto contrario

Admitir por el catálogo no puede convertir en juego a cualquier proceso:

- Un catálogo vacío **no admite nada** (sin datos no se adivina).
- `java`, `python3` y `bash` ajenos quedan fuera: el primero que probé lo demostró, porque
  `/home/jugador` acabó en el índice y admitía todo el árbol del usuario. La comparación de rutas no
  es simétrica: la ruta del proceso debe estar **por debajo** de la instalación, nunca por encima.
- La carpeta de un ejecutable **no** se trata como instalación declarada: se guarda aparte como
  derivada, para no presentarla como algo que el lanzador no dijo.
- El `cwd` solo se compara **exacto** contra la carpeta del ejecutable. Por sí solo no confirma.

### Coste medido

Método: `Instant` sobre el índice y el prefiltro con un catálogo de 4 entradas y el árbol real de
Starsector, 10 000 vueltas.

| Operación | Coste |
|---|---|
| Construir el índice desde la caché | ~19 µs por pasada |
| Prefiltro de 3 procesos | ~16 µs por pasada |

Sin accesos a disco: el índice se construye sobre la caché de `catalogo_lanzadores::obtener()`,
que sigue revalidando cada 5 minutos o cuando se invalida al activar el observador.

### Pruebas

- **828** pruebas Rust (antes 818), 1 ignorada a propósito; `cargo check` y `clippy` limpios;
  `rustfmt` sin diferencias en los ficheros tocados.
- **1027** pruebas TypeScript, `tsc --noEmit` limpio.
- Nuevas pruebas de integración que recorren el prefiltro real: Starsector (script + intérprete),
  Star Valor (Wine sin AppID), Eslabong (UMU con AppID 0), dos juegos externos a la vez, catálogo
  vacío, intérpretes ajenos, evidencia ambigua y regresión de Deskrawl.

### Limitaciones reconocidas

- **Nada de esto está validado en la máquina real.** Los fixtures son datos reales procesados por
  código real, pero no es el equipo del usuario. La validación de CachyOS sigue pendiente.
- El adaptador de Lutris sigue descartando el juego si falta el `.yml`; no se ha tocado en esta
  corrección.
- El alias de un juego presente en dos lanzadores se agrupa por título, no por identificador de
  plataforma: dos juegos distintos con el mismo título se confundirían.
- `java` con la clase del juego en una carpeta **compartida** por dos juegos da identidad
  desconocida, no una al azar. Es el comportamiento buscado, pero conviene saberlo.

## 5.3 — Validación real en CachyOS: resultados y regresión de Steam

Esta ronda parte de **pruebas reales en el equipo del usuario**, no de fixtures. Es la
primera vez que hay resultados de la máquina real para el pipeline multi-lanzador.

### Lo que quedó validado de verdad

| Caso | Resultado real |
|---|---|
| Starsector — Lutris, Linux nativo | Detección e identidad correctas |
| Starsector — cierre y reapertura | Correcto |
| Star Valor — Lutris, Wine | Detección correcta |

Esto cierra la duda principal de la ronda anterior: el prefiltro por catálogo y la
correlación por `cwd` funcionan fuera de las pruebas. **Se preserva ese comportamiento** y
las regresiones nuevas lo comprueban junto al resto.

Queda pendiente comprobar sobre datos reales los contratos de persistencia de las sesiones
(clave de proceso, continuidad tras pérdida de visibilidad, no reutilización al reabrir).

### La regresión de Steam, y su causa demostrada

Síntoma real: Deskrawl se publicaba como «juego sin identificar» y, con Palworld abierto a
la vez, la pantalla decía «Varios juegos en ejecución: Palworld, Palworld, Deskrawl: Idle
ARPG».

**Causa raíz (una sola, demostrada con reproducción antes de corregir):** al resolver una
identidad por el **entorno del proceso**, `resolver_identidad_con_catalogo` devolvía en
seguida con `nombre_comercial: None`. El nombre se rellenaba después, en `sesion_de_grupo`,
a partir del AppID. La corrección anterior dejó de pisar ese nombre (era correcto, porque
pisaba también el de los juegos externos que sí se habían resuelto), y con ello un juego de
Steam se quedó sin título: el AppID era correcto, el nombre no había quién lo pusiera.

Es un caso de dos motores de identidad para la misma decisión. La corrección **elimina el
segundo**, no lo parchea: la identidad por entorno resuelve ahora el título contra el
**mismo** catálogo y con el mismo criterio que un juego externo.

**Qué se comprobó y qué no** (no se da por buena una hipótesis sin mirarla):

- Se comprobó si el catálogo admitía wrappers o runtimes como grupos propios. Con los
  árboles reales de Palworld y Deskrawl, **antes y después** de la corrección, el escaneo da
  **un grupo por juego**. La hipótesis «la ampliación de vías duplica grupos» es **falsa**
  con los datos disponibles.
- No se ha podido reproducir la duplicación «Palworld, Palworld» desde el escaneo: aparece en
  lo **publicado**, no en los grupos. Por eso la regresión nueva compara lo que se publica a
  la interfaz, que es donde se veía el defecto.
- Un intento de reproducirla con dos árboles a la vez **sí** destapó un defecto, pero era
  del propio test (renumerar PIDs partía la cadena `pv-adverb → juego` en dos raíces y
  fabricaba grupos duplicados que producción no da). Está documentado en el helper
  `desplazar_pids`, que ahora conserva la forma del árbol.

### Regresiones añadidas

Recorren el pipeline completo (catálogo → índice → prefiltro → agrupación → correlación →
identidad → sesión) y comparan **lo publicado**, no solo lo guardado:

- Palworld solo: una entrada, con nombre.
- Palworld con `systemd-inhibit`: una entrada (el inhibidor hereda el AppID, pero no es otro juego).
- Deskrawl (dos variantes de envoltorio): una entrada, con nombre, y el auxiliar fuera.
- Palworld y Deskrawl a la vez: exactamente dos entradas.
- Dos instancias legítimas del mismo juego: **dos sesiones** (no se deduplica por AppID).
- Catalogo de cajón (`Descargas`) no confirma ningún juego.

### Heronite y Heroic: causas localizadas, corrección bloqueada por falta de datos

**No hay corrección especulativa.** Las dos causas están demostradas leyendo el código, pero
arreglarlas exige saber qué campos traen los ficheros reales del host, y eso no se puede
inventar.

**Heronite (eslabong).** El adaptador **no puede** rellenar `id_plataforma`, `install_dir`,
`wine_prefix` ni `exec` porque el struct `HeroniteGame` **no tiene campos** para el prefijo ni
para el ejecutable: solo lee `install.executable` y la carpeta de instalación. Los datos de
lanzamiento viven en los ficheros de runner de Heronite, que la app no interpreta. Por eso las
ocho entradas salen con esos campos a `null`, y por eso eslabong no correlaciona. **La ronda
anterior no documentó ninguna corrección de este adaptador porque no la hubo.**

**Heroic (Tattoo Tycoon).** El adaptador de Heroic lee la biblioteca de la tienda
(`legendary_library.json`), que trae título, AppID de Epic e `install_path`, pero **no lee**
la configuración por juego, que es donde Heroic guarda el prefijo y el ejecutable. Con
`install_dir` = `/home/jugador/Games/Heroic/TattooTycoon`, la correlación por carpeta debería
funcionar; si no lo hace, hay que ver el catálogo efectivo real antes de tocar nada.

### Qué falta para cerrar

1. Datos reales de Heronite y Heroic (comandos abajo).
2. Repetir la validación real de Steam, Deskrawl y Palworld con la corrección.
3. Comprobar los contratos de persistencia de sesiones sobre datos reales.

## 5.3 — Adaptadores Heronite y Heroic: implementación con datos reales

Datos de partida: los ficheros reales de CachyOS transcritos por el usuario. Nada de esto está
validado todavía en ejecución.

### Causa raíz común

Ni Heronite ni Heroic leían su `GamesConfig/<id>.json`. El código ni siquiera nombraba ese
directorio. El prefijo y el runtime se escribían a `None` en el adaptador, y por eso las ocho
entradas de Heronite salían con `wine_prefix` y `exec` a `null` y Tattoo Tycoon no se
detectaba. No era un problema de correlación: faltaban los datos.

### Heronite

- Se lee `GamesConfig/<appName>.json` con la ruta **construida** desde el identificador de esa
  entrada. No se busca "el JSON que tenga un prefijo": eso cogería el de otro juego (hay
  prueba que lo impide).
- Relación de fuentes por identificador exacto (`app_name` / `appName` / nombre del fichero),
  nunca por título.
- **Precedencia de ejecutables**: `remappedExecutable` (de `local_library`) manda sobre
  `install.executable`. No es preferencia de estilo: es lo que hace el lanzador cuando el
  usuario cambia el ejecutable desde su interfaz. Se conservan los dos.
- `install_path` pasa a ser la carpeta de instalación (`folder_name`), no `launcher_args`,
  que era la línea de arranque.
- `playniteId` con prefijo `heroic_` **no** se usa como prueba de lanzador ni de tienda.
- Las portadas con AppID de Steam **no** generan identidad: `appid` sigue siendo `None`.

### Heroic

- Se lee `GamesConfig/<app_name>.json` y de ahí salen prefijo y runtime configurado.
- El ejecutable de Epic viene **dentro de `install`**, relativo y con espacios
  (`Tattoo Tycoon.exe`). Buscarlo en la raíz devolvía `None`; se descubrió con una prueba.
  Se resuelve contra `install_path` sin recortar ni partir por espacios.
- Identidad: `app_name` de Epic prefijado con la tienda. `legendary` queda como runner de
  **gestión**, no como runtime de ejecución.

### Compartido (sin framework)

`ConfigDelJuego` + `leer_config_del_juego` en `launchers.rs`: una lectura y un tipo para los dos
lanzadores.

**Estructura real confirmada** (antes era una suposición): `GamesConfig.json` es un **mapa de
identificador a configuración**; la clave del objeto raíz es el propio id del juego.

```json
{ "5WzVLqXjCNJWsvmPCz4M4N": { "wineVersion": {…}, "winePrefix": "…" }, "otroId": {…} }
```

Por eso la lectura es acceso directo por clave: `json.get(id)`. La búsqueda recursiva de hasta
seis niveles que había se **eliminó** — era una precaución por no conocer el formato, y con el
formato conocido solo servía para poder coger la configuración de otro juego. Se lee
`winePrefix` y `wineVersion.{bin,name,type}` de la entrada pedida, y nada más. Sin respaldos
para formatos hipotéticos.

**La ruta del fichero es `base/GamesConfig/<id>.json`**, un fichero por juego: la
simplificación afectó solo a la navegación interna del JSON, no a la ubicación en disco.

### Regresión de rutas detectada y corregida (misma ronda)

Al simplificar, `leer_config_del_juego` pasó a recibir `base/GamesConfig.json` en ambas
llamadas. Era un fallo de borde en la refactorización, no del análisis: la estructura interna
era peculiar, la del fichero no. Corregido a `base/GamesConfig/<id>.json` en los dos
adaptadores. Lo cubren dos pruebas de **integración** que crean el árbol real y ejecutan
`scan_heronite_games` y `scan_heroic_epic_games` con `HOME` apuntando a él.

### Segundo fallo real, descubierto por esas pruebas de integración

Heroic leía `install_path` de la raíz de la entrada. En los datos reales de Tattoo Tycoon
está **dentro de `install`**, así que `install_path` salía `None`, `path_exists` daba `false`
y el juego se descartaba como "carpeta no existe" —antes incluso de mirar su configuración.
Corregido con `install.install_path` y respaldo en la raíz, porque
`legendaryConfig/legendary/installed.json` sí lo escribe arriba. El respaldo está justificado
por un contrato existente, no por un formato hipotético.

### Separaciones que se mantienen

- `runner` (quién gestiona: `sideload`, `legendary`) ≠ `runtime_configurado` (Proton/Wine
  configurado). Campo nuevo y separado en `ExternalGame` y `EntradaDeCatalogo`.
- Lo configurado **no** se presenta como observado: que Heroic tenga Proton configurado no
  demuestra que el proceso use esa versión.
- El prefijo sigue siendo evidencia complementaria. La normalización base↔`pfx` ya existía
  (`normalizar_prefijo`) y no se ha tocado: no se elimina `pfx` de rutas arbitrarias.

### Verificación

- `cargo test --bins`: **850 passed / 0 failed / 1 ignored** (9 nuevas, entre ellas
  `varios_identificadores_en_el_mismo_documento_no_se_mezclan`, que impide volver a una
  búsqueda "del primer prefijo que aparezca", y una que cubre fichero ausente, JSON inválido
  y campos opcionales).
- `cargo check --bins` limpio; clippy solo el aviso preexistente de `benchmarks.rs` (9/7).
- TS: `tsc --noEmit` limpio; `vitest` **1027 passed** (75 ficheros).
- `rustfmt` aplicado a los 4 ficheros tocados.

**Todo esto está probado con fixtures que transcriben los ficheros reales. No es validación
real.** La fase 5.3 sigue ABIERTA hasta ejecutar el protocolo en CachyOS.

## 5.3 — Validación real en CachyOS (ronda anterior)

### Lo que la máquina real confirmó que funciona

| Caso | Resultado |
|---|---|
| Sin juegos abiertos | OK — sin falsos positivos |
| Deskrawl (Steam + Proton) | OK — una sesión, AppID 4623570, nombre comercial, PID representante = el que ejecuta `Deskrawl.exe` |
| Cerrar Deskrawl | OK — vuelve a «Buscando un juego…» |
| Reabrir Deskrawl | OK — sesión nueva, PID nuevo; la anterior queda cerrada |
| Palworld | Detección visual OK; falta verificar PID representante y sesión persistida |
| Envoltorios y auxiliares | Ya no abren sesiones propias |

Las correcciones de Deskrawl de la ronda anterior se sostienen en la máquina real.

### Lo que falla (los tres juegos externos)

| Juego | Lanzador | Runtime | Resultado |
|---|---|---|---|
| Eslabong | Heronite | UMU + Proton | **No detectado** |
| Star Valor | Lutris | Wine | **No detectado** |
| Starsector | Lutris | Linux nativo | **No detectado** |

Los tres aparecen en la biblioteca de Thoriapp. El observador no los detecta al ejecutarse.
Starsector es el caso decisivo: sin Wine, sin Proton, sin UMU y sin rutas Windows, el fallo
no puede atribuirse a la representación de ejercicios de Wine.

### Causa raíz auditada (código, no hipótesis)

El prefiltro de `/proc` decide qué proceso llega a ser candidato, y **solo admite tres
evidencias, las tres de Steam**:

`proceso_linux.rs:519-628` (`parece_juego`):

1. La ruta del ejecutable es de Proton (`ruta_de_proton`) → evidencia de Steam.
2. El ejecutable está en `steamapps/common` (`install_dir_de_ruta`, `evidencia_proceso.rs:508`) →
   **solo reconoce `steamapps/common`**; una carpeta de Lutris o Heronite no encaja.
3. La línea de comandos menciona un `.exe` → solo lanzamientos Windows.
4. El `comm` contiene `.exe` o `.x86_64` → convenciones de Windows y de binario nativo Steam.

Nada de eso se cumple para un juego de Lutris/Heronite. Y hay cuatro dependencias de Steam más,
confirmadas por lectura:

- `SteamAppId`/`SteamGameId` son las únicas variables de identidad que se leen. Con UMU llegan
  como **`0`**, que `appid_consensuado()` devuelve como `Ok(Some(0))` — un valor, no una
  ausencia — y el AppID 0 no identifica ningún juego.
- `WINEPREFIX` **no estaba** en la lista blanca del entorno (`VARIABLES_PERMITIDAS`), así que el
  prefijo nunca llegaba al dominio y la correlación por prefijo no tenía con qué comparar.
- `resolver_identidad` (`sessions.rs:858`) consulta **solo** la biblioteca de Steam
  (`JuegoDeBiblioteca`). El catálogo multi-lanzador entra únicamente como último recurso para
  poner `nombre_comercial`, nunca para decidir identidad ni elegibilidad.
- `asignar_juego` rechaza AppID 0, lo que confirma que cero nunca fue una identidad válida.

**Efecto medido:** un juego externo es descartado por el prefiltro antes de llegar al catálogo.
El catálogo está bien construido y la correlación por carpeta y por prefijo funciona (hay tests
que lo demuestran), pero **nunca se le pregunta**, porque el proceso no sobrevive al filtro.

### Por qué los tests no lo detectaron

Ningún test existente pasa un juego externo por el **prefiltro real** (`parece_juego`). Los tests
de catálogo y de correlación construyen `EntradaDeCatalogo` y `RasgosDeProceso` a mano y llaman
directamente a `correlacionar_con_el_catalogo`; es decir, prueban el eslabón 8 de la cadena
saltándose el 2, que es donde se pierde el juego. Es la misma clase de error que el fixture de
Deskrawl de la ronda anterior: datos ideales que producción nunca genera.

Se añadieron cuatro tests de auditoría que fijan los hallazgos (sin corregirlos aún):

- `auditoria_un_juego_externo_nativo_no_pasa_el_filtro` (Starsector/`java`)
- `auditoria_eslabong_eslabong_con_appid_cero` (UMU con `SteamAppId=0`)
- `auditoria_lutris_correlaciona_por_prefijo_cuando_no_hay_carpeta` (Lutris sin `directory`)
- `auditoria_la_biblioteca_de_steam_no_es_el_catalogo_del_observador`

### Instrumentación ampliada (opt-in, sin datos privados)

`THORIAPP_DIAGNOSTICO_PROCESOS=<fichero>` ahora registra además:

- `carpeta_declarada`, `wine_prefix` y `ejecuta_de_verdad` de cada candidato.
- El **catálogo efectivo** del observador (`catalogo`), que no es el de la biblioteca.
- La **decisión de correlación** por grupo (`correlaciones`): por qué vía correlacionó o por qué
  no, con la carpeta, el prefijo y el tamaño del catálogo.

No se registran entornos completos, credenciales ni rutas personales innecesarias.

### Detalles menores registrados (fuera de la investigación principal)

- Al representante de Deskrawl se le guarda `wine64-preloader` como ejecutable Linux, y sería
  útil conservar aparte la identidad del ejecutable Windows (`Deskrawl.exe`).
- La evidencia de identidad lista «ejecuta UnityCrashHandler64», que es un auxiliar.

### Bloqueos

- **La fase 5.3 no se puede cerrar**: tres de los cinco casos de validación real fallan.
- **No se ha aplicado ninguna corrección funcional**: falta la evidencia de la máquina real con
  la instrumentación ampliada para confirmar el eslabón exacto de cada juego.

## 5.3 — Integración multicatálogo, prefijo y ciclo de vida (ronda anterior)

Lo que cambió en esta ronda, con motivo:

### Catálogo unificado con caché híbrida (`catalogo_lanzadores.rs`)

- Una sola vista `EntradaDeCatalogo` sobre Steam + Lutris + Heroic + Heronite. No es una
  abstracción nueva: reutiliza `scan_all_launchers` y `catalogo_para_identidad`.
- **Caché con huella**, no con `mtime`: la huella es el conjunto ordenado de
  `id_plataforma|plataforma|launcher|runner|titulo|install_dir`. Detecta un cambio de
  carpeta o de runner aunque el identificador no cambie (cosa que `mtime` no distingue
  bien con SQLite en modo WAL).
- **Revalidación cada 5 min** (`REVALIDACION`), más `invalidar()` al encender el observador
  y `actualizar()` para el botón de biblioteca. Fuera de eso, **no se abre SQLite ni se
  relee el catálogo en cada pasada**.
- **Vacío legítimo ≠ fallo de lectura**. `Lectura::{Bien, Fallo}` separa ambos casos: un
  catálogo vacío se cachea como vacío; un fallo conserva lo último bueno y marca la caché
  como obsoleta, y la identidad lo dice con una evidencia explícita («catálogo
  desactualizado…») en vez de presentarlo como verificado.
- Contadores en `mod medida` para medir por separado el coste de actualizar el catálogo y
  el de una pasada normal, con datos reales.

### Prefijo de Wine: evidencia, nunca identificador

- `EntradaDeCatalogo::comparte_prefijo` normaliza el `pfx` final, porque Heronite guarda el
  directorio base y el proceso declara `…/pfx`. Se compara por componentes, no por texto.
- Se usa **solo como último recurso**, cuando la carpeta de instalación no decide (el caso
  real de Lutris con `directory` vacío). Si dos juegos comparten prefijo, no se elige
  ninguno: compartir prefijo no es compartir juego.
- **Nunca se fusionan sesiones por prefijo.** PID + starttime siguen siendo la identidad de
  instancia.

### Ciclo de vida de la sesión

- Nuevo estado `VisibilidadPerdida`: una pasada sin ver el proceso **no** cierra la sesión.
  Tras `PASADAS_SIN_VERLO` (3) pasadas seguidas sí se marca `Terminada`. Si vuelve a verse
  antes, se recupera y el contador vuelve a cero.
- Se **elimina** el descarte de grupos por AppID compartido. Confundía el AppID (identifica
  el **juego**) con la sesión (identifica la **ejecución**): cerrar y reabrir un juego
  perdía la segunda ejecución dentro de la primera. La continuidad la da la clave
  PID + starttime; el mismo PID con otro starttime es **otra** ejecución.
- Se eliminó también la herencia de AppID por raíz de lanzamiento: sin AppID propio, el
  envoltorio forma su propio grupo y no se le atribuye el de un hijo.
- El observador **escanea siempre**, haya o no una sesión abierta: antes, con un juego en
  marcha no se veía un segundo juego simultáneo.

### Confirmación de juego: sin listas infinitas

- Un `.exe` bajo Wine **no** es prueba de juego (hay aplicaciones de escritorio). Sin
  evidencia suficiente se queda en `CandidatoSinConfirmar`: no se abre sesión y no se
  descarta.
- La estructura sola tampoco basta: una herramienta de configuración o un manejador de
  fallos dentro de la carpeta del juego no lo convierten en el ejecutable del juego. Se
  confirma por catálogo, por ejecutable declarado por el lanzador, o por binario nativo en
  `steamapps/common`. Las listas de nombres (`AUXILIARES`) son **protección
  complementaria**, no el mecanismo principal: la clasificación es estructural.

### Aviso sobre el alcance

Nada de esto está validado contra el equipo real. Todo lo anterior son pruebas automáticas
con fixtures. La validación real en CachyOS sigue pendiente y es la única que puede afirmar
que la detección funciona; ver `docs/validacion-real.md`.

## 5.2 — Qué hay

- Instantánea inmutable por prueba: identidad, configuración y entorno.
- Procedencia por dato (`ConProcedencia<T>`): motor de Rust, Thoriapp, Steam,
  **MangoHud**, sistema, usuario, ejecución, desconocido.
- **Dos bloques de hardware independientes**:
  - `hardware_grabacion`: lo que registró MangoHud en el CSV (CPU, GPU, RAM en KiB + GiB,
    kernel, driver, planificador, intervalo de muestreo).
  - `entorno`: lo detectado **al analizar**.
  - Ninguno rellena los huecos del otro. Si difieren, la interfaz lo avisa sin modificar
    nada.
- `resumen_mangohud`: el `_summary.csv` original, como fuente separada. No sustituye a las
  métricas de Thoriapp ni se usa para comparar.
- `InstantaneaCard`: tarjeta plegable en la vista de benchmarks y en el detalle de
  comparaciones guardadas.

## Criterios que no se negocian

- Un hueco histórico se queda en «no consta»; nunca se rellena con datos de hoy.
- Configurar Proton ≠ haber usado Proton. Hasta 5.3, «ejecución real: no verificado».
- Un cero constante **no** implica sensor ausente: depende de la métrica.
- Correlación temporal ≠ causa.
- `os` del CSV con Proton es el runtime de Steam, **no** la distribución.
- `driver` vacío no se deduce del nombre de la GPU.
- El AppID no se toma del juego abierto: si no hay evidencia, queda desconocido.
- Las grabaciones originales de `tests/fixtures/mangohud/` no se modifican ni se borran.

## 5.4.1.A — Integridad de datos y metodología de cálculo (implementado, pendiente de revisión)

Cierra el defecto de `drop_stuck_samples` que la auditoría 5.4.0 midió sobre las funciones
reales de v1.2.0. **No se cambia ninguna fórmula estadística**: cambia **qué filas entran**
en ellas, y eso queda declarado por la metodología v2.

### El defecto que corrige

`drop_stuck_samples` descartaba filas consecutivas con `fps` y `frame_time` idénticos. En una
serie planchada —limitador de FPS, pausa, tramo lento— esa coincidencia **es el dato**.
Medido con el código de producción antes del cambio:

| Caso sintético | v1 (antes) | v2 (ahora) |
|---|---|---|
| Limitador 60 FPS constante, 600 filas | descarta 599 → 1 muestra → **rechazo por `MIN_SAMPLES`** | 0 descartadas, 500 analizadas |
| Caída sostenida 20 s a 20 FPS | descarta 597 → 3 muestras → **rechazo** | 0 descartadas, caída conservada |
| Patrón periódico 6×60,2 ms + 1×16,7 ms | descarta 429 → media **38,2458** (inflada +68,1 % sobre la real 22,7555) | 0 descartadas, media ≈ 22,76 |
| Mismo patrón invertido | **38,2458** (idéntico) | distinto del anterior (distribuciones distintas) |
| Duplicado con timestamp idéntico | descarta 600 → 1 → rechazo | conservado y **declarado** como incidencia |
| Sin `elapsed` | descartaba igual (599 de 600) | conserva las 600, sin deduplicar |

El fallo grave no era el sesgo, sino que **el descarte vaciaba la serie y `MIN_SAMPLES`
llegaba tarde**: una caída de 20 s se presentaba como «graba más tiempo», mandando al usuario
a repetir una prueba que habría fallado igual.

### Reglas aplicadas (v2)

- FPS y frametime iguales con **timestamps distintos** → se conservan.
- Filas **completamente idénticas** (mismo `elapsed`) → se conservan y **se registra la
  incidencia**. No hay evidencia de que sean doble registro; no se eliminan.
- Sin `elapsed` → se conserva todo y **no se deduplica**.
- Timestamps repetidos, desordenados, negativos o no finitos → **se detectan y registran**.
  No se ordenan, ni se interpolan, ni se corrigen, ni se inventan.
- Ninguna fila con rendimiento válido se excluye por su timestamp.

### Eje temporal y métricas que dependen del reloj

Un eje se declara fiable solo si la columna existe, **todas** las filas traen reloj, ninguno
es negativo y el orden es estrictamente creciente. Sin eje fiable:

| Métrica | Comportamiento |
|---|---|
| Duración | `duracion_medida = None`; **no se inventa**. `duration_seconds` queda `0.0` por contrato y ese cero significa «no consta» |
| Calentamiento | **no se aplica**; se declara el motivo en `calentamiento_no_aplicado` |
| `spikes_per_min` | `None` (sin divisor no hay tasa) |
| `pct_over_33ms`, `jitter_ms`, `worst_frame_ms` | se calculan (solo dependen de los valores) |
| Percentiles, medias, `noise_percent` | se calculan (no dependen del reloj) |
| Ventana de shader, serie temporal con eje X | no disponible |

`noise_percent` se calcula sobre bloques **contiguos** de la serie, así que no depende de
`elapsed`; su limitación es otra y ya consta: mide la variación **dentro** de una grabación,
no entre partidas, y no es un intervalo de confianza validado.

### Contabilidad de muestras

`ContabilidadDeMuestras` reparte las filas de datos sin doble conteo:

```
filas_originales = filas_con_rendimiento_invalido
                 + excluidas_por_calentamiento
                 + muestras_analizadas

filas_con_rendimiento_valido = excluidas_por_calentamiento + muestras_analizadas
```

`filas_originales` cuenta las líneas **entre la cabecera de datos y el final**, sin los
metadatos iniciales (`OS`, `CPU`, `GPU`…), sin la cabecera y sin líneas en blanco. Las
incidencias temporales se contabilizan **aparte**: no son exclusiones y una misma fila puede
acumular varias. El invariante se comprueba en pruebas además de con `debug_assert!`.

### Campo `excluidas_por_reloj_no_fiable`: eliminado

Se descartó por diseño: una fila con FPS y frametime válidos **no se excluye porque su
timestamp sea inválido**. Los puntos que no pueden representarse en un eje temporal se
describen con `eje_temporal_fiable = false` e `incidencias`, no como exclusiones de
rendimiento.

### Compatibilidad histórica

- `metodologia_calculo` es `Option<MetodologiaCalculo>` con `#[serde(default)]` y
  `skip_serializing_if`. Los benchmarks anteriores quedan en **`None` = «no consta»**: no se
  rellenan con `v1` ni se recalculan.
- `MetodologiaCalculo` **solo tiene `V2`**: no queda un segundo pipeline v1 activo.
- Los campos nuevos ausentes en datos históricos siguen desconocidos; nunca se convierten en
  cero al releer.
- Leer un archivo histórico **no cambia sus bytes ni su `mtime`** (hay prueba que lo mide).
- `EvaluacionPersistida` y `SavedComparison` **no se tocan**: son el bloque B.

### Contrato de duración: una sola regla

`duration_seconds` sigue siendo `f64` por compatibilidad con los JSON guardados, pero **no se
lee directamente en ningún sitio**. La interpretación vive en un único punto por lenguaje:

- Rust: `Benchmark::duracion()` → `DuracionDeLaGrabacion`.
- TypeScript: `duracionDe()` en `src/lib/duracion.ts`.

Los tres estados son explícitos:

| Estado | Cuándo | `duration_seconds` | Resultado |
|---|---|---|---|
| Histórica | Sin `metodologia_calculo` | Es el valor medido entonces | Se usa tal cual |
| v2 medida | `metodologia_calculo` y `duracion_medida` | 0 | Se usa `duracion_medida` |
| v2 desconocida | `metodologia_calculo` sin `duracion_medida` | 0 | **No consta**; **no** se cae a `duration_seconds` |

Consumidores corregidos: `atribuir_a_sesion` (ventana del CSV), el aviso de duración en
`comparar_benchmarks`, el aviso de duración en `interpretacion.ts`, la marca de grabación
corta y el texto de duración en `BenchmarksView.tsx`, y las dos duraciones de
`SavedComparisonDetail.tsx`. La interfaz escribe «duración no registrada» en vez de «0 s».

### 5.4.1.B — Evaluaciones persistidas

`SavedComparison` gana `evaluacion: Option<EvaluacionPersistida>`. **`None` no es un
veredicto neutro**: significa *no registrada* (comparación histórica), y es distinto de
`estado: datos_insuficientes`, que es una evaluación que sí existe.

**El bloque B no genera evaluaciones.** `save_comparison` solo recibe dos ids: no hay
parámetro por el que React pueda colar una evaluación, y no existe ningún motor
provisional. Las escribirá el motor Rust del bloque C, en la misma operación que crea la
comparación.

**La clasificación va en la lectura, no en un comando aparte.** `load_comparisons()`
devuelve cada comparación con su `estado_de_la_evaluacion` ya calculado:
`no_registrada` (no hay evaluación), `soportada` (se entiende), `no_soportada` (existe,
pero con códigos o metodología que esta versión no conoce) o `malformada` (existe, pero no
se puede leer: el resto de la comparación y el JSON original se conservan). Lo decide el
backend; la interfaz lo pinta y no lo deduce.

No existe un comando aparte para preguntarlo. Lo hubo durante la implementación, sin
consumidor real, y se eliminó: un `invoke` más para leer un dato que la lista ya trae no aportaba
nada, y su único efecto era callar un aviso de código muerto.

### Limitaciones aceptadas

- **Concurrencia entre procesos independientes**: `CERROJO_COMPARACIONES` es un `Mutex`
  estático y protege el ciclo completo lectura-modificación-escritura **dentro del
  proceso**. Dos instancias de Thoriapp a la vez no están cubiertas por él. La escritura
  atómica evita un archivo a medias, **no** una actualización perdida. Se revisará en la
  fase 9 (seguridad y hardening).
- **El bloque B no escribe evaluaciones**: ningún camino de producción las genera todavía;
  solo se leen y se conservan. Lo hará C, de forma atómica con la creación de la
  comparación.

### Cuatro versiones que no evolucionan juntas

| Versión | Dónde | Valor |
|---|---|---|
| Esquema de `saved_comparisons.json` | constante global | **2** |
| Esquema de `benchmarks.json` | constante global | 1 |
| Metodología de cálculo | por benchmark | `v2` o ausente |
| Metodología de interpretación | por evaluación | `v1` |
| Aplicación | `Cargo.toml` / `package.json` | 1.2.0 |

Subir el esquema de comparaciones a 2 no migra nada: los ficheros v1 se leen igual y **no
se reescriben al leerlos**. El cambio de versión se escribe solo cuando aparece contenido
que exige v2. Un fichero v2 **nunca baja a v1**, ni aunque se borren todas sus
evaluaciones: si bajara, una versión antigua volvería a abrirlo y descartaría en silencio
lo que no entiende.

### Escribir sin perder lo que esta versión no entiende

El riesgo era real: `save_saved_data` reescribía el archivo **entero** desde structs
tipados, así que cualquier campo de una versión futura desaparecía. Y no era teórico:
borrar una comparación con Thoriapp v1.2.0 habría eliminado la `evaluacion` de **todas las
demás**.

Cómo se resuelve, sin infraestructura genérica:

- La lectura guarda el `serde_json::Value` **original** de cada comparación y del nivel
  raíz.
- Al escribir, si el id ya estaba en disco se emite **ese `Value`**, no una
  reserialización del struct. Los registros nuevos, y solo ellos, se serializan.
- La conservación es **semántica, del JSON entero**: tipos, orden de claves que importa,
  campos desconocidos a cualquier profundidad — dentro de `evaluacion`, de los snapshots
  y de los arrays anidados —. No es conservación byte a byte del fichero: se reindenta con
  `to_string_pretty`, y comparar bytes como criterio sería equivocado. Lo que se fija con
  pruebas es que **leer y volver a escribir no pierde ni inventa ningún dato**.
- La guarda de `VersionFutura` deja de ser decorativa: al escribir v2, v1.2.0 rechaza el
  archivo en vez de destruirlo.

No hay fusión recursiva de campos ni mecanismo para añadir una evaluación a posteriori.
Ningún camino de producción modifica un registro existente: `save_comparison` solo añade,
`delete_comparison` y `delete_all_comparisons` solo quitan. Por eso el código de fusión
preventiva que llegó a escribirse se **eliminó**: era complejidad para un camino que no
existe. Cuando el bloque C cree la comparación con su evaluación, ambas se guardarán
juntas, de una vez.

Un id duplicado en disco se detecta y se reporta como archivo corrupto: no se adivina cuál
vale. Las escrituras siguen siendo atómicas y pasan por `CERROJO_COMPARACIONES`.

### Magnitudes: FPS y frametime no son intercambiables

Dos patrones periódicos opuestos —6 muestras de 60,2 ms + 1 de 16,7 ms, y su inverso— dan,
**tras el calentamiento de 10 s (500 muestras analizadas de 600)**:

| Patrón | Media de **FPS** | Media de **frametime** |
|---|---|---|
| A: 6×60,2 ms + 1×16,7 ms | **22,755486** | **54,023** ms |
| B: 6×16,7 ms + 1×60,2 ms | **53,736049** | **22,877** ms |

Medias de frametime por **ciclo completo** (7 muestras, sin calentamiento): 53,985714 ms
para A y 22,914286 ms para B. Las dos cifras son correctas y **no se comparan entre sí**:
una es media de FPS y otra de frametime. v1 daba 38,2458 para ambos patrones.

### Incidencias temporales: el parser ya no las colapsa

`RelojDeFila` distingue `ColumnaAusente`, `CeldaAusente`, `CeldaVacia`, `Malformado`,
`NoFinito` y `Valor(f64)`. Antes los cuatro primeros casos acababan en el mismo `None` y no
se podía decir al usuario qué le pasaba a su CSV. `filas_repetidas` cuenta relojes repetidos
**aunque el resto de la fila no coincida**.

La distinción **se persiste**, no solo se usa durante el parseo: `IncidenciasTemporales` lleva
`columna_elapsed_ausente`, `celda_reloj_ausente`, `celda_reloj_vacia` y `celda_reloj_ilegible`,
que suman exactamente `reloj_incompleto`. El invariante se comprueba en `preparar_muestras`.

Las series temporales sin eje fiable **no inventan segundos**: `elapsed_s` queda vacío y el
gráfico usa el índice de muestra.

### `spikes_per_min` sin reloj: era un cero inventado

`StutterStats::spikes_per_min` era `f64` y devolvía `0.0` cuando la duración no constaba, es
decir, «ningún pico» sin saberlo. Ahora es `Option<f64>`: `None` = no consta. El campo
público del `Benchmark` ya era `Option` y el frontend ya lo comprobaba, así que no hay cambio
de contrato.

### Qué métricas sobreviven sin eje temporal fiable

| Métrica | Sin eje | Por qué |
|---|---|---|
| `avg_fps`, percentiles, `frame_time_avg` | Sí | Solo dependen de los valores |
| `noise_percent` | Sí | Bloques contiguos **por índice**, no por tiempo: mide la variación dentro de la grabación, no un intervalo de confianza validado |
| `pct_over_33ms`, `jitter_ms`, `worst_frame_ms` | Sí | Solo dependen de los valores |
| `spikes_per_min` | No (`None`) | Sin duración no hay divisor |
| Duración | No (`None`) | No se estima a partir de una frecuencia de muestreo supuesta |
| Calentamiento | No | Se declara `MotivoSinCalentamiento::SinEjeTemporal` |

`MIN_SAMPLES` no cambia y se sigue evaluando sobre las muestras analizadas reales.

### Pendiente (bloques B y C)

Persistencia completa de `Evaluacion` en `SavedComparison` y marca de comparación histórica
(B, hecho: bloque 5.4.1.B); integración, persistencia atómica y conexión de la presentación
tipada (C; C.2 implementado, C.3 pendiente).

## Pruebas

- Rust: **1198** superadas en `--bins` (debug y release), **3 ignoradas**: una falla si GGG
  añade re-endpoint de consulta, y dos son del bloque 5.4.3.B.1 (el piloto de coste y el
  proceso hijo que se deja matar, ambos `#[ignore]` para no entrar en la suite ni en CI).
- TypeScript: **1253**, en 82 ficheros. (El recuento anterior, 1058 en 76, estaba
  desactualizado por bloques previos; se corrige aquí al reejecutar la suite. No hay
  cambios en `src/` en el bloque 5.4.3.B.1.)
- `tsc --noEmit` limpio.
- `cargo clippy --locked --bins -- -D warnings`: **sin avisos**. `save_benchmark` lleva un
  `#[allow(clippy::too_many_arguments)]` localizado porque su firma plana es el contrato IPC
  con el frontend (mismo criterio ya aplicado en `save_profile`).
- `cargo audit` sobre `src-tauri/Cargo.lock`: sin vulnerabilidades. Quedan tres avisos
  informativos de la base de RustSec, visibles y no bloqueantes (ver `CHANGELOG.md`).

## 6.5 — Rediseño de Pruebas del juego y comparaciones por juego

### Hoja de ruta

| Fase | Estado |
|---|---|
| **6.5.A** | **Cerrada.** |
| **6.5.B** | **Cerrada.** |
| **6.5.C** | **Cerrada.** |
| **6.5.D.1** | **Cerrada.** Pruebas del juego: comparaciones guardadas por juego. |
| **6.5.D.2** | **Cerrada.** Guardar comparaciones desde las pruebas del juego (2026-12-09). |
| **6.5.D.3** | **CERRADA.** Pruebas del juego: de modal a subvista integrada. Commit `19b4f8d`, push desde Linux anfitrión y CI remoto verde (véase §6.5.D.3). |
| **6.5.E.0** | **CERRADA.** Auditoría y corrección de escáneres (2026-12-13). Commit de consolidación `6a83ea7`, push desde Linux anfitrión y CI remoto verde (véase §6.5.E.0). F19.1 y F19.6 aplazadas. |
| 6.5.E | Juegos no instalados y datos conservados. **CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre `8df3123`, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8): 6.5.E.1 (biblioteca histórica) **CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario; matriz E1-01–E1-12 12/12 conforme; validación real integrada VR-E1 8/8; auditorías independientes favorables); **INC-06 CERRADA oficialmente el 2026-12-15** (commit de consolidación `20e86e5`, push del propietario y CI remoto verde); **INC-08 CERRADA oficialmente el 2026-12-16** (commit de consolidación `c19285c`, push del propietario y CI remoto verde; cierre documental `5dafdd1`); **INC-01 CERRADA oficialmente** (consolidación `2fbe44a`, CI remoto verde; cierre documental definitivo `6ce15ea`); **INC-02 CERRADA oficialmente** (consolidación `fd97dd8`, CI remoto verde; cierre documental `c721217`). **PUB-STEAM.2.C OFICIALMENTE CERRADA** (consolidación `0138bc3`, CI remoto verde; consolidación documental `ed1354b` con **CI documental verde confirmada por el propietario**); es el **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3**. **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (consolidación `95f9ff9`, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**): **intervención cerrada oficialmente antes de PUB-STEAM.3**. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **INC-09 CERRADA OFICIALMENTE el 2026-12-23** por ausencia de defecto acreditado en Thoriapp (commit `478ab5c`). **6.5.E.2 descartada por innecesariedad técnica, sin implementación**. |
| 6.5.F | Limpieza UX/UI. **En curso; F.1 cerrada; F.2 cerrada (`5bc2bf2`); F.3 cerrada (`543a854`); F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`).** |
| 6.5.G | Validación integral. **Acreditada en alcance; D y F cerradas oficialmente; B/C/E favorables con reservas; cierre global condicionado (véase cabecera).** |

### 6.5.D.1 — Comparaciones guardadas en las pruebas del juego (**CERRADA**)

Alcance entregado y aprobado: acceso turquesa **«Pruebas del juego»** en la cabecera de la
ficha, retirada de la tarjeta vacía de «Acciones rápidas», modal ampliado (`max-w-4xl`),
pestañas **Historial** (inicial) + **Comparaciones guardadas**, conservación del historial y
reutilización de los componentes existentes, con **un único listener de Escape** y orden de
niveles explícito.

**Autoridad de Rust.** La pertenencia de una comparación a un juego no la decide el frontend:
la resuelve el backend (`benchmarks::inventario_de_datos` / `presentacion_de_juego`) y la vista
la consume. El frontend no reinterpreta evaluaciones ni reclasifica participantes.

Símbolos nuevos relevantes: `cobertura.rs` (`EstadoDeFuente`, `ResultadoDeEscaneo<T>`,
`CoberturaDeBiblioteca`), `inventario_de_datos_conservados`, `resolver_presentacion_de_juego`,
`presentacion_de_juego`, `inventario_de_datos`; en frontend `useDetalleDeParticipante`,
`ListaDeComparaciones`, `operacionesDeGuardado`.

#### Correcciones de auditoría y su validación manual

| Referencia | Objeto | Resultado |
|---|---|---|
| **F18-r7** | Cobertura de biblioteca: un fallo de lectura no acredita ausencia de homónimos. | Validación manual **5/5**. |
| **F18-r8** | Escaneo único por fuente con contrato de cobertura (`cobertura.rs`), estados Ausente/Completa/Parcial/NoDisponible, adaptadores con firmas intactas. | Validación manual **7/7**. |
| **F18-r9** | Ambigüedades falsas por identidades ajenas. | Validación manual **5/5**. |
| **F22.1** | Falsas ambigüedades en `historica_de_este_juego`: las identidades de juegos ajenos no pueden decidir la ambigüedad del juego consultado. | **Corregido.** |
| **F22.2** | Supuesta elusión del corte por cobertura de una comparación solo nominal. | **Descartado como defecto productivo.** El camino nominal está cerrado por `if hay_referencia { continue; }`: con el juego abierto declarando identidad, una comparación exclusivamente nominal no entra por esa ruta. No se modificó esa rama. |
| **F23** | Defecto de presentación en la resolución de comparaciones. | **Corregido.** |
| **F24** | Salto de scroll al desplegar una sección en el detalle de una grabación. | **Corregido y validado** — validación manual **8/8**. |

**F24 — causa demostrada.** El efecto de apertura de `useDetalleDeParticipante` dependía de
`scroller` y `origenDelFoco`, que los consumidores pasan **inline**: cada render los recreaba,
el efecto se re-ejecutaba y repetía `desplazar(..., 0)`. El render de fondo no lo provocaba el
desplegable, sino el `setInterval` de 5 s de `App.tsx` (estado del observador), ya que
`PruebasJuego` es hijo directo de `App`. `DetalleGrabacion` no contribuía (`Bloque` usa estado
local). Corrección mínima: referencias estables (`scrollerRef`/`origenDelFocoRef`) y efecto
dependiente solo de `abierto`, ligado a la transición de apertura. `DashboardView` compartía el
patrón y quedó corregido por el mismo cambio, sin modificar su fichero. El Historial no estaba
afectado (estado propio, efecto ya dependiente de `[detalle]`).

#### Limitaciones vigentes

- **Detección simultánea incompleta** de Eslabong (Heronite) y Tattoo Tycoon (Heroic) en ambos
  órdenes. La causa **no está demostrada** y la incidencia sigue **aplazada**: no bloquea la
  fase siguiente, y no se declara resuelta ni se reabre sin una captura nueva del diagnóstico.
- La validación de **F24 se hizo con pruebas de renderizado de React (JSDOM) y validación
  manual del usuario**. JSDOM no calcula layout: las pruebas comprueban qué valor se escribe en
  `scrollTop`, no el resultado visual del WebView.
- Las pruebas de este bloque se ejecutaron en el contenedor: **no demuestran** detección real de
  juegos en el equipo del usuario.

### 6.5.D.2 — Guardar comparaciones desde las pruebas del juego (**CERRADA**, 2026-12-09)

**Fecha de cierre:** 2026-12-09. **Baseline anterior:** `f58fb71`. **Revisión final
auditada:** **D.2.2-r3**.

#### Recorrido de la subfase

| Bloque | Resultado |
|---|---|
| 6.5.D.2.1 | Diagnóstico (solo lectura, sin cambios). |
| 6.5.D.2.2 | Implementación y auditoría independiente. |
| D.2.2-r2 | Corrección de los hallazgos **F25–F29** de auditoría. |
| D.2.2-r3 | Corrección residual y cierre de cobertura. **Aprobada por el auditor externo.** |

#### Funcionalidades verificadas

- **Guardado de comparaciones individuales** desde «Pruebas del juego».
- **Permanencia en el resultado** después de guardar (sin salto automático de pestaña).
- **Protección contra guardados duplicados** (cerrojo síncrono y evidencia de escritura).
- **Actualización del contador** y de la **lista de comparaciones guardadas**.
- **Presentación de la evaluación persistida sin reinterpretación** (Rust es la autoridad).
- **Sincronización con Dashboard** mediante el evento existente, sin recarga manual.
- **Persistencia tras reiniciar la aplicación.**
- **Protección de navegación durante el guardado** (cerrar, Escape, clic exterior, medir,
  pestañas, selección y borrados).
- **Conservación del scroll** en el detalle de participantes (F24, sin regresiones).
- **Comparaciones de grupos sin opción de guardado.**

#### Evidencia de cierre

- **371 pruebas automatizadas correctas** en **9 suites focalizadas**.
- **TypeScript sin errores** (`npx tsc --noEmit`).
- **`git diff --check` limpio.**
- **Auditoría externa de código: aprobada.**
- **Validación manual del propietario: 8/8.**
- **F25–F29 aceptados.** **F24 sin regresiones.**
- **Suite integral: no ejecutada en este bloque.** La validación de referencia es el CI del
  commit de consolidación.

#### Alcance técnico

- Se reutiliza `useComparison` en **variante de confirmación externa**, igual que
  `BenchmarksView`: no hay un segundo camino de persistencia ni reglas de guardado duplicadas.
- La guarda se comprueba **en el estado del botón y dentro del manejador**; la acreditación se
  revalida en el manejador, no solo en la apariencia.
- `src/hooks/useComparison.ts` y `src/components/PruebasJuego.tsx` son los ficheros
  productivos tocados. **No se modificó Rust, ni los contratos IPC, ni los formatos JSON, ni
  las reglas de identidad, comparabilidad o evaluación.**

#### Limitación aceptada de F27

Si una **escritura confirmada** nunca llega a observarse en una lectura satisfactoria, el hook
**conserva la evidencia de guardado** para evitar duplicados.

Consecuencia: un **borrado legítimo anterior a esa observación** puede mantener
**temporalmente bloqueado** el guardado del mismo par **en esa instancia del hook**.

Esta limitación está **aceptada por el auditor**. **No es bloqueante** y **no autoriza
reabrir D.2**.

#### Qué **no** se hizo

- **No se ejecutó la suite integral** en este bloque.
- **No se tocó Rust, IPC ni formatos persistidos.**
- **No se inventaron identificadores ni inserciones optimistas**: la pertenencia la resuelve
  Rust y se cruza por **identificador**, nunca por nombre de juego.
- **No se inició 6.5.D.3.**

### 6.5.D.3 — Pruebas del juego: de modal a subvista integrada (**CERRADA**)

**Estado: cerrada oficialmente el 2026-12-10.** Implementación, auditoría externa y validación
aprobadas. **Commit de implementación: `19b4f8d`** en `main`, con push a `origin/main`
realizado correctamente **desde el Linux anfitrión**. **CI remoto de GitHub Actions: verde**,
según confirmación del propietario. Baseline de partida: `32713bb`.

**Procedencia del push y política de credenciales.** Hechos comprobados: el **push desde el
contenedor Docker solicitó autenticación** y no pudo completarse; el **push desde el Linux
anfitrión funcionó correctamente**. Política acordada en adelante: **el propietario realiza el
push desde el Linux anfitrión** y **no se introducen credenciales de Git en el entorno de
implementación**. El contenedor **prepara los cambios y los entrega**; no publica.

#### Qué cambia

«Pruebas del juego» **deja de ser una ventana modal** y pasa a ser una **subvista integrada en
el área principal**. Se conserva la **ficha del juego, el sidebar y la barra superior**, y con
ellos la **estructura visual y funcional existente**: la vista sustituye a la ficha sin
desmontarla y el marco general sigue en pie.

**No es una reconstrucción.** Se cambió la presentación, no la lógica.

#### Comportamiento

- **Navegación contextual** dentro de la subvista, con pestañas propias.
- **Escape** sigue cerrando, con el orden de niveles ya establecido.
- **Restauración de foco y de desplazamiento** al entrar y salir.
- **Protección centralizada de la navegación** durante operaciones pendientes: la guarda vive
  en un único punto de decisión y cubre los caminos que invalidarían una operación en curso.
  Se conserva lo aprobado en 6.5.D.2: **no se añaden diálogos de confirmación nuevos.**

#### Conservado sin reinterpretar

- **Historial y ranking** de grabaciones.
- **Comparaciones individuales (1+1)** y **por grupos (1+n)**.
- **Evaluaciones calculadas y persistidas por Rust**, sin recálculo en TypeScript.
- **Guardado individual** de comparaciones y sus protecciones.
- **Contadores** de la pestaña y sincronización con el **Dashboard** por el evento existente.
- **Detalle de participantes** con su restauración de scroll y foco (F24, sin regresiones).

#### Contratos

**No se modificaron los contratos IPC públicos ni los formatos persistidos.** `profiles.json`,
`benchmarks.json`, `saved_comparisons.json` y `sessions.json` mantienen su formato. La
pertenencia de datos a un juego la sigue resolviendo Rust y el frontend la cruza por
identificador.

#### Saneamiento CL-01 a CL-09

Nueve correcciones en el backend y en las pruebas, todas locales:

| Ref. | Contenido |
|---|---|
| **CL-01** | Retirado el campo agregado `fuentes` de `ConsultaDeBiblioteca` (sin consumidores); se conserva `JuegoConDatos::fuentes` y los bucles de escaneo. |
| **CL-02** | `EstadoDeFuente::es_fallo` pasa a `#[cfg(test)]`; `etiqueta` conserva excepción temporal. |
| **CL-03** | `ResultadoDeEscaneo::combinar` marcado para pruebas, **sin conectar a producción**. |
| **CL-04** | Visibilidad de auxiliares de lanzadores ajustada a sus consumidores reales (todos en pruebas). |
| **CL-05** | Ídem para el resto de auxiliares, con `#[cfg(test)]`. |
| **CL-06** | Eliminada `steam_roots()`, sin consumidores. |
| **CL-07** | `ids.iter().any(|c| *c == esperada)` → `ids.contains(&esperada)`, equivalente. |
| **CL-08** | `resolver_con_datos_cargados` pasa de 8 a 6 argumentos reutilizando `ContextoDeJuegoAbierto`. |
| **CL-09** | Excepción temporal documentada sobre `fuentes_consultadas`, pendiente de integración productiva en F19.1. |

**Estado de F19.5 tras D.3:** **parcialmente saneada**, **no cerrada** (véase §6.5.E.0).

#### Estabilización de F18-r5

F18-r5 acredita **una sola cosa**: que la **identidad estructurada del juego abierto llega a la
capa de API** al abrir la subvista, con el contrato
`{ appid: 730, nombre: 'Juego A', clave: 'steam:730' }` verificado en **todas** las peticiones
observadas. El montaje se acredita por el `tablist` exclusivo de la subvista
(`aria-label="Contenido de las pruebas del juego"`), no por el texto del botón de acceso.

**F18-r5 acredita la propagación de la identidad estructurada durante la apertura de la
subvista.** `PruebasJuego.test.tsx` aporta cobertura funcional de contadores, guardado y
actualización del inventario. **Estas pruebas no garantizan todos los órdenes asíncronos
posibles ni la ausencia absoluta de bucles.** La prueba declara este límite en su propio código.

#### Evidencia de validación

- **Validación visual: aprobada por el propietario.**
- **Validación manual B: 7/8.** **Validación manual C: 8/8.** **Total manual: 15/16, cero
  fallos.**
- **B3 (antecedente histórico):** pendiente de validación manual en esta fase; reserva superada posteriormente en 6.5.F.2 (VR-F2.4 8/8).
- **F18-r5: 10 ejecuciones consecutivas** satisfactorias.
- **`App.test.tsx`: 39/39.**
- **Vitest: 2130/2130**, **97 archivos**, cero fallos.
- **Rust: 1930 pruebas correctas, 33 ignoradas, cero fallos** en cada configuración: 2 hilos,
  4 hilos y paralelismo predeterminado.
- **TypeScript sin errores.** **Build correcto**, con `dist/` real.
- **Clippy estricto: código 0.**
- **`git diff --check` limpio.**
- **`cargo audit`: código 0**, con **siete avisos permitidos**.
- **Validación integral en Docker: aprobada.**
- **GitHub Actions: pendiente de ejecución** sobre el commit de cierre.

**Problema conocido de `npm ci`:** el caché global `/home/node/.npm/_cacache` provoca un fallo
de permisos/conflicto (`File exists`). Se resuelve con **caché alternativa bajo `/tmp`**
(`npm ci --include=dev --cache /tmp/…`). **No se cambian permisos globales ni se usa `sudo`.**

#### Alcance técnico

- **Once archivos de código y pruebas**: **cuatro de Rust** (`benchmarks.rs`, `cobertura.rs`,
  `launchers.rs`, `steam.rs`) y **siete de frontend** (`App.tsx`, `App.test.tsx`,
  `build.test.ts`, `ComparacionUnificadaIntegracion.test.tsx`, `PruebasJuego.test.tsx`,
  `PruebasJuego.tsx`, `lib/types.ts`).
- Más **dos documentos** (`STATUS.md` y `THORIAPP_HANDOFF.md`): **13 archivos modificados en
  total**, pendientes del commit del propietario.
- **Sin cambios en dependencias, lockfiles, workflow ni versiones.**

#### Qué **no** se hizo

- No se alteraron contratos IPC públicos ni formatos persistidos.
- No se tocó el observador de sesiones.
- No se cerró F19.5 ni se retiraron sus excepciones.
- **No se inició 6.5.E.0.**

#### Limitaciones de esta fase

- **B3 — Restauración del scroll de la ficha (antecedente histórico, superado en 6.5.F.2, VR-F2.4 8/8).** En esta fase no se pudo
  comprobar satisfactoriamente el escenario de desplazamiento de la ficha. **No existe un fallo
  de restauración demostrado.** **Limitación no bloqueante.** **No aprobada.**
- Toda la validación se ejecutó en el **contenedor**: **no demuestra detección real de juegos**
  en el equipo del propietario.
- **GitHub Actions no está verificado** para esta fase: no se declara verde.

### 6.5.E.0 — Auditoría de escáneres (**CERRADA el 2026-12-13; commit de consolidación `6a83ea7`**)

Sección creada al cerrar 6.5.D.1. **Diseño general aprobado.**

> **Antecedente histórico — superado.** Al abrirse esta sección, **solo F19.2 y F19.3 estaban
> consolidadas localmente** y **F19.1–F19.4 se declaraban de resolución obligatoria antes de
> implementar 6.5.E y antes de publicar la versión**. Aquella declaración **no describe el
> estado vigente**: **F19.1 fue aplazada después por decisión del propietario, con excepción
> aprobada**, y su defecto **sigue sin corregir**. Se conserva aquí como registro de lo que se
> decidió entonces, **no como condición aplicable hoy**.

**Estado vigente: CERRADA el 2026-12-13** (commit de consolidación `6a83ea7`, push del
propietario y CI remoto verde). F19.2, F19.3, F19.4, F19.5 y F19.7 **cerradas dentro del
alcance aprobado**; **validación integral local completada con resultados favorables**
(§Validación integral de E.0). **F19.1 y F19.6 aplazadas por el propietario y no corregidas**,
con sus defectos **sin corregir**. Véase la tabla siguiente.

#### Estado operativo de E.0

| Bloques | Estado |
|---|---|
| **F19.2** | **CERRADA en el alcance aprobado.** Consolidación `6e32479`. Validación integral local superada; CI remoto verde. |
| **F19.3** | **CERRADA en el alcance aprobado.** Consolidación `0c7752a`. Validación integral local superada; CI remoto verde. |
| **F19.4** (Heronite nativo) | **CERRADA en el alcance aprobado.** Consolidación `fdf7170`. **Validación real del propietario: 11/11**; CI remoto verde. |
| **F19.6** | **APLAZADA por decisión del propietario hasta después de publicar.** Diagnóstico demostrado; **defecto no corregido**. Deuda no bloqueante. |
| **F19.7** (Heronite: contador de desinstalados) | **CERRADA en el alcance aprobado.** Consolidación `389bf32`. **Validación real del propietario: 12/12**; CI remoto verde. |
| **F19.1** | **APLAZADA por decisión del propietario hasta después de la primera publicación.** Diagnóstico técnico realizado; **dos diseños evaluados y rechazados por el auditor**; **ninguna implementación**. **Defecto no corregido**; deuda **no bloqueante**. |
| **F19.5** (Clippy en pruebas) | **CERRADA en el alcance aprobado.** Consolidación `e733803`. Implementada, validada técnicamente y auditada externamente sin correcciones; **validación integral local superada**; CI remoto verde. |

**Cierre oficial:** auditoría documental aprobada; **commit de consolidación `6a83ea7`**
validado por el **CI remoto verde**; push realizado por el propietario desde el Linux
anfitrión. **No existe un commit de cierre exclusivamente documental**: este registro se
consolida en el commit siguiente, **todavía no creado y sin hash atribuido**.

**Orden de trabajo cumplido:** auditoría de la consolidación documental → commit del
propietario → push → CI remoto verde → **autorización definitiva de cierre**. **6.5.E es la
fase siguiente y no se ha iniciado.**

#### F19.2 — Amazon y Sideload: propagación de errores (**cerrada en el alcance aprobado; consolidación `6e32479`**)

- Commit **`6e32479`**.
- **Validación real: cinco comprobaciones correctas.** Epic disponible; **Amazon, GOG y
  Sideload no se comprobaron realmente** (no había instalación que ejercitar), así que su
  corrección **no está demostrada en el equipo**.

#### F19.3 — Steam: acceso frente a ausencia (**cerrada en el alcance aprobado; consolidación `0c7752a`**)

- Commit **`0c7752a`**. **Auditoría r2 aprobada por ChatGPT.**
- **50 pruebas correctas** con **2 hilos, 4 hilos y paralelismo predeterminado**. **Clippy
  correcto según los registros** de la entrega.
- **Validación real: seis comprobaciones correctas, ninguna fallida.** **Bibliotecas
  secundarias no aplicables** en el equipo del propietario: la ruta de biblioteca adicional
  no se ejercitó.

#### F19.4 — Heronite: estados de ausencia/instalación (**cerrada en el alcance aprobado; consolidación `fdf7170`**)

- **Implementada y aprobada técnicamente por auditoría externa.** **Consolidada en
  `fdf7170`.** **CERRADA el 2026-12-13** dentro del alcance aprobado de 6.5.E.0, con
  **CI remoto verde** sobre el commit de consolidación `6a83ea7`.
- **Validación real del propietario: 11/11, completada satisfactoriamente.** Ejecutada en su
  equipo sobre la instalación nativa de Heronite. **Resultado comunicado por el propietario**;
  PI **no la ejecutó** y **no ha inspeccionado sus evidencias originales**. Las once
  comprobaciones:

  1. Arranque sin errores nuevos.
  2. Heronite disponible.
  3. Detección correcta de juegos instalados.
  4. Exclusión de juegos desinstalados.
  5. Correspondencia con la biblioteca real de Heronite.
  6. Conservación de nombres e identidades.
  7. Reescaneo manual correcto.
  8. Ausencia de duplicados tras el reescaneo.
  9. Conservación de asociaciones de perfiles.
  10. Conservación de asociaciones de grabaciones.
  11. Ausencia de errores inesperados de Heronite en los registros.

  **Distinción de fuentes:** estas once comprobaciones son **validación real comunicada por el
  propietario**. No se confunden con las **17 pruebas focalizadas** ni con las **2018 pruebas
  completas** citadas más abajo, que son resultados **automatizados con fixtures en el
  contenedor**: acreditan lógica y contratos, **no detección real de juegos**.
- **Escáner exclusivamente nativo.** Solo `.local/share/heronite`. El **Flatpak de Heronite
  no se acredita** ni se presenta como soporte. **La validación real no amplía el soporte a
  Flatpak.**
- **Ausencia, inaccesibilidad y cobertura.** Se distingue **ausencia** (no hay instalación),
  **inaccesibilidad** (existe y no se puede mirar) y **cobertura completa o parcial** según
  cuántos catálogos se consultaron. Un directorio ilegible ya **no** se confunde con «no hay
  Heronite».
- **Validación estructural de catálogos.** Clave ausente, `null` o escalar son **fallo
  estructural**, no «catálogo vacío»; un objeto o array vacíos sí son válidos.
- **Entradas inválidas y exclusiones legítimas se separan.** Una entrada ilegible degrada la
  cobertura; una exclusión legítima (desinstalado) **no** degrada nada.
- **Identificadores no utilizables para `GamesConfig`** se rechazan (vacíos, solo espacios,
  `.`, `..`, con separador, absolutos, con `NUL`): se registra el fallo y se continúa, sin
  normalizar ni inventar. Los válidos se conservan con su precedencia.
- **Ambas API de escaneo centralizadas** en un único recorrido. Se corrigió el `Drop`
  duplicado de `HOME`: el **candado privado se sustituye por el mecanismo compartido** y la
  **restauración de `HOME` se hace antes de borrar el directorio temporal**.
- **17 pruebas focalizadas superadas**. **2018 pruebas superadas, 0 fallidas y 33
  ignoradas** con **2 hilos, 4 hilos y paralelismo predeterminado**. **Clippy**
  (`-D warnings`) y **`git diff --check`** satisfactorios.
- **`PermissionDenied` real acreditado** mediante fixtures aislados, como usuario sin
  privilegios: raíz sin permiso de recorrido y catálogo sin lectura, con `EACCES` verificado
  antes de afirmar nada.
- **Auditoría externa completada** sobre el código y los registros (ZIP
  `f194-r1-auditoria.zip`, SHA-256 `d4cc224a…892272`, integridad correcta, 16/16 hashes del
  manifiesto verificados).
- **Limitaciones pendientes:** comportamiento **preexistente** de la metadata auxiliar y de
  los archivos de exclusiones; **`hay_alguna_biblioteca` conserva su comportamiento
  anterior**; advertencias de compilación de pruebas (**F19.5**, saneadas en `e733803`).
  **Observación menor no bloqueante:** T11 restaura permisos antes de las aserciones, pero no
  garantiza la restauración si el escáner entra en pánico.
- La deuda **específica del candado duplicado de `HOME`** queda **resuelta** por esta
  intervención auditada. **No** se afirma que se hayan eliminado todas las posibles carreras
  de entorno del proyecto.

#### F19.7 — Heronite: contador de desinstalados (**cerrada en el alcance aprobado; consolidación `389bf32`**)

- **Implementada, auditada externamente sin correcciones y validada en el equipo.**
  **Consolidada en `389bf32`.** **CERRADA el 2026-12-13** dentro del alcance aprobado de
  6.5.E.0, con **CI remoto verde** sobre el commit de consolidación `6a83ea7`.
- **Eliminación completa del contador, de Rust a React, incluido el comando IPC**
  `heronite_uninstalled_count`: se retiraron el estático `HERONITE_DESINSTALADOS` y su
  accesor, las cuatro llamadas `fetch_add`, el reinicio `store(0)`, el comando IPC y su
  entrada en `generate_handler`, el método `api.ts`, el estado y el sufijo de aviso en
  `useLibrary`, y la prop de `LibraryView`.
- **Se conservan detección, clasificación, cobertura y filtros.** Las cuatro condiciones de
  exclusión y sus `return Ok(None)` permanecen **intactas**; tampoco se alteraron identidad,
  rutas, catálogos, orden de escaneo ni códigos de error. Los registros individuales de
  exclusión se mantienen.
- **Balance: 12 archivos, 35 inserciones y 102 eliminaciones**, exactamente los autorizados.
- **Vitest focalizado: 74 pruebas superadas** en los cuatro archivos afectados.
- **Rust focalizado: 55 pruebas Heronite y 120 de `launchers`.**
- **Rust completo: 2018 superadas, 0 fallos y 33 ignoradas** en cada una de las tres
  configuraciones (**2 hilos, 4 hilos y paralelismo predeterminado**).
- **TypeScript, build y clippy (`-D warnings`) satisfactorios**; `git diff --check` limpio.
- **Validación real del propietario: 12/12** — arranque y biblioteca 4/4, reescaneo manual 3/3,
  filtros y regresiones 5/5.
- **Auditoría externa aprobada sin correcciones requeridas.**
- **Limitación de trazabilidad:** los **registros originales completos de las pruebas
  automatizadas no se conservaron en disco**; los resultados proceden del informe de
  implementación. **Conservar los registros originales durante la futura validación integral.**
- El análisis estático identificó una **posible interferencia entre escaneos concurrentes**
  debido al uso de un **contador global compartido**. Aunque `store` y `fetch_add` eran
  **operaciones atómicas individualmente**, el conjunto de operaciones de reinicio, incremento
  y lectura **no estaba aislado por escaneo**. **No se reprodujo de forma estable la causa
  exacta** de la inconsistencia observada. La eliminación completa del contador **suprime el
  comportamiento problemático asociado a dicho contador**.

#### Defectos confirmados

- **F19.1 — Heroic y Lutris: instalaciones simultáneas.** **APLAZADA; defecto no
  corregido.** Los escáneres de Heroic y Lutris **seleccionan la primera instalación
  encontrada**, priorizando la **nativa sobre la Flatpak**. Cuando coexisten ambas versiones de
  un mismo lanzador, **la segunda puede quedar sin consultar**. Véase §F19.1.
- **F19.2 — Amazon y Sideload: propagación de errores.** No propagan **todos** los errores
  relevantes de cobertura; un fallo de lectura puede no llegar al estado de la fuente y
  confundirse con ausencia. **Corregido y consolidado en `6e32479`; validación integral local
  superada; cerrado dentro del alcance aprobado de 6.5.E.0 con CI remoto verde.**
- **F19.3 — Steam: acceso frente a ausencia.** Podía confundir determinados **errores de
  acceso** con ausencia de biblioteca y **no validaba suficientemente** la estructura de
  `libraryfolders.vdf`. **Corregido y consolidado en `0c7752a`; validación integral local
  superada; cerrado dentro del alcance aprobado de 6.5.E.0 con CI remoto verde.**
- **F19.4 — Heronite: estados.** No distingue correctamente todos los estados de **ausencia,
  lectura parcial y fallo total**. **Corregido y consolidado en `fdf7170`; validación real del
  propietario 11/11; validación integral local superada; cerrado dentro del alcance aprobado
  de 6.5.E.0 con CI remoto verde.**

#### Incidencias pendientes de diagnóstico

**No se presentan como defectos confirmados** hasta demostrar su causa:

- **F19.5** — Seis advertencias del compilador relativas a **siete elementos sin utilizar**.
  **Saneamiento completado y consolidado en `e733803`** (§F19.5.1): implementado, validado,
  auditado y con **validación integral local superada**; **cerrado dentro del alcance aprobado
  de 6.5.E.0 con CI remoto verde**.
- **F19.6** — Posibles **escaneos simultáneos o redundantes** entre consumidores. **Doble
  escaneo externo demostrado estáticamente dentro de `refresh_library`**; **no corregido**.
  **Observación del propietario en el equipo (evidencia empírica):** durante el arranque en
  modo desarrollo, **sin interacción manual**, se registraron **840 líneas de log** con
  **cinco escaneos completos de lanzadores externos**; el **tercero y el cuarto se
  solaparon**. Los cinco devolvieron **resultados consistentes**: **8 juegos de Lutris, 1 de
  Heroic y 12 de Heronite**. Se observó además una **elevada verbosidad** de los registros
  individuales. **No se ha acreditado el origen exacto de cada uno de los cinco escaneos**:
  **no se atribuyen todos a `refresh_library`**.
  **Aplazada por decisión del propietario hasta después de publicar**: beneficio de
  rendimiento **no cuantificado**, arquitectura del catálogo sensible, cobertura determinista
  **insuficientemente acreditada** en los diseños propuestos y prioridad de estabilidad y
  publicación. **Al retomarla: identificar los disparadores de los escaneos, medir el coste
  real y distinguir el comportamiento en desarrollo y en producción.** Deuda **no
  bloqueante**; **no dar el defecto por corregido**.
- **F19.7** — **Contador inconsistente** de juegos desinstalados de Heronite durante escaneos
  concurrentes. **Eliminado de Rust a React, incluido el comando IPC**, conservando
  detección, clasificación, cobertura y filtros. **Implementada, auditada sin correcciones y
  validada en el equipo (12/12).** El análisis estático identificó una **posible interferencia
  entre escaneos concurrentes** por el uso de un **contador global compartido**: `store` y
  `fetch_add` eran **atómicos individualmente**, pero el conjunto de reinicio, incremento y
  lectura **no estaba aislado por escaneo**. **No se reprodujo de forma estable la causa
  exacta.** La eliminación completa del contador **suprime el comportamiento problemático
  asociado a dicho contador**.

#### F19.1 — Heroic y Lutris: instalaciones simultáneas (**APLAZADA**)

**Decisión del propietario:** aplazada **hasta después de la primera publicación** de
Thoriapp. Registrada el **2026-12-11** sobre el HEAD `389bf32`.

**Situación.** Diagnóstico técnico **realizado**, evidencias de código **recopiladas** y **dos
propuestas de diseño evaluadas y rechazadas por el auditor**. **Ninguna implementación
realizada.** El **defecto de descubrimiento no está corregido**. Se acepta como **deuda no
bloqueante** para E.0.

**Defecto conocido.** Los escáneres de Heroic y Lutris **seleccionan la primera instalación
encontrada**, priorizando la **nativa sobre la Flatpak**. Cuando coexisten ambas versiones de
un mismo lanzador, **la segunda puede quedar sin consultar**.

> **No confundir esta limitación con el uso simultáneo de lanzadores diferentes**, que
> funciona con normalidad. Se mantiene **íntegramente** el soporte actual de instalaciones
> **nativas y Flatpak**: cada una por separado se detecta correctamente.

**Motivos del rechazo de los diseños** (corresponden a los **diseños rechazados**; **no**
son incidentes de pérdida de datos demostrados en producción):

*Primer diseño:*

- **Espacios de identidad propuestos incompatibles** con el contrato actual
  (`ESPACIOS_DE_IDENTIDAD`: Lutris es de **espacio único** y rechaza cualquier origen).
- **Riesgo de pérdida de asociaciones históricas.**
- **Consumidores de identidad insuficientemente contemplados.**

*Segundo diseño:*

- **Conservación de identificadores locales** que pueden **cambiar de propietario** al
  instalar o desinstalar una segunda versión.
- **Riesgo de atribución incorrecta** de perfiles y benchmarks.
- **Descubrimiento mediante `exists()`** que no garantiza distinguir **ausencia** de
  **inaccesibilidad**.
- **Deduplicación por nombre insuficiente.**
- **Protección de asociaciones históricas no resuelta transversalmente.**

**Decisiones de producto conservadas** para cuando se retome F19.1:

- Priorizar la **detección de juegos diferentes** en instalaciones simultáneas.
- **No** desarrollar un gestor avanzado de múltiples copias del mismo juego.
- **No** introducir una **identidad universal**.
- **No** fusionar juegos distintos por coincidencia de **nombre** o **identificador local**.
- **No** asociar automáticamente datos históricos **ambiguos**.
- Mantener **Rust como autoridad** de la identidad y las reglas de negocio.
- **Resolver el diseño de identidad antes de implementar.**

**Evidencias recopiladas:**

| Dato | Valor |
|---|---|
| Paquete | `thoriapp-f19.1-diagnostico.zip` |
| Tamaño | **891340 bytes** |
| SHA-256 | `b324df8fd0f7b41df384977861cd521b140a2de64274531a064a2b701764b52f` |
| HEAD de referencia | `389bf32` |
| Contenido | **24 archivos** fuente y documentación |

#### F19.5.1 — Saneamiento de Clippy en pruebas (**consolidada localmente en `e733803`**)

**Antecedente histórico (6.5.D.3).** Las advertencias que el CI no veía (`cargo clippy --bins`
no analiza el código de pruebas) se redujeron de **8 errores a 0** mediante las correcciones
**CL-01 a CL-09** (§6.5.D.3), verificado sobre el árbol de D.3 y contrastado con una compilación
limpia de `32713bb`. Aquel saneamiento **dejó tres excepciones temporales** `dead_code` en
`cobertura.rs`. **Ese era el estado antes de la intervención F19.5 que aquí se registra.**

**Qué hizo F19.5.** Saneamiento **mínimo**, sin ampliar el alcance:

| Cambio | Archivo | Contenido |
|---|---|---|
| Eliminación de un símbolo huérfano|`cobertura.rs`|`EstadoDeFuente::etiqueta` **y su atributo** `#[allow(dead_code)]`: **sin ningún consumidor** productivo, de prueba ni de frontend. |
| Eliminación de una auxiliar de pruebas|`launchers.rs`|`escribir_bajo`, **introducida en F19.2** al sustituir el `static CANDADO`; **sin consumidores**. |

**Alcance exacto:** **dos archivos Rust**, **20 eliminaciones**, **ninguna adición**. **No se
modificaron** pruebas, aserciones, lógica de negocio, persistencia, cobertura ni concurrencia.

**Resultados de validación:**

| Comprobación | Resultado |
|---|---|
| `cargo clippy --locked --bins -- -D warnings`|**EXIT 0** |
| `cargo test --locked --bins`|**EXIT 0** — **2018 aprobadas**, **0 fallidas**, **33 ignoradas** |
| `cargo clippy --locked --all-targets -- -D warnings`|**EXIT 101** — deuda restante, esperada |
| Diagnósticos reales en pruebas|**127 → 126** |
| Diagnósticos `dead_code` en pruebas|**21 → 20** |
| Comparación individual **conservando multiplicidad**|**un diagnóstico eliminado** (`escribir_bajo`), **ninguno nuevo** |

**Excepciones temporales de `cobertura.rs`: de 3 a 2.** Permanecen **exclusivamente** los dos
contratos de F19.1:

| Símbolo | Ubicación | Atributo | Retirada prevista |
|---|---|---|---|
| `ResultadoDeEscaneo::combinar`|`cobertura.rs:127`|`#[cfg_attr(not(test), allow(dead_code))]`|**F19.1**, con la integración productiva. **La excepción se mantiene mientras F19.1 esté aplazada.** |
| `ResultadoDeEscaneo::fuentes_consultadas`|`cobertura.rs:71`|`#[cfg_attr(not(test), allow(dead_code))]`|**F19.1**, con la integración productiva. **La excepción se mantiene mientras F19.1 esté aplazada.** |

Ambos **conservan sus atributos, contratos y pruebas**; sus pruebas se ejecutan y pasan.
**No se eliminan contratos necesarios** y **no se introducen usos artificiales**.

**Armonización de la condición de cierre.** La formulación anterior —«el cierre real exige
conectarla a producción»— **queda sustituida**: la **integración productiva de `combinar`
pertenece a F19.1**, aplazada hasta después de la primera publicación. **F19.5 no exige
resolver F19.1**: se cierra por **saneamiento**, no por conectar esos contratos a producción.
Por eso `combinar` y `fuentes_consultadas` **no son deuda de F19.5**, sino **excepciones
temporales justificadas** que **caducan cuando F19.1 se retome**.

**Deuda restante (fuera del alcance de F19.5).** Los **126 diagnósticos** que quedan en
`--all-targets` son **deuda preexistente de Clippy en el código de pruebas**. **No se corrigen
en F19.5**, **no modifican los requisitos de CI** (`AGENTS.md`: «no la amplíes») y **no
convierten `--all-targets` en un requisito obligatorio**.

**Evidencia de antigüedad: de estática a compilación histórica.** Durante la auditoría original
de F19.5, su antigüedad se apoyaba **solo en evidencia estática** (88 diagnósticos en archivos
de bytes intactos, 38 en archivos modificados pero fuera de las zonas tocadas): **no se realizó
entonces una compilación histórica**. Durante la **validación integral de E.0** (2026-12-13) sí
se compiló efectivamente el commit **`c3b099d`**, anterior a F19.5, en un worktree auxiliar, con
el mismo comando `cargo clippy --locked --all-targets -- -D warnings`:

| Referencia | Diagnósticos | `dead_code` | Exit |
|---|---:|---:|---:|
| `c3b099d` (anterior a F19.5) | 127 | 21 | 101 |
| `e733803` (HEAD tras F19.5) | 126 | 20 | 101 |

Comparación por **fichero y mensaje completo conservando multiplicidades** (sin que los
desplazamientos de línea cuenten como cambios): **un diagnóstico eliminado**
(`launchers.rs`: helper de pruebas `escribir_bajo`) y **cero nuevos**. El **exit 101** de
`--all-targets` corresponde a la **deuda restante**, no a una regresión.

**Distinción que se conserva:** el **hecho histórico de F19.5** sigue siendo que su auditoría
se apoyó en evidencia estática; la **compilación histórica** de `c3b099d` es una **evidencia
posterior de E.0** que la **confirma**, y no se atribuye retrospectivamente a F19.5. Esta
compilación amplió el procedimiento autorizado de validación (**INC-02**, §Incidencias de
procedimiento de E.0).

**Excepciones temporales conservadas.** `ResultadoDeEscaneo::combinar` y
`ResultadoDeEscaneo::fuentes_consultadas` (`cobertura.rs`) **mantienen su atributo**
`#[cfg_attr(not(test), allow(dead_code))]` y su contrato. Su **integración productiva
pertenece a F19.1**, aplazada hasta después de la primera publicación. **No se autorizan usos
artificiales ni la eliminación de esos contratos.**

**Evidencias de auditoría externa:**

| Paquete | Tamaño | SHA-256 | Manifiesto verificado |
|---|---|---|---|
| `thoriapp-f19.5-diagnostico.zip`|**967648 bytes**|`28d25c0812e22a5b23ad879ddef8ecd6c9669799a64eab055eb61cf84d883010`|**30/30** |
| `thoriapp-f19.5-implementacion.zip`|**330215 bytes**|`ac48c9ad67efe7d8d76411fd52630070a7975b083dc3267e8dd3c9f6d64b0f4c`|**21/21** |

**HEAD de referencia de ambos paquetes:** `c3b099d`. **Auditoría externa independiente
favorable, sin correcciones.** **Consolidada en `e733803`**, con **validación integral local
superada** y **CI remoto verde**. **CERRADA el 2026-12-13** dentro del alcance aprobado de
6.5.E.0.

#### Pruebas reales pendientes con plataformas externas a Steam

Pendientes de ejecutar en el equipo del usuario, con instalaciones reales: **Heroic** (Epic,
GOG, Amazon y Sideload), **Lutris** y **Heronite**.

**Alcance de Heronite en F19.4: instalación nativa.** El **Flatpak de Heronite no se presenta
como soporte acreditado ni como requisito** de esta intervención; si se amplía, será una
decisión de producto posterior con su propia validación. Las pruebas con fixtures del
contenedor **no sustituyen** esta validación. **La validación real del propietario (11/11)
corresponde a la instalación nativa** y no modifica este alcance.

#### Validación integral de E.0 — 2026-12-13 sobre HEAD `e733803`

Validación **local, en el contenedor**, ejecutada antes de esta consolidación documental.
**No equivale a CI remoto verde.** Resultados **favorables**; **ninguna consolidación se
declara cerrada** por ellos.

**Frontend** (desde la raíz del proyecto):

| Comprobación | Resultado |
|---|---|
| `npm ci --include=dev` con caché alternativa bajo `/tmp` | **exit 0** |
| `npx tsc --noEmit` | **exit 0**, sin errores de tipos |
| `npx vitest run` | **exit 0** — **97 archivos**, **2128 pruebas superadas**, **0 fallidas**, **0 omitidas** |
| `npm run build` | **exit 0**; **`dist/` generado** |
| `npm audit --omit=dev` | **exit 0**, cero vulnerabilidades notificadas |
| `npm audit` sin parámetros (ver precaución) | **exit 0**, cero vulnerabilidades notificadas |

**Rust** (desde `src-tauri/`), en **las tres configuraciones** —2 hilos, 4 hilos y
paralelismo predeterminado—:

| Configuración | Superadas | Fallidas | Ignoradas | Exit |
|---|---:|---:|---:|---:|
| `cargo test --locked --bins -- --test-threads=2` | 2018 | 0 | 33 | 0 |
| `cargo test --locked --bins -- --test-threads=4` | 2018 | 0 | 33 | 0 |
| `cargo test --locked --bins` (predeterminado) | 2018 | 0 | 33 | 0 |

El **conjunto de pruebas ignoradas es idéntico** en las tres ejecuciones, según los registros
de la intervención.

| Comprobación | Resultado |
|---|---|
| `cargo clippy --locked --bins -- -D warnings` | **exit 0**, sin diagnósticos |
| `cargo audit --file Cargo.lock` | **exit 0**, **siete avisos conocidos** (DEP-02, DEP-03, DEP-04) |
| `git diff --check` | **exit 0** |
| `cargo clippy --locked --all-targets -- -D warnings` (diagnóstico) | **exit 101**, deuda preexistente; **no es requisito de CI** |

**Entorno:** `node` v22.23.4 · `npm` 10.9.9 · `rustc`/`cargo` 1.100.0 · `clippy` 0.1.100 ·
`cargo-audit` 0.23.0 · `NODE_ENV=production` · `RUST_TEST_THREADS` no definida.

**Limitaciones de esta validación:**

- Es **local**: fue el paso previo al **CI remoto**. Aquel CI **ya se ejecutó** y quedó **verde**
  sobre el commit de consolidación `6a83ea7`; estos resultados locales **no lo sustituyen** como
  evidencia, pero **dejan de estar pendientes de él**.
- En el contenedor **no se acredita detección real de juegos**, Hardware, `/proc` del anfitrión
  ni Steam real.
- Los resultados de **validación real** de F19.4 y F19.7 fueron **comunicados por el
  propietario**; PI no los ejecutó ni inspeccionó sus evidencias originales.
- Las cifras de frontend son **2128 pruebas superadas**, frente a las **2130** registradas en
  §6.5.D.3. **La suite actual terminó sin fallos.** En fases posteriores se retiraron pruebas,
  entre ellas las relacionadas con el contador de Heronite en F19.7, pero **no se ha acreditado
  exhaustivamente el origen de la diferencia neta entre ambos recuentos**.

**Paquete de evidencias:** `thoriapp-e0-validacion-integral.zip`, **427081 bytes**, SHA-256
`c461423cb70ad1e9f02f3e85fff9e24688eca445d54dcc5dd73e3cafaebaa2c1`, HEAD `e733803`,
**63 archivos inventariados** y verificados contra su manifiesto. Integridad CRC del ZIP y
SHA-256 del ZIP y de los lockfiles comprobados externamente. **ZIP conservado por el
propietario en su equipo anfitrión**; los temporales de la intervención se eliminaron tras su
confirmación.

**Limitaciones del paquete de evidencias:**

- El manifiesto remite a capturas individuales `meta/*.meta` que **no están incluidas** en el
  ZIP.
- Los códigos de salida principales constan en el **informe**, pero **no todos disponen de una
  captura individual independiente**.
- `DEP01-INVESTIGACION.md` incluye una afirmación de **lockfile intacto durante toda la
  intervención** que **contradice** la modificación reconocida en el informe principal
  (**INC-01**).
- El **auditor no tiene acceso directo al repositorio vivo**.

#### Incidencias de procedimiento de E.0

Registradas durante la validación integral de E.0. **Ninguna acredita una regresión funcional
ni una pérdida de datos**; todas están **resueltas o cerradas** en el repositorio.

- **INC-01 — Modificación no autorizada de `package-lock.json`.** Durante el diagnóstico
  adicional de **DEP-01**, PI ejecutó `npm install --include=dev` y **modificó el lockfile**.
  El cambio consistió **exclusivamente** en trasladar el bloque `engines` después de
  `devDependencies`: los dos JSON completos contienen **369 entradas de paquetes** y son
  **semánticamente idénticos**; **no se modificaron versiones, dependencias, `resolved` ni
  `integrity`**. SHA-256 modificado
  `634079421753073bf5455f15ad5ce88bb5455af1012cc690577f8bf90b250a17`; SHA-256 original
  `ea244d834fe025afc32712af120429f674d773cf40a3f64e9d05f7121b550bba`. El **propietario
  restauró exclusivamente `package-lock.json`** mediante `git restore`, previa comprobación de
  HEAD, estado Git y hash, y confirmó después el **SHA-256 original, HEAD intacto y árbol
  limpio**. **Incidencia resuelta en el repositorio.** El auditor decidió **no repetir las
  suites completas** por una restauración **semánticamente neutra**.
- **INC-02 — Ampliación no autorizada del procedimiento.** PI **creó worktrees auxiliares** y
  ejecutó una **compilación histórica fuera del alcance autorizado**. La creación y eliminación
  de worktrees **modifica metadatos Git**, aunque **no cambia HEAD ni crea commits**. **No se
  presenta la actuación como cumplimiento íntegro de la restricción de Git de solo lectura.**
- **INC-03 — Eliminación prematura de temporales.** PI **eliminó los worktrees auxiliares antes
  de recibir autorización de limpieza**. La obtención de evidencia adicional **no justifica**
  el incumplimiento del procedimiento.

### 6.5.E.C — Evaluación y consolidación del cierre global (2026-12-24)

**Decisión del propietario:** autoriza el descarte justificado de 6.5.E.2, la reorganización del roadmap y la consolidación documental de 6.5.E, incluida MF-003. No autoriza iniciar 6.5.F.

**Base:** `8f158228fe310f50b703e73f22506ea84ac5f437`. Recopilación 6.5.E.2.A: `6.5.E.2.A-recopilacion-documental.zip`, 296733 bytes, SHA-256 `33fdbbf0e92d10e702e22b00dfb5cb0d8c83704a6edf65825e3e33e85c3e2646`; 14/14 huellas internas correctas. Estado Git limpio y sincronizado según manifiesto de recopilación; no comprobado directamente por ChatGPT contra el repositorio vivo.

El fragmento de `f58fb71e4a13503f4c236d2e1255ca084ba25122` define 6.5.E como «Juegos no instalados y datos conservados», 6.5.F como «Limpieza UX/UI» y 6.5.G como «Validación integral». Las fuentes vigentes y los fragmentos históricos aportados no identifican objetivos funcionales, alcance técnico ni criterios de aceptación propios de 6.5.E.2. La búsqueda `git log -S` no garantiza detectar cambios de contexto sin variación del número de apariciones; no se acredita la inexistencia absoluta de definiciones en todo el historial ni fuera de Git.

**Matriz de evaluación documental 6.5.E.2.A (8/8 conforme, con límites declarados):**

| Criterio | Evidencia |
|---|---|
| E2-A01 | Estado Git acreditado por manifiesto |
| E2-A02 | Objetivo original identificado en la planificación histórica |
| E2-A03 | Objetivo contrastado con E.0, E.1 y cierres asociados |
| E2-A04 | Necesidades residuales clasificadas |
| E2-A05 | Aplazamientos y decisiones de producto conservados |
| E2-A06 | No se justifica duplicar desarrollo ni validaciones |
| E2-A07 | Dictamen técnico favorable al descarte de E.2 |
| E2-A08 | Propuesta presentada y autorizada por el propietario |

**Fundamento:** E.0 y E.1 oficialmente cerradas; matriz E1-01–E1-12 12/12, VR-E1 8/8 y PUB-STEAM.3 32/32. Se conservan las evidencias previas de 2263 pruebas Rust y 2421 frontend superadas (4684 en total; 36 Rust ignoradas, cero fallidas). No son nuevas ejecuciones. La biblioteca histórica, conservación y acceso a datos, identidad, reescaneo, transiciones de instalación, portadas, navegación, protección de cambios pendientes y continuidad de sesiones satisfacen el objetivo de E en el alcance vigente de Steam.

**Resultado:** 6.5.E.2 descartada por innecesariedad técnica, sin implementación; no se presenta como fase implementada o validada funcionalmente. **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**; auditoría independiente de 6.5.E.C aprobada; matriz E2-A01–E2-A08: 8/8). No se renumeran F ni G.

**Obligaciones conservadas:** INC-03 abierta con todo su alcance residual aplazado hasta reincorporar lanzadores externos; F19.1 y F19.6 aplazadas y no corregidas; DEP-01 a DEP-04 pendientes antes de distribución pública; UX-01 a UX-07 pendientes de 6.5.F; validación empírica estadística pendiente según fase 10; restantes limitaciones y deudas sin cambios. MF-001, MF-002 y MF-003 son propuestas no comprometidas. No se certifica preparación pública.

Intervención exclusivamente documental: no se modifican código, pruebas, dependencias, persistencia, versiones ni CI; no se ejecutan nuevas suites ni validaciones reales. La siguiente actuación es completar la formalización oficial y después evaluar 6.5.F previa autorización expresa del propietario.

### 6.5.E.1 — Biblioteca histórica (**CERRADA OFICIALMENTE el 2026-12-23**)

Biblioteca histórica: juegos con **pruebas conservadas** que la biblioteca instalada no detecta.
**Implementada**, con auditorías externas y correcciones **r1** y **r2** (6.5.E.1.r1 / A04 y
6.5.E.1.r2). Es la primera parte de 6.5.E; el resto es INC-06.

**Estado vigente: CERRADA OFICIALMENTE el 2026-12-23.** Evaluación de cierre de 2026-12-23:
**validación técnica y funcional conforme en el alcance evaluado; ChatGPT aprueba técnicamente
la formalización del cierre**; auditoría documental R1 aprobada por ChatGPT. **Cierre oficial
acreditado mediante el commit de consolidación documental `478ab5c`**
(`docs: consolidar cierre técnico de 6.5.E.1 e INC-09`), publicado en `main`, sincronizado con
`origin/main`, con **CI verde confirmada por el propietario** (workflow **Verificación #58**,
duración **2 min 56 s**, comprobada visualmente por ChatGPT mediante captura de GitHub Actions).
Estado histórico superado: la evaluación de cierre previa dejó 6.5.E.1 con «validación
completada y cierre técnico aprobado, pendiente de publicación documental y CI verde»; ese
estado quedó superado por este cierre oficial.

**Evidencias de aceptación (matriz E1-01–E1-12 definida durante la evaluación de cierre; no es
recuperación de criterios originales numerados):**

| Ref. | Criterio | Resultado |
|---|---|---|
| E1-01 | Selección correcta de juegos históricos | Conforme |
| E1-02 | Exclusión de juegos instalados | Conforme |
| E1-03 | Transición desinstalación/reinstalación | Conforme |
| E1-04 | Portadas y nombres históricos | Conforme |
| E1-05 | Acceso a grabaciones históricas | Conforme |
| E1-06 | Navegación entre bibliotecas | Conforme |
| E1-07 | Reescaneo y actualización | Conforme |
| E1-08 | Identidad y atribución de grabaciones | Conforme |
| E1-09 | Guardado y protección de cambios pendientes | Conforme |
| E1-10 | Conservación de datos históricos | Conforme |
| E1-11 | Lectura histórica e integridad | Auditoría técnica conforme |
| E1-12 | Validación real integrada | **8/8** conforme |

**Validación real integrada VR-E1** (2026-12-23, CachyOS, base `36e3807`, ejecutada por el
propietario; comunicada directamente por el propietario a ChatGPT; no se inventan capturas,
registros ni archivos): VR-E1.01 Biblioteca instalada OK; .02 Biblioteca histórica OK; .03
Consulta de grabación OK; .04 Abrir un juego instalado OK; .05 Crear cambios pendientes OK; .06
Cancelar la navegación OK; .07 Confirmar el descarte OK; .08 Comprobación final OK. **Resultado
8/8.**

**Validación automatizada previa** (base `36e3807`; **no reejecutada ahora**): Rust **2263**
superadas / 0 fallidas / 36 ignoradas (2 hilos, 4 hilos y paralelismo predeterminado); frontend
**2421** superadas; total **4684** superadas; CI verde confirmada por el propietario.

**Auditorías independientes:** paquete `/tmp/6.5.E.1-evaluacion-residual.zip` (361211 bytes,
SHA-256 `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`): auditoría de ChatGPT
favorable con observaciones. Paquete `/tmp/6.5.E.1-cobertura-residual.zip` (510690 bytes, SHA-256
`dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`): auditoría técnica aprobada
con observaciones no bloqueantes. Precisiones conservadas: lectura mediante identificadores
exactos; ausencia de recorte mediante `trim_history`; conservación de grabaciones históricas por
encima del límite habitual; propagación de errores; tratamiento conservador de duplicados e
identificadores ausentes; protección frente a respuestas asíncronas obsoletas; Rust conserva la
autoridad sobre identidad y pertenencia. El contrato de lectura histórica consiste en **no
modificar las grabaciones persistidas**; el lector común puede generar copias defensivas de
archivos corruptos mediante `copiar_danado`, por lo que **no se afirma ausencia absoluta de
efectos sobre el sistema de archivos ante corrupción**. La prueba existente de petición vacía
**no acredita específicamente** una petición vacía con archivo corrupto (la implementación
comprueba el estado del archivo incluso en esa situación). La cobertura de errores de permisos
existe en el lector común mediante `s51_archivo_sin_permisos_es_error_no_lista_vacia`. Las
observaciones no bloqueantes **no requieren nuevas pruebas ni cambios de producción**.

**Alcance y siguientes pasos:** **INC-03 permanece abierta con todo su alcance residual
aplazado** (no bloquea el avance dentro del alcance público exclusivo de Steam; véase §INC-03).
**6.5.E.2 descartada por innecesariedad técnica, sin implementación**. Véase §6.5.E.C.

- **Selección e identidad bajo autoridad de Rust**: `benchmarks.rs::juegos_historicos_de` (pura)
  decide qué juegos entran (`pruebas >= 1`, `instalacion == NoEncontrado`,
  `asignacion_segura`; `SinEvidencia` nunca entra) y devuelve `idsDePruebas` ya calculados; el
  frontend **no** compara identidades. El IPC `juegos_historicos` viaja con la cobertura del
  escaneo (`CoberturaIpc`).
- **Lectura histórica por ids exactos**: `load_benchmarks_historicos` devuelve exactamente los
  ids pedidos, **sin recortar** (`trim_history` no aplica) y **sin escribir**; propaga el error
  de lectura (un archivo corrupto falla, no se convierte en historial vacío).
- **Vista histórica separada** de las acciones de juegos instalados: `LibraryView.tsx` →
  `GameCardHistorica.tsx` y `PruebasHistoricas.tsx`; `App.tsx` proyecta por id
  (`proyectarPruebas`) para abrir `DetalleGrabacion` sin volver a pedir la grabación.
- Detalle de símbolos y decisiones: `docs/ARCHITECTURE.md` §3 y `docs/CODE_MAP.md`
  («Biblioteca, lanzadores externos y carátulas»).
- **Estado**: implementada, auditada (r1, r2); **CERRADA OFICIALMENTE el 2026-12-23**
  (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI
  verde confirmada por el propietario; workflow Verificación #58). Véase INC-06 para la otra
  mitad de 6.5.E; **INC-06 permanece cerrada**.

### INC-04 — Exclusión de juegos instalados de la biblioteca histórica (**CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en la implementación vigente**)

**Contenido de la incidencia.** Juegos clasificados como instalados que aparecían en la
biblioteca histórica, es decir, la exclusión de juegos instalados de la biblioteca histórica
no se comportaba como se esperaba.

**Estado vigente: CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original
en la implementación vigente.** ChatGPT aprobó técnicamente el cierre y el propietario lo
formalizó con la publicación del commit de evaluación **`5b8565e`**
(`docs: consolidar evaluación de INC-04 por no reproducción`), con **CI remota verde
confirmada por el propietario**. Fundamentos: auditoría estática independiente de ChatGPT
(INC-04.A.2); **INC-04.A.3 6/6** comprobaciones reales; **INC-04.A.4 8/8** comprobaciones
reales con Deskrawl; **total 14/14** comprobaciones favorables; **sin modificación del código
de producción**; **sin causa raíz original demostrada**; **sin atribuir la desaparición del
defecto a ningún commit concreto**; auditoría documental **INC-04.E.2 aprobada**; commit de
evaluación **`5b8565e`** publicado y con **CI verde confirmada por el propietario**. **No se
inventa** el hash de la futura formalización documental. **No se ha desarrollado ni aplicado
un parche.**

| Bloque | Contenido | Estado |
|---|---|---|
| **INC-04.A.1** | Recopilación de código fuente y evidencias: paquete `/tmp/INC-04.A.1-recopilacion.zip` (SHA-256 `e7cca9f00c28f2f79dcc1c9743b0b9bb9e4e8cf3a9ef69966b86be2f66790c13`), **281 archivos** del repositorio recopilados y **288 hashes internos** verificados. | Realizada. |
| **INC-04.A.2** | Auditoría estática independiente de ChatGPT: el selector `juegos_historicos_de` excluye los juegos clasificados como instalados; la selección histórica y la identidad corresponden a Rust; el frontend presenta la selección recibida; **no se ha acreditado un defecto** en el coordinador de biblioteca ni en la navegación; la semántica vigente de cobertura parcial permite clasificar como no encontrados juegos cuya ausencia física no está acreditada; **esa limitación no se ha demostrado como causa** del defecto original de INC-04. | Realizada (ChatGPT). |
| **INC-04.A.3** | Validación real habitual del propietario: **6/6** comprobaciones favorables (arranque y biblioteca instalada; juegos instalados con grabaciones; acceso a biblioteca histórica; exclusión correcta de juegos instalados; comprobación de avisos de cobertura; reescaneo y nueva consulta histórica). | Superada (propietario). |
| **INC-04.A.4** | Validación real de transición del propietario con **Deskrawl** (AppID **4623570**): **8/8** comprobaciones favorables (estado inicial instalado y exclusión del histórico; desinstalación mediante Steam; reescaneo; aparición en la biblioteca histórica; conservación y acceso a la grabación; reinstalación mediante Steam; reescaneo; regreso a instalados, exclusión del histórico y conservación de la grabación). ChatGPT inspeccionó **tres capturas del propietario** (biblioteca histórica; historial de Deskrawl; detalle de la grabación en solo lectura). Grabación conservada: fecha **23/12/2026, 14:08:21**, media **40,9 FPS**, AppID **4623570**. | Superada (propietario). |

**Balance:** **14/14** comprobaciones reales superadas según confirmación del propietario
(6/6 + 8/8). **INC-04 CERRADA OFICIALMENTE el 2026-12-23 por no reproducción** del defecto
original en la implementación vigente. **No se atribuye** la desaparición del defecto a ningún
commit ni corrección concreta. **No se ha desarrollado ni aplicado parche.** **No se han
ejecutado nuevas suites de pruebas de producción** durante esta intervención. **Sin
modificación del código de producción** y **sin causa raíz original demostrada**.

**Observaciones registradas para evaluar en INC-05 (sin afirmar causa común):** ausencia de
portada histórica y nombre `deskrawl` en minúsculas en la captura inspeccionada; la
pertenencia «no consta» observada en el detalle histórico **no demuestra por sí sola un
defecto de atribución**.

**Limitaciones que se conservan (no son defectos corregidos ni certificaciones inexistentes):**
la cobertura parcial **no acredita** ausencia física ni desinstalación; «juegos no detectados»
**no equivale necesariamente** a juegos desinstalados; no se certifica el comportamiento ante
todos los fallos de escaneo; se conserva la **semántica vigente sin modificaciones**; no se
demuestra una **causa raíz** del defecto original de INC-04. **La pertenencia «no consta» no
demuestra por sí sola un defecto de atribución.** **No se reabre INC-07 ni
PUB-STEAM. No se certifica la preparación pública.**

**Evidencias.** La recopilación INC-04.A.1 está en `/tmp/INC-04.A.1-recopilacion.zip`. Las
capturas de la validación real de INC-04.A.4 fueron inspeccionadas por ChatGPT y **no se
disponen de ellas en este contenedor**; no se inventan archivos de evidencias.

### INC-05 — Portadas históricas y nombre visible (**CERRADA OFICIALMENTE el 2026-12-23; commit de consolidación `c1f11a7`**)

**Cierre oficial (2026-12-23):** ChatGPT aprobó técnicamente el cierre; el propietario
publicó el commit de producción **`c1f11a7`** (`fix: corregir portadas de Steam y nombres de
la biblioteca histórica`), **CI remota verde confirmada por el propietario**, con `main`
sincronizada con `origin/main`. Cierre documental **`36e3807`** (`docs: cerrar oficialmente
INC-05 y consolidar traspaso`), publicado y con **CI verde confirmada por el propietario**. No
queda ninguna formalización documental pendiente de INC-05.

**Contexto acreditado:** la ruta tradicional del CDN de Steam
`/steam/apps/{appid}/library_600x900.jpg` devolvía **HTTP 404** para Deskrawl (AppID 4623570)
en los tres dominios comprobados. Steam conservaba su portada en **librarycache**, bajo
subdirectorios **hash** (`appcache/librarycache/<appid>/<hash>/`). Thoriapp no consultaba
adecuadamente dicha caché para Steam, y la biblioteca histórica dependía únicamente de la
portada remota. Además la tarjeta de la biblioteca histórica mostraba `deskrawl` en
minúsculas porque el nombre normalizado para identidad (`norm_game_name`) se reutilizaba
como etiqueta visible —lógica de agrupación, no de presentación—.

**Corrección implementada (sin alterar la semántica de identidad ni de agrupación):**

- `src-tauri/src/covers.rs`: se corrigió la resolución local de portadas de Steam.
  `steam_dirs()`, `STEAM_COVER_FILES` (`library_capsule_2x.jpg`, `library_capsule.jpg`,
  `library_600x900.jpg`), `steam_cover(appid)` y `steam_cover_in(cache, appid)` buscan en las
  tres raíces de Steam (`~/.local/share/Steam`, `~/.steam/steam`,
  `~/.var/app/com.valvesoftware.Steam/.local/share/Steam`) bajo `appcache/librarycache`,
  en el esquema hash `<appid>/<hash>/`, el esquema directo y el plano bajo `<appid>/`.
  `local_cover_with_runner` resuelve `"steam"` por esta vía; el fallback genérico con
  `appid` prueba Steam antes que el fallback de Lutris; **se conservaron los fallbacks
  preexistentes**. `diagnose` informa de la sección `-- Steam --`.
- `src-tauri/src/benchmarks.rs`: nueva `display_game_name(&str)` (conserva mayúsculas,
  recorta espacios y quita los sufijos `.exe`/`.x86`/`.x86_64`/`.bin`, sin pasar a
  minúsculas). La etiqueta visible de `JuegoConDatos` (historial, comparaciones y perfiles)
  se llena con ella, separando el **nombre normalizado (interno, no serializado)** de la
  **presentación visible**; `norm_game_name` sigue siendo la clave de agrupación/comparación
  y las comparaciones internas pasan a `norm_game_name(&j.etiqueta)`. Se preservan las
  reglas de identidad y no se inventan títulos cuando todas las fuentes conservadas están en
  minúsculas.
- `src/hooks/useLocalCover.ts`: nuevo `CoverRef` (descriptor mínimo) como tipo de entrada,
  compatible con `Game`; `GameCard` conserva su comportamiento.
- `src/components/GameCardHistorica.tsx`: reutiliza `useLocalCover` con
  `{ launcher: 'steam', appid, name }` cuando hay AppID acreditado; orden portada local de
  Steam → `coverUrl(appid)` → marcador, sin inventar un `Game`. Las dos tarjetas caen al CDN
  si falla la imagen local, conservando los fallbacks preexistentes.
- **Regresiones corregidas** (rectificación INC-05.C.2): decodificación, invalidación de
  caché y respuestas IPC obsoletas tras invalidación. Se rechazan enlaces en candidatos y la
  lectura es limitada.
- **Sin dependencias nuevas, sin migraciones y sin modificaciones retrospectivas de datos.**

**Validación automatizada acreditada (INC-05.C.2, entorno de contenedor):** Rust
`cargo test --locked --bins` → **2263 superadas, 0 fallidas, 36 ignoradas**, con resultados
coincidentes a **2 hilos, 4 hilos y paralelismo predeterminado**; regresiones específicas
INC-05 **3/3**; portadas **34/34**; Vitest focalizado **47/47**; Vitest completo **2421**
superadas en **100 archivos**; `tsc --noEmit`, Clippy estricto (`-D warnings`) y build
correctos; `npm audit --omit=dev` → **0 vulnerabilidades**; `cargo audit --file Cargo.lock`
→ RC=0 con **7 avisos permitidos preexistentes** (no introducidos por esta corrección; no se
declaran resueltos); `git diff --check` RC=0. Paquete de evidencias auditado:
`INC-05.C.2-validacion.zip` SHA-256
`3c2ef4550b76fbb82a23edd0847187eb54470f8a31228343e6c05c72031d39a2`; rectificación
`INC-05.C.2-rectificacion.zip` SHA-256
`fcf07a758df3e874fee0eb06dd898dfc75f424f8ca499374dc08ee40856e36e8`. **Auditoría
independiente INC-05.C.3 aprobada por ChatGPT.**

**Validación real acreditada por el propietario el 23/12/2026 (INC-05.D; entorno CachyOS):**
Deskrawl, AppID 4623570 — **8/8** comprobaciones favorables: D.1.1 portada correcta en «Mi
biblioteca»; D.1.2 otro juego de Steam conserva su portada habitual; D.1.3 «Re-escanear»
mantiene las portadas; D.2.1 Deskrawl desinstalado desaparece de «Mi biblioteca»; D.2.2
aparece en la biblioteca histórica con portada en escala de grises; D.2.3 nombre visible con
capitalización original disponible; D.2.4 «Ver pruebas» abre la grabación histórica
existente; D.3.1 tras reinstalar y re-escanear vuelve a «Mi biblioteca» con portada y
desaparece del histórico.

**Estado:** **CERRADA OFICIALMENTE el 2026-12-23.** El cierre se sustenta en la auditoría
independiente **INC-05.C.3 aprobada**, en la validación automatizada acreditada (Rust 2263
superadas / 0 fallidas / 36 ignoradas a 2, 4 y paralelismo predeterminado; regresiones INC-05
3/3; portadas 34/34; Vitest focalizado 47/47; Vitest completo 2421 en 100 archivos;
`tsc --noEmit`, Clippy estricto y build correctos; `npm audit --omit=dev` 0 vulnerabilidades;
`cargo audit` RC=0 con 7 avisos permitidos preexistentes; `git diff --check` RC=0) y en la
validación real **INC-05.D 8/8** del propietario el 2026-12-23 (CachyOS, Deskrawl, AppID
4623570), con el **commit de producción `c1f11a7` publicado y CI verde confirmada por el
propietario**; **cierre documental `36e3807`**, publicado y con CI verde confirmada por el
propietario. No queda ninguna formalización documental pendiente de INC-05.

**Limitaciones conservadas:** la disponibilidad de portada depende de que exista un recurso
local o remoto válido; si no existe ninguno, se mantiene el marcador visual; no se inventan
nombres comerciales ni capitalización sin evidencia; las validaciones reales no acreditan
todas las posibles instalaciones y configuraciones de Steam; las comprobaciones de ruta
canónica no constituyen una defensa absoluta frente a modificaciones concurrentes maliciosas
del sistema de archivos; los 7 avisos permitidos de Cargo siguen siendo preexistentes y no se
declaran resueltos; no se certifica todavía la preparación pública de Thoriapp.

### INC-06 — Reescaneo integral de la biblioteca (**CERRADA oficialmente el 2026-12-15; commit de consolidación `20e86e5`**)

**Diagnóstico original (INC-06.C, solo lectura):** el reescaneo manual («Re-escanear»)
actualizaba únicamente las fuentes externas: lo hecho desde Steam (p. ej. desinstalar o
reinstalar) no se reflejaba sin reiniciar. Además, Heronite 2.2.0 mostraba **0 juegos** porque
sus catálogos vacíos `{}` se rechazaban como estructura desconocida y la cobertura quedaba
parcial. La interfaz conservaba la última lista aceptada ante `parcial`/`no_disponible` (no la
sustituía por vacía).

| Bloque | Contenido | Estado |
|---|---|---|
| **A** | Fiabilidad de la cobertura y tratamiento de errores (`cobertura.rs`; pruebas `pruebas_cobertura_inc06a`). | Implementado. |
| **B.1** | IPC integral `reescaneo_de_biblioteca`: las **cuatro** fuentes por separado (`steam`, `lutris`, `heroic`, `heronite`), cada una `ResultadoDeFuenteIpc<T>` con `juegos`, `cobertura` (`CoberturaDeFuenteIpc`: `ausente`, `completa`, `parcial`, `no_disponible`) y `motivo`; sin campo combinado; lectores productivos con el `home` recibido. Pruebas R1–R17 (`pruebas_reescaneo_biblioteca_inc06b1`). | Implementado. |
| **B.2** (B.2.1, B.2.2 + r1/r2) | Integración frontend: `api.reescaneoDeBiblioteca`; `App` coordina (admisión antes de efectos, una operación de biblioteca en vuelo, generaciones, intención pendiente) y `useLibrary` aplica con **publicación atómica** (un único `PublicacionDeBiblioteca { estado, derivado, resumen }` en estado y ref; una sola derivación); ante fallo de IPC, de preparación o de procesamiento se **conserva la última lista aceptada** y su derivación, con aviso persistente neutro y sin re-ejecutar la derivación fallida; advertencias de cobertura; `AVISO_FALLO_IPC`, `AVISO_COBERTURA_LIMITADA`, `AVISO_FALLO_PROCESAMIENTO`. Hallazgos B47–B50, B51–B54, B58–B62. | Implementado; auditado (r1/r2). |
| **C.1** (C.1 + r1, revisión r2) | Compatibilidad acreditada con **Heronite 2.2.0**: `{}` en las cuatro rutas exactas (`store_cache/gog_library.json`, `store_cache/nile_library.json`, `store_cache/legendary_library.json`, `sideload_apps/library.json`) con contexto de `data_dir` se acepta como catálogo sin entradas (`es_catalogo_heronite_vacio_autorizado`); el resto de estructuras, archivos ausentes, errores de lectura, JSON corrupto, filtros y cobertura quedan intactos. Pruebas C1–C10 y R1–R13. | Implementado; auditado; `launchers.rs` SHA-256 `b1ad01fc871ed4cd1827d4fd92b8f5f27ceb903d58f3e91fa978577f9b213f8f`. |
| **C.2** | Validación real del propietario: desinstalación y reinstalación de juegos de Steam detectadas mediante reescaneo manual **sin reiniciar** Thoriapp; Heronite 2.2.0 recuperado; 8/8 comprobaciones superadas. | Superada (propietario). |
| **C.3** | Validación integral automatizada local: 99 archivos / **2283** pruebas frontend; Rust **2140 superadas, 0 fallidas, 33 ignoradas** en 2 hilos, 4 hilos y predeterminada; clippy limpio; `npm audit --omit=dev` 0; `cargo audit` 7 avisos conocidos; `git diff --check` limpio. `npm ci` falló (exit 243, caché de root) y se completó con caché alternativa en `/tmp`. | Superada. |
| **C.4** | Consolidación de evidencias: ZIP `/tmp/thoriapp-6.5.E-inc06-consolidacion-auditoria.zip` (993 287 bytes, SHA-256 `da8de4a08ea8ea06a0e9ac1e70c213ce0d2f9a247400d680646e8cea14e566c7`, 93 archivos); **auditoría independiente favorable** de ChatGPT (92/92 huellas del manifiesto, 18/18 archivos coincidentes). | Auditada. |
| **C.5** (C.5, r1, r2) | Consolidación documental: historial detallado en `STATUS.md`, estado consolidado en `THORIAPP_HANDOFF.md`, correcciones en `docs/CODE_MAP.md`, `docs/ARCHITECTURE.md` y `docs/IPC_MAP.md` (r1: C5-A01…A09; r2: contrato de cobertura `completa`/`ausente`/`parcial`/`no_disponible` y derivación conjunta). | Realizada; auditada. |
| **C.6** | Cierre oficial (esta): commit de consolidación **`20e86e5`** (`feat: implementar biblioteca histórica y consolidar reescaneo integral INC-06`), push del propietario y **CI remoto verde** confirmado por el propietario. Consolidados **21 archivos**. Validación técnica, real y documental aprobadas. | **CERRADA oficialmente el 2026-12-15.** |

**Validación real del propietario (comunicada por él, no ejecutada por PI):** respuesta real de
`reescaneo_de_biblioteca` — **Steam 10 juegos, Lutris 8, Heroic 1, Heronite 12**, las cuatro con
**cobertura completa** y **sin motivos de degradación**; sin advertencias de cobertura.

**Estado de INC-06: CERRADA oficialmente el 2026-12-15.** Commit de consolidación
**`20e86e5`** (`feat: implementar biblioteca histórica y consolidar reescaneo integral
INC-06`), realizado y publicado (push) por el propietario; **CI remoto verde confirmado por el
propietario**; validación técnica, real y documental aprobadas. Evidencias definitivas: **21
archivos consolidados**; Rust **2140 pruebas superadas y 33 ignoradas** con 2 hilos, 4 hilos y
paralelismo predeterminado; frontend **99 archivos de pruebas y 2283 pruebas superadas**;
**Clippy correcto**. **DEP-01 a DEP-04 permanecen abiertas.** No se atribuye hash al commit
documental de cierre (C.6): aún no existe.

**Traspaso:** **INC-08** (navegación desde la biblioteca histórica) está **CERRADA
oficialmente el 2026-12-16** (commit de consolidación `c19285c`, push del propietario y CI
remoto verde confirmado por el propietario; véase §INC-08), con **cierre documental definitivo
`5dafdd1`**. **INC-01 está CERRADA oficialmente**: consolidada en `2fbe44a` (CI remoto verde
confirmado por el propietario; véase §INC-01), con cierre documental definitivo **`6ce15ea`**.
**INC-02 está CERRADA oficialmente**: consolidada en **`fd97dd8`**
(`fix: corregir la continuidad de sesiones de ejecución (INC-02)`), push del propietario y CI
remoto verde confirmado por el propietario; **cierre documental publicado en `c721217`** (véase
§INC-02). **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (`95f9ff9`, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**; véase §INC-07): **intervención cerrada oficialmente antes de PUB-STEAM.3**. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (`478ab5c`, publicado y con CI verde confirmada por el propietario) e **INC-09 CERRADA OFICIALMENTE el 2026-12-23** (mismo commit); **6.5.E: CERRADA OFICIALMENTE el 2026-12-24 (`8df3123`, CI verde confirmada por el propietario)**; **6.5.E.2 descartada por innecesariedad técnica, sin implementación**.

#### Referencia externa — Heronite 2.2.0

- Repositorio: <https://github.com/RafaelGoulartB/Heronite>.
- Versión instalada: **2.2.0**; etiqueta `v2.2.0`; SHA
  `98c02f333db25e9047c0986691f7488964e8949b`.
- Revisión de referencia auditada: **`f02fcc2`**. Los **nueve** archivos relevantes fueron
  comparados por el propietario entre ambas revisiones **sin diferencias**.
- Evidencia de **escritura de `{}`** (al quedar sin instalaciones) acreditada en Heronite para
  **GOG, Amazon y Epic** (`crates/gog|amazon|epic/src/ops.rs`, `crates/epic/src/cache_store.rs`);
  **lectura de `{}`** acreditada para **Sideload** (`crates/data/src/models/stores.rs`) y modelo
  `RawStore` con `serde(default)` (`crates/data/src/library.rs`).
- La aceptación de `{}` está **restringida a las cuatro rutas conocidas** de Heronite 2.2.0, con
  contexto de `data_dir`; no se generaliza a otras rutas, lanzadores ni estructuras.
- **Un catálogo vacío acredita ausencia de entradas en ese catálogo, no ausencia física de
  ejecutables en disco.** El filtrado de instalación y la cobertura siguen aplicando.

#### Incidencias pendientes (no resueltas)

| Ref. | Contenido | Estado |
|---|---|---|
| **INC-02** | Detección duplicada de sesiones. **CERRADA oficialmente**: consolidada en `fd97dd8` (`fix: corregir la continuidad de sesiones de ejecución (INC-02)`), push del propietario y **CI remoto verde confirmado por el propietario**; validación real **9/9** (E.00–E.08). **Cierre documental publicado en `c721217`.** | **CERRADA.** |
| **INC-03** | Detección y grabaciones de Dungeons And Dynasties. **Abierta; todo su alcance residual aplazado hasta la futura reincorporación de lanzadores externos**; **no bloquea el avance dentro del alcance público exclusivo de Steam**; no se declara resuelta (evidencias en §INC-03). | Abierta (alcance residual aplazado). |
| **INC-04** | Exclusión de juegos instalados de la biblioteca histórica. **CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en la implementación vigente** (INC-04.A.2 auditoría estática + INC-04.A.3 6/6 + INC-04.A.4 8/8 reales = **14/14**; véase §INC-04). Commit de evaluación **`5b8565e`**, publicado y con **CI verde confirmada por el propietario**; auditoría documental INC-04.E.2 aprobada. | **Cerrada oficialmente el 2026-12-23.** |
| **INC-05** | Portadas históricas y nombre visible. **CERRADA OFICIALMENTE el 2026-12-23**: corrección implementada (portada local de Steam en `covers.rs` — esquemas hash, directo y plano antiguo; reutilización de `useLocalCover` en `GameCardHistorica`; `display_game_name` para la etiqueta visible separada de `norm_game_name`; fallbacks preexistentes conservados; regresiones de decodificación/invalidación/respuestas IPC obsoletas corregidas); auditoría independiente **INC-05.C.3 aprobada**; validación automatizada (2263 Rust, 2421 Vitest, Clippy, tsc, build) y real **INC-05.D 8/8** del propietario (Deskrawl, AppID 4623570). Commit de producción **`c1f11a7`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**. **Cierre documental `36e3807`** (`docs: cerrar oficialmente INC-05 y consolidar traspaso`), publicado y con CI verde confirmada por el propietario; no queda ninguna formalización documental pendiente. | **CERRADA OFICIALMENTE el 2026-12-23.** |
| **INC-07** | Atribución de grabaciones sin identidad acreditada. **CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación **`95f9ff9`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**; certificación de cierre oficial de ChatGPT el 2026-12-23): **intervención cerrada oficialmente antes de PUB-STEAM.3**; **no se reabre**. Historia conservada: el intento D0 fue rechazado y retirado; un arreglo localizado en `sessions.rs` y `sessions_service.rs` pasó las pruebas automáticas pero **falló en la validación real** y fue **revertido por el propietario** (`git restore`, sin commit), no se conserva. La rectificación estructural **R1.4 → R2.C.3** está **integrada, auditada y validada en entorno real** (V01–V03, 117 registros, seis grabaciones de seis, cero errores de persistencia; defecto original no reproducido; véase §INC-07). No se autorizan atribuciones retrospectivas ni inferencias débiles de identidad. | **Cerrada oficialmente el 2026-12-23.** |
| **INC-08** | Navegación desde la biblioteca histórica. **CERRADA oficialmente el 2026-12-16**: commit de consolidación `c19285c`, push del propietario y CI remoto verde confirmado por el propietario; validación técnica y real (7/7) aprobadas. **Cierre documental definitivo `5dafdd1`.** | **CERRADA.** |
| **INC-09** | Recogida automática (prioridad baja). **CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**; workflow Verificación #58). Una sola pulsación de `Shift+F2` con ambos juegos abiertos produjo **dos CSV independientes** con nacimientos separados ~**177 ms**; **no hay evidencia de que Thoriapp duplicara un solo CSV**; **el mecanismo interno no está demostrado** (MangoHud no investigado); obligaciones de integridad de datos y atribución correcta conservadas. | **CERRADA OFICIALMENTE el 2026-12-23.** |

**INC-01 no figura en esta lista**: está **CERRADA oficialmente**, con cierre documental
definitivo publicado en `6ce15ea` (consolidación `2fbe44a`; véase §INC-01).

**INC-02 no figura en esta lista**: está **CERRADA oficialmente**; consolidada en `fd97dd8`
(CI remoto verde confirmado por el propietario), con **cierre documental publicado en `c721217`**
(véase §INC-02). **No está pendiente de corrección de código.**

Se mantienen además **F19.1** y **F19.6** (aplazadas, defectos no corregidos) y **DEP-01 a
DEP-04** (abiertas), y las restantes deudas previas registradas en este documento. **6.5.E.2 descartada por innecesariedad técnica, sin implementación**. **INC-08 está CERRADA** (véase §INC-08), **INC-01 CERRADA** (véase §INC-01) e
**INC-02 RESUELTA** (véase §INC-02); la **siguiente intervención recomendada es el diagnóstico
**INC-07 CERRADA OFICIALMENTE el 2026-12-23** (`95f9ff9`, **CI verde confirmada por el propietario**; véase §INC-07), **intervención cerrada oficialmente antes de PUB-STEAM.3**. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).**

#### Observaciones del procedimiento de validación (INC-06.C.3/C.4)

- **C4-A01 — observación del procedimiento, no corregida**: el script de validación de C.3
  captura **todos** los códigos de salida originales, pero **no interrumpe automáticamente la
  secuencia ante un fallo inesperado**; el informe se emite tras revisar los códigos. El script
  **no se modificó** ni la validación se repitió.
- **C4-A02 — corregida en C.5**: `docs/CODE_MAP.md` describía INC-06.B.1 como «solo backend»;
  actualizado a la integración B.2 realmente existente (contrato IPC, `api.ts`, coordinación en
  `App` y publicación en `useLibrary`). Revisadas las descripciones del contrato IPC
  (`docs/IPC_MAP.md`) y de la coordinación frontend (`docs/ARCHITECTURE.md`).

#### Naturaleza de la evidencia

Resultados **comprobados directamente por PI** en este contenedor (pruebas automatizadas,
clippy, auditorías, diff-check, hashes, ZIP) · **informes de auditoría independiente** de
ChatGPT sobre los ZIP y los logs · **validaciones del propietario** en el equipo real
(comunicadas por él). Un fixture en verde no acredita detección real.

### INC-08 — Navegación desde la biblioteca histórica (**CERRADA oficialmente el 2026-12-16; commit de consolidación `c19285c`**)

**Qué corrige.** Pulsar **«Mi biblioteca»** en la barra lateral estando en la biblioteca
histórica no devolvía a la biblioteca instalada. La causa raíz: `onNavigate` de `<Sidebar>`
solo limpiaba el contexto histórico si `v !== 'library'`, y «Mi biblioteca» comparte la sección
`'library'`; el estado ya era `library`, así que la vista histórica seguía montada.

**Corrección.** La transición reutiliza `volverAInstalados()` dentro del destino autorizado por
`abandonarFicha()`, en la rama `v === 'library' && historicoVisibleRef.current`, consultando el
**ref** y no el estado capturado (el destino puede diferirse por el diálogo de cambios
pendientes). No se añadió `|| historicoAbierto` ni refs, estados, efectos o helpers nuevos;
`volverAInstalados()` aparece solo dentro de `abandonarFicha`. Sin tocar el bloque
`v !== 'library'`, el bloqueo de navegación ni textos/iconos. Sin cambios en Rust, IPC,
persistencia, identidad de juegos ni el coordinador de INC-06.

**Contratos preservados.** Bloqueo de navegación (`bloqueoDeNavegacion`), protección de
cambios pendientes (diálogo de `abandonarFicha`), coordinación de operaciones de biblioteca
(una en vuelo), invalidación de generaciones históricas, descarte de respuestas obsoletas,
cancelación de solicitudes históricas pendientes (la rama nueva **no** cancela
`intencionPendiente === 'manual'`), búsqueda y orden históricos y los destinos específicos de
los botones internos de retorno. La rama nueva no provoca escaneo ni IPC: no intervienen
`useLibrary` ni `api.juegosHistoricos`.

**Regresiones nuevas.** 18 pruebas `[INC-08.Rxx]` en `src/App.test.tsx` (matriz R01–R17,
con R11b y R15b/R15c; total 112 pruebas en `App.test.tsx`).

| Bloque | Contenido | Estado |
|---|---|---|
| **A** | Diagnóstico y diseño (solo lectura): causa raíz acreditada, flujos A/B/C/D, matriz de diseño. Ampliación **A-r1** tras auditoría: premisa «`current` siempre null» refutada (exclusión histórica ↔ ficha instalada es invariante de renderizado); riesgo de estado capturado documentado y mitigado con `historicoVisibleRef.current`; contrato B52 corregido. | Realizado; auditado (A y A-r1). |
| **B** | Implementación en `src/App.tsx` (`onNavigate` → destino de `abandonarFicha`), +15 −1; 17 pruebas `[INC-08.Rxx]` en `src/App.test.tsx`. | Implementado; auditado. |
| **B-r1** | Ajuste focalizado **solo** de pruebas tras auditoría (`src/App.tsx` byte-idéntico): R07, R11b, R13 y R17 completadas; R15 revisada; añadida R15c (`desactualizado` por el nuevo punto de entrada). 18 `[INC-08.Rxx]`. | Implementado; auditado. |
| **C.1** | Validación técnica integral: frontend **99 archivos / 2301 pruebas**, 0 fallos, 0 omitidas (`App.test.tsx` 112), también con **2 workers, 4 workers y predeterminado**; TypeScript y `npm run build` satisfactorios; `npm audit --omit=dev` 0 vulnerabilidades; `git diff --check` limpio; Rust **2140 superadas, 0 fallidas, 33 ignoradas** con 2 hilos, 4 hilos y predeterminado; Clippy `-D warnings` limpio; `cargo audit` **7 advertencias conocidas**, sin novedades. **`npm ci` falló** por permisos de la caché global (exit 243, EACCES) y se resolvió con la alternativa temporal documentada (caché en `/tmp`), sin tocar permisos globales. Evidencias en `/tmp/inc08-c1-evidencias/`, ZIP `/tmp/thoriapp-inc08-c1-auditoria.zip` (182 597 B, SHA-256 `69bd91745122abaab4b959affabfb95848e8ba932f0b4f9307ca95537e5ac3ff`, 110 archivos + manifiesto, 110/110 huellas). | Superada y auditada. |
| **C.2** | Validación real del propietario en su equipo: **V01** retorno desde la biblioteca histórica; **V02** retorno desde las pruebas históricas; **V03** botones internos de retorno; **V04** pulsaciones repetidas; **V05** conservación de búsqueda y orden; **V06** apertura desde el buscador superior; **V07** protección de cambios pendientes. **7/7 comprobaciones reales satisfactorias.** | Superada (propietario). |
| **D.1** | Consolidación documental: historial en `STATUS.md`; estado consolidado en `THORIAPP_HANDOFF.md`; `docs/planificacion-fases.md` actualizado. Revisados `docs/ARCHITECTURE.md`, `docs/CODE_MAP.md` y `docs/IPC_MAP.md`: **sin cambios necesarios** (ninguno describía la transición corregida ni quedó desactualizado; INC-08 no introduce IPC, comandos, rutas ni símbolos nuevos). | Realizada; auditada. |
| **D.2** | Recopilación para auditoría documental externa: ZIP `/tmp/thoriapp-inc08-d1-auditoria.zip` (568 938 B, SHA-256 `4e9af391208d155a6da7a77ff0d46d295bd87eb9b579b5d9897b26968df4a3ff`, 24 archivos + manifiesto, 24/24 huellas); 10 archivos completos, evidencias Git y versiones de HEAD de los tres documentos modificados. | Auditada favorablemente. |
| **D.3** | Cierre oficial (esta): commit de consolidación **`c19285c`** (`fix: corregir navegación desde la biblioteca histórica (INC-08)`), propio del propietario, con push y **CI remoto verde** confirmado por el propietario. Cierre documental definitivo en esta intervención; el hash de su commit **no existe todavía** y no se inventa. | **CERRADA oficialmente el 2026-12-16.** |

**Estado de INC-08: CERRADA oficialmente el 2026-12-16.** Commit de consolidación
**`c19285c`** (`fix: corregir navegación desde la biblioteca histórica (INC-08)`), realizado y
publicado (push) por el propietario; **CI remoto verde confirmado por el propietario**;
diagnóstico, diseño, implementación y auditoría externa aprobados; validación técnica integral
aprobada; validación real **7/7** (V01–V07). Evidencias definitivas: **18 regresiones
`[INC-08.Rxx]`**; frontend **99 archivos / 2301 pruebas**, 0 fallos; Rust **2140 superadas, 33
ignoradas, 0 fallidas**; validaciones con **2, 4 y paralelismo predeterminado** satisfactorias;
TypeScript, build, Clippy y `git diff --check` satisfactorios; `npm audit --omit=dev` **cero
vulnerabilidades**; `cargo audit` **siete advertencias conocidas**. **INC-06 permanece
cerrada**; **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, publicado y con
CI verde confirmada por el propietario); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **DEP-01 no se declara resuelta**.

**Reservas de auditoría (limitaciones declaradas, no defectos demostrados):**

- No existe evidencia de defecto alcanzable que justifique modificar preventivamente
  `invalidarInventarioHistorico()`; no se modificó.
- La variante específica de guardado obsoleto está protegida por el contrato compartido de
  `abandonarFicha()`; no se añadió una regresión INC-08 independiente para ella.
- La posible coexistencia de contexto histórico y ficha instalada (A02) no justifica una
  intervención adicional sin evidencia de defecto.
- Los diagnósticos individuales de pi-lens sobre los archivos tocados **no se verificaron
  externamente**; sus diagnósticos comunicados como preexistentes no se presentan como
  limpios.

**Evidencias (esta intervención).** Temporales en `/tmp/inc08-c1-evidencias/` (98 archivos) y
ZIP `/tmp/thoriapp-inc08-c1-auditoria.zip`; conservados sin limpieza. El ZIP de la
consolidación documental (INC-08.D.2) está auditizado favorablemente. La recopilación de
INC-08.D.1/D.2 y la auditoría externa están completadas.

### INC-01 — Diálogo de cambios pendientes: guardar y continuar (**CERRADA oficialmente; consolidada en `2fbe44a`, cierre documental definitivo `6ce15ea`**)

**Estado:** **RESUELTA técnica y funcionalmente** y **consolidada en `2fbe44a`**
(`fix: resolver INC-01 y unificar guardado y aislamiento del foco`), commit del propietario,
publicado (push) por él, con **CI remoto verde confirmado por el propietario**.
**8 archivos cambiados, 3328 inserciones, 214 eliminaciones**. **Validación real definitiva
G.11: 9/9** (0 fallidas, 0 pendientes). **Auditoría integral aprobada (H.2)**.
**Cierre documental definitivo: `6ce15ea`** (`docs: cerrar oficialmente INC-01 y actualizar el traspaso`), publicado; el hash de ese commit documental ya existe y es el del cierre documental de INC-01.

**Origen.** Durante la validación real de INC-08 (C.2, V07) el propietario señaló que el
diálogo de cambios pendientes no ofrecía opción de guardado en determinados escenarios
(captura: «Seguir editando» / «Descartar cambios»). La incidencia ya estaba registrada como
**INC-01**.

**Diagnóstico (INC-01.A.1, solo lectura).** La disponibilidad de «Guardar y continuar»
dependía de la existencia de un **perfil cargado**: `src/App.tsx` condicionaba el botón a
`perfilCargado`, de modo que sin perfil solo quedaban «Seguir editando» y «Descartar
cambios». Con perfil: «Cancelar», «Descartar» y «Guardar y continuar».

**Alcance corregido (INC-01.B a INC-01.H).**

- **Un único sistema de guardado** que reutiliza los mecanismos existentes (sin duplicar
  lógica entre frontend y backend).
- **Guardado y continuación con perfil cargado y sin él**; **creación** mediante el modal
  existente (`SaveProfileModal`) y **actualización** del perfil cargado.
- **Guardado y continuación en las tres rutas de navegación afectadas**.
- **Navegación solo tras guardado confirmado y vigente**; protección frente a cancelación,
  fallo, obsolescencia, desactualización y acciones concurrentes (guarda de adquisición).
- **Conservación de cambios posteriores a una instantánea persistida** y **prevención de
  duplicados involuntarios**; tratamiento de la **incertidumbre de persistencia**.
- **Corrección de la referencia inicial** ante ediciones tempranas de comando y Proton.
- **Unificación visual de los tres diálogos afectados** y eliminación del botón
  **«Cancelar» duplicado** (extensión retrocompatible de `useConfirm`/`ConfirmDialog`).
- **Aislamiento del fondo (`inert`) y navegación por teclado**: ciclo de Tab localizado,
  `focusin` de recuperación en los diálogos.
- **Extracción del hook compartido `useTrampaDeFoco`** (`src/hooks/useTrampaDeFoco.ts`)
  entre `ConfirmDialog` y `SaveProfileModal`.
- **Sin cambios en Rust, IPC, formatos persistidos, identidad de juegos ni el coordinador de
  INC-06.**

**Regresiones nuevas.** **47 pruebas `[INC-01.Rxx]`** (R01–R47) en `src/App.test.tsx`,
`ConfirmDialog.test.tsx` y `SaveProfileModal.test.tsx`; están **dentro** de las 2384 pruebas
frontend y **no se suman dos veces**.

**Historial de bloques (resumen; auditorías favorables y correcciones de diagnóstico):**

| Bloque | Objeto | Resultado |
|---|---|---|
| **A.1/A.2** | Diagnóstico solo lectura y ZIP de evidencias. | Causa raíz acreditada en `src/App.tsx` (condición `perfilCargado`). |
| **B** | «Guardar y continuación» coherente también sin perfil cargado; `SaveProfileModal` habilitado; intención de navegación de un solo uso; `saveProfile(): Promise<ResultadoPersistencia>`. | Implementación inicial; auditoría posterior identificó aspectos pendientes de corrección. |
| **C.1/C.3** | Recopilación y corrección localizada de H01–H07; `registrarIntencionDeNavegacion`, `descartarIntencionDeNavegacion`, `intencionSigueVigente`; sondeo del modal (20 ms); R09, R21–R28. | Validación dirigida verde. |
| **C.4/C.6/C.7** | Intención de navegación con `contexto`, captura temprana, `actualizarYContinuar`; R29–R35. | Validación dirigida verde. |
| **C.9/C.10** | Riesgo potencial de segunda invocación de `actualizarYContinuar`; alcanzabilidad real no demostrada; guarda de adquisición `if (guardadoConContinuacion.current) return;`. | R36; validación integral verde. |
| **E.1/E.2** | V04 y dos defectos UX/UI del `ConfirmDialog`: `onDismiss` separado de `onClose`, icono tipado, ancho `max-w-[660px]` solo en `cambios`; R37–R41 + 6 pruebas de componente. | Corrección implementada; validación real posterior satisfactoria en G. |
| **E.5/E.6/E.7/E.8** | Contraste de seguridad de `onDismiss` (corrección propuesta rechazada); diseño de aislamiento modal y propiedad de la intención; implementación de `inert` + ARIA + retirada de 6 asignaciones incondicionales de intención; ciclo de Tab localizado; foco en estado `guardando`; restauración de foco solo al cancelar; R42–R44 + 7 pruebas de componente. | Auditada y aprobada (E.9). |
| **F** | Validación integral definitiva: 13 ejecuciones, todas exit code 0. | Evidencias `/tmp/inc01f-valid.16zQAc`. |
| **G.1/G.2/G.3** | Fallo real de aislamiento del teclado (V16): diagnóstico y corrección localizada en `SaveProfileModal` (ciclo explícito de Tab + `focusin` de recuperación); 11 regresiones; 8 ejecuciones formales. | Validación dirigida verde. |
| **G.7/G.8/G.9** | Diagnóstico y diseño del aislamiento compartido del foco: hook `useTrampaDeFoco` compartido entre `ConfirmDialog` y `SaveProfileModal`, ampliación de `inert` a `showSaveProfileModal || !!confirmState`, `tabIndex={-1}` en el contenedor del diálogo; 10 pruebas nuevas (6→16) + R45–R47 (156→159). | Validación dirigida verde; ZIP de auditoría G.9. |
| **G.11** | **Validación real definitiva del propietario: 9/9** (G11.01–G11.09), 0 fallidas, 0 pendientes. **V16 validada en el entorno real.** | Comunicada por el propietario. |
| **H** | Validación integral definitiva: **13 ejecuciones**, todas EXIT=0. | Evidencias `/tmp/inc01h-valid.0YkcvY`. |
| **H.1** | Recopilación mecánica de evidencias: ZIP `/tmp/thoriapp-inc01-h1-auditoria.zip`, **337 195 bytes**, SHA-256 `c8c93bc286e1ac7247eab65e422534021d90168a9a705b540a8ace688b495680`, **80 entradas = 72 archivos + 8 directorios**, 0 duplicados, manifiesto 71/71 verificado. | **Auditoría integral H.2: aprobada.** |
| **K** | Cierre documental definitivo (INC-01.K). | **Publicado en `6ce15ea`.** |

**Validación automatizada (H, en contenedor Docker/jsdom).**

- **Frontend:** 100 archivos, **2384 pruebas superadas**, 0 fallidas, con 2 workers, 4 workers
y predeterminado. Las **47 regresiones dirigidas `[INC-01.Rxx]`** están **incluidas** en las
2384 y **no se suman**.
- **Rust (`cargo test --locked --bins`):** **2140 superadas, 33 ignoradas**, 0 fallidas, con
2 hilos, 4 hilos y predeterminado.
- **Total de pruebas distintas superadas: 4524** (2384 frontend + 2140 Rust; **las tres
ejecuciones integrales no se suman entre sí**).
- **TypeScript** (`tsc --noEmit`), **build** (`npm run build`), **Clippy**
(`cargo clippy --locked --bins -- -D warnings`) y **`git diff --check`** satisfactorios.
- **`npm audit --omit=dev`:** **0 vulnerabilidades**. **`cargo audit`:** **7 advertencias
conocidas**, idénticas a F; **DEP-01 a DEP-04 no se declaran resueltas**.
- **13/13 ejecuciones con exit code 0**.

**Evidencias de auditoría.** La recopilación mecánica H.1 incluye **45/45 evidencias
originales de H** conservadas, **8/8 archivos de código idénticos a G.9** (comparación byte a
byte) y **13/13 exit codes satisfactorios**. **Discrepancia documental registrada (no
corregida):** `estado-inicial.txt` de H no contiene sección de lockfiles (0 apariciones de
«lock»); los hashes de lockfiles constan en `lockfiles.txt` de H, coincidentes con
`estado-final.txt` y con HEAD. No se modificó el registro original.

**Validación real del propietario (equipo real; no sustituida por Docker/jsdom).**

- **Validación E inicial:** **11/12** correctas; **V04 falla**.
- **Tras la corrección de V04 (G):** **17/18** correctas; **V16 falla**.
- **Diagnóstico:** el defecto de foco estaba en **`ConfirmDialog`**, no exclusivamente en
`SaveProfileModal`.
- **G.11 definitiva:** **9/9** correctas, 0 fallidas, 0 pendientes; **V16 resuelta y validada
en el equipo real**.

**Limitaciones y reservas vigentes (no defectos demostrados).**

- jsdom **no implementa `inert`** ni navegación nativa con Tab; la eficacia de `inert` en el
WebKitGTK de Tauri 2 **no se verifica en el contenedor** (sin X).
- La validación en Docker/jsdom **no acredita** la detección real ni el comportamiento
específico del anfitrión; la versión de WebKitGTK del anfitrión **es desconocida**.
- No se ejecutó **Tauri gráficamente** en el contenedor.
- La restauración de foco lee `document.activeElement` durante el render; la ventana de
salida de `AnimatePresence` deja el modal y el fondo enfocables a la vez; Toast, `ConfirmDialog`
e `ImportPreviewDialog` quedan fuera del envoltorio `inert`; el `focusin` no neutraliza otros
listeners `window`/`document`.
- `ImportPreviewDialog` y `AppidPicker` tampoco tienen trampa de Tab; `ConfirmDialog` no
restaura el foco al cerrar.
- La deuda de **lint** (5 blockers en `src/App.tsx`, 7 en `SaveProfileModal.tsx`, 1
`autoFocus` en `ConfirmDialog.tsx:135`) es **preexistente** y no se corrigió.
- **`cargo audit`: 7 advertencias aceptadas** (`chrono` 0.4.45 RUSTSEC-2026-0543,
`proc-macro-error` 1.0.4 RUSTSEC-2024-0370, `glib` 0.18.5 RUSTSEC-2024-0429,
`pin-project-lite` 0.2.17 yanked, `serde`/`serde_core`/`serde_derive` 1.0.229 yanked).

**Restricciones vigentes:** **INC-06 cerrada**; **INC-08 cerrada**; **INC-01 cerrada**
(cierre documental `6ce15ea`); **INC-02 cerrada oficialmente** (consolidación `fd97dd8`; cierre
documental publicado en `c721217`); **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, publicado y con CI verde confirmada por el propietario); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**;
**DEP-01 a DEP-04** y **F19.1/F19.6** conservan su estado. **No se reabre ninguna fase
cerrada.**

### INC-02 — Continuidad de sesiones de ejecución (**CERRADA oficialmente; consolidada en `fd97dd8`; cierre documental `c721217`**)

**Estado:** **RESUELTA técnica y funcionalmente** y **consolidada en `fd97dd8`**
(`fix: corregir la continuidad de sesiones de ejecución (INC-02)`), commit del propietario,
publicado (push) por él, con **CI remoto verde confirmado por el propietario**. **Único
archivo de código modificado: `src-tauri/src/sessions_service.rs`**; **1649 inserciones y 178
eliminaciones**; **nueve nuevas pruebas Rust**; **131 pruebas** en el módulo
`pruebas_reparacion_transaccional`; auditorías externas de código y evidencias aprobadas
(fases A–F). **Cierre documental definitivo: publicado en `c721217`** (`docs: cerrar
oficialmente INC-02 y actualizar el traspaso`). **No reabrir.**

**Diagnóstico.** Reproducido en el equipo real con **Path of Exile 2**: sesiones
correspondientes a ejecuciones anteriores permanecían incorrectamente abiertas. La causa
estaba en `data_actualizada` de `sessions_service.rs`: se confundía la **identidad del juego**
con la **continuidad de una ejecución concreta**. La coincidencia de identidad comercial o de
AppID **no acredita por sí sola** la continuidad de una ejecución: dos ejecuciones
simultáneas del mismo AppID comparten identidad y un grupo ajeno del mismo AppID no es
evidencia de que una ejecución siga viva.

**Corrección (código vigente en `fd97dd8`).**

- **Continuidad por pertenencia topológica:** la observación positiva exige identidad
  compatible **y** coincidencia acreditada del árbol de ejecución (`es_grupo_de_la_sesion` &&
  `mismo_arbol`). La supervivencia de un proceso no demuestra pertenencia.
- **Un único recorrido de ciclo de vida** en `data_actualizada`, con casos excluyentes: grupo
  propio del escaneo; evidencia ambigua (se conserva la sesión tal cual); sesión incorporada
  concurrentemente; y ausencia acreditada.
- **Conservación del tratamiento de ausencias y cierre tras las pasadas correspondientes:**
  sin grupo propio ni excepción concurrente, la sesión pasa a `VisibilidadPerdida`, se vacía
  `vivos_de_la_ejecucion` y se incrementa el contador; al alcanzar `PASADAS_SIN_VERLO` (3)
  pasa a `Terminada`, con `cerrada_en`. Desde `VisibilidadPerdida` puede recuperarse si
  vuelve a verse.
- **Protección de sesiones insertadas concurrentemente durante el escaneo:** solo para
  sesiones que **no existían antes del escaneo** (`ids_antes_del_escaneo`, capturado en
  `paso()` antes de `escanear()`) y con claves propias de ejecución con **inicio conocido**
  que siguen vivas. `pid@desconocido` y `arbol_del_lanzamiento` no acreditan ejecución. La
  sesión se conserva **tal cual**, sin publicar ni adoptar grupos ajenos.
- **Tratamiento conservador de relaciones ambiguas:** la ambigüedad se calcula **antes de
  mutar ninguna sesión**, sobre la evidencia intacta, y solo entre sesiones **elegibles**
  (`sigue_en_curso()` y clave de proceso). Caso C: una sesión reclama varios grupos. Caso D:
  un grupo es reclamado por varias sesiones. Los recuentos deciden, **independientemente del
  orden** del vector.
- **Sin publicación positiva, adopción ni cierre indebido cuando la continuidad es ambigua:**
  la sesión ambigua se conserva tal cual (sin evidencia, fecha, contador, claves ni árbol, y
  sin publicarse como vista).
- **Exclusión temporal de los grupos ambiguos de la creación de nuevas sesiones:**
  `ResultadoDeData::grupos_ambiguos` (en memoria, no persistido) transporta los índices de
  `escaneo.grupos`; `paso()` omite `sesion_de_grupo` para ellos. Los grupos no ambiguos siguen
  el flujo original.
- **Conservación del tratamiento de pérdida global de visibilidad:** con
  `escaneo.sin_visibilidad`, `data_actualizada` retorna anticipadamente como antes.
- **Sin cambios** en esquema de persistencia, IPC, frontend, asociación de grabaciones ni
  autoridad de Rust. `sesion_de_grupo` y sus guardas, `mismo_arbol`, `grupo_exclusivo_de` y
  `refrescar_cobertura_de` no se modificaron. Se eliminó el helper muerto
  `grupo_de_la_ejecucion` (sustituido por los reclamos por recuento) y se retiraron los
  helpers sin llamadores `claves_del_escaneo`, `sesion_a_la_vista` y `sesion_a_la_vista_ahora`.

**Validación técnica.** Único archivo de código modificado `src-tauri/src/sessions_service.rs`
(1649 inserciones, 178 eliminaciones); **nueve nuevas pruebas Rust** (`r01` ×2, `c2_*` ×3,
`r20`–`r23`); **131 pruebas** en `pruebas_reparacion_transaccional`; auditorías externas de
código y evidencias aprobadas. La implementación se desarrolló en fases C.2.R2 (pases RED y
GREEN registrados) y D.1–D.3 (regresiones dirigidas y corrección de pertenencia ambigua).

**Validación real (9/9 escenarios satisfactorios, juegos Path of Exile 2 y PlateUp!):**

- **E.00:** recuperación del defecto original.
- **E.01:** ausencia de sesiones abiertas sin juegos.
- **E.02:** inicio mediante Steam.
- **E.03:** estabilidad.
- **E.04:** reinicio de Thoriapp con el juego activo.
- **E.05:** cierre.
- **E.06:** reapertura.
- **E.07:** detección y cierre mediante Heroic.
- **E.08:** ejecución simultánea y cierre independiente.

Validación complementaria mediante **Heronite**: **Slay the Spire 2**, ejecución real
confirmada por el propietario y sesión correctamente terminada.

**Validación integral (INC-02.F, código congelado).**

- **Frontend:** **100 archivos, 2384 pruebas superadas**, 0 fallidas.
- **Rust (`cargo test --locked --bins`):** **2149 superadas, 0 fallidas, 33 ignoradas**
  conocidas, con **2 hilos, 4 hilos y paralelismo predeterminado**; **mismo conjunto de
  pruebas** en las tres ejecuciones (no se suman entre sí).
- **Total de pruebas distintas superadas: 4533** (2384 frontend + 2149 Rust); **0 fallidas**.
  **Incremento respecto a INC-01: 9 pruebas Rust** (INC-01: 4524 = 2384 + 2140).
- **TypeScript** (`tsc --noEmit`), **build** (`npm run build`, `dist/` real), **Clippy
  estricto** (`cargo clippy --locked --bins -- -D warnings`) y **`git diff --check`**
  satisfactorios.
- **`npm audit --omit=dev`:** **0 vulnerabilidades** reportadas. **`cargo audit`:** exit 0,
  **siete avisos conocidos** (DEP-02, DEP-03 y DEP-04), sin novedades.
- **CI remoto verde de `fd97dd8` confirmado por el propietario.**

**Hallazgos y limitaciones pendientes (sin resolver artificialmente).**

- **Agrupación de procesos:** se observaron procesos antiguos y auxiliares en los árboles de
  lanzamiento de **PlateUp! por Heroic** y de **Slay the Spire 2 por Heronite**. Ambas sesiones
  terminaron correctamente. La posible agrupación excesiva **queda pendiente de evaluación
  independiente**; no se ha acreditado su causa, antigüedad ni relación causal con INC-02. No
  se declara corregida ni se abre automáticamente una incidencia numerada.
- **Dependencias y entorno:** `npm ci` inicial terminó con **exit 243** por permisos de la
  caché global; se completó con **caché alternativa en `/tmp`**, sin cambiar permisos ni
  dependencias. **`npm ci` informa seis vulnerabilidades (cuatro críticas y dos moderadas)**;
  `npm audit` y `npm audit --omit=dev` informan **cero**. La distribución anterior era tres
  críticas, una alta y dos moderadas. **DEP-01 permanece abierta** y la causa de la
  discrepancia **no está acreditada**. Se conservan las demás deudas y advertencias conocidas.
- **Ambigüedad:** el tratamiento conservador de continuidades ambiguas **puede mantener
  sesiones sin resolución mientras persista la ambigüedad**. No se ha realizado una medición
  específica del coste de rendimiento de la corrección.

**Restricciones vigentes:** **INC-06 cerrada**; **INC-08 cerrada**; **INC-01 cerrada**
(cierre documental `6ce15ea`); **INC-02 cerrada oficialmente** (consolidación `fd97dd8`; cierre
documental publicado en `c721217`); **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit `478ab5c`, publicado y con CI verde confirmada por el propietario); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **DEP-01 a DEP-04** y
**F19.1/F19.6** conservan su estado. **INC-07 CERRADA OFICIALMENTE el 2026-12-23**
(`95f9ff9`, **CI verde confirmada por el propietario**; véase §INC-07); no se reabre.
**PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **No se reabre
ninguna
fase cerrada.**

## Deuda técnica registrada

### Avisos de Clippy en el código de pruebas (`--tests`)

El CI ejecuta `cargo clippy --locked --bins -- -D warnings`, que **no analiza el código de
pruebas**. Con `--tests` (o `--all-targets`) aparecen **53 avisos** en pruebas y fixtures,
todos preexistentes: los ficheros afectados (`benchmarks.rs`, `evidencia_proceso.rs`,
`launch_command.rs`, `profiles.rs`, `hw.rs`, `net.rs`, `fixtures_procesos.rs`, `steam.rs`,
`steam_launch.rs`, `sessions_service.rs`, `proceso_linux.rs`) están sin modificar respecto a
los commits anteriores a esta entrega. **Ninguno** procede de `stats/stats_b3.rs` ni de
`stats/infra_experimental.rs`.

Aclaración de la discrepancia 40/41: la ejecución imprime 41 líneas que empiezan por
`error`, pero solo **40 son avisos**; la 41 es la línea de resumen
`error: could not compile ... due to 40 previous errors`. El recuento correcto es 40.

Prioridad alta, porque puede tratarse de un defecto de los fixtures y no solo de estilo:

- **Escapes octales ambiguos** (3): `"lutris-wrapper\0Star Sector\00\0starsector.sh\0"`,
  `"…Star Valor\00\0wine\0…"` y `b"/usr/bin/sleep\0300\0"`. En Rust, `\00` y `\0300` son
  escapes octales, no dos caracteres: pueden no describir el `cmdline` que la prueba cree
  estar describiendo. Hay que decidir si el fixture debe llevar `NUL` reales (`\0` + `"0"`)
  y corregirlo. Hasta entonces, esas pruebas podrían estar pasando por el motivo equivocado.

Resto de avisos, prioridad menor (estilo y limpieza):

- 8 funciones `*_publico` nunca usadas (puentes de prueba que quedaron sin llamadores).
- 7 usos innecesarios de `clone()`/`collect()`/`vec!`.
- 5 elementos de lista en documentación sin sangría.
- 3 asignaciones de campo fuera del inicializador con `Default::default()`.
- 2 aserciones con valor constante (no pueden fallar: no prueban nada).
- 2 `replacing text with itself` (sustituciones que no sustituyen nada).
- 2 bloques de `items after a test module`.
- Y 8 sueltos: lifetimes elidibles, `&*` redundante, `field_reassign_with_default`, etc.

No se corrigen en esta entrega, que solo pretendía arreglar el CI. Corregirlos es una tarea
aparte, y conviene empezar por los escapes octales.

### `paso()` del observador reescribe `sessions.json` en cada pasada (C3-ISO-1 / I-1)

**No corregido**: pertenece al observador de sesiones (5.3), no a la fase en curso.

`sessions_service::ServicioDeSesiones::paso()` llama `self.guardar(&data)` **sin
condición** al final de cada pasada. `guardar()` → `escribir_atomico` (`.tmp` + `rename`),
y el `rename` cambia el **`mtime` aunque los bytes sean idénticos**. Con el observador
encendido, una pasada cada 5, 10 o 30 s según el estado.

Los demás escritores sí evitan la escritura sin cambios (`fijar_activo`, `anotar_grabacion`,
`asignar_juego` devuelven `false`); `paso()` es el único que no.

Observado en la validación real: `sessions.json` conservó SHA256, tamaño y permisos, pero su
`mtime` cambió. Es escritura sin cambio de contenido, no corrupción.

Prioridad media: no afecta a los datos; sí al desgaste del disco, a los backups
incrementales y a cualquier comprobación de integridad basada en `mtime`.

### Avisos de `cargo audit` (sin cambios; revisión en la fase de seguridad)

Registro **consolidado** de los avisos visibles que el cierre de C.1.D.4 recogió. Se conservan
con su clasificación acreditada y **sin exclusiones**: no hay `audit.toml` ni `deny.toml` que
los silencie.

| Dependencia | Aviso | Clasificación acreditada |
|---|---|---|
| `chrono` 0.4.45 | RUSTSEC-2026-0543 | `unmaintained` |
| `proc-macro-error` 1.0.4 | RUSTSEC-2024-0370 | `unmaintained` |
| `glib` 0.18.5 | RUSTSEC-2024-0429 | `unsound` |
| `pin-project-lite` 0.2.17 | — | **yanked** |

- Las tres primeras son de **categoría informativa** (mantenimiento y solidez), no de
  vulnerabilidad explotable: eso es lo que la documentación previa declara de ellas y lo que
  sostiene el `exit 0`. **El cuarto aviso es un *yank*, no una vulnerabilidad**: la versión fue
  retirada del índice de crates y sigue resolviendo porque ya está en `Cargo.lock`.
- **No se ha ejecutado una auditoría nueva para esta consolidación** y **no se ha tocado el
  lockfile**. La tabla anterior recoge lo ya registrado al cerrar C.1.D.4; no se reafirma su
  vigencia sobre `HEAD` sin comprobación.
- **No se afirma que ninguno de los cuatro sea inofensivo en perpetuo**: procede revisarlos
  junto con la actualización de dependencias, y esa es tarea de la **fase 9** (seguridad), no de
  esta consolidación.

### Deuda UX/UI registrada para 6.5.F (**en curso**)

Detectada durante la validación de 6.5.D.3. **No son bloqueantes para D.3** y **no se
implementan ahora**; pertenecen a la limpieza UX/UI de 6.5.F.

| Ref. | Contenido |
|---|---|
| **UX-01** | **Implementada y acreditada en F.1** (`af938c6`): cuadrícula adaptable, dimensiones uniformes y comportamiento conservado. VR-F1.1 8/8. |
| **UX-02** | Diferenciar las etiquetas de navegación que hoy muestran **dos botones «Volver» con destinos distintos**. Propuesta: **«Volver a la ficha»** y **«Volver al historial»**. Revisar casos equivalentes en **comparaciones y participantes**. |
| **UX-03** | Revisar la **accesibilidad de la navegación de retorno** en **detalles largos de comparaciones**. Se ha planteado una **navegación compacta persistente**, pero su **diseño definitivo no está aprobado**. |
| **UX-04** | **Implementada y acreditada en F.1** (`af938c6`): «Eliminar todos los perfiles», confirmación y protecciones intactas. VR-F1.2 5/5. |
| **UX-05** | **Rediseño visual de Perfiles**: explorar una **cuadrícula adaptable** con carátulas similares a **Mi biblioteca**, con el **nombre del juego** y el **número de perfiles guardados** debajo de la carátula (singular y plural adecuados). Priorizar la **reutilización de componentes visuales existentes**; estudiar un **menú contextual** para las acciones de gestión y mantener el acceso a los perfiles individuales. Conservar las funciones actuales de gestión, exportación y eliminación. Los **perfiles sin asociación** van en un grupo diferenciado, **sin inventar identidades ni asociaciones**. **El diseño detallado debe auditarse y aprobarse antes de implementar**; no se autorizan cambios en persistencia, identidad, Rust ni IPC para esta propuesta. **Implementada en F.4 (`522b567`); cerrada oficialmente (`5ad8129`).** |

### Deuda de dependencias (**antes de la distribución pública**)

Registrada durante 6.5.D.3. **No se actualiza ninguna dependencia ni se ejecuta `npm audit
fix`.** Pertenece a un **bloque específico de mantenimiento de dependencias antes de la
distribución pública (fase 10)**.

| Ref. | Contenido |
|---|---|
| **DEP-01** | **ABIERTA.** E.1/E.3 acreditaron `NODE_ENV=production` y `omit=dev` como causa de la discrepancia de alcance (seis paquetes incluyendo desarrollo). F.4/F.4.A: ocho paquetes de desarrollo (cinco críticos, tres moderados), mismos 16 GHSA, dos registros indirectos adicionales; producción cero. Causa exacta de la variación 6→8 no acreditada. Procedimiento corregido en `f9ba39e`; dependencias sin corregir. |
| **DEP-02** | **`glib` 0.18.5** — aviso **`unsound`** `RUSTSEC-2024-0429`. **ABIERTA.** |
| **DEP-03** | **`chrono`** y **`proc-macro-error`** — avisos de **falta de mantenimiento** (`RUSTSEC-2026-0543`, `RUSTSEC-2024-0370`). **ABIERTA.** |
| **DEP-04** | **ABIERTA.** Cinco versiones retiradas: `field-offset` 0.3.6, `pin-project-lite` 0.2.17, `serde`, `serde_core`, `serde_derive` 1.0.229. Motivos no acreditados. |

#### DEP-01 — histórico de la discrepancia (no declarar resuelta)

Durante la validación integral de **6.5.D.3.10** se observó:

- El registro **`02-npm-ci-cache-alt.log`** vuelve a informar de las **seis vulnerabilidades**.
- El registro **`07-npm-audit-completo.log`**, posterior, informa de **cero**.

**En aquella intervención la discrepancia no estaba explicada y no hubo cambios de lockfiles.** El auditor ha comprobado
ambos registros. **DEP-01 no se declara resuelta**: queda registrada como deuda abierta cuya
causa debe determinarse en el bloque de dependencias.

**Reproducida en la validación integral de E.0 (2026-12-13), sobre `e733803`:**

- `npm ci --include=dev`: **seis vulnerabilidades notificadas** —**dos moderadas, una alta y
tres críticas**.
- `npm audit --omit=dev`: **cero**.
- `npm audit` sin parámetros: **cero**.

**Precaución de lectura:** el entorno de ejecución tenía `NODE_ENV=production`, por lo que **no
está acreditado que `npm audit` sin parámetros incluyera las dependencias de desarrollo**. La
ausencia de notificaciones en esa ejecución **no demuestra** por sí sola que el árbol de
desarrollo esté libre de las seis vulnerabilidades.

**En aquella intervención no se había acreditado la causa de la discrepancia.** **No se declara que las seis
vulnerabilidades sean falsos positivos** ni que las dependencias estén **libres de riesgos**.
**DEP-01 permanece ABIERTA** y debe resolverse antes de la distribución pública.
**Conexión con INC-01:** el diagnóstico adicional de esta discrepancia provocó la modificación
no autorizada de `package-lock.json` descrita en §Incidencias de procedimiento de E.0; el
lockfile fue **restaurado por el propietario** a su SHA-256 original.

### Otras

- `revision_motor` de la instantánea es `null`: el motor no publica una revisión estable.
- **`shaders.rs` conserva un lector VDF independiente** (y su propio `steam_roots()`),
  duplicando lo que `steam.rs` ya resuelve. **No se amplía ahora el alcance**: unificarlo es
  una refactorización fuera de E.0 y debe hacerse con pruebas propias. Registrado durante
  F19.3.
- **Prueba de Heronite que modifica `HOME`**: provoca inestabilidad **preexistente** en las
  suites de `launchers::` (carrera sobre la variable de entorno global). Comunicada durante
  F19.3; **no causada por F19.2/F19.3**. Pendiente de revisar: o se aísla la variable por
  prueba, o se serializa.

### Limitación de detección simultánea (Eslabong / Tattoo Tycoon)

**Incidencia independiente, sin causa demostrada. No confundir con F19.1 ni atribuirla a
F19.x sin evidencia.** No bloquea la siguiente intervención.

La detección **simultánea** de **Eslabong (Heronite)** y **Tattoo Tycoon (Heroic)** es
incompleta en **ambos órdenes**. No se declara resuelta, no se reabre sin una **captura nueva
del diagnóstico**, y **no se le atribuye causa** mientras esta no se demuestre.

## Limitaciones conocidas

- `revision_motor` de la instantánea es `null`: el motor no publica una revisión estable.
- `ejecucion_verificada` sigue siempre `null`: 5.3 observa el **proceso**, no el **efecto**
  de cada optimización. Observar Proton no prueba que FSR o NTSYNC entraran en acción.
- `driver` y versión de Proton no se registran cuando el CSV no los trae.
- Las métricas adicionales del CSV (temperaturas, potencias, VRAM, RAM, swap, RSS) se
  leen y clasifican, pero **no entran en las comparaciones**: eso es 5.4.
- El resumen de MangoHud se guarda pero no se usa para decidir nada.

## Referencias

- `docs/sesiones-de-ejecucion.md` — decisiones de la subfase 5.3 (observación, identidad, privacidad).
- `docs/mangohud-summary.md` — unidades, muestreo y metodología del summary (experimental).
- `tests/fixtures/mangohud/` — dos grabaciones reales con sus resúmenes.

## 5.3 — Captura temprana y evidencias de ejecución (implementada)

### Arquitectura

Tres piezas, con las dependencias en un solo sentido:

| Módulo | Responsabilidad | Sabe de |
|---|---|---|
| `sessions.rs` | Dominio: modelos, identidad del juego, asociación grabación↔sesión, ciclo de vida. Puro, sin E/S. | Nada del sistema |
| `proceso_linux.rs` | Adaptador `/proc`: implementa `ObservadorDeProcesos`. | Linux |
| `sessions_service.rs` | Servicio: hilo único del observador, sondeo adaptativo, persistencia con el cerrojo de 5.1, asociación al guardar. | Dominio y adaptador |
| `diagnostico_procesos.rs` | Volcado opcional de una pasada (`THORIAPP_DIAGNOSTICO_PROCESOS`). Apagado por defecto, sin entorno completo ni línea de comandos entera. | Dominio (solo lectura) |

El puerto `ObservadorDeProcesos` permite la implementación real y una simulada, y es lo que
hace medibles los escenarios que aquí no se pueden reproducir (Docker sin ver el anfitrión,
SteamAppId contradictorio, PID reutilizado).

### Decisiones

- **Una sola instancia**, un solo hilo (`OnceLock` + `start()` idempotente). No hay dos
  sondeos a la vez por construcción: el bucle duerme entre pasadas.
- **Independiente de la pantalla y del foco.** Arranca con la app y sigue con la ventana
  minimizada. No hay temporizador en React que lo gobierne.
- **Sondeo adaptativo**: 5 s buscando, 10 s siguiendo un juego, 30 s sin visibilidad, 0 s
  apagado. Si una pasada tarda más de un cuarto del intervalo, la espera se estira
  (`coste × 4`), así que el observador nunca puede comerse la CPU que está midiendo.
- **Desactivable** desde el pie de la barra lateral. Apagado no se hace ni una lectura de
  `/proc` (comprobado: `sessions.json` deja de reescribirse y el interruptor pasa a gris).
- **Identidad**: entorno del proceso > carpeta `steamapps/common` > coincidencia única por
  nombre (marcada como **inferida**). Varias coincidencias o `SteamAppId` ≠ `SteamGameId` ⇒
  ambigua, sin elegir. El juego abierto en la interfaz **no** es evidencia.
- **Asociación**: temporal (ventana del CSV dentro de la vida del proceso, ±60 s) **y** de
  identidad. Una grabación de hace un mes no se cuelga de un proceso de hoy aunque el juego
  se llame igual.
- **`sesion_id` es solo un enlace.** Todo lo interpretable está en la instantánea del
  benchmark: borrar sesiones no deja pruebas ilegibles, y borrar pruebas no rompe sesiones.
- **Privacidad**: lista blanca de cuatro variables (`SteamAppId`, `SteamGameId`,
  `SteamClientLaunch`, `PROTON_VERSION`), validadas antes de serializar. Se lee `environ`
  **solo** de los candidatos que pasan un filtro barato por nombre. Nunca `cmdline`.
- **`configuracion_inicial` se marca `posterior_al_arranque: true`**: el observador ve el
  proceso cuando ya lleva rato corriendo, así que no puede llamarlo «comando de arranque».

### Arreglo de identidad

`norm_nombre` no quitaba espacios ni guiones bajos: `7DaysToDie` no resolvía contra
`7 Days to Die` y la grabación se guardaba con AppID 0. Ahora la normalización es única
(`sessions::normalizar_nombre`) y, cuando varias coincidencias son posibles, gana la más
específica (`Palworld-Win64-Shipping` → `Palworld-Win64` sobre `Palworld`); si empatan, no
se elige.

### Medición del coste

- Una pasada completa sobre 68 entradas de `/proc`: **0,66 ms** (test `medir_el_coste_de_una_pasada`).
- En la app real: **1,6 ms por pasada** (se lee del pie de la barra lateral).
- Con 5 s de intervalo son ~0,03 % de un núcleo; con 10 s, la mitad.

### Limitaciones

- En Docker no se ve Steam del anfitrión: la sesión queda `sin_visibilidad` y la interfaz
  dice «No consta una ejecución observada», nunca «el juego no está corriendo».
- `revision_motor` sigue siendo `None`: el motor no publica revisión estable.
- No se afirma el efecto de ninguna optimización. Ver un proceso de Proton no demuestra que
  FSR, NTSYNC o MangoHud estuvieran activos.
- La prueba con un juego real de Steam está pendiente en CachyOS; aquí se han hecho con
  procesos simulados y con el observador simulado (indicado en cada test).

## Corrección de 5.3 — la detección que no detectaba

La primera prueba real del usuario en CachyOS **no pasó**: con Palworld abierto, la barra
lateral seguía diciendo «Buscando un juego · 2,3 ms por pasada» y la Prueba 14 no registraba
sesión ni AppID.

### Causa raíz

El puerto `ObservadorDeProcesos` exponía `buscar_proceso(nombre)`. Es decir, el observador
buscaba **un proceso Linux que se llamara como el juego**. Eso vale para un juego nativo y
falla para todos los de Proton:

| Dato real del equipo | Valor |
|---|---|
| `comm` | `GameThread` |
| `exe` | `…/compatibilitytools.d/proton-cachyos-slr/files/lib/wine/i386-unix/wine64-preloader` |
| `cmdline` | `S:\steamapps\common\Palworld\Pal\Binaries\Win64\Palworld-Win64-Shipping.exe Pal -dx12` |
| Entorno | `SteamAppId=1623730`, `SteamGameId=1623730`, `SteamClientLaunch=1`, **sin** `PROTON_VERSION` |

Ninguno de esos datos contiene el nombre «Palworld» en el sitio donde se buscaba, y el módulo
además **no leía `cmdline`** (lo decía explícitamente: «nunca `cmdline`»). Había tres defectos
encadenados:

1. **Se filtraba antes de leer la evidencia.** `parece_juego` descartaba por el ejecutable
   (`/usr/bin/…`, `/usr/lib/…`) **antes** de mirar la línea de comandos. Un proceso con ruta
   de juego en sus argumentos se perdía por su `exe`.
2. **El escaneo dependía de la pista.** Sin pista fijada, `paso()` no miraba `/proc`.
3. **Se exigía una coincidencia de nombre** que un juego de Proton no puede dar.

Además la lista de descartes contenía `sleep`, `python3` y `reaper` como nombres, lo que
mezclaba «auxiliar» con «proceso del sistema», y el guard de duplicados releía el fichero,
donde la sesión recién creada aún no estaba: **una sesión duplicada por pasada**.

### Detección actual

`evidencia_proceso.rs` (nuevo, funciones puras) reúne la evidencia y `proceso_linux.rs`
recorre `/proc` una vez por pasada, agrupando:

| Evidencia | Peso |
|---|---|
| `SteamAppId` = `SteamGameId` | identifica el AppID |
| `SteamLaunch AppId=` en `args` | misma fuerza que el entorno |
| Ejecutable Windows (`.exe`) en `cmdline` | nombre del juego |
| Ruta Proton (`compatibilitytools.d`, `proton_*`) | marca `bajo_proton` |
| `steamapps/common/<dir>` | nombre desde la ruta |
| Jerarquía de procesos (`ppid`) | agrupa una sesión por juego |

Ninguna coincidencia aislada basta: hacen falta al menos una evidencia de identidad (AppID) o
una de nombre **y** que el proceso no sea un auxiliar conocido (`wineserver`, `winedevice`,
`steamwebhelper`, `reaper`, `python3`…). Con dos AppID distintos no se elige; queda ambigua.
De la línea de comandos **solo** se extrae el nombre del ejecutable y el AppID: no se guarda
ni se registra el texto completo, y menos sus opciones.

### Verificación en ejecución (no solo tests)

Capturas en `/tmp` no forman parte del repositorio; lo comprobado:

| Escenario | Resultado |
|---|---|
| `comm=GameThread`, exe `wine64-preloader` en `proton-cachyos-slr`, ruta Windows, AppID en entorno | **1 sesión, AppID 1623730**, nombre `Palworld-Win64-Shipping`, `bajo_proton: true` |
| Tres pasadas seguidas | **1 sesión**, sin duplicados |
| Cerrar el proceso | sesión **`terminada`** con hora de cierre, no borrada |
| Contenedor sin visibilidad | `sin_visibilidad`, interfaz «No consta una ejecución observada» |

Interruptor «Observar procesos», medido sobre píxeles:

| Estado | Carril (x) | Círculo (x) | ¿Dentro? |
|---|---|---|---|
| Activado | 26 → 67 | 50 → 63 | sí (4 px de margen) |
| Desactivado | 6 → 47 | 10 → 23 | sí |

Antes el círculo se salía: el carril medía 36 px y el desplazamiento era de 18 px con un
círculo de 16 px. Ahora reutiliza el patrón de `OptimizeTab` (`h-6 w-11`, `translate-x-1` /
`translate-x-6`), sin tocar el resto de la barra lateral.

### Archivos

| Archivo | Cambio |
|---|---|
| `src-tauri/src/evidencia_proceso.rs` | **Nuevo.** Argumentos, rutas (Windows y Linux), auxiliares, agrupación, elección de principal. |
| `src-tauri/src/fixtures_procesos.rs` | **Nuevo.** Procesos reales del usuario y escenarios derivados. |
| `src-tauri/src/proceso_linux.rs` | `escanear()` completo, orden de filtros corregido, `escanear_desde` para pruebas. |
| `src-tauri/src/sessions.rs` | `RasgosDeProceso` ampliado, `EscaneoDeProcesos`, `GrupoDeProcesos`, puerto nuevo. |
| `src-tauri/src/sessions_service.rs` | `paso()` sin depender de la pista, `sesion_de_grupo`, guard de duplicados en memoria, observador inyectable. |
| `src/components/Sidebar.tsx` | Interruptor con la geometría correcta. |
| `src/components/Sidebar.test.tsx` | **Nuevo.** Regresión visual del interruptor. |
| `src/App.tsx` | La configuración vigente se manda al observador al cambiar comando o perfil. |
| `src/hooks/useBenchmarks.ts` | Fija la pista del juego al analizar una grabación. |

### Pruebas

| Grupo | Qué cubre |
|---|---|
| `proceso_linux::pruebas_de_regresion` (10) | Palworld/Proton, nativo, dos juegos a la vez, AppID contradictorio, contenedor, `wineserver` suelto, orden de filtros, que no salga texto personal |
| `sessions_service::aceptacion_53` (11) | Sesión única con AppID, sin duplicados, evidencia de Proton, sesión tras cerrar, asociación por identidad y tiempo, degradación en contenedor, escaneo vacío |
| `sessions_service::tests` (regresión) | Que la interfaz lea el mismo estado que decidió la pasada (`Observando` con AppID), no uno recalculado |
| `diagnostico_procesos::pruebas` (4) | Apagado sin variable, JSON con nulos explícitos, escapado de comillas y saltos, y que no se vuelca el entorno completo |
| `Sidebar.test.tsx` (6) | Geometría del interruptor en ambos estados, aviso con el valor nuevo, estado en palabras |

Totales: **733 Rust** (1 ignorado) + **1016 TS**; `tsc` limpio; `clippy` sin avisos nuevos.

### Lo que estas pruebas **no** demuestran

- Son procesos reales del usuario procesados por código simulado, más un proceso local que
  imita la forma exacta (`comm`, `exe` en `compatibilitytools.d`, ruta Windows, entorno de
  Steam). **No sustituyen** a probar con Steam y un juego real.
- No se ha podido leer `/proc` de un Steam real desde este entorno (Docker no ve el anfitrión
  y no se ha pedido acceso privilegiado).
- No se afirma que ninguna optimización surtiera efecto: ver un proceso de Proton no dice qué
  ajustes estaban activos.

### Prueba pendiente del usuario (CachyOS)

1. Abrir Palworld desde Steam → el pie debe decir **«Juego a la vista»** en ≤5 s.
2. Grabar con MangoHud, cerrar el juego, analizar el CSV → la ficha debe mostrar ejecutable y
   ventana de la sesión, y el AppID debe ser **1623730**.
3. Repetir con **7 Days to Die** (nativo) → sin AppID 0.
4. Cambiar de perfil con el juego corriendo → la prueba debe reflejar la configuración de la
   sesión, no la del momento de analizar.

## Cuarta corrección de 5.3 — el observador se encendía solo y no decía qué juego

Dos fallos reportados en la tercera prueba real, con causa distinta.

### 1. El observador se activaba al arrancar

**Causa**: `arrancar()` ejecutaba `self.estado.activo.store(true, …)` sin condición. No
existía persistencia alguna: `fijar_activo` solo cambiaba un `AtomicBool` en memoria, así que
la preferencia moría al cerrar. En React, además, el interruptor arrancaba en
`useState(observador?.activo ?? true)`: la primera pintura lo enseñaba encendido antes de
que llegara el estado real.

**Corrección**:
- `SesionesData.observador_activo: Option<bool>` con `serde(default)`. `None` (instalación
  nueva) = **desactivado**: ante la duda no se mira `/proc`.
- `fijar_activo` persiste la preferencia en el mismo archivo de sesiones, sin segundo
  almacén, y no reescribe si no cambió.
- `hidratar_preferencia()` lee la preferencia guardada y se llama **antes** de `arrancar()`
  en el setup de `main.rs`. Si no puede leer, queda apagado.
- `arrancar()` ya no fuerza nada: solo crea el hilo.
- En React el valor inicial pasa a `false`. Ninguna ruta de React (navegar, seleccionar
  juego, cargar perfil, analizar benchmark) escribe la preferencia: solo el interruptor, y
  llamando al comando. **Rust es la única fuente de verdad.**

### 2. «Juego a la vista» en vez del nombre

**Causa**: `EstadoDelObservador::Observando` llevaba `appid`, pero `main.rs` lo descartaba
con `..` y el IPC no tenía dónde poner un nombre. `textoEstado()` devolvía etiquetas
genéricas. Además el bucle de `paso()` asignaba `estado` por cada grupo, así que con varios
juegos solo sobrevivía el último.

**Corrección**:
- `Observando { juegos: Vec<JuegoObservado> }`, con `clave`, `appid` y `nombre`.
- `IdentidadDeSesion.nombre_comercial: Option<String>`, resuelto por AppID contra la
  biblioteca de Steam. Es el **único** nombre que la interfaz puede enseñar. Si el AppID no
  consta, queda `None` y se dice «identidad desconocida»; nunca se cae al ejecutable, al
  envoltorio ni al runtime.
- Los juegos se reúnen en `vivos` y el estado se fija **una sola vez** al final de la
  pasada: con dos juegos se dicen los dos.
- `EstadoObservador` (IPC) gana `juegos`. React no deduce nada.
- `textoEstado()` cubre los estados pedidos: «Observador desactivado», «Buscando un juego…»,
  «`NOMBRE` en ejecución», «Varios juegos en ejecución: …», «Juego detectado · Identidad
  desconocida», «Sin visibilidad de procesos».
- Los milisegundos por pasada salen de la barra lateral. Siguen en el IPC como dato técnico.

### Pruebas nuevas

Rust (7): instalación nueva apagada; reinicio desactivado sigue desactivado; reinicio
activado sigue activado; desactivado no sondea ni con un juego delante; el estado lleva el
nombre comercial y no el del ejecutable/envoltorio/runtime; el estado sigue al cambio de
juego; con varios juegos se llevan todos.
TypeScript (10): los seis estados diferenciados, que «desactivado» ≠ «sin visibilidad», que
arranca apagado sin datos del backend, que refleja lo que diga Rust, y que no enseña los ms
de forma permanente.

### Verificación real (contenedor, Xvfb)

1. Instalación sin preferencia → interruptor apagado (`#353D4D`), «Observador desactivado»,
   `/proc` sin tocar: el archivo de diagnóstico no llegó a crearse.
2. Clic real → verde `#38C9A3`, `observador_activo: true` guardado en `sessions.json`.
3. Reinicio → arranca activado y **sí** escanea (22 líneas de diagnóstico).
4. Clic para desactivar, reinicio → arranca **apagado**, cero escaneos en 60 s, diag sin crear.

**Límite, dicho tal cual**: en este contenedor `/proc` casi no muestra procesos de juego, así
que la identificación por nombre se comprobó con las fixtures y las pruebas, no con un juego
real lanzado. Falta la prueba del usuario en CachyOS.

## Tercera corrección de 5.3 — identidad, envoltorios y captura

La prueba real 15 de CachyOS confirmó lo que ya funcionaba («Juego a la vista», grabación
asociada a una sesión, `SteamAppId`/`SteamGameId` a 1623730) y destapó tres fallos más.
Ninguno era de detección: los tres estaban **después** de detectar bien.

### 1. «AppID desconocido» con el AppID guardado al lado

El encabezado de la configuración registrada decía «AppID desconocido» mientras la sesión
asociada tenía el AppID 1623730. Causa, en `benchmarks.rs`:

- `construir_snapshot()` solo miraba el benchmark y el contexto de la interfaz. **Nunca
  consultaba la sesión**, que es donde vive el AppID observado.
- Y había un fallo de **orden**: `benchmark.snapshot = Some(construir_snapshot(...))` se
  ejecutaba **antes** de `atribuir_a_sesion()`. Aunque la función hubiera querido leer la
  sesión, en ese momento todavía no existía.

Corrección: la sesión se asocia **antes** de construir la instantánea, y el AppID se
resuelve en un único sitio (`resolver_appid`) con su procedencia. El orden de mando es
benchmark → sesión (solo si es observación directa) → contexto de la interfaz, y nunca se
pisa el AppID propio de la prueba. La interfaz añade `appid_procedencia` y escribe
«AppID 1623730 (observado en el proceso)» o «(inferido por nombre)». Un AppID sin evidencia
directa sigue siendo `None`: no se convierte una inferencia en certeza.

### 2. «Se vio el juego en ejecución (systemd-inhibit)»

La sesión presentaba como ejecutable del juego al **envoltorio** que lo lanzó. Dos causas
encadenadas:

- `systemd-inhibit` no estaba clasificado como lanzador. Hereda `SteamAppId`/`SteamGameId`
  del árbol de Steam, así que puntuaba como el juego.
- Y lo más grave: `agrupar_por_padre()` agrupaba por **padre inmediato**. En una cadena real
  (`reaper → systemd-inhibit → preloader → juego`) cada eslabón caía en un grupo distinto,
  así que el envoltorio abría **su propia sesión**. De ahí que apareciera como «el juego».

Corrección: se agrupa por la **raíz de la cadena de lanzamiento** (`raiz_conocida`), de modo
que juego y envoltorios quedan juntos, y se añade `es_lanzador()` (`systemd-inhibit`,
`gamemoderun`, `mangohud`, `env`…) que resta peso al elegir el proceso representativo. La
evidencia del envoltorio **no se borra**: sigue contando para el AppID y para Proton. No hay
ninguna excepción para Palworld.

Efecto lateral detectado por la prueba: con la agrupación antigua, un lanzamiento envuelto
producía **dos** grupos (el wrapper y el juego). Ahora produce uno.

### 3. «Configuración capturada después de terminar la grabación»

Era correcto por diseño mientras no existiera configuración observada, pero se seguía
afirmando aunque la sesión hubiera guardado `configuracion_inicial` **durante** la
observación, antes de arrancar el juego. `posterior_a_la_grabacion` estaba fijado a `true`.

Corrección: se decide comparando la fecha de esa foto con el instante de captura. Si la foto
es anterior, la configuración **no** es posterior a la grabación. Sin sesión se mantiene
`true`, que es lo honesto: no hay nada que afirmar.

### Verificación

- Rust: **726 pruebas** (antes 719); `clippy --bins` sin avisos nuevos (queda el conocido
  `save_benchmark` 9/7, idéntico en `HEAD`).
- TypeScript: **1006 pruebas** (antes 1003), `tsc` limpio.
- Pruebas de regresión nuevas, todas nacidas de un fallo real: la cabecera no pierde el
  AppID observado, un AppID inferido no se presenta como observado, la sesión no pisa el
  AppID de la prueba, la foto del arranque no es «posterior», y el envoltorio no se presenta
  como el juego.
- Prueba real en el contenedor con el árbol de Steam reproducido (`systemd-inhibit` padre,
  preloader de Proton hijo, `SteamAppId=1623730`): **un solo grupo**, representativo el
  proceso del juego, AppID 1623730, y la barra lateral diciendo «Juego a la vista».

### Límites, dichos tal cual

No se puede reproducir Steam de verdad dentro del contenedor: `systemd-inhibit` no arranca
sin dbus, y no hay `/proc` de un juego real. Lo verificado aquí es la **forma** del árbol de
procesos, no la ejecución de Palworld. La comprobación definitiva sigue siendo la del equipo
del usuario.

## Segunda corrección de 5.3 — el estado no llegaba a la pantalla

La segunda prueba real en CachyOS volvió a fallar **con la detección ya corregida**: la barra
lateral seguía diciendo «Buscando un juego · 2,3 ms por pasada» con Palworld abierto.

### Cómo se localizó (medición, no suposición)

En lugar de volver a leer el código a ojo se añadió un **modo de diagnóstico** opcional y se
ejecutó contra un proceso con la misma forma real que el del usuario (`comm=Palworld-Win64`,
ruta Windows en `cmdline`, `SteamAppId=1623730` en el entorno, mismo UID que la aplicación).
El propio proyecto traía dos binarios de compilación desfasados, así que antes se comprobó que
el binario en ejecución contenía el código nuevo.

El diagnóstico mostró la contradicción en una línea:

```
grupo pid=45865 -> sesion CREADA appid=Some(1623730) nombre=Some("Palworld-Win64-Shipping")
```

El backend **sí** identificaba el juego y **sí** creaba la sesión. La pantalla, no obstante,
decía «Buscando».

### Causa raíz

`estado_legible()` —lo único que la interfaz consulta— **nunca podía devolver `Observando`**:

```rust
// antes
pub fn estado_legible(&self) -> EstadoDelObservador {
    if !self.esta_activo() { return EstadoDelObservador::Apagado; }
    if hay_error { return EstadoDelObservador::SinVisibilidad; }
    EstadoDelObservador::Buscando        // ← siempre
}
```

`paso()` calculaba el estado correcto, lo usaba para decidir la espera y **lo tiraba**. No
había ningún sitio donde se guardara, así que la consulta de la interfaz no tenía de dónde
leerlo más que deduciéndolo, y deducía «buscando». Se creaba la sesión, se guardaba con AppID
`1623730`, y el pie de la barra lateral seguía buscando para siempre.

Es un fallo de **una sola fuente de verdad**, el mismo tipo que el usuario proscribió del
resto del proyecto: el estado se calculaba en un sitio y se recalculaba en otro.

### Corrección

- `EstadoCompartido` gana `ultimo_estado: Mutex<Option<EstadoDelObservador>>`.
- `paso()` **publica** lo que ha decidido, y `estado_legible()` lo lee. Una sola fuente.
- Se publica también desde el bucle, para que un fallo de E/S no deje el estado congelado.

### Prueba de regresión

`el_estado_legible_refleja_lo_que_decidio_la_ultima_pasada` fija la propiedad que faltaba:
tras una pasada con el escenario de Palworld, la lectura de la interfaz tiene que decir
`Observando { appid: Some(1623730) }`. **Esa prueba falla con el código anterior**, que es lo
que le da valor.

La suite no lo detectó antes porque todas las pruebas miraban lo que devolvía `paso()`, no lo
que leía la interfaz: se probaba la mitad del camino.

### Verificación en ejecución

| Paso | Resultado |
|---|---|
| Backend: sesión creada | `ses_2221039`, `evidencia_proceso: observada`, `appid: 1623730` |
| Backend: estado publicado | diagnóstico `paso-ya-observando`, clave `45865@…` |
| Interfaz (medido por OCR sobre píxeles) | **«Juego a la vista · 2,3 ms por pasada»** |

## Modo de diagnóstico del observador

Existe porque una función que falló dos veces en un equipo real no se arregla adivinando.

### Activación

Solo con una variable de entorno; sin ella **no hace nada** (ni una lectura extra):

```bash
THORIAPP_DIAGNOSTICO_PROCESOS=/ruta/diagnostico.jsonl thoriapp
```

Escribe **una línea JSON por pasada**, añadiendo al final. Apagado por defecto, sin ruido en
la interfaz y sin cambios permanentes.

### Qué revela

| Campo | Qué responde |
|---|---|
| `procesos_vistos` | cuántas entradas de `/proc` se miraron |
| `inaccesibles` | cuántas no se pudieron leer (permisos, otro usuario) |
| `sin_visibilidad` | si no se puede ver nada (contenedor) |
| `candidatos[]` | `pid`, `comm`, ejecutable, ruta del juego, `SteamAppId`, `SteamGameId`, `AppId=` de argumentos, `bajo_proton` |
| `descartes[]` | **el motivo exacto** de cada descarte |
| `sesiones[]` | si cada grupo produjo sesión creada o rechazada, y por qué |
| `nota` | en qué rama se tomó la decisión (`escaneo`, `paso`, `paso-sin-grupos`, `paso-ya-observando`) |

Un descarte con `TENÍA EVIDENCIA pero el filtro lo descartó` señala directamente el fallo que
importa: un proceso con AppID o con `.exe` de juego que aun así no abre sesión.

### Qué **no** registra

- Nunca el entorno completo: solo las cuatro variables de la lista blanca de producción.
- Nunca la línea de comandos completa: solo el nombre del ejecutable y el `AppId` numérico.
- No pide root, no relaja ningún filtro, no tiene casos particulares para ningún juego.

### Uso para la próxima prueba real

```bash
THORIAPP_DIAGNOSTICO_PROCESOS=$HOME/thoriapp-diagnostico.jsonl thoriapp
# abrir el juego, esperar unos segundos, cerrar la app
```

Con el fichero resultante se sabe, sin adivinar, si el problema está en lo que `/proc` ofrece,
en el filtro, en la identificación o en lo que se publica hacia la interfaz.

## Auditoría de 5.3 — hallazgos verificados

Sondeos hechos en este equipo; lo que sigue es evidencia, no suposición.

### Capacidades actuales

- **Thoriapp no lanza juegos y no observa procesos.** No hay ningún `Command::new` que
  ejecute Steam ni el juego, y en todo el código no se lee `/proc/<pid>` de terceros
  (solo `/proc/self` y `/proc/cpuinfo|meminfo`). No existe concepto de «juego abierto».
- La captura es **tardía por diseño**: `captureSetup()` se llama al detectar el
  `_summary.csv` (`useLogWatcher.ts`), que MangoHud escribe al **cerrar** la grabación.
- El AppID se resuelve por nombre contra `scan_library()` con exigencia de prefijo y
  único candidato (`steam_launch::appid_por_nombre`).

### Bug encontrado: 7 Days to Die no resuelve su AppID

`norm_nombre` no quita espacios ni guiones bajos, así que:

```text
appid_por_nombre("7DaysToDie")         -> None      (biblioteca tiene "7 Days to Die")
appid_por_nombre("7 Days to Die")      -> Some(251570)
```

Reproducido con la biblioteca real instalada. Es un fallo de identidad, no de permisos.
Queda a la espera de aprobación arreglarlo (ver decisión 3 de la auditoría).

### Qué se puede observar de verdad (verificado aquí)

| Fuente | Resultado real |
|---|---|
| `/proc/<pid>/comm`, `exe`, `cmdline`, `stat` | Legibles si es **el mismo usuario** |
| `/proc/<pid>/environ` | Legible mismo usuario; **contiene credenciales** (se vio `NVIDIA_API_KEY`) |
| `/proc/<pid>/environ` de otro usuario / PID 1 | `Permission denied` |
| Herencia de `SteamAppId`/`SteamGameId` a procesos hijos | Confirmado que sí |
| `PPID` para reconstruir el árbol | Disponible en `/proc/<pid>/stat` campo 4 |
| `starttime` (campo 22) y `btime` de `/proc/stat` | Permiten datar el arranque del proceso |
| Steam corriendo en el **host** desde Docker | **Invisible**: solo 7 PIDs visibles, namespace propio |
| Carpeta del juego instalado | Existe pero **vacía** (sin ejecutable) en este entorno |
| `StateFlags` del `appmanifest` | `4` = instalado; no indica «en ejecución» |
| Coste de una pasada de escaneo de `/proc` | ~6 ms con 7 procesos (escala lineal) |

### Implicaciones

- En Docker, cualquier detección de proceso de Steam dará «no hay nada», y eso **no**
  significa que el usuario no esté jugando. Debe tratarse como *sin evidencia*, nunca
  como *no verificado*.
- Leer `environ` exige una **lista blanca** explícita; nunca volcarlo.

### Pendiente para fase 6 (anotado, no implementado)

- Formulario de benchmarks demasiado alto; «Analizar y guardar» poco accesible.
- Aprovechar mejor el espacio horizontal.
- RAM con precisión razonable (31,3 GiB en vez de 31.258648 GiB).
- Revisar etiqueta «Planificador de CPU»: `performance` es el **gobernador de frecuencia**.
- Pendiente de comprobación visual por el usuario: resumen original de MangoHud en la UI.
- **Falsa diferencia de hardware por nombres distintos de la misma GPU**: la misma tarjeta
  puede aparecer con dos cadenas (`AMD Radeon RX 6600` / `RADV NAVI23`) y leerse como un
  cambio de equipo entre pruebas. Normalizar sin inventar modelo.
- **Exceso de decimales** en RAM y métricas (`31.258648` en vez de `31,3`). Es el mismo
  punto de la fase 6, pero afecta también a las comparaciones, no solo al dibujo.
- **Uso incorrecto de «frames»** para muestras periódicas: MangoHud muestrea a intervalos, y
  una muestra no es un fotograma. Corregir el término en la interfaz y en las etiquetas.
- **Diagnóstico de shaders demasiado categórico**: se afirma la causa sin evidencia
  suficiente; debe presentarse como hipótesis cuando no la haya.
- **Ruido visual y contraste insuficiente**, ya anotado para la fase 6.

## Quinta corrección de 5.3 — el envoltorio seguía ganando y la configuración no era la del arranque

Viene de una validación real con **Deskrawl** (AppID 4623570, Prueba 2). Cuatro puntos, todos
defectos de verdad. Lo confirmado antes (AppID con procedencia, asociación benchmark-sesión,
detección de Proton, funcionar con un juego distinto de Palworld) sigue bien.

### 1. El proceso representativo era `srt-bwrap`

`elegir_principal` repartía puntos con números sueltos y listas de nombres (`LANZADORES`,
`AUXILIARES`). Cada envoltorio nuevo exigía una excepción: `systemd-inhibit` ayer,
`srt-bwrap` hoy. No escala, y el usuario lo dijo con razón: no quiere una lista interminable.

Se sustituye por **papeles** deducidos del árbol (`PapelEnElLanzamiento`): `EjecutableDelJuego`,
`Envoltorio`, `Ancla`, `Auxiliar`. Solo un `EjecutableDelJuego` puede representar al grupo; si
no hay ninguno, se declara **identidad desconocida**.

Tres cosas que costaron encontrar y quedan documentadas para no repetirlas:

- Un envoltorio **también** menciona el `.exe` (lo pasa como argumento), así que mirar la línea
  de comandos lo ascendía a juego. Manda la estructura: si tiene hijos que ejecutan el juego,
  él no lo ejecuta.
- `UnityCrashHandler64.exe` vive **dentro** de `steamapps/common/Deskrawl`. La carpeta no
  basta: se exige que el nombre del `.exe` coincida con la carpeta (con sufijos de plataforma
  tipo `-Win64-Shipping`, no una lista de juegos).
- Los tests de fixture usaban una extracción **propia** de la evidencia, más laxa que la de
  producción. Por eso daban por bueno un comportamiento que en el equipo real elegía mal. Ahora
  comparten la misma regla.

`LANZADORES` y `es_lanzador` se eliminan: ya no hay lista de envoltorios.

### 2. Evidencias repetidas

La evidencia se acumulaba por miembro: «corre bajo Proton» salía cuatro veces y «ejecuta
Deskrawl» dos. `nombres.dedup()` solo quitaba duplicados **adyacentes**. Ahora se deduplican
`evidencia` y `nombres` conservando el orden, sin tocar `miembros` (los datos originales).

### 3. La configuración no era la del arranque

La sesión empezó a las 14:16:01 y su configuración figuraba capturada a las 14:20:30. La marca
`posterior_al_arranque` **ya venía bien del backend, pero ningún componente la mostraba**. Se
arregla en la representación: `InstantaneaCard` avisa de que se capturó después del arranque y
dice cuándo empezó la sesión. No se crea un segundo estado.

### 4. Historial y comparaciones podían mezclar juegos

`compare_benchmarks` calculaba todo y añadía un aviso diciendo que la comparación «no es
válida», pero **devolvía el resultado igual**. Y `juego_coincide` caía al nombre cuando faltaba
un AppID.

Ahora hay una sola regla con dos usos explícitos: el **historial** admite el nombre cuando la
grabación antigua no tiene AppID (descartarla escondería pruebas reales); la **comparación** es
estricta y devuelve error si un lado tiene AppID y el otro no.

### Pruebas

- **Rust**: 743 pasan, 1 ignorada. Nuevas: papel del envoltorio, identidad desconocida sin
  ejecutable, evidencia sin repetir, nombres sin repetir, wrapper no representativo, y 6 sobre
  identidad de juego y rechazo de comparaciones entre juegos distintos.
- **TS**: 1018 pasan (75 ficheros). Nuevas: aviso de configuración posterior al arranque y
  ausencia del aviso cuando la marca es falsa.
- `tsc --noEmit` limpio. `clippy --bins` solo el aviso preexistente de `save_benchmark`
  (9/7 argumentos, idéntico a `HEAD`).

### Verificación real (Xvfb, clics con `xdotool`)

1. Sin preferencia guardada → arranca **apagado** (`#353D4D`, «Observador desactivado»),
   **0 líneas** de diagnóstico: cero lecturas de `/proc`.
2. Clic real → activo (`#38C9A3`), persiste `observador_activo: true`.
3. Juego simulado en `steamapps/common/Deskrawl` → sesión con AppID 4623570
   (`entorno_del_proceso`), proceso representativo `Deskrawl` y no un envoltorio, evidencia
   **sin repetir**, `configuracion_inicial.posterior_al_arranque = true`.
4. Clic para apagar → `observador_activo: false`; reinicio → arranca apagado, **0 líneas** de
   diagnóstico en 50 s.

**Límite dicho tal cual**: aquí no hay biblioteca de Steam, así que el nombre comercial sale
`null` y la interfaz muestra «Juego detectado · Identidad desconocida». Es el comportamiento
correcto (no se inventa el nombre), pero el nombre real solo puede comprobarlo el usuario en su
equipo.

## Complemento final de 5.3 — aislamiento de benchmarks y seguridad del borrado

Requisito aportado después, con capturas reales: «Historial de este juego» contenía **siete
pruebas, dos de Deskrawl y cinco de Palworld**. Se auditó primero lo existente y solo se
corrigió lo que seguía mal.

### Lo que ya estaba bien (sin tocar)

- **Lectura filtrada en el backend**: `load_benchmarks_for_game` filtra por `juego_coincide` y
  la vista pide esa ruta cuando hay juego abierto (`useBenchmarks`).
- **Una sola regla de identidad** en todo el módulo (`coinciden_por_identidad`), compartida por
  historial y comparación. Viene de la quinta corrección.
- **Comparaciones directas** de juegos distintos: ya se rechazaban con error.
- **La comparación automática** toma las dos últimas **del juego filtrado**, no del archivo.
- **Texto de confirmación** del borrado: ya decía «de este juego. Los demás juegos no se
  tocan», y su `shown.length` es exactamente lo que la vista enseña.
- **Las pruebas antiguas sin AppID** se conservan; no se les asigna identidad deducida.

### Lo corregido

1. **Las comparaciones guardadas sobrevivían a sus pruebas.** `delete_benchmarks_for_game` y
   `delete_all_benchmarks` borraban pruebas y dejaban en disco informes que citan datos que ya
   no existen. Ahora se purgan por `id` de `baseline`/`test` (`purgar_comparaciones_por_benchmarks`).
   El alcance se calcula **una vez** (`ids_a_borrar_del_juego`) y esa misma lista se usa para
   borrar y para purgar, de forma que no pueden discrepar.

2. **Riesgo de interbloqueo** introducido al purgar: se tomaban `CERROJO_BENCHMARKS` y
   `CERROJO_COMPARACIONES` a la vez. Ahora el primero se suelta al salir de su bloque.

3. **La interfaz no se enteraba de la purga.** Aunque el backend borrara las comparaciones,
   «Mis pruebas» seguía enseñándolas en memoria. Ahora se emite `COMPARISONS_CHANGED_EVENT`
   tras borrar; solo si de verdad se borró algo (avisar cuando no cambió nada es desinformar).

### Limitación detectada y NO corregida (fuera de alcance)

Las pruebas sin AppID forman una clave de recorte (`name:…`) **distinta** de la de su juego
con AppID. Consecuencia: el límite de 10 pruebas se aplica por separado, y una prueba antigua
solo se encuentra por nombre si el nombre guardado coincide con el comercial. El import ya
quita sufijos tipo `-Win64-Shipping`, así que en la práctica coincide, pero **no se unifican**
las dos claves. Unificarlas cambia el recorte del histórico y eso exige decisión explícita.

### Pruebas

- **Rust**: 752 pasan, 1 ignorada. Nuevo módulo `pruebas_aislamiento` (9 tests) con el conjunto
  mixto pedido: 2 de Deskrawl, 5 de Palworld, una antigua sin AppID y una con identidad
  contradictoria (nombre «Palworld», AppID de Deskrawl), más una comparación guardada de cada
  juego. Cubre historial, contadores, comparación directa, automática, por juego, alcance de
  borrado, identidad contradictoria y purga de comparaciones huérfanas.
- **TS**: 1020 pasan. Nuevos: aviso a comparaciones guardadas al borrar, y que **no** se avisa
  cuando no había nada que borrar.
- `tsc --noEmit` limpio; `clippy --bins` solo el aviso preexistente de `save_benchmark`.

### Documentación para la fase 6

Creado `docs/planificacion-fases.md` con la frontera 5.4 / fase 6, los requisitos de fase 6
(historial, navegación, asistente, simplificación de comparaciones, principios de UX) y las
reglas permanentes que un rediseño no puede romper. **Nada de ello está implementado.**

### Límites de validación

- Sin ficheros reales del usuario: el conjunto mixto es de fixture, no su `benchmarks.json`.
- El borrado no se ha probado contra su historial real de 7 pruebas; sí contra el conjunto
  mixto equivalente en Rust y con los 29 tests de `useBenchmarks` en TS.
- La purga de comparaciones no se ha podido verificar en la app real (no hay comparaciones
  guardadas en este entorno), solo por unidad.

## Cierre de 5.3 — alcance del historial de benchmarks

**Aclaración de alcance (del usuario).** La pestaña general de Benchmarks no está limitada a
un juego: enseña el historial de **todos** los juegos. El historial de un juego concreto vive
en la ficha de ese juego. Ambas vistas comparten almacenamiento, lógica de dominio y
servicios. Por tanto, ver tres pruebas de Deskrawl y cinco de Palworld juntas **no es un
defecto**.

### Auditoría: qué hacía ya cada vista

| Vista | Ruta de datos | Alcance real |
| --- | --- | --- |
| Pestaña general, sin juego abierto | `api.loadBenchmarks()` | **Todos** los juegos |
| Pestaña general, con juego abierto | `api.loadBenchmarksForGame()` | **Solo** ese juego |

`useBenchmarks` decide por `currentAppid`; el filtrado es del backend, no de React.

### Defectos corregidos

1. **Encabezado mentiroso.** Con 8 grabaciones de 2 juegos decía «Historial de este juego» y
   ofrecía «Borrar historial» como si fuera de uno. Ahora el alcance se deriva **una sola vez**
   (`alcance`) y lo consumen el título, el `title`, el texto del botón y la confirmación.
   - General: «Historial de todos los juegos» / «Borrar todo el historial».
   - Juego: «Historial de este juego» / «Borrar historial».
2. **Confirmación con alcance falso.** Decía siempre «Se eliminarán las N grabaciones de este
   juego. Los demás juegos no se tocan», también en la vista general. Ahora la general dice
   «…de los N juegos del historial. Se borrarán todas las pruebas guardadas».
3. **Borrado más amplio que lo prometido (el fallo serio).** El botón llamaba **siempre** a
   `deleteAllBenchmarks`, que vacía el archivo entero. Desde la ficha de un juego eso se
   llevaba por delante las pruebas de **todos los demás**, justo lo contrario de lo que la
   confirmación prometía. Ahora cada alcance usa su ruta: `deleteAllForGame` en la ficha,
   `deleteAllBenchmarks` en la general.

### `pv-adverb` como ejecutable representativo

No hizo falta tocarlo. La clasificación por `PapelEnElLanzamiento` es **estructural**
—«si tiene hijos que ejecutan el juego, él no lo ejecuta»— y no depende de ninguna lista de
nombres, así que `pv-adverb` cae por la misma regla que `srt-bwrap`. Se añadió
`otro_envoltorio_del_runtime_tampoco_es_el_juego`, que lo demuestra con una fixture donde no
existe ningún nombre conocido del runtime.

### Pruebas

- Rust: **753** pasan (1 ignorada). Nueva: `otro_envoltorio_del_runtime_tampoco_es_el_juego`.
- TS: **1024** pasan. Nuevas en `BenchmarksView.test.tsx` (alcance del historial): encabezado
  general, encabezado de juego, texto de confirmación y —la importante— que desde un juego se
  llama a `deleteBenchmarksForGame` y **no** a `deleteAllBenchmarks`.
- Verificado en la app real (Xvfb): con 8 grabaciones de 2 juegos, el encabezado dice
  «Historial de todos los juegos · 8», el botón «Borrar todo el historial» y la confirmación
  «Se eliminarán las 8 grabaciones de los 2 juegos». Se cerró sin borrar (8 intactas).

### Registrado para fase 6 (NO implementado)

En `docs/planificacion-fases.md`: centro general de benchmarks, historial en la ficha de cada
juego, selector de juegos, filtros/búsqueda/ordenación/checkboxes, componentes reutilizables
y acceso a comparaciones e informes desde ambas vistas sin duplicar datos.

### Límite de la validación

Los datos usados en la verificación real fueron **sembrados**, no las grabaciones auténticas
del usuario. La prueba sigue pendiente en CachyOS con su historial real.

## Ampliación del diagnóstico de 5.3 — topología real antes de corregir

Esta intervención **no corrige nada funcional**: amplía el diagnóstico opt-in, añade sus
pruebas y documenta lo auditado. Fase 5.3 sigue ABIERTA.

### Por qué

Las pruebas reales en CachyOS dieron duplicaciones (Eslabong ×3, Tattoo Tycoon ×3, Deskrawl
×2, Palworld ×2) con **854 pruebas en verde**. Al ejecutar el motor real contra los fixtures
existentes salían **un solo grupo** por juego (o ninguno): los fixtures **no reproducen** el
árbol real. Eso descarta que el problema sea falta de pruebas y obliga a mirar el equipo real.

### Defectos demostrados por los datos reales

| # | Defecto | Dónde |
|---|---|---|
| A | Un envoltorio (`pv-adverb`, `systemd-inhibit`) abre sesión | solo es representante quien tiene papel `EjecutableDelJuego`, y ese papel se calcula mirando **solo los procesos de su propio grupo** |
| B | Varios grupos para una misma ejecución | `agrupar_por_padre` sube por padres que estén en `validos`; `parece_juego` descarta `python3`, `wineserver`, `winedevice`… y, al faltar el eslabón, el hijo se vuelve raíz |
| C | Cambio de representante → sesión nueva | la sesión se ancla a `pid@starttime` del representante; si el representante cambia, la clave cambia |
| D | IDs de sesión repetidos | `format!("ses_{}", ahora...)` solo lleva el timestamp al segundo: dos sesiones en el mismo segundo colisionan |
| E | `bajo_proton` miente | `MARCAS_DE_PROTON` incluye `wine`, así que Wine nativo cuenta como Proton (Star Valor) |
| F | Heroic llega al observador con `exec: null` | el adaptador y la conversión al catálogo sí propagan `exec`; el punto de pérdida **no está demostrado** |
| G | `ejecuta_de_verdad=true` no implica el videojuego | el `cwd` de Tattoo Tycoon es `…/pfx/drive_c/windows` |

**A, B, C y D están demostrados en código y en los datos del usuario.** F no: por eso el
diagnóstico ahora lo rastrea en lugar de suponerlo.

### Contrato de identidad (auditado, sin cambiar todavía)

Se separan cinco cosas que hasta ahora se mezclaban:

- **Instancia de proceso**: `pid@starttime`. Distingue dos usos del mismo PID.
- **Instancia de ejecución**: la cadena de procesos de un lanzamiento. **No** es identidad
  inmutable de sesión: un cambio de PPID, un envoltorio que desaparece o un huérfano pueden
  partirla o unirla.
- **Identidad del juego**: título e id de plataforma del catálogo.
- **Representante**: el proceso que se elige para contar la sesión. Puede evolucionar.
- **Sesión**: lo que se persiste y se asocia a grabaciones y benchmarks.

Ninguna raíz distinta implica por sí sola ejecución independiente, ni compartir raíz implica
compartir ejecución. `bajo_proton` tampoco se limita a quitar `wine` de la lista: tiene dos
consumidores con responsabilidades distintas (`podria_ejecutar_un_juego` lo usa como «es un
`.exe` bajo Wine/Proton»; `elegir_principal` como desempate), y hay que separarlas sin romper
Star Valor ni Starsector.

### Qué se añadió al diagnóstico

- **Una línea JSON por registro.** Había un salto de línea literal dentro del objeto del
  catálogo, así que cada pasada escribía JSON partido y los lectores línea a línea perdían
  los registros `paso` (101 en la captura del usuario).
- **`candidatos`**: `ppid`, `inicio`, `identidad_de_instancia`, `ancestros` (cadena
  reconstruida con lo observado, cortada donde falta el eslabón).
- **`descartes`**: `ppid` y motivo, para ver si un eslabón intermedio se perdió en el filtro.
- **`clasificacion`**: papel resultante, elegibilidad, grupo, representante e identidad
  correlacionada. Es la parte **inferida**, marcada como tal.
- **`ciclo_de_sesiones`** y **`recorrido_del_ejecutable`**: recorrido del ejecutable desde el
  adaptador hasta el catálogo efectivo, para localizar dónde se pierde `exec`.

Se mantiene **opt-in** (`THORIAPP_DIAGNOSTICO_PROCESOS`): sin la variable no se anota nada y
la traza del escaneo ni se construye. No se registran líneas de comandos completas, entorno,
credenciales ni configuraciones sensibles.

### Pruebas

Rust **854** pasan (1 ignorada). Nuevas: `cada_registro_es_una_sola_linea_json`,
`la_identidad_de_instancia_usa_pid_y_arranque`, `la_cadena_de_ancestros_no_inventa_eslabones`
y `la_cadena_de_ancestros_corta_ciclos`. TS sin cambios (**1027**). Clippy: solo el aviso
preexistente de `benchmarks.rs`.

### Captura pendiente en CachyOS

```bash
rm -f /tmp/diag_topologia.json
cd /workspace/tauri-app
THORIAPP_DIAGNOSTICO_PROCESOS=/tmp/diag_topologia.json npx tauri dev
# lanzar Eslabong, Palworld y Tattoo Tycoon (uno a uno y luego juntos)
```

Con eso se puede comprobar por fin si los grupos separados comparten ancestro —la
fragmentación del árbol— y en qué paso se pierde el `exec` de Heroic. **No se corrige A–G
hasta tener esa captura.**

## 5.4.3.C.1.D.2 — Selector unificado de comparaciones (**cerrada**, `1424900`, CI verde)

Hasta aquí, «Benchmarks» y «Mis pruebas» tenían **dos** selecciones independientes —una
pareja elegida con desplegables y un marcado por lados— y **dos** botones «Comparar». Cada
una llevaba su propio ciclo de invalidación, y presentar el resultado de una junto al marco
de la otra permitía enseñar una evaluación que no correspondía a lo seleccionado. C.1.D.2
las une en **una** selección, **un** botón y **un** coordinador, compartidos por las dos
superficies.

### Qué se consolidó

- **Un selector compartido.** `SelectorDeGrupos` es el único componente de selección, y lo
  usan `BenchmarksView` y `PruebasJuego`. No hay una segunda ruta de selección.
- **Evaluación exclusivamente bajo demanda.** Marcar pruebas deja la selección preparada y
  **no** pide nada a Rust. Solo el botón «Comparar» evalúa: ningún efecto observa el estado
  para lanzar una petición.
- **Despacho por cardinalidad.** `useComparacionUnificada` decide a qué comando se pregunta
  según cuántas pruebas haya por lado: **1+1** → `compare_benchmarks_evaluada` (pareja);
  **más de una** → `compare_benchmark_groups` (conjunto). La decisión es orquestación de
  interfaz; la comparabilidad no se decide aquí.
- **Autoridad de Rust.** Identidad, elegibilidad, comparabilidad, medianas, márgenes,
  intervalos y veredictos son de Rust. El frontend no recalcula ni reinterpreta: pinta
  códigos y cifras que recibe.
- **Invalidación de resultados obsoletos.** Cada petición lleva una **clave de composición**
  y una **generación**. Un resultado se presenta solo si ambas siguen vigentes, así que
  cambiar de selección —o pedir la misma composición dos veces (A→B→A)— no resucita una
  respuesta anterior (R6).
- **Se guarda la confirmación exacta presentada.** `useComparison` recibe la confirmación
  del coordinador como **fuente única** (`ConfirmacionExterna`): el objeto que se guarda es
  el mismo que se está mostrando, sin copiarlo ni reinterpretarlo, y **sin una segunda
  evaluación** (U1). Dicho con precisión: guardar la confirmación presentada **no provoca una
  segunda petición de evaluación desde el frontend** —no se vuelve a llamar a
  `compare_benchmarks_evaluada` al guardar—. Lo que **sí** se conserva es la **comprobación
  defensiva de Rust** durante el guardado: `save_comparison_evaluada` revalida por su cuenta,
  como debe hacer toda frontera que escribe. Esa revalidación es del backend y no es una
  evaluación pedida por la interfaz; ambas cosas conviven y no deben confundirse.
- **Respuestas perdidas y concurrencia.** El cerrojo de guardado es **síncrono** (ref escrita
  en el gesto) y el botón refleja el mismo estado, sin una segunda fuente de verdad (U3). Una
  respuesta perdida **no** se declara «no guardado»: se relee la lista y se busca el par; si
  no consta, se registra la duda **por pareja** —sobrevive a reevaluar, a cerrar la tarjeta y
  a pasar a grupos— y no se ofrece repetir (D3, R1, R2). El cierre de la tarjeta va a su
  dueño real, el coordinador, y no borra las dudas (U2).
- **Retirada de `useSeleccionIndividual`.** Sin consumidores; su lógica vive en el hook
  único para que generaciones y cerrojos sean los mismos en los dos caminos.

### Correcciones de presentación

- **F1 — contador de grabaciones de grupos.** `GroupComparisonCard` usaba
  `Math.min(referencia.validas, candidata.validas)` de **una** métrica, y eso no es el tamaño
  de ningún grupo: es el mínimo de grabaciones **válidas para esa métrica**. Con 1 referencia
  y 2 candidatas donde una no aportaba un percentil, el texto decía «1 grabación(es) por
  lado». Ahora usa `presentadas` —lo que Rust documenta como «lo que el usuario eligió»,
  estable entre métricas— y dice «1 grabación de referencia y 2 candidatas», con singular y
  plural correctos. El aviso de «menos de 3 grabaciones por lado» **no** se tocó: depende de
  `MIN_RUNS` de Rust, que se evalúa sobre las válidas de la métrica, y reutilizar el recuento
  descriptivo habría ocultado el aviso. Cálculos, medianas, márgenes, intervalos y veredictos
  intactos.
- **F3 — mensaje antes de comparar.** `enAlgunoTexto` se alcanzaba con
  `estado.tipo === 'sin_seleccion'`, que también es el estado de una selección **completa
  todavía sin evaluar**; solo distinguía «vacía» de «incompleta», así que con 1+2 y el botón
  ya habilitado decía «Faltan pruebas en uno de los dos grupos». Ahora
  `textoDeSeleccionSinEvaluar` distingue tres casos: vacía (invita a seleccionar), incompleta
  (avisa de que falta un lado) y completa sin evaluar («Pulsa «Comparar» para evaluar las
  pruebas seleccionadas.»). No se oculta ningún estado de acreditación pendiente, error,
  guardado en vuelo ni evaluación en curso.

### Contratos IPC comprobados

`mod pruebas_contrato_selector_unificado` en `src-tauri/src/benchmarks.rs` (7 pruebas): forma
del sobre de respuesta, omisión de campos opcionales, códigos de las métricas, forma de la
identidad de cinco campos y vuelta de ida. Una discrepancia real quedó aclarada: el serde
`snake_case` de Rust emite `fps1_percent_low`/`fps01_percent_low`, que es lo que ya declaraba
`types.ts`. No hay pruebas Rust nuevas sin una laguna de contrato concreta.

### Validación funcional real (CachyOS)

Confirmado por el usuario en su equipo: selector unificado funcionando en las dos
superficies; evaluaciones individuales y de grupo; guardado de comparaciones nuevas;
**coexistencia de parejas con orientación inversa**; consulta de comparaciones históricas;
transición de grupos a individual **sin reevaluación automática** ni resurrección del
resultado anterior; cierre y reapertura de PruebasJuego con selección vacía; **persistencia
de las 10 comparaciones guardadas tras reiniciar**; apertura correcta de Prueba 2 → Prueba 5
tras reiniciar; **integridad SHA-256 de los seis archivos originales**. Esto es la única
evidencia que prueba el comportamiento en el equipo real.

**F1 y F3 validados visualmente.** F1: el contador de grupos muestra «1 grabación de
referencia y 2 candidatas» con las estadísticas intactas. F3: captura en CachyOS del
**05/12/2026** con selección **1+2**, el botón «Comparar» **habilitado y sin pulsar**, el
mensaje «Pulsa «Comparar» para evaluar las pruebas seleccionadas.» en lugar de «Faltan
pruebas…», y **ninguna evaluación automática** disparada al marcar. Con esto la validación
funcional real del bloque queda **completada**; lo que falta es administrativo (commit, push
y CI), no funcional.

### Pruebas

Frontend **1508** (88 ficheros); Rust **1683** pasan y 33 ignoradas, igual con
`--test-threads=2`, `=4` y sin límite. `tsc`, `build`, `clippy -D warnings` y
`git diff --check` limpios. Las corridas de `cargo test --locked --bins` y
`cargo clippy --locked --bins -- -D warnings` se repitieron al cierre para acreditar el
`--locked`: los registros de las corridas anteriores guardaban solo el resultado, no la
invocación, así que no servían como prueba del flag. Nuevas en esta intervención: 5 de F1 en
`GroupComparisonCard.test.tsx` y 7 de F3 en `SelectorDeGrupos.test.tsx` (nuevo), más las 16
de `useComparacionUnificada.test.tsx` y las 9 de `ComparacionUnificadaIntegracion.test.tsx`.

### Pendientes registrados

- **Fechas de comparaciones guardadas (F2) y guía rápida** → **C.1.D.4**.
- **Complejidad ciclomática del selector.** `useSeleccionDeGrupos` ~56 y `SelectorDeGrupos`
  ~26. No se abordó: fuera de alcance.
- **Duplicación del umbral `MIN_RUNS_UI`.** El 3 está copiado a mano porque `MIN_RUNS` no
  cruza el IPC; si Rust lo cambia, la copia se desincroniza en silencio.
- **Cobertura del bloqueo del coordinador no exhaustiva.** La **protección síncrona** del
  guardado está implementada (ref escrita en el gesto, botón reflejando el mismo estado), pero
  la cobertura del **bloqueo del coordinador antes del siguiente render** no es exhaustiva: no
  hay una prueba que garantice que ningún camino intermedio pueda despachar entre el gesto y
  el render en que el botón queda deshabilitado. No se ha observado el fallo; tampoco está
  demostrado que no exista.
- **La regresión A→B→A no reproduce exactamente el retorno a la pareja original.** La prueba
  auditada cubre la respuesta tardía y la invalidación por generación, pero el caso literal
  —volver a la **misma pareja** y descartar la respuesta de la visita anterior— no queda
  reproducido con exactitud. La garantía se sostiene por la clave de composición más la
  generación; la prueba es una aproximación, no la reproducción exacta del escenario.
- **Otras limitaciones de cobertura.** CI sin ejecutar; el contraste del `<select>` y los
  estados de botón están probados por DOM y comportamiento, no a ojo. No hay evidencia de GUI
  real desde Docker (sin pantalla).

### Limitación vigente (sin cambios)

La detección **simultánea** de Eslabong (Heronite) y Tattoo Tycoon (Heroic) sigue incompleta
en ambos órdenes. La causa no está demostrada y la incidencia está aplazada: no bloquea la
fase siguiente y no se reabre sin una captura nueva del diagnóstico.

**C.1.D.2 cerrada.** La implementación y la validación funcional real están terminadas —F1 y F3
validados visualmente en CachyOS— y el bloque consta en el commit `1424900` con **CI verde**
acreditado por el usuario.

---

## 5.4.3.C.1.D.3 — Detalle individual de una grabación (**cerrada**, `23a5026`, CI verde)

Consulta de **una** grabación guardada, desde tres sitios: cada grabación del historial de
Benchmarks, cada una de las «Pruebas del juego» y **ambos** participantes de una comparación
guardada en «Mis pruebas».

El diseño parte de una separación: **consultar no es seleccionar ni evaluar**. Abrir la ficha
no dispara `compare_benchmarks_evaluada`, no consulta el historial y no escribe nada. La
pareja elegida sobrevive a abrir y cerrar, y volver devuelve al estado actual de la pantalla.

### Implementación

- **Componente nuevo**: `src/components/DetalleGrabacion.tsx`, presentación pura. Sin IPC
  propio y sin efectos. Monta `InstantaneaCard` en modo `soloRegistrado`.
- **Modo registrado**: `InstantaneaCard::soloRegistrado` apaga `sesion_de_benchmark` —también
  al desplegar— y sustituye la sección de sesión por lo ÚNICAMENTE persistido (`sesion_id`,
  `asociacion_sesion`). Sin el flag todo sigue como en 5.3, y hay pruebas de ambas ramas.
  El motivo: `sessions.json` es estado **vivo** y puede haberse recortado (100 sesiones); una
  ficha abierta no puede depender de que el enlace siga ahí.
- **Estado por copia de lectura**: se guarda el `Benchmark` con su contexto, nunca el `id`
  rebuscado en la colección viva. En `DashboardView` la ficha se decide **antes** de
  `loading`/`error`/`selected`: una recarga o un fallo de lectura no la cierra.
- **Escape**: `DetalleGrabacion` **no** registra listener propio (hay prueba de que no llama a
  `window.addEventListener('keydown')`). La prioridad la resuelve cada contenedor:
  confirmación > ficha > ventana.
- **Contrato TS**: `Benchmark` incorpora `sesion_id` y `asociacion_sesion` (`string`, **no**
  unión cerrada: un valor de una versión futura se conserva y no acredita).

### Contrato serde (verificado ejecutando Rust)

Asimetría real, deliberada y ahora fijada por pruebas:

| Campo               | Atributos                                                          | Ausente se escribe como |
| ------------------- | ------------------------------------------------------------------ | ----------------------- |
| `sesion_id`         | `#[serde(default)]`                                                | `"sesion_id": null`     |
| `asociacion_sesion` | `#[serde(default, skip_serializing_if = "Option::is_none")]`       | clave **omitida**       |

Hallazgo al escribir la prueba: un `asociacion_sesion` **ilegible** (versión futura) **no**
degrada la identidad cuando hay AppID —el AppID acredita por su propio camino—; solo en el
camino **sin** AppID se traduce a `Pertenencia::Pendiente` (`benchmarks.rs:3458`, `:3641`).
La primera versión de la prueba afirmaba lo contrario y falló: se corrigió la prueba, no el
código, porque el comportamiento real es el documentado arriba.

### Lo que la ficha NO hace

No usa `estabilidadDe`, `estabilidadLabel`, `smoothLabel`, `smoothScore` ni
`low01Reliability`; no clasifica el rendimiento, no emite veredictos, no añade gráficas ni
`ShaderStutterCard`, no avisa por duración corta y no recalcula ninguna métrica. `sample_count`
manda sobre `total_frames` (muestras, nunca fotogramas); `metodologia_calculo` ausente es «no
registrada», nunca `v1`; `muestras_en_la_media` ausente es «percentil puro», nunca 0.

### Correcciones tras auditoría independiente (F1–F5)

Cinco defectos confirmados por la auditoría, ya corregidos. Cada uno con su regresión, y cada
regresión **comprobada en rojo** revirtiendo temporalmente la corrección.

| # | Defecto confirmado | Corrección |
| --- | --- | --- |
| F1 | `DashboardView` mostraba la ficha de un participante pero **no** atendía `Escape`: la ficha se quedaba abierta | Listener en el contenedor, con `confirmState` como prioridad. No se cierra la comparación guardada. `DetalleGrabacion` sigue sin listener propio |
| F2 | Las ramas condicionales desmontan el contenido y **no** se restauraba scroll ni foco | Se guarda el desplazamiento y el `data-testid` de origen al abrir; al volver se restauran. Foco devuelto al botón de origen si sigue disponible. **Dos dueños distintos del scroll**: `App.tsx:1406` y el cuerpo de `PruebasJuego` |
| F3 | `DetalleGrabacion` usaba `textoComando`, que prioriza `steam_command`: con ambos informados y distintos, **ocultaba** `launch_command` | Comando de Thoriapp y opciones de Steam en filas separadas, con procedencia por `origen_comando`. `textoComando` y sus consumidores **no** se tocan |
| F4 | `BenchmarksView`/`PruebasJuego` capturaban identidad que podía quedar obsoleta; y una ficha abierta sobrevivía a un **cambio de juego** | Un cambio explícito de `currentAppid`/`appid` cierra la ficha. Una actualización del historial del mismo juego no la toca |
| F5 | Se omitían `spikes_per_min`, `pct_over_33ms`, `jitter_ms`, `worst_frame_ms`; y sobraba un pie que decía «el equipo que aparece abajo» estando antes | Bloque `detalle-fluidez` con unidades; cero registrado ≠ ausente. Pie redundante sustituido |

Detalle de F3: se comprobó el defecto ejecutando la lógica anterior —
`textoComando` habría devuelto `Steam: -dx11 -windowed` y `mangohud gamemoderun %command%`
**no** habría aparecido.

F4: **no se demostró una manifestación real de identidad obsoleta** (el mapa se vacía antes de
cada consulta). Se corrigió lo que sí estaba demostrado —la ficha sobreviviendo a un cambio de
juego— y se añadieron regresiones de consulta pendiente y de contexto distinguible. No se
tocaron `useComparacionUnificada` ni `useSeleccionDeGrupos`.

### Ajuste final focalizado de F2 y F4

Tras la segunda auditoría se corrigieron dos puntos. **F1, F3 y F5 no se tocaron.**

**F2 — momento de la captura.** La posición se medía en un efecto **posterior** al commit: el
contenido ya se había sustituido y el navegador pudo recortar el desplazamiento, así que se
guardaba un valor falso. Ahora se mide en el **manejador**, antes de cambiar el estado. El
efecto solo desplaza al inicio y, al volver, restaura y enfoca con `preventScroll`. Si el
acceso de origen desapareció, el foco va a la primera grabación de la lista o al contenedor.

**F4 — correspondencia identidad/colección.** `identidades` y `benchmarks` son dos estados
distintos: entre la colección nueva y el efecto que vacía el mapa hay una ventana en la que el
render ve la colección B con el mapa de A. Se guarda el mapa **junto a la `appid` y los `id`
enviados a Rust** (`identidadPedida`); al abrir solo se acepta si coincide con la colección
vigente, y si no la ficha queda `pendiente` y sin identidad. Es procedencia, no recálculo.

Regresiones de F2: las tres superficies tienen una prueba que **simula el recorte** del
navegador y por tanto discrimina el momento, no solo el valor. Las tres se verificaron en rojo
revirtiendo la corrección (`expected +0 to be 420 / 260 / 300`).

**Limitación declarada de F4**: su regresión **no discrimina todavía**. Se revirtió la
corrección y la prueba siguió pasando; una sonda confirma que la ventana existe
(`idsPedida:""` con el mapa viejo en `acreditada`), pero en ese escenario el resultado visible
coincide con el correcto. Queda pendiente acreditarla con un escenario en que el mapa obsoleto
gane el render. No se declara garantizado.

### Validación ejecutada en este entorno (Docker)

Tras las correcciones (F1–F5):

- `cargo test --locked --bins` → **1687 passed**, 0 failed, 33 ignored.
- `cargo clippy --locked --bins -- -D warnings` → exit 0.
- `npx tsc --noEmit` → exit 0.
- `npx vitest run` → **1594 passed**, 89 ficheros, 0 fallos (antes de las correcciones: 1568;
  **+26** pruebas nuevas: +21 de F1–F5 y +5 del ajuste final de F2/F4).
- `npm run build` → exit 0 (`✓ built in 2.65s`).
- `git diff --check` → limpio.

Las cuatro pruebas serde aceptadas **no se modificaron**.

### Limitaciones

- **Sin validación real.** Docker no tiene pantalla ni acceso al equipo: nada de esto prueba
  el aspecto ni la interacción en CachyOS. El plan de validación agrupada está preparado y
  **no ejecutado**.
- **CI sin ejecutar** (no hay push).
- **La ficha deja la vista en modo detalle**, no en un panel lateral: es la decisión tomada
  para no desmontar los dueños de estado. No se ha medido su efecto visual en pantalla real.
- **F2 en jsdom**: se acredita el foco y el `scrollTop` guardado/restaurado, pero jsdom no
  implementa `Element.scrollTo` (de ahí `src/lib/desplazamiento.ts`). El comportamiento visual
  del scroll en pantalla real **no** está medido.
- **F1 en jsdom**: `fireEvent.keyDown(window, …)` simula el evento; acredita el reparto de
  prioridad entre listeners, no el comportamiento del navegador real.
- **Rust no se revalidó en el ajuste final**: se acreditó por checksum
  (`d6badd07…`, idéntico al paquete anterior), cuyo `cargo test` (1687 passed) y `clippy`
  (exit 0) ya se habían ejecutado.
- **La regresión de F4 no discrimina** (ver arriba): la ventana está demostrada por sonda, no
  por una prueba que falle sin la corrección.
- **`IPC_MAP.md` tenía un recuento desviado**: la sección `benchmarks.rs` declaraba 19
  comandos y listaba 21; el número real de `#[tauri::command]` es 22. Se corrigió el
  encabezado a 22 y se añadió la fila que faltaba (`identidades_del_historial`).

**C.1.D.3 cerrada.** El bloque consta en el commit `23a5026`, con auditoría, validación real en
CachyOS y **CI verde** acreditados por el usuario.

## 5.4.3.C.1.D.4 — Textos y coherencia funcional (**cerrada**, `5071755`, CI verde)

Ronda de **presentación y coherencia**, no de cálculo. La validación real de las rondas
anteriores no encontró defectos en persistencia, identidad, estadística ni recuperación de
recogida; lo que quedaba eran textos que decían más de lo que el registro acredita, o menos
de lo que Rust ya sabía. **Ninguna regla estadística, de identidad, de retención o de
persistencia cambió aquí**: se corrigió cómo se cuentan las cosas, no las cosas.

### Qué quedó consolidado

- **Terminología neutral de referencia y candidata.** Los dos participantes se nombran por su
  **papel en la comparación** («Grupo de referencia» / «Grupo candidato», «Referencia» /
  «Candidata»), nunca por un orden temporal que el registro no afirma. El usuario elige el
  orden que quiera, así que el lado `test` puede ser anterior.
- **Guía rápida coherente con la comparación bajo demanda.** El texto describe el flujo real
  de C.1.D.2: se elige qué comparar y la evaluación ocurre al pulsar «Comparar». Se retiraron
  las descripciones de un pilotaje automático que ya no existe.
- **Identidad pendiente frente a identidad desconocida.** Son estados distintos y se dicen
  distinto: `pendiente` es «aún no se ha acreditado», `desconocida` es «no consta». La chapa
  de identidad solo aparece en el caso pendiente; la política de pertenencia sigue viviendo en
  Rust (`pertenencia: acreditada | por_nombre | pendiente | desconocida | contradictoria`).
- **Retención por historial e independencia de las comparaciones guardadas.** Se conservan
  hasta 10 **grabaciones** por historial (clave histórica), y al superar el límite se conserva
  el conjunto más reciente: **no** hay una «11.ª que borre la más antigua» de forma
  sistemática. Las **comparaciones guardadas no tienen retención**: solo desaparecen si las
  borra el usuario. El límite de 10 no se aplica a `saved_comparisons.json`.
- **Fechas de guardado desde `saved_at`.** El texto sale de `saved_at`, con formato local
  `dd/mm/aaaa hh:mm:ss` y orden **estable**. Una fecha inválida o ausente se declara como
  «Fecha de guardado no disponible» en vez de inventarse o presentarse como cero. El rótulo y
  el valor se componen en un solo sitio (`textoDeFechaDeGuardado`), lo que evita frases como
  «Guardada el Fecha de guardado no disponible».
- **Acceso explícito «Ver detalle».** El acceso al detalle no depende de adivinar que una
  tarjeta es pulsable: hay un control visible y rotulado.
- **Separación de procedencias de comandos.** El comando asociado a una grabación se presenta
  junto con su **procedencia** y sin atribuirle la ejecución real: «Se muestran los comandos
  asociados… según la información registrada y su procedencia. No acreditan qué comando se
  ejecutó realmente.» Cuando una grabación no conserva el comando, **no se reconstruye** ni se
  sustituye por la configuración actual.
- **Motivos específicos de comparabilidad proporcionados por Rust.** La tarjeta de resultado
  actual presenta los motivos que el motor ya registraba (`compatibilidad_no_establecida`,
  `hardware_incompatible`, `hardware_no_acreditado`), distinguiendo metodología no comparable,
  hardware incompatible, hardware no acreditado y las limitaciones combinadas. **Los motivos
  vienen de Rust**; TypeScript solo los traduce, reutilizando una única función.
- **Avisos de suspensión en español y detalle técnico separado.** El mensaje de usuario
  (`suspendida`) dice qué pasó y qué no pasó, sin códigos del sistema. La causa literal viaja
  aparte en `detalle`, en segundo plano, y no sustituye al mensaje.
- **Campos opcionales incorporados al contrato `EstadoDeRecogida`.** Se añadieron `detalle` y
  `corrupto`, ambos `Option` con `skip_serializing_if`, de modo que **su ausencia es
  distinguible de una cadena vacía**. Quién decide que un registro está corrupto es Rust, que
  fue quien lo abrió; el frontend no clasifica el error a partir del texto.
- **Ciclo de consulta explícito.** El estado de la consulta se modela como un valor único
  (`carpeta`, `fase`, `motivo`) con tres fases además del reposo, y se distinguen sin
  ambigüedad: **consulta pendiente** (aún no respondió), **consulta fallida** (no llegó a
  responder: se avisa y **no** se presenta como desactivación), **consulta resuelta** (hay
  dato de Rust) y **recogida desactivada** (decisión del usuario, con dato de Rust). Un valor
  único impide estados contradictorios, que con banderas sueltas sí eran representables.
- **Identificación visual del desplegable técnico.** El detalle técnico usa el violeta de
  interacción (`--action`) en reposo, con peso moderado, rótulo de la acción («Ver detalle
  técnico» / «Ocultar detalle técnico») e indicador que gira. El `group` va en el `<details>`
  —cuyo atributo `open` alimenta el selector—, no en el `<summary>`; el desplegable sigue
  siendo nativo, con su foco y su teclado, y **sin estado React añadido**.

### Documentación de apoyo

`docs/ARCHITECTURE.md` (§ contrato `EstadoDeRecogida`, § contratos persistidos) recoge los
campos opcionales y la independencia de las comparaciones guardadas. `docs/CODE_MAP.md`
actualiza las rutas y símbolos tocados. `docs/planificacion-fases.md` registra las
limitaciones diferidas a la fase 6.

### Validación de C.1.D.4

**Técnica (rondas de cierre, sobre el árbol final):**

| Comprobación | Resultado |
|---|---|
| `npx tsc --noEmit` | rc=0, sin diagnósticos |
| `npx vitest run` | **1724 pruebas superadas**, **91 archivos** |
| `cargo test --locked --bins` | **1694 superadas, 33 ignoradas** |
| `npm run build` | rc=0 |
| `cargo clippy --locked --bins -- -D warnings` | rc=0 |
| `git diff --check` | rc=0, salida vacía |

Las ejecuciones Rust con **2 hilos**, **4 hilos** y **paralelismo predeterminado** quedaron
acreditadas en rondas anteriores de la misma tanda; en el ajuste final de presentación Rust no
se repitió por ser byte-idéntico (verificado por checksum contra el paquete anterior), cuyo
`cargo test` y `clippy` ya se habían ejecutado.

**Auditorías y demostraciones:** cada ronda entregó un paquete con manifiesto SHA-256 y
verificación independiente (`sha256sum -c`, sin fallos): diseño, implementación, correcciones,
F5–F9, final, F10–F13 y ajuste F12–F13. Las correcciones se respaldaron con **pruebas
discriminantes** sobre una copia desechable del árbol —nunca revirtiendo el repositorio— en las
que el código defectuoso fallaba y el corregido pasaba (p. ej. F12·F13: **6 fallos → 115/115**;
T5: 12 fallos → 178/178).

**Validación real en CachyOS:** mediante un **entorno XDG experimental aislado**, de modo que
la sesión del usuario y su registro no se tocaron. **W01–W05 satisfactorias.** El registro
experimental se restauró al terminar, y los **seis archivos originales conservan su SHA-256**
intacto.

**Comprobación visual final:** el desplegable técnico se comprobó visualmente **en estado
abierto** —rótulo «Ocultar detalle técnico», flecha girada y violeta en reposo—. El estado
**plegado** está respaldado por pruebas automatizadas, no por una captura.

**CI no está verde todavía**: estas cifras son de ejecución local en el contenedor. La
confirmación corresponde al usuario tras el commit y el push.

### Limitaciones de C.1.D.4

- **El contraste del detalle técnico es un cálculo analítico** sobre los tokens
  (`--action` sobre el fondo efectivo: 6,01:1 y 5,06:1, por encima de 4,5:1), no una medición
  en pantalla con instrumento.
- **No hay selector de tema claro** en Thoriapp, así que la comprobación se limita al tema
  oscuro.
- **La demostración discriminante usa jsdom**: acredita la semántica del selector y la lógica
  de presentación, no el render real en WebKit/GTK.
- **Lo ya documentado en rondas anteriores de la fase 5 sigue vigente** (detalle en sus
  secciones): la detección **simultánea** de Eslabong (Heronite) y Tattoo Tycoon (Heroic) es
  incompleta en ambos órdenes, con causa no demostrada y la incidencia aplazada; y los avisos
  de `cargo audit` conocidos se mantienen sin cambios, sin que C.1.D.4 haya alterado ninguna
  dependencia.
- **W01–W05 no cubren todo el sistema visual**: el resto de la deuda visual queda diferida a
  la fase 6 (véase `docs/planificacion-fases.md`).

**C.1.D.4 cerrada.** Implementación, auditoría y validación real terminadas; commit `5071755`
con **CI verde** acreditado por el usuario.

## 5.4.3.C.1.D.5 — Consolidación de la fase 5 (**consolidación documental realizada; pendiente de aceptación y CI**)

Último bloque previsto de la fase 5. **No introduce código**: su alcance fue decidir si la fase
podía cerrarse y, en su caso, alinear la documentación con el estado real. No se han repetido
suites, experimentos B.3/B.4, validaciones reales ni auditorías de dependencias.

### Qué se hizo

- **Estados de cierre consolidados.** Los bloques con commit y CI verde acreditados constan como
  **cerrados**, con su commit: C.1.A `390734a`, C.1.B `a72a517`, C.1.C `da5c598`, C.1.D.1.A
  `07beab8`, C.1.D.1.B `e9363b0`, C.1.D.1.C `320d364`, C.1.D.2 `1424900`, C.1.D.3 `23a5026` y
  C.1.D.4 `5071755`.
- **C.1.C y H3 documentados** en «5.4.3.C.1.C»: contrato, símbolos, estados, normalización
  conservadora, efecto sobre la interpretación, versionado V2 con preservación de V1 y límites
  del gate. H3 pasa a **cerrado** en la tabla de hallazgos.
- **Recuentos IPC corregidos** en `docs/IPC_MAP.md`, `docs/ARCHITECTURE.md` y
  `docs/CODE_MAP.md`: **79 comandos declarados, 79 registrados, 75 invocados desde TypeScript,
  4 registrados sin invocación y 7 wrappers sin consumidor de aplicación**.
- **Roadmap de la fase 5 alineado** en `docs/planificacion-fases.md`, incluida su cabecera, que
  declaraba «5.4.3 sin empezar».
- **Avisos de `cargo audit` consolidados** con su clasificación acreditada, sin reauditar.
- **Estados históricos conservados**: las notas de ronda de C.1.D.1.C y la declaración de H3
  como bloqueante en B.3–B.4 se mantienen marcadas como registro de su momento.

### Qué **no** se hizo, deliberadamente

- **No se ejecutó `npx tsc`, `vitest`, `npm run build`, `cargo test` ni `clippy`**: la
  intervención es solo documental y no altera entradas usadas por las pruebas. La validación
  final es el CI del commit de consolidación.
- **No se revisó dependencia alguna** ni se modificó `Cargo.lock`.
- **No se tocó código de producción, pruebas, configuraciones ni la versión** (1.2.0).
- **No se reabrió ningún bloque cerrado** por iniciativa propia.

### Estado de la fase 5

**La fase 5 queda funcional y técnicamente completada.** C.1.D.5 completa la **consolidación
documental** y cierra el recorrido funcional y técnico de la fase.

La validación empírica de la metodología estadística (**C–F**) queda **aplazada por decisión
expresa** del usuario y ChatGPT («5.4.3 — validación empírica C–F»). Ese aplazamiento:

- **deja de bloquear** el cierre funcional y técnico de la fase 5;
- **no acredita** la validez empírica de la metodología con juegos reales;
- **no declara** C–F ejecutada ni validada;
- exige resolver su definición, criterios de aceptación y ejecución **antes de la distribución
  pública (fase 10)**, o antes si afecta a contratos funcionales o interpretativos necesarios
  para otras fases.

**C.1.D.5:** consolidación documental **realizada**. Queda pendiente **solo** la
**aceptación final** del usuario y el **CI del commit de consolidación**. No se declara CI
verde para cambios que aún no están commiteados.

## PUB-STEAM — Soporte público exclusivo de Steam (**2.A, 2.B, 2.C y 3 OFICIALMENTE CERRADAS**)

> **Actualización 2026-12-23 — PUB-STEAM.3 OFICIALMENTE CERRADA** (VR-01–VR-04, 32/32; CI verde de `6bf19d8`
> confirmada por el propietario; véase §PUB-STEAM.3). Las notas de 2026-12-22 que describen la ronda
> con **resultado parcial** y «PUB-STEAM.3 permanece ABIERTO» son **estado histórico superado** y se
> conservan como trazabilidad.
>
> **Actualización 2026-12-22 — PUB-STEAM.2.C OFICIALMENTE CERRADA.** El propietario confirmó la
> **CI documental verde de `ed1354b`**: PUB-STEAM.2.C queda **oficialmente cerrada** y es el
> **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3**. Véase **§PUB-STEAM.2.C** más abajo.
> **Actualización 2026-12-23 — INC-07 CERRADA OFICIALMENTE.** El propietario confirmó la **CI
> verde del commit de consolidación `95f9ff9`** (publicado en `main`, sincronizado con
> `origin/main`) y ChatGPT certificó el **cierre oficial de INC-07** el 2026-12-23: es la
> **intervención cerrada oficialmente antes de PUB-STEAM.3** y no se reabre. **PUB-STEAM.2.C sigue siendo el
> subbloque PUB-STEAM cerrado antes de PUB-STEAM.3.** Véase **§INC-07**.
>
> **Actualización 2026-12-22 — PUB-STEAM.3 con validación real parcial.** La **ronda de
> validación real del propietario en CachyOS está completada** sobre `ed1354b`, con **resultado
> parcial**: **seis bloques superados** (C.1, C.2, C.5, C.6, C.7, C.8) y **dos parciales**
> (C.3 PoE 2 aislado y C.4 Steam simultáneo). **La validación técnica integral y la CI de cierre
> seguían pendientes en aquella ronda: PUB-STEAM.3 permanecía ABIERTO.** Un arreglo localizado de INC-07 pasó las
> pruebas automáticas pero **falló en la validación real** y fue **revertido** por el propietario
> (`git restore`, sin commit); su causa exacta **no está demostrada**. Véase
> **§PUB-STEAM.3** más abajo. **Siguiente intervención recomendada: diagnóstico específico de
> INC-07.**
>
> **Actualización 2026-12-21 — PUB-STEAM.2.C consolidada.** Commit de consolidación
> **`0138bc3e83bea72e7be69a05fb5a822cfe826127`** (`feat: adaptar la interfaz al soporte de Steam
> (PUB-STEAM.2.C)`), publicado en `main` por el propietario con **CI remoto verde confirmado por
> el propietario**;
> **consolidación documental publicada en `ed1354b` con CI documental verde confirmada por el
> propietario: cierre oficial**. Véase **§PUB-STEAM.2.C** más abajo.
> Antes: **PUB-STEAM.2.B consolidada.** Commit de consolidación **`c52f8d6f612d769f2bdc982acd4d7c509f2ab954`** (`feat: simplificar frontera
> Steam del observador (PUB-STEAM.2.B)`), publicado en `main` con **CI remoto verde confirmado por
> el propietario** (consolidación documental `9b78c2b`).
> Véase **§PUB-STEAM.2.B**. Lo que sigue
> describe **2.A** (vigente).

**Decisión de producto registrada el 2026-12-20.** La primera publicación pública de Thoriapp
**soporta exclusivamente Steam**. **Heroic, Lutris y Heronite quedan temporalmente
deshabilitados**, conservando sus implementaciones, pruebas, documentación técnica y datos
históricos. **No se eliminan integraciones ni se migran formatos persistidos.** Su
reincorporación será **individual**, después de resolver sus incidencias y completar validación
técnica y real. La **política central reside en Rust** (`launchers.rs::LANZADORES_SOPORTADOS`).
**No existe opción de usuario** para reactivar lanzadores deshabilitados.

**Estado: PUB-STEAM.2.A OFICIALMENTE CERRADO en su alcance técnico** el 2026-12-20: commit de
consolidación **`ac1ed7e9d35edab1d9471144e5ed37a93ec2d58e`** (`feat: consolidar PUB-STEAM.2.A y
limitar el soporte inicial a Steam`), realizado y publicado por el propietario, con **CI remoto
verde confirmado por el propietario**. 17 archivos consolidados (8 de código/pruebas + 9
documentos). **Alcance consolidado:** política centralizada de soporte en Rust
(`launchers.rs::LANZADORES_SOPORTADOS` = `&["steam"]`); **Steam como único lanzador con soporte
activo previsto para la primera versión pública**; implementaciones y pruebas de Lutris,
Heroic y Heronite **conservadas**; datos históricos externos **conservados**; **sin cambios de
esquema ni migraciones** (ningún formato persistido cambia; `SESSIONS_SCHEMA_VERSION` no
cambia). **No se declara preparada la primera versión pública.**

### Intervenciones

| Intervención | Contenido |
|---|---|
| **PUB-STEAM.1 y 1.B** | Auditoría y diseño |
| **PUB-STEAM.2.A** | Política de soporte y fronteras de escaneo: `LANZADORES_SOPORTADOS`, `EstadoDeFuente::Deshabilitado`/`CoberturaDeFuenteIpc::Deshabilitado`, `cobertura_de` sin degradar Steam, `espacios_afirmables` e inventario por espacios, frontend mínimo (`useLibrary.ts`, `api.ts`) |
| **PUB-STEAM.2.A.1** | Correcciones de auditoría: catálogo (`catalogo_lanzadores.rs::leer_de_las_fuentes_en`), inventario activo (`useLibrary.ts::sustituye` incluye `deshabilitado`) y propagación de política (`launchers.rs::scan_all_launchers_segun`) |
| **PUB-STEAM.2.A.2** | Garantía de cobertura de fuentes deshabilitadas: `ConsultaDeBiblioteca::tiene_deshabilitadas` y `consulta_de_biblioteca_con`; una fuente deshabilitada nunca permite `NoEncontrado` |
| **PUB-STEAM.2.A.3** | Auditoría externa consolidada favorable (ZIP `/tmp/thoriapp-PUB-STEAM.2.A.3-auditoria.zip`, 48 archivos + `auditoria/`) |
| **PUB-STEAM.2.A.4** | Consolidación documental |
| **PUB-STEAM.2.A.5** | **Cierre oficial documental** de PUB-STEAM.2.A (`e991d8f`) |
| **PUB-STEAM.2.B (S.1.R1)** | Frontera Steam del observador de sesiones en `sessions_service.rs`: creación, continuidad y refresco; clasificación heurística (un AppID positivo puede determinar Steam si no hay indicios externos; no exige `SteamClientLaunch`); exclusión de política no es ausencia (consolidado **`c52f8d6`**) |
| **PUB-STEAM.2.C** | Adaptación de interfaz al soporte de Steam: filtros de plataforma derivados de `fuentesSoportadas` (ocultos con una sola fuente o ninguna), filtro efectivo en `App` antes de filtrar (fallback a `all`), `vacioConfirmado` sobre la biblioteca soportada (las fuentes `deshabilitado` no lo impiden), mensaje de vacío adaptado; seis archivos frontend, sin Rust (consolidado **`0138bc3`**) |

### Resultados de validación local

- **Rust**: **2183 superadas, 0 fallidas, 33 ignoradas**; validado con **2 hilos, 4 hilos y
  paralelismo predeterminado**.
- **Frontend**: **2392 pruebas en 100 archivos**.
- **Total: 4575 pruebas**.
- **Clippy, TypeScript, build y auditorías** con **RC=0** según las evidencias disponibles.
- `npm ci --include=dev` con **caché global** del entorno: **RC=243** (EACCES);
  con **caché alternativa** bajo `/tmp`: **RC=0**.
- **DEP-01 reproducida**: `npm ci` notifica **seis vulnerabilidades** (2 moderate, 4 critical)
  frente a **cero** en `npm audit --omit=dev`. **DEP-02 a DEP-04 abiertas.**
- **Sin validación real integral en 2.A/2.B.** En 2.B hay validación real acotada del
  propietario (PoE2; Eslabong excluido; coexistencia), no certificación integral; Heroic y
  Flatpak no se validaron realmente en esa intervención. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase §PUB-STEAM.3. **CI
  remoto verde confirmado por el propietario** en los commits de consolidación `ac1ed7e…` y
  `c52f8d6…`. El CI remoto del **cierre documental** (2.A.5) no se declara verde sin evidencia.

**Limitación registrada:** no se conservó un **hash contemporáneo** del estado frontend
posterior a 2.A.1; la vigencia de la evidencia frontend de 2.A.1 se apoya en la cronología de
los logs y en que 2.A.2 solo tocó `benchmarks.rs` y `docs/CODE_MAP.md`. Los hashes de los
archivos de código y pruebas se verificaron contra el ZIP consolidado 2.A.3.

### INC-03 — evidencias de diagnóstico preservadas (**abierta; alcance residual aplazado hasta la reincorporación futura de lanzadores externos**)

Se consolidan las evidencias ya obtenidas, **sin repetir investigaciones**. **INC-03 permanece
abierta**; **no** se declara que deshabilitar escáneres elimine por sí solo la contaminación de
sesiones. El **alcance residual queda formalmente aplazado hasta la futura reincorporación de
lanzadores externos**; **no bloquea el avance dentro del alcance público exclusivo de Steam**
(6.5.E.1 quedó cerrada oficialmente el 2026-12-23) y **no se declara resuelta**. Al
reincorporar lanzadores externos habrá que **reevaluar** el catálogo, el observador y la
identidad.

- **Dungeons And Dynasties (mediante Heronite):** el observador detectó una sesión; MangoHud
  produjo grabaciones identificadas como **`msedgewebview2`**; las grabaciones se conservaron;
  **no se acreditó** que las métricas correspondieran al ejecutable principal del juego; **no
  se atribuyen automáticamente** esas grabaciones.
- **Eslabong aislado (D2):** detección y grabación correctas; asociación **verificada** en esa
  ejecución.
- **Transición Slay the Spire 2 → Eslabong (D3):** contaminación de la sesión Slay the Spire 2
  **acreditada**; el árbol persistido incorporó **cuatro instancias de Eslabong**; el predicado
  inicial exacto y el envoltorio compartido concreto **no acreditados**.
- **Lutris / Star Valor (D4):** validación complementaria **positiva**; **no constituye
  certificación general** del lanzador.
- Se conservan las conclusiones de **C.1–C.5** como **diseño estudiado y no implementado**. **No
  se introduce esquema v2.** El **riesgo compartido del observador** se abordó parcialmente en
  **PUB-STEAM.2.B** (frontera Steam: reduce la admisión de grupos externos), pero **INC-03
  permanece abierta con alcance residual aplazado, no cerrada**. Véase §PUB-STEAM.2.B.

### Limitaciones pendientes (no resueltas en esta intervención)

- Lectura parcial inicial del catálogo: se devuelve `Fallo` y **no se utiliza** el subconjunto
  leído.
- Las fuentes habilitadas con cobertura parcial pueden conservar **limitaciones preexistentes**
  en el inventario.
- **INC-04** **CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en
  la implementación vigente** (véase §INC-04); commit de evaluación **`5b8565e`** publicado y con
  **CI verde confirmada por el propietario**.
- **`vacioConfirmado`** ya revisado en **PUB-STEAM.2.C** para el alcance soportado (el estado
  vacío se validó con pruebas automatizadas, no con una comprobación real específica).
- **No existe todavía** protección completa del observador frente a procesos externos: la
  frontera Steam de 2.B la **reduce** (solo se admiten grupos de Steam), pero no cierra
  INC-03.
- La atribución sigue siendo **heurística** (AppID, ruta y nombre); una exclusión de política no
  es ausencia, pero la **clase de lanzador** se infiere de envoltorios y de la cadena de padres.
- La reincorporación futura requiere validar también el **catálogo** y el **observador**, no
  solo cambiar la constante de soporte.

### Hoja de ruta

- **PUB-STEAM.2.C**: **OFICIALMENTE CERRADA** (alcance técnico: consolidación `0138bc3`, CI
  técnica remota verde; cierre oficial: consolidación documental `ed1354b` con **CI documental
  verde confirmada por el propietario**). Es el **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3**; antes,
  **PUB-STEAM.2.B** (`9b78c2b`).
- **INC-07**: **OFICIALMENTE CERRADA el 2026-12-23** (commit de consolidación **`95f9ff9`**,
  publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el
  propietario**; certificación de cierre oficial de ChatGPT el 2026-12-23). Es la **intervención cerrada oficialmente antes de PUB-STEAM.3**; **no se reabre**. Evidencias conservadas: R1.4 → R2.C.3;
  Rust 2247 superadas / 0 fallidas / 36 ignoradas; Clippy estricto RC=0; `cargo audit` RC=0;
  validación real auditada V01–V03 (117 registros, seis grabaciones acreditadas de seis, cero
  errores de persistencia; defecto original no reproducido).
- **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** Véase §PUB-STEAM.3. **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`). La última actuación evaluada es **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)).
- **INC-03 abierta con todo su alcance residual aplazado hasta la futura reincorporación de
  lanzadores externos** (no bloquea el avance dentro del alcance público exclusivo de Steam); el
  diseño **INC-03.C.1–C.5 no está implementado**; **no se ha introducido la versión 2 del
  esquema de sesiones**.
- **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y
  acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`,
  **CI verde confirmada por el propietario**, workflow Verificación #58); **INC-09 CERRADA
  OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit
  `478ab5c`); **6.5.E.2 descartada por innecesariedad técnica, sin implementación**; **6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)**.
- **INC-04 CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en la
  implementación vigente** (14/14 comprobaciones reales: 6/6 + 8/8; véase §INC-04; commit de
  evaluación **`5b8565e`**, **CI verde confirmada por el propietario**). **INC-05 CERRADA
  OFICIALMENTE el 2026-12-23** (commit de producción **`c1f11a7`** y cierre documental
  **`36e3807`**, ambos publicados y con CI verde confirmada por el propietario; véase §INC-05)
  fue la última intervención cerrada oficialmente antes de **INC-09**; **PUB-STEAM.3 permanece
  oficialmente cerrada** y es el **último subbloque PUB-STEAM cerrado**.
- Se conservan todas las incidencias y deudas anteriores: **INC-03 abierta con todo su alcance
  residual aplazado**; **INC-09 oficialmente cerrada el 2026-12-23** (commit `478ab5c`, no se
  reabre); **INC-04 oficialmente cerrada el 2026-12-23** (no se reabre);
  **INC-05 oficialmente cerrada el 2026-12-23** (commit de producción `c1f11a7` y cierre
  documental `36e3807`, ambos publicados y con CI verde confirmada por el propietario; no se
  reabre; véase §INC-05);
  **INC-07 oficialmente cerrada el 2026-12-23** (no se reabre); **INC-01/02/06/08** no se
  reabren. **INC-03 permanece abierta con todo su alcance residual aplazado**;
  **INC-09 oficialmente cerrada el 2026-12-23** (no se reabre; prioridad baja).
  **MF-001** (diagnóstico
  avanzado de las causas de stuttering) sigue como **mejora futura** en
  `docs/MEJORAS_FUTURAS.md`, sin compromiso de implementación; **MF-002** mantiene su registro
  sin implementación autorizada. **No se declara preparada la primera versión pública.**
- Se conservan las limitaciones conocidas de PUB-STEAM.2.A y las obligaciones de validación
  futura al reactivar otros lanzadores (catálogo y observador).

### Antecedentes de deudas UX añadidas para 6.5.F (criterios originales; UX-06 acreditada en F.5 con mínimo autorizado de 2000 ms y UX-07 cerrada en F.3)

- **UX-06 — Arranque visual:** eliminar el destello o pantalla blanca inicial; utilizar una
  imagen corporativa de Thoriapp; diagnosticar primero la solución más sencilla; sin retraso
  artificial del arranque.
- **UX-07 — Simplificación de barra lateral:** retirar el bloque visual «Tu entorno Linux /
  CachyOS»; conservar internamente la detección del entorno; no sustituirlo por otro bloque
  innecesario; no alterar el funcionamiento del observador.

## PUB-STEAM.2.B — Frontera Steam del observador (consolidación documental, 2026-12-21)

**Estado: CERRADA en su alcance técnico el 2026-12-21.** Commit de consolidación
**`c52f8d6f612d769f2bdc982acd4d7c509f2ab954`** (`feat: simplificar frontera Steam del observador
(PUB-STEAM.2.B)`), publicado en `main` por el propietario, con **CI remoto verde confirmado por
el propietario**. **Consolidación documental publicada en `9b78c2b`**
(`docs: cerrar PUB-STEAM.2.B y preparar traspaso a 2.C`). **Subbloque PUB-STEAM cerrado antes de PUB-STEAM.3: PUB-STEAM.2.B** (superado por el cierre oficial de **PUB-STEAM.2.C** el
2026-12-22, y este a su vez por la **intervención cerrada oficialmente antes de PUB-STEAM.3: INC-07**,
2026-12-23).

### Arquitectura inicial descartada

El primer diseño de 2.B (contrato de **procedencia** A–F repartido por `sessions_service.rs`,
`sessions.rs`, `proceso_linux.rs` y `benchmarks.rs`) se **descartó** por:

- **complejidad**: ≈941 líneas de producción y ≈3 930 de pruebas;
- **regresión real de atribución Steam**: las sesiones persistidas con `hijo_de_steam: null`
  dejaban de ser refrescables y la asociación pasaba a **`no_comprobable`**;
- exigía **`SteamClientLaunch=1`**, ausente en lanzamientos reales (fixtures `PALWORLD_REAL_5_3`).

### Solución definitiva S.1.R1

**Único archivo:** `src-tauri/src/sessions_service.rs` (**+934/−4**: 248 líneas de producción y
686 de pruebas). Se reutiliza la política central `launchers::soportado`/`LANZADORES_SOPORTADOS`
(`soportado_con`/`PoliticaDeSoporte` inyectable en pruebas; producción usa solo la central).

- **Clasificación heurística del lanzador declarado del grupo**: envoltorios `lutris`/`heroic`/
  `umu`/`heronite` en `ejecutable`/`ruta_ejecutable`/`ejecutable_del_juego` → lanzador externo;
  si no, `appid` positivo no contradictorio → `"steam"`; si no, `"externo"`.
- **Un AppID positivo no es prueba autónoma de Steam**: queda anulado si hay indicios externos,
  pero **puede determinar Steam cuando no los hay**. Un grupo `"externo"` (sin lanzador externo
  ni AppID positivo) solo se admite si su
  cadena de padres contiene un eslabón de Steam (`reaper`, `steamwebhelper`, `/steam/`,
  `steam-launch-wrapper`, `steam-runtime-launcher`). **No se exige `SteamClientLaunch`**.
- **Coherencia en creación, continuidad y refresco**: `paso()` no crea sesión si el grupo no es
  admitido; `refrescar_cobertura_de` y `data_actualizada` aplican la misma política.
- **Una exclusión de política no es ausencia**: los grupos en `grupos_no_admitidos` conservan la
  sesión intacta (sin fecha, claves ni árbol; `pasadas_sin_verlo` intacto) y no hay publicación
  positiva. Las ambigüedades INC-02 se resuelven **antes**.
- **Preserva** atribución previa legítima y el guardado independiente de benchmarks; **sin
  cambios** en `sessions.rs`, `benchmarks.rs`, `proceso_linux.rs`, `evidencia_proceso.rs`,
  histórico ni esquema. No se recupera la arquitectura A–F ni se amplía el clasificador.

### Validación técnica

- **Rust 2198 superadas / 0 fallidas / 33 ignoradas** con **2, 4 y paralelismo predeterminado**.
- `cargo clippy --locked --bins -- -D warnings` RC=0; `cargo audit --file Cargo.lock` RC=0
  (**7 advertencias conocidas**, p. ej. `serde_derive` 1.0.229 yanked); `git diff --check` limpio.
- **15 pruebas nuevas** en `sessions_service.rs::pruebas_frontera_de_soporte`: Steam nativo y
  Proton sin `SteamClientLaunch`; Heroic, Lutris y Heronite aislados; Heroic con AppID positivo;
  grabación externa con AppID 0; coexistencia Steam+Heronite; INC-02 ambiguo sin refresco ni
  duplicado; sesión histórica sin `hijo_de_steam` por el servicio real de asociación; exclusión
  de política no es ausencia; grupo propio excluido sin refresco; PoE2-like con AppID 0; política
  permisiva inyectada; observador apagado.
- Pruebas preexistentes de Starsector/Heroic adaptadas **solo** inyectando la política permisiva
  que ya asumían; aserciones intactas.

### Validación real acotada del propietario (**no es certificación integral**)

- **PoE2 detectado**, grabación **atribuida al historial** y **terminación correcta**.
- **Eslabong excluido**; **coexistencia PoE2/Eslabong correcta**.
- **Heroic y Flatpak no se validaron realmente** en esta intervención.
- La validación integral corresponde a PUB-STEAM.3: cerrada oficialmente el 2026-12-23 (véase §PUB-STEAM.3).

### Clasificación heurística y limitaciones pendientes

- La clasificación de lanzador (Steam vs Heroic/Lutris/Heronite) y la atribución por **AppID,
  ruta y nombre** siguen siendo **heurísticas**; documentado como limitación conocida.
- La colisión de AppID **entre grupos nuevos** sin sesión previa no se detecta (comportamiento
  de HEAD); registrado.
- **INC-03 sigue abierta con alcance residual aplazado**, no cerrada: la frontera reduce la
  admisión de grupos externos pero no cierra el riesgo compartido del observador; C.1–C.5 no se
  implementa; sin esquema v2.

### Evidencias conservadas

ZIP de preservación y auditorías en `/tmp` (`PUB-STEAM-2.B.S.1-preservacion-previo.zip`,
`PUB-STEAM-2.B.S.1-auditoria-…zip`, `PUB-STEAM-2.B.S.1.R1-auditoria-…zip`); **no se eliminan**.

## PUB-STEAM.2.C — Adaptación de interfaz (consolidación documental, 2026-12-21)

**Estado: OFICIALMENTE CERRADA** (alcance técnico el 2026-12-21; cierre oficial el 2026-12-22,
con la **CI documental verde de `ed1354b`** confirmada por el propietario). Commit de
consolidación **`0138bc3e83bea72e7be69a05fb5a822cfe826127`** (`feat: adaptar la interfaz al soporte de Steam
(PUB-STEAM.2.C)`), publicado en `main` por el propietario, con **CI técnica remota verde confirmada por
el propietario**. **Consolidación documental publicada en `ed1354b`**
(`docs: consolidar PUB-STEAM.2.C y preparar traspaso a PUB-STEAM.3`), con **CI documental verde
confirmada por el propietario**. Es el **subbloque PUB-STEAM cerrado antes de PUB-STEAM.3** (la
**intervención cerrada oficialmente antes de PUB-STEAM.3** es **INC-07**, consolidada en `95f9ff9`, 2026-12-23).

### Alcance funcional acreditado

- **C.01 — simplificación de los filtros de plataformas de la biblioteca instalada.**
  - **Derivación de fuentes compatibles** a partir de la cobertura IPC existente
    (`DerivadoDeBiblioteca.fuentesSoportadas`: las fuentes que no están `deshabilitado`, en el
    orden de `FUENTES_INSTALADAS`; vacío mientras no hay respuesta válida o si todas están
    deshabilitadas), **sin duplicar en TypeScript la política de Rust**
    (`launchers.rs::LANZADORES_SOPORTADOS`).
  - **Ocultación de la sección de plataformas** cuando existe **una sola** fuente compatible o
    **ninguna** confirmada (`mostrarFiltros = soportadas.length > 1`); con una fuente o ninguna
    la selección efectiva es `all`.
  - **Resolución del filtro efectivo en `App` antes de filtrar los juegos**: si el filtro
    guardado apunta a una fuente que dejó de estar soportada, se trata como `all` tanto para
    filtrar (`filteredLib`, `filteredExternalGames`) como para presentar (`LibraryView` recibe la
    selección ya resuelta en `launcherFilter`); **fallback a `all`** cuando la selección deja de
    ser válida o no corresponde mostrar filtros. `LibraryView` solo presenta lo recibido.
- **C.02 — corrección de `vacioConfirmado`.** El vacío confirmado exige **respuesta válida**, al
  menos **una fuente soportada**, todas las soportadas con cobertura `completa` o `ausente`,
  `totalVisible === 0` y ningún fallo (`falloIpc`, `falloProcesamiento`, `falloPreparacion`); las
  fuentes **`deshabilitado` quedan fuera** de la comprobación y **no impiden** confirmar el vacío
  de las fuentes compatibles. Se conserva la distinción entre fuentes **deshabilitadas, ausentes
  y fallidas**.
- **Mensaje de biblioteca instalada vacía adaptado**: «No se han detectado juegos instalados en
  las plataformas compatibles. Re-escanea si has instalado alguno con la app abierta.»
- **Se conservan** la biblioteca histórica y los datos anteriores.

**Implementación final r1 (seis archivos):** `src/App.tsx`, `src/App.test.tsx`,
`src/hooks/useLibrary.ts`, `src/hooks/useLibrary.test.ts`, `src/components/LibraryView.tsx`,
`src/components/LibraryView.test.tsx` (**+560/−55**). **Sin cambios de Rust, contratos IPC,
persistencia, dependencias ni migraciones.**

### Evidencias acreditadas

- **Auditoría independiente favorable de r1.**
- **Pruebas focalizadas: 278/278.**
- **Validación real del propietario en CachyOS: 8/8**, sin observaciones — C.V01 biblioteca
  instalada, C.V02 simplificación visual, C.V03 búsqueda, C.V04 ordenación, C.V05 reescaneo,
  C.V06 navegación, C.V07 biblioteca histórica, C.V08 datos anteriores.
- **Validación técnica integral:** `npm ci --include=dev` RC=0; TypeScript RC=0; **Vitest 2411
  aprobadas / 100 archivos / 0 fallidas**; build RC=0; `npm audit --omit=dev` RC=0 (0
  vulnerabilidades); `npm audit` completo RC=0 (0 vulnerabilidades); Rust **2198 aprobadas / 33
  ignoradas / 0 fallidas**; Clippy RC=0; `cargo audit --file Cargo.lock` RC=0 (7 advertencias
  permitidas, sin nuevas exclusiones); `git diff --check` RC=0. **Total: 4609 pruebas
  aprobadas.** CI técnica remota verde confirmada por el propietario.
- **ZIP de implementación r1:** `/tmp/PUB-STEAM-2.C-adaptacion-interfaz-r1.zip` — SHA-256
  `41b966d9bf699b1f5ddbd0df592a0a9aa1faf54cf6bbbfdf544c18a3a17152a1`.
- **ZIP de validación integral:** `/tmp/PUB-STEAM-2.C-validacion-integral-r1.zip` — SHA-256
  `25aff5fd598267dc0e21bd7d64b26a8dbd86a5f677f036986c45f4775da7608b`.
- **Auditoría independiente de evidencias:** **18/18** hashes coincidentes y **6/6** hashes de
  archivos fuente coincidentes con r1.

### Limitaciones conservadas (no son defectos corregidos ni certificaciones inexistentes)

- El primer `npm ci` falló por permisos de la caché compartida; la validación se completó con una
  **caché temporal exclusiva** del usuario `node`, sin modificar la original. La reparación
  permanente de la caché compartida queda **fuera del alcance**.
- El log de `npm ci` mostró inicialmente **6 vulnerabilidades** (2 moderadas y 4 críticas),
  mientras ambas auditorías explícitas posteriores devolvieron **0**; no se determinó la causa de
  la discrepancia y **no se modificaron dependencias**.
- **OpenGrep** presentó **cobertura incompleta**: no existe un hallazgo concreto acreditado ni es
  una comprobación obligatoria del workflow.
- **Biome sobre `App.tsx`**: 12 errores, 7 advertencias y 4 informativos, coincidentes en
  severidad, categoría y mensaje con **HEAD anterior**; no se corrigieron diagnósticos
  preexistentes.
- El primer `cargo test` fue interrumpido por el timeout de la herramienta; se repitió
  completamente con RC=0.
- El **estado vacío** se validó con pruebas automatizadas, **no** con una comprobación real
  específica.
- **No se exigió matriz de 2/4 hilos** porque la intervención no modifica persistencia,
  concurrencia ni código Rust.

### Siguiente intervención

**Estado vigente (2026-12-29): 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)). **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`, publicado en `main`, sincronizado con `origin/main` y con CI verde confirmada por el propietario; E.2 descartada sin implementación). **INC-07 CERRADA OFICIALMENTE el
2026-12-23** (commit de consolidación `95f9ff9`, publicado en `main`, sincronizado con
`origin/main`, **CI verde confirmada por el propietario**; véase §INC-07): es la **intervención cerrada oficialmente antes de PUB-STEAM.3** y no se reabre. **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario); **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (mismo commit `478ab5c`); **INC-03 permanece abierta con todo su alcance residual aplazado**. **No se certifica la preparación pública.**

## PUB-STEAM.3 — Validación real integral y CI (cierre oficial)

### Evaluación de cierre — 2026-12-23 (estado vigente)

**PUB-STEAM.3: CERRADA OFICIALMENTE el 2026-12-23; CI verde de `6bf19d8` confirmada por el propietario.** Base `b32ddcd`; VR-01–VR-04: 32/32, sin incidencias funcionales comunicadas. INC-07 no se reabre; **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp** (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI verde confirmada por el propietario). 6.5.E.2 queda descartada sin implementación; no se certifica la preparación pública.

| Bloque | Evidencia vigente |
|---|---|
| C.1 | Original 6/6 + VR-04; UX-06 conocida |
| C.2 | Original 8/8 + V02; no se certifica nativo frente a Proton |
| C.3 | V01 + VR-01 7/7: PoE 2, sesión única, guardado, historial y asociación verificada |
| C.4 | V03 + VR-02: sesiones independientes y cierre independiente; no se repite grabación simultánea |
| C.5–C.6 | Original + VR-02: exclusión de Heroic, Lutris y Heronite y coexistencia con Steam |
| C.7 | Original + VR-03 8/8: observador apagado, captura manual y reactivación |
| C.8 | Original + VR-04 8/8: reinicio, configuración, estados de identidad y ausencia de duplicados observados |

VR-02 reducido: 9/9. VR-03 utilizó PoE 2 en la captura manual; el propietario confirmó
la reactivación. Capturas: Prueba 15 (12:25:46), 77 FPS medios, 7 FPS 1 % low,
8/100; Prueba 12 (12:40:32), 66 FPS medios, 37 FPS 1 % low, 56/100,
596 muestras, AppID 2694490 observado pero no acreditado, pertenencia pendiente,
conservada y excluida de comparaciones. VR-04 confirma ambos estados tras reinicio.
Los resultados reales proceden del propietario; las capturas complementan VR-01 y VR-03.

Evidencia técnica histórica: INC-07 R2.C.3, Rust 2247/0/36 con 2, 4 y paralelismo
predeterminado, tres pruebas ignoradas ejecutadas aisladamente, Clippy, audit y build
satisfactorios según registros de integración. CI de `95f9ff9` y `b32ddcd` confirmada
por el propietario, sin registros remotos disponibles en el paquete. No se ejecutaron
nuevas suites en esta evaluación. Paquete PUB-STEAM-3.A.2-evidencias.zip, SHA-256
`77950fdb60ac9f9c1c9a6bf2f34a99d0dc7b1ef88d3aef06055ce5909baebc8e`.
No están disponibles los JSONL V01–V03 ni el desglose de las 11 comprobaciones V03;
se conserva su evidencia consolidada, sin reconstruirla. No se certifica el mecanismo
interno de MangoHud. El diferencial posterior a ed1354b no modifica frontend ni launchers.rs.
El propietario confirmó CI verde de `6bf19d8` el 2026-12-23; se formaliza el cierre oficial. La CI de esta formalización documental deberá verificarse tras su publicación.

### Ronda original (histórica, sobre ed1354b)

**Estado histórico: ABIERTO, no cerrado.** La **ronda de validación real del propietario en CachyOS**,
sobre `ed1354b`, está **completada**; sus resultados son **parciales** y **no equivalen a un
cierre oficial**. **En aquel momento quedaban pendientes la validación técnica integral y la CI de cierre.** No se
declara preparada la primera versión pública.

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

**Balance:** **seis bloques superados y dos parciales**. **No se observó pérdida de grabaciones
ni atribuciones falsas** en los escenarios probados.

**Intervención posterior sobre INC-07 (revertida).** Un arreglo localizado en `sessions.rs` y
`sessions_service.rs` (seleccionar y completar el nombre observado mediante evidencia de
ejecución) **pasó las pruebas automáticas** pero **falló en la validación real**. El propietario
lo **revirtió** con `git restore`, **sin commit**; no se conserva ni se recupera. Evidencia
posterior del propietario: sesiones **`ses_20261222125436`** (AppID 2694490, `nombre_observado`
null, sin grabaciones vinculadas) y **`ses_20261222132911`** (AppID 2694490, `nombre_observado`
null, sin grabaciones vinculadas, pese a contener evidencia «ejecuta PathOfExileSteam»). **La
causa exacta no está demostrada** y no se presentan hipótesis como hechos. No se autorizan
atribuciones retrospectivas ni inferencias débiles.

**INC-09 (CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp; commit `478ab5c`, publicado y con CI verde confirmada por el propietario; prioridad baja).**
Una sola pulsación de `Shift+F2` con ambos juegos abiertos produjo **dos CSV independientes** con
nacimientos separados ~**177 ms**. **No hay evidencia de que Thoriapp duplicara un solo CSV**;
**el mecanismo interno no está demostrado**. El propietario observa que **`Shift+F2` activa
MangoHud en ambos juegos cuando coexisten**; las ventanas temporales coincidentes de las
grabaciones corroboran el comportamiento observado, pero **no constituyen una auditoría interna
de MangoHud** y su funcionamiento interno no se ha investigado. **Cierre técnico aprobado por
ausencia de defecto acreditado en Thoriapp**: sin duplicación, pérdida ni atribución incorrecta
acreditadas. **Cierre oficial el 2026-12-23** (commit de consolidación documental y
acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`,
CI verde workflow **Verificación #58** confirmada por el propietario). **Criterio funcional
aprobado:** Thoriapp está orientada a medir el rendimiento de
**un juego bajo condiciones controladas**; la ejecución y grabación simultánea de varios juegos
**no es un escenario representativo ni un requisito funcional** de la primera versión pública.
Se conservan las obligaciones de **integridad de datos** y **atribución correcta**; **no** se
añade gestión avanzada de grabaciones simultáneas, **no** se descartan grabaciones
automáticamente y **no** se imponen restricciones artificiales. **No se amplía el alcance** a
grabaciones simultáneas.

**Estado vigente y cierre condicionado:** **6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera)** (6.5.F cerrada oficialmente (`55998f5`); 6.5.F.1 cerrada oficialmente; 6.5.F.2 cerrada oficialmente (`5bc2bf2`); 6.5.F.3 cerrada oficialmente (`543a854`); 6.5.F.3 bis cerrada oficialmente (`e6b169c`); F.4 cerrada oficialmente (`5ad8129`); F.5 cerrada oficialmente (`6541810`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera)). **6.5.E CERRADA OFICIALMENTE el 2026-12-24** (commit `8df3123`).
**INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit `95f9ff9`, publicado en `main`,
sincronizado con `origin/main`, **CI verde confirmada por el propietario**; véase §INC-07): es la
**intervención cerrada oficialmente antes de PUB-STEAM.3** y no se reabre. **No reabrir** bloques cerrados ni repetir
comprobaciones ya superadas salvo impacto demostrado de cambios posteriores. **No se certifica la preparación pública.**

## INC-07 — Atribución de grabaciones sin identidad acreditada (**CERRADA OFICIALMENTE el 2026-12-23**)

**Estado: CERRADA OFICIALMENTE el 2026-12-23.** El propietario confirmó la **CI verde** del
commit de consolidación **`95f9ff9ae71d7cb2de458282167bc20e5693cd4d`**
(`fix: corregir la atribución de grabaciones y consolidar INC-07`), **publicado en `main` y
sincronizado con `origin/main`**; **ChatGPT certificó el cierre oficial de INC-07 con fecha
2026-12-23**. Es la **intervención cerrada oficialmente antes de PUB-STEAM.3** y **no se reabre**; antes de
ella, **PUB-STEAM.2.C** cerró oficialmente como último subbloque PUB-STEAM. La rectificación
estructural de identidad del
observador de sesiones se completó en el patrón **R1.4 → R2.A → R2.A.1 → R2.B → R2.C → R2.C.1 →
R2.C.2 → R2.C.3**. El último eslabón (**R2.C.3**) fue preparado por ChatGPT e integrado
exactamente por DeepSeek; la auditoría técnica y la validación real fueron realizadas por
ChatGPT (2026-12-23). **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).**
**PUB-STEAM.2.C permanece cerrado oficialmente**.

### Qué quedó integrado

- **R1.4 — cierre diagnóstico mediante `tauri::RunEvent::Exit`.** Corrige la causa raíz: el código
tras `.run(...)` en `main()` nunca se ejecutaba (`tao::EventLoop::run` no retorna). Se sustituye
por `.build(...).run(|_app_handle, evento| { if matches!(evento, tauri::RunEvent::Exit) {
diagnostico_captura::cerrar_captura(); } })`. **Validación real del cierre superada.** **NO
reabrir.**
- **R2.C.3 — conservación de la evidencia contextual del ejecutable.** Paquete de integración
`INC-07.A.5.2.B.R2.C.3-integracion.zip` (501659 B, SHA-256
`f0f5f84019973666b2ffd4a4c7ab3445600a6e94fc37aa48e52c9653a1ac0a0d`), integrado exactamente
sobre R2.C.2. Cuatro ficheros modificados (`evidencia_proceso.rs`, `proceso_linux.rs`,
`regresion_inc07_a52b_r2a.rs`, `regresion_inc07_a52b_r2c1_arranque.rs`).
  - **Exclusión de ejecutables del sistema** como representantes ilegítimos.
  - **Selección contextual conservadora bajo Wine** (preloader Wine, `comm` exacto y único, ruta
Windows no de sistema, primer candidato ejecutado).
  - Evidencia contextual **transitoria** (`#[serde(skip)]`), sin rutas.
  - **Sin cambios en los contratos de persistencia ni IPC**; **sin modificación de las
expectativas históricas**. Cero constructores literales externos de `EvidenciaDeArgumentos`;
sin efecto en contratos de igualdad/serialización observados.

### Validación integral (medida; sintética + estática)

Rust **2247 superadas, 0 fallidas, 36 ignoradas** con **2 hilos**, **4 hilos** y **paralelismo
predeterminado** (idéntico resultado). Las **tres pruebas ignoradas específicas de R1** superadas
**aisladamente** (`r11_guardado_real_sin_escritura_diagnostica_bajo_cerrojos`,
`r13_guardado_con_observador_activo`, `r13_refresco_activo_emite_escaneo_y_refresco`). **Clippy
estricto RC=0**; **cargo audit RC=0** (0 vulnerabilidades, 7 avisos preexistentes); **npm run
build RC=0**; **git diff --check RC=0**. **Almacenes persistidos intactos** durante la validación
automatizada.

### Validación real auditada por ChatGPT (2026-12-23; evidencia real, no ejecutada aquí)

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

### Límites y decisiones vigentes

### Límites y decisiones vigentes

- **INC-07 CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación `95f9ff9`, publicado en
  `main`, sincronizado con `origin/main`, **CI verde confirmada por el propietario**); **no se
  reabre**. Es la **intervención cerrada oficialmente antes de PUB-STEAM.3**.
- **PUB-STEAM.3 CERRADA OFICIALMENTE (VR-01–VR-04, 32/32; CI verde de `6bf19d8` confirmada por el propietario).** **PUB-STEAM.2.C permanece cerrado oficialmente.**
- **INC-09 CERRADA OFICIALMENTE el 2026-12-23 por ausencia de defecto acreditado en Thoriapp**
  (commit de consolidación documental y acreditación del cierre `478ab5c`, publicado y con CI
  verde confirmada por el propietario; prioridad baja; no se reabre). El propietario observa
  que **`Shift+F2` activa MangoHud en ambos juegos cuando coexisten**; las ventanas temporales coincidentes de las grabaciones **corroboran el
  comportamiento observado**, pero **no constituyen una auditoría interna de MangoHud** (no
  investigado). **Criterio funcional aprobado:** un juego bajo condiciones controladas; la
  ejecución/grabación simultánea de varios juegos no es representativa ni requisito funcional.
  Se conservan integridad de datos y atribución correcta. **No se amplía el alcance** para
  gestionar grabaciones simultáneas.
- **No se afirma** que la ruta original del `lsass` histórico esté demostrada. **No se realiza**
  atribución retrospectiva ni migración de grabaciones antiguas.
- **No se declara preparada la primera versión pública.**
- Las fixtures sintéticas de PoE 2 / `lsass` **no** son la topología real del equipo; un fixture en
  verde no demuestra detección real.

### Trazabilidad histórica (estados anteriores, superados)

Lo que sigue **describe estados ya superados** y se conserva solo como historia; **no es el
estado vigente**.

- El **intento D0** fue rechazado y retirado; no se recupera.
- Un **arreglo localizado posterior** en `sessions.rs` y `sessions_service.rs` pasó las pruebas
automáticas pero **falló en la validación real**; el propietario lo **revirtió** (`git restore`,
sin commit). **No se conserva ni se recupera.** Evidencia posterior: sesiones
`ses_20261222125436` y `ses_20261222132911` (AppID 2694490, `nombre_observado` null, sin
grabaciones vinculadas). La causa exacta no está demostrada.
- **R2.A** sustituyó la cobertura por fixtures que recorren la transformación real de argumentos;
**R2.A.1** reescribió `regresion_inc07_a52b_r2a.rs` con topología sintética (5 superadas / 5
fallidas, rc=101, las cinco por la misma causa: el representante elegido era el auxiliar
`lsass`).
- **Discrepancia histórica de hashes de `main.rs`** (causa no establecida; pendiente para el
propietario).

**Nota de procedimiento.** Esta intervención es **exclusivamente documental** (formalización del
cierre oficial de INC-07 y traspaso a la evaluación formal de PUB-STEAM.3): no se modificó
código Rust, frontend, pruebas, fixtures, persistencia, dependencias, versiones ni CI. No se
ejecutaron formateadores. No se realizó staging, commit, push ni etiquetas. `git diff --check`
RC=0; `docs/MEJORAS_FUTURAS.md` no se modificó.
