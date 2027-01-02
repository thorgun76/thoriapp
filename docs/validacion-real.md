# Validación real en el equipo (CachyOS)

### 8.E.2.C — Ficha de juego, hardware y compatibilidad (2027-01-02)

VR-8E-C en CachyOS, desarrollo sobre C.2 + R1 antes de producción `32633b1` (CI verde confirmada por el propietario). Resultados comunicados directamente por el propietario:

| ID | Control | Resultado |
|---|---|---|
| VR-C01 | Acceso a la ficha | OK — propietario |
| VR-C02 | Hardware en español | OK — propietario |
| VR-C03 | Cambio inmediato de idioma | OK — propietario |
| VR-C04 | Formato regional | OK — propietario |
| VR-C05 | Pestaña Compatibilidad | OK — propietario |
| VR-C06 | Requisitos mínimos | OK — propietario |
| VR-C07 | Veredictos de evaluación | OK — propietario |
| VR-C08 | Requisitos recomendados | OK — propietario |
| VR-C09 | Información del juego | OK — propietario |
| VR-C10 | ProtonDB | OK — propietario |
| VR-C11 | Anti-cheat | OK — propietario |
| VR-C12 | Proton Pulse | OK — propietario |
| VR-C13 | Datos originales | OK — propietario |
| VR-C14 | Integridad y navegación | OK — propietario |
| VR-C15 | Presentación general | OK — propietario |

**15/15 comunicadas**, con dudas de comprobación aclaradas mediante tres capturas revisadas: compatibilidad en inglés, hardware desplegado y requisitos recomendados desplegados con advertencia de ausencia de evaluación. No se afirma que las capturas acrediten individualmente los 15 controles, ni que se hayan provocado fallos IPC o hardware desconocido. Se observa resumen positivo de mínimos junto a comparación manual CPU/GPU; no certifica cumplimiento completo ni acredita defecto introducido por C. No se acredita nueva compilación real de producción. Véase STATUS.md.

### 8.E.2.B — Validación real de biblioteca (2026-12-30)

VR-8E-B en CachyOS, desarrollo sobre B + R1 antes de producción `0fe3b36` (CI verde confirmada por el propietario). Resultados comunicados directamente por el propietario:

| ID | Control | Resultado |
|---|---|---|
| VR-B01 | Biblioteca instalada | OK — propietario |
| VR-B02 | Biblioteca en inglés | OK — propietario |
| VR-B03 | Tarjetas de juegos | OK — propietario |
| VR-B04 | Búsqueda y ordenación | OK — propietario |
| VR-B05 | Reescaneo en español | OK — propietario |
| VR-B06 | Reescaneo en inglés | OK — propietario |
| VR-B07 | Biblioteca histórica | OK — propietario |
| VR-B08 | Tarjetas históricas | OK — propietario |
| VR-B09 | Navegación histórica | OK — propietario |
| VR-B10 | Estados vacíos | OK — propietario |
| VR-B11 | Gestión de datos | OK — propietario |
| VR-B12 | Calidad visual | OK — propietario |
| VR-B13 | Integridad funcional | OK — propietario |

**13/13, sin observaciones.** No se acredita reproducción real de fallos IPC/cobertura parcial ni nueva compilación de producción real. No se requieren nuevas pruebas para la consolidación documental. Véase STATUS.md para estado y reservas.

### 8.E.2.A — Navegación y mensajes comunes (2026-12-30)

**Registro histórico (2026-12-30):** cierre de 8.E.1 y 8.E.2.A acreditado mediante `4836862`, CI verde confirmada por el propietario. La cabecera de C prevalece. 8.0–8.D cerradas; cierre documental de 8.D `1dd5cc3`, CI verde confirmada por el propietario. 8.E.1 auditoría y diseño completados técnicamente. 8.E.2.A consolidada en producción mediante `b48d34e`, CI verde confirmada por el propietario. En aquel momento B era la siguiente actuación; véase el registro vigente de B.

- VR-8E-A1: 11/12 inicialmente; VIS-8E.01, salto del eslogan inglés, corregido en R1 y confirmado visualmente por el propietario («se ve perfecto»), sin desglose individual de las seis comprobaciones propuestas.
- VR-8E-A2: 10/10, sin observaciones (pestañas, índices, cabecera, estabilidad, navegación, cambios pendientes, regreso al español y continuidad de R1).
- VR-8E-A3.1: 7/8 inicialmente; punto 04 aclarado mediante captura del diálogo de carga en inglés, nombre original y acciones traducidas. Botón de carga pendiente de D. 8/8 en alcance.
- VR-8E-A3.2: 5/5, sin observaciones (copia de comando, carga de perfil, desaparición, presentación y regreso al español).
- Validación en desarrollo comunicada por el propietario. No se suman rondas correctivas como casos independientes ni se afirma validación real de temporizadores exactos o errores React provocados. CI de producción `b48d34e` confirmada por el propietario.

