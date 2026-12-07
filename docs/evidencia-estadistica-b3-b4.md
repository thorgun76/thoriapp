# Evidencia estadística de 5.4.3.B.3 y B.4

Registro de la experimentación masiva que sigue a B.2 y de su consolidación. **No es una
decisión de producto**: fórmulas, márgenes, umbrales y elegibilidad **no** se cambian aquí.
El estado general y los hallazgos abiertos están en `STATUS.md`; este documento conserva el
diseño, la procedencia, la contabilidad y las cifras.

**Todo el contenido es sintético** (fixtures del laboratorio). No hay mediciones de juegos
reales, y ninguna cifra de aquí demuestra comportamiento en el equipo del usuario.

---

## 1. Diseño y procedencia

- Módulo de pruebas: `src-tauri/src/stats/stats_b3.rs` (`#[cfg(test)]`). SHA-256 del fichero
  en la ejecución definitiva: `13ed93fea7237166d82e7f5bd1c2069b6831b67db4fa479984b768fb40f76366`.
- Infraestructura: `src-tauri/src/stats/infra_experimental.rs`. Sin cambios en producción.
- Semilla maestra `1_110_270_976`; semilla de celda derivada con FNV-1a propio.
- Directorio persistente de evidencia: `THORIAPP_B3D_DIR=/workspace/b3d-definitiva-2026`.
- Cada bloque se ejecutó **una sola vez**, con `--exact --ignored --test-threads=1
  --nocapture`. Los TSV viven fuera del repositorio; aquí solo se conservan sus huellas.
- Wilson se calculó **a posteriori** a partir de los recuentos en los bloques que no lo
  persisten; el bloque Global **sí** persiste sus propios campos `wilson95_*` y se recompuso
  sobre ellos.

Puntos de entrada (`stats::stats_b3::pruebas_b3d_definitivo::…`):
`b3d_b9a_contaminacion_definitivo`, `b3d_b9b_heterogeneidad_definitivo`,
`b3d_b9c_inversion_definitivo`, `b3d_global_definitivo`, `b3d_factorial_definitivo`.

### Huellas SHA-256 de los cinco bloques

| Bloque | Fichero | SHA-256 | Bytes |
|---|---|---|---|
| B9-A contaminación | `b9a-contaminacion/b9a.tsv` | `be24d270820b1bfc658be7b09848e2953e32a7d187671e1526c965631b01382c` | 21.563 |
| B9-B heterogeneidad | `b9b-heterogeneidad/b9b.tsv` | `5fb2835b215d126a2954b326619d54dd354dc8ea54f293c9f2ee22017f6a7806` | 25.083 |
| B9-C inversión | `b9c-inversion/b9c.tsv` | `98d86400b27b34cf8696830036392581499bf374b9bc192985713da743bea9cd` | 95.010 |
| Global | `global/global.tsv` | `7071090e20de1cb60b68c939df6a84e523933dc6d73e4aaf3b9cce61ee339d58` | 47.330 |
| Factorial | `factorial/factorial.tsv` | `81088da6c41da2df45b08899621d9ff45fd64c385c76b706ad8a90f46bacccf9` | 222.733 |

## 2. Contabilidad definitiva de los cinco bloques

| Bloque | Celdas | Réplicas | Llamadas | Bootstrap | Grabaciones | Escalares | Duración |
|---|---|---|---|---|---|---|---|
| B9-A | 24 | 24.000 | 24.000 | 120.000.000 | 688.000 | 688.000 | 37,03 s |
| B9-B | 36 | 36.000 | 36.000 | 180.000.000 | 1.032.000 | 1.032.000 | 55,77 s |
| B9-C | 45 | 45.000 | 90.000 | 450.000.000 | 1.290.000 | 1.290.000 | 139,51 s |
| Global | 45 | 45.000 | 135.000 | 675.000.000 | 1.290.000 | 3.870.000 | 211,33 s |
| Factorial | 357 | 1.785.000 | 1.785.000 | 8.925.000.000 | 40.800.000 | 40.800.000 | 2.364,70 s |
| **Total** | **507** | **1.935.000** | **2.070.000** | **10.350.000.000** | **45.100.000** | **47.680.000** | **2.808,34 s** |

