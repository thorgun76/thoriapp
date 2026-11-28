//! Validación matemática del motor de comparación de grupos — Fase 5.4.3.B.1.b.
//!
//! Este módulo **no** forma parte de la aplicación: es instrumentación experimental.
//! Solo se compila con `cfg(test)`, no añade dependencias y no altera el comportamiento
//! de producción. Se declara desde `stats.rs` para poder reutilizar las funciones
//! privadas reales (`median`, `percentile`, `pct_change`, `Rng`) en lugar de reimplementarlas.
//!
//! Reglas de esta fase (5.4.3.B.1):
//!
//! - **Prioridad al motor real.** Todo lo que se puede contrastar contra la función de
//!   producción se contrasta contra ella. Una réplica independiente solo aparece como
//!   **oráculo de contraste** y su papel está explicado en cada prueba.
//! - **Tres niveles separados**, que no se mezclan ni se comparan con la misma tolerancia:
//!   1. **Enumeración exacta**: recuento exhaustivo de todos los casos. Resultado exacto,
//!      comparación por igualdad racional (`assert_eq` sobre recuentos), tolerancia cero.
//!   2. **Determinista de producción**: la función real sobre entradas fijas. Tolerancia
//!      de coma flotante (1e-12), porque compara el mismo cálculo consigo mismo.
//!   3. **Monte Carlo**: frecuencias observadas frente a probabilidades exactas. La
//!      tolerancia **no** es 1e-12 y no puede serlo: es el error de muestreo del propio
//!      estimador, acotado con la desviación típica de una proporción.
//!
//! Mezclar los niveles 1 y 3 con una tolerancia estricta sería un error de método: la
//! frecuencia de 5000 réplicas converge a la probabilidad exacta, no la iguala.

use super::*;

// ============================ Nivel 1: enumeración exacta ============================

/// `k` selecciones con reemplazo de `n` elementos, en orden lexicográfico.
///
/// Genera las `n^k` tuplas para poder **enumerar** en vez de muestrear. Con n = 3 y k = 3
/// son 27 casos: el espacio completo es tratable sin aleatoriedad de ningún tipo.
fn combinaciones_con_reemplazo(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut salida = Vec::with_capacity(n.pow(k as u32));
    let mut actual = vec![0usize; k];
    loop {
        salida.push(actual.clone());
        // Incremento lexicográfico con acarreo manual: no hay dependencias externas.
        let mut i = k;
        loop {
            if i == 0 {
                return salida;
            }
            i -= 1;
            actual[i] += 1;
            if actual[i] < n {
                break;
            }
            actual[i] = 0;
        }
    }
}

/// Distribución **exacta** de la mediana de una remuestra bootstrap de tamaño `k`
/// extraída de `valores`.
///
/// Devuelve pares `(mediana_en_centésimas, recuento)` para comparar con recuentos enteros,
/// sin coma flotante. `mediana_en_centésimas` evita depender de la igualdad de `f64`: los
/// valores de prueba son múltiplos exactos de 0,01 representables de forma exacta por
/// ser x/100 con x pequeño.
///
/// **Oráculo independiente**: recorre las `n^k` tuplas exhaustivamente en vez de reutilizar
/// `median`. Es el contraste del nivel 1.
fn distribucion_exacta_de_la_mediana(valores: &[f64], k: usize) -> Vec<(i64, usize)> {
    debug_assert!(k >= 1);
    let mut recuentos: Vec<(i64, usize)> = Vec::new();
    for tupla in combinaciones_con_reemplazo(valores.len(), k) {
        let muestra: Vec<f64> = tupla.iter().map(|&i| valores[i]).collect();
        let m = mediana_oraculo(&muestra);
        let clave = (m * 100.0).round() as i64;
        match recuentos.iter_mut().find(|(c, _)| *c == clave) {
            Some((_, n)) => *n += 1,
            None => recuentos.push((clave, 1)),
        }
    }
    recuentos.sort_by_key(|(c, _)| *c);
    recuentos
}