### 8.D — Configuración y preferencia del observador (2026-12-29)

- Base `44e1b5f`; implementación acumulada 8.D + R1 + R2 consolidada en `36fcd1b`, CI verde confirmada por el propietario. Cierre documental acreditado mediante `1dd5cc3`, CI verde confirmada por el propietario. Véanse STATUS.md y THORIAPP_HANDOFF.md para el registro técnico y las evidencias.
- Validación real en CachyOS, comunicada por el propietario: 28/28 comprobaciones funcionales en desarrollo (9 presentación/navegación y guardas, 5 idioma, 9 observador y persistencia, 5 integridad y continuidad); después de esa ronda se comunicaron VIS-8D.01 y VIS-8D.02, corregidas en R2.
- VR-R2: 6/6 controles visuales (encabezado interior, alineación y estilo, ausencia del destello de «Applying preference…», altura estable, sincronización Toggle/indicador y presentación bilingüe). Sin observaciones.
- VR-8D-P: 8/8 en producción (compilación, arranque corporativo, diseño R2, idioma y persistencia, observador, conservación de biblioteca/perfiles/historial, Configuración e idioma sin Internet y cierre/reapertura). Sin observaciones. Se registra la confirmación del propietario, sin nuevo log completo de compilación ni captura posterior a R2.
- Total acumulado 42/42 controles en tres rondas, no una sola ejecución. Activación sin preferencia explícita y fallos de lectura/guardado cubiertos por pruebas automatizadas, no reproducidos en el equipo real. El funcionamiento sin Internet no certifica ausencia universal de comunicaciones o telemetría. MF-002 parcialmente implementada; evaluación y comunicación de privacidad aplazadas. No se certifica preparación pública.
- Política vigente: observador experimental y opcional, activo por defecto solo sin preferencia explícita; se respetan los valores guardados y un fallo de lectura inicial lo deja apagado. El control está en Configuración y el indicador lateral es informativo. El observador apagado no sondea `/proc`. Soporte público exclusivamente Steam. Los registros y protocolos de fases anteriores se conservan como antecedentes históricos, no como instrucciones para habilitar otros lanzadores o restaurar el valor anterior. 6.5.G cerrada mediante `1d88c16`, CI verde confirmada por el propietario; véase el estado vigente en STATUS.md.

### 6.5.G.B.R.3 — Validación real de la corrección residual de PulseAudio (2026-12-29)

CachyOS, modo desarrollo, árbol integrado sobre `73d8e2c` antes del commit de producción `bdfb981` (CI verde confirmada después por el propietario). Cinco comprobaciones generales comunicadas por el propietario y una comprobación específica de interfaz acreditada mediante captura aportada por él y revisada por ChatGPT.

| ID | Comprobación | Resultado y procedencia |
|---|---|---|
| VR-01 | Arranque | OK — propietario |
| VR-02 | Sección Optimización | OK — propietario |
| VR-03 | Otras fuentes documentales abren sus enlaces | OK — propietario |
| VR-04 | Perfiles existentes accesibles | OK — propietario |
| VR-05 | Sin errores ni regresiones observados | OK — propietario |
| VR-06 | CS2, ajuste PulseAudio disponible, desactivado, sin Fuente y con descripción prudente | OK — captura revisada; `%command%` inicial intacto |

**6/6 en alcance.** VR-06 se comunicó inicialmente como NA, después se acreditó visualmente desde el buscador Steam sin necesidad de instalación del juego. La captura muestra «Ajuste opcional de audio; comprueba si mejora sin cortes» y `PULSE_LATENCY_MSEC=60`. No demuestra una ejecución del juego, efecto real del ajuste ni el contenido de todos los perfiles históricos. Las posiciones y el valor del catálogo se conservan por diseño; no se retiró la recomendación completa. No se exige instalar CS2 ni repetir la validación general.

6.5.G.C reutiliza las validaciones anteriores en sus ámbitos: VR-E1 8/8; PUB-STEAM.3 32/32; 6.5.F.C 47/47 acumuladas; VIS 12/12; SEG-05/06 10/10 y 8/8; F.5/F.5.B 13/13 acumuladas; VR-B.R.3 6/6. No se presenta la suma como casos independientes ni se atribuyen a una única base. No se realiza nueva validación real por una consolidación exclusivamente documental. La validación empírica estadística C–F sigue aplazada hasta antes de distribución pública; no se certifica preparación pública. Véase matriz GR de STATUS.md.

### 6.5.G.D.4.F — Validación conjunta y consolidación de seguridad (2026-12-29)