Una llamada al motor por unidad `Control`; los bloques global e inversión reservan más de una
por réplica (3 y 2 respectivamente). La reserva no es atómica; el consumo fue exacto y no
quedaron unidades sin usar.

### Consumo histórico, separado del definitivo

El presupuesto escalar histórico (**límite 5.000**) fue **excedido** durante el desarrollo:
B.3.c.3 generó ≈81.798 escalares, **16,4×** el límite. Está aceptado por el usuario y **no se
reapertura**. Este consumo **no** se suma a la tabla anterior: la contabilidad definitiva
arriba es independiente y sustituye cualquier cifra de desarrollo.

**Pico de memoria de estos cinco bloques: NO medido** (no se usó `/usr/bin/time`). No se
declara.

## 3. Resultados estadísticos corregidos

Definiciones aplicadas de forma **uniforme**: el margen `M = 3` se evalúa sobre los recuentos
`avg_*`; el margen `M = 8` sobre los recuentos `pct_*`. Cada margen usa **solo sus propios
recuentos**; no se reutilizan los de un margen para evaluar el otro.

- **Falsa conclusión (FC):** `mejora + empeora` dividido por réplicas, restringido a `|efecto| ≤ M`.
- **Potencia:** veredicto en la dirección correcta dividido por réplicas, restringido a `|efecto| > M`.
- **Error direccional incondicional:** errores dividido por réplicas **con `|efecto| > M`**.
- **Error direccional condicional:** errores dividido por veredictos direccionales **de esas
  mismas réplicas** (`|efecto| > M`).

### 3.1 Falsas conclusiones
| n | M3 (num/den) | M3 % | M8 (num/den) | M8 % |
|---|---|---|---|---|
| 3 | 6.492 / 105.000 | 6,18 | 7.258 / 195.000 | 3,72 |
| 4 | 4.159 / 105.000 | 3,96 | 4.408 / 195.000 | 2,26 |
| 5 | 1.702 / 105.000 | 1,62 | 1.713 / 195.000 | 0,88 |
| 8 | 1.875 / 105.000 | 1,79 | 1.662 / 195.000 | 0,85 |
| 10 | 1.602 / 105.000 | 1,53 | 1.442 / 195.000 | 0,74 |
| 20 | 1.400 / 105.000 | 1,33 | 1.093 / 195.000 | 0,56 |
| 30 | 1.244 / 105.000 | 1,18 | 963 / 195.000 | 0,49 |

Por categoría de efecto (M3 / M8): la categoría **nula** (`efecto = 0`) es la más limpia; la
**frontera** (`|efecto| = M`) es la más alta en todos los tamaños. En M8 la brecha
frontera/nulo **crece con n** (×1,93 a n=3, ×13,71 a n=30) porque el nulo cae a 0,13 % mientras
la frontera se estanca en ≈1,7 %. **Esto describe tasas observadas; no demuestra por sí mismo
un defecto del criterio.**

Matiz necesario: en la frontera M8 a n=30, `efecto = +8` produce 1,85 % de `mejora` y
**0,00 %** de `empeora`; `efecto = −8` produce 0,00 % de `mejora` y 1,62 % de `empeora`. Los
veredictos son **direccionalmente correctos**; lo que ocurre es que el motor se atreve a
concluir con un efecto que iguala el margen. Es una cuestión de política de margen, no de
corrección de la dirección.

### 3.2 Potencia

| n | M3 (num/den) | M3 % | M8 (num/den) | M8 % |
|---|---|---|---|---|
| 3 | 33.055 / 150.000 | 22,04 | 17.369 / 60.000 | 28,95 |
| 4 | 33.501 / 150.000 | 22,33 | 17.606 / 60.000 | 29,34 |
| 5 | 27.624 / 150.000 | 18,42 | 15.308 / 60.000 | 25,51 |
| 8 | 37.414 / 150.000 | 24,94 | 19.343 / 60.000 | 32,24 |
| 10 | 40.420 / 150.000 | 26,95 | 20.834 / 60.000 | 34,72 |
| 20 | 51.362 / 150.000 | 34,24 | 26.845 / 60.000 | 44,74 |
| 30 | 59.019 / 150.000 | 39,35 | 31.126 / 60.000 | 51,88 |

La potencia cae con el CV del fixture: M3 a n=3 va de 40,70 % (CV 0,05) a 8,82 % (CV 0,35).