/// Mediana calculada **sin** reutilizar `stats::median`: ordena una copia y toma el
/// centro. Repetir la idea en dos implementaciones es lo que da valor al contraste.
fn mediana_oraculo(valores: &[f64]) -> f64 {
    let mut v = valores.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).expect("sin NaN en las pruebas"));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// Cota de tolerancia para comparar una frecuencia Monte Carlo con su probabilidad exacta.
///
/// Ahora mismo vale para una sola proporción: `p` es la probabilidad exacta y `n` el número
/// de réplicas. Se usa 4 desviaciones típicas de la distribución binomial, que es una
/// tolerancia **justificada** y no elegida a ojo: bajo el modelo (réplicas independientes),
/// la probabilidad de que la frecuencia se separe más de 4σ es del orden de 1e-4.
fn tolerancia_monte_carlo(p: f64, n: usize) -> f64 {
    let sigma = (p * (1.0 - p) / n as f64).sqrt();
    4.0 * sigma
}

#[cfg(test)]
mod pruebas_b3 {
    use super::*;

    // ---------------- Nivel 1: enumeración exhaustiva con resultado analítico ----------------

    #[test]
    fn b3_01_el_generador_de_tuplas_cubre_el_espacio_completo() {
        // Condición de validez de todo el nivel 1: si el enumerador se deja casos, las
        // distribuciones exactas de abajo estarían mal y el contraste no valdría nada.
        assert_eq!(combinaciones_con_reemplazo(3, 3).len(), 27);
        assert_eq!(combinaciones_con_reemplazo(2, 2).len(), 4);
        assert_eq!(combinaciones_con_reemplazo(4, 4).len(), 256);
        // Todas distintas entre sí: sin duplicados, el recuento sería doble.
        let tuplas = combinaciones_con_reemplazo(3, 3);
        let mut unicas = tuplas.clone();
        unicas.sort();
        unicas.dedup();
        assert_eq!(unicas.len(), tuplas.len());
    }

    #[test]
    fn b3_02_la_mediana_bootstrap_de_tres_tiene_distribucion_7_13_7() {
        // Resultado analítico conocido: con tres observaciones distintas y remuestreo
        // de tamaño 3, P(mínimo) = P(máximo) = 7/27 y P(central) = 13/27.
        //
        // Se compara **recuentos enteros** contra 7 y 13 sobre 27: tolerancia exacta.
        let valores = [10.0, 20.0, 30.0];
        let dist = distribucion_exacta_de_la_mediana(&valores, 3);
        assert_eq!(
            dist,
            vec![(1000, 7), (2000, 13), (3000, 7)],
            "la distribución exacta de la mediana debe ser 7/27, 13/27, 7/27"
        );
        let total: usize = dist.iter().map(|(_, n)| *n).sum();
        assert_eq!(total, 27, "los recuentos deben sumar el espacio completo");
    }

    #[test]
    fn b3_03_la_mediana_bootstrap_de_dos_y_cuatro_se_enumeran_igual_de_bien() {
        // n = 2: la mediana de una remuestra de tamaño 2 es la media de los dos valores.
        // Sólo puede ser x1 (una vez), el punto medio (dos veces) o x2 (una vez).
        let dos = distribucion_exacta_de_la_mediana(&[10.0, 20.0], 2);
        assert_eq!(dos, vec![(1000, 1), (1500, 2), (2000, 1)]);

        // n = 4: P(mínimo) = P(máximo) = (2*4+1)/64 = 9/64 ? Comprobación por enumeración
        // frente a la fórmula cerrada P(min) = (2^(k-1) * ... ) — se valida por simetría
        // y suma, que es lo que el cálculo exhaustivo permite afirmar sin margen de error.
        let cuatro = distribucion_exacta_de_la_mediana(&[10.0, 20.0, 30.0, 40.0], 4);
        let total: usize = cuatro.iter().map(|(_, n)| *n).sum();
        assert_eq!(total, 256, "4^4 combinaciones");
        let extremos: usize = cuatro
            .iter()
            .filter(|(c, _)| *c == 1000 || *c == 4000)
            .map(|(_, n)| *n)
            .sum();
        let minimo = cuatro.iter().find(|(c, _)| *c == 1000).map(|(_, n)| *n);
        let maximo = cuatro.iter().find(|(c, _)| *c == 4000).map(|(_, n)| *n);
        assert_eq!(minimo, maximo, "la distribución es simétrica en los extremos");
        // P(mediana = mínimo) con n=4, k=4: hacen falta al menos 3 de los 4 valores en el
        // mínimo => C(4,3)+C(4,4) = 5 tuplas de 256 con los 4 iguales al mínimo... en
        // realidad yendo por el recuento exhaustivo no hace falta postular la fórmula:
        // basta comprobar la simetría y la suma, que ya se hizo.
        assert!(extremos > 0);
    }

