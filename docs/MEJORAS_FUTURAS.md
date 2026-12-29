# Mejoras futuras — propuestas no comprometidas

Este documento es la **fuente única** de propuestas de evolución de Thoriapp. **No es un
catálogo de incidencias ni un plan de fases.** El registro no amplía por sí mismo el alcance vigente; conserva también la trazabilidad de las propuestas parcialmente implementadas tras autorización expresa.

## Qué es y qué no es este registro

Las propuestas registradas aquí:

- **No son incidencias** ni tareas aprobadas.
- **No amplían automáticamente el alcance actual** de la fase, del bloque ni de la
  intervención en curso.
- **Requieren diagnóstico, evaluación y autorización expresa** del propietario antes de
  implementarse.
- **Se mantienen entre versiones y conversaciones**: no se pierden ni se reescriben al cerrar
  una fase, y no desaparecen por no haber sido retomadas.

Registrar una propuesta **no** es autorización para investigarla, diseñarla, implementarla ni
para abrir una intervención sobre ella. Una propuesta registrada en una conversación anterior no
vincula a ninguna siguiente.

Este documento **no duplica ni sustituye** `STATUS.md` (estado y deuda técnica),
`docs/planificacion-fases.md` (roadmap), ni el catálogo de incidencias. Las incidencias y las
deudas vigentes se consultan allí, no aquí.

## Cómo se usa

- **Al preguntar el propietario por mejoras futuras**, la consulta a este documento es
  obligatoria: es la referencia permanente de las propuestas existentes.
- **Cuando el propietario autorice registrar una nueva propuesta**, este documento se
  actualiza añadiéndola y se compromete su entrada en la siguiente consolidación documental.
- Las propuestas **no se priorizan aquí** controlando el roadmap: su horizonte es informativo.

## Principio global de arquitectura y seguridad — mínimo privilegio

**Requisito obligatorio aprobado por el propietario el 2026-12-24.** No constituye una
propuesta aplazada: se aplica a todas las funcionalidades actuales y futuras de Thoriapp,
con prioridad sobre cualquier decisión técnica, mejora de rendimiento o funcionalidad.
Su registro no certifica que el código actual haya sido auditado ni autoriza cambios de código.

### Restricciones innegociables

- Ejecutar Thoriapp y sus procesos auxiliares exclusivamente como usuario sin privilegios.
- Nunca solicitar permisos root ni contraseñas para elevar privilegios.
- Nunca ejecutar comandos mediante `sudo`, `su`, `pkexec` o mecanismos equivalentes.
- Nunca instalar automáticamente dependencias mediante gestores que requieran elevación.
- Nunca modificar archivos protegidos del sistema ni permisos de dispositivos para obtener acceso.
- Nunca crear servicios privilegiados ni procesos auxiliares ejecutados como root.
- Nunca modificar automáticamente parámetros del kernel, BIOS, GRUB, sysctl ni configuraciones globales.

### Degradación controlada

Detectar la falta de permisos o dependencias, informar claramente al usuario, deshabilitar
solo la capacidad afectada y mantener operativo el resto de Thoriapp. Cuando corresponda,
ofrecer instrucciones informativas para cambios o instalaciones manuales fuera de la aplicación,
sin ejecutar dichos cambios ni intentar eludir restricciones. Distinguir datos ausentes,
inaccesibles y no verificables; no sustituir métricas inaccesibles por ceros ficticios.

### Criterios de aceptación transversales

- Funcionamiento como usuario sin privilegios y ausencia de autenticación administrativa.
- Ausencia de bloqueos o cierres inesperados por permisos o dependencias ausentes.
- Degradación controlada y mensajes claros para las capacidades afectadas.
- Cumplimiento de esta política por las contribuciones y desarrollos futuros.
- Verificación de estos criterios en las intervenciones pertinentes, sin presuponer cumplimiento actual.

## Registro de propuestas