- F.5/F.5.B, CachyOS: propietario confirma 8/8 en desarrollo y 5/5 complementarias en producción, compilación de producción correcta y ninguna observación. Total 13/13 comprobaciones acumuladas, no 13 escenarios independientes. Base comunicada en F.5: `dbb844e`; F.5.B confirma el modo producción y su resultado, sin hash Git separado ni log final completo de compilación. La captura intermedia acredita build frontend y compilación Rust en curso, no el resultado final ni procedencia binaria. No se afirma una nueva grabación en producción: se comprueba la conservación de la grabación anterior.

| ID | Desarrollo, base comunicada `dbb844e` | Resultado del propietario |
|---|---|---|
| VR-SJ-01 | Arranque normal | OK |
| VR-SJ-02 | Instancia única y reapertura | OK |
| VR-SJ-03 | Biblioteca Steam y reescaneo | OK |
| VR-SJ-04 | Conservación de históricos | OK |
| VR-SJ-05 | ProtonDB | OK |
| VR-SJ-06 | Hardware y requisitos | OK |
| VR-SJ-07 | Nueva grabación Steam/MangoHud | OK |
| VR-SJ-08 | Persistencia tras reapertura | OK |

| ID | Producción, ronda complementaria | Resultado del propietario |
|---|---|---|
| Build | Compilación solicitada con `npm run tauri build -- --no-bundle` | OK |
| VR-P01 | Arranque sin solicitudes de privilegios | OK |
| VR-P02 | Segunda instancia rechazada y primera operativa | OK |
| VR-P03 | Biblioteca, carátulas y datos históricos accesibles | OK |
| VR-P04 | ProtonDB desde Compatibilidad | OK |
| VR-P05 | Cierre y reapertura conservando la grabación anterior | OK |

- No se ejecutó una validación de explotación ni se solicitó ejecutar como root o provocar corrupción. No se acredita RAM desconocida en equipo real: cubierta por regresiones. No se certifican paquetes de distribución ni preparación pública. F.6 conforme en alcance; cierre oficial mediante `73d8e2c`, CI verde confirmada por el propietario.

### 6.5.G.D.4.E — SEG-04: validación del procedimiento de auditoría (2026-12-29)

- Implementación `f9ba39e`, CI verde confirmada por el propietario. E.3 en Docker: 25/25 controles focalizados, 18 dinámicos con dobles y siete estáticos; E.4.A reproducción independiente favorable. Auditorías npm reales bajo NODE_ENV=production: producción cero/RC=0, incluyendo desarrollo seis/RC=1. No se modifica código de aplicación; no se exige nueva validación funcional en CachyOS para esta intervención documental y procedimental. No se afirma que se haya realizado. Se conservan las validaciones reales anteriores, incluidas 8/8 de SEG-06. DEP-01–04 abiertas. SEG-04 oficialmente cerrada mediante `dbb844e`, CI verde confirmada por el propietario; D.4.F oficialmente cerrada mediante `73d8e2c`, CI verde confirmada por el propietario.

### 6.5.G.D.4.D — SEG-06: integridad de los requisitos de hardware (2026-12-28)

- Base `f50a08e6432cea8bcf51e7fd70ebc592c660201f`; producción `7e9bfce`, CI verde confirmada por el propietario. SEG-06 validada técnica y funcionalmente; oficialmente cerrada mediante `8e51a40`, CI verde confirmada por el propietario.
- D.4.B: validación real en CachyOS, 8/8 comunicadas por el propietario (arranque, hardware, RAM, compatibilidad, evaluación, otros componentes, historial y nueva grabación). Tres capturas revisadas: 31.3 GB en hardware y requisitos de 7 Days to Die (8 GB requeridos, Cumple); Prueba 19 muestra 31.25587 GiB durante grabación y 31.25587 al analizar, con procedencia del sistema para este último valor. Las capturas acreditan presentación con RAM conocida, no un fallo real de lectura ni por sí solas la antigüedad de la grabación. RAM desconocida cubierta por pruebas sintéticas.
- D.3: 2510 frontend (105 archivos), 2290 Rust superadas, 0 fallidas, 36 ignoradas históricas; 23 regresiones dinámicas Bash = 4823 pruebas distintas, más un control estático. Focalizadas: 13/13 SEG-06 Rust, 16/16 hardware, 50/50 requisitos y 75/75 frontend (incluidas en las suites). Build y Clippy estricto RC=0; TypeScript RC=0 comunicado sin log independiente; npm audit de producción 0 vulnerabilidades, cargo audit ocho avisos conocidos. Sin cargo fmt global ni matriz Rust 2/4: no se modifican mecanismos de persistencia o concurrencia. DEP-01–04 abiertas.
- Evidencias: `6.5.G.D.4.D.2-parche-SEG06.zip` (SHA-256 `a353b94275569aa0adc4bad4f423e8311055b6b97522771b2a2ee52a86f810da`), `6.5.G.D.4.D.3-integracion-SEG06.zip` (SHA-256 `cce6d4675dca4c685970d62e2cdabc2bc9d3c33be84efd454e7d9b52ca10ff0f`). Auditoría D.4.A favorable: 28/28 y 32/32 hashes internos, ocho fuentes y diff idénticos; sin R1. La afirmación del manifiesto sobre tipo RAM previo estable es imprecisa: antes era f32.