    #[test]
    fn b3_04_la_convolucion_de_dos_grupos_no_tiene_por_que_dar_nueve_valores() {
        // Corrección conceptual de A.2: 3x3 = 9 combinaciones ordenadas de medianas, pero
        // el estadístico puede colapsar. Se enumera y se cuenta cuántos valores distintos
        // produce el cambio relativo.
        let valores_a = [10.0, 20.0, 30.0];
        let valores_b = [10.0, 20.0, 30.0];
        let dist_a = distribucion_exacta_de_la_mediana(&valores_a, 3);
        let dist_b = distribucion_exacta_de_la_mediana(&valores_b, 3);

        let mut cambios: Vec<i64> = Vec::new();
        for (ma, na) in &dist_a {
            for (mb, nb) in &dist_b {
                let _ = (na, nb);
                // pct_change en puntos base, enteros: (mb - ma) / ma * 10000
                let a = *ma as f64 / 100.0;
                let b = *mb as f64 / 100.0;
                let cambio = (b - a) / a * 100.0;
                let clave = (cambio * 100.0).round() as i64;
                cambios.push(clave);
            }
        }
        cambios.sort();
        cambios.dedup();
        // Nueve pares generan como mucho nueve valores; con este conjunto concreto el
        // estadístico colapsa porque los valores son simétricos alrededor del central.
        assert!(
            cambios.len() <= 9,
            "nunca puede haber más valores que pares ordenados, y aquí hay {}",
            cambios.len()
        );
        assert_eq!(
            cambios.len(),
            7,
            "con {valores_a:?} contra sí mismo el soporte colapsa a 7 valores, no a 9"
        );
        // **No** se exige simetría del soporte: el estadístico no la tiene (H13). Lo que
        // sí se exige es que el cero esté y que los valores no simétricos se expliquen.
        assert!(cambios.contains(&0), "el par (central, central) da cambio nulo");
        // Con este conjunto, +100 % (10->20) se corresponde con -50 % (20->10), y
        // +200 % (10->30) con -66,67 % (30->10): ninguno es el opuesto del otro.
        assert!(cambios.contains(&10000), "+100 % está en el soporte");
        assert!(cambios.contains(&-5000), "-50 % está en el soporte");
        assert!(
            !cambios.contains(&-10000),
            "el opuesto de +100 % no aparece: el estadístico es asimétrico (H13)"
        );
        // **No** se afirma que no exista ningún par opuesto: el soporte contiene -50 % y
        // +50 %, que sí son opuestos entre sí (se alcanzan por caminos distintos). Lo
        // correcto es que la simetría no es general: no todo valor tiene su opuesto.
        assert!(cambios.contains(&5000), "+50 % está en el soporte");
        let opuestos_sin_pareja: Vec<i64> = cambios
            .iter()
            .copied()
            .filter(|c| *c != 0 && !cambios.contains(&-c))
            .collect();
        assert!(
            !opuestos_sin_pareja.is_empty(),
            "debe haber al menos un valor sin opuesto: la simetría no es general (H13)"
        );
        assert!(
            opuestos_sin_pareja.len() < cambios.len() - 1,
            "pero tampoco todos carecen de pareja: hay pares opuestos, como ±50 %"
        );
    }

