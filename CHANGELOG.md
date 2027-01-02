# Changelog

Cambios relevantes de Thoriapp. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y el proyecto usa [versionado semántico](https://semver.org/lang/es/).

## [Unreleased]

### 8.E.2.C — Ficha de juego, hardware y compatibilidad (2027-01-02)

- Localización ES/EN de ficha, hardware, requisitos, compatibilidad, ProtonDB, anti-cheat y Proton Pulse; 344 claves por idioma. Requisitos recomendados informativos, estado de ejecución desconocido explícito, datos originales y autoridad Rust preservados. R1 corrige exclusivamente dos consultas accesibles de prueba.
- Producción `32633b1`, CI verde confirmada; 2641 frontend, 2296 Rust, 23 Bash dinámicas (4960 distintas), un control estático y VR-8E-C 15/15 con tres capturas revisadas. Cierre documental condicionado a su CI. Detalle y reservas en STATUS.md.

### 8.E.2.B — Biblioteca instalada e histórica (2026-12-30)

- Localización ES/EN de biblioteca, tarjetas, avisos persistentes, recuentos, estados y accesibilidad; 219 claves por idioma. Terminología de juegos no detectados sin inferir desinstalación. R1 estabiliza una prueba preexistente de useBenchmarks sin cambios productivos.
- Producción `0fe3b36`, CI verde confirmada; 2593 frontend, 2296 Rust y 23 Bash dinámicas (4912 distintas), un control estático y VR-8E-B 13/13. Cierre oficial `34d171b`, CI verde confirmada. Detalle y reservas en STATUS.md.

### 8.E.1 y 8.E.2.A — Auditoría, navegación y mensajes comunes (2026-12-30)

**Registro histórico (2026-12-30):** cierre de 8.E.1 y 8.E.2.A acreditado mediante `4836862`, CI verde confirmada por el propietario. La cabecera de C prevalece. 8.0–8.D cerradas; cierre documental de 8.D `1dd5cc3`, CI verde confirmada por el propietario. 8.E.1 auditoría y diseño completados técnicamente. 8.E.2.A consolidada en producción mediante `b48d34e`, CI verde confirmada por el propietario. En aquel momento B era la siguiente actuación; véase el registro vigente de B.

- 8.E.1: recopilación de 317 fuentes de 328 rutas rastreadas (11 imágenes binarias excluidas), auditoría e inventario modular de 109 archivos TS/TSX; 7462 registros AST candidatos, no equivalentes a traducciones ni clasificación semántica exhaustiva. Diseño incremental sin dependencias nuevas, recursos tipados locales y separación entre presentación y dominio. Completar revisión semántica por módulo.
- 8.E.2.A: Sidebar/Topbar, pestañas e índices contextuales, cabecera de ficha, barrera de errores, confirmaciones y avisos propios de App. 33 a 122 claves por idioma; mensajes diferidos con parámetros originales, acciones con identidad estable, temporizador de 3500 ms independiente del idioma y deduplicación. A.3.3 auditada sin cambios adicionales. R1 de A.1 corrige VIS-8E.01 (salto de eslogan inglés); R1 de A.2 corrige exclusivamente dos defectos de pruebas (perfil inicial y retorno de afterEach). No se requiere otro R1/R2 en el alcance acreditado.
- Base `1dd5cc387c8e6e10e9bceeb42ee25981f09a3049`; producción `b48d34e`, 22 rutas modificadas, +1012/−201; propietario confirma push, árbol limpio, CI verde y comprobación previa de 328 huellas. Evidencia final `8.E.2.A.3.2-integracion-avisos.zip`, SHA-256 `a6ce520ebae4a73874ee38354d9e43aecfbd8b0e9986c03aea6d8ed0bf2edf08`, manifiesto 57/57, 524 focalizadas incluidas en la suite completa, TypeScript y build RC=0. Auditorías independientes favorables de los incrementos y correcciones.
- Validación acumulada: 2580 frontend (110 archivos, cero fallidas), 2296 Rust y 23 Bash dinámicas = 4899 pruebas distintas; un control estático adicional. Rust (36 ignoradas históricas, 2/4/default), Clippy, Bash y auditorías se conservan de 8.D por invariancia, no son nuevas ejecuciones locales. CI confirmada por el propietario, sin logs de CI nuevos. VR en CachyOS: A.1 11/12 inicialmente, defecto visual corregido y confirmado por el propietario (sin desglose individual de R1); A.2 10/10; A.3.1 8/8 tras aclarar que el botón de carga pertenece a D y verificar el diálogo con captura; A.3.2 5/5. No se certifica una nueva compilación de producción real ni preparación pública.
- Continuidad: un parche integral por módulo funcional, una integración y suite integral por módulo, validación real agrupada; subdividir solo por riesgo objetivo. B biblioteca instalada e histórica (pluralización, cobertura, estados vacíos, terminología juegos no detectados); C ficha/hardware/compatibilidad; D perfiles; E optimización/comandos; F acciones de pruebas/utilidades. Mantener 8.F–8.J reservadas, Rust como autoridad, identificadores, comandos, rutas, datos originales y ordenación/búsqueda técnica intactos. Formatos regionales solo de presentación. No nuevas dependencias, migraciones, permisos ni versiones. MF-002 parcialmente implementada; privacidad aplazada; MF-001 integrada en MF-004, MF-003/004 no autorizadas. DEP-01–04, INC-03 residual, F19.1/F19.6 y validación empírica C–F pendientes según alcance anterior. Steam exclusivo y mínimo privilegio obligatorios.

### 8.D — Configuración y preferencia del observador (2026-12-29)

**Registro histórico:** 8.D oficialmente cerrada mediante `1dd5cc3`, CI verde confirmada por el propietario el 2026-12-29. Véase la cabecera de 8.E para el estado vigente.

- Añadido: Configuración con engranaje inferior, navegación/guardas y foco, radios exclusivos auto/es/en, cambio inmediato, persistencia y explicación bilingüe; localización de su acceso lateral e indicador. Se conserva Gestión de datos y MangoHud.

- Cambiado (MF-002, alcance autorizado): observador opcional activo por defecto sin preferencia explícita, respetando valores guardados y apagado ante error inicial de lectura. Toggle en Configuración e indicador lateral; Rust confirma el estado y comunica los fallos de guardado sin revertir el estado en memoria. Coordinación única de solicitudes y reintentos, sin cambios de esquema ni de motor de detección.

- Corregido: R1, cuatro fallos de pruebas de App por fixture y aislamiento de mocks; R2, VIS-8D.01/02, encabezados homogéneos y mensaje transitorio accesible sin destello ni reflujo. Sin cambios de lógica Rust en R2.

- Validación acumulada: 2565 frontend en 110 archivos, 2296 Rust (2/4/default; 36 ignoradas históricas), 23 Bash dinámicas y un control estático; 4884 pruebas distintas, cero fallidas. 42/42 controles reales acumulados en CachyOS. CI productiva verde confirmada por el propietario. MF-002 parcialmente implementada; evaluación de privacidad aplazada. DEP-01–04 abiertas. Sin cambios de versiones, dependencias, permisos, datos históricos ni soporte exclusivo Steam. Detalle y reservas en STATUS.md.

### 8.C — Infraestructura i18n y arranque (2026-12-29)

**Registro histórico:** 8.0 cerrada mediante `fc50386`; 8.A y 8.B oficialmente cerradas mediante `fe627b4`. 8.C acreditada mediante producción `ebd63d3` y oficialmente cerrada mediante `44e1b5f`, con CI verde de ambos commits confirmada por el propietario el 2026-12-29. El alcance y las limitaciones de 8.C se registran a continuación; el estado posterior de 8.D figura en la cabecera vigente.

- Implementación: 14 rutas (8 modificadas, 6 nuevas), +579/−20; `src/i18n/recursos.ts` define tres claves de arranque ES/EN y parámetros tipados; `idioma.ts` resuelve `auto`/`es`/`en`, prioriza las preferencias válidas de WebKit y usa inglés como respaldo. Clave exclusiva `thoriapp.language.preference`; estados de persistencia `saved`, `default`, `invalid`, `unavailable`. Fallos de almacenamiento no bloquean i18n ni se presentan como guardado confirmado. Una instancia por arranque, `ProveedorIdioma`/`useIdioma` con `useSyncExternalStore`, actualización reactiva y evento `languagechange`; atributo `lang` antes de React, mensajes de carga/error localizados, diagnóstico de consola conservado y noscript bilingüe. UX-06 intacta. En 8.C aún no había selector de idioma; la interfaz existente conservaba textos en español hasta su localización por módulos. Sin cambios de Rust, IPC, catálogo, datos históricos, observador, consultas Steam, versiones, dependencias, CSP ni permisos.
- Validaciones: 2546 frontend, 2291 Rust, 23 Bash dinámicas y un control estático; 19/19 criterios reales acumulados en CachyOS. Auditoría independiente favorable; sin R1. DEP-01–04 abiertas; reservas y detalle en STATUS.md. La siguiente intervención fue 8.D, registrada arriba.

### 8.A–8.B — Diagnóstico y diseño i18n (2026-12-29)

- 8.0 cerrada mediante `fc50386`, CI verde confirmada por el propietario. Recopilación y diagnóstico favorables en alcance con reservas; inventario de candidatos no exhaustivo. Diseño general aprobado: i18n local tipada sin nuevas dependencias, preferencia auto/es/en en localStorage, respaldo inglés, cambio inmediato y arranque localizado.
- Configuración con engranaje, radios de idioma y traslado del Toggle del observador, indicador lateral conservado y estado confirmado por Rust; el diseño original preveía el observador apagado por defecto (política sustituida en 8.D). Catálogo técnico único, contratos semánticos y datos históricos preservados; sin migraciones autorizadas. Plan 8.C–8.J en planificación y STATUS.
- Consolidación exclusivamente documental; sin nuevas pruebas ni cambios de código, versiones, dependencias o CI. Publicada mediante `fe627b4`, CI verde confirmada por el propietario.

### 8.0 — Apertura documental de internacionalización (2026-12-29)

- 6.5.G oficialmente cerrada mediante `1d88c16`, CI verde confirmada por el propietario. Fase 7 reservada sin ejecución prevista antes de publicar; fase 8 autorizada, sin implementación de i18n. Fases 9 y 10 pendientes.
- Se consolida el traspaso a 8.A (auditoría) y 8.B (diseño previo a implementación). Se preservan contratos, datos, deudas y alcance exclusivo Steam. Sin cambios de código, pruebas, versiones, dependencias ni CI; publicación y CI de 8.0 acreditadas mediante `fc50386`.

### 6.5.G — Evaluación residual y consolidación final (2026-12-29)

- Producción `bdfb981` con CI verde confirmada por el propietario: se retira la fuente incompatible de PulseAudio de CS2, se reclasifica el ajuste como heurístico y opcional, se conserva su posición y valor, y se añade una regresión para todas las fuentes del catálogo. Allowlist y lógica de producción Rust intactas. Dos archivos, diff +21/−4. Se conserva la compatibilidad posicional con perfiles antiguos. No se acredita beneficio del ajuste en una partida.
- Integración y auditoría B.R.3 favorables: 8/8 frontend, URL 10/10 y reglas 12/12 Rust, TypeScript y Clippy estricto RC=0; VR 6/6 CachyOS. Primer RC=101 de URL explicado por el ejecutor como directorio incorrecto, log original sobrescrito (reserva no bloqueante); ejecución correcta acreditada.
- B/C/E: evaluación residual favorable con reservas; criterios originales completos no localizados, matriz reconstruida GR-01–GR-18 en STATUS.md. Se conservan evidencias integrales F.4 (`dbb844e`) por trazabilidad: seis documentos hasta `73d8e2c`, dos modificaciones B.R.3 esperadas hasta `bdfb981`; comprobación de base antes de integrar. No se declaran recuentos nuevos de suites sobre `bdfb981`. D.4 y D.4.F oficialmente cerradas mediante `73d8e2c`, CI verde confirmada por el propietario; F cerrada mediante `ffba186`.
- Esta consolidación es exclusivamente documental. No modifica dependencias, versiones, seguridad, persistencia ni política de CI. Se mantienen los aplazamientos y límites documentados, incluida validación empírica estadística y DEP-01–04 antes de distribuir; no se certifica preparación pública. El cierre oficial de 6.5.G y de su corrección residual requiere integración exacta, auditoría documental favorable, publicación de esta consolidación y CI verde confirmada por el propietario, que conserva la decisión de cierre. No se inventa el hash del commit documental ni se certifica preparación pública.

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
- Docker: dos instalaciones con Node 22.23.4, npm 10.9.9, NODE_ENV=production, usuario sin privilegios, 312 paquetes por ejecución y 318 fuentes preservadas. TypeScript, build, Clippy estricto RC=0; frontend 2507/2507 (105 archivos), Rust 2277 superadas, 0 fallidas, 36 ignoradas históricas; total funcional 4784, más 23 regresiones dinámicas Bash = 4807; un control estático adicional (24/24 controles SEG-05). Sin matriz Rust 2/4 por ausencia de cambios de persistencia o concurrencia.
- C.5.2, CachyOS (2026-12-28): 10/10 comprobaciones registradas. Rechazo de Node 22.24.0, selección temporal de Node 22.23.4 verificado por SHA-256 en directorio personal (npm 10.9.9), sin sustituir el Node global; ejecución sin privilegios, dos instalaciones de 312 paquetes, 11/11 hashes (package.json, package-lock.json, Cargo.lock y ocho iconos) idénticos desde antes de la segunda instalación hasta la comprobación final, Git sin cambios inesperados. El propietario confirma arranque en desarrollo, compilación y arranque de producción, biblioteca, carátulas, perfiles e historial conservados. No se aportó log completo de compilación de producción; se registra confirmación expresa del propietario.
- En aquella validación DEP-01 seguía abierta: las instalaciones en Docker y CachyOS notifican seis vulnerabilidades (dos moderadas, cuatro críticas); npm audit de producción en Docker devuelve cero. En aquella intervención no se acreditó la causa ni el alcance de desarrollo; E.1 de SEG-04 acredita la discrepancia actual, no cada ejecución histórica. Cargo audit RC=0 con ocho avisos conocidos. Sin actualización de dependencias ni `npm audit fix`.
- C.6.B: prototipo `thoriapp-benchmark-prototipo-v2.html`, ignorado y nunca versionado, archivado reversiblemente fuera del repositorio por el propietario; SHA-256 `e724db351fd9e489a802894d968cd527e8260060f7ce67cf710ac6ed257d7854` coincidente en origen y copia antes de retirar el original. Ausencia en el workspace confirmada en C.6.C.1. Se conserva regla de exclusión.
- Evidencias: `6.5.G.D.4.C.3-parche.zip` (SHA-256 `beaabe299cc80e8cd67aeb270897dc1090c5ed32eac77b7359e8c21cccf2d855`) y `6.5.G.D.4.C.4-integracion.zip` (SHA-256 `2fe0b1d452c0c35182de2ff0bb65c7d61c1a68b8afde9c6a4c40badf31f2a4c2`). Auditoría C.5.1 favorable: 22/22 y 30/30 hashes internos, siete archivos finales idénticos; sin R1. Integración registrada: 39/39 hashes base y post, solo nueve rutas autorizadas.

### 6.5.G.D.4.B — SEG-09: frontera de lanzadores externos (2026-12-28)

- Base `ffba18609793159944d93d732fd27e69fc550dfa`; producción `c8a6fbc`, CI verde confirmada por el propietario. SEG-09 oficialmente cerrada mediante `8178375`, con CI verde confirmada por el propietario.
- `covers.rs` aplica la política central de soporte antes de consultar carátulas; rechaza lanzadores desconocidos y deshabilitados, condiciona el fallback de Lutris a su soporte y limita el diagnóstico a fuentes admitidas. Steam sigue siendo el único lanzador soportado. El fallback hacia Lutris queda inactivo; se conservan las alternativas existentes de CDN e imagen, las implementaciones externas y los datos históricos. Sin cambios de frontend, IPC, persistencia, permisos, dependencias ni política central.
- Integración B.2 + R1 exacta: `src-tauri/src/covers.rs` (+310/−41) y `docs/CODE_MAP.md` (+5/−1), total +315/−42. Siete regresiones nuevas, tres pruebas adaptadas y ninguna retirada; 41 pruebas de carátulas. R1 corrige exclusivamente `clippy::type_complexity` mediante alias de tipo privado (+3/−1), sin excepciones ni cambios funcionales.
- Validación acumulada: frontend 2507/2507 (105 archivos), TypeScript, build y npm audit de producción (0 vulnerabilidades) de B.2; cargo audit de B.2 RC=0, ocho avisos conocidos sin cambios. R1: Rust 2277 superadas, 0 fallidas, 36 ignoradas históricas; 41/41 focalizadas, 7/7 regresiones SEG-09; Clippy estricto RC=0. Total 4784 sin duplicar suites. No se repiten frontend ni auditorías en R1; no se ejecuta matriz Rust 2/4 por ausencia de cambios de persistencia o concurrencia.
- Validación real B.3, CachyOS, 2026-12-28, comunicada por el propietario: VR-SEG09.01 arranque, .02 Mi biblioteca, .03 reescaneo, .04 juegos no detectados, .05 perfiles, .06 diagnóstico de carátulas, .07 integridad del historial: 7/7 OK, sin observaciones. No se adjuntó captura del diagnóstico; se acepta la confirmación del propietario junto a las regresiones de ausencia de acceso.
- Alcance del cierre: frontera de carátulas y diagnóstico de lanzadores deshabilitados. No se acredita explotación previa ni aislamiento universal de archivos o red. Antes de reactivar lanzadores externos se deberán evaluar sus lecturas locales, resolución de rutas, límites de recursos y destinos de red. No se reabren PUB-STEAM, INC-05 ni INC-07; INC-03 residual sigue aplazado. No se certifica preparación pública.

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

### 6.5.F.C — Validación final y cierre

- UX-01–UX-08 acreditadas; F.5 cerrada oficialmente mediante `6541810` con CI verde confirmada por el propietario.
- Base de auditoría `6541810`; validación integral inicial: 2492 frontend y 2266 Rust superadas, 36 ignoradas; validación real general 30/30 en CachyOS comunicada por el propietario.
- C.3 bis: eliminación colectiva exclusivamente del grupo sin asociación, con confirmación de IDs, cancelación por Escape y transacción Rust que verifica conjunto exacto, duplicados y colisiones externas. C.3 ter: retorno lateral desde detalle histórico de Benchmarks, conservando desplazamiento y foco mediante el mecanismo existente.
- Integración de 11 archivos (+187/−22); R1 resuelve E0505 trasladando el predicado al closure transaccional. Evidencia `6.5.F.C.3-bis-ter.C.R1-evidencias.zip`, SHA-256 `b943a32d4dab5c35aca69f1a682afd3f9a559b84a5eb2c49e9ccb6d44f69fc14`.
- Validación final: TypeScript, build y Clippy estricto RC=0; frontend 2496/2496 (104 archivos); Rust 2267 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado). Total 4763 sin duplicar suites; npm audit 0 vulnerabilidades, cargo audit RC=0 con siete avisos conocidos permitidos.
- Validación real específica del propietario en CachyOS: VR-TER 6/6, VR-BIS 11/11, sin observaciones. Total final 47/47 entre ambas rondas, no una única ejecución sobre la misma base. Producción `803e6fb` con CI verde confirmada por el propietario.
- Cierre oficial de F condicionado a CI documental verde. 6.5.G no iniciada; MF-001 integrada en MF-004, MF-002–004 pendientes de estudio, DEP-01–04, F19.1/F19.6 e INC-03 residual sin cambios. No se certifica preparación pública.

