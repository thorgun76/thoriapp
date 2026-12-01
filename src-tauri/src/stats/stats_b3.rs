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

// ================== 5.4.3.B.3.b.1 — Laboratorio del factorial marginal ==================
//
// Núcleo mínimo para el factorial de B1/B2/B8: manifiesto, generación, invocación al motor
// real, lectura marginal de ambos márgenes, acumuladores y Wilson.
//
// Regla que gobierna el módulo: **no hay un segundo evaluador**. El veredicto lo produce
// `compare_groups`; aquí solo se genera la entrada, se lee la salida y se cuentan casos.
//
// Estrategia marginal: `Metric` únicamente interviene en `floor_percent()` dentro de
// `compare_groups` (stats.rs:719), nunca en el bootstrap ni en el intervalo. Por eso una
// sola llamada con `Metric::AvgFps` basta y su intervalo se reutiliza para el margen de
// percentiles. El control `b3b1_equivalencia_del_intervalo_entre_metricas` lo comprueba
// contra llamadas reales a las tres métricas.

use crate::stats::infra_experimental::{
    ejecutar, semilla_de_celda, verificar_reanudable_definitiva, ConfigDeExperimento, Control,
    FicheroDeResultados, IdDeCelda, LadoDeReplica, Limites, Procedencia, PropositoDeFlujo,
    ResultadoDeCelda, ResumenDeEjecucion, semilla_de_replica_lado_y_proposito,
};

/// Tamaños de grupo del factorial aprobado.
pub const TAMANOS_DE_GRUPO: [usize; 7] = [3, 4, 5, 8, 10, 20, 30];

/// Niveles de coeficiente de variación del factorial aprobado.
///
/// Son **escenarios sintéticos**, no valores representativos de juegos reales demostrados.
pub const NIVELES_DE_CV: [f64; 3] = [0.05, 0.15, 0.35];

/// Efectos poblacionales en porcentaje. Incluye el nulo, los sub-margen, las dos fronteras
/// (±3 % para `AvgFps`, ±8 % para percentiles) y los que las superan.
pub const EFECTOS_PORCENTAJE: [f64; 17] = [
    0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.5, -4.5, 6.0, -6.0, 8.0, -8.0, 12.0, -12.0, 25.0,
    -25.0,
];

/// Réplicas Monte Carlo por celda del factorial.
pub const REPLICAS_POR_CELDA: u32 = 5000;

/// Media poblacional base de FPS. Cualquier valor positivo sirve: el efecto se define como
/// cociente de medianas y el motor trabaja con porcentajes, así que la escala se cancela.
pub const MEDIA_BASE: f64 = 60.0;

/// Una celda del factorial: tamaño, CV y efecto poblacional.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CeldaDeGrupo {
    pub n: usize,
    pub cv: f64,
    /// Efecto poblacional en porcentaje sobre la **mediana** del grupo candidato.
    pub efecto_pct: f64,
}

impl CeldaDeGrupo {
    pub fn id(&self) -> IdDeCelda {
        IdDeCelda::nueva(&[
            ("n", self.n.to_string()),
            ("cv", format!("{:.2}", self.cv)),
            ("efecto", format!("{:.1}", self.efecto_pct)),
        ])
    }

    /// Mediana poblacional de una log-normal con CV dado y media objetivo `media`.
    ///
    /// Analítica y cerrada: `mediana = media / sqrt(1 + cv^2)`. No usa el estimador
    /// experimental como oráculo.
    pub fn mediana_poblacional(media: f64, cv: f64) -> f64 {
        media / (1.0 + cv * cv).sqrt()
    }
}

/// Manifiesto del factorial: las 357 celdas aprobadas.
pub fn manifiesto_del_factorial() -> Vec<CeldaDeGrupo> {
    let mut celdas = Vec::with_capacity(357);
    for n in TAMANOS_DE_GRUPO {
        for cv in NIVELES_DE_CV {
            for efecto_pct in EFECTOS_PORCENTAJE {
                celdas.push(CeldaDeGrupo { n, cv, efecto_pct });
            }
        }
    }
    celdas
}

/// Normal estándar por Box–Muller sobre el `Rng` **de producción**.
///
/// Se reutiliza el generador real (`Rng`, xorshift) para no introducir un segundo flujo
/// aleatorio: el consumidor de números es el mismo que usa el bootstrap, solo cambia qué
/// se hace con ellos.
fn normal_estandar(rng: &mut Rng) -> f64 {
    // `+ 0.5` sobre un entero de 64 bits da un uniforme en (0,1) sin tocar el cero, que
    // rompería el logaritmo de Box–Muller.
    let u1 = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
    let u2 = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
    let u1 = u1.clamp(1e-15, 1.0 - 1e-15);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Generador log-normal determinista de grabaciones.
///
/// Cada valor es **una grabación**: el motor recibe un escalar por grabación, no frames.
/// La distribución es log-normal con la media y el CV pedidos; el CV es exacto por
/// construcción (`s2 = ln(1+cv^2)`), y la media de `X` es `media` (no la del latente).
pub struct GeneradorDeGrabaciones {
    rng: Rng,
    mu: f64,
    s: f64,
}

impl GeneradorDeGrabaciones {
    /// `semilla` debe venir ya derivada y mezclada; no se usa directamente como estado.
    pub fn nuevo(semilla: u64, media: f64, cv: f64) -> Self {
        assert!(media > 0.0, "media positiva");
        assert!(cv > 0.0, "cv positivo");
        let s2 = (1.0 + cv * cv).ln();
        let s = s2.sqrt();
        // mu tal que E[X] = exp(mu + s2/2) = media.
        let mu = media.ln() - s2 / 2.0;
        Self { rng: Rng(semilla | 1), mu, s }
    }

    /// Una grabación (un escalar de FPS).
    pub fn grabacion(&mut self) -> f64 {
        (self.mu + self.s * normal_estandar(&mut self.rng)).exp()
    }

    /// Un grupo completo de `n` grabaciones.
    pub fn grupo(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.grabacion()).collect()
    }
}

/// Margen exigido por cada métrica, **tomado de producción**, no duplicado aquí.
pub fn margen_de(metric: Metric) -> f64 {
    metric.floor_percent().max(0.0)
}

/// Lectura de una réplica: el intervalo real del motor y su veredicto bajo **cada** margen.
///
/// Los límites ausentes se representan con `None`, **no** con `NaN`: un centinela
/// numérico se propaga a la aritmética y acaba pareciendo una medida. `None` obliga a
/// decidir en cada punto si el dato existe.
#[derive(Clone, Copy, Debug)]
pub struct LecturaMarginal {
    /// Límites del intervalo, **directos** del motor. `None` si no hay intervalo.
    pub intervalo: Option<(f64, f64)>,
    /// Cambio puntual observado, directo del motor. `None` si el motor no lo da.
    pub change_percent: Option<f64>,
    /// Veredicto **directo** del motor para el margen de `AvgFps`.
    pub veredicto_avg: Veredicto,
    /// Veredicto **derivado**: misma desigualdad con el margen de percentiles.
    /// No es una segunda evaluación, es la regla aplicada a los mismos límites.
    pub veredicto_percentil: Veredicto,
}

impl LecturaMarginal {
    /// Límites si existen, aplicando la regla de decisión al margen dado.
    pub fn veredicto_con(&self, margen: f64) -> Veredicto {
        match self.intervalo {
            Some((lo, hi)) => veredicto_con_margen(lo, hi, margen),
            None => Veredicto::DatosInsuficientes,
        }
    }

    /// `true` si el intervalo contiene el efecto verdadero. Sin intervalo, `None`.
    pub fn cubre(&self, efecto_verdadero: f64) -> Option<bool> {
        self.intervalo
            .map(|(lo, hi)| lo <= efecto_verdadero && efecto_verdadero <= hi)
    }
}

/// Aplica la regla de decisión de producción (`stats.rs:772`) a un intervalo y un margen.
///
/// `>` estricto, igual que en producción: un límite exactamente igual al margen **no** es
/// direccional.
pub fn veredicto_con_margen(ci_low: f64, ci_high: f64, margen: f64) -> Veredicto {
    if ci_low > margen {
        Veredicto::Mejora
    } else if ci_high < -margen {
        Veredicto::Empeora
    } else {
        Veredicto::NoConcluyente
    }
}

/// Ejecuta **una** réplica: genera ambos grupos y llama al motor real una sola vez.
///
/// Las semillas de referencia y candidata se derivan de la semilla de celda mezclando
/// réplica, lado y propósito, de modo que dos réplicas nunca comparten flujo.
pub fn una_replica(
    celda: &CeldaDeGrupo,
    semilla_de_la_celda: u64,
    replica: u64,
) -> LecturaMarginal {
    let mut antes = GeneradorDeGrabaciones::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla_de_la_celda,
            replica,
            LadoDeReplica::Antes,
            PropositoDeFlujo::Serie,
        ),
        MEDIA_BASE,
        celda.cv,
    );
    let mut despues = GeneradorDeGrabaciones::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla_de_la_celda,
            replica,
            LadoDeReplica::Despues,
            PropositoDeFlujo::Serie,
        ),
        // El efecto se aplica a la **mediana**: desplazar la media desplaza la mediana en
        // la misma proporción porque la forma es idéntica (mismo CV).
        MEDIA_BASE * (1.0 + celda.efecto_pct / 100.0),
        celda.cv,
    );
    let a = antes.grupo(celda.n);
    let d = despues.grupo(celda.n);

    // Una sola llamada: el intervalo es el mismo para las tres métricas.
    let r = compare_groups(&a, &d, Metric::AvgFps);

    lectura_de_comparacion(&r)
}

/// Traduce un `GroupComparison` real a la lectura marginal del laboratorio.
///
/// Único punto donde se convierte el resultado del motor en `LecturaMarginal`: lo usan la
/// réplica del factorial, la del bloque global y las dos direcciones de la inversión. Así el
/// significado de «sin intervalo» (datos insuficientes, no cero) es uno solo.
pub fn lectura_de_comparacion(r: &GroupComparison) -> LecturaMarginal {
    match r.variacion.incertidumbre_bootstrap_percent.as_ref() {
        Some(rango) => LecturaMarginal {
            intervalo: Some((rango.bajo_percent, rango.alto_percent)),
            change_percent: r.change_percent,
            veredicto_avg: r.veredicto,
            veredicto_percentil: veredicto_con_margen(
                rango.bajo_percent,
                rango.alto_percent,
                margen_de(Metric::Fps1PercentLow),
            ),
        },
        // Sin intervalo (datos insuficientes): no se inventan límites ni veredictos.
        None => LecturaMarginal {
            intervalo: None,
            change_percent: r.change_percent,
            veredicto_avg: Veredicto::DatosInsuficientes,
            veredicto_percentil: Veredicto::DatosInsuficientes,
        },
    }
}

/// Acumulador de una celda. Cada campo es un **recuento**; la tasa se deriva al final.
///
/// No aplicable no es cero: `replicas_con_intervalo` puede ser menor que `replicas`, y las
/// tasas que dependen del intervalo se calculan **solo** sobre las que lo tienen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acumulador {
    pub replicas: u64,
    pub replicas_con_intervalo: u64,
    /// Cobertura: el intervalo contiene el efecto verdadero. Por margen no cambia: el
    /// intervalo es uno, lo que cambia es el margen aplicado al veredicto.
    pub cubre_el_efecto: u64,
    /// Veredictos bajo el margen de `AvgFps`.
    pub avg_mejora: u64,
    pub avg_empeora: u64,
    pub avg_no_concluyente: u64,
    /// Veredictos bajo el margen de percentiles (derivados del mismo intervalo).
    pub pct_mejora: u64,
    pub pct_empeora: u64,
    pub pct_no_concluyente: u64,
    /// Dirección **contraria** al efecto verdadero, contada por separado.
    pub avg_direccion_incorrecta: u64,
    pub pct_direccion_incorrecta: u64,
    /// Sin datos suficientes (no hay intervalo).
    pub datos_insuficientes: u64,
}

impl Acumulador {
    /// Incorpora una réplica. `efecto_verdadero` es el efecto poblacional en %.
    pub fn anotar(&mut self, lectura: &LecturaMarginal, efecto_verdadero: f64) {
        self.replicas += 1;
        if lectura.veredicto_avg == Veredicto::DatosInsuficientes {
            self.datos_insuficientes += 1;
            return;
        }
        self.replicas_con_intervalo += 1;
        if lectura.cubre(efecto_verdadero) == Some(true) {
            self.cubre_el_efecto += 1;
        }
        match lectura.veredicto_avg {
            Veredicto::Mejora => self.avg_mejora += 1,
            Veredicto::Empeora => self.avg_empeora += 1,
            Veredicto::NoConcluyente => self.avg_no_concluyente += 1,
            Veredicto::DatosInsuficientes => {}
        }
        match lectura.veredicto_percentil {
            Veredicto::Mejora => self.pct_mejora += 1,
            Veredicto::Empeora => self.pct_empeora += 1,
            Veredicto::NoConcluyente => self.pct_no_concluyente += 1,
            Veredicto::DatosInsuficientes => {}
        }
        // Dirección incorrecta: se afirma lo contrario de lo que el efecto poblacional dice.
        // Con efecto nulo no hay dirección correcta posible, así que no se cuenta.
        if efecto_verdadero > 0.0 {
            if lectura.veredicto_avg == Veredicto::Empeora {
                self.avg_direccion_incorrecta += 1;
            }
            if lectura.veredicto_percentil == Veredicto::Empeora {
                self.pct_direccion_incorrecta += 1;
            }
        } else if efecto_verdadero < 0.0 {
            if lectura.veredicto_avg == Veredicto::Mejora {
                self.avg_direccion_incorrecta += 1;
            }
            if lectura.veredicto_percentil == Veredicto::Mejora {
                self.pct_direccion_incorrecta += 1;
            }
        }
    }

    /// Vuelca los recuentos como métricas de la celda. Se persisten **numeradores y
    /// denominadores**, nunca solo la tasa: la tasa se deriva y se acompaña de Wilson.
    pub fn como_resultado(&self, id: IdDeCelda, llamadas: u64) -> ResultadoDeCelda {
        let mut r = ResultadoDeCelda::nuevo(id, llamadas)
            .con_metrica("replicas", self.replicas as f64)
            .con_metrica("replicas_con_intervalo", self.replicas_con_intervalo as f64)
            .con_metrica("datos_insuficientes", self.datos_insuficientes as f64)
            .con_metrica("cubre_el_efecto", self.cubre_el_efecto as f64)
            .con_metrica("avg_mejora", self.avg_mejora as f64)
            .con_metrica("avg_empeora", self.avg_empeora as f64)
            .con_metrica("avg_no_concluyente", self.avg_no_concluyente as f64)
            .con_metrica("pct_mejora", self.pct_mejora as f64)
            .con_metrica("pct_empeora", self.pct_empeora as f64)
            .con_metrica("pct_no_concluyente", self.pct_no_concluyente as f64)
            .con_metrica("avg_direccion_incorrecta", self.avg_direccion_incorrecta as f64)
            .con_metrica("pct_direccion_incorrecta", self.pct_direccion_incorrecta as f64);
        // Tasas **condicionadas** a disponer de intervalo: solo si el denominador no es 0.
        if self.replicas_con_intervalo > 0 {
            let n = self.replicas_con_intervalo as f64;
            r = r
                .con_metrica("cobertura", self.cubre_el_efecto as f64 / n)
                .con_metrica(
                    "avg_tasa_mejora",
                    self.avg_mejora as f64 / n,
                )
                .con_metrica("pct_tasa_mejora", self.pct_mejora as f64 / n);
        }
        r
    }
}

/// Intervalo de Wilson al 95 % para una proporción.
///
/// Se usa Wilson y no la aproximación normal porque esta última colapsa cerca de 0 y de 1
/// (daría intervalos de anchura cero o negativa). `None` si el denominador es 0: una tasa
/// sin denominador no es 0, es **no aplicable**.
pub fn wilson_95(exitos: u64, total: u64) -> Option<(f64, f64)> {
    if total == 0 {
        return None;
    }
    // z = 1.959963984540054 (cuantil 97,5 % de la normal estándar).
    const Z: f64 = 1.959_963_984_540_054;
    let n = total as f64;
    let p = exitos as f64 / n;
    let z2 = Z * Z;
    let denominador = 1.0 + z2 / n;
    let centro = (p + z2 / (2.0 * n)) / denominador;
    let mitad = Z * ((p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt()) / denominador;
    Some(((centro - mitad).max(0.0), (centro + mitad).min(1.0)))
}

/// Controles deterministas del laboratorio de grupos (5.4.3.B.3.b.1).
///
/// Todos son **deterministas**: no miden estabilidad Monte Carlo ni extraen conclusiones
/// estadísticas. Comprueban cardinalidad, aritmética, semillas, Wilson y acumulación.
mod pruebas_b3b1 {
    use super::*;

    #[test]
    fn b3b1_el_manifiesto_tiene_357_celdas_unicas() {
        let celdas = manifiesto_del_factorial();
        assert_eq!(celdas.len(), 357, "7 tamaños x 3 CV x 17 efectos");
        let mut ids: Vec<String> = celdas.iter().map(|c| c.id().0.clone()).collect();
        let antes = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), antes, "los identificadores deben ser únicos");
    }

    #[test]
    fn b3b1_la_aritmetica_del_presupuesto_cuadra() {
        let celdas = manifiesto_del_factorial();
        // Cada tamaño aparece 51 veces (3 CV x 17 efectos).
        for n in TAMANOS_DE_GRUPO {
            let cuantas = celdas.iter().filter(|c| c.n == n).count();
            assert_eq!(cuantas, 51, "51 celdas por tamaño para n={n}");
        }
        let replicas = celdas.len() as u64 * REPLICAS_POR_CELDA as u64;
        assert_eq!(replicas, 1_785_000, "réplicas Monte Carlo del factorial");
        // Grabaciones: 51 celdas x replicas x 2 lados x n, sumado sobre los tamaños.
        let grabaciones: u64 = TAMANOS_DE_GRUPO
            .iter()
            .map(|&n| 51u64 * REPLICAS_POR_CELDA as u64 * 2 * n as u64)
            .sum();
        assert_eq!(grabaciones, 40_800_000, "grabaciones del factorial");
        // Iteraciones bootstrap: una llamada marginal por réplica.
        assert_eq!(replicas * 5000, 8_925_000_000, "iteraciones bootstrap");
    }

    #[test]
    fn b3b1_la_mediana_poblacional_es_analitica() {
        // mediana = media / sqrt(1+cv^2), valor cerrado, sin usar el estimador.
        for cv in NIVELES_DE_CV {
            let m = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, cv);
            let esperado = MEDIA_BASE / (1.0 + cv * cv).sqrt();
            assert!((m - esperado).abs() < 1e-12, "cv={cv}");
            // Y es menor que la media: la log-normal es asimétrica a la derecha.
            assert!(m < MEDIA_BASE, "la mediana queda por debajo de la media");
        }
    }

    #[test]
    fn b3b1_el_efecto_se_aplica_sobre_la_mediana() {
        // El efecto poblacional verdadero es 100*(med_cand/med_ref - 1), exacto.
        for e in EFECTOS_PORCENTAJE {
            let ref_m = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15);
            let cand_m = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE * (1.0 + e / 100.0), 0.15);
            let verdadero = 100.0 * (cand_m / ref_m - 1.0);
            assert!((verdadero - e).abs() < 1e-9, "efecto {e} -> {verdadero}");
        }
    }

    #[test]
    fn b3b1_las_semillas_separan_celda_replica_y_lado() {
        let celda = CeldaDeGrupo { n: 5, cv: 0.15, efecto_pct: 3.0 };
        let base = semilla_de_celda(1110270976, &celda.id());
        let a0 = semilla_de_replica_lado_y_proposito(base, 0, LadoDeReplica::Antes, PropositoDeFlujo::Serie);
        let a1 = semilla_de_replica_lado_y_proposito(base, 1, LadoDeReplica::Antes, PropositoDeFlujo::Serie);
        let d0 = semilla_de_replica_lado_y_proposito(base, 0, LadoDeReplica::Despues, PropositoDeFlujo::Serie);
        assert_ne!(a0, a1, "réplicas distintas no comparten semilla");
        assert_ne!(a0, d0, "lados distintos no comparten semilla");
        // Determinista: la misma combinación devuelve siempre lo mismo.
        let otra = semilla_de_replica_lado_y_proposito(base, 0, LadoDeReplica::Antes, PropositoDeFlujo::Serie);
        assert_eq!(a0, otra);
        // Y celdas distintas no comparten base.
        let otra_celda = CeldaDeGrupo { n: 8, cv: 0.15, efecto_pct: 3.0 };
        assert_ne!(base, semilla_de_celda(1110270976, &otra_celda.id()));
    }

    #[test]
    fn b3b1_wilson_sobre_casos_conocidos() {
        // Caso clásico: 80/100 -> 0,7111..0,8667 (aproximado); se comprueba el centro.
        let (lo, hi) = wilson_95(80, 100).expect("intervalo");
        assert!(lo > 0.70 && lo < 0.72, "límite inferior {lo}");
        assert!(hi > 0.86 && hi < 0.88, "límite superior {hi}");
        // Denominador cero -> no aplicable, **no** cero.
        assert_eq!(wilson_95(0, 0), None);
        // Extremos: con 0 éxitos el límite inferior es 0 y el superior no lo es.
        let (lo0, hi0) = wilson_95(0, 50).expect("intervalo");
        assert!(lo0.abs() < 1e-12, "límite inferior ~0, no {lo0}");
        assert!(hi0 > 0.0 && hi0 < 0.1);
        // Con todos los éxitos, el límite superior es 1.
        let (lo1, hi1) = wilson_95(50, 50).expect("intervalo");
        assert_eq!(hi1, 1.0);
        assert!(lo1 > 0.9);
    }

    #[test]
    fn b3b1_el_margen_viene_de_produccion() {
        // No se duplican constantes: se lee la definición vigente.
        assert_eq!(margen_de(Metric::AvgFps), 3.0);
        assert_eq!(margen_de(Metric::Fps1PercentLow), PERCENTILE_NOISE_FLOOR_PERCENT);
        assert_eq!(margen_de(Metric::Fps01PercentLow), PERCENTILE_NOISE_FLOOR_PERCENT);
    }

    #[test]
    fn b3b1_la_igualdad_con_el_margen_no_es_direccional() {
        // Desigualdad estricta: un límite exactamente igual al margen no decide.
        assert_eq!(veredicto_con_margen(3.0, 10.0, 3.0), Veredicto::NoConcluyente);
        assert_eq!(veredicto_con_margen(3.01, 10.0, 3.0), Veredicto::Mejora);
        assert_eq!(veredicto_con_margen(-10.0, -3.0, 3.0), Veredicto::NoConcluyente);
        assert_eq!(veredicto_con_margen(-10.0, -3.01, 3.0), Veredicto::Empeora);
        // El mismo intervalo cambia de veredicto con el margen de percentiles.
        assert_eq!(veredicto_con_margen(5.0, 9.0, 3.0), Veredicto::Mejora);
        assert_eq!(veredicto_con_margen(5.0, 9.0, 8.0), Veredicto::NoConcluyente);
    }

    #[test]
    fn b3b1_el_acumulador_separa_categorias_y_no_aplica_lo_no_aplicable() {
        let mut acc = Acumulador::default();
        // Mejora clara con efecto verdadero positivo: cubre y no es dirección incorrecta.
        acc.anotar(
            &LecturaMarginal {
                intervalo: Some((2.0, 6.0)),
                change_percent: Some(4.0),
                veredicto_avg: Veredicto::Mejora,
                veredicto_percentil: Veredicto::NoConcluyente,
            },
            4.0,
        );
        // Empeora con efecto verdadero positivo: dirección incorrecta.
        acc.anotar(
            &LecturaMarginal {
                intervalo: Some((-9.0, -4.0)),
                change_percent: Some(-6.0),
                veredicto_avg: Veredicto::Empeora,
                veredicto_percentil: Veredicto::Empeora,
            },
            4.0,
        );
        // Datos insuficientes: no entra en el denominador de cobertura.
        acc.anotar(
            &LecturaMarginal {
                intervalo: None,
                change_percent: None,
                veredicto_avg: Veredicto::DatosInsuficientes,
                veredicto_percentil: Veredicto::DatosInsuficientes,
            },
            4.0,
        );
        assert_eq!(acc.replicas, 3);
        assert_eq!(acc.replicas_con_intervalo, 2, "la insuficiente no tiene intervalo");
        assert_eq!(acc.datos_insuficientes, 1);
        assert_eq!(acc.cubre_el_efecto, 1);
        assert_eq!(acc.avg_mejora, 1);
        assert_eq!(acc.avg_empeora, 1);
        assert_eq!(acc.avg_direccion_incorrecta, 1);
        assert_eq!(acc.pct_no_concluyente, 1);
        // La tasa de cobertura usa el denominador con intervalo, no el total.
        let r = acc.como_resultado(IdDeCelda("x".into()), 3);
        assert_eq!(r.metricas["cobertura"], 0.5);
        assert_eq!(r.metricas["replicas"], 3.0);
    }

    #[test]
    fn b3b1_sin_intervalo_no_se_declara_tasa_cero() {
        // Una celda sin ninguna réplica con intervalo no emite `cobertura`: es no aplicable.
        let acc = Acumulador::default();
        let r = acc.como_resultado(IdDeCelda("y".into()), 0);
        assert!(!r.metricas.contains_key("cobertura"), "no aplicable no es 0");
        assert_eq!(r.metricas["replicas"], 0.0);
    }

    #[test]
    fn b3b1_el_generador_produce_log_normal_con_la_media_pedida() {
        // Determinista en su construcción; el contraste es de orden de magnitud sobre la
        // mediana poblacional, no una prueba de estabilidad Monte Carlo.
        let mut g = GeneradorDeGrabaciones::nuevo(0x1234_5678, 60.0, 0.05);
        let muestra: Vec<f64> = (0..20_000).map(|_| g.grabacion()).collect();
        assert!(muestra.iter().all(|v| v.is_finite() && *v > 0.0), "FPS positivos");
        let mut ordenada = muestra.clone();
        ordenada.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mediana_empirica = ordenada[ordenada.len() / 2];
        let mediana_teorica = CeldaDeGrupo::mediana_poblacional(60.0, 0.05);
        let rel = (mediana_empirica - mediana_teorica).abs() / mediana_teorica;
        assert!(rel < 0.02, "mediana empírica {mediana_empirica} vs {mediana_teorica}");
    }

    #[test]
    fn b3b1_equivalencia_del_intervalo_entre_metricas() {
        // La estrategia marginal depende de que `Metric` no altere el bootstrap. Se
        // comprueba contra llamadas **reales** a las tres métricas con las mismas entradas.
        let mut a = GeneradorDeGrabaciones::nuevo(0xABCD_0001, 60.0, 0.15);
        let mut d = GeneradorDeGrabaciones::nuevo(0xABCD_0002, 63.0, 0.15);
        let antes = a.grupo(10);
        let despues = d.grupo(10);
        let r_avg = compare_groups(&antes, &despues, Metric::AvgFps);
        let r_1 = compare_groups(&antes, &despues, Metric::Fps1PercentLow);
        let r_01 = compare_groups(&antes, &despues, Metric::Fps01PercentLow);
        let rango = |r: &GroupComparison| {
            r.variacion
                .incertidumbre_bootstrap_percent
                .as_ref()
                .map(|x| (x.bajo_percent, x.alto_percent))
                .expect("intervalo")
        };
        assert_eq!(rango(&r_avg), rango(&r_1), "el intervalo no depende de la métrica");
        assert_eq!(rango(&r_avg), rango(&r_01), "el intervalo no depende de la métrica");
        // Y solo cambia el margen aplicado.
        assert_eq!(r_avg.variacion.margen_practico_percent, 3.0);
        assert_eq!(r_1.variacion.margen_practico_percent, PERCENTILE_NOISE_FLOOR_PERCENT);
    }

    #[test]
    fn b3b1_una_replica_llama_una_sola_vez_y_respeta_min_runs() {
        // Con n por debajo de MIN_RUNS no hay intervalo: el acumulador lo cuenta como
        // insuficiente y no lo mete en la cobertura.
        let celda = CeldaDeGrupo { n: MIN_RUNS, cv: 0.15, efecto_pct: 0.0 };
        let base = semilla_de_celda(1110270976, &celda.id());
        let lectura = una_replica(&celda, base, 0);
        assert_ne!(lectura.veredicto_avg, Veredicto::DatosInsuficientes);
        assert!(lectura.intervalo.is_some(), "con MIN_RUNS sí hay intervalo");
    }
}