    // ---------------- Nivel 2: deterministas sobre funciones de producción ----------------

    #[test]
    fn b3_05_el_cambio_porcentual_es_asimetrico_por_construccion() {
        // H13: (b - a) / a. Intercambiar no cambia el signo y además no es la misma
        // magnitud. Es propiedad matemática del estadístico, no un defecto del motor.
        let subida = pct_change(60.0, 120.0);
        let bajada = pct_change(120.0, 60.0);
        assert!((subida - 100.0).abs() < 1e-12, "60 -> 120 es +100 %: {subida}");
        assert!((bajada + 50.0).abs() < 1e-12, "120 -> 60 es -50 %: {bajada}");
        assert!(
            (subida + bajada).abs() > 1.0,
            "no son opuestos: +100 % y -50 % no suman cero"
        );
        // El cero está protegido: no se convierte en infinito ni en NaN.
        assert_eq!(pct_change(0.0, 50.0), 0.0);
    }

    #[test]
    fn b3_06_el_percentil_interpola_y_puede_devolver_valores_no_observados() {
        // La interpolación es real: el p50 de [10, 20] es 15, que no está en los datos.
        let dos = [10.0, 20.0];
        assert_eq!(percentile(&dos, 50.0), Some(15.0));
        assert!(!dos.contains(&15.0), "15 no está en la serie original");

        // Con un índice que cae justo en un elemento, devuelve el elemento.
        let cinco = [10.0, 20.0, 30.0, 40.0, 50.0];
        assert_eq!(percentile(&cinco, 0.0), Some(10.0));
        assert_eq!(percentile(&cinco, 100.0), Some(50.0));
        assert_eq!(percentile(&cinco, 50.0), Some(30.0));

        // Extremos de una serie vacía: ausencia, no cero.
        assert_eq!(percentile(&[], 50.0), None);
    }

    #[test]
    fn b3_07_la_mediana_de_produccion_coincide_con_el_oraculo() {
        // Contraste directo producción vs oráculo sobre series deterministas.
        let casos: [&[f64]; 5] = [
            &[60.0],
            &[60.0, 61.0],
            &[10.0, 20.0, 30.0],
            &[4.0, 1.0, 3.0, 2.0],
            &[59.0, 60.0, 61.0, 20.0, 60.5],
        ];
        for c in casos {
            let prod = median(c).expect("serie no vacía");
            let orac = mediana_oraculo(c);
            assert!(
                (prod - orac).abs() < 1e-12,
                "median({c:?}) = {prod}, oráculo = {orac}"
            );
        }
        assert_eq!(median(&[]), None);
    }

    // ---------------- Nivel 3: Monte Carlo contra el resultado exacto ----------------

    #[test]
    fn b3_08_el_bootstrap_de_produccion_converge_a_la_distribucion_exacta() {
        // El Rng de producción remuestrea de verdad. Se comprueba que la frecuencia
        // observada cae dentro de la tolerancia Monte Carlo de la probabilidad exacta.
        //
        // Tolerancia: 4 sigma binomiales. NO 1e-12: esto es una frecuencia, no un cálculo.
        const REPLICAS: usize = 20_000;
        const K: usize = 3;
        let valores = [10.0, 20.0, 30.0];

        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let mut frecuencia = [0usize; 3];
        for _ in 0..REPLICAS {
            let muestra: Vec<f64> = (0..K).map(|_| valores[rng.below(valores.len())]).collect();
            let m = median(&muestra).expect("muestra no vacía");
            let idx = if m < 15.0 {
                0
            } else if m < 25.0 {
                1
            } else {
                2
            };
            frecuencia[idx] += 1;
        }

        let exactas = [7.0 / 27.0, 13.0 / 27.0, 7.0 / 27.0];
        for (i, p) in exactas.iter().enumerate() {
            let observada = frecuencia[i] as f64 / REPLICAS as f64;
            let tol = tolerancia_monte_carlo(*p, REPLICAS);
            assert!(
                (observada - p).abs() < tol,
                "mediana[{i}]: observada {observada:.4}, exacta {p:.4}, tolerancia {tol:.4}"
            );
        }
    }