### Mejorado — 6.5.F.5 (UX-06)

- **6.5.F.5 — UX-06: cierre oficial.** Producción `6ab0d28`, cierre documental `6541810`, ambos con CI verde confirmada por el propietario.
- Arranque corporativo sin blanco observado, logotipo adaptable de 480 px, presentación mínima de 2000 ms y fade-in de 350 ms con reducción de movimiento. Inicialización React en paralelo.
- Frontend 2492/2492, Rust 2266 superadas previamente; validación final de producción 5 arranques y 7/7 criterios (~2,5 s). Véase `STATUS.md` y `docs/validacion-real.md`.

### Mejorado — 6.5.F.4 (UX-05)

- **6.5.F.4 — UX-05: cierre oficial.** Producción `522b567`, cierre documental `5ad8129`, ambos con CI verde confirmada por el propietario.
- Cuadrícula de Perfiles por juego, controles de perfiles y hardware en cabecera, retirada del panel lateral, Gestión de datos y distribución adaptable de Benchmarks. Sin cambios de Rust, IPC ni persistencia.
- Frontend 2477/2477, Rust 2266 superadas y 36 ignoradas en cada modalidad, validación real 40/40. Véase `STATUS.md` y `docs/validacion-real.md`.

### Mejorado — 6.5.F.3 bis (UX-08 de 6.5.F)