| Ref. | Título | Área | Estado | Horizonte |
|---|---|---|---|---|
| **MF-001** | Diagnóstico avanzado de las causas de stuttering | Benchmarks | Integrada en MF-004 (referencia histórica) | Horizonte de MF-004 |
| **MF-002** | Simplificación del observador y comunicación de privacidad | UX/UI | Parcialmente implementada en 8.D (`36fcd1b`); evaluación y comunicación de privacidad aplazadas | No bloqueante para PUB-STEAM.3 |
| **MF-003** | Diagnóstico y optimización inteligente del sistema | Sistema / hardware | Propuesta pendiente de estudio | Posterior a la primera versión pública estable (orientativo) |
| **MF-004** | Diagnóstico avanzado de rendimiento | Diagnóstico / Benchmarks | Propuesta pendiente de estudio | Posterior a la primera versión pública estable (orientativo) |

### MF-001 — Diagnóstico avanzado de las causas de stuttering

- **Estado:** integrada documentalmente en MF-004 por autorización del propietario el 2026-12-24.
- **Trazabilidad:** se conserva el identificador histórico; no constituye una línea de desarrollo independiente.
- **Destino:** todos sus requisitos técnicos y referencias se conservan en MF-004, apartado 5.1.
- **Alcance:** no se autoriza investigación, diseño ni implementación; no se alteran prioridades ni fases cerradas.

### MF-002 — Simplificación del observador y comunicación de privacidad

- Registro autorizado por el propietario el 2026-12-23; prioridad orientativa baja.
- Proponer activación por defecto, indicador de estado en la barra lateral y control
  en configuración con explicación de las consecuencias de desactivarlo.
- Comunicar el compromiso de procesamiento y almacenamiento local, sin envío de
  datos de usuario a servidores ni telemetría. Antes de publicar garantías absolutas,
  verificar comunicaciones de red y dependencias; no se certifica todavía su cumplimiento.
- Autorización inicial del 2026-12-29: traslado del control a Configuración, Toggle corporativo e indicador lateral, con autoridad de Rust. El propietario amplió expresamente el alcance en 8.D a la activación predeterminada sin preferencia explícita, preservación de preferencias guardadas, apagado preventivo ante error de lectura, explicación funcional y comunicación de fallos de guardado.
- **Estado vigente: parcialmente implementada y acreditada** en producción `36fcd1b` (CI verde confirmada por el propietario el 2026-12-29), con cierre documental de 8.D aún condicionado. Control en Configuración e indicador lateral informativo; estado confirmado por Rust, solicitudes coordinadas, explicaciones bilingües y avisos visibles. El observador sigue siendo opcional; activo por defecto únicamente sin preferencia explícita. Las preferencias explícitas se respetan, un fallo de lectura inicial lo deja apagado y un fallo de guardado conserva el estado efectivo de esta ejecución sin afirmar persistencia. El reintento usa la preferencia efectiva. No se modifica la lógica de detección ni la frontera Steam.
- Validación acumulada de 8.D: 4884 pruebas distintas más un control estático, 42/42 controles reales comunicados por el propietario. Activación sin preferencia y fallos de almacenamiento acreditados por pruebas automatizadas; las comprobaciones reales no reproducen esos fallos. Véase STATUS.md y THORIAPP_HANDOFF.md.
- **Pendiente y sin autorización de implementación:** evaluación específica de comunicaciones de red y dependencias y comunicación ampliada de garantías de privacidad. El funcionamiento de Configuración e idioma sin Internet no acredita ausencia universal de comunicaciones de red, envío de datos o telemetría. No se considera completada MF-002 ni se amplían automáticamente sus requisitos.

### MF-003 — Diagnóstico y optimización inteligente del sistema

- **Denominación funcional:** Diagnóstico del sistema.
- **Área:** Sistema, hardware y optimización gaming.
- **Registro autorizado:** 2026-12-24 por el propietario.
- **Estado:** propuesta pendiente de estudio y aprobación de implementación.
- **Horizonte recomendado:** posterior a la primera versión pública estable; informativo.
- **Valor potencial:** alto. **Complejidad preliminar:** alta.
- **Fase, versión y fecha:** sin asignar; revisar el roadmap vigente antes de comprometerlas.
- **Objetivo:** detectar oportunidades de optimización específicas del equipo Linux, explicar
  su relevancia, recomendar cambios seguros y verificar su aplicación mediante evidencias.
  No es un optimizador automático ni una promesa de rendimiento.