### 3.2 bis Cobertura del intervalo

Denominador por celda: `replicas` de esa celda (5.000). Numerador: `cubre_el_efecto`. Cada
tamaño agrega 3 niveles de CV × 17 efectos = 51 celdas; el denominador por tamaño es 255.000
replicas, y por n×CV es 85.000. **La media y el mínimo son cantidades distintas**: la media
agrega el conjunto; el mínimo describe la peor celda del conjunto.

| n | CV | cubre / denominador | media % | mínimo por celda % |
|---|---|---|---|---|
| 3 | 0,05 | 76.541 / 85.000 | 90,05 | 89,22 |
| 3 | 0,15 | 76.508 / 85.000 | 90,01 | 88,88 |
| 3 | 0,35 | 76.532 / 85.000 | 90,04 | 89,18 |
| 4 | 0,05 | 78.926 / 85.000 | 92,85 | 92,14 |
| 4 | 0,15 | 79.112 / 85.000 | 93,07 | 92,72 |
| 4 | 0,35 | 78.965 / 85.000 | 92,90 | 92,42 |
| 5 | 0,05 | 82.294 / 85.000 | 96,82 | 96,44 |
| 5 | 0,15 | 82.309 / 85.000 | 96,83 | 96,52 |
| 5 | 0,35 | 82.295 / 85.000 | 96,82 | 96,38 |
| 8 | 0,05 | 81.815 / 85.000 | 96,25 | 95,66 |
| 8 | 0,15 | 81.767 / 85.000 | 96,20 | 95,72 |
| 8 | 0,35 | 81.761 / 85.000 | 96,19 | 95,70 |
| 10 | 0,05 | 82.016 / 85.000 | 96,49 | 96,22 |
| 10 | 0,15 | 81.990 / 85.000 | 96,46 | 95,76 |
| 10 | 0,35 | 81.951 / 85.000 | 96,41 | 96,08 |
| 20 | 0,05 | 82.086 / 85.000 | 96,57 | 95,98 |
| 20 | 0,15 | 82.049 / 85.000 | 96,53 | 96,00 |
| 20 | 0,35 | 82.070 / 85.000 | 96,55 | 96,18 |
| 30 | 0,05 | 82.072 / 85.000 | 96,56 | 96,06 |
| 30 | 0,15 | 81.993 / 85.000 | 96,46 | 95,64 |
| 30 | 0,35 | 82.045 / 85.000 | 96,52 | 96,12 |

La cobertura es prácticamente **plana frente al CV** dentro de cada tamaño (diferencias ≤0,2
pp) y depende del tamaño en las condiciones estudiadas: sube de ≈90 % (n=3) a ≈93 % (n=4) y a
≈96,8 % (n=5), con una meseta de ≈96,2–96,6 % por encima. **Esto describe el fixture en los CV
y efectos muestreados; no establece que la cobertura dependa solo de n.** El salto n=4→5 es
evidencia experimental y **su mecanismo causal no está demostrado**.

### 3.3 Errores direccionales, restringidos a `|efecto| > M`

| n | M3 incond. | M3 condic. | M8 incond. | M8 condic. |
|---|---|---|---|---|
| 3 | 1.376/150.000 = 0,92 % | 1.376/34.431 = 4,00 % | 149/60.000 = 0,25 % | 149/17.518 = 0,85 % |
| 4 | 797/150.000 = 0,53 % | 797/34.298 = 2,32 % | 78/60.000 = 0,13 % | 78/17.684 = 0,44 % |
| 5 | 273/150.000 = 0,18 % | 273/27.897 = 0,98 % | 19/60.000 = 0,03 % | 19/15.327 = 0,12 % |
| 8 | 208/150.000 = 0,14 % | 208/37.622 = 0,55 % | 12/60.000 = 0,02 % | 12/19.355 = 0,06 % |
| 10 | 180/150.000 = 0,12 % | 180/40.600 = 0,44 % | 11/60.000 = 0,02 % | 11/20.845 = 0,05 % |
| 20 | 77/150.000 = 0,05 % | 77/51.439 = 0,15 % | 2/60.000 = 0,003 % | 2/26.847 = 0,01 % |
| 30 | 51/150.000 = 0,03 % | 51/59.070 = 0,09 % | 1/60.000 = 0,002 % | 1/31.127 = 0,003 % |