- **6.5.F.3 bis — UX-08 (6.5.F): cierre oficial (2026-12-26).** Producción `2b7767e1d354becb28ffe0a518bb03544a8249e3`, cierre documental `e6b169ce8ab6db281d029059fbb4e7f8c44060dd`, ambos con CI verde confirmada por el propietario.
- Comparaciones centralizadas por juego; retirada del destino global y contador lateral. Fichas históricas con grabaciones o comparaciones; recuperación excepcional sin ficha y borrado global sujeto a confirmación desde Gestión de datos de Mi biblioteca. Sin cambios del motor ni persistencia.
- B.1.R1 y B.2.R1: correcciones de mocks y navegación histórica (INC-08.R13). Frontend 2448/2448; Rust 2266 superadas, 36 ignoradas y 0 fallidas con 2, 4 y paralelismo predeterminado; validación real 7/7 + 10/10. Detalle en `STATUS.md` y `docs/validacion-real.md`.

### Mejorado — 6.5.F.3

- **6.5.F.3 — UX-07: cierre oficial (2026-12-24).** Producción `eab33c5e24e6d9f03b9bade2058008d5a7c979f4`, cierre documental `543a854`, ambos publicados con CI verde confirmada por el propietario.
- Barra lateral simplificada y textos de detección de juegos actualizados, sin cambios de lógica.

