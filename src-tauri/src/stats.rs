//! Estadística de la comparación entre configuraciones.
//!
//! Comparar **una grabación contra otra** no distingue una mejora real de la varianza
//! del propio juego: si dos partidas del mismo juego en la misma configuración difieren
//! un 6 %, decir «mejoró un 6 %» es una lotería. Aquí se compara **un grupo de
//! grabaciones** (la condición «antes») contra otro («después») y se responde con
//! tres estados, no con dos:
//!
//! - `mejora` / `empeora`: la diferencia supera el ruido estimado de verdad.
//! - `no_concluyente`: no hay datos suficientes o la diferencia cabe dentro de la
//!   variabilidad medida. Decirlo es más útil que inventar un ganador.
//!
//! Se usa un **bootstrap de la diferencia de medianas** (5000 remuestreos, semilla
//! fija). Motivos: con 3-10 grabaciones por lado las medidas no son normales (una
//! sesión con un tirón gordo mueve la media), la mediana es robusta, y el bootstrap no
//! exige suponer ninguna distribución. La semilla fija hace que el mismo par de grupos
//! dé siempre el mismo intervalo: un resultado que cambia al recargar la pantalla no
//! es un resultado.
//!
//! No se afirma nada con menos de [`MIN_RUNS`] grabaciones por lado: con una o dos,
//! lo honesto es decir «repite» en vez de calcular un intervalo que parecería rigor.

use serde::{Deserialize, Serialize};

/// Grabaciones mínimas por lado para poder concluir algo.
pub const MIN_RUNS: usize = 3;

/// Remuestreos del bootstrap.
const BOOTSTRAP_ITERATIONS: usize = 5000;

/// Semilla fija: el mismo par de grupos da siempre el mismo intervalo.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Error de estimación de los percentiles bajos (1 % y 0,1 %) con pocas grabaciones.
///
/// El FPS promedio de una grabación es una estimación bastante estable; el 1 % low
/// depende de un puñado de frames y cambia mucho más entre partidas. Exigirle a los
/// percentiles el mismo margen relativo que al promedio daría «mejoras» fantasma, así
/// que su umbral mínimo es mayor.
pub const PERCENTILE_NOISE_FLOOR_PERCENT: f64 = 8.0;

/// Qué se está midiendo en la comparación.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    AvgFps,
    Fps1PercentLow,
    Fps01PercentLow,
}

impl Metric {
    // `label()` se ha retirado en 5.4.2.B: existía solo para redactar `conclusion` en
    // español dentro de Rust. El nombre de la métrica lo pone la interfaz, que es donde
    // se traduce; aquí solo quedan los números.

    /// ¿Esta métrica puede decidir por sí sola el veredicto **global** del conjunto?
    ///
    /// El 0,1 % low mide una cola de ~0,1 % de las muestras: con las duraciones que se
    /// graban son unos pocos fotogramas, y su estimación depende de si el percentil se
    /// interpoló. Su valor por métrica y sus pérdidas observadas **se conservan** y se
    /// muestran, pero todavía no hay un criterio acreditado para decidir a partir de él, y
    /// no se le transfieren los umbrales de las métricas individuales. Mientras no se
    /// resuelva, no corona a nadie: si el resto no concluye, el conjunto no concluye.
    ///
    /// La resolución definitiva de su elegibilidad queda **pendiente de 5.4.3**.
    fn decide_ganadora(&self) -> bool {
        !matches!(self, Metric::Fps01PercentLow)
    }

    /// Código estable de la métrica, el mismo que serializa `serde`.
    ///
    /// Lo necesita `evaluar_conjunto` para nombrar en cada lista de la evaluación global
    /// las métricas concretas que la forman: el consumidor recibe códigos, no frases.
    pub fn codigo(self) -> &'static str {
        match self {
            // Deben coincidir **exactamente** con lo que `serde(rename_all =
            // "snake_case")` produce para `Metric`. Estuvieron divergiendo
            // (`fps_1_percent_low` frente a `fps1_percent_low`) y la interfaz comparaba
            // cadenas que nunca llegaban. Lo fija una prueba.
            Metric::AvgFps => "avg_fps",
            Metric::Fps1PercentLow => "fps1_percent_low",
            Metric::Fps01PercentLow => "fps01_percent_low",
        }
    }

    /// Margen mínimo (en %) que se exige a esta métrica aunque el bootstrap diga que
    /// el ruido es menor. Los percentiles son más inestables que el promedio.
    pub fn floor_percent(self) -> f64 {
        match self {
            Metric::AvgFps => 3.0,
            Metric::Fps1PercentLow | Metric::Fps01PercentLow => PERCENTILE_NOISE_FLOOR_PERCENT,
        }
    }
}

// ==================== CONTRATO (5.4.2.B) ====================
//
// Todo valor que **no se puede calcular** viaja como ausencia (`None`), nunca como un cero:
// un `0.0` en `antes_median` es indistinguible de «la mediana de FPS es 0» y un consumidor
// no puede deshacer esa mentira. Las fórmulas no cambian aquí; lo que cambia es qué se
// puede afirmar sobre su resultado.

/// Versión del **contrato** de la comparación de grupos.
///
/// No versiona la fórmula del bootstrap (que sigue siendo la misma): versiona qué campos
/// existen y qué significan. Cualquier cambio de significado la sube, para que un resultado
/// guardado o registrado nunca se lea con reglas de otra época.
pub const VERSION_METODOLOGIA_GRUPO: u32 = 2;

/// Qué se concluye de una métrica.
///
/// Unión cerrada: un valor desconocido **no** se degrada a `NoConcluyente`, porque
/// «no se pudo interpretar» no es «no hay diferencia».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Veredicto {
    Mejora,
    Empeora,
    NoConcluyente,
    /// No hay grabaciones válidas suficientes para calcular el intervalo.
    DatosInsuficientes,
}

impl Veredicto {
    /// Código estable, independiente de la redacción que use la interfaz.
    ///
    /// El código **es** el contrato: lo consume `evaluar_conjunto` para nombrar cada
    /// métrica en la evaluación global, y lo fija TypeScript (`VeredictoDeGrupo`).
    pub fn codigo(self) -> &'static str {
        match self {
            Veredicto::Mejora => "mejora",
            Veredicto::Empeora => "empeora",
            Veredicto::NoConcluyente => "no_concluyente",
            Veredicto::DatosInsuficientes => "datos_insuficientes",
        }
    }
}

/// Por qué una grabación no entró en el cálculo de una métrica.
///
/// Se cuenta **por métrica**: una grabación puede tener el promedio y no el 0,1 % low.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoDeExclusion {
    /// El valor no es un número finito.
    NoFinito,
    /// El valor es <= 0: ausencia de dato, no una medición de cero FPS.
    NoPositivo,
}

impl MotivoDeExclusion {
    /// Código estable del motivo. Lo lee la interfaz y lo fijan las pruebas del contrato.
    pub fn codigo(self) -> &'static str {
        match self {
            MotivoDeExclusion::NoFinito => "no_finito",
            MotivoDeExclusion::NoPositivo => "no_positivo",
        }
    }
}

/// Recuento de grabaciones de un lado para una métrica.
///
/// `presentadas` es lo que el usuario eligió; `validas` lo que de verdad entró. La
/// diferencia son las excluidas, con su motivo. No se calcula restando en el consumidor:
/// el motivo no se puede reconstruir desde fuera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecuentoDeGrabaciones {
    pub presentadas: usize,
    pub validas: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusiones: Vec<ExclusionContada>,
}

impl RecuentoDeGrabaciones {
    /// Cuántas grabaciones no entraron. Se deriva aquí y no en el consumidor para que la
    /// resta la haga un solo sitio; la presentación y las pruebas la usan.
    pub fn descartadas(&self) -> usize {
        self.presentadas.saturating_sub(self.validas)
    }
}

/// Un motivo de exclusión y cuántas grabaciones cayeron en él.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExclusionContada {
    pub motivo: MotivoDeExclusion,
    pub cuantas: usize,
}

/// Grado de comparabilidad de las condiciones de las grabaciones incluidas.
///
/// **Tres estados, no dos.** `Desconocido` existe porque la falta de información no es
/// evidencia de compatibilidad: si no consta el hardware o la metodología, no se puede
/// afirmar que las grabaciones sean del mismo montaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDeComparabilidad {
    Compatible,
    Incompatible,
    Desconocido,
}

/// Qué condición se comprobó y con qué resultado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CondicionDeComparabilidad {
    pub condicion: CondicionEvaluada,
    pub estado: EstadoDeComparabilidad,
}

/// Condiciones que se miran entre las grabaciones de los dos grupos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CondicionEvaluada {
    /// Misma metodología de cálculo declarada en **todas** las grabaciones.
    MetodologiaDeCalculo,
    /// Mismo comando de lanzamiento registrado.
    ComandoDeLanzamiento,
    /// **Hardware declarado** en el CSV. Que coincida no identifica el equipo físico: dos
    /// máquinas con la misma CPU y GPU se declaran igual. Solo la discrepancia es concluyente.
    HardwareDeclarado,
    /// Misma versión del esquema de instantánea disponible.
    EsquemaDeInstantanea,
}