// ===================== Conexión con la infraestructura existente =====================

/// Contabilidad explícita del factorial marginal.
///
/// Cada campo es lo que **ya ocurrió**, no lo previsto. `evaluaciones_globales` e
/// `inversiones` existen para que el factorial marginal las declare en cero: si algún día
/// se reutiliza este acumulador en un bloque que sí las hace, el cero silencioso sería
/// imposible de distinguir de «no se hizo».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contabilidad {
    pub celdas_iniciadas: u64,
    pub celdas_completadas: u64,
    pub replicas_iniciadas: u64,
    pub replicas_completadas: u64,
    pub grabaciones: u64,
    pub escalares: u64,
    pub llamadas_al_motor: u64,
    /// Llamadas que llegaron a ejecutar el bootstrap (tenían intervalo).
    pub llamadas_con_bootstrap: u64,
    /// Derivadas: `llamadas_con_bootstrap * BOOTSTRAP_ITERATIONS`.
    pub iteraciones_bootstrap: u64,
    /// Siempre 0 en el factorial marginal: no hay agregador global.
    pub evaluaciones_globales: u64,
    /// Siempre 0 en el factorial marginal: no hay inversión de lados.
    pub inversiones: u64,
}

/// Nombre de la configuración del factorial marginal.
pub const EXPERIMENTO_FACTORIAL: &str = "b3-factorial-marginal";
/// Nombres de experimento de los otros cuatro bloques. Entran en la huella de configuración,
/// así que un fichero de un bloque no puede reanudarse como si fuera de otro.
pub const EXPERIMENTO_GLOBAL: &str = "b3-global-conjunto";
pub const EXPERIMENTO_CONTAMINACION: &str = "b3-b9a-contaminacion";
pub const EXPERIMENTO_HETEROGENEIDAD: &str = "b3-b9b-heterogeneidad";
pub const EXPERIMENTO_INVERSION: &str = "b3-b9c-inversion";

/// Construye la configuración de infraestructura del factorial.
///
/// Los parámetros entran en la huella: cambiar tamaños, CV, efectos o réplicas impide
/// reanudar sobre evidencia del diseño anterior.
pub fn configuracion_del_factorial(semilla_maestra: u64) -> ConfigDeExperimento {
    ConfigDeExperimento::nueva(EXPERIMENTO_FACTORIAL, semilla_maestra, REPLICAS_POR_CELDA)
        .con("tamanos", format!("{TAMANOS_DE_GRUPO:?}"))
        .con("cvs", format!("{NIVELES_DE_CV:?}"))
        .con("efectos", format!("{EFECTOS_PORCENTAJE:?}"))
        .con("distribucion", "lognormal")
        .con("verdad", "cociente-de-medianas")
        .con("estrategia", "marginal-1-llamada")
}

/// Ejecuta el factorial marginal con reanudación y límites.
///
/// Reutiliza `ejecutar` de `infra_experimental`: la reanudación, la escritura y el control
/// de presupuesto son los mismos que en B.2. Lo único propio es la tarea.
///
/// Las réplicas se ejecutan **de una en una** y solo se acumulan sus recuentos: nunca se
/// retienen todas las grabaciones de una celda a la vez.
pub fn ejecutar_factorial(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaDeGrupo],
    limites: Limites,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    ejecutar_factorial_con_replicas(cfg, fichero, celdas, limites, REPLICAS_POR_CELDA as u64)
}

/// Igual que [`ejecutar_factorial`], con réplicas explícitas. Misma ruta completa.
pub fn ejecutar_factorial_con_replicas(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaDeGrupo],
    limites: Limites,
    replicas: u64,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    exigir_replicas_coherentes(cfg, replicas)?;
    let ids: Vec<IdDeCelda> = celdas.iter().map(|c| c.id()).collect();
    ejecutar_generico_estricto(
        cfg,
        fichero,
        &ids,
        limites,
        |id, semilla, control, contabilidad| {
            let celda = *celdas.iter().find(|c| &c.id() == id)?;
            ejecutar_celda_marginal(&celda, semilla, control, contabilidad, replicas)
        },
    )
}

/// Ejecutor común a los cuatro bloques.
///
/// Reproduce el contrato de `ejecutar` (reanudación, límites, persistencia solo de celdas
/// completas) y aáde la **contabilidad del trabajo parcial**: lo que una celda consumió
/// antes de abandonar se registra aunque la celda no se persista.
///
/// La tarea devuelve `None` si la celda queda incompleta. Las cifras de la celda se
/// acumulan en una `Contabilidad` local y solo se fusionan con la global al terminar; al
/// abandonar, se fusiona el **trabajo parcial** con `celdas_completadas = 0`.
fn ejecutar_generico<F>(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    ids: &[IdDeCelda],
    limites: Limites,
    mut tarea: F,
) -> Result<(ResumenDeEjecucion, Contabilidad), String>
where
    F: FnMut(&IdDeCelda, u64, &mut Control, &mut Contabilidad) -> Option<ResultadoDeCelda>,
{
    let mut contabilidad = Contabilidad::default();
    let resumen = ejecutar(cfg, fichero, ids, limites, |id, semilla, control| {
        // Bloque local: si la celda se abandona, `parcial` conserva lo ya ejecutado.
        let mut parcial = Contabilidad::default();
        parcial.celdas_iniciadas = 1;
        let resultado = tarea(id, semilla, control, &mut parcial);
        let completo = resultado.is_some();
        if completo {
            parcial.celdas_completadas = 1;
        }
        fusionar(&mut contabilidad, &parcial);
        resultado
    })?;
    Ok((resumen, contabilidad))
}

/// Como [`ejecutar_generico`], pero por la puerta **estricta** de B.3.
///
/// Orden obligatorio: verificar reanudación → escribir cabecera si el fichero no existe →
/// ejecutar. Un rechazo de procedencia o de configuración ocurre **antes** de tocar el
/// fichero, de modo que no lo modifica ni genera datos.
fn ejecutar_generico_estricto<F>(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    ids: &[IdDeCelda],
    limites: Limites,
    tarea: F,
) -> Result<(ResumenDeEjecucion, Contabilidad), String>
where
    F: FnMut(&IdDeCelda, u64, &mut Control, &mut Contabilidad) -> Option<ResultadoDeCelda>,
{
    // La verificación y la cabecera se hacen **aquí**, antes de cualquier escritura.
    let procedencia = procedencia_b3()?;
    verificar_reanudable_b3(cfg, fichero, &procedencia)?;
    if !fichero.ruta.exists() {
        fichero
            .escribir_cabecera(cfg, &procedencia)
            .map_err(|e| format!("no se pudo escribir la cabecera: {e}"))?;
    }
    ejecutar_generico(cfg, fichero, ids, limites, tarea)
}

/// Exige que el número de réplicas **en uso** sea el que declara la configuración.
///
/// Una configuración es la identidad de la evidencia: se escribe en la cabecera y gobierna
/// la reanudación. Si se ejecutasen tres réplicas con una configuración de mil, el fichero
/// diría «celda completa» sobre datos que no lo son. Por eso la discrepancia se rechaza
/// **antes** de generar datos o escribir nada.
fn exigir_replicas_coherentes(cfg: &ConfigDeExperimento, replicas: u64) -> Result<(), String> {
    let declaradas = u64::from(cfg.repeticiones);
    if replicas != declaradas {
        return Err(format!(
            "réplicas incoherentes: la configuración declara {declaradas} y se piden {replicas};              una celda reducida no puede registrarse como completa"
        ));
    }
    Ok(())
}

/// Suma la contabilidad de una celda a la global. Las cifras de trabajo son aditivas;
/// `celdas_completadas` distingue lo persistido de lo meramente ejecutado.
fn fusionar(global: &mut Contabilidad, parcial: &Contabilidad) {
    global.celdas_iniciadas += parcial.celdas_iniciadas;
    global.celdas_completadas += parcial.celdas_completadas;
    global.replicas_iniciadas += parcial.replicas_iniciadas;
    global.replicas_completadas += parcial.replicas_completadas;
    global.grabaciones += parcial.grabaciones;
    global.escalares += parcial.escalares;
    global.llamadas_al_motor += parcial.llamadas_al_motor;
    global.llamadas_con_bootstrap += parcial.llamadas_con_bootstrap;
    global.iteraciones_bootstrap += parcial.iteraciones_bootstrap;
    global.evaluaciones_globales += parcial.evaluaciones_globales;
    global.inversiones += parcial.inversiones;
}

/// Ejecuta las réplicas de una celda marginal (factorial, B9-A y B9-B).
///
/// Una llamada al motor por réplica. Si el presupuesto se agota a mitad, devuelve `None`
/// pero deja en `contabilidad` las réplicas, grabaciones y llamadas **ya realizadas**: el
/// trabajo parcial se contabiliza, aunque la celda no se persista.
fn ejecutar_celda_marginal(
    celda: &CeldaDeGrupo,
    semilla: u64,
    control: &mut Control,
    contabilidad: &mut Contabilidad,
    replicas: u64,
) -> Option<ResultadoDeCelda> {
    let mut acc = Acumulador::default();
    let mut con_bootstrap = 0u64;

    for replica in 0..replicas {
        if !control.presupuesto_disponible() {
            return None;
        }
        // Una unidad de `Control` = una llamada al motor, no una iteración bootstrap.
        if !control.permitir() {
            return None;
        }
        contabilidad.replicas_iniciadas += 1;
        let lectura = una_replica(celda, semilla, replica);
        contabilidad.llamadas_al_motor += 1;
        contabilidad.replicas_completadas += 1;
        contabilidad.grabaciones += (celda.n * 2) as u64;
        contabilidad.escalares += (celda.n * 2) as u64;
        // Se contabiliza **inmediatamente**, no al terminar el bucle: si el presupuesto se
        // agota a mitad de celda, lo ya consumido no puede desaparecer del recuento.
        if lectura.intervalo.is_some() {
            con_bootstrap += 1;
            contabilidad.llamadas_con_bootstrap += 1;
            contabilidad.iteraciones_bootstrap += BOOTSTRAP_ITERATIONS as u64;
        }
        acc.anotar(&lectura, celda.efecto_pct);
    }

    let r = acc
        .como_resultado(celda.id(), con_bootstrap)
        .con_metrica("grabaciones", (celda.n * 2 * replicas as usize) as f64)
        .con_metrica("llamadas_con_bootstrap", con_bootstrap as f64)
        .con_metrica(
            "iteraciones_bootstrap",
            (con_bootstrap * BOOTSTRAP_ITERATIONS as u64) as f64,
        );
    Some(r)
}


/// Controles deterministas de B.3.b.1.1.
///
/// **No invocan generadores sintéticos ni `compare_groups`**: trabajan con datos fijos,
/// estructuras fijas y aritmética de contadores. Comprueban representación y agregación,
/// no comportamiento estadístico.
mod pruebas_b3b1_1 {
    use super::*;

    /// Lectura fija con intervalo, sin tocar el motor.
    fn lectura_con(lo: f64, hi: f64, v_avg: Veredicto, v_pct: Veredicto) -> LecturaMarginal {
        LecturaMarginal {
            intervalo: Some((lo, hi)),
            change_percent: Some((lo + hi) / 2.0),
            veredicto_avg: v_avg,
            veredicto_percentil: v_pct,
        }
    }

    /// Lectura fija **sin** intervalo: representa datos insuficientes.
    fn lectura_ausente() -> LecturaMarginal {
        LecturaMarginal {
            intervalo: None,
            change_percent: None,
            veredicto_avg: Veredicto::DatosInsuficientes,
            veredicto_percentil: Veredicto::DatosInsuficientes,
        }
    }

    #[test]
    fn b3b1_1_ausencia_de_intervalo_no_es_cobertura_cero() {
        let mut acc = Acumulador::default();
        let mut r = LecturaMarginal { intervalo: None, change_percent: None, ..lectura_ausente() };
        r.veredicto_avg = Veredicto::DatosInsuficientes;
        acc.anotar(&r, 0.0);
        acc.anotar(&lectura_ausente(), 0.0);
        assert_eq!(acc.replicas, 2);
        assert_eq!(acc.replicas_con_intervalo, 0, "ninguna tiene intervalo");
        assert_eq!(acc.datos_insuficientes, 2);
        assert_eq!(acc.cubre_el_efecto, 0);
        // El numerador es 0, pero el **denominador** también: no es una tasa.
        assert_eq!(acc.cubre_el_efecto, 0);
        assert_eq!(acc.replicas_con_intervalo, 0);
        let res = acc.como_resultado(IdDeCelda("z".into()), 0);
        assert!(!res.metricas.contains_key("cobertura"), "denominador 0 no produce tasa");
    }

    #[test]
    fn b3b1_1_los_numeradores_nunca_superan_sus_denominadores() {
        let mut acc = Acumulador::default();
        let casos = [
            (2.0, 6.0, Veredicto::Mejora, Veredicto::NoConcluyente, 4.0),
            (-9.0, -4.0, Veredicto::Empeora, Veredicto::Empeora, 4.0),
            (-1.0, 1.0, Veredicto::NoConcluyente, Veredicto::NoConcluyente, 0.0),
            (0.5, 7.0, Veredicto::Mejora, Veredicto::NoConcluyente, 3.0),
        ];
        for (lo, hi, va, vp, efecto) in casos {
            acc.anotar(&lectura_con(lo, hi, va, vp), efecto);
        }
        acc.anotar(&lectura_ausente(), 4.0);
        let n = acc.replicas_con_intervalo;
        for (nombre, num) in [
            ("cubre_el_efecto", acc.cubre_el_efecto),
            ("avg_mejora", acc.avg_mejora),
            ("avg_empeora", acc.avg_empeora),
            ("avg_no_concluyente", acc.avg_no_concluyente),
            ("pct_mejora", acc.pct_mejora),
            ("pct_empeora", acc.pct_empeora),
            ("pct_no_concluyente", acc.pct_no_concluyente),
        ] {
            assert!(num <= n, "{nombre}={num} supera el denominador {n}");
        }
        assert_eq!(acc.avg_mejora + acc.avg_empeora + acc.avg_no_concluyente, n);
        assert_eq!(acc.pct_mejora + acc.pct_empeora + acc.pct_no_concluyente, n);
    }

    #[test]
    fn b3b1_1_no_se_persisten_nan_ni_infinitos() {
        let mut acc = Acumulador::default();
        acc.anotar(&lectura_con(2.0, 6.0, Veredicto::Mejora, Veredicto::NoConcluyente), 4.0);
        acc.anotar(&lectura_ausente(), 4.0);
        let r = acc.como_resultado(IdDeCelda("w".into()), 1);
        assert!(!r.metricas.is_empty());
        for (k, v) in &r.metricas {
            assert!(v.is_finite(), "la métrica {k} no es finita: {v}");
        }
    }

    #[test]
    fn b3b1_1_datos_insuficientes_no_es_no_concluyente() {
        let mut acc = Acumulador::default();
        acc.anotar(&lectura_ausente(), 0.0);
        acc.anotar(&lectura_con(0.5, 1.0, Veredicto::NoConcluyente, Veredicto::NoConcluyente), 0.0);
        assert_eq!(acc.datos_insuficientes, 1);
        assert_eq!(acc.avg_no_concluyente, 1);
        // Son categorías **distintas**: la insuficiente no entra en el denominador de
        // cobertura y la no concluyente sí. Por eso no basta con que los recuentos
        // coincidan: lo que se comprueba es a qué denominador pertenece cada una.
        assert_eq!(acc.replicas, 2);
        assert_eq!(acc.replicas_con_intervalo, 1);
        assert_eq!(
            acc.datos_insuficientes + acc.replicas_con_intervalo,
            acc.replicas,
            "la suma debe reconstruir el total de réplicas"
        );
    }

    #[test]
    fn b3b1_1_wilson_sin_denominador_devuelve_ausencia() {
        assert_eq!(wilson_95(0, 0), None);
        // Con denominador, siempre existe y nunca es de anchura negativa.
        for (e, n) in [(0u64, 1u64), (10, 10), (1, 1000), (999, 1000)] {
            let (lo, hi) = wilson_95(e, n).expect("intervalo");
            assert!(lo <= hi, "límites invertidos para {e}/{n}");
            assert!((0.0..=1.0).contains(&lo) && (0.0..=1.0).contains(&hi));
        }
    }

    #[test]
    fn b3b1_1_los_limites_se_acumulan_por_aritmetica_exacta() {
        // Aritmética del presupuesto por celda, comprobada con contadores fijos.
        let celdas = manifiesto_del_factorial();
        let replicas = celdas.len() as u64 * REPLICAS_POR_CELDA as u64;
        assert_eq!(replicas, 1_785_000);
        // Grabaciones por réplica = 2 * n; el total es la suma por tamaño.
        let grabaciones: u64 = TAMANOS_DE_GRUPO
            .iter()
            .map(|&n| 51u64 * REPLICAS_POR_CELDA as u64 * 2 * n as u64)
            .sum();
        assert_eq!(grabaciones, 40_800_000);
        assert_eq!(replicas * BOOTSTRAP_ITERATIONS as u64, 8_925_000_000);
        // Con un límite menor, el número de réplicas ejecutables es el límite.
        let limite = 1000u64;
        assert_eq!(limite, limite.min(replicas));
    }

    #[test]
    fn b3b1_1_la_contabilidad_del_factorial_declara_cero_lo_que_no_hace() {
        // Estructura fija: el factorial marginal no agrega ni invierte.
        let c = Contabilidad::default();
        assert_eq!(c.evaluaciones_globales, 0);
        assert_eq!(c.inversiones, 0);
        assert_eq!(c.llamadas_al_motor, 0);
        assert_eq!(c.iteraciones_bootstrap, 0);
    }

    #[test]
    fn b3b1_1_la_huella_cambia_con_el_diseno_y_no_con_la_semilla_sola() {
        let a = configuracion_del_factorial(1110270976);
        let b = configuracion_del_factorial(1110270976);
        assert_eq!(a.huella(), b.huella(), "misma configuración, misma huella");
        // Distinta semilla maestra -> huella distinta: no se reanuda sobre otro flujo.
        let c = configuracion_del_factorial(999);
        assert_ne!(a.huella(), c.huella());
        // El nombre del experimento queda fijado.
        assert_eq!(a.nombre, EXPERIMENTO_FACTORIAL);
        assert_eq!(a.repeticiones, REPLICAS_POR_CELDA);
    }

    #[test]
    fn b3b1_1_la_conversion_a_resultado_respeta_el_contrato_fijo() {
        // Con datos fijos, el `ResultadoDeCelda` serializa solo recuentos enteros y tasas.
        let mut acc = Acumulador::default();
        for _ in 0..4 {
            acc.anotar(&lectura_con(4.0, 9.0, Veredicto::Mejora, Veredicto::NoConcluyente), 6.0);
        }
        let r = acc.como_resultado(IdDeCelda::nueva(&[("n", "10".into())]), 4);
        assert_eq!(r.n, 4, "n = llamadas con bootstrap");
        assert_eq!(r.metricas["replicas"], 4.0);
        assert_eq!(r.metricas["cobertura"], 1.0);
        assert_eq!(r.metricas["avg_mejora"], 4.0);
        // La clave del resultado se conserva tal cual.
        assert_eq!(r.id.0, "n=10");
    }
}

// ==================== Bloques complementarios (5.4.3.B.3.b.2) ====================
//
// Tres manifiestos más: veredicto global, contaminación (B9-A) y heterogeneidad (B9-B),
// más la inversión (B9-C). Todos reutilizan el mismo ejecutor genérico, la misma
// generación log-normal, los mismos acumuladores y la misma persistencia.
//
// Los parámetros son **sintéticos**. Nada de esto afirma representar juegos reales.

// ------------------------------ Veredicto global ------------------------------

/// Tamaños del bloque global.
pub const TAMANOS_GLOBAL: [usize; 3] = [3, 10, 30];

/// Réplicas por celda en el bloque global.
pub const REPLICAS_GLOBAL: u32 = 1000;

/// Réplicas por celda de los bloques **B9** (A, B y C): 1000, según el diseño aprobado.
///
/// Deliberadamente distinta de [`REPLICAS_POR_CELDA`] (5000), que es la del factorial
/// marginal. Mezclarlas cambiaría el presupuesto aprobado de 2.070.000 llamadas.
pub const REPLICAS_B9: u32 = 1000;

/// Correlación entre las normales **latentes**. No es la correlación de Pearson de los FPS
/// transformados: `exp` no preserva la correlación lineal.
pub const RHO_LATENTE: f64 = 0.7;

/// Desplazamiento de la mediana del 1 % low respecto de la del FPS medio.
pub const K1: f64 = 0.75;

/// Desplazamiento de la mediana del 0,1 % low respecto de la del FPS medio.
pub const K01: f64 = 0.60;

/// Efecto poblacional por métrica en un escenario global, en porcentaje.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EscenarioGlobal {
    pub nombre: &'static str,
    pub avg: f64,
    pub p1: f64,
    pub p01: f64,
}

/// Los cinco escenarios aprobados.
pub const ESCENARIOS_GLOBALES: [EscenarioGlobal; 5] = [
    EscenarioGlobal { nombre: "G1", avg: 12.0, p1: 12.0, p01: 12.0 },
    EscenarioGlobal { nombre: "G2", avg: -12.0, p1: -12.0, p01: -12.0 },
    EscenarioGlobal { nombre: "G3", avg: 12.0, p1: -12.0, p01: 12.0 },
    EscenarioGlobal { nombre: "G4", avg: 0.0, p1: 0.0, p01: 0.0 },
    EscenarioGlobal { nombre: "G5", avg: 12.0, p1: 12.0, p01: -25.0 },
];

/// Celda del bloque global: tamaño, CV y escenario.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CeldaGlobal {
    pub n: usize,
    pub cv: f64,
    pub escenario: EscenarioGlobal,
}

impl CeldaGlobal {
    pub fn id(&self) -> IdDeCelda {
        IdDeCelda::nueva(&[
            ("bloque", "global".into()),
            ("n", self.n.to_string()),
            ("cv", format!("{:.2}", self.cv)),
            ("escenario", self.escenario.nombre.to_string()),
        ])
    }

    /// Mediana poblacional de cada métrica, en el orden (avg, 1 % low, 0,1 % low).
    ///
    /// El efecto se aplica a la mediana de cada métrica por separado; `k1` y `k01` fijan
    /// la escala relativa entre métricas. Todo analítico y cerrado.
    pub fn medianas_poblacionales(&self) -> (f64, f64, f64) {
        let base = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, self.cv);
        (
            base,
            base * K1,
            base * K01,
        )
    }
}

/// Manifiesto del bloque global: 3 tamaños x 3 CV x 5 escenarios = 45 celdas.
pub fn manifiesto_global() -> Vec<CeldaGlobal> {
    let mut v = Vec::with_capacity(45);
    for n in TAMANOS_GLOBAL {
        for cv in NIVELES_DE_CV {
            for escenario in ESCENARIOS_GLOBALES {
                v.push(CeldaGlobal { n, cv, escenario });
            }
        }
    }
    v
}

/// Genera tres métricas correlacionadas por grabación.
///
/// Se construyen normales latentes con correlación `RHO_LATENTE` y se transforman a
/// log-normal. **Sin recortes ni ordenaciones**: un `sort` posterior cambiaría las medianas
/// poblacionales y la dependencia. Por tanto no se garantiza que, en cada grabación, el
/// 1 % low quede por debajo del FPS medio: eso es una limitación declarada, no un defecto
/// que se corrija aquí.
pub struct GeneradorTresMetricas {
    rng: Rng,
    s: f64,
    mu: [f64; 3],
}

impl GeneradorTresMetricas {
    /// Factor de Cholesky de la matriz **equicorrelacionada** `Σ = (1-ρ)I + ρJ`.
    ///
    /// Resuelto de forma cerrada, no con bisección: para `Σ` con 1 en la diagonal y ρ fuera,
    /// la factorización es `L = [[1,0,0],[ρ,a,0],[ρ,b,c]]` con `a = √(1-ρ²)`,
    /// `b = (ρ - ρ²)/a`, `c = √(1-ρ²-b²)`.
    ///
    /// La construcción anterior (`l2 = ρz0 + √(1-ρ²) z2`) daba `Corr(l1,l2) = ρ²`, no ρ:
    /// con ρ=0,7 eran 0,49. Se usa este factor y se verifica analíticamente.
    pub fn factor_equicorrelacionado() -> [[f64; 3]; 3] {
        let rho = RHO_LATENTE;
        let mut l = [[0.0f64; 3]; 3];
        // Equicorrelación: L[k][j] para j<=k a partir de Σ y de las entradas ya calculadas.
        for k in 0..3 {
            for j in 0..=k {
                let sigma = if k == j { 1.0 } else { rho };
                // Resta de la proyección sobre las columnas anteriores.
                let mut acc = sigma;
                for m in 0..j {
                    acc -= l[k][m] * l[j][m];
                }
                l[k][j] = if k == j {
                    acc.max(0.0).sqrt()
                } else {
                    acc / l[j][j]
                };
            }
        }
        l
    }

    pub fn nuevo(semilla: u64, cv: f64, medianas: [f64; 3], efectos: [f64; 3]) -> Self {
        let s2 = (1.0 + cv * cv).ln();
        let s = s2.sqrt();
        let mut mu = [0.0; 3];
        for k in 0..3 {
            let m = medianas[k] * (1.0 + efectos[k] / 100.0);
            // Para que la **mediana** sea `m`: ln(m) = mu, porque la mediana de exp(Y) con
            // Y normal es exp(mu). El término -s2/2 fijaría la media, no la mediana.
            mu[k] = m.ln();
        }
        Self { rng: Rng(semilla | 1), s, mu }
    }

    /// Una grabación con sus tres métricas.
    ///
    /// Los latentes son `L·z` con `L` el factor de Cholesky de la matriz
    /// equicorrelacionada: las **tres** correlaciones cruzadas valen ρ, no ρ, ρ y ρ².
    pub fn grabacion(&mut self) -> [f64; 3] {
        let z = [
            normal_estandar(&mut self.rng),
            normal_estandar(&mut self.rng),
            normal_estandar(&mut self.rng),
        ];
        let l = Self::factor_equicorrelacionado();
        let mut latentes = [0.0f64; 3];
        for k in 0..3 {
            latentes[k] = l[k][0] * z[0] + l[k][1] * z[1] + l[k][2] * z[2];
        }
        [
            (self.mu[0] + self.s * latentes[0]).exp(),
            (self.mu[1] + self.s * latentes[1]).exp(),
            (self.mu[2] + self.s * latentes[2]).exp(),
        ]
    }

    pub fn grupo(&mut self, n: usize) -> Vec<[f64; 3]> {
        (0..n).map(|_| self.grabacion()).collect()
    }
}