#### Motivación y caso aportado por el propietario

Equipo de referencia: AMD Ryzen 5 5600X, Radeon RX 6600 de 8 GB, Gigabyte B550M DS3H,
CachyOS y RADV. Según el diagnóstico manual comunicado por el propietario, tras activar
Resizable BAR (Smart Access Memory), BAR 0 pasó de 256 MB a 8 GB y BAR 2 de 2 MB a 256 MB.
También se configuró `MESA_SHADER_CACHE_MAX_SIZE=12G` en `/etc/environment`.
Son observaciones aportadas por el propietario, no mediciones verificadas en esta intervención
ni evidencia de una mejora de FPS. Los tamaños de BAR y el límite de caché no son objetivos
universales ni parámetros que deban aplicarse automáticamente a otros equipos.

#### Alcance funcional futuro

- Inventario: fabricante y modelo de CPU/GPU/placa base, VRAM, RAM, versión de BIOS,
  arranque UEFI/Legacy, distribución, kernel activo y alternativos instalados, controladores
  gráficos activos, Mesa/Vulkan, sesión Wayland/X11, Resizable BAR, caché de shaders,
  espacio disponible y errores gráficos relevantes, cuando puedan acreditarse.
- Priorizar interfaces nativas de Linux (sysfs, PCI, DMI, Vulkan API y otras fuentes fiables),
  con alternativas justificadas; no depender exclusivamente de Arch Linux o CachyOS.
- Recomendaciones adaptadas al hardware y software, sin consejos genéricos ni puntuaciones
  arbitrarias. Separar hechos observados, inferencias, desconocidos y posibles causas.
- Permitir repetir el análisis después de cambios y verificar el estado efectivo.

**Resizable BAR / SAM:** comprobar la GPU concreta, recursos BAR actuales y tamaños soportados
cuando sean accesibles, modo UEFI y compatibilidad de la plataforma; explicar tecnología,
beneficios potenciales y limitaciones. Proporcionar orientación manual de BIOS específica de
la placa y revisión/firmware únicamente con información fiable; verificar posteriormente.
La compatibilidad de la GPU o un BAR pequeño no bastan para afirmar un defecto ni la
compatibilidad del sistema completo. No modificar BIOS automáticamente.

**Caché de shaders de Mesa:** identificar controlador, configuración efectiva cuando sea
verificable, personalizaciones, espacio disponible en el sistema de archivos correspondiente
y contexto de ejecución. Explicar ventajas, límites y posibles tamaños adecuados; ofrecer
instrucciones globales o por juego, reversión y verificación posterior. La ausencia de una
variable personalizada no es un error; 12 GB no es una recomendación universal. No confundir
la configuración de Thoriapp con la efectiva del proceso del juego ni las distintas cachés.

**Estabilidad gráfica (ampliación posterior al MVP):** investigar detección de GPU reset,
ring timeout, GPU page fault, Vulkan device lost, errores de VKD3D-Proton e incompatibilidades
entre componentes gráficos. Distinguir síntomas, problemas confirmados y causas posibles.
No recomendar cambios de kernel, downgrades de Mesa ni cambios críticos sin evidencia suficiente.

#### Estados y contenido de recomendaciones

Estados propuestos (semántica por definir): Correcto; Mejora disponible; Advertencia;
Problema detectado; No compatible; No aplicable; No se ha podido verificar;
Requiere intervención manual. No tratar una optimización opcional como problema crítico.
Cada recomendación debe explicar qué se detectó, relevancia, beneficio potencial, riesgo,
evidencia, instrucciones de cambio, reversión y método de verificación. Si no puede
acreditarse una instrucción segura, limitarse a informar y explicar qué falta verificar.

#### Integración con benchmarks