/// Las condiciones obligatorias: acreditar exige tenerlas **todas**, una vez cada una.
pub const CONDICIONES_OBLIGATORIAS: [CondicionEvaluada; CONDICIONES_DE_COMPARABILIDAD] = [
    CondicionEvaluada::MetodologiaDeCalculo,
    CondicionEvaluada::ComandoDeLanzamiento,
    CondicionEvaluada::HardwareDeclarado,
    CondicionEvaluada::EsquemaDeInstantanea,
];

/// Cuántas condiciones de comparabilidad existen.
///
/// `contextualizar_grupo` las empuja **todas**; una lista con menos significa que la
/// contextualización no se completó. Es una cota, no la garantía: la completitud se
/// comprueba sobre [`CONDICIONES_OBLIGATORIAS`], porque cuatro copias de la misma condición
/// tienen la longitud correcta sin estar completas.
pub const CONDICIONES_DE_COMPARABILIDAD: usize = 4;

/// Marcadores de los cuatro conceptos que **no** son lo mismo.
///
/// Se transportan separados a propósito: mezclarlos es el error que hace que un intervalo
/// de confianza se lea como prueba de reproducibilidad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConceptosDeVariacion {
    /// Ruido **dentro** de una grabación (entre muestras), por lado. `None` = no consta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruido_intragrabacion_referencia_percent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruido_intragrabacion_candidata_percent: Option<f64>,
    /// Margen práctico exigido (%), el suelo fijo de la métrica. Es una decisión, no una
    /// medición.
    pub margen_practico_percent: f64,
    /// Incertidumbre del estadístico (IC del bootstrap), **condicionada a las grabaciones
    /// incluidas**. No mide la dispersión entre partidas ni demuestra reproducibilidad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incertidumbre_bootstrap_percent: Option<RangoDeIncertidumbre>,
    /// Variabilidad **entre** grabaciones (desviación típica del estimador por lado).
    /// `None` si no hay suficientes grabaciones válidas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variabilidad_entre_grabaciones_percent: Option<VariabilidadEntreGrabaciones>,
}

/// Intervalo del bootstrap (percentiles 2,5 y 97,5 del cambio).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RangoDeIncertidumbre {
    pub bajo_percent: f64,
    pub alto_percent: f64,
}

/// Dispersión entre grabaciones, por lado. Descriptiva: no interviene en el veredicto.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VariabilidadEntreGrabaciones {
    pub referencia_percent: f64,
    pub candidata_percent: f64,
}

/// Resultado de comparar dos grupos de grabaciones para una métrica.
///
/// Todo lo no calculable es `Option`. `medianas`, `change_percent` e intervalo son ausencia
/// cuando no hay datos: no hay ceros de relleno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupComparison {
    pub version_metodologia: u32,
    pub metric: Metric,
    pub veredicto: Veredicto,
    pub referencia: RecuentoDeGrabaciones,
    pub candidata: RecuentoDeGrabaciones,
    /// Medianas de cada grupo, si hay al menos una grabación válida.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mediana_referencia: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mediana_candidata: Option<f64>,
    /// Cambio porcentual de las medianas. Ausente si alguna falta o si la referencia es 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    pub variacion: ConceptosDeVariacion,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comparabilidad: Vec<CondicionDeComparabilidad>,
    /// Variable evaluada declarada. `None` = desconocida; **nunca** se infiere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable_evaluada: Option<String>,
}

impl GroupComparison {
    /// Estado global de la comparabilidad: el peor de los conocidos.
    ///
    /// Basta una condición incompatible para rechazar. Si no hay ninguna incompatible pero
    /// alguna desconocida, el resultado es desconocido, no compatible.
    ///
    /// La usa `evaluar_conjunto`: una condición incompatible baja la métrica entera a
    /// «no comparable» y no puede sumar a favor.
    ///
    /// **Una lista incompleta o mal formada es `Desconocido`, no `Compatible`.** Para
    /// acreditar se exige que **cada** condición obligatoria aparezca **exactamente una
    /// vez** y en estado compatible, y que no sobre ninguna otra. La ausencia de evidencia
    /// no acredita comparabilidad, igual que una condición ausente no es una condición
    /// compatible.
    ///
    /// Contar la longitud no basta: cuatro copias de la misma condición tienen la longitud
    /// correcta y no dicen nada de las otras tres. El constructor de producción
    /// (`contextualizar_grupo`) las emite fijas, pero eso es una propiedad de quien llama;
    /// esta función no se fía de ella y comprueba el **conjunto** de condiciones.
    pub fn comparabilidad_global(&self) -> EstadoDeComparabilidad {
        // El rechazo explícito manda: una condición incompatible descarta la comparación
        // aunque falten otras, porque ya hay evidencia suficiente para negarla.
        if self
            .comparabilidad
            .iter()
            .any(|c| c.estado == EstadoDeComparabilidad::Incompatible)
        {
            return EstadoDeComparabilidad::Incompatible;
        }

        // Cada obligatoria exactamente una vez: ni falta, ni se repite.
        for condicion in CONDICIONES_OBLIGATORIAS {
            let cuantas = self
                .comparabilidad
                .iter()
                .filter(|c| c.condicion == condicion)
                .count();
            if cuantas != 1 {
                return EstadoDeComparabilidad::Desconocido;
            }
        }

        // Ni sobra ninguna: una lista más larga que las cuatro obligatorias está mal formada.
        if self.comparabilidad.len() != CONDICIONES_DE_COMPARABILIDAD {
            return EstadoDeComparabilidad::Desconocido;
        }

        if self
            .comparabilidad
            .iter()
            .any(|c| c.estado == EstadoDeComparabilidad::Desconocido)
        {
            return EstadoDeComparabilidad::Desconocido;
        }
        EstadoDeComparabilidad::Compatible
    }
}

/// Resultado completo del comando de comparación de grupos.
///
/// Se devuelve un objeto y no una lista suelta porque el consumidor necesita **las dos**
/// cosas a la vez: el detalle por métrica (para no perder ninguna pérdida observada) y el
/// estado global (que solo Rust decide). Mandar la lista y dejar que el frontend agregue
/// sería devolverle la autoridad del veredicto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultadoDeGrupos {
    pub metricas: Vec<GroupComparison>,
    /// Evaluación del conjunto. `None` solo en construcciones intermedias; el comando IPC
    /// siempre lo rellena.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evaluacion: Option<EvaluacionGlobal>,
}

/// Qué se puede afirmar de un **conjunto** de métricas.
///
/// Es una unión cerrada y **sin agregados**: no hay puntuación compuesta ni media de
/// veredictos. Cada caso se distingue porque la acción que sugiere es distinta, y
/// confundirlos es el error que esta fase existe para impedir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoGlobal {
    /// Todas las métricas concluyentes favorecen al mismo lado, y no queda ninguna
    /// concluyente en contra. Hay ganadora.
    Favorable,
    /// Lo mismo, en contra de la candidata.
    Desfavorable,
    /// Hay mejora y empeora a la vez. **No hay ganadora**: elegir una métrica para
    /// decidir sería inventar el criterio que el usuario no dio.
    Mixto,
    /// Se concluyó algo, pero **no se pudo evaluar todo** (alguna métrica sin datos
    /// suficientes o con condiciones no comparables). Se afirma el cambio de lo evaluado
    /// y se niega la victoria sobre el conjunto.
    Parcial,
    /// Ninguna métrica concluyente y ninguna en contra, pero sí hubo evaluación: el
    /// cambio no supera el margen. Es **ausencia de cambio concluyente**, no equivalencia.
    NoConcluyente,
    /// No hay ninguna métrica con datos suficientes para decir nada.
    DatosInsuficientes,
}

impl EstadoGlobal {
    /// Código estable del estado; la redacción vive en la interfaz.
    pub fn codigo(self) -> &'static str {
        match self {
            EstadoGlobal::Favorable => "favorable",
            EstadoGlobal::Desfavorable => "desfavorable",
            EstadoGlobal::Mixto => "mixto",
            EstadoGlobal::Parcial => "parcial",
            EstadoGlobal::NoConcluyente => "no_concluyente",
            EstadoGlobal::DatosInsuficientes => "datos_insuficientes",
        }
    }

    /// Si este estado permite señalar un ganador global.
    ///
    /// Solo `Favorable`/`Desfavorable`. Ni mixto, ni parcial, ni comparabilidad no
    /// acreditada: en esos casos se conservan las pérdidas observadas por métrica, pero
    /// no se corona a nadie.
    pub fn permite_ganadora(self) -> bool {
        matches!(self, EstadoGlobal::Favorable | EstadoGlobal::Desfavorable)
    }
}

/// Evaluación del conjunto de métricas, calculada en Rust.
///
/// **No** es un resumen de puntuaciones: `favor` solo se rellena cuando hay ganadora, y
/// las pérdidas observadas se transportan aunque el global no sea concluyente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluacionGlobal {
    pub version_metodologia: u32,
    pub estado: EstadoGlobal,
    /// Código del estado (duplicado a propósito del enum para que el frontend pueda
    /// cotejarlo como texto sin ramificar).
    pub codigo: String,
    /// Lado favorecido. `None` siempre que no haya ganadora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub favor: Option<String>,
    /// Métricas concluyentes (código de `Metric`) a favor de la candidata.
    pub concluyentes_a_favor: Vec<String>,
    /// Métricas concluyentes en contra. **Se conservan aunque el global no concluya.**
    pub concluyentes_en_contra: Vec<String>,
    /// Métricas sin datos suficientes.
    pub sin_datos_suficientes: Vec<String>,
    /// Métricas descartadas por condiciones no acreditadas como comparables.
    pub no_comparables: Vec<String>,
    /// Métricas que sí entraron en la decisión.
    pub evaluadas: Vec<String>,
    /// Métricas que se midieron pero **no deciden** el conjunto, con su motivo. Hoy: el
    /// 0,1 % low, cuya elegibilidad para decidir queda pendiente de 5.4.3. Se presentan,
    /// pero no coronan a nadie.
    pub sin_peso_en_el_conjunto: Vec<String>,
    /// Comparabilidad del conjunto: el peor estado de todas las métricas evaluadas.
    pub comparabilidad: EstadoDeComparabilidad,
    /// Código del veredicto de cada métrica, con lo que se descartó y por qué.
    pub por_metrica: Vec<VeredictoDeMetrica>,
}