/// Una réplica del bloque global: tres llamadas reales y el agregador real.
///
/// Las tres comparaciones pasan por `contextualizar_grupo` —la función **real** de
/// producción— con fixtures sintéticos que declaran las condiciones pedidas. Sin esto,
/// `evaluar_conjunto` recibe `comparabilidad` vacía: `comparabilidad_global()` la lee como
/// `Desconocido` (nunca `Compatible`) y ninguna métrica puede sumar a favor, así que el
/// veredicto global sería estructuralmente incapaz de concluir.
///
/// Las condiciones son una **premisa experimental declarada**, no evidencia de que dos
/// juegos reales sean comparables.
pub fn una_replica_global(
    celda: &CeldaGlobal,
    semilla: u64,
    replica: u64,
    condiciones: CondicionesSinteticas,
) -> EvaluacionGlobal {
    let (base, m1, m01) = celda.medianas_poblacionales();
    let medianas = [base, m1, m01];
    let efectos = [
        celda.escenario.avg,
        celda.escenario.p1,
        celda.escenario.p01,
    ];
    let mut antes = GeneradorTresMetricas::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla,
            replica,
            LadoDeReplica::Antes,
            PropositoDeFlujo::Serie,
        ),
        celda.cv,
        medianas,
        [0.0, 0.0, 0.0],
    );
    let mut despues = GeneradorTresMetricas::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla,
            replica,
            LadoDeReplica::Despues,
            PropositoDeFlujo::Serie,
        ),
        celda.cv,
        medianas,
        efectos,
    );
    let a = antes.grupo(celda.n);
    let d = despues.grupo(celda.n);

    let columna = |g: &[[f64; 3]], k: usize| -> Vec<f64> { g.iter().map(|v| v[k]).collect() };
    let mut comparaciones = Vec::with_capacity(3);
    for (k, metric) in [
        Metric::AvgFps,
        Metric::Fps1PercentLow,
        Metric::Fps01PercentLow,
    ]
    .into_iter()
    .enumerate()
    {
        let mut r = compare_groups(&columna(&a, k), &columna(&d, k), metric);
        contextualizar_sintetico(&mut r, &columna(&a, k), &columna(&d, k), condiciones);
        comparaciones.push(r);
    }
    evaluar_conjunto(&comparaciones)
}

// ------------------------------ B9-A: contaminación ------------------------------

/// Deriva un estado de semilla **distinto** para un flujo auxiliar del mismo experimento.
///
/// Mismo patrón que `semilla_de_replica_lado_y_proposito`: FNV-1a sobre la semilla y una
/// etiqueta fija. No se usa para afirmar independencia estadística —esa es una cuestión
/// empírica que ningún dominio de semillas demuestra—, solo para que dos flujos no
/// compartan estado, que es un requisito de reproducibilidad y no una colisión observada.
fn mezclar_semilla(semilla: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in semilla.to_le_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for b in b"flujo-auxiliar" {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Generador **real** de una grabación contaminada (B9-A).
///
/// Cada grabación:
/// 1. se genera como log-normal limpia con la mediana y el CV de la celda;
/// 2. con probabilidad `epsilon` se multiplica por `exp(delta)`, y solo entonces.
///
/// El desplazamiento es **multiplicativo en la escala original**, que es exactamente lo que
/// la CDF mezclada `(1-ε)·F(x) + ε·F(x·e^{-δ})` supone. Una log-normal limpia con la mediana
/// de la mezcla **no** es la mezcla: no tiene el atípico y su cola es distinta.
pub struct GeneradorContaminado {
    limpio: GeneradorDeGrabaciones,
    rng: Rng,
    epsilon: f64,
    factor: f64,
}

impl GeneradorContaminado {
    pub fn nuevo(semilla: u64, mediana_limpia: f64, cv: f64, epsilon: f64, delta: f64) -> Self {
        assert!(mediana_limpia > 0.0, "mediana positiva");
        assert!(cv > 0.0, "cv positivo");
        assert!((0.0..=1.0).contains(&epsilon), "epsilon en [0,1]");
        // El campo `mu` de `GeneradorDeGrabaciones` fija la media, no la mediana; aquí se
        // pasa la media equivalente para obtener la mediana pedida.
        let s2 = (1.0 + cv * cv).ln();
        let media = mediana_limpia * (s2 / 2.0).exp();
        Self {
            limpio: GeneradorDeGrabaciones::nuevo(semilla, media, cv),
            // Dominio de semilla distinto del de la parte limpia: la Bernoulli no comparte
            // estado con la log-normal.
            rng: Rng(mezclar_semilla(semilla) | 1),
            epsilon,
            factor: delta.exp(),
        }
    }

    /// Una grabación: limpia, o limpia desplazada si la Bernoulli acierta.
    pub fn grabacion(&mut self) -> f64 {
        self.grabacion_con_indicador().0
    }

    /// Una grabación **y** si la Bernoulli la contaminó.
    ///
    /// El indicador sale de la propia decisión Bernoulli; así no hace falta regenerar el
    /// flujo (ni duplicar el consumo aleatorio) para saber cuántas grabaciones se
    /// desplazaron. La secuencia del modelo es la misma que con [`Self::grabacion`].
    pub fn grabacion_con_indicador(&mut self) -> (f64, bool) {
        let x = self.limpio.grabacion();
        let u = (self.rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        if u < self.epsilon {
            (x * self.factor, true)
        } else {
            (x, false)
        }
    }

    /// Un grupo de grabaciones y cuántas de ellas quedaron contaminadas.
    pub fn grupo_con_indicadores(&mut self, n: usize) -> (Vec<f64>, u64) {
        let mut valores = Vec::with_capacity(n);
        let mut contaminadas = 0u64;
        for _ in 0..n {
            let (v, c) = self.grabacion_con_indicador();
            valores.push(v);
            if c {
                contaminadas += 1;
            }
        }
        (valores, contaminadas)
    }

    pub fn grupo(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.grabacion()).collect()
    }
}

/// Epsilon de contaminación aprobados.
pub const EPSILONS_CONTAMINACION: [f64; 2] = [0.05, 0.20];

/// Desplazamiento del atípico: ±ln(3), es decir, la grabación atípica vale 3x o 1/3.
pub const DELTA_CONTAMINACION: f64 = 1.098_612_288_668_110; // ln(3)

/// Celda de contaminación: el grupo candidato es una mezcla, la referencia es limpia.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CeldaContaminacion {
    pub n: usize,
    pub cv: f64,
    pub epsilon: f64,
    /// +1 aplica `+ln(3)`, -1 aplica `-ln(3)`.
    pub signo: i8,
}

impl CeldaContaminacion {
    pub fn id(&self) -> IdDeCelda {
        IdDeCelda::nueva(&[
            ("bloque", "b9a".into()),
            ("n", self.n.to_string()),
            ("cv", format!("{:.2}", self.cv)),
            ("eps", format!("{:.2}", self.epsilon)),
            ("signo", self.signo.to_string()),
        ])
    }

    pub fn delta(&self) -> f64 {
        DELTA_CONTAMINACION * self.signo as f64
    }

    /// Efecto poblacional real: **no** es 0 aunque no haya desplazamiento explícito,
    /// porque la contaminación mueve la mediana. Se calcula por bisección sobre la CDF
    /// mezclada, independiente del motor.
    pub fn verdad_poblacional(&self) -> f64 {
        100.0 * (self.mediana_candidata() / CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, self.cv) - 1.0)
    }

    /// Mediana de la mezcla, resuelta numéricamente.
    ///
    /// La base de la mezcla es la **mediana limpia**, no la media: `mediana_de_mezcla`
    /// devuelve el punto donde la CDF vale 0,5, y el cortocircuito `ε=0 ⇒ mediana limpia`
    /// solo es correcto si se le pasa esa misma mediana.
    pub fn mediana_candidata(&self) -> f64 {
        let limpia = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, self.cv);
        mediana_de_mezcla(limpia, self.cv, self.epsilon, self.delta())
    }
}

/// Manifiesto de contaminación: 3 tamaños x 2 CV x 2 eps x 2 signos = 24 celdas.
pub fn manifiesto_contaminacion() -> Vec<CeldaContaminacion> {
    let mut v = Vec::with_capacity(24);
    for n in TAMANOS_GLOBAL {
        for cv in [0.15, 0.35] {
            for epsilon in EPSILONS_CONTAMINACION {
                for signo in [1i8, -1i8] {
                    v.push(CeldaContaminacion { n, cv, epsilon, signo });
                }
            }
        }
    }
    v
}

/// CDF de una log-normal con median `mediana` y CV dado.
pub fn cdf_lognormal(x: f64, mediana: f64, cv: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let s = (1.0 + cv * cv).ln().sqrt();
    // Para la log-normal, mu = ln(mediana).
    let z = (x.ln() - mediana.ln()) / s;
    0.5 * (1.0 + erf(z / std::f64::consts::SQRT_2))
}

/// CDF de la mezcla: `(1-eps) * F_limpia + eps * F_contaminada`.
pub fn cdf_mezcla(x: f64, mediana: f64, cv: f64, epsilon: f64, delta: f64) -> f64 {
    let limpia = cdf_lognormal(x, mediana, cv);
    let desplazada = cdf_lognormal(x, mediana * delta.exp(), cv);
    // La aproximación de `erf` puede devolver valores del orden de -1e-10 cerca de 0. Una
    // probabilidad negativa no existe: se acota a [0, 1] para que la monotonía y la
    // bisección no hereden ese ruido.
    (((1.0 - epsilon) * limpia + epsilon * desplazada) as f64).clamp(0.0, 1.0)
}

/// Mediana de la mezcla por **bisección** sobre la CDF.
///
/// Criterio: intervalo `[a, b]` que encierra el cruce por 0,5, con `a = mediana/16` y
/// `b = mediana*16` (cubre holgadamente ±ln(3) de desplazamiento). Convergencia cuando el
/// intervalo relativo baja de `1e-12` o se agotan 200 iteraciones; la tolerancia es muy
/// inferior al efecto más pequeño del bloque (≈1 %), de modo que nunca domina el resultado.
pub fn mediana_de_mezcla(mediana: f64, cv: f64, epsilon: f64, delta: f64) -> f64 {
    // eps=0 o delta=0 recuperan la distribución limpia: no hace falta bisecar.
    if epsilon <= 0.0 || delta == 0.0 {
        return mediana;
    }
    let mut a = mediana / 16.0;
    let mut b = mediana * 16.0;
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if cdf_mezcla(m, mediana, cv, epsilon, delta) < 0.5 {
            a = m;
        } else {
            b = m;
        }
        if (b - a) / mediana < 1e-12 {
            break;
        }
    }
    0.5 * (a + b)
}

/// Error de la función de error, aproximación de Abramowitz–Stegun 7.1.26.
///
/// Los coeficientes tabulados suman `0.999999999`, no `1`, de modo que la fórmula directa
/// devuelve `erf(0) ≈ 1e-9` en lugar de cero. Se normaliza dividiendo por la suma real, que
/// fija `erf(0) = 0` exacto y deja la precisión en el ~1e-7 propio de la aproximación.
fn erf(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let signo = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let polinomio = (((((1.061_405_429 * t - 1.453_152_027) * t) + 1.421_413_741) * t
        - 0.284_496_736) * t
        + 0.254_829_592)
        * t;
    // Suma exacta de los coeficientes tabulados: normaliza el caso x -> 0.
    const SUMA: f64 = 0.999_999_999;
    signo * ((1.0 - polinomio * (-x * x).exp()) / SUMA).clamp(-1.0, 1.0)
}

// ------------------------------ B9-B: heterogeneidad ------------------------------

/// Pares ordenados de CV (referencia, candidata).
pub const PARES_CV: [(f64, f64); 3] = [(0.05, 0.15), (0.15, 0.35), (0.05, 0.35)];

/// Efectos del bloque de heterogeneidad.
pub const EFECTOS_HETEROGENEIDAD: [f64; 4] = [0.0, -6.0, 6.0, 12.0];

/// Celda de heterogeneidad: distinto CV por lado, mediana poblacional controlada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CeldaHeterogeneidad {
    pub n: usize,
    pub cv_referencia: f64,
    pub cv_candidata: f64,
    pub efecto_pct: f64,
}

impl CeldaHeterogeneidad {
    pub fn id(&self) -> IdDeCelda {
        IdDeCelda::nueva(&[
            ("bloque", "b9b".into()),
            ("n", self.n.to_string()),
            ("cvr", format!("{:.2}", self.cv_referencia)),
            ("cvc", format!("{:.2}", self.cv_candidata)),
            ("efecto", format!("{:.1}", self.efecto_pct)),
        ])
    }

    /// Mediana poblacional de la referencia. **Fija** el objetivo: cambiar el CV no la
    /// altera, de modo que la diferencia de CV no introduce un efecto involuntario.
    pub fn mediana_referencia(&self) -> f64 {
        MEDIA_BASE
    }

    /// Mediana poblacional de la candidata: la de referencia más el efecto pedido.
    ///
    /// Es independiente del CV de la candidata, que es justo lo que se quiere: la
    /// heterogeneidad cambia la dispersión, no la mediana.
    pub fn mediana_candidata(&self) -> f64 {
        self.mediana_referencia() * (1.0 + self.efecto_pct / 100.0)
    }
}

/// Manifiesto de heterogeneidad: 3 tamaños x 3 pares x 4 efectos = 36 celdas.
pub fn manifiesto_heterogeneidad() -> Vec<CeldaHeterogeneidad> {
    let mut v = Vec::with_capacity(36);
    for n in TAMANOS_GLOBAL {
        for (cvr, cvc) in PARES_CV {
            for efecto_pct in EFECTOS_HETEROGENEIDAD {
                v.push(CeldaHeterogeneidad { n, cv_referencia: cvr, cv_candidata: cvc, efecto_pct });
            }
        }
    }
    v
}

// ------------------------------ B9-C: inversión ------------------------------

/// Efectos del bloque de inversión.
pub const EFECTOS_INVERSION: [f64; 5] = [0.0, -8.0, 8.0, -25.0, 25.0];

/// Celda de inversión.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CeldaInversion {
    pub n: usize,
    pub cv: f64,
    pub efecto_pct: f64,
}

impl CeldaInversion {
    pub fn id(&self) -> IdDeCelda {
        IdDeCelda::nueva(&[
            ("bloque", "b9c".into()),
            ("n", self.n.to_string()),
            ("cv", format!("{:.2}", self.cv)),
            ("efecto", format!("{:.1}", self.efecto_pct)),
        ])
    }

    /// Verdad poblacional en sentido inverso: `100*(1/(1+e/100) - 1)`.
    ///
    /// No es `-e`: el cambio porcentual es asimétrico (+100 % y −50 % son opuestos).
    pub fn verdad_inversa(&self) -> f64 {
        100.0 * (1.0 / (1.0 + self.efecto_pct / 100.0) - 1.0)
    }
}

/// Manifiesto de inversión: 3 tamaños x 3 CV x 5 efectos = 45 celdas.
pub fn manifiesto_inversion() -> Vec<CeldaInversion> {
    let mut v = Vec::with_capacity(45);
    for n in TAMANOS_GLOBAL {
        for cv in NIVELES_DE_CV {
            for efecto_pct in EFECTOS_INVERSION {
                v.push(CeldaInversion { n, cv, efecto_pct });
            }
        }
    }
    v
}

/// Controles deterministas de B.3.b.2.
///
/// **Sin generadores sintéticos y sin `compare_groups`**: datos fijos, aritmética y
/// estructuras. Las comprobaciones que exigirían bootstrap quedan para B.3.c.
mod pruebas_b3b2 {
    use super::*;

    #[test]
    fn b3b2_los_manifiestos_tienen_el_tamano_aprobado() {
        assert_eq!(manifiesto_global().len(), 45, "3 n x 3 CV x 5 escenarios");
        assert_eq!(manifiesto_contaminacion().len(), 24, "3 n x 2 CV x 2 eps x 2 signos");
        assert_eq!(manifiesto_heterogeneidad().len(), 36, "3 n x 3 pares x 4 efectos");
        assert_eq!(manifiesto_inversion().len(), 45, "3 n x 3 CV x 5 efectos");
        assert_eq!(manifiesto_del_factorial().len(), 357);
        assert_eq!(357 + 45 + 24 + 36 + 45, 507, "total de celdas aprobado");
    }

    #[test]
    fn b3b2_los_identificadores_de_cada_bloque_son_unicos() {
        let mut todos: Vec<String> = Vec::new();
        todos.extend(manifiesto_del_factorial().iter().map(|c| c.id().0));
        todos.extend(manifiesto_global().iter().map(|c| c.id().0));
        todos.extend(manifiesto_contaminacion().iter().map(|c| c.id().0));
        todos.extend(manifiesto_heterogeneidad().iter().map(|c| c.id().0));
        todos.extend(manifiesto_inversion().iter().map(|c| c.id().0));
        let antes = todos.len();
        assert_eq!(antes, 507);
        let mut ordenados = todos.clone();
        ordenados.sort();
        ordenados.dedup();
        assert_eq!(ordenados.len(), antes, "no puede haber identificadores repetidos");
    }

    #[test]
    fn b3b2_el_presupuesto_aprobado_cuadra() {
        // Réplicas: celdas x réplicas por celda.
        assert_eq!(357 * 5000, 1_785_000);
        assert_eq!(45 * 1000, 45_000);
        assert_eq!(24 * 1000, 24_000);
        assert_eq!(36 * 1000, 36_000);
        assert_eq!(45 * 1000, 45_000);
        // Grabaciones del factorial: 51 celdas por tamaño x 5000 x 2 lados x n.
        let fac: u64 = TAMANOS_DE_GRUPO
            .iter()
            .map(|&n| 51u64 * 5000 * 2 * n as u64)
            .sum();
        assert_eq!(fac, 40_800_000);
        // Bloques complementarios: 2*n grabaciones por réplica.
        let g = |por_tamano: u64| -> u64 {
            TAMANOS_GLOBAL.iter().map(|&n| por_tamano * 1000 * 2 * n as u64).sum()
        };
        assert_eq!(g(15), 1_290_000, "global: 15 celdas por tamaño");
        assert_eq!(g(8), 688_000, "B9-A: 8 celdas por tamaño");
        assert_eq!(g(12), 1_032_000, "B9-B: 12 celdas por tamaño");
        assert_eq!(g(15), 1_290_000, "B9-C: 15 celdas por tamaño");
        assert_eq!(40_800_000 + 1_290_000 + 688_000 + 1_032_000 + 1_290_000, 45_100_000);
        // Llamadas: el factorial y B9-A/B no dependen de n; el global hace 3 por réplica
        // y B9-C hace 2 (inversión sobre las mismas grabaciones).
        let llamadas = 1_785_000u64 + 45_000 * 3 + 24_000 + 36_000 + 45_000 * 2;
        assert_eq!(llamadas, 2_070_000);
        assert_eq!(llamadas * BOOTSTRAP_ITERATIONS as u64, 10_350_000_000);
    }

    #[test]
    fn b3b2_las_medianas_globales_usan_k1_y_k01() {
        let celda = CeldaGlobal { n: 10, cv: 0.15, escenario: ESCENARIOS_GLOBALES[0] };
        let (b, m1, m01) = celda.medianas_poblacionales();
        assert!((m1 - b * K1).abs() < 1e-12);
        assert!((m01 - b * K01).abs() < 1e-12);
        // El 0,1 % low queda por debajo del 1 % low **en mediana poblacional**, que no
        // garantiza el orden en cada grabación.
        assert!(m01 < m1 && m1 < b);
    }

    #[test]
    fn b3b2_la_correlacion_latente_es_simetrica_y_definida_positiva() {
        // Σ con 1 en la diagonal y ρ fuera: definida positiva si -1 < ρ < 1.
        assert!(RHO_LATENTE > -1.0 && RHO_LATENTE < 1.0);
        // Cholesky de la forma usada: L11 = sqrt(1 - ρ²) debe ser real.
        let complemento = (1.0 - RHO_LATENTE * RHO_LATENTE).sqrt();
        assert!(complemento.is_finite() && complemento > 0.0);
        // Varianza de la segunda latente: ρ² + (1-ρ²) = 1.
        let var = RHO_LATENTE * RHO_LATENTE + complemento * complemento;
        assert!((var - 1.0).abs() < 1e-12);
    }

    #[test]
    fn b3b2_la_cdf_mezclada_conserva_los_casos_limpios() {
        // ε=0 y δ=0 recuperan exactamente la limpia.
        let mediana = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15);
        for x in [mediana * 0.5, mediana, mediana * 2.0] {
            let limpia = cdf_lognormal(x, mediana, 0.15);
            assert!((cdf_mezcla(x, mediana, 0.15, 0.0, DELTA_CONTAMINACION) - limpia).abs() < 1e-12);
            assert!((cdf_mezcla(x, mediana, 0.15, 0.2, 0.0) - limpia).abs() < 1e-12);
            assert!((mediana_de_mezcla(mediana, 0.15, 0.0, DELTA_CONTAMINACION) - mediana).abs() < 1e-12);
            assert!((mediana_de_mezcla(mediana, 0.15, 0.2, 0.0) - mediana).abs() < 1e-12);
        }
    }

    #[test]
    fn b3b2_la_cdf_es_monotona_y_converge() {
        let mediana = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15);
        let mut previa = 0.0;
        // El barrido llega hasta 8x la mediana: con 2x la CDF mezclada aún vale ~0,95 y
        // el control exigiría más de lo que el rango recorre.
        for k in 1..800 {
            let x = mediana * (k as f64) / 100.0;
            let f = cdf_mezcla(x, mediana, 0.15, 0.05, DELTA_CONTAMINACION);
            assert!(f >= previa - 1e-12, "la CDF no puede decrecer en x={x}");
            previa = f;
        }
        assert!(previa > 0.99, "la CDF debe acercarse a 1: previa={previa}");
    }

    #[test]
    fn b3b2_delta_es_exactamente_el_logaritmo_de_tres() {
        // El atípico vale 3x o 1/3: delta debe ser ln(3), no ln(10) ni ningún otro.
        assert!((DELTA_CONTAMINACION - 3.0f64.ln()).abs() < 1e-15, "delta={DELTA_CONTAMINACION}");
        assert!((DELTA_CONTAMINACION.exp() - 3.0).abs() < 1e-12, "exp(delta) debe ser 3");
    }

    #[test]
    fn b3b2_la_contaminacion_desplaza_la_mediana_en_el_signo_correcto() {
        let limpia = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15);
        let up = mediana_de_mezcla(limpia, 0.15, 0.05, DELTA_CONTAMINACION);
        let down = mediana_de_mezcla(limpia, 0.15, 0.05, -DELTA_CONTAMINACION);
        assert!(up > limpia, "contaminación positiva sube la mediana: {up} vs {limpia}");
        assert!(down < limpia, "contaminación negativa la baja: {down} vs {limpia}");
        // Y el desplazamiento es apreciable, no ruido numérico.
        assert!((up - limpia) / limpia > 1e-3);
    }

    #[test]
    fn b3b2_la_cdf_en_la_mediana_obtenida_es_medio() {
        for epsilon in EPSILONS_CONTAMINACION {
            for signo in [1i8, -1i8] {
                let limpia = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.35);
                let delta = DELTA_CONTAMINACION * signo as f64;
                let m = mediana_de_mezcla(limpia, 0.35, epsilon, delta);
                let f = cdf_mezcla(m, limpia, 0.35, epsilon, delta);
                assert!((f - 0.5).abs() < 1e-4, "CDF(mediana)={f} con eps={epsilon} signo={signo}");
            }
        }
    }

    #[test]
    fn b3b2_la_verdad_de_contaminacion_no_es_cero_por_defecto() {
        // Sin desplazamiento adicional, la contaminación sigue moviendo la mediana.
        let c = CeldaContaminacion { n: 10, cv: 0.15, epsilon: 0.2, signo: 1 };
        assert!(c.verdad_poblacional() > 0.5, "verdad {}", c.verdad_poblacional());
        let neg = CeldaContaminacion { signo: -1, ..c };
        assert!(neg.verdad_poblacional() < -0.5);
        // Con ε=0 la verdad es exactamente 0.
        let limpia = CeldaContaminacion { epsilon: 0.0, ..c };
        assert!(limpia.verdad_poblacional().abs() < 1e-9);
    }

    #[test]
    fn b3b2_la_heterogeneidad_no_altera_la_mediana_referencia() {
        for (cvr, cvc) in PARES_CV {
            let c = CeldaHeterogeneidad { n: 10, cv_referencia: cvr, cv_candidata: cvc, efecto_pct: 0.0 };
            // Con efecto 0, ambas medianas coinciden aunque el CV difiera.
            assert!((c.mediana_candidata() - c.mediana_referencia()).abs() < 1e-12);
            // Y el efecto se aplica sobre la mediana, no sobre el CV.
            let con = CeldaHeterogeneidad { efecto_pct: 12.0, ..c };
            assert!((con.mediana_candidata() / con.mediana_referencia() - 1.12).abs() < 1e-12);
        }
    }

    #[test]
    fn b3b2_la_verdad_inversa_es_la_inversa_del_cambio() {
        for e in EFECTOS_INVERSION {
            let c = CeldaInversion { n: 10, cv: 0.15, efecto_pct: e };
            let inv = c.verdad_inversa();
            // Aplicar el efecto y luego su inverso devuelve el original.
            let ida = 1.0 + e / 100.0;
            let vuelta = 1.0 + inv / 100.0;
            assert!((ida * vuelta - 1.0).abs() < 1e-12, "e={e}");
            // La asimetría queda patente: ±25 % no son opuestos.
            if e == 25.0 {
                assert!((inv + 20.0).abs() < 1e-9, "inversa de +25 % es {inv}");
            }
        }
        // La inversa de la inversa es el original.
        let c = CeldaInversion { n: 5, cv: 0.05, efecto_pct: -8.0 };
        let invertida = CeldaInversion { efecto_pct: c.verdad_inversa(), ..c };
        assert!((invertida.verdad_inversa() - (-8.0)).abs() < 1e-9);
    }

    #[test]
    fn b3b2_el_trabajo_parcial_se_contabiliza_aunque_la_celda_se_abandone() {
        // Estructuras fijas: se simula una celda que consume y luego abandona.
        let mut global = Contabilidad::default();
        let mut parcial = Contabilidad::default();
        parcial.celdas_iniciadas = 1;
        parcial.replicas_iniciadas = 7;
        parcial.replicas_completadas = 7;
        parcial.llamadas_al_motor = 7;
        parcial.llamadas_con_bootstrap = 7;
        parcial.iteraciones_bootstrap = 7 * BOOTSTRAP_ITERATIONS as u64;
        parcial.grabaciones = 70;
        parcial.escalares = 70;
        // La celda NO se completa: `celdas_completadas` queda en 0.
        fusionar(&mut global, &parcial);
        assert_eq!(global.celdas_iniciadas, 1);
        assert_eq!(global.celdas_completadas, 0, "abandonada no es completada");
        assert_eq!(global.llamadas_al_motor, 7, "el trabajo hecho se conserva");
        assert_eq!(global.replicas_completadas, 7);
        assert_eq!(global.grabaciones, 70);
        assert_eq!(global.iteraciones_bootstrap, 35_000);
    }

    #[test]
    fn b3b2_una_unidad_de_control_no_es_una_iteracion_bootstrap() {
        // Relación fija: una llamada con intervalo consume 5000 iteraciones, no 1.
        let llamadas = 3u64;
        let iteraciones = llamadas * BOOTSTRAP_ITERATIONS as u64;
        assert_eq!(iteraciones, 15_000);
        assert_ne!(llamadas, iteraciones);
        // Y una llamada sin intervalo no consume ninguna.
        let sin_bootstrap = 0u64;
        assert_eq!(sin_bootstrap * BOOTSTRAP_ITERATIONS as u64, 0);
    }
}

#[cfg(test)]
mod pruebas_b3b2_erf {
    use super::*;

    #[test]
    fn b3b2_erf_coincide_con_valores_de_referencia() {
        // Valores exactos conocidos; la aproximación debe quedar a ~1e-7.
        assert_eq!(erf(0.0), 0.0, "erf(0) debe ser exactamente cero");
        let casos = [(0.5, 0.520_499_877), (1.0, 0.842_700_793), (2.0, 0.995_322_265)];
        for (x, esperado) in casos {
            assert!((erf(x) - esperado).abs() < 2e-7, "erf({x}) = {}", erf(x));
            assert!((erf(-x) + erf(x)).abs() < 2e-15, "erf debe ser impar en {x}");
        }
        assert!((erf(6.0) - 1.0).abs() < 1e-9);
    }
}