Cuando el motor concluye con un efecto exterior, se equivoca de dirección **raramente**, y
mucho menos con el margen de percentiles que con el de medias.

### 3.4 Robustez (B9-A, B9-B, B9-C)

- **B9-A contaminación** (ε ∈ {0,05; 0,20}): la FC sube con ε y baja con n; a n=30 pasa de
  1,35 % a 5,62 %. **El aumento es grande y persiste a n alto**, pero estos datos **no
  autorizan** a afirmar que la contaminación nunca se diluya con n: solo describen dos niveles
  de ε en el fixture estudiado.
- **B9-B heterogeneidad** (pares CV 0,05→0,15 y 0,05→0,35). **Cobertura mínima por celda**
  80,2 % a n=3; **cobertura media por n**: 84,7083 % (n=3), 95,1167 % (n=10) y 95,4833 %
  (n=30). El mínimo por celda y el agregado por n **no son la misma cantidad** y no se
  sustituyen: el mínimo describe el peor caso estudiado, la media describe el conjunto.
  **n ∈ {3, 10, 30}: n=5 no está muestreado**, así que nada puede afirmarse sobre n=5 aquí.
  Las tasas de error direccional de este bloque (7,46–16,07 %) incluyen efectos reales con
  `|efecto| > margen` y **no son comparables** con las tasas incondicionales restringidas del
  factorial, que usan ese denominador declarado explícitamente.
- **B9-C inversión**, con 45.000 réplicas por margen (ausente = 0; suma control exacta):

  | Margen | Concluyen ambas | Signo invertido | Solo ida | Solo vuelta | Ninguna |
  |---|---|---|---|---|---|
  | `avg` | 16.610 (36,91 %) | **16.610 (100 %)** | 90 (0,20 %) | 120 (0,27 %) | 28.180 (62,62 %) |
  | `pct` | 11.247 (24,99 %) | **11.247 (100 %)** | 189 (0,42 %) | 189 (0,42 %) | 33.375 (74,17 %) |

  **Cero contradicciones direccionales**: toda conclusión bilateral invierte el signo. El
  residuo de inversión es 0,0 **a la precisión persistida**, lo que **no** demuestra
  invertibilidad exacta de todo el motor.

  La asimetría porcentual es aritmética y verificada: `−8 %` vuelve como `+8,6957 %` y
  `+8 %` vuelve como `−7,4074 %`. B9-C y el factorial muestran además que un mismo `|efecto|`
  se detecta con distinta frecuencia según el signo. **No se ha aislado la causa**: puede
  deberse a los márgenes, a la forma de `pct_change`, a la relación señal/ruido o a una
  combinación.

## 3.5 Bloque Global: seis estados del veredicto

45 celdas (3 tamaños × 3 CV × 5 escenarios), 1.000 réplicas por celda, campo de recuento
`evaluaciones_globales`. Los **seis estados** son `favorable`, `desfavorable`, `mixto`,
`parcial`, `no_concluyente` y `datos_insuficientes`; en todos los agregados se cumple que
suman 1.000 por celda.

**Por escenario** (9.000 evaluaciones por escenario):

| Esc. | favorable | desfavorable | mixto | parcial | no concluyente | datos insuf. |
|---|---|---|---|---|---|---|
| G1 | 39,23 | 0,46 | 0,00 | 0,00 | 60,31 | 0,00 |
| G2 | 0,33 | 42,63 | 0,00 | 0,00 | 57,03 | 0,00 |
| G3 | 24,36 | 6,68 | 13,20 | 0,00 | 55,77 | 0,00 |
| G4 | 1,56 | 1,63 | 0,00 | 0,00 | 96,81 | 0,00 |
| G5 | 38,88 | 0,43 | 0,00 | 0,00 | 60,69 | 0,00 |

**Por tamaño** (15.000 evaluaciones por tamaño, agregando los cinco escenarios):

| n | favorable | desfavorable | mixto | parcial | no concluyente |
|---|---|---|---|---|---|
| 3 | 16,51 | 9,48 | 0,67 | 0,00 | 73,35 |
| 10 | 20,67 | 9,47 | 1,89 | 0,00 | 67,97 |
| 30 | 25,43 | 12,15 | 5,37 | 0,00 | 57,05 |