### 6.5.G.D.4.C — SEG-05: instalación reproducible y no destructiva (2026-12-28)

- Base `81783751b3c89a0792f6b7b067aa8ce06c61ee76`; implementación `3bcd5cc6af838c774593c246189a8e7ae761d4f0`, publicada con CI verde confirmada por el propietario. SEG-05 oficialmente cerrada mediante `f50a08e`, CI verde confirmada por el propietario.
- C.5.2, CachyOS (2026-12-28): 10/10 comprobaciones registradas. Rechazo de Node 22.24.0, selección temporal de Node 22.23.4 verificado por SHA-256 en directorio personal (npm 10.9.9), sin sustituir el Node global; ejecución sin privilegios, dos instalaciones de 312 paquetes, 11/11 hashes (package.json, package-lock.json, Cargo.lock y ocho iconos) idénticos desde antes de la segunda instalación hasta la comprobación final, Git sin cambios inesperados. El propietario confirma arranque en desarrollo, compilación y arranque de producción, biblioteca, carátulas, perfiles e historial conservados. No se aportó log completo de compilación de producción; se registra confirmación expresa del propietario.
- Docker: dos instalaciones con Node 22.23.4, npm 10.9.9, NODE_ENV=production, usuario sin privilegios, 312 paquetes por ejecución y 318 fuentes preservadas. TypeScript, build, Clippy estricto RC=0; frontend 2507/2507 (105 archivos), Rust 2277 superadas, 0 fallidas, 36 ignoradas históricas; total funcional 4784, más 23 regresiones dinámicas Bash = 4807; un control estático adicional (24/24 controles SEG-05). Sin matriz Rust 2/4 por ausencia de cambios de persistencia o concurrencia.
- En aquella validación DEP-01 seguía abierta: las instalaciones en Docker y CachyOS notifican seis vulnerabilidades (dos moderadas, cuatro críticas); npm audit de producción en Docker devuelve cero. En aquella intervención no se acreditó la causa ni el alcance de desarrollo; E.1 de SEG-04 acredita la discrepancia actual, no cada ejecución histórica. Cargo audit RC=0 con ocho avisos conocidos. Sin actualización de dependencias ni `npm audit fix`.
- C.6.B: prototipo `thoriapp-benchmark-prototipo-v2.html`, ignorado y nunca versionado, archivado reversiblemente fuera del repositorio por el propietario; SHA-256 `e724db351fd9e489a802894d968cd527e8260060f7ce67cf710ac6ed257d7854` coincidente en origen y copia antes de retirar el original. Ausencia en el workspace confirmada en C.6.C.1. Se conserva regla de exclusión.
- Evidencias: `6.5.G.D.4.C.3-parche.zip` (SHA-256 `beaabe299cc80e8cd67aeb270897dc1090c5ed32eac77b7359e8c21cccf2d855`) y `6.5.G.D.4.C.4-integracion.zip` (SHA-256 `2fe0b1d452c0c35182de2ff0bb65c7d61c1a68b8afde9c6a4c40badf31f2a4c2`). Auditoría C.5.1 favorable: 22/22 y 30/30 hashes internos, siete archivos finales idénticos; sin R1. Integración registrada: 39/39 hashes base y post, solo nueve rutas autorizadas.

### 6.5.G.D.4.B — SEG-09: frontera de lanzadores externos (2026-12-28)