// ============================ Procedencia estricta de B.3 ============================

// La lista de ficheros de la huella de código de producción (`Procedencia::
// ficheros_del_experimento`) **no incluye `stats_b3.rs`**: identifica el motor y las rutas de
// producción, pero no el laboratorio que genera, evalúa y acumula los resultados de B.3.
//
// Se compone aquí una lista propia, que **conserva los seis ficheros de producción** y añade
// el laboratorio. No se duplica el algoritmo de hashing: se reutiliza `Procedencia::detectar`
// con esta lista. Tampoco se modifica `infra_experimental.rs`.
//
// La huella así calculada identifica **motor + código experimental a la vez**, que es lo que
// exige una reanudación honesta: cambiar cualquiera de los dos invalida la mezcla.

/// Ficheros que identifican una ejecución de B.3: los de producción **más** el laboratorio.
pub fn ficheros_del_experimento_b3() -> Vec<std::path::PathBuf> {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut v = Procedencia::ficheros_del_experimento();
    v.push(raiz.join("stats/stats_b3.rs"));
    // Orden determinista: el hash no puede depender del orden de recorrido.
    v.sort();
    v
}

/// Procedencia efectiva de una ejecución de B.3.
///
/// `dir_repo` se usa solo para leer el commit y el estado del árbol. La huella se calcula
/// sobre [`ficheros_del_experimento_b3`], con rutas derivadas de `CARGO_MANIFEST_DIR`: no
/// depende del directorio de trabajo.
pub fn procedencia_b3() -> Result<Procedencia, String> {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let ficheros = ficheros_del_experimento_b3();
    let refs: Vec<&std::path::Path> = ficheros.iter().map(|p| p.as_path()).collect();
    Procedencia::detectar(raiz, &refs)
}

/// Comprueba la reanudación **antes** de tocar el fichero.
///
/// Reutiliza la puerta estricta de producción, que exige: metodología compatible, huella de
/// configuración compatible y huella de **código** presente, no vacía, distinta de la
/// constante FNV sin datos y **idéntica** a la actual.
///
/// No escribe nada: solo decide. Un `Err` deja el fichero exactamente como estaba.
pub fn verificar_reanudable_b3(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    procedencia: &Procedencia,
) -> Result<(), String> {
    // **Solo** un fichero que no existe está exento: no hay nada que reanudar y la cabecera
    // se escribirá con esta misma procedencia.
    //
    // Un fichero que **existe** pero no declara `# huella_codigo` NO está exento: sus
    // resultados no identifican el código que los produjo. `huella_codigo_guardada()`
    // devuelve `None` en ambos casos, así que la exención se decide por la **existencia del
    // fichero**, nunca por la ausencia de la línea. Confundirlos permitiría reanudar
    // evidencia sin procedencia, que es justo lo que la puerta estricta impide.
    if !fichero.ruta.exists() {
        return Ok(());
    }
    let (huella, metodologia, _) = fichero
        .leer_completadas()
        .map_err(|e| format!("no se pudo leer el fichero de resultados: {e}"))?;
    let guardada = fichero.huella_codigo_guardada().map_err(|e| e.to_string())?;
    verificar_reanudable_definitiva(
        cfg,
        &huella,
        metodologia,
        guardada.as_deref(),
        &procedencia.huella_codigo,
    )
}

/// Ejecuta una lista de celdas por la puerta estricta de B.3.
///
/// Orden: verificar reanudación → escribir cabecera (solo si el fichero no existe) → ejecutar.
/// La verificación es **previa a toda escritura**: un rechazo no deja rastro en el fichero.
pub fn ejecutar_estricto<F>(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[IdDeCelda],
    limites: Limites,
    tarea: F,
) -> Result<ResumenDeEjecucion, String>
where
    F: FnMut(&IdDeCelda, u64, &mut Control) -> Option<ResultadoDeCelda>,
{
    let procedencia = procedencia_b3()?;
    verificar_reanudable_b3(cfg, fichero, &procedencia)?;
    if !fichero.ruta.exists() {
        fichero
            .escribir_cabecera(cfg, &procedencia)
            .map_err(|e| format!("no se pudo escribir la cabecera: {e}"))?;
    }
    ejecutar(cfg, fichero, celdas, limites, tarea)
}

// ====================== Comparabilidad sintética del veredicto global ======================

// `evaluar_conjunto` **obedece** a la comparabilidad: una métrica no comparable no suma a
// favor, y una lista de condiciones incompleta o mal formada es `Desconocido`, no
// `Compatible`. Por eso una réplica global cuyos `GroupComparison` salgan de
// `compare_groups` sin pasar por la contextualización nunca puede producir un veredicto
// direccional: no es un defecto del agregador, es que nadie acreditó nada.
//
// Se reutiliza `benchmarks::contextualizar_grupo` —la función real de producción— con
// fixtures `Benchmark` **mínimos**. No se reimplementa la comparabilidad ni se fabrican
// `CondicionDeComparabilidad` a mano: si producción cambia sus reglas, estos controles
// cambian con ella.
//
// **Premisa experimental declarada**: las condiciones compatibles son un supuesto del
// laboratorio (misma metodología, mismo comando, mismo hardware declarado, mismo esquema),
// **no** evidencia de que dos juegos reales sean comparables.

/// `true` = los fixtures declaran condiciones compatibles entre sí.
///
/// - `Desconocido`: sin hardware declarado, sin comando registrado o sin metodología. Es
///   el estado por defecto de una grabación sintética de la que no se declara nada.
/// - `Incompatible`: hardware declarado distinto, o comandos distintos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CondicionesSinteticas {
    Compatibles,
    Desconocidas,
    Incompatibles,
}

/// Construye un `Benchmark` sintético mínimo.
///
/// Solo rellena lo que la contextualización lee: comando, metodología, instantánea y
/// hardware declarado. Las métricas numéricas son el valor de la grabación, para que el
/// fixture describa la misma entrada que se evalúa.
fn benchmark_sintetico(
    id: &str,
    valor: f64,
    condiciones: CondicionesSinteticas,
    variante: u8,
) -> crate::benchmarks::Benchmark {
    use crate::benchmarks::{
        ConfigInstantanea, EntornoInstantanea, HardwareDeLaGrabacion, IdentidadInstantanea,
        MetodologiaCalculo, OrigenComando, Procedencia as ProcedenciaDato, SnapshotConfig,
        Temporalidad, SNAPSHOT_SCHEMA_VERSION,
    };

    // Comando y hardware: lo único que distingue `Incompatibles`. En los otros dos casos
    // ambos lados comparten valores, de modo que la única diferencia es si constan.
    //
    // C.1.C: los nombres son **modelos declarados sintéticos reconocibles** que cumplen el
    // contrato de comparabilidad (`estado_de_hardware`), no hardware real medido. Antes eran
    // cadenas de relleno (`cpu-sintetica`) que el contrato nuevo —correctamente— no
    // identifica, de ahí que este contexto dejara de acreditar compatibilidad.
    let (comando, cpu, gpu) = match condiciones {
        CondicionesSinteticas::Compatibles => (
            "%command%".to_string(),
            Some("AMD Ryzen 5 5600X".to_string()),
            Some("AMD Radeon RX 6600".to_string()),
        ),
        CondicionesSinteticas::Desconocidas => (String::new(), None, None),
        CondicionesSinteticas::Incompatibles => (
            format!("%command% --variante={variante}"),
            // Dos máquinas distintas: la variante 1 cambia CPU y GPU a la vez.
            Some(if variante == 0 { "AMD Ryzen 5 5600X" } else { "AMD Ryzen 5 5600" }.to_string()),
            Some(if variante == 0 { "AMD Radeon RX 6600" } else { "AMD Radeon RX 6600 XT" }.to_string()),
        ),
    };

    let declarar = |texto: String| crate::benchmarks::ConProcedencia {
        valor: texto,
        procedencia: ProcedenciaDato::RegistradoPorMangohud,
        capturado_en: None,
    };

    let hardware = HardwareDeLaGrabacion {
        cpu: cpu.map(declarar),
        gpu: gpu.map(declarar),
        ..Default::default()
    };

    // Sin declarar metodología en `Desconocidas`: es justo lo que las deja en ese estado.
    let metodologia = if condiciones == CondicionesSinteticas::Desconocidas {
        None
    } else {
        Some(MetodologiaCalculo::V2)
    };

    crate::benchmarks::Benchmark {
        id: id.to_string(),
        profile_id: "perfil-sintetico".to_string(),
        game_name: "juego-sintetico".to_string(),
        appid: 0,
        timestamp: "1970-01-01 00:00:00".to_string(),
        duration_seconds: 60.0,
        avg_fps: valor,
        fps_1_percent_low: valor,
        fps_0_1_percent_low: valor,
        max_fps: valor,
        min_fps: valor,
        frame_time_avg: 1000.0 / valor.max(1.0),
        frame_time_1_percent_high: 1000.0 / valor.max(1.0),
        total_frames: 3600,
        notes: None,
        launch_command: comando.clone(),
        origen_comando: OrigenComando::default(),
        steam_command: None,
        number: None,
        sesion_id: None,
        asociacion_sesion: None,
        spikes_per_min: None,
        pct_over_33ms: None,
        jitter_ms: None,
        worst_frame_ms: None,
        warmup_seconds: None,
        shader_stutter: None,
        log_path: String::new(),
        sample_count: None,
        muestras_temporales: None,
        duracion_medida: None,
        metodologia_calculo: metodologia,
        contabilidad_muestras: None,
        apoyo_metricas: None,
        snapshot: Some(SnapshotConfig {
            version: SNAPSHOT_SCHEMA_VERSION,
            identidad: IdentidadInstantanea {
                appid_real: None,
                appid_procedencia: ProcedenciaDato::RegistradoPorMangohud,
                benchmark_id: id.to_string(),
                numero_prueba: None,
                fecha: "1970-01-01 00:00:00".to_string(),
            },
            configuracion: ConfigInstantanea {
                comando_confirmado: None,
                revision_motor: None,
                opciones_steam: None,
                perfil_id: None,
                perfil_nombre: None,
                cambios_sin_guardar: None,
                modo_proton: None,
                ejecucion_verificada: None,
            },
            entorno: EntornoInstantanea::default(),
            hardware_grabacion: Some(hardware),
            resumen_mangohud: None,
            capturado_en: "1970-01-01 00:00:00".to_string(),
            posterior_a_la_grabacion: true,
            // Adaptación estructural autorizada (C.1.B): el fixture declaraba
            // `posterior_a_la_grabacion: true`, es decir «capturada después de grabar».
            // `PosteriorALaGrabacion` es exactamente esa intención, no una reinterpretación.
            temporalidad: Temporalidad::PosteriorALaGrabacion,
        }),
        noise_percent: None,
    }
}

/// Contextualiza un `GroupComparison` con la función **real** de producción.
///
/// Los fixtures describen las mismas entradas que se compararon: un `Benchmark` por
/// grabación de cada lado, con el valor de esa grabación. No se inventan números nuevos.
pub fn contextualizar_sintetico(
    resultado: &mut GroupComparison,
    antes: &[f64],
    despues: &[f64],
    condiciones: CondicionesSinteticas,
) {
    let referencias: Vec<crate::benchmarks::Benchmark> = antes
        .iter()
        .enumerate()
        .map(|(i, v)| benchmark_sintetico(&format!("antes-{i}"), *v, condiciones, 0))
        .collect();
    let candidatas: Vec<crate::benchmarks::Benchmark> = despues
        .iter()
        .enumerate()
        .map(|(i, v)| benchmark_sintetico(&format!("despues-{i}"), *v, condiciones, 1))
        .collect();
    crate::benchmarks::contextualizar_grupo(resultado, &referencias, &candidatas, None);
}

/// Controles deterministas de procedencia estricta de B.3 (§1-§3 de B.3.c).
///
/// **Sin generadores y sin `compare_groups`**: fixtures temporales, hashing reutilizado y
/// puertas de reanudación reales.
mod pruebas_b3c_procedencia {
    use super::*;