Reutilizar benchmarks y comparativas existentes para evaluar cambios bajo condiciones
controladas (p. ej., Resizable BAR desactivado frente a activado): FPS medios, 1% lows,
0.1% lows, frametime, estabilidad y stuttering, respetando las métricas y criterios vigentes.
Más FPS medios no implica necesariamente un resultado mejor. Estudiar, por separado,
la posibilidad de instantáneas de configuración relevante por benchmark, sin reconstruir
el pasado con el estado presente. No modificar el motor de comparación ni los contratos
persistidos sin justificación, diseño, autorización, versión/migración cuando corresponda
y pruebas de compatibilidad. No se presupone que todas las métricas sean causas demostradas.

#### Seguridad, permisos y privacidad

Principio: **detectar, explicar, recomendar y verificar antes que modificar**.
Comprobaciones preferentemente de solo lectura y exclusivamente con permisos del usuario;
distinguir ausencia real, inaccesibilidad y falta de evidencia. Aplicar el principio global de
mínimo privilegio: nunca solicitar elevación, ni siquiera temporal o consentida; degradar
la capacidad afectada y ofrecer únicamente orientación manual fuera de Thoriapp. No modificar
automáticamente BIOS, frecuencias, voltajes,
archivos críticos, controladores ni aplicar optimizaciones experimentales indiscriminadas.
No prometer mejoras no demostradas. Minimizar datos identificativos de hardware y registros;
no introducir telemetría ni servicios remotos como requisito de esta propuesta.

#### Encaje arquitectónico preliminar (no es diseño aprobado)

Evaluar separadamente detección de hardware/configuración, motor de reglas y recomendaciones,
verificación, base de conocimiento, integración con benchmarks e interfaz. Rust mantiene
la autoridad de detección e interpretación; React/TypeScript presenta mediante el IPC de
Tauri, sin duplicar reglas. Estudiar reglas deterministas y extensibilidad según evidencia,
sin introducir abstracciones, dependencias, IA remota ni nuevos contratos por anticipado.
La base de conocimiento deberá considerar vigencia, procedencia y compatibilidad de las reglas.

#### UX/UI y MVP candidato

Interfaz sobria: resumen de hardware, estado general, mejoras disponibles, advertencias y
acción de volver a analizar; detalles técnicos e instrucciones desplegables. Sin puntuaciones
arbitrarias ni porcentajes de mejora inventados.

MVP futuro candidato, sujeto a diagnóstico y aprobación:
1. Detección de hardware.
2. Detección de UEFI.
3. Detección y verificación de Resizable BAR.
4. Detección de Mesa y RADV.
5. Diagnóstico de caché de shaders.
6. Recomendaciones explicadas y verificables.
7. Interfaz de diagnóstico de solo lectura.

Ampliar después a otros fabricantes/controladores, estabilidad gráfica e integración avanzada
con benchmarks según necesidad acreditada. No asumir soporte universal en el MVP.

#### Riesgos y dependencias a evaluar antes de diseñar

- Variabilidad entre distribuciones, kernels, versiones de firmware, múltiples GPU,
  controladores y entornos aislados (Flatpak, contenedores, Steam/Proton).
- Acceso restringido a DMI, PCI y logs; distinguir falta de permisos de incompatibilidad.
- Interpretación incorrecta de recursos PCI y capacidades ReBAR; verificar la GPU/dispositivo
  correcto y no extrapolar la compatibilidad completa ni el rendimiento.
- Configuración efectiva de Mesa dependiente del proceso, versión, rutas y entorno; espacio
  disponible y permisos; no confundir límites configurados con uso efectivo.
- Registros gráficos incompletos o ambiguos, correlación temporal frente a causalidad,
  privacidad y sobrecarga de recopilación; evitar interferir con benchmarks.
- Necesidad de fuentes fiables y mantenimiento de instrucciones de firmware, controladores
  y reglas de compatibilidad; no se seleccionan dependencias ni se verifican APIs todavía.
- Validación real en equipos representativos con y sin capacidades, permisos limitados,
  configuraciones personalizadas y cambios reversibles; fixtures no sustituyen validación real.
- Persistencia histórica y comparabilidad: cualquier instantánea nueva exige estudiar
  compatibilidad y preservar datos y autoridad de Rust.

#### Visión y límites de planificación