### Mejorado — 6.5.F.2

- **6.5.F.2 — UX-02, UX-03 y B3: cierre oficial.** Producción `ce0e222`, cierre documental `5bc2bf2`, ambos publicados con CI verde confirmada por el propietario. F2-A01–F2-A12 conformes; B3 validada 8/8.
- Cabeceras persistentes, retornos contextuales y controles coherentes en ficha, pruebas y comparaciones. B3 validada (8/8); 2430/2430 pruebas frontend. Detalle en `STATUS.md` §6.5.F.2.

### Corregido — 6.5.F.1

- Diálogos de tres acciones: cuadrícula adaptable, dimensiones uniformes y comportamiento conservado (UX-01).
- Etiqueta «Eliminar todos los perfiles», sin alterar confirmación ni borrado (UX-04).
- **6.5.F.1 — UX-01 y UX-04: acreditación técnica (2026-12-24).** Producción `af938c62e290d05f38740fde33b99ae4e1768d03`, publicada en main con CI verde confirmada por el propietario. Auditoría independiente favorable; 56/56 pruebas focalizadas (incluidas en las 2421/2421 de frontend), TypeScript y build correctos. VR-F1.1 8/8 y VR-F1.2 5/5 en CachyOS, comunicadas por el propietario y capturas revisadas. Cierre oficial acreditado mediante `cb5855a`, publicado y con CI verde confirmada por el propietario. No se certifica preparación pública.

### Notas — 6.5.E CERRADA OFICIALMENTE (2026-12-24)

- **6.5.E CERRADA OFICIALMENTE el 2026-12-24.** Commit de consolidación documental y acreditación del cierre **`8df3123`**, publicado en `main`, sincronizado con `origin/main` y con **CI verde confirmada por el propietario**. ChatGPT aprueba oficialmente el cierre global tras la auditoría independiente favorable de 6.5.E.C. Evaluación documental 6.5.E.2.A conforme (matriz E2-A01–E2-A08: 8/8, con límites de trazabilidad); el propietario autoriza descartar 6.5.E.2 por innecesariedad técnica, sin implementación, y reorganizar el roadmap sin renumerar 6.5.F ni 6.5.G. El objetivo global de 6.5.E está satisfecho en el alcance exclusivo de Steam. Véase `STATUS.md` §6.5.E.C.
- MF-003 (Diagnóstico y optimización inteligente del sistema) incorporada al registro de propuestas futuras, sin fase asignada ni autorización de implementación.
- INC-03 continúa abierta con alcance residual aplazado; F19.1/F19.6 no corregidas, DEP-01 a DEP-04 pendientes y restantes obligaciones conservadas. 6.5.F y 6.5.G no iniciadas; no se certifica preparación pública. Sin cambios de código ni nuevas validaciones funcionales. La siguiente actuación es la evaluación, diagnóstico y definición del alcance de 6.5.F — Limpieza UX/UI, previa autorización del propietario.

### Notas — 6.5.E.1 e INC-09 CERRADAS OFICIALMENTE (2026-12-23)

- **6.5.E.1 (biblioteca histórica): CERRADA OFICIALMENTE el 2026-12-23.** Commit de
  consolidación documental y acreditación del cierre **`478ab5c`**
  (`docs: consolidar cierre técnico de 6.5.E.1 e INC-09`), publicado en `main`, sincronizado con
  `origin/main`, con **CI verde confirmada por el propietario** (workflow **Verificación #58**,
  duración **2 min 56 s**, comprobada visualmente por ChatGPT mediante captura de GitHub
  Actions); **auditoría documental R1 aprobada por ChatGPT**. Evaluación de cierre 2026-12-23: **matriz E1-01–E1-12
  (12/12) conforme**; **validación real integrada VR-E1 8/8** (2026-12-23, CachyOS, base
  `36e3807`, ejecutada por el propietario y comunicada directamente a ChatGPT); auditorías
  independientes favorables de `/tmp/6.5.E.1-evaluacion-residual.zip` (SHA-256
  `9b36b649347d76cdcd7a1428f89c3f4acb8f048f306629335666b4a3df5e8910`) y
  `/tmp/6.5.E.1-cobertura-residual.zip` (SHA-256
  `dfd7c9dfef36ed4ceb1ac33b1709d435cb31b39eafd11b4227e42add6b9ccc59`); validación automatizada
  previa sobre la base `36e3807` (no reejecutada ahora): Rust 2263 superadas / 0 fallidas / 36
  ignoradas (2, 4 y paralelismo predeterminado), frontend 2421, total 4684; CI verde confirmada
  por el propietario. **Sin cambios de código, pruebas, dependencias ni datos persistidos.**