/// El veredicto de una métrica, reducido a códigos.
///
/// Existe para que la interfaz pueda decir «aquí hubo pérdida aunque el global no
/// concluya» sin leer `GroupComparison` ni recalcular nada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VeredictoDeMetrica {
    pub metrica: String,
    pub veredicto: String,
    /// Grabaciones descartadas en los dos lados para esta métrica.
    pub descartadas: usize,
    /// Motivos de descarte (códigos), uno por motivo presente.
    pub exclusiones: Vec<String>,
}

/// Veredicto **publicable** de una métrica de grupo.
///
/// Es la única política: la usan tanto la contextualización (que fija el veredicto de cada
/// `GroupComparison`) como `evaluar_conjunto` (que lo traslada a `por_metrica`). Duplicarla
/// permitiría que la misma métrica saliera concluyente en una superficie y no en la otra.
///
/// Si el hardware no está acreditado, un veredicto estadístico `Mejora` o `Empeora` **no**
/// se publica como conclusión interpretativa: pasa a `NoConcluyente`. `DatosInsuficientes`
/// se conserva, porque no es una conclusión sino la ausencia de datos para calcularla —y
/// confundir «no comparable» con «sin datos» sería describir mal el resultado.
pub fn veredicto_publicable(m: &GroupComparison) -> Veredicto {
    if !hardware_no_acredita(m) {
        return m.veredicto;
    }
    match m.veredicto {
        Veredicto::Mejora | Veredicto::Empeora => Veredicto::NoConcluyente,
        otro => otro,
    }
}

/// ¿El hardware declarado impide interpretar esta métrica?
///
/// Devuelve `true` cuando la condición `HardwareDeclarado` es `Incompatible` o
/// `Desconocido`. Solo mira esa condición: las demás siguen su propio camino.
fn hardware_no_acredita(m: &GroupComparison) -> bool {
    for c in &m.comparabilidad {
        if c.condicion != CondicionEvaluada::HardwareDeclarado {
            continue;
        }
        return c.estado != EstadoDeComparabilidad::Compatible;
    }
    // El hardware no consta entre las condiciones evaluadas: no se puede acreditar.
    true
}

/// Evalúa el conjunto. Fórmulas, márgenes y veredictos por métrica **no** se tocan aquí:
/// esta función solo agrega lo que ya decidió `compare_groups`.
pub fn evaluar_conjunto(metricas: &[GroupComparison]) -> EvaluacionGlobal {
    let mut a_favor = Vec::new();
    let mut en_contra = Vec::new();
    let mut sin_datos = Vec::new();
    let mut no_comparables = Vec::new();
    let mut evaluadas = Vec::new();
    // Métricas que no deciden el conjunto (hoy, el 0,1 % low): se nombran para que el
    // consumidor pueda explicar por qué no cuentan.
    let mut no_decide = Vec::new();

    let mut por_metrica = Vec::new();
    for m in metricas {
        let nombre = m.metric.codigo().to_string();
        // El código del veredicto se transporta tal cual: el consumidor coteja cadenas y
        // no recompone el veredicto a partir de números. Se publica el **publicable**, no el
        // estadístico: sin hardware acreditado no se anuncia una mejora que no se sostiene.
        // Esta es la protección defensiva; la contextualización ya lo deja neutralizado.
        por_metrica.push(VeredictoDeMetrica {
            metrica: nombre.clone(),
            veredicto: veredicto_publicable(m).codigo().to_string(),
            descartadas: m.referencia.descartadas() + m.candidata.descartadas(),
            exclusiones: m
                .referencia
                .exclusiones
                .iter()
                .chain(m.candidata.exclusiones.iter())
                .map(|e| e.motivo.codigo().to_string())
                .collect(),
        });
        // La comparabilidad manda sobre el veredicto: un «mejora» medido con comando de
        // lanzamiento distinto no es una mejora del cambio, y no puede sumar a favor.
        if m.comparabilidad_global() == EstadoDeComparabilidad::Incompatible {
            no_comparables.push(nombre);
            continue;
        }
        // H3: el **hardware** es una barrera propia y actúa también cuando no se conoce.
        //
        // Antes solo se excluía `Incompatible`, así que un hardware `Desconocido` dejaba la
        // métrica en `concluyentes_a_favor` / `concluyentes_en_contra`: la barrera global
        // impedía coronar una ganadora, pero las conclusiones interpretativas por métrica
        // seguían publicándose. «No se sabe si era el mismo equipo» no autoriza a afirmar
        // que el cambio mejoró nada.
        //
        // La barrera es **solo de hardware**: metodología, comandos y esquema de instantánea
        // son condiciones independientes y conservan su comportamiento. Tampoco confunde
        // «no comparable» con «sin datos»: el veredicto numérico sigue en `por_metrica` con
        // sus magnitudes, direcciones y descartes; lo que no se publica es la conclusión.
        if hardware_no_acredita(m) {
            no_comparables.push(nombre);
            continue;
        }
        // El 0,1 % low sigue en `por_metrica` (su veredicto y sus descartes se ven), pero
        // no entra en las listas que deciden el conjunto.
        if !m.metric.decide_ganadora() {
            no_decide.push(nombre);
            continue;
        }
        match m.veredicto {
            Veredicto::Mejora => {
                evaluadas.push(nombre.clone());
                a_favor.push(nombre);
            }
            Veredicto::Empeora => {
                evaluadas.push(nombre.clone());
                en_contra.push(nombre);
            }
            Veredicto::NoConcluyente => evaluadas.push(nombre),
            Veredicto::DatosInsuficientes => sin_datos.push(nombre),
        }
    }

    let comparabilidad = if metricas
        .iter()
        .any(|m| m.comparabilidad_global() == EstadoDeComparabilidad::Incompatible)
    {
        EstadoDeComparabilidad::Incompatible
    } else if metricas
        .iter()
        .any(|m| m.comparabilidad_global() == EstadoDeComparabilidad::Desconocido)
    {
        EstadoDeComparabilidad::Desconocido
    } else {
        EstadoDeComparabilidad::Compatible
    };

    let hay_concluyente = !a_favor.is_empty() || !en_contra.is_empty();
    let queda_pendiente = !sin_datos.is_empty() || !no_comparables.is_empty();
    // Comparabilidad no acreditada: no se corona a nadie, pero el cambio observado se
    // conserva en las listas de arriba.
    let acreditada = comparabilidad == EstadoDeComparabilidad::Compatible;

    let estado = if !hay_concluyente {
        if evaluadas.is_empty() && !no_comparables.is_empty() {
            // Hubo datos, pero ninguno comparable: no es «faltan datos», es «no se puede
            // afirmar con estos datos».
            EstadoGlobal::NoConcluyente
        } else if evaluadas.is_empty() {
            EstadoGlobal::DatosInsuficientes
        } else {
            EstadoGlobal::NoConcluyente
        }
    } else if !a_favor.is_empty() && !en_contra.is_empty() {
        // Contradicción: nunca hay ganadora, ni aunque una lista sea más larga.
        EstadoGlobal::Mixto
    } else if queda_pendiente || !acreditada {
        EstadoGlobal::Parcial
    } else if !a_favor.is_empty() {
        EstadoGlobal::Favorable
    } else {
        EstadoGlobal::Desfavorable
    };

    let favor = if estado.permite_ganadora() {
        Some(
            if estado == EstadoGlobal::Favorable {
                "candidata"
            } else {
                "referencia"
            }
            .to_string(),
        )
    } else {
        None
    };

    EvaluacionGlobal {
        version_metodologia: VERSION_METODOLOGIA_GRUPO,
        codigo: estado.codigo().to_string(),
        estado,
        favor,
        concluyentes_a_favor: a_favor,
        concluyentes_en_contra: en_contra,
        sin_datos_suficientes: sin_datos,
        no_comparables,
        evaluadas,
        sin_peso_en_el_conjunto: no_decide,
        comparabilidad,
        por_metrica,
    }
}

/// RNG determinista (xorshift64*). No hace falta un generador de calidad
/// criptográfica: solo remuestrear índices, y así los tests son reproducibles.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Índice uniforme en `[0, n)`.
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

/// Mediana. Con un número par de muestras, media de las dos centrales.
pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    Some(if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    })
}

/// Cambio porcentual de `b` respecto a `a`. `0` si `a` es 0 (dato inválido) en vez de
/// infinito o NaN, que romperían la interfaz.
fn pct_change(a: f64, b: f64) -> f64 {
    if a.abs() < f64::EPSILON {
        0.0
    } else {
        (b - a) / a * 100.0
    }
}