Tres pilares: **Sistema** (diagnóstico y optimización global), **Juego** (perfiles, argumentos,
Proton, Mesa y wrappers) y **Validación** (benchmarks y comparativas objetivas).
MF-003 puede complementar MF-004 (que integra MF-001), pero no la absorbe ni autoriza su implementación; MF-002
permanece independiente. No altera fases cerradas, aplazamientos, soporte público exclusivo
de Steam, dependencias pendientes ni la evaluación de 6.5.E.2. No asigna numeración de fase
ni prioridad definitiva. No se ha auditado código, probado interfaces, elegido dependencias,
validado hardware ni desarrollado código; esta entrada recoge la propuesta y una evaluación
conceptual de riesgos, no una certificación de viabilidad. No iniciar investigación detallada,
diseño ni implementación sin autorización posterior del propietario.

### MF-004 — Diagnóstico avanzado de rendimiento

- **Denominación funcional:** Diagnóstico avanzado.
- **Área:** Diagnóstico / Benchmarks.
- **Registro autorizado:** 2026-12-24 por el propietario.
- **Estado:** propuesta pendiente de estudio y autorización de implementación.
- **Horizonte:** posterior a la primera versión pública estable (orientativo).
- **Valor potencial:** alto. **Complejidad preliminar:** alta.
- **Fase, versión y fecha:** sin asignar. Las fases candidatas descritas abajo no son fases aprobadas del roadmap.
- **Integración de MF-001:** autorizada documentalmente el 2026-12-24; el diagnóstico
  especializado de stuttering forma parte de este único módulo, sin desarrollo independiente.
- **Relación:** MF-003 (configuración del sistema) permanece independiente. Evaluar
  reutilización de recopiladores, identidad de procesos, reglas y comparaciones sin
  duplicar funcionalidades. MF-002 permanece independiente.
- **Restricción obligatoria:** principio global de arquitectura y seguridad — mínimo privilegio.
- **Alcance:** registro documental; no se ha auditado código ni evaluado la viabilidad
  de herramientas, métricas o dependencias. ECharts es candidato, no dependencia aprobada.

#### 1. Objetivo

Incorporar un módulo independiente denominado **Diagnóstico avanzado**, capaz de identificar posibles causas de problemas de rendimiento en videojuegos bajo Linux mediante la recopilación y correlación temporal de métricas del hardware, procesos, hilos y sistema operativo.

Actualmente, Thoriapp permite comprobar si una optimización mejora o empeora el rendimiento. Este nuevo módulo debe ayudar a entender por qué sucede.

Los tres pilares de Thoriapp serían:

- **Optimización:** cómo mejorar el rendimiento.
- **Benchmark:** comprobar si realmente ha mejorado.
- **Diagnóstico:** investigar por qué el juego funciona mal.

#### 2. Herramientas y fuentes de información

Aprovechar MangoHud, ya integrado en Thoriapp, junto con herramientas del paquete `sysstat` y otras fuentes nativas de Linux.

| Herramienta | Información recopilada |
|---|---|
| MangoHud | FPS, frametime, GPU, VRAM, RAM, temperaturas y frecuencias |
| pidstat | Consumo individual de hilos, espera de CPU y cambios de contexto |
| mpstat | Utilización individual de los procesadores lógicos |
| iostat | Actividad y latencia del almacenamiento |
| sar | Estadísticas adicionales del sistema y red |
| vmstat | Actividad de RAM, SWAP y tareas bloqueadas; ZRAM mediante fuentes específicas accesibles |
| journalctl | Errores accesibles del kernel, GPU y controladores |
| /proc y /sys | Información de procesos, hardware y configuración del sistema |
| Logs del videojuego | Errores internos y eventos del cliente, cuando estén disponibles |

Detectar automáticamente las dependencias disponibles. Si falta alguna, informar al usuario y permitir un funcionamiento parcial del módulo.

No requerir servicios permanentes de sysstat. Aplicar el principio global de arquitectura y
seguridad — mínimo privilegio. `sysstat`, `pidstat`, `mpstat`, `iostat`, `sar`, `vmstat`,
MangoHud, `/proc`, `/sys` y `journalctl` se utilizarán exclusivamente con los permisos
del usuario actual. Marcar métricas o registros inaccesibles como no disponibles, sin
eludir restricciones. Las dependencias ausentes solo podrán motivar instrucciones de
instalación manual fuera de Thoriapp; nunca instalación automática con elevación.