- **Efecto nulo (G4):** 96,81 % no concluyente; los direccionales (1,56 % favorable y 1,63 %
  desfavorable, 3,19 % en total) pertenecen a **otro escenario y otro agregado** que el 26,4 %
  de V2 y **no se comparan entre sí**.
- **Escenario mixto (G3):** único que produce `mixto` (13,20 %), y el único con dirección
  repartida entre favorable y desfavorable a la vez.
- **`parcial` es 0 en todas las celdas**; `datos_insuficientes` también. Que no aparezcan no
  significa que sean inalcanzables: significa que **este diseño no los produjo**.
- **G1 frente a G5.** Difieren en el 0,1 % low (−25 frente a +12) y dan 39,23 % frente a 38,88 %
  favorable. **La proximidad es sugestiva, no una demostración empírica de invariancia
  exacta**: no hay aquí un contraste que aísle el 0,1 % low como única causa, y los dos
  escenarios pueden diferir también en otras condiciones de su definición.

**Ausencia declarada de resultados marginales.** El bloque **no persiste** resultados
marginales por métrica, ni intervalos bootstrap por métrica, ni `sin_peso_en_el_conjunto`.
No se reconstruyen aquí: los campos no existen en el TSV y **no se inventan**.

Advertencia sobre Wilson: los campos `wilson95_*` **ya se persisten en el TSV de Global**, y su
recomprobación se hizo sobre esos recuentos. En los demás bloques se calcularon **a posteriori**
porque el TSV no los trae. La distinción importa: en Global son dato, no inferencia posterior.

## 4. Integración de B.2

B.2 ya contenía experimentos de tamaño de muestra y mediciones de memoria; lo que faltaba era
su lectura conjunta con B.3.

- **B4 (duración, calentamiento, muestreo, elegibilidad; 24 celdas).** El calentamiento
  **consume** presupuesto de análisis: con 10 s de calentamiento y 60 s nominales, la duración
  **analizada estimada** es 50 s; con 30 s, son 30 s. El error del estimador baja al alargar la
  grabación (0,1 % low: 1,20 a 20 s → 0,75 a 60 s; 1 % low: 0,56 → 0,35). Un 2 % de muestras
  inválidas deja **940,8 s de duración estimada** sobre 960 nominales: es una
  `duracion_analizada_estimada_s_media`, **no** necesariamente tiempo medido sobre el eje
  temporal. Las celdas con huecos dejan 2.000/2.000 no elegibles: la elegibilidad es sensible a
  **huecos**, no solo al recuento.
- **B5 (ruido intragrabación, autocorrelación, bloques, sesión; 22 celdas).** Los errores se
  persisten a la vez en **FPS** (`*_error_absoluto_media`), en forma firmada y en **relativo**
  (`*_error_relativo_media`). No son la misma unidad y no se convierten entre sí sin la base.
  0,1 % low, error absoluto y relativo: iid n=1000 → 0,597 FPS / 1,16 %; n=9500 → 0,193 / 0,38 %;
  n=50000 → 0,085 / 0,16 %. AR(1) τ=10 degrada a 2,047 / n=1000 y 0,372 / n=50000. **La
  variabilidad entre sesiones es de otra magnitud en los escenarios evaluados:** σ=0,1 da
  4,12 FPS, es decir **8,02 %** relativo —del orden del margen de percentiles y **muy por
  encima** de los errores intragrabación de esos mismos escenarios—, y 20 s frente a 60 s no lo
  reduce (4,118 → 4,120 FPS). No se generaliza más allá de los escenarios y duraciones
  efectivamente evaluados, y **no se afirma que todo error intragrabación sea inferior al
  0,5 %**.
- **B6 (percentiles, picos, ráfagas; 10 celdas).** Los campos usados son
  `*_error_absoluto_media` (FPS), `*_error_firmado_media` (sesgo) y `*_error_relativo_media`
  (relativo); **son métricas distintas y no se mezclan**. iid n=4999 → 0,273 FPS de error
  absoluto; n=20000 → 0,132; AR(1) τ=2 → 0,527; τ=10 → 0,996. `picos-k1`, `picos-k25` y
  `rafagas` dan **2.000/2.000 elegibles**: los picos no bloquean la elegibilidad del 0,1 % low.
  `referencia_cuantil_disponible = 0` significa «no existe forma cerrada», no «no hay datos».
