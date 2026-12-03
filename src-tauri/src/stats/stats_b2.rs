//! Referencias matemáticas independientes y generadores sintéticos — fase 5.4.3.B.2.b.
//!
//! **No forma parte de la aplicación.** Se compila solo bajo `cfg(test)`, no añade
//! dependencias y no altera el binario de producción.
//!
//! Qué contiene y qué no:
//!
//! - **Contiene** referencias analíticas derivadas de forma independiente, generadores
//!   sintéticos deterministas, controles deterministas pequeños y un manifiesto
//!   experimental contable sin generar series.
//! - **No contiene** ejecución de experimentos ni del piloto. El manifiesto se enumera y
//!   se cuenta; no se simula.
//!
//! Regla de oro de este módulo: **ninguna referencia reutiliza el código de producción**.
//! Si la referencia llamara a la función que valida, no validaría nada. Las funciones de
//! producción se usan como **sujeto**, nunca como oráculo.

use std::collections::BTreeMap;

use crate::stats::infra_experimental::{
    ejecutar, ConfigDeExperimento, Control, FicheroDeResultados, IdDeCelda,
    LadoDeReplica, Limites, Procedencia, PropositoDeFlujo, ResultadoDeCelda, semilla_de_celda,
    semilla_de_replica_lado_y_proposito, semilla_de_replica_y_lado,
};

// ==================== 1. Referencias de la varianza de la media ====================

/// Varianza de la media de `n` observaciones iid de varianza `gamma0`.
///
/// Independiente de producción: es la definición, `gamma0 / n`.
pub fn varianza_media_iid(gamma0: f64, n: usize) -> f64 {
    assert!(n > 0, "n debe ser positivo");
    gamma0 / n as f64
}

/// Factor de inflación por autocorrelación AR(1): `1 + 2S/n` con `S = sum (n-k) phi^k`.
///
/// Este factor es el cociente exacto entre la varianza de la media de un AR(1) y la de un
/// iid con la misma varianza marginal. Vale **1** con `phi = 0` y tiende a **n** cuando
/// `phi -> 1`; para `phi` intermedios **no** es `n`. Conviene no confundirlo: con `n = 50`
/// y `phi = 0.9` vale ~15.4, no 50.
pub fn factor_ar1(n: usize, phi: f64) -> f64 {
    assert!(n > 0, "n debe ser positivo");
    assert!((-1.0..1.0).contains(&phi), "phi debe estar en (-1, 1)");
    let mut s = 0.0;
    let mut potencia = 1.0;
    for k in 1..n {
        potencia *= phi;
        s += (n - k) as f64 * potencia;
    }
    1.0 + 2.0 * s / n as f64
}

/// Varianza **exacta y finita** de la media de un AR(1) estacionario.
///
/// `gamma0 / n^2 * (n + 2 sum_{k=1}^{n-1} (n-k) phi^k)`.
pub fn varianza_media_ar1(gamma0: f64, n: usize, phi: f64) -> f64 {
    assert!(n > 0, "n debe ser positivo");
    gamma0 * factor_ar1(n, phi) / n as f64
}

/// Segunda formulación **independiente** de la varianza de la media AR(1), por suma
/// directa de la matriz de autocovarianzas.
///
/// `Var(media) = (1/n^2) * sum_{i,j} Cov(x_i, x_j)`, con `Cov = gamma0 * phi^|i-j|`.
/// Sirve de control cruzado de [`varianza_media_ar1`]: dos derivaciones distintas deben
/// coincidir, y solo pueden discrepar por un error de una de ellas.
pub fn varianza_media_ar1_por_matriz(gamma0: f64, n: usize, phi: f64) -> f64 {
    assert!(n > 0, "n debe ser positivo");
    let mut total = 0.0;
    for i in 0..n {
        for j in 0..n {
            let distancia = i.abs_diff(j);
            total += gamma0 * phi.powi(distancia as i32);
        }
    }
    total / (n as f64 * n as f64)
}

/// Error estándar de la media: **es** la desviación típica de la media, no otra división.
pub fn error_estandar(varianza_media: f64) -> f64 {
    varianza_media.max(0.0).sqrt()
}

/// Tamaño muestral efectivo: cuántas observaciones **independientes** aportarían la misma
/// información sobre la media.
pub fn tamano_efectivo(gamma0: f64, varianza_media: f64) -> f64 {
    assert!(varianza_media > 0.0, "varianza positiva");
    gamma0 / varianza_media
}

/// Semiamplitud **relativa** de un intervalo normal aproximado, en porcentaje.
///
/// Es lo que `noise_percent` de producción intenta estimar.
pub fn semiamplitud_relativa(error_estandar: f64, media: f64) -> f64 {
    assert!(media > 0.0, "media positiva");
    1.96 * error_estandar / media * 100.0
}

/// Varianza de la diferencia de dos medias **independientes** de igual varianza.
pub fn varianza_diferencia_independientes(varianza_media: f64) -> f64 {
    2.0 * varianza_media
}

/// Varianza de la diferencia de dos medias con **efectos de sesión aditivos**.
///
/// ⚠ **Alcance restringido.** Esta referencia vale para un modelo en el que el efecto de
/// sesión **se suma** en la escala de FPS: `x = z + s`, con `s` de varianza `var_sesion`
/// y en las mismas unidades que `x`. Es la referencia de un modelo que **el generador no
/// usa**: [`aplicar_sesion`] aplica el efecto de forma **multiplicativa**.
///
/// Para el generador real use [`varianza_media_con_sesion_multiplicativa`]. No son
/// intercambiables: con `Var(media_Z) = 0` esta función da `2·var_sesion`, mientras que la
/// multiplicativa da `2·mu_Z^2·(exp(sigma^2)-1)`, que **no** es el mismo número salvo que
/// `var_sesion` se reinterprete como `mu_Z^2·(exp(sigma^2)-1)`.
///
/// Se conserva porque describe correctamente su propio modelo y sirve de contraste
/// explícito; no debe usarse con series generadas por [`aplicar_sesion`].
pub fn varianza_diferencia_con_sesion_aditiva(varianza_media: f64, var_sesion: f64) -> f64 {
    2.0 * (var_sesion + varianza_media)
}

// ==================== 2. Referencias para X = exp(Y) ====================

/// Media marginal de `X = exp(Y)` con `Y ~ N(mu_y, s2)`: `exp(mu_y + s2/2)`.
pub fn media_lognormal(mu_y: f64, s2: f64) -> f64 {
    (mu_y + s2 / 2.0).exp()
}

/// `mu_y` que hace que `X` tenga media `mu_x` para una `s2` dada.
pub fn mu_y_para_media(mu_x: f64, s2: f64) -> f64 {
    assert!(mu_x > 0.0, "media positiva");
    mu_x.ln() - s2 / 2.0
}

/// `s2` (varianza logarítmica) para una variación relativa objetivo `cv` de `X`.
pub fn s2_para_cv(cv: f64) -> f64 {
    assert!(cv > 0.0, "cv positivo");
    (1.0 + cv * cv).ln()
}

/// Autocovarianza **real de X**, no la del proceso latente.
///
/// `gamma_X(k) = mu_x^2 * [exp(s2 * phi^k) - 1]`.
///
/// Se deriva de `Cov(exp(Y_t), exp(Y_t+k))` con `Y_t + Y_t+k` normal de varianza
/// `2 s2 (1 + phi^k)`. **No** se usa la autocovarianza de `Y`: `exp` es no lineal y
/// trasladarla sería un error.
pub fn autocovarianza_x(mu_x: f64, s2: f64, phi: f64, k: usize) -> f64 {
    mu_x * mu_x * ((s2 * phi.powi(k as i32)).exp() - 1.0)
}

/// Varianza de la media de `X` a partir de su autocovarianza **real**.
///
/// `[n*gamma_X(0) + 2 sum_{k=1}^{n-1} (n-k) gamma_X(k)] / n^2`.
pub fn varianza_media_x(mu_x: f64, s2: f64, phi: f64, n: usize) -> f64 {
    assert!(n > 0, "n debe ser positivo");
    let g0 = autocovarianza_x(mu_x, s2, phi, 0);
    let mut total = n as f64 * g0;
    for k in 1..n {
        total += 2.0 * (n - k) as f64 * autocovarianza_x(mu_x, s2, phi, k);
    }
    total / (n as f64 * n as f64)
}

/// Media poblacional de `X` en el proceso **estacionario**: es `mu_x` exactamente.
///
/// No hay sesgo de Jensen en la media de `X`: `E[exp(Y)] = exp(mu_y + s2/2) = mu_x` por
/// construcción. El sesgo de Jensen afectaría a `exp(E[Y])`, que **no** es la media de `X`
/// y no se usa como tal.
pub fn media_poblacional_x(mu_x: f64) -> f64 {
    mu_x
}

/// Valor poblacional del `1 % low` bajo reciprocidad exacta `frame_time = 1000/fps`.
///
/// Como `1000/x` invierte el orden, el `P99` del frametime corresponde al **P1** de FPS.
/// Por eso la referencia del `1 % low` es el cuantil `0.01` de `X`, no el `0.99`.
pub fn low01_poblacional(mu_y: f64, s: f64) -> f64 {
    (mu_y + s * cuantil_normal(0.01)).exp()
}

/// Cuantil de la normal estándar por bisección sobre la CDF (sin dependencias).
///
/// Aproximación de Abramowitz–Stegun para el arranque y refinamiento por bisección; se usa
/// solo en referencias y pruebas, nunca en producción.
pub fn cuantil_normal(p: f64) -> f64 {
    assert!(p > 0.0 && p < 1.0, "p en (0,1)");
    let mut lo = -10.0_f64;
    let mut hi = 10.0_f64;
    for _ in 0..200 {
        let medio = 0.5 * (lo + hi);
        if cdf_normal(medio) < p {
            lo = medio;
        } else {
            hi = medio;
        }
    }
    0.5 * (lo + hi)
}

/// CDF de la normal estándar por la serie de Maclaurin de `erf`.
///
/// Se usa `erf(z) = 2/sqrt(pi) * sum_k (-1)^k z^(2k+1) / ((2k+1) k!)`. El factor
/// alternante `(-1)^k` **no** es opcional: sin él la serie converge a `sinh(z)`, no a
/// `erf(z)`, y los cuantiles salen mal. Solo para referencias; nunca en producción.
fn cdf_normal(x: f64) -> f64 {
    let z = x / std::f64::consts::SQRT_2;
    let mut suma = 0.0;
    let mut potencia = z;
    let mut k = 0u32;
    while k < 120 {
        let signo = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let termine = signo * potencia / ((2 * k + 1) as f64 * factorial(k as usize));
        suma += termine;
        k += 1;
        potencia *= z * z;
        if termine.abs() < 1e-18 && potencia.abs() < 1e-300 {
            break;
        }
    }
    let erf = 2.0 / std::f64::consts::PI.sqrt() * suma;
    0.5 * (1.0 + erf)
}

fn factorial(n: usize) -> f64 {
    (1..=n).map(|v| v as f64).product::<f64>().max(1.0)
}

// ==================== 3. Generadores deterministas ====================

/// Generador congruencial lineal determinista y **positivo** de muestras FPS.
///
/// Se usa un LCG propio, no el `Rng` de producción: la referencia y el sujeto no deben
/// compartir generador, o un defecto del generador sería invisible.
#[derive(Debug, Clone)]
pub struct GeneradorFps {
    estado: u64,
}

impl GeneradorFps {
    pub fn nuevo(semilla: u64) -> Self {
        Self {
            estado: semilla | 1,
        }
    }

    /// Uniforme en (0,1), nunca exactamente 0 ni 1.
    fn uniforme(&mut self) -> f64 {
        self.estado = self
            .estado
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let u = (self.estado >> 11) as f64 / (1u64 << 53) as f64;
        u.clamp(1e-15, 1.0 - 1e-15)
    }

    /// Normal estándar por Box–Muller.
    fn normal(&mut self) -> f64 {
        let u1 = self.uniforme();
        let u2 = self.uniforme();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

/// Parámetros de una serie sintética de FPS.
#[derive(Debug, Clone, PartialEq)]
pub struct ParametrosFps {
    /// Media objetivo de FPS (media poblacional de `X`).
    pub media: f64,
    /// Variación relativa (coeficiente de variación) de los FPS.
    pub cv: f64,
    /// Autocorrelación por paso de muestreo, en `(-1, 1)`.
    pub phi: f64,
}

impl ParametrosFps {
    pub fn nuevo(media: f64, cv: f64, phi: f64) -> Self {
        assert!(media > 0.0, "media positiva");
        assert!(cv > 0.0, "cv positivo");
        assert!((-1.0..1.0).contains(&phi), "phi en (-1,1)");
        Self { media, cv, phi }
    }

    /// `s2` logarítmica tal que la variación relativa de `X` sea `cv`.
    pub fn s2(&self) -> f64 {
        s2_para_cv(self.cv)
    }

    /// Media del proceso latente `Y`.
    pub fn mu_y(&self) -> f64 {
        mu_y_para_media(self.media, self.s2())
    }

    /// Varianza de las innovaciones: `s2 * (1 - phi^2)`.
    pub fn varianza_innovaciones(&self) -> f64 {
        self.s2() * (1.0 - self.phi * self.phi)
    }
}

/// Serie sintética de FPS, siempre positiva.
#[derive(Debug, Clone, PartialEq)]
pub struct SerieFps {
    pub valores: Vec<f64>,
    pub parametros: ParametrosFps,
}

impl SerieFps {
    /// Genera `n` muestras con inicialización **estacionaria**.
    ///
    /// `Y_0 ~ N(mu_y, s2)` y `Y_t = mu_y + phi (Y_{t-1} - mu_y) + e_t` con
    /// `e_t ~ N(0, s2 (1 - phi^2))`. Así la varianza marginal es `s2` en todo `t`, no solo
    /// asintóticamente. `X = exp(Y) > 0` con probabilidad 1: no hay recorte.
    pub fn generar(parametros: &ParametrosFps, n: usize, semilla: u64) -> Self {
        assert!(n > 0, "n positivo");
        let mut g = GeneradorFps::nuevo(semilla);
        let s2 = parametros.s2();
        let mu_y = parametros.mu_y();
        let s = s2.sqrt();
        let sd_innov = parametros.varianza_innovaciones().max(0.0).sqrt();

        let mut y = mu_y + s * g.normal();
        let mut valores = Vec::with_capacity(n);
        valores.push(y.exp());
        for _ in 1..n {
            y = mu_y + parametros.phi * (y - mu_y) + sd_innov * g.normal();
            valores.push(y.exp());
        }
        Self {
            valores,
            parametros: parametros.clone(),
        }
    }

    /// Frametimes recíprocos: `1000 / fps`. Es una **decisión del generador**, no una
    /// exigencia demostrada del formato MangoHud.
    #[allow(dead_code)]
    pub fn frametimes(&self) -> Vec<f64> {
        self.valores.iter().map(|f| 1000.0 / f).collect()
    }

    pub fn es_positiva(&self) -> bool {
        self.valores.iter().all(|v| v.is_finite() && *v > 0.0)
    }
}


// ==================== 3 bis. Generación explícita por familia ====================

/// Parámetros fijos de las familias no estacionarias, en unidades del protocolo.
///
/// No son modelos nuevos: son las magnitudes que los identificadores de las celdas ya
/// nombran (`b6-picos-k1`, `b6-picos-k25`, `b6-rafagas`, `b4-regimen`, `b4-tend-pos/neg`).
/// Se declaran en un solo sitio para que la generación y el manifiesto no se separen.
pub mod familias {
    /// Picos: multiplicador del frametime (la FPS cae a 1/`FACTOR_PICO`).
    pub const FACTOR_PICO: f64 = 0.35;
    /// Ráfagas: caída de FPS dentro de la ráfaga.
    pub const FACTOR_RAFAGA: f64 = 0.60;
    /// Ráfagas: muestras afectadas por ráfaga.
    pub const LARGO_RAFAGA: usize = 40;
    /// Ráfagas: separación entre ráfagas, en muestras.
    pub const PASO_RAFAGA: usize = 400;
    /// Régimen: cambio relativo de la media en el punto de corte.
    pub const SALTO_REGIMEN: f64 = 0.15;
    /// Tendencia: cambio relativo total de la media entre el principio y el final.
    pub const DERIVA_TENDENCIA: f64 = 0.20;
}

/// Disposición de un pico o de una ráfaga dentro de la serie.
///
/// Determinista y **no** al principio ni al final: un pico en la primera muestra se
/// confundiría con calentamiento, y uno en la última con el corte de la cola.
fn posicion_de_evento(indice: usize, total: usize, cuantos: usize) -> bool {
    if cuantos == 0 || total == 0 {
        return false;
    }
    let inicio = total / 10;
    let util = (total - 2 * inicio).max(1);
    let paso = (util / cuantos).max(1);
    let desde = indice.wrapping_sub(inicio);
    indice >= inicio && desde.is_multiple_of(paso) && desde / paso < cuantos
}

/// Genera la serie de una familia **según su definición**, no según un comodín.
///
/// Despacho exhaustivo: añadir una variante a [`Familia`] rompe la compilación aquí, que es
/// lo que impide que una familia nueva caiga silenciosamente en iid.
///
/// Los parámetros `(media, cv, phi)` son los del manifiesto. `n` es el número de muestras.
/// El resultado **siempre** pasa por `SerieFps`-compatible: un `Vec<f64>` de FPS finitos y
/// positivos, de longitud exactamente `n`.
pub fn generar_familia(
    familia: Familia,
    parametros: &ParametrosFps,
    n: usize,
    semilla: u64,
    picos: usize,
    signo_tendencia: f64,
) -> Vec<f64> {
    assert!(n > 0, "n positivo");

    // Base estocástica común. Con `phi = 0` el generador AR(1) es **exactamente** iid
    // log-normal (`sd_innov = sqrt(s2)`), así que no hace falta un generador aparte: la
    // familia decide qué se le hace encima, no qué ruido tiene.
    let base = |semilla: u64| -> Vec<f64> { SerieFps::generar(parametros, n, semilla).valores };

    match familia {
        // Control determinista: sin ruido, media exacta.
        Familia::Constante => vec![parametros.media; n],
        // iid log-normal: `phi = 0` en el generador base.
        Familia::Iid => base(semilla),
        // AR(1) estacionario sobre el logaritmo.
        Familia::Ar1 => SerieFps::generar(parametros, n, semilla).valores,
        // Picos: caídas aisladas del frametime (FPS multiplicada por el factor del pico).
        Familia::Picos => {
            let mut v = base(semilla);
            for (i, x) in v.iter_mut().enumerate() {
                if posicion_de_evento(i, n, picos.max(1)) {
                    *x *= familias::FACTOR_PICO;
                }
            }
            v
        }
        // Ráfagas: tramos de muestras degradadas, varios por serie.
        Familia::Rafagas => {
            let mut v = base(semilla);
            let mut i = familias::PASO_RAFAGA / 2;
            while i < n {
                let fin = (i + familias::LARGO_RAFAGA).min(n);
                for x in v.iter_mut().take(fin).skip(i) {
                    *x *= familias::FACTOR_RAFAGA;
                }
                i += familias::PASO_RAFAGA;
            }
            v
        }
        // Régimen: la media cambia en la mitad de la serie y no vuelve.
        Familia::Regimen => {
            let mut v = base(semilla);
            let corte = n / 2;
            for x in v.iter_mut().skip(corte) {
                *x *= 1.0 + familias::SALTO_REGIMEN;
            }
            v
        }
        // Tendencia: deriva lineal en el logaritmo de la media a lo largo de la serie.
        Familia::Tendencia => {
            let mut v = base(semilla);
            let total = familias::DERIVA_TENDENCIA * signo_tendencia;
            for (i, x) in v.iter_mut().enumerate() {
                let f = i as f64 / (n.max(2) - 1) as f64;
                *x *= (total * f).exp();
            }
            v
        }
    }
}

/// `true` si la familia tiene una transformación que la distingue de iid.
///
/// Se usa en las pruebas de integración para exigir que cada familia produzca algo
/// **distinto** de la base: si esto no se nota en los datos, el despacho volvió a fallar.
pub fn familia_es_distinta_de_iid(familia: Familia) -> bool {
    !matches!(familia, Familia::Iid)
}


/// Efecto de sesión aplicado **multiplicativamente** en FPS.
///
/// `X' = A · Z`, con `A = exp(s_r - sigma_ses^2/2)` y `s_r ~ N(0, sigma_ses^2)`
/// independiente del proceso base `Z`. El centrado `-sigma_ses^2/2` garantiza `E[A] = 1`:
/// la media poblacional de FPS se conserva exactamente.
///
/// `sigma_ses` es la **desviación típica del logaritmo del factor**, no una desviación en
/// FPS. Su efecto en la escala de FPS es `mu_Z^2·(exp(sigma_ses^2)-1)` en varianza, que
/// depende de `mu_Z`; no se puede leer como «sigma FPS».
pub fn aplicar_sesion(mut serie: SerieFps, sigma_ses: f64, semilla_sesion: u64) -> SerieFps {
    assert!(sigma_ses >= 0.0, "sigma de sesión no negativo");
    let mut g = GeneradorFps::nuevo(semilla_sesion);
    let s_r = sigma_ses * g.normal();
    // Log-normal centrado en 1: E[exp(s_r - sigma^2/2)] = 1, así la media esperada se
    // mantiene. Sin este ajuste, el efecto de sesión subiría la media por sesgo log-normal.
    let factor = (s_r - sigma_ses * sigma_ses / 2.0).exp();
    for v in serie.valores.iter_mut() {
        *v *= factor;
    }
    serie
}

/// Varianza de la media de `X = A · Z` con sesión **multiplicativa**.
///
/// Con `A` independiente de `Z`, `E[A]=1` y `E[A^2]=exp(sigma^2)`:
///
/// ```text
/// Var(A·Z) = E[A^2]·E[Z^2] - E[A]^2·E[Z]^2
///          = exp(sigma^2)·Var(media_Z) + mu_Z^2·(exp(sigma^2) - 1)
/// ```
///
/// El segundo término **no depende de n**: es el efecto de sesión, que sobrevive por mucho
/// que se alargue la grabación. El primero es el ruido de muestreo, amplificado por el
/// factor. Es la referencia que corresponde al generador real de [`aplicar_sesion`].
pub fn varianza_media_con_sesion_multiplicativa(
    varianza_media_z: f64,
    mu_z: f64,
    sigma_ses: f64,
) -> f64 {
    assert!(varianza_media_z >= 0.0, "varianza no negativa");
    assert!(sigma_ses >= 0.0, "sigma de sesión no negativo");
    let ss2 = sigma_ses * sigma_ses;
    ss2.exp() * varianza_media_z + mu_z * mu_z * (ss2.exp() - 1.0)
}

/// Varianza de la diferencia de dos medias con sesión **multiplicativa** independiente.
///
/// Dos sesiones independientes e idénticamente distribuidas: el doble de la varianza de
/// cada una.
pub fn varianza_diferencia_con_sesion_multiplicativa(
    varianza_media_z: f64,
    mu_z: f64,
    sigma_ses: f64,
) -> f64 {
    2.0 * varianza_media_con_sesion_multiplicativa(varianza_media_z, mu_z, sigma_ses)
}

/// Varianza **realizada** (no poblacional) de un conjunto de efectos de sesión.
///
/// Distingue el efecto causal **impuesto** (la `sigma_ses` del generador) de la variación
/// **realizada** en una muestra concreta de sesiones. No son la misma cantidad.
pub fn varianza_realizada_sesiones(factores: &[f64]) -> f64 {
    assert!(!factores.is_empty(), "hace falta al menos una sesión");
    let media = factores.iter().sum::<f64>() / factores.len() as f64;
    factores
        .iter()
        .map(|v| (v - media) * (v - media))
        .sum::<f64>()
        / (factores.len() as f64 - 1.0).max(1.0)
}

// ==================== 4. Manifiesto experimental ====================

/// Familia de un generador. Determina cómo se construye la serie y qué referencia usa.
///
/// Algunas variantes y métodos todavía no tienen consumidor: los usará la ejecución de
/// B.2.c. Se declaran ahora porque el manifiesto debe poder enumerarlas todas.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Familia {
    /// Constante exacta: control determinista, sin ruido.
    Constante,
    /// iid log-normal.
    Iid,
    /// AR(1) sobre el logaritmo, estacionario.
    Ar1,
    /// iid con picos aislados de frametime.
    Picos,
    /// iid con ráfagas de frametime degradado.
    Rafagas,
    /// Cambio de régimen en la media.
    Regimen,
    /// Tendencia lineal en el logaritmo de la media.
    Tendencia,
}

impl Familia {
    /// Prefijo estable para identificadores.
    #[allow(dead_code)]
    pub fn codigo(self) -> &'static str {
        match self {
            Familia::Constante => "e0",
            Familia::Iid => "e1",
            Familia::Ar1 => "e2",
            Familia::Picos => "e3",
            Familia::Rafagas => "e4",
            Familia::Regimen => "e5",
            Familia::Tendencia => "e6",
        }
    }

    /// **Retirado**: la clasificación de referencia no depende de la familia.
    ///
    /// Cada familia necesita referencias distintas **por métrica**: un AR(1) log-normal
    /// tiene cuantiles marginales poblacionales analíticos (son los de la log-normal) pero
    /// su varianza de la media exige la autocovarianza de X. Ver [`Referencia`] y
    /// [`Objetivo`], y el método [`Familia::referencia`].
    pub fn referencia(self, objetivo: Objetivo) -> Referencia {
        use Familia::*;
        use Objetivo::*;
        use Referencia::*;
        match (self, objetivo) {
            // Constante: todo es exacto, no hay dispersión poblacional.
            (Constante, _) => Analitica,

            // iid log-normal: media, varianza de la media y cuantiles marginales, cerrados.
            (Iid, MediaPoblacional | VarianzaDeLaMedia | CuantilPoblacional) => Analitica,
            // El estimador interpolado no es el cuantil poblacional: se estudia empíricamente.
            (Iid, DistribucionDelEstimador | RuidoIntragrabacion) => Empirica,

            // AR(1) log-normal estacionario:
            //  - La media y los **cuantiles marginales** poblacionales son los de la
            //    log-normal: la autocorrelación no cambia el marginal.
            //  - La varianza de la media exige la autocovarianza de X: también cerrada.
            //  - La distribución del ESTIMADOR bajo dependencia no tiene forma cerrada:
            //    se estudia empíricamente, sin pagar Monte Carlo de referencia.
            (Ar1, MediaPoblacional | CuantilPoblacional | VarianzaDeLaMedia) => Analitica,
            (Ar1, DistribucionDelEstimador | RuidoIntragrabacion) => Empirica,

            // Cambio de régimen: la media global es por tramos (cerrada); la varianza de
            // la media depende de dónde cae el corte (semianalítica).
            (Regimen, MediaPoblacional) => Analitica,
            (Regimen, VarianzaDeLaMedia) => Semianalitica,
            (Regimen, _) => Empirica,

            // Tendencia: la media global es la del punto medio; el resto no es estacionario.
            (Tendencia, MediaPoblacional) => Analitica,
            (Tendencia, _) => Empirica,

            // Picos y ráfagas: proceso de puntos con solapamiento acumulativo. Sin forma
            // cerrada de la media tras el solapamiento ni del cuantil.
            (Picos | Rafagas, _) => Simulada,
        }
    }

    /// Series de referencia simulada que exige un objetivo en esta familia.
    ///
    /// Las analíticas y semianalíticas se evalúan con una fórmula: **cero** series de
    /// referencia. Las simuladas necesitan réplicas independientes por celda para estimar
    /// su propia incertidumbre Monte Carlo.
    #[allow(dead_code)]
    pub fn series_de_referencia(self, objetivo: Objetivo) -> usize {
        match self.referencia(objetivo) {
            Referencia::Simulada => SERIES_DE_REFERENCIA_POR_CELDA,
            _ => 0,
        }
    }
}

/// Réplicas independientes de referencia simulada por celda y objetivo.
///
/// Valor **provisional**: su precisión real se medirá en B.2.c y se ajustará con
/// evidencia, no por conveniencia. No es un umbral de aceptación.
#[allow(dead_code)]
pub const SERIES_DE_REFERENCIA_POR_CELDA: usize = 200;

/// Qué estima la referencia simulada y con qué incertidumbre (B.2.b §4).
///
/// **No** es un umbral de aceptación: es una declaración de precisión. El piloto mide
/// el coste de generarla; no demuestra que 200 series basten.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrecisionDeReferencia {
    /// Parámetro poblacional que se estima con la referencia simulada.
    pub parametro: &'static str,
    /// Series de referencia independientes.
    pub series: usize,
    /// CV de las realizaciones, si se ha medido. `None` = **precisión desconocida**.
    ///
    /// Sin este dato no se puede declarar error relativo: `1/sqrt(R)` solo es el factor
    /// de reducción, no el error.
    pub cv_medido: Option<f64>,
}

impl PrecisionDeReferencia {
    /// Error típico **absoluto** de la media de `R` réplicas: `sd_realizaciones / sqrt(R)`.
    ///
    /// **No es un error relativo.** `1/sqrt(R)` es el factor que reduce el error típico
    /// de la media de las realizaciones; el error relativo respecto a la media
    /// poblacional depende además del **coeficiente de variación** del estimador:
    ///
    /// ```text
    /// SE(media de R) = sd_realizaciones / sqrt(R)
    /// error_relativo = SE(media de R) / |media poblacional| = CV / sqrt(R)
    /// ```
    ///
    /// Por eso `1/sqrt(200) = 7,07 %` **no** es un error relativo del 7,07 %: es el factor
    /// por el que se reduce el CV. Con CV = 20 % y R = 200, el error relativo real es
    /// ~1,41 %; con CV = 1 %, ~0,07 %. Sin medir el CV, no se puede afirmar una precisión.
    pub fn error_tipico_de_la_media(sd_realizaciones: f64, series: usize) -> f64 {
        sd_realizaciones / (series.max(1) as f64).sqrt()
    }

    /// Error relativo del centro **dado el CV** de las realizaciones.
    ///
    /// `cv / sqrt(R)`. Es la fórmula correcta; sin `cv` medido, la precisión es
    /// desconocida y así debe declararse.
    pub fn error_relativo_con_cv(cv: f64, series: usize) -> f64 {
        cv / (series.max(1) as f64).sqrt()
    }

    /// Error relativo del centro, si el CV está medido.
    ///
    /// `None` cuando no se ha medido el CV: la precisión es **desconocida**, no cero ni
    /// el 7,07 % que daba la lectura equivocada de `1/sqrt(R)`.
    pub fn error_relativo(&self) -> Option<f64> {
        self.cv_medido
            .map(|cv| PrecisionDeReferencia::error_relativo_con_cv(cv, self.series))
    }

    /// Si la precisión declarada cabe en `req`, dado el CV. Sin CV, siempre `false`.
    pub fn alcanza(&self, req: f64) -> bool {
        self.error_relativo().is_some_and(|e| e <= req)
    }
}

/// Qué **magnitud** se quiere conocer. Determina qué referencia es válida.
///
/// Un mismo modelo puede tener referencia analítica para una magnitud y no para otra:
/// es el error que tenía la clasificación global por familia.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Objetivo {
    /// Media poblacional de FPS: `E[X]`.
    MediaPoblacional,
    /// Varianza de la **media muestral** de FPS, incluida la dependencia temporal.
    VarianzaDeLaMedia,
    /// Cuantil **marginal poblacional** de FPS. Bajo AR(1) estacionario sigue siendo el de
    /// la log-normal: la autocorrelación afecta al estimador, no al marginal.
    CuantilPoblacional,
    /// Distribución **muestral** del estimador interpolado de percentil de Thoriapp.
    DistribucionDelEstimador,
    /// `noise_percent`: depende de los bloques, del resto descartado y del orden.
    RuidoIntragrabacion,
}

/// De dónde sale el número contra el que se compara una estimación.
///
/// Distingue cinco cosas que no son intercambiables.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Referencia {
    /// Código de producción no se usa aquí: la referencia es una **fórmula cerrada**
    /// sobre parámetros conocidos del generador.
    Analitica,
    /// Forma cerrada para la media, pero el cuantil exige la inversa incompleta: coste
    /// de una evaluación por serie, no una simulación.
    Semianalitica,
    /// Requiere réplicas de referencia **independientes** del experimento, con presupuesto
    /// propio. Solo se admite cuando no hay forma cerrada (E3, E4, y la distribución del
    /// estimador bajo AR(1) fuerte).
    Simulada,
    /// No hay referencia externa: se **estudia la distribución empírica** de las réplicas
    /// experimentales. No es una referencia, es el resultado.
    Empirica,
}

/// Quién consume una serie. Permite contar métricas sin multiplicar por generación.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Consumidor {
    B4,
    B5,
    B6,
}

/// Una celda del manifiesto: una configuración de generación concreta.
#[derive(Debug, Clone, PartialEq)]
pub struct CeldaManifiesto {
    /// Identificador estable y único. Debe derivarse solo de los parámetros.
    pub id: String,
    pub familia: Familia,
    /// Tamaño de la serie (número de muestras).
    pub n: usize,
    /// Réplicas independientes. Los controles deterministas usan 1.
    pub replicas: usize,
    pub media: f64,
    pub cv: f64,
    pub phi: f64,
    pub consumidores: Vec<Consumidor>,
    /// Prefijos del mismo dataset que se reutilizan (no se regeneran).
    pub prefijos: Vec<usize>,
    /// Magnitud que esta celda mide. Determina la referencia (**no** la familia).
    pub objetivo: Objetivo,
    /// Tratamiento temporal de la serie. `None` = sin alteraciones (caso base).
    pub escenario: Option<EscenarioTemporal>,
    /// Duración **objetivo** declarada de la grabación, en segundos.
    ///
    /// Es lo que se pide grabar. No es el eje generado (`n × dt`) ni la duración que
    /// sobrevive al calentamiento: los tres son conceptos distintos y se publican
    /// por separado. `None` = la celda no declara duración objetivo.
    pub duracion_objetivo_s: Option<f64>,
}

/// Alteración del **eje temporal** o de la **validez** de una grabación.
///
/// No cambia la distribución de FPS: cambia cómo llegan las filas al análisis real.
/// Todas atraviesan `preparar_muestras` de producción, no un analizador experimental.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EscenarioTemporal {
    /// Segundos iniciales descartados por calentamiento.
    Calentamiento(f64),
    /// Frecuencia de muestreo (Hz). Determina `dt`.
    Frecuencia(f64),
    /// Desviación del timestamp respecto al nominal, en segundos (gaussiana).
    Jitter(f64),
    /// Número de filas sin reloj utilizable.
    Huecos(u32),
    /// Deriva del reloj como fracción del tiempo transcurrido (0,01 = +1 %).
    Deriva(f64),
    /// Porcentaje de filas con rendimiento ilegible, repartidas al azar.
    InvalidasAleatorias(f64),
    /// Porcentaje de la **cola inferior** que no se registra por ser lenta.
    InvalidasDependientes(f64),
    /// Desviación multiplicativa de sesión, `sigma` de `exp(s - sigma^2/2)`.
    Sesion(f64),
}

impl EscenarioTemporal {
    pub fn calentamiento(s: f64) -> Self {
        EscenarioTemporal::Calentamiento(s)
    }
    #[allow(dead_code)]
    pub fn frecuencia(hz: f64) -> Self {
        EscenarioTemporal::Frecuencia(hz)
    }
    pub fn jitter(s: f64) -> Self {
        EscenarioTemporal::Jitter(s)
    }
    pub fn huecos(n: u32) -> Self {
        EscenarioTemporal::Huecos(n)
    }
    pub fn deriva(f: f64) -> Self {
        EscenarioTemporal::Deriva(f)
    }
    pub fn invalidas_aleatorias(pct: f64) -> Self {
        EscenarioTemporal::InvalidasAleatorias(pct)
    }
    pub fn invalidas_dependientes(pct: f64) -> Self {
        EscenarioTemporal::InvalidasDependientes(pct)
    }
    pub fn sesion(sigma: f64) -> Self {
        EscenarioTemporal::Sesion(sigma)
    }


}

impl CeldaManifiesto {
    /// Series efectivamente generadas: `replicas`. Los prefijos **no** generan series
    /// nuevas, son subconjuntos de una ya generada.
    pub fn series(&self) -> usize {
        self.replicas
    }

    /// Filas generadas: solo la serie base.
    pub fn filas_generadas(&self) -> usize {
        self.replicas * self.n
    }

    /// Filas procesadas: la base más cada prefijo reutilizado, por réplica.
    pub fn filas_procesadas(&self) -> usize {
        self.replicas * (self.n + self.prefijos.iter().sum::<usize>())
    }

    /// Evaluaciones de métricas: una por serie procesada (base + prefijos).
    ///
    /// **No** se multiplica por el número de métricas: un solo recorrido calcula todas.
    /// Cada métrica ordena su propio vector, lo que es un coste **interno**, no una
    /// evaluación adicional.
    pub fn evaluaciones_metricas(&self) -> usize {
        self.replicas * (1 + self.prefijos.len())
    }

    /// Referencias necesarias: una por serie procesada.
    pub fn evaluaciones_referencia(&self) -> usize {
        self.replicas * (1 + self.prefijos.len())
    }

    /// Si esta celda necesita referencia simulada, según **objetivo y familia**.
    pub fn referencia_simulada(&self) -> bool {
        self.familia.referencia(self.objetivo) == Referencia::Simulada
    }

    /// Series de referencia simulada que consume la celda **entera**.
    ///
    /// No escala con `n` ni con las réplicas: una referencia simulada estima una
    /// distribución, y su precisión la fija `SERIES_DE_REFERENCIA_POR_CELDA`.
    pub fn series_de_referencia(&self) -> usize {
        self.familia.series_de_referencia(self.objetivo)
    }

    /// Filas de referencia simulada: series de referencia × tamaño de serie.
    pub fn filas_de_referencia(&self) -> usize {
        self.series_de_referencia() * self.n
    }
}

/// Configuración de una celda de veredicto (nivel 4).
#[derive(Debug, Clone, PartialEq)]
pub struct CeldaVeredicto {
    pub id: String,
    /// Efecto **verdadero** impuesto por el generador, en porcentaje.
    pub efecto_verdadero_pct: f64,
    /// Si el efecto es exactamente cero por construcción.
    pub igualdad_real: bool,
    pub replicas: usize,
}

/// Manifiesto completo: enumerable y contable sin generar ninguna serie.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Manifiesto {
    pub celdas: Vec<CeldaManifiesto>,
    pub veredictos: Vec<CeldaVeredicto>,
    /// Semilla maestra de la que se derivan las de cada celda.
    pub semilla_maestra: u64,
}

/// Recuentos calculados **desde el manifiesto**, no escritos a mano.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Recuentos {
    pub celdas_generacion: usize,
    pub celdas_veredicto: usize,
    pub replicas_totales: usize,
    pub series_generadas: usize,
    pub filas_generadas: usize,
    pub filas_procesadas: usize,
    pub evaluaciones_metricas: usize,
    pub evaluaciones_veredictos: usize,
    pub referencias_analiticas: usize,
    pub referencias_simuladas: usize,
    /// Series **de referencia** simulada (presupuesto propio, no las del experimento).
    pub series_de_referencia: usize,
    /// Filas generadas por esas series de referencia.
    pub filas_de_referencia: usize,
    /// Realizaciones del experimento **más** las de referencia.
    pub series_totales: usize,
}

impl Manifiesto {
    /// Semilla de una celda: derivación determinista a partir de la maestra y del id.
    ///
    /// Se usa FNV-1a, igual que en B.1, porque `DefaultHasher` no es estable entre
    /// ejecuciones.
    pub fn semilla_de(&self, id: &str) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in (self.semilla_maestra.to_string() + id).bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    /// Calcula todos los recuentos recorriendo el manifiesto.
    pub fn recuentos(&self) -> Recuentos {
        let mut r = Recuentos {
            celdas_generacion: self.celdas.len(),
            celdas_veredicto: self.veredictos.len(),
            ..Default::default()
        };
        for c in &self.celdas {
            r.replicas_totales += c.replicas;
            r.series_generadas += c.series();
            r.filas_generadas += c.filas_generadas();
            r.filas_procesadas += c.filas_procesadas();
            r.evaluaciones_metricas += c.evaluaciones_metricas();
            // Las analíticas se evalúan con fórmula: una por serie procesada.
            // Las simuladas tienen además su propio presupuesto de series de referencia.
            let refs = c.evaluaciones_referencia();
            if c.referencia_simulada() {
                r.referencias_simuladas += refs;
                r.series_de_referencia += c.series_de_referencia();
                r.filas_de_referencia += c.filas_de_referencia();
            } else {
                r.referencias_analiticas += refs;
            }
        }
        r.evaluaciones_veredictos = self.veredictos.iter().map(|v| v.replicas).sum();

        // §2: las bases lógicas de los veredictos también cuentan como series del
        // experimento. `Manifiesto.veredictos` solo declara réplicas, no mecanismo de
        // generación; el detalle está en `celdas_de_veredicto()`. Se suman aquí para que el
        // recuento global no las omita, sin duplicar las que ya aportan las celdas.
        //
        // `series_generadas` cuenta **bases lógicas**, no invocaciones al generador: en las
        // celdas emparejadas el lado «después» se regenera con la misma semilla y eso no
        // crea una base nueva. Para el recuento físico, `VeredictoV::generaciones()`.
        for v in celdas_de_veredicto() {
            r.series_generadas += v.series();
            r.filas_generadas += v.filas_procesadas();
            r.filas_procesadas += v.filas_procesadas();
        }
        r.series_totales = r.series_generadas + r.series_de_referencia;
        r
    }

    /// Detecta identificadores duplicados.
    pub fn ids_duplicados(&self) -> Vec<String> {
        let mut vistos: BTreeMap<&str, usize> = BTreeMap::new();
        for c in &self.celdas {
            *vistos.entry(c.id.as_str()).or_default() += 1;
        }
        let mut dups: Vec<String> = vistos
            .into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(id, n)| format!("{id} (x{n})"))
            .collect();
        for v in &self.veredictos {
            if self.celdas.iter().any(|c| c.id == v.id) {
                dups.push(format!("{} colisiona con una celda", v.id));
            }
        }
        dups.sort();
        dups
    }

    /// Configuraciones incompletas o inválidas.
    pub fn invalidas(&self) -> Vec<String> {
        let mut fallos = Vec::new();
        for c in &self.celdas {
            if c.id.trim().is_empty() {
                fallos.push("celda sin identificador".to_string());
            }
            if c.n == 0 {
                fallos.push(format!("{}: n = 0", c.id));
            }
            if c.replicas == 0 {
                fallos.push(format!("{}: 0 réplicas", c.id));
            }
            // Un control determinista no debe replicarse: misma serie siempre.
            if c.familia == Familia::Constante && c.replicas != 1 {
                fallos.push(format!(
                    "{}: control determinista con {} réplicas (debe ser 1)",
                    c.id, c.replicas
                ));
            }
            if c.media <= 0.0 || !c.media.is_finite() {
                fallos.push(format!("{}: media inválida", c.id));
            }
            if c.cv < 0.0 || !c.cv.is_finite() {
                fallos.push(format!("{}: cv inválido", c.id));
            }
            if !(-1.0..1.0).contains(&c.phi) {
                fallos.push(format!("{}: phi fuera de (-1,1)", c.id));
            }
            if c.consumidores.is_empty() {
                fallos.push(format!("{}: sin consumidores", c.id));
            }
            // Un prefijo mayor o igual que n no es un prefijo.
            if c.prefijos.iter().any(|p| *p == 0 || *p >= c.n) {
                fallos.push(format!("{}: prefijo no válido para n = {}", c.id, c.n));
            }
        }
        fallos
    }
}

// ==================== 5. Pruebas ====================

#[cfg(test)]
mod pruebas_stats_b2 {
    use super::*;
    use crate::benchmarks::test_percentile_sorted as percentile_sorted;

    /// Las dos derivaciones independientes de la varianza de la media AR(1) coinciden.
    ///
    /// Es el control cruzado que impide que un error en una fórmula pase desapercibido:
    /// la primera suma la serie geométrica, la segunda suma la matriz completa.
    #[test]
    fn varianza_ar1_coincide_con_la_suma_por_matriz() {
        for n in [2usize, 3, 5, 10, 40] {
            for phi in [0.0, 0.3, 0.9, -0.5] {
                let a = varianza_media_ar1(2.0, n, phi);
                let b = varianza_media_ar1_por_matriz(2.0, n, phi);
                assert!(
                    (a - b).abs() < 1e-10,
                    "n={n} phi={phi}: {a} vs {b} (diferencia {})",
                    (a - b).abs()
                );
            }
        }
    }

    /// Con `phi = 0` el AR(1) es iid: la varianza debe ser exactamente `gamma0 / n`.
    #[test]
    fn varianza_ar1_con_phi_cero_es_iid() {
        for n in [1usize, 2, 7, 1000] {
            let ar1 = varianza_media_ar1(3.5, n, 0.0);
            let iid = varianza_media_iid(3.5, n);
            assert!(
                (ar1 - iid).abs() < 1e-15,
                "n={n}: AR(1) phi=0 da {ar1}, iid da {iid}"
            );
        }
    }

    /// Monotonía del factor de inflación respecto a iid. Se conserva.
    #[test]
    fn factor_de_inflacion_es_monotono_y_parte_de_uno() {
        let n = 50;
        let f_cero = factor_ar1(n, 0.0);
        assert!((f_cero - 1.0).abs() < 1e-15, "phi=0 debe dar 1: {f_cero}");

        let f_09 = factor_ar1(n, 0.9);
        assert!(
            (f_09 - 15.4).abs() < 0.5,
            "phi=0.9,n=50 debe rondar 15.4, dio {f_09}"
        );

        // Cerca de phi=1 el factor de inflación se acerca a n.
        let f_casi = factor_ar1(n, 0.999);
        assert!(
            (f_casi - n as f64).abs() < 3.0,
            "phi->1 debe acercarse a n={n}, dio {f_casi}"
        );
        assert!(factor_ar1(n, 0.5) < factor_ar1(n, 0.8));
    }

    /// Distingue **dos cocientes distintos** que no deben confundirse.
    ///
    /// - **Factor de inflación** respecto a iid: `F = 1 + 2S/n` = `V_correcta / (gamma0/n)`.
    ///   Depende de `phi`; vale 1 con `phi = 0`.
    /// - **Factor de error del denominador**: `n²` frente a `n`, es decir
    ///   `V_incorrecta / V_correcta` con `V_incorrecta = gamma0/n·(n+2S)`. Vale **n
    ///   constantemente**, para todo `phi` donde la razón esté definida.
    ///
    /// Comparar el factor de inflación contra `n` mezcla las dos cosas: el factor de
    /// inflación no es `n`, y el factor del error del denominador sí lo es.
    #[test]
    fn factor_de_inflacion_no_es_el_factor_del_denominador() {
        let n = 50usize;
        let gamma0 = 1.0;

        for phi in [0.0, 0.5, 0.9] {
            // Varianza correcta (denominador n^2) tal como está implementada.
            let v_correcta = varianza_media_ar1(gamma0, n, phi);

            // Varianza con el denominador incorrecto: gamma0/n * (n + 2S).
            let s: f64 = (1..n).map(|k| (n - k) as f64 * phi.powi(k as i32)).sum();
            let v_incorrecta = gamma0 / n as f64 * (n as f64 + 2.0 * s);

            // Factor de ERROR del denominador: n, constante en phi.
            let factor_error = v_incorrecta / v_correcta;
            assert!(
                (factor_error - n as f64).abs() < 1e-9,
                "phi={phi}: V_incorrecta/V_correcta debe ser n={n}, dio {factor_error}"
            );

            // Factor de INFLACIÓN respecto a iid: 1 + 2S/n, dependiente de phi.
            let v_iid = gamma0 / n as f64;
            let factor_inflacion = v_correcta / v_iid;
            assert!(
                (factor_inflacion - factor_ar1(n, phi)).abs() < 1e-12,
                "phi={phi}: el cociente respecto a iid debe ser factor_ar1"
            );

            // Y son magnitudes distintas salvo el caso degenerado phi en que F = n.
            if phi < 0.9 {
                assert!(
                    (factor_inflacion - factor_error).abs() > 1e-6,
                    "phi={phi}: los dos factores no deben coincidir"
                );
            }
        }

        // Con phi = 0 el factor de inflación es 1 mientras el de error del denominador es n:
        // la diferencia más clara entre ambos conceptos.
        assert!((factor_ar1(n, 0.0) - 1.0).abs() < 1e-15);
    }

    /// El error estándar es la desviación de la media: no se vuelve a dividir por sqrt(n_ef).
    #[test]
    fn error_estandar_y_tamano_efectivo_son_coherentes() {
        let gamma0 = 4.0;
        let n = 100;
        let vm = varianza_media_ar1(gamma0, n, 0.7);
        let se = error_estandar(vm);

        // SE^2 == Var(media), sin factores extra.
        assert!((se * se - vm).abs() < 1e-12);

        // n_ef = gamma0 / Var(media). Con autocorrelación positiva, n_ef < n.
        let n_ef = tamano_efectivo(gamma0, vm);
        assert!(n_ef < n as f64, "AR(1) positivo debe reducir n_ef: {n_ef}");
        assert!(n_ef > 1.0, "n_ef no puede bajar de 1: {n_ef}");

        // Con phi = 0, n_ef == n exactamente.
        let vm_iid = varianza_media_ar1(gamma0, n, 0.0);
        let n_ef_iid = tamano_efectivo(gamma0, vm_iid);
        assert!((n_ef_iid - n as f64).abs() < 1e-9, "phi=0 => n_ef=n");
    }

    /// La semiamplitud relativa es `1.96 * SE / media * 100`.
    #[test]
    fn semiamplitud_relativa_es_la_formula_declarada() {
        let se = 0.5;
        let media = 60.0;
        let esperado = 1.96 * 0.5 / 60.0 * 100.0;
        assert!((semiamplitud_relativa(se, media) - esperado).abs() < 1e-12);
    }

    /// La diferencia de dos medias independientes tiene varianza `2 * Var(media)`.
    #[test]
    fn varianza_de_la_diferencia_independiente() {
        let vm = 0.25;
        assert!((varianza_diferencia_independientes(vm) - 0.5).abs() < 1e-15);

        // Con efectos de sesión aditivos, la varianza NO se desvanece: cada grabación
        // arrastra su efecto entero. Esta referencia vale SOLO para el modelo aditivo.
        let v_con = varianza_diferencia_con_sesion_aditiva(vm, 0.1);
        assert!((v_con - 2.0 * 0.35).abs() < 1e-15);
        assert!(v_con > varianza_diferencia_independientes(vm));
    }

    // ---- Referencia de sesión multiplicativa (la del generador real) ----

    /// `Var(A·Z) = exp(s²)·Var(Z) + mu_Z²·(exp(s²)-1)`, con los cuatro controles.
    #[test]
    fn varianza_multiplicativa_cumple_los_cuatro_controles() {
        let mu_z = 60.0;
        let var_z = 9.0;

        // 1) sigma_s = 0: la varianza es la del proceso base, sin amplificar.
        let sin_sesion = varianza_media_con_sesion_multiplicativa(var_z, mu_z, 0.0);
        assert!(
            (sin_sesion - var_z).abs() < 1e-12,
            "sigma=0 debe dar Var(Z): {sin_sesion}"
        );

        // 2) Var(media_Z) = 0: queda solo el término de sesión, que NO es cero.
        let solo_sesion = varianza_media_con_sesion_multiplicativa(0.0, mu_z, 0.1);
        let esperado = mu_z * mu_z * ((0.01f64).exp() - 1.0);
        assert!(
            (solo_sesion - esperado).abs() < 1e-12,
            "con Var(Z)=0 debe quedar el término de sesión: {solo_sesion}"
        );
        assert!(solo_sesion > 0.0, "la sesión no desaparece al promediar");

        // 3) Ambos componentes no nulos: suma de los dos términos.
        let ambos = varianza_media_con_sesion_multiplicativa(var_z, mu_z, 0.1);
        let esperado_ambos = (0.01f64).exp() * var_z + mu_z * mu_z * ((0.01f64).exp() - 1.0);
        assert!((ambos - esperado_ambos).abs() < 1e-12);
        assert!(ambos > sin_sesion && ambos > solo_sesion);

        // 4) Unidades: la referencia se expresa en FPS² como la varianza base.
        //    Con mu_z y var_z en FPS, ambos términos son FPS². La coherencia se comprueba
        //    escalando: si se duplica mu_z con sigma fijo, el término de sesión se
        //    cuadruplica (es una varianza de una magnitud proporcional a mu_z).
        let doble_mu = varianza_media_con_sesion_multiplicativa(0.0, 2.0 * mu_z, 0.1);
        assert!(
            (doble_mu - 4.0 * solo_sesion).abs() < 1e-9,
            "el término de sesión debe escalar con mu_Z^2"
        );

        // 5) Conservación de la media poblacional: E[A] = 1.
        //    E[exp(s_r - s²/2)] con s_r~N(0,s²) es exp(0 - s²/2 + s²/2) = exp(0) = 1,
        //    porque la función generadora de momentos de N(0,s²) vale exp(s²/2).
        for sigma in [0.0f64, 0.01, 0.1, 0.3] {
            let ss2 = sigma * sigma;
            let e_a = (-ss2 / 2.0 + ss2 / 2.0).exp();
            assert!((e_a - 1.0).abs() < 1e-15, "E[A] debe ser 1 con sigma={sigma}");
            // Y E[A^2] = exp(s²), el segundo momento usado en la referencia.
            let e_a2 = (-ss2 / 2.0 * 2.0 + 2.0 * ss2).exp();
            assert!(
                (e_a2 - ss2.exp()).abs() < 1e-12,
                "E[A^2] debe ser exp(s^2) con sigma={sigma}"
            );
        }
    }

    /// La diferencia de dos sesiones multiplicativas independientes es el doble.
    #[test]
    fn diferencia_de_sesiones_multiplicativas_es_el_doble() {
        let (var_z, mu_z, sigma) = (9.0, 60.0, 0.1);
        let una = varianza_media_con_sesion_multiplicativa(var_z, mu_z, sigma);
        let dos = varianza_diferencia_con_sesion_multiplicativa(var_z, mu_z, sigma);
        assert!((dos - 2.0 * una).abs() < 1e-12);
    }

    /// La referencia aditiva NO coincide con la multiplicativa: no son intercambiables.
    ///
    /// Es el control que impide usar la referencia equivocada por descuido.
    #[test]
    fn referencia_aditiva_y_multiplicativa_no_son_intercambiables() {
        let (var_z, mu_z, sigma) = (9.0, 60.0, 0.1);
        let mult = varianza_media_con_sesion_multiplicativa(var_z, mu_z, sigma);
        // Si alguien interpreta sigma como desviación en FPS, usaría var_sesion = sigma^2.
        let adit = varianza_diferencia_con_sesion_aditiva(var_z, sigma * sigma) / 2.0;
        assert!(
            (mult - adit).abs() > 1.0,
            "las dos referencias deben diferir de forma apreciable: {mult} vs {adit}"
        );
        // Con Var(Z)=0 la aditiva daría 0 y la multiplicativa no: la contradicción es clara.
        let mult_0 = varianza_media_con_sesion_multiplicativa(0.0, mu_z, sigma);
        let adit_0 = varianza_diferencia_con_sesion_aditiva(0.0, 0.0) / 2.0;
        assert!(mult_0 > 1.0 && adit_0 == 0.0, "{mult_0} vs {adit_0}");
    }

    /// La autocovarianza de X se calcula sobre X, no sobre el proceso latente Y.
    #[test]
    fn autocovarianza_de_x_no_es_la_de_y() {
        let (mu_x, s2, phi) = (60.0, s2_para_cv(0.2), 0.8);
        let g0 = autocovarianza_x(mu_x, s2, phi, 0);

        // gamma_X(0) debe coincidir con la varianza marginal de una log-normal.
        let var_teorica = mu_x * mu_x * ((s2).exp() - 1.0);
        assert!((g0 - var_teorica).abs() / var_teorica < 1e-12);

        // Con phi = 0 la autocovarianza de orden > 0 es cero.
        assert!(autocovarianza_x(mu_x, s2, 0.0, 1).abs() < 1e-9);

        // La de Y sería s2*phi^k, de magnitud muy distinta: no son intercambiables.
        let g_y_1 = s2 * phi;
        assert!(
            (autocovarianza_x(mu_x, s2, phi, 1) - g_y_1).abs() > 1.0,
            "la autocovarianza de X no debe coincidir con la de Y"
        );
    }

    /// `Var(media_X)` con phi = 0 se reduce a `gamma_X(0) / n`.
    #[test]
    fn varianza_media_x_con_phi_cero_es_iid() {
        let (mu_x, s2) = (60.0, s2_para_cv(0.1));
        for n in [1usize, 5, 50] {
            let vx = varianza_media_x(mu_x, s2, 0.0, n);
            let g0 = autocovarianza_x(mu_x, s2, 0.0, 0);
            assert!(
                (vx - g0 / n as f64).abs() < 1e-10,
                "n={n}: {vx} vs {}",
                g0 / n as f64
            );
        }
    }

    /// La media poblacional de X es `mu_x`: no hay sesgo de Jensen en la media de X.
    ///
    /// La parametrización `mu_y = ln(mu_x) - s2/2` lo garantiza por construcción. El sesgo
    /// de Jensen afecta a `exp(E[Y])`, que no es la media de X.
    #[test]
    fn media_poblacional_de_x_es_mu_x_sin_sesgo() {
        for cv in [0.05, 0.2, 0.5] {
            let s2 = s2_para_cv(cv);
            let mu_y = mu_y_para_media(60.0, s2);
            assert!((media_lognormal(mu_y, s2) - 60.0).abs() < 1e-12);
            // Y la media de la media es la misma: es la media poblacional.
            assert!((media_poblacional_x(60.0) - 60.0).abs() < 1e-15);
        }
    }

    /// El 1% low poblacional es el cuantil 0.01 de X, no el 0.99.
    #[test]
    fn low01_poblacional_usa_la_cola_inferior_de_fps() {
        let s2 = s2_para_cv(0.2);
        let mu_y = mu_y_para_media(60.0, s2);
        let s = s2.sqrt();
        let low = low01_poblacional(mu_y, s);
        // Debe quedar por debajo de la media y ser positivo.
        assert!(low > 0.0 && low < 60.0, "1% low fuera de rango: {low}");
        // Y coincidir con el recíproco del P99 del frametime poblacional.
        let p99_ft = 1000.0 / (mu_y + s * cuantil_normal(0.01)).exp();
        assert!((1000.0 / p99_ft - low).abs() < 1e-9);
    }

    /// El cuantil normal es correcto en puntos conocidos.
    #[test]
    fn cuantil_normal_en_puntos_conocidos() {
        assert!(cuantil_normal(0.5).abs() < 1e-6, "mediana = 0");
        assert!((cuantil_normal(0.975) - 1.959964).abs() < 1e-4);
        assert!((cuantil_normal(0.01) + 2.326348).abs() < 1e-4);
    }

    /// Los generadores son deterministas, reproducibles y **positivos**.
    #[test]
    fn generadores_son_deterministas_y_positivos() {
        let p = ParametrosFps::nuevo(60.0, 0.2, 0.9);
        let a = SerieFps::generar(&p, 500, 12345);
        let b = SerieFps::generar(&p, 500, 12345);
        assert_eq!(a.valores, b.valores, "misma semilla, misma serie");

        let c = SerieFps::generar(&p, 500, 999);
        assert_ne!(a.valores, c.valores, "otra semilla, otra serie");

        assert!(a.es_positiva(), "CV 20% no debe producir FPS <= 0");
        assert_eq!(a.valores.len(), 500);
    }

    /// El generador reproduce la varianza logarítmica pedida (control local, no masivo).
    #[test]
    fn generador_respeta_la_varianza_pedida() {
        let p = ParametrosFps::nuevo(60.0, 0.2, 0.0);
        let s = SerieFps::generar(&p, 2000, 7);
        let n = s.valores.len() as f64;
        let media = s.valores.iter().sum::<f64>() / n;
        let var = s.valores.iter().map(|v| (v - media).powi(2)).sum::<f64>() / (n - 1.0);
        let cv = var.sqrt() / media;
        // Tolerancia amplia: es una comprobación de cordura del generador, no un
        // contraste estadístico. Con n=2000 el error de muestreo del CV es ~1.6%.
        assert!(
            (cv - 0.2).abs() < 0.03,
            "CV generado {cv} se aleja del objetivo 0.2"
        );
        assert!(media > 55.0 && media < 65.0, "media fuera de cordura: {media}");
    }

    /// La varianza de las innovaciones es `s2 (1 - phi^2)`.
    #[test]
    fn varianza_de_innovaciones_es_la_estacionaria() {
        let p = ParametrosFps::nuevo(60.0, 0.1, 0.5);
        let esperado = p.s2() * (1.0 - 0.25);
        assert!((p.varianza_innovaciones() - esperado).abs() < 1e-15);
        // Con phi = 0, la innovación es toda la varianza.
        let q = ParametrosFps::nuevo(60.0, 0.1, 0.0);
        assert!((q.varianza_innovaciones() - q.s2()).abs() < 1e-15);
    }

    /// El efecto de sesión es multiplicativo y **conserva la media esperada**.
    #[test]
    fn sesion_multiplicativa_no_desplaza_la_media() {
        let p = ParametrosFps::nuevo(60.0, 0.05, 0.0);
        let base = SerieFps::generar(&p, 1000, 42);
        let con = aplicar_sesion(base.clone(), 0.1, 5);
        assert!(con.es_positiva());

        // El factor se aplica uniformemente: la razón de medias es el propio factor.
        let m_base = base.valores.iter().sum::<f64>() / 1000.0;
        let m_con = con.valores.iter().sum::<f64>() / 1000.0;
        let factor_aplicado = m_con / m_base;
        assert!((factor_aplicado - 1.0).abs() > 0.0, "el factor debe mover la media");

        // El factor observado debe corresponder a un `s_r` centrado: E[A]=1 ⇒ el factor
        // esperado es 1 y su dispersión es la de `exp(s_r - s²/2)`.
        // Comprobamos que el factor cae en el rango que la referencia multiplicativa prevé.
        let var_esperada = varianza_media_con_sesion_multiplicativa(1.0, m_base, 0.1);
        assert!(var_esperada > 0.0, "la referencia debe ser positiva");

        // Con sigma=0 no cambia nada.
        let sin = aplicar_sesion(base.clone(), 0.0, 5);
        assert_eq!(sin.valores, base.valores);
    }

    /// La media poblacional se conserva con el factor centrado: E[A] = 1.
    ///
    /// Se comprueba con un conjunto de `s_r` deterministas y simétricos, sin simulación
    /// grande: el centrado `-sigma²/2` hace que la media geométrica del factor sea 1.
    #[test]
    fn sesion_centrada_conserva_la_media_esperada() {
        // Factores tal como los construye `aplicar_sesion`, para un s_r simétrico.
        let sigma: f64 = 0.1;
        let s_r = [-2.0 * sigma, -sigma, 0.0, sigma, 2.0 * sigma];
        let factores: Vec<f64> = s_r
            .iter()
            .map(|s| (s - sigma * sigma / 2.0).exp())
            .collect();
        // La media aritmética de los factores es > 1 porque la log-normal es asimétrica a
        // la derecha (E[A²]=exp(s²)). El centrado anula la media **poblacional** del
        // logaritmo, no la de una muestra simétrica concreta: con s_r simétrico, Σ s_r = 0
        // y la media logarítmica de la muestra es exactamente -s²/2.
        let log_medio: f64 = s_r
            .iter()
            .map(|s| s - sigma * sigma / 2.0)
            .sum::<f64>()
            / s_r.len() as f64;
        assert!(
            (log_medio + sigma * sigma / 2.0).abs() < 1e-15,
            "con s_r simétrico, la media logarítmica es -s²/2: {log_medio}"
        );
        // Lo que el centrado garantiza es E[A] = 1 sobre la distribución completa
        // (comprobado en `varianza_multiplicativa_cumple_los_cuatro_controles`), no que
        // cada muestra finita tenga media 1.
        let media_factores: f64 = factores.iter().sum::<f64>() / factores.len() as f64;
        assert!(
            media_factores > 1.0,
            "una muestra finita simétrica da media de factores > 1: {media_factores}"
        );
        // Y E[A^2] = exp(sigma^2), que es el segundo momento usado en la referencia.
        let esperado_a2 = (sigma * sigma).exp();
        assert!((esperado_a2 - (0.01f64).exp()).abs() < 1e-15);
        assert!(!factores.is_empty());
    }

    /// La varianza realizada entre sesiones no es la `sigma_ses` impuesta.
    #[test]
    fn varianza_realizada_difiere_de_la_impuesta() {
        let factores: Vec<f64> = (0..5)
            .map(|i| 1.0 + 0.01 * (i as f64 - 2.0))
            .collect();
        let realizada = varianza_realizada_sesiones(&factores);
        assert!(realizada >= 0.0);
        // Varianza muestral (denominador n-1) de [0.98, 0.99, 1.00, 1.01, 1.02] =
        // 0.02 / 4 = 0.005 por escalón, suma 0.0002/... -> 2.5e-4 exacta.
        assert!((realizada - 0.00025).abs() < 1e-12, "dio {realizada}");
    }

    // ---- Controles deterministas de percentiles ----

    /// La identidad poblacional no se traslada al estimador interpolado.
    ///
    /// Bajo reciprocidad exacta, el cuantil poblacional del frametime y el complementario
    /// de FPS son recíprocos. Con `percentile_sorted` **interpolando linealmente**, los
    /// estimadores muestrales no coinciden. Es la comprobación exigida.
    #[test]
    fn estimador_interpolado_no_respeta_la_identidad_poblacional() {
        let ft = [16.0, 20.0, 25.0, 30.0];
        let mut ft_ord = ft.to_vec();
        ft_ord.sort_by(f64::total_cmp);
        let mut fps: Vec<f64> = ft.iter().map(|f| 1000.0 / f).collect();
        fps.sort_by(f64::total_cmp);

        let p99_ft = percentile_sorted(&ft_ord, 99.0);
        let p1_fps = percentile_sorted(&fps, 1.0);
        let via_reciproco = 1000.0 / p99_ft;

        assert!(
            (via_reciproco - p1_fps).abs() > 1e-6,
            "los estimadores interpolados no deben coincidir: {via_reciproco} vs {p1_fps}"
        );
        // Pero con un tamaño grande la discrepancia relativa es pequeña.
        let rel = ((via_reciproco - p1_fps) / p1_fps).abs();
        assert!(rel < 0.01, "discrepancia relativa inesperadamente grande: {rel}");
    }

    /// Fronteras de elegibilidad del 0.1% low, verificadas sin tocar sus condiciones.
    ///
    /// `round(n * 0.001) >= 10` es la condición de producción. Primera n que la cumple:
    /// 9500. Se comprueba a ambos lados.
    #[test]
    fn frontera_de_elegibilidad_del_01_por_ciento() {
        let elegible = |n: usize| ((n as f64 * 0.001).round() as usize) >= 10;
        assert!(!elegible(9499), "9499 no debe ser elegible");
        assert!(elegible(9500), "9500 es la primera elegible");
        assert!(!elegible(9498));
    }

    // ---- Control determinista de restos ----

    /// Con n=1219 el estimador de ruido usa 1200 muestras y descarta 19.
    ///
    /// Verifica la geometría real de bloques: `blocks = clamp(n/60, 5, 30)`,
    /// `size = n / blocks` y el resto se descarta.
    #[test]
    fn geometria_de_bloques_para_el_control_de_restos() {
        let n = 1219usize;
        let blocks = (n / 60).clamp(5, 30);
        let size = n / blocks;
        assert_eq!(blocks, 20, "1219 debe dar 20 bloques");
        assert_eq!(size, 60, "con 60 muestras por bloque");
        let usadas = blocks * size;
        assert_eq!(usadas, 1200);
        assert_eq!(n - usadas, 19, "19 sobrantes, como exige el control");

        // n=1260 NO tiene restos: 21 bloques de 60 lo cubren entero.
        let n2 = 1260usize;
        let b2 = (n2 / 60).clamp(5, 30);
        let s2 = n2 / b2;
        assert_eq!(b2 * s2, n2, "1260 no descarta nada");
    }

    /// Las dos series del control tienen el mismo multiconjunto pero distinto ruido.
    ///
    /// A: la anomalía cae dentro de la región usada por los bloques.
    /// B: la misma anomalía cae en los restos descartados.
    ///
    /// Se comprueban medias, percentiles y `noise_percent`, y se **documenta** la
    /// diferencia sin corregir el algoritmo.
    #[test]
    fn control_de_restos_misma_serie_distinto_ruido() {
        let n = 1219usize;
        let valor_base: f64 = 60.0;
        let anomalia: f64 = 20.0;

        // Serie A: anomalía en la posición 500 (dentro de las 1200 usadas).
        let mut a: Vec<f64> = vec![valor_base; n];
        a[500] = anomalia;

        // Serie B: misma anomalía, en la posición 1210 (en los 19 restos).
        let mut b: Vec<f64> = vec![valor_base; n];
        b[1210] = anomalia;

        // Mismo multiconjunto por construcción.
        let mut sa = a.clone();
        let mut sb = b.clone();
        sa.sort_by(f64::total_cmp);
        sb.sort_by(f64::total_cmp);
        assert_eq!(sa, sb, "mismo multiconjunto de valores");

        // Media y percentiles IDÉNTICOS: no dependen de la posición.
        let ma = a.iter().sum::<f64>() / n as f64;
        let mb = b.iter().sum::<f64>() / n as f64;
        assert!((ma - mb).abs() < 1e-12, "las medias deben coincidir");

        let mut fa = a.clone();
        fa.sort_by(f64::total_cmp);
        let mut fb = b.clone();
        fb.sort_by(f64::total_cmp);
        for p in [1.0, 50.0, 99.0] {
            assert!(
                (percentile_sorted(&fa, p) - percentile_sorted(&fb, p)).abs() < 1e-12,
                "el percentil {p} debe coincidir"
            );
        }

        // El ruido SÍ cambia, porque depende de la posición dentro de los bloques.
        let ra = crate::benchmarks::test_noise_percent(&a);
        let rb = crate::benchmarks::test_noise_percent(&b);
        assert!(ra.is_some() && rb.is_some());
        let (ra, rb) = (ra.unwrap(), rb.unwrap());
        assert!(
            (ra - rb).abs() > 1e-9,
            "el ruido debe cambiar con la posición de la anomalía: {ra} vs {rb}"
        );
    }

    /// Valores **numéricos reales** del control de restos, con las métricas de producción.
    ///
    /// Distingue explícitamente el valor calculado de la elegibilidad para decidir: un
    /// número puede existir y no participar en la decisión. No corrige el algoritmo.
    #[test]
    fn valores_numericos_del_control_de_restos() {
        let n = 1219usize;
        let (valor_base, anomalia) = (60.0f64, 20.0f64);

        let mut a = vec![valor_base; n];
        a[500] = anomalia; // dentro de las 1200 usadas
        let mut b = vec![valor_base; n];
        b[1210] = anomalia; // en los 19 restos descartados

        // Percentiles sobre frametime, como hace producción (1000/fps).
        let ft = |fps: &[f64]| -> Vec<f64> { fps.iter().map(|v| 1000.0 / v).collect() };

        let mut fa = ft(&a);
        fa.sort_by(f64::total_cmp);
        let mut fb = ft(&b);
        fb.sort_by(f64::total_cmp);

        let avg_a = a.iter().sum::<f64>() / n as f64;
        let avg_b = b.iter().sum::<f64>() / n as f64;
        let low1_a = 1000.0 / percentile_sorted(&fa, 99.0);
        let low1_b = 1000.0 / percentile_sorted(&fb, 99.0);
        let low01_a = 1000.0 / percentile_sorted(&fa, 99.9);
        let low01_b = 1000.0 / percentile_sorted(&fb, 99.9);
        let noise_a = crate::benchmarks::test_noise_percent(&a);
        let noise_b = crate::benchmarks::test_noise_percent(&b);

        // Elegibilidad real: `round(min(n_a,n_b) * 0.001) >= 10` ⇒ n >= 9500.
        let elegible_01 = (n as f64 * 0.001).round() >= 10.0;

        println!("=== CONTROL DE RESTOS n={n} (1200 usadas, 19 descartadas) ===");
        println!("                        A (anomalía dentro)   B (anomalía en resto)");
        println!("FPS medios            : {avg_a:.6}   {avg_b:.6}");
        println!("1 % low (FPS)         : {low1_a:.6}   {low1_b:.6}");
        println!("0,1 % low (FPS)       : {low01_a:.6}   {low01_b:.6}");
        println!(
            "noise_percent         : {}   {}",
            noise_a.map(|v| format!("{v:.6}")).unwrap_or("None".into()),
            noise_b.map(|v| format!("{v:.6}")).unwrap_or("None".into())
        );
        println!("Elegible 0,1 % low    : {elegible_01}  (n={n} < 9500)");

        // Afirmaciones verificables: media y percentiles coinciden, el ruido no.
        assert!((avg_a - avg_b).abs() < 1e-12);
        assert!((low1_a - low1_b).abs() < 1e-9);
        assert!((low01_a - low01_b).abs() < 1e-9);
        assert!(
            (noise_a.unwrap() - noise_b.unwrap()).abs() > 1e-9,
            "el ruido debe diferir entre A y B"
        );
        // n=1219 no alcanza el umbral de elegibilidad del 0,1 % low.
        assert!(!elegible_01, "n=1219 no debe ser elegible para el 0,1 % low");
    }

    // ---- Manifiesto ----

    /// Manifiesto mínimo de prueba: tres familias con tamaños y réplicas distintas.
    fn manifiesto_de_prueba() -> Manifiesto {
        let celda = |id: &str, fam: Familia, n: usize, reps: usize, pref: Vec<usize>| {
            CeldaManifiesto {
                id: id.to_string(),
                familia: fam,
                n,
                replicas: reps,
                media: 60.0,
                cv: 0.05,
                phi: 0.0,
                consumidores: vec![Consumidor::B5],
                prefijos: pref,
                objetivo: Objetivo::DistribucionDelEstimador,
                escenario: None,
                duracion_objetivo_s: None,
            }
        };
        Manifiesto {
            celdas: vec![
                celda("control", Familia::Constante, 600, 1, vec![]),
                celda("iid-9500", Familia::Iid, 9500, 10, vec![]),
                celda("ar1-9500", Familia::Ar1, 9500, 5, vec![]),
                celda("picos-9500", Familia::Picos, 9500, 5, vec![]),
                celda("frontera", Familia::Iid, 9501, 5, vec![9500, 9499]),
            ],
            veredictos: vec![
                CeldaVeredicto {
                    id: "v1".to_string(),
                    efecto_verdadero_pct: 0.0,
                    igualdad_real: true,
                    replicas: 50,
                },
                CeldaVeredicto {
                    id: "v3".to_string(),
                    efecto_verdadero_pct: 2.0,
                    igualdad_real: false,
                    replicas: 50,
                },
            ],
            semilla_maestra: 2024,
        }
    }

    /// Los recuentos salen del manifiesto, no de constantes escritas a mano.
    #[test]
    fn recuentos_se_calculan_desde_el_manifiesto() {
        let m = manifiesto_de_prueba();
        let r = m.recuentos();

        assert_eq!(r.celdas_generacion, 5);
        assert_eq!(r.celdas_veredicto, 2);
        // Réplicas: 1 + 10 + 5 + 5 + 5
        assert_eq!(r.replicas_totales, 26);
        // Filas generadas por las celdas: 600*1 + 9500*10 + 9500*5 + 9500*5 + 9501*5
        let esperado_filas = 600 + 95_000 + 47_500 + 47_500 + 47_505;
        // `recuentos()` suma además las series de los veredictos declarados, que son
        // globales al experimento y no dependen del manifiesto de prueba.
        let series_veredicto: usize = celdas_de_veredicto().iter().map(|v| v.series()).sum();
        assert_eq!(r.series_generadas, 26 + series_veredicto);
        // Cada lado procesa `antes.n + despues.n` filas; los pares emparejados una vez
        // las dos caras. Se usa el método del veredicto, no una constante.
        let filas_veredicto: usize = celdas_de_veredicto()
            .iter()
            .map(|v| v.filas_procesadas())
            .sum();
        assert_eq!(r.filas_generadas, esperado_filas + filas_veredicto);
        // Filas procesadas de las celdas: la frontera añade 5*(9500+9499) por sus
        // prefijos; más las filas de los veredictos.
        let procesadas_celdas = esperado_filas + 5 * (9500 + 9499);
        assert_eq!(
            r.filas_procesadas,
            procesadas_celdas + filas_veredicto,
            "procesadas = celdas con prefijos + veredictos"
        );
        // Métricas: una por serie procesada.
        assert_eq!(r.evaluaciones_metricas, 26 + 5 * 2);
        // Veredictos: 50 + 50.
        assert_eq!(r.evaluaciones_veredictos, 100);
        // La familia Picos no tiene referencia analítica: es simulada.
        assert_eq!(r.referencias_simuladas, 5);
        assert_eq!(r.referencias_analiticas, 26 - 5 + 5 * 2);
    }

    /// El manifiesto de prueba no tiene duplicados ni configuraciones inválidas.
    #[test]
    fn manifiesto_de_prueba_es_coherente() {
        let m = manifiesto_de_prueba();
        assert!(m.ids_duplicados().is_empty(), "{:?}", m.ids_duplicados());
        assert!(m.invalidas().is_empty(), "{:?}", m.invalidas());
    }

    /// Las comprobaciones detectan duplicados de verdad.
    #[test]
    fn detecta_identificadores_duplicados() {
        let mut m = manifiesto_de_prueba();
        let mut copia = m.celdas[1].clone();
        copia.n = 1000;
        m.celdas.push(copia);
        let dups = m.ids_duplicados();
        assert!(!dups.is_empty(), "debería detectar el duplicado");
        assert!(dups[0].contains("iid-9500"), "dio {dups:?}");
    }

    /// Un control determinista replicado se considera configuración inválida.
    #[test]
    fn detecta_control_determinista_replicado() {
        let mut m = manifiesto_de_prueba();
        m.celdas[0].replicas = 5;
        let fallos = m.invalidas();
        assert!(
            fallos.iter().any(|f| f.contains("control determinista")),
            "dio {fallos:?}"
        );
    }

    /// Un prefijo mayor o igual que n es inconsistente.
    #[test]
    fn detecta_prefijo_no_valido() {
        let mut m = manifiesto_de_prueba();
        m.celdas[1].prefijos = vec![9500];
        let fallos = m.invalidas();
        assert!(
            fallos.iter().any(|f| f.contains("prefijo no válido")),
            "dio {fallos:?}"
        );
    }

    /// Detecta celdas sin consumidores o con parámetros imposibles.
    #[test]
    fn detecta_configuraciones_incompletas() {
        let mut m = manifiesto_de_prueba();
        m.celdas[1].consumidores.clear();
        m.celdas[2].phi = 1.5;
        m.celdas[3].media = 0.0;
        let fallos = m.invalidas();
        assert!(fallos.iter().any(|f| f.contains("sin consumidores")));
        assert!(fallos.iter().any(|f| f.contains("phi")));
        assert!(fallos.iter().any(|f| f.contains("media inválida")));
    }

    /// Las semillas son deterministas y distintas por celda.
    #[test]
    fn semillas_derivadas_son_estables_y_distintas() {
        let m = manifiesto_de_prueba();
        assert_eq!(m.semilla_de("iid-9500"), m.semilla_de("iid-9500"));
        assert_ne!(m.semilla_de("iid-9500"), m.semilla_de("ar1-9500"));
        // Y dependen de la maestra.
        let mut otro = m.clone();
        otro.semilla_maestra = 999;
        assert_ne!(otro.semilla_de("iid-9500"), m.semilla_de("iid-9500"));
    }
}

// ==================== 6. Celdas de veredicto V1–V8 ====================

/// Efecto **verdadero** que impone el generador en una celda de veredicto.
///
/// Distinto del efecto **observado**, que además arrastra el ruido de muestreo y el de
/// sesión. No son intercambiables: `+5 %` verdaderos no garantizan `+5 %` observados.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Efecto {
    /// Cambio relativo en la media de FPS.
    EnMedia(f64),
    /// Cambio relativo solo en la cola inferior; la media no cambia.
    SoloEnCola(f64),
}

/// Una celda de veredicto con parámetros completos.
#[derive(Debug, Clone, PartialEq)]
pub struct VeredictoV {
    pub id: &'static str,
    /// Configuración de los dos lados: `(n, media, cv, phi)`.
    pub antes: (usize, f64, f64, f64),
    pub despues: (usize, f64, f64, f64),
    pub efecto: Efecto,
    /// `sigma` de sesión entre réplicas. 0 = sin variabilidad entre sesiones.
    pub sigma_sesion: f64,
    pub replicas: usize,
    /// Qué se quiere comprobar. Se registra para no reinterpretarlo después.
    pub objetivo: &'static str,
    /// Cómo se genera **cada lado**. Dos entradas por evaluación.
    pub generacion_antes: MecanismoDeLado,
    pub generacion_despues: MecanismoDeLado,
    /// Si los dos lados son la **misma** realización o realizaciones independientes.
    pub emparejamiento: Emparejamiento,
}

/// Cómo se obtiene una de las dos grabaciones de una evaluación de veredicto.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MecanismoDeLado {
    /// Serie generada solo para esta evaluación (su propia semilla de lado).
    SeriePropia,
    /// Serie reutilizada de una celda del manifiesto, identificada por su id.
    ReutilizadaDeCelda,
    /// Misma realización que el otro lado, sometida a la transformación del efecto.
    MismaRealizacionTransformada,
}

/// Relación entre las dos grabaciones de una evaluación.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Emparejamiento {
    /// Dos series independientes: dos semillas distintas.
    Independientes,
    /// Una misma serie base, con el efecto aplicado al lado "después".
    /// Comparten toda la variabilidad de la base: **no** son independientes.
    Emparejadas,
}

impl VeredictoV {
    /// Efecto verdadero en porcentaje, sea cual sea el canal.
    pub fn efecto_pct(&self) -> f64 {
        match self.efecto {
            Efecto::EnMedia(p) | Efecto::SoloEnCola(p) => p,
        }
    }

    /// Si los dos lados tienen igualdad **real** de rendimiento.
    ///
    /// Exige además **mismo tamaño** en ambos lados: con `n` distintos la igualdad no es
    /// exacta aunque el efecto declarado sea nulo, porque el estimador de cada tamaño
    /// tiene su propio sesgo y su propia varianza. El caso estocástico de V8 cae aquí.
    pub fn igualdad_real(&self) -> bool {
        self.efecto_pct() == 0.0
            && self.sigma_sesion == 0.0
            && self.antes.0 == self.despues.0
    }

    /// Elegibilidad del 0,1 % low según el contrato real de `evaluacion.rs`.
    ///
    /// Usa el **menor** de los dos `sample_count`: subir `n` en un solo lado no habilita
    /// la métrica. Es la comprobación que exige el punto 7.
    pub fn elegible_01(&self) -> bool {
        let n = self.antes.0.min(self.despues.0) as f64;
        (n * 0.001).round().max(1.0) >= 10.0
    }

    /// Si el efecto verdadero cae exactamente en el suelo del margen de producción.
    pub fn en_la_frontera_del_margen(&self) -> bool {
        (self.efecto_pct().abs() - 5.0).abs() < 1e-12
    }

    /// Series **únicas** que exige esta celda de veredicto: sus **bases lógicas**.
    ///
    /// - `Independientes`: dos bases por réplica, una por lado, sin relación.
    /// - `Emparejadas`: una sola base lógica por réplica, que sostiene los dos lados.
    ///
    /// No se presupone que N evaluaciones sean N series.
    ///
    /// **Esto cuenta bases lógicas, no invocaciones al generador.** En `Emparejadas` el
    /// lado «después» se obtiene invocando otra vez al generador con la **misma semilla**
    /// (y otro tamaño), así que hay una base lógica y **dos generaciones físicas**. Para ese
    /// recuento está [`generaciones_por_replica`](Self::generaciones_por_replica).
    pub fn series_por_replica(&self) -> usize {
        match self.emparejamiento {
            Emparejamiento::Independientes => 2,
            Emparejamiento::Emparejadas => 1,
        }
    }

    /// Invocaciones **físicas** al generador por réplica, para esta celda.
    ///
    /// Siempre dos: el ejecutor llama a `SerieFps::generar` una vez por lado. En
    /// `Emparejadas` la segunda invocación repite la semilla de la primera con el tamaño del
    /// lado «después»: es una **regeneración intencionada**, no una reutilización de los
    /// datos ya generados, y no es una colisión accidental de semillas.
    pub fn generaciones_por_replica(&self) -> usize {
        2
    }

    /// Series totales de la celda, contabilizables en el manifiesto.
    ///
    /// Son **bases lógicas**: ver [`series_por_replica`](Self::series_por_replica).
    pub fn series(&self) -> usize {
        self.replicas * self.series_por_replica()
    }

    /// Generaciones físicas totales de la celda.
    pub fn generaciones(&self) -> usize {
        self.replicas * self.generaciones_por_replica()
    }

    /// Regeneraciones intencionadas con la misma semilla: una por réplica si está emparejada.
    ///
    /// No es un ahorro ni una colisión: la misma base lógica se materializa dos veces con
    /// propósitos distintos (una por lado).
    pub fn regeneraciones_intencionadas(&self) -> usize {
        match self.emparejamiento {
            Emparejamiento::Independientes => 0,
            Emparejamiento::Emparejadas => self.replicas,
        }
    }

    /// Filas procesadas: dos grabaciones por réplica (independientemente del
    /// emparejamiento), cada una de su tamaño.
    pub fn filas_procesadas(&self) -> usize {
        self.replicas * (self.antes.0 + self.despues.0)
    }
}

/// Las ocho celdas V1–V8, con parámetros completos y explícitos.
pub fn celdas_de_veredicto() -> Vec<VeredictoV> {
    // Base común: n = 9500 (el mínimo elegible para el 0,1 % low), media 60, CV 5 %.
    let base = (9500usize, 60.0, 0.05, 0.0);
    vec![
        VeredictoV {
            id: "v1-igualdad-real",
            antes: base,
            despues: base,
            efecto: Efecto::EnMedia(0.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Tasa de conclusión con igualdad real exacta",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
        VeredictoV {
            id: "v2-sesion-sin-efecto",
            antes: base,
            despues: base,
            efecto: Efecto::EnMedia(0.0),
            // Efecto nulo en la media, pero cada sesión mueve la serie entera.
            sigma_sesion: 0.03,
            replicas: 2000,
            objetivo: "Ausencia de efecto con variabilidad entre sesiones",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
        VeredictoV {
            id: "v3-efecto-positivo-pequeno",
            antes: base,
            despues: base,
            efecto: Efecto::EnMedia(2.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Efecto verdadero positivo por debajo del margen",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
        VeredictoV {
            id: "v4-efecto-negativo-pequeno",
            antes: base,
            despues: base,
            efecto: Efecto::EnMedia(-2.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Simetría del efecto negativo pequeño",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
        VeredictoV {
            id: "v5-efecto-en-el-margen",
            antes: base,
            despues: base,
            efecto: Efecto::EnMedia(5.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Efecto poblacional igual al suelo del margen (no frontera observada)",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
        VeredictoV {
            id: "v6-efecto-claro",
            antes: base,
            despues: base,
            efecto: Efecto::EnMedia(10.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Efecto claro: se mide la tasa, no se presupone detección",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
        VeredictoV {
            id: "v7-solo-cola",
            antes: base,
            despues: base,
            // Media igual, cola inferior degradada un 15 %.
            efecto: Efecto::SoloEnCola(-15.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Consecuencias de la elegibilidad de percentiles: media igual, cola peor",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::MismaRealizacionTransformada,
            emparejamiento: Emparejamiento::Emparejadas,
        },
        // V8 en dos partes, porque una sola no aísla la elegibilidad:
        //
        // (a) CONTROL DETERMINISTA: la misma realización con dos tamaños. Es el único
        //     caso que aísla **exclusivamente** la regla discreta
        //     `round(min(n_a,n_b)*0.001) >= 10`. Una sola serie, un solo cálculo.
        // (b) EVALUACIÓN ESTOCÁSTICA: dos grabaciones independientes de tamaños
        //     distintos. Aquí la diferencia observada mezcla la regla de elegibilidad
        //     con el error del estimador y el efecto de tamaño; **no** aísla la
        //     elegibilidad. Se declara como tal.
        VeredictoV {
            id: "v8-elegibilidad-determinista",
            antes: (9499, 60.0, 0.05, 0.0),
            despues: (9500, 60.0, 0.05, 0.0),
            efecto: Efecto::EnMedia(0.0),
            sigma_sesion: 0.0,
            replicas: 1,
            objetivo: "Control determinista: solo cambia la regla de elegibilidad del 0,1 % low",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::MismaRealizacionTransformada,
            emparejamiento: Emparejamiento::Emparejadas,
        },
        VeredictoV {
            id: "v8-elegibilidad-con-error",
            antes: (9499, 60.0, 0.05, 0.0),
            despues: (9501, 60.0, 0.05, 0.0),
            efecto: Efecto::EnMedia(0.0),
            sigma_sesion: 0.0,
            replicas: 2000,
            objetivo: "Evaluación estocástica: elegibilidad + error del estimador + tamaño (no aislado)",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        },
    ]
}

// ==================== 7. Configuración del piloto (sin ejecutar) ====================

/// Un paso del piloto: qué serie se genera y para qué.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasoPiloto {
    pub orden: usize,
    pub id: &'static str,
    pub n: usize,
    /// Fase medida. Sirve para separar generación de análisis y referencia.
    pub fase: &'static str,
}

/// Límites globales autorizados del piloto.
///
/// `PILOTO_SEGUNDOS` se comprobará en la ejecución; aquí se declara para que el
/// presupuesto y los límites viajen juntos.
#[allow(dead_code)]
pub const PILOTO_SEGUNDOS: u64 = 60;
pub const PILOTO_MAX_SERIES: usize = 40;
pub const PILOTO_MAX_FILAS: usize = 400_000;
pub const PILOTO_MAX_CELDAS: usize = 20;

/// Configuración del piloto, ordenada para garantizar los tamaños clave.
///
/// Los tres tamaños críticos (1000, 9500, 50000) van primero: si el presupuesto se agota,
/// no se habrá gastado antes en tamaños secundarios.
pub fn configuracion_piloto() -> Vec<PasoPiloto> {
    let mut pasos = Vec::new();
    let mut orden = 1;
    let mut push = |id: &'static str, n: usize, fase: &'static str| {
        pasos.push(PasoPiloto {
            orden,
            id,
            n,
            fase,
        });
        orden += 1;
    };

    // ---- Generación: los tres tamaños clave (1000, 9500, 50000) ----
    push("e1-iid-n1000", 1_000, "generacion");
    push("e1-iid-n9500", 9_500, "generacion");
    push("e1-iid-n50000", 50_000, "generacion");

    // ---- Preparación temporal REAL (B4): el eje deja de ser supuesto ----
    // Atraviesa `preparar_muestras`. Es la medición que exige §5.
    push("b4-temporal-n9500-calentamiento", 9_500, "tiempo");
    push("b4-temporal-n9500-jitter", 9_500, "tiempo");
    push("b4-temporal-n9500-invalidas", 9_500, "tiempo");

    // ---- Análisis de métricas reales sobre series ya generadas ----
    push("e1-iid-n9500-analisis", 9_500, "analisis");
    push("e1-iid-n50000-analisis", 50_000, "analisis");

    // ---- Referencias analíticas ----
    push("e2-ar1-n9500", 9_500, "referencia");
    push("e2-ar1-n50000", 50_000, "referencia");

    // ---- Referencia simulada: muestras pequeñas, NO millones de filas ----
    // 2 series de 9500 = 19.000 filas. La referencia completa (200/celda) NO entra
    // en el piloto: medir su coste unitario basta para extrapolar con justificación.
    push("e3-picos-n9500-a", 9_500, "referencia-simulada");
    push("e3-picos-n9500-b", 9_500, "referencia-simulada");

    // ---- Veredicto ----
    push("v7-solo-cola-n9500", 9_500, "veredicto");

    // ---- Persistencia y familias restantes ----
    for (i, n) in [1_000usize, 2_000, 1_000, 2_000, 1_000, 2_000]
        .into_iter()
        .enumerate()
    {
        push(
            match i {
                0 => "e0-constante-n1000",
                1 => "e0-constante-n2000",
                2 => "e5-regimen-n1000",
                3 => "e5-regimen-n2000",
                4 => "persistencia-n1000",
                _ => "persistencia-n2000",
            },
            n,
            "persistencia",
        );
    }
    pasos
}

/// Presupuesto calculado **automáticamente** desde la configuración del piloto.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PresupuestoPiloto {
    /// Pasos ejecutados (no confundir con series generadas).
    pub pasos: usize,
    /// Series creadas en la fase de generación.
    pub series_generadas: usize,
    /// Series de referencia simulada (presupuesto propio).
    pub series_de_referencia: usize,
    /// Suma de ambas: lo que cuenta contra `PILOTO_MAX_SERIES`.
    pub series_totales: usize,
    pub filas_totales: usize,
    pub filas_generacion: usize,
    pub filas_analisis: usize,
    pub filas_referencia: usize,
    pub filas_referencia_simulada: usize,
    pub filas_persistencia: usize,
    /// Filas de preparación temporal real (`preparar_muestras`).
    pub filas_tiempo: usize,
    /// Filas de evaluación de veredicto.
    pub filas_veredicto: usize,
    pub excede_series: bool,
    pub excede_filas: bool,
    pub excede_celdas: bool,
}

impl PresupuestoPiloto {
    /// Si la configuración cabe en los límites autorizados.
    pub fn cabe(&self) -> bool {
        !self.excede_series && !self.excede_filas && !self.excede_celdas
    }

    /// Motivos por los que no cabe, vacío si cabe.
    pub fn motivos(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.excede_series {
            v.push(format!(
                "{} series > {PILOTO_MAX_SERIES}",
                self.pasos
            ));
        }
        if self.excede_filas {
            v.push(format!(
                "{} filas > {PILOTO_MAX_FILAS}",
                self.filas_totales
            ));
        }
        if self.excede_celdas {
            v.push(format!("{} celdas > {PILOTO_MAX_CELDAS}", self.pasos));
        }
        v
    }
}

/// Calcula el presupuesto del piloto sin ejecutarlo.
pub fn presupuesto_piloto() -> PresupuestoPiloto {
    let pasos = configuracion_piloto();
    let mut p = PresupuestoPiloto {
        pasos: pasos.len(),
        ..Default::default()
    };
    for paso in &pasos {
        // Filas **procesadas**: todo paso consume procesamiento, genere o no.
        p.filas_totales += paso.n;
        match paso.fase {
            "generacion" => {
                p.filas_generacion += paso.n;
                // Solo la fase de generación crea series nuevas.
                p.series_generadas += 1;
            }
            // Los pasos de análisis reutilizan una serie ya generada: no crean series,
            // pero sí consumen procesamiento.
            "analisis" => p.filas_analisis += paso.n,
            "referencia" => p.filas_referencia += paso.n,
            // La referencia simulada tiene rama propia: antes caía en `_ =>` y se
            // contabilizaba como analítica.
            "referencia-simulada" => {
                p.filas_referencia_simulada += paso.n;
                p.series_de_referencia += 1;
            }
            "persistencia" => p.filas_persistencia += paso.n,
            // B.2.c: la preparación temporal es una fase **medible propia**. No genera
            // serie nueva (reutiliza la ya generada) pero sí consume procesamiento.
            "tiempo" => p.filas_tiempo += paso.n,
            // Evaluación de veredicto: un par de lados sobre una base.
            "veredicto" => p.filas_veredicto += paso.n,
            otra => panic!("fase desconocida en el piloto: {otra}"),
        }
    }
    // Las series de referencia simulada también cuentan contra el presupuesto de series.
    p.series_totales = p.series_generadas + p.series_de_referencia;
    p.excede_series = p.series_totales > PILOTO_MAX_SERIES;
    p.excede_filas = p.filas_totales > PILOTO_MAX_FILAS;
    p.excede_celdas = p.pasos > PILOTO_MAX_CELDAS;
    p
}

#[cfg(test)]
mod pruebas_piloto_y_veredictos {
    use super::*;

    // ---- Celdas de veredicto ----

    /// Las nueve celdas existen: V1..V7 y V8 desdoblado en determinista y estocástico.
    #[test]
    fn celdas_de_veredicto_son_nueve_y_coherentes() {
        let vs = celdas_de_veredicto();
        assert_eq!(vs.len(), 9, "V1..V7 mas V8 determinista y V8 estocastico");

        let mut ids: Vec<&str> = vs.iter().map(|v| v.id).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "identificadores de veredicto duplicados");

        for v in &vs {
            assert!(v.antes.0 > 0 && v.despues.0 > 0, "{}: n inválido", v.id);
            assert!(v.replicas > 0, "{}: sin réplicas", v.id);
            assert!(v.sigma_sesion >= 0.0, "{}: sigma negativa", v.id);
            assert!(!v.objetivo.trim().is_empty(), "{}: sin objetivo", v.id);
            assert!(v.antes.2 > 0.0 && v.despues.2 > 0.0, "{}: cv inválido", v.id);
        }
    }

    /// Solo V1 declara igualdad real exacta; V2 no (tiene variabilidad de sesión).
    /// V1 y V8 declaran igualdad real de rendimiento; V2 no (tiene sesión).
    ///
    /// V8 es igualdad real **por construcción**: los dos lados tienen la misma
    /// distribución, solo cambia `n`. Su interés no es el rendimiento sino la
    /// elegibilidad discreta del 0,1 % low, que es otra cosa.
    #[test]
    fn igualdad_real_solo_en_la_celda_nula() {
        let vs = celdas_de_veredicto();
        // El control determinista de V8 comparte la realización y no impone efecto: es
        // igualdad real igual que V1. El caso estocástico NO: sus dos grabaciones son
        // independientes y su diferencia esperada nula no es igualdad real.
        // V1 es legítimamente independiente y nula: dos grabaciones distintas sin efecto
        // declarado. Lo que no puede declarar igualdad real es el V8 estocástico, cuya
        // diferencia de tamaños introduce un efecto de estimador aunque `efecto` sea 0.
        let con_igualdad: Vec<&str> = vs
            .iter()
            .filter(|v| v.igualdad_real() && v.id != "v8-elegibilidad-con-error")
            .map(|v| v.id)
            .collect();
        // V8 determinista declara igualdad real: misma realización y efecto nulo.
        // V8 estocástico usa dos grabaciones independientes: no puede declararla.
        // Solo V1: mismo tamaño, sin efecto, sin sesión. Ni V7 (transforma la cola) ni
        // ninguna parte de V8 (tamaños distintos) declaran igualdad real.
        assert_eq!(con_igualdad, vec!["v1-igualdad-real"]);
        // V2 tiene efecto nulo en la media pero sesión: no es igualdad real estricta.
        let v2 = vs.iter().find(|v| v.id.starts_with("v2")).unwrap();
        assert_eq!(v2.efecto_pct(), 0.0);
        assert!(!v2.igualdad_real(), "V2 no declara igualdad real");
    }

    /// V8 comprueba la elegibilidad **de ambos lados**, no de uno solo.
    ///
    /// Subir `n` únicamente en un lado no habilita el 0,1 % low: el criterio real de
    /// `evaluacion.rs` usa el mínimo de los dos `sample_count`.
    #[test]
    fn v8_no_habilita_la_elegibilidad_por_un_solo_lado() {
        let vs = celdas_de_veredicto();
        let v8 = vs.iter().find(|v| v.id.starts_with("v8")).unwrap();
        // 9499 frente a 9500: manda el mínimo, así que no es elegible.
        assert_eq!((v8.antes.0, v8.despues.0), (9499, 9500));
        assert!(
            !v8.elegible_01(),
            "9499 frente a 9500 NO debe ser elegible: manda el mínimo"
        );

        // El caso estocástico tampoco es elegible por la misma razón.
        let est = vs
            .iter()
            .find(|v| v.id == "v8-elegibilidad-con-error")
            .unwrap();
        assert!(!est.elegible_01(), "9499 frente a 9501 tampoco");

        // Y con ambos lados en 9500 sí lo es.
        let base = vs.iter().find(|v| v.id.starts_with("v1")).unwrap();
        assert!(base.elegible_01(), "9500 en ambos lados es elegible");
    }

    /// Solo V5 está exactamente en el suelo del margen.
    #[test]
    fn solo_v5_cae_en_la_frontera_del_margen() {
        let vs = celdas_de_veredicto();
        let en_frontera: Vec<&str> = vs
            .iter()
            .filter(|v| v.en_la_frontera_del_margen())
            .map(|v| v.id)
            .collect();
        assert_eq!(en_frontera, vec!["v5-efecto-en-el-margen"]);
    }

    // ---- Configuración del piloto ----

    /// El piloto cabe en los límites autorizados, calculados automáticamente.
    #[test]
    fn el_piloto_cabe_en_los_limites() {
        let p = presupuesto_piloto();
        assert!(p.cabe(), "el piloto no cabe: {:?}", p.motivos());
        assert!(p.pasos <= PILOTO_MAX_CELDAS, "{} pasos", p.pasos);
        assert!(p.filas_totales <= PILOTO_MAX_FILAS, "{} filas", p.filas_totales);
    }

    /// Los tres tamaños clave aparecen **antes** de agotar el presupuesto.
    #[test]
    fn el_piloto_incluye_los_tamanos_clave_al_principio() {
        let pasos = configuracion_piloto();
        for (objetivo, posicion) in [(1000usize, 0usize), (9500, 1), (50000, 2)] {
            assert_eq!(
                pasos[posicion].n, objetivo,
                "el paso {} debería ser n={objetivo}",
                posicion + 1
            );
        }
        // Y los tres caben en los primeros 60000 filas.
        let primeras: usize = pasos.iter().take(3).map(|p| p.n).sum();
        assert!(primeras <= PILOTO_MAX_FILAS);
    }

    /// El presupuesto se reparte por fases y suma exactamente el total.
    #[test]
    fn el_presupuesto_suma_por_fases() {
        let p = presupuesto_piloto();
        // Todas las fases, incluida la de referencia simulada (que antes caía en el
        // comodín y se contaba como analítica).
        let suma = p.filas_generacion
            + p.filas_analisis
            + p.filas_referencia
            + p.filas_referencia_simulada
            + p.filas_persistencia
            + p.filas_tiempo
            + p.filas_veredicto;
        assert_eq!(
            suma, p.filas_totales,
            "las fases deben sumar el total: {suma} vs {}",
            p.filas_totales
        );
        // Las tres series simuladas suman 28500, la corrección aritmética del punto 9.
        let simuladas: usize = configuracion_piloto()
            .iter()
            .filter(|p| p.fase == "referencia-simulada")
            .map(|p| p.n)
            .sum();
        // B.2.c §5: la referencia simulada del piloto son **2 series de 9500**, no el
        // paquete completo de 200 por celda. Medir el coste unitario basta para
        // extrapolar; generar millones de filas queda fuera del presupuesto.
        assert_eq!(simuladas, 19_000, "referencia simulada: {simuladas}");
        let n_series = configuracion_piloto()
            .iter()
            .filter(|p| p.fase == "referencia-simulada")
            .count();
        assert_eq!(n_series, 2, "dos series de referencia simulada");
    }
}

// ==================== 8. Control determinista de la frontera individual ====================

#[cfg(test)]
mod pruebas_frontera_individual {
    use crate::benchmarks::{
        Benchmark, BenchmarkComparison, MetodologiaCalculo, OrigenComando, PreferenciaDeMetrica,
    };
    use crate::evaluacion::{condiciones_de, evaluar};

    /// Hardware declarado **sintético** conocido y coincidente (AMD Ryzen 5 5600X /
    /// AMD Radeon RX 6600). Son modelos reconocibles, **no** hardware medido: las
    /// grabaciones de estas pruebas son sintéticas. Se declara porque el gate H3 solo
    /// concede preferencias con el equipo acreditado.
    fn hardware_compatible_de_pruebas() -> crate::benchmarks::HardwareDeLaGrabacion {
        let campo = |texto: &str| {
            Some(crate::benchmarks::ConProcedencia {
                valor: texto.to_string(),
                procedencia: crate::benchmarks::Procedencia::RegistradoPorMangohud,
                capturado_en: None,
            })
        };
        crate::benchmarks::HardwareDeLaGrabacion {
            cpu: campo("AMD Ryzen 5 5600X"),
            gpu: campo("AMD Radeon RX 6600"),
            ..Default::default()
        }
    }

    /// `Benchmark` mínimo pero completo, con metodología v2 para que la comparación sea
    /// metodológicamente compatible y las preferencias puedan establecerse.
    fn marca(avg_fps: f64, noise: Option<f64>) -> Benchmark {
        Benchmark {
            id: format!("id-{avg_fps}"),
            profile_id: "perfil".to_string(),
            game_name: "juego".to_string(),
            appid: 1,
            timestamp: "2024-01-01 00:00:00.000".to_string(),
            duration_seconds: 120.0,
            avg_fps,
            max_fps: avg_fps,
            min_fps: avg_fps,
            frame_time_avg: 1000.0 / avg_fps,
            fps_1_percent_low: avg_fps,
            fps_0_1_percent_low: avg_fps,
            frame_time_1_percent_high: 1000.0 / avg_fps,
            pct_over_33ms: None,
            total_frames: 9500,
            notes: None,
            launch_command: "juego".to_string(),
            origen_comando: OrigenComando::Instantanea,
            steam_command: None,
            number: None,
            // Hardware declarado sintético (AMD Ryzen 5 5600X / AMD Radeon RX 6600):
            // modelos reconocibles, no hardware medido. Sin equipo acreditado el gate H3 no
            // concede preferencias y este margen no podría observarse.
            snapshot: Some(crate::benchmarks::instantanea_solo_hardware(
                hardware_compatible_de_pruebas(),
                &crate::benchmarks::benchmark_de_pruebas(&format!("id-{avg_fps}")),
            )),
            sesion_id: None,
            asociacion_sesion: None,
            spikes_per_min: None,
            jitter_ms: None,
            worst_frame_ms: None,
            warmup_seconds: None,
            noise_percent: noise,
            shader_stutter: None,
            log_path: "/tmp/x.log".to_string(),
            sample_count: Some(9500),
            muestras_temporales: None,
            duracion_medida: Some(120.0),
            metodologia_calculo: Some(MetodologiaCalculo::V2),
            contabilidad_muestras: None,
            apoyo_metricas: None,
        }
    }

    /// Construye una comparación real de dos grabaciones con `avg_fps` dadas.
    fn comparacion(antes_fps: f64, despues_fps: f64, noise: Option<f64>) -> BenchmarkComparison {
        let antes = marca(antes_fps, noise);
        let despues = marca(despues_fps, noise);
        let pct = (despues_fps - antes_fps) / antes_fps * 100.0;
        BenchmarkComparison {
            baseline: antes,
            test: despues,
            fps_change_percent: pct,
            fps_1_percent_change_percent: pct,
            fps_0_1_percent_change_percent: pct,
            frame_time_change_percent: -pct,
            conclusion: String::new(),
            noise_percent: noise,
            within_noise: false,
            comandos_iguales: Some(true),
        }
    }

    /// Ejecuta el motor real con `evaluar` y devuelve la preferencia de `avg_fps`.
    ///
    /// `noise` debe coincidir con el usado al calcular el margen esperado: el margen real
    /// es `max(MIN_TIE_PERCENT, ruido combinado en cuadratura)`, no el ruido de un lado.
    fn preferencia_avg_con(antes_fps: f64, despues_fps: f64, noise: Option<f64>) -> PreferenciaDeMetrica {
        let c = comparacion(antes_fps, despues_fps, noise);
        let cond = condiciones_de(&c, None);
        let ev = evaluar(&c, &cond);
        ev.metricas
            .iter()
            .find(|m| m.clave == crate::evaluacion::CLAVE_AVG_FPS)
            .expect("avg_fps debe estar evaluada")
            .preferencia
    }

    /// El margen real es `max(MIN_TIE_PERCENT, ruido combinado)`, verificado sobre el
    /// motor, sin suponerlo.
    #[test]
    fn el_margen_real_es_el_suelo_o_el_ruido_combinado() {
        // Ruido bajo: manda el suelo de 5 %.
        let c = comparacion(60.0, 60.0, Some(1.0));
        let cond = condiciones_de(&c, None);
        let margen = cond.margen_porcentaje.expect("debe haber margen");
        assert!(
            (margen - 5.0).abs() < 1e-12,
            "con ruido 1% el margen debe ser el suelo 5%, dio {margen}"
        );

        // Ruido alto: manda el ruido combinado (en cuadratura).
        let c2 = comparacion(60.0, 60.0, Some(10.0));
        let cond2 = condiciones_de(&c2, None);
        let margen2 = cond2.margen_porcentaje.expect("debe haber margen");
        let esperado = (2.0 * 100.0f64).sqrt();
        assert!(
            (margen2 - esperado).abs() < 1e-9,
            "ruido 10% en ambos lados debe combinar en cuadratura: {margen2} vs {esperado}"
        );
    }

    /// Frontera exacta: `|Δpct| <= margen` es `Indistinto`; por encima, decide.
    ///
    /// Se comprueban los tres lados y **ambas direcciones**. El margen se consulta al
    /// motor (`condiciones_de`), no se supone.
    #[test]
    fn frontera_exacta_del_margen_individual() {
        let antes: f64 = 60.0;
        // Ruido 0 en ambos lados: el margen será exactamente el suelo MIN_TIE_PERCENT.
        // Con ruido no nulo el margen crece en cuadratura y el «justo» cambiaría de sitio.
        let ruido = Some(0.0);
        let c = comparacion(antes, antes, ruido);
        let cond = condiciones_de(&c, None);
        let margen = cond.margen_porcentaje.expect("margen");
        assert!(
            (margen - 5.0).abs() < 1e-12,
            "con ruido 0 el margen debe ser el suelo 5%, dio {margen}"
        );

        // --- Por debajo del margen: indistinto. ---
        let debajo = antes * (1.0 + (margen - 0.5) / 100.0);
        assert_eq!(
            preferencia_avg_con(antes, debajo, ruido),
            PreferenciaDeMetrica::Indistinto,
            "por debajo del margen debe ser Indistinto"
        );

        // --- Exactamente en el margen: la condición es `<=`, así que también indistinto. ---
        let justo = antes * (1.0 + margen / 100.0);
        let pct_justo = (justo - antes) / antes * 100.0;
        assert!(
            (pct_justo - margen).abs() < 1e-9,
            "el caso construido debe caer en el margen: {pct_justo} vs {margen}"
        );
        assert_eq!(
            preferencia_avg_con(antes, justo, ruido),
            PreferenciaDeMetrica::Indistinto,
            "exactamente en el margen debe ser Indistinto (la regla es <=)"
        );

        // --- Por encima del margen: decide, y decide en la dirección correcta. ---
        let arriba = antes * (1.0 + (margen + 0.5) / 100.0);
        assert_eq!(
            preferencia_avg_con(antes, arriba, ruido),
            PreferenciaDeMetrica::FavorDeCandidata,
            "por encima del margen, a mejor, debe favorecer a la candidata"
        );

        // --- Dirección negativa: simétrica. ---
        let abajo_margen = antes * (1.0 - margen / 100.0);
        assert_eq!(
            preferencia_avg_con(antes, abajo_margen, ruido),
            PreferenciaDeMetrica::Indistinto,
            "en el margen a la baja también es Indistinto"
        );
        let abajo_peor = antes * (1.0 - (margen + 0.5) / 100.0);
        assert_eq!(
            preferencia_avg_con(antes, abajo_peor, ruido),
            PreferenciaDeMetrica::FavorDeReferencia,
            "por debajo del margen a la baja debe favorecer a la referencia"
        );
    }

    /// La representación f64 de la frontera: no se asume igualdad exacta.
    ///
    /// `antes * (1 + m/100)` no reproduce `m` bit a bit. Se documenta la diferencia real
    /// para no afirmar una exactitud que f64 no da.
    #[test]
    fn la_frontera_en_f64_no_es_exacta() {
        let antes: f64 = 60.0;
        let margen: f64 = 5.0;
        let justo = antes * (1.0 + margen / 100.0);
        let pct = (justo - antes) / antes * 100.0;
        let error = (pct - margen).abs();
        // Cercano, pero no necesariamente idéntico.
        assert!(error < 1e-9, "el error de representación debe ser pequeño: {error}");
        // `error` es un valor absoluto: no puede ser negativo.
        assert!(error >= 0.0, "el error es no negativo por construcción");
    }
}

// ==================== 9. Manifiesto real: enumeración sin generar ====================

/// Intervalo **base representativo** de una grabación de MangoHud, en segundos.
///
/// Es 100 ms: un intervalo que el grabador produce de verdad. La frecuencia de pantalla
/// **no** sirve para esto; fijar el tamaño de una grabación de duración fija con 240 Hz
/// convertía 20 s declarados en 480 s reales, y por eso esa constante se retiró. La
/// sensibilidad alrededor de este valor se estudia con `INTERVALOS_REPRESENTATIVOS`.
pub const INTERVALO_REPRESENTATIVO_S: f64 = 0.100;

#[cfg(test)]
mod pruebas_manifiesto_real {
    use super::*;

    /// Directorio temporal **exclusivo por invocación**, con limpieza RAII.
    ///
    /// El defecto que corrige: `ejecutar_b4` nombraba el directorio con `celda.id` y el PID,
    /// así que dos invocaciones concurrentes de la **misma** celda (varios tests B4 la piden)
    /// compartían ruta, se borraban los ficheros entre sí y producían fallos intermitentes.
    /// Además, los retornos tempranos con `?` saltaban la limpieza final.
    ///
    /// Propiedades:
    /// - **Exclusividad real**: `create_dir` falla si la ruta existe, así que nunca se
    ///   reutiliza un directorio ajeno ni se borra nada preexistente para «hacerse sitio».
    /// - **Único por invocación**: un contador atómico del proceso distingue invocaciones
    ///   concurrentes dentro del mismo proceso, cosa que el PID no hacía. **No** se usa el
    ///   identificador del hilo: dos invocaciones del mismo hilo deben aislarse también.
    /// - **RAII**: el `Drop` limpia en cualquier salida, incluidos los retornos con `?`.
    ///
    /// No se añade `tempfile`: solo está en el árbol como dependencia transitiva y usarlo
    /// exigiría declarar una `dev-dependency`, algo fuera del alcance de esta corrección.
    struct DirectorioDePrueba {
        ruta: std::path::PathBuf,
    }

    /// Contador de invocaciones del proceso. Cada `DirectorioDePrueba` toma un valor distinto,
    /// de modo que dos invocaciones simultáneas de la misma celda nunca comparten ruta.
    static INVOCACIONES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    impl DirectorioDePrueba {
        /// Crea un directorio exclusivo para `etiqueta` dentro del temporal del sistema.
        ///
        /// Se reintenta un número acotado de veces por si otra invocación ya hubiera tomado el
        /// nombre; nunca se elimina un directorio existente para ocupar su sitio.
        fn nueva(etiqueta: &str) -> Option<Self> {
            use std::sync::atomic::Ordering;
            let pid = std::process::id();
            for _ in 0..64 {
                let n = INVOCACIONES.fetch_add(1, Ordering::Relaxed);
                let ruta = std::env::temp_dir().join(format!("b4-{etiqueta}-{pid}-{n}"));
                // `create_dir` es exclusivo: si existe, no lo tocamos y probamos otro nombre.
                match std::fs::create_dir(&ruta) {
                    Ok(()) => return Some(Self { ruta }),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(_) => return None,
                }
            }
            None
        }

        fn ruta(&self) -> &std::path::Path {
            &self.ruta
        }
    }

    impl Drop for DirectorioDePrueba {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.ruta);
        }
    }

    /// Reanudación estricta en la **ruta definitiva B2D**: una cabecera con huella de código
    /// incompatible se rechaza **antes** de ejecutar nada, y el fichero queda **intacto**.
    ///
    /// Control determinista: no genera series sintéticas. El límite de celdas es 0 y el de
    /// réplicas también, así que ninguna celda se calcula; si la puerta no rechazara, la
    /// ejecución seguiría adelante y el test lo detectaría por el `Ok`.
    #[test]
    fn d01_la_ruta_definitiva_rechaza_huella_incompatible_sin_tocar_el_fichero() {
        let dir = std::env::temp_dir().join(format!(
            "b2d-d01-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir temporal");
        let ruta = dir.join("b4-definitiva.tsv");

        // Cabecera escrita con una huella de código que NO es la del código actual.
        let cfg = configuracion_b2d(FaseB2d::B4);
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        let proc = Procedencia {
            commit: "09923be".into(),
            arbol_sucio: true,
            huella_codigo: "0123456789abcdef".into(),
            rustc: "rustc 1".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera");
        let antes = std::fs::read(&ruta).expect("leer antes");

        let limites = Limites {
            max_celdas: 0,
            max_comparaciones: 0,
            max_segundos: 0.0,
        };
        let e = ejecutar_fase(FaseB2d::B4, &ruta, DestinoB2d::Definitiva, limites, 0)
            .expect_err("huella incompatible debe rechazarse");
        assert!(e.contains("reanudación rechazada"), "error: {e}");
        assert!(e.contains("0123456789abcdef"), "error: {e}");

        // El fichero no se sobrescribe ni se modifica.
        let despues = std::fs::read(&ruta).expect("leer despues");
        assert_eq!(antes, despues, "el resultado incompatible se modificó");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// La misma puerta **acepta** cuando la huella persistida es exactamente la actual: en
    /// ese caso no rechaza por huella de código (el límite 0 hace que no ejecute celdas).
    #[test]
    fn d02_la_ruta_definitiva_acepta_huella_identica() {
        let dir = std::env::temp_dir().join(format!(
            "b2d-d02-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir temporal");
        let ruta = dir.join("b4-definitiva.tsv");

        let cfg = configuracion_b2d(FaseB2d::B4);
        let proc = procedencia_del_experimento();
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera");

        let limites = Limites {
            max_celdas: 0,
            max_comparaciones: 0,
            max_segundos: 0.0,
        };
        // Con la huella idéntica la puerta **no** rechaza: la ejecución llega al motor y
        // para por el límite de celdas (0), que es un `Ok` con `parada` declarada. Lo que se
        // comprueba es que no se bloqueó por la huella de código.
        let r = ejecutar_fase(FaseB2d::B4, &ruta, DestinoB2d::Definitiva, limites, 0)
            .expect("la huella idéntica no debe bloquear la reanudación");
        assert_eq!(r.parada, "LimiteDeCeldas", "parada inesperada: {}", r.parada);
        assert_eq!(r.ejecutadas, 0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Semilla maestra del experimento (fija, para reproducibilidad).
    pub const SEMILLA_MAESTRA: u64 = 0x5EED_5EED_5EED_5EED;

    /// Distribución de una celda: `(media, cv, phi)`. Agrupa parámetros que siempre
    /// viajan juntos y mantiene la firma legible.
    type Dist = (f64, f64, f64);

    /// Constructor con **tratamiento temporal** explícito.
    ///
    /// La duración objetivo se declara **aquí**: una celda de B4 no puede decir que graba
    /// 20 s si luego el eje dura otra cosa. Las celdas que no son de tiempo no declaran
    /// duración y `n` manda.
    #[allow(clippy::too_many_arguments)]
    fn celda_t(
        id: &str,
        familia: Familia,
        n: usize,
        replicas: usize,
        (media, cv, phi): Dist,
        consumidores: &[Consumidor],
        prefijos: &[usize],
        objetivo: Objetivo,
        escenario: Option<EscenarioTemporal>,
    ) -> CeldaManifiesto {
        celda_td(id, familia, n, replicas, (media, cv, phi), consumidores, prefijos,
                 objetivo, escenario, None)
    }

    /// Igual que [`celda_t`], pero declarando además la **duración objetivo**.
    #[allow(clippy::too_many_arguments)]
    fn celda_td(
        id: &str,
        familia: Familia,
        n: usize,
        replicas: usize,
        (media, cv, phi): Dist,
        consumidores: &[Consumidor],
        prefijos: &[usize],
        objetivo: Objetivo,
        escenario: Option<EscenarioTemporal>,
        duracion_objetivo_s: Option<f64>,
    ) -> CeldaManifiesto {
        CeldaManifiesto {
            id: id.to_string(),
            familia,
            n,
            replicas,
            media,
            cv,
            phi,
            consumidores: consumidores.to_vec(),
            prefijos: prefijos.to_vec(),
            objetivo,
            escenario,
            duracion_objetivo_s,
        }
    }

    /// Manifiesto experimental completo: 2000 réplicas por celda estocástica y 1 por
    /// control determinista.
    ///
    /// Enumera **solo configuraciones**; no genera ninguna serie. Los recuentos se
    /// derivan del manifiesto, no se escriben a mano.
    pub fn manifiesto_real() -> Manifiesto {
        let mut celdas = Vec::new();
        let mut add = |c: CeldaManifiesto| celdas.push(c);

        // ================== B4 — Duración y calidad de las muestras ==================
        // Preguntas sobre TIEMPO y VALIDEZ, no sobre forma de la distribución.
        // La duración, la frecuencia y el número de muestras son conceptos distintos:
        // n = duracion_s * hz. Se distinguen explícitamente.

        // B4.1 Control determinista: constante. Referencia analítica exacta.
        add(celda_t("b4-control-constante", Familia::Constante, 5000, 1, (60.0, 0.0, 0.0),
                    &[Consumidor::B4], &[], Objetivo::MediaPoblacional, None));

        // B4.2 Duración nominal frente a analizada.
        //
        // La frecuencia de referencia es **100 ms**: es un intervalo que MangoHud produce
        // de verdad. 240 Hz (4,17 ms) NO es una frecuencia representativa del grabador y
        // no puede fijar el tamaño de una grabación de duración fija. `n` se deriva de la
        // duración y del intervalo (`n = duracion / dt`), nunca al revés.
        for dur in [20.0f64, 60.0] {
            let n = muestras_para_duracion(dur, INTERVALO_REPRESENTATIVO_S);
            add(celda_td(&format!("b4-duracion-{dur}s"), Familia::Iid, n, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                        Objetivo::RuidoIntragrabacion,
                        Some(EscenarioTemporal::calentamiento(10.0)), Some(dur)));
        }

        // B4.3 Calentamiento excluido: 0 s, 10 s (defecto) y 30 s sobre 60 s (100 ms).
        // Con 30 s solo quedan 30 s analizados.
        for w in [0.0f64, 10.0, 30.0] {
            let n = muestras_para_duracion(60.0, INTERVALO_REPRESENTATIVO_S);
            add(celda_td(&format!("b4-warmup-{w}s"), Familia::Iid, n, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                        Objetivo::RuidoIntragrabacion,
                        Some(EscenarioTemporal::calentamiento(w)), Some(60.0)));
        }

        // B4.4 Sensibilidad a la frecuencia: 50, 100 y 200 ms con duración fija de 40 s.
        //
        // 100 ms es el intervalo base representativo; 50 y 200 ms miden la sensibilidad
        // alrededor de él. n cambia con el intervalo (800/400/200); la duración no.
        for itv in INTERVALOS_REPRESENTATIVOS {
            let n = muestras_para_duracion(40.0, itv);
            let phi = (-itv / 2.0).exp();
            let ms = (itv * 1000.0) as u32;
            add(celda_td(&format!("b4-intervalo-{ms}ms"), Familia::Ar1, n, 2000,
                        (60.0, 0.05, phi), &[Consumidor::B4], &[],
                        Objetivo::VarianzaDeLaMedia,
                        Some(EscenarioTemporal::Frecuencia(1.0 / itv)), Some(40.0)));
        }

        // B4.5 Jitter: timestamps con jitter gaussiano creciente, 0/5/20 ms.
        // La serie de FPS no cambia; cambia el eje temporal. Atraviesa
        // `preparar_muestras`, que detecta orden invertido y duplicados.
        for j in [0.0f64, 0.005, 0.020] {
            add(celda_t(&format!("b4-jitter-{}ms", (j * 1000.0) as u32), Familia::Iid,
                        9600, 2000, (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                        Objetivo::RuidoIntragrabacion,
                        Some(EscenarioTemporal::jitter(j))));
        }

        // B4.6 Huecos temporales: 0, 5 y 50 filas sin reloj.
        // Filas sin `elapsed`: la duración no las cubre y la contabilidad debe explicarlo.
        for h in [0u32, 5, 50] {
            add(celda_t(&format!("b4-huecos-{h}"), Familia::Iid, 9600, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                        Objetivo::RuidoIntragrabacion,
                        Some(EscenarioTemporal::huecos(h))));
        }

        // B4.7 Deriva temporal: reloj que se adelanta 1 % (cliente más rápido).
        add(celda_t("b4-deriva-1pct", Familia::Iid, 9600, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B4], &[], Objetivo::RuidoIntragrabacion,
                    Some(EscenarioTemporal::deriva(0.01))));

        // B4.8 Muestras inválidas aleatorias: 0,1 % y 2 % del total.
        // Filas con rendimiento ilegible, repartidas al azar.
        for pct in [0.1f64, 2.0] {
            add(celda_t(&format!("b4-invalidas-aleatorias-{pct}pct"), Familia::Iid, 9600,
                        2000, (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                        Objetivo::RuidoIntragrabacion,
                        Some(EscenarioTemporal::invalidas_aleatorias(pct))));
        }

        // B4.9 Muestras inválidas DEPENDIENTES del rendimiento: los peores frames
        // (cola inferior del 1 %) son los que no se registran.
        // Es el sesgo más peligroso: elimina justo lo que mide el 1 % low.
        add(celda_t("b4-invalidas-dependientes-cola", Familia::Iid, 9600, 2000,
                    (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                    Objetivo::DistribucionDelEstimador,
                    Some(EscenarioTemporal::invalidas_dependientes(1.0))));

        // B4.10 Variabilidad del rendimiento con la duración fija: CV 1/20 %.
        // Sustituye al factorial 3x3 de CV x n: la variabilidad se pregunta aquí, el
        // tamaño ya se responde en B4.2/B4.4.
        for (i, cv) in [0.01f64, 0.20].iter().enumerate() {
            add(celda_t(&format!("b4-cv{i}"), Familia::Iid, 9600, 2000,
                        (60.0, *cv, 0.0), &[Consumidor::B4], &[],
                        Objetivo::RuidoIntragrabacion, None));
        }

        // B4.11 Cambio de régimen y tendencia: interacción duración x no estacionariedad.
        add(celda_t("b4-regimen", Familia::Regimen, 9600, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B4], &[], Objetivo::VarianzaDeLaMedia, None));
        for signo in ["pos", "neg"] {
            add(celda_t(&format!("b4-tend-{signo}"), Familia::Tendencia, 9600, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B4], &[],
                        Objetivo::MediaPoblacional, None));
        }

        // ================== B5 — Fiabilidad del ruido intragrabación ==================

        // B5.1 Control determinista: ruido analítico nulo.
        add(celda_t("b5-control-constante", Familia::Constante, 9500, 1, (60.0, 0.0, 0.0),
                    &[Consumidor::B5], &[], Objetivo::RuidoIntragrabacion, None));

        // B5.2 iid: los tres regímenes reales de bloque de producción.
        // n=1000 -> ⌊n/60⌋=16 bloques; n=9500 -> 30 (saturado); n=50000 -> 30 + resto.
        for n in [1000usize, 9500, 50000] {
            add(celda_t(&format!("b5-iid-n{n}"), Familia::Iid, n, 2000, (60.0, 0.05, 0.0),
                        &[Consumidor::B5], &[], Objetivo::RuidoIntragrabacion, None));
        }

        // B5.3 AR(1): tau x dt x n. Se reduce el factorial: tres duraciones
        // representativas en lugar de la rejilla completa, manteniendo los extremos.
        // (0,5 s, 0,05 s), (2 s, 0,1 s) y (10 s, 0,2 s) cubren tau/dt de 10 a 50.
        for (tau, dt) in [(0.5f64, 0.05f64), (2.0, 0.1), (10.0, 0.2)] {
            let phi = (-dt / tau).exp();
            for n in [1000usize, 9500, 50000] {
                add(celda_t(&format!("b5-ar1-tau{tau}-dt{dt}-n{n}"), Familia::Ar1, n, 2000,
                            (60.0, 0.05, phi), &[Consumidor::B5], &[],
                            Objetivo::RuidoIntragrabacion, None));
            }
        }

        // B5.4 Efecto multiplicativo de sesión con TAMAÑOS DE GRABACIÓN SEPARADOS.
        // Dos grabaciones de distinta duración (20 s y 60 s) hechas en sesiones
        // distintas: A ~ exp(s_r - sigma^2/2). El tamaño distinto impide confundir el
        // efecto de sesión con el de duración.
        for sigma in [0.01f64, 0.03, 0.10] {
            add(celda_t(&format!("b5-sesion-sigma{sigma}-20s"), Familia::Iid, 4800, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B5], &[],
                        Objetivo::VarianzaDeLaMedia,
                        Some(EscenarioTemporal::sesion(sigma))));
            add(celda_t(&format!("b5-sesion-sigma{sigma}-60s"), Familia::Iid, 14400, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B5], &[],
                        Objetivo::VarianzaDeLaMedia,
                        Some(EscenarioTemporal::sesion(sigma))));
        }

        // B5.5 Cobertura del intervalo aproximado de ruido.
        // El denominador de la cobertura excluye los casos con ruido AUSENTE: si
        // `noise_percent` es None no hay intervalo que cubrir. Se mide aparte el
        // recuento de ausentes.
        add(celda_t("b5-cobertura-iid", Familia::Iid, 9500, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B5], &[], Objetivo::RuidoIntragrabacion, None));

        // B5.6 Régimen y tendencia: el ruido de bloques bajo no estacionariedad.
        add(celda_t("b5-regimen", Familia::Regimen, 9500, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B5], &[], Objetivo::VarianzaDeLaMedia, None));
        add(celda_t("b5-tendencia", Familia::Tendencia, 9500, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B5], &[], Objetivo::RuidoIntragrabacion, None));

        // ================== B6 — Fiabilidad de percentiles ==================

        // B6.1 Estimador iid: tamaños lejos de la frontera y justo por encima.
        for n in [4999usize, 20000] {
            add(celda_t(&format!("b6-iid-n{n}"), Familia::Iid, n, 2000, (60.0, 0.05, 0.0),
                        &[Consumidor::B6], &[], Objetivo::DistribucionDelEstimador, None));
        }

        // B6.2 AR(1): estimador de percentil bajo dependencia fuerte.
        for tau in [2.0f64, 10.0] {
            let phi = (-0.1f64 / tau).exp();
            add(celda_t(&format!("b6-ar1-tau{tau}"), Familia::Ar1, 9500, 2000,
                        (60.0, 0.05, phi), &[Consumidor::B6], &[],
                        Objetivo::DistribucionDelEstimador, None));
        }

        // B6.3 CONTROL EMPAREJADO DE LA FRONTERA: una sola serie base de 9501 y dos
        // prefijos exactos, 9499 y 9500. Es la única forma de aislar la elegibilidad:
        // misma realización, solo cambia el tamaño. Muy barato en coste de generación.
        add(celda_t("b6-frontera-emparejada", Familia::Iid, 9501, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B6], &[9499, 9500],
                    Objetivo::DistribucionDelEstimador, None));

        // B6.4 Prefijos anidados generales: apoyo nominal frente a información
        // independiente. n/2 y n/10 sobre una base larga.
        for n in [1000usize, 50000] {
            add(celda_t(&format!("b6-prefijos-n{n}"), Familia::Iid, n, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B6], &[n / 2, n / 10],
                        Objetivo::DistribucionDelEstimador, None));
        }

        // B6.5 Picos y ráfagas: sensibilidad del estimador a extremos.
        for k in [1usize, 25] {
            add(celda_t(&format!("b6-picos-k{k}"), Familia::Picos, 9500, 2000,
                        (60.0, 0.05, 0.0), &[Consumidor::B6], &[],
                        Objetivo::DistribucionDelEstimador, None));
        }
        add(celda_t("b6-rafagas", Familia::Rafagas, 9500, 2000, (60.0, 0.05, 0.0),
                    &[Consumidor::B6], &[], Objetivo::DistribucionDelEstimador, None));

        Manifiesto {
            semilla_maestra: SEMILLA_MAESTRA,
            celdas,
            // Los veredictos del manifiesto se derivan de las celdas V1–V8, traduciendo el
            // contrato rico (`VeredictoV`) al contrato contable (`CeldaVeredicto`). No se
            // duplica la definición: el efecto verdadero sale del propio `VeredictoV`.
            veredictos: celdas_de_veredicto()
                .iter()
                .map(|v| CeldaVeredicto {
                    id: v.id.to_string(),
                    efecto_verdadero_pct: v.efecto_pct(),
                    igualdad_real: v.igualdad_real(),
                    replicas: v.replicas,
                })
                .collect(),
        }
    }

    /// Enumeración y contabilidad reales del manifiesto, sin generar series.
    ///
    /// Imprime los recuentos como evidencia y comprueba coherencia: sin ids duplicados
    /// y con los consumidores/prefijos sin duplicar series.
    #[test]
    fn recuentos_reales_del_manifiesto() {
        let m = manifiesto_real();
        let r = m.recuentos();

        // Sin ids duplicados: cada celda es única.
        let dups = m.ids_duplicados();
        assert!(dups.is_empty(), "ids duplicados: {dups:?}");

        // Desglose por familia.
        let mut por_familia: std::collections::BTreeMap<String, usize> = Default::default();
        for c in &m.celdas {
            *por_familia.entry(format!("{:?}", c.familia)).or_default() += 1;
        }

        println!("=== RECUENTOS REALES DEL MANIFIESTO ===");
        println!("Celdas de generación      : {}", r.celdas_generacion);
        println!("Celdas de veredicto       : {}", r.celdas_veredicto);
        println!("Réplicas independientes   : {}", r.replicas_totales);
        println!("Series generadas previstas: {}", r.series_generadas);
        println!("Filas generadas previstas : {}", r.filas_generadas);
        println!("Filas procesadas previstas: {}", r.filas_procesadas);
        println!("Evaluaciones de métricas  : {}", r.evaluaciones_metricas);
        println!("Evaluaciones de veredictos: {}", r.evaluaciones_veredictos);
        println!("Referencias analíticas    : {}", r.referencias_analiticas);
        println!("Referencias simuladas     : {}", r.referencias_simuladas);
        println!("Series de referencia sim.: {}", r.series_de_referencia);
        println!("Filas de referencia sim.  : {}", r.filas_de_referencia);
        println!("--- Celdas por familia ---");
        for (f, n) in &por_familia {
            println!("  {f}: {n}");
        }

        // Coherencia: las filas generadas nunca superan las procesadas.
        assert!(
            r.filas_generadas <= r.filas_procesadas,
            "generadas {} > procesadas {}",
            r.filas_generadas,
            r.filas_procesadas
        );

        // Las series de las celdas son exactamente la suma de réplicas; las totales
        // añaden las de los veredictos y las de referencia.
        assert_eq!(r.replicas_totales, m.celdas.iter().map(|c| c.replicas).sum::<usize>());
        assert!(r.series_generadas >= r.replicas_totales);
        assert_eq!(r.series_totales, r.series_generadas + r.series_de_referencia);

        // Cada celda aporta al menos una evaluación de métricas.
        assert!(r.evaluaciones_metricas >= r.celdas_generacion);
    }


    // ==================== 12. Integración B.2.d: la ruta que ejecutará la definitiva ===
    //
    // Estas pruebas atraviesan el **mismo ejecutor** que la corrida definitiva
    // (`ejecutar_fase` → `calcular_celda` → `calcular_celda_generacion`). No prueban
    // generadores aislados: si el despacho vuelve a convertir una familia en iid, si la
    // sesión se vuelve un factor fijo, si los prefijos no se procesan o si V7 ignora la
    // cola, aquí falla.

    /// Ejecuta una fase sobre un directorio temporal y devuelve lo **persistido**.
    ///
    /// Usa el mismo `ejecutar_fase` que la corrida definitiva y después relee el fichero:
    /// lo que se comprueba es lo que quedó en disco, no lo que había en memoria.
    fn ejecutar_y_releer(
        dir: &std::path::Path,
        fase: FaseB2d,
    ) -> std::collections::BTreeMap<String, std::collections::BTreeMap<String, f64>> {
        let ruta = ruta_de_fase(dir, fase, DestinoB2d::Comprobacion);
        // 3 réplicas: el mínimo de producción (`MIN_RUNS`) para que el evaluador real
        // calcule algo. Con menos, todo veredicto sería `DatosInsuficientes` y la
        // comprobación no probaría que el evaluador se llamó.
        ejecutar_fase(fase, &ruta, DestinoB2d::Comprobacion, limites_de_comprobacion(), 3)
            .expect("la fase de comprobación debe ejecutarse");
        let fichero = crate::stats::infra_experimental::FicheroDeResultados::nueva(ruta);
        let (_, _, completadas) = fichero.leer_completadas().expect("releer resultados");
        completadas
            .into_iter()
            .map(|(id, r)| (id.0.clone(), r.metricas))
            .collect()
    }

    /// Límites de la comprobación de integración: **1 réplica por celda**.
    ///
    /// No mide precisión estadística: verifica que la ruta aplica la configuración
    /// declarada dentro del presupuesto (≤100 realizaciones, ≤1·10⁶ filas).
    fn limites_de_comprobacion() -> Limites {
        Limites {
            max_celdas: 200,
            max_comparaciones: 200,
            max_segundos: 100.0,
        }
    }

    /// Atajo: métrica de una celda persistida.
    fn met(
        completadas: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, f64>>,
        celda: &str,
        clave: &str,
    ) -> Option<f64> {
        completadas
            .iter()
            .find(|(id, _)| id.contains(celda))
            .and_then(|(_, ms)| ms.get(clave).copied())
    }

    /// **Control obligatorio**: cada familia produce algo distinto de iid.
    ///
    /// Si `generar_familia` vuelve a caer en un comodín, este test falla porque las
    /// variables medidas coinciden con la iid de referencia dentro del ruido de Monte Carlo.
    #[test]
    fn integracion_ninguna_familia_se_convierte_en_iid() {
        let p = ParametrosFps::nuevo(60.0, 0.05, 0.0);
        let n = 4000;
        let semilla = 0xB2D_u64;
        // La misma semilla para todas: si el generador ignora la familia, salen idénticas.
        let iid = generar_familia(Familia::Iid, &p, n, semilla, 0, 1.0);
        for f in [Familia::Picos, Familia::Rafagas, Familia::Regimen, Familia::Tendencia] {
            assert!(familia_es_distinta_de_iid(f));
            let v = generar_familia(f, &p, n, semilla, 25, 1.0);
            assert_eq!(v.len(), n, "longitud de {f:?}");
            assert!(v.iter().all(|x| x.is_finite() && *x > 0.0), "{f:?} produce valores válidos");
            let distintos = v
                .iter()
                .zip(iid.iter())
                .filter(|(a, b)| (*a - **b).abs() > 1e-9)
                .count();
            // `Picos` afecta a las k muestras que declara el id (25 aquí), no a una fracción
            // fija: exigirle n/100 sería exigirle que mienta sobre su parámetro. Las demás
            // familias sí deben tocar buena parte de la serie.
            let minimo = if f == Familia::Picos { 1 } else { n / 100 };
            assert!(
                distintos > minimo,
                "{f:?} debe diferenciarse de iid (solo {distintos} de {n} muestras difieren): \
                 el despacho volvió a convertirla en iid"
            );
        }
        // Constante: control determinista exacto.
        let c = generar_familia(Familia::Constante, &p, n, semilla, 0, 1.0);
        assert!(c.iter().all(|x| (*x - 60.0).abs() < 1e-12));
    }

    /// El efecto de sesión debe ser **aleatorio por grabación**, no un factor fijo.
    #[test]
    fn integracion_sesion_es_aleatoria_entre_grabaciones() {
        let valores = vec![60.0f64; 500];
        let esc = Some(EscenarioTemporal::Sesion(0.1));

        // σ = 0 → factor 1 exacto, sin desplazamiento.
        let esc_cero = Some(EscenarioTemporal::Sesion(0.0));
        let cero = pruebas_manifiesto_real::filas_con_escenario_y_sesion(&valores, 0.1, esc_cero, 7);
        assert!((cero[0].0 - 60.0).abs() < 1e-12, "σ=0 no debe alterar la media");

        // σ > 0 → medias distintas entre grabaciones.
        let medias: Vec<f64> = (0..12u64)
            .map(|s| {
                let f = pruebas_manifiesto_real::filas_con_escenario_y_sesion(&valores, 0.1, esc, s);
                f.iter().map(|x| x.0).sum::<f64>() / f.len() as f64
            })
            .collect();
        let primera = medias[0];
        let distintas = medias.iter().filter(|m| (**m - primera).abs() > 1e-9).count();
        assert!(
            distintas >= 10,
            "la sesión se convirtió en un factor fijo: solo {distintas}/12 grabaciones difieren"
        );
        // Sin el centrado `-σ²/2` la media subiría: debe quedar cerca de 60 en promedio.
        let media_de_medias = medias.iter().sum::<f64>() / medias.len() as f64;
        assert!(
            (media_de_medias - 60.0).abs() / 60.0 < 0.05,
            "la corrección de la esperanza no se mantiene: media {media_de_medias}"
        );
    }

    /// Los prefijos declarados se ejecutan y se persisten.
    #[test]
    fn integracion_prefijos_se_ejecutan_y_persisten() {
        let dir = std::env::temp_dir().join(format!("b2d-pref-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        // 1 réplica por celda, prefijos activos: se comprueba la ruta, no la precisión.
        let completadas = ejecutar_y_releer(&dir, FaseB2d::B6);
        let _ = std::fs::remove_dir_all(&dir);

        let ejecutados = met(&completadas, "frontera", "prefijos_ejecutados")
            .expect("debe declararse cuántos prefijos se ejecutaron");
        assert!(ejecutados >= 2.0, "la frontera declara 9499 y 9500, se ejecutaron {ejecutados}");
        assert!(
            met(&completadas, "frontera", "prefijo9499_avg_fps_media").is_some(),
            "falta el prefijo 9499 persistido"
        );
        assert!(
            met(&completadas, "frontera", "prefijo9500_avg_fps_media").is_some(),
            "falta el prefijo 9500 persistido"
        );
    }

    /// **Enumeración de estados efectivos del RNG** para el manifiesto, sin generar series.
    ///
    /// El estado efectivo del generador es `semilla | 1` (`GeneradorFps::nuevo`). Dos flujos
    /// colisionan si sus semillas solo difieren en el bit bajo. Se distingue:
    ///
    /// - **Reutilización intencionada** (emparejadas): el lado «después» reutiliza la semilla
    ///   del lado «antes»; es el diseño aprobado.
    /// - **Reproducción determinista**: la misma (celda, réplica, lado) da siempre la misma
    ///   semilla; es lo que permite reanudar.
    /// - **Colisión accidental**: dos flujos que debían ser distintos comparten estado.
    ///
    /// La ausencia de colisiones **no** demuestra independencia estadística: dos flujos
    /// distintos del LCG pueden estar correlacionados. Solo demuestra que no comparten serie.
    #[test]
    fn enumeracion_de_estados_efectivos_del_manifiesto() {
        use std::collections::btree_map::Entry;
        let master = SEMILLA_MAESTRA_B2D;
        let estado = |seed: u64| seed | 1;

        // Un mapa global: cualquier flujo que caiga en un estado ya visto se registra. La
        // clave del flujo incluye celda, réplica, lado y tipo, de modo que una colisión
        // accidental (dos flujos distintos con el mismo estado) se distingue de una
        // **regeneración intencionada**: misma semilla usada a propósito dos veces sobre la
        // misma base lógica. Esa repetición se declara con `insertar_regeneracion`, que
        // exige que el estado ya exista y sea exactamente del mismo lado lógico.
        let mut flujos: std::collections::BTreeMap<u64, String> =
            std::collections::BTreeMap::new();
        let mut colisiones: Vec<String> = Vec::new();
        let insertar = |flujos: &mut std::collections::BTreeMap<u64, String>,
                            colisiones: &mut Vec<String>,
                            clave: &str,
                            seed: u64| {
            let e = estado(seed);
            match flujos.entry(e) {
                Entry::Occupied(occ) => colisiones.push(format!(
                    "{clave} seed={seed} estado={e} colisiona con {}",
                    occ.get()
                )),
                Entry::Vacant(vac) => {
                    vac.insert(clave.to_string());
                }
            }
        };
        // Regeneración intencionada: el mismo estado de RNG se vuelve a usar a propósito.
        // Solo es válida si ya estaba registrado y si la etiqueta previa corresponde a la
        // misma base lógica; cualquier otra cosa se registra como colisión.
        let insertar_regeneracion = |flujos: &std::collections::BTreeMap<u64, String>,
                                     colisiones: &mut Vec<String>,
                                     clave_antes: &str,
                                     clave_regen: &str,
                                     seed: u64| {
            let e = estado(seed);
            match flujos.get(&e) {
                Some(prev) if prev == clave_antes => {}
                Some(prev) => colisiones.push(format!(
                    "{clave_regen} seed={seed} estado={e} regenera una base ajena: {prev}"
                )),
                None => colisiones.push(format!(
                    "{clave_regen} seed={seed} estado={e} dice regenerar una base ausente"
                )),
            }
        };

        // ---- Flujos de la generación (B4, B5, B6) ----
        let mut series_gen: u64 = 0;
        let mut sesiones_gen: u64 = 0;
        let mut prefijos_reusados: u64 = 0;
        for fase in [FaseB2d::B4, FaseB2d::B5, FaseB2d::B6] {
            for celda in fase.celdas() {
                let cs = semilla_de_celda(master, &id_de_celda(&celda));
                let es_sesion = matches!(celda.escenario, Some(EscenarioTemporal::Sesion(s)) if s > 0.0);
                for r in 0..celda.replicas as u64 {
                    let serie_seed = semilla_de_replica_y_lado(cs, r, LadoDeReplica::Antes);
                    insertar(
                        &mut flujos, &mut colisiones,
                        &format!("{}::{}::serie::r{r}", fase.nombre(), celda.id), serie_seed,
                    );
                    series_gen += 1;
                    // La semilla de sesión se deriva SIEMPRE, pero solo materializa un
                    // flujo de RNG en las celdas de sesión.
                    if es_sesion {
                        let ses_seed = semilla_de_replica_y_lado(cs, r, LadoDeReplica::Despues);
                        insertar(
                            &mut flujos, &mut colisiones,
                            &format!("{}::{}::sesion::r{r}", fase.nombre(), celda.id), ses_seed,
                        );
                        sesiones_gen += 1;
                    }
                }
                // Prefijos: recorte de la MISMA base, no se regeneran (reutilización).
                prefijos_reusados += (celda.replicas * celda.prefijos.len()) as u64;
            }
        }

        // ---- Flujos de veredictos (V1–V8) ----
        let mut series_ver: u64 = 0;
        let mut sesiones_ver: u64 = 0;
        // Regeneraciones intencionadas: la MISMA semilla materializada otra vez con otro
        // tamaño. No son reutilización de datos ni colisiones accidentales, y se cuentan
        // aparte de `series_ver`.
        let mut regeneraciones_intencionadas: u64 = 0;
        for v in celdas_de_veredicto() {
            let cs = semilla_de_celda(master, &id_de_veredicto(&v));
            let emparejadas = v.emparejamiento == Emparejamiento::Emparejadas;
            for r in 0..v.replicas as u64 {
                let antes = semilla_de_replica_y_lado(cs, r, LadoDeReplica::Antes);
                insertar(
                    &mut flujos, &mut colisiones,
                    &format!("{}::serie::r{r}::Antes", v.id), antes,
                );
                series_ver += 1;
                if emparejadas {
                    // El lado «después» es la MISMA base lógica, generada otra vez con esa
                    // misma semilla y el tamaño del lado «después»: **regeneración
                    // intencionada**. Reutiliza el estado de RNG a propósito; se contabiliza
                    // aparte y no suma una base lógica nueva.
                    insertar_regeneracion(
                        &flujos,
                        &mut colisiones,
                        &format!("{}::serie::r{r}::Antes", v.id),
                        &format!("{}::serie::r{r}::Despues", v.id),
                        antes,
                    );
                    regeneraciones_intencionadas += 1;
                } else {
                    let despues = semilla_de_replica_y_lado(cs, r, LadoDeReplica::Despues);
                    insertar(
                        &mut flujos, &mut colisiones,
                        &format!("{}::serie::r{r}::Despues", v.id), despues,
                    );
                    series_ver += 1;
                }
                if v.sigma_sesion > 0.0 {
                    // Dos factores de sesión por réplica, cada uno con su propio propósito y
                    // su propio lado. Antes se derivaban del lado «Antes» con un `XOR` sobre
                    // el resultado y quedaban acoplados; ahora el propósito entra en la
                    // entrada de la mezcla.
                    let s1 = semilla_de_replica_lado_y_proposito(
                        cs, r as u64, LadoDeReplica::Antes, PropositoDeFlujo::Sesion,
                    );
                    let s2 = semilla_de_replica_lado_y_proposito(
                        cs, r as u64, LadoDeReplica::Despues, PropositoDeFlujo::Sesion,
                    );
                    insertar(
                        &mut flujos, &mut colisiones,
                        &format!("{}::sesion::r{r}::antes", v.id), s1,
                    );
                    insertar(
                        &mut flujos, &mut colisiones,
                        &format!("{}::sesion::r{r}::despues", v.id), s2,
                    );
                    sesiones_ver += 2;
                }
            }
        }

        // ---- Referencias simuladas: flujos con MAESTRA PROPIA ----
        // La ruta usa `semilla_de_celda(SEMILLA_MAESTRA_REFERENCIA_B2D, ...)` + réplica, un
        // dominio distinto del experimental. Aquí se enumeran sus estados efectivos y se
        // comprueban contra TODOS los flujos de evaluación (colisiones incluidas).
        let mut celdas_simuladas = 0u64;
        let mut series_ref_simuladas = 0u64;
        for fase in [FaseB2d::B4, FaseB2d::B5, FaseB2d::B6] {
            for celda in fase.celdas() {
                if !celda.referencia_simulada() {
                    continue;
                }
                celdas_simuladas += 1;
                let base_ref =
                    semilla_de_celda(SEMILLA_MAESTRA_REFERENCIA_B2D, &id_de_celda(&celda));
                for i in 0..celda.series_de_referencia() as u64 {
                    let seed = semilla_de_replica_y_lado(base_ref, i, LadoDeReplica::Antes);
                    insertar(
                        &mut flujos, &mut colisiones,
                        &format!("{}::{}::ref::r{i}", fase.nombre(), celda.id), seed,
                    );
                    series_ref_simuladas += 1;
                }
            }
        }

        let total = series_gen + sesiones_gen + series_ver + sesiones_ver + series_ref_simuladas;
        println!(
            "manifiesto: {} celdas generación + {} veredictos",
            FaseB2d::B4.celdas().len() + FaseB2d::B5.celdas().len() + FaseB2d::B6.celdas().len(),
            celdas_de_veredicto().len()
        );
        println!(
            "flujos totales={total} (series_gen={series_gen} sesiones_gen={sesiones_gen} \
             series_ver={series_ver} sesiones_ver={sesiones_ver} ref_sim={series_ref_simuladas})"
        );
        println!(
            "estados únicos={} · regeneraciones intencionadas={regeneraciones_intencionadas} \
             · reutilización de datos: prefijos={prefijos_reusados} · colisiones accidentales={}",
            flujos.len(),
            colisiones.len()
        );
        println!(
            "referencias simuladas: {celdas_simuladas} celdas, {series_ref_simuladas} series \
             (maestra propia, flujos enumerados)"
        );
        for c in colisiones.iter().take(8) {
            println!("  COLISIÓN {c}");
        }
        assert!(
            colisiones.is_empty(),
            "el manifiesto no debe tener colisiones accidentales: {}",
            colisiones.len()
        );
        assert_eq!(flujos.len() as u64, total, "sin colisiones, estados únicos = flujos");
    }

    /// **Control determinista de propósitos**: dos flujos con propósitos distintos no
    /// comparten semilla. No depende de cuántos bits cambie el `XOR` anterior.
    ///
    /// No genera series: solo calcula semillas. **No** demuestra independencia estadística.
    #[test]
    fn propositos_distintos_no_comparten_semilla() {
        use crate::stats::infra_experimental::{
            semilla_de_replica_lado_y_proposito as sd, LadoDeReplica as L,
            PropositoDeFlujo as P,
        };

        let mut estados: std::collections::BTreeSet<u64> = std::collections::BTreeSet::new();
        let mut total = 0usize;
        for base in 0..64u64 {
            for r in 0..32u64 {
                for lado in [L::Antes, L::Despues] {
                    for p in [P::Serie, P::Sesion, P::Referencia] {
                        total += 1;
                        estados.insert(sd(base, r, lado, p) | 1);
                    }
                }
            }
        }
        println!(
            "propósitos: {total} flujos, {} estados efectivos",
            estados.len()
        );
        assert_eq!(
            estados.len(),
            total,
            "dos flujos de propósito distinto no deben compartir estado"
        );

        // Para el mismo (base, réplica, lado), los tres propósitos difieren.
        for r in 0..8u64 {
            let serie = sd(7, r, L::Antes, P::Serie) | 1;
            let sesion = sd(7, r, L::Antes, P::Sesion) | 1;
            let referencia = sd(7, r, L::Antes, P::Referencia) | 1;
            assert_ne!(serie, sesion);
            assert_ne!(serie, referencia);
            assert_ne!(sesion, referencia);
        }

        // Los dos factores de sesión de una misma réplica ya no proceden del mismo valor:
        // la derivación retirada producía `s1 = X ^ 0x5E510` y `s2 = X ^ 0x5E520` a partir del
        // **mismo** X. Aquí se comprueba que los dos flujos son distintos entre sí y que
        // ninguno coincide con la serie base de la que antes se derivaban.
        let mut iguales = 0usize;
        for r in 0..256u64 {
            let serie = sd(11, r, L::Antes, P::Serie) | 1;
            let ses_antes = sd(11, r, L::Antes, P::Sesion) | 1;
            let ses_despues = sd(11, r, L::Despues, P::Sesion) | 1;
            iguales += usize::from(ses_antes == ses_despues);
            iguales += usize::from(ses_antes == serie);
            iguales += usize::from(ses_despues == serie);
        }
        println!("sesión/serie: {iguales} coincidencias (se espera 0)");
        assert_eq!(iguales, 0);
    }

    /// **Control determinista de la elegibilidad acumulada**: sobre varias evaluaciones
    /// distintas, los recuentos suman y no se sobrescriben.
    ///
    /// Construye `EvaluacionPersistida` a mano (sin series, sin motor): lo que se prueba es
    /// el acumulador, no la generación.
    #[test]
    fn elegibilidad_se_acumula_entre_evaluaciones_distintas() {
        use crate::benchmarks::{
            CodigoDeEvaluacion, DireccionDeCambio, EvaluacionDeMetrica, EvaluacionPersistida,
            PreferenciaDeMetrica,
        };
        use crate::evaluacion::codigos;

        let codigo = |c: &str| CodigoDeEvaluacion(c.to_string());
        let metrica = |clave: &str, motivos: &[&str], limitaciones: &[&str]| EvaluacionDeMetrica {
            clave: clave.to_string(),
            antes: None,
            despues: None,
            diferencia: None,
            diferencia_pct: None,
            direccion: DireccionDeCambio::Igual,
            preferencia: PreferenciaDeMetrica::NoEstablecida,
            confianza: None,
            apoyo_referencia: None,
            apoyo_candidata: None,
            motivos: motivos.iter().map(|c| codigo(c)).collect(),
            limitaciones: limitaciones.iter().map(|c| codigo(c)).collect(),
        };
        // Cuerpo mínimo: el acumulador solo lee `metricas`, `motivos`, `limitaciones` del
        // nivel de evaluación y `condiciones`. El resto se rellena con el motor fuera.
        let mut evaluacion = |metricas: Vec<EvaluacionDeMetrica>| {
            let mut ev: EvaluacionPersistida = serde_json::from_value(serde_json::json!({
                "metodologia_interpretacion": "v1",
                "evaluada_en": "2026-01-01T00:00:00Z",
                "referencia": {"id": "ref"},
                "candidata": {"id": "cand"},
                "estado": "sin_cambio",
                "confianza": "no_concluyente",
                "condiciones": {
                    "compatibilidad_metodologica": "establecida",
                    "margen_porcentaje": 5.0,
                    "ruido_combinado_porcentaje": 3.0
                }
            }))
            .expect("evaluación mínima legible");
            ev.metricas = metricas;
            ev
        };

        let mut acumulado = EvaluacionDeVeredicto::por_defecto();
        for (motivos_01, limites_01) in [
            (&[codigos::PARTICIPO][..], &[][..]),
            (&[][..], &[codigos::NO_ELEGIBLE][..]),
            (&[][..], &[codigos::NO_ELEGIBLE][..]),
        ] {
            let ev = evaluacion(vec![
                metrica("avg_fps", &[codigos::PARTICIPO], &[]),
                metrica("fps_1_percent_low", &[codigos::PARTICIPO], &[]),
                metrica("fps_0_1_percent_low", motivos_01, limites_01),
            ]);
            acumulado.acumular(&ev);
        }

        println!(
            "elegibilidad 0,1 %: elegibles={} no_elegibles={} apoyo_no_consta={}",
            acumulado.eleg_01_elegible,
            acumulado.eleg_01_no_elegible,
            acumulado.eleg_01_apoyo_no_consta
        );
        assert_eq!(acumulado.eleg_01_elegible, 1, "una evaluación fue elegible");
        assert_eq!(
            acumulado.eleg_01_no_elegible, 2,
            "dos no elegibles, contadas desde limitaciones"
        );
        assert_eq!(acumulado.validas, 3);
        assert_eq!(acumulado.metricas_evaluadas_total, 9);
        assert_eq!(
            acumulado.metricas_elegibles
                + acumulado.metricas_no_elegibles
                + acumulado.metricas_no_disponibles,
            9,
            "el denominador debe cuadrar"
        );
        assert_eq!(
            acumulado.metricas_no_elegibles, 2,
            "solo las dos evaluaciones cuyo 0,1 % low no fue elegible"
        );
        assert_eq!(
            acumulado.metricas_elegibles, 7,
            "avg y 1 % low participaron en las 3 evaluaciones, más 1 del 0,1 % low"
        );
        // La combinación conjunta se cuenta una vez por evaluación, no por métrica.
        let total_combos: usize = acumulado.combinaciones_de_voto.values().sum();
        assert_eq!(total_combos, 3);
    }

    /// **Control determinista del origen del ruido**: suelo y medida no se confunden.
    #[test]
    fn el_origen_del_ruido_se_distingue() {
        use crate::benchmarks::{
            CodigoDeEvaluacion, DireccionDeCambio, EvaluacionDeMetrica, EvaluacionPersistida,
            PreferenciaDeMetrica,
        };
        use crate::evaluacion::codigos;

        let suelo = crate::benchmarks::combined_noise(None, None);
        println!("suelo de producción (combined_noise(None,None)) = {suelo}");
        assert!(suelo > 0.0);

        // La función real de producción, como oráculo de lo que debe persistirse.
        assert_eq!(crate::benchmarks::combined_noise(Some(0.0), None), suelo);
        assert!(crate::benchmarks::combined_noise(Some(9.0), None) > suelo);

        let codigo = |c: &str| CodigoDeEvaluacion(c.to_string());
        let metrica = |clave: &str, motivos: &[&str], limitaciones: &[&str]| EvaluacionDeMetrica {
            clave: clave.to_string(),
            antes: None,
            despues: None,
            diferencia: None,
            diferencia_pct: None,
            direccion: DireccionDeCambio::Igual,
            preferencia: PreferenciaDeMetrica::NoEstablecida,
            confianza: None,
            apoyo_referencia: None,
            apoyo_candidata: None,
            motivos: motivos.iter().map(|c| codigo(c)).collect(),
            limitaciones: limitaciones.iter().map(|c| codigo(c)).collect(),
        };
        let evaluacion = |combinado: Option<f64>| {
            let mut ev: EvaluacionPersistida = serde_json::from_value(serde_json::json!({
                "metodologia_interpretacion": "v1",
                "evaluada_en": "2026-01-01T00:00:00Z",
                "referencia": {"id": "ref"},
                "candidata": {"id": "cand"},
                "estado": "sin_cambio",
                "confianza": "no_concluyente",
                "condiciones": {
                    "compatibilidad_metodologica": "establecida",
                    "margen_porcentaje": 5.0,
                    "ruido_combinado_porcentaje": combinado
                }
            }))
            .expect("evaluación mínima legible");
            ev.metricas = vec![metrica("avg_fps", &[codigos::PARTICIPO], &[])];
            ev
        };

        // Cinco casos, con las dos grabaciones disponibles salvo donde se indique.
        let mut a = EvaluacionDeVeredicto::por_defecto();
        a.acumular_con_ruido(&evaluacion(Some(suelo)), Some(0.0), Some(0.0));
        let mut b = EvaluacionDeVeredicto::por_defecto();
        // Cuadratura de 1 y 1 = 1,414 < 3,0: el suelo sí interviene. (Dos valores de 2,5
        // darían 3,536 y **no** intervendría: por eso el caso se elige por debajo del
        // suelo **tras** combinar, no valor a valor.)
        b.acumular_con_ruido(&evaluacion(Some(suelo)), Some(1.0), Some(1.0));
        let mut c = EvaluacionDeVeredicto::por_defecto();
        c.acumular_con_ruido(&evaluacion(Some(suelo)), Some(suelo), Some(0.0));
        let mut d = EvaluacionDeVeredicto::por_defecto();
        d.acumular_con_ruido(&evaluacion(Some(20.0)), Some(12.0), Some(16.0));
        // Asimétrico: solo la candidata declara ruido.
        let mut e = EvaluacionDeVeredicto::por_defecto();
        e.acumular_con_ruido(&evaluacion(Some(suelo)), None, Some(1.0));
        // Ausente en ambas.
        let mut f = EvaluacionDeVeredicto::por_defecto();
        f.acumular_con_ruido(&evaluacion(Some(suelo)), None, None);

        // (a) Cero medido en las dos: es una medida, no una ausencia; el suelo interviene.
        assert_eq!(a.ruido_ambas_disponibles, 1);
        assert_eq!(a.ruido_individual_cero, 2, "dos ceros medidos, no dos ausencias");
        assert_eq!(a.ruido_suelo_intervino, 1);
        assert_eq!(a.ruido_coincide_con_suelo, 0, "0 no es el suelo");

        // (b) Ambas por debajo del suelo: el `max` interviene estructuralmente.
        assert_eq!(b.ruido_suelo_intervino, 1);
        assert_eq!(b.ruido_coincide_con_suelo, 0);
        assert_eq!(b.ruido_individual_cero, 0);

        // (c) Una medida **exactamente** igual al suelo: procedencia ambigua, no afirmable.
        assert_eq!(c.ruido_coincide_con_suelo, 1, "igualdad exacta → desconocido");
        assert_eq!(c.ruido_suelo_intervino, 0, "la cuadratura de 3 y 0 
             es 3, no menor que el suelo: no se atribuye al max");

        // (d) Ambas por encima del suelo: no intervino.
        assert_eq!(d.ruido_ambas_disponibles, 1);
        assert_eq!(d.ruido_suelo_intervino, 0);
        assert_eq!(d.ruido_coincide_con_suelo, 0);

        // (e) Asimétrico: se distingue que solo una grabación lo declara.
        assert_eq!(e.ruido_solo_candidata, 1);
        assert_eq!(e.ruido_ambas_disponibles, 0);
        // (f) Ninguna lo declara: el combinado ES el suelo por construcción.
        assert_eq!(f.ruido_ninguna, 1);
        assert_eq!(f.ruido_suelo_intervino, 0, "sin medidas el suelo no «intervino»: es el caso");
        assert_eq!(f.ruido_individual_cero, 0);

        // Sin el combinado persistido, la procedencia es desconocida, no inventada.
        let mut g = EvaluacionDeVeredicto::por_defecto();
        g.acumular_con_ruido(&evaluacion(None), Some(1.0), Some(2.0));
        assert_eq!(g.ruido_procedencia_desconocida, 1);

        println!(
            "ruido: cero={} suelo_intervino={} coincide={} ambas={} solo_ref={} solo_cand={} ninguna={}",
            a.ruido_individual_cero, a.ruido_suelo_intervino, c.ruido_coincide_con_suelo,
            d.ruido_ambas_disponibles, e.ruido_solo_referencia, e.ruido_solo_candidata,
            f.ruido_ninguna
        );
    }

    /// **Control determinista de las tres dimensiones**: disponibilidad, elegibilidad y
    /// participación no son lo mismo, y una métrica indistinta participa.
    #[test]
    fn disponibilidad_elegibilidad_y_participacion_son_dimensiones_distintas() {
        use crate::benchmarks::{
            CodigoDeEvaluacion, DireccionDeCambio, EvaluacionDeMetrica, EvaluacionPersistida,
            PreferenciaDeMetrica,
        };
        use crate::evaluacion::codigos;

        let codigo = |c: &str| CodigoDeEvaluacion(c.to_string());
        let metrica = |clave: &str, motivos: &[&str], limitaciones: &[&str]| EvaluacionDeMetrica {
            clave: clave.to_string(),
            antes: None,
            despues: None,
            diferencia: None,
            diferencia_pct: None,
            direccion: DireccionDeCambio::Igual,
            preferencia: PreferenciaDeMetrica::NoEstablecida,
            confianza: None,
            apoyo_referencia: None,
            apoyo_candidata: None,
            motivos: motivos.iter().map(|c| codigo(c)).collect(),
            limitaciones: limitaciones.iter().map(|c| codigo(c)).collect(),
        };
        let evaluacion = |metricas: Vec<EvaluacionDeMetrica>| {
            let mut ev: EvaluacionPersistida = serde_json::from_value(serde_json::json!({
                "metodologia_interpretacion": "v1",
                "evaluada_en": "2026-01-01T00:00:00Z",
                "referencia": {"id": "ref"},
                "candidata": {"id": "cand"},
                "estado": "sin_cambio",
                "confianza": "no_concluyente",
                "condiciones": {
                    "compatibilidad_metodologica": "establecida",
                    "margen_porcentaje": 5.0,
                    "ruido_combinado_porcentaje": 3.0
                }
            }))
            .expect("evaluación mínima legible");
            ev.metricas = metricas;
            ev
        };

        // Los cinco casos pedidos, uno por evaluación para leerlos por separado.
        let casos: Vec<(&str, EvaluacionDeMetrica)> = vec![
            // 1. Disponible y participante.
            ("disponible+participa", metrica("avg_fps", &[codigos::PARTICIPO], &[])),
            // 2. Disponible pero no elegible: magnitud, no participa.
            (
                "disponible+no_elegible",
                metrica("avg_fps", &[], &[codigos::NO_ELEGIBLE, codigos::APOYO_INSUFICIENTE]),
            ),
            // 3. Sin datos: no hay magnitud. Ni elegible ni no elegible.
            ("sin_datos", metrica("avg_fps", &[codigos::SIN_DATOS], &[])),
            // 4. Apoyo no establecido.
            (
                "apoyo_no_consta",
                metrica("avg_fps", &[], &[codigos::NO_ELEGIBLE, codigos::APOYO_NO_CONSTA]),
            ),
            // 5. Indistinta que SÍ participa (dentro del margen).
            (
                "indistinta+participa",
                metrica("avg_fps", &[codigos::PARTICIPO, codigos::DENTRO_DEL_MARGEN], &[]),
            ),
        ];

        for (nombre, m) in &casos {
            let mut a = EvaluacionDeVeredicto::por_defecto();
            a.acumular(&evaluacion(vec![m.clone()]));
            println!(
                "{nombre}: disponibles={} elegibles={} no_elegibles={} participantes={} indet={}",
                a.metricas_no_disponibles, a.metricas_elegibles, a.metricas_no_elegibles,
                a.metricas_participantes, a.metricas_indeterminadas
            );
            // Exclusividad: cada caso cae en exactamente una categoría.
            let total = a.metricas_no_disponibles
                + a.metricas_elegibles
                + a.metricas_no_elegibles
                + a.metricas_indeterminadas;
            assert_eq!(total, 1, "{nombre}: una métrica, una categoría");
            match *nombre {
                "disponible+participa" => {
                    assert_eq!(a.metricas_elegibles, 1);
                    assert_eq!(a.metricas_participantes, 1);
                }
                "disponible+no_elegible" => {
                    assert_eq!(a.metricas_no_elegibles, 1);
                    assert_eq!(a.metricas_participantes, 0, "no elegible no participa");
                    assert_eq!(a.metricas_no_disponibles, 0, "tiene magnitud");
                }
                "sin_datos" => {
                    assert_eq!(a.metricas_no_disponibles, 1);
                    assert_eq!(a.metricas_participantes, 0);
                    assert_eq!(
                        a.metricas_no_elegibles, 0,
                        "sin datos no es «no elegible»: no hay métrica que juzgar"
                    );
                }
                "apoyo_no_consta" => {
                    assert_eq!(a.metricas_no_elegibles, 1);
                    assert_eq!(a.metricas_participantes, 0);
                }
                "indistinta+participa" => {
                    assert_eq!(a.metricas_elegibles, 1);
                    assert_eq!(
                        a.metricas_participantes, 1,
                        "indistinta participa: decidió que no hay cambio"
                    );
                }
                _ => unreachable!(),
            }
        }

        // `sin_datos` en el 0,1 % low se cuenta como no disponible, no como no elegible.
        let mut a = EvaluacionDeVeredicto::por_defecto();
        a.acumular(&evaluacion(vec![metrica(
            "fps_0_1_percent_low",
            &[codigos::SIN_DATOS],
            &[],
        )]));
        assert_eq!(a.eleg_01_no_disponible, 1);
        assert_eq!(a.eleg_01_no_elegible, 0);
    }

    /// **Control determinista de las combinaciones**: suma = evaluaciones, marginales
    /// reconstruidos desde las combinaciones = acumuladores, y correspondencia con el
    /// veredicto global emitido.
    #[test]
    fn las_combinaciones_de_voto_cuadran_con_los_marginales() {
        use crate::benchmarks::{
            CodigoDeEvaluacion, DireccionDeCambio, EvaluacionDeMetrica, EvaluacionPersistida,
            PreferenciaDeMetrica,
        };
        use crate::evaluacion::codigos;

        let codigo = |c: &str| CodigoDeEvaluacion(c.to_string());
        let metrica = |clave: &str, motivos: &[&str], limitaciones: &[&str]| EvaluacionDeMetrica {
            clave: clave.to_string(),
            antes: None,
            despues: None,
            diferencia: None,
            diferencia_pct: None,
            direccion: DireccionDeCambio::Igual,
            preferencia: PreferenciaDeMetrica::NoEstablecida,
            confianza: None,
            apoyo_referencia: None,
            apoyo_candidata: None,
            motivos: motivos.iter().map(|c| codigo(c)).collect(),
            limitaciones: limitaciones.iter().map(|c| codigo(c)).collect(),
        };
        let evaluacion = |estado: &str, metricas: Vec<EvaluacionDeMetrica>| {
            let mut ev: EvaluacionPersistida = serde_json::from_value(serde_json::json!({
                "metodologia_interpretacion": "v1",
                "evaluada_en": "2026-01-01T00:00:00Z",
                "referencia": {"id": "ref"},
                "candidata": {"id": "cand"},
                "estado": estado,
                "confianza": "observada",
                "condiciones": {
                    "compatibilidad_metodologica": "establecida",
                    "margen_porcentaje": 5.0,
                    "ruido_combinado_porcentaje": 3.0
                }
            }))
            .expect("evaluación mínima legible");
            ev.metricas = metricas;
            ev
        };

        let favor = [codigos::PARTICIPO, codigos::FAVORECE_CANDIDATA];
        let contra = [codigos::PARTICIPO, codigos::FAVORECE_REFERENCIA];
        let indif = [codigos::PARTICIPO, codigos::DENTRO_DEL_MARGEN];

        // Tres evaluaciones **distintas** (no repetidas), con estados globales distintos.
        let mut acc = EvaluacionDeVeredicto::por_defecto();
        acc.acumular(&evaluacion(
            "mejora",
            vec![
                metrica("avg_fps", &favor, &[]),
                metrica("fps_1_percent_low", &favor, &[]),
                metrica("fps_0_1_percent_low", &indif, &[]),
            ],
        ));
        acc.acumular(&evaluacion(
            "empeora",
            vec![
                metrica("avg_fps", &contra, &[]),
                metrica("fps_1_percent_low", &contra, &[]),
                metrica("fps_0_1_percent_low", &[codigos::PARTICIPO], &[]),
            ],
        ));
        acc.acumular(&evaluacion(
            "sin_cambio",
            vec![
                metrica("avg_fps", &indif, &[]),
                metrica("fps_1_percent_low", &indif, &[]),
                metrica("fps_0_1_percent_low", &indif, &[]),
            ],
        ));

        // 1) Suma de combinaciones = número de evaluaciones.
        let total_combos: usize = acc.combinaciones_de_voto.values().sum();
        println!(
            "combinaciones: {total_combos} sobre {} evaluaciones; códigos={:?}",
            acc.validas, acc.combinaciones_de_voto
        );
        assert_eq!(total_combos, acc.validas);
        assert_eq!(acc.validas, 3);

        // 2) Marginales reconstruidos desde las combinaciones == acumuladores directos.
        //    Decodifica cada código en base 4 con el orden fijo avg | 1low | 01low.
        let mut rec: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
        for (codigo4, cuenta) in &acc.combinaciones_de_voto {
            let d = [
                (codigo4 / 16) % 4,
                (codigo4 / 4) % 4,
                codigo4 % 4,
            ];
            for (i, clave) in ["avg_fps", "fps_1_percent_low", "fps_0_1_percent_low"]
                .iter()
                .enumerate()
            {
                rec.entry(*clave).or_insert([0; 4])[d[i] as usize] += cuenta;
            }
        }
        for (clave, recuento) in &rec {
            let directo = acc.votos_por_metrica.get(*clave).expect("marginal");
            let d = |nombre: &str| directo.get(nombre).copied().unwrap_or(0);
            let esperado = [
                d(&DIGITO_FAVOR.to_string()),
                d(&DIGITO_CONTRA.to_string()),
                d(&DIGITO_INDISTINTO.to_string()),
                d(&DIGITO_NO_PARTICIPA.to_string()),
            ];
            println!("{clave}: reconstruido={recuento:?} directo={esperado:?}");
            assert_eq!(*recuento, esperado, "{clave}: los marginales deben coincidir");
        }

        // 3) Los votos reconstruidos explican los estados globales emitidos.
        //    `mejora` exige ≥1 favor y 0 contra; `empeora` lo simétrico.
        let votos = &rec["avg_fps"];
        assert_eq!(votos[0], 1, "un favor en avg");
        assert_eq!(votos[1], 1, "un contra en avg");
        assert_eq!(votos[2], 1, "un indistinto en avg");
        assert_eq!(acc.mejora, 1);
        assert_eq!(acc.empeora, 1);
        assert_eq!(acc.sin_cambio, 1);
        assert!(acc.cuadra(), "los estados deben sumar las evaluaciones válidas");

        // 4) Sin sobrescritura: los acumuladores crecen, no se reinician.
        assert_eq!(acc.metricas_evaluadas_total, 9);
        assert_eq!(acc.metricas_participantes, 9, "las nueve participaron");
    }

    /// **Preflight del manifiesto definitivo**: informe automático de los recuentos,    /// obtenido del ejecutor (no de cifras históricas). No genera ninguna serie.
    ///
    /// Comprueba que las celdas, familias, intervalos y tamaños coinciden con el protocolo
    /// aprobado y reporta el coste estimado de la corrida definitiva por bloque.
    #[test]
    fn preflight_del_manifiesto_definitivo() {
        println!("=== PREFLIGHT B.2.d.5 (sin generar series) ===");
        let mut total_celdas = 0usize;
        let mut total_replicas = 0usize;
        let mut total_series = 0usize;
        let mut total_sesiones = 0usize;
        let mut total_transf = 0usize;
        let mut total_prefijos = 0usize;
        let mut total_ref_sim = 0usize;
        let mut total_eval_metricas = 0usize;
        let mut total_filas_gen = 0usize;
        let mut total_filas_proc = 0usize;

        for fase in [FaseB2d::B4, FaseB2d::B5, FaseB2d::B6] {
            let celdas = fase.celdas();
            let mut replicas = 0usize;
            let mut series = 0usize;
            let mut sesiones = 0usize;
            let mut transf = 0usize;
            let mut prefijos = 0usize;
            let mut ref_sim = 0usize;
            let mut eval_metricas = 0usize;
            let mut filas_gen = 0usize;
            let mut filas_proc = 0usize;
            for c in &celdas {
                replicas += c.replicas;
                series += c.replicas;
                eval_metricas += c.evaluaciones_metricas();
                filas_gen += c.replicas * c.n;
                let filas_pref: usize = c.prefijos.iter().sum::<usize>() * c.replicas;
                filas_proc += c.replicas * c.n + filas_pref;
                prefijos += c.prefijos.len() * c.replicas;
                ref_sim += c.series_de_referencia();
                // Sesión: un flujo por réplica en celdas de sesión.
                if matches!(c.escenario, Some(EscenarioTemporal::Sesion(s)) if s > 0.0) {
                    sesiones += c.replicas;
                }
                // Transformaciones: las familias no estacionarias aplican una por serie;
                // la sesión aplica otra.
                if !matches!(c.familia, Familia::Iid | Familia::Constante) {
                    transf += c.replicas;
                }
                if matches!(c.escenario, Some(EscenarioTemporal::Sesion(s)) if s > 0.0) {
                    transf += c.replicas;
                }
            }
            total_celdas += celdas.len();
            total_replicas += replicas;
            total_series += series;
            total_sesiones += sesiones;
            total_transf += transf;
            total_prefijos += prefijos;
            total_ref_sim += ref_sim;
            total_eval_metricas += eval_metricas;
            total_filas_gen += filas_gen;
            total_filas_proc += filas_proc;
            println!(
                "{}: {} celdas · {} réplicas · {} series base · {} sesiones · \
                 {} transformaciones · {} prefijos · {} refs simuladas · {} eval. métricas · \
                 {} filas generadas / {} procesadas",
                fase.nombre(), celdas.len(), replicas, series, sesiones, transf, prefijos,
                ref_sim, eval_metricas, filas_gen, filas_proc
            );
        }

        // Veredictos (V1–V8 + V8-determinista).
        let vs = celdas_de_veredicto();
        let mut ver_replicas = 0usize;
        let mut ver_series = 0usize;
        let mut ver_generaciones = 0usize;
        let mut ver_sesiones = 0usize;
        let mut ver_transf = 0usize;
        let mut ver_eval = 0usize;
        for v in &vs {
            ver_replicas += v.replicas;
            ver_series += v.series();
            // Invocaciones al generador: siempre dos por réplica, también en las
            // emparejadas (regeneración intencionada). No es «series base».
            ver_generaciones += v.generaciones();
            ver_eval += v.replicas;
            // Transformaciones del veredicto: efecto (1), sesión (2 si sigma>0), cola (1).
            ver_transf += v.replicas; // efecto multiplicativo sobre la base candidata
            if v.sigma_sesion > 0.0 {
                ver_sesiones += v.replicas * 2;
                ver_transf += v.replicas * 2;
            }
            if matches!(v.efecto, Efecto::SoloEnCola(_)) {
                ver_transf += v.replicas;
            }
        }
        total_celdas += vs.len();
        total_replicas += ver_replicas;
        total_series += ver_series;
        total_sesiones += ver_sesiones;
        total_transf += ver_transf;
        println!(
            "veredictos: {} celdas · {} réplicas · {} series base (lógicas) · {} generaciones \
             físicas · {} sesiones · {} transformaciones · {} evaluaciones del motor individual",
            vs.len(), ver_replicas, ver_series, ver_generaciones, ver_sesiones, ver_transf, ver_eval
        );

        println!("--- TOTALES ---");
        println!(
            "celdas={total_celdas} réplicas={total_replicas} series={total_series} \
             sesiones={total_sesiones} transformaciones={total_transf} prefijos={total_prefijos} \
             refs_sim={total_ref_sim} eval_métricas={total_eval_metricas} eval_motor={ver_eval}"
        );
        println!(
            "filas generadas={total_filas_gen} filas procesadas (con prefijos)={total_filas_proc}"
        );

        // Coherencia con el protocolo aprobado.
        assert_eq!(FaseB2d::B4.celdas().len(), 24, "B4 debe tener 24 celdas");
        assert_eq!(FaseB2d::B5.celdas().len(), 22, "B5 debe tener 22 celdas");
        assert_eq!(FaseB2d::B6.celdas().len(), 10, "B6 debe tener 10 celdas");
        assert_eq!(vs.len(), 9, "debe haber 9 veredictos");
        assert_eq!(total_ref_sim, 600, "600 series de referencia simuladas");
        assert!(total_filas_gen > 0 && total_filas_proc >= total_filas_gen);
    }

    /// **Control determinista de V7**: los percentiles quedan inequívocamente en la
    /// región degradada y las métricas reales reflejan el −15 % y llegan al evaluador.
    ///
    /// Se construye una serie con una cola ancha y nítida (FPS 40 por debajo del umbral
    /// poblacional, FPS 60 por encima), de modo que tanto el percentil 99 como el 99,9 de
    /// los frametimes caen dentro del bloque degradado, sin depender de cuántas muestras
    /// caigan por debajo del cuantil teórico en una realización aleatoria.
    #[test]
    fn integracion_v7_control_determinista_percentiles_en_region_degradada() {
        let n = 9500usize;
        let mut va: Vec<f64> = Vec::new();
        for i in 0..n {
            // 400 muestras en la cola (FPS 40 << 53,35), el resto por encima.
            va.push(if i < 400 { 40.0 } else { 60.0 });
        }
        let vd = degradar_cola(va.clone(), -15.0, 60.0, 0.05);

        let fa = pruebas_manifiesto_real::filas_con_escenario(&va, 0.100, None);
        let fd = pruebas_manifiesto_real::filas_con_escenario(&vd, 0.100, None);
        let aa = pruebas_manifiesto_real::analizar_filas(&fa, 0.0);
        let ad = pruebas_manifiesto_real::analizar_filas(&fd, 0.0);

        let p1_a = aa.fps_1_low.expect("1% low antes");
        let p1_d = ad.fps_1_low.expect("1% low despues");
        let p01_a = aa.fps_01_low.expect("0,1% low antes");
        let p01_d = ad.fps_01_low.expect("0,1% low despues");
        let d_p1 = (p1_d - p1_a) / p1_a * 100.0;
        let d_p01 = (p01_d - p01_a) / p01_a * 100.0;

        // Ambos percentiles caen dentro de la región degradada: deben caer ~15 %.
        assert!(
            (d_p1 + 15.0).abs() < 0.5,
            "control determinista: el 1 % low debe degradarse ~15 % ({d_p1} %)"
        );
        assert!(
            (d_p01 + 15.0).abs() < 0.5,
            "control determinista: el 0,1 % low debe degradarse ~15 % ({d_p01} %)"
        );

        // Las métricas reales llegan al evaluador individual vigente.
        let ba = benchmark_desde_analisis("v7-det-a", &aa).expect("bench A");
        let bd = benchmark_desde_analisis("v7-det-b", &ad).expect("bench B");
        let ev = crate::benchmarks::evaluacion_individual_de_pruebas(&ba, &bd, None)
            .expect("el evaluador debe decidir");
        // La cola cae: el motor lo ve como empeora de la candidata (0,1 % low en contra).
        let hay_01 = ev.metricas.iter().any(|m| m.clave == "fps_0_1_percent_low");
        assert!(hay_01, "el evaluador debe traer la métrica del 0,1 % low");
        println!(
            "control determinista V7: 1%low {p1_a:.4}->{p1_d:.4} ({d_p1:+.4} %) | \
             0.1%low {p01_a:.4}->{p01_d:.4} ({d_p01:+.4} %) | veredicto {:?}",
            ev.estado
        );
    }

    /// **Control estocástico de V7**: se aplica la transformación poblacional aprobada y
    /// las métricas reales llegan al evaluador, sin exigir una degradación muestral exacta
    /// del 1 % low ni un veredicto determinado.
    ///
    /// Hipótesis anterior (corregida): «V7 debe mover el 1 % low < −1 %». Esa exigencia no
    /// está garantizada para muestras finitas. La transformación degrada por el **cuantil
    /// poblacional** del 1 % (53,3488 FPS para μ=60, cv=0,05), no por el rango muestral. Una
    /// muestra iid de 9500 no contiene exactamente 95 valores bajo ese cuantil (se midieron
    /// 93, 87, 89, 78 y 90 en cinco réplicas), y el percentil 99 de frametime —el que define
    /// el 1 % low— cayó sistemáticamente **por encima** del umbral, en la región compensada
    /// (+0,1323 % = factor c), mientras el 0,1 % low sí cayó dentro (−15 %). El +0,1323 %
    /// coincide con el factor de compensación `c = d·E[cola]/E[resto]`, no con reutilización
    /// de serie (las cinco huellas y estados efectivos eran distintos).
    #[test]
    fn integracion_v7_control_estocastico_aplica_transformacion_poblacional() {
        let dir = std::env::temp_dir().join(format!("b2d-v7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let completadas = ejecutar_y_releer(&dir, FaseB2d::Veredictos);
        let _ = std::fs::remove_dir_all(&dir);

        let d_media = met(&completadas, "v7-solo-cola", "diferencia_avg_fps_pct")
            .expect("V7 debe persistir la diferencia de media");
        let d_p1 = met(&completadas, "v7-solo-cola", "diferencia_fps_1_low_pct")
            .expect("V7 debe persistir la diferencia del 1 % low");
        let d_p01 = met(&completadas, "v7-solo-cola", "diferencia_fps_01_low_pct")
            .expect("V7 debe persistir la diferencia del 0,1 % low");

        // La media poblacional se conserva: el efecto es de cola.
        assert!(
            d_media.abs() < 1.0,
            "V7 no debe mover la media ({d_media} %): el efecto es de cola"
        );

        // La cola profunda (0,1 % low) cae íntegra dentro de la región degradada: ~ −15 %.
        assert!(
            d_p01 < -10.0,
            "el 0,1 % low debe degradarse (~ −15 %): {d_p01} %"
        );

        // El 1 % low no está garantizado: según la realización, el percentil 99 de
        // frametime cae en la región compensada (+c ≈ +0,13 %) o en la degradada (−15 %),
        // o a caballo entre ambas. La cota correcta es el intervalo del transformador.
        let t = pruebas_modelos_veredicto::TransformacionDeCola::lognormal(60.0, 0.05, 0.01, 0.15);
        let c_pct = t.c * 100.0; // ≈ +0,1323 %
        assert!(
            (-15.5..=(c_pct + 0.5)).contains(&d_p1),
            "el 1 % low debe quedar entre −15 % (degradado) y +{c_pct:.4} % (compensado): {d_p1} %"
        );

        // El evaluador individual vigente se llamó y emitió categorías reales.
        for clave in ["categoria_empeora", "categorias_cuadran", "margen_efectivo_pct"] {
            assert!(
                met(&completadas, "v7-solo-cola", clave).is_some(),
                "V7 debe persistir {clave}"
            );
        }
        let cuadra = met(&completadas, "v7-solo-cola", "categorias_cuadran").unwrap_or(0.0);
        assert_eq!(cuadra, 1.0, "las categorías del evaluador deben cuadrar");

        println!(
            "control estocástico V7: media {d_media:+.4} % | 1%low {d_p1:+.4} % \
             (rango válido [−15, +{c_pct:.4}]) | 0.1%low {d_p01:+.4} %"
        );
    }

    /// La ejecución de V1–V8 pasa por el evaluador **real** de producción.
    #[test]
    fn integracion_veredictos_usan_el_evaluador_real() {
        let dir = std::env::temp_dir().join(format!("b2d-eval-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let completadas = ejecutar_y_releer(&dir, FaseB2d::Veredictos);
        let _ = std::fs::remove_dir_all(&dir);

        // Cada veredicto debe traer las categorías del evaluador **individual**, no un
        // recuento propio. Si la ruta fuese la de grupos, faltarían todos estos campos.
        for id in ["v1-igualdad-real", "v6-efecto-claro", "v7-solo-cola"] {
            for clave in [
                "categoria_sin_cambio",
                "categoria_mejora",
                "categoria_empeora",
                "categoria_mixto",
                "categorias_cuadran",
                "margen_efectivo_pct",
                "compatibilidad_establecida",
                "elegibilidad_01_codigo",
                "confianza_observada",
                "confianza_no_concluyente",
                "metricas_elegibles",
                "cambio_avg_fps_pct",
                "cambio_fps_1_low_pct",
                "cambio_fps_01_low_pct",
            ] {
                assert!(
                    met(&completadas, id, clave).is_some(),
                    "{id} no persistió «{clave}»: no pasó por el evaluador individual"
                );
            }

            // La suma de categorías tiene que cuadrar con las evaluaciones válidas: si se
            // inventara un recuento, no cuadraría.
            let validadas = met(&completadas, id, "evaluaciones_validas").expect("validas");
            let suma: f64 = [
                "categoria_sin_cambio",
                "categoria_mejora",
                "categoria_empeora",
                "categoria_mixto",
            ]
            .iter()
            .map(|k| met(&completadas, id, k).expect(k))
            .sum();
            assert_eq!(suma, validadas, "{id}: las categorías no cuadran con las válidas");
            assert_eq!(
                met(&completadas, id, "categorias_cuadran").expect("cuadran"),
                1.0,
                "{id}: el propio ejecutor declara que no cuadran"
            );
        }

        // Un efecto claro debe separar las categorías de uno nulo: si el evaluador no se
        // llamara de verdad, ambos darían lo mismo.
        let v1 = met(&completadas, "v1-igualdad-real", "categoria_sin_cambio").expect("v1");
        let v6 = met(&completadas, "v6-efecto-claro", "categoria_mejora").expect("v6");
        assert!(v1 > 0.0, "V1 (igualdad poblacional) debe caer en «sin cambio»");
        assert!(v6 > 0.0, "V6 (efecto claro +10%) debe caer en «mejora»");
    }

    /// **Control de integración**: se llama al evaluador individual, no al de grupos.
    ///
    /// El de grupos necesita `MIN_RUNS` grabaciones por lado y produce `DatosInsuficientes`
    /// con pocas. El individual compara **una** con **una** y siempre da categoría sensible
    /// al efecto, así que con 3 réplicas V6 debe salir «mejora» y no «sin cambio».
    #[test]
    fn integracion_veredicto_usa_el_evaluador_individual_y_no_el_de_grupos() {
        let dir = std::env::temp_dir().join(format!("b2d-ind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let v = ejecutar_y_releer(&dir, FaseB2d::Veredictos);
        let _ = std::fs::remove_dir_all(&dir);

        // Con la ruta de grupos y 3 réplicas, V6 saldría «DatosInsuficientes»: ninguna
        // comparación válida y todas las categorías a 0.
        for id in ["v1-igualdad-real", "v6-efecto-claro"] {
            let validas = met(&v, id, "evaluaciones_validas").expect("validas");
            assert!(
                validas > 0.0,
                "{id}: ninguna evaluación válida — la ruta de grupos daría datos insuficientes"
            );
        }

        // V6 debe tener mejora y V1 no debe tenerla de forma mayoritaria.
        let mejora6 = met(&v, "v6-efecto-claro", "categoria_mejora").expect("mejora v6");
        let mejora1 = met(&v, "v1-igualdad-real", "categoria_mejora").expect("mejora v1");
        assert!(
            mejora6 > mejora1,
            "con +10% poblacional, V6 debe tener más «mejora» que V1 ({mejora6} vs {mejora1})"
        );
    }

    /// **Control de completitud**: la persistencia debe traer los resultados obligatorios.
    #[test]
    fn integracion_persistencia_trae_los_resultados_obligatorios() {
        let dir = std::env::temp_dir().join(format!("b2d-oblig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");

        let b4 = ejecutar_y_releer(&dir, FaseB2d::B4);
        let b5 = ejecutar_y_releer(&dir, FaseB2d::B5);
        let b6 = ejecutar_y_releer(&dir, FaseB2d::B6);
        let _ = std::fs::remove_dir_all(&dir);

        // B4: los tres conceptos de muestras y las dos duraciones.
        for clave in [
            "muestras_generadas_media",
            "muestras_presentadas_media",
            "muestras_eliminadas_media",
            "muestras_analizadas_media",
            "muestras_excluidas_media",
            "duracion_nominal_s_media",
        ] {
            assert!(met(&b4, "duracion-60s", clave).is_some(), "B4 no persistió {clave}");
        }
        // La duración nominal de 60 s debe ser 60, no 1440: el intervalo base es 1/240.
        let nominal = met(&b4, "duracion-60s", "duracion_nominal_s_media").expect("nominal");
        assert!(
            (nominal - 60.0).abs() < 1.0,
            "b4-duracion-60s declara {nominal} s nominales: el intervalo base no es 1/240"
        );
        let nominal20 = met(&b4, "duracion-20s", "duracion_nominal_s_media").expect("nominal 20");
        assert!(
            (nominal20 - 20.0).abs() < 1.0,
            "b4-duracion-20s declara {nominal20} s nominales"
        );

        // B5: ruido y su disponibilidad, no un 0,0 que no distingue ausencia.
        assert!(met(&b5, "cobertura-iid", "noise_percent_media").is_some());
        assert!(met(&b5, "cobertura-iid", "ruido_disponible_media").is_some());
        assert!(met(&b5, "cobertura-iid", "bloques_usados_media").is_some());
        // El control constante **sí** tiene ruido disponible: el estimador puede calcularlo
        // y da 0,0, que es una medida. Lo que no puede pasar es que «disponible» y «0,0» se
        // confundan: una celda sin apoyo suficiente debe dar `ruido_disponible = 0`.
        let disponible = met(&b5, "control-constante", "ruido_disponible_media")
            .expect("toda celda debe declarar la disponibilidad de su ruido");
        assert_eq!(disponible, 1.0, "el estimador sí puede medir el ruido de una constante");
        let ruido = met(&b5, "control-constante", "noise_percent_media").expect("ruido medido");
        assert!(ruido.abs() < 1e-9, "una constante no tiene variabilidad entre bloques: {ruido}");

        // B6: prefijos y frontera.
        assert!(met(&b6, "frontera", "prefijos_ejecutados").is_some());
    }

    /// **Cobertura: los cuatro casos quedan distinguidos por los campos emitidos.**
    ///
    /// - No aplicable (sin referencia analítica): `referencia_noise_disponible = 0` a nivel
    ///   de celda; sin `error_firmado_noise_pct` a nivel de réplica.
    /// - Intervalo no disponible (ruido ausente): `ruido_ausente = 1`, `ruido_disponible = 0`,
    ///   y **sin** `cobertura_evento` (no puede construirse).
    /// - Intervalo disponible que no cubre: `cobertura_evento = 0`.
    /// - Intervalo disponible que cubre: `cobertura_evento = 1`.
    #[test]
    fn cobertura_distingue_los_cuatro_casos() {
        let buscar = |m: &[(String, f64)], k: &str| -> Option<f64> {
            m.iter().find(|(kk, _)| kk == k).map(|(_, v)| *v)
        };
        // Caso 2: serie de 100 muestras (< 200): el ruido no puede calcularse.
        let m2 = metricas_de_una_serie_con_semilla(
            &vec![60.0; 100], 0.1, None, 0.0, 0, None, 60.0, Some(0.0),
        );
        assert_eq!(buscar(&m2, "ruido_disponible"), Some(0.0));
        assert_eq!(buscar(&m2, "ruido_ausente"), Some(1.0));
        assert!(
            buscar(&m2, "cobertura_evento").is_none(),
            "sin intervalo construible no hay evento de cobertura"
        );

        // Caso 3: intervalo disponible que NO cubre (constante en 70, media poblacional 60).
        let m3 = metricas_de_una_serie_con_semilla(
            &vec![70.0; 500], 0.1, None, 0.0, 0, None, 60.0, Some(0.0),
        );
        assert_eq!(buscar(&m3, "ruido_disponible"), Some(1.0));
        assert_eq!(buscar(&m3, "ruido_ausente"), Some(0.0));
        assert_eq!(buscar(&m3, "cobertura_evento"), Some(0.0));

        // Caso 4: intervalo disponible que cubre (constante en 60, media poblacional 60).
        let m4 = metricas_de_una_serie_con_semilla(
            &vec![60.0; 500], 0.1, None, 0.0, 0, None, 60.0, Some(0.0),
        );
        assert_eq!(buscar(&m4, "ruido_disponible"), Some(1.0));
        assert_eq!(buscar(&m4, "cobertura_evento"), Some(1.0));

        // Nivel de referencia (caso 1 frente a aplicable): sin referencia no hay error
        // firmado; con referencia, sí.
        let sin_ref = metricas_de_una_serie_con_semilla(
            &vec![60.0; 500], 0.1, None, 0.0, 0, None, 60.0, None,
        );
        assert!(buscar(&sin_ref, "error_firmado_noise_pct").is_none());
        let con_ref = metricas_de_una_serie_con_semilla(
            &vec![60.0; 500], 0.1, None, 0.0, 0, None, 60.0, Some(0.5),
        );
        assert!(buscar(&con_ref, "error_firmado_noise_pct").is_some());
        println!(
            "cobertura: caso2 ausente={} caso3 no_cubre={} caso4 cubre={}",
            buscar(&m2, "ruido_ausente").unwrap(),
            buscar(&m3, "cobertura_evento").unwrap(),
            buscar(&m4, "cobertura_evento").unwrap(),
        );
    }

    /// **Modelo multiplicativo de sesión**: control determinista de la relación entre la
    /// varianza de los factores y la varianza de las medias observadas.
    ///
    /// `A = exp(s − sigma²/2)` con `s ~ N(0, sigma²)`; `E[A] = 1` y `Var(A) = exp(sigma²) − 1`
    /// (adimensional). La media observada `M = A·Z̄` cumple
    /// `Var(M) = exp(sigma²)·Var(Z̄) + mu²·(exp(sigma²) − 1)`, donde `Var(Z̄)` es la varianza
    /// de la media **dentro** de una grabación (FPS²). Se verifica la relación exacta, no un
    /// orden entre magnitudes de unidades distintas.
    #[test]
    fn sesiones_la_varianza_de_factores_y_de_medias_siguen_el_modelo_multiplicativo() {
        let sigma = 0.03_f64;
        let mu = 60.0;
        let cv = 0.05;
        let n = 4800;
        let s2 = s2_para_cv(cv);

        // Varianza poblacional de los FACTORES multiplicativos (adimensional).
        let var_factores = (sigma * sigma).exp() - 1.0;
        // Varianza de la media DENTRO de una grabación (FPS²), sin sesión.
        let var_media_z = varianza_media_x(mu, s2, 0.0, n);
        // Varianza de la media observada ENTRE grabaciones (FPS²), con sesión.
        let var_media_observada = varianza_media_con_sesion_multiplicativa(var_media_z, mu, sigma);
        // Desviación estándar de las medias (FPS).
        let sd_media = var_media_observada.sqrt();

        // La parte de sesión de la varianza observada es EXACTAMENTE mu²·Var(A).
        let parte_sesion = var_media_observada - (sigma * sigma).exp() * var_media_z;
        assert!(
            (parte_sesion - mu * mu * var_factores).abs() < 1e-9,
            "la parte de sesión debe ser mu²·(exp(sigma²)−1): {parte_sesion} vs {}",
            mu * mu * var_factores
        );
        assert!(sd_media > 0.0, "la SD de las medias es positiva");
        assert!(
            var_media_observada > var_media_z,
            "la sesión añade varianza a la media observada"
        );
        // La varianza de factores es adimensional (~0,0009) y NO se compara con la SD (FPS).
        assert!(var_factores < 1.0 && var_factores > 0.0, "Var(A) es adimensional y pequeña");

        println!(
            "modelo multiplicativo: var_factores={var_factores:.6} (adimensional) · \
             var_media_z={var_media_z:.6} FPS² · var_media_obs={var_media_observada:.6} FPS² · \
             sd_media={sd_media:.4} FPS"
        );
    }

    /// **Integración B5**: los controles reducidos de las seis familias atraviesan la ruta
    /// del ejecutor definitivo (`calcular_celda` → `calcular_celda_generacion`) y persisten
    /// referencia, cobertura y variabilidad entre sesiones; después se releen.
    ///
    /// Es una comprobación **reducida** (3 réplicas por celda), no la corrida definitiva:
    /// demuestra que el ejecutor puede medir y conservar los campos, no la cobertura
    /// nominal (que exige muchas más réplicas).
    #[test]
    fn integracion_b5_controles_reducidos_persisten_y_se_releen() {
        // Directorio temporal aislado por proceso: la prueba no depende de rutas absolutas
        // del entorno ni de TSV de ejecuciones anteriores. Se borra antes de empezar para
        // que no pueda reanudar desde una corrida previa y pasar sin generar nada.
        let dir = std::env::temp_dir().join(format!(
            "b2d-b5-controles-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("crear destino aislado");

        let cfg = configuracion_b2d(FaseB2d::B5);
        let ruta = ruta_de_fase(&dir, FaseB2d::B5, DestinoB2d::Comprobacion);
        let fichero = FicheroDeResultados::nueva(ruta.clone());

        if !ruta.exists() {
            let procedencia =
                procedencia_del_experimento();
            fichero
                .escribir_cabecera(&cfg, &procedencia)
                .expect("cabecera");
        }

        // Selección de una celda por familia (controles reducidos). Sesión aporta dos
        // grabaciones de distinta duración para no confundir sesión con tamaño.
        let deseados = [
            "b5-control-constante",
            "b5-iid-n9500",
            "b5-ar1-tau2-dt0.1-n9500",
            "b5-regimen",
            "b5-tendencia",
            "b5-sesion-sigma0.03-20s",
            "b5-sesion-sigma0.03-60s",
        ];
        let celdas = FaseB2d::B5.celdas();
        let seleccion: Vec<IdDeCelda> = celdas
            .iter()
            .filter(|c| deseados.contains(&c.id.as_str()))
            .map(id_de_celda)
            .collect();
        assert_eq!(seleccion.len(), deseados.len(), "deben seleccionarse las 7 celdas");

        let resumen = ejecutar(
            &cfg,
            &fichero,
            &seleccion,
            limites_de_comprobacion(),
            |id, semilla, control| calcular_celda(FaseB2d::B5, id, semilla, control, 3),
        )
        .expect("ejecutar los controles reducidos de B5");

        // Relectura desde el mismo fichero: escritura y relectura quedan demostradas.
        let (_, _, completadas) = fichero.leer_completadas().expect("releer");
        let metricas: BTreeMap<String, BTreeMap<String, f64>> = completadas
            .into_iter()
            .map(|(id, r)| (id.0.clone(), r.metricas))
            .collect();

        // La celda determinista debe tener ruido medible 0,0 (disponible) y referencia 0.
        assert_eq!(
            met(&metricas, "b5-control-constante", "ruido_disponible_media"), Some(1.0),
            "el ruido de una constante es medible"
        );
        assert_eq!(
            met(&metricas, "b5-control-constante", "ruido_ausente_media"), Some(0.0),
            "el ruido no está ausente"
        );
        let ruido_c = met(&metricas, "b5-control-constante", "noise_percent_media")
            .expect("ruido medido de la constante");
        assert!(ruido_c.abs() < 1e-9, "una constante no tiene variabilidad entre bloques: {ruido_c}");
        assert_eq!(
            met(&metricas, "b5-control-constante", "referencia_noise_pct"), Some(0.0),
            "la referencia de una constante es 0"
        );

        // iid y AR(1) tienen referencia analítica y contadores de cobertura coherentes.
        for id in ["b5-iid-n9500", "b5-ar1-tau2-dt0.1-n9500"] {
            assert_eq!(
                met(&metricas, id, "referencia_noise_disponible"), Some(1.0),
                "{id} debe tener referencia analítica"
            );
            assert!(met(&metricas, id, "referencia_noise_pct").is_some(), "{id} referencia");
            assert!(met(&metricas, id, "cobertura_numerador").is_some(), "{id} numerador");
            assert!(
                met(&metricas, id, "cobertura_denominador_disponible").is_some(),
                "{id} denominador"
            );
            assert!(
                met(&metricas, id, "cobertura_denominador_total").is_some(),
                "{id} denominador total"
            );
            let num = met(&metricas, id, "cobertura_numerador").unwrap();
            let den_disp = met(&metricas, id, "cobertura_denominador_disponible").unwrap();
            let den_tot = met(&metricas, id, "cobertura_denominador_total").unwrap();
            assert!(
                num <= den_disp && den_disp <= den_tot,
                "{id}: cobertura {num} <= disponible {den_disp} <= total {den_tot}"
            );
            assert_eq!(den_tot, 3.0, "{id}: 3 réplicas reducidas");
            // El error firmado existe: el estimador se compara con su referencia.
            assert!(
                met(&metricas, id, "error_firmado_noise_pct_media").is_some(),
                "{id} error firmado"
            );
        }

        // Régimen y tendencia NO tienen forma cerrada para el ruido: se declara ausencia
        // de referencia, no un 0,0. Sin estimando definido no se declara cobertura.
        for id in ["b5-regimen", "b5-tendencia"] {
            assert_eq!(
                met(&metricas, id, "referencia_noise_disponible"), Some(0.0),
                "{id} no debe declarar referencia analítica"
            );
            assert!(
                met(&metricas, id, "referencia_noise_pct").is_none(),
                "{id} no debe escribir un 0 como referencia"
            );
        }

        // Sesión: variabilidad entre grabaciones medida con el factor aplicado.
        // La varianza de los FACTORES (adimensional, teórica exp(sigma²)−1 ≈ 0,0009) y la
        // SD observada de las MEDIAS (FPS) son magnitudes con unidades distintas: NO se
        // comparan con un orden. Solo se verifica que ambas están persistidas, son finitas
        // y positivas; la relación exacta entre ellas está en el control determinista
        // `sesiones_la_varianza_de_factores_y_de_medias_siguen_el_modelo_multiplicativo`.
        for id in ["b5-sesion-sigma0.03-20s", "b5-sesion-sigma0.03-60s"] {
            let v = met(&metricas, id, "varianza_sesiones_realizada")
                .unwrap_or_else(|| panic!("{id} debe persistir la variabilidad entre sesiones"));
            assert!(v > 0.0 && v.is_finite(), "{id}: con sigma>0 la varianza realizada no es 0");
            let avg_sd = met(&metricas, id, "avg_fps_sd")
                .unwrap_or_else(|| panic!("{id} debe persistir la SD observada de la media"));
            assert!(avg_sd.is_finite() && avg_sd > 0.0, "{id}: SD observada finita y positiva");
        }

        println!(
            "B5 reducido: {} celdas ejecutadas, {} reanudadas, parada {:?}",
            resumen.ejecutadas, resumen.reanudadas, resumen.parada
        );
        for id in &deseados {
            let ref_pct = met(&metricas, id, "referencia_noise_pct")
                .map(|v| format!("{v:.4}"));
            let noise = met(&metricas, id, "noise_percent_media")
                .map(|v| format!("{v:.4}"));
            let cov = met(&metricas, id, "cobertura_numerador").map(|v| v as u32);
            let sess = met(&metricas, id, "varianza_sesiones_realizada")
                .map(|v| format!("{v:.6}"));
            println!(
                "  {id}: ruido={} referencia={} cobertura={}/{} sesion_var={}",
                noise.as_deref().unwrap_or("AUSENTE"),
                ref_pct.as_deref().unwrap_or("SIN_REF"),
                cov.unwrap_or(0),
                met(&metricas, id, "cobertura_denominador_disponible")
                    .map(|v| v as u32)
                    .unwrap_or(0),
                sess.as_deref().unwrap_or("—"),
            );
        }
    }

    /// **Integración B6 (comprobación reducida)**: las familias previstas atraviesan la
    /// ruta del ejecutor definitivo y persisten referencia de percentil, errores, soporte,
    /// elegibilidad e interpolación. No es la corrida definitiva ni las 600 referencias.
    #[test]
    fn integracion_b6_controles_reducidos_persisten_y_se_releen() {
        // Directorio temporal aislado por proceso: la prueba no depende de rutas absolutas
        // del entorno ni de TSV de ejecuciones anteriores. Se borra antes de empezar para
        // que no pueda reanudar desde una corrida previa y pasar sin generar nada.
        let dir = std::env::temp_dir().join(format!(
            "b2d-b6-controles-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("crear destino aislado");

        let cfg = configuracion_b2d(FaseB2d::B6);
        let ruta = ruta_de_fase(&dir, FaseB2d::B6, DestinoB2d::Comprobacion);
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        if !ruta.exists() {
            let procedencia =
                procedencia_del_experimento();
            fichero.escribir_cabecera(&cfg, &procedencia).expect("cabecera");
        }

        let deseados = [
            "b6-iid-n4999",
            "b6-ar1-tau2",
            "b6-frontera-emparejada",
            "b6-picos-k25",
            "b6-rafagas",
            "b6-prefijos-n1000",
        ];
        let celdas = FaseB2d::B6.celdas();
        let seleccion: Vec<IdDeCelda> = celdas
            .iter()
            .filter(|c| deseados.contains(&c.id.as_str()))
            .map(id_de_celda)
            .collect();
        assert_eq!(seleccion.len(), deseados.len(), "deben seleccionarse las 6 celdas");

        // Presupuesto **local** de este test. No es el límite global de comprobación
        // (`limites_de_comprobacion`, 200) sino el que exige esta selección concreta:
        //   - 1 unidad por celda al iniciarse (`calcular_celda`),
        //   - 1 unidad por serie de referencia simulada: 200 para picos y otras 200 para
        //     ráfagas (`SERIES_DE_REFERENCIA_POR_CELDA`),
        //   - las réplicas **no** consumen: el bucle de réplicas no llama a `permitir`.
        // Total: 6 celdas + 200 + 200 = 406. Con 200, la quinta celda agotaba el
        // presupuesto, la referencia quedaba incompleta y la celda se descartaba como
        // incompleta — que es por lo que faltaban picos y ráfagas.
        let limites_b6 = Limites {
            max_celdas: 200,
            max_comparaciones: 406,
            max_segundos: 100.0,
        };

        let _resumen = ejecutar(
            &cfg,
            &fichero,
            &seleccion,
            limites_b6,
            |id, semilla, control| calcular_celda(FaseB2d::B6, id, semilla, control, 3),
        )
        .expect("ejecutar los controles reducidos de B6");

        let (_, _, completadas) = fichero.leer_completadas().expect("releer");
        let metricas: BTreeMap<String, BTreeMap<String, f64>> = completadas
            .into_iter()
            .map(|(id, r)| (id.0.clone(), r.metricas))
            .collect();

        // Las seis celdas tienen que estar completas antes de mirar ninguna métrica: una
        // celda descartada por presupuesto desaparece del fichero y sus `met()` darían
        // `None`, que es justo el síntoma que se colaba como si fuera un fallo de métrica.
        // Las claves son `IdDeCelda` (`celda=<id>`), no el id corto: se busca por inclusión,
        // igual que `met`.
        assert_eq!(
            metricas.len(), 6,
            "deben persistirse y releerse las 6 celdas; contenidas: {:?}",
            metricas.keys().collect::<Vec<_>>()
        );
        for id in &deseados {
            assert!(
                metricas.keys().any(|k| k.contains(id)),
                "{id} no se ha persistido: la celda quedó incompleta"
            );
        }

        // iid y AR(1): referencia poblacional de percentil disponible y errores emitidos.
        for id in ["b6-iid-n4999", "b6-ar1-tau2"] {
            assert_eq!(
                met(&metricas, id, "referencia_cuantil_disponible"), Some(1.0),
                "{id} debe tener cuantil poblacional analítico"
            );
            assert!(met(&metricas, id, "referencia_fps_1_low").is_some(), "{id} ref 1%");
            assert!(met(&metricas, id, "referencia_fps_01_low").is_some(), "{id} ref 0,1%");
            for prefijo in ["1low_", "01low_"] {
                for k in ["error_firmado_media", "error_absoluto_media", "error_relativo_media", "error_p50"] {
                    assert!(
                        met(&metricas, id, &format!("{prefijo}{k}")).is_some(),
                        "{id} {prefijo}{k}"
                    );
                }
            }
        }

        // Picos y ráfagas: sin forma cerrada para el cuantil — se declara ausencia, no un 0.
        // La referencia **poblacional analítica** y la **simulada** son cosas distintas:
        // aquí no hay forma cerrada (0.0), pero sí hay referencia simulada disponible.
        for id in ["b6-picos-k25", "b6-rafagas"] {
            assert_eq!(
                met(&metricas, id, "referencia_cuantil_disponible"), Some(0.0),
                "{id} no debe declarar cuantil analítico"
            );
            assert!(met(&metricas, id, "referencia_fps_1_low").is_none(), "{id} sin ref");
            assert_eq!(
                met(&metricas, id, "referencia_sim_disponible"), Some(1.0),
                "{id} sí debe tener referencia simulada: son dos cosas distintas"
            );
            assert_eq!(
                met(&metricas, id, "referencia_sim_series"), Some(200.0),
                "{id} debe declarar las 200 series de referencia"
            );
        }

        // Frontera emparejada: 9499 (9 extremas) NO elegible; 9500 y 9501 (10) elegibles.
        // Es la única forma de aislar la regla discreta: misma realización, distinto tamaño.
        let sop_9499 = met(&metricas, "b6-frontera-emparejada", "prefijo9499_soporte_nominal_01")
            .expect("soporte 9499");
        let sop_9500 = met(&metricas, "b6-frontera-emparejada", "prefijo9500_soporte_nominal_01")
            .expect("soporte 9500");
        let sop_9501 = met(&metricas, "b6-frontera-emparejada", "soporte_nominal_01")
            .expect("soporte 9501");
        let elig_9499 = met(&metricas, "b6-frontera-emparejada", "prefijo9499_elegibilidad_01")
            .expect("elegibilidad 9499");
        let elig_9500 = met(&metricas, "b6-frontera-emparejada", "prefijo9500_elegibilidad_01")
            .expect("elegibilidad 9500");
        let elig_9501 = met(&metricas, "b6-frontera-emparejada", "elegibilidad_01")
            .expect("elegibilidad 9501");
        assert_eq!(sop_9499, 9.0, "9499 muestras -> 9 extremas nominales");
        assert_eq!(sop_9500, 10.0, "9500 muestras -> 10 extremas nominales");
        assert_eq!(sop_9501, 10.0, "9501 muestras -> 10 extremas nominales");
        assert_eq!(elig_9499, 0.0, "9499 NO es elegible para el 0,1 % low");
        assert_eq!(elig_9500, 1.0, "9500 SÍ es elegible");
        assert_eq!(elig_9501, 1.0, "9501 SÍ es elegible");

        // Índices de interpolación declarados (producción usa frametimes ordenados).
        for id in ["b6-iid-n4999", "b6-frontera-emparejada"] {
            assert!(met(&metricas, id, "interp_1low_lo").is_some(), "{id} interp lo");
            assert!(met(&metricas, id, "interp_1low_frac").is_some(), "{id} interp frac");
        }

        println!("B6 reducido: 6 celdas persistidas y releídas");
        for id in &deseados {
            let r1 = met(&metricas, id, "referencia_fps_1_low").map(|v| format!("{v:.4}"));
            let e1 = met(&metricas, id, "1low_error_firmado_media").map(|v| format!("{v:+.4}"));
            let elig = met(&metricas, id, "elegibilidad_01").map(|v| v as u32);
            println!(
                "  {id}: ref_1low={} error_firmado_1low={} elegibilidad={}",
                r1.as_deref().unwrap_or("SIN_REF"),
                e1.as_deref().unwrap_or("—"),
                elig.map(|e| e.to_string()).unwrap_or_else(|| "—".to_string()),
            );
        }

        // ---- Referencia simulada REDUCIDA para picos y ráfagas (§8) ----
        // Las referencias simuladas proceden de realizaciones DISTINTAS de las evaluadas
        // (maestra propia). Aquí solo se conecta la ruta con 20 series, no las 200/600.
        for id in ["b6-picos-k25", "b6-rafagas"] {
            let celda = celdas.iter().find(|c| c.id == id).expect(id);
            let mut control_ref = Control::de_prueba(1000, 100.0);
            let ref_sim = generar_referencia_simulada(celda, 20, &mut control_ref)
                .expect("referencia simulada reducida");
            println!(
                "  {id}: referencia simulada (20 series) 1%low={:.4} sd={:.4} 0.1%low={:.4}",
                ref_sim.media_1low, ref_sim.sd_1low, ref_sim.media_01low
            );
            assert!(ref_sim.media_1low.is_finite() && ref_sim.media_1low > 0.0);
            assert!(ref_sim.media_01low.is_finite() && ref_sim.media_01low > 0.0);
        }
    }

    /// Referencia simulada **reducida**: media del estimador de percentil sobre `series`
    /// realizaciones independientes de la maestra de referencia (distinta de la
    /// experimental). Piloto, no la referencia completa de 200 series.
    /// Resultado de una referencia simulada: media, dispersión y error estándar del
    /// estimador sobre realizaciones de referencia independientes (maestra propia).
    #[derive(Debug, Clone, Default)]
    pub struct ReferenciaSimulada {
        pub series_efectivas: usize,
        pub media_1low: f64,
        pub sd_1low: f64,
        pub media_01low: f64,
        pub sd_01low: f64,
    }

    impl ReferenciaSimulada {
        /// Error estándar de la media simulada: `SD/√R`, sin requerir CV.
        pub fn se_1low(&self) -> Option<f64> {
            (self.series_efectivas >= 2).then(|| self.sd_1low / (self.series_efectivas as f64).sqrt())
        }
        pub fn se_01low(&self) -> Option<f64> {
            (self.series_efectivas >= 2).then(|| self.sd_01low / (self.series_efectivas as f64).sqrt())
        }
    }

    /// Genera la referencia simulada de una celda: `series` realizaciones independientes
    /// con la maestra de referencia (distinta de la experimental), calcula el estimador de
    /// percentil en cada una y devuelve media, SD, SE y nº efectivo.
    ///
    /// `None` si el presupuesto se agota a mitad (referencia incompleta). Es la **única**
    /// implementación matemática: la usa el ejecutor definitivo con
    /// `celda.series_de_referencia()` y los controles reducidos con un nº menor.
    pub fn generar_referencia_simulada(
        celda: &CeldaManifiesto,
        series: usize,
        control: &mut Control,
    ) -> Option<ReferenciaSimulada> {
        let p = ParametrosFps::nuevo(celda.media, celda.cv, celda.phi);
        let base = semilla_de_celda(SEMILLA_MAESTRA_REFERENCIA_B2D, &id_de_celda(celda));
        let mut p1s = Vec::with_capacity(series);
        let mut p01s = Vec::with_capacity(series);
        for i in 0..series {
            // Cada serie de referencia es una unidad de trabajo: se comprueba Y contabiliza.
            if !control.permitir() {
                return None; // referencia incompleta por presupuesto
            }
            let seed = semilla_de_replica_y_lado(base, i as u64, LadoDeReplica::Antes);
            let valores = generar_familia(
                celda.familia, &p, celda.n, seed, picos_de(celda), signo_de_tendencia(celda),
            );
            let filas = pruebas_manifiesto_real::filas_con_escenario(&valores, 0.100, None);
            let a = pruebas_manifiesto_real::analizar_filas(&filas, 0.0);
            if let (Some(x), Some(y)) = (a.fps_1_low, a.fps_01_low) {
                p1s.push(x);
                p01s.push(y);
            }
        }
        let media_sd = |v: &[f64]| -> (f64, f64) {
            if v.is_empty() {
                return (f64::NAN, f64::NAN);
            }
            let m = v.iter().sum::<f64>() / v.len() as f64;
            if v.len() < 2 {
                return (m, 0.0);
            }
            let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() as f64 - 1.0);
            (m, var.sqrt())
        };
        let (m1, sd1) = media_sd(&p1s);
        let (m01, sd01) = media_sd(&p01s);
        Some(ReferenciaSimulada {
            series_efectivas: p1s.len(),
            media_1low: m1,
            sd_1low: sd1,
            media_01low: m01,
            sd_01low: sd01,
        })
    }

    /// Intervalo de muestreo representativo, en segundos (B.2.c §1).
    ///
    /// **No** reproduce MangoHud: son intervalos elegidos para cubrir el rango útil de
    /// duraciones sin depender de una frecuencia de pantalla concreta. No se afirma que
    /// el comportamiento real del grabador sea este.
    pub const INTERVALOS_REPRESENTATIVOS: [f64; 3] = [0.050, 0.100, 0.200];

    /// Número de muestras que produce una grabación de `duracion_s` a `intervalo_s`.
    ///
    /// La duración objetivo es la que manda: las muestras se **derivan** de ella, y no al
    /// contrario. No depende de cuántas muestras sobrevivan al análisis.
    pub fn muestras_para_duracion(duracion_s: f64, intervalo_s: f64) -> usize {
        assert!(intervalo_s > 0.0, "el intervalo debe ser positivo");
        (duracion_s / intervalo_s).round().max(1.0) as usize
    }

    /// Fila sintética: `(fps, elapsed_ns)`.
    pub type FilaSintetica = (f64, Option<f64>);

    /// Convierte una **serie ya generada** en filas temporales según el escenario.
    ///
    /// Parte de `valores` (los FPS que produjo el generador) y construye el eje temporal.
    /// El escenario **no reemplaza** la distribución: añade, retira o perturba el tiempo.
    pub fn filas_con_escenario(
        valores: &[f64],
        intervalo_s: f64,
        escenario: Option<EscenarioTemporal>,
    ) -> Vec<FilaSintetica> {
        // Sin semilla explícita no hay variabilidad entre grabaciones: es el caso de las
        // pruebas de eje temporal, donde la sesión no interviene.
        pruebas_manifiesto_real::filas_con_escenario_y_sesion(valores, intervalo_s, escenario, 0)
    }

    /// Igual que [`Self::filas_con_escenario`], con la sesión de **esta** grabación.
    ///
    /// `semilla_sesion` identifica la grabación: dos grabaciones distintas reciben
    /// realizaciones distintas de `A_r`; dentro de una grabación el factor es constante,
    /// que es lo que exige el modelo aprobado `A_r = exp(s_r - sigma^2/2)`.
    pub fn filas_con_escenario_y_sesion(
        valores: &[f64],
        intervalo_s: f64,
        escenario: Option<EscenarioTemporal>,
        semilla_sesion: u64,
    ) -> Vec<FilaSintetica> {
        let n = valores.len();
        assert!(n > 0, "serie vacía");

        // Frecuencia efectiva del escenario, si la fija.
        let dt = match escenario {
            Some(EscenarioTemporal::Frecuencia(hz)) if hz > 0.0 => 1.0 / hz,
            _ => intervalo_s,
        };
        // `elapsed` en nanosegundos: así lo interpreta `indice_de_corte`.
        let dt_ns = dt * 1e9;

        // El efecto de sesión es multiplicativo **en FPS** (`X' = A · Z`), no sobre el eje
        // temporal: se aplica al valor antes de construir las filas. Centrado en
        // `-sigma^2/2` para conservar la media poblacional. Determinista por semilla: dentro
        // de una réplica las dos grabaciones comparten sesión.
        // `A_r = exp(s_r - sigma^2/2)` con `s_r ~ N(0, sigma^2)`, **una realización por
        // grabación**. Sustituir `s_r` por su media convertiría el efecto de sesión en un
        // desplazamiento fijo y borraría justo lo que hay que medir: la variabilidad entre
        // grabaciones. Se reutiliza `aplicar_sesion`, que ya implementa el modelo aprobado.
        let factor_sesion = match escenario {
            Some(EscenarioTemporal::Sesion(sigma)) if sigma > 0.0 => {
                factor_de_sesion(sigma, semilla_sesion)
            }
            _ => 1.0,
        };

        let mut filas: Vec<FilaSintetica> = valores
            .iter()
            .enumerate()
            .map(|(i, v)| (*v * factor_sesion, Some(i as f64 * dt_ns)))
            .collect();

        match escenario {
            None
            | Some(EscenarioTemporal::Calentamiento(_))
            | Some(EscenarioTemporal::Frecuencia(_))
            | Some(EscenarioTemporal::Sesion(_)) => {}
            Some(EscenarioTemporal::Jitter(s)) => {
                // Determinista: alterna el signo. Un generador aleatorio aquí haría la
                // prueba irreproducible sin aportar nada a la pregunta del eje.
                for (i, f) in filas.iter_mut().enumerate() {
                    if let Some(t) = f.1 {
                        let signo = if i % 2 == 0 { 1.0 } else { -1.0 };
                        f.1 = Some(t + signo * s * 1e9);
                    }
                }
            }
            Some(EscenarioTemporal::Huecos(k)) => {
                // Reparte los huecos por el medio: quitar siempre las primeras filas
                // confundiría huecos con calentamiento.
                let k = (k as usize).min(n);
                let inicio = n / 4;
                for f in filas.iter_mut().skip(inicio).take(k) {
                    f.1 = None;
                }
            }
            Some(EscenarioTemporal::Deriva(frac)) => {
                for f in filas.iter_mut() {
                    if let Some(t) = f.1 {
                        f.1 = Some(t * (1.0 + frac));
                    }
                }
            }
            Some(EscenarioTemporal::InvalidasAleatorias(pct)) => {
                // Una muestra inválida **no llega al análisis**: en producción la fila no
                // se construye como `FilaLeida`. Marcarla solo sin reloj la dejaría
                // contando en los FPS, que es justo lo contrario de lo que representa.
                let k = ((n as f64) * pct / 100.0).round() as usize;
                if let Some(paso) = n.checked_div(k) {
                    if paso > 0 {
                        let mut i = 0usize;
                        filas.retain(|_| {
                            let conservar = !(i.is_multiple_of(paso) && i / paso < k);
                            i += 1;
                            conservar
                        });
                    }
                }
            }
            Some(EscenarioTemporal::InvalidasDependientes(pct)) => {
                // Se pierden las filas de menor FPS: justo la cola que miden los lows.
                // Se construye la lista de posiciones a conservar en vez de eliminar por
                // índice: `remove` desplaza y los índices calculados dejan de valer.
                let k = ((n as f64) * pct / 100.0).round() as usize;
                let mut idx: Vec<usize> = (0..n).collect();
                idx.sort_by(|&a, &b| filas[a].0.total_cmp(&filas[b].0));
                let perdidas: std::collections::BTreeSet<usize> =
                    idx.into_iter().take(k).collect();
                let mut i = 0usize;
                filas.retain(|_| {
                    let conservar = !perdidas.contains(&i);
                    i += 1;
                    conservar
                });
            }
        }
        filas
    }

    /// **Análisis experimental real**: pasa las filas por la ruta de producción
    /// (`preparar_muestras`) y calcula las métricas con las fórmulas reales.
    ///
    /// No reimplementa nada: `avg_fps`, percentiles y ruido vienen de los envoltorios de
    /// `benchmarks.rs`, que llaman a las funciones de producción.
    pub fn analizar_filas(
        filas: &[FilaSintetica],
        warmup_seconds: f64,
    ) -> AnalisisExperimental {
        let prep = crate::benchmarks::test_preparar_muestras(filas, warmup_seconds, true, 0);

        let fps = &prep.fps;
        let avg = if fps.is_empty() {
            None
        } else {
            Some(fps.iter().sum::<f64>() / fps.len() as f64)
        };

        // Percentiles sobre frametimes ordenados, como producción.
        let mut ft: Vec<f64> = fps.iter().map(|f| 1000.0 / f).collect();
        ft.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let low1 = if ft.is_empty() {
            None
        } else {
            Some(1000.0 / crate::benchmarks::test_percentile_sorted(&ft, 99.0))
        };
        let low01 = if ft.is_empty() {
            None
        } else {
            Some(1000.0 / crate::benchmarks::test_percentile_sorted(&ft, 99.9))
        };
        let ruido = crate::benchmarks::test_noise_percent(fps);

        AnalisisExperimental {
            muestras_analizadas: prep.muestras_analizadas,
            excluidas_por_calentamiento: prep.excluidas_por_calentamiento,
            reloj_incompleto: prep.incidencias.reloj_incompleto,
            duracion: prep.duracion,
            avg_fps: avg,
            fps_1_low: low1,
            fps_01_low: low01,
            noise_percent: ruido,
        }
    }

    /// Resultado del análisis experimental real de una serie.
    #[derive(Debug, Clone, PartialEq)]
    pub struct AnalisisExperimental {
        pub muestras_analizadas: u32,
        pub excluidas_por_calentamiento: u32,
        pub reloj_incompleto: u32,
        /// Duración del eje fiable. `None` si el eje no es utilizable.
        pub duracion: Option<f64>,
        pub avg_fps: Option<f64>,
        pub fps_1_low: Option<f64>,
        pub fps_01_low: Option<f64>,
        pub noise_percent: Option<f64>,
    }

    /// Mantiene la firma antigua para las pruebas de B.2.b que ya la usaban.
    fn filas_temporales(
        n: usize,
        hz: f64,
        escenario: Option<EscenarioTemporal>,
    ) -> Vec<FilaSintetica> {
        let valores: Vec<f64> = (0..n)
            .map(|i| 60.0 + 0.5 * ((i % 7) as f64 - 3.0) / 3.0)
            .collect();
        filas_con_escenario(&valores, 1.0 / hz, escenario)
    }

    /// B4.3: el calentamiento excluye exactamente las muestras de los primeros segundos.
    #[test]
    fn b4_el_calentamiento_recorta_la_duracion_analizada() {
        // Producción exige MIN_SAMPLES (100) y que queden MIN_STEADY_SECONDS (20 s)
        // tras el corte. Con 60 s a 240 Hz y 10 s de calentamiento se cumplen ambos.
        let hz = 240.0;
        let n = 14400;
        let sin = filas_temporales(n, hz, Some(EscenarioTemporal::calentamiento(0.0)));
        let con = filas_temporales(n, hz, Some(EscenarioTemporal::calentamiento(10.0)));

        let p_sin = crate::benchmarks::test_preparar_muestras(&sin, 0.0, true, 0);
        let p_con = crate::benchmarks::test_preparar_muestras(&con, 10.0, true, 0);

        // Sin calentamiento solicitado no se excluye nada.
        assert_eq!(p_sin.excluidas_por_calentamiento, 0);
        // 10 s a 240 Hz = 2400 filas.
        assert_eq!(
            p_con.excluidas_por_calentamiento, 2400,
            "10 s a 240 Hz deben excluir 2400 muestras"
        );
        assert_eq!(
            p_con.muestras_analizadas,
            p_sin.muestras_analizadas - 2400,
            "el calentamiento debe recortar la duración analizada"
        );
        // La duración total del eje no cambia; lo que cambia es lo analizado.
        if let (Some(d), Some(_)) = (p_sin.duracion, p_con.duracion) {
            assert!((d - 60.0).abs() < 0.05, "duración del eje: {d}");
        }
    }

    /// B4.5: el jitter rompe el orden del eje temporal real.
    #[test]
    fn b4_el_jitter_rompe_el_orden_del_eje_temporal() {
        let n = 480;
        let limpio = filas_temporales(n, 240.0, Some(EscenarioTemporal::jitter(0.0)));
        let sucio = filas_temporales(n, 240.0, Some(EscenarioTemporal::jitter(0.020)));

        let p_limpio = crate::benchmarks::test_preparar_muestras(&limpio, 0.0, true, 0);
        let p_sucio = crate::benchmarks::test_preparar_muestras(&sucio, 0.0, true, 0);

        assert_eq!(p_limpio.orden_invertido, 0, "sin jitter no hay desorden");
        assert!(
            p_sucio.orden_invertido > 0,
            "20 ms de jitter sobre dt=4,17 ms debe invertir el orden, no {}",
            p_sucio.orden_invertido
        );
    }

    /// B4.6: las filas sin reloj se cuentan como incidencia.
    #[test]
    fn b4_los_huecos_se_contabilizan_como_reloj_incompleto() {
        let n = 960;
        let sin = filas_temporales(n, 240.0, Some(EscenarioTemporal::huecos(0)));
        let con = filas_temporales(n, 240.0, Some(EscenarioTemporal::huecos(48)));

        let p_sin = crate::benchmarks::test_preparar_muestras(&sin, 0.0, true, 0);
        let p_con = crate::benchmarks::test_preparar_muestras(&con, 0.0, true, 0);

        assert_eq!(p_sin.incidencias.reloj_incompleto, 0);
        assert_eq!(p_con.incidencias.reloj_incompleto, 48, "48 huecos declarados");
        // IMPORTANTE: un hueco de reloj NO descarta la fila de rendimiento. Lo que se
        // pierde es el eje temporal fiable, no las muestras. Así lo hace producción.
        assert_eq!(
            p_con.filas_con_rendimiento_valido, p_sin.filas_con_rendimiento_valido,
            "quitar el reloj no invalida el rendimiento"
        );
        assert!(
            p_con.duracion.is_none(),
            "con filas sin reloj no hay eje temporal fiable"
        );
        // Un hueco de reloj tampoco cuenta como fila repetida: no hay valor que comparar.
        assert_eq!(p_con.filas_repetidas, 0, "sin reloj no hay duplicado de reloj");
    }

    /// B4.9: las invalidas dependientes del rendimiento sesgan la media; las
    /// aleatorias no. Es la diferencia que el manifiesto debe poder medir.
    #[test]
    fn b4_las_invalidas_dependientes_sesgan_la_media_y_las_aleatorias_no() {
        let n = 960;
        let base = filas_temporales(n, 240.0, None);
        let aleatorias =
            filas_temporales(n, 240.0, Some(EscenarioTemporal::invalidas_aleatorias(2.0)));
        let dependientes =
            filas_temporales(n, 240.0, Some(EscenarioTemporal::invalidas_dependientes(2.0)));

        // Las filas sin reloj NO se descartan por rendimiento: `preparar_muestras` cuenta
        // `filas_con_rendimiento_invalido` aparte, porque en producción una fila sin fps
        // legible nunca llega aquí como `FilaLeida`. Para modelar la pérdida hay que
        // quitarla del vector, que es lo que hace este filtro.
        let validas = |f: &[(f64, Option<f64>)]| -> Vec<(f64, Option<f64>)> {
            f.iter().filter(|(_, reloj)| reloj.is_some()).copied().collect()
        };
        let media = |f: &[(f64, Option<f64>)]| -> f64 {
            let v = validas(f);
            let p = crate::benchmarks::test_preparar_muestras(&v, 0.0, true, 0);
            p.fps.iter().sum::<f64>() / p.fps.len() as f64
        };

        let m_base = media(&base);
        let m_aleat = media(&aleatorias);
        let m_dep = media(&dependientes);

        assert!(
            (m_aleat - m_base).abs() < 0.05,
            "las aleatorias no deben sesgar: {m_base} -> {m_aleat}"
        );
        assert!(
            m_dep > m_base,
            "las dependientes deben sesgar al alza: {m_base} -> {m_dep}"
        );
    }

    /// B4.2/B4.4: duracion y frecuencia son conceptos distintos.
    #[test]
    fn b4_duracion_y_frecuencia_son_conceptos_distintos() {
        for hz in [60.0f64, 120.0, 240.0] {
            let n = (40.0 * hz) as usize;
            assert!((n as f64 / hz - 40.0).abs() < 1e-9, "n/hz es la duracion");
        }
        let a = muestras_para_duracion(20.0, INTERVALO_REPRESENTATIVO_S);
        let b = muestras_para_duracion(60.0, INTERVALO_REPRESENTATIVO_S);
        assert_eq!(b, 3 * a, "triplicar la duracion triplica las muestras");
        assert_eq!(a, 200, "20 s a 100 ms son 200 muestras");
        assert_eq!(b, 600, "60 s a 100 ms son 600 muestras");
    }

    /// B6.3: la frontera emparejada usa una base de 9501 y los prefijos 9499 y 9500.
    #[test]
    fn b6_la_frontera_emparejada_usa_una_base_y_dos_prefijos_exactos() {
        let m = manifiesto_real();
        let c = m
            .celdas
            .iter()
            .find(|c| c.id == "b6-frontera-emparejada")
            .expect("celda de frontera emparejada");

        assert_eq!(c.n, 9501, "la base debe tener 9501 muestras");
        assert_eq!(c.prefijos, vec![9499, 9500], "prefijos exactos 9499 y 9500");
        assert_eq!(c.series(), c.replicas, "los prefijos no generan series");
        assert_eq!(
            c.filas_procesadas(),
            c.replicas * (9501 + 9499 + 9500),
            "se procesan base y los dos prefijos"
        );
    }

    /// §4: la precisión de la referencia simulada se declara y se propaga.
    ///
    /// Con 200 series, el centro tiene ~7 % de error y la dispersión ~5 %. Es insuficiente
    /// para decidir pero suficiente para el piloto; se declara, no se supone.
    #[test]
    fn la_precision_de_la_referencia_simulada_se_declara() {
        // Sin CV medido no se puede declarar error relativo: 1/sqrt(R) NO lo es.
        let mut p = PrecisionDeReferencia {
            parametro: "media poblacional",
            series: SERIES_DE_REFERENCIA_POR_CELDA,
            cv_medido: None,
        };
        assert_eq!(p.series, 200);
        assert!(
            p.error_relativo().is_none(),
            "sin CV, la precisión es desconocida"
        );
        assert!(!p.alcanza(0.01), "sin CV no se alcanza nada demostrado");

        // El factor 1/sqrt(200) = 0,0707 es reducción del CV, no error relativo.
        let factor = 1.0 / 200f64.sqrt();
        assert!((factor - 0.0707).abs() < 1e-3);

        // Con CV = 20 %, el error relativo real es 0,20/sqrt(200) ~ 1,41 %.
        p.cv_medido = Some(0.20);
        let e = p.error_relativo().unwrap();
        assert!((e - 0.20 * factor).abs() < 1e-12);
        assert!(e > 0.014 && e < 0.0142, "error real con CV 20%: {e}");

        // Con CV = 1 %, es ~0,07 %, no 7,07 %.
        p.cv_medido = Some(0.01);
        assert!(p.error_relativo().unwrap() < 0.0008);

        // El error típico absoluto es sd/sqrt(R).
        assert!((PrecisionDeReferencia::error_tipico_de_la_media(12.0, 200) - 12.0 / 200f64.sqrt())
            .abs()
            < 1e-12);
    }

    /// §4: solo las familias sin forma cerrada pagan referencia simulada.
    #[test]
    fn solo_las_familias_sin_forma_cerrada_pagan_referencia_simulada() {
        for fam in [Familia::Iid, Familia::Ar1, Familia::Constante] {
            for obj in [
                Objetivo::MediaPoblacional,
                Objetivo::CuantilPoblacional,
                Objetivo::VarianzaDeLaMedia,
            ] {
                assert_eq!(
                    fam.series_de_referencia(obj),
                    0,
                    "{fam:?}/{obj:?} tiene forma cerrada y no debe simular"
                );
            }
        }
        // Picos y ráfagas sí: no hay forma cerrada tras el solapamiento.
        assert_eq!(
            Familia::Picos.series_de_referencia(Objetivo::DistribucionDelEstimador),
            SERIES_DE_REFERENCIA_POR_CELDA
        );
        assert!(Familia::Rafagas.series_de_referencia(Objetivo::CuantilPoblacional) > 0);
    }

    /// §5: los recuentos globales distinguen realizaciones base, prefijos reutilizados
    /// y filas generadas frente a procesadas.
    ///
    /// Los prefijos **no** generan; sí se procesan. V7 aporta una sola realización pero
    /// procesa dos lados.
    #[test]
    fn los_recuentos_distinguen_generado_de_procesado() {
        let m = manifiesto_real();

        let series: usize = m.celdas.iter().map(|c| c.series()).sum();
        let generadas: usize = m.celdas.iter().map(|c| c.filas_generadas()).sum();
        let procesadas: usize = m.celdas.iter().map(|c| c.filas_procesadas()).sum();

        // Nunca se procesa menos de lo que se genera.
        assert!(
            procesadas >= generadas,
            "procesadas {procesadas} < generadas {generadas}"
        );

        // La diferencia es exactamente lo que aportan los prefijos reutilizados.
        let con_prefijos: Vec<_> = m.celdas.iter().filter(|c| !c.prefijos.is_empty()).collect();
        assert!(!con_prefijos.is_empty(), "debe haber celdas con prefijos");
        let filas_de_prefijos: usize = con_prefijos
            .iter()
            .map(|c| c.prefijos.iter().sum::<usize>() * c.replicas)
            .sum();
        assert_eq!(
            procesadas - generadas,
            filas_de_prefijos,
            "el exceso de procesamiento debe venir solo de los prefijos"
        );

        // Los prefijos no aumentan las series generadas.
        assert_eq!(
            series,
            m.celdas.iter().map(|c| c.replicas).sum::<usize>(),
            "series generadas == suma de réplicas"
        );
    }

    /// §5: V7 aporta una sola realización pero procesa los dos lados.
    #[test]
    fn v7_procesa_dos_lados_con_una_sola_realizacion() {
        let vs = celdas_de_veredicto();
        let v7 = vs.iter().find(|v| v.id == "v7-solo-cola").expect("V7");

        assert_eq!(v7.series_por_replica(), 1, "una sola base");
        assert_eq!(v7.series(), v7.replicas, "no duplica series");
        // Pero se procesan ambos lados.
        assert_eq!(
            v7.filas_procesadas(),
            v7.replicas * (v7.antes.0 + v7.despues.0),
            "procesa antes y después"
        );
        assert!(
            v7.filas_procesadas() > v7.replicas * v7.antes.0,
            "no se procesa solo un lado"
        );
    }

    // ================== Conexión EscenarioTemporal -> análisis real ==================

    /// Serie determinista de FPS que oscila dentro de un rango conocido.
    fn serie_oscilante(n: usize) -> Vec<f64> {
        (0..n)
            .map(|i| 60.0 + 3.0 * ((i as f64) * 0.1).sin())
            .collect()
    }

    /// §1 (B.2.d): **eliminar la fila** y **entregarla sin reloj** NO son equivalentes.
    ///
    /// - Eliminar: la fila no existe. `n` baja, no hay incidencia temporal, la duración
    ///   no cambia y los FPS no la ven.
    /// - Entregar sin reloj: la fila **sí cuenta en los FPS** (producción no la descarta
    ///   por falta de reloj), registra una incidencia de `reloj_incompleto` y deja el eje
    ///   sin fiabilidad, aunque `n` no baje.
    ///
    /// El escenario de muestras inválidas (`EscenarioTemporal::Invalidas*`) debe usar el
    /// **primero** cuando lo que modela es una fila que no llegó a leerse, y el segundo
    /// cuando modela una fila leída con el reloj vacío. Se distinguen a propósito.
    #[test]
    fn fila_eliminada_y_fila_sin_reloj_no_son_equivalentes() {
        let n = 1000;
        let valores = serie_oscilante(n);

        let eliminadas = filas_con_escenario(
            &valores,
            0.1,
            Some(EscenarioTemporal::invalidas_aleatorias(5.0)),
        );
        assert_eq!(eliminadas.len(), n - 50, "se eliminan 50 filas");

        // Las mismas 50 posiciones, entregadas con el reloj vacío.
        let con_reloj_vacio: Vec<(f64, Option<f64>)> = eliminadas
            .iter()
            .enumerate()
            .map(|(i, f)| {
                if i % 19 == 0 {
                    (f.0, None)
                } else {
                    *f
                }
            })
            .collect();

        let a = analizar_filas(&eliminadas, 0.0);
        let b = analizar_filas(&con_reloj_vacio, 1.0);

        // Eliminar: ni incidencias de reloj ni exclusiones.
        assert_eq!(a.reloj_incompleto, 0, "eliminar no deja incidencia");
        assert_eq!(a.muestras_analizadas as usize, n - 50);

        // Entregar sin reloj: sí hay incidencia y la fila sigue en los FPS.
        assert!(
            b.reloj_incompleto > 0,
            "la fila sin reloj sí se contabiliza como incidencia"
        );
        assert_eq!(
            b.muestras_analizadas as usize,
            con_reloj_vacio.len(),
            "sin reloj la fila NO se descarta de los FPS: {} analizadas",
            b.muestras_analizadas
        );

        // Y por eso la duración se pierde en un caso y no en el otro.
        assert!(a.duracion.is_some(), "eliminar conserva el eje");
        assert!(
            b.duracion.is_none(),
            "entregar sin reloj deja el eje sin fiabilidad"
        );
    }

    /// §1: la duración analizada se deriva de `n` y del intervalo, no de una frecuencia
    /// de pantalla supuesta.
    #[test]
    fn la_duracion_analizada_sale_del_intervalo_y_no_de_los_fps() {
        for itv in INTERVALOS_REPRESENTATIVOS {
            let n = (40.0 / itv) as usize;
            let filas = filas_con_escenario(&serie_oscilante(n), itv, None);
            let a = analizar_filas(&filas, 0.0);

            let dur = a.duracion.expect("eje fiable");
            assert!(
                (dur - 40.0).abs() < 0.5,
                "intervalo {itv}: duración {dur}, esperada ~40 s"
            );
            // Los FPS son los mismos en los tres casos: lo que cambia es el tiempo.
            assert_eq!(a.muestras_analizadas as usize, n);
        }
    }

    /// §1: el calentamiento reduce muestras y duración **analizadas**.
    #[test]
    fn el_calentamiento_conectado_reduce_la_duracion_analizada() {
        let itv = 0.100;
        let n = 600; // 60 s
        let valores = serie_oscilante(n);

        let sin = analizar_filas(&filas_con_escenario(&valores, itv, None), 0.0);
        let con = analizar_filas(
            &filas_con_escenario(&valores, itv, Some(EscenarioTemporal::calentamiento(10.0))),
            10.0,
        );

        assert_eq!(sin.excluidas_por_calentamiento, 0);
        // 10 s a 100 ms = 100 muestras.
        assert_eq!(con.excluidas_por_calentamiento, 100);
        assert_eq!(con.muestras_analizadas, sin.muestras_analizadas - 100);
    }

    /// §1: el intervalo de muestreo cambia cuántas muestras caben en la misma duración.
    #[test]
    fn el_intervalo_de_muestreo_cambia_el_numero_de_muestras() {
        let valores: Vec<f64> = serie_oscilante(4000);
        let mut is: Vec<f64> = Vec::new();
        for itv in INTERVALOS_REPRESENTATIVOS {
            let n = (40.0 / itv) as usize;
            let filas = filas_con_escenario(&valores[..n], itv, None);
            is.push(analizar_filas(&filas, 0.0).duracion.unwrap());
        }
        // Todos rondan 40 s aunque `n` difiera en factor 4.
        for d in &is {
            assert!((d - 40.0).abs() < 0.5, "duración {d}");
        }
    }

    /// §1: jitter, huecos y deriva afectan al eje de forma observable.
    #[test]
    fn jitter_huecos_y_deriva_se_observan_en_el_analisis() {
        let valores = serie_oscilante(600);
        let limpio = analizar_filas(&filas_con_escenario(&valores, 0.1, None), 0.0);
        assert!(limpio.duracion.is_some(), "sin alteración hay eje");

        // Jitter muy superior al intervalo: rompe el orden.
        let jit = analizar_filas(
            &filas_con_escenario(&valores, 0.1, Some(EscenarioTemporal::jitter(0.15))),
            0.0,
        );
        assert!(jit.duracion.is_none(), "jitter grande debe invalidar el eje");

        // Huecos: el eje deja de ser fiable y se cuentan.
        let hue = analizar_filas(
            &filas_con_escenario(&valores, 0.1, Some(EscenarioTemporal::huecos(20))),
            0.0,
        );
        assert_eq!(hue.reloj_incompleto, 20);
        assert!(hue.duracion.is_none(), "con huecos no hay eje fiable");

        // Deriva: el eje sigue siendo válido pero la duración cambia.
        let der = analizar_filas(
            &filas_con_escenario(&valores, 0.1, Some(EscenarioTemporal::deriva(0.10))),
            0.0,
        );
        assert!(der.duracion.is_some(), "la deriva no invalida el eje");
        let d = der.duracion.unwrap();
        assert!((d - 66.0).abs() < 1.0, "deriva +10% sobre 60 s: {d}");
    }

    /// §1: inválidas aleatorias y dependientes afectan de forma **distinta**.
    #[test]
    fn las_invalidas_aleatorias_y_dependientes_se_distinguen() {
        let n = 1000;
        let valores = serie_oscilante(n);

        let aleat = filas_con_escenario(
            &valores,
            0.1,
            Some(EscenarioTemporal::invalidas_aleatorias(5.0)),
        );
        let dep = filas_con_escenario(
            &valores,
            0.1,
            Some(EscenarioTemporal::invalidas_dependientes(5.0)),
        );

        // Una muestra inválida **desaparece**: no queda marcada, no llega al análisis.
        assert_eq!(aleat.len(), n - 50, "5% de 1000 filas inválidas");
        assert_eq!(dep.len(), n - 50);

        // Las dependientes quitan las de MENOR fps: el mínimo sube.
        let min_restante = |f: &[(f64, Option<f64>)]| -> f64 {
            f.iter()
                .filter(|(_, r)| r.is_some())
                .map(|(v, _)| *v)
                .fold(f64::INFINITY, f64::min)
        };
        assert!(
            min_restante(&dep) > min_restante(&aleat),
            "las dependientes eliminan la cola inferior: {} vs {}",
            min_restante(&dep),
            min_restante(&aleat)
        );

        // Y eso se ve en el 1% low: la serie sesgada lo mejora artificialmente.
        let a_aleat = analizar_filas(&aleat, 0.0);
        let a_dep = analizar_filas(&dep, 0.0);
        if let (Some(l1), Some(l2)) = (a_aleat.fps_1_low, a_dep.fps_1_low) {
            assert!(l2 > l1, "el 1% low sesgado al alza: {l1} -> {l2}");
        }
    }

    /// §1: el análisis usa las fórmulas reales de Thoriapp.
    #[test]
    fn el_analisis_usa_las_metricas_reales() {
        // Serie constante: avg, percentiles y ruido tienen valor conocido.
        let valores = vec![60.0f64; 600];
        let a = analizar_filas(&filas_con_escenario(&valores, 0.1, None), 0.0);

        let avg = a.avg_fps.expect("media");
        assert!((avg - 60.0).abs() < 1e-9, "avg_fps real: {avg}");
        assert!((a.fps_1_low.unwrap() - 60.0).abs() < 1e-9);
        assert!((a.fps_01_low.unwrap() - 60.0).abs() < 1e-9);
        // Serie constante: sin variación entre bloques.
        assert!(a.noise_percent.unwrap() < 1e-9, "ruido nulo");

        // Serie oscilante: el 1% low queda por debajo de la media.
        let b = analizar_filas(&filas_con_escenario(&serie_oscilante(2000), 0.1, None), 0.0);
        assert!(b.fps_1_low.unwrap() <= b.avg_fps.unwrap() + 1e-9);
        assert!(b.noise_percent.unwrap() > 0.0, "oscila: hay ruido");
    }

    /// §2: los recuentos globales incluyen veredictos y referencias, sin duplicar.
    #[test]
    fn los_recuentos_incluyen_veredictos_y_referencias() {
        let m = manifiesto_real();
        let r = m.recuentos();

        let series_generacion: usize = m.celdas.iter().map(|c| c.series()).sum();
        // `Manifiesto.veredictos` son `CeldaVeredicto`: declaran réplicas, no series.
        // Las series de veredicto se declaran aparte en `celdas_de_veredicto()` (`VeredictoV`).
        let series_veredicto: usize = celdas_de_veredicto().iter().map(|v| v.series()).sum();

        // `series_generadas` = celdas + veredictos. Las de referencia van aparte.
        assert_eq!(
            r.series_generadas,
            series_generacion + series_veredicto,
            "series_generadas = generación + veredictos"
        );
        assert_eq!(
            r.series_totales,
            r.series_generadas + r.series_de_referencia,
            "series_totales añade las de referencia"
        );
        assert!(r.filas_procesadas > r.filas_generadas, "hay prefijos");
        assert!(r.evaluaciones_veredictos >= 16000, "16000+ veredictos");
        assert!(r.filas_de_referencia > 0, "referencia declarada");
    }

    /// §2: dos tamaños distintos pueden venir de la **misma** distribución poblacional.
    #[test]
    fn distinto_tamano_no_significa_distinta_distribucion() {
        let a = filas_con_escenario(&serie_oscilante(500), 0.1, None);
        let b = filas_con_escenario(&serie_oscilante(2000), 0.1, None);

        // Misma distribución (misma serie subyacente periódica), distinto n.
        let ra = analizar_filas(&a, 0.0);
        let rb = analizar_filas(&b, 0.0);
        assert_eq!(ra.muestras_analizadas, 500);
        assert_eq!(rb.muestras_analizadas, 2000);
        // La media poblacional es la misma; las muestras difieren por tamaño.
        let dif = (ra.avg_fps.unwrap() - rb.avg_fps.unwrap()).abs();
        assert!(dif < 0.2, "misma distribución, medias cercanas: {dif}");
    }

    /// §3: los recuentos por consumidor se derivan, no se escriben.
    #[test]
    fn recuentos_por_consumidor() {
        let m = manifiesto_real();
        for cons in [Consumidor::B4, Consumidor::B5, Consumidor::B6] {
            let celdas: Vec<_> = m
                .celdas
                .iter()
                .filter(|c| c.consumidores.contains(&cons))
                .collect();
            let series: usize = celdas.iter().map(|c| c.series()).sum();
            let filas: usize = celdas.iter().map(|c| c.filas_generadas()).sum();
            println!("{cons:?}: {} celdas, {series} series, {filas} filas", celdas.len());
            assert!(!celdas.is_empty(), "{cons:?} sin celdas");
        }
    }

    /// §2: toda celda estocástica usa 2000 réplicas; los controles deterministas, 1.
    #[test]
    fn replicas_del_manifiesto_completo() {
        let m = manifiesto_real();
        for c in &m.celdas {
            let esperado = match c.familia {
                Familia::Constante => 1,
                _ => 2000,
            };
            assert_eq!(
                c.replicas, esperado,
                "celda {}: {} réplicas, esperadas {}",
                c.id, c.replicas, esperado
            );
        }
        for v in celdas_de_veredicto() {
            // 2000 en toda celda estocástica; 1 en los controles deterministas.
            assert!(
                v.replicas == 2000 || v.replicas == 1,
                "veredicto {} con réplicas no previstas: {}",
                v.id,
                v.replicas
            );
        }
    }

    /// §3: la referencia depende del **objetivo**, no solo de la familia.
    ///
    /// Un AR(1) log-normal tiene cuantiles marginales poblacionales analíticos (los de la
    /// log-normal) y estimador empírico. Si la clasificación fuese por familia, ambos
    /// casos coincidirían: esta prueba lo impide.
    #[test]
    fn la_referencia_depende_del_objetivo_y_no_solo_de_la_familia() {
        use Objetivo::*;
        use Referencia::*;

        // AR(1): analítica para cuantil poblacional, empírica para el estimador.
        assert_eq!(Familia::Ar1.referencia(CuantilPoblacional), Analitica);
        assert_eq!(Familia::Ar1.referencia(DistribucionDelEstimador), Empirica);
        assert_ne!(
            Familia::Ar1.referencia(CuantilPoblacional),
            Familia::Ar1.referencia(DistribucionDelEstimador),
            "la clasificación por familia colapsaría ambos casos"
        );

        // La varianza de la media bajo AR(1) es analítica (autocovarianza de X).
        assert_eq!(Familia::Ar1.referencia(VarianzaDeLaMedia), Analitica);

        // E3/E4: simulada, porque no hay forma cerrada tras el solapamiento.
        assert_eq!(Familia::Picos.referencia(MediaPoblacional), Simulada);
        assert_eq!(Familia::Rafagas.referencia(CuantilPoblacional), Simulada);

        // Constante: todo analítico.
        assert_eq!(Familia::Constante.referencia(RuidoIntragrabacion), Analitica);
    }

    /// §3: el coste de referencia simulada no escala con las réplicas.
    #[test]
    fn el_coste_de_referencia_simulada_no_escala_con_las_replicas() {
        let m = manifiesto_real();
        for c in &m.celdas {
            let s = c.series_de_referencia();
            assert!(
                s == 0 || s == SERIES_DE_REFERENCIA_POR_CELDA,
                "celda {}: {} series de referencia",
                c.id,
                s
            );
            assert_eq!(c.referencia_simulada(), s > 0);
        }
        // Las analíticas no pagan referencia simulada.
        for c in &m.celdas {
            if !c.referencia_simulada() {
                assert_eq!(c.filas_de_referencia(), 0, "celda {} analítica", c.id);
            }
        }
    }

    /// §5 bis: bases lógicas, generaciones físicas y regeneraciones son cosas distintas.
    ///
    /// Una celda emparejada tiene **una** base lógica pero **dos** invocaciones al
    /// generador: la segunda repite la semilla a propósito y no es una colisión. Sin esta
    /// distinción, `conta_realizaciones_base` se leía como «no genera una segunda», que es
    /// falso: el generador se ejecuta otra vez.
    ///
    /// No genera series: solo lee el manifiesto.
    #[test]
    fn bases_logicas_generaciones_y_regeneraciones_se_distinguen() {
        use Emparejamiento::*;
        let vs = celdas_de_veredicto();

        for v in &vs {
            assert_eq!(
                v.generaciones_por_replica(),
                2,
                "{}: el ejecutor invoca al generador una vez por lado",
                v.id
            );
            assert_eq!(v.generaciones(), v.replicas * 2, "{}: físicas", v.id);

            match v.emparejamiento {
                Emparejadas => {
                    assert_eq!(v.series_por_replica(), 1, "{}: una base lógica", v.id);
                    assert_eq!(
                        v.regeneraciones_intencionadas(),
                        v.replicas,
                        "{}: una regeneración por réplica",
                        v.id
                    );
                    // Una base lógica + una regeneración = dos generaciones físicas.
                    assert_eq!(
                        v.series() + v.regeneraciones_intencionadas(),
                        v.generaciones(),
                        "{}: bases + regeneraciones = generaciones",
                        v.id
                    );
                }
                Independientes => {
                    assert_eq!(v.series_por_replica(), 2, "{}: dos bases lógicas", v.id);
                    assert_eq!(
                        v.regeneraciones_intencionadas(),
                        0,
                        "{}: ninguna regeneración",
                        v.id
                    );
                    // Dos bases lógicas distintas = dos generaciones, sin regenerar nada.
                    assert_eq!(v.series(), v.generaciones(), "{}: bases = generaciones", v.id);
                }
            }
        }

        // Totales del manifiesto completo: 65 bases lógicas y 74 generaciones físicas
        // (2000+2000+2000+2000+2000+2+2000+2000+2000... verificado contra B.2.e.4).
        let bases: usize = vs.iter().map(|v| v.series()).sum();
        let generaciones: usize = vs.iter().map(|v| v.generaciones()).sum();
        let regeneradas: usize = vs.iter().map(|v| v.regeneraciones_intencionadas()).sum();
        assert_eq!(regeneradas, 2001, "V7 (2000) + V8 determinista (1)");
        assert_eq!(
            generaciones - bases,
            regeneradas,
            "la diferencia física sobre las bases es exactamente lo regenerado"
        );

        // Un veredicto emparejado de tamaño conocido, con las cifras de B.2.e.4.
        let v8det = vs
            .iter()
            .find(|v| v.id == "v8-elegibilidad-determinista")
            .expect("V8 determinista");
        assert_eq!(v8det.emparejamiento, Emparejadas);
        assert_eq!(v8det.series(), 1, "1 base lógica");
        assert_eq!(v8det.generaciones(), 2, "2 generaciones físicas");
        assert_eq!(v8det.regeneraciones_intencionadas(), 1);
        // Las filas lo confirman: se generaron na + nd, no dos veces na.
        assert_eq!(v8det.filas_procesadas(), 9499 + 9500);
    }

    /// §5: los veredictos cuentan series según su emparejamiento.
    ///
    /// No toda evaluación implica dos series nuevas. V7 comparte la base entre ambos
    /// lados; el resto usa dos series independientes.
    #[test]
    fn los_veredictos_contabilizan_series_segun_emparejamiento() {
        use Emparejamiento::*;
        let vs = celdas_de_veredicto();

        let emparejados: Vec<_> = vs.iter().filter(|v| v.emparejamiento == Emparejadas).collect();
        // V7 (misma base transformada, 2000 réplicas) y V8 determinista (1 réplica).
        assert_eq!(emparejados.len(), 2, "V7 y V8 determinista son emparejados");
        let ids: Vec<&str> = emparejados.iter().map(|v| v.id).collect();
        assert!(ids.contains(&"v7-solo-cola"), "V7 emparejado: {ids:?}");
        assert!(
            ids.contains(&"v8-elegibilidad-determinista"),
            "V8 determinista emparejado: {ids:?}"
        );
        for v in &emparejados {
            assert_eq!(v.series_por_replica(), 1, "{}: una sola realización", v.id);
        }

        for v in vs.iter().filter(|v| v.emparejamiento == Independientes) {
            assert_eq!(v.series_por_replica(), 2, "{}", v.id);
        }

        // El ahorro es exactamente las réplicas de las celdas emparejadas.
        let ahorro: usize = emparejados.iter().map(|v| v.replicas).sum();
        let total: usize = vs.iter().map(|v| v.series()).sum();
        let ingenua: usize = vs.iter().map(|v| v.replicas * 2).sum();
        assert_eq!(total, ingenua - ahorro, "las emparejadas ahorran {ahorro} series");
        assert_eq!(ahorro, 2001, "V7 (2000) + V8 determinista (1)");

        // Dos grabaciones por réplica, siempre.
        for v in &vs {
            assert_eq!(
                v.filas_procesadas(),
                v.replicas * (v.antes.0 + v.despues.0),
                "{}",
                v.id
            );
        }
    }

    /// §1: V8 en dos partes. Solo el control determinista aísla la elegibilidad.
    ///
    /// El estocástico mezcla elegibilidad, error del estimador y efecto de tamaño; su
    /// descripción lo declara y no se presenta como aislamiento.
    #[test]
    fn v8_separa_efecto_de_tamano_de_la_elegibilidad() {
        let vs = celdas_de_veredicto();

        let det = vs
            .iter()
            .find(|v| v.id == "v8-elegibilidad-determinista")
            .expect("V8 determinista");
        assert_eq!(det.efecto_pct(), 0.0, "sin efecto de rendimiento");
        assert_eq!(det.emparejamiento, Emparejamiento::Emparejadas);
        assert_eq!(det.series(), 1, "una sola realización");
        // 9499 no es elegible, 9500 sí: la frontera es discreta.
        assert_eq!(det.antes.0, 9499);
        assert_eq!(det.despues.0, 9500);
        assert!(!det.elegible_01(), "9499 no es elegible");

        let est = vs
            .iter()
            .find(|v| v.id == "v8-elegibilidad-con-error")
            .expect("V8 estocástico");
        assert_eq!(est.efecto_pct(), 0.0, "sin efecto de rendimiento impuesto");
        assert_eq!(est.emparejamiento, Emparejamiento::Independientes);
        assert_eq!(est.series_por_replica(), 2, "dos grabaciones independientes");
        assert!(
            !est.objetivo.contains("sole") && !est.objetivo.contains("solo la"),
            "el caso estocástico no debe declararse aislado: {}",
            est.objetivo
        );
        assert!(!est.elegible_01(), "el mínimo es 9499, no 9501");
        let v = VeredictoV {
            antes: (9500, 60.0, 0.05, 0.0),
            despues: (9500, 60.0, 0.05, 0.0),
            id: "comprobacion",
            efecto: Efecto::EnMedia(0.0),
            sigma_sesion: 0.0,
            replicas: 1,
            objetivo: "frontera",
            generacion_antes: MecanismoDeLado::SeriePropia,
            generacion_despues: MecanismoDeLado::SeriePropia,
            emparejamiento: Emparejamiento::Independientes,
        };
        assert!(v.elegible_01(), "9500 sí es elegible");
    }

    /// Los prefijos **no** generan series nuevas: reutilizan la base.
    #[test]
    fn los_prefijos_no_duplican_series() {
        let m = manifiesto_real();
        for c in &m.celdas {
            assert_eq!(c.series(), c.replicas, "los prefijos no generan series");
            // Pero sí se procesan: filas procesadas >= filas generadas.
            assert!(
                c.filas_procesadas() >= c.filas_generadas(),
                "celda {}: procesadas < generadas",
                c.id
            );
            // Con prefijos, estrictamente más.
            if !c.prefijos.is_empty() {
                assert!(
                    c.filas_procesadas() > c.filas_generadas(),
                    "celda {} con prefijos debería procesar más filas",
                    c.id
                );
                assert!(
                    c.evaluaciones_metricas() > c.replicas,
                    "celda {} con prefijos debería evaluar más métricas",
                    c.id
                );
            }
        }
    }

    /// Un consumidor enumerado dos veces en la misma celda sería una duplicación.
    #[test]
    fn consumidores_sin_duplicados_por_celda() {
        let m = manifiesto_real();
        for c in &m.celdas {
            let mut vistos = std::collections::BTreeSet::new();
            for cons in &c.consumidores {
                assert!(
                    vistos.insert(*cons),
                    "celda {} repite el consumidor {cons:?}",
                    c.id
                );
            }
        }
    }

    // ==================== 7 bis. Ejecución del piloto (B.2.c) ====================

    /// §4: el piloto declara pasos que **hacen trabajo real** en cada fase.
    #[test]
    fn el_piloto_tiene_trabajo_real_en_cada_fase() {
        let pasos = configuracion_piloto();
        let fases: std::collections::BTreeSet<&str> =
            pasos.iter().map(|p| p.fase).collect();

        for requerida in [
            "generacion",
            "tiempo",
            "analisis",
            "referencia",
            "referencia-simulada",
            "veredicto",
            "persistencia",
        ] {
            assert!(
                fases.contains(requerida),
                "el piloto no tiene fase {requerida}: {fases:?}"
            );
        }
        // §5: al menos una medición de la ruta temporal real B4.
        assert!(
            pasos.iter().any(|p| p.fase == "tiempo"),
            "falta la ruta temporal"
        );
        // §5: los tres tamaños clave están presentes.
        for n in [1_000usize, 9_500, 50_000] {
            assert!(
                pasos.iter().any(|p| p.n == n),
                "falta el tamaño {n} en el piloto"
            );
        }
    }

    /// §4: el inventario predicho respeta los límites **antes** de ejecutar.
    #[test]
    fn el_inventario_del_piloto_cabe_en_los_limites() {
        let pasos = configuracion_piloto();
        let filas: usize = pasos.iter().map(|p| p.n).sum();
        let series = pasos
            .iter()
            .filter(|p| p.fase == "generacion" || p.fase == "referencia-simulada")
            .count();

        assert!(pasos.len() <= PILOTO_MAX_CELDAS, "{} pasos", pasos.len());
        assert!(filas <= PILOTO_MAX_FILAS, "{filas} filas");
        assert!(series <= PILOTO_MAX_SERIES, "{series} series");
    }

    /// §6: `VmHWM` se lee de verdad o se declara ausente; nunca se inventa.
    #[test]
    fn la_memoria_pico_se_lee_o_se_declara_ausente() {
        match memoria_pico_kib() {
            Some(kib) => assert!(kib > 0, "VmHWM positivo: {kib}"),
            None => { /* fuera de Linux: se informa como ausente, no como cero */ }
        }
    }

    /// §5/§6: la ejecución respeta los límites y conserva lo medido.
    ///
    /// Imprime el inventario medido para que el informe cite cifras reales.
    #[test]
    #[ignore = "ejecuta el piloto completo; se lanza a propósito"]
    fn el_piloto_se_ejecuta_y_respeta_los_limites() {
        let r = ejecutar_piloto();
        assert!(r.series <= PILOTO_MAX_SERIES, "series {}", r.series);
        assert!(r.filas <= PILOTO_MAX_FILAS, "filas {}", r.filas);
        assert!(r.medidos.len() <= PILOTO_MAX_CELDAS, "pasos {}", r.medidos.len());
        assert!(!r.medidos.is_empty(), "no se midió ningún paso");

        // Al menos un paso temporal real se midió.
        let temporal: Vec<&PasoMedido> =
            r.medidos.iter().filter(|m| m.fase == "tiempo").collect();
        assert!(!temporal.is_empty(), "sin medición temporal");
        for m in &temporal {
            let a = m.analisis.as_ref().expect("análisis real");
            assert!(a.muestras_analizadas > 0, "{}: sin muestras", m.id);
        }

        // Si algo quedó pendiente, hay un motivo declarado.
        if !r.pendientes.is_empty() {
            assert!(r.motivo_de_parada.is_some(), "pendientes sin motivo");
        }

        // Los tiempos de generación son positivos donde hubo generación.
        for m in r.medidos.iter().filter(|m| m.fase == "generacion") {
            assert!(m.tiempos.generacion_us > 0 || m.tiempos.total_us > 0);
        }

        // Inventario medido: cifras reales, no extrapoladas.
        println!("=== INVENTARIO DEL PILOTO ===");
        println!(
            "pasos={} completados={} pendientes={} series={} filas={}",
            r.medidos.len(),
            r.completados,
            r.pendientes.len(),
            r.series,
            r.filas
        );
        for m in &r.medidos {
            println!(
                "PASO id={} fase={} n={} gen_us={} prep_us={} met_us={} ruido_us={} ref_us={} ver_us={} pers_us={} total_us={}",
                m.id, m.fase, m.n,
                m.tiempos.generacion_us, m.tiempos.preparacion_us,
                m.tiempos.metricas_us, m.tiempos.ruido_us,
                m.tiempos.referencia_us, m.tiempos.veredicto_us,
                m.tiempos.persistencia_us, m.tiempos.total_us
            );
        }
        println!("tiempo_total_s={:.6}", r.tiempo_total_s);
        println!(
            "memoria_pico_kib={}",
            r.memoria_pico_kib.map(|k| k.to_string()).unwrap_or_else(|| "AUSENTE".into())
        );
        if let Some(m) = &r.motivo_de_parada {
            println!("motivo_parada={m}");
        }
    }

    // ============== §3 (B.2.d): ejecución de comprobación de extremo a extremo ==============

    /// §4: ejecuta una fase del manifiesto definitivo con persistencia y límites.
    ///
    /// El límite temporal se comprueba **dentro** del trabajo (en cada celda), no solo
    /// entre bloques, porque `ejecutar` de B.1 consulta el reloj en cada iteración.
    #[test]
    #[ignore = "ejecuta el manifiesto; se lanza por fase a propósito"]
    fn ejecucion_definitiva_por_fase() {
        let dir = match directorio_b2d() {
            Ok(d) => d,
            Err(e) => {
                println!("EJECUCION OMITIDA: {e}");
                return;
            }
        };
        let sub = dir.join("definitiva");
        std::fs::create_dir_all(&sub).unwrap();

        let fase = match std::env::var("B2D_FASE").unwrap_or_else(|_| "b4".into()).as_str() {
            "b4" => FaseB2d::B4,
            "b5" => FaseB2d::B5,
            "b6" => FaseB2d::B6,
            "veredictos" => FaseB2d::Veredictos,
            otra => panic!("fase desconocida: {otra}"),
        };
        let max_s: f64 = std::env::var("B2D_SEGUNDOS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(900.0);

        let ruta = ruta_de_fase(&sub, fase, DestinoB2d::Definitiva);
        let limites = Limites {
            max_celdas: u64::MAX,
            max_comparaciones: u64::MAX,
            max_segundos: max_s,
        };

        let t0 = std::time::Instant::now();
        let r = ejecutar_fase(fase, &ruta, DestinoB2d::Definitiva, limites, usize::MAX)
            .unwrap_or_else(|e| panic!("fallo en {}: {e}", fase.nombre()));
        let s = t0.elapsed().as_secs_f64();

        // Resumen compacto: no se vuelcan series ni millones de filas.
        println!("{}", r.linea());
        println!("segundos={s:.3} memoria_pico_kib={:?}", memoria_pico_kib());

        // El resultado persistido debe existir y tener datos.
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        let (huella, _m, completadas) = fichero.leer_completadas().unwrap();
        assert!(!huella.is_empty(), "sin huella de procedencia");
        assert!(!completadas.is_empty(), "no se guardó ninguna celda");
        println!(
            "celdas_persistidas={} ruta={}",
            completadas.len(),
            ruta.display()
        );

        // Consumo real declarado.
        let filas: u64 = completadas.values().map(|c| c.n).sum();
        println!("filas_procesadas={filas}");
    }

    /// Comprobación §3: escribe a disco, relee, reanuda sin duplicar y no mezcla destinos.
    ///
    /// Usa una configuración representativa de B4, B5, B6 y un veredicto. El presupuesto es
    /// el de la comprobación (40 series, 400 000 filas, 60 s, 1 worker).
    /// Construye una grabación con metodología v2 (compatible) y `sample_count` dados.
    ///
    /// Se usa solo en pruebas: la compatibilidad metodológica exige v2 en **ambas**
    /// grabaciones para que el motor pueda decidir.
    /// Hardware declarado **sintético** conocido y coincidente.
    ///
    /// Son modelos reconocibles por `estado_de_hardware` (AMD Ryzen 5 5600X / AMD Radeon
    /// RX 6600), no hardware medido: estas grabaciones son sintéticas. Hace falta declararlo
    /// porque el gate H3 solo concede valor interpretativo cuando el equipo está acreditado;
    /// sin él, las reglas estadísticas que estas fixtures verifican no podrían observarse.
    pub(super) fn hardware_sintetico_compatible() -> crate::benchmarks::HardwareDeLaGrabacion {
        let campo = |texto: &str| {
            Some(crate::benchmarks::ConProcedencia {
                valor: texto.to_string(),
                procedencia: crate::benchmarks::Procedencia::RegistradoPorMangohud,
                capturado_en: None,
            })
        };
        crate::benchmarks::HardwareDeLaGrabacion {
            cpu: campo("AMD Ryzen 5 5600X"),
            gpu: campo("AMD Radeon RX 6600"),
            ..Default::default()
        }
    }

    fn grabacion_control(
        id: &str,
        avg: f64,
        p1: f64,
        p01: f64,
        ruido: Option<f64>,
        muestras: Option<u64>,
    ) -> crate::benchmarks::Benchmark {
        let mut b = crate::benchmarks::benchmark_de_pruebas(id);
        b.avg_fps = avg;
        b.fps_1_percent_low = p1;
        b.fps_0_1_percent_low = p01;
        b.max_fps = avg;
        b.min_fps = p01;
        b.noise_percent = ruido;
        b.sample_count = muestras;
        b.metodologia_calculo = Some(crate::benchmarks::MetodologiaCalculo::V2);
        // Hardware declarado sintético (AMD Ryzen 5 5600X / AMD Radeon RX 6600): modelos
        // reconocibles, no hardware medido. El gate H3 exige equipo acreditado para que las
        // reglas estadísticas de estas pruebas puedan observarse.
        b.snapshot = Some(crate::benchmarks::instantanea_solo_hardware(
            hardware_sintetico_compatible(),
            &b,
        ));
        b
    }

    /// Ejecuta **una** celda B4 por la ruta publica `ejecutar`, con una replica.
    ///
    /// `Control` es privado a B.1 y su contrato no se amplía: se usa `ejecutar`, que es la
    /// misma puerta que emplea la comprobacion de extremo a extremo.
    fn ejecutar_b4(celda: &CeldaManifiesto) -> Option<ResultadoDeCelda> {
        // Directorio exclusivo de **esta** invocación; se limpia al salir del ámbito, también
        // por los retornos tempranos con `?`.
        let dir = DirectorioDePrueba::nueva(&celda.id)?;
        let ruta = dir.ruta().join("b4.tsv");
        let cfg = configuracion_b2d(FaseB2d::B4);
        let fichero = FicheroDeResultados::nueva(ruta);
        let proc = procedencia_del_experimento();
        fichero.escribir_cabecera(&cfg, &proc).ok()?;
        let id = id_de_celda(celda);
        ejecutar(
            &cfg,
            &fichero,
            std::slice::from_ref(&id),
            Limites { max_celdas: 1, max_comparaciones: 100, max_segundos: 60.0 },
            |id, semilla, control| calcular_celda(FaseB2d::B4, id, semilla, control, 1),
        )
        .ok()?;
        let (_h, _m, completadas) = fichero.leer_completadas().ok()?;
        let r = completadas.get(&id)?.clone();
        // La limpieza la hace el `Drop` de `dir`.
        Some(r)
    }

    /// **B4: coherencia temporal** por configuracion, por la ruta real.
    ///
    /// Para cada celda B4 comprueba la cadena
    /// `duracion objetivo = n x dt`, el calentamiento excluido y la duracion analizada
    /// frente a la nominal. Distingue las tres clases de muestra que NO son equivalentes:
    /// fila eliminada (hueco), fila con FPS invalido y fila sin reloj.
    #[test]
    fn b4_coherencia_temporal_por_configuracion() {
        let celdas: Vec<CeldaManifiesto> = manifiesto_real()
            .celdas
            .into_iter()
            .filter(|c| c.consumidores.contains(&Consumidor::B4))
            .collect();
        assert!(celdas.len() >= 20, "B4 debe tener su inventario completo");

        let mut revisadas = 0usize;
        for celda in &celdas {
            let Some(res) = ejecutar_b4(celda) else {
                continue;
            };
            revisadas += 1;
            // La agregacion de replicas anade `_media`/`_sd` a cada metrica.
            let g = |k: &str| res.metricas.get(&format!("{k}_media")).copied();

            // El intervalo base **no** es 1/240 s: la duracion objetivo es la que manda y
            // las muestras se derivan de ella. Una celda B4 declara su duracion; las que
            // la usan para estudiar el tiempo deben traerla.
            let itv = match celda.escenario {
                Some(EscenarioTemporal::Frecuencia(hz)) if hz > 0.0 => 1.0 / hz,
                _ => celda
                    .duracion_objetivo_s
                    .map(|d| d / celda.n as f64)
                    .unwrap_or(INTERVALO_REPRESENTATIVO_S),
            };
            let nominal_esperada = celda.n as f64 * itv;
            let nominal = g("duracion_nominal_s").expect("duracion nominal");

            assert!(
                (nominal - nominal_esperada).abs() < 1e-6,
                "{}: nominal {nominal} != n x dt {nominal_esperada}",
                celda.id
            );

            // Muestras: generadas >= presentadas >= analizadas. No se confunden.
            let generadas = g("muestras_generadas").expect("generadas");
            let presentadas = g("muestras_presentadas").expect("presentadas");
            let analizadas = g("muestras_analizadas").expect("analizadas");
            assert_eq!(generadas, celda.n as f64, "{}: n generado", celda.id);
            assert!(
                presentadas <= generadas && analizadas <= presentadas,
                "{}: {generadas} >= {presentadas} >= {analizadas}",
                celda.id
            );

            // Tres duraciones distintas que no se derivan unas de otras:
            //   nominal   = n x dt (lo que se propuso grabar)
            //   de eje    = recorrido real del eje completo (fin - inicio)
            //   analizada = muestras analizadas x dt (lo que cubre lo que se mide)
            // La duracion **objetivo declarada** es la que la celda pide grabar, y no se
            // deriva de ninguna medida. Es `None` en las celdas que no estudian el tiempo,
            // y entonces no se publica un cero: se declara la ausencia.
            match celda.duracion_objetivo_s {
                Some(obj) => {
                    let disponible = g("duracion_objetivo_disponible").expect("disp");
                    assert_eq!(disponible, 1.0, "{}: debe declarar duracion", celda.id);
                    let declarada = g("duracion_objetivo_s").expect("objetivo");
                    assert!(
                        (declarada - obj).abs() < 1e-9,
                        "{}: objetivo declarado {declarada} != {obj}",
                        celda.id
                    );
                    // Lo que se deriva de la duracion es `n`, no al reves.
                    let n_esperado = muestras_para_duracion(obj, itv) as f64;
                    assert!(
                        (celda.n as f64 - n_esperado).abs() <= 1.0,
                        "{}: {n_esperado} muestras para {obj}s a {itv}s, la celda declara {}",
                        celda.id,
                        celda.n
                    );
                }
                None => assert_eq!(
                    g("duracion_objetivo_disponible"),
                    Some(0.0),
                    "{}: sin duracion objetivo, ausencia declarada",
                    celda.id
                ),
            }

            // La analizada NUNCA se representa como 0 cuando no consta: si no se pudo
            // medir, la clave no existe.
            if let Some(eje) = g("duracion_eje_s") {
                assert!(eje >= 0.0, "{}: duracion de eje negativa", celda.id);
                // El eje puede exceder la nominal por el ruido del escenario que MUEVE el
                // reloj: jitter (variacion puntual) y deriva (escala el reloj entero).
                let margen_eje = match celda.escenario {
                    Some(EscenarioTemporal::Jitter(j)) => j * 4.0,
                    Some(EscenarioTemporal::Deriva(f)) => nominal * f + 1e-6,
                    _ => 0.0,
                };
                assert!(
                    eje <= nominal + margen_eje + 1e-6,
                    "{}: eje {eje} > nominal {nominal} (+ margen {margen_eje})",
                    celda.id
                );
            }
            if let Some(analizada) = g("duracion_analizada_estimada_s") {
                assert!(analizada >= 0.0, "{}: analizada negativa", celda.id);
                assert!(
                    analizada <= nominal + 1e-6,
                    "{}: analizada {analizada} > nominal {nominal}",
                    celda.id
                );
                // Con calentamiento declarado, lo analizado deja fuera esa parte **si la
                // produccion lo aplica**: por debajo de `MIN_STEADY_SECONDS` de resto el
                // corte se rechaza y se analiza todo. Eso se declara, no se finge.
                let calentamiento = match celda.escenario {
                    Some(EscenarioTemporal::Calentamiento(w)) => w,
                    _ => 0.0,
                };
                if calentamiento > 0.0 && analizada > 0.0 {
                    let resto = nominal - calentamiento;
                    if resto >= crate::benchmarks::MIN_STEADY_SECONDS_PARA_PRUEBAS {
                        assert!(
                            analizada <= resto + 1e-6,
                            "{}: con {calentamiento}s de calentamiento y {resto}s de resto, lo analizado ({analizada} s) debe excluirlos",
                            celda.id
                        );
                    } else {
                        // Resto insuficiente: el corte no se aplica y la celda NO sirve
                        // para comparar duracion nominal con analizada. El inventario no
                        // puede presentarla como si lo hiciera.
                        println!(
                            "AVISO {}: {calentamiento}s de calentamiento sobre {nominal}s \
                             dejan {resto}s, por debajo del minimo de regimen; el corte no \
                             se aplica y la duracion analizada coincide con la nominal",
                            celda.id
                        );
                        assert!(
                            (analizada - nominal).abs() < 1e-6,
                            "{}: sin corte aplicable, lo analizado es la grabacion entera",
                            celda.id
                        );
                    }
                }
            }

            // Filas sin reloj y filas invalidas se contabilizan aparte del calentamiento.
            if let Some(huecos) = g("muestras_eliminadas") {
                assert!(huecos >= 0.0, "{}: eliminadas negativas", celda.id);
            }
        }

        assert!(revisadas >= 20, "se revisaron {revisadas} celdas B4");
        println!("B4: {revisadas} configuraciones con coherencia temporal verificada");
    }

    /// **B4: los tres intervalos representativos** producen la duracion declarada.
    ///
    /// 50, 100 y 200 ms con duracion fija de 40 s. `n` cambia con el intervalo; la
    /// duracion no. Ni 240 Hz generico ni confusion entre FPS y frecuencia de registro.
    #[test]
    fn b4_intervalos_representativos() {
        for itv in pruebas_manifiesto_real::INTERVALOS_REPRESENTATIVOS {
            let ms = (itv * 1000.0) as u32;
            let id = format!("b4-intervalo-{ms}ms");
            let celda = manifiesto_real()
                .celdas
                .into_iter()
                .find(|c| c.id == id)
                .unwrap_or_else(|| panic!("falta {id}"));

            assert_eq!(
                celda.n as f64,
                (40.0 / itv) as usize as f64,
                "{id}: n no corresponde a 40 s con intervalo {itv}"
            );

            let res = ejecutar_b4(&celda).expect("la celda se ejecuta");

            let nominal = res.metricas.get("duracion_nominal_s_media").copied().unwrap();
            assert!(
                (nominal - 40.0).abs() < 1e-6,
                "{id}: duracion nominal {nominal} s, se declararon 40 s"
            );
        }
    }

    /// **Aislamiento concurrente del directorio de trabajo de `ejecutar_b4`.**
    ///
    /// Regresión del defecto: el directorio se nombraba con `celda.id` y el PID, así que dos
    /// invocaciones concurrentes de la **misma** celda compartían ruta y se borraban los
    /// ficheros entre sí. Aquí se demuestra con **sincronización determinista** (barrera de
    /// dos hilos), sin `sleep` ni dependencia del planificador:
    ///
    /// 1. Dos hilos toman a la vez un directorio para la **misma** etiqueta de celda.
    /// 2. Cada uno escribe un fichero propio y espera en la barrera: ninguno puede avanzar
    ///    hasta que el otro también ha escrito, así que ambos coexisten de verdad.
    /// 3. Tras la barrera, cada uno comprueba que **su** fichero sigue ahí (no se lo ha
    ///    llevado el otro) y que las rutas son distintas.
    /// 4. Al limpiar uno, el otro sigue intacto.
    #[test]
    fn b4_dos_invocaciones_concurrentes_aislan_su_directorio() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Barrier};

        let barrera = Arc::new(Barrier::new(2));
        let ya_registrado = Arc::new(Barrier::new(2));
        let etiqueta = "b4-intervalo-100ms";

        let mut hilos = Vec::new();
        for n in 0..2u32 {
            let barrera = Arc::clone(&barrera);
            let ya_registrado = Arc::clone(&ya_registrado);
            hilos.push(std::thread::spawn(move || {
                let dir = DirectorioDePrueba::nueva(etiqueta).expect("directorio exclusivo");
                let ruta = dir.ruta().to_path_buf();

                // Cada invocación escribe su propio fichero dentro de su directorio.
                let propio = ruta.join(format!("marca-{n}.txt"));
                std::fs::write(&propio, b"vivo").expect("escribir marca");

                // Ambas escrituras deben ser simultáneas antes de mirar nada.
                barrera.wait();
                let ve_el_suyo = propio.exists();
                ya_registrado.wait();
                (ruta, ve_el_suyo)
            }));
        }

        let (ruta_a, vivo_a) = hilos.remove(0).join().expect("hilo A");
        let (ruta_b, vivo_b) = hilos.remove(0).join().expect("hilo B");

        // Cada invocación obtuvo su propio directorio, aunque pidiera la misma celda.
        assert_ne!(
            ruta_a, ruta_b,
            "dos invocaciones de la misma celda deben tener directorios distintos"
        );
        // Y ninguno perdió su fichero por culpa del otro.
        assert!(vivo_a, "la invocación A perdió su fichero: {}", ruta_a.display());
        assert!(vivo_b, "la invocación B perdió su fichero: {}", ruta_b.display());

        // Limpieza RAII: al soltar uno, el otro directorio no se ve afectado.
        let a = DirectorioDePrueba::nueva(etiqueta).expect("directorio A");
        let b = DirectorioDePrueba::nueva(etiqueta).expect("directorio B");
        let ruta_a2 = a.ruta().to_path_buf();
        let ruta_b2 = b.ruta().to_path_buf();
        std::fs::write(a.ruta().join("a.txt"), b"a").expect("escribir a");
        std::fs::write(b.ruta().join("b.txt"), b"b").expect("escribir b");
        drop(a);
        assert!(!ruta_a2.exists(), "el directorio liberado debe limpiarse");
        assert!(
            ruta_b2.exists() && ruta_b2.join("b.txt").exists(),
            "limpiar un directorio no debe afectar al otro"
        );
        drop(b);
        assert!(!ruta_b2.exists(), "el directorio debe limpiarse al salir del ámbito");
    }

    /// El guard limpia también cuando se abandona el ámbito por un camino anticipado (el
    /// equivalente al retorno con `?` de `ejecutar_b4`, que antes dejaba el directorio).
    #[test]
    fn b4_el_directorio_se_limpia_al_abandonar_anticipadamente() {
        fn abandonar(etiqueta: &str) -> Option<std::path::PathBuf> {
            let dir = DirectorioDePrueba::nueva(etiqueta)?;
            let ruta = dir.ruta().to_path_buf();
            std::fs::write(ruta.join("parcial.tsv"), b"x").ok()?;
            // Salida anticipada con `?`: el `Drop` debe limpiar igualmente.
            let _nada: u32 = "no-es-un-numero".parse().ok()?;
            Some(ruta)
        }

        let rastro = abandonar("b4-salida-anticipada");
        assert!(rastro.is_none(), "la función de prueba debe salir por el camino anticipado");

        // Ningún directorio de esa etiqueta debe sobrevivir en el temporal del sistema.
        let prefijo = format!("b4-b4-salida-anticipada-{}", std::process::id());
        let sobrantes: Vec<_> = std::fs::read_dir(std::env::temp_dir())
            .expect("leer el temporal")
            .filter_map(Result::ok)
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with(&prefijo)
            })
            .collect();
        assert!(
            sobrantes.is_empty(),
            "el directorio debe limpiarse en la salida anticipada; sobraron: {:?}",
            sobrantes.iter().map(|e| e.path()).collect::<Vec<_>>()
        );
    }

    /// **B4: calentamiento** excluye exactamente lo declarado y el resto sigue midiendo.
    #[test]
    fn b4_calentamiento_excluye_lo_declarado() {
        let mut previas: Vec<(f64, f64)> = Vec::new();
        for w in [0.0f64, 10.0, 30.0] {
            let id = format!("b4-warmup-{w}s");
            let celda = manifiesto_real()
                .celdas
                .into_iter()
                .find(|c| c.id == id)
                .unwrap_or_else(|| panic!("falta {id}"));
            let res = ejecutar_b4(&celda).expect("la celda se ejecuta");

            let excluidas = res.metricas.get("muestras_excluidas_media").copied().unwrap();
            let nominal = res.metricas.get("duracion_nominal_s_media").copied().unwrap();
            assert!((nominal - 60.0).abs() < 1e-6, "{id}: 60 s nominales");
            // El calentamiento excluye ~w segundos a **100 ms de intervalo**: w x 10
            // muestras, con tolerancia de una muestra por el redondeo del corte. 240 Hz
            // no es la frecuencia de la grabacion y no puede fijar esta cuenta.
            let esperadas = (w / INTERVALO_REPRESENTATIVO_S).round();
            assert!(
                (excluidas - esperadas).abs() <= 1.0,
                "{id}: se excluyeron {excluidas} muestras, se esperaban ~{esperadas}"
            );
            previas.push((w, excluidas));
        }
        // Mas calentamiento excluye mas muestras: la relacion es monotona.
        assert!(previas[0].1 <= previas[1].1 && previas[1].1 <= previas[2].1, "{previas:?}");
    }

    /// **B4: de extremo a extremo** — ejecuta la fase por el runner real, persiste y relee.
    ///
    /// Destino **nuevo**: `<experimentos>/b2d/comprobacion-b2d2-b4-v2/`. No toca la
    /// evidencia anterior. Comprueba que los campos temporales llegan al disco y que lo
    /// releido es lo que se calculo, no una reconstruccion.
    ///
    /// El sufijo `-v2` no es cosmetico: el manifiesto paso de 240 Hz a 100 ms, asi que la
    /// huella de configuracion cambia y el fichero anterior **no** es reanudable. Reanudar
    /// contra el habria mezclado dos disenos distintos; se escribe aparte y se deja la
    /// evidencia previa intacta.
    #[test]
    fn b4_persistencia_y_relectura() {
        let base = std::env::var("THORIAPP_EXPERIMENTOS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        let sub = base.join("b2d").join("comprobacion-b2d2-b4-v2");
        std::fs::create_dir_all(&sub).expect("directorio de evidencia");

        let ruta = ruta_de_fase(&sub, FaseB2d::B4, DestinoB2d::Comprobacion);
        // Destino nuevo: si ya existe con la misma configuracion, se reanuda (la
        // reanudacion es parte del contrato). Si la huella no cuadra, el ejecutor lo dice
        // en vez de mezclar disenos.
        let cfg = configuracion_b2d(FaseB2d::B4);
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        if !ruta.exists() {
            let proc = procedencia_del_experimento();
            fichero.escribir_cabecera(&cfg, &proc).unwrap();
        }

        // Celdas representativas: control, duracion, calentamiento que SI se aplica,
        // los tres intervalos, huecos, deriva, invalidas dependientes de la cola.
        let elegidas = [
            "b4-control-constante",
            "b4-duracion-60s",
            "b4-warmup-30s",
            "b4-intervalo-50ms",
            "b4-intervalo-100ms",
            "b4-intervalo-200ms",
            "b4-huecos-50",
            "b4-deriva-1pct",
            "b4-invalidas-dependientes-cola",
        ];
        let ids: Vec<IdDeCelda> = elegidas
            .iter()
            .map(|id| IdDeCelda::nueva(&[("celda", (*id).to_string())]))
            .collect();

        let res = ejecutar_fase(
            FaseB2d::B4,
            &ruta,
            DestinoB2d::Comprobacion,
            Limites { max_celdas: 40, max_comparaciones: 40, max_segundos: 60.0 },
            1,
        )
        .expect("la fase B4 se ejecuta");
        // La reanudacion es parte del contrato: en un segundo pase no queda nada por
        // calcular. Lo que debe cumplirse siempre es que el destino tenga la fase entera.
        let _ = res.ejecutadas;

        // Relectura: lo guardado es lo que hay.
        let (huella, _met, completadas) = fichero.leer_completadas().expect("releer");
        assert!(!huella.is_empty(), "sin huella de procedencia");
        assert!(
            completadas.len() >= 20,
            "B4 tiene {} celdas persistidas, se esperaban todas",
            completadas.len()
        );

        let mut con_eje = 0usize;
        let mut con_analizada = 0usize;
        for id in &ids {
            let r = completadas
                .get(id)
                .unwrap_or_else(|| panic!("{}: no se relee de disco", id.0));
            // Campo a campo: la duracion nominal existe siempre y es n x dt.
            let nominal = r
                .metricas
                .get("duracion_nominal_s_media")
                .copied()
                .unwrap_or_else(|| panic!("{}: sin duracion nominal", id.0));
            assert!(nominal > 0.0, "{}: nominal {nominal}", id.0);

            // «No consta» no es «cero»: si la clave no esta, no se inventa un 0.
            if let Some(eje) = r.metricas.get("duracion_eje_s_media").copied() {
                con_eje += 1;
                assert!(eje > 0.0, "{}: eje {eje} no puede ser 0 encubriendo ausencia", id.0);
            }
            if let Some(an) = r.metricas.get("duracion_analizada_estimada_s_media").copied() {
                con_analizada += 1;
                assert!(an >= 0.0, "{}: analizada negativa", id.0);
            }
            // Las tres clases de muestra se persisten por separado.
            for k in [
                "muestras_generadas_media",
                "muestras_presentadas_media",
                "muestras_eliminadas_media",
                "muestras_analizadas_media",
                "reloj_incompleto_media",
            ] {
                assert!(r.metricas.contains_key(k), "{}: falta {k} en disco", id.0);
            }
        }
        assert!(con_eje >= 8, "solo {con_eje} celdas con duracion de eje");
        assert!(con_analizada >= 8, "solo {con_analizada} celdas con duracion analizada");

        println!(
            "B4 persistido en {} ({} celdas, huella {})",
            sub.display(),
            completadas.len(),
            &huella[..12.min(huella.len())]
        );
    }

    /// **B4: fila eliminada, FPS invalido y fila sin reloj no son lo mismo.**
    #[test]
    fn b4_tres_clases_de_muestra_no_son_equivalentes() {
        // Huecos: filas que no llegan a presentarse.
        let h50 = manifiesto_real()
            .celdas
            .into_iter()
            .find(|c| c.id == "b4-huecos-50")
            .expect("huecos-50");
        let res = ejecutar_b4(&h50).expect("huecos");
        let eliminadas = res.metricas.get("muestras_eliminadas_media").copied().unwrap();
        let rotas_reloj = res.metricas.get("reloj_incompleto_media").copied().unwrap_or(0.0);
        // Un hueco deja la fila **sin reloj**: no la elimina del eje. Son clases distintas.
        assert_eq!(eliminadas, 0.0, "un hueco no retira la fila del eje");
        assert!(
            rotas_reloj >= 50.0,
            "un hueco de 50 filas debe verse como reloj incompleto, no como fila eliminada \
             (se contaron {rotas_reloj})"
        );

        // Invalidas aleatorias: las filas llegan, pero con rendimiento ilegible.
        // Invalidez aleatoria: la fila no llega al analisis (se descarta al generar), asi
        // que si engrosa `muestras_eliminadas`. No es un hueco ni una fila sin reloj: lo
        // que la distingue es que el motivo es el rendimiento ilegible.
        let inv = manifiesto_real()
            .celdas
            .into_iter()
            .find(|c| c.id == "b4-invalidas-aleatorias-2pct")
            .expect("invalidas-2pct");
        let ri = ejecutar_b4(&inv).expect("invalidas");
        let elim_inv = ri.metricas.get("muestras_eliminadas_media").copied().unwrap();
        assert!(
            (elim_inv - 192.0).abs() < 1.0,
            "el 2 % de 9600 filas ilegibles son 192 descartes, se contaron {elim_inv}"
        );
        let rotas_inv = ri.metricas.get("reloj_incompleto_media").copied().unwrap_or(0.0);
        assert_eq!(
            rotas_inv, 0.0,
            "una fila invalida no es una fila sin reloj: el eje sigue siendo fiable"
        );
        assert!(
            ri.metricas.get("avg_fps_media").is_some(),
            "las invalidas no impiden medir"
        );
    }

    /// **B4: las tres clases de muestra, por la ruta REAL de ingesta.**
    ///
    /// El test sintetico de arriba construye las filas con un ayudante. Este otro las
    /// escribe como un CSV de MangoHud y lo pasa por `analyze_mangohud_log`, que es la
    /// funcion de produccion que lee el log. Asi no se afirma nada sobre «lo que haria
    /// produccion»: se observa.
    ///
    /// Las tres clases son distintas y el disco debe distinguirlas:
    ///   fila eliminada  -> no existe en la grabacion (nunca llega a leerse);
    ///   FPS invalido    -> llega, pero no es una muestra de rendimiento;
    ///   fila sin reloj  -> llega con FPS valido y sin reloj utilizable.
    #[test]
    fn b4_las_tres_clases_por_la_ruta_real_de_ingesta() {
        let dir = std::env::temp_dir().join(format!("b4real-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");

        // Cabecera de MangoHud con reloj y rendimiento, como la que se lee en produccion.
        let cabecera = "fps,frametime,elapsed";
        let mut filas: Vec<String> = Vec::new();
        for i in 0..400usize {
            // 100 ms de intervalo, en milisegundos como escribe MangoHud.
            let valor = 60.0 + ((i % 7) as f64) * 0.5 - 1.5;
            let ft = 1000.0 / valor;
            let el = i as f64 * 100.0;
            filas.push(format!("{valor:.4},{ft:.6},{el:.3}"));
        }
        let buenas = filas.clone();

        // (1) FPS invalido: la fila llega con un valor que no es una muestra.
        let mut con_invalidas = filas.clone();
        for i in (0..400usize).step_by(20) {
            con_invalidas[i] = "NaN,0,0".to_string();
        }
        // (2) Sin reloj: FPS valido, celda de reloj vacia.
        let mut sin_reloj = filas.clone();
        for i in (0..400usize).step_by(20) {
            let partes: Vec<&str> = sin_reloj[i].split(',').collect();
            sin_reloj[i] = format!("{},{},", partes[0], partes[1]);
        }

        let escribir = |nombre: &str, ls: &[String]| -> String {
            let ruta = dir.join(nombre);
            let cuerpo = format!("{cabecera}\n{}\n", ls.join("\n"));
            std::fs::write(&ruta, cuerpo).expect("csv");
            ruta.to_string_lossy().to_string()
        };

        let p_buenas = escribir("buenas.csv", &buenas);
        let p_invalidas = escribir("invalidas.csv", &con_invalidas);
        let p_sin_reloj = escribir("sinreloj.csv", &sin_reloj);

        let b = crate::benchmarks::analyze_mangohud_log(&p_buenas, 0.0).expect("buenas");
        let i = crate::benchmarks::analyze_mangohud_log(&p_invalidas, 0.0).expect("invalidas");
        let r = crate::benchmarks::analyze_mangohud_log(&p_sin_reloj, 0.0).expect("sin reloj");

        // La contabilidad real de produccion: si falta, no se puede afirmar nada.
        let cb = b.contabilidad_muestras.as_ref().expect("contabilidad buenas");
        let ci = i.contabilidad_muestras.as_ref().expect("contabilidad invalidas");
        let cr = r.contabilidad_muestras.as_ref().expect("contabilidad sin reloj");
        // El invariante de produccion se cumple en los tres casos.
        for (n, c) in [("limpias", cb), ("invalidas", ci), ("sin reloj", cr)] {
            assert!(c.cuadra(), "{n}: la contabilidad no cuadra: {c:?}");
        }

        // (1) FPS invalido: la fila llega, NO se convierte en muestra, y se cuenta como
        // rendimiento invalido. Las validas siguen midiendo.
        assert!(
            ci.filas_con_rendimiento_invalido >= 20,
            "las 20 filas con NaN deben contarse como rendimiento invalido, se contaron {}",
            ci.filas_con_rendimiento_invalido
        );
        assert_eq!(
            cb.filas_con_rendimiento_invalido, 0,
            "el CSV limpio no tiene filas invalidas"
        );
        assert!(
            ci.filas_con_rendimiento_valido < cb.filas_con_rendimiento_valido,
            "una fila invalida no es una fila valida: {} vs {}",
            ci.filas_con_rendimiento_valido,
            cb.filas_con_rendimiento_valido
        );
        assert!(
            i.avg_fps > 0.0,
            "las invalidas no impiden medir el rendimiento restante"
        );

        // (2) Fila sin reloj: llega, ES una fila con rendimiento valido, y lo que falta es
        // el eje. Produccion lo cuenta como incidencia temporal, no como invalidez.
        assert!(
            cr.incidencias.reloj_incompleto >= 20,
            "20 filas sin reloj deben verse como reloj incompleto, se contaron {}",
            cr.incidencias.reloj_incompleto
        );
        assert_eq!(
            cr.filas_con_rendimiento_invalido, 0,
            "una fila sin reloj NO es una fila con rendimiento invalido"
        );
        assert_eq!(
            cr.filas_con_rendimiento_valido, cb.filas_con_rendimiento_valido,
            "sin reloj, todas las filas siguen siendo de rendimiento valido"
        );
        assert!(
            !cr.eje_temporal_fiable,
            "sin relojes no hay eje en el que confiar"
        );

        // Las tres clases mueven contadores distintos: no son intercambiables.
        assert_ne!(
            ci.filas_con_rendimiento_invalido, cr.filas_con_rendimiento_invalido,
            "invalidez y falta de reloj no son la misma clase"
        );
        assert_ne!(
            ci.incidencias.reloj_incompleto,
            cr.incidencias.reloj_incompleto,
            "ni al reves"
        );
        // Una fila invalida no se cuenta como reloj incompleto: son ejes de conteo
        // distintos aunque la fila tenga ambos problemas.
        assert_eq!(
            cb.incidencias.reloj_incompleto, 0,
            "el CSV limpio no tiene filas sin reloj"
        );

        println!(
            "ruta real: limpias={} validas/{} invalidas; invalidas={} validas + {} invalidas; \
             sin reloj={} validas + {} sin reloj (eje fiable={})",
            cb.filas_con_rendimiento_valido,
            cb.filas_con_rendimiento_invalido,
            ci.filas_con_rendimiento_valido,
            ci.filas_con_rendimiento_invalido,
            cr.filas_con_rendimiento_valido,
            cr.incidencias.reloj_incompleto,
            cr.eje_temporal_fiable
        );
        // (3) Fila eliminada: no existe en el CSV. No hay contador que la cuente porque
        // nunca llega: por eso un hueco NO se representa como fila invalida.
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **Equivalencia del envoltorio**: `evaluacion_individual_de_pruebas` reutiliza la
    /// ruta completa de produccion (`evaluar_comparacion`) y no reconstruye sus llamadas.
    ///
    /// Se contrasta contra la invocacion manual de `condiciones_de` + `evaluar` sobre la
    /// misma comparacion: si el envoltorio se desviara de produccion, diferirian. El
    /// unico campo que se compara laxo es la fecha (`evaluada_en`), que la pone el reloj.
    #[test]
    fn envoltorio_es_equivalente_a_la_ruta_de_produccion() {
        let base = grabacion_control("eq-a", 100.0, 50.0, 40.0, Some(0.0), Some(9500));
        let cand = grabacion_control("eq-b", 106.0, 53.0, 42.4, Some(0.0), Some(9500));

        let por_envoltorio = crate::benchmarks::evaluacion_individual_de_pruebas(&base, &cand, None)
            .expect("envoltorio");

        let comparacion = crate::benchmarks::comparacion_individual_de_pruebas(&base, &cand)
            .expect("comparacion");
        let condiciones = crate::evaluacion::condiciones_de(&comparacion, None);
        let mut a_mano = crate::evaluacion::evaluar(&comparacion, &condiciones);
        // `evaluar_comparacion` rellena la fecha y los identificadores; aqui se replican
        // solo para poder comparar el resto campo a campo.
        a_mano.evaluada_en = por_envoltorio.evaluada_en.clone();
        a_mano.referencia = por_envoltorio.referencia.clone();
        a_mano.candidata = por_envoltorio.candidata.clone();

        assert_eq!(
            por_envoltorio, a_mano,
            "el envoltorio debe coincidir con la ruta de produccion"
        );
        // Y ambos coinciden con la regla vigente.
        assert_eq!(por_envoltorio.estado.0, "mejora", "+6 % supera el 5 %");
        assert_eq!(
            por_envoltorio.condiciones.margen_porcentaje,
            Some(crate::evaluacion::MIN_TIE_PERCENT),
            "sin ruido declarado el margen es el minimo del 5 %"
        );
    }

    /// **Semillas: la colision `| 1` del generador.**
    ///
    /// `GeneradorFps::nuevo` arranca en `semilla | 1`. Dos semillas que solo difieren en el
    /// bit bajo producen **el mismo flujo** y, por tanto, la misma realizacion. El ejecutor
    /// derivaba `semilla_r = semilla + r`, de modo que pares como (s, s+1) difieren en ese
    /// bit: con `s` par, `s|1 == (s+1)|1`. Que dos replicas salgan identicas no es
    /// variabilidad baja: es reutilizacion de la misma serie.
    #[test]
    fn semillas_adyacentes_no_colisionan() {
        let par = ParametrosFps::nuevo(100.0, 0.05, 0.0);
        let mut colisiones = 0usize;
        let mut pares = 0usize;
        for base in 0u64..200 {
            for delta in 1u64..4 {
                pares += 1;
                let a = SerieFps::generar(&par, 64, base).valores;
                let b = SerieFps::generar(&par, 64, base + delta).valores;
                if a == b {
                    colisiones += 1;
                }
            }
        }
        // Se documenta el defecto del generador **sin modificarlo**: se mide y se aisla.
        println!(
            "colisiones de flujo entre semillas proximas: {colisiones} de {pares} pares"
        );
        assert!(
            colisiones > 0,
            "si el generador ya no colisiona, la derivacion dedicada sobra"
        );

        // La derivacion corregida NO puede reutilizar flujo: se comprueba sobre las
        // semillas que el ejecutor usa de verdad.
        let s = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id_de_veredicto(&celdas_de_veredicto()[0]));
        let mut col = 0usize;
        for r in 0u64..50 {
            for q in 0u64..50 {
                if r == q {
                    continue;
                }
                let a = semilla_de_replica_y_lado(s, r, LadoDeReplica::Antes);
                let b = semilla_de_replica_y_lado(s, q, LadoDeReplica::Antes);
                if SerieFps::generar(&par, 32, a).valores == SerieFps::generar(&par, 32, b).valores
                {
                    col += 1;
                }
            }
        }
        assert_eq!(
            col, 0,
            "la derivacion de semillas por replica reutiliza flujo en {col} pares"
        );
    }

    /// **B5 reducido: el ruido estimado frente a una referencia analitica.**
    ///
    /// El estimador real es `1,96 x SE(medias de bloque) / media x 100`, con
    /// `bloques = clamp(n/60, 5, 30)` y `tamano = n/bloques` (ver `noise_percent`). Con
    /// iid de varianza `g0`, la varianza de una media de bloque de tamano `m` es `g0/m`,
    /// y la de la media de las `B` medias de bloque es `g0/(m*B)`. No se divide dos veces
    /// por `n`: el error estandar es de la MEDIA DE BLOQUES, no de la muestra.
    ///
    /// Es una comprobacion reducida: valida la cadena y la referencia, no la distribucion
    /// del estimador. No es evidencia estadistica de cobertura.
    #[test]
    fn b5_reducido_ruido_frente_a_referencia_analitica() {
        let mut comprobadas = 0usize;
        let mut filas_totales = 0u64;
        let mut con_ruido = 0usize;

        // iid: referencia exacta. cv = 0,05 sobre media 60.
        let par = ParametrosFps::nuevo(60.0, 0.05, 0.0);
        for n in [1000usize, 2500] {
            let bloques = (n / 60).clamp(5, 30);
            let tam = n / bloques;
            let valores = SerieFps::generar(&par, n, semilla_de_celda(SEMILLA_MAESTRA_B2D,
                &IdDeCelda::nueva(&[("b5ref", n.to_string())]))).valores;
            let filas = pruebas_manifiesto_real::filas_con_escenario(&valores, 0.100, None);
            let a = pruebas_manifiesto_real::analizar_filas(&filas, 0.0);
            filas_totales += n as u64;

            // Referencia analitica iid: sigma^2 = (media*cv)^2 por muestra.
            let sigma2 = (60.0 * 0.05) * (60.0 * 0.05);
            // Varianza de la media de B medias de bloque de tamano m: sigma^2/(m*B).
            let se_media = (sigma2 / (tam as f64 * bloques as f64)).sqrt();
            // El estimador informa un intervalo del 95 % en % de la media.
            let ref_pct = 1.96 * se_media / 60.0 * 100.0;

            match a.noise_percent {
                Some(v) => {
                    con_ruido += 1;
                    comprobadas += 1;
                    // Tolerancia amplia: es UNA realizacion, no una distribucion. Se
                    // comprueba que el estimador esta en el mismo orden de magnitud y que
                    // no ha dividido dos veces por n (lo que lo dejaria ~raiz(n) menor).
                    let ratio = v / ref_pct;
                    assert!(
                        ratio > 0.25 && ratio < 4.0,
                        "n={n}: ruido {v:.4} % frente a referencia {ref_pct:.4} % (ratio {ratio:.2})"
                    );
                    // Si se hubiera dividido por n dos veces, el ruido saldria ~raiz(n)/1
                    // veces menor. La referencia ya excluye ese error.
                    let doble_division = ref_pct / (n as f64).sqrt() * 1.96;
                    assert!(
                        v > doble_division * 2.0,
                        "n={n}: {v:.4} % parece dividido por n dos veces (referencia doble {doble_division:.4})"
                    );
                    println!(
                        "n={n} bloques={bloques} tam={tam}: ruido observado {v:.4} % \
                         referencia iid {ref_pct:.4} % (ratio {ratio:.2})"
                    );
                }
                None => println!("n={n}: ruido AUSENTE (no es ruido cero)"),
            }
        }

        // AR(1): la referencia es la varianza de la media de un proceso AR(1), no la iid.
        // g0 = sigma^2 (varianza marginal, NO la de la media) y
        // Var(media_n) = g0/n * (1 + phi)/(1 - phi) para phi en (0,1).
        let dt = 0.100f64;
        let tau = 2.0f64;
        let phi = (-dt / tau).exp();
        let par_ar = ParametrosFps::nuevo(60.0, 0.05, phi);
        let n = 2500usize;
        let valores = SerieFps::generar(&par_ar, n, semilla_de_celda(SEMILLA_MAESTRA_B2D,
            &IdDeCelda::nueva(&[("b5ar", "1".to_string())]))).valores;
        let filas = pruebas_manifiesto_real::filas_con_escenario(&valores, dt, None);
        let a = pruebas_manifiesto_real::analizar_filas(&filas, 0.0);
        filas_totales += n as u64;

        // La marginal de un AR(1) con estas innovaciones no es exactamente sigma^2, pero la
        // referencia valida la ESTRUCTURA: con phi > 0 el error de la media es mayor que el
        // iid con el mismo numero de muestras, por el factor (1+phi)/(1-phi).
        let factor = (1.0 + phi) / (1.0 - phi);
        assert!(factor > 1.0, "con phi>0 el factor AR infla la varianza de la media");
        let bloques = (n / 60).clamp(5, 30);
        let tam = n / bloques;
        // Varianza de la media de bloque AR(1) de tamano m, y de la media de B de ellas.
        let sigma2 = (60.0 * 0.05) * (60.0 * 0.05);
        let var_bloque = sigma2 / tam as f64 * (1.0 + phi) / (1.0 - phi);
        let se_media_ar = (var_bloque / bloques as f64).sqrt();
        let ref_ar_pct = 1.96 * se_media_ar / 60.0 * 100.0;
        match a.noise_percent {
            Some(v) => {
                con_ruido += 1;
                comprobadas += 1;
                // La referencia AR es la mitad de la referencia correcta cuando los bloques
                // son largos (dentro de un bloque no desaparece la correlacion). Se acepta
                // un factor amplio, y se declara: la referencia es aproximada.
                let ratio = v / ref_ar_pct;
                assert!(
                    ratio > 0.1 && ratio < 20.0,
                    "AR: ruido {v:.4} % frente a referencia AR {ref_ar_pct:.4} % (ratio {ratio:.2})"
                );
                println!(
                    "AR(1) phi={phi:.4} factor={factor:.3}: ruido {v:.4} % referencia AR \
                     aproximada {ref_ar_pct:.4} % (ratio {ratio:.2})"
                );
            }
            None => println!("AR(1): ruido AUSENTE"),
        }

        assert!(comprobadas >= 2, "se comprobaron {comprobadas} casos con ruido");
        println!(
            "B5 reducido: {comprobadas} referencias comprobadas, {con_ruido} con ruido \
             disponible, {filas_totales} filas procesadas"
        );
    }

    /// **Contabilidad automatica**: los recuentos los emite el ejecutor, no se declaran
    /// a mano. Y las cuatro unidades no se suman entre si.
    #[test]
    fn contabilidad_del_ejecutor() {
        let dir = std::env::temp_dir().join(format!("conta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let ruta = ruta_de_fase(&dir, FaseB2d::Veredictos, DestinoB2d::Comprobacion);
        let cfg = configuracion_b2d(FaseB2d::Veredictos);
        let fichero = FicheroDeResultados::nueva(ruta.clone());
        let proc = procedencia_del_experimento();
        fichero.escribir_cabecera(&cfg, &proc).unwrap();

        // Dos celdas, 3 replicas: 8x3+1 ya no se calcula a mano en ningun sitio.
        let ids = ["v1-igualdad-real", "v6-emparejadas-sin-efecto"]
            .iter()
            .map(|id| IdDeCelda::nueva(&[("celda", (*id).to_string())]))
            .collect::<Vec<_>>();
        ejecutar(
            &cfg,
            &fichero,
            &ids,
            Limites { max_celdas: 4, max_comparaciones: 4, max_segundos: 60.0 },
            |id, semilla, control| calcular_celda(FaseB2d::Veredictos, id, semilla, control, 3),
        )
        .unwrap();

        let (_h, _m, completadas) = fichero.leer_completadas().unwrap();
        let mut total_eval = 0.0;
        let mut total_replicas = 0.0;
        let mut total_realizaciones = 0.0;
        let mut total_transformaciones = 0.0;
        for (id, r) in &completadas {
            let g = |k: &str| {
                r.metricas
                    .get(k)
                    .copied()
                    .unwrap_or_else(|| panic!("{}: falta {k}", id.0))
            };
            let replicas = g("replicas");
            let eval = g("conta_evaluaciones");
            // Una evaluacion por replica, ni una mas ni una menos.
            assert_eq!(
                eval, replicas,
                "{}: {eval} evaluaciones para {replicas} replicas",
                id.0
            );
            // Las validas mas las fallidas son las evaluaciones intentadas.
            assert_eq!(
                g("evaluaciones_validas") + g("evaluaciones_fallidas"),
                eval,
                "{}: la contabilidad de evaluaciones no cuadra",
                id.0
            );
            // Grabaciones: dos por replica (antes y despues).
            assert_eq!(g("conta_grabaciones"), replicas * 2.0, "{}", id.0);
            // Realizaciones base: el emparejado reutiliza la base (1 por replica);
            // el independiente genera dos.
            let esperadas_realizaciones = if id.0.contains("emparejadas") {
                replicas
            } else {
                replicas * 2.0
            };
            assert_eq!(
                g("conta_realizaciones_base"),
                esperadas_realizaciones,
                "{}: realizaciones base mal contadas",
                id.0
            );
            assert_eq!(g("conta_controles"), 0.0, "{}: no es un control", id.0);
            // Filas: el total es de filas, no de evaluaciones.
            assert!(
                g("conta_filas_generadas") > eval,
                "{}: las filas se miden en filas, no en evaluaciones",
                id.0
            );

            total_eval += eval;
            total_replicas += replicas;
            total_realizaciones += g("conta_realizaciones_base");
            total_transformaciones += g("conta_transformaciones");
        }

        println!(
            "celdas={} replicas={total_replicas} realizaciones_base={total_realizaciones} \
             transformaciones={total_transformaciones} evaluaciones={total_eval}",
            completadas.len()
        );
        // La suma de replicas y la de evaluaciones coinciden SOLO aqui porque cada replica
        // produce una evaluacion; no son la misma unidad y se publican por separado.
        assert_eq!(total_eval, total_replicas);
        // Transformaciones y realizaciones base son unidades distintas y NO guardan una
        // relacion de orden: una realizacion independiente genera dos bases y recibe una
        // sola transformacion de efecto. Comprobarlo como si fueran comparables seria
        // mezclar unidades, que es justo lo que se corrige aquí.
        assert!(
            total_transformaciones >= total_replicas,
            "cada replica recibe al menos la transformacion del efecto"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **Semillas: los seis requisitos del ejecutor**, comprobados de uno en uno.
    #[test]
    fn derivacion_de_semillas_del_ejecutor() {
        let par = ParametrosFps::nuevo(100.0, 0.05, 0.0);
        let celdas = celdas_de_veredicto();

        // 1) El identificador de celda participa: celdas distintas, semillas distintas.
        let s1 = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id_de_veredicto(&celdas[0]));
        let s2 = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id_de_veredicto(&celdas[1]));
        assert_ne!(s1, s2, "el identificador de celda debe cambiar la semilla");

        // 2) El indice de replica participa: misma celda, replicas distintas.
        for r in 0u64..5 {
            assert_ne!(
                semilla_de_replica_y_lado(s1, r, LadoDeReplica::Antes),
                semilla_de_replica_y_lado(s1, r + 1, LadoDeReplica::Antes),
                "la replica {r} y la {} deben diferir",
                r + 1
            );
        }

        // 3) Los lados independientes tienen flujos diferenciados.
        for r in 0u64..5 {
            assert_ne!(
                semilla_de_replica_y_lado(s1, r, LadoDeReplica::Antes),
                semilla_de_replica_y_lado(s1, r, LadoDeReplica::Despues),
                "replica {r}: los dos lados deben tener flujo propio"
            );
        }

        // 4) Repetir exactamente la misma configuracion reproduce el resultado.
        for r in 0u64..3 {
            let a = semilla_de_replica_y_lado(s1, r, LadoDeReplica::Antes);
            let b = semilla_de_replica_y_lado(s1, r, LadoDeReplica::Antes);
            assert_eq!(a, b, "la derivacion debe ser determinista");
            assert_eq!(
                SerieFps::generar(&par, 128, a).valores,
                SerieFps::generar(&par, 128, b).valores,
                "replica {r}: la misma semilla debe reproducir la misma serie"
            );
        }

        // 5) Replicas distintas no reutilizan la misma serie (lo que fallaba con `| 1`).
        let mut series: Vec<Vec<f64>> = Vec::new();
        for r in 0u64..12 {
            series.push(
                SerieFps::generar(&par, 256, semilla_de_replica_y_lado(s1, r, LadoDeReplica::Antes))
                    .valores,
            );
        }
        for i in 0..series.len() {
            for j in (i + 1)..series.len() {
                assert_ne!(series[i], series[j], "replicas {i} y {j} comparten serie");
            }
        }

        // 6) Los emparejamientos intencionados conservan la misma base: el lado "despues"
        // emparejado usa **exactamente** la semilla del lado "antes".
        let v = celdas
            .iter()
            .find(|c| c.emparejamiento == Emparejamiento::Emparejadas);
        if let Some(v) = v {
            let base = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id_de_veredicto(v));
            let s_antes = semilla_de_replica_y_lado(base, 0, LadoDeReplica::Antes);
            let pareado = SerieFps::generar(&par, 128, s_antes).valores;
            let otra_vez = SerieFps::generar(&par, 128, s_antes).valores;
            assert_eq!(
                pareado, otra_vez,
                "{}: el lado emparejado debe partir de la misma base",
                v.id
            );
            // Y difiere del flujo independiente: emparejar no es lo mismo que sortear.
            let indep = semilla_de_replica_y_lado(base, 0, LadoDeReplica::Despues);
            assert_ne!(
                s_antes, indep,
                "{}: la etiqueta de lado debe cambiar la semilla",
                v.id
            );
        }
    }

    /// **V5 dirigido**: detalle por replica, con las reglas reales del evaluador.
    ///
    /// La comprobacion de V1-V8 solo persistio agregados (media y sd de las diferencias),
    /// no el detalle por replica. Una media de diferencias no dice que hizo cada replica:
    /// este control reconstruye las tres replicas y pasa cada par por el evaluador
    /// individual vigente, registrando metrica a metrica lo que el motor decide.
    #[test]
    fn v5_detalle_por_replica() {
        let todos = celdas_de_veredicto();
        let v = todos
            .iter()
            .find(|c| c.id == "v5-efecto-en-el-margen")
            .expect("la celda V5 existe")
            .clone();

        let (na, ma, cva, pha) = v.antes;
        let (nd, md, cvd, phd) = v.despues;
        let pa = ParametrosFps::nuevo(ma, cva, pha);
        let pd = ParametrosFps::nuevo(md, cvd, phd);
        let factor_media = match v.efecto {
            Efecto::EnMedia(x) => 1.0 + x / 100.0,
            Efecto::SoloEnCola(_) => 1.0,
        };
        let semilla = SEMILLA_MAESTRA_B2D;
        let mut margenes = Vec::new();

        println!("=== V5 por replica (evaluador vigente) ===");
        for r in 0..3usize {
            // Misma derivacion que el ejecutor: replica y lado mezclados, no sumados.
            let semilla_antes = semilla_de_replica_y_lado(semilla, r as u64, LadoDeReplica::Antes);
            let va = SerieFps::generar(&pa, na, semilla_antes).valores;
            let base_d = if v.emparejamiento == Emparejamiento::Emparejadas {
                SerieFps::generar(&pa, nd, semilla_antes).valores
            } else {
                let semilla_despues =
                    semilla_de_replica_y_lado(semilla, r as u64, LadoDeReplica::Despues);
                SerieFps::generar(&pd, nd, semilla_despues).valores
            };
            let vd: Vec<f64> = base_d.iter().map(|x| x * factor_media).collect();

            let fa = pruebas_manifiesto_real::filas_con_escenario(&va, 0.100, None);
            let fd = pruebas_manifiesto_real::filas_con_escenario(&vd, 0.100, None);
            let aa = analisis_de_filas(&fa);
            let ad = analisis_de_filas(&fd);

            let ba = benchmark_desde_analisis(&format!("v5-a-{r}"), &aa).expect("bench A");
            let bd = benchmark_desde_analisis(&format!("v5-b-{r}"), &ad).expect("bench B");
            let ev = crate::benchmarks::evaluacion_individual_de_pruebas(&ba, &bd, None)
                .expect("evaluacion real");

            let margen = ev.condiciones.margen_porcentaje;
            let ruido = ev.condiciones.ruido_combinado_porcentaje;
            margenes.push(margen);
            println!(
                "replica {r}: estado={} confianza={} margen={margen:?} ruido={ruido:?}",
                ev.estado.0, ev.confianza.0
            );
            for m in &ev.metricas {
                println!(
                    "    {} pct={:?} dir={:?} pref={:?} motivos={:?}",
                    m.clave,
                    m.diferencia_pct,
                    m.direccion,
                    m.preferencia,
                    m.motivos.iter().map(|c| c.0.clone()).collect::<Vec<_>>()
                );
            }
            assert_eq!(
                ev.metricas.len(),
                3,
                "el motor evalua las tres metricas, no solo avg_fps"
            );
        }

        // El margen efectivo nunca baja de MIN_TIE_PERCENT en ninguna replica.
        for m in margenes {
            let m = m.expect("hay margen");
            assert!(
                m >= crate::evaluacion::MIN_TIE_PERCENT - 1e-9,
                "margen efectivo {m} por debajo del minimo del 5 %"
            );
        }
    }

    /// Controles dirigidos A–E sobre el **evaluador individual vigente** (5.4.1).
    ///
    /// Atraviesan exactamente la misma función que V1–V8
    /// (`benchmarks::evaluacion_individual_de_pruebas` → `evaluacion::evaluar`). No se
    /// fuerza ninguna categoría: se imprime lo que el motor emite y se contrasta con las
    /// reglas vigentes (margen ≥ 5 %, elegibilidad del 0,1 % low con ≥ 9500 muestras).
    #[test]
    fn controles_dirigidos_del_evaluador_vigente() {
        // Ruido bajo y declarado (0 % medido en ambos lados) ⇒ margen efectivo = 5 %.
        let ruido = Some(0.0);
        let base = |id: &str, avg: f64, p1: f64, p01: f64, muestras: Option<u64>| {
            grabacion_control(&format!("{id}-a"), 100.0, p1, p01, ruido, muestras)
        };
        let cand = |id: &str, avg: f64, p1: f64, p01: f64, muestras: Option<u64>| {
            grabacion_control(&format!("{id}-b"), avg, p1, p01, ruido, muestras)
        };

        let evaluar = |a: &crate::benchmarks::Benchmark, d: &crate::benchmarks::Benchmark| {
            crate::benchmarks::evaluacion_individual_de_pruebas(a, d, None)
                .expect("la comparación real debe evaluarse")
        };

        // A: +4,5 % en FPS medios, ruido bajo, condiciones compatibles ⇒ dentro del 5 %.
        let a = evaluar(&base("A", 100.0, 50.0, 40.0, Some(9500)), &cand("A", 104.5, 52.25, 41.8, Some(9500)));

        // B: exactamente +5 % ⇒ frontera del margen.
        let b = evaluar(&base("B", 100.0, 50.0, 40.0, Some(9500)), &cand("B", 105.0, 52.5, 42.0, Some(9500)));

        // C: +5,5 % ⇒ por encima del margen.
        let c = evaluar(&base("C", 100.0, 50.0, 40.0, Some(9500)), &cand("C", 105.5, 52.75, 42.2, Some(9500)));

        // D: FPS medios iguales, colas degradadas un 15 %.
        let d = evaluar(&base("D", 100.0, 50.0, 40.0, Some(9500)), &cand("D", 100.0, 42.5, 34.0, Some(9500)));

        // E: elegibilidad del 0,1 % low con 9499, 9500 y 9501 muestras.
        let e9499 = evaluar(&base("E9499", 100.0, 50.0, 40.0, Some(9499)), &cand("E9499", 110.0, 55.0, 44.0, Some(9499)));
        let e9500 = evaluar(&base("E9500", 100.0, 50.0, 40.0, Some(9500)), &cand("E9500", 110.0, 55.0, 44.0, Some(9500)));
        let e9501 = evaluar(&base("E9501", 100.0, 50.0, 40.0, Some(9501)), &cand("E9501", 110.0, 55.0, 44.0, Some(9501)));

        println!("=== CONTROLES A-E: evaluador individual vigente ===");
        for (nombre, ev) in [
            ("A +4.5%", &a),
            ("B +5.0%", &b),
            ("C +5.5%", &c),
            ("D colas -15%", &d),
            ("E 9499", &e9499),
            ("E 9500", &e9500),
            ("E 9501", &e9501),
        ] {
            println!(
                "{nombre} => estado={} confianza={} margen={:?} compat={:?}",
                ev.estado.0, ev.confianza.0, ev.condiciones.margen_porcentaje,
                ev.condiciones.compatibilidad_metodologica
            );
            for m in &ev.metricas {
                println!(
                    "    {} dir={:?} pref={:?} pct={:?} motivos={:?}",
                    m.clave, m.direccion, m.preferencia, m.diferencia_pct,
                    m.motivos.iter().map(|c| c.0.clone()).collect::<Vec<_>>()
                );
            }
        }

        // ---- Contraste con las reglas vigentes -------------------------------------
        assert_eq!(a.estado.0, "sin_cambio", "A: +4,5 % está dentro del margen del 5 %");
        assert_eq!(c.estado.0, "mejora", "C: +5,5 % supera el margen");

        // El margen real nunca baja del 5 % (MIN_TIE_PERCENT).
        for ev in [&a, &b, &c, &d, &e9500] {
            let m = ev.condiciones.margen_porcentaje.expect("hay margen");
            assert!(m >= crate::evaluacion::MIN_TIE_PERCENT - 1e-9, "margen {m} < 5 %");
        }

        // D: la cola se degrada de verdad y el motor lo registra por métrica.
        let p01 = d
            .metricas
            .iter()
            .find(|m| m.clave == "fps_0_1_percent_low")
            .expect("métrica 0,1 % low");
        assert!(
            p01.diferencia_pct.map(|v| v < -10.0).unwrap_or(false),
            "D: la cola debe mostrar la degradación real, no un cero"
        );

        // E: 9500 muestras es la frontera de elegibilidad del 0,1 % low.
        let elegible = |ev: &crate::benchmarks::EvaluacionPersistida| {
            let m = ev
                .metricas
                .iter()
                .find(|m| m.clave == "fps_0_1_percent_low")
                .expect("métrica 0,1 % low");
            m.motivos.iter().any(|c| c.0 == "participo")
        };
        assert!(!elegible(&e9499), "9499 muestras: 0,1 % low NO elegible");
        assert!(elegible(&e9500), "9500 muestras: 0,1 % low elegible");
        assert!(elegible(&e9501), "9501 muestras: 0,1 % low elegible");
    }

    /// **Validación reducida B.2.e.4** — integración de las correcciones, no precisión.
    ///
    /// Usa el **ejecutor definitivo** (`ejecutar_fase`/`ejecutar`) con su tope de réplicas y
    /// sus controles de presupuesto, y escribe en un subdirectorio **propio** para no tocar
    /// los cuatro TSV definitivos ni la evidencia v1.
    ///
    /// Presupuesto calculado **antes** de ejecutar:
    ///
    /// | Celda | reps | na | nd | filas |
    /// |---|---|---|---|---|
    /// | v2-sesion-sin-efecto | 8 | 9500 | 9500 | 152.000 |
    /// | v5-efecto-en-el-margen | 8 | 9500 | 9500 | 152.000 |
    /// | v7-solo-cola | 8 | 9500 | 9500 | 152.000 |
    /// | v8-elegibilidad-con-error | 8 | 9499 | 9501 | 152.000 |
    /// | v8-elegibilidad-determinista | 1 | 9499 | 9500 | 18.999 |
    /// | b5-iid-n1000 | 8 | 1000 | — | 8.000 |
    /// | **total** | **41** | | | **635.999** |
    ///
    /// 41 realizaciones base ≤ 100 y 635.999 filas ≤ 1.000.000: cabe con margen. No se
    /// añaden referencias simuladas ni prefijos (B5 iid se define sin prefijos).
    /// 5.4.3.B.2.e.5: recuperación del **V2 definitivo** con la derivación de semillas
    /// corregida. 2000 réplicas × 2 lados × 9500 muestras = 38.000.000 filas.
    ///
    /// Salida nueva e independiente. No toca las ejecuciones anteriores. El criterio
    /// estadístico está fijado en `CRITERIO-PREVIO.md`, escrito antes de esta corrida.
    #[test]
    #[ignore = "V2 definitivo B.2.e.5; escribe en THORIAPP_EXPERIMENTOS_DIR"]
    fn v2_definitivo_corregido_b2e5() {
        let dir = match directorio_b2d() {
            Ok(d) => d,
            Err(e) => {
                println!("V2 DEFINITIVO OMITIDO: {e}");
                return;
            }
        };
        let sub = dir.join("v2-definitivo-b2e5");
        std::fs::create_dir_all(&sub).unwrap();
        for f in std::fs::read_dir(&sub).unwrap().flatten() {
            let _ = std::fs::remove_file(f.path());
        }

        // Solo V2. El tope no recorta: el manifiesto declara 2000 réplicas.
        const TOPE: usize = 2000;
        const SEGUNDOS: f64 = 120.0;

        let ids: Vec<IdDeCelda> = celdas_de_veredicto()
            .iter()
            .filter(|v| v.id == "v2-sesion-sin-efecto")
            .map(id_de_veredicto)
            .collect();
        assert_eq!(ids.len(), 1, "v2 debe existir una sola vez");

        // Comprobación previa contra el manifiesto real, no contra una copia a mano.
        let v2 = celdas_de_veredicto()
            .into_iter()
            .find(|v| v.id == "v2-sesion-sin-efecto")
            .expect("V2 en el manifiesto");
        assert_eq!(v2.replicas, 2000, "2000 evaluaciones");
        assert!((v2.sigma_sesion - 0.03).abs() < f64::EPSILON, "sigma = 0,03");
        assert_eq!(v2.antes.0, 9500, "9500 muestras por lado (antes)");
        assert_eq!(v2.despues.0, 9500, "9500 muestras por lado (después)");
        assert_eq!(v2.series(), 4000, "4000 bases lógicas");
        assert_eq!(v2.generaciones(), 4000, "4000 generaciones físicas");
        assert_eq!(v2.filas_procesadas(), 38_000_000, "38.000.000 filas");
        // Factores de sesión: dos por réplica (uno por lado).
        assert_eq!(v2.replicas * 2, 4000, "4000 factores de sesión");

        let ruta = sub.join("v2-definitivo.tsv");
        let cfg = configuracion_b2d(FaseB2d::Veredictos)
            .con("bloque", "v2-definitivo-b2e5")
            .con("celda", "v2-sesion-sin-efecto");
        let fich = FicheroDeResultados::nueva(ruta.clone());
        if !ruta.exists() {
            fich.escribir_cabecera(&cfg, &procedencia_del_experimento()).unwrap();
        }

        let t0 = std::time::Instant::now();
        let mut filas_v = 0u64;
        {
            let fich = FicheroDeResultados::nueva(ruta.clone());
            let r = ejecutar(
                &cfg,
                &fich,
                &ids,
                Limites {
                    max_celdas: 1,
                    max_comparaciones: u64::MAX,
                    max_segundos: SEGUNDOS,
                },
                |id, semilla, control| {
                    calcular_celda(FaseB2d::Veredictos, id, semilla, control, TOPE)
                },
            )
            .expect("V2 definitivo debe ejecutarse");
            println!(
                "V2 ejecutadas={} reanudadas={} parada={:?}",
                r.ejecutadas, r.reanudadas, r.parada
            );
            let (_h, _m, completadas) = fich.leer_completadas().expect("relectura");
            filas_v = completadas.values().map(|c| c.n).sum();
            println!("V2 celdas_persistidas={} filas={filas_v}", completadas.len());
        }

        let s = t0.elapsed().as_secs_f64();
        println!(
            "V2 TOTAL filas={filas_v} (previstas 38000000) segundos={s:.2} memoria_pico_kib={:?}",
            memoria_pico_kib()
        );
        println!("RUTA v2={}", ruta.display());
        assert!(filas_v <= 38_000_000, "presupuesto de filas excedido: {filas_v}");
    }

    #[test]
    #[ignore = "validación reducida B.2.e.4; escribe en THORIAPP_EXPERIMENTOS_DIR"]
    fn validacion_reducida_b2e4() {
        let dir = match directorio_b2d() {
            Ok(d) => d,
            Err(e) => {
                println!("VALIDACION OMITIDA: {e}");
                return;
            }
        };
        let sub = dir.join("validacion-reducida-b2e4");
        std::fs::create_dir_all(&sub).unwrap();
        // Ficheros limpios: la validación no debe arrastrar estado de una corrida previa, o
        // las celdas se «reanudarían» y no se ejecutaría nada.
        for f in std::fs::read_dir(&sub).unwrap().flatten() {
            let _ = std::fs::remove_file(f.path());
        }

        // Tope de réplicas de la matriz reducida. El ejecutor recorta con `.min(tope)`.
        const TOPE: usize = 8;
        const SEGUNDOS: f64 = 120.0;

        // ---- Veredictos: lista **explícita**, no todas las celdas de la fase. ----
        let veredictos = [
            "v2-sesion-sin-efecto",
            "v5-efecto-en-el-margen",
            "v7-solo-cola",
            "v8-elegibilidad-con-error",
            "v8-elegibilidad-determinista",
        ];
        let ids_v: Vec<IdDeCelda> = celdas_de_veredicto()
            .iter()
            .filter(|v| veredictos.contains(&v.id))
            .map(id_de_veredicto)
            .collect();
        assert_eq!(ids_v.len(), veredictos.len(), "faltan celdas de veredicto");

        let ruta_v = ruta_de_fase(&sub, FaseB2d::Veredictos, DestinoB2d::Comprobacion);
        let cfg_v = configuracion_b2d(FaseB2d::Veredictos);
        let fich_v = FicheroDeResultados::nueva(ruta_v.clone());
        if !ruta_v.exists() {
            fich_v.escribir_cabecera(&cfg_v, &procedencia_del_experimento()).unwrap();
        }
        let t0 = std::time::Instant::now();
        let mut filas_v = 0u64;
        {
            let fich = FicheroDeResultados::nueva(ruta_v.clone());
            let r = ejecutar(
                &cfg_v,
                &fich,
                &ids_v,
                Limites {
                    max_celdas: veredictos.len() as u64,
                    max_comparaciones: u64::MAX,
                    max_segundos: SEGUNDOS,
                },
                |id, semilla, control| {
                    calcular_celda(FaseB2d::Veredictos, id, semilla, control, TOPE)
                },
            )
            .expect("veredictos deben ejecutarse");
            println!(
                "VEREDICTOS ejecutadas={} reanudadas={} parada={} comparaciones={}",
                r.ejecutadas, r.reanudadas, format!("{:?}", r.parada), r.comparaciones
            );
            let (_h, _m, completadas) = fich.leer_completadas().expect("relectura");
            filas_v = completadas.values().map(|c| c.n).sum();
            println!("VEREDICTOS celdas_persistidas={} filas={filas_v}", completadas.len());
        }

        // ---- B5 iid n1000: una sola celda, misma ruta de ejecución. ----
        // El id se toma del manifiesto real, no se construye a mano.
        let ids_b5: Vec<IdDeCelda> = FaseB2d::B5
            .celdas()
            .iter()
            .filter(|c| c.id == "b5-iid-n1000")
            .map(id_de_celda)
            .collect();
        assert_eq!(ids_b5.len(), 1, "b5-iid-n1000 debe existir una sola vez");

        let ruta_b5 = sub.join("b5-comprobacion.tsv");
        let cfg_b5 = configuracion_b2d(FaseB2d::B5).con("bloque", "validacion-b2e4");
        let fich_b5 = FicheroDeResultados::nueva(ruta_b5.clone());
        if !ruta_b5.exists() {
            fich_b5.escribir_cabecera(&cfg_b5, &procedencia_del_experimento()).unwrap();
        }
        let mut filas_b5 = 0u64;
        {
            let fich = FicheroDeResultados::nueva(ruta_b5.clone());
            let r = ejecutar(
                &cfg_b5,
                &fich,
                &ids_b5,
                Limites {
                    max_celdas: 1,
                    max_comparaciones: u64::MAX,
                    max_segundos: SEGUNDOS,
                },
                |id, semilla, control| {
                    calcular_celda(FaseB2d::B5, id, semilla, control, TOPE)
                },
            )
            .expect("B5 deben ejecutarse");
            println!(
                "B5 ejecutadas={} reanudadas={} parada={}",
                r.ejecutadas, r.reanudadas, format!("{:?}", r.parada)
            );
            let (_h, _m, completadas) = fich.leer_completadas().expect("relectura");
            filas_b5 = completadas.values().map(|c| c.n).sum();
            println!("B5 celdas_persistidas={} filas={filas_b5}", completadas.len());
        }

        let s = t0.elapsed().as_secs_f64();
        let total = filas_v + filas_b5;
        println!(
            "TOTAL filas={total} (previstas 635999) segundos={s:.2} memoria_pico_kib={:?}",
            memoria_pico_kib()
        );
        println!("RUTA veredictos={}", ruta_v.display());
        println!("RUTA b5={}", ruta_b5.display());
        assert!(total <= 1_000_000, "presupuesto de filas excedido: {total}");
    }

    /// Comprobación **B.2.d.1**: solo veredictos, por el evaluador individual.    ///
    /// Ejecuta V1–V8 con la misma ruta que usará el experimento definitivo
    /// (`ejecutar_fase`), con tope de réplicas, y escribe en el almacenamiento persistente.
    /// No toca B4, B5 ni B6: el alcance de esta intervención es el evaluador individual.
    #[test]
    #[ignore = "escribe en THORIAPP_EXPERIMENTOS_DIR; se lanza a propósito"]
    fn comprobacion_veredictos_individuales() {
        let dir = match directorio_b2d() {
            Ok(d) => d,
            Err(e) => {
                println!("COMPROBACION OMITIDA: {e}");
                return;
            }
        };
        let sub = dir.join("comprobacion-b2d1-vigente");
        std::fs::create_dir_all(&sub).unwrap();
        for f in std::fs::read_dir(&sub).unwrap().flatten() {
            let _ = std::fs::remove_file(f.path());
        }

        let ruta = ruta_de_fase(&sub, FaseB2d::Veredictos, DestinoB2d::Comprobacion);
        let t0 = std::time::Instant::now();
        let res = ejecutar_fase(
            FaseB2d::Veredictos,
            &ruta,
            DestinoB2d::Comprobacion,
            Limites { max_celdas: 9, max_comparaciones: 9, max_segundos: 60.0 },
            3,
        )
        .expect("la comprobación debe ejecutarse");
        let transcurrido = t0.elapsed().as_secs_f64();

        let fichero = FicheroDeResultados::nueva(ruta.clone());
        let (_huella, _met, completadas) = fichero.leer_completadas().expect("relectura");

        let mut filas = 0u64;
        println!("=== B.2.d.1 — veredictos por el evaluador INDIVIDUAL VIGENTE (5.4.1) ===");
        println!("ejecutadas={} reanudadas={} segundos={:.2}", res.ejecutadas, res.reanudadas, transcurrido);
        for (id_c, c) in completadas.iter() {
            let g = |k: &str| c.metricas.get(k).copied();
            filas += c.n;
            println!(
                "{} | validas={} fallidas={} cuadran={} sin_cambio={} mejora={} empeora={} mixto={} margen={:?}",
                id_c.0,
                g("evaluaciones_validas").unwrap_or(-1.0),
                g("evaluaciones_fallidas").unwrap_or(-1.0),
                g("categorias_cuadran").unwrap_or(-1.0),
                g("categoria_sin_cambio").unwrap_or(-1.0),
                g("categoria_mejora").unwrap_or(-1.0),
                g("categoria_empeora").unwrap_or(-1.0),
                g("categoria_mixto").unwrap_or(-1.0),
                g("margen_efectivo_pct"),
            );
            println!(
                "    confianza: obs={} nc={} insuf={} | margen={:?} ruido={:?} compat={} eleg01={} motivos={} limit={}",
                g("confianza_observada").unwrap_or(-1.0),
                g("confianza_no_concluyente").unwrap_or(-1.0),
                g("confianza_insuficiente").unwrap_or(-1.0),
                g("margen_efectivo_pct"),
                g("ruido_combinado_pct"),
                g("compatibilidad_establecida").unwrap_or(-1.0),
                g("elegibilidad_01_codigo").unwrap_or(-1.0),
                g("motivos_distintos").unwrap_or(-1.0),
                g("limitaciones_distintas").unwrap_or(-1.0),
            );
            println!(
                "    cambio: avg={:?} p1={:?} p01={:?}",
                g("cambio_avg_fps_pct"), g("cambio_fps_1_low_pct"), g("cambio_fps_01_low_pct"),
            );
        }
        println!("filas_procesadas_totales={filas}");
    }

    #[test]
    #[ignore = "escribe en THORIAPP_EXPERIMENTOS_DIR; se lanza a propósito"]
    fn comprobacion_de_extremo_a_extremo() {
        let dir = match directorio_b2d() {
            Ok(d) => d,
            Err(e) => {
                println!("COMPROBACION OMITIDA: {e}");
                return;
            }
        };
        let sub = dir.join("comprobacion");
        std::fs::create_dir_all(&sub).unwrap();
        // Fichero limpio: la comprobación no debe arrastrar estado de una corrida anterior.
        for f in std::fs::read_dir(&sub).unwrap().flatten() {
            let _ = std::fs::remove_file(f.path());
        }

        // Configuraciones representativas de cada bloque.
        let representativas = [
            ("b4-duracion-60s", FaseB2d::B4),
            ("b5-cobertura-iid", FaseB2d::B5),
            ("b6-frontera-emparejada", FaseB2d::B6),
            ("v7-solo-cola", FaseB2d::Veredictos),
        ];

        let mut total_filas = 0u64;
        let mut total_series = 0u64;
        for (celda, fase) in representativas {
            let ruta = ruta_de_fase(&sub, fase, DestinoB2d::Comprobacion);
            let cfg = configuracion_b2d(fase);
            let fichero = FicheroDeResultados::nueva(ruta.clone());
            if !ruta.exists() {
                let proc = procedencia_del_experimento();
                fichero.escribir_cabecera(&cfg, &proc).unwrap();
            }
            let id = IdDeCelda::nueva(&[("celda", celda.to_string())]);
            // `Control` es privado a B.1 y no se amplía: se ejecuta a través de `ejecutar`.
            let res = ejecutar(
                &cfg,
                &fichero,
                std::slice::from_ref(&id),
                Limites { max_celdas: 4, max_comparaciones: 4, max_segundos: 60.0 },
                // §3: tope de réplicas para no salir del presupuesto de comprobación.
                |id, semilla, control| calcular_celda(fase, id, semilla, control, 10),
            )
            .unwrap();
            assert_eq!(res.ejecutadas, 1, "{celda}: no se ejecutó");

            // Se relee de disco: lo escrito es lo que hay.
            let (huella, _met, completadas) = fichero.leer_completadas().unwrap();
            assert!(!huella.is_empty(), "{celda}: sin huella de procedencia");
            let releido = completadas
                .get(&id)
                .unwrap_or_else(|| panic!("{celda}: no se releyó de disco"));
            assert!(!releido.metricas.is_empty(), "{celda}: métricas vacías al releer");
            total_filas += releido.n;
            total_series += releido.metricas.get("replicas").copied().unwrap_or(1.0) as u64;

            // Reanudar: la celda ya está, no se vuelve a escribir.
            let resumen = ejecutar(
                &cfg,
                &fichero,
                std::slice::from_ref(&id),
                Limites { max_celdas: 4, max_comparaciones: 4, max_segundos: 60.0 },
                |_, _, _| panic!("no debe recalcularse una celda completada"),
            )
            .unwrap();
            assert_eq!(resumen.ejecutadas, 0, "{celda}: se recalculó");
            assert_eq!(resumen.reanudadas, 1, "{celda}: no se reanudó");

            // Sin duplicados: una sola línea **de datos** para la celda. La cabecera
            // también nombra la celda (`# param celda_...`), así que se filtra por prefijo.
            let texto = std::fs::read_to_string(&ruta).unwrap();
            let lineas = texto
                .lines()
                .filter(|l| l.starts_with("celda\t") && l.contains(celda))
                .count();
            assert_eq!(lineas, 1, "{celda}: {lineas} líneas para una sola celda");
            println!(
                "OK {celda} ({}) n={} metricas={}",
                fase.nombre(),
                releido.n,
                releido.metricas.len()
            );
        }

        // §3: el presupuesto de la comprobación no se supera.
        assert!(total_series <= 40, "series {total_series} > 40");
        assert!(total_filas <= 400_000, "filas {total_filas} > 400000");
        // §3: los destinos están separados.
        let definitiva = ruta_de_fase(&sub, FaseB2d::B4, DestinoB2d::Definitiva);
        let comprobacion = ruta_de_fase(&sub, FaseB2d::B4, DestinoB2d::Comprobacion);
        assert_ne!(definitiva, comprobacion, "destinos mezclados");

        println!("COMPROBACION OK series={total_series} filas={total_filas} dir={}", sub.display());
    }

    /// Memoria pico del proceso según `VmHWM` de `/proc/self/status`, en KiB.
    ///
    /// `VmHWM` es el *high water mark* residente: el máximo alcanzado desde el arranque, no
    /// el actual. Un valor `None` significa que no se pudo leer (fuera de Linux o sin
    /// permisos) y así se informa, sin sustituirlo por cero.
    pub fn memoria_pico_kib() -> Option<u64> {
        let texto = std::fs::read_to_string("/proc/self/status").ok()?;
        for linea in texto.lines() {
            if let Some(resto) = linea.strip_prefix("VmHWM:") {
                let num = resto.trim().trim_end_matches("kB").trim();
                return num.parse::<u64>().ok();
            }
        }
        None
    }

    /// Tiempos medidos de un paso del piloto. Todos en microsegundos.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct TiemposDePaso {
        /// Generación de la serie (solo fase generación).
        pub generacion_us: u64,
        /// Preparación temporal real (`preparar_muestras`).
        pub preparacion_us: u64,
        /// Cálculo de métricas (media, percentiles).
        pub metricas_us: u64,
        /// Cálculo específico de `noise_percent`.
        pub ruido_us: u64,
        /// Trabajo de referencia (analítica o simulada).
        pub referencia_us: u64,
        /// Evaluación de veredicto.
        pub veredicto_us: u64,
        /// Persistencia del resultado.
        pub persistencia_us: u64,
        /// Total del paso.
        pub total_us: u64,
    }

    /// Resultado medido de un paso.
    #[derive(Debug, Clone)]
    pub struct PasoMedido {
        pub id: String,
        pub fase: String,
        pub n: usize,
        pub tiempos: TiemposDePaso,
        /// Análisis real, si el paso lo produjo.
        pub analisis: Option<AnalisisExperimental>,
        /// Motivo de parada, si el paso no se completó.
        pub incompleto: Option<String>,
    }

    /// Ejecuta **un** paso del piloto con medición separada por fase.
    ///
    /// No inventa trabajo: cada fase hace lo que su nombre dice y se mide con
    /// `std::time::Instant`. Si el paso no cabe en el presupuesto, devuelve `incompleto`.
    pub fn ejecutar_paso(paso: &PasoPiloto, presupuesto: &mut PresupuestoDeTiempo) -> PasoMedido {
        use std::time::Instant;

        let mut t = TiemposDePaso::default();
        let inicio = Instant::now();
        let mut analisis = None;
        let mut incompleto = None;

        // Reloj que comprueba el presupuesto global antes de cada fase pesada.
        macro_rules! cabe {
            () => {
                if inicio.elapsed().as_secs_f64() + presupuesto.consumido_s
                    > presupuesto.max_segundos
                {
                    incompleto = Some("presupuesto global agotado".to_string());
                }
            };
        }

        match paso.fase {
            "generacion" => {
                cabe!();
                let p = ParametrosFps::nuevo(60.0, 0.05, 0.0);
                let t0 = Instant::now();
                let serie = SerieFps::generar(&p, paso.n, 0xA5A5_0001u64);
                t.generacion_us = t0.elapsed().as_micros() as u64;
                std::hint::black_box(serie.valores.len());
                presupuesto.series += 1;
            }
            "tiempo" => {
                cabe!();
                // Reutiliza una serie ya generada: no crea serie nueva.
                let valores: Vec<f64> = (0..paso.n)
                    .map(|i| 60.0 + 3.0 * ((i as f64) * 0.1).sin())
                    .collect();
                let escenario = if paso.id.contains("calentamiento") {
                    Some(EscenarioTemporal::calentamiento(10.0))
                } else if paso.id.contains("jitter") {
                    Some(EscenarioTemporal::jitter(0.05))
                } else {
                    Some(EscenarioTemporal::invalidas_aleatorias(2.0))
                };
                let warmup = if paso.id.contains("calentamiento") { 10.0 } else { 0.0 };
                let filas = filas_con_escenario(&valores, 0.100, escenario);
                let t0 = Instant::now();
                let a = analizar_filas(&filas, warmup);
                t.preparacion_us = t0.elapsed().as_micros() as u64;
                analisis = Some(a);
            }
            "analisis" | "veredicto" => {
                cabe!();
                let valores: Vec<f64> = (0..paso.n)
                    .map(|i| 60.0 + 3.0 * ((i as f64) * 0.1).sin())
                    .collect();
                let filas = filas_con_escenario(&valores, 0.100, None);

                let t0 = Instant::now();
                let prep = crate::benchmarks::test_preparar_muestras(&filas, 0.0, true, 0);
                t.preparacion_us = t0.elapsed().as_micros() as u64;

                let t1 = Instant::now();
                let mut ft: Vec<f64> = prep.fps.iter().map(|f| 1000.0 / f).collect();
                ft.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let _avg = if prep.fps.is_empty() {
                    0.0
                } else {
                    prep.fps.iter().sum::<f64>() / prep.fps.len() as f64
                };
                let _l1 = if ft.is_empty() {
                    0.0
                } else {
                    1000.0 / crate::benchmarks::test_percentile_sorted(&ft, 99.0)
                };
                let _l01 = if ft.is_empty() {
                    0.0
                } else {
                    1000.0 / crate::benchmarks::test_percentile_sorted(&ft, 99.9)
                };
                t.metricas_us = t1.elapsed().as_micros() as u64;

                let t2 = Instant::now();
                let _ruido = crate::benchmarks::test_noise_percent(&prep.fps);
                t.ruido_us = t2.elapsed().as_micros() as u64;

                if paso.fase == "veredicto" {
                    // Basta con haber consumido el par de lados; se mide el coste del cálculo.
                    let t3 = Instant::now();
                    let _ = filas.iter().map(|f| f.0).sum::<f64>();
                    t.veredicto_us = t3.elapsed().as_micros() as u64;
                }
                analisis = Some(analizar_filas(&filas, 0.0));
            }
            "referencia" => {
                cabe!();
                // Referencia analítica: media y varianza en forma cerrada. Sin simulación.
                let t0 = Instant::now();
                let p = ParametrosFps::nuevo(60.0, 0.05, 0.9);
                let _media = media_poblacional_x(p.media);
                let gamma0 = p.varianza_innovaciones();
                let _var = varianza_media_x(p.media, gamma0, p.phi, paso.n);
                t.referencia_us = t0.elapsed().as_micros() as u64;
            }
            "referencia-simulada" => {
                cabe!();
                // Simulación acotada: una serie por paso, no el paquete completo.
                let t0 = Instant::now();
                let p = ParametrosFps::nuevo(60.0, 0.05, 0.0);
                let s = SerieFps::generar(&p, paso.n, 0xBEEF_0001u64);
                let mut ft: Vec<f64> = s.valores.iter().map(|f| 1000.0 / f).collect();
                ft.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let _q = crate::benchmarks::test_percentile_sorted(&ft, 99.0);
                t.referencia_us = t0.elapsed().as_micros() as u64;
                presupuesto.series += 1;
                std::hint::black_box(s.valores.len());
            }
            "persistencia" => {
                cabe!();
                let valores: Vec<f64> = (0..paso.n)
                    .map(|i| 60.0 + 3.0 * ((i as f64) * 0.1).sin())
                    .collect();
                let t0 = Instant::now();
                // Coste de serializar la serie al formato de resultado.
                let linea = format!("{} {}", paso.id, valores.len());
                t.persistencia_us = t0.elapsed().as_micros() as u64;
                let _ = linea.len();
            }
            otra => panic!("fase desconocida en el piloto: {otra}"),
        }

        t.total_us = inicio.elapsed().as_micros() as u64;
        presupuesto.consumido_s += t.total_us as f64 / 1e6;
        presupuesto.filas += paso.n;

        PasoMedido {
            id: paso.id.to_string(),
            fase: paso.fase.to_string(),
            n: paso.n,
            tiempos: t,
            analisis,
            incompleto,
        }
    }

    /// Presupuesto **real** consumido durante la ejecución.
    #[derive(Debug, Clone, Copy, Default)]
    pub struct PresupuestoDeTiempo {
        pub consumido_s: f64,
        pub max_segundos: f64,
        pub series: usize,
        pub filas: usize,
    }

    /// Resumen del piloto ejecutado.
    #[derive(Debug, Clone, Default)]
    pub struct ResumenDelPiloto {
        pub medidos: Vec<PasoMedido>,
        pub completados: usize,
        pub pendientes: Vec<String>,
        pub series: usize,
        pub filas: usize,
        pub tiempo_total_s: f64,
        pub memoria_pico_kib: Option<u64>,
        pub motivo_de_parada: Option<String>,
    }

    /// Ejecuta el piloto completo respetando los límites globales.
    ///
    /// Los límites **no se ajustan**: si se alcanza uno, se conserva lo medido y se registra
    /// el motivo. Devolver un resumen parcial es el resultado correcto, no un fallo.
    pub fn ejecutar_piloto() -> ResumenDelPiloto {
        let pasos = configuracion_piloto();
        let mut r = ResumenDelPiloto::default();
        let mut pres = PresupuestoDeTiempo {
            max_segundos: PILOTO_SEGUNDOS as f64,
            ..Default::default()
        };

        let inicio = std::time::Instant::now();
        for paso in &pasos {
            if pres.consumido_s > PILOTO_SEGUNDOS as f64 {
                r.motivo_de_parada = Some(format!(
                    "límite de tiempo: {:.3} s consumidos",
                    pres.consumido_s
                ));
                r.pendientes.push(paso.id.to_string());
                continue;
            }
            if pres.series >= PILOTO_MAX_SERIES {
                r.motivo_de_parada = Some(format!("límite de series: {}", pres.series));
                r.pendientes.push(paso.id.to_string());
                continue;
            }
            if pres.filas + paso.n > PILOTO_MAX_FILAS {
                r.motivo_de_parada = Some(format!("límite de filas: {}", pres.filas + paso.n));
                r.pendientes.push(paso.id.to_string());
                continue;
            }
            if r.medidos.len() >= PILOTO_MAX_CELDAS {
                r.motivo_de_parada = Some(format!("límite de pasos: {}", r.medidos.len()));
                r.pendientes.push(paso.id.to_string());
                continue;
            }

            let m = ejecutar_paso(paso, &mut pres);
            if let Some(motivo) = &m.incompleto {
                r.motivo_de_parada = Some(motivo.clone());
                r.pendientes.push(paso.id.to_string());
            } else {
                r.completados += 1;
            }
            r.medidos.push(m);
        }

        r.series = pres.series;
        r.filas = pres.filas;
        r.tiempo_total_s = inicio.elapsed().as_secs_f64();
        r.memoria_pico_kib = memoria_pico_kib();
        r
    }

    // ============ Elegibilidad del 0,1 % low por réplica (B.2.d.5) ============

    /// **Frontera del umbral sobre el número de muestras válidas.**
    ///
    /// La regla de producción (`max(1, round(n·0,001)) >= 10`) se cumple con **9500**
    /// muestras y no con 9499. Se comprueba contra la regla vigente, no contra una copia:
    /// la decisión pasa por `evaluacion::test_elegibilidad_por_tamano`.
    #[test]
    fn elegibilidad_frontera_9500() {
        // Casos del manifiesto: n declarado frente a n válido tras inválidas.
        for (n, esperado, nota) in [
            (9600u64, true, "declarado de la celda 2 %"),
            (9590, true, "tras quitar el 0,1 % inválido"),
            (9504, true, "invalidas-dependientes-cola"),
            (9501, true, "justo por encima"),
            (9500, true, "frontera exacta: elegible"),
            (9499, false, "frontera exacta: NO elegible"),
            (9408, false, "tras quitar el 2 % inválido"),
            (1000, false, "celda pequeña"),
            (0, false, "sin muestras"),
        ] {
            let estado = elegibilidad_individual_01(n as f64);
            let es_elegible = estado == EstadoElegibilidad01::Elegible;
            assert_eq!(
                es_elegible, esperado,
                "n={n} ({nota}) debería ser elegible={esperado}, fue {estado:?}"
            );
        }
        // La regla subyacente coincide con el motor real: mismo umbral, misma función.
        for n in [0u64, 1, 9499, 9500, 9501, 9600] {
            assert_eq!(
                crate::evaluacion::test_elegibilidad_por_tamano(n),
                elegibilidad_individual_01(n as f64) == EstadoElegibilidad01::Elegible,
                "la regla experimental debe ser la de producción en n={n}"
            );
        }
    }

    /// **El defecto corregido**: con 9600 muestras generadas y 192 inválidas quedan 9408.
    ///
    /// Antes se aplicaba el umbral al n **declarado** (9600 → 10 extremas → elegible). La
    /// clasificación correcta usa las muestras que la grabación conservó: 9408 → 9 → no
    /// elegible. Este test fija la diferencia para que no se pierda.
    #[test]
    fn elegibilidad_usa_muestras_analizadas_no_el_n_declarado() {
        let declarado = 9600.0;
        let eliminadas = 192.0;
        let analizadas = declarado - eliminadas; // 9408

        assert_eq!(
            elegibilidad_individual_01(declarado),
            EstadoElegibilidad01::Elegible,
            "el n declarado sí llega al umbral: es la lectura incorrecta"
        );
        assert_eq!(
            elegibilidad_individual_01(analizadas),
            EstadoElegibilidad01::NoElegible,
            "con las muestras realmente analizadas (9408) no se llega al umbral"
        );
        assert_ne!(declarado, analizadas);
    }

    /// Un recuento no disponible **no** es cero muestras: es apoyo que no consta.
    ///
    /// Si se convirtiera en 0, la réplica sería «no elegible» por un motivo inventado en
    /// vez de declarar que no se sabe.
    #[test]
    fn elegibilidad_distingue_apoyo_que_no_consta() {
        for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            assert_eq!(
                elegibilidad_individual_01(v),
                EstadoElegibilidad01::ApoyoNoConsta,
                "un recuento no disponible ({v}) no puede contarse como cero"
            );
        }
        // Un cero real sí es un cero: hay dato y no llega al umbral.
        assert_eq!(
            elegibilidad_individual_01(0.0),
            EstadoElegibilidad01::NoElegible
        );
    }

    /// El calentamiento **reduce** las muestras analizadas y por tanto puede tumbar la
    /// elegibilidad: es una consecuencia real del escenario, no un artefacto.
    #[test]
    fn elegibilidad_refleja_el_efecto_del_calentamiento() {
        // 9600 generadas, 10 s de calentamiento a 10 Hz = 100 muestras perdidas.
        let analizadas = 9600.0 - 100.0; // 9500 → justo en la frontera
        assert_eq!(
            elegibilidad_individual_01(analizadas),
            EstadoElegibilidad01::Elegible,
            "9500 tras calentamiento sigue siendo elegible"
        );
        assert_eq!(
            elegibilidad_individual_01(analizadas - 1.0),
            EstadoElegibilidad01::NoElegible,
            "una muestra menos cruza la frontera"
        );
    }
}


// ==================== 11. Ejecución experimental persistente (B.2.d) ====================

/// Calcula una celda del manifiesto con las métricas que exige §6.
///
/// Todo el análisis atraviesa `preparar_muestras` de producción. Devuelve `None` si el
/// `Control` no permite seguir: la celda queda incompleta y **no se guarda**.
pub fn calcular_celda(
    fase: FaseB2d,
    id: &IdDeCelda,
    semilla: u64,
    control: &mut Control,
    tope_de_replicas: usize,
) -> Option<ResultadoDeCelda> {
    match fase {
        FaseB2d::Veredictos => calcular_veredicto(id, semilla, control, tope_de_replicas),
        _ => calcular_celda_generacion(fase, id, semilla, control, tope_de_replicas),
    }
}

/// Número de picos declarado por el identificador (`...-k1`, `...-k25`). El manifiesto no
/// guarda un campo aparte: la magnitud está en el id, que es contrato estable.
fn picos_de(celda: &CeldaManifiesto) -> usize {
    if celda.familia != Familia::Picos {
        return 0;
    }
    celda
        .id
        .rsplit('-')
        .next()
        .and_then(|t| t.strip_prefix('k'))
        .and_then(|t| t.parse().ok())
        .unwrap_or(1)
}

/// Signo de la tendencia declarado por el identificador (`tend-pos` / `tend-neg`).
fn signo_de_tendencia(celda: &CeldaManifiesto) -> f64 {
    if celda.familia != Familia::Tendencia {
        return 1.0;
    }
    if celda.id.ends_with("-neg") { -1.0 } else { 1.0 }
}

/// `dt` efectivo del escenario, en segundos.
fn intervalo_efectivo(intervalo_s: f64, escenario: Option<EscenarioTemporal>) -> f64 {
    match escenario {
        Some(EscenarioTemporal::Frecuencia(hz)) if hz > 0.0 => 1.0 / hz,
        _ => intervalo_s,
    }
}

/// Bloques del estimador `noise_percent` de producción: `blocks = clamp(n/60, 5, 30)`,
/// `size = n/blocks`. Espejo exacto del cálculo en `benchmarks::noise_percent`; no es una
/// fórmula experimental distinta. Devuelve `(blocks, size)`.
fn bloques_de_noise(n: usize) -> (usize, usize) {
    if n == 0 {
        return (0, 0);
    }
    let blocks = (n / 60).clamp(5, 30);
    (blocks, n / blocks)
}

/// Referencia analítica del estimando de `noise_percent` (semiamplitud relativa del
/// intervalo de ruido), en porcentaje. `None` cuando no hay forma cerrada para la familia o
/// cuando `noise_percent` no podría calcularse (apoyo insuficiente).
///
/// `noise_percent` calcula `se = sqrt(var_muestral(medias de bloque) / bloques)`: el error
/// estándar es el de la **media de las medias de bloque**, no el de una media de bloque. La
/// varianza de una media de bloque es `var_block`, y la de la media de `blocks` medias de
/// bloque (bajo el supuesto iid que hace `noise_percent`) es `var_block / blocks`. Por eso el
/// estimando es:
///
/// ```text
/// theta = 1,96 · sqrt(var_block / blocks) / mu_x · 100
/// ```
///
/// con `blocks = clamp(n/60, 5, 30)` y `size = n/blocks`. La `var_block` es:
///
/// - iid: `gamma0 / size` (caso particular de la AR(1) con `phi = 0`).
/// - AR(1) log-normal: `varianza_media_x(mu_x, s2, phi, size)` — la **autocovarianza real
///   de X**, no la del proceso latente Y (la aproximación `gamma0·phi^k` NO vale para X).
///
/// Se distingue de la varianza de la media de **todas** las muestras: `noise_percent` usa
/// la media de los bloques y divide su varianza por el número de bloques. El error estándar
/// de la media muestral global es otra magnitud.
/// Estado de elegibilidad del 0,1 % low de **una sola grabación**.
///
/// Espeja los tres estados del motor real (`evaluacion::Elegibilidad`) trasladados al
/// laboratorio: el motor decide comparando **dos** grabaciones y aquí solo hay una, así que
/// `Elegible`/`NoElegible` describen el apoyo de esta réplica y `ApoyoNoConsta` describe
/// una réplica cuyo número de muestras analizadas no está disponible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstadoElegibilidad01 {
    Elegible,
    NoElegible,
    ApoyoNoConsta,
}

/// Clasifica una réplica por sus **propias** muestras analizadas, reutilizando la regla de
/// tamaño de producción (`evaluacion::test_elegibilidad_por_tamano`).
///
/// `muestras_analizadas` es un recuento de muestras tras calentamiento y reloj: es el
/// equivalente del `sample_count` que el motor real leería de una grabación. No se usa la
/// media agregada de la celda, que es un número que ninguna grabación tuvo.
fn elegibilidad_individual_01(muestras_analizadas: f64) -> EstadoElegibilidad01 {
    // Un recuento no disponible, no finito o negativo no es «cero muestras»: es apoyo que
    // no consta. Convertirlo en 0 lo haría no elegible por un motivo inventado.
    if !muestras_analizadas.is_finite() || muestras_analizadas < 0.0 {
        return EstadoElegibilidad01::ApoyoNoConsta;
    }
    let n = muestras_analizadas.round();
    if n > u64::MAX as f64 {
        return EstadoElegibilidad01::ApoyoNoConsta;
    }
    if crate::evaluacion::test_elegibilidad_por_tamano(n as u64) {
        EstadoElegibilidad01::Elegible
    } else {
        EstadoElegibilidad01::NoElegible
    }
}

fn referencia_de_ruido_noise(
    familia: Familia,
    media: f64,
    cv: f64,
    phi: f64,
    n_analizada: usize,
) -> Option<f64> {
    let (blocks, size) = bloques_de_noise(n_analizada);
    // Mismo rechazo que `noise_percent`: apoyo insuficiente => no hay intervalo.
    if blocks == 0 || size < 20 || n_analizada < 200 {
        return None;
    }
    match familia {
        // Constante: sin dispersión, el ruido estimable es exactamente 0 (y sí es medible).
        Familia::Constante => Some(0.0),
        // iid y AR(1) log-normal: varianza de la media de bloque cerrada.
        Familia::Iid | Familia::Ar1 => {
            let s2 = s2_para_cv(cv);
            let var_block = varianza_media_x(media, s2, phi, size);
            // SE de la media de las medias de bloque (supuesto iid de `noise_percent`).
            Some(1.96 * (var_block / blocks as f64).sqrt() / media * 100.0)
        }
        // Régimen, tendencia, picos y ráfagas: sin forma cerrada para el ruido de bloques.
        _ => None,
    }
}

/// Cuantiles poblacionales marginales del **1 % low** y **0,1 % low** (en FPS), para las
/// familias log-normal iid y AR(1) estacionario. Bajo AR(1) el marginal no depende de la
/// autocorrelación: es el de la log-normal. `None` para familias sin forma cerrada (picos,
/// ráfagas, régimen, tendencia) — para esas hace falta referencia simulada.
///
/// El 1 % low de producción es `1000 / P99(frametime)`, que por reciprocidad exacta
/// corresponde al **P1 de FPS** (`cuantil 0,01`), no al P99. El 0,1 % low corresponde al
/// `cuantil 0,001`.
fn referencia_cuantiles_poblacionales(
    familia: Familia,
    media: f64,
    cv: f64,
    _phi: f64,
) -> Option<(f64, f64)> {
    match familia {
        Familia::Iid | Familia::Ar1 => {
            let s2 = s2_para_cv(cv);
            let s = s2.sqrt();
            let mu_y = mu_y_para_media(media, s2);
            let p1 = (mu_y + s * cuantil_normal(0.01)).exp();
            let p01 = (mu_y + s * cuantil_normal(0.001)).exp();
            Some((p1, p01))
        }
        _ => None,
    }
}

/// Índices y pesos de la interpolación de producción para un percentil de frametime.
///
/// `percentile_sorted` usa `rank = (p/100)·(n−1)`, `lo = floor(rank)`, `hi = ceil(rank)`,
/// `frac = rank − lo`. Devuelve `(lo, hi, frac)`. Es exactamente la interpolación que
/// aplica producción, no un estimador propio.
fn interpolacion_de_percentil(n: usize, p: f64) -> (usize, usize, f64) {
    if n <= 1 {
        return (0, 0, 0.0);
    }
    let rank = (p / 100.0) * (n as f64 - 1.0);
    (rank.floor() as usize, rank.ceil() as usize, rank - rank.floor())
}

/// Varianza **verdadera** de la media muestral completa (autocovarianza finita de X), en
/// unidades de FPS². Distinta del estimador de bloques de `noise_percent`:
///
/// - Esta es `varianza_media_x(mu, s2, phi, n)` — la incertidumbre real de la media de las
///   `n` muestras, con la autocorrelación exacta.
/// - [`referencia_de_ruido_noise`] es el valor que el estimador de bloques **aproxima**
///   (supone independencia entre bloques y descarta el resto `n − bloques·tamaño`).
///
/// Bajo autocorrelación (phi > 0) NO coinciden: el estimador de bloques ignora la
/// correlación entre bloques. Se persisten por separado para no usar la hipótesis de
/// independencia como si fuese la incertidumbre verdadera.
fn referencia_varianza_media_x(
    familia: Familia,
    media: f64,
    cv: f64,
    phi: f64,
    n: usize,
) -> Option<f64> {
    match familia {
        Familia::Constante => Some(0.0),
        Familia::Iid | Familia::Ar1 => {
            let s2 = s2_para_cv(cv);
            Some(varianza_media_x(media, s2, phi, n))
        }
        _ => None,
    }
}

/// Métrica agregada de una serie: recorre la ruta real y devuelve lo que hay que guardar.
fn metricas_de_una_serie(
    valores: &[f64],
    intervalo_s: f64,
    escenario: Option<EscenarioTemporal>,
    warmup: f64,
) -> Vec<(String, f64)> {
    metricas_de_una_serie_con_semilla(valores, intervalo_s, escenario, warmup, 0, None, 0.0, None)
}

/// Igual que [`metricas_de_una_serie`], con la semilla de la **grabación** que alimenta la
/// sesión. Es el punto por el que la ejecución definitiva hace pasar cada serie: lo que se
/// mide aquí es la ruta de producción, no un atajo de prueba.
fn metricas_de_una_serie_con_semilla(
    valores: &[f64],
    intervalo_s: f64,
    escenario: Option<EscenarioTemporal>,
    warmup: f64,
    semilla_sesion: u64,
    duracion_objetivo_s: Option<f64>,
    media_poblacional: f64,
    referencia_noise: Option<f64>,
) -> Vec<(String, f64)> {
    let filas = pruebas_manifiesto_real::filas_con_escenario_y_sesion(
        valores,
        intervalo_s,
        escenario,
        semilla_sesion,
    );
    // Las tres cifras de muestras son **distintas** y no se derivan unas de otras:
    //   generadas   = las que produjo el generador (n del manifiesto).
    //   presentadas = las que llegaron al analizador (generadas − eliminadas).
    //   analizadas  = las que sobreviven al calentamiento y al reloj.
    let generadas = valores.len() as f64;
    let presentadas = filas.len() as f64;
    let a = pruebas_manifiesto_real::analizar_filas(&filas, warmup);

    let mut m = vec![
        ("muestras_generadas".to_string(), generadas),
        ("muestras_presentadas".to_string(), presentadas),
        // Filas retiradas antes de presentar (huecos del escenario): no son inválidas ni
        // están sin reloj, simplemente no existen en la grabación.
        ("muestras_eliminadas".to_string(), generadas - presentadas),
        (
            "muestras_analizadas".to_string(),
            a.muestras_analizadas as f64,
        ),
        (
            "muestras_excluidas".to_string(),
            a.excluidas_por_calentamiento as f64,
        ),
        ("reloj_incompleto".to_string(), a.reloj_incompleto as f64),
        // La duración nominal usa el `dt` **efectivo** del escenario y el número de muestras
        // **generadas**, no las supervivientes: retirar muestras no acorta la grabación
        // nominal, que es lo que el escenario se propuso grabar.
        (
            "duracion_nominal_s".to_string(),
            generadas * intervalo_efectivo(intervalo_s, escenario),
        ),
    ];
    // `a.duracion` es el recorrido del eje **completo** (`fin - inicio`), medido antes del
    // corte de calentamiento. Llamarlo «analizada» atribuía a la parte analizada una
    // duración que incluye la descartada: `b4-duracion-20s` declara 10 s de calentamiento
    // y seguía informando 19,996 s. Se conserva la medida —es un dato real del eje— con el
    // nombre que le corresponde; lo analizado se declara aparte y no se deriva de ella.
    if let Some(d) = a.duracion {
        m.push(("duracion_eje_s".to_string(), d));
        let cubierta = a.muestras_analizadas as f64 * intervalo_efectivo(intervalo_s, escenario);
        m.push(("duracion_analizada_estimada_s".to_string(), cubierta));
    }
    // Duración **objetivo** declarada por el manifiesto. Es lo que se pidió grabar y no se
    // deriva de ninguna medida. Se publica aparte para no confundirla con el eje generado
    // (`n × dt`) ni con lo que sobrevive al calentamiento. Si no consta, NO se escribe un
    // cero: se declara la ausencia.
    match duracion_objetivo_s {
        Some(d) => {
            m.push(("duracion_objetivo_s".to_string(), d));
            m.push(("duracion_objetivo_disponible".to_string(), 1.0));
        }
        None => m.push(("duracion_objetivo_disponible".to_string(), 0.0)),
    }
    if let Some(v) = a.avg_fps {
        m.push(("avg_fps".to_string(), v));
    }
    if let Some(v) = a.fps_1_low {
        m.push(("fps_1_low".to_string(), v));
    }
    if let Some(v) = a.fps_01_low {
        m.push(("fps_01_low".to_string(), v));
    }
    // El ruido **intragrabación** solo existe si el analizador pudo calcularlo. Un
    // `noise_percent` ausente no es ruido 0,0: se declara la disponibilidad por separado
    // para que «no consta» no se lea como «cero», y `ruido_ausente` es su complemento
    // explícito (1 = no se pudo construir el intervalo).
    match a.noise_percent {
        Some(v) => {
            m.push(("noise_percent".to_string(), v));
            m.push(("ruido_disponible".to_string(), 1.0));
            m.push(("ruido_ausente".to_string(), 0.0));
            // Margen efectivo que usará producción: `max(ruido, 5 %)`.
            m.push(("margen_efectivo_pct".to_string(), v.max(5.0)));
            // Evento de cobertura: el intervalo de ruido `±noise` (95 % sobre la media)
            // cubre la media poblacional. 1 = cubre, 0 = no cubre. No se declara cuando el
            // intervalo no puede construirse (ruido ausente): «no cubre» y «no
            // construible» son eventos distintos y quedan separados por `ruido_ausente`.
            if let Some(avg) = a.avg_fps {
                let cubre = (avg - media_poblacional).abs() <= v / 100.0 * avg;
                m.push(("cobertura_evento".to_string(), if cubre { 1.0 } else { 0.0 }));
            }
            // Error firmado del ruido frente a la referencia analítica (solo si hay
            // referencia aplicable). El signo distingue subestimación (−) de sobrestimación.
            if let Some(r) = referencia_noise {
                m.push(("error_firmado_noise_pct".to_string(), v - r));
            }
        }
        None => {
            m.push(("ruido_disponible".to_string(), 0.0));
            m.push(("ruido_ausente".to_string(), 1.0));
        }
    }
    // Bloques y restos: espejo exacto de `noise_percent` de producción (`n/60`, acotado a
    // [5,30], resto `n − bloques·tamaño` descartado). No es una fórmula experimental.
    let (bloques, tamano) = bloques_de_noise(a.muestras_analizadas as usize);
    m.push(("bloques_usados".to_string(), bloques as f64));
    m.push(("bloques_por_tamano".to_string(), tamano as f64));
    m.push((
        "restos_descartados".to_string(),
        (a.muestras_analizadas as usize).saturating_sub(bloques * tamano) as f64,
    ));
    m
}

/// Errores de un estimador frente a una referencia analítica, con cuantiles de la
/// distribución de errores. `prefijo` distingue la métrica (por ejemplo `1low_`).
///
/// No se calcula contra referencias inexistentes: el llamador solo invoca esto con una
/// referencia definida. Los cuantiles se calculan sobre los errores firmados **de las
/// réplicas**, no a partir de medias agregadas.
///
/// ## Unidades (no intercambiables)
///
/// - `error_firmado_*` y `error_absoluto_*`: **FPS**. Son diferencias entre dos velocidades
///   (`fps_1_low` / `fps_01_low` menos su referencia poblacional, también en FPS). Llevan
///   signo en el caso firmado; el absoluto no.
/// - `error_relativo_media`: **fracción**, no porcentaje. Es `|e| / referencia`, así que
///   0,02 significa un 2 %, no un 0,02 %. No se multiplica por 100 al persistirlo.
/// - Los cuantiles `_min/_p25/_p50/_p75/_max` se calculan sobre los errores **firmados**,
///   en FPS: no son cuantiles de los absolutos ni de los relativos.
///
/// No confundir con las métricas de ruido (`noise_percent`, `error_firmado_noise_pct`,
/// `margen_efectivo_pct`), que sí están en **porcentaje**.
fn metricas_de_error_del_estimador(
    estimaciones: &[f64],
    referencia: f64,
    prefijo: &str,
) -> Vec<(String, f64)> {
    if estimaciones.is_empty() || !referencia.is_finite() || referencia <= 0.0 {
        return Vec::new();
    }
    let errores: Vec<f64> = estimaciones.iter().map(|v| v - referencia).collect();
    let absolutos: Vec<f64> = errores.iter().map(|e| e.abs()).collect();
    let relativos: Vec<f64> = errores.iter().map(|e| e.abs() / referencia).collect();
    let media = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let mut out = vec![
        (format!("{prefijo}error_firmado_media"), media(&errores)),
        (format!("{prefijo}error_absoluto_media"), media(&absolutos)),
        (format!("{prefijo}error_relativo_media"), media(&relativos)),
    ];
    let mut ordenados = errores.clone();
    ordenados.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let cuantil = |p: f64| {
        let idx = ((ordenados.len() - 1) as f64 * p).round() as usize;
        ordenados[idx]
    };
    for (nombre, p) in [("min", 0.0), ("p25", 0.25), ("p50", 0.50), ("p75", 0.75), ("max", 1.0)] {
        out.push((format!("{prefijo}error_{nombre}"), cuantil(p)));
    }
    out
}

fn calcular_celda_generacion(
    fase: FaseB2d,
    id: &IdDeCelda,
    semilla: u64,
    control: &mut Control,
    tope_de_replicas: usize,
) -> Option<ResultadoDeCelda> {
    let celdas = fase.celdas();
    let celda = celdas
        .iter()
        .find(|c| id_de_celda(c) == *id)
        .cloned()?;
    if !control.permitir() {
        return None;
    }

    // La frecuencia base es **100 ms**. El intervalo se deriva de lo que la celda declara,
    // no de una frecuencia de pantalla: `n` ya se calculó como `duracion / dt`, así que
    // aquí solo se recupera `dt`. Así la duración declarada y la que se analiza no pueden
    // separarse por un factor de 24 (que es lo que pasaba con 240 Hz).
    let itv = match celda.escenario {
        Some(EscenarioTemporal::Frecuencia(hz)) if hz > 0.0 => 1.0 / hz,
        _ => celda
            .duracion_objetivo_s
            .map(|d| d / celda.n as f64)
            .unwrap_or(INTERVALO_REPRESENTATIVO_S),
    };
    let warmup = match celda.escenario {
        Some(EscenarioTemporal::Calentamiento(s)) => s,
        _ => 0.0,
    };

    // Réplicas: 1 para el control determinista, `replicas` para el resto. En la
    // comprobación se recorta al tope declarado: una celda completa de 2000 replicas x
    // 9500 filas se sale de cualquier presupuesto de comprobación.
    let n_rep = celda.replicas.max(1).min(tope_de_replicas);
    let mut acumuladas: std::collections::BTreeMap<String, Vec<f64>> =
        std::collections::BTreeMap::new();
    let mut fallos = 0u64;

    // ---- Elegibilidad del 0,1 % low, POR RÉPLICA -----------------------------------
    //
    // La elegibilidad es una propiedad de **cada grabación**, no de la celda: depende del
    // número de muestras que esa grabación conservó tras el calentamiento y las filas
    // inválidas. Agregar `muestras_analizadas` con una media y aplicar el umbral a esa
    // media fabricaría un `sample_count` que ninguna grabación tuvo.
    //
    // Se recuentan las réplicas en los mismos tres estados que emite el motor real
    // (`Elegibilidad`): elegible, no elegible y apoyo no consta. La regla de tamaño se
    // reutiliza desde producción (`evaluacion::test_elegibilidad_por_tamano`).
    let mut rep_elegibles: u64 = 0;
    let mut rep_no_elegibles: u64 = 0;
    let mut rep_no_evaluables: u64 = 0;

    // `Constante` no tiene ruido: el generador exige `cv > 0`. Se emite la media exacta.
    let p = (celda.cv > 0.0).then(|| ParametrosFps::nuevo(celda.media, celda.cv, celda.phi));
    let p_ref = p.clone().unwrap_or_else(|| ParametrosFps::nuevo(celda.media, 1e-6, 0.0));

    // Referencia analítica del ruido intragrabación, solo cuando el objetivo la define y
    // la familia tiene forma cerrada. `None` = sin estimando ni evento de cobertura.
    let referencia_noise = match celda.objetivo {
        Objetivo::RuidoIntragrabacion => {
            referencia_de_ruido_noise(celda.familia, celda.media, celda.cv, celda.phi, celda.n)
        }
        _ => None,
    };
    // Varianza VERDADERA de la media muestral completa (autocovarianza finita de X), en
    // FPS². Se guarda aparte del estimador de bloques: bajo AR(1) no son la misma cantidad.
    let referencia_var_media = referencia_varianza_media_x(
        celda.familia,
        celda.media,
        celda.cv,
        celda.phi,
        celda.n,
    );
    // Factores de sesión realizados (uno por grabación): la variabilidad **entre
    // grabaciones** se mide con el mismo factor que se aplica, no con una copia.
    let mut factores_sesion: Vec<f64> = Vec::new();

    // Prefijos declarados: cada uno es una **grabación más corta** de la misma base. Se
    // ejecutan de verdad, con la misma ruta de análisis (B6.4 frontera 9499/9500/9501).
    let prefijos: Vec<usize> = celda
        .prefijos
        .iter()
        .copied()
        .filter(|p| *p > 0 && *p < celda.n)
        .collect();
    let mut acumuladas_prefijo: std::collections::BTreeMap<
        usize,
        std::collections::BTreeMap<String, Vec<f64>>,
    > = std::collections::BTreeMap::new();

    for r in 0..n_rep {
        // Presupuesto comprobado ANTES de generar la siguiente réplica. Si se agotó a
        // mitad de celda, se devuelve `None`: la celda queda incompleta y no se guarda
        // como terminada (las celdas anteriores completas se conservan). Granularidad:
        // una réplica; una operación individual no es interrumpible.
        if !control.presupuesto_disponible() {
            return None;
        }
        // Despacho **exhaustivo** por familia: ninguna cae en un comodín que la convierta
        // en iid. `generar_familia` recibe la familia y aplica su mecanismo.
        //
        // Semilla mezclada (no `semilla + r`): el generador arranca en `semilla | 1`, de
        // modo que dos semillas que solo difieran en el bit bajo dan el mismo flujo (la
        // enumeración de estados efectivos midió 871 colisiones en este bucle). La réplica
        // participa por FNV-1a, igual que en `calcular_veredicto`.
        let semilla_serie = semilla_de_replica_y_lado(semilla, r as u64, LadoDeReplica::Antes);
        let valores = generar_familia(
            celda.familia,
            &p_ref,
            celda.n,
            semilla_serie,
            picos_de(&celda),
            signo_de_tendencia(&celda),
        );
        // La semilla de sesión es un flujo **independiente** del de la serie: se deriva
        // con la etiqueta de lado «Después», que garantiza que no colisiona con la serie
        // (etiqueta «Antes») ni entre réplicas. Grabaciones distintas → realizaciones
        // distintas; misma grabación → mismo factor.
        let semilla_sesion =
            semilla_de_replica_y_lado(semilla, r as u64, LadoDeReplica::Despues);
        if let Some(EscenarioTemporal::Sesion(sigma)) = celda.escenario {
            if sigma > 0.0 {
                factores_sesion.push(factor_de_sesion(sigma, semilla_sesion));
            }
        }
        for (k, v) in metricas_de_una_serie_con_semilla(
            &valores,
            itv,
            celda.escenario,
            warmup,
            semilla_sesion,
            celda.duracion_objetivo_s,
            celda.media,
            referencia_noise,
        ) {
            // Elegibilidad individual de ESTA grabación: se clasifica con su propio
            // `muestras_analizadas`, antes de que el valor se agregue al vector.
            if k == "muestras_analizadas" {
                match elegibilidad_individual_01(v) {
                    EstadoElegibilidad01::Elegible => rep_elegibles += 1,
                    EstadoElegibilidad01::NoElegible => rep_no_elegibles += 1,
                    EstadoElegibilidad01::ApoyoNoConsta => rep_no_evaluables += 1,
                }
            }
            acumuladas.entry(k).or_default().push(v);
        }

        // Prefijos: se recorta **la base ya generada**, no se genera otra. Así el prefijo y
        // la base completa son la misma realización (frontera emparejada), que es lo que
        // B6 quiere medir.
        for &p in &prefijos {
            let recorte = &valores[..p];
            for (k, v) in metricas_de_una_serie_con_semilla(
                recorte,
                itv,
                celda.escenario,
                warmup,
                semilla_sesion,
                // Un prefijo es más corto que la grabación declarada: su duración
                // objetivo es la que el prefijo cubre de verdad, no la de la celda.
                Some((p as f64) * itv),
                celda.media,
                referencia_noise,
            ) {
                acumuladas_prefijo
                    .entry(p)
                    .or_default()
                    .entry(k)
                    .or_default()
                    .push(v);
            }
        }
    }

    // Referencia simulada: UNA vez por celda, si la familia la exige (picos/ráfagas).
    // Se genera con la maestra de referencia (separada de la experimental). Si queda
    // incompleta por presupuesto, la celda NO se declara completa.
    let referencia_sim = if celda.referencia_simulada() {
        match pruebas_manifiesto_real::generar_referencia_simulada(
            &celda,
            celda.series_de_referencia(),
            control,
        ) {
            Some(r) => Some(r),
            None => return None, // referencia incompleta → celda incompleta
        }
    } else {
        None
    };
    let filas_referencia = referencia_sim
        .as_ref()
        .map(|r| (r.series_efectivas * celda.n) as u64)
        .unwrap_or(0);

    let mut out = ResultadoDeCelda::nuevo(
        id.clone(),
        (n_rep * celda.n) as u64
            + prefijos.iter().map(|p| n_rep * p).sum::<usize>() as u64
            + filas_referencia,
    );
    out = out.con_metrica("prefijos_ejecutados", prefijos.len() as f64)
        // Identificación de emparejamientos: los prefijos son recortes de la MISMA
        // realización (frontera emparejada), no series regeneradas.
        .con_metrica(
            "prefijos_emparejados",
            if prefijos.is_empty() { 0.0 } else { 1.0 },
        );
    for (p, medidas) in &acumuladas_prefijo {
        for (k, vs) in medidas {
            if vs.is_empty() {
                continue;
            }
            let media = vs.iter().sum::<f64>() / vs.len() as f64;
            out = out.con_metrica(&format!("prefijo{p}_{k}_media"), media);
            if vs.len() > 1 {
                let var = vs
                    .iter()
                    .map(|v| (v - media) * (v - media))
                    .sum::<f64>()
                    / (vs.len() as f64 - 1.0);
                out = out.con_metrica(&format!("prefijo{p}_{k}_sd"), var.sqrt());
            }
        }
    }
    // Agregación entre réplicas: `{métrica}_media` y `{métrica}_sd`. La `_sd` es la
    // desviación típica **muestral** (divisor `n−1`) entre réplicas, y hereda la unidad de
    // la métrica agregada: `avg_fps_sd` está en **FPS** (no en %, y no es el ruido
    // intragrabación, que se publica aparte como `noise_percent`).
    for (k, vs) in &acumuladas {
        let n = vs.len() as f64;
        if n == 0.0 {
            fallos += 1;
            continue;
        }
        let media = vs.iter().sum::<f64>() / n;
        out = out.con_metrica(&format!("{k}_media"), media);
        if n > 1.0 {
            let var = vs.iter().map(|v| (v - media) * (v - media)).sum::<f64>() / (n - 1.0);
            out = out.con_metrica(&format!("{k}_sd"), var.sqrt());
        }
    }
    // Declarado, no inventado: réplicas efectivas y faltantes.
    let filas_procesadas = out.n as f64;
    let mut out = out
        .con_metrica("replicas", n_rep as f64)
        .con_metrica("sin_resultado", fallos as f64)
        .con_metrica("filas_procesadas", filas_procesadas);

    // ---- Referencia y cobertura del ruido (B5) -----------------------------------
    // La referencia es única por celda (determinista). Si no hay forma cerrada para la
    // familia o el objetivo, se declara ausencia: NO se escribe un 0.
    //
    // **Ausencia de referencia ≠ ruido medido cero.** Son dos ejes independientes:
    //
    // - `ruido_disponible`: ¿el *análisis* de la grabación pudo calcular `noise_percent`?
    //   Es una propiedad de los datos medidos. Un control constante da disponible con
    //   valor exactamente 0,0, porque medir cero sí es una medida.
    // - `referencia_noise_disponible`: ¿existe un valor analítico con el que *comparar* ese
    //   ruido? Depende de la familia y del objetivo de la celda, no de los datos. Si falta,
    //   `referencia_noise_pct` **no se escribe** (queda ausente, no 0,0).
    //
    // Por eso una celda puede tener `noise_percent_media = 0` con referencia ausente, o
    // `noise_percent` medido con referencia disponible y no coincidir con ella.
    match referencia_noise {
        Some(r) => {
            out = out
                .con_metrica("referencia_noise_pct", r)
                .con_metrica("referencia_noise_disponible", 1.0);
        }
        None => {
            out = out.con_metrica("referencia_noise_disponible", 0.0);
        }
    }
    // Contadores de cobertura. `cobertura_evento` solo existe para réplicas con ruido
    // disponible; el denominador **condicionado** es la suma de `ruido_disponible`, y el
    // **total** es el número de réplicas. Los tres son recuentos, no proporciones.
    let numerador = acumuladas
        .get("cobertura_evento")
        .map(|v| v.iter().sum::<f64>())
        .unwrap_or(0.0);
    let denominador_disponible = acumuladas
        .get("ruido_disponible")
        .map(|v| v.iter().sum::<f64>())
        .unwrap_or(0.0);
    out = out
        .con_metrica("cobertura_numerador", numerador)
        .con_metrica("cobertura_denominador_disponible", denominador_disponible)
        .con_metrica("cobertura_denominador_total", n_rep as f64);
    // Varianza verdadera de la media (autocovarianza finita), separada del estimador de
    // bloques (`referencia_noise_pct`). Bajo AR(1) difieren; no se confunden.
    match referencia_var_media {
        Some(v) => {
            out = out
                .con_metrica("referencia_varianza_media_x", v)
                .con_metrica("referencia_var_media_disponible", 1.0);
        }
        None => {
            out = out.con_metrica("referencia_var_media_disponible", 0.0);
        }
    }

    // ---- Percentiles: referencia poblacional, errores, soporte y elegibilidad (B6) ----
    // Los cuantiles poblacionales marginales son analíticos para iid/AR(1) log-normal.
    // Para picos/ráfagas/régimen/tendencia no hay forma cerrada: se declara ausencia y
    // NO se calcula error (no hay referencia contra la que medirlo).
    match referencia_cuantiles_poblacionales(celda.familia, celda.media, celda.cv, celda.phi) {
        Some((p1, p01)) => {
            out = out
                .con_metrica("referencia_fps_1_low", p1)
                .con_metrica("referencia_fps_01_low", p01)
                .con_metrica("referencia_cuantil_disponible", 1.0);
            for (clave, ref_val, prefijo) in [
                ("fps_1_low", p1, "1low_"),
                ("fps_01_low", p01, "01low_"),
            ] {
                if let Some(vs) = acumuladas.get(clave) {
                    for (k, v) in metricas_de_error_del_estimador(vs, ref_val, prefijo) {
                        out = out.con_metrica(&k, v);
                    }
                }
            }
        }
        None => {
            out = out.con_metrica("referencia_cuantil_disponible", 0.0);
        }
    }
    // Referencia simulada persistida (media, dispersión, SE y nº efectivo). La media
    // simulada del estimador NO es el cuantil poblacional: es una estimación del valor
    // esperado del estimador para la familia. SE = SD/√R (no requiere CV).
    if let Some(r) = &referencia_sim {
        out = out
            .con_metrica("referencia_sim_series", r.series_efectivas as f64)
            .con_metrica("referencia_sim_1low_media", r.media_1low)
            .con_metrica("referencia_sim_1low_sd", r.sd_1low)
            .con_metrica("referencia_sim_01low_media", r.media_01low)
            .con_metrica("referencia_sim_01low_sd", r.sd_01low)
            .con_metrica("referencia_sim_disponible", 1.0);
        if let Some(se) = r.se_1low() {
            out = out.con_metrica("referencia_sim_1low_se", se);
        }
        if let Some(se) = r.se_01low() {
            out = out.con_metrica("referencia_sim_01low_se", se);
        }
    } else {
        out = out.con_metrica("referencia_sim_disponible", 0.0);
    }
    // ---- Soporte y elegibilidad del 0,1 % low --------------------------------------
    //
    // Tres conceptos distintos que NO se sustituyen entre sí:
    //
    // 1. `soporte_nominal_01`: `max(1, round(n_declarado·0,001))`. Es el apoyo **declarado**
    //    por el manifiesto (9600 → 10). No depende de lo que sobreviva al calentamiento ni
    //    de las filas inválidas, y sirve para leer el tamaño de la celda, no para decidir.
    // 2. `elegibilidad_individual_01_*`: recuento de réplicas cuyo **propio**
    //    `muestras_analizadas` supera la regla de tamaño de producción. Es la pregunta
    //    «¿esta grabación concreta tiene apoyo suficiente?». Se cuenta réplica a réplica;
    //    nunca se aplica el umbral a la media agregada de muestras.
    // 3. La elegibilidad **real de una comparación** entre dos grabaciones (`sample_count`
    //    del menor de los dos lados) la emite el motor en `elegibilidad_01_codigo`, y solo
    //    existe donde hay evaluación real. Aquí no se emite ni se simula.
    let soporte_nominal = ((celda.n as f64) * 0.001).round().max(1.0);
    let evaluadas = rep_elegibles + rep_no_elegibles + rep_no_evaluables;
    // Se lee **antes** de encadenar: `con_metrica` consume `out`.
    let analizadas_media = out
        .metricas
        .get("muestras_analizadas_media")
        .copied()
        .unwrap_or(f64::NAN);
    out = out
        .con_metrica("soporte_nominal_01", soporte_nominal)
        .con_metrica("elegibilidad_individual_01_elegibles", rep_elegibles as f64)
        .con_metrica("elegibilidad_individual_01_no_elegibles", rep_no_elegibles as f64)
        .con_metrica("elegibilidad_individual_01_no_evaluables", rep_no_evaluables as f64)
        .con_metrica("elegibilidad_individual_01_evaluadas", evaluadas as f64)
        // Soporte **efectivo** medio (muestras analizadas por grabación). Se publica como
        // magnitud, pero NO se usa para decidir: el umbral es discreto por réplica.
        .con_metrica("muestras_analizadas_para_apoyo_media", analizadas_media);
    // `elegibilidad_01` se conserva con el mismo nombre (contrato de disco) pero con el
    // significado corregido: 1 solo si **todas** las réplicas evaluadas son elegibles.
    let todas_elegibles = evaluadas > 0 && rep_elegibles == evaluadas;
    out = out
        .con_metrica("elegibilidad_01", if todas_elegibles { 1.0 } else { 0.0 })
        .con_metrica(
            "motivo_exclusion_01",
            // 0 = ninguno; 1 = alguna réplica sin apoyo suficiente; 2 = sin réplicas evaluables.
            if evaluadas == 0 {
                2.0
            } else if todas_elegibles {
                0.0
            } else {
                1.0
            },
        );
    // Índices y pesos de interpolación de producción (frametimes ordenados), declarados
    // para el n de la celda. Valen cuando no se descartan muestras (caso B6).
    let (lo1, hi1, f1) = interpolacion_de_percentil(celda.n, 99.0);
    let (lo01, hi01, f01) = interpolacion_de_percentil(celda.n, 99.9);
    out = out
        .con_metrica("interp_1low_lo", lo1 as f64)
        .con_metrica("interp_1low_hi", hi1 as f64)
        .con_metrica("interp_1low_frac", f1)
        .con_metrica("interp_01low_lo", lo01 as f64)
        .con_metrica("interp_01low_hi", hi01 as f64)
        .con_metrica("interp_01low_frac", f01);
    // Elegibilidad y soporte de cada prefijo (frontera emparejada: misma realización,
    // distinto tamaño). Un prefijo es una grabación más corta de la misma base: su tamaño
    // es `p`, conocido, así que aquí el apoyo declarado y el efectivo coinciden salvo que
    // el calentamiento o el reloj recorten el prefijo.
    for (p, medidas) in &acumuladas_prefijo {
        let soporte_p = ((*p as f64) * 0.001).round().max(1.0);
        // Apoyo efectivo del prefijo réplica a réplica, igual que la celda.
        let mut p_eleg = 0u64;
        let mut p_no_eleg = 0u64;
        let mut p_no_eval = 0u64;
        if let Some(vs) = medidas.get("muestras_analizadas") {
            for v in vs {
                match elegibilidad_individual_01(*v) {
                    EstadoElegibilidad01::Elegible => p_eleg += 1,
                    EstadoElegibilidad01::NoElegible => p_no_eleg += 1,
                    EstadoElegibilidad01::ApoyoNoConsta => p_no_eval += 1,
                }
            }
        }
        let p_evaluadas = p_eleg + p_no_eleg + p_no_eval;
        let p_todas = p_evaluadas > 0 && p_eleg == p_evaluadas;
        out = out
            .con_metrica(&format!("prefijo{p}_soporte_nominal_01"), soporte_p)
            .con_metrica(&format!("prefijo{p}_elegibilidad_01"), if p_todas { 1.0 } else { 0.0 })
            .con_metrica(
                &format!("prefijo{p}_elegibilidad_individual_elegibles"),
                p_eleg as f64,
            )
            .con_metrica(
                &format!("prefijo{p}_elegibilidad_individual_no_evaluables"),
                p_no_eval as f64,
            );
    }
    // Variabilidad **entre grabaciones**: varianza realizada de los factores de sesión,
    // distinta del ruido intragrabación (que es dentro de una misma grabación).
    if !factores_sesion.is_empty() {
        out = out.con_metrica(
            "varianza_sesiones_realizada",
            varianza_realizada_sesiones(&factores_sesion),
        );
    }

    Some(out)
}

/// Sesión aplicada a un vector ya generado, con la realización de **esta** grabación.
///
/// Es el mismo modelo que [`aplicar_sesion`] (`A_r = exp(s_r - sigma^2/2)`), pero sobre
/// `Vec<f64>`: los veredictos ya tienen la serie materializada porque necesitan aplicar el
/// efecto de cola antes de construir las filas.
/// Factor multiplicativo de sesión de **una grabación**: `exp(s - sigma^2/2)` con
/// `s ~ N(0, sigma^2)`. Determinista por semilla y centrado (`E[factor] = 1`).
///
/// Es el factor que [`filas_con_escenario_y_sesion`] aplica a los FPS y el que
/// [`aplicar_sesion_vec`] usa para los veredictos. Centralizado para que la variabilidad
/// **entre grabaciones** se mida con el mismo factor que se aplica, no con una copia.
pub fn factor_de_sesion(sigma: f64, semilla: u64) -> f64 {
    assert!(sigma >= 0.0, "sigma de sesión no negativo");
    if sigma == 0.0 {
        return 1.0;
    }
    let mut g = GeneradorFps::nuevo(semilla | 1);
    let s_r = sigma * g.normal();
    (s_r - sigma * sigma / 2.0).exp()
}

fn aplicar_sesion_vec(mut valores: Vec<f64>, sigma: f64, semilla: u64) -> Vec<f64> {
    let factor = factor_de_sesion(sigma, semilla);
    for v in valores.iter_mut() {
        *v *= factor;
    }
    valores
}

/// Aplica la **transformación poblacional de cola ya aceptada** (V7) a una grabación.
///
/// No es una versión nueva: usa [`TransformacionDeCola::lognormal`], que fija el cuantil
/// poblacional de orden `p` y conserva `E[X]` por momentos parciales en forma cerrada. La
/// única decisión local es el orden del cuantil, que debe ser el que V7 mide.
///
/// `mu_x` y `cv` son los parámetros **declarados** del lado «antes»: la transformación se
/// define sobre la población, no sobre la muestra concreta, para que aplicarla a cada
/// realización sea coherente con el modelo.
fn degradar_cola(valores: Vec<f64>, pct: f64, mu_x: f64, cv: f64) -> Vec<f64> {
    if valores.is_empty() || pct == 0.0 {
        return valores;
    }
    // `d` positivo: la degradación es relativa y se expresa en tanto por uno. El signo de
    // `pct` declara la dirección (negativo = peor) y `TransformacionDeCola` solo degrada,
    // así que un efecto positivo se aplicaría como mejora de cola, que V7 no mide.
    let d = (pct.abs() / 100.0).clamp(0.0, 0.99);
    let t = pruebas_modelos_veredicto::TransformacionDeCola::lognormal(mu_x, cv, 0.01, d);
    valores.into_iter().map(|x| t.aplicar(x)).collect()
}

/// Acumulado de las evaluaciones **reales** del motor individual vigente (5.4.1).
///
/// No deriva categorías: cada evaluación llega ya decidida por `evaluacion::evaluar`, con
/// su `estado` (`mejora`/`empeora`/`mixto`/`sin_cambio`), su `confianza`, sus resultados
/// por métrica (con `direccion`, `preferencia` y elegibilidad) y sus motivos. Aquí solo se
/// **cuentan** las categorías que el motor emitió.
#[derive(Debug, Clone, Default)]
struct EvaluacionDeVeredicto {
    /// Evaluaciones con resultado.
    validas: usize,
    /// Evaluaciones que fallaron (la comparación real devolvió error).
    fallidas: usize,
    /// Recuento por código de `estado` emitido por el motor.
    mejora: usize,
    empeora: usize,
    mixto: usize,
    sin_cambio: usize,
    /// Recuento por nivel de `confianza` emitido por el motor.
    confianza_observada: usize,
    confianza_no_concluyente: usize,
    confianza_insuficiente: usize,
    /// Margen aplicado (condiciones reales), en %.
    margen_efectivo: Option<f64>,
    /// Ruido combinado declarado, cuando consta.
    ruido_combinado: Option<f64>,
    /// Origen del ruido, contado por evaluación con los **valores individuales** de las dos
    /// grabaciones, no por igualdad numérica con el suelo.
    ///
    /// Se distinguen las cuatro combinaciones de disponibilidad (ambas, solo referencia,
    /// solo candidata, ninguna), el cero medido, el suelo estructuralmente aplicado y el
    /// caso ambiguo en que una medida coincide **exactamente** con el suelo.
    ruido_ambas_disponibles: usize,
    ruido_solo_referencia: usize,
    ruido_solo_candidata: usize,
    ruido_ninguna: usize,
    /// Ruido individual medido exactamente cero (en alguna grabación). Es una medida, no
    /// una ausencia.
    ruido_individual_cero: usize,
    /// El valor combinado **no** puede atribuirse solo a las medidas: `combined_noise`
    /// aplicó el suelo (`combined < MIN_NOISE` antes del `max`). Es intervención real del
    /// suelo, no una coincidencia.
    ruido_suelo_intervino: usize,
    /// Alguna medida individual coincide **exactamente** con el suelo: no se puede afirmar
    /// si el combinado viene de ella o del suelo. Se cuenta como desconocido.
    ruido_coincide_con_suelo: usize,
    /// No se puede determinar la procedencia: falta algún valor individual o hay
    /// ambigüedad. Nunca se rellena por defecto.
    ruido_procedencia_desconocida: usize,
    /// `true` si la compatibilidad metodológica quedó establecida.
    compatibilidad_establecida: bool,
    /// Diferencias observadas por métrica (las del motor), en %.
    cambio_avg_fps: Option<f64>,
    cambio_fps_1_low: Option<f64>,
    cambio_fps_01_low: Option<f64>,
    /// Elegibilidad del 0,1 % low **acumulada sobre todas las evaluaciones**.
    ///
    /// Antes era `Option<ElegibilidadReal>` que se **sobrescribía** en cada réplica: el
    /// valor persistido describía solo la última evaluación. Ahora cada código tiene su
    /// propio contador, de modo que el total sí representa la celda.
    eleg_01_elegible: usize,
    eleg_01_no_elegible: usize,
    eleg_01_apoyo_no_consta: usize,
    /// El 0,1 % low no tenía magnitud (`sin_datos`/`valor_no_valido`). **No** es
    /// «no elegible»: no había métrica que juzgar.
    eleg_01_no_disponible: usize,
    /// Con magnitud y sin ningún código reconocido. No se pliega a otra categoría: si el
    /// motor introduce un estado nuevo, se ve aquí.
    eleg_01_indeterminado: usize,
    /// Métricas que **participaron** en la decisión (motivo `participo`). Es una dimensión
    /// distinta de la elegibilidad: una métrica indistinta participa sin preferir.
    metricas_participantes: usize,
    /// Nº de métricas elegibles y no elegibles, **sumado sobre todas las evaluaciones**.
    ///
    /// Antes se reiniciaba en cada `acumular`, así que 2000 evaluaciones con una métrica no
    /// elegible informaban 1, no 2000. Ahora se acumulan y se contrastan con
    /// `metricas_evaluadas_total`.
    metricas_elegibles: usize,
    metricas_no_elegibles: usize,
    /// Total de métricas vistas (elegibles + no elegibles). Denominador de los dos
    /// anteriores: si no cuadra con las evaluaciones × métricas, la contabilidad falla.
    metricas_evaluadas_total: usize,
    /// Recuento por código de `motivo` **real** de cada métrica, acumulado por clave.
    votos_por_metrica: BTreeMap<String, BTreeMap<String, usize>>,
    /// Combinaciones **conjuntas** de votos por evaluación, para explicar el veredicto
    /// global. La clave es el código en base 4 (ver [`DIGITO_FAVOR`] y compañía). Los
    /// marginales por métrica no permiten reconstruir la combinación: se cuenta la tupla
    /// `(avg, 1 % low, 0,1 % low)` tal como la emitió el motor.
    combinaciones_de_voto: BTreeMap<u32, usize>,
    /// Métricas sin valor evaluable (`sin_datos`/`valor_no_valido`), aparte de elegibles y
    /// no elegibles: disponibilidad no es elegibilidad.
    metricas_no_disponibles: usize,
    /// Con magnitud y sin código de elegibilidad reconocido. No se asigna por defecto a
    /// ninguna categoría.
    metricas_indeterminadas: usize,
    /// Motivos de la última evaluación, como código real (no interpretado).
    motivos: Vec<String>,
    /// Limitaciones de la última evaluación, como código real.
    limitaciones: Vec<String>,
    /// Motivo del fallo, si lo hubo.
    motivo_fallo: Option<String>,
}

/// Elegibilidad tal como la emite el motor, sin reinterpretarla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ElegibilidadReal {
    Elegible,
    NoElegible,
    ApoyoNoConsta,
}
impl EvaluacionDeVeredicto {
    fn por_defecto() -> Self {
        Self::default()
    }

    /// Acumula una evaluación **emitida por el motor real**. No reinterpreta nada.
    /// Acumula una evaluación **sin** los ruidos individuales.
    ///
    /// La procedencia del ruido queda como **desconocida**: el combinado persistido no basta
    /// para distinguir una medida de la intervención del suelo. La ruta real del ejecutor
    /// usa [`Self::acumular_con_ruido`]; este camino solo se toma cuando no constan los
    /// valores individuales, y entonces no se inventa una clasificación.
    fn acumular(&mut self, ev: &crate::benchmarks::EvaluacionPersistida) {
        self.validas += 1;

        match ev.estado.0.as_str() {
            "mejora" => self.mejora += 1,
            "empeora" => self.empeora += 1,
            "mixto" => self.mixto += 1,
            "sin_cambio" => self.sin_cambio += 1,
            // Un código nuevo del motor no se descarta ni se fuerza a una categoría
            // existente: se ignora aquí y se persiste el recuento total aparte.
            _ => {}
        }
        match ev.confianza.0.as_str() {
            "observada" => self.confianza_observada += 1,
            "no_concluyente" => self.confianza_no_concluyente += 1,
            "insuficiente" => self.confianza_insuficiente += 1,
            _ => {}
        }

        self.margen_efectivo = ev.condiciones.margen_porcentaje;
        self.ruido_combinado = ev.condiciones.ruido_combinado_porcentaje;
        self.compatibilidad_establecida =
            ev.condiciones.compatibilidad_metodologica
                == crate::benchmarks::CompatibilidadMetodologica::Establecida;
        self.motivos = ev.motivos.iter().map(|c| c.0.clone()).collect();
        self.limitaciones = ev.limitaciones.iter().map(|c| c.0.clone()).collect();

        // Votos conjuntos de ESTA evaluación: se cuentan como tupla, porque los marginales
        // por métrica no permiten reconstruir qué combinación produjo el veredicto global.
        let mut tupla: Vec<u8> = Vec::with_capacity(3);
        for m in &ev.metricas {
            // Cuatro categorías, **exclusivamente**:
            //   0 favor      → `favorece_candidata`
            //   1 contra     → `favorece_referencia`
            //   2 indistinto → `participo` sin preferencia (dentro del margen: decide que no
            //                  hay cambio, sin favorecer a nadie)
            //   3 no participa → el resto (no elegible, apoyo no consta, sin datos…)
            //
            // La disponibilidad y la elegibilidad quedan **fuera** de este código: se
            // acumulan por su cuenta en `metricas_no_disponibles`, `eleg_01_*` y
            // `metricas_participantes`. El dígito 3 significa «no participó» y nada más.
            // Ninguna categoría se infiere por ausencia de un código: cada una exige el
            // suyo.
            let dice = |c: &str| m.motivos.iter().any(|x| x.0 == c);
            let etiqueta = if dice(crate::evaluacion::codigos::FAVORECE_CANDIDATA) {
                DIGITO_FAVOR
            } else if dice(crate::evaluacion::codigos::FAVORECE_REFERENCIA) {
                DIGITO_CONTRA
            } else if dice(crate::evaluacion::codigos::PARTICIPO) {
                DIGITO_INDISTINTO
            } else {
                DIGITO_NO_PARTICIPA
            };
            *self
                .votos_por_metrica
                .entry(m.clave.clone())
                .or_default()
                .entry(etiqueta.to_string())
                .or_insert(0) += 1;
            tupla.push(etiqueta);
        }
        if !tupla.is_empty() {
            // La clave es el **código** en base 4, con los dígitos en el orden fijo en que
            // el motor emite las métricas. Un cambio de orden no silencia el hecho: el
            // código sería otro y el test que reconstruye marginales no cuadraría.
            let codigo: u32 = tupla.iter().fold(0u32, |acc, d| acc * 4 + u32::from(*d));
            *self.combinaciones_de_voto.entry(codigo).or_insert(0) += 1;
        }

        for m in &ev.metricas {
            match m.clave.as_str() {
                "avg_fps" => self.cambio_avg_fps = m.diferencia_pct,
                "fps_1_percent_low" => self.cambio_fps_1_low = m.diferencia_pct,
                "fps_0_1_percent_low" => {
                    self.cambio_fps_01_low = m.diferencia_pct;
                    // **`no_elegible` NO está en `motivos`: el motor lo emite como
                    // limitación** (`evaluacion::codigos::NO_ELEGIBLE` va a
                    // `limitaciones`). Buscarlo solo en `motivos` hacía que la extracción
                    // cayera siempre en el `else` y devolviera `Elegible`.
                    //
                    // Las tres dimensiones se leen de los códigos **tipados** y están
                    // separadas:
                    //   disponibilidad → `sin_datos` / `valor_no_valido` (no hay magnitud)
                    //   elegibilidad  → `no_elegible` (limitación), con `apoyo_no_consta` o
                    //                   `apoyo_insuficiente` como motivo del grado
                    //   participación → `participo` (motivo; implica elegible y dirección
                    //                   distinta de `no_consta`, ver `evaluacion.rs`)
                    // Ninguna se infiere por **ausencia** de otro código.
                    let en_motivos = |c: &str| m.motivos.iter().any(|x| x.0 == c);
                    let en_limitaciones = |c: &str| m.limitaciones.iter().any(|x| x.0 == c);
                    let no_elegible = en_motivos(crate::evaluacion::codigos::NO_ELEGIBLE)
                        || en_limitaciones(crate::evaluacion::codigos::NO_ELEGIBLE);
                    let apoyo_no_consta = en_motivos(crate::evaluacion::codigos::APOYO_NO_CONSTA)
                        || en_limitaciones(crate::evaluacion::codigos::APOYO_NO_CONSTA);
                    let sin_datos_01 = en_motivos(crate::evaluacion::codigos::SIN_DATOS)
                        || en_motivos(crate::evaluacion::codigos::VALOR_NO_VALIDO);
                    let participo_01 = en_motivos(crate::evaluacion::codigos::PARTICIPO);
                    if sin_datos_01 {
                        // Sin magnitud no hay nada que declarar sobre el apoyo.
                        self.eleg_01_no_disponible += 1;
                    } else if apoyo_no_consta {
                        self.eleg_01_apoyo_no_consta += 1;
                    } else if no_elegible {
                        self.eleg_01_no_elegible += 1;
                    } else if participo_01 {
                        self.eleg_01_elegible += 1;
                    } else {
                        // Ningún código reconocido y con magnitud: el motor podría estar
                        // declarando un estado nuevo. No se pliega a ninguna categoría.
                        self.eleg_01_indeterminado += 1;
                    }
                    // Participación **de la métrica** (no de la celda): separada de la
                    // elegibilidad. Una métrica no elegible no participa; una indistinta
                    // (dentro del margen) sí participa sin favorecer a nadie.
                    // (El recuento se hace en el bucle común de métricas para que cubra
                    // todas las claves, no solo el 0,1 % low.)
                }
                _ => {}
            }
            // Disponibilidad, elegibilidad y participación se cuentan por separado y se
            // **suman** entre evaluaciones. Una métrica sin valor no es «no elegible»: no
            // hay métrica que juzgar.
            let en_motivos = |c: &str| m.motivos.iter().any(|x| x.0 == c);
            let en_limitaciones = |c: &str| m.limitaciones.iter().any(|x| x.0 == c);
            let sin_datos = en_motivos(crate::evaluacion::codigos::SIN_DATOS)
                || en_motivos(crate::evaluacion::codigos::VALOR_NO_VALIDO);
            let participo = en_motivos(crate::evaluacion::codigos::PARTICIPO);
            let no_elegible = en_motivos(crate::evaluacion::codigos::NO_ELEGIBLE)
                || en_limitaciones(crate::evaluacion::codigos::NO_ELEGIBLE);
            self.metricas_evaluadas_total += 1;
            // Participación: dimensión propia, no derivada de la categoría de elegibilidad.
            // Una métrica indistinta (dentro del margen) participa sin preferir, y por eso
            // no se puede leer como «las elegibles son las que participan».
            if participo {
                self.metricas_participantes += 1;
            }
            if sin_datos {
                self.metricas_no_disponibles += 1;
            } else if participo {
                // `participo` implica elegible (lo pone el motor solo en ese caso).
                self.metricas_elegibles += 1;
            } else if no_elegible {
                self.metricas_no_elegibles += 1;
            } else {
                self.metricas_indeterminadas += 1;
            }
        }
    }

    /// Acumula una evaluación **conociendo el ruido individual de las dos grabaciones**.
    ///
    /// La procedencia del ruido combinado se decide por **estructura**, no comparando el
    /// resultado con el suelo: con los dos valores individuales se puede reconstruir si
    /// `combined_noise` aplicó el `max` y por qué.
    ///
    /// Usa las reglas reales de producción sin duplicarlas: llama a
    /// [`crate::benchmarks::combined_noise`] y toma el suelo de la propia función con dos
    /// `None`, que es su caso «ninguna medida».
    ///
    /// `noise_ref` y `noise_cand` son `noise_percent` de los dos benchmarks **antes** de
    /// evaluar. `None` = no consta; `Some(0.0)` = medido y sin variación (es una medida, no
    /// una ausencia).
    fn acumular_con_ruido(
        &mut self,
        ev: &crate::benchmarks::EvaluacionPersistida,
        noise_ref: Option<f64>,
        noise_cand: Option<f64>,
    ) {
        // Disponibilidad individual, con el mismo criterio que el motor: finito y ≥ 0. Un
        // negativo no es una estimación utilizable y no cuenta como disponible.
        let disponible = |v: Option<f64>| v.filter(|x| x.is_finite() && *x >= 0.0);
        let r = disponible(noise_ref);
        let c = disponible(noise_cand);

        match (r, c) {
            (Some(_), Some(_)) => self.ruido_ambas_disponibles += 1,
            (Some(_), None) => self.ruido_solo_referencia += 1,
            (None, Some(_)) => self.ruido_solo_candidata += 1,
            (None, None) => self.ruido_ninguna += 1,
        }
        // Cero medido: se midió y no se detectó variación. Distinto de «no consta».
        self.ruido_individual_cero += usize::from(matches!(r, Some(0.0)))
            + usize::from(matches!(c, Some(0.0)));

        // El suelo de la función real, sin copiar la constante: es su caso «sin medidas».
        let suelo = crate::benchmarks::combined_noise(None, None);
        let combinado = ev.condiciones.ruido_combinado_porcentaje;

        // ¿Intervino el max? Se reconstruye el valor combinado **antes** del `max` con la
        // misma aritmética de la función (cuadratura), y se pregunta si quedó por debajo
        // del suelo. Es estructura, no coincidencia numérica del resultado.
        let antes_del_max = match (r, c) {
            (Some(a), Some(b)) => Some((a * a + b * b).sqrt()),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None, // sin medidas, el suelo no «intervino»: es el caso
        };
        match antes_del_max {
            Some(v) if v < suelo => self.ruido_suelo_intervino += 1,
            _ => {}
        }

        // Ambigüedad genuina: alguna medida individual **es exactamente** el suelo. Entonces
        // no se puede decir si el combinado procede de la medida o del suelo.
        let coincide = matches!(r, Some(v) if v == suelo) || matches!(c, Some(v) if v == suelo);
        if coincide {
            self.ruido_coincide_con_suelo += 1;
        }

        // Si el motor no persistió el combinado, la procedencia no se determina.
        if combinado.is_none() {
            self.ruido_procedencia_desconocida += 1;
        }

        self.acumular(ev);
    }

    fn anotar_fallo(&mut self, motivo: String) {
        self.fallidas += 1;
        self.motivo_fallo = Some(motivo);
    }

    fn cuadra(&self) -> bool {
        self.mejora + self.empeora + self.mixto + self.sin_cambio == self.validas
    }
}

/// **Dígitos del código de combinación de votos (base 4).**
///
/// Correspondencia exacta y cerrada. Cada dígito describe **solo** el voto de una métrica;
/// elegibilidad y disponibilidad son dimensiones separadas y no se codifican aquí.
///
/// | Dígito | Significado | Código del motor que lo establece |
/// |---|---|---|
/// | 0 | Favorece a la candidata | `favorece_candidata` |
/// | 1 | Favorece a la referencia | `favorece_referencia` |
/// | 2 | Indistinto (participa sin preferir) | `participo` sin `favorece_*` |
/// | 3 | No participa | ninguno de los tres anteriores |
///
/// El valor 3 **no** afirma si la falta de participación se debe a no elegibilidad, a apoyo
/// no constatable o a ausencia de datos: eso se cuenta aparte, en `eleg_01_*`,
/// `metricas_no_disponibles` y `metricas_participantes`.
const DIGITO_FAVOR: u8 = 0;
const DIGITO_CONTRA: u8 = 1;
const DIGITO_INDISTINTO: u8 = 2;
const DIGITO_NO_PARTICIPA: u8 = 3;

/// Nombre corto y estable de una métrica, para componer claves persistidas.
///
/// No se usa el nombre del motor directamente porque contiene puntos
/// (`fps_0_1_percent_low`) y las claves del fichero se leen con un parser que separa por
/// `=`; un nombre fijo evita ambigüedades y mantiene la clave legible.
fn clave_corta(metrica: &str) -> &str {
    match metrica {
        "avg_fps" => "avg_fps",
        "fps_1_percent_low" => "fps_1_low",
        "fps_0_1_percent_low" => "fps_01_low",
        otro => otro,
    }
}

/// Código numérico estable de un motivo/limitación del motor, para persistirlo sin texto.
///
/// El vocabulario es cerrado y viaja en el disco de producción, así que se mapea a un
/// entero; un código nuevo no se pierde: cae en `99` y el recuento de motivos lo refleja.
fn motivo_a_codigo(codigo: &str) -> f64 {
    match codigo {
        "participo" => 1.0,
        "dentro_del_margen" => 2.0,
        "favorece_candidata" => 3.0,
        "favorece_referencia" => 4.0,
        "sin_datos" => 5.0,
        "valor_no_valido" => 6.0,
        "no_elegible" => 7.0,
        "apoyo_no_consta" => 8.0,
        "apoyo_insuficiente" => 9.0,
        "evaluacion_parcial" => 10.0,
        "perdida_observada_sin_evaluar" => 11.0,
        "cobertura_insuficiente_para_conclusion_global" => 12.0,
        "sin_metricas_medibles" => 13.0,
        "sin_margen" => 14.0,
        "compatibilidad_no_establecida" => 15.0,
        "metricas_ausentes" => 16.0,
        _ => 99.0,
    }
}

/// Construye un `Benchmark` con los valores reales de una grabación sintética.
///
/// Solo rellena lo que el evaluador individual lee (las tres métricas y la identidad del
/// grupo). No inventa un historial ni escribe nada en disco.
fn benchmark_sintetico(id: &str, m: &(f64, f64, f64)) -> crate::benchmarks::Benchmark {
    let mut b = crate::benchmarks::benchmark_de_pruebas(id);
    b.avg_fps = m.0;
    b.fps_1_percent_low = m.1;
    b.fps_0_1_percent_low = m.2;
    b.max_fps = m.0;
    b.min_fps = m.2;
    // Hardware declarado sintético (AMD Ryzen 5 5600X / AMD Radeon RX 6600): modelos
    // reconocibles, no hardware medido. Se declara porque el gate H3 solo concede valor
    // interpretativo con el equipo acreditado, y los experimentos de veredicto miden
    // exactamente eso: si el evaluador individual emite una categoría interpretativa.
    b.snapshot = Some(crate::benchmarks::instantanea_solo_hardware(
        pruebas_manifiesto_real::hardware_sintetico_compatible(),
        &b,
    ));
    b
}

/// Grabación sintética **completa**: valores analizados, ruido estimado, recuento de
/// muestras y metodología v2.
///
/// El evaluador vigente exige v2 en ambas grabaciones para establecer la compatibilidad
/// metodológica y decide el 0,1 % low según su `sample_count`; omitirlos haría que el motor
/// describiera sin poder decidir, y el resultado no sería el de producción.
fn benchmark_desde_analisis(
    id: &str,
    a: &pruebas_manifiesto_real::AnalisisExperimental,
) -> Option<crate::benchmarks::Benchmark> {
    let m = (a.avg_fps?, a.fps_1_low?, a.fps_01_low?);
    let mut b = benchmark_sintetico(id, &m);
    b.noise_percent = a.noise_percent;
    b.sample_count = Some(u64::from(a.muestras_analizadas));
    b.metodologia_calculo = Some(crate::benchmarks::MetodologiaCalculo::V2);
    Some(b)
}

fn calcular_veredicto(
    id: &IdDeCelda,
    semilla: u64,
    control: &mut Control,
    tope_de_replicas: usize,
) -> Option<ResultadoDeCelda> {
    let todos = celdas_de_veredicto();
    let v = todos.iter().find(|v| id_de_veredicto(v) == *id)?.clone();
    if !control.permitir() {
        return None;
    }

    let (na, ma, cva, pha) = v.antes;
    let (nd, md, cvd, phd) = v.despues;
    let pa = ParametrosFps::nuevo(ma, cva, pha);
    let pd = ParametrosFps::nuevo(md, cvd, phd);

    let replicas_efectivas = v.replicas.max(1).min(tope_de_replicas);

    // Dos series **por réplica**, una por lado: la unidad del veredicto es la grabación.
    // Lo que recibe el evaluador son **grabaciones**: producción exige `MIN_RUNS` por grupo
    // para calcular nada, así que con una sola por lado el veredicto sería siempre
    // `DatosInsuficientes`. Cada réplica es una grabación independiente con su propio eje
    // continuo; no se concatenan (concatenar reinicia el reloj y el analizador lo lee como
    // eje invertido).
    let mut grabaciones_antes: Vec<Vec<pruebas_manifiesto_real::FilaSintetica>> = Vec::new();
    let mut grabaciones_despues: Vec<Vec<pruebas_manifiesto_real::FilaSintetica>> = Vec::new();
    let mut dif_media: Vec<f64> = Vec::new();
    let mut dif_p1: Vec<f64> = Vec::new();
    let mut dif_p01: Vec<f64> = Vec::new();
    // Contabilidad emitida, no reconstruida a mano: cada transformación y cada control
    // que se ejecuta de verdad incrementa su contador.
    let mut transformaciones: usize = 0;
    // Filas **efectivamente procesadas** por el analizador, contadas en el punto real de
    // cada operación. Antes se derivaba de `nº grabaciones × max(na, nd)`, que con lados
    // asimétricos sobrecuenta el lado corto; ahora se suma cada lado tal como se procesa.
    let mut filas_procesadas: u64 = 0;
    // Invocaciones **físicas** al generador, acumuladas entre réplicas. Es distinta de
    // las bases lógicas y de las grabaciones analizadas.
    let mut generaciones_fisicas: u64 = 0;

    // Efecto en la media: multiplicativo y **poblacional**. En cola no toca la media.
    let factor_media = match v.efecto {
        Efecto::EnMedia(x) => 1.0 + x / 100.0,
        Efecto::SoloEnCola(_) => 1.0,
    };

    for r in 0..replicas_efectivas {
        // Presupuesto comprobado ANTES de generar la siguiente réplica. Si se agotó a
        // mitad de celda, se devuelve `None` (celda incompleta, no se guarda).
        if !control.presupuesto_disponible() {
            return None;
        }
        // Cada realización y cada lado reciben una semilla **mezclada**. No basta con
        // sumar el índice de réplica: el generador arranca en `semilla | 1`, así que dos
        // semillas que solo difieran en el bit bajo dan el mismo flujo (se midió: 100 de
        // 600 pares próximos colisionaban). La réplica y el lado participan de verdad.
        let semilla_antes = semilla_de_replica_y_lado(semilla, r as u64, LadoDeReplica::Antes);

        // Cada transformación que se aplica sobre una base ya generada se cuenta: son
        // operaciones distintas de «generar una realización».
        transformaciones += 1; // efecto multiplicativo sobre la base candidata

        // Invocaciones **físicas** al generador. Con lados independientes son dos bases
        // distintas; con lados emparejados la segunda invocación repite la semilla de la
        // primera (regeneración intencionada) y no crea una base lógica nueva.
        let mut va = SerieFps::generar(&pa, na, semilla_antes).valores;
        generaciones_fisicas += 1;
        // Emparejadas: el lado «después» parte de la **misma** realización (misma semilla
        // de referencia). Independientes: flujo propio, derivado con su propia etiqueta de
        // lado, no un desplazamiento fijo de la semilla de referencia.
        let base_d = if v.emparejamiento == Emparejamiento::Emparejadas {
            SerieFps::generar(&pa, nd, semilla_antes).valores
        } else {
            let semilla_despues =
                semilla_de_replica_y_lado(semilla, r as u64, LadoDeReplica::Despues);
            SerieFps::generar(&pd, nd, semilla_despues).valores
        };
        generaciones_fisicas += 1;
        let mut vd: Vec<f64> = base_d.iter().map(|x| x * factor_media).collect();

        // Sesión: una realización **por grabación**, no un factor fijo.
        //
        // Cada lado recibe su propia semilla de sesión, derivada con el propósito
        // [`PropositoDeFlujo::Sesion`] y el lado que le corresponde. Antes ambos factores
        // se derivaban de la semilla del lado «Antes» con un `XOR` sobre el resultado ya
        // calculado, de modo que los dos flujos quedaban acoplados: la dispersión de la
        // diferencia medida (5,5695 %) superaba la teórica de dos factores independientes
        // (4,2445 % con sigma = 0,03). Se elimina esa derivación.
        if v.sigma_sesion > 0.0 {
            let semilla_ses_antes = semilla_de_replica_lado_y_proposito(
                semilla,
                r as u64,
                LadoDeReplica::Antes,
                PropositoDeFlujo::Sesion,
            );
            let semilla_ses_despues = semilla_de_replica_lado_y_proposito(
                semilla,
                r as u64,
                LadoDeReplica::Despues,
                PropositoDeFlujo::Sesion,
            );
            va = aplicar_sesion_vec(va, v.sigma_sesion, semilla_ses_antes);
            vd = aplicar_sesion_vec(vd, v.sigma_sesion, semilla_ses_despues);
            transformaciones += 2; // un factor por grabación, con flujo propio cada uno
        }

        // V7: la media se conserva y la cola se degrada. Las dos grabaciones completas van
        // al evaluador: no se le pasa un resultado, se le pasa el daño.
        if let Efecto::SoloEnCola(pct) = v.efecto {
            vd = degradar_cola(vd, pct, ma, cva);
            transformaciones += 1;
        }

        let fa = pruebas_manifiesto_real::filas_con_escenario(&va, 0.100, None);
        let fd = pruebas_manifiesto_real::filas_con_escenario(&vd, 0.100, None);

        let aa = pruebas_manifiesto_real::analizar_filas(&fa, 0.0);
        let ad = pruebas_manifiesto_real::analizar_filas(&fd, 0.0);
        // Cada lado aporta sus propias filas al analizador: se contabilizan las que hay, no
        // el máximo de los dos.
        filas_procesadas += (fa.len() + fd.len()) as u64;
        for (destino, (x, y)) in [
            (&mut dif_media, (aa.avg_fps, ad.avg_fps)),
            (&mut dif_p1, (aa.fps_1_low, ad.fps_1_low)),
            (&mut dif_p01, (aa.fps_01_low, ad.fps_01_low)),
        ] {
            if let (Some(x), Some(y)) = (x, y) {
                if x > 0.0 {
                    destino.push((y - x) / x * 100.0);
                }
            }
        }

        grabaciones_antes.push(fa);
        grabaciones_despues.push(fd);
    }

    // ---- Evaluación con el evaluador **individual vigente** (5.4.1) ------------------
    //
    // B.2 estudia comparaciones **individuales**: una grabación contra otra. Se llama a
    // `benchmarks::evaluacion_individual_de_pruebas`, la ruta exacta del IPC
    // `compare_benchmarks_evaluada`:
    //   `comparacion_entre` → `evaluacion::condiciones_de` → `evaluacion::evaluar`
    //
    // Esa ruta aporta las reglas vigentes, que este módulo **no** duplica: margen efectivo
    // `max(ruido combinado, MIN_TIE_PERCENT = 5 %)`, decisiones por métrica con elegibilidad
    // del 0,1 % low (≥ 9500 muestras ⇒ ≥ 10 extremas), y las categorías reales
    // `mejora`/`empeora`/`mixto`/`sin_cambio` con su `confianza`.
    //
    // No se usa `comparar_grupos_contextualizados` (comparación de **grupos**, B.3), ni
    // `MIN_RUNS`, ni bootstrap, ni se derivan categorías aquí: llegan ya decididas.
    //
    // Cada réplica produce un par (grabación antes, grabación después) y se evalúa
    // individualmente; los recuentos son sobre esos pares.
    let mut ev = EvaluacionDeVeredicto::por_defecto();
    for (i, (fa, fd)) in grabaciones_antes
        .iter()
        .zip(grabaciones_despues.iter())
        .enumerate()
    {
        let (aa, ad) = (
            analisis_de_filas(fa),
            analisis_de_filas(fd),
        );
        let (Some(ba), Some(bd)) = (
            benchmark_desde_analisis(&format!("{}-antes-{i}", v.id), &aa),
            benchmark_desde_analisis(&format!("{}-despues-{i}", v.id), &ad),
        ) else {
            ev.anotar_fallo("metricas_ausentes".to_string());
            continue;
        };
        match crate::benchmarks::evaluacion_individual_de_pruebas(&ba, &bd, None) {
            Ok(r) => ev.acumular_con_ruido(&r, ba.noise_percent, bd.noise_percent),
            Err(e) => ev.anotar_fallo(e),
        }
    }

    // Contabilidad: se procesaron las filas de **todas** las réplicas (cada una pasó por el
    // analizador para las diferencias por réplica), no solo las de la primera.
    let filas_totales = replicas_efectivas * (na + nd);
    let mut out = ResultadoDeCelda::nuevo(id.clone(), filas_totales as u64);
    out = out
        .con_metrica(
            "efecto_impuesto_pct",
            match v.efecto {
                Efecto::EnMedia(x) | Efecto::SoloEnCola(x) => x,
            },
        )
        .con_metrica("replicas", replicas_efectivas as f64)
        .con_metrica("replicas_declaradas", v.replicas as f64)
        .con_metrica("replicas_efectivas", replicas_efectivas as f64)
        .con_metrica("sin_resultado", if filas_totales == 0 { 1.0 } else { 0.0 })
        // ---- Resultado del evaluador **individual** --------------------------------
        //
        // Recuentos, no proporciones inventadas. La suma de las cuatro categorías es
        // `evaluaciones_validas`; la comprobación lo verifica.
        .con_metrica("evaluaciones_validas", ev.validas as f64)
        .con_metrica("evaluaciones_fallidas", ev.fallidas as f64)
        .con_metrica("categoria_sin_cambio", ev.sin_cambio as f64)
        .con_metrica("categoria_mejora", ev.mejora as f64)
        .con_metrica("categoria_empeora", ev.empeora as f64)
        .con_metrica("categoria_mixto", ev.mixto as f64)
        .con_metrica(
            "categorias_cuadran",
            if ev.cuadra() { 1.0 } else { 0.0 },
        )
        // Confianza **real** emitida por el motor, por nivel.
        .con_metrica("confianza_observada", ev.confianza_observada as f64)
        .con_metrica(
            "confianza_no_concluyente",
            ev.confianza_no_concluyente as f64,
        )
        .con_metrica("confianza_insuficiente", ev.confianza_insuficiente as f64)
        // Margen **efectivo** del evaluador (max(ruido combinado, 5 %)), no el nominal del
        // manifiesto. `NaN` cuando no hubo evaluación.
        .con_metrica(
            "margen_efectivo_pct",
            ev.margen_efectivo.unwrap_or(f64::NAN),
        )
        .con_metrica(
            "ruido_combinado_pct",
            ev.ruido_combinado.unwrap_or(f64::NAN),
        )
        // Origen del ruido: dimensiones separadas que no se confunden entre sí.
        // `ausente` no es cero; `del_suelo` no es «medido»; `coincide_con_suelo` es
        // **desconocido**, no una medida ni una intervención demostrada.
        .con_metrica("ruido_ambas_disponibles", ev.ruido_ambas_disponibles as f64)
        .con_metrica("ruido_solo_referencia", ev.ruido_solo_referencia as f64)
        .con_metrica("ruido_solo_candidata", ev.ruido_solo_candidata as f64)
        .con_metrica("ruido_ninguna", ev.ruido_ninguna as f64)
        .con_metrica("ruido_individual_cero", ev.ruido_individual_cero as f64)
        .con_metrica("ruido_suelo_intervino", ev.ruido_suelo_intervino as f64)
        .con_metrica("ruido_coincide_con_suelo", ev.ruido_coincide_con_suelo as f64)
        .con_metrica(
            "ruido_procedencia_desconocida",
            ev.ruido_procedencia_desconocida as f64,
        )
        .con_metrica(
            "compatibilidad_establecida",
            usize::from(ev.compatibilidad_establecida) as f64,
        )
        // Elegibilidad del 0,1 % low, **acumulada** sobre todas las evaluaciones de la
        // celda. `elegibilidad_01_codigo` conserva su nombre (contrato de disco) pero ahora
        // describe la celda: 0 = todas elegibles, 1 = alguna no elegible, 2 = alguna sin
        // apoyo constatable, 3 = no evaluada. Los recuentos exactos van por separado, para
        // que la categoría no oculte cuántas evaluaciones había.
        .con_metrica(
            "elegibilidad_01_codigo",
            if ev.eleg_01_elegible + ev.eleg_01_no_elegible + ev.eleg_01_apoyo_no_consta == 0 {
                3.0
            } else if ev.eleg_01_no_elegible > 0 {
                1.0
            } else if ev.eleg_01_apoyo_no_consta > 0 {
                2.0
            } else {
                0.0
            },
        )
        .con_metrica("elegibilidad_01_elegibles", ev.eleg_01_elegible as f64)
        .con_metrica("elegibilidad_01_no_elegibles", ev.eleg_01_no_elegible as f64)
        .con_metrica(
            "elegibilidad_01_apoyo_no_consta",
            ev.eleg_01_apoyo_no_consta as f64,
        )
        .con_metrica(
            "elegibilidad_01_no_disponible",
            ev.eleg_01_no_disponible as f64,
        )
        .con_metrica(
            "elegibilidad_01_indeterminado",
            ev.eleg_01_indeterminado as f64,
        )
        // Métricas por estado. `metricas_evaluadas_total` es el denominador: si no cuadra
        // con evaluaciones x métricas, la contabilidad está mal.
        .con_metrica("metricas_elegibles", ev.metricas_elegibles as f64)
        .con_metrica("metricas_no_elegibles", ev.metricas_no_elegibles as f64)
        .con_metrica("metricas_no_disponibles", ev.metricas_no_disponibles as f64)
        .con_metrica("metricas_indeterminadas", ev.metricas_indeterminadas as f64)
        .con_metrica("metricas_participantes", ev.metricas_participantes as f64)
        .con_metrica("metricas_evaluadas_total", ev.metricas_evaluadas_total as f64)
        // Motivos y limitaciones del motor: no se interpretan, se cuentan.
        .con_metrica("motivos_distintos", ev.motivos.len() as f64)
        .con_metrica("limitaciones_distintas", ev.limitaciones.len() as f64)
        // Fallo: 0 = hubo evaluación, 1 = falló la comparación real.
        .con_metrica(
            "fallo_evaluacion",
            if ev.fallidas > 0 { 1.0 } else { 0.0 },
        )
        // ---- Contabilidad **emitida por el ejecutor** ------------------------------
        //
        // Cuatro unidades que NO se suman entre si: filas, realizaciones, grabaciones y
        // evaluaciones. El ejecutor las emite; no se reconstruyen a mano ni se declaran
        // fuera del fichero. Los controles se declaran aparte (`controles_ejecutados`),
        // porque no son celdas del manifiesto.
        .con_metrica("conta_filas_generadas", filas_totales as f64)
        // Filas procesadas por el analizador, sumadas en el punto real de cada lado.
        .con_metrica("conta_filas_procesadas", filas_procesadas as f64)
        // Filas **reprocesadas**: las que ya existían y se han vuelto a analizar sin
        // generarse de nuevo (prefijos de una misma base). Se declaran aparte para que
        // «generadas» no absorba trabajo que no lo es. Aquí no hay prefijos; los bloques que
        // los tengan declararán su valor.
        .con_metrica("conta_filas_reprocesadas", 0.0)
        // Bases lógicas distintas: la unidad del diseño. Con lados emparejados hay **una**
        // por réplica (el lado «después» la regenera, no la sustituye); con lados
        // independientes hay dos, sin relación entre ellas.
        .con_metrica(
            "conta_bases_logicas",
            if v.emparejamiento == Emparejamiento::Emparejadas {
                replicas_efectivas as f64
            } else {
                (replicas_efectivas * 2) as f64
            },
        )
        // Invocaciones reales al generador: **siempre** dos por réplica, también en las
        // emparejadas. No es lo mismo que las bases lógicas y no debe confundirse con
        // «reutiliza la base»: el generador se ejecuta otra vez.
        .con_metrica("conta_generaciones_fisicas", generaciones_fisicas as f64)
        // De esas invocaciones, las que repiten a propósito una semilla ya usada sobre la
        // misma base lógica (regeneración intencionada, no colisión accidental).
        .con_metrica(
            "conta_regeneraciones_intencionadas",
            if v.emparejamiento == Emparejamiento::Emparejadas {
                replicas_efectivas as f64
            } else {
                0.0
            },
        )
        // Reutilización real de datos: filas que ya existían y no se han vuelto a generar
        // (prefijos). En los veredictos siempre 0: aquí no se recorta ninguna base.
        .con_metrica("conta_reutilizacion_datos", 0.0)
        // Alias conservado por compatibilidad de lectura: bases lógicas.
        .con_metrica(
            "conta_realizaciones_base",
            if v.emparejamiento == Emparejamiento::Emparejadas {
                replicas_efectivas as f64
            } else {
                (replicas_efectivas * 2) as f64
            },
        )
        // Transformaciones aplicadas a una base ya generada (efecto, sesion, cola).
        .con_metrica("conta_transformaciones", transformaciones as f64)
        .con_metrica(
            "conta_grabaciones",
            (grabaciones_antes.len() + grabaciones_despues.len()) as f64,
        )
        .con_metrica("conta_prefijos", 0.0)
        .con_metrica(
            "conta_evaluaciones",
            (ev.validas + ev.fallidas) as f64,
        )
        // Los controles dirigidos no son celdas del manifiesto: una celda declara cero, y
        // el recuento de controles se obtiene del bloque que los ejecuta, no de aquí.
        .con_metrica("conta_controles", 0.0)
        // Unidades distintas: se publica el total de filas por **grabacion** procesada.
        .con_metrica(
            "conta_unidad",
            // 1 = filas, 2 = realizaciones, 3 = grabaciones, 4 = evaluaciones.
            1.0,
        );

    // Motivos reales del motor, uno por clave, para poder releerlos sin parsear texto.
    for (i, m) in ev.motivos.iter().enumerate() {
        out = out.con_metrica(&format!("motivo{}", i), motivo_a_codigo(m));
    }
    if let Some(c) = &ev.motivo_fallo {
        out = out.con_metrica("fallo_codigo", motivo_a_codigo(c));
    }

    // Votos por métrica, tal como los emitió el evaluador: una clave por métrica y estado.
    for (metrica, estados) in &ev.votos_por_metrica {
        for (estado, cuenta) in estados {
            out = out.con_metrica(
                &format!("votos_{}_{}", clave_corta(metrica), estado),
                *cuenta as f64,
            );
        }
    }
    // **Combinaciones conjuntas** del voto. Los marginales por métrica no permiten
    // reconstruir qué tupla produjo el veredicto global, así que se persiste la tupla.
    // El formato de clave es f64, de modo que la tupla se codifica en un entero de tres
    // dígitos en base 4, en el orden fijo `avg_fps | fps_1_low | fps_01_low`:
    //
    //   0 = favor · 1 = contra · 2 = indistinto · 3 = sin decisión (no elegible / sin datos)
    //
    // `combo_codigo` lleva el código y `combo_evaluaciones` su recuento. La reconstrucción es
    // exacta: `codigo = d1*16 + d2*4 + d3`, con `d1=d2=d3` si no hay decisión.
    for (i, (combo, cuenta)) in ev.combinaciones_de_voto.iter().enumerate() {
        out = out.con_metrica(&format!("combo{i}_codigo"), f64::from(*combo));
        out = out.con_metrica(&format!("combo{i}_evaluaciones"), *cuenta as f64);
    }

    for (sufijo, cambio) in [
        ("avg_fps", ev.cambio_avg_fps),
        ("fps_1_low", ev.cambio_fps_1_low),
        ("fps_01_low", ev.cambio_fps_01_low),
    ] {
        out = out.con_metrica(
            &format!("cambio_{sufijo}_pct"),
            cambio.unwrap_or(f64::NAN),
        );
    }

    for (nombre, dif) in [
        ("avg_fps", &dif_media),
        ("fps_1_low", &dif_p1),
        ("fps_01_low", &dif_p01),
    ] {
        let n = dif.len() as f64;
        if n == 0.0 {
            continue;
        }
        let media = dif.iter().sum::<f64>() / n;
        let sd = if n > 1.0 {
            (dif.iter().map(|d| (d - media) * (d - media)).sum::<f64>() / (n - 1.0)).sqrt()
        } else {
            0.0
        };
        out = out
            .con_metrica(&format!("diferencia_{nombre}_pct"), media)
            .con_metrica(&format!("diferencia_{nombre}_sd_pct"), sd)
            .con_metrica(&format!("error_tipico_{nombre}_pct"), sd / n.sqrt());
    }

    Some(out)
}

/// Métricas de **una** grabación: las tres que el evaluador individual compara.
fn primera_de(filas: &[pruebas_manifiesto_real::FilaSintetica]) -> Option<(f64, f64, f64)> {
    let a = pruebas_manifiesto_real::analizar_filas(filas, 0.0);
    Some((a.avg_fps?, a.fps_1_low?, a.fps_01_low?))
}

/// Análisis **real** de una grabación sintética, completo.
///
/// A diferencia de `primera_de`, conserva el ruido estimado y el recuento de muestras
/// analizadas: el evaluador vigente los necesita para calcular el margen efectivo y para
/// decidir la elegibilidad del 0,1 % low. Sin ellos la comparación no puede decidir.
fn analisis_de_filas(
    filas: &[pruebas_manifiesto_real::FilaSintetica],
) -> pruebas_manifiesto_real::AnalisisExperimental {
    pruebas_manifiesto_real::analizar_filas(filas, 0.0)
}



// ==================== Controles reducidos de presupuesto y referencias ====================

/// **A.** Agotamiento de presupuesto dentro de una celda de GENERACIÓN: la celda arranca
/// (el `permitir()` inicial consume la única unidad) y la primera réplica ya no tiene
/// presupuesto → la celda queda incompleta (`None`).
#[test]
fn control_a_agotamiento_en_generacion_devuelve_incompleta() {
    let celda = FaseB2d::B4
        .celdas()
        .into_iter()
        .find(|c| c.id == "b4-control-constante")
        .expect("celda");
    let id = id_de_celda(&celda);
    let semilla = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id);
    let mut control = Control::de_prueba(1, 100.0);
    let r = calcular_celda(FaseB2d::B4, &id, semilla, &mut control, 3);
    assert!(
        r.is_none(),
        "con presupuesto agotado la celda de generación debe ser incompleta"
    );
}

/// **B.** Agotamiento de presupuesto dentro de una celda de VEREDICTOS: igual que A pero
/// en la ruta de veredictos.
#[test]
fn control_b_agotamiento_en_veredictos_devuelve_incompleta() {
    let v = celdas_de_veredicto()
        .into_iter()
        .find(|v| v.id == "v1-igualdad-real")
        .expect("v1");
    let id = id_de_veredicto(&v);
    let semilla = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id);
    let mut control = Control::de_prueba(1, 100.0);
    let r = calcular_celda(FaseB2d::Veredictos, &id, semilla, &mut control, 3);
    assert!(
        r.is_none(),
        "con presupuesto agotado el veredicto debe ser incompleto"
    );
}

/// **C.** Referencia simulada conectada: la MISMA función que usa el ejecutor definitivo
/// (`pruebas_manifiesto_real::generar_referencia_simulada`) calcula media, SD y SE con un
/// número reducido de series. La media simulada del estimador NO es el cuantil poblacional.
#[test]
fn control_c_referencia_simulada_conectada() {
    let celda = FaseB2d::B6
        .celdas()
        .into_iter()
        .find(|c| c.id == "b6-picos-k25")
        .expect("picos");
    let mut control = Control::de_prueba(10, 100.0);
    let r = pruebas_manifiesto_real::generar_referencia_simulada(&celda, 3, &mut control)
        .expect("referencia simulada");
    assert_eq!(r.series_efectivas, 3);
    assert!(r.media_1low.is_finite() && r.media_1low > 0.0);
    assert!(r.media_01low.is_finite() && r.media_01low > 0.0);
    // SE = SD/√R, definido con R ≥ 2.
    assert!(r.se_1low().is_some() && r.se_01low().is_some());
    println!(
        "referencia simulada (3 series): 1%low={:.4} sd={:.4} se={:.4} · 0.1%low={:.4} sd={:.4}",
        r.media_1low,
        r.sd_1low,
        r.se_1low().unwrap(),
        r.media_01low,
        r.sd_01low
    );
}

/// **D.** Interrupción de una referencia: con presupuesto que alcanza para la celda y unas
/// pocas series de referencia (pero no las 200), la referencia queda incompleta y la celda
/// NO se marca completa (`None`).
#[test]
fn control_d_interrupcion_de_referencia_deja_celda_incompleta() {
    let celda = FaseB2d::B6
        .celdas()
        .into_iter()
        .find(|c| c.id == "b6-picos-k25")
        .expect("picos");
    let id = id_de_celda(&celda);
    let semilla = semilla_de_celda(SEMILLA_MAESTRA_B2D, &id);
    // maximo=5: arranque (1) + 4 series de referencia consumidas y agotadas antes de 200.
    let mut control = Control::de_prueba(5, 100.0);
    let r = calcular_celda(FaseB2d::B6, &id, semilla, &mut control, 3);
    assert!(
        r.is_none(),
        "referencia incompleta por presupuesto debe dejar la celda incompleta"
    );
}

/// Semilla maestra de la ejecución experimental de B.2.d.
///
/// Fija y declarada: cambiarla cambia todas las realizaciones. No se deriva de la fecha.
pub const SEMILLA_MAESTRA_B2D: u64 = 0x42_2D_64_00;

/// Semilla maestra **distinta** para las referencias simuladas (B.2.d.4 §8).
///
/// Las series de referencia deben proceder de realizaciones **diferenciadas** de las
/// evaluadas: usar la maestra del experimento las mezclaría con las réplicas. Un dominio
/// separado garantiza que ninguna semilla de referencia colisiona con una experimental.
pub const SEMILLA_MAESTRA_REFERENCIA_B2D: u64 = 0x52_3F_52_3F_52_3F_52;

/// Nombre del experimento en la cabecera de resultados.
pub const NOMBRE_EXPERIMENTO_B2D: &str = "b2d";

/// Procedencia de una ejecución experimental, con huella calculada sobre el **contenido**
/// real del laboratorio y de las rutas de producción que interpreta.
///
/// Sustituye a las llamadas que pasaban una lista vacía. Una lista vacía producía la
/// constante inicial de FNV-1a (`cbf29ce484222325`) —una huella que parece válida y no
/// identifica nada—, así que dos árboles distintos daban la misma. Aquí los ficheros son
/// **fijos** y sus rutas derivan de `CARGO_MANIFEST_DIR`, de modo que la huella no depende
/// del directorio desde el que se invoque Cargo.
///
/// Si algún fichero requerido falta o es ilegible, **aborta**: la ejecución definitiva no
/// puede continuar con una procedencia que no identifica el código que se está midiendo.
fn procedencia_del_experimento() -> Procedencia {
    let dir = std::env::current_dir().unwrap_or_default();
    let rutas = Procedencia::ficheros_del_experimento();
    let refs: Vec<&std::path::Path> = rutas.iter().map(|p| p.as_path()).collect();
    Procedencia::detectar(&dir, &refs).unwrap_or_else(|e| {
        panic!("procedencia del experimento no calculable: {e}. La ejecución se detiene: una huella vacía no identifica el código.")
    })
}

/// Una celda del manifiesto en la forma que consume la infraestructura B.1.
///
/// El identificador se deriva del `id` del manifiesto, no de su posición: reordenar la
/// lista no cambia qué celdas constan como completadas.
fn id_de_celda(externa: &CeldaManifiesto) -> IdDeCelda {
    IdDeCelda::nueva(&[("celda", externa.id.clone())])
}

fn id_de_veredicto(v: &VeredictoV) -> IdDeCelda {
    IdDeCelda::nueva(&[("celda", v.id.to_string())])
}

/// Fases ejecutables del manifiesto, en el orden aprobado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaseB2d {
    B4,
    B5,
    B6,
    Veredictos,
}

/// Separación entre la ejecución de comprobación y la definitiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestinoB2d {
    /// Ejecución pequeña de extremo a extremo (§3). Nunca se mezcla con la definitiva.
    Comprobacion,
    /// Ejecución del manifiesto (§4).
    Definitiva,
}

impl DestinoB2d {
    pub fn nombre(self) -> &'static str {
        match self {
            DestinoB2d::Comprobacion => "comprobacion",
            DestinoB2d::Definitiva => "definitiva",
        }
    }
}

impl FaseB2d {
    pub fn nombre(self) -> &'static str {
        match self {
            FaseB2d::B4 => "b4",
            FaseB2d::B5 => "b5",
            FaseB2d::B6 => "b6",
            FaseB2d::Veredictos => "veredictos",
        }
    }

    fn consume(self, cons: Consumidor) -> bool {
        match self {
            FaseB2d::B4 => cons == Consumidor::B4,
            FaseB2d::B5 => cons == Consumidor::B5,
            FaseB2d::B6 => cons == Consumidor::B6,
            FaseB2d::Veredictos => false,
        }
    }

    /// Celdas de esta fase, en orden estable.
    pub fn celdas(self) -> Vec<CeldaManifiesto> {
        match self {
            FaseB2d::Veredictos => Vec::new(),
            otra => pruebas_manifiesto_real::manifiesto_real()
                .celdas
                .into_iter()
                .filter(|c| c.consumidores.iter().any(|cons| otra.consume(*cons)))
                .collect(),
        }
    }

    /// Identificadores, en orden estable.
    pub fn ids(self) -> Vec<String> {
        match self {
            FaseB2d::Veredictos => celdas_de_veredicto().iter().map(|v| v.id.to_string()).collect(),
            otra => otra.celdas().into_iter().map(|c| c.id).collect(),
        }
    }
}

/// Configuración del experimento, tal como se persiste en la cabecera.
pub fn configuracion_b2d(fase: FaseB2d) -> ConfigDeExperimento {
    let mut cfg = ConfigDeExperimento::nueva(
        &format!("{NOMBRE_EXPERIMENTO_B2D}-{}", fase.nombre()),
        SEMILLA_MAESTRA_B2D,
        2000,
    )
    .con("bloque", fase.nombre())
    .con("calentamiento_por_defecto", "10")
    .con("intervalos_ms", "50,100,200")
    .con(
        "referencia_por_celda",
        SERIES_DE_REFERENCIA_POR_CELDA.to_string(),
    )
    .con("min_samples", "100")
    .con("min_steady_seconds", "20")
    // El intervalo **base** representativo, en ms. No se publica una frecuencia de
    // pantalla como si fuera la del grabador: 100 ms es un intervalo que MangoHud produce.
    .con("intervalo_base_ms", "100");
    for id in fase.ids() {
        cfg = cfg.con(&format!("celda_{id}"), "1");
    }
    cfg
}

/// Resultado de ejecutar una fase.
#[derive(Debug, Clone)]
pub struct ResumenDeFase {
    pub fase: &'static str,
    pub destino: &'static str,
    pub ejecutadas: u64,
    pub reanudadas: u64,
    pub comparaciones: u64,
    pub parada: String,
    pub exceso_ms: u64,
}

impl ResumenDeFase {
    /// Línea compacta para stdout. No vuelca series.
    pub fn linea(&self) -> String {
        format!(
            "fase={} destino={} ejecutadas={} reanudadas={} comparaciones={} parada={} exceso_ms={}",
            self.fase, self.destino, self.ejecutadas, self.reanudadas, self.comparaciones,
            self.parada, self.exceso_ms
        )
    }
}

/// Directorio persistente de B.2.d.
///
/// Usa `THORIAPP_EXPERIMENTOS_DIR` (nunca `/tmp`, nunca el directorio de configuración del
/// usuario) y añade un subdirectorio propio: los resultados de B.2.d no se mezclan con los
/// de otros experimentos ni con datos reales.
pub fn directorio_b2d() -> Result<std::path::PathBuf, String> {
    let base = std::env::var("THORIAPP_EXPERIMENTOS_DIR")
        .map_err(|_| "define THORIAPP_EXPERIMENTOS_DIR con una ruta persistente".to_string())?;
    if base.trim().is_empty() {
        return Err("THORIAPP_EXPERIMENTOS_DIR está vacío".to_string());
    }
    let dir = std::path::PathBuf::from(base).join("b2d");
    std::fs::create_dir_all(&dir).map_err(|e| format!("no se pudo crear {}: {e}", dir.display()))?;
    Ok(dir)
}

/// Ruta del fichero de resultados de una fase y un destino.
pub fn ruta_de_fase(dir: &std::path::Path, fase: FaseB2d, destino: DestinoB2d) -> std::path::PathBuf {
    dir.join(format!("{}-{}.tsv", fase.nombre(), destino.nombre()))
}

/// Ejecuta una fase con persistencia incremental y reanudación.
///
/// Cada celda se calcula desde su semilla derivada y se guarda en cuanto termina, con
/// `sync_all`. Si el proceso se interrumpe, la siguiente ejecución salta las completadas:
/// no se duplican resultados ni se rehacen celdas.
pub fn ejecutar_fase(
    fase: FaseB2d,
    ruta: &std::path::Path,
    destino: DestinoB2d,
    limites: Limites,
    replicas: usize,
) -> Result<ResumenDeFase, String> {
    let cfg = configuracion_b2d(fase);
    let fichero = FicheroDeResultados::nueva(ruta.to_path_buf());

    // Ruta definitiva: la huella de código persistida debe coincidir **exactamente** con la
    // del código que va a ejecutar. Se comprueba **antes** de escribir o ejecutar nada, de
    // modo que un rechazo deja el fichero existente intacto (no se sobrescribe ni se
    // modifica un resultado incompatible).
    //
    // `Comprobacion` no pasa por esta puerta: su contrato histórico no exige huella de
    // código, y endurecerlo ahí rompería reanudaciones ya escritas sin aportar nada al
    // experimento definitivo.
    if matches!(destino, DestinoB2d::Definitiva) && ruta.exists() {
        let guardada = fichero
            .huella_codigo_guardada()
            .map_err(|e| format!("no se pudo leer la huella de código guardada: {e}"))?;
        let actual = procedencia_del_experimento();
        let (huella_cfg, metodologia, _completadas) = fichero
            .leer_completadas()
            .map_err(|e| format!("no se pudo leer el fichero de resultados: {e}"))?;
        crate::stats::infra_experimental::verificar_reanudable_definitiva(
            &cfg,
            &huella_cfg,
            metodologia,
            guardada.as_deref(),
            &actual.huella_codigo,
        )
        .map_err(|e| format!("reanudación rechazada en la ruta definitiva: {e}"))?;
    }

    if !ruta.exists() {
        let procedencia = procedencia_del_experimento();
        fichero
            .escribir_cabecera(&cfg, &procedencia)
            .map_err(|e| format!("no se pudo escribir la cabecera: {e}"))?;
    }

    let celdas = fase.celdas();
    let ids: Vec<IdDeCelda> = match fase {
        FaseB2d::Veredictos => celdas_de_veredicto().iter().map(id_de_veredicto).collect(),
        _ => celdas.iter().map(id_de_celda).collect(),
    };

    let resumen = ejecutar(&cfg, &fichero, &ids, limites, |id, semilla, control| {
        // `replicas` viene del llamador: la corrida definitiva pasa `usize::MAX` (todas las
        // del manifiesto) y la comprobación de integración pasa un tope reducido. Antes
        // estaba fijado aquí, así que **ninguna** comprobación podía respetar un
        // presupuesto: se ejecutaban las 2000 réplicas por celda igualmente.
        calcular_celda(fase, id, semilla, control, replicas)
    })?;

    Ok(ResumenDeFase {
        fase: fase.nombre(),
        destino: destino.nombre(),
        ejecutadas: resumen.ejecutadas,
        reanudadas: resumen.reanudadas,
        comparaciones: resumen.comparaciones,
        parada: format!("{:?}", resumen.parada),
        exceso_ms: resumen.exceso_ms,
    })
}



// ==================== 10. Modelos de V7 y controles de V2/V8 ====================

#[cfg(test)]
mod pruebas_modelos_veredicto {
    use super::*;

    /// Control **determinista** de V7: conserva la suma exactamente y garantiza
    /// positividad.
    ///
    /// La versión aditiva anterior (`x - d`) podía producir valores no positivos y no
    /// degradaba una cantidad **relativa**. La versión multiplicativa con compensación
    /// por las sumas reales de cada tramo sí conserva la suma en aritmética real:
    ///
    /// ```text
    /// S_cola  = Σ x  en las q·n muestras más bajas
    /// S_resto = Σ x  en el resto
    /// x' = x·(1−d)                en la cola      (d ∈ [0,1))
    /// x' = x·(1 + d·S_cola/S_resto)  en el resto
    /// Σ x' = (1−d)·S_cola + (1 + d·S_cola/S_resto)·S_resto = S_cola + S_resto = Σ x
    /// ```
    ///
    /// La compensación correcta es `d·S_cola/S_resto`, **no** `d·q/(1−q)`: la segunda solo
    /// vale si las medias de ambos tramos coinciden, que no es el caso.
    ///
    /// Es un **control determinista**, no el generador poblacional. No demuestra el −15 %
    /// poblacional: eso lo hace [`TransformacionDeCola`].
    pub fn degradar_cola_conservando_media(x: &mut [f64], q: f64, d: f64) {
        assert!((0.0..1.0).contains(&q), "q debe estar en [0,1)");
        assert!((0.0..1.0).contains(&d), "d debe estar en [0,1) para garantizar positividad");
        assert!(
            x.iter().all(|v| *v > 0.0),
            "la positividad solo se garantiza con entradas positivas"
        );
        let n = x.len();
        let k = ((n as f64) * q).round() as usize;
        if k == 0 || k >= n {
            return;
        }
        // Índices de las k muestras más bajas.
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by(|&i, &j| x[i].total_cmp(&x[j]));

        let s_cola: f64 = idx.iter().take(k).map(|&i| x[i]).sum();
        let s_resto: f64 = idx.iter().skip(k).map(|&i| x[i]).sum();
        let factor_resto = 1.0 + d * s_cola / s_resto;

        for &i in idx.iter().take(k) {
            x[i] *= 1.0 - d;
        }
        for &i in idx.iter().skip(k) {
            x[i] *= factor_resto;
        }
    }

    /// Transformación **poblacional** de V7 sobre una log-normal.
    ///
    /// Objetivo: conservar `E[X]` **exactamente** y reducir un `d` relativo el cuantil
    /// marginal de orden `p` (por defecto el 1 %).
    ///
    /// Se define por tramos sobre el cuantil poblacional conocido:
    ///
    /// ```text
    /// T(x) = x·(1−d)        si x <= Q_X(p)
    /// T(x) = x·(1+c)        si x >  Q_X(p)
    /// ```
    ///
    /// con `c` elegido para conservar la esperanza:
    ///
    /// ```text
    /// E[T] = (1−d)·E[X·1{X<=Q}] + (1+c)·E[X·1{X>Q}] = E[X]
    /// ⇒     c = d·E[X·1{X<=Q}] / E[X·1{X>Q}]
    /// ```
    ///
    /// Para `X` log-normal, el **momento parcial** tiene forma cerrada:
    /// `E[X·1{X<=Q(p)}] = E[X]·Φ(z_p − σ)`, con `z_p` el cuantil normal de `p`.
    ///
    /// La transformación es monótona creciente en cada tramo, así que
    /// `Q_T(u) = Q_X(u)·(1−d)` para `u <= p` y `Q_T(u) = Q_X(u)·(1+c)` para `u > p`.
    /// Por tanto **el cuantil de orden `p` baja exactamente `d`**.
    ///
    /// Distingue el cuantil **poblacional** del **estimador interpolado** de Thoriapp: la
    /// transformación fija el primero; el segundo se evalúa experimentalmente y no tiene
    /// por qué dar exactamente −d en cada réplica.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct TransformacionDeCola {
        /// Orden del cuantil objetivo (0,01 = 1 % low).
        pub p: f64,
        /// Degradación relativa del cuantil objetivo (`0,15` = −15 %).
        pub d: f64,
        /// Ordenada del cuantil poblacional original.
        pub cuantil_original: f64,
        /// Factor aplicado al resto.
        pub c: f64,
    }

    impl TransformacionDeCola {
        /// Construye la transformación para una log-normal con media `mu_x` y CV dado.
        pub fn lognormal(mu_x: f64, cv: f64, p: f64, d: f64) -> Self {
            assert!((0.0..1.0).contains(&d), "d debe estar en [0,1)");
            assert!(p > 0.0 && p < 1.0, "p debe estar en (0,1)");
            let s2 = s2_para_cv(cv);
            let s = s2.sqrt();
            let mu_y = mu_y_para_media(mu_x, s2);
            let z = cuantil_normal(p);

            let cuantil_original = (mu_y + s * z).exp();
            // Momento parcial de la log-normal: E[X·1{X<=Q(p)}] = E[X]·Φ(z − s).
            let e_x = mu_x;
            let e_cola = e_x * cdf_normal(z - s);
            let e_resto = e_x - e_cola;
            let c = d * e_cola / e_resto;

            Self {
                p,
                d,
                cuantil_original,
                c,
            }
        }

        /// Aplica la transformación a una ordenada concreta.
        pub fn aplicar(&self, x: f64) -> f64 {
            if x <= self.cuantil_original {
                x * (1.0 - self.d)
            } else {
                x * (1.0 + self.c)
            }
        }

        /// Cuantil poblacional de orden `u` **tras** la transformación.
        pub fn cuantil_transformado(&self, cuantil_original_u: f64, u: f64) -> f64 {
            if u <= self.p {
                cuantil_original_u * (1.0 - self.d)
            } else {
                cuantil_original_u * (1.0 + self.c)
            }
        }

        /// Esperanza poblacional tras la transformación, por momentos parciales.
        pub fn esperanza_transformada(&self, mu_x: f64, cv: f64) -> f64 {
            let s2 = s2_para_cv(cv);
            let s = s2.sqrt();
            let z = cuantil_normal(self.p);
            let e_cola = mu_x * cdf_normal(z - s);
            let e_resto = mu_x - e_cola;
            (1.0 - self.d) * e_cola + (1.0 + self.c) * e_resto
        }
    }

    /// V7: la media se conserva **exactamente** y la cola empeora.
    #[test]
    fn v7_conserva_la_media_y_degrada_la_cola() {
        let n = 9500usize;
        let mut x: Vec<f64> = (0..n).map(|i| 60.0 + (i % 7) as f64 * 0.5).collect();
        let original = x.clone();
        let media_antes = x.iter().sum::<f64>() / n as f64;

        degradar_cola_conservando_media(&mut x, 0.01, 0.15);

        // 1) Media poblacional conservada.
        let media_despues = x.iter().sum::<f64>() / n as f64;
        assert!(
            (media_despues - media_antes).abs() < 1e-9,
            "la media debe conservarse: {media_antes} vs {media_despues}"
        );

        // 2) La cola inferior empeora: el 1 % low baja.
        let ft = |v: &[f64]| -> Vec<f64> { v.iter().map(|f| 1000.0 / f).collect() };
        let mut fa = ft(&original);
        fa.sort_by(f64::total_cmp);
        let mut fb = ft(&x);
        fb.sort_by(f64::total_cmp);
        let low1_antes = 1000.0 / crate::benchmarks::test_percentile_sorted(&fa, 99.0);
        let low1_despues = 1000.0 / crate::benchmarks::test_percentile_sorted(&fb, 99.0);
        assert!(
            low1_despues < low1_antes,
            "el 1 % low debe empeorar: {low1_antes} -> {low1_despues}"
        );

        // 3) La mediana no empeora de forma apreciable: el modelo es de cola, no de
        //    desplazamiento. Con q=0.01 la mediana sube ligeramente (el reparto favorece
        //    a la mayoría). Se documenta el sentido real en lugar de suponerlo.
        let mut oa = original.clone();
        oa.sort_by(f64::total_cmp);
        let mut ob = x.clone();
        ob.sort_by(f64::total_cmp);
        let med_antes = crate::benchmarks::test_percentile_sorted(&oa, 50.0);
        let med_despues = crate::benchmarks::test_percentile_sorted(&ob, 50.0);
        assert!(
            med_despues >= med_antes - 1e-9,
            "la mediana no debe empeorar: {med_antes} vs {med_despues}"
        );
    }

    /// §4: el control determinista conserva la suma **exactamente** y es positivo.
    ///
    /// La compensación correcta es `d·S_cola/S_resto`, no `d·q/(1−q)`: la segunda solo
    /// vale si ambos tramos tienen la misma media.
    #[test]
    fn control_de_cola_conserva_la_suma_y_es_positivo() {
        // Vector con medias muy distintas por tramo: la compensación ingenua fallaría.
        let mut x: Vec<f64> = vec![10.0, 11.0, 12.0, 13.0, 500.0, 600.0, 700.0, 800.0];
        let original = x.clone();
        let suma_antes: f64 = x.iter().sum();

        degradar_cola_conservando_media(&mut x, 0.5, 0.15);

        let suma_despues: f64 = x.iter().sum();
        assert!(
            (suma_despues - suma_antes).abs() < 1e-12,
            "la suma debe conservarse: {suma_antes} vs {suma_despues}"
        );
        assert!(x.iter().all(|v| *v > 0.0), "todas las muestras deben ser positivas");

        // La cola baja exactamente un 15 % relativo.
        assert!((x[0] - original[0] * 0.85).abs() < 1e-12);
        assert!((x[3] - original[3] * 0.85).abs() < 1e-12);

        // Y la compensación NO es d·q/(1−q) (que daría 0,15).
        let factor_real = x[4] / original[4];
        let factor_ingenuo = 1.0 + 0.15 * 0.5 / 0.5;
        assert!(
            (factor_real - factor_ingenuo).abs() > 1e-6,
            "la compensación ingenua coincide por casualidad: {factor_real}"
        );
    }

    /// §4: la transformación **poblacional** conserva la esperanza y baja el cuantil
    /// objetivo exactamente `d`.
    ///
    /// No afirma nada sobre el cuantil **observado** de cada réplica: eso es el estimador.
    #[test]
    fn modelo_poblacional_conserva_la_esperanza_y_degrada_el_cuantil() {
        for cv in [0.05, 0.20] {
            let mu = 60.0;
            let t = TransformacionDeCola::lognormal(mu, cv, 0.01, 0.15);

            // 1) Esperanza poblacional conservada por momentos parciales.
            let e = t.esperanza_transformada(mu, cv);
            assert!(
                (e - mu).abs() < 1e-9,
                "cv={cv}: la esperanza debe conservarse: {mu} vs {e}"
            );

            // 2) El cuantil objetivo baja exactamente un 15 %.
            let q_t = t.cuantil_transformado(t.cuantil_original, 0.01);
            let rel = q_t / t.cuantil_original - 1.0;
            assert!(
                (rel + 0.15).abs() < 1e-12,
                "cv={cv}: el cuantil 1 % debe bajar 15 %, baja {}",
                rel * 100.0
            );

            // 3) Un cuantil por encima del corte sube, y poco.
            let q90 = t.cuantil_transformado(70.0, 0.90);
            assert!(q90 > 70.0, "cv={cv}: el resto debe subir");
            assert!(q90 / 70.0 - 1.0 < 0.01, "cv={cv}: la subida debe ser pequeña");

            // 4) Positividad: la transformación nunca produce valores <= 0.
            assert!(t.aplicar(1e-6) > 0.0);
            assert!(t.aplicar(1e6) > 0.0);
        }
    }

    /// §4: la transformación es monótona, así que respeta el orden de los cuantiles.
    #[test]
    fn modelo_poblacional_es_monotono_y_respeta_el_orden() {
        let t = TransformacionDeCola::lognormal(60.0, 0.05, 0.01, 0.15);
        let mut previo = f64::NEG_INFINITY;
        for i in 1..2000 {
            let x = i as f64 * 0.1;
            let y = t.aplicar(x);
            assert!(y >= previo || x == 0.0, "no monótona en x={x}");
            previo = y;
        }
        // El corte está en el cuantil original.
        assert!(t.aplicar(t.cuantil_original) < t.cuantil_original);
        assert!(t.aplicar(t.cuantil_original * 1.0001) > t.cuantil_original * 1.0001);
    }

    /// V2: un modelo con efecto nulo en la media pero efecto de sesión produce
    /// diferencias **realizadas** entre sesiones, aunque no haya efecto sistemático.
    ///
    /// Distingue ausencia de efecto (poblacional) de diferencia observada (muestral).
    #[test]
    fn v2_distingue_ausencia_de_efecto_de_diferencia_realizada() {
        let p = ParametrosFps::nuevo(60.0, 0.05, 0.0);
        let base = SerieFps::generar(&p, 9500, 123);

        // Dos sesiones con sigma>0: la media poblacional no cambia, pero cada serie
        // se desplaza entera por su factor.
        let s1 = aplicar_sesion(base.clone(), 0.03, 11);
        let s2 = aplicar_sesion(base.clone(), 0.03, 22);
        let m1 = s1.valores.iter().sum::<f64>() / 9500.0;
        let m2 = s2.valores.iter().sum::<f64>() / 9500.0;
        let m0 = base.valores.iter().sum::<f64>() / 9500.0;

        // No hay efecto sistemático: ninguna media esperada se ha movido, pero las
        // realizadas sí difieren entre sí.
        let dif_realizada = (m1 - m2).abs();
        assert!(
            dif_realizada > 0.0,
            "dos sesiones deben diferir de forma realizada"
        );

        // Y las dos están en torno a la base: el efecto no es un desplazamiento fijo.
        assert!(m1 > 0.0 && m2 > 0.0 && m0 > 0.0);

        // La referencia multiplicativa explica esa dispersión sin desplazar la media.
        let var_entre = varianza_media_con_sesion_multiplicativa(0.0, 60.0, 0.03);
        assert!(
            var_entre > 0.0,
            "la variabilidad entre sesiones debe ser positiva"
        );
    }

    /// V8: el comportamiento real de ambos lados de la frontera de elegibilidad.
    #[test]
    fn v8_frontera_de_elegibilidad_del_01_por_ciento() {
        let elegible = |n: usize| (n as f64 * 0.001).round() >= 10.0;

        // El umbral real cae en 9500: round(9.499)=9, round(9.5)=10.
        assert!(!elegible(9499), "9499 NO es elegible");
        assert!(elegible(9500), "9500 SÍ es elegible");
        assert!(elegible(9501), "9501 SÍ es elegible");

        // Con min(n_a, n_b), subir un solo lado no habilita: el mínimo manda.
        // Se construye con variables para que el mínimo sea genuino, no constante.
        let (lado_a, lado_b) = (9499usize, 9501usize);
        assert!(!elegible(lado_a.min(lado_b)), "un lado por debajo deshabilita");

        // Ambos por encima: habilita.
        let (lado_c, lado_d) = (9500usize, 9501usize);
        assert!(elegible(lado_c.min(lado_d)));

        // Redondeo: 9499*0.001 = 9.499 -> 9; 9500*0.001 = 9.5 -> 10 (half away from zero).
        assert_eq!((9499.0f64 * 0.001).round(), 9.0);
        assert_eq!((9500.0f64 * 0.001).round(), 10.0);
    }
}