- **INC-09 (recogida automática, prioridad baja): CERRADA OFICIALMENTE el 2026-12-23 por
  ausencia de defecto acreditado en Thoriapp.** Mismo commit de consolidación documental y
  acreditación del cierre **`478ab5c`**, publicado en `main`, sincronizado con `origin/main`,
  con **CI verde confirmada por el propietario** (workflow Verificación #58). Una sola pulsación de
  `Shift+F2` con dos juegos abiertos produjo dos CSV independientes (~177 ms de separación entre
  nacimientos); sin duplicación, pérdida ni atribución incorrecta acreditadas; el mecanismo
  interno de MangoHud no está demostrado ni se ha investigado. **Criterio funcional aprobado:**
  Thoriapp mide el rendimiento de un juego bajo condiciones controladas y la ejecución/grabación
  simultánea de varios juegos no es representativa ni requisito funcional de la primera versión
  pública. Se conservan las obligaciones de integridad de datos y atribución correcta; sin
  gestión avanzada de grabaciones simultáneas, sin descarte automático y sin restricciones
  artificiales.
- **INC-03 permanece abierta con todo su alcance residual aplazado** hasta la futura
  reincorporación de lanzadores externos; no bloquea el avance dentro del alcance público
  exclusivo de Steam y no se declara resuelta. **Siguiente actuación en aquel momento: evaluación y definición
  del alcance de 6.5.E.2** (posteriormente descartada el 2026-12-24; véase 6.5.E.C). **6.5.F y 6.5.G no
  iniciadas; DEP-01 a DEP-04 pendientes; F19.1 y F19.6 aplazadas; MF-001 y MF-002 sin
  autorización de implementación. No se certifica la preparación pública.**

### Notas — INC-05 CERRADA OFICIALMENTE (2026-12-23)

- **INC-05 (portadas históricas y nombre visible): CERRADA OFICIALMENTE el 2026-12-23.** ChatGPT aprobó técnicamente el cierre; el propietario publicó el commit de producción **`c1f11a7`** (`fix: corregir portadas de Steam y nombres de la biblioteca histórica`), en `main`, sincronizado con `origin/main`, con **CI remota verde confirmada por el propietario**. La documentación de cierre se consolidó en el commit **`36e3807`** (`docs: cerrar oficialmente INC-05 y consolidar traspaso`), publicado y con **CI verde confirmada por el propietario**; no queda ninguna formalización documental pendiente. Fundamentos: diagnóstico de causas raíz acreditado; implementación y rectificación auditadas; integración exacta de INC-05.C.2 (SHA-256 `fcf07a758df3e874fee0eb06dd898dfc75f424f8ca499374dc08ee40856e36e8`); auditoría independiente **INC-05.C.3 aprobada**; validación automatizada acreditada (Rust **2263** superadas / 0 fallidas / 36 ignoradas a **2 hilos, 4 hilos y paralelismo predeterminado**; regresiones INC-05 **3/3**; portadas **34/34**; Vitest focalizado **47/47**; Vitest completo **2421** superadas en **100 archivos**; `tsc --noEmit`, Clippy estricto (`-D warnings`) y build correctos; `npm audit --omit=dev` **0 vulnerabilidades**; `cargo audit --file Cargo.lock` RC=0 con **7 avisos permitidos preexistentes**; `git diff --check` RC=0); validación real **INC-05.D 8/8** del propietario el 2026-12-23 (CachyOS, Deskrawl, AppID 4623570: D.1.1 portada correcta en Mi biblioteca; D.1.2 otro juego conserva su portada; D.1.3 Re-escanear mantiene las portadas; D.2.1 desinstalado desaparece de Mi biblioteca; D.2.2 aparece en la biblioteca histórica con portada en escala de grises; D.2.3 nombre visible con capitalización original; D.2.4 Ver pruebas abre la grabación; D.3.1 reinstalado vuelve a Mi biblioteca con portada y desaparece del histórico); consolidación documental auditada. **Corrección:** la ruta tradicional del CDN de Steam (`/steam/apps/{appid}/library_600x900.jpg`) devolvía **HTTP 404** para Deskrawl en los tres dominios comprobados; Steam conservaba su portada en **librarycache** bajo subdirectorios **hash**; Thoriapp no consultaba adecuadamente dicha caché para Steam y la biblioteca histórica dependía únicamente de la portada remota; además el nombre normalizado para identidad (`norm_game_name`) se reutilizaba como etiqueta visible (`deskrawl` en minúsculas). Se corrigió la resolución local de portadas de Steam en `covers.rs` (esquemas hash `<appid>/<hash>/`, directo y plano antiguo; tres raíces de Steam; fallbacks preexistentes conservados), su reutilización en `GameCardHistorica` mediante `useLocalCover` con un descriptor mínimo (`CoverRef`), la separación del nombre normalizado (interno, no serializado) de la presentación visible (`display_game_name`) preservando las reglas de identidad, y las regresiones de decodificación, invalidación de caché y respuestas IPC obsoletas. **Sin dependencias nuevas, sin migraciones y sin modificaciones retrospectivas de datos.** **Limitaciones conservadas:** la disponibilidad de portada depende de que exista un recurso local o remoto válido (si no existe ninguno, se mantiene el marcador visual); no se inventan nombres comerciales ni capitalización sin evidencia; las validaciones reales no acreditan todas las posibles instalaciones y configuraciones de Steam; los 7 avisos permitidos de Cargo siguen siendo preexistentes y no se declaran resueltos; no se certifica todavía la preparación pública de Thoriapp. **Estado histórico en el momento de esta nota (2026-12-23): INC-05 era entonces la última intervención cerrada oficialmente.** Ese estado quedó superado por la Nota de cierre oficial de 6.5.E.1 e INC-09 (2026-12-23): **6.5.E.1 CERRADA OFICIALMENTE el 2026-12-23** e **INC-09 CERRADA OFICIALMENTE el 2026-12-23** mediante el commit de consolidación documental y acreditación del cierre **`478ab5c`** (`docs: consolidar cierre técnico de 6.5.E.1 e INC-09`), publicado en `main`, sincronizado con `origin/main`, con **CI verde confirmada por el propietario** (workflow Verificación #58). INC-01/02/04/06/07/08 y PUB-STEAM.3 permanecen cerradas; INC-03 permanece abierta con todo su alcance residual aplazado; 6.5.E.2/6.5.F/6.5.G no iniciadas ni autorizadas para implementación. Véase STATUS.md §INC-05.

### Notas — INC-05 técnicamente validada; pendiente de publicación y CI verde para cierre oficial (2026-12-23; **estado histórico, después cerrada oficialmente — véase la nota de cierre oficial más arriba**)

- **INC-05 (portadas históricas y nombre visible): TÉCNICAMENTE VALIDADA el 2026-12-23; pendiente de publicación y CI verde para cierre oficial.** La ruta tradicional del CDN de Steam (`/steam/apps/{appid}/library_600x900.jpg`) devolvía **HTTP 404** para Deskrawl (AppID 4623570) en los tres dominios comprobados; Steam conservaba su portada en **librarycache** bajo subdirectorios **hash**; Thoriapp no consultaba adecuadamente dicha caché para Steam y la biblioteca histórica dependía únicamente de la portada remota; además el nombre normalizado para identidad (`norm_game_name`) se reutilizaba como etiqueta visible (`deskrawl` en minúsculas). **Corrección:** resolución local de portadas de Steam en `covers.rs` (esquema hash `<appid>/<hash>/`, directo y plano; tres raíces de Steam; conservando los fallbacks preexistentes) y su reutilización en `GameCardHistorica` mediante `useLocalCover` con un descriptor mínimo (`CoverRef`), sin inventar un `Game`; separación del nombre normalizado (interno, no serializado) de la presentación visible (`display_game_name`), preservando las reglas de identidad; regresiones de decodificación, invalidación de caché y respuestas IPC obsoletas corregidas. **Sin dependencias nuevas, sin migraciones y sin modificaciones retrospectivas de datos.** **Auditoría independiente INC-05.C.3 aprobada**; validación automatizada (Rust 2263 superadas/0 fallidas/36 ignoradas a 2 hilos, 4 hilos y paralelismo predeterminado; regresiones INC-05 3/3; portadas 34/34; Vitest focalizado 47/47; Vitest completo 2421 en 100 archivos; `tsc --noEmit`, Clippy estricto y build correctos; `npm audit --omit=dev` 0 vulnerabilidades; `cargo audit` RC=0 con 7 avisos permitidos preexistentes; `git diff --check` RC=0) y validación real **INC-05.D 8/8** del propietario el 2026-12-23 (CachyOS, Deskrawl AppID 4623570: D.1.1 portada correcta en Mi biblioteca; D.1.2 otro juego conserva su portada; D.1.3 Re-escanear mantiene las portadas; D.2.1 desinstalado desaparece de Mi biblioteca; D.2.2 aparece en la biblioteca histórica con portada en escala de grises; D.2.3 nombre visible con capitalización original; D.2.4 Ver pruebas abre la grabación; D.3.1 reinstalado vuelve a Mi biblioteca con portada y desaparece del histórico). **Limitaciones conservadas:** la disponibilidad de portada depende de que exista un recurso local o remoto válido (si no existe ninguno, se mantiene el marcador visual); no se inventan nombres comerciales ni capitalización sin evidencia; las validaciones reales no acreditan todas las posibles instalaciones y configuraciones de Steam; los 7 avisos permitidos de Cargo siguen siendo preexistentes y no se declaran resueltos; no se certifica todavía la preparación pública de Thoriapp. **INC-05 no se declara oficialmente cerrada.** INC-03 e INC-09 permanecen abiertas; INC-01/02/04/06/07/08 y PUB-STEAM.3 permanecen cerradas; 6.5.E.1 abierta; 6.5.E.2/6.5.F/6.5.G no iniciadas. Véase STATUS.md §INC-05.

### Notas — INC-04 CERRADA OFICIALMENTE por no reproducción (2026-12-23)

- **INC-04 (exclusión de juegos instalados de la biblioteca histórica): CERRADA OFICIALMENTE el 2026-12-23 por no reproducción del defecto original en la implementación vigente.** ChatGPT aprobó técnicamente el cierre; el propietario formalizó la publicación del commit de evaluación **`5b8565e`** (`docs: consolidar evaluación de INC-04 por no reproducción`), con **CI remota verde confirmada por el propietario**. Fundamentos: auditoría estática independiente de ChatGPT (INC-04.A.2); INC-04.A.3 **6/6** e INC-04.A.4 **8/8** comprobaciones reales con Deskrawl = **14/14** favorables; **sin modificación del código de producción**; **sin causa raíz original demostrada**; **sin atribuir la desaparición del defecto a ningún commit concreto**; auditoría documental **INC-04.E.2 aprobada**. No se inventa el hash de la futura formalización documental. Limitaciones conservadas: la cobertura parcial no acredita ausencia física ni desinstalación; «juegos no detectados» no equivale necesariamente a desinstalados; no se certifica el comportamiento ante todos los fallos de escaneo; la semántica de cobertura existente no se modifica; no se acredita la causa raíz original; la ausencia de portada histórica y el nombre `deskrawl` en minúsculas quedan como observaciones para evaluar durante INC-05, sin presuponer causa común; la pertenencia «no consta» no demuestra por sí sola un defecto de atribución. **Estado histórico en el momento de esta nota (2026-12-23): INC-04 era entonces la última intervención cerrada oficialmente.** Superado por las notas posteriores: INC-05 CERRADA OFICIALMENTE (`c1f11a7` + cierre documental `36e3807`), PUB-STEAM.3 CERRADA OFICIALMENTE (`6bf19d8`) y **6.5.E.1 e INC-09 CERRADAS OFICIALMENTE el 2026-12-23** (commit de consolidación documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el propietario). PUB-STEAM.3 permanece oficialmente cerrada como último subbloque PUB-STEAM cerrado. INC-03 permanece abierta con todo su alcance residual aplazado; 6.5.E.2/6.5.F/6.5.G no iniciadas ni autorizadas para implementación. Sin cambios de código. Véase STATUS.md §INC-04.

### Notas — INC-04 evaluada favorablemente para cierre por no reproducción (2026-12-23; **estado histórico, después cerrada oficialmente — véase la nota de cierre oficial más arriba**)

- **INC-04 (exclusión de juegos instalados de la biblioteca histórica): EVALUADA FAVORABLEMENTE PARA CIERRE POR NO REPRODUCCIÓN.** Auditoría estática independiente de ChatGPT (INC-04.A.2) y validación real del propietario: **14/14** comprobaciones (INC-04.A.3 6/6 habituales + INC-04.A.4 8/8 de transición con Deskrawl, AppID 4623570). **Pendiente de publicación y CI verde**; no se declara todavía el cierre oficial definitivo. La desaparición del defecto no se atribuye a ningún commit o corrección concreta; no se ha aplicado parche ni se han ejecutado suites de pruebas de producción en esta intervención documental. Limitaciones conservadas: la cobertura parcial no acredita ausencia física ni desinstalación; «juegos no detectados» no equivale necesariamente a desinstalados; no se demuestra causa raíz. INC-05 queda candidata a siguiente intervención, pendiente de evaluación y autorización del propietario. Sin cambios de código. Véase STATUS.md §INC-04.

### Notas — Validación funcional de PUB-STEAM.3 (2026-12-23)

- **PUB-STEAM.3: CERRADA OFICIALMENTE el 2026-12-23; CI verde de `6bf19d8` confirmada por el propietario.** Base `b32ddcd`; VR-01–VR-04: 32/32, sin incidencias funcionales comunicadas. INC-07 no se reabre; **INC-09 CERRADA OFICIALMENTE el 2026-12-23** por ausencia de defecto acreditado en Thoriapp (commit `478ab5c`, publicado y con CI verde confirmada por el propietario). No se autoriza iniciar 6.5.E.2 ni se certifica la preparación pública.
- Registro de MF-002 autorizado; sin cambios de código. Véase STATUS.md §PUB-STEAM.3.

### Cambiado — Soporte público exclusivo de Steam (PUB-STEAM)

- **Decisión de producto:** la primera publicación pública de Thoriapp soporta **exclusivamente
  Steam**. **Heroic, Lutris y Heronite quedan temporalmente deshabilitados**, conservando sus
  implementaciones, pruebas, documentación técnica y datos históricos. No se eliminan
  integraciones ni se migran formatos persistidos; la reincorporación será individual.
- La política de soporte vive en **Rust** (`launchers.rs::LANZADORES_SOPORTADOS`); **no hay
  opción de usuario** para reactivar lanzadores deshabilitados.
- Las fuentes deshabilitadas devuelven el estado de cobertura `deshabilitado`: no es ausencia ni
  fallo, no degrada la cobertura de Steam y **nunca** permite marcar como no instalado un juego
  de esa fuente. Los datos históricos externos se conservan.
- La interfaz mínima de cobertura se adapta al nuevo estado sin cambios visuales ni avisos
  permanentes.
- El **observador de sesiones** aplica una **frontera de soporte Steam** (clasificación
  heurística): admite los grupos de Steam —lanzador externo (`lutris`/`heroic`/`umu`/`heronite`)
  excluido, AppID positivo no contradictorio admitido como Steam— o, en su defecto, con un
  eslabón de Steam en la cadena de padres; **no exige `SteamClientLaunch`**; conserva intactas
  las sesiones cuya exclusión sea solo de política.
- **Interfaz adaptada al soporte exclusivo de Steam (PUB-STEAM.2.C — C.01):** los filtros de
  plataforma de la biblioteca instalada se derivan de las **fuentes compatibles** según la
  cobertura existente (sin duplicar en TypeScript la política de Rust); la sección de plataformas
  se **oculta** cuando hay una sola fuente compatible o ninguna; la **selección efectiva** del
  filtro se resuelve antes de filtrar los juegos y vuelve a `all` cuando la selección deja de
  ser válida o no procede mostrar filtros. Se conserva la categoría «Todos».
- **Vacío confirmado sobre la biblioteca soportada (PUB-STEAM.2.C — C.02):** las fuentes
  **deshabilitadas** ya no impiden confirmar el vacío de las fuentes compatibles; se exige al
  menos una fuente soportada, todas las soportadas con cobertura completa o ausente, cero juegos
  visibles y ningún fallo posterior. Se conserva la distinción entre fuentes deshabilitadas,
  ausentes y fallidas, el mensaje de biblioteca instalada vacía se adapta y se conservan la
  biblioteca histórica y los datos anteriores.

### Notas — INC-07.A.5.2.B (R1.4 → R2.C.3): rectificación estructural de identidad (**cerrada oficialmente el 2026-12-23**)

- **INC-07 CERRADA OFICIALMENTE el 2026-12-23.** El propietario confirmó la **CI verde** del
  commit de consolidación **`95f9ff9ae71d7cb2de458282167bc20e5693cd4d`**
  (`fix: corregir la atribución de grabaciones y consolidar INC-07`), **publicado en `main` y
  sincronizado con `origin/main`**; **ChatGPT certificó el cierre oficial con fecha 2026-12-23**.
  Es la **última intervención oficialmente cerrada** y **no se reabre**; **PUB-STEAM.2.C sigue
  siendo el último subbloque PUB-STEAM oficialmente cerrado**. Las evidencias técnicas,
  funcionales y limitaciones que siguen se conservan íntegras.
- **R1.4** corrige la causa raíz del cierre diagnóstico: el código tras `.run(...)` en `main()`
  nunca se ejecutaba (`tao::EventLoop::run` no retorna). Se sustituye por `.build(...).run(...)`
  con un callback que observa `tauri::RunEvent::Exit` y llama a `diagnostico_captura::cerrar_captura()`.
  **Validación real del cierre superada.**
- **R2.C.3** (parche preparado por ChatGPT, integrado exactamente en
  `INC-07.A.5.2.B.R2.C.3-integracion.zip`, SHA-256
  `f0f5f84019973666b2ffd4a4c7ab3445600a6e94fc37aa48e52c9653a1ac0a0d`): conserva la **evidencia
  contextual del ejecutable**, **excluye ejecutables del sistema** como representantes
  ilegítimos, **selección contextual conservadora bajo Wine** (preloader Wine, `comm` exacto y
  único, ruta Windows no de sistema, primer candidato ejecutado) y evidencia transitoria
  (`#[serde(skip)]`, sin rutas). **Sin cambios en persistencia ni IPC**; sin cambio de las
  expectativas históricas. Cuatro ficheros modificados: `evidencia_proceso.rs`,
  `proceso_linux.rs`, `regresion_inc07_a52b_r2a.rs`, `regresion_inc07_a52b_r2c1_arranque.rs`.
- **Validación integral:** Rust **2247 superadas / 0 fallidas / 36 ignoradas** (2 hilos, 4 hilos y
  paralelismo predeterminado); tres pruebas ignoradas de R1 superadas aisladamente; **Clippy
  estricto RC=0**; **cargo audit RC=0** (0 vulnerabilidades, 7 avisos preexistentes); **npm run
  build RC=0**; **git diff --check RC=0**; **almacenes persistidos intactos**.
- **Validación real auditada por ChatGPT (2026-12-23):** **V01** PoE 2 aislado (`poe2-aislado.jsonl`,
  25 registros, AppID 2694490, SHA-256 `3cd57d62…`), **V02** Hero Siege aislado
  (`hero-siege-aislado.jsonl`, 26 registros, AppID 269210, SHA-256 `da521084…`), **V03**
  coexistencia (`coexistencia.jsonl`, 66 registros, 46 eventos de escaneo, dos sesiones
  diferenciadas, `lsass` auxiliar, 4 grabaciones acreditadas, 11 comprobaciones visuales,
  SHA-256 `84ed4eb8…`). **Agregado:** tres escenarios superados, **117 registros JSON válidos**,
  **seis grabaciones acreditadas de seis**, **cero errores de persistencia**, **defecto original
  no reproducido**.
- **Límites (históricos, conservados):** **PUB-STEAM.3 sigue ABIERTO**; **PUB-STEAM.2.C sigue siendo el último subbloque
  PUB-STEAM oficialmente cerrado**; **INC-09 abierta con prioridad baja** (el propietario observa que
  `Shift+F2` activa MangoHud en ambos juegos cuando coexisten, sin auditoría interna de MangoHud;
  no se amplía el alcance a grabaciones simultáneas); no se afirma demostrada la ruta original del
  `lsass` histórico; sin atribución retrospectiva ni migración; **no se declara preparada la
  primera versión pública**. **MF-001** (diagnóstico avanzado de las causas de stuttering) sigue
  como mejora futura en `docs/MEJORAS_FUTURAS.md`, sin compromiso.
- **Siguiente paso:** **evaluación formal de cierre de PUB-STEAM.3** (pendiente).

### Notas — Validación real de PUB-STEAM.3 (ronda completada; resultado parcial; PUB-STEAM.3 sigue ABIERTO) — **estado histórico superado: PUB-STEAM.3 CERRADA OFICIALMENTE el 2026-12-23**

- **Ronda de validación real del propietario en CachyOS, sobre `ed1354b`, completada con
  resultado parcial.** **Seis bloques superados:** C.1 arranque y biblioteca (6/6), C.2 Hero
  Siege (8/8), C.5 exclusión de Heroic, Lutris y Heronite (9/9), C.6 coexistencia de Steam con
  los tres lanzadores externos (10/10), C.7 observador apagado (7/7) y C.8 persistencia e
  historial (8/8). **Dos bloques parciales:** **C.3** (PoE 2 aislado: fallan la acreditación de
  AppID de la grabación, la asociación verificada y el acceso desde el historial del juego) y
  **C.4** (Steam simultáneo: Hero Siege se atribuye correctamente; PoE 2 solo queda en
  Benchmarks). **No se observó pérdida de grabaciones ni atribuciones falsas** en los escenarios
  probados.
- **Sin cierre oficial:** la validación técnica integral y la CI de cierre siguen pendientes;
  **PUB-STEAM.3 permanece ABIERTO** y no se declara preparada la primera versión pública.
- **No se certifica** ejecución nativa ni con Proton de Hero Siege (la evidencia es
  contradictoria). La pantalla blanca inicial de ~5 s en modo desarrollo es **UX-06**, ya
  conocida, y no se reabre.
- **INC-07 (estado en la fecha de esa ronda; superado por la Nota de INC-07.A.5.2.B):** un arreglo
  localizado en `sessions.rs` y `sessions_service.rs`
  pasó las pruebas automáticas pero **falló en la validación real**; el propietario lo revirtió
  con `git restore` (sin commit) y **no se conserva**. **La causa exacta no está demostrada.**
  No se autorizan atribuciones retrospectivas ni inferencias débiles de identidad.
- **INC-09 (estado en la fecha de esa ronda; superado por la Nota de 2026-12-23: CERRADA
  OFICIALMENTE el 2026-12-23, commit `478ab5c`, CI verde confirmada por el propietario):** una
  sola pulsación de `Shift+F2` con
  ambos juegos abiertos produjo **dos CSV independientes** (~177 ms de separación entre
  nacimientos); **no hay evidencia de que Thoriapp duplicara un solo CSV**; el mecanismo
  interno no está demostrado.
- **Siguiente intervención recomendada (en la fecha de esa ronda; superada por la Nota de
  INC-07.A.5.2.B):** diagnóstico específico de **INC-07**.

## [1.2.0] — 2026-11-26

Trabajo acumulado desde `v1.1.0`: fases 5.1, 5.2 y 5.3.

### Añadido — Motor de comandos en Rust

- Motor propio que compone el comando final de lanzamiento: precedencia de envoltorios,
  marcador `%command%`, validación de argumentos y revisión del motor.
- **Conservación de argumentos desconocidos**: los argumentos que Thoriapp no interpreta se
  preservan literalmente y en su orden, en lugar de descartarse al reconstruir el comando.
- Vista previa del comando junto a su procedencia, para que se sepa qué se va a ejecutar y
  de dónde sale cada parte.

### Añadido — Perfiles y restauración

- Gestión de perfiles por juego con **restauración** fiel: guardar, aplicar y volver al estado
  anterior sin arrastrar cambios intermedios.
- Integridad de perfiles comprobada antes de aplicar; los datos que no se pueden leer se
  tratan como ausentes, nunca como un valor inventado.

### Añadido — Benchmarks e instantáneas de configuración

- Registro e importación de grabaciones de **MangoHud** (CSV y resumen), con ventana temporal.
- **Instantáneas de configuración** (`SnapshotConfig`): al guardar una prueba se congela la
  configuración con la que se hizo, incluida la procedencia de cada dato. A partir de ese
  momento la prueba es histórica: renombrar un perfil o cambiar Steam no la modifica.
- Comparación de pruebas con aislamiento por juego: historial, contadores y comparaciones no
  mezclan juegos distintos.
- `ejecucion_verificada` queda deliberadamente vacío: que Thoriapp tenga Proton configurado no
  demuestra que la prueba se hiciera con Proton.

### Añadido — Observador de ejecución (experimental, opcional)

- Detección de juegos en ejecución leyendo `/proc`, con agrupación por topología de procesos y
  correlación con el catálogo de lanzadores (Steam, Heroic, Heronite, Lutris).
- **Apagado por defecto**: si el usuario no lo enciende, no se lee `/proc` en absoluto.
- Sesiones de ejecución con identidad separada en **observada** y **comercial**; cuando no hay
  evidencia suficiente el resultado correcto es «identidad desconocida», no una suposición.
- Asociación de grabaciones a sesiones con niveles de confianza, y **asignación manual**
  disponible con prioridad sobre cualquier inferencia.

### Compatibilidad de lanzadores validada

Comprobada **en el equipo real** (CachyOS), no solo con fixtures:

| Lanzador | Juego probado | Resultado |
|---|---|---|
| Steam | Deskrawl, Palworld | Detección individual correcta |
| Heroic | Tattoo Tycoon | Detección individual correcta |
| Heronite | Eslabong | Detección individual correcta |
| Lutris (nativo) | Starsector | Nombre comercial correcto, estable 120 s |
| Lutris (Wine) | Star Valor | Detección individual correcta |

Simultaneidad validada en **Steam + Steam** (Palworld + Deskrawl) y **Lutris + Steam**
(Starsector + Deskrawl). Cierre de los seis juegos y reinicio de Thoriapp sin sesiones fantasma.

### Corregido

- **Producción y pruebas no ejecutaban el mismo pipeline**: la topología de producción solo
  contenía los procesos que ya habían pasado el prefiltro, mientras las pruebas recibían la
  topología completa. Corregido con un prefiltro único compartido.
- **Continuidad de sesión por identidad en vez de por instancia**: una coincidencia de nombre
  bastaba para adoptar procesos de otra ejecución. Ahora se exige pertenencia al grupo.
- **Duplicaciones de sesión** (Tattoo Tycoon, Eslabong, Palworld) y el bucle de Starsector que
  abría una sesión nueva en cada pasada.
- **Nombre observado de un proceso ajeno**: el grupo tomaba el nombre del primer miembro y no
  del representante, lo que llegó a mostrar `Heronite-x86_64` en tres juegos distintos.
- La **pista del frontend** ya no se usa como nombre observado: no es evidencia de identidad.
- `bajo_proton` solo marca Proton; `bajo_compatibilidad` cubre Wine y Proton.
- Unicidad de identificadores de sesión mediante sufijo, conservando el formato histórico.

### Seguridad

- **Dos vulnerabilidades corregidas en dependencias de Rust.** `cargo audit` sobre
  `src-tauri/Cargo.lock` detectó dos fallos con parche disponible, ambos transitivos de
  Tauri. Se aplicaron actualizaciones puntuales, sin actualización general:
  - `url` 2.5.8 → **2.5.9** (RUSTSEC-2026-0592): desbordamiento de pila en `Url::origin()`
    con URL `blob:` anidadas.
  - `cookie` 0.18.2 → **0.18.3** (RUSTSEC-2026-0594): los nonces de cookies privadas podían
    repetirse en procesos que hacen `fork`.
  - Arrastra a `form_urlencoded` 1.2.2 → 1.2.3, su dependencia directa.
- **La verificación de dependencias pasa a ejecutarse de forma reproducible**:
  `cargo audit` con versión fija (`0.23.0`) sobre `src-tauri/Cargo.lock`, y `npm audit
  --omit=dev` sobre las dependencias que se empaquetan. Ambas son bloqueantes.
- Quedan tres avisos de RustSec de categoría informativa, no bloqueantes y visibles en el
  registro: `chrono` y `proc-macro-error` sin mantener, y `glib` 0.18.5 con una implementación
  de iterador no sólida. Corregirlos exige subir Tauri y GTK, que es una actualización mayor
  fuera del alcance de esta entrega.

  **Limitaciones de este análisis.** Las comprobaciones se hicieron con las herramientas de
  RustSec sobre el lockfile; no son una auditoría manual del código de esas dependencias:

  - `glib`, `gtk`, `webkit2gtk` llegan **de forma transitiva** a través de `tauri` y `wry`.
    Thoriapp no las declara ni las invoca directamente, así que no se puede afirmar desde
    este repositorio qué partes exactas de la API usa la pila de WebKit en tiempo de
    ejecución. La revisión se limitó a comprobar que `glib::VariantStrIter` no aparece en el
    código de Thoriapp; **no** se ha auditado el código de GTK ni de WebKit.
  - `chrono` es dependencia directa y sí se usa (formato de fechas de benchmarks). El aviso
    es de falta de mantenimiento, no un fallo descrito, pero eso **no garantiza** que no
    vaya a aparecer uno: hoy no hay versión a la que actualizar.
  - `proc-macro-error` solo interviene en la compilación (`proc-macro`), no en el binario
    distribuido; aun así no se ha verificado qué macros generan el código que finalmente se
    enlaza.
  - El resultado depende de la base de datos de RustSec en el momento de ejecutar. Un aviso
    puede publicarse después y no aparecer hasta la siguiente ejecución.

  En consecuencia, el riesgo residual de estos tres avisos **no se ha medido**: se ha
  reducido la exposición donde estaba en esta entrega, pero determinar el riesgo real exige
  una revisión manual de las dependencias transitivas.

### Limitaciones conocidas

- **Detección simultánea de Eslabong (Heronite) y Tattoo Tycoon (Heroic): incompleta** en ambos
  órdenes de lanzamiento. La causa exacta no está demostrada y la incidencia queda aplazada;
  no bloquea la fase 5.4. Reabrirla exige capturar una pasada nueva con el observador activo:
  los diagnósticos existentes no incluyen ambas ejecuciones completas con sus catálogos.
- El observador es **experimental**. La fase 5.3 se cerró con esta limitación declarada.
- La detección es tan buena como el catálogo de lanzadores disponible: un juego que no esté en
  él y no aporte evidencia propia se queda como identidad desconocida.

### Versionado

Esta entrega es **1.2.0**, un cambio **menor**: añade funcionalidad (motor de comandos,
perfiles, benchmarks, observador) manteniendo la compatibilidad hacia atrás de datos y
comandos. Las correcciones de la fase 5.3 van dentro, sin justificar por sí solas un parche, y
ninguna funcionalidad existente se rompió de forma que exija una versión mayor.

Versión sincronizada en `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`,
`src-tauri/Cargo.lock` y `src-tauri/tauri.conf.json`. No se actualizó ninguna dependencia.

### Privacidad de los datos de ejemplo

Las rutas de los datos reales usados como fixtures se anonimizaron: el nombre de usuario se
sustituyó por `jugador` conservando la estructura completa de cada ruta y las relaciones entre
procesos. Los CSV de MangoHud incluidos no contienen rutas, usuarios ni identificadores
personales, solo modelo de hardware, kernel y métricas.