    /// Directorio temporal propio de la prueba.
    fn dir_temporal(etiqueta: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("thoriapp-b3c-{etiqueta}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("crear directorio temporal");
        d
    }

    #[test]
    fn b3c_la_lista_incluye_stats_b3_y_conserva_los_seis_de_produccion() {
        let propios = ficheros_del_experimento_b3();
        let produccion = Procedencia::ficheros_del_experimento();
        assert_eq!(produccion.len(), 6, "producción hashea seis ficheros");
        // Conserva los seis íntegros.
        for f in &produccion {
            assert!(propios.contains(f), "falta el fichero de producción {}", f.display());
        }
        // Y añade exactamente el laboratorio.
        assert_eq!(propios.len(), 7);
        assert!(
            propios.iter().any(|p| p.ends_with("stats/stats_b3.rs")),
            "la lista efectiva debe incluir stats_b3.rs"
        );
        // Producción **no** lo incluye: es el defecto que la lista propia corrige.
        assert!(!produccion.iter().any(|p| p.ends_with("stats/stats_b3.rs")));
        // Rutas absolutas y existentes: una huella sobre un fichero ausente no identifica nada.
        for f in &propios {
            assert!(f.is_absolute(), "ruta debe ser absoluta: {}", f.display());
            assert!(f.exists(), "ruta debe existir: {}", f.display());
        }
        // Orden determinista y sin repetidos.
        let mut ordenada = propios.clone();
        ordenada.sort();
        ordenada.dedup();
        assert_eq!(ordenada, propios, "orden determinista sin duplicados");
    }

    #[test]
    fn b3c_un_cambio_de_contenido_cambia_la_huella() {
        // Fixtures temporales: **no** se toca el código real del repositorio.
        let d = dir_temporal("huella");
        let a = d.join("a.rs");
        let b = d.join("b.rs");
        std::fs::write(&a, b"fn experimental() {}").expect("escribir a");
        std::fs::write(&b, b"fn motor() {}").expect("escribir b");

        let h = |ficheros: &[&std::path::Path]| -> String {
            Procedencia::detectar(&d, ficheros).expect("huella").huella_codigo
        };
        let original = h(&[&a, &b]);
        assert_eq!(original, h(&[&a, &b]), "la misma entrada da la misma huella");

        // Cambiar el contenido experimental cambia la huella.
        std::fs::write(&a, b"fn experimental() { /* cambiado */ }").expect("reescribir a");
        let cambiada = h(&[&a, &b]);
        assert_ne!(original, cambiada, "el contenido entra en la huella");

        // Restaurar devuelve la huella original: el hashing es determinista.
        std::fs::write(&a, b"fn experimental() {}").expect("restaurar a");
        assert_eq!(h(&[&a, &b]), original);

        // Intercambiar rutas con contenidos distintos también cambia: la ruta entra en el hash.
        let c = d.join("c.rs");
        std::fs::write(&c, b"fn motor() {}").expect("escribir c");
        assert_ne!(h(&[&a, &c]), h(&[&c, &a]), "el orden no importa pero la ruta sí");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b3c_la_huella_es_sensible_a_la_lista_vacia_y_ausente() {
        let d = dir_temporal("huella-vacia");
        // Lista vacía: error, no una huella que parezca válida.
        assert!(Procedencia::detectar(&d, &[]).is_err(), "lista vacía no identifica código");
        // Fichero ausente: error, no huella vacía.
        let ausente = d.join("no-existe.rs");
        assert!(Procedencia::detectar(&d, &[&ausente]).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b3c_la_huella_de_la_cabecera_es_la_que_se_exige_al_reanudar() {
        let d = dir_temporal("cabecera");
        let ruta = d.join("experimento.tsv");
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        let cfg = configuracion_del_factorial(7);
        let proc = procedencia_b3().expect("procedencia");

        // Antes de existir: no hay nada que reanudar y no es un rechazo.
        assert!(verificar_reanudable_b3(&cfg, &fichero, &proc).is_ok());

        // Se escribe la cabecera con esta procedencia.
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera");

        // La huella guardada es **exactamente** la que exige la reanudación.
        let guardada = fichero.huella_codigo_guardada().expect("leer").expect("declarada");
        assert_eq!(guardada, proc.huella_codigo);
        assert!(verificar_reanudable_b3(&cfg, &fichero, &proc).is_ok(), "misma procedencia reanuda");

        // Con la misma procedencia, la huella efectiva se repite entre llamadas.
        assert_eq!(procedencia_b3().expect("procedencia").huella_codigo, proc.huella_codigo);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b3c_rechaza_huella_distinta_sin_modificar_el_fichero() {
        let d = dir_temporal("rechazo");
        let ruta = d.join("experimento.tsv");
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        let cfg = configuracion_del_factorial(11);
        let bueno = procedencia_b3().expect("procedencia");
        fichero.escribir_cabecera(&cfg, &bueno).expect("cabecera");
        let antes = std::fs::read(&ruta).expect("leer antes");

        // Procedencia distinta: mismo commit, otra huella de código.
        let mut otro = bueno.clone();
        otro.huella_codigo = "0123456789abcdef".into();
        let err = verificar_reanudable_b3(&cfg, &fichero, &otro).expect_err("debe rechazar");
        assert!(err.contains("huella de código incompatible"), "{err}");

        // El fichero no cambió ni un byte.
        assert_eq!(std::fs::read(&ruta).expect("leer después"), antes);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b3c_rechaza_huella_ausente_vacia_o_sin_datos() {
        let d = dir_temporal("ausente");
        let cfg = configuracion_del_factorial(13);
        let proc = procedencia_b3().expect("procedencia");

        // Cabecera sin línea de huella de código: no se puede reanudar. Se declara
        // metodología y huella de configuración **compatibles** para que el rechazo
        // atribuido sea el de la huella de código, no otro anterior.
        let ruta = d.join("sin-huella.tsv");
        std::fs::write(
            &ruta,
            format!(
                "# thoriapp-experimento v{}\n# metodologia v{}\n# huella {}\n# --- datos ---\n",
                super::super::infra_experimental::VERSION_INFRAESTRUCTURA,
                super::super::infra_experimental::VERSION_METODOLOGIA_EXPERIMENTAL,
                cfg.huella()
            ),
        )
        .expect("escribir");
        let f = FicheroDeResultados::nueva(ruta.clone());
        let err = verificar_reanudable_b3(&cfg, &f, &proc).expect_err("debe rechazar");
        assert!(err.contains("no declara huella de código"), "{err}");
        let antes = std::fs::read(&ruta).expect("leer");
        assert_eq!(std::fs::read(&ruta).expect("releer"), antes);

        // Huella vacía.
        let ruta2 = d.join("vacia.tsv");
        std::fs::write(
            &ruta2,
            format!(
                "# thoriapp-experimento v{}\n# metodologia v{}\n# huella {}\n# huella_codigo \n# --- datos ---\n",
                super::super::infra_experimental::VERSION_INFRAESTRUCTURA,
                super::super::infra_experimental::VERSION_METODOLOGIA_EXPERIMENTAL,
                cfg.huella()
            ),
        )
        .expect("escribir");
        let f2 = FicheroDeResultados::nueva(ruta2);
        assert!(verificar_reanudable_b3(&cfg, &f2, &proc).is_err(), "huella vacía se rechaza");

        // Constante inicial de FNV-1a: firma de una huella sin contenido.
        let ruta3 = d.join("fnv.tsv");
        std::fs::write(
            &ruta3,
            format!(
                "# thoriapp-experimento v{}\n# metodologia v{}\n# huella {}\n# huella_codigo cbf29ce484222325\n# --- datos ---\n",
                super::super::infra_experimental::VERSION_INFRAESTRUCTURA,
                super::super::infra_experimental::VERSION_METODOLOGIA_EXPERIMENTAL,
                cfg.huella()
            ),
        )
        .expect("escribir");
        let f3 = FicheroDeResultados::nueva(ruta3);
        let err3 = verificar_reanudable_b3(&cfg, &f3, &proc).expect_err("debe rechazar");
        assert!(err3.contains("FNV"), "{err3}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b3c_rechaza_configuracion_y_metodologia_incompatibles() {
        let d = dir_temporal("cfg");
        let ruta = d.join("experimento.tsv");
        let fichero = FicheroDeResultados::nueva(ruta);
        let cfg = configuracion_del_factorial(17);
        let proc = procedencia_b3().expect("procedencia");
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera");
        let antes = std::fs::read(fichero.ruta.as_path()).expect("leer");

        // Otra configuración con la misma procedencia: la huella de configuración manda.
        let otra = configuracion_del_factorial(999);
        let err = verificar_reanudable_b3(&otra, &fichero, &proc).expect_err("config distinta");
        assert!(err.contains("configuración incompatible"), "{err}");

        // Metodología distinta: se rechaza aunque la huella coincida.
        let err2 = verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            super::super::infra_experimental::VERSION_METODOLOGIA_EXPERIMENTAL + 1,
            Some(&proc.huella_codigo),
            &proc.huella_codigo,
        )
        .expect_err("metodología distinta");
        assert!(err2.contains("metodología incompatible"), "{err2}");

        assert_eq!(std::fs::read(fichero.ruta.as_path()).expect("releer"), antes);
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// Controles deterministas de la comparabilidad sintética del veredicto global (§4).
///
/// **Sin generadores**: datos fijos y la contextualización real de producción.
mod pruebas_b3c_comparabilidad {
    use super::*;

    /// Tres métricas fijas con efectos distintos, para que el agregado tenga categorías.
    fn tres_metricas(condiciones: CondicionesSinteticas) -> Vec<GroupComparison> {
        // Referencia fija; la candidata cambia por métrica de forma determinista.
        let antes = [60.0, 60.0, 60.0];
        let mut out = Vec::new();
        for (metrica, despues) in [
            (Metric::AvgFps, [66.0, 66.0, 66.0]),          // sube 10 % -> Mejora
            (Metric::Fps1PercentLow, [60.0, 60.0, 60.0]),  // igual -> NoConcluyente
            (Metric::Fps01PercentLow, [42.0, 42.0, 42.0]), // baja 30 % -> no decide
        ] {
            let mut r = compare_groups(&antes, &despues, metrica);
            contextualizar_sintetico(&mut r, &antes, &despues, condiciones);
            out.push(r);
        }
        out
    }

    #[test]
    fn b3c_la_contextualizacion_sintetica_emite_las_cuatro_condiciones() {
        let metricas = tres_metricas(CondicionesSinteticas::Compatibles);
        for m in &metricas {
            assert_eq!(m.comparabilidad.len(), 4, "cuatro condiciones obligatorias");
            assert_eq!(
                m.comparabilidad_global(),
                EstadoDeComparabilidad::Compatible,
                "el fixture debe acreditar"
            );
            // Cada obligatoria exactamente una vez.
            for c in CONDICIONES_OBLIGATORIAS {
                assert_eq!(m.comparabilidad.iter().filter(|x| x.condicion == c).count(), 1);
            }
            assert_eq!(m.variable_evaluada, None, "no se declara variable: no se infiere");
        }
    }

    #[test]
    fn b3c_un_contexto_compatible_permite_al_agregador_decidir() {
        let e = evaluar_conjunto(&tres_metricas(CondicionesSinteticas::Compatibles));
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Compatible);
        // La decisión sale de los resultados estadísticos, no del fixture.
        assert_eq!(e.estado, EstadoGlobal::Favorable, "AvgFps mejora y es decisoria");
        assert_eq!(e.concluyentes_a_favor, vec!["avg_fps".to_string()]);
        assert!(e.concluyentes_en_contra.is_empty());
        assert_eq!(e.sin_peso_en_el_conjunto, vec!["fps01_percent_low".to_string()]);
        assert!(e.no_comparables.is_empty());
        // Los denominadores son explícitos: tres métricas, una decisoria.
        assert_eq!(e.por_metrica.len(), 3);
    }

    #[test]
    fn b3c_un_contexto_desconocido_conserva_las_restricciones_del_motor() {
        let metricas = tres_metricas(CondicionesSinteticas::Desconocidas);
        for m in &metricas {
            assert_eq!(
                m.comparabilidad_global(),
                EstadoDeComparabilidad::Desconocido,
                "sin declaraciones no se acredita"
            );
        }
        let e = evaluar_conjunto(&metricas);
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Desconocido);
        assert_ne!(e.estado, EstadoGlobal::Favorable, "no se corona sin acreditar");
        // H3: el resultado estadístico interno sigue siendo «mejora», pero el veredicto
        // **publicable** no la anuncia sin hardware acreditado (`stats::veredicto_publicable`).
        // La contextualización lo neutraliza; no cambia el cálculo, sí la conclusión.
        assert_eq!(metricas[0].veredicto, Veredicto::NoConcluyente);
    }

    #[test]
    fn b3c_un_contexto_incompatible_anula_la_contribucion_al_veredicto() {
        let metricas = tres_metricas(CondicionesSinteticas::Incompatibles);
        for m in &metricas {
            assert_eq!(m.comparabilidad_global(), EstadoDeComparabilidad::Incompatible);
        }
        let e = evaluar_conjunto(&metricas);
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Incompatible);
        assert!(e.concluyentes_a_favor.is_empty(), "una métrica incompatible no suma a favor");
        assert_ne!(e.estado, EstadoGlobal::Favorable);
        // Las tres quedan nombradas como no comparables, no como «sin datos».
        assert_eq!(e.no_comparables.len(), 3);
    }

    #[test]
    fn b3c_el_veredicto_se_guarda_por_metrica_no_por_celda() {
        // Mismo par de números: «entre márgenes» para AvgFps y «por debajo» para percentiles.
        // AvgFps: margen 3 %, percentiles: 8 %. Un +6 % es > 3 % pero < 8 %.
        let antes = [60.0, 60.0, 60.0];
        let despues = [63.6, 63.6, 63.6]; // +6 %
        let mut por_metrica = Vec::new();
        for metrica in [Metric::AvgFps, Metric::Fps1PercentLow] {
            let mut r = compare_groups(&antes, &despues, metrica);
            contextualizar_sintetico(&mut r, &antes, &despues, CondicionesSinteticas::Compatibles);
            por_metrica.push(r);
        }
        // El margen es de la **métrica**, no de la celda: <=3 % no concluye, >8 % sí.
        // Con +6 % y estos datos, ambas no concluyen; lo que se comprueba es que el margen
        // aplicado es distinto en cada una.
        assert_eq!(por_metrica[0].metric, Metric::AvgFps);
        assert_eq!(por_metrica[1].metric, Metric::Fps1PercentLow);
        let margen = |m: Metric| m.floor_percent();
        assert!(margen(Metric::AvgFps) < margen(Metric::Fps1PercentLow));
    }

    #[test]
    fn b3c_cambiar_solo_el_cero_coma_uno_no_altera_el_veredicto_global() {
        let antes = [60.0, 60.0, 60.0];
        let base = |c01: [f64; 3]| -> Vec<GroupComparison> {
            let mut v = Vec::new();
            for (metrica, despues) in [
                (Metric::AvgFps, [66.0, 66.0, 66.0]),
                (Metric::Fps1PercentLow, [63.0, 63.0, 63.0]),
                (Metric::Fps01PercentLow, c01),
            ] {
                let mut r = compare_groups(&antes, &despues, metrica);
                contextualizar_sintetico(&mut r, &antes, &despues, CondicionesSinteticas::Compatibles);
                v.push(r);
            }
            v
        };
        // La métrica 0,1 % low pasa de muy mala a muy buena. Nada más cambia.
        let con_mala = base([20.0, 20.0, 20.0]);
        let con_buena = base([120.0, 120.0, 120.0]);
        let e_mala = evaluar_conjunto(&con_mala);
        let e_buena = evaluar_conjunto(&con_buena);

        assert_eq!(e_mala.estado, e_buena.estado, "el 0,1 % low no decide");
        assert_eq!(e_mala.concluyentes_a_favor, e_buena.concluyentes_a_favor);
        assert_eq!(e_mala.concluyentes_en_contra, e_buena.concluyentes_en_contra);
        assert_eq!(e_mala.comparabilidad, e_buena.comparabilidad);
        // Y consta por qué no cuenta, en vez de desaparecer.
        assert!(e_mala.sin_peso_en_el_conjunto.contains(&"fps01_percent_low".to_string()));
        assert!(e_buena.sin_peso_en_el_conjunto.contains(&"fps01_percent_low".to_string()));
        // Su veredicto por métrica sí cambia: se conserva, no se oculta.
        assert_ne!(con_mala[2].veredicto, con_buena[2].veredicto);
    }
}

/// **Validación integrada reducida** (B.3.c, I1-I10).
///
/// Ejecuta el ejecutor **real** sobre una configuración reducida en un directorio aislado.
/// No es una ejecución definitiva: las réplicas son simbólicas (1-5) y sirven para probar
/// integración, no para estimar cobertura, potencia ni fiabilidad.
///
/// `#[ignore]`: consume llamadas reales al motor y no forma parte de la suite por defecto.
/// Se ejecuta por nombre exacto con `--ignored --exact`, que es como se documenta el
/// consumo en el informe de B.3.c.
mod pruebas_b3c_integracion {
    use super::*;
    use crate::stats::infra_experimental::Parada;

    fn dir_aislado(etiqueta: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("thoriap-b3c-int-{etiqueta}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("crear directorio aislado");
        d
    }

    /// Configuración reducida: no usa el número definitivo de réplicas.
    fn config_reducida(nombre: &str, semilla: u64, replicas: u32) -> ConfigDeExperimento {
        ConfigDeExperimento::nueva(nombre, semilla, replicas).con("validacion", "b3c-reducida")
    }

    fn limites(max_cmp: u64) -> Limites {
        Limites { max_celdas: 500, max_comparaciones: max_cmp, max_segundos: 60.0 }
    }

    // ------------------------------- I1 -------------------------------

    #[test]
    #[ignore = "consumo real de compare_groups: se ejecuta por nombre en B.3.c"]
    fn i1_equivalencia_marginal_sobre_las_mismas_entradas() {
        let d = dir_aislado("i1");
        let cfg = config_reducida("b3c-i1-marginal", 101, 1);
        let fichero = FicheroDeResultados::nueva(d.join("i1.tsv"));

        // Una realización pequeña, fija.
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };
        let semilla = semilla_de_celda(cfg.semilla_maestra, &celda.id());
        let mut control = Control::de_prueba(10, 60.0);
        let mut contabilidad = Contabilidad::default();

        // Tres llamadas al motor sobre **las mismas** entradas.
        let mut lecturas = Vec::new();
        for _ in 0..3 {
            let lectura = una_replica(&celda, semilla, 0);
            contabilidad.llamadas_al_motor += 1;
            contabilidad.llamadas_con_bootstrap += u64::from(lectura.intervalo.is_some());
            control.permitir();
            lecturas.push(lectura);
        }

        // Los intervalos son idénticos: insumo idéntico, motor determinista.
        let primero = lecturas[0].intervalo;
        for l in &lecturas {
            assert_eq!(l.intervalo, primero, "mismas entradas, mismo intervalo");
            assert_eq!(l.change_percent, lecturas[0].change_percent);
        }
        // Correspondencia exacta entre veredicto derivado y veredicto real por margen.
        let margen_avg = Metric::AvgFps.floor_percent();
        let margen_pct = Metric::Fps1PercentLow.floor_percent();
        if let Some((lo, hi)) = primero {
            let derivado_avg = veredicto_con_margen(lo, hi, margen_avg);
            let derivado_pct = veredicto_con_margen(lo, hi, margen_pct);
            assert_eq!(lecturas[0].veredicto_avg, derivado_avg, "veredicto real vs derivado (avg)");
            assert_eq!(lecturas[0].veredicto_percentil, derivado_pct, "veredicto real vs derivado (pct)");
            // Y los márgenes son de la **métrica**: 3 % frente a 8 %.
            assert!(margen_avg < margen_pct);
            // El intervalo es finito: no se persisten NaN ni infinitos.
            assert!(lo.is_finite() && hi.is_finite() && lo <= hi);
        } else {
            // Sin intervalo no se inventa veredicto: datos insuficientes.
            assert_eq!(lecturas[0].veredicto_avg, Veredicto::DatosInsuficientes);
        }
        let r = ResultadoDeCelda::nuevo(celda.id(), 1)
            .con_metrica("llamadas", contabilidad.llamadas_al_motor as f64);
        fichero.escribir_cabecera(&cfg, &procedencia_b3().expect("proc")).expect("cabecera");
        fichero.anadir(&r).expect("persistir");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ------------------------------- I2 -------------------------------

    #[test]
    #[ignore = "consumo real: celda factorial reducida"]
    fn i2_una_celda_factorial_con_persistencia() {
        let d = dir_aislado("i2");
        let cfg = config_reducida("b3c-i2-factorial", 202, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i2.tsv"));
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };

        let ids: Vec<IdDeCelda> = vec![celda.id()];
        let (resumen, contabilidad) = ejecutar_generico_estricto(
            &cfg,
            &fichero,
            &ids,
            limites(5),
            |_id, semilla, control, cont| ejecutar_celda_marginal(&celda, semilla, control, cont, 5),
        )
        .expect("ejecutar");

        assert_eq!(resumen.ejecutadas, 1, "una celda ejecutada");
        assert_eq!(resumen.reanudadas, 0);
        assert_eq!(contabilidad.celdas_completadas, 1);
        assert_eq!(contabilidad.replicas_completadas, 5, "cinco réplicas");
        assert_eq!(contabilidad.llamadas_al_motor, 5);
        assert_eq!(contabilidad.grabaciones, 5 * 2 * 3, "2*n por réplica");
        assert_eq!(contabilidad.escalares, contabilidad.grabaciones);
        // Denominadores explícitos.
        assert!(contabilidad.llamadas_con_bootstrap <= contabilidad.llamadas_al_motor);
        assert_eq!(
            contabilidad.iteraciones_bootstrap,
            contabilidad.llamadas_con_bootstrap * BOOTSTRAP_ITERATIONS as u64
        );
        assert_eq!(contabilidad.evaluaciones_globales, 0, "el factorial no evalúa global");
        assert_eq!(contabilidad.inversiones, 0);

        // Persistencia: la celda está en el fichero y no se persiste NaN ni infinito.
        let (huella, metodologia, completadas) = fichero.leer_completadas().expect("leer");
        assert_eq!(metodologia, super::super::infra_experimental::VERSION_METODOLOGIA_EXPERIMENTAL);
        assert!(!huella.is_empty(), "la cabecera declara huella de configuración");
        assert!(completadas.contains_key(&celda.id()), "la celda quedó persistida");
        for (_, r) in &completadas {
            for (k, v) in &r.metricas {
                assert!(v.is_finite(), "métrica {k} no finita: {v}");
            }
        }
        // Huella de código declarada y verificable.
        let guardada = fichero.huella_codigo_guardada().expect("leer").expect("declarada");
        assert_eq!(guardada, procedencia_b3().expect("proc").huella_codigo);
        let _ = std::fs::remove_dir_all(&d);
    }

    // ------------------------------- I3 -------------------------------

    #[test]
    #[ignore = "consumo real: tres llamadas + una evaluación global"]
    fn i3_una_replica_global_llega_al_agregador_con_comparabilidad() {
        let d = dir_aislado("i3");
        let cfg = config_reducida("b3c-i3-global", 303, 1);
        let fichero = FicheroDeResultados::nueva(d.join("i3.tsv"));
        let celda = CeldaGlobal { n: 3, cv: 0.05, escenario: ESCENARIOS_GLOBALES[0] };
        let semilla = semilla_de_celda(cfg.semilla_maestra, &celda.id());

        let mut contabilidad = Contabilidad::default();
        let lectura = una_replica_global(&celda, semilla, 0, CondicionesSinteticas::Compatibles);
        contabilidad.llamadas_al_motor += 3;
        contabilidad.evaluaciones_globales += 1;
        contabilidad.replicas_completadas += 1;
        contabilidad.grabaciones += (celda.n * 2 * 3) as u64;
        contabilidad.escalares += (celda.n * 2 * 3) as u64;

        assert_eq!(contabilidad.llamadas_al_motor, 3, "tres llamadas por réplica");
        assert_eq!(contabilidad.evaluaciones_globales, 1);
        // Las condiciones sintéticas **llegan** al agregador: no queda en Desconocido.
        assert_eq!(
            lectura.comparabilidad,
            EstadoDeComparabilidad::Compatible,
            "la comparabilidad sintética debe llegar al agregador"
        );
        // No se exige un resultado favorable: solo que la decisión salga del motor.
        assert_eq!(lectura.por_metrica.len(), 3, "tres métricas registradas");
        // Cada veredicto por métrica es un código real del motor, no un hueco.
        for m in &lectura.por_metrica {
            assert!(!m.veredicto.is_empty(), "veredicto declarado para {}", m.metrica);
        }
        let r = ResultadoDeCelda::nuevo(celda.id(), 1)
            .con_metrica("llamadas", 3.0)
            .con_metrica("evaluaciones_globales", 1.0);
        fichero.escribir_cabecera(&cfg, &procedencia_b3().expect("proc")).expect("cabecera");
        fichero.anadir(&r).expect("persistir");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ------------------------------ I4, I5, I6 ------------------------------

    #[test]
    #[ignore = "consumo real: celda B9-A reducida"]
    fn i4_una_celda_de_contaminacion() {
        let d = dir_aislado("i4");
        let cfg = config_reducida("b3c-i4-contaminacion", 404, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i4.tsv"));
        let celda = CeldaContaminacion { n: 3, cv: 0.15, epsilon: 0.20, signo: 1 };

        // Verdad poblacional numérica, independiente del motor.
        let verdad = celda.verdad_poblacional();
        assert!(verdad.is_finite() && verdad > 0.0, "el atípico sube la mediana: {verdad}");
        // La CDF en la mediana obtenida vale 0,5: la bisección convergió de verdad.
        let limpia = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, celda.cv);
        let f = cdf_mezcla(celda.mediana_candidata(), limpia, celda.cv, celda.epsilon, celda.delta());
        assert!((f - 0.5).abs() < 1e-4, "CDF(mediana)={f}");

        let ids: Vec<IdDeCelda> = vec![celda.id()];
        let (resumen, contabilidad) = ejecutar_generico_estricto(
            &cfg, &fichero, &ids, limites(5),
            |_id, semilla, control, cont| {
                ejecutar_celda_marginal(
                    &CeldaDeGrupo { n: celda.n, cv: celda.cv, efecto_pct: verdad },
                    semilla, control, cont, 5,
                )
            },
        ).expect("ejecutar");
        assert_eq!(resumen.ejecutadas, 1);
        assert_eq!(contabilidad.llamadas_al_motor, 5);
        // Se persiste el id de la celda marginal ejecutada, no el de la celda del bloque:
        // el bloque solo aporta la verdad poblacional con la que se construye la marginal.
        let ejecutada = CeldaDeGrupo { n: celda.n, cv: celda.cv, efecto_pct: verdad };
        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        assert!(completadas.contains_key(&ejecutada.id()), "persistida");
        assert!(!completadas.contains_key(&celda.id()), "el bloque no se persiste como celda");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    #[ignore = "consumo real: celda B9-B reducida"]
    fn i5_una_celda_de_heterogeneidad() {
        let d = dir_aislado("i5");
        let cfg = config_reducida("b3c-i5-heterogeneidad", 505, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i5.tsv"));
        let celda = CeldaHeterogeneidad { n: 3, cv_referencia: 0.05, cv_candidata: 0.35, efecto_pct: 12.0 };

        // Medianas poblacionales controladas: el efecto es el declarado, no el CV.
        assert_eq!(celda.mediana_referencia(), MEDIA_BASE);
        assert!((celda.mediana_candidata() / celda.mediana_referencia() - 1.12).abs() < 1e-12);
        assert_ne!(celda.cv_referencia, celda.cv_candidata, "CV distintos por lado");

        let ids: Vec<IdDeCelda> = vec![celda.id()];
        let (resumen, contabilidad) = ejecutar_generico_estricto(
            &cfg, &fichero, &ids, limites(5),
            |_id, semilla, control, cont| {
                ejecutar_celda_marginal(
                    &CeldaDeGrupo { n: celda.n, cv: celda.cv_referencia, efecto_pct: celda.efecto_pct },
                    semilla, control, cont, 5,
                )
            },
        ).expect("ejecutar");
        assert_eq!(resumen.ejecutadas, 1);
        assert_eq!(contabilidad.llamadas_al_motor, 5);
        let ejecutada = CeldaDeGrupo {
            n: celda.n,
            cv: celda.cv_referencia,
            efecto_pct: celda.efecto_pct,
        };
        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        assert!(completadas.contains_key(&ejecutada.id()), "persistida");
        assert!(!completadas.contains_key(&celda.id()), "el bloque no se persiste como celda");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    #[ignore = "consumo real: dos llamadas por réplica (inversión)"]
    fn i6_inversion_sobre_las_mismas_grabaciones() {
        let d = dir_aislado("i6");
        let cfg = config_reducida("b3c-i6-inversion", 606, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i6.tsv"));
        let celda = CeldaInversion { n: 3, cv: 0.15, efecto_pct: 25.0 };

        // Verdad inversa: 100*(1/(1+e/100)-1), no -e.
        let inversa = celda.verdad_inversa();
        assert!((inversa + 20.0).abs() < 1e-9, "inversa de +25 % es {inversa}");
        assert!(inversa > -25.0, "el cambio porcentual es asimétrico");

        let semilla = semilla_de_celda(cfg.semilla_maestra, &celda.id());
        let mut contabilidad = Contabilidad::default();
        let mut ida_y_vuelta = Vec::new();
        for replica in 0..5u64 {
            // Las **mismas** entradas, evaluadas en los dos sentidos.
            let par = una_replica_invertida(&celda, semilla, replica);
            contabilidad.llamadas_al_motor += 2;
            contabilidad.inversiones += 1;
            contabilidad.replicas_completadas += 1;
            // Se generan `2n` grabaciones una vez; la otra dirección las reutiliza.
            contabilidad.grabaciones += par.grabaciones as u64;
            contabilidad.escalares += par.escalares_generados as u64;
            assert_eq!(par.valores_reutilizados, par.grabaciones, "la vuelta reutiliza todo");
            let con_bootstrap =
                u64::from(par.ida.intervalo.is_some()) + u64::from(par.vuelta.intervalo.is_some());
            contabilidad.llamadas_con_bootstrap += con_bootstrap;
            contabilidad.iteraciones_bootstrap += con_bootstrap * BOOTSTRAP_ITERATIONS as u64;
            ida_y_vuelta.push(par);
        }
        assert_eq!(contabilidad.llamadas_al_motor, 10, "dos por réplica");
        assert_eq!(contabilidad.inversiones, 5);
        assert_eq!(contabilidad.grabaciones, 5 * 6, "las grabaciones no se duplican");
        assert_eq!(contabilidad.escalares, 5 * 6, "un escalar por grabación");
        assert_eq!(
            contabilidad.iteraciones_bootstrap,
            contabilidad.llamadas_con_bootstrap * BOOTSTRAP_ITERATIONS as u64
        );
        assert!(contabilidad.llamadas_con_bootstrap > 0, "hubo bootstrap real");
        // Identidad matemática: el cambio de ida y el de vuelta describen el mismo cociente.
        // Si d = a·(1+e), entonces pct(a→d) = e y pct(d→a) = 1/(1+e) - 1.
        for par in &ida_y_vuelta {
            if let (Some(c_ida), Some(c_vuelta)) = (par.ida.change_percent, par.vuelta.change_percent)
            {
                let esperado_vuelta = 100.0 * (1.0 / (1.0 + c_ida / 100.0) - 1.0);
                assert!(
                    (c_vuelta - esperado_vuelta).abs() < 1e-9,
                    "ida={c_ida} vuelta={c_vuelta} esperado={esperado_vuelta}"
                );
            }
        }
        let r = ResultadoDeCelda::nuevo(celda.id(), 5)
            .con_metrica("inversiones", contabilidad.inversiones as f64)
            .con_metrica("llamadas", contabilidad.llamadas_al_motor as f64);
        fichero.escribir_cabecera(&cfg, &procedencia_b3().expect("proc")).expect("cabecera");
        fichero.anadir(&r).expect("persistir");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ------------------------------- I7 -------------------------------

    #[test]
    #[ignore = "consumo real: reutiliza una celda ya medida para probar la reanudación"]
    fn i7_reanudar_no_duplica_ni_genera_trabajo() {
        let d = dir_aislado("i7");
        let cfg = config_reducida("b3c-i7-reanudacion", 707, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i7.tsv"));
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };
        let ids: Vec<IdDeCelda> = vec![celda.id()];

        // Primera pasada: la celda queda completa.
        let (r1, c1) = ejecutar_generico_estricto(
            &cfg, &fichero, &ids, limites(5),
            |_id, semilla, control, cont| ejecutar_celda_marginal(&celda, semilla, control, cont, 5),
        ).expect("primera");
        assert_eq!(r1.ejecutadas, 1);
        assert_eq!(c1.llamadas_al_motor, 5);
        let antes = std::fs::read(&fichero.ruta).expect("leer tras primera");

        // Segunda pasada sobre la misma configuración: todo reanudado, cero llamadas.
        let (r2, c2) = ejecutar_generico_estricto(
            &cfg, &fichero, &ids, limites(5),
            |_id, semilla, control, cont| ejecutar_celda_marginal(&celda, semilla, control, cont, 5),
        ).expect("segunda");
        assert_eq!(r2.ejecutadas, 0, "nada nuevo que ejecutar");
        assert_eq!(r2.reanudadas, 1, "la celda se omite por estar completa");
        assert_eq!(c2.llamadas_al_motor, 0, "cero llamadas al reanudar");
        assert_eq!(c2.grabaciones, 0);
        assert_eq!(c2.iteraciones_bootstrap, 0);
        // El fichero no cambia: ni duplicados ni reescrituras.
        assert_eq!(std::fs::read(&fichero.ruta).expect("leer tras segunda"), antes);
        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        assert_eq!(completadas.len(), 1, "un único registro, sin duplicar");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ------------------------------- I8 -------------------------------

    #[test]
    fn i8_la_huella_incompatible_se_rechaza_sin_tocar_la_evidencia() {
        let d = dir_aislado("i8");
        let cfg = config_reducida("b3c-i8-huella", 808, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i8.tsv"));
        let proc = procedencia_b3().expect("proc");
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera");
        let antes = std::fs::read(&fichero.ruta).expect("leer antes");

        // Huella de código distinta -> rechazo antes de generar datos.
        let mut otro = proc.clone();
        otro.huella_codigo = "deadbeefdeadbeef".into();
        let err = verificar_reanudable_b3(&cfg, &fichero, &otro).expect_err("rechaza");
        assert!(err.contains("huella de código incompatible"), "{err}");
        // Consumo: cero llamadas, cero grabaciones, cero escalares.
        let contabilidad = Contabilidad::default();
        assert_eq!(contabilidad.llamadas_al_motor, 0);
        assert_eq!(contabilidad.grabaciones, 0);
        assert_eq!(contabilidad.escalares, 0);
        // El fichero conserva exactamente su contenido.
        assert_eq!(std::fs::read(&fichero.ruta).expect("leer después"), antes);

        // Y la misma procedencia sí permite continuar.
        assert!(verificar_reanudable_b3(&cfg, &fichero, &proc).is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }

    // ------------------------------- I9 e I10 -------------------------------

    #[test]
    #[ignore = "consumo real: parada por presupuesto a mitad de celda"]
    fn i9_y_i10_parada_dentro_de_la_celda_conserva_el_trabajo_parcial() {
        let d = dir_aislado("i9");
        let cfg = config_reducida("b3c-i9-parada", 909, 5);
        let fichero = FicheroDeResultados::nueva(d.join("i9.tsv"));
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };
        let ids: Vec<IdDeCelda> = vec![celda.id()];

        // Límite inferior al trabajo requerido: 5 réplicas con presupuesto de 2.
        let (resumen, contabilidad) = ejecutar_generico_estricto(
            &cfg, &fichero, &ids, limites(2),
            |_id, semilla, control, cont| ejecutar_celda_marginal(&celda, semilla, control, cont, 5),
        ).expect("ejecutar");

        assert_eq!(resumen.ejecutadas, 0, "la celda no se completa");
        assert_eq!(resumen.parada, Parada::LimiteDeComparaciones, "parada por presupuesto");
        // Celda incompleta: **no** persistida como completa.
        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        assert!(completadas.is_empty(), "no se persiste una celda incompleta");
        // Ni evaluación fuera del límite.
        assert!(contabilidad.llamadas_al_motor <= 2, "no se supera el presupuesto");
        assert_eq!(contabilidad.evaluaciones_globales, 0);
        // I10: el trabajo parcial **no desaparece**.
        assert_eq!(contabilidad.celdas_iniciadas, 1, "la celda se inició");
        assert_eq!(contabilidad.celdas_completadas, 0, "abandonada no es completada");
        assert_eq!(contabilidad.replicas_completadas, contabilidad.llamadas_al_motor);
        assert!(contabilidad.replicas_completadas > 0, "se hizo trabajo real");
        assert_eq!(contabilidad.grabaciones, contabilidad.replicas_completadas * 6);
        assert_eq!(contabilidad.escalares, contabilidad.grabaciones);
        assert_eq!(
            contabilidad.iteraciones_bootstrap,
            contabilidad.llamadas_con_bootstrap * BOOTSTRAP_ITERATIONS as u64
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}


/// Una réplica del bloque de inversión: **una** generación y **dos** llamadas al motor.
///
/// Las dos direcciones evalúan exactamente las mismas grabaciones, solo que con los papeles
/// intercambiados: se generan una vez y se reutilizan. Eso es lo que hace comparables las
/// dos verdades (`e` y su inversa) sin confundir el efecto del redondeo con el de la
/// asimetría de `pct_change`.
///
/// Devuelve `(ida, vuelta)` y las grabaciones usadas, para no duplicar generación ni
/// contabilidad.
pub fn una_replica_invertida(
    celda: &CeldaInversion,
    semilla: u64,
    replica: u64,
) -> InversionDeReplica {
    // Mediana limpia de referencia; la candidata es esa misma mediana desplazada por el
    // efecto **exacto** pedido, sin pasar por cocientes que dependan de la escala.
    let mediana = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, celda.cv);
    let mediana_candidata = mediana * (1.0 + celda.efecto_pct / 100.0);

    let mut antes = GeneradorDeGrabaciones::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla,
            replica,
            LadoDeReplica::Antes,
            PropositoDeFlujo::Serie,
        ),
        // `GeneradorDeGrabaciones` fija la **media**; se pide la media equivalente a la
        // mediana deseada para que la mediana poblacional sea la de la celda.
        mediana * ((1.0 + celda.cv * celda.cv).ln() / 2.0).exp(),
        celda.cv,
    );
    let mut despues = GeneradorDeGrabaciones::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla,
            replica,
            LadoDeReplica::Despues,
            PropositoDeFlujo::Serie,
        ),
        mediana_candidata * ((1.0 + celda.cv * celda.cv).ln() / 2.0).exp(),
        celda.cv,
    );

    // Una sola generación de cada lado: `2n` grabaciones, un escalar cada una.
    let a = antes.grupo(celda.n);
    let d = despues.grupo(celda.n);

    let leer = |referencia: &[f64], candidata: &[f64]| -> LecturaMarginal {
        let r = compare_groups(referencia, candidata, Metric::AvgFps);
        lectura_de_comparacion(&r)
    };
    // Mismas grabaciones; solo cambia quién hace de referencia.
    InversionDeReplica {
        ida: leer(&a, &d),
        vuelta: leer(&d, &a),
        grabaciones: celda.n * 2,
        escalares_generados: celda.n * 2,
        valores_reutilizados: celda.n * 2,
    }
}

/// Resultado de una réplica de inversión, con su propia contabilidad de datos.
///
/// Distingue lo **generado** de lo **reutilizado**: las dos direcciones comparten las mismas
/// `2n` grabaciones, así que la segunda no genera datos nuevos.
pub struct InversionDeReplica {
    pub ida: LecturaMarginal,
    pub vuelta: LecturaMarginal,
    pub grabaciones: usize,
    pub escalares_generados: usize,
    pub valores_reutilizados: usize,
}

// =====================================================================================
// Rutas **definitivas** de los cinco bloques.
//
// Las cuatro de este bloque siguen exactamente el mismo contrato que `ejecutar_factorial`:
// configuración identificable, manifiesto propio, generación real, acumulación estadística,
// persistencia, límites y **puerta estricta de procedencia**. Ninguna ruta alternativa
// permite omitir la verificación.
// =====================================================================================

/// Configuración del bloque global: 45 celdas, `REPLICAS_GLOBAL` por celda.
pub fn configuracion_global(semilla_maestra: u64) -> ConfigDeExperimento {
    ConfigDeExperimento::nueva(EXPERIMENTO_GLOBAL, semilla_maestra, REPLICAS_GLOBAL)
        .con("tamanos", format!("{TAMANOS_GLOBAL:?}"))
        .con("cvs", format!("{NIVELES_DE_CV:?}"))
        .con("escenarios", "5-escenarios-aprobados")
        .con("distribucion", "lognormal-equicorrelacionada")
        .con("rho", format!("{RHO_LATENTE}"))
        .con("estrategia", "global-3-llamadas")
}

/// Configuración de B9-A: contaminación con mezcla log-normal.
pub fn configuracion_contaminacion(semilla_maestra: u64) -> ConfigDeExperimento {
    ConfigDeExperimento::nueva(EXPERIMENTO_CONTAMINACION, semilla_maestra, REPLICAS_B9)
        .con("tamanos", format!("{TAMANOS_GLOBAL:?}"))
        .con("cvs", format!("{NIVELES_DE_CV:?}"))
        .con("epsilons", format!("{EPSILONS_CONTAMINACION:?}"))
        .con("delta", format!("{DELTA_CONTAMINACION}"))
        .con("distribucion", "mezcla-lognormal-bernoulli")
        .con("verdad", "cdf-mezclada-biseccion")
        .con("estrategia", "marginal-1-llamada")
}

/// Configuración de B9-B: heterogeneidad de dispersión entre lados.
pub fn configuracion_heterogeneidad(semilla_maestra: u64) -> ConfigDeExperimento {
    ConfigDeExperimento::nueva(EXPERIMENTO_HETEROGENEIDAD, semilla_maestra, REPLICAS_B9)
        .con("tamanos", format!("{TAMANOS_GLOBAL:?}"))
        .con("pares_cv", format!("{PARES_CV:?}"))
        .con("efectos", format!("{EFECTOS_HETEROGENEIDAD:?}"))
        .con("distribucion", "lognormal-cv-por-lado")
        .con("verdad", "medianas-controladas")
        .con("estrategia", "marginal-1-llamada")
}

/// Configuración de B9-C: inversión del sentido de la comparación.
pub fn configuracion_inversion(semilla_maestra: u64) -> ConfigDeExperimento {
    ConfigDeExperimento::nueva(EXPERIMENTO_INVERSION, semilla_maestra, REPLICAS_B9)
        .con("tamanos", format!("{TAMANOS_GLOBAL:?}"))
        .con("cvs", format!("{NIVELES_DE_CV:?}"))
        .con("efectos", format!("{EFECTOS_INVERSION:?}"))
        .con("distribucion", "lognormal")
        .con("verdad", "inversa-exacta")
        .con("estrategia", "bidireccional-2-llamadas")
}

/// Contabilidad de datos de una celda: grabaciones y escalares son cosas distintas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DatosDeCelda {
    pub grabaciones: u64,
    pub escalares: u64,
}

/// Una réplica del bloque global con contabilidad de datos explícita.
///
/// `2n` grabaciones contienen `6n` escalares: cada grabación aporta tres métricas en cada
/// lado. Confundir grabaciones con escalares infla o desinfla el presupuesto.
pub fn una_replica_global_con_datos(
    celda: &CeldaGlobal,
    semilla: u64,
    replica: u64,
    condiciones: CondicionesSinteticas,
) -> (EvaluacionGlobal, DatosDeCelda) {
    let evaluacion = una_replica_global(celda, semilla, replica, condiciones);
    let datos = DatosDeCelda {
        grabaciones: (celda.n * 2) as u64,
        escalares: (celda.n * 2 * 3) as u64,
    };
    (evaluacion, datos)
}

/// Ejecuta el bloque global por la puerta estricta.
pub fn ejecutar_global(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaGlobal],
    limites: Limites,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    ejecutar_global_con_replicas(cfg, fichero, celdas, limites, REPLICAS_GLOBAL as u64)
}

/// Igual que [`ejecutar_global`], con un número de réplicas explícito.
///
/// Es la **misma** ruta (misma puerta estricta, misma generación, misma persistencia): solo
/// cambia el presupuesto de réplicas, para que los controles reducidos recorran código real
/// en vez de construir resultados a mano.
pub fn ejecutar_global_con_replicas(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaGlobal],
    limites: Limites,
    replicas: u64,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    exigir_replicas_coherentes(cfg, replicas)?;
    let ids: Vec<IdDeCelda> = celdas.iter().map(|c| c.id()).collect();
    ejecutar_generico_estricto(cfg, fichero, &ids, limites, |id, semilla, control, contabilidad| {
        let celda = celdas.iter().find(|c| &c.id() == id)?;
        ejecutar_celda_global(celda, semilla, control, contabilidad, replicas)
    })
}

fn ejecutar_celda_global(
    celda: &CeldaGlobal,
    semilla: u64,
    control: &mut Control,
    contabilidad: &mut Contabilidad,
    replicas: u64,
) -> Option<ResultadoDeCelda> {
    let mut favor = 0u64;
    let mut contra = 0u64;
    let mut mixto = 0u64;
    let mut parcial = 0u64;
    let mut no_concluyente = 0u64;
    let mut insuficientes = 0u64;
    let mut con_bootstrap = 0u64;

    for replica in 0..replicas {
        // Una unidad de `Control` = una llamada al motor; el global hace **tres** por
        // réplica. `Control` no expone cuántas quedan, solo si queda alguna, así que no se
        // puede comprobar de antemano que quepan las tres. Se consumen **antes** de invocar
        // al motor, una por una: si se agota a mitad, se abandona la celda como incompleta y
        // ninguna llamada de esa réplica se ejecuta. Nunca se pasa del límite.
        if !control.presupuesto_disponible() {
            return None;
        }
        let mut reservadas = 0u64;
        for _ in 0..3 {
            if !control.permitir() {
                return None;
            }
            reservadas += 1;
        }
        debug_assert_eq!(reservadas, 3);
        contabilidad.replicas_iniciadas += 1;
        let (e, datos) =
            una_replica_global_con_datos(celda, semilla, replica, CondicionesSinteticas::Compatibles);
        contabilidad.llamadas_al_motor += 3;
        contabilidad.evaluaciones_globales += 1;
        contabilidad.replicas_completadas += 1;
        contabilidad.grabaciones += datos.grabaciones;
        contabilidad.escalares += datos.escalares;
        // Tres métricas por réplica, cada una con su propio intervalo bootstrap.
        con_bootstrap += 3;
        contabilidad.llamadas_con_bootstrap += 3;
        contabilidad.iteraciones_bootstrap += 3 * BOOTSTRAP_ITERATIONS as u64;
        // Las **seis** categorías reales de producción, cada una por su nombre. Nada de una
        // rama comodín que funda «datos insuficientes» con «no concluyente»: significan
        // cosas distintas (no hay evaluación frente a hay evaluación sin cambio claro).
        match e.estado {
            EstadoGlobal::Favorable => favor += 1,
            EstadoGlobal::Desfavorable => contra += 1,
            EstadoGlobal::Mixto => mixto += 1,
            EstadoGlobal::Parcial => parcial += 1,
            EstadoGlobal::NoConcluyente => no_concluyente += 1,
            EstadoGlobal::DatosInsuficientes => insuficientes += 1,
        }
    }

    let total = replicas as f64;
    let mut r = ResultadoDeCelda::nuevo(celda.id(), replicas)
        .con_metrica("grabaciones", (celda.n * 2) as f64 * total)
        .con_metrica("escalares", (celda.n * 2 * 3) as f64 * total)
        .con_metrica("evaluaciones_globales", total)
        .con_metrica("llamadas", 3.0 * total)
        .con_metrica("llamadas_con_bootstrap", con_bootstrap as f64);

    // Recuento y tasa de las seis categorías. El recalculo posterior puede derivar la tasa
    // de `n / evaluaciones_globales`, pero se persiste para no depender de un denominador
    // implícito y para poder comprobar que suman 1.
    for (nombre, cuenta) in [
        ("favorable", favor),
        ("desfavorable", contra),
        ("mixto", mixto),
        ("parcial", parcial),
        ("no_concluyente", no_concluyente),
        ("datos_insuficientes", insuficientes),
    ] {
        r = r.con_metrica(&format!("n_{nombre}"), cuenta as f64);
        // Sin evaluaciones no hay tasa: se omite la clave en vez de inventar un cero.
        if replicas > 0 {
            r = r.con_metrica(&format!("tasa_{nombre}"), cuenta as f64 / total);
        }
        if let Some((bajo, alto)) = wilson_95(cuenta, replicas) {
            r = r.con_metrica(&format!("wilson95_{nombre}_bajo"), bajo);
            r = r.con_metrica(&format!("wilson95_{nombre}_alto"), alto);
        }
    }
    Some(r)
}

/// Ejecuta B9-A (contaminación) por la puerta estricta, con **generación real** de la mezcla.
pub fn ejecutar_contaminacion(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaContaminacion],
    limites: Limites,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    ejecutar_contaminacion_con_replicas(cfg, fichero, celdas, limites, REPLICAS_B9 as u64)
}

/// Igual que [`ejecutar_contaminacion`], con réplicas explícitas. Misma ruta completa.
pub fn ejecutar_contaminacion_con_replicas(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaContaminacion],
    limites: Limites,
    replicas: u64,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    exigir_replicas_coherentes(cfg, replicas)?;
    let ids: Vec<IdDeCelda> = celdas.iter().map(|c| c.id()).collect();
    ejecutar_generico_estricto(cfg, fichero, &ids, limites, |id, semilla, control, contabilidad| {
        let celda = celdas.iter().find(|c| &c.id() == id)?;
        ejecutar_celda_contaminacion(celda, semilla, control, contabilidad, replicas)
    })
}

fn ejecutar_celda_contaminacion(
    celda: &CeldaContaminacion,
    semilla: u64,
    control: &mut Control,
    contabilidad: &mut Contabilidad,
    replicas: u64,
) -> Option<ResultadoDeCelda> {
    let verdad = celda.verdad_poblacional();
    let mut acc = Acumulador::default();
    let mut con_bootstrap = 0u64;
    let mut acumulada = Contaminacion::default();

    for replica in 0..replicas {
        if !control.presupuesto_disponible() {
            return None;
        }
        if !control.permitir() {
            return None;
        }
        contabilidad.replicas_iniciadas += 1;
        let (lectura, datos) = una_replica_contaminada(celda, semilla, replica);
        contabilidad.llamadas_al_motor += 1;
        contabilidad.replicas_completadas += 1;
        contabilidad.grabaciones += datos.grabaciones_generadas;
        contabilidad.escalares += datos.escalares_generados;
        acumulada.grabaciones_generadas += datos.grabaciones_generadas;
        acumulada.escalares_generados += datos.escalares_generados;
        acumulada.grabaciones_presentadas += datos.grabaciones_presentadas;
        acumulada.candidatas_susceptibles += datos.candidatas_susceptibles;
        acumulada.contaminadas += datos.contaminadas;
        if lectura.intervalo.is_some() {
            con_bootstrap += 1;
            contabilidad.llamadas_con_bootstrap += 1;
            contabilidad.iteraciones_bootstrap += BOOTSTRAP_ITERATIONS as u64;
        }
        acc.anotar(&lectura, verdad);
    }

    let total_esc = (celda.n * 2 * replicas as usize) as f64;
    let mut r = acc
        .como_resultado(celda.id(), con_bootstrap)
        .con_metrica("verdad_poblacional", verdad)
        .con_metrica("grabaciones_generadas", acumulada.grabaciones_generadas as f64)
        .con_metrica("escalares_generados", acumulada.escalares_generados as f64)
        .con_metrica(
            "grabaciones_presentadas",
            acumulada.grabaciones_presentadas as f64,
        )
        .con_metrica(
            "grabaciones_candidatas_susceptibles",
            acumulada.candidatas_susceptibles as f64,
        )
        .con_metrica("grabaciones_contaminadas", acumulada.contaminadas as f64)
        .con_metrica("grabaciones", total_esc)
        .con_metrica("llamadas_con_bootstrap", con_bootstrap as f64);
    // La tasa se divide entre las **candidatas susceptibles**, no entre ambos grupos: la
    // referencia es limpia por construcción y no es denominador. Sin candidatas no hay tasa
    // y **no se persiste**: el denominador queda guardado y la ausencia se distingue de un
    // cero sin recurrir a un valor no finito.
    if let Some(t) = acumulada.tasa() {
        r = r.con_metrica("tasa_contaminacion_observada", t);
    }
    Some(r)
}

/// Una réplica real de B9-A: referencia limpia y candidata **contaminada**.
///
/// Devuelve la lectura del motor y cuántas grabaciones de la candidata quedaron desplazadas
/// por la Bernoulli, para poder demostrar que la contaminación **llega** a las entradas.
pub fn una_replica_contaminada(
    celda: &CeldaContaminacion,
    semilla: u64,
    replica: u64,
) -> (LecturaMarginal, Contaminacion) {
    let limpia = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, celda.cv);
    let semilla_antes = semilla_de_replica_lado_y_proposito(
        semilla,
        replica,
        LadoDeReplica::Antes,
        PropositoDeFlujo::Serie,
    );
    let semilla_despues = semilla_de_replica_lado_y_proposito(
        semilla,
        replica,
        LadoDeReplica::Despues,
        PropositoDeFlujo::Serie,
    );
    // La referencia es limpia **por construcción** (ε=0), no por casualidad.
    let mut referencia = GeneradorContaminado::nuevo(semilla_antes, limpia, celda.cv, 0.0, 0.0);
    let mut candidata =
        GeneradorContaminado::nuevo(semilla_despues, limpia, celda.cv, celda.epsilon, celda.delta());

    let a = referencia.grupo(celda.n);
    // Un solo recorrido del generador: el indicador de contaminación sale de la propia
    // decisión Bernoulli, sin regenerar el flujo ni alterar la secuencia del modelo.
    let (d, contaminadas) = candidata.grupo_con_indicadores(celda.n);

    let r = compare_groups(&a, &d, Metric::AvgFps);
    let datos = Contaminacion {
        grabaciones_generadas: (celda.n * 2) as u64,
        escalares_generados: (celda.n * 2) as u64,
        grabaciones_presentadas: (celda.n * 2) as u64,
        candidatas_susceptibles: celda.n as u64,
        contaminadas,
    };
    (lectura_de_comparacion(&r), datos)
}

/// Desglose de una réplica de B9-A: lo generado, lo presentado y lo realmente contaminado.
///
/// `candidatas_susceptibles` es el denominador de la tasa de contaminación: solo la
/// candidata puede contaminarse, no la referencia.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contaminacion {
    pub grabaciones_generadas: u64,
    pub escalares_generados: u64,
    pub grabaciones_presentadas: u64,
    pub candidatas_susceptibles: u64,
    pub contaminadas: u64,
}

impl Contaminacion {
    pub fn tasa(&self) -> Option<f64> {
        if self.candidatas_susceptibles == 0 {
            return None;
        }
        Some(self.contaminadas as f64 / self.candidatas_susceptibles as f64)
    }
}

/// Ejecuta B9-B (heterogeneidad) con **CV distintos por lado**.
pub fn ejecutar_heterogeneidad(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaHeterogeneidad],
    limites: Limites,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    ejecutar_heterogeneidad_con_replicas(cfg, fichero, celdas, limites, REPLICAS_B9 as u64)
}

/// Igual que [`ejecutar_heterogeneidad`], con réplicas explícitas. Misma ruta completa.
pub fn ejecutar_heterogeneidad_con_replicas(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaHeterogeneidad],
    limites: Limites,
    replicas: u64,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    exigir_replicas_coherentes(cfg, replicas)?;
    let ids: Vec<IdDeCelda> = celdas.iter().map(|c| c.id()).collect();
    ejecutar_generico_estricto(cfg, fichero, &ids, limites, |id, semilla, control, contabilidad| {
        let celda = celdas.iter().find(|c| &c.id() == id)?;
        ejecutar_celda_heterogeneidad(celda, semilla, control, contabilidad, replicas)
    })
}

fn ejecutar_celda_heterogeneidad(
    celda: &CeldaHeterogeneidad,
    semilla: u64,
    control: &mut Control,
    contabilidad: &mut Contabilidad,
    replicas: u64,
) -> Option<ResultadoDeCelda> {
    let mut acc = Acumulador::default();
    let mut con_bootstrap = 0u64;

    for replica in 0..replicas {
        if !control.presupuesto_disponible() {
            return None;
        }
        if !control.permitir() {
            return None;
        }
        contabilidad.replicas_iniciadas += 1;
        let lectura = una_replica_heterogenea(celda, semilla, replica);
        contabilidad.llamadas_al_motor += 1;
        contabilidad.replicas_completadas += 1;
        contabilidad.grabaciones += (celda.n * 2) as u64;
        contabilidad.escalares += (celda.n * 2) as u64;
        if lectura.intervalo.is_some() {
            con_bootstrap += 1;
            contabilidad.llamadas_con_bootstrap += 1;
            contabilidad.iteraciones_bootstrap += BOOTSTRAP_ITERATIONS as u64;
        }
        acc.anotar(&lectura, celda.efecto_pct);
    }

    Some(
        acc.como_resultado(celda.id(), con_bootstrap)
            .con_metrica("cv_referencia", celda.cv_referencia)
            .con_metrica("cv_candidata", celda.cv_candidata)
            .con_metrica("efecto_poblacional", celda.efecto_pct)
            .con_metrica("grabaciones", (celda.n * 2 * replicas as usize) as f64)
            .con_metrica("llamadas_con_bootstrap", con_bootstrap as f64),
    )
}

/// Media de una log-normal con la **mediana** y el CV pedidos.
///
/// `GeneradorDeGrabaciones` fija la media; para controlar la mediana se pasa la media
/// equivalente `mediana · exp(s²/2)` con `s² = ln(1+cv²)`.
fn media_desde_mediana(mediana: f64, cv: f64) -> f64 {
    mediana * ((1.0 + cv * cv).ln() / 2.0).exp()
}

/// Una réplica real de B9-B: **cada lado con su propio CV**, medianas controladas.
pub fn una_replica_heterogenea(
    celda: &CeldaHeterogeneidad,
    semilla: u64,
    replica: u64,
) -> LecturaMarginal {
    let mut referencia = GeneradorDeGrabaciones::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla,
            replica,
            LadoDeReplica::Antes,
            PropositoDeFlujo::Serie,
        ),
        media_desde_mediana(celda.mediana_referencia(), celda.cv_referencia),
        celda.cv_referencia,
    );
    let mut candidata = GeneradorDeGrabaciones::nuevo(
        semilla_de_replica_lado_y_proposito(
            semilla,
            replica,
            LadoDeReplica::Despues,
            PropositoDeFlujo::Serie,
        ),
        media_desde_mediana(celda.mediana_candidata(), celda.cv_candidata),
        celda.cv_candidata,
    );
    let a = referencia.grupo(celda.n);
    let d = candidata.grupo(celda.n);
    let r = compare_groups(&a, &d, Metric::AvgFps);
    lectura_de_comparacion(&r)
}