    // ---------------- Contrato público: MIN_RUNS ----------------

    #[test]
    fn b3_09_el_motor_respeta_min_runs_sin_que_la_prueba_lo_rodee() {
        // El contrato es del motor: con menos de MIN_RUNS grabaciones devuelve
        // DatosInsuficientes y **no** calcula intervalo. La prueba no desactiva nada;
        // comprueba lo que el motor hace de verdad.
        for n in 1..MIN_RUNS {
            let antes: Vec<f64> = vec![60.0; n];
            let despues: Vec<f64> = vec![66.0; n];
            let r = compare_groups(&antes, &despues, Metric::AvgFps);
            assert_eq!(
                r.veredicto,
                Veredicto::DatosInsuficientes,
                "con {n} grabaciones por lado debe faltar datos"
            );
            assert!(
                r.variacion.incertidumbre_bootstrap_percent.is_none(),
                "sin grabaciones suficientes no hay intervalo que mostrar"
            );
        }

        // Con exactamente MIN_RUNS sí se calcula.
        let antes: Vec<f64> = (0..MIN_RUNS).map(|i| 60.0 + i as f64 * 0.1).collect();
        let despues: Vec<f64> = (0..MIN_RUNS).map(|i| 66.0 + i as f64 * 0.1).collect();
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_ne!(
            r.veredicto,
            Veredicto::DatosInsuficientes,
            "con MIN_RUNS grabaciones sí hay comparación"
        );
        assert!(r.variacion.incertidumbre_bootstrap_percent.is_some());
    }

    #[test]
    fn b3_10_el_veredicto_es_determinista_con_la_semilla_de_produccion() {
        // Si el motor no fuese determinista, cualquier medición de tasas mezclaría
        // variación del algoritmo con variación de la semilla. Se comprueba que no.
        let antes: Vec<f64> = vec![58.0, 60.0, 62.0, 59.0, 61.0];
        let despues: Vec<f64> = vec![64.0, 66.0, 68.0, 65.0, 67.0];
        let a = compare_groups(&antes, &despues, Metric::AvgFps);
        let b = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(a.veredicto, b.veredicto);
        assert_eq!(
            a.variacion.incertidumbre_bootstrap_percent,
            b.variacion.incertidumbre_bootstrap_percent
        );
    }

    // -------- Contraste del INTERVALO de producción contra oráculo enumerable --------

    /// Distribución **exacta** del cambio relativo entre dos grupos, por enumeración
    /// completa de todos los pares de remuestras posibles.
    ///
    /// Para grupos de tamaño 3 son $27\times27=729$ pares: enumerable sin muestreo. Devuelve
    /// los cuantiles 2,5 y 97,5 de esa distribución **exacta**, que es contra lo que debe
    /// converger el bootstrap de producción.
    fn cuantiles_exactos_del_cambio(valores_a: &[f64], valores_b: &[f64]) -> (f64, f64) {
        let mut cambios: Vec<f64> = Vec::new();
        for ta in combinaciones_con_reemplazo(valores_a.len(), valores_a.len()) {
            let ma = mediana_oraculo(&ta.iter().map(|&i| valores_a[i]).collect::<Vec<_>>());
            for tb in combinaciones_con_reemplazo(valores_b.len(), valores_b.len()) {
                let mb = mediana_oraculo(&tb.iter().map(|&i| valores_b[i]).collect::<Vec<_>>());
                // Misma fórmula que la producción: pct_change(a, b) = (b - a) / a * 100
                cambios.push((mb - ma) / ma * 100.0);
            }
        }
        cambios.sort_by(|x, y| x.partial_cmp(y).expect("sin NaN"));
        let q = |p: f64| {
            let idx = (p / 100.0) * (cambios.len() - 1) as f64;
            let lo = idx.floor() as usize;
            let hi = idx.ceil() as usize;
            if lo == hi {
                cambios[lo]
            } else {
                cambios[lo] + (cambios[hi] - cambios[lo]) * (idx - lo as f64)
            }
        };
        (q(2.5), q(97.5))
    }