/// Percentil por interpolación lineal (`p` en 0..=100). `None` si no hay muestras.
fn percentile(values: &[f64], p: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = (p / 100.0) * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        Some(sorted[lo])
    } else {
        let frac = idx - lo as f64;
        Some(sorted[lo] * (1.0 - frac) + sorted[hi] * frac)
    }
}

/// Compara dos grupos de grabaciones («antes» y «después») para una métrica.
///
/// `antes` y `despues` son los valores de cada grabación (FPS). Se descartan los que
/// no son números positivos: una grabación sin ese dato no es un cero, es un hueco.
pub fn compare_groups(antes: &[f64], despues: &[f64], metric: Metric) -> GroupComparison {
    // Se clasifica **cada** valor en vez de filtrarlo y olvidar por qué: el consumidor
    // necesita saber cuántas grabaciones cayeron y por qué motivo.
    let clasificar = |valores: &[f64]| -> (Vec<f64>, RecuentoDeGrabaciones) {
        let mut validos = Vec::with_capacity(valores.len());
        let mut no_finitos = 0usize;
        let mut no_positivos = 0usize;
        for v in valores.iter().copied() {
            if !v.is_finite() {
                no_finitos += 1;
            } else if v <= 0.0 {
                no_positivos += 1;
            } else {
                validos.push(v);
            }
        }
        let mut exclusiones = Vec::new();
        if no_finitos > 0 {
            exclusiones.push(ExclusionContada {
                motivo: MotivoDeExclusion::NoFinito,
                cuantas: no_finitos,
            });
        }
        if no_positivos > 0 {
            exclusiones.push(ExclusionContada {
                motivo: MotivoDeExclusion::NoPositivo,
                cuantas: no_positivos,
            });
        }
        (
            validos,
            RecuentoDeGrabaciones {
                presentadas: valores.len(),
                validas: 0, // se ajusta abajo con el tamaño real
                exclusiones,
            },
        )
    };

    let (a, mut cuenta_a) = clasificar(antes);
    let (d, mut cuenta_d) = clasificar(despues);
    cuenta_a.validas = a.len();
    cuenta_d.validas = d.len();

    let med_a = median(&a);
    let med_d = median(&d);
    let change = match (med_a, med_d) {
        // La misma `pct_change` de siempre; aquí solo se representa su ausencia.
        (Some(x), Some(y)) if x.abs() >= f64::EPSILON => Some(pct_change(x, y)),
        _ => None,
    };
    let floor = metric.floor_percent();

    // Sin grabaciones suficientes no se calcula intervalo: se dice que faltan, que es
    // la información útil. Calcularlo con 2+2 daría un ±20 % que asusta sin motivo.
    if a.len() < MIN_RUNS || d.len() < MIN_RUNS {
        return GroupComparison {
            version_metodologia: VERSION_METODOLOGIA_GRUPO,
            metric,
            veredicto: Veredicto::DatosInsuficientes,
            referencia: cuenta_a,
            candidata: cuenta_d,
            mediana_referencia: med_a,
            mediana_candidata: med_d,
            change_percent: change,
            variacion: ConceptosDeVariacion {
                ruido_intragrabacion_referencia_percent: None,
                ruido_intragrabacion_candidata_percent: None,
                margen_practico_percent: floor,
                // No se calcula: no hay intervalo que representar.
                incertidumbre_bootstrap_percent: None,
                variabilidad_entre_grabaciones_percent: None,
            },
            comparabilidad: Vec::new(),
            variable_evaluada: None,
        };
    }

    // Bootstrap de la diferencia de medianas. Fórmula, semilla e iteraciones intactas.
    let mut rng = Rng(SEED);
    let mut diffs: Vec<f64> = Vec::with_capacity(BOOTSTRAP_ITERATIONS);
    let mut sample_a: Vec<f64> = Vec::with_capacity(a.len());
    let mut sample_d: Vec<f64> = Vec::with_capacity(d.len());

    for _ in 0..BOOTSTRAP_ITERATIONS {
        sample_a.clear();
        sample_d.clear();
        for _ in 0..a.len() {
            sample_a.push(a[rng.below(a.len())]);
        }
        for _ in 0..d.len() {
            sample_d.push(d[rng.below(d.len())]);
        }
        let ma = median(&sample_a).unwrap_or(0.0);
        let md = median(&sample_d).unwrap_or(0.0);
        diffs.push(pct_change(ma, md));
    }

    let ci_low = percentile(&diffs, 2.5).unwrap_or(change.unwrap_or(0.0));
    let ci_high = percentile(&diffs, 97.5).unwrap_or(change.unwrap_or(0.0));

    // Se concluye solo si TODO el intervalo queda fuera del margen exigido. Es la
    // condición conservadora: si el intervalo cruza el 0 o roza el margen, no se
    // afirma nada. Un intervalo entero por encima de `floor` es una señal mucho más
    // sólida que comparar solo los puntos medios.
    let margin = floor.max(0.0);
    let veredicto = if ci_low > margin {
        Veredicto::Mejora
    } else if ci_high < -margin {
        Veredicto::Empeora
    } else {
        Veredicto::NoConcluyente
    };

    GroupComparison {
        version_metodologia: VERSION_METODOLOGIA_GRUPO,
        metric,
        veredicto,
        referencia: cuenta_a,
        candidata: cuenta_d,
        mediana_referencia: med_a,
        mediana_candidata: med_d,
        change_percent: change,
        variacion: ConceptosDeVariacion {
            ruido_intragrabacion_referencia_percent: None,
            ruido_intragrabacion_candidata_percent: None,
            margen_practico_percent: margin,
            incertidumbre_bootstrap_percent: Some(RangoDeIncertidumbre {
                bajo_percent: ci_low,
                alto_percent: ci_high,
            }),
            variabilidad_entre_grabaciones_percent: Some(VariabilidadEntreGrabaciones {
                referencia_percent: desviacion_tipica_muestral(&a),
                candidata_percent: desviacion_tipica_muestral(&d),
            }),
        },
        comparabilidad: Vec::new(),
        variable_evaluada: None,
    }
}

/// Desviación típica muestral (n-1), en % sobre la mediana del propio grupo.
///
/// Es **descriptiva**: dice cuánto se separan las grabaciones entre sí. No entra en el
/// veredicto ni sustituye al intervalo del bootstrap: mide otra cosa.
fn desviacion_tipica_muestral(valores: &[f64]) -> f64 {
    if valores.len() < 2 {
        return 0.0;
    }
    let n = valores.len() as f64;
    let media = valores.iter().sum::<f64>() / n;
    let varianza = valores
        .iter()
        .map(|v| {
            let d = v - media;
            d * d
        })
        .sum::<f64>()
        / (n - 1.0);
    let sd = varianza.sqrt();
    match median(valores) {
        Some(m) if m.abs() >= f64::EPSILON => sd / m * 100.0,
        _ => 0.0,
    }
}