#### 3. Detección automática del videojuego

El backend en Rust deberá identificar correctamente:

- PID real del videojuego.
- Hilos internos y sus identificadores.
- Steam AppID, cuando corresponda.
- Versión de Proton o Wine.
- API gráfica utilizada, cuando sea detectable.
- Kernel y planificador activo.
- Configuración del hardware.
- Argumentos de lanzamiento y variables de entorno relevantes, excluyendo información sensible.

Evitar confundir el proceso real del videojuego con procesos auxiliares de Steam, Steam Runtime, Wine o Proton.

Contemplar cambios de PID al reiniciar el juego y evitar asociar registros a procesos incorrectos.

Mantener la filosofía actual de Thoriapp: la aplicación no debe lanzar directamente los videojuegos.

#### 4. Interfaz gráfica interactiva

La gráfica temporal debe ser el elemento central de este módulo.

Evaluar Apache ECharts para su implementación en React, comprobando previamente su compatibilidad, rendimiento y adecuación a la arquitectura existente.

##### Línea temporal sincronizada

Mostrar diferentes métricas sobre un mismo eje temporal:

- FPS.
- Frametime.
- Utilización total de CPU.
- Utilización de GPU.
- Hilo del juego con mayor utilización.
- Frecuencias de CPU y GPU.
- Temperaturas.
- RAM y VRAM.
- Actividad de SWAP y ZRAM.
- Cambios de contexto.
- Actividad y latencia del almacenamiento.

Utilizar ejes independientes o gráficas sincronizadas cuando las unidades de medida sean diferentes, evitando representaciones engañosas.

##### Colores orientativos

- Rojo: frametime.
- Azul: utilización de GPU.
- Amarillo: utilización de CPU.
- Morado: utilización del hilo más ocupado.
- Verde: FPS.

Adaptar los colores al tema actual de Thoriapp y garantizar una correcta legibilidad.

##### Interacciones

- Zoom sobre intervalos temporales.
- Desplazamiento por la grabación.
- Activación y desactivación individual de métricas.
- Cursor temporal sincronizado entre gráficas.
- Tooltips con valores exactos.
- Selección de intervalos problemáticos.
- Marcadores automáticos de anomalías.
- Marcadores manuales introducidos por el usuario.
- Restablecimiento de zoom.
- Comparación entre diferentes sesiones de diagnóstico.

##### Panel de información contextual

Al seleccionar un instante de la gráfica, mostrar:

- FPS y frametime de ese momento.
- Utilización de CPU y GPU.
- Estado individual de los hilos del videojuego mediante barras horizontales.
- Frecuencias y temperaturas.
- Actividad de memoria.
- Eventos y errores registrados alrededor de ese instante.
- Posibles anomalías detectadas.

El usuario debe poder desplazarse por toda la grabación y observar cómo evolucionan simultáneamente estas métricas.

#### 5. Motor de detección automática de anomalías

Implementar en Rust un motor de reglas extensible que correlacione las diferentes fuentes de información.

Ejemplos de patrones:

| Patrón detectado | Posible diagnóstico |
|---|---|
| GPU cercana al 100% y FPS bajos | Limitación gráfica |
| GPU infrautilizada y frametime elevado | Espera de CPU, sincronización u otra limitación |
| CPU total baja y un hilo saturado | Posible cuello de botella monohilo |
| Varios hilos saturados | Posible limitación de procesamiento paralelo |
| Cambios de contexto elevados | Posible problema de planificación o sincronización |
| Temperaturas elevadas y reducción de frecuencias | Posible thermal throttling |
| VRAM próxima al límite | Posible presión de memoria gráfica |
| Actividad intensa de SWAP o ZRAM | Posible impacto de gestión de memoria |
| Latencia elevada de almacenamiento | Posible problema de carga de recursos |
| Errores AMDGPU o del controlador | Posible problema gráfico |
| Errores recurrentes del cliente | Posible problema del motor o archivos del juego |