- **Frontera 9499/9500/9501.** Operativa, heredada de `low01Reliability`:
  `max(1, round(n·0,001)) ≥ 10` → n ≥ 9.500. Probada en `evaluacion/pruebas.rs` y
  `stats_b2.rs`. **Es una comprobación operativa, no una justificación estadística:** a n=9500
  el error del 0,1 % low es 0,193 FPS con iid pero 0,758 con τ=10.
- **V2 corregido** (2.000 evaluaciones, efecto poblacional nulo, σ de sesión 0,03,
  `ruido_combinado_pct = 3,0`). Conviene distinguir tres cantidades que no se sustituyen:
  **media firmada de la diferencia** (`diferencia_*_pct`): avg **+0,0272 %**, 1 % low
  **+0,0290 %**, 0,1 % low **+0,0270 %**; **desviación estándar** de esa diferencia
  (`diferencia_*_sd_pct`): **4,2098 %**, **4,2212 %**, **4,2231 %**; y recuento de categorías:
  1.472 `sin_cambio`, 280 `mejora`, 248 `empeora`, 0 `mixto`, es decir **528/2000 = 26,4 %
  direccionales bajo efecto nulo**. Los campos `cambio_*_pct` (3,91 / 4,12 / 3,71 %) **no son la
  media firmada del error**: son el cambio impuesto por el escenario, de otra naturaleza, y no
  deben presentarse como error medio. V2 mide variabilidad entre sesiones; **no** mide la
  suficiencia del umbral de 9500.
- **V5** (`efecto_impuesto_pct = 5,0`, `margen_efectivo_pct = 5,0`): 1.631 `mejora`,
  369 `sin_cambio`, **0** `empeora`. Los 369 pertenecen a la **evaluación individual**;
  `confianza_no_concluyente` es un campo de la **confianza individual** y **no** es una
  evaluación de grupos. **No se establece equivalencia entre ambos motores.**
- **V7** (`cambio_avg_fps_pct = 0,0057`, `cambio_fps_01_low_pct = −15,0`): 2.000/2.000
  `empeora`. Un deterioro de cola sin cambio poblacional del FPS medio se declara `empeora`
  en **ese escenario sintético**; no es una probabilidad universal.
- **V8.** `v8-elegibilidad-determinista` y `v8-elegibilidad-con-error`: 2 elegibles + 1 no
  elegible sobre 3 métricas. El campo agregado `elegibilidad_01_codigo` **no distingue
  motivos** y **no es reutilizable** fuera de B.2.e.4; los recuentos de elegibles/no elegibles
  y los controles corregidos sí lo son.
- **Ruido intragrabación, variabilidad entre grabaciones y CV poblacional son tres cosas
  distintas.** B5 mide las dos primeras por separado; el factorial de B.3 varía la tercera.

## 5. Matriz de hallazgos abiertos

Definiciones tomadas de la auditoría A de 5.4.3; no se renumeran ni se añaden.

| ID | Qué se ha demostrado | Qué NO se ha demostrado | Implicación | Estado |
|---|---|---|---|---|
| **H1** | Con n=3 la FC es 6,18 % (M3) y la cobertura 90,0 %; con n≥5 baja a 1,62 % | Que 3 deba subir a 5, que 5 sea óptimo, y cómo se comporta con juegos reales | 3 es un mínimo defendible, no un tamaño recomendable | Abierto |
| **H2** | Los picos no bloquean la elegibilidad del 0,1 % low; el 1 % low decide sin criterio propio | Estabilidad real del 1 % low en hardware | Falta criterio de elegibilidad para el 1 % low | Abierto |
| **H3** | Evidencia **de auditoría A**: el veredicto individual no comprueba el hardware | Nada por vía experimental; no fue objeto de B.1–B.4 | Riesgo de comparar equipos distintos | **Abierto en el momento de B.3–B.4**; resuelto después en C.1.C (`da5c598`). Véase §5.1 |
| **H4** | σ de sesión 0,1 produce 8,02 % de error, frente a <0,5 % intragrabación | Que el ruido real se parezca a uno u otro | La confusión entre los dos ruidos sigue sin resolverse | Abierto |
| **H5** | La frontera 9499/9500 es operativa y determinista | Que 9500 garantice precisión: con τ=10 el error sube a 0,758 FPS | Umbral operativo, no estadístico | Abierto |
| **H6** | — | Impacto medido de que `ApoyoDePercentil` no alimente la elegibilidad | Es deuda de código, no resultado estadístico | Abierto |
| **H8** | Fuera del ámbito experimental | — | — | Abierto, fuera de ámbito |
| **H10** | Fuera del ámbito experimental | — | — | Abierto, fuera de ámbito |
| **H11a/H11b** | Fuera del ámbito experimental | — | — | Abiertos, fuera de ámbito |
| **H12** | Fuera del ámbito experimental | — | — | Abierto, fuera de ámbito |
| **H13** | La asimetría de `pct_change` es aritmética y verificada; las tasas de detección difieren por signo; toda conclusión bilateral invierte correctamente | Que esa diferencia de tasas se deba solo a los márgenes, ni la invertibilidad exacta de todo el motor | Caracteriza una asimetría; **no obliga a sustituir la fórmula porcentual** | Abierto, caracterizado |