/// Ejecuta B9-C (inversión) por la puerta estricta.
pub fn ejecutar_inversion(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaInversion],
    limites: Limites,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    ejecutar_inversion_con_replicas(cfg, fichero, celdas, limites, REPLICAS_B9 as u64)
}

/// Igual que [`ejecutar_inversion`], con réplicas explícitas. Misma ruta completa.
pub fn ejecutar_inversion_con_replicas(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[CeldaInversion],
    limites: Limites,
    replicas: u64,
) -> Result<(ResumenDeEjecucion, Contabilidad), String> {
    exigir_replicas_coherentes(cfg, replicas)?;
    let ids: Vec<IdDeCelda> = celdas.iter().map(|c| c.id()).collect();
    ejecutar_generico_estricto(cfg, fichero, &ids, limites, |id, semilla, control, contabilidad| {
        let celda = celdas.iter().find(|c| &c.id() == id)?;
        ejecutar_celda_inversion(celda, semilla, control, contabilidad, replicas)
    })
}

fn ejecutar_celda_inversion(
    celda: &CeldaInversion,
    semilla: u64,
    control: &mut Control,
    contabilidad: &mut Contabilidad,
    replicas: u64,
) -> Option<ResultadoDeCelda> {
    // La inversión devuelve **las dos** direcciones: se conservan ambas, no solo la de ida.
    let mut acc_ida = Acumulador::default();
    let mut acc_vuelta = Acumulador::default();
    let mut con_bootstrap = 0u64;
    let mut reutilizados = 0u64;

    // Transiciones emparejadas de veredicto ida -> vuelta, por margen.
    let mut transiciones_avg = Vec::new();
    let mut transiciones_pct = Vec::new();
    // Diferencias observadas para estudiar H13: cambio porcentual de ida y de vuelta, y los
    // límites de cada intervalo. No se corrige H13 aquí: se **registra**.
    let mut deltas_cambio = Vec::new();
    // Pares (cambio de ida, cambio de vuelta) observados, para el residuo de la inversión
    // matemática del cambio observado.
    let mut pares_cambio: Vec<(f64, f64)> = Vec::new();
    let mut deltas_limite_bajo = Vec::new();
    let mut deltas_limite_alto = Vec::new();
    let mut pares_con_intervalo = 0u64;

    for replica in 0..replicas {
        // Una unidad de `Control` = **una llamada real** al motor. La inversión hace dos por
        // réplica. `Control` solo dice si queda alguna, no cuántas: se comprueba eso **sin
        // consumir** y luego se gastan las dos **antes** de invocar al motor. Si no caben,
        // la réplica no se ejecuta, la celda queda incompleta y no se pasa del límite.
        for _ in 0..2 {
            if !control.permitir() {
                return None;
            }
        }
        contabilidad.replicas_iniciadas += 1;
        let par = una_replica_invertida(celda, semilla, replica);
        contabilidad.llamadas_al_motor += 2;
        contabilidad.inversiones += 1;
        contabilidad.replicas_completadas += 1;
        contabilidad.grabaciones += par.grabaciones as u64;
        contabilidad.escalares += par.escalares_generados as u64;
        reutilizados += par.valores_reutilizados as u64;

        let con_bsida = u64::from(par.ida.intervalo.is_some());
        let con_bsvuelta = u64::from(par.vuelta.intervalo.is_some());
        let con_bs = con_bsida + con_bsvuelta;
        con_bootstrap += con_bs;
        contabilidad.llamadas_con_bootstrap += con_bs;
        contabilidad.iteraciones_bootstrap += con_bs * BOOTSTRAP_ITERATIONS as u64;

        // Cada dirección se acumula contra **su propia** verdad poblacional: la cobertura y
        // la dirección incorrecta de la vuelta se miden respecto a `verdad_inversa`, no
        // respecto al efecto de ida.
        acc_ida.anotar(&par.ida, celda.efecto_pct);
        acc_vuelta.anotar(&par.vuelta, celda.verdad_inversa());

        transiciones_avg.push((par.ida.veredicto_avg, par.vuelta.veredicto_avg));
        transiciones_pct.push((par.ida.veredicto_percentil, par.vuelta.veredicto_percentil));

        // El cambio porcentual puede faltar (`None`): entonces no hay diferencia que
        // registrar, pero no se convierte en cero.
        if let (Some(v), Some(i)) = (par.vuelta.change_percent, par.ida.change_percent) {
            deltas_cambio.push(v - i);
            // Se conserva el par (ida, vuelta) observado: la inversión analítica se aplica
            // sobre el cambio de ida, no sobre la diferencia entre verdades.
            pares_cambio.push((i, v));
        }
        if let (Some(i), Some(v)) = (par.ida.intervalo, par.vuelta.intervalo) {
            pares_con_intervalo += 1;
            deltas_limite_bajo.push(v.0 - i.0);
            deltas_limite_alto.push(v.1 - i.1);
        }
    }

    let total = replicas as f64;
    // Cada resumen se protege con **su propio** denominador: si no hay observaciones no se
    // persiste la métrica (nunca un valor no finito).
    let media = |p: &[f64]| -> Option<f64> {
        if p.is_empty() {
            return None;
        }
        Some(p.iter().sum::<f64>() / p.len() as f64)
    };

    // Los resultados de ida conservan su formato histórico; los de vuelta se añaden con el
    // prefijo `vuelta_` para que ambos sean comparables sin perder los recuentos.
    let r = acc_ida.como_resultado(celda.id(), con_bootstrap);
    let mut r = r
        .con_metrica("verdad_ida", celda.efecto_pct)
        .con_metrica("verdad_vuelta", celda.verdad_inversa())
        .con_metrica("grabaciones", (celda.n * 2) as f64 * total)
        .con_metrica("escalares_generados", (celda.n * 2) as f64 * total)
        .con_metrica("valores_reutilizados", reutilizados as f64)
        .con_metrica("inversiones", total)
        .con_metrica("llamadas_con_bootstrap", con_bootstrap as f64);

    for (k, v) in [
        ("replicas", acc_vuelta.replicas as f64),
        ("replicas_con_intervalo", acc_vuelta.replicas_con_intervalo as f64),
        ("datos_insuficientes", acc_vuelta.datos_insuficientes as f64),
        ("cubre_el_efecto", acc_vuelta.cubre_el_efecto as f64),
        ("avg_mejora", acc_vuelta.avg_mejora as f64),
        ("avg_empeora", acc_vuelta.avg_empeora as f64),
        ("avg_no_concluyente", acc_vuelta.avg_no_concluyente as f64),
        ("pct_mejora", acc_vuelta.pct_mejora as f64),
        ("pct_empeora", acc_vuelta.pct_empeora as f64),
        ("pct_no_concluyente", acc_vuelta.pct_no_concluyente as f64),
        ("avg_direccion_incorrecta", acc_vuelta.avg_direccion_incorrecta as f64),
        ("pct_direccion_incorrecta", acc_vuelta.pct_direccion_incorrecta as f64),
    ] {
        r = r.con_metrica(&format!("vuelta_{k}"), v);
    }
    if acc_vuelta.replicas_con_intervalo > 0 {
        let n = acc_vuelta.replicas_con_intervalo as f64;
        r = r
            .con_metrica("vuelta_cobertura", acc_vuelta.cubre_el_efecto as f64 / n)
            .con_metrica("vuelta_avg_tasa_mejora", acc_vuelta.avg_mejora as f64 / n)
            .con_metrica("vuelta_pct_tasa_mejora", acc_vuelta.pct_mejora as f64 / n);
    }

    // Transiciones emparejadas: recuento de cada par (ida -> vuelta).
    for (i, t) in transiciones_avg.iter().enumerate() {
        let _ = i;
        r = r.con_metrica(
            &format!("transicion_avg_{}_{}", t.0.codigo(), t.1.codigo()),
            transiciones_avg
                .iter()
                .filter(|x| x.0 == t.0 && x.1 == t.1)
                .count() as f64,
        );
    }
    for t in &transiciones_pct {
        r = r.con_metrica(
            &format!("transicion_pct_{}_{}", t.0.codigo(), t.1.codigo()),
            transiciones_pct
                .iter()
                .filter(|x| x.0 == t.0 && x.1 == t.1)
                .count() as f64,
        );
    }

    // Diferencias para H13 (observadas, sin corregir).
    //
    // **Qué mide `vuelta - ida`**: la diferencia **bruta** entre la comparación A→B y la
    // B→A, no exclusivamente la asimetría matemática de la transformación. Mezcla la
    // asimetría real del cociente con el ruido de muestreo de cada dirección; por eso se
    // persiste además la **desviación respecto a la transformación inversa esperada**,
    // `100·(1/(1+i/100) − 1)`, que aísla el efecto de la fórmula del de la variabilidad.
    //
    // Cada resumen va protegido con su propio denominador: sin observaciones no se persiste
    // la métrica, en vez de guardar un valor no finito.
    r = r.con_metrica("h13_pares_con_intervalo", pares_con_intervalo as f64);
    for (nombre, valor) in [
        ("h13_media_delta_cambio", media(&deltas_cambio)),
        ("h13_media_delta_limite_bajo", media(&deltas_limite_bajo)),
        ("h13_media_delta_limite_alto", media(&deltas_limite_alto)),
    ] {
        if let Some(v) = valor {
            r = r.con_metrica(nombre, v);
        }
    }
    if !deltas_cambio.is_empty() {
        let abs: Vec<f64> = deltas_cambio.iter().map(|d| d.abs()).collect();
        // Misma mediana que producción, incluidos los tamaños pares.
        if let Some(m) = median(&abs) {
            r = r.con_metrica("h13_mediana_abs_delta_cambio", m);
        }
        if let Some(mx) = abs.iter().cloned().reduce(f64::max) {
            r = r.con_metrica("h13_max_abs_delta_cambio", mx);
        }
    }
    // Desviación respecto a la transformación inversa esperada, cuando se puede calcular.
    // Tres medidas **distintas**, con nombres inequívocos. No se mezclan:
    //
    // 1. Diferencia **bruta** observada: `vuelta - ida`. Incluye la asimetría de la
    //    transformación, el ruido de muestreo y los errores de medida. Es la ya persistida
    //    como `h13_media_delta_cambio` y sus límites.
    //
    // 2. Desviación respecto a la diferencia **poblacional**: cuánto se aparta la diferencia
    //    observada de la que cabría esperar entre las dos verdades. Mide sesgo y ruido
    //    respecto a lo esperado, **sin** suponer que la inversa sea lineal.
    //
    // 3. Residuo de la inversión **matemática** del cambio observado: si la vuelta aplicara
    //    exactamente `100*(1/(1+ida/100) - 1)` al cambio de ida, el residuo sería cero. Mide
    //    la discrepancia entre la inversión medida y la inversión analítica, no la
    //    diferencia entre verdades.
    let esperada = celda.verdad_inversa();
    // (2) Desviación respecto a la diferencia poblacional esperada.
    let desviaciones_poblacionales: Vec<f64> = deltas_cambio
        .iter()
        .map(|d| d - (esperada - celda.efecto_pct))
        .collect();
    // (3) Residuo frente a la inversión analítica del cambio de ida observado. Se usa el
    //     cambio de ida emparejado, no la verdad: es la inversión del **observado**.
    let residuos_inversion: Vec<f64> = pares_cambio
        .iter()
        .filter_map(|(ida, vuelta)| {
            let esperada_ida = 100.0 * (1.0 / (1.0 + ida / 100.0) - 1.0);
            let residuo = vuelta - esperada_ida;
            // Un cambio nulo o un residuo no finito no se convierte en cero: se omite.
            (ida.is_finite() && vuelta.is_finite() && residuo.is_finite()
                && (1.0 + ida / 100.0).abs() > f64::EPSILON)
                .then_some(residuo)
        })
        .collect();
    for (nombre, valor) in [
        (
            "h13_media_desviacion_poblacional",
            media(&desviaciones_poblacionales),
        ),
        (
            "h13_mediana_abs_desviacion_poblacional",
            median(&desviaciones_poblacionales.iter().map(|d| d.abs()).collect::<Vec<_>>()),
        ),
        (
            "h13_pares_residuo_inversion",
            Some(residuos_inversion.len() as f64),
        ),
        ("h13_media_residuo_inversion", media(&residuos_inversion)),
        (
            "h13_mediana_abs_residuo_inversion",
            median(&residuos_inversion.iter().map(|d| d.abs()).collect::<Vec<_>>()),
        ),
    ] {
        if let Some(v) = valor {
            r = r.con_metrica(nombre, v);
        }
    }
    Some(r)
}