Las reglas deberán considerar la duración, frecuencia, contexto y coincidencia temporal de las anomalías, evitando generar alertas por picos aislados normales.

Cada diagnóstico debe incluir:

- Anomalía detectada.
- Intervalo temporal afectado.
- Evidencias que respaldan el diagnóstico.
- Nivel de confianza.
- Posibles causas alternativas.
- Recomendaciones de investigación.
- Posibles pruebas para confirmar o descartar la hipótesis.

**Nunca presentar una correlación como una causalidad demostrada.**

Tampoco asumir que una GPU infrautilizada implica necesariamente un cuello de botella de CPU, ya que pueden existir esperas de sincronización, límites de FPS, problemas de red u otras causas.

#### 5.1. Diagnóstico especializado de stuttering (integración de MF-001)

- **Objetivo:** identificar posibles causas de los picos de frametime, complementando las
  métricas y comparaciones existentes.
- **Posibles causas a investigar:** compilación de shaders, contención de CPU, presión de
  memoria, actividad de almacenamiento y controladores.
- **Tecnologías candidatas en Linux:** eBPF, perf y tracepoints. **Viabilidad todavía no
  evaluada.**
- **Referencia tecnológica:** Stuttometer.
- **Repositorio de referencia:** <https://github.com/xdr0p/stuttometer>
- **Artículo de referencia:**
  <https://elchapuzasinformatico.com/2026/12/stuttometer-software-stuttering-juegos/>
- **Restricciones:** evitar sobrecarga significativa durante las mediciones, privilegios
  elevados y diagnósticos causales sin evidencia suficiente. Aplicar el principio global de
  mínimo privilegio: descartar técnicas que requieran elevación; eBPF, perf y tracepoints
  solo serán candidatos si resultan accesibles sin privilegios adicionales.
- Reutilizar la recopilación temporal y el motor de reglas de MF-004; no crear un segundo
  motor de diagnóstico ni una sesión independiente exclusivamente para stuttering.
- No compromete implementación, fecha ni versión.

No se ha investigado la viabilidad técnica de eBPF, perf ni tracepoints, ni evaluado su
coste; no se ha diseñado ni modificado código. La integración documental no altera
prioridades, fases cerradas ni el estado de PUB-STEAM.3.

#### 6. Gestión de sesiones

Incorporar sesiones de diagnóstico independientes, asociadas a cada videojuego.

Cada sesión deberá almacenar:

- Fecha y duración.
- Configuración del videojuego.
- Hardware detectado.
- Versión del kernel.
- Versión de Proton o Wine.
- Argumentos de lanzamiento.
- Registros originales.
- Métricas normalizadas.
- Anomalías detectadas.
- Marcadores del usuario.
- Resumen del diagnóstico.

Permitir iniciar y detener manualmente la recopilación.

Contemplar la integración con las pruebas y comparaciones existentes de Thoriapp, sin alterar su funcionamiento actual ni romper la compatibilidad con los datos ya guardados.

#### 7. Comparación de diagnósticos

Permitir comparar sesiones realizadas con diferentes configuraciones:

- Versiones de Proton.
- Vulkan frente a DirectX 12.
- Diferentes kernels.
- Planificadores de CPU.
- Variables de entorno.
- Configuraciones gráficas.
- Smart Access Memory activado o desactivado.
- Diferentes configuraciones de ZRAM.
- Otras optimizaciones.

La comparación debe mostrar no solamente las diferencias de FPS, sino también si una configuración reduce la frecuencia, duración o gravedad de las anomalías detectadas.

Reutilizar, cuando sea posible, el motor estadístico y los criterios de comparación existentes en Thoriapp.

#### 8. Exportación de diagnósticos para análisis externo e IA

Incorporar una opción denominada **Exportar diagnóstico**.

Generar un archivo ZIP que pueda contener:

- CSV original de MangoHud.
- Registros de pidstat.
- Registros de mpstat.
- Registros de vmstat.
- Registros de iostat.
- Eventos relevantes del sistema.
- Logs del videojuego, si el usuario autoriza su inclusión.
- Información del hardware.
- Configuración de la sesión.
- Métricas normalizadas.
- Resumen de anomalías en JSON.
- Informe legible en Markdown.