Un hallazgo fuera del ámbito experimental **no se cierra** por no haber sido estudiado: sigue
abierto.

## 6. Limitaciones

1. **Todo es sintético.** Las distribuciones del fixture no replican el comportamiento de un
   juego real.
2. **Pico de memoria de B.3 no medido.** B.2 sí tiene mediciones de memoria en ejecuciones
   anteriores; B.3 no las tiene.
4. **La causa de la asimetría de detección por signo no está aislada.**
5. **Los márgenes de medias y percentiles no son conmensurables** con solo mirar sus valores
   nominales.
6. **H3 era bloqueante** y no se podía resolver desde este bloque experimental. Se resolvió
   después, de forma independiente, en **C.1.C** (`da5c598`, CI verde); véase §5.1. **La
   limitación de este documento se conserva como registro de su momento**: nada de lo que aquí
   se afirma experimentó sobre esa corrección.
7. **La fase 5.4.3 cubierta aquí termina en B.4**: este documento cubre B.3 y la consolidación
   B.4. **C–F siguen pendientes.** **La definición desglosada de C–F no consta en el
   repositorio** y no se inventa aquí. Su **validación empírica fue aplazada por decisión
   expresa** del usuario y ChatGPT (§6.8): aplazarla no la ejecuta, no la valida y no la
   convierte en limitación aceptada por omisión.

### 6.8 Decisión posterior sobre C–F (añadida en C.1.D.5; no altera los resultados)

**Esto es una decisión de producto, no un resultado experimental.** Se registra aquí para que
quien lea este documento no confunda dos cosas distintas:

- **Lo que este documento demuestra:** comportamiento del motor estadístico sobre datos
  **sintéticos**, con las limitaciones de §6 y la matriz de hallazgos de §5.
- **Lo que este documento NO demuestra:** que la metodología funcione con **juegos reales**.
  No hay una sola grabación real en B.1–B.4.

**Decisión registrada.** El usuario y ChatGPT han decidido **aplazar** la validación empírica
específica designada como **C–F**. Consecuencias, tal como se acordaron:

- La fase 5 queda **funcional y técnicamente completada**; C–F **deja de bloquear** ese cierre.
- **El aplazamiento no acredita la validez empírica de la metodología con juegos reales.**
- **No se declara C–F ejecutado ni validado**: sigue siendo trabajo pendiente.
- Su **definición, criterios de aceptación y ejecución** se resolverán **antes de la
  distribución pública (fase 10)**, o antes si afecta a contratos funcionales o interpretativos
  necesarios para otras fases.
- **La experimentación sintética de B.1–B.4 conserva su valor y sus limitaciones** exactamente
  como están documentadas aquí. Un aplazamiento no la degrada ni la eleva.
- **Las validaciones funcionales con juegos reales no sustituyen** esta validación estadística:
  acreditan detección, topología, identidad, recogida y persistencia, no los objetivos
  estadísticos de §5 y §6.
- **No se ha modificado la metodología**: fórmulas, umbrales, `MIN_RUNS`, márgenes, semillas y
  criterios interpretativos quedan intactos.
- **Todas las deudas y limitaciones de §5, §6 y §7 permanecen registradas.**