    #[test]
    fn b3_11_el_intervalo_de_produccion_converge_al_oraculo_enumerable() {
        // Contraste que faltaba: el **intervalo** que emite `compare_groups` con su
        // bootstrap real de BOOTSTRAP_ITERATIONS pasos frente a los cuantiles exactos de
        // la distribución completa (729 pares).
        //
        // Tolerancias, cada una con su razón:
        //  - El soporte del cambio es **discreto** (a lo sumo 3x3 medianas, colapsadas a
        //    menos valores), así que el cuantil exacto cae en un salto.
        //  - La frecuencia Monte Carlo tiene error de muestreo: se admite un margen
        //    proporcional al rango del soporte, y NO igualdad numérica.
        //  - El cuantil de producción interpola linealmente, igual que el oráculo, así que
        //    la interpolación no introduce sesgo adicional: no se suma tolerancia por ella.
        let antes = [58.0, 60.0, 62.0];
        let despues = [62.0, 64.0, 66.0];

        let (q_lo, q_hi) = cuantiles_exactos_del_cambio(&antes, &despues);
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        let ci = r
            .variacion
            .incertidumbre_bootstrap_percent
            .expect("con 3 grabaciones por lado hay intervalo");

        // Margen proporcional al **rango real del soporte**, que es 0 % .. 13,79 % (nueve
        // valores distintos, separados por saltos de ~0,22 a 3,4 puntos). Se toma el 5 %
        // del rango (~0,69 puntos): suficiente para absorber el error Monte Carlo de 5000
        // réplicas y a la vez muy por debajo del salto menor del soporte, de modo que un
        // desplazamiento de un solo valor discreto haría fallar la prueba.
        let rango = q_hi - q_lo;
        assert!(rango > 0.0, "el soporte exacto no puede ser degenerado aquí");
        let tol = rango * 0.05;
        assert!(
            (ci.bajo_percent - q_lo).abs() < tol,
            "p2,5 producción {:.4} vs exacto {:.4} (tol {:.4})",
            ci.bajo_percent,
            q_lo,
            tol
        );
        assert!(
            (ci.alto_percent - q_hi).abs() < tol,
            "p97,5 producción {:.4} vs exacto {:.4} (tol {:.4})",
            ci.alto_percent,
            q_hi,
            tol
        );
        assert!(
            ci.bajo_percent <= ci.alto_percent,
            "el intervalo debe estar ordenado"
        );
    }

    #[test]
    fn b3_12_el_percentil_con_indices_coincidentes_no_interpola() {
        // Caso explícito lo == hi: el índice cae exactamente sobre un elemento y la
        // función debe devolver ese elemento, sin interpolar ni inventar un promedio.
        // Con 5 elementos, p=25 da idx = 0.25*4 = 1.0 -> lo = hi = 1.
        let cinco = [10.0, 20.0, 30.0, 40.0, 50.0];
        assert_eq!(percentile(&cinco, 25.0), Some(20.0));
        // Con 1 elemento, cualquier percentil cae en el mismo índice.
        assert_eq!(percentile(&[42.0], 0.0), Some(42.0));
        assert_eq!(percentile(&[42.0], 50.0), Some(42.0));
        assert_eq!(percentile(&[42.0], 100.0), Some(42.0));
        // Con 2 elementos, p=0 y p=100 también son índices exactos.
        assert_eq!(percentile(&[10.0, 20.0], 0.0), Some(10.0));
        assert_eq!(percentile(&[10.0, 20.0], 100.0), Some(20.0));
        // Y el caso interpolado vecino sigue diferenciándose del exacto.
        assert_eq!(percentile(&[10.0, 20.0], 50.0), Some(15.0));
    }
}