El objetivo es que el usuario pueda compartir el diagnóstico con una IA o un especialista sin tener que recopilar manualmente información mediante múltiples terminales.

Incluir mecanismos de anonimización y exclusión de datos privados, rutas personales, conversaciones, credenciales y otros datos sensibles.

#### 9. Arquitectura propuesta

Mantener el stack actual de Thoriapp:

- Rust para recopilación, gestión de procesos, normalización, correlación y análisis.
- React para la interfaz.
- Tauri para la comunicación entre frontend y backend.
- Apache ECharts como candidato para las visualizaciones avanzadas.

Diseñar el sistema de forma modular:

1. Detector de procesos.
2. Gestor de sesiones.
3. Recopiladores de métricas.
4. Normalizador de datos.
5. Motor de sincronización temporal.
6. Motor de detección de anomalías.
7. Visualizador interactivo.
8. Comparador de diagnósticos.
9. Exportador de informes.

Utilizar formatos de salida estructurados de las herramientas cuando estén disponibles, evitando depender innecesariamente del formato visual de sus terminales.

#### 10. Rendimiento y seguridad

Las comparaciones de kernels, BIOS/SAM, ZRAM y otras configuraciones se limitarán a
observar cambios realizados externamente por el usuario; no aplicarlos desde Thoriapp.
Los diagnósticos deberán respetar los criterios de aceptación transversales de mínimo
privilegio, incluso si ello impide obtener alguna métrica.

La monitorización no debe convertirse en una causa adicional de pérdida de rendimiento.

Contemplar:

- Intervalos de muestreo configurables.
- MangoHud con muestreo de alta frecuencia cuando sea necesario.
- Sysstat con intervalos razonables, inicialmente de un segundo.
- Procesamiento asíncrono.
- Escritura eficiente de registros.
- Límites de almacenamiento.
- Limpieza de procesos auxiliares al finalizar.
- Gestión de cierres inesperados.
- Sincronización temporal fiable.
- Tratamiento de muestras ausentes.
- Reducción de puntos visualizados en sesiones extensas, preservando los picos importantes.
- Medición experimental de la sobrecarga introducida por el propio módulo.

El diagnóstico avanzado debe ser opcional y permanecer desactivado durante los benchmarks normales, salvo elección expresa del usuario.

#### 11. Caso de uso real que motiva esta mejora

Durante una investigación de rendimiento de Path of Exile 2 en CachyOS, se observaron los siguientes síntomas:

- Caídas graves de FPS durante encuentros Abyss.
- Frametime superior a 70 ms.
- GPU con utilización extremadamente baja durante los tirones.
- CPU total lejos del 100%.
- Temperaturas normales.
- Hilos individuales alcanzando niveles elevados de utilización.
- Actividad de ZRAM.
- Numerosos errores recurrentes en el log del cliente.

El mismo videojuego funcionaba correctamente en Windows con el mismo hardware, según la experiencia del usuario.

Para investigar el problema fue necesario utilizar manualmente MangoHud, btop, top, pidstat, vmstat y los registros del cliente.

Este caso demuestra la utilidad de centralizar todas estas herramientas dentro de Thoriapp, aunque la causa definitiva del problema todavía no se ha confirmado.

#### 12. Fases futuras de implementación

- **Fase A:** detección de dependencias, procesos y recopilación de métricas.
- **Fase B:** sincronización temporal y almacenamiento de sesiones.
- **Fase C:** gráfica interactiva y panel de hilos.
- **Fase D:** detección automática de anomalías.
- **Fase E:** comparación de diagnósticos.
- **Fase F:** exportación de informes para análisis externo e IA.
- **Fase G:** validación, pruebas de sobrecarga y optimización.

#### Prioridad orientativa

**Alta — Valor estratégico futuro, sin prioridad vinculante para el roadmap.**

Esta funcionalidad podría convertirse en una de las principales características diferenciadoras de Thoriapp dentro del ecosistema de gaming en Linux.

No se autoriza investigación detallada, instalación de dependencias, diseño definitivo ni
implementación. No se modifican benchmarks, perfiles, comparaciones ni MangoHud existentes.
