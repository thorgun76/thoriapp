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