// ==================== TESTS ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_mediana_aguanta_un_valor_extremo() {
        // Este es el motivo de usar mediana y no media: una sesión con un tirón
        // brutal mueve la media varios FPS y la mediana casi nada.
        let con_pico = [60.0, 61.0, 59.0, 60.5, 20.0];
        let media = con_pico.iter().sum::<f64>() / con_pico.len() as f64;
        // Ordenadas: 20, 59, 60, 60.5, 61 → la del centro es 60.
        assert_eq!(median(&con_pico), Some(60.0));
        assert!(media < 53.0, "la media sí se hunde: {media}");
    }

    #[test]
    fn la_mediana_de_un_numero_par_promedia_las_centrales() {
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(median(&[]), None);
    }

    #[test]
    fn percentiles_por_interpolacion() {
        let v = [10.0, 20.0, 30.0, 40.0, 50.0];
        assert_eq!(percentile(&v, 0.0), Some(10.0));
        assert_eq!(percentile(&v, 100.0), Some(50.0));
        assert_eq!(percentile(&v, 50.0), Some(30.0));
        assert_eq!(percentile(&v, 25.0), Some(20.0));
    }

    #[test]
    fn con_pocas_grabaciones_no_se_concluye_nada() {
        let r = compare_groups(&[60.0, 61.0], &[90.0, 91.0, 92.0], Metric::AvgFps);
        assert_eq!(r.veredicto, Veredicto::DatosInsuficientes);
        // El cambio se informa igual, pero **sin** intervalo: no se finge precisión ni se
        // rellena con ceros.
        assert!(r.change_percent.unwrap() > 40.0);
        assert!(r.variacion.incertidumbre_bootstrap_percent.is_none());
        assert!(r.variacion.variabilidad_entre_grabaciones_percent.is_none());
    }

    #[test]
    fn una_mejora_clara_y_consistente_se_detecta() {
        let antes = [58.0, 59.0, 60.0, 59.5, 60.5];
        let despues = [70.0, 71.0, 69.5, 70.5, 70.0];
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(r.veredicto, Veredicto::Mejora);
        let ci = r.variacion.incertidumbre_bootstrap_percent.unwrap();
        assert!(ci.bajo_percent > 3.0);
        assert!(r.change_percent.unwrap() > 15.0);
    }

    #[test]
    fn un_empeoramiento_claro_se_detecta() {
        let antes = [70.0, 71.0, 69.5, 70.5, 70.0];
        let despues = [58.0, 59.0, 60.0, 59.5, 60.5];
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(r.veredicto, Veredicto::Empeora);
        let ci = r.variacion.incertidumbre_bootstrap_percent.unwrap();
        assert!(ci.alto_percent < -3.0);
    }

    #[test]
    fn diferencias_pequenas_dentro_del_ruido_son_no_concluyentes() {
        // Dos grupos que se solapan: la mediana cambia, pero no se puede afirmar nada.
        let antes = [55.0, 60.0, 65.0, 58.0, 62.0];
        let despues = [57.0, 61.0, 63.0, 59.0, 66.0];
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(r.veredicto, Veredicto::NoConcluyente);
        let ci = r.variacion.incertidumbre_bootstrap_percent.unwrap();
        assert!(ci.bajo_percent < 0.0 && ci.alto_percent > 0.0);
    }

    #[test]
    fn los_percentiles_exigen_mas_margen_que_el_promedio() {
        assert!(
            Metric::Fps1PercentLow.floor_percent() > Metric::AvgFps.floor_percent(),
            "el 1 % low es más ruidoso que el promedio y no puede tener el mismo listón"
        );
        assert_eq!(
            Metric::Fps01PercentLow.floor_percent(),
            PERCENTILE_NOISE_FLOOR_PERCENT
        );
    }

    #[test]
    fn una_mejora_pequena_del_percentil_no_se_afirma_con_el_liston_del_promedio() {
        // +5 % en el 1 % low: por encima del listón del promedio (3 %), por debajo del
        // suyo (8 %). No se puede afirmar.
        let antes = [48.0, 49.0, 50.0, 49.5, 48.5];
        let despues = [51.0, 51.5, 52.0, 52.5, 51.2];
        let r = compare_groups(&antes, &despues, Metric::Fps1PercentLow);
        assert_eq!(r.veredicto, Veredicto::NoConcluyente);
    }

    #[test]
    fn el_resultado_es_reproducible() {
        // Misma semilla: dos llamadas idénticas dan el mismo intervalo. Si esto
        // cambia, la pantalla mostraría cifras distintas al recargar.
        let antes = [55.0, 60.0, 65.0, 58.0, 62.0, 59.0];
        let despues = [57.0, 61.0, 63.0, 59.0, 66.0, 60.0];
        let uno = compare_groups(&antes, &despues, Metric::AvgFps);
        let dos = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(
            uno.variacion.incertidumbre_bootstrap_percent,
            dos.variacion.incertidumbre_bootstrap_percent
        );
        assert_eq!(uno.veredicto, dos.veredicto);
    }

    #[test]
    fn descarta_los_valores_invalidos_en_vez_de_contarlos_como_cero() {
        let antes = [60.0, 61.0, f64::NAN, 0.0, 60.5];
        let r = compare_groups(&antes, &[70.0, 71.0, 70.5], Metric::AvgFps);
        assert_eq!(
            r.referencia.validas, 3,
            "NaN y 0 no son grabaciones con 0 FPS"
        );
        assert_eq!(r.candidata.validas, 3);
        assert_eq!(r.referencia.presentadas, 5);
        assert_eq!(r.referencia.descartadas(), 2);
    }

    /// Un grupo vacío **no** puede inventar una mediana de 0, ni un cambio de 0 %.
    #[test]
    fn un_grupo_vacio_no_produce_ceros_ficticios() {
        let r = compare_groups(&[], &[60.0, 61.0, 62.0], Metric::AvgFps);
        assert_eq!(r.veredicto, Veredicto::DatosInsuficientes);
        assert_eq!(r.mediana_referencia, None, "ausencia, no cero");
        assert_eq!(r.change_percent, None, "sin referencia no hay cambio");
        assert_eq!(r.candidata.validas, 3);
    }

    /// Una referencia de 0 FPS es ausencia de dato (se excluye), no un 0 real.
    #[test]
    fn una_referencia_solo_ceros_deja_todo_ausente() {
        let r = compare_groups(&[0.0, 0.0, 0.0], &[60.0, 61.0, 62.0], Metric::AvgFps);
        assert_eq!(r.referencia.validas, 0);
        assert_eq!(r.mediana_referencia, None);
        assert_eq!(r.change_percent, None);
        assert_eq!(r.veredicto, Veredicto::DatosInsuficientes);
    }

    // --- 5.4.2.D: evaluación del conjunto ------------------------------------------

    /// Construye un `GroupComparison` mínimo con el veredicto y la comparabilidad que
    /// interesen. Los números no importan aquí: se prueba la **agregación**, no la fórmula.
    fn metrica(
        m: Metric,
        v: Veredicto,
        comparabilidad: Vec<CondicionDeComparabilidad>,
    ) -> GroupComparison {
        GroupComparison {
            version_metodologia: VERSION_METODOLOGIA_GRUPO,
            metric: m,
            veredicto: v,
            referencia: RecuentoDeGrabaciones {
                presentadas: 3,
                validas: 3,
                exclusiones: Vec::new(),
            },
            candidata: RecuentoDeGrabaciones {
                presentadas: 3,
                validas: 3,
                exclusiones: Vec::new(),
            },
            mediana_referencia: Some(60.0),
            mediana_candidata: Some(61.0),
            change_percent: Some(1.6),
            variacion: ConceptosDeVariacion {
                ruido_intragrabacion_referencia_percent: None,
                ruido_intragrabacion_candidata_percent: None,
                margen_practico_percent: 3.0,
                incertidumbre_bootstrap_percent: None,
                variabilidad_entre_grabaciones_percent: None,
            },
            comparabilidad,
            variable_evaluada: None,
        }
    }

    /// Las **cuatro** condiciones acreditadas, que es lo que entrega la contextualización
    /// real. Antes esta ayuda devolvía una sola: con la regla de «lista incompleta no
    /// acredita» eso ya no representa un caso acreditado, así que se completó.
    fn comparable() -> Vec<CondicionDeComparabilidad> {
        [
            CondicionEvaluada::MetodologiaDeCalculo,
            CondicionEvaluada::ComandoDeLanzamiento,
            CondicionEvaluada::HardwareDeclarado,
            CondicionEvaluada::EsquemaDeInstantanea,
        ]
        .into_iter()
        .map(|condicion| CondicionDeComparabilidad {
            condicion,
            estado: EstadoDeComparabilidad::Compatible,
        })
        .collect()
    }

    fn incompatible() -> Vec<CondicionDeComparabilidad> {
        vec![CondicionDeComparabilidad {
            condicion: CondicionEvaluada::ComandoDeLanzamiento,
            estado: EstadoDeComparabilidad::Incompatible,
        }]
    }

    fn desconocida() -> Vec<CondicionDeComparabilidad> {
        vec![CondicionDeComparabilidad {
            condicion: CondicionEvaluada::HardwareDeclarado,
            estado: EstadoDeComparabilidad::Desconocido,
        }]
    }

    #[test]
    fn todas_a_favor_da_favorable_con_ganadora() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(Metric::Fps1PercentLow, Veredicto::Mejora, comparable()),
        ]);
        assert_eq!(e.estado, EstadoGlobal::Favorable);
        assert_eq!(e.favor.as_deref(), Some("candidata"));
        assert!(e.estado.permite_ganadora());
    }

    #[test]
    fn todas_en_contra_da_desfavorable() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Empeora, comparable()),
            metrica(Metric::Fps1PercentLow, Veredicto::Empeora, comparable()),
        ]);
        assert_eq!(e.estado, EstadoGlobal::Desfavorable);
        assert_eq!(e.favor.as_deref(), Some("referencia"));
    }

    /// `Metric::codigo()` dice en su documentación que es «el mismo que serializa
    /// `serde`». No lo era: `serde` produce `fps1_percent_low` y el código devolvía
    /// `fps_1_percent_low`, así que la interfaz comparaba cadenas que nunca llegaban.
    #[test]
    fn el_codigo_de_la_metrica_coincide_con_su_serializacion() {
        for m in [
            Metric::AvgFps,
            Metric::Fps1PercentLow,
            Metric::Fps01PercentLow,
        ] {
            let json = serde_json::to_value(m).expect("serializa");
            assert_eq!(json.as_str(), Some(m.codigo()), "{m:?}");
        }
    }

    /// Resultados contradictorios: **nunca** hay ganadora, ni aunque una lista sea mayor.
    #[test]
    fn resultados_contradictorios_no_tienen_ganadora() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(Metric::Fps1PercentLow, Veredicto::Empeora, comparable()),
            metrica(Metric::Fps01PercentLow, Veredicto::Mejora, comparable()),
        ]);
        assert_eq!(e.estado, EstadoGlobal::Mixto);
        assert_eq!(e.favor, None, "un mixto no corona a nadie");
        assert!(!e.estado.permite_ganadora());
        // Las pérdidas observadas se conservan: son el dato útil de un resultado mixto.
        assert_eq!(e.concluyentes_en_contra, vec!["fps1_percent_low"]);
        // El 0,1 % low se mide y se muestra, pero **no** decide: su mejora no entra.
        assert_eq!(e.concluyentes_a_favor, vec!["avg_fps"]);
        assert_eq!(e.sin_peso_en_el_conjunto, vec!["fps01_percent_low"]);
    }

    /// Las **pérdidas** del 0,1 % low se conservan y se ven aunque la métrica no decida
    /// el ganador. Ocultarlas cuando el conjunto no corona haría desaparecer justo el
    /// dato que el usuario necesita para decidir por su cuenta.
    #[test]
    fn las_perdidas_del_cero_uno_siguen_visibles_sin_decidir() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(Metric::Fps1PercentLow, Veredicto::Mejora, comparable()),
            metrica(Metric::Fps01PercentLow, Veredicto::Empeora, comparable()),
        ]);
        // El veredicto por métrica sigue ahí, con su código.
        let fila = e
            .por_metrica
            .iter()
            .find(|m| m.metrica == "fps01_percent_low")
            .expect("la métrica se presenta");
        assert_eq!(fila.veredicto, "empeora");
        // Pero no suma en contra del conjunto.
        assert!(e.concluyentes_en_contra.is_empty());
        assert_eq!(e.sin_peso_en_el_conjunto, vec!["fps01_percent_low"]);
        assert_eq!(e.estado, EstadoGlobal::Favorable);
    }

    /// El 0,1 % low no puede coronar a nadie por sí solo: si el resto no concluye, el
    /// conjunto no concluye (pendiente de 5.4.3).
    #[test]
    fn el_cero_uno_no_decide_el_conjunto_el_solo() {
        let favor = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::NoConcluyente, comparable()),
            metrica(
                Metric::Fps1PercentLow,
                Veredicto::NoConcluyente,
                comparable(),
            ),
            metrica(Metric::Fps01PercentLow, Veredicto::Mejora, comparable()),
        ]);
        assert!(!favor.estado.permite_ganadora(), "{:?}", favor.estado);
        assert_eq!(favor.favor, None);
        // Su veredicto por métrica sigue visible.
        assert!(favor
            .por_metrica
            .iter()
            .any(|m| m.metrica == "fps01_percent_low"));
        assert_eq!(favor.sin_peso_en_el_conjunto, vec!["fps01_percent_low"]);

        // Y una pérdida en el 0,1 % low tampoco convierte el conjunto en desfavorable.
        let contra = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::NoConcluyente, comparable()),
            metrica(
                Metric::Fps1PercentLow,
                Veredicto::NoConcluyente,
                comparable(),
            ),
            metrica(Metric::Fps01PercentLow, Veredicto::Empeora, comparable()),
        ]);
        assert!(!contra.estado.permite_ganadora(), "{:?}", contra.estado);
        assert!(contra.concluyentes_en_contra.is_empty());
    }

    /// Parcial: se concluyó algo, pero no se pudo evaluar todo. Se afirma el cambio de lo
    /// evaluado y se niega la victoria sobre el conjunto.
    #[test]
    fn resultado_parcial_por_metricas_sin_datos_no_tiene_ganadora() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(
                Metric::Fps1PercentLow,
                Veredicto::DatosInsuficientes,
                comparable(),
            ),
        ]);
        assert_eq!(e.estado, EstadoGlobal::Parcial);
        assert_eq!(e.favor, None);
        assert_eq!(e.sin_datos_suficientes, vec!["fps1_percent_low"]);
        assert_eq!(e.concluyentes_a_favor, vec!["avg_fps"]);
    }

    /// Comparabilidad **desconocida** (no incompatible): no acredita, así que no hay
    /// ganadora. Falta de información no es compatibilidad.
    #[test]
    fn comparabilidad_desconocida_degrada_a_parcial_sin_ganadora() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(Metric::Fps1PercentLow, Veredicto::Mejora, desconocida()),
        ]);
        assert_eq!(e.estado, EstadoGlobal::Parcial);
        assert_eq!(e.favor, None);
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Desconocido);
    }

    /// Incompatible: la métrica **no puede** sumar a favor aunque su bootstrap diga mejora.
    #[test]
    fn una_metrica_no_comparable_no_suma_a_favor() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(Metric::Fps1PercentLow, Veredicto::Mejora, incompatible()),
        ]);
        assert_eq!(e.no_comparables, vec!["fps1_percent_low"]);
        assert_eq!(e.concluyentes_a_favor, vec!["avg_fps"]);
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Incompatible);
        assert_eq!(e.estado, EstadoGlobal::Parcial);
        assert_eq!(e.favor, None);
    }

    /// Solo con FPS medios en mejora y el resto sin datos: **no** es una ganadora. Es el
    /// caso que la fase llama «usar los FPS medios como veredicto global».
    #[test]
    fn los_fps_medios_solos_no_dan_un_veredicto_global() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::Mejora, comparable()),
            metrica(
                Metric::Fps1PercentLow,
                Veredicto::DatosInsuficientes,
                comparable(),
            ),
            metrica(
                Metric::Fps01PercentLow,
                Veredicto::DatosInsuficientes,
                comparable(),
            ),
        ]);
        assert!(!e.estado.permite_ganadora());
        assert_eq!(e.estado, EstadoGlobal::Parcial);
        assert_eq!(e.favor, None);
    }

    /// Nada evaluable: datos insuficientes, no «sin cambio».
    #[test]
    fn sin_ninguna_metrica_evaluable_son_datos_insuficientes() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::DatosInsuficientes, comparable()),
            metrica(
                Metric::Fps1PercentLow,
                Veredicto::DatosInsuficientes,
                comparable(),
            ),
        ]);
        assert_eq!(e.estado, EstadoGlobal::DatosInsuficientes);
        assert_eq!(e.favor, None);
    }

    /// Ausencia de cambio concluyente ≠ datos insuficientes ≠ equivalencia.
    #[test]
    fn no_concluyente_es_ausencia_de_cambio_no_equivalencia() {
        let e = evaluar_conjunto(&[
            metrica(Metric::AvgFps, Veredicto::NoConcluyente, comparable()),
            metrica(
                Metric::Fps1PercentLow,
                Veredicto::NoConcluyente,
                comparable(),
            ),
        ]);
        assert_eq!(e.estado, EstadoGlobal::NoConcluyente);
        assert_eq!(e.favor, None);
        assert!(!e.estado.permite_ganadora());
        // No se afirma que los dos sean iguales: no hay ningún campo de equivalencia.
        assert!(e.sin_datos_suficientes.is_empty());
        assert!(!e.evaluadas.is_empty());
    }

    /// Cada métrica viaja con su código y con lo que se descartó, para que la interfaz
    /// pueda mostrar la pérdida aunque el global no concluya.
    #[test]
    fn la_evaluacion_lleva_el_codigo_de_cada_metrica_y_sus_descartes() {
        let mut m = metrica(Metric::AvgFps, Veredicto::Mejora, comparable());
        m.referencia.presentadas = 5;
        m.referencia.validas = 3;
        m.referencia.exclusiones = vec![ExclusionContada {
            motivo: MotivoDeExclusion::NoPositivo,
            cuantas: 2,
        }];
        let e = evaluar_conjunto(&[m]);
        let detalle = &e.por_metrica[0];
        assert_eq!(detalle.metrica, "avg_fps");
        assert_eq!(detalle.veredicto, "mejora");
        assert_eq!(detalle.descartadas, 2);
        assert_eq!(detalle.exclusiones, vec!["no_positivo"]);
    }

    #[test]
    fn los_estados_globales_serializan_por_codigo_estable() {
        for (estado, codigo) in [
            (EstadoGlobal::Favorable, "favorable"),
            (EstadoGlobal::Desfavorable, "desfavorable"),
            (EstadoGlobal::Mixto, "mixto"),
            (EstadoGlobal::Parcial, "parcial"),
            (EstadoGlobal::NoConcluyente, "no_concluyente"),
            (EstadoGlobal::DatosInsuficientes, "datos_insuficientes"),
        ] {
            assert_eq!(estado.codigo(), codigo);
            let json = serde_json::to_string(&estado).unwrap();
            assert_eq!(json, format!("\"{codigo}\""));
        }
        assert!(EstadoGlobal::Favorable.permite_ganadora());
        assert!(!EstadoGlobal::Mixto.permite_ganadora());
        assert!(!EstadoGlobal::Parcial.permite_ganadora());
    }

    // --- 5.4.2.B: recuentos, motivos, ausencia y separación de conceptos ---------------

    #[test]
    fn las_exclusiones_se_cuentan_por_motivo_y_por_lado() {
        let antes = [60.0, f64::NAN, 0.0, -3.0, 61.0, f64::INFINITY];
        let despues = [70.0, 70.5, 71.0];
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(r.referencia.presentadas, 6);
        assert_eq!(r.referencia.validas, 2);
        assert_eq!(r.referencia.descartadas(), 4);
        // Un no finito (NaN) y otro (infinito); dos no positivos (0 y -3).
        assert_eq!(
            r.referencia.exclusiones,
            vec![
                ExclusionContada {
                    motivo: MotivoDeExclusion::NoFinito,
                    cuantas: 2
                },
                ExclusionContada {
                    motivo: MotivoDeExclusion::NoPositivo,
                    cuantas: 2
                },
            ]
        );
        assert!(r.candidata.exclusiones.is_empty());
    }

    /// El margen práctico y la incertidumbre son cosas distintas y se transportan
    /// separadas: el margen es una decisión, el intervalo una estimación condicionada.
    #[test]
    fn margen_practico_e_incertidumbre_son_conceptos_separados() {
        let antes = [58.0, 59.0, 60.0, 59.5, 60.5];
        let despues = [70.0, 71.0, 69.5, 70.5, 70.0];
        let r = compare_groups(&antes, &despues, Metric::AvgFps);
        assert_eq!(r.variacion.margen_practico_percent, 3.0);
        let ci = r.variacion.incertidumbre_bootstrap_percent.unwrap();
        assert_ne!(
            ci.bajo_percent, r.variacion.margen_practico_percent,
            "el intervalo no es el margen"
        );
        // El ruido intragrabación no lo puede calcular esta función: no consta.
        assert_eq!(r.variacion.ruido_intragrabacion_referencia_percent, None);
        // La variabilidad entre grabaciones sí: es descriptiva y hay 5 por lado.
        let v = r.variacion.variabilidad_entre_grabaciones_percent.unwrap();
        assert!(v.referencia_percent.is_finite() && v.candidata_percent.is_finite());
    }

    #[test]
    fn la_variabilidad_entre_grabaciones_no_cambia_el_veredicto() {
        // Dos grupos con la misma mediana y distinta dispersión: el veredicto lo decide el
        // intervalo, no la desviación típica.
        let juntos = [60.0, 60.0, 60.0, 60.0, 60.0];
        let dispersos = [55.0, 57.0, 60.0, 63.0, 65.0];
        let r = compare_groups(&juntos, &dispersos, Metric::AvgFps);
        let v = r.variacion.variabilidad_entre_grabaciones_percent.unwrap();
        assert!(v.candidata_percent > v.referencia_percent);
        assert_eq!(r.veredicto, Veredicto::NoConcluyente);
    }

    #[test]
    fn la_version_del_contrato_viaja_en_el_resultado() {
        let r = compare_groups(&[60.0, 61.0, 62.0], &[70.0, 71.0, 72.0], Metric::AvgFps);
        assert_eq!(r.version_metodologia, VERSION_METODOLOGIA_GRUPO);
    }

    #[test]
    fn sin_comparabilidad_declarada_el_estado_global_no_es_compatible() {
        // `compare_groups` no evalúa condiciones: lista vacía. Que no haya condiciones
        // conocidas **no** equivale a que sean compatibles. Esta prueba fijaba antes
        // `Compatible`, que es justo el defecto: dejaba acreditar sin contextualizar.
        let r = compare_groups(&[60.0, 61.0, 62.0], &[70.0, 71.0, 72.0], Metric::AvgFps);
        assert!(r.comparabilidad.is_empty());
        assert_eq!(
            r.comparabilidad_global(),
            EstadoDeComparabilidad::Desconocido,
            "lista vacía = no se consultó ninguna condición; no acredita nada"
        );
    }

    #[test]
    fn una_fila_sin_contextualizar_no_corona_ganadora() {
        // El caso que produjo el falso `Favorable` de BETA: dos métricas que mejoran, sin
        // pasar por `contextualizar_grupo`. Antes el conjunto se creía acreditado y
        // nombraba ganadora; sin evidencia de comparabilidad no puede.
        let filas = vec![
            compare_groups(&[60.0, 60.0, 60.0], &[72.0, 72.0, 72.0], Metric::AvgFps),
            compare_groups(
                &[50.0, 50.0, 50.0],
                &[62.0, 62.0, 62.0],
                Metric::Fps1PercentLow,
            ),
        ];
        let e = evaluar_conjunto(&filas);
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Desconocido);
        assert_eq!(
            e.favor, None,
            "sin comparabilidad acreditada no hay ganadora"
        );
        // H3 cambia este estado a propósito: sin contexto, el hardware es `Desconocido`,
        // y una mejora medida con el equipo sin acreditar no es una conclusión. `Parcial`
        // todavía publicaba las dos métricas como «concluyentes a favor», que es la
        // conclusión interpretativa que el gate retira. Ahora son `NoConcluyente`.
        assert_eq!(e.estado, EstadoGlobal::NoConcluyente);
        // El cambio observado no se pierde: sigue viéndose por métrica, con su magnitud.
        assert_eq!(e.concluyentes_a_favor.len(), 0);
        assert_eq!(e.por_metrica.len(), 2);
        // La cifra sigue ahí (dirección y magnitud), pero el veredicto **publicable** no
        // anuncia una mejora sin hardware acreditado (`veredicto_publicable`).
        assert_eq!(e.por_metrica[0].veredicto, "no_concluyente");
    }

    #[test]
    fn una_lista_incompleta_tampoco_acredita() {
        // Menos de las cuatro condiciones = la contextualización no terminó. Las que hay
        // son compatibles, pero lo que falta no se puede dar por bueno.
        let mut r = compare_groups(&[60.0, 61.0, 62.0], &[70.0, 71.0, 72.0], Metric::AvgFps);
        r.comparabilidad = vec![CondicionDeComparabilidad {
            condicion: CondicionEvaluada::MetodologiaDeCalculo,
            estado: EstadoDeComparabilidad::Compatible,
        }];
        assert_eq!(
            r.comparabilidad_global(),
            EstadoDeComparabilidad::Desconocido,
            "una lista corta no es una lista completa de compatibles"
        );
    }

    #[test]
    fn una_sola_condicion_incompatible_manda_sobre_las_demas() {
        let mut r = compare_groups(&[60.0, 61.0, 62.0], &[70.0, 71.0, 72.0], Metric::AvgFps);
        r.comparabilidad = vec![
            CondicionDeComparabilidad {
                condicion: CondicionEvaluada::MetodologiaDeCalculo,
                estado: EstadoDeComparabilidad::Compatible,
            },
            CondicionDeComparabilidad {
                condicion: CondicionEvaluada::HardwareDeclarado,
                estado: EstadoDeComparabilidad::Incompatible,
            },
        ];
        assert_eq!(
            r.comparabilidad_global(),
            EstadoDeComparabilidad::Incompatible
        );
    }

    #[test]
    fn una_condicion_desconocida_nunca_se_vuelve_compatible() {
        let mut r = compare_groups(&[60.0, 61.0, 62.0], &[70.0, 71.0, 72.0], Metric::AvgFps);
        r.comparabilidad = vec![
            CondicionDeComparabilidad {
                condicion: CondicionEvaluada::MetodologiaDeCalculo,
                estado: EstadoDeComparabilidad::Compatible,
            },
            CondicionDeComparabilidad {
                condicion: CondicionEvaluada::ComandoDeLanzamiento,
                estado: EstadoDeComparabilidad::Desconocido,
            },
        ];
        assert_eq!(
            r.comparabilidad_global(),
            EstadoDeComparabilidad::Desconocido
        );
    }

    // --- Serialización: el contrato es lo que cruza el IPC ----------------------------

    #[test]
    fn la_ausencia_se_serializa_como_ausencia_y_no_como_cero() {
        let r = compare_groups(&[], &[], Metric::AvgFps);
        let json = serde_json::to_value(&r).unwrap();
        assert!(json.get("mediana_referencia").is_none());
        assert!(json.get("mediana_candidata").is_none());
        assert!(json.get("change_percent").is_none());
        assert!(json["variacion"]
            .get("incertidumbre_bootstrap_percent")
            .is_none());
        assert!(json["variacion"]
            .get("variabilidad_entre_grabaciones_percent")
            .is_none());
        // Lo que sí existe es el margen (una decisión) y la versión (un identificador).
        assert_eq!(json["variacion"]["margen_practico_percent"], 3.0);
        assert_eq!(json["version_metodologia"], VERSION_METODOLOGIA_GRUPO);
    }

    #[test]
    fn un_veredicto_desconocido_no_se_degrada_al_deserializar() {
        let malo = serde_json::json!({
            "version_metodologia": 1,
            "metric": "avg_fps",
            "veredicto": "ganador_global",
            "referencia": { "presentadas": 0, "validas": 0 },
            "candidata": { "presentadas": 0, "validas": 0 },
            "variacion": { "margen_practico_percent": 3.0 }
        });
        assert!(
            serde_json::from_value::<GroupComparison>(malo).is_err(),
            "una unión cerrada rechaza lo que no conoce en vez de inventar un valor"
        );
    }

    #[test]
    fn una_metrica_desconocida_tampoco_se_degrada() {
        let malo = serde_json::json!({
            "version_metodologia": 1,
            "metric": "fps_mediana",
            "veredicto": "mejora",
            "referencia": { "presentadas": 0, "validas": 0 },
            "candidata": { "presentadas": 0, "validas": 0 },
            "variacion": { "margen_practico_percent": 3.0 }
        });
        assert!(serde_json::from_value::<GroupComparison>(malo).is_err());
    }

    #[test]
    fn el_contrato_sobrevive_a_ida_y_vuelta() {
        let r = compare_groups(
            &[60.0, 61.0, f64::NAN, 62.0],
            &[70.0, 71.0, 72.0],
            Metric::Fps1PercentLow,
        );
        let json = serde_json::to_string(&r).unwrap();
        let vuelta: GroupComparison = serde_json::from_str(&json).unwrap();
        assert_eq!(vuelta, r);
        assert_eq!(vuelta.referencia.descartadas(), 1);
    }
}