- Base `ffba18609793159944d93d732fd27e69fc550dfa`; producción `c8a6fbc`, CI verde confirmada por el propietario. SEG-09 oficialmente cerrada mediante `8178375`, con CI verde confirmada por el propietario.
- Validación real B.3, CachyOS, 2026-12-28, comunicada por el propietario: VR-SEG09.01 arranque, .02 Mi biblioteca, .03 reescaneo, .04 juegos no detectados, .05 perfiles, .06 diagnóstico de carátulas, .07 integridad del historial: 7/7 OK, sin observaciones. No se adjuntó captura del diagnóstico; se acepta la confirmación del propietario junto a las regresiones de ausencia de acceso.
- Validación acumulada: frontend 2507/2507 (105 archivos), TypeScript, build y npm audit de producción (0 vulnerabilidades) de B.2; cargo audit de B.2 RC=0, ocho avisos conocidos sin cambios. R1: Rust 2277 superadas, 0 fallidas, 36 ignoradas históricas; 41/41 focalizadas, 7/7 regresiones SEG-09; Clippy estricto RC=0. Total 4784 sin duplicar suites. No se repiten frontend ni auditorías en R1; no se ejecuta matriz Rust 2/4 por ausencia de cambios de persistencia o concurrencia.
- Evidencias: `6.5.G.D.4.B.2-integracion.zip` (SHA-256 `8265bb43f4a307a45a8d0a09e5daec547c4a03d15bc9a5c2fcb19fb948e8cbf6`) y `6.5.G.D.4.B.2.R1-integracion.zip` (SHA-256 `5ed863dcabf6d7e32eb6bb5fa8b6f61feebb324d6a32ec143aba488d308f430d`). Auditorías independientes favorables de integridad, fuentes y resultados; el bloqueo de Clippy en B.2 queda resuelto en R1.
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
- Validación real D.3.C en CachyOS (2026-12-28), comunicada directamente por el propietario: VR-01 arranque OK; VR-02 historial existente OK; VR-03 detalle de grabación OK; VR-04 nueva grabación Steam/MangoHud OK; VR-05 análisis vigente OK; VR-06 persistencia OK; VR-07 reapertura OK. Resultado 7/7, sin observaciones. No se repiten pruebas funcionales en la consolidación documental.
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

> **6.5.F — acreditación final (2026-12-27).** Producción `803e6fb`, CI verde confirmada por el propietario. Cierre oficial `55998f5`, CI verde confirmada por el propietario. 6.5.G — Validación integral, acreditada en alcance (cierre oficial condicionado; véase cabecera). No se certifica preparación pública.

### 6.5.F.C — Validación final y cierre

- UX-01–UX-08 acreditadas; F.5 cerrada oficialmente mediante `6541810` con CI verde confirmada por el propietario.
- Base de auditoría `6541810`; validación integral inicial: 2492 frontend y 2266 Rust superadas, 36 ignoradas; validación real general 30/30 en CachyOS comunicada por el propietario.
- C.3 bis: eliminación colectiva exclusivamente del grupo sin asociación, con confirmación de IDs, cancelación por Escape y transacción Rust que verifica conjunto exacto, duplicados y colisiones externas. C.3 ter: retorno lateral desde detalle histórico de Benchmarks, conservando desplazamiento y foco mediante el mecanismo existente.
- Integración de 11 archivos (+187/−22); R1 resuelve E0505 trasladando el predicado al closure transaccional. Evidencia `6.5.F.C.3-bis-ter.C.R1-evidencias.zip`, SHA-256 `b943a32d4dab5c35aca69f1a682afd3f9a559b84a5eb2c49e9ccb6d44f69fc14`.
- Validación final: TypeScript, build y Clippy estricto RC=0; frontend 2496/2496 (104 archivos); Rust 2267 superadas, 0 fallidas, 36 ignoradas en cada ejecución (2, 4 y paralelismo predeterminado). Total 4763 sin duplicar suites; npm audit 0 vulnerabilidades, cargo audit RC=0 con siete avisos conocidos permitidos.
- Validación real específica del propietario en CachyOS: VR-TER 6/6, VR-BIS 11/11, sin observaciones. Total final 47/47 entre ambas rondas, no una única ejecución sobre la misma base. Producción `803e6fb` con CI verde confirmada por el propietario.
- Cierre oficial de F acreditado mediante `55998f5` con CI verde. 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera); MF-001 integrada en MF-004, MF-002–004 pendientes de estudio, DEP-01–04, F19.1/F19.6 e INC-03 residual sin cambios. No se certifica preparación pública.

Procedimiento para comprobar el observador de sesiones con datos reales. Separado de
`sesiones-de-ejecucion.md`, que describe **cómo funciona** el observador; aquí se describe
**cómo se comprueba**.

## Qué demuestra y qué no

Las pruebas automáticas usan fixtures: reproducen topologías y catálogos capturados, y
verifican el pipeline de producción, pero **no demuestran que la detección funcione en el
equipo real**. Eso solo lo dice este protocolo, y solo con datos reales.

No mezclar ambos planos al informar: un fixture en verde nunca es «validado en el equipo», y
un paso de este protocolo en rojo no se tapa con las pruebas automáticas.

## Estado de la fase 5.3

La fase se cerró con una limitación declarada. En 5.3 el observador era **experimental y
opcional, apagado por defecto**. Esta política histórica fue sustituida en 8.D; véase la
cabecera vigente. Mientras el observador está apagado, no sondea `/proc`.