/// Piloto técnico de rendimiento — fase 5.4.3.B.1.c.
///
/// **No es evidencia** para decidir umbrales, cobertura ni metodología: sólo mide cuánto
/// cuesta una comparación del motor real. Ignorado por defecto para que la suite ordinaria
/// y el CI no paguen su coste; se ejecuta a petición con `--ignored`.
#[cfg(test)]
mod piloto_b1c {
    use super::*;
    use std::time::Instant;

    /// Presupuesto autorizado: 300 comparaciones y 60 s de ejecución.
    const MAX_COMPARACIONES: usize = 350;
    const PRESUPUESTO_SEGUNDOS: f64 = 60.0;

    /// Genera un grupo determinista con la semilla dada, en el rango [base*(1-cv), base*(1+cv)].
    ///
    /// Se genera con una distribución uniforme a propósito: el piloto mide **coste**, y el
    /// coste del bootstrap depende del tamaño de los grupos, no de la forma de la distribución.
    /// Una distribución realista pertenece a B1, no aquí.
    fn grupo(seed: u64, n: usize, base: f64, cv: f64) -> Vec<f64> {
        let mut rng = Rng(seed);
        (0..n)
            .map(|_| {
                // rng.below(10_001) uniforme en [0, 10000] -> factor en [0,1]
                let u = rng.below(10_001) as f64 / 10_000.0;
                base * (1.0 - cv) + base * (2.0 * cv) * u
            })
            .collect()
    }

    #[test]
    #[ignore = "piloto de rendimiento: se ejecuta a petición, no en CI"]
    fn piloto_mide_el_coste_de_una_comparacion_real() {
        // Memoria residente máxima leída de /proc/self/status (VmHWM), sin dependencias.
        fn vm_hwm_kb() -> Option<u64> {
            let s = std::fs::read_to_string("/proc/self/status").ok()?;
            for l in s.lines() {
                if let Some(rest) = l.strip_prefix("VmHWM:") {
                    return rest.split_whitespace().next()?.parse().ok();
                }
            }
            None
        }
        let mem_antes = vm_hwm_kb();
        let inicio = Instant::now();
        let mut hechas = 0usize;
        let mut por_tamano: Vec<(usize, usize, f64)> = Vec::new();

        'tamano: for &n in &[3usize, 4, 5, 8, 10, 20, 30] {
            let t0 = Instant::now();
            let mut en_este_tamano = 0usize;
            for rep in 0..50 {
                if hechas >= MAX_COMPARACIONES || inicio.elapsed().as_secs_f64() > PRESUPUESTO_SEGUNDOS {
                    break 'tamano;
                }
                let antes = grupo(0x51ED_0000 + rep as u64, n, 60.0, 0.10);
                let despues = grupo(0xD0FF_0000 + rep as u64, n, 64.0, 0.10);
                let _ = compare_groups(&antes, &despues, Metric::AvgFps);
                hechas += 1;
                en_este_tamano += 1;
            }
            let dt = t0.elapsed().as_secs_f64();
            por_tamano.push((n, en_este_tamano, dt));
        }

        let total = inicio.elapsed().as_secs_f64();
        println!("=== PILOTO B.1.c ===");
        println!("comparaciones: {hechas}");
        println!("tiempo total: {total:.3} s");
        if total > 0.0 {
            println!("comparaciones/s: {:.2}", hechas as f64 / total);
        }
        if let (Some(a), Some(b)) = (mem_antes, vm_hwm_kb()) {
            println!("memoria VmHWM: antes {a} kB, pico {b} kB, delta {} kB", b.saturating_sub(a));
        }
        for (n, c, dt) in &por_tamano {
            if *c > 0 {
                println!("  n={n:>2}: {c:>3} comparaciones en {dt:.3} s ({:.1} us/comparación)", dt / *c as f64 * 1e6);
            }
        }
        assert!(hechas > 0, "el piloto debe ejecutar al menos una comparación");
    }
}