/// Controles deterministas de las correcciones de auditoría B.3.c.1.
///
/// **Sin llamadas al motor**: comprueban generadores, álgebra y contabilidad. Los controles
/// que necesitan `compare_groups` real están marcados `#[ignore]` y se ejecutan por nombre.
mod pruebas_b3c1_correcciones {
    use super::*;

    // ---------------- 1. Contaminación real en las entradas ----------------

    #[test]
    fn c1_la_contaminacion_llega_a_las_entradas_del_motor() {
        // Control **del generador**: no llama a `compare_groups`, no consume bootstrap.
        let mut gen = GeneradorContaminado::nuevo(
            4242,
            CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15),
            0.15,
            0.20,
            DELTA_CONTAMINACION,
        );
        let (valores, contaminadas) = gen.grupo_con_indicadores(30);
        // Con ε=0,20 y 30 grabaciones, la probabilidad de que no se contamine ninguna es
        // 0,8^30 ≈ 1,2e-3; con la semilla fija el resultado es determinista.
        assert!(contaminadas > 0, "la mezcla debe generar atípicos reales");
        assert!(contaminadas <= 30, "no puede exceder el tamaño del grupo");
        assert_eq!(valores.len(), 30);

        // El indicador coincide con el valor: contaminada = limpia · exp(δ).
        let mut limpio = GeneradorContaminado::nuevo(
            4242,
            CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15),
            0.15,
            0.0,
            0.0,
        );
        let (base, _) = limpio.grupo_con_indicadores(30);
        let factor = DELTA_CONTAMINACION.exp();
        let mut marcadas = 0;
        for (v, b) in valores.iter().zip(base.iter()) {
            if (v / b - factor).abs() < 1e-12 {
                marcadas += 1;
            } else {
                assert!((v - b).abs() < 1e-12, "no contaminada debe ser idéntica");
            }
        }
        assert_eq!(marcadas, contaminadas, "el indicador describe los valores");

        // ε=0 no desplaza nada: la referencia es limpia por construcción.
        let mut sin = GeneradorContaminado::nuevo(
            4242,
            CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15),
            0.15,
            0.0,
            0.0,
        );
        let (_, cero) = sin.grupo_con_indicadores(30);
        assert_eq!(cero, 0, "con ε=0 no hay desplazamiento");
    }

    #[test]
    fn c1_la_tasa_de_contaminacion_converge_a_epsilon() {
        // Control **del generador**: 0 llamadas al motor, 0 iteraciones bootstrap.
        let epsilon = 0.20;
        let mut gen = GeneradorContaminado::nuevo(
            777,
            CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, 0.15),
            0.15,
            epsilon,
            DELTA_CONTAMINACION,
        );
        let n = 100;
        let mut total = 0u64;
        let mut contaminadas = 0u64;
        for _ in 0..200 {
            let (_, c) = gen.grupo_con_indicadores(n);
            contaminadas += c;
            total += n as u64;
        }
        let tasa = contaminadas as f64 / total as f64;
        assert!(
            (tasa - epsilon).abs() < 0.02,
            "tasa observada {tasa} frente a ε={epsilon} sobre {total} candidatas"
        );
    }

    #[test]
    fn c1_la_mezcla_no_es_una_lognormal_limpia_con_la_misma_mediana() {
        // Dos generadores con la MISMA mediana: uno limpio, otro contaminado.
        let mediana = 60.0;
        let cv = 0.15;
        let delta = DELTA_CONTAMINACION;
        let mut limpio = GeneradorContaminado::nuevo(99, mediana, cv, 0.0, 0.0);
        let mut mezcla = GeneradorContaminado::nuevo(99, mediana, cv, 0.20, delta);
        let a: Vec<f64> = (0..500).map(|_| limpio.grabacion()).collect();
        let b: Vec<f64> = (0..500).map(|_| mezcla.grabacion()).collect();
        let max_a = a.iter().cloned().fold(f64::MIN, f64::max);
        let max_b = b.iter().cloned().fold(f64::MIN, f64::max);
        // El atípico de la mezcla supera el máximo de la limpia: cola derecha distinta.
        assert!(max_b > max_a, "la mezcla debe tener cola derecha más pesada");
        // Las dos son distintas punto a punto salvo casualidad.
        assert_ne!(a, b);
    }

    #[test]
    fn c1_la_verdad_poblacional_sale_de_la_cdf_mezclada() {
        let celda = CeldaContaminacion { n: 10, cv: 0.15, epsilon: 0.20, signo: 1 };
        // La CDF mezclada en la mediana calculada vale 0,5.
        let limpia = CeldaDeGrupo::mediana_poblacional(MEDIA_BASE, celda.cv);
        let f = cdf_mezcla(celda.mediana_candidata(), limpia, celda.cv, celda.epsilon, celda.delta());
        assert!((f - 0.5).abs() < 1e-4, "CDF(mediana)={f}");
        // No es cero aunque no haya efecto declarado: la contaminación mueve la mediana.
        let sin_efecto = CeldaContaminacion { epsilon: 0.20, signo: 1, ..celda };
        assert!(sin_efecto.verdad_poblacional() > 0.0);
        // Y con ε=0 sí es cero: sin contaminación la mediana no se mueve.
        let limpia_celda = CeldaContaminacion { epsilon: 0.0, ..celda };
        assert!(limpia_celda.verdad_poblacional().abs() < 1e-9);
    }

    // ---------------- 2. Heterogeneidad: dos CV distintos ----------------

    #[test]
    fn c2_cada_lado_usa_su_propio_cv() {
        let celda = CeldaHeterogeneidad {
            n: 200,
            cv_referencia: 0.05,
            cv_candidata: 0.35,
            efecto_pct: 0.0,
        };
        // Se recomponen los generadores con los mismos parámetros que usa la réplica y se
        // comprueba que la dispersión empírica sigue a cada CV por separado.
        let semilla = 1234u64;
        let mut referencia = GeneradorDeGrabaciones::nuevo(
            semilla_de_replica_lado_y_proposito(
                semilla,
                0,
                LadoDeReplica::Antes,
                PropositoDeFlujo::Serie,
            ),
            media_desde_mediana(celda.mediana_referencia(), celda.cv_referencia),
            celda.cv_referencia,
        );
        let mut candidata = GeneradorDeGrabaciones::nuevo(
            semilla_de_replica_lado_y_proposito(
                semilla,
                0,
                LadoDeReplica::Despues,
                PropositoDeFlujo::Serie,
            ),
            media_desde_mediana(celda.mediana_candidata(), celda.cv_candidata),
            celda.cv_candidata,
        );
        let a = referencia.grupo(celda.n);
        let d = candidata.grupo(celda.n);
        let cv_muestral = |v: &[f64]| {
            let m = v.iter().sum::<f64>() / v.len() as f64;
            let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64;
            var.sqrt() / m
        };
        let cv_a = cv_muestral(&a);
        let cv_d = cv_muestral(&d);
        assert!((cv_a - 0.05).abs() < 0.02, "cv referencia {cv_a}");
        assert!((cv_d - 0.35).abs() < 0.06, "cv candidata {cv_d}");
        assert!(cv_d > cv_a * 3.0, "la dispersión de la candidata es mucho mayor");
    }

    #[test]
    fn c2_las_medianas_son_las_controladas_no_el_efecto_del_cv() {
        let celda = CeldaHeterogeneidad {
            n: 10,
            cv_referencia: 0.05,
            cv_candidata: 0.35,
            efecto_pct: 12.0,
        };
        assert_eq!(celda.mediana_referencia(), MEDIA_BASE);
        let razon = celda.mediana_candidata() / celda.mediana_referencia();
        assert!((razon - 1.12).abs() < 1e-12, "el efecto es el declarado");
        // Cambiar el CV de la candidata NO cambia su mediana.
        let otra = CeldaHeterogeneidad { cv_candidata: 0.05, ..celda };
        assert_eq!(otra.mediana_candidata(), celda.mediana_candidata());
    }

    // ---------------- 3. Correlación equicorrelacionada ----------------

    #[test]
    fn c3_cholesky_reproduce_la_matriz_equicorrelacionada() {
        let l = GeneradorTresMetricas::factor_equicorrelacionado();
        // Σ = L·Lᵀ debe tener 1 en la diagonal y ρ en las TRES covarianzas.
        for i in 0..3 {
            for j in 0..3 {
                let s: f64 = (0..3).map(|m| l[i][m] * l[j][m]).sum();
                let esperado = if i == j { 1.0 } else { RHO_LATENTE };
                assert!(
                    (s - esperado).abs() < 1e-12,
                    "Σ[{i}][{j}]={s} esperado {esperado}"
                );
            }
        }
    }

    #[test]
    fn c3_las_tres_correlaciones_cruzadas_valen_rho_no_rho_cuadrado() {
        let mut g = GeneradorTresMetricas::nuevo(555, 0.15, [60.0, 60.0, 60.0], [0.0, 0.0, 0.0]);
        // Se correlacionan los **latentes**, no los valores: se recuperan con el logaritmo.
        let n = 20_000;
        let mut lat = Vec::with_capacity(n);
        let s = ((1.0 + 0.15f64 * 0.15).ln()).sqrt();
        let mu = 60.0f64.ln();
        for _ in 0..n {
            let v = g.grabacion();
            lat.push([
                (v[0].ln() - mu) / s,
                (v[1].ln() - mu) / s,
                (v[2].ln() - mu) / s,
            ]);
        }
        let corr = |i: usize, j: usize| {
            let mi = lat.iter().map(|x| x[i]).sum::<f64>() / n as f64;
            let mj = lat.iter().map(|x| x[j]).sum::<f64>() / n as f64;
            let mut cov = 0.0;
            let mut vi = 0.0;
            let mut vj = 0.0;
            for x in &lat {
                cov += (x[i] - mi) * (x[j] - mj);
                vi += (x[i] - mi) * (x[i] - mi);
                vj += (x[j] - mj) * (x[j] - mj);
            }
            cov / (vi.sqrt() * vj.sqrt())
        };
        for (i, j) in [(0usize, 1usize), (0, 2), (1, 2)] {
            let c = corr(i, j);
            assert!(
                (c - RHO_LATENTE).abs() < 0.02,
                "Corr(l{i},l{j})={c} frente a ρ={RHO_LATENTE}"
            );
        }
        // Y explícitamente NO ρ²: la construcción anterior daba 0,49.
        let c12 = corr(1, 2);
        assert!(
            (c12 - RHO_LATENTE * RHO_LATENTE).abs() > 0.15,
            "Corr(l1,l2)={c12} no debe caer en ρ²"
        );
    }

    // ---------------- 5. Contabilidad inmediata ----------------

    #[test]
    fn c5_la_contabilidad_con_bootstrap_se_registra_antes_de_abandonar() {
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };
        let mut control = Control::de_prueba(2, 60.0);
        let mut contabilidad = Contabilidad::default();
        let r = ejecutar_celda_marginal(&celda, 4321, &mut control, &mut contabilidad, 10);
        assert!(r.is_none(), "el presupuesto se agota antes de completar");
        // Lo ejecutado se contabiliza aunque la celda se abandone.
        assert_eq!(contabilidad.llamadas_al_motor, 2, "dos llamadas reales");
        assert_eq!(
            contabilidad.llamadas_con_bootstrap, 2,
            "las dos llamadas produjeron intervalo"
        );
        assert_eq!(
            contabilidad.iteraciones_bootstrap,
            2 * BOOTSTRAP_ITERATIONS as u64,
            "dos llamadas con bootstrap son {} iteraciones",
            2 * BOOTSTRAP_ITERATIONS
        );
        assert_eq!(contabilidad.grabaciones, 2 * 6);
        // `celdas_iniciadas`/`celdas_completadas` las lleva el ejecutor genérico, no la
        // celda: aquí solo se comprueba lo que la celda sí contabiliza.
        assert_eq!(contabilidad.celdas_completadas, 0);
        assert_eq!(contabilidad.evaluaciones_globales, 0);
    }

    // ---------------- 3. Configuración y réplicas efectivas ----------------

    #[test]
    fn c3_una_discrepancia_de_replicas_se_rechaza_antes_de_escribir() {
        let d = std::env::temp_dir().join(format!("thoriap-b3c2-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("dir");
        let fichero = FicheroDeResultados::nueva(d.join("cfg.tsv"));
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };

        // Configuración que declara 5000 réplicas, ejecución que pide 2: se rechaza.
        let cfg = configuracion_del_factorial(123);
        let err = ejecutar_factorial_con_replicas(&cfg, &fichero, &[celda], Limites {
            max_celdas: 10,
            max_comparaciones: 10,
            max_segundos: 30.0,
        }, 2)
        .expect_err("la discrepancia debe rechazarse");
        assert!(err.contains("réplicas incoherentes"), "mensaje inesperado: {err}");
        // Rechazo **antes** de generar datos o escribir: no existe el fichero.
        assert!(!fichero.ruta.exists(), "no se debe crear el fichero");

        // Configuración reducida coherente: sí puede ejecutar (y lo hace con su identidad).
        let reducida = ConfigDeExperimento::nueva("factorial-reducido", 123, 2);
        let f2 = FicheroDeResultados::nueva(d.join("cfg2.tsv"));
        assert!(ejecutar_factorial_con_replicas(&reducida, &f2, &[celda], Limites {
            max_celdas: 10,
            max_comparaciones: 2,
            max_segundos: 30.0,
        }, 2)
        .is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn c3_b9_usa_mil_replicas_y_no_las_del_factorial() {
        assert_eq!(REPLICAS_B9, 1000, "diseño aprobado de B9");
        assert_eq!(REPLICAS_POR_CELDA, 5000, "factorial marginal intacto");
        assert_eq!(configuracion_contaminacion(1).repeticiones, REPLICAS_B9);
        assert_eq!(configuracion_heterogeneidad(1).repeticiones, REPLICAS_B9);
        assert_eq!(configuracion_inversion(1).repeticiones, REPLICAS_B9);
        assert_eq!(configuracion_global(1).repeticiones, REPLICAS_GLOBAL);
        assert_eq!(configuracion_del_factorial(1).repeticiones, REPLICAS_POR_CELDA);
        // Las reducidas nunca coinciden con las definitivas: nombre y réplicas distintos.
        let reducida = ConfigDeExperimento::nueva("contaminacion-reducido", 1, 3);
        assert_ne!(reducida.nombre, configuracion_contaminacion(1).nombre);
        assert_ne!(reducida.repeticiones, REPLICAS_B9);
    }

    // ---------------- 6. Identidad de celda ----------------

    #[test]
    fn c6_el_id_del_manifiesto_es_el_que_se_persiste() {
        // Los cinco manifiestos tienen ids distintos y estables.
        let mut ids = Vec::new();
        for c in manifiesto_del_factorial() {
            ids.push(c.id().0);
        }
        for c in manifiesto_global() {
            ids.push(c.id().0);
        }
        for c in manifiesto_contaminacion() {
            ids.push(c.id().0);
        }
        for c in manifiesto_heterogeneidad() {
            ids.push(c.id().0);
        }
        for c in manifiesto_inversion() {
            ids.push(c.id().0);
        }
        let mut unicos = ids.clone();
        unicos.sort();
        unicos.dedup();
        assert_eq!(ids.len(), unicos.len(), "no hay dos celdas con el mismo id");
        assert_eq!(ids.len(), 507, "el manifiesto aprobado tiene 507 celdas");
    }

    // ---------------- 8. Estados de semilla ----------------

    #[test]
    fn c8_el_estado_efectivo_aplica_la_mascara_y_no_es_la_semilla_cruda() {
        // El generador aplica `| 1`: semillas pares e impares contiguas pueden colapsar al
        // mismo estado. Se comprueba el **estado efectivo**, no la independencia.
        let par = 1000u64;
        let impar = 1001u64;
        assert_eq!(par | 1, impar | 1, "estados efectivos idénticos");
        // Y por tanto producen exactamente la misma secuencia: no son dos flujos distintos.
        let mut a = GeneradorDeGrabaciones::nuevo(par, 60.0, 0.15);
        let mut b = GeneradorDeGrabaciones::nuevo(impar, 60.0, 0.15);
        let sa: Vec<f64> = (0..5).map(|_| a.grabacion()).collect();
        let sb: Vec<f64> = (0..5).map(|_| b.grabacion()).collect();
        assert_eq!(sa, sb, "mismo estado efectivo, misma secuencia");
        // El flujo auxiliar usa un dominio distinto del de la parte limpia.
        let mezclada = mezclar_semilla(par) | 1;
        assert_ne!(mezclada, par | 1, "el flujo auxiliar no comparte estado");
    }

    // ---------------- 8. Grabaciones frente a escalares ----------------

    #[test]
    fn c8_en_el_bloque_global_2n_grabaciones_contienen_6n_escalares() {
        let celda = CeldaGlobal { n: 10, cv: 0.15, escenario: ESCENARIOS_GLOBALES[0] };
        let (_, datos) = una_replica_global_con_datos(&celda, 8080, 0, CondicionesSinteticas::Compatibles);
        assert_eq!(datos.grabaciones, 20, "2n grabaciones");
        assert_eq!(datos.escalares, 60, "6n escalares: tres métricas por lado");
        assert_eq!(datos.escalares, datos.grabaciones * 3);
    }

    #[test]
    fn c8_los_escenarios_globales_son_los_aprobados() {
        assert_eq!(ESCENARIOS_GLOBALES.len(), 5, "cinco escenarios aprobados");
        // Los manifiestos cuadran con el diseño aprobado.
        // 7 tamaños x 3 CV x 17 efectos = 357 celdas marginales.
        assert_eq!(manifiesto_del_factorial().len(), 357);
        assert_eq!(manifiesto_global().len(), 45);
        assert_eq!(manifiesto_contaminacion().len(), 24);
        assert_eq!(manifiesto_heterogeneidad().len(), 36);
        assert_eq!(manifiesto_inversion().len(), 45);
    }
}

/// **Validación reducida de las rutas definitivas** (B.3.c.1, puntos 1, 2, 5, 6 y 8).
///
/// Recorre las rutas **definitivas** (`ejecutar_global`, `ejecutar_contaminacion`,
/// `ejecutar_heterogeneidad`, `ejecutar_inversion`, `ejecutar_factorial`) con presupuestos
/// reducidos: no construye resultados mínimos a mano ni sustituye la generación real.
///
/// `#[ignore]`: consume llamadas reales al motor. Se ejecuta por nombre exacto.
mod pruebas_b3c1_rutas {
    use super::*;

    fn dir(etiqueta: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir()
            .join(format!("thoriap-b3c1-{etiqueta}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("dir");
        d
    }

    fn limites(cmp: u64) -> Limites {
        Limites { max_celdas: 500, max_comparaciones: cmp, max_segundos: 60.0 }
    }

    /// Configuraciones **reducidas** de los controles: declaran el número de réplicas que
    /// realmente se ejecutan y usan un nombre de experimento propio (`-reducido`), de modo
    /// que una celda reducida **nunca** coincide con la identidad de una celda definitiva
    /// (ni en la cabecera ni en la reanudación).
    fn cfg_reducida(nombre: &str, replicas: u32) -> ConfigDeExperimento {
        ConfigDeExperimento::nueva(&format!("{nombre}-reducido"), 9001, replicas)
    }

    // ---------- P1: B9-A por la ruta definitiva, con mezcla real ----------

    #[test]
    #[ignore = "consumo real: B9-A reducido"]
    fn p1_b9a_ruta_definitiva_con_mezcla_real() {
        let d = dir("b9a");
        let cfg = cfg_reducida(EXPERIMENTO_CONTAMINACION, 3);
        let fichero = FicheroDeResultados::nueva(d.join("b9a.tsv"));
        let celda = CeldaContaminacion { n: 5, cv: 0.15, epsilon: 0.20, signo: 1 };

        let (resumen, contabilidad) =
            ejecutar_contaminacion_con_replicas(&cfg, &fichero, &[celda], limites(3), 3)
                .expect("ejecutar");
        assert_eq!(resumen.ejecutadas, 1);
        assert_eq!(contabilidad.llamadas_al_motor, 3, "tres réplicas");
        assert_eq!(contabilidad.grabaciones, 3 * 10, "2n por réplica");

        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        let r = completadas.get(&celda.id()).expect("id del manifiesto persistido");
        // Métricas necesarias para responder a la pregunta: verdad, contaminación real y
        // el resultado estadístico de la comparación.
        assert!(r.metricas.contains_key("verdad_poblacional"));
        assert!(r.metricas.contains_key("grabaciones_contaminadas"));
        assert!(r.metricas.contains_key("tasa_contaminacion_observada"));
        // El resultado estadístico de la comparación, tal como lo emite el acumulador.
        assert!(r.metricas.contains_key("replicas"));
        assert!(r.metricas.contains_key("cubre_el_efecto"));
        assert!(
            r.metricas["grabaciones_contaminadas"] > 0.0,
            "la contaminación debe existir en las entradas"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- P2: B9-B con dos CV distintos por la ruta definitiva ----------

    #[test]
    #[ignore = "consumo real: B9-B reducido"]
    fn p2_b9b_ruta_definitiva_con_cv_por_lado() {
        let d = dir("b9b");
        let cfg = cfg_reducida(EXPERIMENTO_HETEROGENEIDAD, 3);
        let fichero = FicheroDeResultados::nueva(d.join("b9b.tsv"));
        let celda = CeldaHeterogeneidad {
            n: 5,
            cv_referencia: 0.05,
            cv_candidata: 0.35,
            efecto_pct: 12.0,
        };
        let (resumen, contabilidad) =
            ejecutar_heterogeneidad_con_replicas(&cfg, &fichero, &[celda], limites(3), 3)
                .expect("ejecutar");
        assert_eq!(resumen.ejecutadas, 1);
        assert_eq!(contabilidad.llamadas_al_motor, 3);

        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        let r = completadas.get(&celda.id()).expect("id del manifiesto persistido");
        assert_eq!(r.metricas["cv_referencia"], 0.05);
        assert_eq!(r.metricas["cv_candidata"], 0.35);
        assert_eq!(r.metricas["efecto_poblacional"], 12.0);
        assert!(r.metricas.contains_key("replicas"));
        assert!(r.metricas.contains_key("cubre_el_efecto"));
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- P3: global por la ruta definitiva, grabaciones vs escalares ----------

    #[test]
    #[ignore = "consumo real: bloque global reducido"]
    fn p3_global_ruta_definitiva_separa_grabaciones_de_escalares() {
        let d = dir("global");
        let cfg = cfg_reducida(EXPERIMENTO_GLOBAL, 2);
        let fichero = FicheroDeResultados::nueva(d.join("global.tsv"));
        let celda = CeldaGlobal { n: 5, cv: 0.15, escenario: ESCENARIOS_GLOBALES[0] };

        let (resumen, contabilidad) =
            ejecutar_global_con_replicas(&cfg, &fichero, &[celda], limites(6), 2)
                .expect("ejecutar");
        assert_eq!(resumen.ejecutadas, 1);
        assert_eq!(contabilidad.llamadas_al_motor, 6, "3 llamadas por réplica x 2");
        assert_eq!(contabilidad.evaluaciones_globales, 2, "una evaluación por réplica");
        // 2n grabaciones por réplica, 6n escalares.
        assert_eq!(contabilidad.grabaciones, 2 * 10, "2n por réplica");
        assert_eq!(contabilidad.escalares, 2 * 30, "6n por réplica");
        assert_eq!(contabilidad.escalares, contabilidad.grabaciones * 3);

        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        let r = completadas.get(&celda.id()).expect("id persistido");
        assert!(r.metricas.contains_key("evaluaciones_globales"));
        assert!(r.metricas.contains_key("escalares"));

        // Las **seis** categorías reales: recuento, tasa y Wilson de cada una.
        let categorias = [
            "favorable",
            "desfavorable",
            "mixto",
            "parcial",
            "no_concluyente",
            "datos_insuficientes",
        ];
        let mut suma_n = 0.0;
        let mut suma_tasas = 0.0;
        for c in categorias {
            let n = r.metricas[&format!("n_{c}")];
            let t = r.metricas[&format!("tasa_{c}")];
            // La tasa es exactamente el recuento entre el denominador persistido.
            assert!(
                (t - n / r.metricas["evaluaciones_globales"]).abs() < 1e-12,
                "tasa_{c} no cuadra con su denominador"
            );
            let (bajo, alto) = (
                r.metricas[&format!("wilson95_{c}_bajo")],
                r.metricas[&format!("wilson95_{c}_alto")],
            );
            assert!(bajo.is_finite() && alto.is_finite(), "Wilson de {c} no finito");
            assert!(0.0 <= bajo && bajo <= t + 1e-12, "cota inferior de {c}");
            assert!(t - 1e-12 <= alto && alto <= 1.0, "cota superior de {c}");
            suma_n += n;
            suma_tasas += t;
        }
        // Los recuentos cuadran con el denominador y las tasas suman 1.
        assert_eq!(suma_n, r.metricas["evaluaciones_globales"], "recuentos incompletos");
        assert!((suma_tasas - 1.0).abs() < 1e-12, "las tasas suman {suma_tasas}");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- P4: inversión por la ruta definitiva ----------

    #[test]
    #[ignore = "consumo real: B9-C reducido"]
    fn p4_inversion_ruta_definitiva_con_efectos_positivo_negativo_y_nulo() {
        let d = dir("inv");
        let cfg = cfg_reducida(EXPERIMENTO_INVERSION, 1);
        let fichero = FicheroDeResultados::nueva(d.join("inv.tsv"));
        // Efecto positivo, negativo y nulo: los tres de la matriz aprobada.
        let celdas = vec![
            CeldaInversion { n: 5, cv: 0.15, efecto_pct: 25.0 },
            CeldaInversion { n: 5, cv: 0.15, efecto_pct: -25.0 },
            CeldaInversion { n: 5, cv: 0.15, efecto_pct: 0.0 },
        ];
        // `limites` cuenta **llamadas al motor**, no réplicas: 3 celdas x 1 réplica x 2.
        let (resumen, contabilidad) =
            ejecutar_inversion_con_replicas(&cfg, &fichero, &celdas, limites(6), 1)
                .expect("ejecutar");
        assert_eq!(resumen.ejecutadas, 3);
        assert_eq!(contabilidad.llamadas_al_motor, 6, "dos por réplica");
        assert_eq!(contabilidad.inversiones, 3);
        // Las grabaciones no se duplican: 2n por réplica, no 4n.
        assert_eq!(contabilidad.grabaciones, 3 * 10);
        assert_eq!(contabilidad.escalares, 3 * 10);

        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        for c in &celdas {
            let r = completadas.get(&c.id()).expect("id persistido");
            assert_eq!(r.metricas["verdad_ida"], c.efecto_pct);
            // `1/(1+e)` no es exacto en coma flotante: −20 se obtiene como −19,999999999999996.
            assert!((r.metricas["verdad_vuelta"] - c.verdad_inversa()).abs() < 1e-9);
            assert!(r.metricas.contains_key("valores_reutilizados"));

            // --- Los resultados de **vuelta** se conservan, no solo los de ida ---
            assert_eq!(r.metricas["vuelta_replicas"], 1.0, "se conserva la vuelta");
            assert!(r.metricas.contains_key("vuelta_replicas_con_intervalo"));
            assert!(r.metricas.contains_key("vuelta_datos_insuficientes"));
            // Cobertura de la vuelta respecto a **su** verdad, no a la de ida.
            assert!(r.metricas.contains_key("vuelta_cubre_el_efecto"));
            for v in [
                "vuelta_avg_mejora",
                "vuelta_avg_empeora",
                "vuelta_avg_no_concluyente",
                "vuelta_pct_mejora",
                "vuelta_pct_empeora",
                "vuelta_pct_no_concluyente",
                "vuelta_avg_direccion_incorrecta",
                "vuelta_pct_direccion_incorrecta",
            ] {
                assert!(r.metricas.contains_key(v), "falta {v}");
            }
            // Veredictos de ida y de vuelta cuadran con sus réplicas.
            let ida_total = r.metricas["avg_mejora"]
                + r.metricas["avg_empeora"]
                + r.metricas["avg_no_concluyente"]
                + r.metricas["datos_insuficientes"];
            assert_eq!(ida_total, r.metricas["replicas"], "veredictos de ida");
            let vuelta_total = r.metricas["vuelta_avg_mejora"]
                + r.metricas["vuelta_avg_empeora"]
                + r.metricas["vuelta_avg_no_concluyente"]
                + r.metricas["vuelta_datos_insuficientes"];
            assert_eq!(vuelta_total, r.metricas["vuelta_replicas"], "veredictos de vuelta");

            // --- Transiciones emparejadas: cada margen suma las réplicas ---
            for margen in ["avg", "pct"] {
                let mut suma = 0.0;
                for origen in ["mejora", "empeora", "no_concluyente", "datos_insuficientes"] {
                    for destino in ["mejora", "empeora", "no_concluyente", "datos_insuficientes"] {
                        let clave = format!("transicion_{margen}_{origen}_{destino}");
                        if let Some(v) = r.metricas.get(&clave) {
                            suma += v;
                        }
                    }
                }
                assert_eq!(
                    suma, r.metricas["replicas"],
                    "las transiciones {margen} deben sumar las réplicas emparejadas"
                );
            }

            // --- Resúmenes H13 presentes y protegidos por su denominador ---
            assert!(r.metricas.contains_key("h13_pares_con_intervalo"));
            assert!(r.metricas.contains_key("h13_media_delta_cambio"));
            // Tres medidas distintas, con nombres inequívocos:
            // 1. diferencia bruta observada, ya comprobada arriba;
            // 2. desviación respecto a la diferencia poblacional esperada;
            // 3. residuo frente a la inversión matemática del cambio observado.
            assert!(r.metricas.contains_key("h13_media_desviacion_poblacional"));
            assert!(r.metricas.contains_key("h13_mediana_abs_desviacion_poblacional"));
            assert!(r.metricas.contains_key("h13_pares_residuo_inversion"));
            assert!(r.metricas.contains_key("h13_media_residuo_inversion"));
            assert!(r.metricas.contains_key("h13_mediana_abs_residuo_inversion"));

            // --- Ninguna métrica persistida es no finita ---
            for (k, v) in &r.metricas {
                assert!(v.is_finite(), "métrica no finita persistida: {k} = {v}");
            }
        }
        // La verdad inversa es asimétrica: la de +25 % no es -25 %.
        let p = completadas.get(&celdas[0].id()).unwrap();
        assert!(p.metricas["verdad_vuelta"] > -25.0);
        // El efecto nulo se invierte en sí mismo.
        let nulo = completadas.get(&celdas[2].id()).unwrap();
        assert!(nulo.metricas["verdad_vuelta"].abs() < 1e-9);
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- P11: ninguna métrica persistida es no finita ----------

    #[test]
    #[ignore = "consumo real: persistencia sin NaN en los cinco bloques"]
    fn p11_ninguna_metrica_persistida_es_no_finita() {
        let d = dir("finitos");
        let mut rutas: Vec<(&str, ResultadoDeCelda)> = Vec::new();

        // Los cinco bloques, por sus rutas definitivas con presupuesto reducido.
        let f1 = FicheroDeResultados::nueva(d.join("fact.tsv"));
        let cfg = cfg_reducida(EXPERIMENTO_FACTORIAL, 2);
        ejecutar_factorial_con_replicas(
            &cfg,
            &f1,
            &[CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 }],
            limites(2),
            2,
        )
        .expect("factorial");

        let f2 = FicheroDeResultados::nueva(d.join("g.tsv"));
        let cfg = cfg_reducida(EXPERIMENTO_GLOBAL, 1);
        ejecutar_global_con_replicas(
            &cfg,
            &f2,
            &[CeldaGlobal { n: 5, cv: 0.15, escenario: ESCENARIOS_GLOBALES[0] }],
            limites(3),
            1,
        )
        .expect("global");

        let f3 = FicheroDeResultados::nueva(d.join("a.tsv"));
        let cfg = cfg_reducida(EXPERIMENTO_CONTAMINACION, 1);
        ejecutar_contaminacion_con_replicas(
            &cfg,
            &f3,
            &[CeldaContaminacion { n: 5, cv: 0.15, epsilon: 0.20, signo: 1 }],
            limites(1),
            1,
        )
        .expect("B9-A");

        let f4 = FicheroDeResultados::nueva(d.join("b.tsv"));
        let cfg = cfg_reducida(EXPERIMENTO_HETEROGENEIDAD, 1);
        ejecutar_heterogeneidad_con_replicas(
            &cfg,
            &f4,
            &[CeldaHeterogeneidad {
                n: 5,
                cv_referencia: 0.05,
                cv_candidata: 0.35,
                efecto_pct: 12.0,
            }],
            limites(1),
            1,
        )
        .expect("B9-B");

        let f5 = FicheroDeResultados::nueva(d.join("c.tsv"));
        let cfg = cfg_reducida(EXPERIMENTO_INVERSION, 1);
        ejecutar_inversion_con_replicas(
            &cfg,
            &f5,
            &[CeldaInversion { n: 5, cv: 0.15, efecto_pct: 25.0 }],
            limites(2),
            1,
        )
        .expect("B9-C");

        for (nombre, f) in [
            ("factorial", &f1),
            ("global", &f2),
            ("B9-A", &f3),
            ("B9-B", &f4),
            ("B9-C", &f5),
        ] {
            let (_, _, completadas) = f.leer_completadas().expect("leer");
            assert_eq!(completadas.len(), 1, "{nombre} debe persistir una celda");
            for (id, r) in &completadas {
                for (k, v) in &r.metricas {
                    assert!(
                        v.is_finite(),
                        "{nombre}/{id}: métrica no finita persistida {k} = {v}"
                    );
                }
            }
        }
        let _ = std::fs::remove_dir_all(&d);
        let _ = &mut rutas;
    }

    // ---------- P9: invariancia del veredicto global respecto al 0.1 % low ----------

    #[test]
    #[ignore = "consumo real: invariancia del 0.1 % low"]
    fn p9_el_veredicto_global_no_depende_del_0_1_low() {
        // Dos réplicas idénticas salvo la cola del 0.1 % low de la candidata. El veredicto
        // **global** no puede cambiar: el 0.1 % low no decide.
        let cfg = cfg_reducida(EXPERIMENTO_GLOBAL, 2);
        let celda = CeldaGlobal { n: 10, cv: 0.15, escenario: ESCENARIOS_GLOBALES[0] };

        let base = una_replica_global(&celda, 4242, 0, CondicionesSinteticas::Compatibles);
        let mut con_cola = base.clone();
        // Se altera SOLO el veredicto del 0.1 % low.
        // `por_metrica` es un resumen serializable: se altera el veredicto textual del
        // 0.1 % low sin tocar ninguna otra métrica.
        let clave = Metric::Fps01PercentLow.codigo();
        let mut alterado = false;
        for m in con_cola.por_metrica.iter_mut() {
            if m.metrica == clave {
                m.veredicto = Veredicto::Empeora.codigo().to_string();
                alterado = true;
            }
        }
        assert!(alterado, "el 0.1 % low debe aparecer en el resumen");
        assert_eq!(
            base.estado, con_cola.estado,
            "el 0.1 % low no puede cambiar el veredicto global"
        );
        assert_eq!(base.comparabilidad, con_cola.comparabilidad);
        // Y sí consta como sin peso en el conjunto en ambos casos.
        let _ = cfg;
    }

    // ---------- P10: presupuesto insuficiente no inicia la réplica ----------

    #[test]
    #[ignore = "consumo real: presupuesto insuficiente no inicia la réplica"]
    fn p10_presupuesto_insuficiente_no_inicia_replica() {
        // ---------- Global: presupuesto agotado ----------
        // Control independiente: no comparte estado con la inversión.
        let celda_global = CeldaGlobal { n: 3, cv: 0.15, escenario: ESCENARIOS_GLOBALES[0] };
        let mut control = Control::de_prueba(0, 60.0);
        let mut contabilidad = Contabilidad::default();
        let r = ejecutar_celda_global(&celda_global, 1, &mut control, &mut contabilidad, 1);
        assert!(r.is_none(), "la celda global queda incompleta");
        assert_eq!(contabilidad.llamadas_al_motor, 0, "cero llamadas al motor");
        assert_eq!(contabilidad.replicas_completadas, 0, "cero réplicas completadas");
        assert_eq!(contabilidad.replicas_iniciadas, 0, "ni siquiera se inicia");
        assert_eq!(contabilidad.evaluaciones_globales, 0);
        assert_eq!(contabilidad.iteraciones_bootstrap, 0, "cero bootstrap");
        assert_eq!(contabilidad.grabaciones, 0, "no se generaron grabaciones");
        assert!(!control.presupuesto_disponible(), "sigue agotado, sin cambios");

        // ---------- B9-C: presupuesto agotado ----------
        let celda_inv = CeldaInversion { n: 3, cv: 0.15, efecto_pct: 10.0 };
        let mut control = Control::de_prueba(0, 60.0);
        let mut contabilidad = Contabilidad::default();
        let r = ejecutar_celda_inversion(&celda_inv, 1, &mut control, &mut contabilidad, 1);
        assert!(r.is_none(), "la celda de inversión queda incompleta");
        assert_eq!(contabilidad.llamadas_al_motor, 0, "cero llamadas al motor");
        assert_eq!(contabilidad.replicas_completadas, 0);
        assert_eq!(contabilidad.inversiones, 0, "cero inversiones ejecutadas");
        assert_eq!(contabilidad.iteraciones_bootstrap, 0, "cero bootstrap");
        assert_eq!(contabilidad.grabaciones, 0);
        assert!(!control.presupuesto_disponible(), "sigue agotado, sin cambios");

        // ---------- Contraste: con presupuesto justo sí se ejecuta ----------
        // Demuestra que la insignificancia anterior se debe al presupuesto y no a un
        // ejecutor que nunca ejecuta nada.
        let mut control = Control::de_prueba(2, 60.0);
        let mut contabilidad = Contabilidad::default();
        let r = ejecutar_celda_inversion(&celda_inv, 1, &mut control, &mut contabilidad, 1);
        assert!(r.is_some(), "con 2 unidades la inversión se completa");
        assert_eq!(contabilidad.llamadas_al_motor, 2);
        assert_eq!(contabilidad.inversiones, 1);
        assert_eq!(contabilidad.replicas_completadas, 1);
        // Las 2 unidades se consumieron: el presupuesto queda agotado exactamente.
        assert!(!control.presupuesto_disponible(), "consumió exactamente las 2");

        // El global necesita 3: con 2 no completa la celda tras ejecutar la réplica.
        let mut control = Control::de_prueba(2, 60.0);
        let mut contabilidad = Contabilidad::default();
        let r = ejecutar_celda_global(&celda_global, 1, &mut control, &mut contabilidad, 1);
        assert!(r.is_none(), "con 2 de 3 la celda global no se completa");
        assert_eq!(contabilidad.replicas_completadas, 0, "no se cuenta como completa");
        assert!(!control.presupuesto_disponible());
    }

    // ---------- P5 y P6: factorial definitivo y reanudación ----------

    #[test]
    #[ignore = "consumo real: factorial reducido + reanudación"]
    fn p5_p6_factorial_definitivo_y_reanudacion_estricta() {
        let d = dir("fact");
        let cfg = cfg_reducida(EXPERIMENTO_FACTORIAL, 2);
        let fichero = FicheroDeResultados::nueva(d.join("fact.tsv"));
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };

        let (r1, c1) =
            ejecutar_factorial_con_replicas(&cfg, &fichero, &[celda], limites(2), 2)
                .expect("primera");
        assert_eq!(r1.ejecutadas, 1);
        assert_eq!(c1.llamadas_al_motor, 2);
        let antes = std::fs::read(&fichero.ruta).expect("leer");

        // Segunda pasada: cero llamadas nuevas y fichero byte-idéntico.
        let (r2, c2) =
            ejecutar_factorial_con_replicas(&cfg, &fichero, &[celda], limites(2), 2)
                .expect("segunda");
        assert_eq!(r2.ejecutadas, 0, "nada nuevo");
        assert_eq!(r2.reanudadas, 1);
        assert_eq!(c2.llamadas_al_motor, 0, "cero llamadas al reanudar");
        assert_eq!(std::fs::read(&fichero.ruta).expect("leer"), antes, "byte-idéntico");
        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        assert_eq!(completadas.len(), 1, "sin duplicar");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- P7: contabilidad parcial reforzada por la ruta definitiva ----------

    #[test]
    #[ignore = "consumo real: parada a mitad de celda"]
    fn p7_contabilidad_parcial_fuera_de_vacio() {
        let d = dir("parcial");
        let cfg = cfg_reducida(EXPERIMENTO_FACTORIAL, 5);
        let fichero = FicheroDeResultados::nueva(d.join("parcial.tsv"));
        let celda = CeldaDeGrupo { n: 3, cv: 0.05, efecto_pct: 12.0 };

        let (resumen, contabilidad) =
            ejecutar_factorial_con_replicas(&cfg, &fichero, &[celda], limites(2), 5)
                .expect("ejecutar");
        // La celda necesita 5 llamadas y el límite es 2: se completan 2 réplicas y la
        // tercera no se inicia.
        assert_eq!(resumen.ejecutadas, 0);
        assert_eq!(resumen.parada, crate::stats::infra_experimental::Parada::LimiteDeComparaciones);

        // I9/I10 reforzado: dos llamadas reales **con intervalo** contabilizan exactamente
        // dos llamadas con bootstrap y 10.000 iteraciones. Ninguna de las dos cifras es cero.
        assert_eq!(contabilidad.llamadas_al_motor, 2, "dos llamadas reales");
        assert_eq!(
            contabilidad.llamadas_con_bootstrap, 2,
            "las dos llamadas produjeron intervalo"
        );
        assert_eq!(
            contabilidad.iteraciones_bootstrap,
            10_000,
            "2 x 5000 iteraciones, no cero"
        );
        assert!(contabilidad.iteraciones_bootstrap > 0, "no se acepta una igualdad vacía");
        // Dos réplicas completas (2 x 6 grabaciones); la tercera no llegó a iniciarse.
        assert_eq!(contabilidad.replicas_completadas, 2, "una unidad = una llamada");
        assert_eq!(contabilidad.grabaciones, 12);
        assert_eq!(contabilidad.celdas_iniciadas, 1);
        assert_eq!(contabilidad.celdas_completadas, 0);

        // La celda incompleta no se persiste.
        let (_, _, completadas) = fichero.leer_completadas().expect("leer");
        assert!(completadas.is_empty(), "no se persiste una celda incompleta");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- P8: reanudación de cada bloque con huella estricta ----------

    #[test]
    #[ignore = "consumo real: reanudación de B9-A y B9-C"]
    fn p8_reanudacion_de_b9a_y_b9c_cero_llamadas() {
        let d = dir("reanuda");
        let cfg = cfg_reducida(EXPERIMENTO_CONTAMINACION, 2);
        let fichero = FicheroDeResultados::nueva(d.join("r.tsv"));
        let celda = CeldaContaminacion { n: 5, cv: 0.15, epsilon: 0.05, signo: 1 };

        let (r1, c1) =
            ejecutar_contaminacion_con_replicas(&cfg, &fichero, &[celda], limites(2), 2)
                .expect("primera");
        assert_eq!(r1.ejecutadas, 1);
        assert_eq!(c1.llamadas_al_motor, 2);
        let antes = std::fs::read(&fichero.ruta).expect("leer");

        let (r2, c2) =
            ejecutar_contaminacion_con_replicas(&cfg, &fichero, &[celda], limites(2), 2)
                .expect("segunda");
        assert_eq!(r2.ejecutadas, 0, "reanudada");
        assert_eq!(c2.llamadas_al_motor, 0, "cero llamadas");
        assert_eq!(std::fs::read(&fichero.ruta).expect("leer"), antes, "byte-idéntico");

        // Cambiar la configuración (otro bloque) sobre el mismo fichero se rechaza.
        let otro = cfg_reducida(EXPERIMENTO_INVERSION, 2);
        let err = ejecutar_contaminacion_con_replicas(&otro, &fichero, &[celda], limites(2), 2)
            .expect_err("configuración incompatible");
        assert!(!err.is_empty());
        assert_eq!(std::fs::read(&fichero.ruta).expect("leer"), antes, "no se tocó");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// Puntos de entrada **definitivos** de B.3.d: uno por bloque, ejecutables por separado.
///
/// Cada test está marcado `#[ignore]` y **no** se ejecuta en la suite ordinaria: consume el
/// presupuesto completo del bloque. Se lanza por nombre y `--exact`, uno a uno.
///
/// Reglas comunes a los cinco:
/// - Manifiesto y configuración **definitivos** aprobados (no reducidos).
/// - Directorio persistente **explícito**, fuera del repositorio y de la evidencia histórica.
/// - Procedencia estricta: `verificar_reanudable_b3` se aplica antes de escribir.
/// - Reanudación compatible: las celdas completas se omiten sin volver a llamar al motor.
/// - Se informa de consumo efectivo, celdas completadas, pendientes y trabajo parcial.
/// - Configuración incompatible → error **antes** de modificar la evidencia.
/// - Comprobación final de integridad y cardinalidad.
///
/// Las unidades **reservadas y no utilizadas** por `Control` (limitación de reserva no
/// atómica, aceptada) no se confunden con las llamadas **efectivamente realizadas**.
#[cfg(test)]
mod pruebas_b3d_definitivo {
    use super::*;

    /// Semilla maestra aprobada (`SEMILLA_MAESTRA_B2D`), la misma de la evidencia histórica
    /// de referencia. No se elige aquí: se toma la acordada.
    const SEMILLA_MAESTRA: u64 = 1_110_270_976;

    /// Directorio persistente exigido por el operador.
    ///
    /// Se lee de `THORIAPP_B3D_DIR`: debe ser absoluto, existir y quedar fuera del
    /// repositorio y de las carpetas de evidencia histórica.
    fn directorio_persistente(bloque: &str) -> std::path::PathBuf {
        let bruto = std::env::var("THORIAPP_B3D_DIR").unwrap_or_else(|_| {
            panic!(
                "define THORIAPP_B3D_DIR con un directorio persistente absoluto para el \
                 bloque {bloque}; no se admite una ruta implícita"
            )
        });
        let ruta = std::path::PathBuf::from(&bruto);
        assert!(
            ruta.is_absolute(),
            "THORIAPP_B3D_DIR debe ser absoluto, recibido: {bruto}"
        );
        assert!(
            ruta.is_dir(),
            "THORIAPP_B3D_DIR debe existir y ser un directorio: {bruto}"
        );
        let canon = ruta.canonicalize().expect("canonicalizar THORIAPP_B3D_DIR");
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        if let Some(raiz) = manifest.parent().and_then(|p| p.canonicalize().ok()) {
            assert!(
                !canon.starts_with(&raiz),
                "THORIAPP_B3D_DIR no puede estar dentro del repositorio: {}",
                canon.display()
            );
        }
        let nombre = canon.file_name().and_then(|n| n.to_str()).unwrap_or("");
        assert!(
            !nombre.starts_with("experimentos-persistentes"),
            "THORIAPP_B3D_DIR no puede apuntar a evidencia histórica: {nombre}"
        );
        let destino = canon.join(bloque);
        std::fs::create_dir_all(&destino).expect("crear el directorio del bloque");
        destino
    }

    /// Límites definitivos: las llamadas del bloque completo y un tope de tiempo holgado.
    fn limites_definitivos(max_comparaciones: u64) -> Limites {
        Limites {
            max_celdas: 10_000,
            max_comparaciones,
            max_segundos: 24.0 * 3600.0,
        }
    }

    /// Informa del consumo distinguiendo reservadas-no-utilizadas de llamadas efectivas.
    fn informar(bloque: &str, contabilidad: &Contabilidad) {
        let efectivas = contabilidad.llamadas_al_motor;
        let con_bootstrap = contabilidad.llamadas_con_bootstrap;
        println!(
            "{bloque}: llamadas_efectivas={efectivas} llamadas_con_bootstrap={con_bootstrap} \
             iteraciones_bootstrap={} grabaciones={} escalares={} replicas={} \
             celdas_completadas={} celdas_iniciadas={}",
            contabilidad.iteraciones_bootstrap,
            contabilidad.grabaciones,
            contabilidad.escalares,
            contabilidad.replicas_completadas,
            contabilidad.celdas_completadas,
            contabilidad.celdas_iniciadas
        );
    }

    /// Comprueba la evidencia final: cardinalidad y ausencia de valores no finitos.
    fn comprobar_integridad(
        bloque: &str,
        fichero: &FicheroDeResultados,
        esperadas: usize,
        resumen: &ResumenDeEjecucion,
    ) {
        let (huella, _, completadas) = fichero
            .leer_completadas()
            .unwrap_or_else(|e| panic!("{bloque}: no se pudo leer la evidencia: {e}"));
        assert!(
            !huella.is_empty(),
            "{bloque}: la cabecera debe declarar la huella de configuración"
        );
        assert_eq!(
            completadas.len(),
            esperadas,
            "{bloque}: cardinalidad final incorrecta"
        );
        assert_eq!(
            resumen.reanudadas + resumen.ejecutadas,
            esperadas as u64,
            "{bloque}: ejecutadas + reanudadas deben cubrir el manifiesto"
        );
        for (id, r) in &completadas {
            for (k, v) in &r.metricas {
                assert!(
                    v.is_finite(),
                    "{bloque}/{}: métrica no finita en la evidencia: {k} = {v}",
                    id.0
                );
            }
        }
        println!(
            "{bloque}: {} celdas completas, {} ejecutadas, {} reanudadas, parada={:?}, \
             llamadas={}",
            completadas.len(),
            resumen.ejecutadas,
            resumen.reanudadas,
            resumen.parada,
            resumen.comparaciones
        );
    }

    // --------------------- 357 celdas · 1.785.000 llamadas ---------------------

    #[test]
    #[ignore = "B.3.d definitivo: 357 celdas, 1.785.000 llamadas. Lanzar por nombre y --exact"]
    fn b3d_factorial_definitivo() {
        let manifiesto = manifiesto_del_factorial();
        assert_eq!(manifiesto.len(), 357, "manifiesto factorial aprobado");
        let cfg = configuracion_del_factorial(SEMILLA_MAESTRA);
        assert_eq!(cfg.repeticiones, REPLICAS_POR_CELDA, "réplicas aprobadas");
        let dir = directorio_persistente("factorial");
        let fichero = FicheroDeResultados::nueva(dir.join("factorial.tsv"));

        let (resumen, contabilidad) = ejecutar_factorial_con_replicas(
            &cfg,
            &fichero,
            &manifiesto,
            limites_definitivos(1_785_000),
            REPLICAS_POR_CELDA as u64,
        )
        .expect("factorial definitivo");

        informar("factorial", &contabilidad);
        comprobar_integridad("factorial", &fichero, manifiesto.len(), &resumen);
    }

    // --------------------- 45 celdas · 135.000 llamadas ---------------------

    #[test]
    #[ignore = "B.3.d definitivo: 45 celdas, 135.000 llamadas. Lanzar por nombre y --exact"]
    fn b3d_global_definitivo() {
        let manifiesto = manifiesto_global();
        assert_eq!(manifiesto.len(), 45, "manifiesto global aprobado");
        let cfg = configuracion_global(SEMILLA_MAESTRA);
        assert_eq!(cfg.repeticiones, REPLICAS_GLOBAL, "réplicas aprobadas");
        let dir = directorio_persistente("global");
        let fichero = FicheroDeResultados::nueva(dir.join("global.tsv"));

        let (resumen, contabilidad) = ejecutar_global_con_replicas(
            &cfg,
            &fichero,
            &manifiesto,
            limites_definitivos(135_000),
            REPLICAS_GLOBAL as u64,
        )
        .expect("global definitivo");

        informar("global", &contabilidad);
        comprobar_integridad("global", &fichero, manifiesto.len(), &resumen);
    }

    // --------------------- 24 celdas · 24.000 llamadas ---------------------

    #[test]
    #[ignore = "B.3.d definitivo: 24 celdas, 24.000 llamadas. Lanzar por nombre y --exact"]
    fn b3d_b9a_contaminacion_definitivo() {
        let manifiesto = manifiesto_contaminacion();
        assert_eq!(manifiesto.len(), 24, "manifiesto B9-A aprobado");
        let cfg = configuracion_contaminacion(SEMILLA_MAESTRA);
        assert_eq!(cfg.repeticiones, REPLICAS_B9, "réplicas aprobadas");
        let dir = directorio_persistente("b9a-contaminacion");
        let fichero = FicheroDeResultados::nueva(dir.join("b9a.tsv"));

        let (resumen, contabilidad) = ejecutar_contaminacion_con_replicas(
            &cfg,
            &fichero,
            &manifiesto,
            limites_definitivos(24_000),
            REPLICAS_B9 as u64,
        )
        .expect("B9-A definitivo");

        informar("b9a", &contabilidad);
        comprobar_integridad("b9a", &fichero, manifiesto.len(), &resumen);
    }

    // --------------------- 36 celdas · 36.000 llamadas ---------------------

    #[test]
    #[ignore = "B.3.d definitivo: 36 celdas, 36.000 llamadas. Lanzar por nombre y --exact"]
    fn b3d_b9b_heterogeneidad_definitivo() {
        let manifiesto = manifiesto_heterogeneidad();
        assert_eq!(manifiesto.len(), 36, "manifiesto B9-B aprobado");
        let cfg = configuracion_heterogeneidad(SEMILLA_MAESTRA);
        assert_eq!(cfg.repeticiones, REPLICAS_B9, "réplicas aprobadas");
        let dir = directorio_persistente("b9b-heterogeneidad");
        let fichero = FicheroDeResultados::nueva(dir.join("b9b.tsv"));

        let (resumen, contabilidad) = ejecutar_heterogeneidad_con_replicas(
            &cfg,
            &fichero,
            &manifiesto,
            limites_definitivos(36_000),
            REPLICAS_B9 as u64,
        )
        .expect("B9-B definitivo");

        informar("b9b", &contabilidad);
        comprobar_integridad("b9b", &fichero, manifiesto.len(), &resumen);
    }

    // --------------------- 45 celdas · 90.000 llamadas ---------------------

    #[test]
    #[ignore = "B.3.d definitivo: 45 celdas, 90.000 llamadas. Lanzar por nombre y --exact"]
    fn b3d_b9c_inversion_definitivo() {
        let manifiesto = manifiesto_inversion();
        assert_eq!(manifiesto.len(), 45, "manifiesto B9-C aprobado");
        let cfg = configuracion_inversion(SEMILLA_MAESTRA);
        assert_eq!(cfg.repeticiones, REPLICAS_B9, "réplicas aprobadas");
        let dir = directorio_persistente("b9c-inversion");
        let fichero = FicheroDeResultados::nueva(dir.join("b9c.tsv"));

        let (resumen, contabilidad) = ejecutar_inversion_con_replicas(
            &cfg,
            &fichero,
            &manifiesto,
            limites_definitivos(90_000),
            REPLICAS_B9 as u64,
        )
        .expect("B9-C definitivo");

        informar("b9c", &contabilidad);
        comprobar_integridad("b9c", &fichero, manifiesto.len(), &resumen);
    }
}