#[cfg(test)]
mod comprobacion_e {
    use super::*;

    fn base(m: Metric, v: Veredicto, c: Vec<CondicionDeComparabilidad>) -> GroupComparison {
        GroupComparison {
            version_metodologia: VERSION_METODOLOGIA_GRUPO,
            metric: m,
            veredicto: v,
            referencia: RecuentoDeGrabaciones {
                presentadas: 3,
                validas: 3,
                exclusiones: Vec::new(),
            },
            candidata: RecuentoDeGrabaciones {
                presentadas: 3,
                validas: 3,
                exclusiones: Vec::new(),
            },
            mediana_referencia: Some(60.0),
            mediana_candidata: Some(61.0),
            change_percent: Some(1.0),
            variacion: ConceptosDeVariacion {
                ruido_intragrabacion_referencia_percent: None,
                ruido_intragrabacion_candidata_percent: None,
                margen_practico_percent: 3.0,
                incertidumbre_bootstrap_percent: None,
                variabilidad_entre_grabaciones_percent: None,
            },
            comparabilidad: c,
            variable_evaluada: None,
        }
    }

    /// Barrido exhaustivo: ninguna combinación de estados conocidos puede dar
    /// favorable/desfavorable si alguna condición es desconocida o incompatible.
    #[test]
    fn ninguna_combinacion_permite_ganadora_sin_comparabilidad_acreditada() {
        let estados = [
            EstadoDeComparabilidad::Compatible,
            EstadoDeComparabilidad::Desconocido,
            EstadoDeComparabilidad::Incompatible,
        ];
        let veredictos = [
            Veredicto::Mejora,
            Veredicto::Empeora,
            Veredicto::NoConcluyente,
            Veredicto::DatosInsuficientes,
        ];
        let metricas = [
            Metric::AvgFps,
            Metric::Fps1PercentLow,
            Metric::Fps01PercentLow,
        ];

        let mut casos = 0;
        // Todas las combinaciones de veredicto/comparabilidad para las 3 métricas es
        // 4^3 * 3^3 = 1728; se recorre entera.
        for a in 0..4usize {
            for b in 0..4usize {
                for c in 0..4usize {
                    for ea in 0..3usize {
                        for eb in 0..3usize {
                            for ec in 0..3usize {
                                let filas = vec![
                                    base(
                                        metricas[0],
                                        veredictos[a],
                                        vec![CondicionDeComparabilidad {
                                            condicion: CondicionEvaluada::ComandoDeLanzamiento,
                                            estado: estados[ea],
                                        }],
                                    ),
                                    base(
                                        metricas[1],
                                        veredictos[b],
                                        vec![CondicionDeComparabilidad {
                                            condicion: CondicionEvaluada::HardwareDeclarado,
                                            estado: estados[eb],
                                        }],
                                    ),
                                    base(
                                        metricas[2],
                                        veredictos[c],
                                        vec![CondicionDeComparabilidad {
                                            condicion: CondicionEvaluada::MetodologiaDeCalculo,
                                            estado: estados[ec],
                                        }],
                                    ),
                                ];
                                let e = evaluar_conjunto(&filas);
                                casos += 1;
                                if e.estado.permite_ganadora() {
                                    assert_eq!(
                                        e.comparabilidad,
                                        EstadoDeComparabilidad::Compatible,
                                        "ganadora con comparabilidad {:?} en {:?}",
                                        e.comparabilidad,
                                        e.estado
                                    );
                                    assert!(
                                        matches!(
                                            e.estado,
                                            EstadoGlobal::Favorable | EstadoGlobal::Desfavorable
                                        ),
                                        "estado ganador inesperado: {:?}",
                                        e.estado
                                    );
                                }
                                // Y al revés: mixto nunca corona.
                                if e.estado == EstadoGlobal::Mixto {
                                    assert!(!e.estado.permite_ganadora());
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(casos, 1728);
    }
}

#[cfg(test)]
mod pruebas_comparabilidad_estructural {
    use super::*;

    /// Una fila comparable con las cuatro condiciones dadas, en el orden indicado.
    fn fila_con(condiciones: Vec<(CondicionEvaluada, EstadoDeComparabilidad)>) -> GroupComparison {
        let mut r = compare_groups(&[60.0, 61.0, 62.0], &[70.0, 71.0, 72.0], Metric::AvgFps);
        r.comparabilidad = condiciones
            .into_iter()
            .map(|(condicion, estado)| CondicionDeComparabilidad { condicion, estado })
            .collect();
        r
    }

    fn las_cuatro() -> Vec<(CondicionEvaluada, EstadoDeComparabilidad)> {
        CONDICIONES_OBLIGATORIAS
            .iter()
            .map(|c| (*c, EstadoDeComparabilidad::Compatible))
            .collect()
    }

    use EstadoDeComparabilidad::{Compatible, Desconocido, Incompatible};

    #[test]
    fn las_cuatro_compatibles_acreditan() {
        assert_eq!(fila_con(las_cuatro()).comparabilidad_global(), Compatible);
    }

    #[test]
    fn cuatro_duplicadas_no_acreditan() {
        // La longitud es la correcta, pero faltan tres condiciones distintas.
        let duplicadas = vec![(CondicionEvaluada::MetodologiaDeCalculo, Compatible); 4];
        assert_eq!(fila_con(duplicadas).comparabilidad_global(), Desconocido);
    }

    #[test]
    fn una_ausente_sustituida_por_otra_duplicada_no_acredita() {
        // Falta `EsquemaDeInstantanea` y en su lugar viene otra copia de hardware.
        let mut condiciones = las_cuatro();
        condiciones[3] = (CondicionEvaluada::HardwareDeclarado, Compatible);
        assert_eq!(fila_con(condiciones).comparabilidad_global(), Desconocido);
    }

    #[test]
    fn una_duplicada_de_mas_no_acredita() {
        // Las cuatro buenas **y** una quinta repetida: la lista está mal formada.
        let mut condiciones = las_cuatro();
        condiciones.push((CondicionEvaluada::MetodologiaDeCalculo, Compatible));
        assert_eq!(fila_con(condiciones).comparabilidad_global(), Desconocido);
    }

    #[test]
    fn el_orden_no_altera_el_resultado() {
        let mut al_reves = las_cuatro();
        al_reves.reverse();
        assert_eq!(fila_con(al_reves).comparabilidad_global(), Compatible);
    }

    #[test]
    fn la_incompatibilidad_explicita_manda() {
        // Aunque falten condiciones, una incompatibilidad ya niega la comparación.
        let mut condiciones = las_cuatro();
        condiciones.truncate(2);
        condiciones[0].1 = Incompatible;
        assert_eq!(fila_con(condiciones).comparabilidad_global(), Incompatible);

        // Y en una lista completa también.
        let mut completa = las_cuatro();
        completa[2].1 = Incompatible;
        assert_eq!(fila_con(completa).comparabilidad_global(), Incompatible);

        // Y con duplicadas de por medio.
        let mut sucia = vec![(CondicionEvaluada::MetodologiaDeCalculo, Compatible); 4];
        sucia[1].1 = Incompatible;
        assert_eq!(fila_con(sucia).comparabilidad_global(), Incompatible);
    }

    #[test]
    fn una_desconocida_no_acredita() {
        let mut condiciones = las_cuatro();
        condiciones[1].1 = Desconocido;
        assert_eq!(fila_con(condiciones).comparabilidad_global(), Desconocido);
    }

    #[test]
    fn la_vacia_no_acredita() {
        assert_eq!(fila_con(Vec::new()).comparabilidad_global(), Desconocido);
    }

    /// Una estructura incorrecta no puede ascender a ganadora global.
    ///
    /// Es el daño real de la garantía anterior: dos filas que mejoran y una lista de
    /// condiciones mal formada bastaban para coronar un ganador.
    #[test]
    fn una_estructura_incorrecta_no_corona_ganadora() {
        let buenas = vec![fila_con(las_cuatro()), {
            let mut r = compare_groups(
                &[50.0, 50.0, 50.0],
                &[62.0, 62.0, 62.0],
                Metric::Fps1PercentLow,
            );
            r.comparabilidad = las_cuatro()
                .into_iter()
                .map(|(condicion, estado)| CondicionDeComparabilidad { condicion, estado })
                .collect();
            r
        }];
        // Control: con la lista bien formada sí hay ganadora.
        let control = evaluar_conjunto(&buenas);
        assert_eq!(control.estado, EstadoGlobal::Favorable);
        assert!(control.favor.is_some());

        // Las mismas filas, pero con las condiciones duplicadas.
        let malas: Vec<GroupComparison> = buenas
            .iter()
            .map(|r| {
                let mut copia = r.clone();
                copia.comparabilidad =
                    vec![(CondicionEvaluada::MetodologiaDeCalculo, Compatible); 4]
                        .into_iter()
                        .map(|(condicion, estado)| CondicionDeComparabilidad { condicion, estado })
                        .collect();
                copia
            })
            .collect();
        let mal = evaluar_conjunto(&malas);
        assert_ne!(mal.estado, EstadoGlobal::Favorable);
        assert_eq!(mal.favor, None);
    }
}

/// Instrumentación experimental de la fase 5.4.3.B.1.b.
///
/// Vive en un módulo aparte para no mezclar la validación matemática del motor con las
/// pruebas de comportamiento. Sólo se compila bajo `cfg(test)` y no altera la aplicación.
#[cfg(test)]
mod stats_b3;

/// Infraestructura experimental reutilizable de la fase 5.4.3.B.1.a.
///
/// Armazón de celdas, semillas, resultados y reanudación. Bajo `cfg(test)` y sin
/// experimentos dentro: los bloques B.2, B.3 y B.9 aportan sus celdas.
#[cfg(test)]
mod infra_experimental;

/// Referencias matemáticas independientes y generadores sintéticos de 5.4.3.B.2.
///
/// Solo bajo `cfg(test)`. Las referencias se derivan de forma analítica (no reutilizan
/// las funciones de producción) y los generadores son deterministas dada la semilla.
#[cfg(test)]
mod stats_b2;