**La propuesta escalonada de §8 sigue sin ejecutar** y sigue siendo la referencia natural para
cuando C–F se aborde.

### 5.1 Resolución posterior de H3 (añadida en C.1.D.5; no altera los resultados)

Esta sección **no modifica** ningún resultado experimental de arriba. Registra que H3 dejó de
estar abierto **después** de ejecutarse B.3–B.4, por una vía independiente de este experimento:

- El veredicto y la comparabilidad de hardware viven en Rust: `evaluacion::hardware_declarado`
  lee `snapshot.hardware_grabacion`, y `benchmarks::estado_de_hardware` normaliza de forma
  conservadora sobre `EstadoDeComparabilidad` (`Compatible` / `Incompatible` / `Desconocido`).
- Sin hardware acreditado no se publica conclusión interpretativa: en la evaluación individual
  falta `permiso_interpretativo`; en grupos, `stats::veredicto_publicable` degrada a
  `NoConcluyente`. Las magnitudes descriptivas se conservan.
- Las evaluaciones nuevas se escriben con `VersionDeInterpretacion::V2`; las persistidas con V1
  se conservan sin reinterpretar.
- No cambió ninguna fórmula, margen, umbral ni formato persistido.

**Lo que sigue sin cubrir este documento:** el gate de H3 decide **si** puede publicarse una
conclusión, no si la metodología estadística acierta. Eso es exactamente lo que C–F seguirían
teniendo que decidir.

## 7. Candidatos metodológicos (no aprobados)

Ninguno se ha implementado y **no se cambia todavía** `MIN_RUNS`, márgenes, elegibilidad ni
veredictos.

| Candidato | A favor | En contra |
|---|---|---|
| Mantener `MIN_RUNS = 3` | Sin fricción; ya en uso | FC 6,18 % y cobertura 90,0 % en el peor caso estudiado |
| Elevar a 5 | FC baja a 1,62 %; cobertura 96,8 % | Rechaza configuraciones de 3–4 grabaciones |
| Permitir 3 y recomendar 5 | Honesto y gradual | Exige comunicar la diferencia con claridad |
| Revisar el tratamiento de la frontera | La frontera es el punto más alto en ambos márgenes | Un margen mayor reduce una potencia ya baja |
| Decidir qué hacer con `mixto` | Solo aparece en G3 (13,20 %) | No hay medición de impacto en la interfaz |
| Mantener el 0,1 % low como descriptivo | Es lo que ya ocurre (G1≈G5) | Ninguno observado |

## 8. Propuesta escalonada de validación real

A ejecutar por el usuario en su **CachyOS anfitrión**, con MangoHud y Thoriapp. **PI no tiene
acceso a ese entorno** y no puede ejecutar ni verificar esta propuesta.

Condiciones comparables en ambos brazos: misma duración, mismo calentamiento, mismo intervalo
de muestreo y misma escena. Se usan los términos **referencia** y **candidata**, no
antes/después.

### Primera ronda (mínima, 6 grabaciones)

- **Un** juego y **una** escena reproducible.
- **Dos** configuraciones: referencia y candidata.
- **Tres** grabaciones por configuración; **seis** en total, alternando el orden.

Responde a: repetibilidad dentro de una misma configuración, orden de magnitud de la
variabilidad entre grabaciones, y utilidad práctica de un resultado con tres grabaciones por
lado.

### Segunda ronda (solo si la primera resulta útil)

- **Dos** grabaciones adicionales por configuración: **diez acumuladas**.
- Comparar el resultado con las **tres primeras** de cada grupo frente a las **cinco**
  completas.

Responde a: si añadir grabaciones cambia la conclusión, y si merece la pena pedirlas.

### Muestreo y umbral

Con **100 ms** de intervalo y **50 s** analizados se esperan **≈500 muestras**, no 9.500.
**No se exige alcanzar 9.500** en estas sesiones, y **no se cambia el intervalo de muestreo
para forzar el umbral**. Una comprobación de duración y apoyo de percentiles es un
**experimento aparte** del protocolo principal, no un requisito suyo.

### Límites de esta validación

Con seis a diez grabaciones no se estiman probabilidades universales de contaminación, no se
repite el factorial sintético y no se demuestra el umbral de 9.500. Su valor es señalar el
orden de magnitud de la variabilidad real y descubrir problemas de protocolo.
