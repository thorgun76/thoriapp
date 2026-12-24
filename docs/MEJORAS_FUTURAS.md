# Mejoras futuras — propuestas no comprometidas

Este documento es la **fuente única** de propuestas de evolución de Thoriapp. **No es un
catálogo de incidencias, no es un plan de fases y no forma parte del alcance vigente.**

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

## Registro de propuestas

| Ref. | Título | Área | Estado | Horizonte |
|---|---|---|---|---|
| **MF-001** | Diagnóstico avanzado de las causas de stuttering | Benchmarks | Propuesta pendiente de estudio | Posterior a la primera versión pública estable |
| **MF-002** | Simplificación del observador y comunicación de privacidad | UX/UI | Propuesta pendiente de estudio | No bloqueante para PUB-STEAM.3 |
| **MF-003** | Diagnóstico y optimización inteligente del sistema | Sistema / hardware | Propuesta pendiente de estudio | Posterior a la primera versión pública estable (orientativo) |

### MF-001 — Diagnóstico avanzado de las causas de stuttering

- **Área:** Benchmarks.
- **Estado:** propuesta pendiente de estudio.
- **Horizonte:** posterior a la primera versión pública estable.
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
- **Valor potencial:** alto.
- **Complejidad preliminar:** alta.
- **Restricciones:** evitar sobrecarga significativa durante las mediciones, privilegios
  innecesarios y diagnósticos causales sin evidencia suficiente.
- **No compromete** implementación, fecha ni versión.

**Qué no se ha hecho:** no se ha investigado la viabilidad técnica de eBPF, perf ni
tracepoints, no se ha evaluado su coste, no se ha diseñado nada y no se ha modificado código.
El registro de esta propuesta **no** altera prioridades, fases cerradas ni el estado de
PUB-STEAM.3.

### MF-002 — Simplificación del observador y comunicación de privacidad

- Registro autorizado por el propietario el 2026-12-23; prioridad orientativa baja.
- Proponer activación por defecto, indicador de estado en la barra lateral y control
  en configuración con explicación de las consecuencias de desactivarlo.
- Comunicar el compromiso de procesamiento y almacenamiento local, sin envío de
  datos de usuario a servidores ni telemetría. Antes de publicar garantías absolutas,
  verificar comunicaciones de red y dependencias; no se certifica todavía su cumplimiento.
- El observador vigente sigue siendo opcional y apagado por defecto según AGENTS.md.
- No se autoriza implementación ni cambio de reglas vigentes; requiere evaluación y autorización.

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
Comprobaciones preferentemente de solo lectura y con permisos del usuario; distinguir ausencia
real, inaccesibilidad y falta de evidencia. Si fueran necesarios permisos adicionales, estudiar
mínimos privilegios, consentimiento explícito y explicación de la necesidad. No ejecutar
Thoriapp permanentemente como root; no modificar automáticamente BIOS, frecuencias, voltajes,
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
MF-003 puede complementar MF-001, pero no la absorbe ni autoriza su implementación; MF-002
permanece independiente. No altera fases cerradas, aplazamientos, soporte público exclusivo
de Steam, dependencias pendientes ni la evaluación de 6.5.E.2. No asigna numeración de fase
ni prioridad definitiva. No se ha auditado código, probado interfaces, elegido dependencias,
validado hardware ni desarrollado código; esta entrada recoge la propuesta y una evaluación
conceptual de riesgos, no una certificación de viabilidad. No iniciar investigación detallada,
diseño ni implementación sin autorización posterior del propietario.