La limitación conocida (Heroic + Heronite simultáneos) se describe en
`sesiones-de-ejecucion.md` y en `STATUS.md`. Este protocolo **no la reabre**: su investigación
está aplazada y exige una captura nueva con el observador activo.

## Antes de empezar

Comprobar en Configuración que el observador está **encendido**. Si está apagado,
el protocolo no mide nada: los pasos siguientes asumen que se está leyendo `/proc`.

Los pasos siguientes conservan el protocolo histórico de 5.3. En el alcance vigente se
utilizan únicamente casos Steam: los pasos 3 y 4 y los casos con otros lanzadores del paso 5
son antecedentes, no pruebas exigibles ni autorización para reactivar dichos lanzadores.

Ejecutar los pasos **en este orden**; no dar por bueno un paso porque el anterior pasó.

### Paso 1 — Referencia sin juegos

Con todos los juegos cerrados, comprobar que el observador está encendido y esperar una pasada. Se espera «no corre nada».

Si dice que hay un juego, es un **falso positivo**: anotar qué enseñó y no seguir. Los pasos
siguientes no aportan nada mientras la referencia esté contaminada.

### Paso 2 — Steam (un juego que no sea Deskrawl ni Palworld)

1. Lanzar desde Steam con Proton.
2. En menos de una pasada de sondeo (5 s), la pantalla debe nombrar **ese** juego.
3. Comprobar que el nombre mostrado es el comercial de la biblioteca, no `GameThread`,
   `pv-adverb`, `srt-bwrap` ni el `.exe`.
4. Cerrar el juego. La sesión **no** debe cerrarse en la primera pasada sin verlo: pasa a
   pérdida temporal y termina tras unas pasadas.
5. Volver a abrir el mismo juego: debe salir **sesión nueva** (otra ejecución), no
   reutilizar la anterior.

### Paso 3 — Lutris (el caso difícil)

Se elige un juego añadido a mano: `directory` vacía y `service`/`service_id` a NULL en
`pga.db`, con runner conocido. Es el caso real que motivó el prefijo de Wine.

1. Lanzarlo. Debe identificarse por el **prefijo** declarado en el `.yml`, no por carpeta.
2. Si hay dos juegos de Lutris que comparten prefijo, **no** debe elegir uno al azar:
   identidad desconocida es el resultado correcto.
3. Repetir cierre y reapertura como en el paso 2.

### Paso 4 — Heronite (`eslabong`)

1. Lanzarlo. El catálogo guarda el directorio **base** y el proceso declara `…/pfx`: debe
   reconocerse igualmente.
2. Comprobar que el nombre que aparece es `eslabong`, no `umu-run` ni `umu.exe`.

### Paso 5 — Dos juegos a la vez

Lanzar dos juegos distintos (dos lanzadores, si se puede) y comprobar que la pantalla nombra
**los dos**.

Antes se veía solo uno: es la regresión que se corrigió al dejar de saltar el escaneo cuando
«ya hay una sesión abierta».

Casos ya validados en el equipo: **Steam + Steam** (Palworld + Deskrawl) y **Lutris + Steam**
(Starsector + Deskrawl). **Heroic + Heronite** es la limitación conocida, no un caso a
resolver aquí.

### Paso 6 — Coste y caché

Con el observador encendido y sin juegos, mirar los contadores de `mod medida`
(`LECTURAS`, `ACIERTOS`, `ULTIMA_LECTURA`).

Lo esperado: muchas pasadas y muy pocas lecturas reales del catálogo (una cada 5 min, salvo
invalidación). Si se lee en cada pasada, la caché no está haciendo su trabajo: anotarlo como
defecto.

## Qué anotar de cada paso

- Qué juego, qué lanzador, y el **árbol de procesos real** si falla. El diagnóstico de
  procesos ya vuelca el paso; usar `crate::diagnostico_procesos`.
- Si el nombre mostrado era el comercial o el del ejecutable.
- Si la sesión se cerró antes de tiempo o se quedó abierta de más.
- Diferenciar siempre **simulado** (fixture) de **real** (este protocolo).

## Estado de la validación real de PUB-STEAM.3 (cerrada oficialmente el 2026-12-23)

**Estado vigente: PUB-STEAM.3 CERRADA OFICIALMENTE el 2026-12-23** (CI verde de `6bf19d8`
confirmada por el propietario; validación real VR-01–VR-04 **32/32**; véase `STATUS.md`
§PUB-STEAM.3). La ronda del propietario en CachyOS (escenarios C.1–C.8) fue **completada** el
2026-12-22 con **resultado parcial** —seis bloques superados y dos parciales—, y **ese es
estado histórico superado**: la nota de entonces, «no es un cierre oficial; PUB-STEAM.3
permanece ABIERTO», ya no describe el estado vigente. Este documento no sustituye el registro
de resultados ni los replica; el estado concreto de cada juego y cada comprobación vive en
`STATUS.md` §PUB-STEAM.3.

