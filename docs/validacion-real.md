# Validación real en el equipo (CachyOS)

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

La fase está **cerrada** con una limitación declarada. El observador es **experimental y
opcional, apagado por defecto**: no se lee `/proc` si el usuario no lo pide. Apagado por
defecto es lo correcto, no una carencia.

La limitación conocida (Heroic + Heronite simultáneos) se describe en
`sesiones-de-ejecucion.md` y en `STATUS.md`. Este protocolo **no la reabre**: su investigación
está aplazada y exige una captura nueva con el observador activo.

## Antes de empezar

Comprobar que el observador está **encendido** (interruptor de la interfaz). Si está apagado,
el protocolo no mide nada: los pasos siguientes asumen que se está leyendo `/proc`.

Ejecutar los pasos **en este orden**; no dar por bueno un paso porque el anterior pasó.

### Paso 1 — Referencia sin juegos

Con todo cerrado, encender el observador y esperar una pasada. Se espera «no corre nada».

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

**6.5.F.1 — UX-01 y UX-04: acreditación técnica (2026-12-24).** Producción `af938c62e290d05f38740fde33b99ae4e1768d03`, publicada en main con CI verde confirmada por el propietario. Auditoría independiente favorable; 56/56 pruebas focalizadas (incluidas en las 2421/2421 de frontend), TypeScript y build correctos. VR-F1.1 8/8 y VR-F1.2 5/5 en CachyOS, comunicadas por el propietario y capturas revisadas. Cierre oficial condicionado a publicación y CI verde de esta consolidación documental. No se certifica preparación pública.

VR-F1.1: dimensiones, separación, etiquetas/iconos, seguir editando, Escape, foco inicial, ciclo Tab y adaptación estrecha (8/8 declaradas). Captura acredita geometría horizontal.

VR-F1.2: etiqueta, legibilidad, icono/color, confirmación y cancelación (5/5 declaradas). Captura acredita confirmación de cuatro perfiles de 7 Days to Die y foco en Cancelar; etiqueta del menú acreditada por el propietario, no visible en captura. No se exige borrado real.

B3 permanece pendiente para F.2.