**Incidencias relacionadas, estado vigente:** **INC-03 permanece abierta con todo su alcance
residual aplazado** (no cerrada; no bloquea el avance dentro del alcance público exclusivo de
Steam; no se declara resuelta). **INC-09: CERRADA OFICIALMENTE el 2026-12-23 por ausencia de
defecto acreditado en Thoriapp** (commit de consolidación documental y acreditación del cierre
**`478ab5c`**, publicado en `main`, sincronizado con `origin/main`, **CI verde confirmada por el
propietario**, workflow Verificación #58; prioridad baja): una sola pulsación de `Shift+F2` con dos juegos
abiertos produjo dos CSV independientes (~177 ms de separación entre nacimientos), sin
evidencia de duplicación por Thoriapp y sin mecanismo interno demostrado (MangoHud no
investigado); **criterio funcional aprobado**: un juego bajo condiciones controladas, por lo
que la ejecución/grabación simultánea de varios juegos no es representativa ni requisito
funcional de la primera versión pública; se conservan integridad de datos y atribución
correcta. **6.5.E.1 (biblioteca histórica): CERRADA OFICIALMENTE el 2026-12-23** (commit de consolidación
documental y acreditación del cierre **`478ab5c`**, publicado y con CI verde confirmada por el
propietario; validación real integrada VR-E1 8/8, 2026-12-23, CachyOS, base `36e3807`;
auditoría documental R1 aprobada; véase `STATUS.md` §6.5.E.1).

## Alcance de lo validado

La compatibilidad **individual** está validada en el equipo en Steam, Heroic, Heronite y
Lutris (tanto nativo como Wine). La simultaneidad está validada en Steam + Steam y en
Lutris + Steam. El estado concreto de cada juego y cada comprobación vive en `STATUS.md`; no
se replica aquí para que no quede desactualizado en dos sitios.

## Validación real de 6.5.F.1 (2026-12-24)

**6.5.F.1 — UX-01 y UX-04: acreditación técnica (2026-12-24).** Producción `af938c62e290d05f38740fde33b99ae4e1768d03`, publicada en main con CI verde confirmada por el propietario. Auditoría independiente favorable; 56/56 pruebas focalizadas (incluidas en las 2421/2421 de frontend), TypeScript y build correctos. VR-F1.1 8/8 y VR-F1.2 5/5 en CachyOS, comunicadas por el propietario y capturas revisadas. Cierre oficial acreditado mediante `cb5855a`, publicado y con CI verde confirmada por el propietario. No se certifica preparación pública.

VR-F1.1: dimensiones, separación, etiquetas/iconos, seguir editando, Escape, foco inicial, ciclo Tab y adaptación estrecha (8/8 declaradas). Captura acredita geometría horizontal.

VR-F1.2: etiqueta, legibilidad, icono/color, confirmación y cancelación (5/5 declaradas). Captura acredita confirmación de cuatro perfiles de 7 Days to Die y foco en Cancelar; etiqueta del menú acreditada por el propietario, no visible en captura. No se exige borrado real.

B3 validada en F.2 (VR-F2.4 8/8); véase el registro siguiente.


### 6.5.F.2 — Navegación y desplazamiento

- UX-02: retornos contextuales inequívocos, cabecera persistente de ficha y navegación agrupada en Pruebas del juego; controles locales diferenciados. UX-03: retorno persistente en comparaciones largas, sin contenedor de scroll adicional. Se conservan destinos, guardas de guardado y restauración de foco y desplazamiento.
- B3: validación real VR-F2.4 8/8 comunicada por el propietario; restauración de ficha, pestaña, posición y foco, historial y comparación. No se acreditó un defecto del mecanismo original ni se requirió reescribirlo. La reserva histórica de B3 queda superada.
- Integración final C.6.1: 15 archivos frontend y pruebas, +540/−252; 697/697 pruebas focalizadas (incluidas en 2430/2430 frontend, 100 archivos), TypeScript y build correctos según evidencia de integración auditada previamente. Paquete `6.5.F.2.C.6.1-integracion.zip`, SHA-256 `54e2ce28f55e6d75cdf90022ce85f77747eee6f82327ddc8b1e6fef231352e7b`. CI de producción confirmada por el propietario. No se repiten pruebas en el cierre documental.
- Validación real: VR-F2.1 inicial 7/7 y aprobación visual general R1; VR-F2.2 inicial 8/8, aprobación visual general R1 y R2 7/7; VR-F2.3 6/6, VR-F2.4 8/8, VR-F2.5 8/8. Los refinamientos R1 tienen aprobación visual general, no confirmación individual de los 5 y 6 casos respectivamente. No se presenta el agregado nominal 55/55 como recuento de comprobaciones individuales.
- Antecedente C.3: fallo intermitente en `GameCardHistorica.test.tsx`, prueba de CDN tras fallo de decodificación local; aislado 17/17 y repetición completa 2426/2426. C.6.1 sin reproducción comunicada. No se reabre INC-05. Avisos pi-lens registrados, sin corrección fuera de alcance.
- F.3 (UX-07) cerrada oficialmente (`543a854`): bloque visual retirado y textos simplificados, detección interna y observador conservados. F.3 bis (UX-08 de 6.5.F) cerrada oficialmente (`e6b169c`). F.4 (UX-05) cerrada oficialmente (`5ad8129`). F.5 cerrada oficialmente (`6541810`); F.C cerrada oficialmente (`55998f5`); 6.5.G acreditada en alcance (cierre oficial condicionado; véase cabecera). MF-001–004, DEP-01–04, F19.1/F19.6 y residual de INC-03 sin cambios.


## 6.5.F.3 — Validación real VR-F3 (2026-12-24)

6/6 comunicadas por el propietario: limpieza visual, espera, detección real, finalización, interruptor y navegación. Captura posterior D.R1 acredita «En ejecución: Path of Exile 2». Producción `eab33c5`, CI verde confirmada por el propietario. No se repiten pruebas en el cierre documental.


## 6.5.F.3 bis — Validación real UX-08 (2026-12-26)

- VR-UX08-B1: 7/7 comunicadas por el propietario (sidebar, acceso provisional, listado, detalle, retorno, comparaciones contextuales y navegación a Benchmarks/Perfiles). Etapa transitoria, sustituida por B.2.R1.
- VR-UX08-B2: 10/10 comunicadas por el propietario (ausencia de acceso lateral y provisional, comparaciones por juego, detalle y retorno, biblioteca histórica, acceso excepcional condicionado, gestión de datos, confirmación y cancelación del borrado global). No se acredita ejecución de borrado real.
- Capturas revisadas: Juegos no detectados sin fichas históricas disponibles y acceso «Comparaciones sin ficha (3)»; listado de tres comparaciones de Deskrawl con advertencia de ausencia de ficha acreditada. No acreditan la causa de esa ausencia ni desinstalación física.
- Producción `2b7767e`, CI verde comunicada. Las pruebas de fixtures no acreditan todos los escenarios reales. Cierre oficial de F.3 bis acreditado mediante `e6b169c`, CI verde confirmada por el propietario.

## 6.5.F.4 — Validación real UX-05 (2026-12-26)

- VR-F4.B1: 15/15; VR-F4.B1.R1: 6/6; VR-F4.B2: 14/14, comunicadas por el propietario.
- VR-F4.B2.R1: Escape, clic exterior, confirmación de eliminación y ancho/centrado de Benchmarks correctos (4/5); distribución adaptable fallida por desbordamiento de texto.
- VR-F4.B2.R1.1: ventana maximizada, reducida y muy estrecha correctas (3/3), sin observaciones. Reevaluación del criterio pendiente, no tres criterios nuevos. Total 40/40.
- Producción `522b567`, CI verde confirmada por el propietario. Validación real en CachyOS/WebKit; no acredita cobertura universal. Cierre oficial de F.4 acreditado mediante `5ad8129`, CI verde confirmada por el propietario.

## 6.5.F.5 — Validación real UX-06 (2026-12-27)

- C.1: cinco arranques en desarrollo sin blanco ni parpadeo; logo fugaz en 1/5. C.2: cinco arranques release sin blanco ni parpadeo, logo no perceptible.
- C.3.D: cinco arranques en desarrollo con logo visible; C.3.D.4: estética 5/5 (tamaño, centrado, nitidez, adaptación y transición).
- C.3.E: cinco arranques release, ~0,5 s negro + 2,5 s logo = 3 s, seis criterios confirmados.
- C.3.F.4: cinco arranques release, cada uno ~0,5 s negro + 2 s logo = 2,5 s. 7/7: sin blanco, logo 5/5, fade-in suave, duración adecuada, transición limpia, funcionamiento/cierre correctos y aprobación definitiva.
- Resultados comunicados por el propietario; tiempos aproximados, no instrumentales. No se acredita prueba gráfica de reducción de movimiento ni cobertura universal. Producción `6ab0d28`, CI verde confirmada por el propietario. Cierre oficial condicionado a CI documental verde.
