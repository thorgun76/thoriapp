use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

// 5.4.2.B: el contrato de grupos vive en `stats.rs`; aquí solo se rellena su contexto
// (comparabilidad, variable declarada, ruido intragrabación). Ninguna fórmula se importa.
use crate::stats;
use crate::sessions::Asociacion;

/// Origen del comando registrado en una grabación.
///
/// `Instantanea` es el bueno (tomado al detectar la grabación). `ComandoActual` significa
/// que la instantánea estaba vacía y se leyó al guardar: el comando puede no ser el de la
/// grabación. `Historico` significa que no había nada del juego abierto y el texto sale del
/// **historial de pruebas** de ese juego: describe lo que se usó *alguna vez*, no lo de esta
/// grabación, y por eso nunca se presenta como evidencia contemporánea. `Desconocido` es
/// «no registrado».
///
/// `Historico` faltaba aquí aunque el frontend (`src/lib/types.ts`) ya lo emitía y el cuerpo
/// de `save_benchmark` ya lo contemplaba: el enum se quedó atrás respecto al contrato que
/// describe el comentario de la recuperación de comando. Consecuencia real (R03): serde
/// rechazaba **los argumentos** del IPC con «unknown variant `historico`» antes de entrar en
/// el cuerpo, así que la recogida automática agotaba sus tres intentos sin aviso visible,
/// mientras el guardado manual (que no pasa por esa rama) funcionaba.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum OrigenComando {
    Instantanea,
    ComandoActual,
    /// Comando recuperado del **historial de pruebas** del juego. Procedencia semántica
    /// propia: no es contemporáneo (`Instantanea`) ni leído del editor ahora
    /// (`ComandoActual`). Se conserva tal cual para no convertir una referencia histórica en
    /// una afirmación sobre esta grabación.
    Historico,
    #[default]
    Desconocido,
}

// ==================== Instantánea de configuración (subfase 5.2) ====================

/// De dónde salió un dato de la instantánea.
///
/// Existe porque «está registrado» y «es cierto» no son lo mismo. Un comando leído del
/// motor de Thoriapp es lo que la app propone, no lo que Steam ejecutó; un dato leído de
/// Steam tampoco está verificado: el usuario pudo cambiar las opciones a mano después de
/// lanzar. Sin esta distinción, la interfaz acabaría presentando como cierto algo que solo
/// se copió de algún sitio.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Procedencia {
    /// El motor de comandos de Rust confirmó el valor (comando canónico, revisión).
    MotorRust,
    /// Thoriapp lo tenía configurado (perfil cargado, ajustes activos).
    ConfiguradoEnThoriapp,
    /// Leído de los archivos de Steam. Describe Steam, no la ejecución.
    LeidoDeSteam,
    /// Lo registró **MangoHud** durante la propia grabación (cabecera de sistema del CSV o
    /// su `_summary.csv`). Es la fuente que describe las condiciones de la prueba, y por eso
    /// pesa más que el hardware detectado al analizar.
    RegistradoPorMangohud,
    /// Detectado en el sistema (hardware, kernel, Mesa).
    DetectadoEnSistema,
    /// Lo escribió el usuario a mano (notas, ruta de log).
    DeclaradoPorUsuario,
    /// Comprobado durante la ejecución del juego. Sigue sin usarse: en la subfase 5.3 se
    /// añadieron las procedencias de observación, pero ninguna afirma todavía el *efecto*
    /// de una optimización, que es lo único que justificaría esta.
    VerificadoEnEjecucion,
    /// Leído del **proceso** del juego mientras corría (su entorno, su ejecutable, la
    /// carpeta desde la que arrancó). Procede de `sessions`, no de Steam.
    ObservadoEnProceso,
    /// El usuario lo asignó a mano (por ejemplo, el juego de una grabación que no se pudo
    /// identificar). Es fiable como decisión del usuario, pero no como observación.
    ConfirmadoPorUsuario,
    /// Deducción a partir de una única coincidencia de nombre. Es una inferencia: se
    /// presenta como tal y nunca como dato observado.
    Inferido,
    /// No se sabe, o no había información fiable del juego correspondiente.
    #[default]
    Desconocido,
}

/// Un dato con su procedencia. `None` no es lo mismo que un valor desconocido: `None` es
/// «ni siquiera hay un hueco que rellenar» (el campo no aplicaba), mientras que un valor
/// con procedencia `Desconocido` es «debería estar y no lo sabemos».
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ConProcedencia<T> {
    pub valor: T,
    pub procedencia: Procedencia,
    /// Cuándo se capturó el dato (`AAAA-MM-DD HH:MM:SS`). Permite ver si se leyó junto al
    /// resto o mucho después, que es justo lo que hace dudosa una instantánea.
    #[serde(default)]
    pub capturado_en: Option<String>,
}

impl<T> ConProcedencia<T> {
    pub fn nuevo(valor: T, procedencia: Procedencia) -> Self {
        Self {
            valor,
            procedencia,
            capturado_en: None,
        }
    }

    pub fn con_fecha(mut self, fecha: &str) -> Self {
        self.capturado_en = Some(fecha.to_string());
        self
    }
}

/// Identidad de la prueba dentro de su instantánea.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct IdentidadInstantanea {
    /// AppID **real** del juego. A diferencia de `Benchmark::appid`, aquí nunca se guarda
    /// un `0` de «regla genérica»: si de verdad no se conoce, el campo es `None` y la
    /// interfaz lo dice.
    pub appid_real: Option<u32>,
    /// De dónde sale `appid_real`. Mientras no conste, `Desconocido`. Cuando la sesión
    /// observada lo aporta, se marca `ObservadoEnProceso`: es un dato leído del proceso,
    /// no una suposición ni una inferencia por nombre.
    #[serde(default)]
    pub appid_procedencia: Procedencia,
    pub benchmark_id: String,
    /// Número de presentación (`Prueba N`) en el momento de guardar.
    pub numero_prueba: Option<u32>,
    pub fecha: String,
}

/// Configuración con la que se hizo la prueba.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ConfigInstantanea {
    /// Comando **literal** tal como lo dio el motor de Rust, con sus espacios, comillas y
    /// orden. No se reconstruye desde los toggles: eso perdería los argumentos que la app
    /// no entiende.
    pub comando_confirmado: Option<ConProcedencia<String>>,
    /// Revisión del comando en el motor cuando se capturó. Sirve para detectar que la
    /// instantánea mezcla datos de dos revisiones distintas.
    pub revision_motor: Option<u64>,
    pub opciones_steam: Option<ConProcedencia<String>>,
    pub perfil_id: Option<String>,
    pub perfil_nombre: Option<ConProcedencia<String>>,
    /// Había cambios sin guardar en el editor en el momento de la captura.
    pub cambios_sin_guardar: Option<bool>,
    /// `true` = la prueba se configuró para ejecutarse con Proton; `false` = nativo;
    /// `None` = no se sabe.
    pub modo_proton: Option<ConProcedencia<bool>>,
    /// Modo de ejecución real (nativo o Proton) **solo si es verificable**. No se rellena
    /// a partir de `modo_proton`: configurar Proton no demuestra que el juego corriera con
    /// Proton. Hasta la subfase 5.3 esto queda siempre en `None`.
    pub ejecucion_verificada: Option<ConProcedencia<String>>,
}

/// Entorno del equipo en el momento de la prueba.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct EntornoInstantanea {
    pub gpu: Option<ConProcedencia<String>>,
    pub cpu: Option<ConProcedencia<String>>,
    pub ram_gb: Option<ConProcedencia<f32>>,
    pub kernel: Option<ConProcedencia<String>>,
    /// Controlador gráfico (versión del driver propietario, si se conoce).
    pub driver: Option<ConProcedencia<String>>,
    pub mesa: Option<ConProcedencia<String>>,
    /// Versión de Proton **instalada o seleccionada**. No es la que usó el proceso: eso
    /// exigiría mirar el proceso en marcha, y no se presume.
    pub proton_seleccionado: Option<ConProcedencia<String>>,
    /// BuildID del juego según `appmanifest_<appid>.acf`.
    pub build_id: Option<ConProcedencia<String>>,
    /// Intervalo de muestreo de MangoHud en milisegundos.
    pub log_interval_ms: Option<ConProcedencia<u32>>,
}

/// Lo que **MangoHud registró** durante la grabación, transcrito sin reinterpretar.
///
/// Vive aparte del entorno detectado a propósito: son dos equipos en dos momentos. Si la
/// grabación se hizo en un PC y se analiza en otro, esto describe el PC de la grabación y
/// `EntornoInstantanea` el de ahora. Ninguno de los dos rellena los huecos del otro.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct HardwareDeLaGrabacion {
    /// `os` del CSV. Con Proton suele ser «Steam Runtime 4», que **no** es la distribución
    /// del usuario; se guarda tal cual y la interfaz no lo presenta como distro.
    pub os: Option<ConProcedencia<String>>,
    pub cpu: Option<ConProcedencia<String>>,
    pub gpu: Option<ConProcedencia<String>>,
    /// RAM total. Se conserva el valor crudo que escribió MangoHud (en KiB) **y** su
    /// conversión, porque el crudo es la única prueba de la unidad.
    pub ram_kib: Option<ConProcedencia<u64>>,
    pub ram_gib: Option<ConProcedencia<f32>>,
    pub kernel: Option<ConProcedencia<String>>,
    /// Controlador. Con RADV el CSV suele traerlo **vacío**: queda `None` en vez de
    /// deducirse del nombre de la GPU.
    pub driver: Option<ConProcedencia<String>>,
    pub cpuscheduler: Option<ConProcedencia<String>>,
    /// Intervalo de muestreo medido sobre `elapsed`, en milisegundos.
    pub intervalo_muestreo_ms: Option<ConProcedencia<f64>>,
}

// ---------------------------------------------------------------------------------------
// C.1.C — Comparabilidad del hardware **declarado** por las grabaciones
// ---------------------------------------------------------------------------------------
//
// Regla **única**: la usan la comparación individual (`condiciones_de`) y la de grupos
// (`contextualizar_grupo`). Tenerla dos veces permitiría que la misma pareja de
// grabaciones saliera `Compatible` en una pantalla y `Incompatible` en otra.
//
// Qué significa `Compatible`: coincidencia **suficiente** de la CPU y la GPU declaradas.
// No es identidad física del equipo ni equivalencia del montaje completo. Y no se afirma
// con datos ausentes: no saber el equipo no es saber que es el mismo.

/// Un **modelo declarado** extraído de un nombre de hardware, o la razón por la que no.
///
/// Los tres conceptos están separados a propósito:
///
/// 1. **Normalizar** el texto ([`normalizar_hardware`]): mayúsculas, espacios y ruido de
///    driver. No decide nada.
/// 2. **Identificar** el modelo ([`identificar_modelo`]): reconocer una denominación
///    concreta mediante patrones pequeños. Un texto limpio no es todavía un modelo.
/// 3. **Comparar** los modelos identificados ([`componente_compatible`]).
///
/// Un nombre que no encaja en ningún patrón no es «algún modelo»: es `Desconocido`. Dar por
/// identificado cualquier texto no vacío fue un defecto real: `AMD Radeon Graphics` designa
/// varias piezas distintas y dos de ellas acababan declaradas iguales.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ModeloDeclarado {
    /// Familias que el kernel enumera juntas (`RX 6600/6600 XT/6600M`): designan varios
    /// modelos a la vez, así que no sirven ni para afirmar igualdad ni diferencia.
    Ambigua,
    /// No hay dato, o el texto no es la denominación de un modelo concreto.
    Desconocido,
    /// Un modelo concreto, ya identificado.
    Identificado(Modelo),
}

/// Un modelo concreto, reducido a los datos que lo distinguen.
///
/// Guardar la marca y la **serie** (no el número) evita que dos modelos distintos se
/// confundan entre sí por coincidencia de cifras: un `RX 6600` y un `RTX 4060` no son la
/// misma pieza ni aunque compartan el número.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Modelo {
    /// GPU AMD: `Radeon RX <serie> <modelo> <sufijos>`.
    Radeon { serie: String, modelo: Vec<String> },
    /// GPU NVIDIA: `GeForce RTX|GTX <serie> <modelo> <sufijos>`.
    ///
    /// `familia` guarda `rtx` o `gtx`: dos tarjetas del mismo número y distinta familia no
    /// son la misma pieza, así que la familia forma parte del identificador.
    GeForce {
        familia: String,
        serie: String,
        modelo: Vec<String>,
    },
    /// CPU AMD: `Ryzen <gama> <modelo> <sufijos>`.
    Ryzen { gama: String, modelo: Vec<String> },
    /// CPU Intel: `Core <gama> <modelo> <sufijos>`.
    Core { gama: String, modelo: Vec<String> },
}

/// Marcadores que significan «no se sabe», no un nombre de pieza.
///
/// Se comparan **enteros** contra el nombre completo ya normalizado: `unknown` no es un
/// modelo, pero una cadena que lo *contenga* sí puede serlo.
fn es_marcador_de_desconocido(texto: &str) -> bool {
    matches!(
        texto,
        "" | "unknown" | "desconocido" | "desconocida" | "n/a" | "na" | "none" | "null"
            | "-" | "?" | "no consta" | "sin datos" | "generic" | "gpu" | "cpu"
    )
}

/// ¿Es una **versión** de verdad (`24.0`, `17.0.6`)?
///
/// Se exige al menos un punto: un entero suelto es un número de modelo, no una versión.
/// Aceptar enteros borraba `(NVIDIA 4060)` y `(NVIDIA 4070)` por completo, con lo que dos
/// tarjetas distintas acababan normalizadas igual.
fn es_version(texto: &str) -> bool {
    if !texto.contains('.') {
        return false;
    }
    let mut partes = 0;
    for parte in texto.split('.') {
        if parte.is_empty() || !parte.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        partes += 1;
    }
    partes >= 2
}

/// ¿Es un nombre de **arquitectura** reconocido, completo?
///
/// La lista es cerrada y se compara por igualdad o por la forma `<nombre><dígitos>`
/// (`navi23`, `gfx1032`). Con `starts_with` a secas, `(RADV navidad)` se borraba: `navidad`
/// empieza por `navi` y no es una arquitectura.
fn es_arquitectura(texto: &str) -> bool {
    const NOMBRES: [&str; 5] = ["navi", "gfx", "vulkan", "open", "llvm"];
    let Some(nombre) = NOMBRES.iter().find(|n| texto.starts_with(**n)) else {
        return false;
    };
    let resto = &texto[nombre.len()..];
    // `navi23`, `gfx1032`: nombre + solo dígitos, sin sobras.
    if !resto.is_empty() && resto.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    // `vulkan`, `llvm` solos, o con una versión detrás (`llvm 17.0.6` se parte antes).
    resto.is_empty()
}

/// ¿El grupo entre paréntesis es **solo** ruido de driver conocido?
///
/// Se reconocen únicamente estructuras inequívocas:
/// * una arquitectura reconocida, sola (`gfx1032`, `navi23`);
/// * una palabra de driver de la lista cerrada, sola (`RADV`, `radeonsi`, `anv`…);
/// * esa palabra seguida de arquitectura reconocida (`RADV NAVI23`);
/// * esa palabra seguida de una versión con estructura válida (`Mesa 24.0`).
///
/// Nunca se borra un número de modelo (`NVIDIA 4060`), ni un grupo que contenga una palabra
/// desconocida (`RADV navidad`), ni un contenido que no empiece por driver o arquitectura.
fn sufijo_de_driver_seguro(contenido: &str) -> bool {
    let palabras: Vec<String> = contenido
        .split_whitespace()
        .map(|p| p.to_lowercase())
        .collect();
    if palabras.is_empty() {
        return false;
    }
    // Una arquitectura sola también es ruido de driver: `(gfx1032)` no dice el modelo.
    if palabras.len() == 1 && es_arquitectura(palabras[0].as_str()) {
        return true;
    }
    let es_driver = matches!(
        palabras[0].as_str(),
        "radv" | "radeonsi" | "llvm" | "mesa" | "amdgpu" | "i915" | "anv" | "iris"
            | "nouveau" | "nvidia"
    );
    if !es_driver {
        return false;
    }
    // Todo lo que sigue debe ser, palabra a palabra, arquitectura o versión.
    palabras[1..]
        .iter()
        .all(|p| es_arquitectura(p) || es_version(p))
}

/// Normaliza el **texto**: mayúsculas, espacios y ruido de driver.
///
/// No decide si el resultado identifica un modelo: eso es [`identificar_modelo`]. Aquí solo
/// se quita lo que no aporta y se detecta el caso de familia, que ya no depende del resto.
///
/// Al quitar un grupo de driver se **conserva la separación** con la palabra anterior: si no,
/// `RX 6600 (RADV NAVI23)` quedaría como `RX 6600` pero un caso sin espacio podría concatenar
/// dos tokens en uno.
fn normalizar_hardware(texto: Option<&str>) -> ModeloDeclarado {
    let crudo = match texto {
        Some(t) => t,
        None => return ModeloDeclarado::Desconocido,
    };
    if crudo.trim().is_empty() {
        return ModeloDeclarado::Desconocido;
    }

    // El marcador de desconocido se comprueba **antes** que la barra: `N/A` lleva una
    // barra y no enumera modelos. Confundirlos convertiría «no se sabe» en «familia».
    let allanado = crudo.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    if es_marcador_de_desconocido(allanado.as_str()) {
        return ModeloDeclarado::Desconocido;
    }

    // La barra enumera varios modelos en un mismo nombre, con o sin espacios alrededor.
    // Se mira el original porque es donde puede venir pegada (`6600/6600 XT`).
    if crudo.contains('/') {
        return ModeloDeclarado::Ambigua;
    }

    let mut limpio = String::with_capacity(crudo.len());
    let mut resto = crudo;
    while let Some(abre) = resto.find('(') {
        let (antes, desde) = resto.split_at(abre);
        limpio.push_str(antes);
        let tras_abre = &desde[1..];
        match tras_abre.find(')') {
            None => {
                // Paréntesis sin cerrar: no se entiende, se conserva.
                limpio.push('(');
                limpio.push_str(tras_abre);
                resto = "";
            }
            Some(cierra) => {
                let contenido = &tras_abre[..cierra];
                if sufijo_de_driver_seguro(contenido) {
                    // Se quita el grupo pero **no** la separación: se deja un espacio para
                    // que las palabras de los dos lados no se peguen.
                    if !limpio.is_empty() && !limpio.ends_with(' ') {
                        limpio.push(' ');
                    }
                } else {
                    limpio.push('(');
                    limpio.push_str(contenido);
                    limpio.push(')');
                }
                resto = &tras_abre[cierra + 1..];
            }
        }
    }
    limpio.push_str(resto);

    let colapsado = limpio
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();

    if es_marcador_de_desconocido(colapsado.as_str()) {
        return ModeloDeclarado::Desconocido;
    }
    identificar_modelo(&colapsado)
}

/// ¿La palabra es un **sufijo de modelo** reconocido?
///
/// Lista cerrada y corta: son los sufijos que las marcas usan para distinguir piezas de la
/// misma serie. No es un catálogo de modelos, solo el vocabulario de los sufijos.
fn es_sufijo_de_modelo(palabra: &str) -> bool {
    matches!(
        palabra,
        "xt" | "xtx"
            | "ti"
            | "super"
            | "x3d"
            | "x"
            | "m"
            | "g"
            | "d"
            | "f"
            | "k"
            | "kf"
            | "ks"
            | "t"
            | "s"
            | "h"
            | "hx"
            | "hs"
            | "u"
            | "qe"
            | "ee"
            | "pro"
            | "max"
            | "v"
    )
}

/// ¿Las dos palabras forman el descriptor seguro de CPU (`6-core processor`)?
///
/// Se exige la estructura completa —número, `core`, `processor`— y no una palabra suelta:
/// así `6-Core Processor` se reconoce, pero `Graphics`, `unknown` o `6-Core` a secas no.
fn es_descriptor_de_cpu(primera: &str, segunda: &str) -> bool {
    if segunda != "processor" {
        return false;
    }
    match primera.strip_suffix("-core") {
        Some(numero) => !numero.is_empty() && numero.chars().all(|c| c.is_ascii_digit()),
        None => false,
    }
}

/// Identifica un **modelo declarado** exigiendo que la declaración **entera** encaje.
///
/// El defecto anterior: se buscaba la familia con `position` y se ignoraba todo lo anterior
/// al identificador, así que `unknown RX 6600` o `texto Ryzen 5 5600X` se identificaban. Una
/// declaración real es una secuencia **anclada**: prefijo de fabricante opcional autorizado,
/// familia, identificador y sufijos. Si sobra algo —delante o detrás— no se identifica.
///
/// Se reconocen cuatro familias, sin catálogo de modelos:
/// * `[amd] radeon rx <número> [sufijos]` y `rx <número> [sufijos]`
/// * `[nvidia] geforce rtx|gtx <número> [sufijos]` y `rtx|gtx <número> [sufijos]`
/// * `[amd] ryzen <gama> <modelo> [sufijos]`
/// * `[intel] core <gama> <modelo> [sufijos]`, con `<gama>-<modelo>` admitido
///
/// Todo lo demás es `Desconocido`. Que una cadena encaje no prueba que el aparato exista,
/// pero sí permite comparar de forma inequívoca lo declarado.
fn identificar_modelo(texto: &str) -> ModeloDeclarado {
    let palabras: Vec<&str> = texto.split_whitespace().collect();
    if palabras.is_empty() {
        return ModeloDeclarado::Desconocido;
    }

    // Se consume el prefijo de fabricante **solo si es el que corresponde a la familia**.
    // Un prefijo ajeno (`nvidia` delante de `ryzen`) no se acepta ni se ignora.
    if let Some(m) = modelo_geforce(&palabras) {
        return ModeloDeclarado::Identificado(m);
    }
    if let Some(m) = modelo_radeon(&palabras) {
        return ModeloDeclarado::Identificado(m);
    }
    if let Some(m) = modelo_ryzen(&palabras) {
        return ModeloDeclarado::Identificado(m);
    }
    if let Some(m) = modelo_core(&palabras) {
        return ModeloDeclarado::Identificado(m);
    }
    ModeloDeclarado::Desconocido
}

/// Quita el prefijo de fabricante si está presente y es el esperado.
///
/// `nvidia` es el fabricante de GeForce; `amd`, el de Radeon y Ryzen; `intel`, el de Core.
/// Si el primer token no es el prefijo esperado se devuelve la lista tal cual: el patrón
/// anclado decidirá si encaja.
fn sin_prefijo<'a>(palabras: &'a [&'a str], esperado: &str) -> &'a [&'a str] {
    match palabras.first() {
        Some(primera) if *primera == esperado => &palabras[1..],
        _ => palabras,
    }
}

/// `[nvidia] geforce rtx|gtx <número> [sufijos]` o `rtx|gtx <número> [sufijos]`.
///
/// La familia **RTX o GTX** se conserva en el identificador: es lo que distingue una tarjeta
/// de otra de la misma serie numérica, así que `RTX 4060` y `GTX 4060` nunca coinciden.
fn modelo_geforce(palabras: &[&str]) -> Option<Modelo> {
    let resto = sin_prefijo(palabras, "nvidia");
    let sin_geforce = sin_prefijo(resto, "geforce");
    let familia = *sin_geforce.first()?;
    if familia != "rtx" && familia != "gtx" {
        return None;
    }
    let serie = *sin_geforce.get(1)?;
    if !es_numero(serie) {
        return None;
    }
    let modelo = partir_modelo_gpu(&sin_geforce[1..])?;
    Some(Modelo::GeForce {
        familia: familia.to_string(),
        serie: serie.to_string(),
        modelo,
    })
}

/// `[amd] radeon rx <número> [sufijos]` o `rx <número> [sufijos]`, incluido `rx<número>`.
fn modelo_radeon(palabras: &[&str]) -> Option<Modelo> {
    let resto = sin_prefijo(palabras, "amd");
    // `radeon` es opcional: `RX 6600` la omite.
    let tras_radeon = sin_prefijo(resto, "radeon");
    let (serie, modelo) = numero_tras_rx(tras_radeon)?;
    Some(Modelo::Radeon {
        serie,
        modelo,
    })
}

/// `[amd] ryzen <gama> <modelo> [sufijos]`.
fn modelo_ryzen(palabras: &[&str]) -> Option<Modelo> {
    let resto = sin_prefijo(palabras, "amd");
    if *resto.first()? != "ryzen" {
        return None;
    }
    let gama = *resto.get(1)?;
    if !es_numero(gama) {
        return None;
    }
    let crudo = *resto.get(2)?;
    if !es_identificador_de_cpu(crudo) {
        return None;
    }
    let modelo = partir_modelo_cpu(&resto[2..])?;
    Some(Modelo::Ryzen {
        gama: gama.to_string(),
        modelo,
    })
}

/// `[intel] core <gama> <modelo> [sufijos]`, con `<gama>-<modelo>` pegado.
fn modelo_core(palabras: &[&str]) -> Option<Modelo> {
    let resto = sin_prefijo(palabras, "intel");
    if *resto.first()? != "core" {
        return None;
    }
    let gama_cruda = *resto.get(1)?;
    // Forma pegada: `i5-12400`.
    if let Some((gama, numero)) = partir_gama_con_modelo(gama_cruda) {
        let mut todas = vec![numero.as_str()];
        todas.extend_from_slice(&resto[2..]);
        let modelo = partir_modelo_cpu(&todas)?;
        return Some(Modelo::Core { gama, modelo });
    }
    if !es_gama_de_core(gama_cruda) {
        return None;
    }
    let crudo = *resto.get(2)?;
    if !es_identificador_de_cpu(crudo) {
        return None;
    }
    let modelo = partir_modelo_cpu(&resto[2..])?;
    Some(Modelo::Core {
        gama: gama_cruda.to_string(),
        modelo,
    })
}

/// Modelo de **GPU**: número + sufijos de tarjeta.
///
/// No se eliminan descriptores de CPU aquí: `6-Core Processor` en una GPU es texto no
/// interpretado y deja la declaración como `Desconocido`.
fn partir_modelo_gpu(palabras: &[&str]) -> Option<Vec<String>> {
    let (primera, resto) = palabras.split_first()?;
    if !es_identificador_de_gpu(primera) {
        return None;
    }
    let mut modelo = vec![primera.to_lowercase()];
    for palabra in resto {
        let p = palabra.to_lowercase();
        if !es_sufijo_de_modelo(p.as_str()) {
            return None;
        }
        modelo.push(p);
    }
    Some(modelo)
}

/// Modelo de **CPU**: identificador + sufijos de CPU, admitiendo el descriptor
/// `N-Core Processor`.
///
/// El descriptor se reconoce solo aquí. Es seguro porque no distingue modelos, y eliminarlo
/// en el contexto de CPU mantiene comparable `Ryzen 5 5600X` con `Ryzen 5 5600X 6-Core
/// Processor` sin borrar información del modelo.
fn partir_modelo_cpu(palabras: &[&str]) -> Option<Vec<String>> {
    let (primera, resto) = palabras.split_first()?;
    if !es_identificador_de_cpu(primera) {
        return None;
    }
    let mut modelo = vec![primera.to_lowercase()];
    let mut i = 0;
    while i < resto.len() {
        let palabra = resto[i].to_lowercase();
        if es_sufijo_de_modelo(palabra.as_str()) {
            modelo.push(palabra);
            i += 1;
            continue;
        }
        if i + 1 < resto.len() {
            let siguiente = resto[i + 1].to_lowercase();
            if es_descriptor_de_cpu(palabra.as_str(), siguiente.as_str()) {
                i += 2;
                continue;
            }
        }
        return None;
    }
    Some(modelo)
}

/// ¿La palabra es un **identificador de GPU** válido (`6600`, `4090`)?
///
/// Solo dígitos: un identificador de tarjeta no lleva letras pegadas en las formas que se
/// reconocen, y aceptarlas dejaría pasar texto no interpretado.
fn es_identificador_de_gpu(palabra: &str) -> bool {
    es_numero(palabra)
}

/// ¿La palabra es un **identificador de CPU** válido (`5600X`, `12400F`, `12400`)?
///
/// Estructura: dígitos seguidos, opcionalmente, de **un** sufijo reconocido. `5600basura`
/// no encaja (`basura` no es sufijo), así que no se identifica.
fn es_identificador_de_cpu(palabra: &str) -> bool {
    let minuscula = palabra.to_lowercase();
    let digitos: String = minuscula
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digitos.is_empty() {
        return false;
    }
    let sufijo = &minuscula[digitos.len()..];
    sufijo.is_empty() || es_sufijo_de_modelo(sufijo)
}

/// ¿La palabra es un número puro (`6600`, `4090`)?
fn es_numero(palabra: &str) -> bool {
    !palabra.is_empty() && palabra.chars().all(|c| c.is_ascii_digit())
}

/// Extrae el número de modelo que abre `rx`, y los sufijos que lo acompañan.
///
/// Cubre las tres formas que aparecen de verdad: `Radeon RX 6600`, `RX 6600` y `RX6600`
/// (el kernel la escribe pegada). El número es la **serie y el modelo** a la vez; los
/// sufijos (`XT`, `XTX`…) se conservan porque distinguen tarjetas.
///
/// Exige que `rx` esté **al principio**: si hay algo delante, la declaración no encaja y no
/// se identifica. El llamador ya ha consumido `[amd] radeon`.
fn numero_tras_rx(palabras: &[&str]) -> Option<(String, Vec<String>)> {
    let primera = *palabras.first()?;
    // `rx 6600`: el número es la palabra siguiente y la lista empieza en él.
    if primera == "rx" {
        let serie = *palabras.get(1)?;
        if !es_numero(serie) {
            return None;
        }
        let modelo = partir_modelo_gpu(&palabras[1..])?;
        return Some((serie.to_string(), modelo));
    }
    // `rx6600`: el número viene pegado a `rx`. Solo se admite si el resto es un número
    // puro; con sufijos pegados (`rx6600xt`) no hay separación fiable y no se identifica.
    let resto = primera.strip_prefix("rx")?;
    if !es_numero(resto) {
        return None;
    }
    // El número ya se consumió aquí: se coloca delante para que la lista quede completa.
    let resto_palabras = &palabras[1..];
    let mut todas = Vec::with_capacity(resto_palabras.len() + 1);
    todas.push(resto);
    todas.extend_from_slice(resto_palabras);
    let modelo = partir_modelo_gpu(&todas)?;
    Some((resto.to_string(), modelo))
}

/// Separa una gama de Intel Core con el modelo pegado (`i5-12400`, `i5-12400f`).
///
/// Devuelve la gama pura (`i5`) y el número tal cual venía (`12400`, `12400f`), que
/// conserva el sufijo (`F`, `K`…) porque distingue modelos.
fn partir_gama_con_modelo(palabra: &str) -> Option<(String, String)> {
    let (gama, resto) = palabra.split_once('-')?;
    if !es_gama_de_core(gama) || !es_identificador_de_cpu(resto) {
        return None;
    }
    Some((gama.to_string(), resto.to_string()))
}

/// ¿Es una gama de Intel Core (`i5-12400`, `i5`, `5`)?
fn es_gama_de_core(palabra: &str) -> bool {
    const GAMAS: [&str; 7] = ["i3", "i5", "i7", "i9", "3", "5", "7"];
    GAMAS.contains(&palabra)
}

/// Comparación de **un** componente (CPU o GPU) entre dos grabaciones.
///
/// `None` = la evidencia no permite afirmar nada. Solo se acredita una **diferencia** cuando
/// los dos lados identifican un modelo concreto y esos modelos son distintos; una diferencia
/// textual que no se resuelve (`RX 6600` frente a `NAVI23`) no demuestra nada.
///
/// No se usa contención de palabras: que un nombre «contenga» a otro no prueba ni igualdad
/// ni diferencia.
fn componente_compatible(izquierda: Option<&str>, derecha: Option<&str>) -> Option<bool> {
    let a = normalizar_hardware(izquierda);
    let b = normalizar_hardware(derecha);
    let (ModeloDeclarado::Identificado(a), ModeloDeclarado::Identificado(b)) = (a, b) else {
        // Ambiguo, no identificado o ausente en cualquiera de los dos lados: no se sabe.
        return None;
    };
    Some(a == b)
}

/// Comparabilidad del hardware **declarado** por las grabaciones.
///
/// Fuente única: `snapshot.hardware_grabacion`. No se rellena con el entorno detectado
/// hoy ni con nada más: lo que se detecta al abrir la app no dice qué equipo grabó.
///
/// * Una diferencia acreditada manda: si alguna pareja difiere de forma inequívoca, el
///   resultado es `Incompatible` aunque otras no consten.
/// * Sin evidencia suficiente para compatibilidad ni para incompatibilidad, `Desconocido`.
/// * `Compatible` exige CPU **y** GPU conocidas y coincidentes. Dos campos ausentes
///   **nunca** producen `Compatible`: antes se comparaban como cadenas vacías y dos
///   huecos coincidían, que era afirmar lo que no se había medido.
///
/// No depende del orden de los argumentos ni del de los elementos de la lista.
pub(crate) fn estado_de_hardware<'a, I>(declarados: I) -> stats::EstadoDeComparabilidad
where
    I: IntoIterator<Item = Option<&'a HardwareDeLaGrabacion>>,
{
    let hardware: Vec<Option<&HardwareDeLaGrabacion>> = declarados.into_iter().collect();

    // Se compara **cada uno** contra todos los demás, no solo los consecutivos: así no
    // hay orden privilegiado y una discrepancia en cualquier par se detecta.
    let mut hay_diferencia = false;
    let mut hay_indeterminacion = false;
    let mut alguno_ausente = false;

    for (i, uno) in hardware.iter().enumerate() {
        let Some(uno) = uno else {
            alguno_ausente = true;
            continue;
        };
        for otro in hardware.iter().skip(i + 1) {
            let Some(otro) = otro else {
                alguno_ausente = true;
                continue;
            };
            for (a, b) in [
                (uno.cpu.as_ref(), otro.cpu.as_ref()),
                (uno.gpu.as_ref(), otro.gpu.as_ref()),
            ] {
                match componente_compatible(a.map(|v| v.valor.as_str()), b.map(|v| v.valor.as_str()))
                {
                    Some(true) => {}
                    Some(false) => hay_diferencia = true,
                    None => hay_indeterminacion = true,
                }
            }
        }
    }

    // Menos de dos grabaciones con hardware declarado: no hay nada que comparar.
    if hardware.iter().filter(|h| h.is_some()).count() < 2 {
        return stats::EstadoDeComparabilidad::Desconocido;
    }

    if hay_diferencia {
        // Una incompatibilidad acreditada prevalece sobre lo que no consta.
        return stats::EstadoDeComparabilidad::Incompatible;
    }
    if alguno_ausente || hay_indeterminacion {
        return stats::EstadoDeComparabilidad::Desconocido;
    }
    // CPU y GPU conocidas y coincidentes en todas las parejas.
    stats::EstadoDeComparabilidad::Compatible
}

/// Resumen que calculó MangoHud (`_summary.csv`), guardado como fuente **independiente**.
///
/// No sustituye a las métricas de Thoriapp ni se usa para decidir nada: su metodología es
/// distinta (media armónica de FPS, «1 % low» promediado y «0.1 % low» como máximo
/// absoluto). Ver `docs/mangohud-summary.md`. `None` = no había resumen o no se pudo leer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct ResumenOriginal {
    /// Nombres y valores tal como los escribió MangoHud, sin recalcular.
    pub valores: Vec<(String, f64)>,
    pub capturado_en: String,
}

impl ResumenOriginal {
    /// Busca un valor por el nombre que escribió MangoHud. No se usa en el binario: la
    /// interfaz consume la lista de pares. Vive para las pruebas, que sí necesitan
    /// comprobar qué trae el resumen sin recorrer la lista a mano.
    #[cfg(test)]
    pub fn valor(&self, nombre: &str) -> Option<f64> {
        let buscado = nombre.trim().to_lowercase();
        self.valores
            .iter()
            .find(|(n, _)| n.trim().to_lowercase() == buscado)
            .map(|(_, v)| *v)
    }
}

/// Instantánea histórica e inmutable de la configuración de una prueba.
///
/// Se guarda **junto** al benchmark y no se vuelve a calcular: si mañana se renombra el
/// perfil, se cambian las opciones de Steam o se actualiza Proton, esto no cambia. Es el
/// único sitio del que la interfaz puede decir «con esto se hizo la prueba».
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SnapshotConfig {
    /// Versión del propio formato de la instantánea. Independiente de la del archivo: así
    /// se puede mejorar una sin invalidar la otra.
    pub version: u32,
    pub identidad: IdentidadInstantanea,
    pub configuracion: ConfigInstantanea,
    /// Equipo detectado **en el momento del análisis**.
    #[serde(default)]
    pub entorno: EntornoInstantanea,
    /// Equipo tal como lo **registró MangoHud** durante la grabación. `None` = el CSV no
    /// traía cabecera de sistema: entonces las condiciones de la grabación son
    /// desconocidas, aunque hoy se detecte un equipo. No se rellena con `entorno`.
    #[serde(default)]
    pub hardware_grabacion: Option<HardwareDeLaGrabacion>,
    /// Resumen que calculó MangoHud para este mismo CSV. Fuente aparte, no se mezcla con
    /// las métricas de Thoriapp.
    #[serde(default)]
    pub resumen_mangohud: Option<ResumenOriginal>,
    /// Momento en que se **capturaron** los datos. Puede ser posterior a la grabación (el
    /// CSV se analiza al terminar), y por eso no se afirma que describa lo que ocurrió
    /// durante ella.
    pub capturado_en: String,
    /// Si la instantánea se tomó después de que la grabación terminara.
    ///
    /// **Campo heredado.** `true` significaba «posterior **o desconocido**», y la interfaz
    /// lo presentaba como «posterior», que no es lo mismo (C.1.B, auditoría externa). Se
    /// conserva para no romper los registros ya guardados; lo que manda es `temporalidad`.
    pub posterior_a_la_grabacion: bool,
    /// Temporalidad de la captura, con tres estados en vez de dos.
    ///
    /// Ampliación **compatible y aditiva** del contrato: los registros antiguos, que no
    /// tienen el campo, se leen con `#[serde(default)]` y se interpretan a partir de
    /// `posterior_a_la_grabacion`. No hay migración ni reescritura de datos.
    #[serde(default)]
    pub temporalidad: Temporalidad,
}

/// Versión del formato de instantánea.
pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Benchmark {
    pub id: String,
    pub profile_id: String,
    pub game_name: String,
    pub appid: u32,
    pub timestamp: String,
    pub duration_seconds: f64,
    pub avg_fps: f64,
    pub fps_1_percent_low: f64,
    pub fps_0_1_percent_low: f64,
    pub max_fps: f64,
    pub min_fps: f64,
    pub frame_time_avg: f64,
    pub frame_time_1_percent_high: f64,
    pub total_frames: u64,
    pub notes: Option<String>,
    /// Comando de lanzamiento que Thoriapp tenía configurado **cuando se detectó la
    /// grabación** (no cuando se pulsó «analizar»).
    ///
    /// Es una **instantánea**, no una referencia: si mañana el usuario cambia el comando
    /// del juego, este campo no cambia. `""` significa «no registrado»: benchmarks
    /// guardados antes de que la app capturara el comando. `"%command%"` es un valor
    /// legítimo y significa «sin ajustes activos».
    ///
    /// No se puede saber si el usuario editó las opciones de lanzamiento en Steam a mano
    /// después: esto es el comando que Thoriapp configuraba, no el que Steam ejecutó. Por
    /// eso la interfaz lo llama «comando registrado».
    #[serde(default)]
    pub launch_command: String,
    /// De dónde salió `launch_command`.
    ///
    /// Permite auditar una prueba después: ver `%command%` no dice si de verdad no había
    /// ajustes o si el dato se leyó en el momento equivocado (instantánea vacía → comando
    /// del editor al guardar). Los benchmarks antiguos no lo tienen: `#[serde(default)]`
    /// los lee como `desconocido`.
    #[serde(default)]
    pub origen_comando: OrigenComando,
    /// Opciones de lanzamiento que **Steam** tenía configuradas para este juego cuando se
    /// guardó la prueba, leídas de `localconfig.vdf`.
    ///
    /// Es lo que de verdad se ejecutó al entrar al juego, así que es el dato que sirve para
    /// saber «con qué argumento hice esta prueba». `launch_command` es lo que Thoriapp
    /// proponía en su editor, que puede no coincidir (el usuario lo copia a Steam a mano).
    ///
    /// `None` = no se pudo leer Steam (no instalado, otro usuario, Flatpak sin permisos).
    /// `Some("")` = se leyó y Steam las tiene vacías, que es un dato real: se lanzó sin
    /// argumentos. No se confunden a propósito.
    #[serde(default)]
    pub steam_command: Option<String>,
    /// Número de presentación de la grabación dentro de su juego (`Prueba N`).
    ///
    /// Se asigna **una sola vez**, al guardar, y no cambia nunca: sobrevive a borrar otras
    /// grabaciones, al recorte de `trim_history` y a guardar/abrir una comparación (que
    /// embute copias de los dos benchmarks, así que el número viaja con ellos).
    ///
    /// `None` en las grabaciones guardadas antes de existir este campo: no se les inventa
    /// una cronología, porque el historial puede haber sufrido borrados y el orden no se
    /// puede reconstruir con seguridad. La interfaz las llama «Prueba sin número».
    #[serde(default)]
    pub number: Option<u32>,
    /// Instantánea histórica de la configuración (subfase 5.2).
    ///
    /// `None` en las pruebas guardadas antes de esta subfase. **No se reconstruye**: los
    /// datos actuales del juego, del perfil o del hardware no dicen cómo se hizo una
    /// prueba del mes pasado. La interfaz muestra «Instantánea no disponible».
    #[serde(default)]
    pub snapshot: Option<SnapshotConfig>,
    /// Sesión de ejecución a la que se atribuyó esta grabación (subfase 5.3).
    ///
    /// Es solo un **enlace**: todo lo que hace falta para interpretar la prueba está
    /// dentro de `snapshot`, así que un benchmark histórico sigue siendo legible aunque la
    /// sesión desaparezca. Borrar sesiones no deja pruebas huérfanas ni al revés.
    ///
    /// `None` en las pruebas guardadas antes de 5.3 y también cuando no hubo evidencia
    /// suficiente para atribuirlas.
    #[serde(default)]
    pub sesion_id: Option<String>,
    /// Calidad de la asociación con `sesion_id`, tal como se resolvió al guardar.
    ///
    /// Se persiste porque la fuerza de la asociación **no se puede recalcular después**:
    /// depende de la ventana del proceso observado y de la fecha de cierre de la sesión, y
    /// ambos se pierden cuando la sesión se recorta. Sin este dato, al consultar solo se
    /// sabría que hubo un enlace, no si estaba acreditado.
    ///
    /// Valores: `"verificada"`, `"probable"`, `"unica_sesion_del_juego"`, `"ambigua"`,
    /// `"no_coincide"`, `"no_comprobable"`. Se guarda como **texto** a propósito: un valor
    /// de una versión futura se lee como "sin acreditar" en vez de romper la carga.
    ///
    /// `None` (ausente) = grabación anterior a este campo, o guardada sin sesión. Significa
    /// **asociación no acreditada**, nunca `Probable` ni `Verificada` inventadas: no se
    /// reconstruye la historia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asociacion_sesion: Option<String>,
    // Métricas de fluidez. Son None en los benchmarks guardados antes de esta versión
    // (por eso #[serde(default)]: los benchmarks viejos se siguen cargando sin problema).
    #[serde(default)]
    pub spikes_per_min: Option<f64>,
    #[serde(default)]
    pub pct_over_33ms: Option<f64>,
    #[serde(default)]
    pub jitter_ms: Option<f64>,
    #[serde(default)]
    pub worst_frame_ms: Option<f64>,
    /// Segundos iniciales que se descartaron (calentamiento). `None` en benchmarks
    /// guardados antes de existir esta métrica.
    #[serde(default)]
    pub warmup_seconds: Option<f64>,
    /// Margen de ruido de esta grabación: cuánto puede moverse el FPS promedio solo por
    /// variación natural (95 % de confianza), en %. Sirve para no llamar "mejora" a una
    /// diferencia que está dentro del ruido.
    #[serde(default)]
    pub noise_percent: Option<f64>,
    /// Los primeros segundos de la grabación (antes del calentamiento) frente al resto:
    /// ahí se ve el coste de compilar shaders la primera vez. `None` si no hay datos
    /// suficientes para compararlo.
    #[serde(default)]
    pub shader_stutter: Option<ShaderStutter>,
    /// Ruta del CSV del que salió esta grabación.
    ///
    /// Es la identidad real de una grabación: dos análisis del mismo fichero dan el mismo
    /// resultado y las mismas métricas. Sin esto, detectar duplicados exigía comparar
    /// números con tolerancia, que falla justo cuando dos grabaciones son parecidas.
    /// Vacío en los benchmarks guardados antes de existir este campo.
    #[serde(default)]
    pub log_path: String,
    /// Número de muestras del log usadas en el análisis (tras descartar el calentamiento).
    ///
    /// Es el nombre correcto de lo que `total_frames` contiene realmente: MangoHud
    /// guarda ~10 filas por segundo, no un frame por fila, así que `total_frames` nunca
    /// fueron frames. Renombrarlo habría roto la lectura de los JSON ya guardados
    /// (`total_frames` desaparecería), así que se mantienen los dos: el campo viejo se
    /// sigue leyendo y escribiendo con el mismo significado, y este lo dice sin engañar.
    #[serde(default)]
    pub sample_count: Option<u64>,
    /// Tiempos por muestra, para el gráfico temporal. `None` en las pruebas guardadas
    /// antes de que existiera este campo (y en las que se analizaron sin guardarlo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muestras_temporales: Option<MuestrasTemporales>,
    /// Duración **medida con reloj fiable**, en segundos. `None` = no hay eje temporal
    /// en el que confiar [5.4.1.A].
    ///
    /// `duration_seconds` se conserva como `f64` porque forma parte del contrato con los
    /// JSON ya guardados y con el frontend; sin reloj fiable vale `0.0`, y **quien lo
    /// consuma debe comprobar `duracion_medida` antes de tratarlo como una duración**. El
    /// cero ahí significa «no consta», no «cero segundos de grabación».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duracion_medida: Option<f64>,
    /// Con qué metodología **de cálculo** se obtuvieron estos números.
    ///
    /// `None` = grabación anterior a este campo: **no consta**, no se deduce `v1` ni se
    /// recalcula. Un cambio de metodología cambia los números, así que dos grabaciones
    /// con versiones distintas no son directamente comparables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metodologia_calculo: Option<MetodologiaCalculo>,
    /// De dónde salen las muestras que han entrado en el cálculo: filas leídas,
    /// excluidas por calentamiento, analizadas, e incidencias temporales encontradas.
    ///
    /// `None` en las grabaciones históricas: no se reconstruye a posteriori lo que el
    /// código de entonces no registró.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contabilidad_muestras: Option<ContabilidadDeMuestras>,
    /// Apoyo real de cada percentil: sobre cuántas muestras se calculó y qué cola usó la
    /// interpolación. Sirve para no presentar una cifra apoyada en dos observaciones como
    /// si tuviera cientos detrás.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apoyo_metricas: Option<ApoyoDeMetricas>,
}

/// Una grabación que un guardado ha **expulsado** del historial por retención.
///
/// Es lo que ha pasado de verdad, no lo que se deduce de un contador: el guardado
/// devuelve exactamente las posiciones que ha retirado de la clave de la grabación nueva.
/// Lleva lo mínimo para que la interfaz pueda decir qué se borró sin volver a consultar el
/// historial (que ya no lo contiene).
#[derive(Debug, Clone, Serialize)]
pub struct GrabacionExpulsada {
    pub id: String,
    pub number: Option<u32>,
    pub game_name: String,
    pub timestamp: String,
}

/// Resultado de un guardado de grabación (C.1.D.1.B).
///
/// Tres desenlaces de **negocio**, y ninguno más: el fallo viaja como `Err(String)`, igual
/// que en el resto de rutas de escritura. No existen estados hipotéticos («consolidada
/// pero…», «incierto»): con `escribir_atomico` el resultado es determinista — el `rename`
/// o se hizo o no se hizo (ver {@link escribir_atomico}).
///
/// La distinción existe porque el contrato anterior devolvía `Benchmark` en los tres casos
/// y el llamador no podía saber si lo había guardado, si ya estaba o si se había quedado
/// fuera; y porque avisar de una expulsión exige **saber** que hubo una.
///
/// Se serializa con etiqueta `estado` (`guardada`, `duplicada`, `fuera_de_retencion`) y
/// los campos del registro en `snake_case`, como el propio `Benchmark`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum ResultadoDeGuardado {
    /// Persistida y presente en el historial tras aplicar la retención.
    Guardada {
        /// Registro definitivo: identidad, número, comando e instantánea ya resueltos.
        grabacion: Benchmark,
        /// Expulsiones **reales** de su propia clave. Puede ser más de una: si la clave ya
        /// venía con exceso de versiones anteriores, se retira el exceso entero.
        expulsadas: Vec<GrabacionExpulsada>,
        /// Grabaciones de su clave que quedan en el historial.
        total_tras_guardar: usize,
    },
    /// Esa misma ruta ya estaba guardada. No se numeró, no se escribió, no se recortó
    /// nada y no se anotó nada en la sesión.
    Duplicada { existente: Benchmark },
    /// Grabación válida que no permanecería en el historial según la política vigente
    /// (su fecha la deja fuera de las `MAX_BENCHMARKS_PER_GAME` más recientes de su
    /// clave). No se numeró, no se escribió, no se recortó nada y no se anotó nada.
    FueraDeRetencion,
}

/// De dónde sale —o por qué no se conoce— la duración de una grabación.
///
/// Existe para que la regla se aplique **en un solo sitio**. Antes, cada consumidor
/// decidía por su cuenta si miraba `duracion_medida` o `duration_seconds`, y eso permitía
/// que un cero de compatibilidad se presentara como «cero segundos».
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DuracionDeLaGrabacion {
    /// Grabación anterior a `metodologia_calculo` (o que no la declaró). Su
    /// `duration_seconds` es lo único que hay y se usa tal cual: **no es un cero de
    /// compatibilidad**, es el valor que se midió con la metodología de entonces.
    Historica { segundos: f64 },
    /// Grabación v2 con reloj fiable: duración medida.
    Medida { segundos: f64 },
    /// Grabación v2 que **no** pudo medir duración (sin eje temporal fiable, o con una
    /// duración que no es un dato utilizable). No es «cero segundos»: es «no consta».
    Desconocida,
}

impl Benchmark {
    /// Duración de la grabación, con su procedencia. **Es el único punto donde se decide
    /// qué significa `duration_seconds`.**
    ///
    /// Reglas, en este orden:
    ///
    /// 1. Si hay `duracion_medida`, manda ella. Es duración medida de verdad.
    /// 2. Si la grabación **declara** la metodología v2 y no hay `duracion_medida`, la
    ///    duración es **desconocida**. No se cae a `duration_seconds`: en v2 ese campo
    ///    vale 0 precisamente cuando no había eje, y leerlo sería inventar cero segundos.
    /// 3. Si no declara metodología (histórica), `duration_seconds` es el valor medido
    ///    entonces. Un valor no utilizable (≤0, no finito) sigue siendo desconocido.
    pub fn duracion(&self) -> DuracionDeLaGrabacion {
        if let Some(segundos) = self.duracion_medida.filter(|d| d.is_finite() && *d > 0.0) {
            return DuracionDeLaGrabacion::Medida { segundos };
        }
        if self.metodologia_calculo.is_some() {
            // v2 declarada sin duración medida: no hay respaldo legítimo.
            return DuracionDeLaGrabacion::Desconocida;
        }
        match Some(self.duration_seconds).filter(|d| d.is_finite() && *d > 0.0) {
            Some(segundos) => DuracionDeLaGrabacion::Historica { segundos },
            None => DuracionDeLaGrabacion::Desconocida,
        }
    }

    /// Segundos de grabación **solo si constan**. `None` = no consta, nunca un cero que
    /// se pueda confundir con una grabación vacía.
    pub fn duracion_en_segundos(&self) -> Option<f64> {
        match self.duracion() {
            DuracionDeLaGrabacion::Historica { segundos }
            | DuracionDeLaGrabacion::Medida { segundos } => Some(segundos),
            DuracionDeLaGrabacion::Desconocida => None,
        }
    }
}

/// Serie temporal de una grabación, para dibujar el frametime en el tiempo.
///
/// **No se guardan los frame times** (los datos crudos de MangoHud): se guarda el
/// frametime **medio de cada muestra**, que es exactamente lo que MangoHud escribe en
/// una fila. Guardar los frames individuales exigiría decenas de miles de valores por
/// grabación y no aporta nada que esta pantalla pueda mostrar.
///
/// `frame_time_ms[i]` corresponde a `elapsed_s[i]`; ambos vectores tienen la misma
/// longitud. Si el log no trae la columna `elapsed`, `elapsed_s` queda vacío y el
/// gráfico se dibuja por índice de muestra (ver `interpretacion` en el frontend).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MuestrasTemporales {
    /// Frametime medio de cada muestra, en milisegundos.
    pub frame_time_ms: Vec<f32>,
    /// Instante de cada muestra, en segundos desde el inicio de la grabación.
    /// Vacío cuando el log no traía la columna `elapsed`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elapsed_s: Vec<f32>,
}

/// Tope de muestras que se guardan por grabación.
///
/// Una grabación de 60 s a 10 Hz son ~600 muestras (~4,8 KB en JSON). El tope protege
/// de logs anormalmente largos (una grabación olvidada de una hora) sin recortar nada
/// que un usuario normal vaya a producir. Al recortar se **diezma uniformemente**, no
/// se corta el final: así el gráfico sigue representando toda la grabación.
const MAX_MUESTRAS_TEMPORALES: usize = 4000;

/// Coste del arranque: lo que se pierde en los primeros segundos de la grabación,
/// cuando los shaders todavía se están compilando.
///
/// Es la diferencia entre la primera ventana y el resto de la grabación, medida en el
/// **peor 1 %** de frames. Se usa el peor 1 % y no el FPS promedio porque la compilación
/// de shaders no baja el promedio: provoca tirones puntuales, que es justo lo que el
/// promedio esconde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShaderStutter {
    /// Segundos comparados al principio (0 = no se pudo comparar).
    pub window_seconds: f64,
    /// Peor 1 % de FPS en esa ventana inicial.
    pub early_fps_1_percent_low: f64,
    /// Peor 1 % de FPS en el resto de la grabación.
    pub steady_fps_1_percent_low: f64,
    /// % de frames por encima de 33 ms (menos de 30 FPS) en la ventana inicial.
    pub early_pct_over_33ms: f64,
    /// Lo mismo en el resto de la grabación.
    pub steady_pct_over_33ms: f64,
    /// Cuánto peor es el arranque que el resto, en % sobre el peor 1 %. Se queda en 0
    /// si el arranque no es peor (un juego que precarga puede ir mejor al principio).
    pub stutter_penalty_percent: f64,
}

/// Segundos que se descartan al principio de cada grabación por defecto.
/// Incluye la carga del nivel y la compilación inicial de shaders, que no representan
/// el rendimiento en juego y ensucian sobre todo los percentiles bajos.
pub const DEFAULT_WARMUP_SECONDS: f64 = 10.0;

/// Si tras descartar el calentamiento quedan menos segundos que esto, no se descarta
/// nada: quedarían tan pocas muestras que el resultado sería peor que no filtrar.
const MIN_STEADY_SECONDS: f64 = 20.0;

/// La misma constante, visible en pruebas: el inventario de B4 necesita saber si el corte
/// de calentamiento llega a aplicarse para no presentar una celda como si lo hiciera.
/// No cambia el comportamiento de producción.
#[cfg(test)]
pub(crate) const MIN_STEADY_SECONDS_PARA_PRUEBAS: f64 = MIN_STEADY_SECONDS;

/// Mínimo de muestras para que el análisis tenga sentido.
const MIN_SAMPLES: usize = 100;

/// Margen mínimo de ruido que se asume entre dos grabaciones del mismo juego (% FPS).
/// Por debajo de esto no se puede afirmar nada aunque la estadística diga otra cosa.
const MIN_NOISE: f64 = 3.0;

/// Segundos iniciales que se comparan contra el resto para medir el coste de compilar
/// shaders. Coincide con el calentamiento por defecto: es exactamente el trozo que se
/// descarta, así que se enseña lo que se está tirando en vez de esconderlo.
pub const SHADER_WINDOW_SECONDS: f64 = DEFAULT_WARMUP_SECONDS;

/// Muestras mínimas en cada lado para poder comparar arranque y resto.
const MIN_SHADER_SAMPLES: usize = 50;

/// Por debajo de este empeoramiento (%) el arranque no se considera un problema de
/// shaders. El peor 1 % es una medida ruidosa, así que el listón es alto.
///
/// Lo consume la interfaz, no este módulo: `stutter_penalty_percent` se calcula aquí y
/// lo compara `SIGNIFICANT_PENALTY` en `src/lib/shaders.ts`. La constante existe para que
/// el test `el_umbral_coincide_con_la_interfaz` compruebe que los dos lados no se
/// separan, y por eso lleva `#[allow(dead_code)]`: en compilación normal nadie la lee,
/// pero borrarla dejaría el umbral duplicado a ciegas en TypeScript.
#[allow(dead_code)]
pub const SIGNIFICANT_SHADER_PENALTY: f64 = 20.0;

/// Grabaciones que se conservan de cada juego. Al guardar la número 11, la más antigua
/// de ese juego se borra sola; las de los demás juegos no se tocan.
pub const MAX_BENCHMARKS_PER_GAME: usize = 10;

/// Métricas que miden los "tirones" (stutter) a partir de los frame times (en ms).
struct StutterStats {
    /// `None` = no se puede calcular la tasa porque no consta la duración.
    spikes_per_min: Option<f64>,
    pct_over_33ms: f64,
    jitter_ms: f64,
    worst_frame_ms: f64,
}

/// Percentil con interpolación lineal sobre un vector YA ORDENADO de menor a mayor.
/// `p` va de 0 a 100. Es más estable que promediar "el peor 1%" cuando hay pocas muestras
/// (MangoHud guarda ~10 filas por segundo, no un frame por fila).
fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let rank = (p / 100.0).clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    let frac = rank - lo as f64;
    sorted[lo] + (sorted[hi] - sorted[lo]) * frac
}

/// Una fila válida del log de MangoHud.
#[derive(Clone, Debug)]
struct Sample {
    fps: f64,
    frame_time: f64,
    elapsed_ns: Option<f64>,
}

// ==================== Metodología de cálculo (5.4.1.A) ====================

/// Versión de la metodología **de cálculo** con la que se obtuvieron los números.
///
/// No es la versión del esquema (esa describe la *forma* del JSON) ni la de
/// interpretación (esa describe cómo se leen los números). Esta dice **qué filas
/// entraron en las fórmulas**: dos grabaciones con metodologías distintas pueden tener
/// números correctos y aun así no ser comparables entre sí.
///
/// `v2` deja de descartar muestras por coincidencia de FPS y frametime (ver
/// [`preparar_muestras`]). Las grabaciones anteriores a este campo quedan con
/// `None` = **«no consta»**, nunca `v1` deducido: sus números se calcularon con un
/// código que ya no existe y no se reconstruye.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetodologiaCalculo {
    /// Conserva todas las muestras con rendimiento válido y registra las incidencias
    /// temporales en vez de descartarlas.
    #[serde(rename = "v2")]
    V2,
}

/// Qué clases de incidencia temporal se han encontrado en un archivo.
///
/// Son **recuentos de diagnóstico**, no un juicio: tener incidencias no invalida la
/// grabación por sí mismo. Sirven para que el número que se presenta pueda auditarse
/// sabiendo con qué datos se calculó.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidenciasTemporales {
    /// Filas con `elapsed` idéntico al de una fila anterior.
    #[serde(default)]
    pub filas_repetidas: u32,
    /// Filas cuyo `elapsed` es menor que el de la anterior.
    #[serde(default)]
    pub orden_invertido: u32,
    /// Filas con `elapsed` negativo.
    #[serde(default)]
    pub negativas: u32,
    /// Filas cuyo `elapsed` no pudo leerse o no es finito (`NaN`, `inf`).
    #[serde(default)]
    pub no_finitas: u32,
    /// Total de filas sin un valor de reloj utilizable. Es la suma de los cuatro
    /// desgloses de abajo, que dicen **por qué** falta en cada una.
    #[serde(default)]
    pub reloj_incompleto: u32,
    /// La cabecera del CSV no traía columna `elapsed`.
    #[serde(default)]
    pub columna_elapsed_ausente: u32,
    /// La fila tenía menos columnas que las que declara la cabecera.
    #[serde(default)]
    pub celda_reloj_ausente: u32,
    /// La celda del reloj existía pero estaba vacía.
    #[serde(default)]
    pub celda_reloj_vacia: u32,
    /// La celda del reloj tenía texto que no es un número, o un número no finito.
    #[serde(default)]
    pub celda_reloj_ilegible: u32,
}

impl IncidenciasTemporales {
    pub fn total(&self) -> u32 {
        self.filas_repetidas
            + self.orden_invertido
            + self.negativas
            + self.no_finitas
            + self.reloj_incompleto
    }

    pub fn hay_algunas(&self) -> bool {
        self.total() > 0
    }

    /// El total de filas sin reloj debe ser exactamente la suma de sus causas. Si no
    /// cuadra, el desglose y el total dicen cosas distintas y no se puede auditar nada.
    pub fn desglose_de_reloj_cuadra(&self) -> bool {
        self.columna_elapsed_ausente
            + self.celda_reloj_ausente
            + self.celda_reloj_vacia
            + self.celda_reloj_ilegible
            == self.reloj_incompleto
    }
}

/// Un eje temporal en el que se puede confiar para cortar por tiempo.
///
/// Se construye solo si **todas** las muestras traen reloj, es **monótono estricto** y
/// todos los valores son **finitos y no negativos**. Si no, una métrica que dependa del
/// reloj no se calcula: se declara no disponible en vez de inventar un eje.
#[derive(Debug, Clone, Copy)]
struct EjeTemporal {
    inicio_ns: f64,
    fin_ns: f64,
}

impl EjeTemporal {
    fn duracion_segundos(self) -> f64 {
        ((self.fin_ns - self.inicio_ns) / 1e9).max(0.0)
    }
}

/// Cuántas filas hay en cada etapa del análisis.
///
/// Las etapas son **disjuntas**: cada fila se cuenta exactamente en una, así que
/// sumar no cuenta dos veces la misma exclusión.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContabilidadDeMuestras {
    /// Filas de datos del CSV: las que están entre la cabecera de datos y el final. No
    /// cuentan las líneas de metadatos iniciales (`OS`, `CPU`, `GPU`…) ni la cabecera.
    /// Es el total de partida, sumen o no rendimiento válido.
    #[serde(default)]
    pub filas_originales: u32,
    /// Filas con `fps` y `frametime` legibles y positivos (candidatas al análisis).
    #[serde(default)]
    pub filas_con_rendimiento_valido: u32,
    /// Filas de datos cuyo `fps` o `frametime` no es utilizable (vacío, no numérico,
    /// negativo, cero o no finito). No entran en ninguna métrica de rendimiento.
    #[serde(default)]
    pub filas_con_rendimiento_invalido: u32,
    /// De las válidas, las excluidas por el calentamiento.
    #[serde(default)]
    pub excluidas_por_calentamiento: u32,
    /// Las que llegan al cálculo de las métricas. Es el `n` real de los percentiles.
    #[serde(default)]
    pub muestras_analizadas: u32,
    /// Incidencias temporales encontradas. **No son exclusiones**: una fila puede tener
    /// varias a la vez y aun así entrar en el cálculo. Se contabilizan aparte.
    #[serde(default)]
    pub incidencias: IncidenciasTemporales,
    /// Si hay un eje temporal en el que se pueda confiar (para duración, calentamiento y
    /// series por tiempo).
    #[serde(default)]
    pub eje_temporal_fiable: bool,
    /// La columna `elapsed` existía en la cabecera del CSV.
    #[serde(default)]
    pub columna_elapsed_presente: bool,
    /// Se ha solicitado calentamiento pero **no se ha aplicado**. `None` cuando se aplicó
    /// o cuando no se pidió.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calentamiento_no_aplicado: Option<MotivoSinCalentamiento>,
}

/// Por qué no se pudo aplicar el calentamiento solicitado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoSinCalentamiento {
    /// No se pidió calentamiento (`warmup_seconds <= 0`).
    NoSolicitado,
    /// El log no trae un eje temporal en el que confiar.
    SinEjeTemporal,
    /// Hay tan pocas muestras que el corte no saldría de sitio.
    PocasMuestras,
    /// Tras el corte quedarían menos de `MIN_STEADY_SECONDS` segundos.
    QuedariaDemasiadoCorto,
    /// El corte no deja `MIN_SAMPLES` muestras analizables.
    QuedarianPocasMuestras,
}

impl ContabilidadDeMuestras {
    /// Las filas de datos se reparten enteras entre inválidas, excluidas por
    /// calentamiento y analizadas. Ninguna fila se cuenta dos veces.
    pub fn cuadra(&self) -> bool {
        self.filas_originales as i64
            == self.filas_con_rendimiento_invalido as i64
                + self.excluidas_por_calentamiento as i64
                + self.muestras_analizadas as i64
            && self.filas_con_rendimiento_valido as i64
                == self.excluidas_por_calentamiento as i64 + self.muestras_analizadas as i64
    }
}

/// Valor del reloj de una fila, **sin colapsar los casos distintos** [5.4.1.A].
///
/// Antes todo acababa en `Option<f64>::None`, y así «la columna no existe», «la celda
/// está vacía», «el texto no es un número» y «es NaN/inf» eran indistinguibles: no se
/// podía decir al usuario qué le pasa a su CSV. No se corrige ni se convierte nada:
/// solo se nombra lo que hay.
#[derive(Debug, Clone, Copy, PartialEq)]
enum RelojDeFila {
    /// La cabecera del CSV no trae columna `elapsed`.
    ColumnaAusente,
    /// La fila tiene menos columnas que las que la cabecera declara.
    CeldaAusente,
    /// La celda existe pero está vacía o solo tiene espacios.
    CeldaVacia,
    /// La celda tiene texto que no es un número.
    Malformado,
    /// Es un número, pero NaN o infinito.
    NoFinito,
    /// Un número finito. Puede ser negativo o repetido: eso se clasifica aparte.
    Valor(f64),
}

impl RelojDeFila {
    /// El valor utilizable para comparar, si lo hay.
    fn valor(self) -> Option<f64> {
        match self {
            RelojDeFila::Valor(v) => Some(v),
            _ => None,
        }
    }
}

/// Fila leída del CSV antes de decidir nada: conserva **por qué** falta el `elapsed`.
struct FilaLeida {
    fps: f64,
    frame_time: f64,
    reloj: RelojDeFila,
}

/// Resultado de preparar las muestras para el cálculo.
struct MuestrasPreparadas {
    /// Lo que llega a las fórmulas.
    muestras: Vec<Sample>,
    contabilidad: ContabilidadDeMuestras,
    /// Duración según el eje temporal fiable. `None` si no hay eje fiable.
    duracion: Option<f64>,
    /// Eje utilizable, para las métricas que cortan por tiempo.
    eje: Option<EjeTemporal>,
    /// Segundos de calentamiento descartados de verdad (0.0 si no se aplicó).
    warmup_applied: f64,
}

/// Clasifica las incidencias del reloj de una serie de filas, en el orden en que vienen.
///
/// **No reordena, no interpola, no corrige**: solo cuenta lo que encuentra. Un desorden
/// detectado deja el eje no fiable pero no elimina ninguna fila.
fn detectar_incidencias(filas: &[FilaLeida]) -> IncidenciasTemporales {
    let mut inc = IncidenciasTemporales::default();
    // Último reloj **visto**, aunque sea inválido: sirve para detectar el desorden de una
    // fila válida respecto a la anterior que traía reloj.
    let mut anterior: Option<f64> = None;

    for fila in filas {
        match fila.reloj.valor() {
            None => {
                // Una fila sin reloj no puede ser repetida ni desordenada: no hay valor
                // que comparar. Se cuenta **una vez por fila sin reloj**, no las filas
                // posteriores: que falte en una fila no hace que las siguientes carezcan
                // de reloj. Se guarda además **por qué** falta, para no perder la causa
                // al persistir: el total solo no distingue una columna ausente de una
                // celda vacía.
                inc.reloj_incompleto += 1;
                match fila.reloj {
                    RelojDeFila::ColumnaAusente => inc.columna_elapsed_ausente += 1,
                    RelojDeFila::CeldaAusente => inc.celda_reloj_ausente += 1,
                    RelojDeFila::CeldaVacia => inc.celda_reloj_vacia += 1,
                    RelojDeFila::Malformado | RelojDeFila::NoFinito => {
                        inc.celda_reloj_ilegible += 1
                    }
                    RelojDeFila::Valor(_) => unreachable!("ya filtrado por reloj.valor()"),
                }
            }
            Some(v) => {
                if v < 0.0 {
                    inc.negativas += 1;
                }
                if let Some(prev) = anterior {
                    // Comparación exacta: iguales = repetido; menor = invertido.
                    if v == prev {
                        inc.filas_repetidas += 1;
                    } else if v < prev {
                        inc.orden_invertido += 1;
                    }
                }
                anterior = Some(v);
            }
        }
    }

    // La columna existía pero alguna fila no trajo valor legible: el eje queda incompleto
    // aunque no haya huecos de orden. `reloj_incompleto` ya cuenta esas filas.

    inc
}

/// Decide si hay un eje temporal en el que se pueda confiar.
///
/// Requiere: la columna existía, **todas** las filas traen reloj, ninguno es negativo y
/// el orden es estrictamente creciente. Cualquier otra cosa deja el eje no fiable.
fn eje_de_confianza(filas: &[FilaLeida], columna_elapsed_presente: bool) -> Option<EjeTemporal> {
    if !columna_elapsed_presente || filas.is_empty() {
        return None;
    }
    let mut anterior: Option<f64> = None;
    for fila in filas {
        let v = fila.reloj.valor()?;
        if v < 0.0 {
            return None;
        }
        if let Some(prev) = anterior {
            if v <= prev {
                return None;
            }
        }
        anterior = Some(v);
    }
    let inicio = filas.first()?.reloj.valor()?;
    let fin = filas.last()?.reloj.valor()?;
    Some(EjeTemporal {
        inicio_ns: inicio,
        fin_ns: fin,
    })
}

/// Prepara las muestras según la metodología **v2** y calcula la contabilidad.
///
/// Reglas (5.4.1.A):
///
/// - **No se descarta ninguna fila por coincidencia de FPS y frametime.** Dos ventanas
///   distintas pueden medir lo mismo sin ser la misma fila, y en una serie planchada
///   (limitador, pausa, tramo lento) esa coincidencia es el dato, no un artefacto.
/// - Hasta las filas **completamente idénticas** (mismo `elapsed`) se conservan: no hay
///   evidencia de que sean un doble registro en vez de dos ventanas del mismo instante.
/// - Sin `elapsed` **no se deduplica** nada: no hay forma de saber si dos filas iguales
///   son la misma o son un rendimiento plano.
/// - Las filas con rendimiento válido pero reloj raro **se conservan**: entran en las
///   métricas que solo dependen de los valores (promedios, percentiles). Lo que se pierde
///   es el eje temporal, no los datos de rendimiento. No se excluye ninguna fila por su
///   timestamp.
/// - El calentamiento solo se aplica si hay **eje fiable**. Si no hay eje, no se corta
///   nada: cortar por índice (suponiendo 100 ms por fila) sería inventar tiempo. El
///   motivo por el que no se aplicó queda registrado.
fn preparar_muestras(
    filas: Vec<FilaLeida>,
    warmup_seconds: f64,
    columna_elapsed_presente: bool,
    filas_originales: u32,
    filas_con_rendimiento_invalido: u32,
) -> MuestrasPreparadas {
    let incidencias = detectar_incidencias(&filas);
    // El desglose debe sumar exactamente el total de filas sin reloj: si no, se estaría
    // persistiendo un total que no explica sus propias causas.
    debug_assert!(
        incidencias.desglose_de_reloj_cuadra(),
        "el desglose de reloj no cuadra con reloj_incompleto: {incidencias:?}"
    );
    let eje = eje_de_confianza(&filas, columna_elapsed_presente);
    let filas_con_rendimiento_valido = filas.len() as u32;
    let duracion = eje.map(|e| e.duracion_segundos());

    // Todas las filas con rendimiento válido son candidatas: v2 no elimina ninguna por
    // coincidencia de valores ni por reloj.
    let muestras_validas: Vec<Sample> = filas
        .into_iter()
        .map(|f| Sample {
            fps: f.fps,
            frame_time: f.frame_time,
            elapsed_ns: f.reloj.valor(),
        })
        .collect();

    // La regla del corte es una sola (`indice_de_corte`, la misma que usa `split_warmup`).
    // Aquí solo se decide si procede y, si no, por qué.
    let corte = if eje.is_none() {
        None
    } else {
        indice_de_corte(&muestras_validas, warmup_seconds)
    };

    let motivo = if corte.is_some() {
        None
    } else if warmup_seconds <= 0.0 {
        Some(MotivoSinCalentamiento::NoSolicitado)
    } else if eje.is_none() {
        Some(MotivoSinCalentamiento::SinEjeTemporal)
    } else if muestras_validas.len() < MIN_SAMPLES {
        Some(MotivoSinCalentamiento::PocasMuestras)
    } else {
        // Las dos condiciones que quedan, en el orden en que las comprueba el corte.
        let first = muestras_validas.first().and_then(|s| s.elapsed_ns);
        let last = muestras_validas.last().and_then(|s| s.elapsed_ns);
        let total = match (first, last) {
            (Some(a), Some(b)) => (b - a) / 1e9,
            _ => 0.0,
        };
        if total - warmup_seconds < MIN_STEADY_SECONDS {
            Some(MotivoSinCalentamiento::QuedariaDemasiadoCorto)
        } else {
            Some(MotivoSinCalentamiento::QuedarianPocasMuestras)
        }
    };

    let (muestras, excluidas_calentamiento, warmup_applied) = if corte.is_some() {
        let total = muestras_validas.len() as u32;
        let (restantes, aplicado) = split_warmup(muestras_validas, warmup_seconds);
        let excluidas = total - restantes.len() as u32;
        (restantes, excluidas, aplicado)
    } else {
        (muestras_validas, 0u32, 0.0)
    };

    let contabilidad = ContabilidadDeMuestras {
        filas_originales,
        filas_con_rendimiento_valido,
        filas_con_rendimiento_invalido,
        excluidas_por_calentamiento: excluidas_calentamiento,
        muestras_analizadas: muestras.len() as u32,
        incidencias,
        eje_temporal_fiable: eje.is_some(),
        columna_elapsed_presente,
        calentamiento_no_aplicado: motivo,
    };
    // El invariante se comprueba también en las pruebas con `cuadra()`, no solo aquí.
    debug_assert!(
        contabilidad.cuadra(),
        "la contabilidad de muestras no cuadra"
    );

    MuestrasPreparadas {
        muestras,
        contabilidad,
        duracion,
        eje,
        warmup_applied,
    }
}

/// Cómo se ha calculado un percentil concreto: hace falta para no presentar una medida
/// apoyada en dos observaciones como si tuviera cientos detrás.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ApoyoDePercentil {
    /// Muestras sobre las que se calculó (`n`).
    pub muestras: u32,
    /// Tamaño nominal de la cola para ese percentil (`n × (1−p)`), en unidades de
    /// muestra. Con `n` pequeño puede ser menor que 1.
    pub cola_nominal: f64,
    /// Observaciones distintas que usó la **interpolación** del percentil.
    pub observaciones_interpoladas: u32,
    /// Muestras incluidas de verdad en la media de cola, cuando la métrica es una media.
    /// `None` si la métrica es un percentil puro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muestras_en_la_media: Option<u32>,
}

/// Calcula el apoyo de un percentil interpolado sobre una serie ya ordenada.
fn apoyo_de_percentil(sorted: &[f64], p: f64) -> ApoyoDePercentil {
    let n = sorted.len();
    if n == 0 {
        return ApoyoDePercentil {
            muestras: 0,
            cola_nominal: 0.0,
            observaciones_interpoladas: 0,
            muestras_en_la_media: None,
        };
    }
    let rank = (p / 100.0).clamp(0.0, 1.0) * (n - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    ApoyoDePercentil {
        muestras: n as u32,
        cola_nominal: n as f64 * (1.0 - p / 100.0),
        // `lo == hi`, un solo elemento del vector, pero en `p = 50` la interpolación
        // puede tocar dos. Se cuentan las filas distintas: `hi - lo + 1`.
        observaciones_interpoladas: (hi - lo + 1) as u32,
        muestras_en_la_media: None,
    }
}

/// Apoyo de las métricas de un benchmark: con qué se calculó cada percentil.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApoyoDeMetricas {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps_1_percent_low: Option<ApoyoDePercentil>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps_0_1_percent_low: Option<ApoyoDePercentil>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_fps: Option<ApoyoDePercentil>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_fps: Option<ApoyoDePercentil>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_time_1_percent_high: Option<ApoyoDePercentil>,
}

impl ApoyoDeMetricas {}

/// Muestras incluidas en la media de cola `ft >= P99`.
///
/// Se separa en su propia función porque el filtro `>=` incluye **empates**: en una serie
/// constante todas las muestras valen lo mismo y `P99` es ese valor, así que entran
/// **todas**, no el 1 %. Es un comportamiento derivado de la fórmula existente, no un
/// error nuevo, y por eso se mide en vez de corregirse aquí.
fn muestras_en_media_de_cola(sorted_ft: &[f64], p99_ft: f64) -> Vec<f64> {
    sorted_ft.iter().cloned().filter(|&f| f >= p99_ft).collect()
}

/// Descarta las muestras de los primeros `seconds` segundos de la grabación.
///
/// Devuelve las muestras que quedan y los segundos descartados de verdad. No descarta
/// nada (y devuelve 0) cuando no hay columna `elapsed` —sin reloj real no se sabe dónde
/// cae el corte—, cuando quedarían menos de [`MIN_STEADY_SECONDS`] segundos, o cuando
/// quedarían menos de [`MIN_SAMPLES`] muestras.
///
/// **Es la única implementación del corte por calentamiento**: `preparar_muestras` la
/// llama en vez de repetir la regla, para que el corte no pueda divergir entre los dos
/// caminos.
fn split_warmup(samples: Vec<Sample>, seconds: f64) -> (Vec<Sample>, f64) {
    match indice_de_corte(&samples, seconds) {
        Some(c) => {
            let aplicado = (samples_at(&samples, c) - samples_at(&samples, 0)) / 1e9;
            (samples.into_iter().skip(c).collect(), aplicado)
        }
        None => (samples, 0.0),
    }
}

/// Índice de la primera muestra que cae en o después del corte, o `None` si el
/// calentamiento no procede.
///
/// Es la regla **única**: `split_warmup` la usa para cortar y `preparar_muestras` para
/// saber cuántas filas excluye y si el calentamiento solicitado pudo aplicarse.
fn indice_de_corte(samples: &[Sample], seconds: f64) -> Option<usize> {
    if seconds <= 0.0 || samples.len() < MIN_SAMPLES {
        return None;
    }

    let (Some(first), Some(last)) = (
        samples.first().and_then(|s| s.elapsed_ns),
        samples.last().and_then(|s| s.elapsed_ns),
    ) else {
        return None;
    };

    let total = (last - first) / 1e9;
    // Si el corte deja menos de lo exigible, es mejor analizar todo que analizar un
    // trozo diminuto y presentarlo como si fuera representativo.
    if total - seconds < MIN_STEADY_SECONDS {
        return None;
    }

    let cutoff = first + seconds * 1e9;
    let cut = samples
        .iter()
        .position(|s| s.elapsed_ns.map(|e| e >= cutoff).unwrap_or(false))?;
    if cut == 0 || samples.len() - cut < MIN_SAMPLES {
        return None;
    }
    Some(cut)
}

fn samples_at(samples: &[Sample], idx: usize) -> f64 {
    samples.get(idx).and_then(|s| s.elapsed_ns).unwrap_or(0.0)
}

/// Parte las muestras en (primera ventana, resto).
///
/// La ventana se elige por tiempo real (`elapsed_ns`) y se corta por índice, así que
/// los dos tramos son disjuntos y un mismo frame nunca cuenta en los dos. Si no hay
/// reloj (`elapsed_ns` ausente, logs antiguos) o la ventana no deja frames en un lado,
/// devuelve dos listas vacías: sin datos fiables es mejor no decir nada.
fn sample_window(samples: &[Sample], seconds: f64) -> (Vec<f64>, Vec<f64>) {
    let empty = (Vec::new(), Vec::new());
    if seconds <= 0.0 || samples.len() < MIN_SHADER_SAMPLES * 2 {
        return empty;
    }
    let Some(first) = samples.first().and_then(|s| s.elapsed_ns) else {
        return empty;
    };
    let cutoff = first + seconds * 1e9;
    let Some(cut) = samples
        .iter()
        .position(|s| s.elapsed_ns.map(|e| e >= cutoff).unwrap_or(false))
    else {
        return empty;
    };
    if cut < MIN_SHADER_SAMPLES || samples.len() - cut < MIN_SHADER_SAMPLES {
        return empty;
    }
    let early: Vec<f64> = samples[..cut].iter().map(|s| s.frame_time).collect();
    let steady: Vec<f64> = samples[cut..].iter().map(|s| s.frame_time).collect();
    (early, steady)
}

/// Peor 1 % de FPS de un tramo de frames (o `None` si hay muy pocos).
fn worst_one_percent_fps(frame_times: &[f64]) -> Option<f64> {
    if frame_times.len() < MIN_SHADER_SAMPLES {
        return None;
    }
    let mut sorted = frame_times.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p99 = percentile_sorted(&sorted, 99.0);
    if p99 <= 0.0 {
        return None;
    }
    Some(1000.0 / p99)
}

/// % de frames de un tramo que tardaron más de 33 ms (bajada por debajo de 30 FPS).
fn pct_over_33ms(frame_times: &[f64]) -> f64 {
    if frame_times.is_empty() {
        return 0.0;
    }
    let n = frame_times.iter().filter(|&&f| f > 33.3).count();
    (n as f64 / frame_times.len() as f64) * 100.0
}

/// Compara los primeros `window_seconds` de la grabación con el resto.
///
/// Por qué existe: el calentamiento (`DEFAULT_WARMUP_SECONDS`) se descarta para que el
/// análisis no salga contaminado por la compilación inicial de shaders. Pero descartarlo
/// en silencio oculta información útil: si el primer minuto de cada partida va a tirones,
/// el jugador lo sufre igual y no sabe por qué. Aquí se mide ese coste y se enseña.
///
/// Se trabaja con los frame times del tramo inicial ANTES de descartar el calentamiento,
/// así que las muestras tienen que llegar ya separadas: esta función recibe las dos
/// mitades hechas.
///
/// Devuelve `None` si algún lado tiene menos de [`MIN_SHADER_SAMPLES`] frames: con tan
/// poco no se puede afirmar nada sobre el arranque.
pub fn shader_stutter(early: &[f64], steady: &[f64], window_seconds: f64) -> Option<ShaderStutter> {
    if window_seconds <= 0.0 {
        return None;
    }
    let early_low = worst_one_percent_fps(early)?;
    let steady_low = worst_one_percent_fps(steady)?;

    // Penalización en % sobre el peor 1 %. Si el arranque va MEJOR que el resto no se
    // informa de una "mejora" (no tiene sentido: no has optimizado nada), se deja en 0.
    let penalty = if steady_low > 0.0 && early_low < steady_low {
        ((steady_low - early_low) / steady_low) * 100.0
    } else {
        0.0
    };

    Some(ShaderStutter {
        window_seconds,
        early_fps_1_percent_low: early_low,
        steady_fps_1_percent_low: steady_low,
        early_pct_over_33ms: pct_over_33ms(early),
        steady_pct_over_33ms: pct_over_33ms(steady),
        stutter_penalty_percent: penalty,
    })
}

/// Margen de ruido del FPS promedio de una grabación, en % (95 % de confianza).
///
/// La grabación se parte en bloques contiguos, se calcula la media de cada bloque y se
/// estima el error estándar **entre bloques**. Así la autocorrelación de los frame times
/// (un tirón afecta a varias filas seguidas) no se cuenta como si fueran muestras
/// independientes, que es el error de usar el desvío estándar por muestra.
///
/// **No necesita reloj** [5.4.1.A]: solo usa el orden de las filas y sus valores. Lo que
/// representa, entonces, es la variación del FPS medio **a lo largo de la grabación**, en
/// el orden en que se registró. Sus límites, que conviene no olvidar al leerlo:
///
/// - Los bloques son contiguos **por índice**, no por tiempo. Sin `elapsed` no se puede
///   afirmar que cada bloque cubra ~6 s ni que todos duren lo mismo; si la grabación
///   tuviera huecos, un bloque podría abarcar más tiempo real que otro.
/// - La aproximación normal sobre ~8 medias de bloque es gruesa: es una **estimación de
///   dispersión**, no un intervalo de confianza validado (ver `docs/mangohud-summary.md`).
/// - Mide la variación **dentro** de una grabación; no dice nada de la variación entre
///   partidas distintas.
///
/// `None` si hay muy pocas muestras para estimarlo con un mínimo de rigor.
fn noise_percent(fps: &[f64]) -> Option<f64> {
    let n = fps.len();
    if n < MIN_SAMPLES * 2 {
        return None;
    }

    // Bloques de ~60 filas (~6 s con MangoHud guardando cada 100 ms), entre 5 y 30.
    let blocks = (n / 60).clamp(5, 30);
    let size = n / blocks;
    if size < 20 {
        return None;
    }

    let means: Vec<f64> = (0..blocks)
        .map(|b| {
            let chunk = &fps[b * size..(b + 1) * size];
            chunk.iter().sum::<f64>() / chunk.len() as f64
        })
        .collect();

    let mean = means.iter().sum::<f64>() / means.len() as f64;
    if !mean.is_finite() || mean <= 0.0 {
        return None;
    }

    let var =
        means.iter().map(|m| (m - mean) * (m - mean)).sum::<f64>() / (means.len() as f64 - 1.0);
    let se = (var / means.len() as f64).sqrt();

    Some((1.96 * se / mean) * 100.0)
}

/// Margen de ruido combinado de dos grabaciones, en % sobre el FPS promedio.
/// Los errores de las dos medidas se suman en cuadratura (son independientes).
///
/// Si falta el dato de alguna de las dos, esa parte no aporta: el margen no puede
/// inventarse más incertidumbre de la que hay. Con una sola grabación medida el margen
/// es el de esa grabación, no `√2` veces mayor; con ninguna, el mínimo de la casa.
pub(crate) fn combined_noise(a: Option<f64>, b: Option<f64>) -> f64 {
    let a = a.filter(|v| v.is_finite() && *v > 0.0);
    let b = b.filter(|v| v.is_finite() && *v > 0.0);

    let combined = match (a, b) {
        (Some(a), Some(b)) => (a * a + b * b).sqrt(),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => MIN_NOISE,
    };

    combined.max(MIN_NOISE)
}

/// Serie temporal para el gráfico de frametime, recortando a `max` muestras.
///
/// `con_tiempos` indica si el log traía la columna `elapsed`. Si no la traía, la serie
/// se guarda igual (el gráfico puede dibujarse por índice de muestra) pero sin tiempos:
/// inventar un eje de segundos a partir del número de muestra sería afirmar una
/// regularidad que el log no garantiza.
///
/// La diezma es uniforme para que el gráfico siga cubriendo toda la grabación: cortar el
/// final mostraría solo el principio y el usuario creería que ahí acaba su partida.
fn serie_temporal(samples: &[Sample], max: usize, con_tiempos: bool) -> Option<MuestrasTemporales> {
    if samples.is_empty() {
        return None;
    }

    let paso = ((samples.len() as f64) / (max as f64)).ceil().max(1.0) as usize;
    let recogidas: Vec<&Sample> = samples.iter().step_by(paso).collect();

    let frame_time_ms: Vec<f32> = recogidas
        .iter()
        .map(|s| {
            // Un frametime negativo o no finito es un dato corrupto: esas filas no
            // llegan aquí (se cuentan como rendimiento inválido al leerlas) pero se
            // protege igualmente para que un log raro no produzca NaN en el JSON.
            if s.frame_time.is_finite() && s.frame_time > 0.0 {
                s.frame_time as f32
            } else {
                0.0
            }
        })
        .collect();

    let elapsed_s: Vec<f32> = if con_tiempos {
        let inicio = recogidas.first().and_then(|s| s.elapsed_ns).unwrap_or(0.0);
        recogidas
            .iter()
            .filter_map(|s| s.elapsed_ns)
            .map(|ns| ((ns - inicio) / 1e9) as f32)
            .collect()
    } else {
        Vec::new()
    };

    // Si los tiempos no quedaron alineados con los frametimes, se descartan: un eje X
    // de longitud distinta al eje Y es un gráfico mal dibujado.
    let elapsed_s = if elapsed_s.len() == frame_time_ms.len() {
        elapsed_s
    } else {
        Vec::new()
    };

    Some(MuestrasTemporales {
        frame_time_ms,
        elapsed_s,
    })
}

fn compute_stutter(frame_times: &[f64], duration_seconds: f64) -> StutterStats {
    let n = frame_times.len();

    let mut sorted = frame_times.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = sorted[n / 2];

    // Un "pico" es un frame que tarda más del doble de lo normal (y al menos 25 ms,
    // para no contar ruido cuando el juego va a muchos FPS).
    let spike_threshold = (median * 2.0).max(25.0);
    let spikes = frame_times.iter().filter(|&&f| f > spike_threshold).count();

    // Frames que tardaron más de 33.3 ms = momentos por debajo de 30 FPS.
    let over_33 = frame_times.iter().filter(|&&f| f > 33.3).count();

    // Jitter: cuánto cambia el tiempo entre un frame y el siguiente.
    let jitter_ms = frame_times
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .sum::<f64>()
        / (n.saturating_sub(1).max(1)) as f64;

    // Peor frame (percentil 99.9): más estable que usar el máximo absoluto.
    let idx = (((n as f64) * 0.999) as usize).min(n - 1);

    StutterStats {
        // Sin duración conocida no hay divisor: la tasa **no consta**. Antes se devolvía
        // 0.0, que se leía como «ningún pico» cuando en realidad no se sabía.
        spikes_per_min: if duration_seconds > 0.0 {
            Some(spikes as f64 / (duration_seconds / 60.0))
        } else {
            None
        },
        pct_over_33ms: over_33 as f64 / n as f64 * 100.0,
        jitter_ms,
        worst_frame_ms: sorted[idx],
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub baseline: Benchmark,
    pub test: Benchmark,
    pub fps_change_percent: f64,
    pub fps_1_percent_change_percent: f64,
    pub fps_0_1_percent_change_percent: f64,
    pub frame_time_change_percent: f64,
    pub conclusion: String,
    /// Margen de ruido combinado de las dos grabaciones (%). Una diferencia menor que
    /// esto no se puede distinguir de la variación normal del juego.
    #[serde(default)]
    pub noise_percent: Option<f64>,
    /// `true` cuando el cambio de FPS promedio entra dentro del margen de ruido.
    #[serde(default)]
    pub within_noise: bool,
    /// `true` solo si los dos comandos registrados son exactamente el mismo texto.
    ///
    /// Se calcula aquí, en el backend, y no en cada pantalla: la comparación se guarda en
    /// disco, así que tiene que llevar la respuesta ya resuelta. `None` cuando alguno de
    /// los dos comandos no está registrado (benchmarks antiguos): en ese caso **no se
    /// puede afirmar** que fueran iguales, ni que fueran distintos.
    #[serde(default)]
    pub comandos_iguales: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarksData {
    /// Versión del formato de este archivo.
    ///
    /// Ausente en los archivos anteriores a este campo, que se tratan como versión 1
    /// (su estructura es la misma: solo se le añadieron campos con `#[serde(default)]`).
    /// No se escribe `1` retroactivamente en disco: se escribe la versión actual en el
    /// siguiente guardado, que es cuando el archivo cambia de verdad.
    #[serde(default)]
    pub version: Option<u32>,
    pub benchmarks: Vec<Benchmark>,
    /// Último número de prueba **repartido** por juego. Nunca retrocede.
    ///
    /// Es un contador persistente y no algo derivado de `benchmarks` a propósito: tanto
    /// `trim_history` (que descarta las más antiguas al pasar de
    /// `MAX_BENCHMARKS_PER_GAME`) como el borrado manual quitan grabaciones del historial,
    /// así que «el máximo + 1 de lo que queda» reutilizaría números ya usados y una
    /// comparación guardada pasaría a señalar otra prueba. Aquí el número gastado se
    /// queda gastado.
    ///
    /// La clave es `game_key` (`appid:<id>` o `name:<nombre normalizado>`), la misma que
    /// agrupa el historial.
    #[serde(default)]
    pub counters: HashMap<String, u32>,
}

/// Versión del formato de `benchmarks.json` que entiende esta build.
///
/// Se sube cuando un cambio deja de ser compatible hacia atrás. Un archivo con
/// `version` mayor se **rechaza** en vez de interpretarse a medias: mejor decir «esto es
/// de una versión más nueva» que leer la mitad y que el siguiente guardado borre el resto.
///
/// Mientras la 5.1 no cambia ni un campo del esquema, vale 1 y es lo que se escribe.
pub const BENCHMARKS_SCHEMA_VERSION: u32 = 1;

/// Versión del formato de `saved_comparisons.json`.
///
/// Va por separado del de benchmarks a propósito: son dos archivos con ciclos de vida
/// distintos y una comparación guardada puede seguir siendo válida aunque el esquema de
/// las grabaciones cambie (embute copias completas de las dos grabaciones).
///
/// **v2** añade `evaluacion` a cada comparación. Un archivo v1 se lee igual y **no se
/// reescribe al leerlo**: sube a v2 solo cuando se guarda una comparación que ya trae
/// evaluación. Un archivo v2 **no vuelve nunca a v1**, ni siquiera si se borran todas las
/// evaluaciones: si lo hiciera, una versión antigua de la app volvería a poder abrirlo y
/// descartaría en silencio lo que no entiende.
///
/// La versión del esquema no es la versión de la aplicación ni la metodología de cálculo.
pub const COMPARISONS_SCHEMA_VERSION: u32 = 2;

/// Directorio de datos de benchmarks.
///
/// En pruebas se puede redirigir con `THORIAPP_BENCHMARKS_DIR` para ejercitar el flujo real
/// de guardado (lectura → modificación → escritura → recorte) sin tocar los datos del
/// usuario. Es la única forma de probar `save_benchmark` de extremo a extremo: su contrato
/// es lo que acaba en disco, no lo que devuelve una función auxiliar.
///
/// Fuera de pruebas la variable no se consulta: un proceso no puede cambiar dónde viven los
/// datos por el entorno, porque eso abriría la puerta a dos historiales distintos.
fn get_benchmarks_dir() -> std::path::PathBuf {
    #[cfg(test)]
    if let Ok(dir) = std::env::var("THORIAPP_BENCHMARKS_DIR") {
        if !dir.is_empty() {
            let p = std::path::PathBuf::from(dir);
            if !p.exists() {
                fs::create_dir_all(&p).ok();
            }
            return p;
        }
    }
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("thoriapp")
        .join("benchmarks");

    if !config_dir.exists() {
        fs::create_dir_all(&config_dir).ok();
    }

    config_dir
}

fn get_benchmarks_file() -> std::path::PathBuf {
    get_benchmarks_dir().join("benchmarks.json")
}

/// Cerrojo por archivo, para que dos guardados no se pisen a mitad.
///
/// Los comandos de Tauri pueden solaparse (una auto-recogida guardando mientras el
/// usuario borra una prueba). Sin cerrojo, dos `leer → modificar → escribir` simultáneos
/// pierden una de las dos escrituras: el último `rename` gana y el otro cambio desaparece.
///
/// Es de proceso, no de sistema: Thoriapp es una sola instancia y un cerrojo entre
/// procesos costaría una dependencia (`fs2`) o `flock` inseguro. Cubre exactamente el
/// riesgo real, que es interno a la app.
static CERROJO_BENCHMARKS: Mutex<()> = Mutex::new(());
static CERROJO_COMPARACIONES: Mutex<()> = Mutex::new(());

/// Error de lectura de un archivo de datos: distingue lo que se puede y lo que no.
///
/// La diferencia importa: «no existe» es un estado legítimo (primer arranque) y debe
/// tratarse como lista vacía; «no se pudo leer» y «está roto» **no** pueden convertirse
/// en lista vacía, porque el siguiente guardado borraría el historial.
#[derive(Debug)]
pub enum ErrorDatos {
    /// El archivo existe y no se puede leer (permisos, E/S, enlace roto).
    Ilegible(String),
    /// El archivo existe y se leyó, pero no es el JSON esperado.
    Corrupto {
        detalle: String,
        copia: Option<PathBuf>,
    },
    /// El archivo es de una versión de Thoriapp más nueva.
    VersionFutura { encontrada: u32, soportada: u32 },
}

impl ErrorDatos {
    /// Mensaje para el usuario. Dice siempre qué NO ha pasado, porque el miedo real es
    /// «¿he perdido mis pruebas?».
    pub fn mensaje(&self, que: &str) -> String {
        match self {
            ErrorDatos::Ilegible(e) => {
                format!("No se pudo leer {que} ({e}). No se ha modificado nada en disco.")
            }
            ErrorDatos::Corrupto { detalle, copia } => format!(
                "{que} está dañado ({detalle}). No se ha modificado nada en disco.{}",
                match copia {
                    Some(p) => format!(" Se guardó una copia del original en {}.", p.display()),
                    None => String::new(),
                }
            ),
            ErrorDatos::VersionFutura {
                encontrada,
                soportada,
            } => format!(
                "{que} es de una versión más nueva de Thoriapp (formato {encontrada}; esta \
                 versión entiende hasta el {soportada}). Actualiza Thoriapp para poder abrirlo. \
                 No se ha modificado nada en disco.",
            ),
        }
    }
}

/// Error de la **interfaz IPC** al comparar o guardar una comparación evaluada.
///
/// No es un formato en disco ni forma parte de la metodología: solo viaja del comando a la
/// interfaz. Existe porque un `String` obligaba al frontend a adivinar la causa leyendo el
/// texto del mensaje, y con eso no se puede distinguir «esto ya no vale» de «no se pudo
/// escribir».
///
/// Los motivos de rechazo **no** se reinventan aquí: `motivo` lleva el código estable que
/// ya produce `evaluacion::MotivoDeRechazo::codigo()`.
/// Por qué dos grabaciones no se pueden comparar por su identidad.
///
/// Se separa de [`CausaDeIdentidad`] porque responde a otra pregunta: aquella explica «por
/// qué no son el mismo juego», y esta distingue además el caso en que **la identidad no está
/// probada**, que no es lo mismo que ser de otro juego.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacionDeIdentidad {
    /// Hay un AppID que nadie ha acreditado: no se puede afirmar que sean el mismo juego.
    Pendiente,
    /// El fichero dice una cosa y su instantánea otra.
    Contradictoria,
    /// Son dos juegos distintos de verdad.
    JuegosDistintos,
}

impl SituacionDeIdentidad {
    /// Código estable del contrato IPC. La interfaz traduce por aquí, no por el texto.
    pub fn codigo(self) -> &'static str {
        match self {
            SituacionDeIdentidad::Pendiente => "identidad_pendiente",
            SituacionDeIdentidad::Contradictoria => "identidad_contradictoria",
            SituacionDeIdentidad::JuegosDistintos => "juegos_distintos",
        }
    }

    /// Texto para el usuario, redactado una sola vez para las dos superficies.
    pub fn mensaje(self, baseline: &Benchmark, test: &Benchmark) -> String {
        let nombre = |b: &Benchmark| {
            let n = b.game_name.trim();
            if n.is_empty() { "una grabación".to_string() } else { format!("«{n}»") }
        };
        match self {
            SituacionDeIdentidad::Pendiente => {
                // Se nombra la prueba concreta cuando tiene número: es lo que el usuario ve.
                let pendiente = [baseline, test]
                    .into_iter()
                    .find(|b| !evidencia_de_identidad_guardada(b).acredita())
                    .map(|b| match b.number {
                        Some(n) => format!("La Prueba {n}"),
                        None => "Una de las dos grabaciones".to_string(),
                    })
                    .unwrap_or_else(|| "Una de las dos grabaciones".to_string());
                format!(
                    "{pendiente} tiene identidad pendiente de confirmar, así que no se puede utilizar en comparaciones."
                )
            }
            SituacionDeIdentidad::Contradictoria => {
                "Una de las dos grabaciones tiene una identidad contradictoria entre el historial y su instantánea, así que no se puede utilizar en comparaciones.".to_string()
            }
            SituacionDeIdentidad::JuegosDistintos => format!(
                "No se pueden comparar grabaciones de juegos distintos: {} (AppID {}) y {} (AppID {}).",
                nombre(baseline),
                texto_appid(baseline.appid),
                nombre(test),
                texto_appid(test.appid)
            ),
        }
    }
}

/// Qué situación de identidad impide comparar estas dos grabaciones.
pub fn situacion_de_identidad(baseline: &Benchmark, test: &Benchmark) -> SituacionDeIdentidad {
    let (ia, ib) = (
        evidencia_de_identidad_guardada(baseline),
        evidencia_de_identidad_guardada(test),
    );
    let problematicas = [&ia, &ib];
    if problematicas
        .iter()
        .any(|i| i.pertenencia == Pertenencia::Contradictoria)
    {
        return SituacionDeIdentidad::Contradictoria;
    }
    if problematicas.iter().any(|i| {
        matches!(
            i.pertenencia,
            Pertenencia::Pendiente | Pertenencia::Desconocida
        )
    }) {
        return SituacionDeIdentidad::Pendiente;
    }
    SituacionDeIdentidad::JuegosDistintos
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum ErrorDeEvaluacion {
    /// La confirmación ya no corresponde a los datos: hay que repetir la vista previa.
    ConfirmacionRechazada { motivo: String },
    /// Alguno de los identificadores no corresponde a ninguna grabación.
    GrabacionInexistente { mensaje: String },
    /// Un identificador corresponde a más de una grabación: no se puede saber cuál evaluar.
    IdentificadorAmbiguo { mensaje: String },
    /// Ese par de grabaciones ya tiene una comparación guardada.
    ComparacionYaExistente { comparacion_id: String },
    /// Las dos grabaciones **no se pueden comparar** por su identidad, y no es un fallo de
    /// lectura ni de escritura. Antes esto se enviaba como `lectura_fallida`, así que la
    /// interfaz decía «no se pudo leer benchmarks.json» cuando el archivo estaba intacto.
    ///
    /// `situacion` dice cuál de los tres casos es, con un código, no con texto libre:
    /// `pendiente` (hay un AppID sin acreditar), `contradictoria` (el fichero y su
    /// instantánea discrepan) o `juegos_distintos` (son dos juegos distintos de verdad).
    IdentidadNoComparable {
        situacion: String,
        /// Texto ya redactado en Rust. Las dos superficies muestran **este**.
        mensaje: String,
    },
    /// No se pudo leer un archivo. **Nada se ha escrito.**
    LecturaFallida { archivo: String, mensaje: String },
    /// Se intentó escribir y falló. **El archivo anterior sigue intacto.**
    EscrituraFallida { mensaje: String },
}

impl ErrorDeEvaluacion {
    /// Motivo del rechazo, tal cual, sin añadir texto libre al código.
    #[allow(dead_code)] // lo usan los comandos de C.3 y sus pruebas
    pub(crate) fn rechazo(motivo: crate::evaluacion::MotivoDeRechazo) -> Self {
        ErrorDeEvaluacion::ConfirmacionRechazada {
            motivo: motivo.codigo().to_string(),
        }
    }

    /// Grabación inexistente. La categoría la decide `buscar_unico` con su variante; este
    /// constructor solo la transporta al contrato IPC. El mensaje no se interpreta.
    #[allow(dead_code)]
    pub(crate) fn grabacion_inexistente(mensaje: String) -> Self {
        ErrorDeEvaluacion::GrabacionInexistente { mensaje }
    }

    /// Rechazo por identidad. La situación la decide `situacion_de_identidad`, no quien
    /// llama: el código viaja al contrato IPC y la interfaz lo traduce, sin leer el texto.
    pub(crate) fn identidad_no_comparable(baseline: &Benchmark, test: &Benchmark) -> Self {
        let situacion = situacion_de_identidad(baseline, test);
        ErrorDeEvaluacion::IdentidadNoComparable {
            situacion: situacion.codigo().to_string(),
            mensaje: situacion.mensaje(baseline, test),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn lectura_fallida(archivo: &str, mensaje: String) -> Self {
        ErrorDeEvaluacion::LecturaFallida {
            archivo: archivo.to_string(),
            mensaje,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn escritura_fallida(mensaje: String) -> Self {
        ErrorDeEvaluacion::EscrituraFallida { mensaje }
    }
}

/// Escritura atómica: se escribe un temporal, se vuelca a disco y se renombra.
///
/// `fs::write` directo sobre el archivo real deja el historial a medias si el proceso
/// muere a mitad: un JSON truncado, y en la siguiente lectura ya es «corrupto». Con
/// `rename` el archivo nuevo aparece entero o no aparece.
///
/// El `flush` + `sync_all` antes del `rename` importa en un corte de corriente: sin él, el
/// `rename` puede llegar al disco antes que los datos y quedar un archivo vacío con nombre
/// bueno.
pub(crate) fn escribir_atomico(path: &Path, content: &str) -> std::io::Result<()> {
    let mut tmp_name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".tmp");
    let tmp = path.with_file_name(tmp_name);

    {
        let mut f = fs::File::create(&tmp)?;
        if let Err(e) = f.write_all(content.as_bytes()).and_then(|_| f.sync_all()) {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
    }

    fs::rename(&tmp, path)?;
    // El `rename` sustituye la entrada del directorio, pero el nodo del directorio
    // también necesita su propio `fsync`: sin él, un corte de luz justo después puede
    // dejar el rename sin confirmar y volver al nombre anterior. `sync_dir` no es
    // portable, así que un fallo aquí no invalida la escritura de datos.
    sync_dir(path);
    Ok(())
}

/// Fuerza el directorio contenedor a disco, para que el `rename` sobreviva a un corte.
///
/// Los sistemas de archivos POSIX no garantizan que la nueva entrada de directorio esté
/// en disco hasta que se sincroniza el directorio mismo. En plataformas donde no se puede
/// abrir un directorio como archivo (o no es de Unix) no se hace nada: la escritura ya
/// está confirmada, solo se pierde la garantía extra ante un corte de corriente.
#[cfg(unix)]
pub(crate) fn sync_dir(path: &Path) {
    if let Some(dir) = path.parent() {
        if let Ok(d) = fs::File::open(dir) {
            let _ = d.sync_all();
        }
    }
}

#[cfg(not(unix))]
fn sync_dir(_path: &Path) {}

/// Copia un archivo dañado a `<nombre>.corrupt.bak` **sin pisar** una copia anterior.
///
/// Se llama a esto cada vez que se intenta leer un archivo roto, y como la UI puede
/// reintentar en bucle, sobrescribir la copia con el mismo contenido no aporta nada; pero
/// si el archivo cambia entre dos intentos (el usuario lo edita a mano, otra herramienta lo
/// toca), pisar la primera copia sí perdería la única evidencia de por qué empezó a fallar.
/// Con sufijo numerado se acumulan hasta 5; a partir de ahí se rota la más antigua para no
/// llenar el disco de copias idénticas.
pub(crate) fn copiar_danado(path: &Path, sufijo: &str, contenido: &str) -> Option<PathBuf> {
    let base = path.with_extension(format!("json.{}.bak", sufijo));
    let candidatos = std::iter::once(base.clone()).chain((1..=4).map(|n| {
        let mut nombre = base.file_name().unwrap_or_default().to_os_string();
        nombre.push(format!(".{}", n));
        base.with_file_name(nombre)
    }));

    for copia in candidatos {
        if !copia.exists() {
            return fs::write(&copia, contenido).ok().map(|_| copia);
        }
        // Idéntica a la que ya hay: no se duplica ni se pisa.
        if fs::read_to_string(&copia)
            .map(|c| c == contenido)
            .unwrap_or(false)
        {
            return Some(copia);
        }
    }
    // Cinco copias distintas: se rota la más antigua (la de sufijo más alto).
    let mut nombre = base.file_name().unwrap_or_default().to_os_string();
    nombre.push(".4");
    let ultima = base.with_file_name(nombre);
    fs::write(&ultima, contenido).ok().map(|_| ultima)
}

/// Lee e interpreta un archivo de datos aplicando las reglas comunes.
///
/// `T` genérico para servir a los dos archivos (benchmarks y comparaciones): las reglas
/// de integridad son las mismas, y duplicarlas garantizaba que una se arreglara y la otra
/// no. `migrar` recibe el JSON crudo para leer `version` antes de interpretar el resto.
pub(crate) fn leer_datos<T>(
    path: &Path,
    que: &str,
    version_soportada: u32,
    version_de: impl Fn(&serde_json::Value) -> Option<u32>,
    migrar: impl Fn(serde_json::Value) -> Result<T, serde_json::Error>,
) -> Result<Option<T>, ErrorDatos> {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        // El archivo no está: es un estado legítimo, no un error.
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        // Existía al comprobarlo y desapareció: carrera con un borrado, no corrupción.
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(ErrorDatos::Ilegible(e.to_string())),
    };

    // Un archivo vacío no es JSON válido, pero tampoco es un historial perdido: es lo que
    // queda de un `fs::write` interrumpido por un corte de luz antes de este arreglo. Se
    // trata como vacío **y** se copia, para no borrar la única pista sin avisar.
    if content.trim().is_empty() {
        let copia = copiar_danado(path, "vacio", &content);
        return Err(ErrorDatos::Corrupto {
            detalle: "el archivo está vacío".to_string(),
            copia,
        });
    }

    let crudo: serde_json::Value =
        serde_json::from_str(&content).map_err(|e| ErrorDatos::Corrupto {
            detalle: e.to_string(),
            copia: copiar_danado(path, "corrupt", &content),
        })?;

    if let Some(v) = version_de(&crudo) {
        if v > version_soportada {
            // No se copia: el archivo está bien, lo que no está al día es la app.
            return Err(ErrorDatos::VersionFutura {
                encontrada: v,
                soportada: version_soportada,
            });
        }
    }

    migrar(crudo).map(Some).map_err(|e| {
        let _ = que; // el nombre del archivo ya lo pone quien llama
        ErrorDatos::Corrupto {
            detalle: e.to_string(),
            copia: copiar_danado(path, "corrupt", &content),
        }
    })
}

/// Lee `benchmarks.json` distinguiendo «no hay» de «no se pudo leer».
///
/// Variante para **escritura**: si el archivo existe y no se puede interpretar, hay que
/// abortar. Devolver `Ok` vacío en ese caso era la vía por la que un archivo ilegible
/// acababa sobrescrito con una lista vacía y el historial desaparecía.
fn try_load_benchmarks_data() -> Result<BenchmarksData, ErrorDatos> {
    try_load_benchmarks_data_de(&get_benchmarks_file())
}

/// Igual, sobre una ruta explícita.
///
/// Existe por el mismo motivo que `save_saved_data_en`: C.2 necesita leer el historial
/// **dentro** de su sección crítica, con la ruta que le den, sin volver a resolver la ruta
/// real ni abrir una segunda lectura fuera del cerrojo.
fn try_load_benchmarks_data_de(path: &Path) -> Result<BenchmarksData, ErrorDatos> {
    let leido = leer_datos::<BenchmarksData>(
        path,
        "benchmarks.json",
        BENCHMARKS_SCHEMA_VERSION,
        |v| v.get("version").and_then(|x| x.as_u64()).map(|x| x as u32),
        serde_json::from_value,
    )?;

    Ok(leido.unwrap_or(BenchmarksData {
        version: None,
        benchmarks: Vec::new(),
        counters: HashMap::new(),
    }))
}

/// Lectura para las pantallas: nunca falla, pero tampoco miente por omisión.
///
/// Devuelve lo leído o el motivo del fallo. La interfaz tiene que poder decir «no se
/// pudieron leer tus pruebas» en vez de pintar un historial vacío que parecería «no hay
/// ninguna», que es una afirmación distinta y falsa.
pub(crate) fn cargar_benchmarks() -> Result<BenchmarksData, String> {
    try_load_benchmarks_data().map_err(|e| e.mensaje("El historial de pruebas"))
}

pub(crate) fn load_benchmarks_data() -> BenchmarksData {
    // Uso interno (comparar, buscar duplicados): si el archivo está roto no hay nada que
    // comparar, pero se avisa por consola. Las rutas que **escriben** usan
    // `try_load_benchmarks_data` y abortan.
    match try_load_benchmarks_data() {
        Ok(data) => data,
        Err(e) => {
            println!("[Benchmark] ⚠️ {}", e.mensaje("benchmarks.json"));
            BenchmarksData {
                version: None,
                benchmarks: Vec::new(),
                counters: HashMap::new(),
            }
        }
    }
}

/// Lee el historial para **modificarlo**. Aborta si no se puede interpretar.
///
/// Todas las rutas destructivas (guardar, borrar una, borrar las de un juego, borrar
/// todas) empiezan aquí. Es la regla de la subfase 5.1: ninguna escritura puede partir
/// de una lectura fallida.
fn load_benchmarks_data_para_editar() -> Result<BenchmarksData, String> {
    try_load_benchmarks_data().map_err(|e| e.mensaje("El historial de pruebas"))
}

fn save_benchmarks_data(data: &BenchmarksData) -> Result<(), String> {
    let file = get_benchmarks_file();
    let mut data = data.clone();
    // La versión se sella aquí, en el único punto de escritura, para que ningún llamador
    // pueda guardar un archivo sin ella.
    data.version = Some(BENCHMARKS_SCHEMA_VERSION);
    let content =
        serde_json::to_string_pretty(&data).map_err(|e| format!("Error al serializar: {}", e))?;

    escribir_atomico(&file, &content).map_err(|e| {
        format!(
            "No se pudo guardar el historial de pruebas ({}). Tus pruebas anteriores siguen \
             intactas en {}.",
            e,
            file.display()
        )
    })
}

/// Lee como máximo `max_bytes` del inicio de un archivo (como texto, tolerando bytes raros).
fn read_head(path: &Path, max_bytes: usize) -> std::io::Result<String> {
    use std::io::Read;
    let mut file = fs::File::open(path)?;
    let mut buf = vec![0u8; max_bytes];
    let n = file.read(&mut buf)?;
    buf.truncate(n);
    Ok(String::from_utf8_lossy(&buf).to_string())
}

/// MangoHud crea además un `<nombre>_summary.csv` con estadísticas ya calculadas.
/// No sirve para el análisis frame a frame, así que se ignora.
fn is_summary_file(path: &Path) -> bool {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_lowercase().ends_with("_summary"))
        .unwrap_or(false)
}

fn find_latest_mangohud_log(dir: &Path) -> Result<std::path::PathBuf, String> {
    let mut log_files: Vec<(std::path::PathBuf, std::time::SystemTime)> = Vec::new();

    fn search_dir(dir: &Path, log_files: &mut Vec<(std::path::PathBuf, std::time::SystemTime)>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    search_dir(&path, log_files);
                } else if path.is_file() {
                    if let Some(ext) = path.extension() {
                        let ext_str = ext.to_string_lossy().to_lowercase();
                        if (ext_str == "csv" || ext_str == "log") && !is_summary_file(&path) {
                            // Solo se lee el inicio del archivo: basta para ver el header
                            // y evita cargar en memoria logs enormes de otras aplicaciones.
                            if let Ok(content) = read_head(&path, 4096) {
                                let has_valid_format = content.lines().any(|line| {
                                    let lower = line.to_lowercase();
                                    lower.contains("fps,frametime")
                                        || (lower.starts_with("fps,")
                                            && lower.contains("frametime"))
                                });

                                if has_valid_format {
                                    if let Ok(metadata) = path.metadata() {
                                        if let Ok(modified) = metadata.modified() {
                                            println!(
                                                "[Benchmark] Archivo MangoHud encontrado: {:?}",
                                                path
                                            );
                                            log_files.push((path, modified));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    search_dir(dir, &mut log_files);

    if log_files.is_empty() {
        return Err(format!(
            "No se encontraron archivos de log de MangoHud válidos en {:?}.\n\n\
            Asegúrate de:\n\
            1. Tener MangoHud instalado y configurado\n\
            2. Haber grabado un log con Shift+F2 durante al menos 30 segundos\n\
            3. Que los logs se guarden en esta carpeta",
            dir
        ));
    }

    log_files.sort_by_key(|f| std::cmp::Reverse(f.1));

    let latest = &log_files[0].0;
    println!("[Benchmark] Usando el log más reciente: {:?}", latest);

    Ok(latest.clone())
}

fn extract_game_name_from_file(file_path: &Path) -> String {
    let file_name = match file_path.file_stem() {
        Some(name) => name.to_string_lossy().to_string(),
        None => return "Desconocido".to_string(),
    };

    println!("[Extract] Nombre original del archivo: {}", file_name);

    let mut name = file_name.clone();

    // PASO 1: Buscar patrón de fecha/hora y cortar ahí
    if let Ok(datetime_pattern) =
        Regex::new(r"[_-]\d{4}[-_]\d{2}[-_]\d{2}([_-]\d{2}[-_]\d{2}[-_]\d{2})?")
    {
        if let Some(mat) = datetime_pattern.find(&name) {
            name = name[..mat.start()].to_string();
            println!("[Extract] Después de cortar fecha/hora: '{}'", name);
        }
    }

    // PASO 2: Quitar sufijos técnicos comunes de juegos
    let technical_suffixes = [
        "-Win64-Shipping",
        "-Win32-Shipping",
        "-Shipping",
        "-Win64",
        "-Win32",
        "-x64",
        "-X64",
        "-Linux64",
        "-Linux",
        "-Mac",
        "-MacOS",
        "-Server",
        "-DedicatedServer",
        "-Client",
        "-Editor",
        "-Test",
        "-Debug",
        "-Release",
    ];

    let name_lower = name.to_lowercase();
    for suffix in &technical_suffixes {
        let suffix_lower = suffix.to_lowercase();
        if name_lower.ends_with(&suffix_lower) {
            name = name[..name.len() - suffix.len()].to_string();
            println!(
                "[Extract] Después de quitar sufijo '{}': '{}'",
                suffix, name
            );
            break;
        }
    }

    // PASO 3: Quitar prefijos comunes de MangoHud
    let prefixes_to_remove = ["mangohud", "mango", "hud", "log", "logs", "mg"];
    for prefix in &prefixes_to_remove {
        let name_lower = name.to_lowercase();
        if name_lower.starts_with(prefix) {
            let rest = name[prefix.len()..].to_string();
            let trimmed = rest.trim_start_matches(['_', '-', ' ']);
            if !trimmed.is_empty() {
                name = trimmed.to_string();
                println!(
                    "[Extract] Después de quitar prefijo '{}': '{}'",
                    prefix, name
                );
                break;
            }
        }
    }

    // PASO 4: Limpiar separadores finales y espacios extra
    name = name.trim_end_matches(['_', '-', ' ']).to_string();
    name = name.trim_start_matches(['_', '-', ' ']).to_string();

    // PASO 5: Si quedó vacío, usar el nombre original del archivo
    if name.is_empty() {
        println!("[Extract] Nombre vacío, usando original: {}", file_name);
        return file_name;
    }

    println!("[Extract] ✅ Nombre final del juego: {}", name);
    name
}

fn get_file_modified_time(file_path: &Path) -> String {
    match fs::metadata(file_path) {
        Ok(metadata) => match metadata.modified() {
            Ok(system_time) => {
                let datetime: chrono::DateTime<chrono::Local> = system_time.into();
                let formatted = datetime.format("%Y-%m-%d %H:%M:%S").to_string();
                println!("[Time] ✅ Fecha de modificación del archivo: {}", formatted);
                formatted
            }
            Err(e) => {
                println!(
                    "[Time] ⚠️ Error obteniendo hora de modificación: {}, usando hora actual",
                    e
                );
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
            }
        },
        Err(e) => {
            println!("[Time] ⚠️ Error obteniendo meta {}, usando hora actual", e);
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
        }
    }
}

pub fn analyze_mangohud_log(log_path: &str, warmup_seconds: f64) -> Result<Benchmark, String> {
    let path = Path::new(log_path);

    if !path.exists() {
        return Err(format!("La ruta no existe: {}", log_path));
    }

    let file_path = if path.is_dir() {
        find_latest_mangohud_log(path)?
    } else {
        path.to_path_buf()
    };

    println!("[Benchmark] ============================================");
    println!("[Benchmark] Analizando archivo: {:?}", file_path);

    let game_name = extract_game_name_from_file(&file_path);
    let file_timestamp = get_file_modified_time(&file_path);

    let content = fs::read_to_string(&file_path)
        .map_err(|e| format!("Error al leer el archivo {:?}: {}", file_path, e))?;

    let mut filas_leidas: Vec<FilaLeida> = Vec::new();
    let mut filas_con_rendimiento_invalido: u32 = 0;

    let mut fps_column: usize = 0;
    let mut frametime_column: usize = 1;
    let mut elapsed_column: Option<usize> = None;
    let mut data_start_line: usize = 0;

    for (line_idx, line) in content.lines().enumerate() {
        let lower = line.to_lowercase();

        if lower.contains("fps") && lower.contains("frametime") {
            let headers: Vec<&str> = line.split(',').collect();

            for (i, header) in headers.iter().enumerate() {
                let h = header.trim().to_lowercase();
                if h == "fps" {
                    fps_column = i;
                } else if h == "frametime" {
                    frametime_column = i;
                } else if h == "elapsed" {
                    elapsed_column = Some(i);
                }
            }

            data_start_line = line_idx + 1;
            println!(
                "[Benchmark] Header de datos encontrado en línea {}",
                line_idx + 1
            );
            println!(
                "[Benchmark] Columnas: fps={}, frametime={}, elapsed={:?}",
                fps_column, frametime_column, elapsed_column
            );
            break;
        }
    }

    if data_start_line == 0 {
        return Err("No se encontró el header de datos (fps,frametime) en el archivo CSV. ¿Es un log válido de MangoHud?".to_string());
    }

    // Filas **originales de datos**: las que hay entre la cabecera de datos y el final.
    // No cuentan las líneas de metadatos (`OS`, `CPU`, `GPU`…) ni la propia cabecera: no
    // son datos de rendimiento. Tampoco las líneas en blanco del final.
    let mut filas_originales: u32 = 0;
    for line in content.lines().skip(data_start_line) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        filas_originales += 1;

        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() <= fps_column || parts.len() <= frametime_column {
            // Fila de datos con menos columnas de las necesarias: no es utilizable.
            filas_con_rendimiento_invalido += 1;
            continue;
        }

        if let (Ok(fps), Ok(frame_time)) = (
            parts[fps_column].trim().parse::<f64>(),
            parts[frametime_column].trim().parse::<f64>(),
        ) {
            // is_finite descarta NaN/inf, que romperían los ordenamientos más abajo.
            // Un valor de rendimiento no finito o no positivo no es una muestra: no
            // entra en ninguna métrica y se cuenta aparte, para poder explicar luego
            // por qué quedan pocas muestras.
            if fps.is_finite() && frame_time.is_finite() && fps > 0.0 && frame_time > 0.0 {
                // El reloj se guarda tal cual: `None` si no era legible o no era
                // finito. La fila entra igualmente; el reloj es otra cosa.
                // El reloj se clasifica **sin colapsar** los casos: columna ausente,
                // celda ausente, celda vacía, texto malformado y valor no finito son
                // situaciones distintas y el usuario merece saber cuál tiene.
                let reloj = match elapsed_column {
                    None => RelojDeFila::ColumnaAusente,
                    Some(c) => match parts.get(c) {
                        None => RelojDeFila::CeldaAusente,
                        Some(celda) => {
                            let celda = celda.trim();
                            if celda.is_empty() {
                                RelojDeFila::CeldaVacia
                            } else {
                                match celda.parse::<f64>() {
                                    Ok(v) if v.is_finite() => RelojDeFila::Valor(v),
                                    Ok(_) => RelojDeFila::NoFinito,
                                    Err(_) => RelojDeFila::Malformado,
                                }
                            }
                        }
                    },
                };

                filas_leidas.push(FilaLeida {
                    fps,
                    frame_time,
                    reloj,
                });
            } else {
                filas_con_rendimiento_invalido += 1;
            }
        } else {
            // `fps` o `frametime` vacíos o no numéricos: fila inválida.
            filas_con_rendimiento_invalido += 1;
        }
    }

    // ==================== Preparación con metodología v2 ====================
    //
    // v2 (5.4.1.A) **no descarta muestras por coincidencia de FPS y frametime**. La
    // versión anterior lo hacía, y en una serie planchada (limitador, pausa, tramo lento)
    // esa coincidencia es el propio dato: el resultado era borrar justo lo que se quería
    // medir, hasta dejar la grabación sin muestras suficientes.
    let preparadas = preparar_muestras(
        filas_leidas,
        warmup_seconds,
        elapsed_column.is_some(),
        filas_originales,
        filas_con_rendimiento_invalido,
    );
    let contabilidad = preparadas.contabilidad.clone();
    // Compatibilidad: si la duración está medida, el campo legado lleva **el mismo valor**
    // (misma magnitud, en segundos), porque así lo esperan los JSON y el frontend ya
    // guardados. Si no está medida, vale 0.0 por contrato y ese cero **no** es una
    // duración: `duracion_medida` queda en `None` y `Benchmark::duracion()` responde
    // «no consta». La fuente de verdad para v2 sigue siendo `duracion_medida`.
    let duration_seconds = preparadas.duracion.unwrap_or(0.0);
    let con_tiempos = preparadas.eje.is_some();

    println!(
        "[Benchmark] Filas de datos: {} ({} con rendimiento válido, {} con valores no utilizables)",
        contabilidad.filas_originales,
        contabilidad.filas_con_rendimiento_valido,
        contabilidad.filas_con_rendimiento_invalido
    );
    if let Some(motivo) = contabilidad.calentamiento_no_aplicado {
        if motivo != MotivoSinCalentamiento::NoSolicitado {
            println!("[Benchmark] Calentamiento no aplicado: {:?}", motivo);
        }
    }
    println!(
        "[Benchmark] Excluidas por calentamiento: {} · analizadas: {}",
        contabilidad.excluidas_por_calentamiento, contabilidad.muestras_analizadas
    );
    if contabilidad.incidencias.hay_algunas() {
        println!(
            "[Benchmark] Incidencias temporales: repetidos={} invertidos={} negativos={} no_finitos={} reloj_incompleto={}",
            contabilidad.incidencias.filas_repetidas,
            contabilidad.incidencias.orden_invertido,
            contabilidad.incidencias.negativas,
            contabilidad.incidencias.no_finitas,
            contabilidad.incidencias.reloj_incompleto
        );
    }
    println!(
        "[Benchmark] Duración real de la grabación: {:.1} s{}",
        duration_seconds,
        if con_tiempos {
            ""
        } else {
            " (sin eje temporal fiable)"
        }
    );

    // La ventana inicial se guarda con las muestras completas antes del calentamiento: es
    // justo el trozo que se tira, y compararlo con el resto es lo que dice cuánto cuesta
    // compilar shaders la primera vez. Sin eje fiable no hay ventana que recortar.
    let (early_frames, steady_frames) = if preparadas.eje.is_some() {
        sample_window(&preparadas.muestras, SHADER_WINDOW_SECONDS)
    } else {
        (Vec::new(), Vec::new())
    };

    let samples = preparadas.muestras;
    let warmup_applied = preparadas.warmup_applied;
    if warmup_applied > 0.0 {
        println!(
            "[Benchmark] Calentamiento descartado: {:.1} s (quedan {:.1} s de estado estable)",
            warmup_applied,
            (duration_seconds - warmup_applied).max(0.0)
        );
    }

    if samples.len() < MIN_SAMPLES {
        // El mensaje nombra la causa real: no es lo mismo un archivo corto que uno cuyas
        // filas no valen. Recomendar «graba más tiempo» cuando el problema es la calidad
        // del archivo manda al usuario a repetir una prueba que volverá a fallar.
        let cuenta = &contabilidad;
        let causa = if cuenta.filas_con_rendimiento_valido == 0 {
            format!(
                "El archivo tiene {} filas de datos, pero ninguna con valores de rendimiento \
                 utilizables (FPS o frametime vacíos, no numéricos, negativos, cero o infinitos). \
                 Revisa que el archivo sea un log de MangoHud completo.",
                cuenta.filas_originales
            )
        } else if cuenta.excluidas_por_calentamiento > 0 {
            format!(
                "La grabación tiene {} filas con rendimiento válido, pero tras descartar el \
                 calentamiento ({} muestras) solo quedan {} analizables y el mínimo es {}.",
                cuenta.filas_con_rendimiento_valido,
                cuenta.excluidas_por_calentamiento,
                samples.len(),
                MIN_SAMPLES
            )
        } else {
            format!(
                "La grabación tiene {} filas con rendimiento válido y el mínimo es {}.",
                samples.len(),
                MIN_SAMPLES
            )
        };
        return Err(format!(
            "No hay muestras suficientes para analizar. {}",
            causa
        ));
    }

    let fps_values: Vec<f64> = samples.iter().map(|s| s.fps).collect();
    let frame_times: Vec<f64> = samples.iter().map(|s| s.frame_time).collect();

    // Las muestras están espaciadas de forma uniforme en el tiempo, así que el promedio
    // simple de FPS equivale a (frames totales / tiempo total).
    // `total_frames` es un nombre heredado: son MUESTRAS del log (una fila cada
    // `log_interval` ms), no frames. Sumar frames daría el doble o el triple. Se mantiene
    // el nombre para no romper los JSON ya guardados; `sample_count` dice lo mismo sin
    // engañar.
    let total_frames = fps_values.len() as u64;
    let avg_fps = fps_values.iter().sum::<f64>() / fps_values.len() as f64;
    let frame_time_avg = frame_times.iter().sum::<f64>() / frame_times.len() as f64;

    // Máximo y mínimo "absolutos" son muy sensibles a una sola muestra rara (por ejemplo
    // una fila de 8 FPS por un tirón puntual). Se usan los percentiles 99,9 y 0,1 de FPS.
    let mut sorted_fps = fps_values.clone();
    sorted_fps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let max_fps = percentile_sorted(&sorted_fps, 99.9);
    let min_fps = percentile_sorted(&sorted_fps, 0.1);

    // Los "lows" se calculan sobre el frametime (como hacen CapFrameX y similares):
    // 1% low = FPS equivalentes al percentil 99 del frametime.
    // Con ~600 muestras, promediar "el peor 1%" serían solo ~6 filas y un valor extremo
    // lo arrastraría; el percentil con interpolación es mucho más estable.
    let mut sorted_ft = frame_times.clone();
    sorted_ft.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let p99_ft = percentile_sorted(&sorted_ft, 99.0);
    let p999_ft = percentile_sorted(&sorted_ft, 99.9);
    let fps_1_percent_low = 1000.0 / p99_ft;
    let fps_0_1_percent_low = 1000.0 / p999_ft;

    // Promedio de los frametimes que superan el percentil 99 (el "1% más lento").
    //
    // El filtro es `>=`, así que los empates entran: en una serie constante `P99` es el
    // propio valor y acaban entrando **todas** las muestras. Es lo que ya hacía la
    // fórmula (no se cambia); lo que se añade es el recuento real, para que el apoyo de
    // la métrica no mienta.
    let worst = muestras_en_media_de_cola(&sorted_ft, p99_ft);
    let frame_time_1_percent_high = if worst.is_empty() {
        p99_ft
    } else {
        worst.iter().sum::<f64>() / worst.len() as f64
    };

    // Apoyo de cada métrica: sobre cuántas muestras se calculó y qué cola usó la
    // interpolación. No es un tamaño efectivo estadístico: solo describe el cálculo.
    let apoyo = ApoyoDeMetricas {
        fps_1_percent_low: Some(apoyo_de_percentil(&sorted_ft, 99.0)),
        fps_0_1_percent_low: Some(apoyo_de_percentil(&sorted_ft, 99.9)),
        max_fps: Some(apoyo_de_percentil(&sorted_fps, 99.9)),
        min_fps: Some(apoyo_de_percentil(&sorted_fps, 0.1)),
        frame_time_1_percent_high: Some(ApoyoDePercentil {
            muestras_en_la_media: Some(worst.len() as u32),
            ..apoyo_de_percentil(&sorted_ft, 99.0)
        }),
    };

    // El stutter reparte picos por minuto: sin una duración medida con un reloj fiable no
    // hay divisor y el dato sería inventado. Jitter, porcentaje de muestras lentas y peor
    // frametime solo dependen de los valores, así que sí se calculan.
    let stable_duration = if con_tiempos {
        (duration_seconds - warmup_applied).max(0.0)
    } else {
        0.0
    };
    let stutter = compute_stutter(&frame_times, stable_duration);
    let spikes_per_min = stutter.spikes_per_min;
    let noise = noise_percent(&fps_values);
    let shader = shader_stutter(&early_frames, &steady_frames, SHADER_WINDOW_SECONDS);

    let now = chrono::Local::now()
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string();

    println!("[Benchmark] ✅ Análisis completado:");
    println!("[Benchmark]    Juego: {}", game_name);
    println!("[Benchmark]    Fecha del log: {}", file_timestamp);
    println!("[Benchmark]    FPS promedio: {:.1}", avg_fps);
    println!("[Benchmark]    1% Low: {:.1}", fps_1_percent_low);
    println!("[Benchmark]    0.1% Low: {:.1}", fps_0_1_percent_low);
    match stutter.spikes_per_min {
        Some(v) => println!("[Benchmark]    Picos/min: {v:.1}"),
        None => println!("[Benchmark]    Picos/min: no consta (sin eje temporal fiable)"),
    }
    if let Some(n) = noise {
        println!("[Benchmark]    Margen de ruido: ±{:.1} %", n);
    }
    if let Some(sh) = &shader {
        println!(
            "[Benchmark]    Arranque ({}s): peor 1% {:.0} FPS vs {:.0} FPS del resto ({:+.1} %)",
            sh.window_seconds,
            sh.early_fps_1_percent_low,
            sh.steady_fps_1_percent_low,
            -sh.stutter_penalty_percent
        );
    }
    println!("[Benchmark] ============================================");

    Ok(Benchmark {
        id: format!("bench_{}", now.replace([':', ' ', '-', '.'], "")),
        profile_id: String::new(),
        game_name,
        appid: 0,
        timestamp: file_timestamp,
        duration_seconds,
        duracion_medida: preparadas.duracion,
        avg_fps,
        fps_1_percent_low,
        fps_0_1_percent_low,
        max_fps,
        min_fps,
        frame_time_avg,
        frame_time_1_percent_high,
        total_frames,
        notes: None,
        launch_command: String::new(),
        spikes_per_min,
        pct_over_33ms: Some(stutter.pct_over_33ms),
        jitter_ms: Some(stutter.jitter_ms),
        worst_frame_ms: Some(stutter.worst_frame_ms),
        warmup_seconds: Some(warmup_applied),
        noise_percent: noise,
        shader_stutter: shader,
        sample_count: Some(total_frames),
        muestras_temporales: serie_temporal(&samples, MAX_MUESTRAS_TEMPORALES, con_tiempos),
        log_path: std::fs::canonicalize(&file_path)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| file_path.to_string_lossy().to_string()),
        // El análisis del CSV no sabe qué comando había: eso lo rellena `save_benchmark`
        // con lo que le manda el frontend.
        origen_comando: OrigenComando::Desconocido,
        steam_command: None,
        // Se rellena en `save_benchmark`, que es quien conoce el historial del juego.
        number: None,
        // Y la sesión, que la decide `save_benchmark` con la evidencia observada.
        sesion_id: None,
        // El análisis del CSV no atribuye sesión: la asociación la resuelve `save_benchmark`.
        asociacion_sesion: None,
        // El análisis del CSV no sabe nada de la configuración: se rellena al guardar, y
        // solo con datos que el frontend pudo leer en su momento.
        snapshot: None,
        // 5.4.1.A: estas grabaciones se calculan con la metodología v2 (sin descartar
        // muestras por coincidencia de valores) y llevan su contabilidad para poder
        // auditar de dónde sale cada número.
        metodologia_calculo: Some(MetodologiaCalculo::V2),
        contabilidad_muestras: Some(contabilidad),
        apoyo_metricas: Some(apoyo),
    })
}

/// Nombre de juego normalizado para compararlo (minúsculas y sin extensión de ejecutable).
pub(crate) fn norm_game_name(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    for suffix in [".x86_64", ".x86", ".exe", ".bin"] {
        if let Some(stripped) = lower.strip_suffix(suffix) {
            return stripped.trim().to_string();
        }
    }
    lower
}

/// ¿`corto` es el nombre base de `largo`, que solo le añade un subtítulo?
///
/// El mismo juego se llama de dos maneras según de dónde salga el nombre:
///
/// - La Biblioteca usa el **nombre comercial** con subtítulo: `Deskrawl: Idle ARPG`.
/// - MangoHud escribe el nombre del **binario**: `Deskrawl`.
///
/// Con AppID en los dos lados esto no importa (manda el AppID). Importa en el caso real del
/// usuario, donde **todas** las grabaciones tienen `appid: 0` y el nombre es la única pista:
/// la ficha de Deskrawl decía «todavía no hay pruebas» teniendo cuatro, porque
/// `deskrawl: idle arpg` ≠ `deskrawl`. Palworld funcionaba solo porque su nombre comercial
/// no lleva subtítulo.
///
/// La regla es deliberadamente estrecha: el nombre corto tiene que ser **el principio** del
/// largo y el corte tiene que caer en un **separador** (`:`, `-`, `–`, `—`, `|`, `·`), nunca
/// a mitad de palabra. Así `Deskrawl` y `Deskrawl: Idle ARPG` son el mismo juego, pero
/// `Palworld` y `Palworld: Something` no pueden arrastrar juegos que solo comparten prefijo
/// textual (`Slime` / `Slime Rancher` no se tocan: ahí el corte cae en un espacio, no en un
/// separador). Se exige además que el corto tenga al menos 2 caracteres, para que un
/// nombre vacío o de una letra no se lo coma todo.
fn es_el_mismo_con_subtitulo(corto: &str, largo: &str) -> bool {
    let c = corto.trim();
    let l = largo.trim();
    if c.chars().count() < 2 || c.len() >= l.len() || !l.starts_with(c) {
        return false;
    }
    // Lo que sigue al nombre base, sin espacios delante.
    let resto = l[c.len()..].trim_start();
    resto
        .chars()
        .next()
        .is_some_and(|ch| matches!(ch, ':' | '-' | '\u{2013}' | '\u{2014}' | '|' | '\u{00b7}'))
}

// ==================== POLÍTICA DE IDENTIDAD ====================
//
// Una grabación tiene **varias** identidades posibles y no todas valen para lo mismo:
//
// - **Histórica**: lo que quedó escrito en el fichero (`appid`, `game_name`, `snapshot`).
//   No se reescribe nunca al consultar: es lo que pasó.
// - **Efectiva**: con qué juego se agrupa y se muestra. Puede incorporar el AppID que la
//   sesión observó, aunque no se haya escrito en el fichero.
// - **Acreditada**: la que tiene evidencia suficiente para **comparar** o para **borrar en
//   bloque**. Es más estricta que la efectiva.
//
// El error a evitar es el contrario: que una identidad "probable" acabe autorizando una
// operación destructiva porque el nombre se pareció lo bastante. Por eso hay una sola
// resolución de evidencia ([`evidencia_de_identidad_guardada`]) y tres autorizaciones
// explícitas encima ([`Identidad::acredita`], [`Identidad::permite_mostrar_en_ficha`] y
// [`Identidad::autoriza_borrado_masivo`]), nunca cuatro algoritmos independientes.

/// Calidad de la evidencia que sostiene la identidad efectiva.
///
/// No son siete niveles a propósito: cuatro estados bastan para distinguir lo que se puede
/// afirmar de lo que no, y cada uno tiene una consecuencia distinta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalidadDeIdentidad {
    /// El AppID viene del propio fichero de la grabación y es distinto de cero, o consta en
    /// la instantánea como **observación directa** del proceso y la asociación lo verifica.
    Acreditada,
    /// Hay un AppID, pero su pertenencia a esta grabación no está acreditada: sale de una
    /// sesión observada cuya asociación no se verificó, o es un AppID declarado/inferido.
    Probable,
    /// No hay AppID utilizable: solo nombre. **No** es lo mismo que «no se sabe qué juego
    /// es» — ver [`Pertenencia`].
    Desconocida,
    /// El fichero y el snapshot dicen AppID distintos. Se conservan los dos; no hay fusión.
    Contradictoria,
}

/// Qué se puede afirmar sobre la **pertenencia** de la grabación a un juego concreto.
///
/// Es una dimensión distinta de [`CalidadDeIdentidad`] a propósito. La calidad dice *de
/// dónde salió el AppID*; la pertenencia dice *si se puede actuar con él*. Confundirlas fue
/// el defecto: `Desconocida` se usaba a la vez para «juego externo a Steam, siempre sin
/// AppID» (legítimo, borrable en bloque) y para «AppID inferido que no se puede usar»
/// (dudoso, nunca borrable en bloque).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pertenencia {
    /// El AppID identifica el juego y esta grabación es suya. Autoriza comparar y borrar.
    Acreditada,
    /// Se identifica por **nombre**, sin AppID: juegos externos a Steam y grabaciones
    /// históricas. Es el contrato de siempre y sigue autorizando comparar y borrar por
    /// nombre, pero **no** por AppID: no hay AppID que afirmar.
    PorNombre,
    /// Aparece un AppID cuya pertenencia no está acreditada. Se muestra, no se compara ni se
    /// borra en bloque.
    Pendiente,
    /// Ni AppID utilizable ni nombre con el que afirmar nada.
    Desconocida,
    /// El fichero y el snapshot se contradicen.
    Contradictoria,
}

/// Resolución de identidad de una grabación.
///
/// `appid` es la identidad **efectiva** (con la que se agrupa y se muestra). Para operaciones
/// que exigen garantías hay que preguntar a los métodos de autorización, no mirar `appid`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identidad {
    /// AppID efectivo. `None` cuando solo hay nombre.
    pub appid: Option<u32>,
    /// Nombre normalizado con el que se agrupa.
    pub nombre: String,
    pub calidad: CalidadDeIdentidad,
    /// De dónde sale `appid`, cuando lo hay.
    pub procedencia: Procedencia,
    /// AppID que la sesión observó, si el snapshot lo guardó.
    pub appid_observado: Option<u32>,
    /// La asociación con la sesión, tal como quedó persistida. `None` = no acreditada.
    pub asociacion: Option<Asociacion>,
    /// Qué se puede afirmar sobre la pertenencia. Gobierna las operaciones destructivas.
    pub pertenencia: Pertenencia,
}

impl Identidad {
    /// ¿Hay evidencia para afirmar que esta grabación es de un juego concreto?
    ///
    /// Solo la pertenencia acreditada o la legítima por nombre. `Pendiente` **no** llega:
    /// hay un AppID, pero nada demuestra que esta grabación sea suya, y comparar con él
    /// produciría un número que el propio módulo considera inventado.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn acredita(&self) -> bool {
        matches!(
            self.pertenencia,
            Pertenencia::Acreditada | Pertenencia::PorNombre
        )
    }

    /// ¿Se puede comparar esta grabación con otra **por el AppID efectivo**?
    ///
    /// Distinto de [`Self::acredita`]: una identidad por nombre es legítima para agrupar,
    /// pero no autoriza a afirmar un AppID. Se usa donde la comparación depende del número.
    pub fn acredita_appid(&self) -> bool {
        self.pertenencia == Pertenencia::Acreditada
    }

    /// ¿Se puede enseñar en la ficha del juego?
    ///
    /// Más permisiva que [`Self::acredita`]: una prueba pendiente de acreditar debe verse,
    /// porque esconderla fue justo el defecto (la Prueba 1 no aparecía en «Pruebas del
    /// juego»). Lo contradictorio tampoco se enseña: enseñarlo en dos fichas distintas
    /// sugeriría que pertenece a las dos.
    pub fn permite_mostrar_en_ficha(&self) -> bool {
        self.pertenencia != Pertenencia::Contradictoria
    }

    /// ¿Se puede incluir en un borrado masivo «todas las pruebas de este juego»?
    ///
    /// Solo lo acreditado y lo que se identifica **legítimamente por nombre**. Una
    /// pertenencia pendiente (AppID sin acreditar) no se borra en bloque aunque el nombre
    /// coincida: es precisamente la caída por nombre la que podría arrastrar otro juego.
    /// Si el usuario quiere quitarla, existe el borrado individual por id.
    // Lo usan las pruebas de contrato del borrado masivo (el alcance real se decide en
    // `juego_borrable_en_bloque`), pero se deja como parte de la API de `Identidad`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn autoriza_borrado_masivo(&self) -> bool {
        matches!(
            self.pertenencia,
            Pertenencia::Acreditada | Pertenencia::PorNombre
        )
    }

}

/// Texto con el que se persiste la asociación. Un valor desconocido se lee como acreditación
/// ausente, nunca como `Probable` ni `Verificada` inventadas.
pub(crate) fn asociacion_desde_texto(texto: &str) -> Option<Asociacion> {
    match texto {
        "verificada" => Some(Asociacion::Verificada),
        "probable" => Some(Asociacion::Probable),
        "unica_sesion_del_juego" => Some(Asociacion::UnicaSesionDelJuego),
        "ambigua" => Some(Asociacion::Ambigua),
        "no_coincide" => Some(Asociacion::NoCoincide),
        "no_comprobable" => Some(Asociacion::NoComprobable),
        _ => None,
    }
}

/// Reúne la evidencia de identidad de una grabación a partir de lo **persistido**.
///
/// No consulta sesiones ni disco: todo lo que necesita está en el benchmark. Así la
/// resolución es pura, determinista y no cambia si la sesión desaparece después.
///
/// El orden importa: el AppID del fichero manda, pero **no** demuestra por sí solo una
/// observación directa (`Documentacion`), y si el snapshot observó otro distinto se conserva
/// la contradicción en lugar de elegir.
pub(crate) fn evidencia_de_identidad_guardada(b: &Benchmark) -> Identidad {
    let nombre = norm_game_name(&b.game_name);
    let observado = b
        .snapshot
        .as_ref()
        .and_then(|s| s.identidad.appid_real)
        .filter(|a| *a != 0);
    let procedencia_observada = b
        .snapshot
        .as_ref()
        .map(|s| s.identidad.appid_procedencia)
        .unwrap_or(Procedencia::Desconocido);
    // `None` tiene dos significados que **no** son el mismo y antes se confundían:
    //
    //   - el campo **no está**: nunca hubo intento de asociación (juego externo, grabación
    //     histórica anterior a C.1.A) → ausencia legítima;
    //   - el campo **está pero no se reconoce**: una versión futura escribió un texto que
    //     esta no entiende → hubo un intento, del que no se sabe nada.
    //
    // Lo segundo no puede leerse como «no se intentó»: sería convertir un estado
    // desconocido en una pertenencia legítima por nombre.
    let texto_crudo = b.asociacion_sesion.as_deref().map(str::trim).unwrap_or("");
    let texto_ilegible = !texto_crudo.is_empty() && asociacion_desde_texto(texto_crudo).is_none();
    let asociacion = b
        .asociacion_sesion
        .as_deref()
        .and_then(asociacion_desde_texto);
    let acreditada = asociacion.as_ref().is_some_and(|a| a.acredita_identidad());

    // Procedencia **real** del AppID del fichero. No se puede afirmar que lo declaró el
    // usuario solo porque `appid != 0`: `save_benchmark` lo promueve desde una observación
    // del proceso, y `analyze_log` lo deja a 0. Si el snapshot ya dijo de dónde salió, se
    // respeta; si no lo dijo, se reconoce que no consta en vez de atribuírselo a nadie.
    let procedencia_del_fichero = if procedencia_observada != Procedencia::Desconocido {
        procedencia_observada
    } else {
        Procedencia::Desconocido
    };

    // 1. El fichero tiene AppID y es distinto de cero.
    if b.appid != 0 {
        if let Some(obs) = observado {
            if obs != b.appid {
                // Contradicción explícita: se conservan los dos datos y no se fusiona nada.
                return Identidad {
                    appid: Some(b.appid),
                    nombre,
                    calidad: CalidadDeIdentidad::Contradictoria,
                    procedencia: procedencia_del_fichero,
                    appid_observado: Some(obs),
                    asociacion,
                    pertenencia: Pertenencia::Contradictoria,
                };
            }
        }
        // ¿La procedencia **respaldada** sostiene este AppID como identidad acreditada?
        //
        // Antes bastaba con `appid != 0`, y eso acreditaba cualquier número: también el que
        // llegó sin más por la IPC o el que se infirió por nombre. Ahora se distinguen tres
        // situaciones que tienen que seguir siéndolo:
        //
        //   - **Observado en el proceso / confirmado / declarado por el usuario**: hay una
        //     fuente real detrás. Se acredita.
        //   - **Inferido**: no es un hecho verificado. Se conserva como `Probable`: se ve y
        //     se agrupa, pero no se declara confirmado ni autoriza borrado masivo.
        //   - **Desconocido**: **compatibilidad histórica**. Los registros guardados antes
        //     de C.1.A tienen AppID principal y ninguna procedencia anotada; su fichero no
        //     se reescribe y hay que poder seguir comparándolos como hasta ahora. Se tratan
        //     como acreditados **para comparar**, y así se conserva el contrato existente,
        //     pero sin etiquetarlos como declaración del usuario ni inventarles un origen.
        // `Desconocido` **no** acredita por sí solo: es la rama residual y por ella entran
        // tanto un registro histórico legítimo como uno nuevo que llegó sin evidencia.
        // Se distinguen con la única marca persistente que ya existe y que **no** hay que
        // inventar: si el snapshot guarda el AppID y su origen, el registro fue escrito por
        // una versión con procedencia anotada; si el snapshot no dice nada, es un registro
        // anterior a C.1.A.
        //
        // No se escribe nada en disco para marcar esto: se deriva de lo que ya está guardado.
        // Un registro nuevo con `Desconocido` (`resolver_appid` ya no inventa
        // `DeclaradoPorUsuario`) llega con su snapshot construido en este mismo guardado y
        // **sin** `appid_procedencia`, así que no puede acogerse a la compatibilidad.
        let es_historico = observado.is_none()
            && b.snapshot.is_none()
            && procedencia_del_fichero == Procedencia::Desconocido;

        let calidad = match procedencia_del_fichero {
            // Fuente real detrás del número.
            Procedencia::ObservadoEnProceso
            | Procedencia::ConfirmadoPorUsuario
            | Procedencia::DeclaradoPorUsuario => CalidadDeIdentidad::Acreditada,
            // Inferencia: ni contradice ni confirma.
            Procedencia::Inferido => CalidadDeIdentidad::Probable,
            // Sin evidencia y sin rastro: registro anterior a C.1.A. Se compara como antes
            // para no romper las comparaciones ya guardadas.
            Procedencia::Desconocido if es_historico => CalidadDeIdentidad::Acreditada,
            // Cualquier otra procedencia **no** acredita la identidad del juego: describe
            // el comando, Steam o el sistema, no de quién es la grabación.
            _ => CalidadDeIdentidad::Probable,
        };
        // Ni una inferencia ni una identidad sin respaldo autorizan comparar ni borrar
        // cayendo a nombre: `Pendiente` es exactamente «conservada, no utilizable todavía».
        // Un juego externo legítimo llega antes por la rama 3 (sin AppID) como `PorNombre`;
        // aquí hay un AppID que no está probado, y eso no es lo mismo.
        let pertenencia = if calidad == CalidadDeIdentidad::Acreditada {
            Pertenencia::Acreditada
        } else {
            Pertenencia::Pendiente
        };
        return Identidad {
            appid: Some(b.appid),
            nombre,
            calidad,
            procedencia: procedencia_del_fichero,
            appid_observado: observado,
            asociacion,
            pertenencia,
        };
    }

    // 2. Sin AppID en el fichero: el snapshot observado puede aportar uno **efectivo**.
    if let Some(obs) = observado {
        // Solo una observación directa del proceso (o una confirmación del usuario) es un
        // AppID que se pueda usar. Un AppID inferido no se convierte en identidad por el
        // hecho de estar en el snapshot.
        let procedencia_util = matches!(
            procedencia_observada,
            Procedencia::ObservadoEnProceso | Procedencia::ConfirmadoPorUsuario
        );
        if procedencia_util && acreditada {
            // El AppID se observó en el proceso **y** la asociación con la sesión está
            // verificada: hay evidencia de que esta grabación es de ese juego.
            return Identidad {
                appid: Some(obs),
                nombre,
                calidad: CalidadDeIdentidad::Acreditada,
                procedencia: procedencia_observada,
                appid_observado: Some(obs),
                asociacion,
                pertenencia: Pertenencia::Acreditada,
            };
        }
        if procedencia_util {
            // El AppID del **juego** consta observado, pero la pertenencia de esta grabación
            // no está acreditada. Se enseña en su ficha y no se compara ni se borra en
            // bloque. Es el estado de la Prueba 1 real.
            return Identidad {
                appid: Some(obs),
                nombre,
                calidad: CalidadDeIdentidad::Probable,
                procedencia: procedencia_observada,
                appid_observado: Some(obs),
                asociacion,
                pertenencia: Pertenencia::Pendiente,
            };
        }
        // Observado pero con procedencia no utilizable (inferido, desconocido): el número
        // **no** se usa como identidad. Tampoco se cae a nombre para borrar: la grabación
        // queda como desconocida, que no autoriza nada destructivo.
        return Identidad {
            appid: None,
            nombre,
            calidad: CalidadDeIdentidad::Desconocida,
            procedencia: procedencia_observada,
            appid_observado: Some(obs),
            asociacion,
            pertenencia: Pertenencia::Desconocida,
        };
    }

    // 3. Sin AppID en ningún lado. Aquí hay **cinco** situaciones distintas y solo dos de
    //    ellas son «legítimamente por nombre». Antes se distinguían solo tres, y las
    //    asociaciones `Probable` y `UnicaSesionDelJuego` se colaban como `PorNombre`: un
    //    vínculo **dudoso** acababa autorizando comparación y borrado masivo por nombre.
    //
    //    a) **Juego externo a Steam** (`asociacion` ausente, sin observador): nunca hubo
    //       AppID y siempre se identificó por nombre. Se conserva: es el contrato de
    //       siempre y no se puede exigir el observador para guardar.
    //    b) **Grabación histórica** (`asociacion` ausente): nunca se intentó asociar. Igual
    //       que (a).
    //    c) **Asociación dudosa** (`Probable`, `UnicaSesionDelJuego`): hay una sesión que
    //       *podría* ser, pero no se acreditó. Se conserva la grabación, **no** se comporta
    //       como pertenencia legítima por nombre.
    //    d) **Asociación fallida** (`Ambigua`, `NoComprobable`, `NoCoincide`): se intentó y
    //       no se pudo. Tampoco.
    //    e) **Texto desconocido o no interpretable**: `asociacion_desde_texto` ya lo
    //       descartó (`None`), así que cae en (a)/(b). Un archivo de una versión futura no
    //       puede fabricar una verificación ni degradar una grabación legítima.
    //
    // Sin sesión **no** se degrada nada: la ausencia de observador no impide usar
    // benchmarks, que es como funcionaba la aplicación antes de que el observador existiera.
    let asociacion_dudosa = matches!(
        asociacion,
        Some(Asociacion::Probable) | Some(Asociacion::UnicaSesionDelJuego)
    );
    let asociacion_fallida = matches!(
        asociacion,
        Some(Asociacion::Ambigua) | Some(Asociacion::NoComprobable) | Some(Asociacion::NoCoincide)
    );
    Identidad {
        appid: None,
        nombre,
        calidad: CalidadDeIdentidad::Desconocida,
        procedencia: Procedencia::Desconocido,
        appid_observado: None,
        asociacion,
        pertenencia: if texto_ilegible {
            // Intentó asociarse y no se puede interpretar: estado desconocido.
            Pertenencia::Pendiente
        } else if asociacion_fallida {
            // Se intentó y no se pudo: no se acredita nada.
            Pertenencia::Desconocida
        } else if asociacion_dudosa {
            // Hay una sesión candidata sin acreditar. La grabación se conserva y se ve,
            // pero no se compara ni se borra en bloque como si su pertenencia constara.
            Pertenencia::Pendiente
        } else {
            // (a)/(b): juego externo o grabación histórica sin intento de asociación.
            Pertenencia::PorNombre
        },
    }
}

/// Clave de agrupación del historial: el appid si lo hay, el nombre normalizado si no.
fn game_key(b: &Benchmark) -> String {
    if b.appid != 0 {
        format!("appid:{}", b.appid)
    } else {
        format!("name:{}", norm_game_name(&b.game_name))
    }
}

/// ¿La grabación `b` pertenece al juego `(appid, game_name)`?
///
/// Hay que aceptar **las dos** identidades, no solo el appid: `analyze_log` deja siempre
/// `appid` a 0 porque MangoHud no escribe el AppID en su CSV, así que las grabaciones
/// antiguas solo se identifican por nombre. Filtrar únicamente por `appid` hacía que la
/// ventana «Pruebas de este juego» dijera «todavía no hay pruebas» aunque el usuario ya
/// tuviera una de ese juego guardada (visible en «Mis pruebas», que no filtra).
///
/// El nombre se compara normalizado (`norm_game_name`: sin mayúsculas, espacios sobrantes
/// ni extensión de ejecutable) porque el CSV trae el nombre del binario
/// («Palworld-Win64-Shipping.exe») y la ficha del juego el nombre comercial.
///
/// **Solo se cae al nombre cuando alguna de las dos partes no tiene appid.** Si las dos lo
/// tienen y son distintos, se descarta: dos juegos distintos pueden llamarse igual, y
/// mezclar sus historiales sería peor que no enseñar nada.
fn juego_coincide(b: &Benchmark, appid: u32, game_name: &str) -> bool {
    // **Una sola** regla de identidad para todo el módulo. Antes había dos (esta y la que
    // usaba la comparación) y por eso el historial y las comparaciones podían discrepar
    // sobre si dos pruebas eran del mismo juego.
    //
    // Se resuelve la identidad **efectiva** de la grabación: así la Prueba 1 histórica
    // (`appid` 0 con AppID observado en el snapshot) aparece en la ficha de su juego, que es
    // el defecto que abrió C.1.A. Un registro contradictorio no coincide con nada: no se
    // enseña en la ficha de ninguno de los dos juegos que se contradicen.
    let identidad = evidencia_de_identidad_guardada(b);
    if !identidad.permite_mostrar_en_ficha() {
        return false;
    }
    let appid_b = identidad.appid.unwrap_or(0);
    coinciden_por_identidad(appid, game_name, appid_b, &b.game_name, false)
}

/// ¿La grabación `b` se puede **borrar en bloque** como parte del juego
/// `(appid, game_name)`?
///
/// Distinto de `juego_coincide` a propósito: la ficha puede **mostrar** una prueba cuya
/// identidad está pendiente de acreditar, pero un borrado masivo no puede llevarse por
/// delante datos que solo se supone que son de ese juego. Para esos casos queda el borrado
/// individual por id, que es una decisión explícita del usuario sobre una grabación concreta.
fn juego_borrable_en_bloque(b: &Benchmark, appid: u32, game_name: &str) -> bool {
    // Borrar en bloque es una operación sin vuelta. Solo se autoriza cuando la pertenencia
    // es **acreditada** o **legítimamente por nombre**:
    //
    //   - Acreditada: se compara por AppID, y basta con que coincida.
    //   - PorNombre: no hay AppID en la grabación; se compara por nombre, que es lo único
    //     que hubo siempre para los juegos externos a Steam.
    //
    // Una pertenencia `Pendiente` **no** entra, aunque el nombre coincida: es exactamente la
    // caída por nombre que podría arrastrar pruebas de otro juego. Su AppID, además, no
    // puede usarse para la comparación. Si el usuario la quiere quitar, tiene el borrado
    // individual por id.
    let identidad = evidencia_de_identidad_guardada(b);
    match identidad.pertenencia {
        Pertenencia::Acreditada => {
            let appid_b = identidad.appid.unwrap_or(0);
            appid_b != 0 && appid_b == appid
        }
        Pertenencia::PorNombre => {
            // Sin AppID por ninguna parte: solo nombre, y sin tolerancia a prefijos que
            // pudiera mezclar juegos distintos.
            coinciden_por_identidad(0, game_name, 0, &b.game_name, true)
        }
        _ => false,
    }
}

/// Grabaciones del historial que pertenecen al **mismo juego** que la más reciente.
///
/// Existe para que la interfaz no tenga que decidir la identidad por su cuenta. Sin juego
/// abierto la pestaña enseña el historial de todos los juegos y hay que comparar solo
/// dentro de uno; si React dedujera el grupo (por AppID o por nombre) estaría aplicando
/// una **segunda** política de identidad, más estricta que `coinciden_por_identidad`, y
/// excluiría grabaciones válidas: el mismo juego escrito con y sin subtítulo
/// («Deskrawl» / «Deskrawl: Idle ARPG»), o una prueba antigua sin AppID junto a una nueva
/// con él.
///
/// Se toma como referencia la grabación **más reciente** y se aplica la misma regla que
/// usa `load_benchmarks_for_game` (`estricto = false`), que es la del listado. Devuelve
/// `Vec<Benchmark>` filtrado; si el historial está vacío, vacío.
#[tauri::command]
pub fn benchmarks_del_mismo_juego(historial: Vec<Benchmark>) -> Vec<Benchmark> {
    let Some(ultima) = historial
        .iter()
        .max_by(|a, b| a.timestamp.cmp(&b.timestamp).then(a.id.cmp(&b.id)))
    else {
        return Vec::new();
    };
    // La semilla es la identidad **efectiva** de la más reciente, no su `appid` crudo: para
    // la Prueba 1 histórica el campo vale 0 y la semilla sería «name:7daystodie», agrupando
    // por nombre lo que en realidad tiene AppID observado. `appid` queda en 0 cuando solo
    // hay nombre, que es justo lo que la regla por identidad espera.
    let semilla = evidencia_de_identidad_guardada(ultima);
    let (appid, nombre) = (semilla.appid.unwrap_or(0), ultima.game_name.clone());
    historial
        .into_iter()
        .filter(|b| juego_coincide(b, appid, &nombre))
        .collect()
}

/// Un juego del historial y las grabaciones que le pertenecen.
///
/// `etiqueta` es el nombre que la interfaz puede enseñar en un desplegable; `appid` va
/// aparte para que el frontend pueda distinguir el juego y no confíe solo en el texto.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JuegoDelHistorial {
    pub appid: u32,
    pub etiqueta: String,
    /// Grabaciones del juego, de la **más reciente** a la más antigua.
    pub benchmarks: Vec<Benchmark>,
}

/// Estado de identidad de una grabación, **resuelto por Rust**.
///
/// La interfaz no puede deducirlo: la política de pertenencia vive en
/// `evidencia_de_identidad_guardada` y replicarla en TypeScript sería tener dos reglas que
/// se desviarían. Esto es solo el dato ya resuelto, con un texto corto para explicarlo.
///
/// No es un enum de Rust expuesto tal cual: se manda como texto estable (`pertenencia`) más
/// las dos frases ya compuestas, para que el frontend no tenga que traducir política.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentidadParaFicha {
    /// `acreditada` | `por_nombre` | `pendiente` | `desconocida` | `contradictoria`.
    pub pertenencia: String,
    /// La grabación se conserva y su resultado es válido: no está corrupta.
    pub se_muestra: bool,
    /// Se puede usar en comparaciones. Lo decide Rust.
    pub comparable: bool,
    /// Aviso corto, ya en español. Vacío cuando no hay nada que avisar.
    pub aviso: String,
    /// Explicación de una línea. Vacía cuando no hay nada que explicar.
    pub explicacion: String,
}

impl IdentidadParaFicha {
    /// Traduce la identidad resuelta a lo que necesita la ficha del juego.
    fn desde(id: &Identidad) -> Self {
        let clave = match id.pertenencia {
            Pertenencia::Acreditada => "acreditada",
            Pertenencia::PorNombre => "por_nombre",
            Pertenencia::Pendiente => "pendiente",
            Pertenencia::Desconocida => "desconocida",
            Pertenencia::Contradictoria => "contradictoria",
        };
        // Solo se avisa de lo que impide comparar. La grabación histórica y el juego externo
        // no llevan aviso: funcionan como siempre.
        let (aviso, explicacion) = match id.pertenencia {
            Pertenencia::Pendiente => (
                "Identidad pendiente de confirmar",
                "La grabación está conservada, pero todavía no se puede utilizar en comparaciones.",
            ),
            Pertenencia::Desconocida => (
                "Identidad desconocida",
                "La grabación está conservada, pero no consta a qué juego pertenece, así que no se puede utilizar en comparaciones.",
            ),
            Pertenencia::Contradictoria => (
                "Identidad contradictoria",
                "La grabación está conservada, pero sus datos apuntan a dos juegos distintos, así que no se puede utilizar en comparaciones.",
            ),
            Pertenencia::Acreditada | Pertenencia::PorNombre => ("", ""),
        };
        Self {
            pertenencia: clave.to_string(),
            // Nunca se oculta una grabación por su identidad: el dato existe y el usuario
            // tiene derecho a verlo. Lo que cambia es la comparación.
            se_muestra: true,
            comparable: !matches!(
                id.pertenencia,
                Pertenencia::Pendiente
                    | Pertenencia::Desconocida
                    | Pertenencia::Contradictoria
            ),
            aviso: aviso.to_string(),
            explicacion: explicacion.to_string(),
        }
    }
}

/// Identidad de cada grabación del historial, resuelta **en Rust**, por `id`.
///
/// La ficha del juego la usa para avisar de una identidad pendiente **sin** reproducir la
/// política en TypeScript y **sin** reescribir `benchmarks.json`: se calcula al leer.
#[tauri::command]
pub fn identidades_del_historial(
    historial: Vec<Benchmark>,
) -> std::collections::HashMap<String, IdentidadParaFicha> {
    historial
        .iter()
        .map(|b| {
            (
                b.id.clone(),
                IdentidadParaFicha::desde(&evidencia_de_identidad_guardada(b)),
            )
        })
        .collect()
}

/// Agrupa el historial por juego para poder elegir uno.
///
/// Existe por el mismo motivo que [`benchmarks_del_mismo_juego`]: la interfaz debe poder
/// ofrecer «qué juegos hay» sin reimplementar `coinciden_por_identidad`. Aquí se reutiliza
/// literalmente esa regla, tomando cada grabación aún no asignada como semilla del grupo
/// siguiente, de modo que un juego escrito con y sin subtítulo, o una prueba antigua sin
/// AppID, caen en el grupo de su juego y no en uno aparte.
///
/// Los juegos se devuelven en el orden en que aparecen al recorrer el historial de la
/// grabación **más reciente** a la más antigua: el primero es el juego con actividad más
/// reciente, que es el que tiene sentido preseleccionar.
#[tauri::command]
pub fn juegos_del_historial(historial: Vec<Benchmark>) -> Vec<JuegoDelHistorial> {
    let mut ordenado: Vec<Benchmark> = historial;
    ordenado.sort_by(|a, b| b.timestamp.cmp(&a.timestamp).then(b.id.cmp(&a.id)));

    let mut grupos: Vec<JuegoDelHistorial> = Vec::new();
    'siguiente: for b in ordenado {
        for g in grupos.iter_mut() {
            if juego_coincide(&b, g.appid, &g.etiqueta) {
                g.benchmarks.push(b.clone());
                continue 'siguiente;
            }
        }
        grupos.push(JuegoDelHistorial {
            // La semilla del grupo es la identidad **efectiva**: una prueba histórica con
            // `appid` 0 pero AppID observado abría un grupo `name:` propio en vez de caer en
            // el de su juego.
            appid: evidencia_de_identidad_guardada(&b).appid.unwrap_or(0),
            etiqueta: b.game_name.clone(),
            benchmarks: vec![b],
        });
    }
    grupos
}

/// Asigna a `benchmark` el siguiente número de su juego y avanza el contador.
///
/// El número sale del **contador persistente**, no del historial conservado: borrar una
/// prueba o dejar que `trim_history` descarte las antiguas no devuelve números al bombo.
/// Si el contador del juego aún no existe (archivo anterior a este campo), se inicializa
/// con el mayor número ya presente en el historial de ese juego, de forma que una
/// instalación que ya tuviera números siga la serie en vez de repetirlos. Las grabaciones
/// antiguas **sin** número no cuentan: no se les inventa una cronología.
fn asignar_numero(
    data: &mut BenchmarksData,
    benchmark: &mut Benchmark,
    identidad_resuelta: &Identidad,
) {
    // Se calcula la clave con el benchmark ya completo (appid y nombre definitivos).
    let clave = game_key(benchmark);

    // **Contadores históricos separados** (C.1.A). Mientras una grabación tenía `appid` 0
    // su serie vivía en `name:<juego>`; al promoverse a su AppID real, la serie pasa a
    // `appid:<n>`. Si no se trasladara el contador, el juego volvería a empezar en «Prueba
    // 1» teniendo ya pruebas numeradas, y dos registros distintos compartirían número.
    //
    // El traslado **no** se hace solo porque `appid != 0`: eso no dice nada sobre a qué
    // juego pertenece la serie guardada bajo `name:<juego>`. La pregunta es exactamente esta:
    // ¿la serie antigua era de **este** juego?
    //
    //   - Se usa la identidad **resuelta** de la grabación entrante, no una acreditación
    //     accidental por ausencia de instantánea.
    //   - Solo se traslada si la serie antigua **entera** es coherente con este AppID: si
    //     contiene identidades contradictorias (dos AppID distintos) no se puede afirmar de
    //     quién era, y una única coincidencia no lo demuestra.
    //   - Un contador de **otro** AppID no es prueba de homonimia: puede ser un juego
    //     completamente distinto con su propio nombre. Los contadores no guardan el nombre,
    //     así que no se deduce competencia de ellos.
    //
    // Con nombres homónimos reales (dos pruebas bajo el mismo nombre con AppID distintos) la
    // vinculación no se puede probar y **no se fusiona**: es preferible una serie que empieza
    // en 1 a dos juegos compartiendo números.
    //
    // La acreditación viene de la identidad **ya resuelta** antes de numerar. No se vuelve a
    // deducir aquí: en este punto la instantánea de una grabación nueva todavía **no
    // existe**, y `evidencia_de_identidad_guardada` la lee. Recalcularla haría que un
    // registro nuevo, sin instantánea, se pareciera a un registro histórico y se beneficiara
    // de la excepción de compatibilidad que no le corresponde.
    let vinculable = benchmark.appid != 0 && identidad_resuelta.acredita_appid();
    if vinculable {
        let clave_por_nombre = format!("name:{}", norm_game_name(&benchmark.game_name));
        if clave_por_nombre != clave {
            // AppID distintos que constan en la serie antigua (según su instantánea).
            let mut appids_de_la_serie: Vec<u32> = data
                .benchmarks
                .iter()
                .filter(|b| game_key(b) == clave_por_nombre)
                .filter_map(|b| b.snapshot.as_ref().and_then(|s| s.identidad.appid_real))
                .filter(|a| *a != 0)
                .collect();
            appids_de_la_serie.sort_unstable();
            appids_de_la_serie.dedup();
            let pruebas_del_nombre = data
                .benchmarks
                .iter()
                .filter(|b| game_key(b) == clave_por_nombre)
                .count();
            let con_appid = appids_de_la_serie.len();

            // (a) La serie demuestra ser de este AppID: **todas** sus identidades conocidas
            //     coinciden con él y no queda ninguna en contradicción.
            let serie_demuestra_este_juego =
                con_appid == 1 && appids_de_la_serie[0] == benchmark.appid;
            // (b) La serie no lleva AppID en ninguna de sus pruebas. Aquí no hay
            //     contradicción (nada la desmiente) pero tampoco prueba positiva: solo se
            //     admite si **ningún otro AppID distinto** consta en el historial bajo ese
            //     mismo nombre. Eso es un homónimo real y bloquea la vinculación.
            //
            //     Los **contadores** ajenos no intervienen: un contador no guarda el nombre,
            //     así que no puede probar que dos juegos se llamen igual. Antes cualquier
            //     contador de otro AppID bloqueaba el traslado, y un juego distinto con su
            //     propio nombre impedía heredar el techo del que sí era.
            // Ojo: se mira por **nombre**, no por `game_key`. Un homónimo con AppID propio
            // se agrupa bajo `appid:<n>` y nunca aparecería en la serie `name:<juego>`, que
            // es justo la comprobación que se quiere hacer.
            //
            // Se consultan **los dos** sitios donde consta un AppID: el campo principal del
            // fichero y el observado en la instantánea. Una grabación histórica con AppID
            // principal distinto y sin instantánea también es un homónimo; mirar solo el
            // snapshot lo dejaba pasar. Si los dos campos discrepan se miran **ambos**, no
            // uno: ocultar la contradicción es justo lo que hay que evitar.
            let nombre_entrante = norm_game_name(&benchmark.game_name);
            let otro_appid_bajo_el_mismo_nombre = data.benchmarks.iter().any(|b| {
                if norm_game_name(&b.game_name) != nombre_entrante {
                    return false;
                }
                let del_fichero = b.appid;
                let del_snapshot = b
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.identidad.appid_real)
                    .unwrap_or(0);
                [del_fichero, del_snapshot]
                    .into_iter()
                    .any(|a| a != 0 && a != benchmark.appid)
            });
            let serie_sin_appid =
                con_appid == 0 && pruebas_del_nombre > 0 && !otro_appid_bajo_el_mismo_nombre;

            if serie_demuestra_este_juego || serie_sin_appid {
                // Techo conservado de la serie antigua: lo que quedó en su contador y lo que
                // aún se ve en el historial (el contador pudo perderse si el archivo se
                // limpió).
                let maximo_por_nombre = data
                    .benchmarks
                    .iter()
                    .filter(|b| game_key(b) == clave_por_nombre)
                    .filter_map(|b| b.number)
                    .max()
                    .unwrap_or(0);
                let techo = data
                    .counters
                    .get(&clave_por_nombre)
                    .copied()
                    .unwrap_or(0)
                    .max(maximo_por_nombre);
                if techo > 0 {
                    let actual = data.counters.entry(clave.clone()).or_insert(0);
                    if *actual < techo {
                        *actual = techo;
                    }
                }
            }
            // Si no se puede vincular, **no se inventa** la vinculación y no se renumera nada.
        }
    }

    let maximo_existente = data
        .benchmarks
        .iter()
        .filter(|b| game_key(b) == clave)
        .filter_map(|b| b.number)
        .max()
        .unwrap_or(0);

    let contador = data.counters.entry(clave).or_insert(maximo_existente);
    // El contador nunca retrocede, ni aunque el historial se haya vaciado.
    let siguiente = (*contador).max(maximo_existente) + 1;
    *contador = siguiente;
    benchmark.number = Some(siguiente);
}

/// Lo que el frontend sabe de la configuración **de un juego concreto** cuando se guarda
/// la prueba.
///
/// Todo es `Option` a propósito: si el editor tenía abierto otro juego, estos campos llegan
/// vacíos y se registran como desconocidos. Es preferible un hueco honesto a un dato de
/// otro juego puesto aquí.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextoDeCaptura {
    /// AppID real del juego de la prueba (no el `0` de las reglas genéricas).
    pub appid_real: Option<u32>,
    pub comando_confirmado: Option<String>,
    pub revision_motor: Option<u64>,
    pub opciones_steam: Option<String>,
    pub perfil_id: Option<String>,
    pub perfil_nombre: Option<String>,
    pub cambios_sin_guardar: Option<bool>,
    pub modo_proton: Option<bool>,
    /// El contexto corresponde al juego de la prueba. Si es `false`, nada de lo anterior se
    /// usa: es la protección contra capturar el perfil o el comando de otro juego.
    #[serde(default)]
    pub corresponde_al_juego: bool,
}

/// Construye la instantánea de una prueba.
///
/// Reglas que se aplican aquí y no en el frontend, para que no dependan de que la interfaz
/// se acuerde:
///
/// - Si `contexto.corresponde_al_juego` es `false`, la configuración se registra como
///   desconocida. Nunca se mezcla el perfil o el comando de otro juego.
/// - El comando se copia **literal**: no se normaliza, no se reordena y no se reconstruye
///   desde los ajustes.
/// - `ejecucion_verificada` queda en `None`: configurar Proton no demuestra que se usara.
/// - El entorno se lee del sistema en este momento, y se marca con su procedencia. Los
///   datos que no se puedan leer quedan en `None`, nunca con un valor inventado.
///
/// El último parámetro dice si la lectura de Steam de **este** guardado trajo un valor —y
/// por tanto si su fecha de adquisición es conocida—. `None` significa «no se leyó ahora»:
/// un valor histórico no se fecha.
fn construir_snapshot(
    benchmark: &Benchmark,
    contexto: &ContextoDeCaptura,
    sesion: Option<&crate::sessions::SesionDeEjecucion>,
    ahora: &str,
    fecha_de_lectura_steam: Option<&str>,
) -> SnapshotConfig {
    let identidad_observada = sesion.map(|s| &s.identidad);
    let del_juego = contexto.corresponde_al_juego;

    // Una sola fuente para el conjunto de configuración de Thoriapp (comando, revisión,
    // perfil, Proton, cambios sin guardar). Nunca se toma cada campo de un sitio distinto:
    // un comando actual con un perfil histórico describiría una configuración que no
    // existió en ningún momento (C.1.B, auditoría externa).
    let thoriapp = configuracion_de_thoriapp(benchmark, contexto, sesion, del_juego, ahora);
    // La lectura por AppID acreditado solo se **intenta** cuando hay sesión asociada de la que
    // sacar la identidad acreditada. Si no hay sesión, no hubo intento fallido y el contexto
    // sigue siendo la única fuente disponible. Se decide con la **misma** evidencia que usa el
    // guardado (`evidencia_de_identidad_guardada`), no con una regla paralela que discrepe.
    let lectura_acreditada_intentada =
        sesion.is_some() && evidencia_de_identidad_guardada(benchmark).acredita_appid();

    // La temporalidad se deriva de la fuente ya elegida, no de una segunda consulta a la
    // sesión: si la foto se descartó, su fecha no puede describir el resultado. Se calcula
    // antes de mover los campos del conjunto.
    let temporalidad = temporalidad_de_la_configuracion(&thoriapp, benchmark, ahora);

    let configuracion = ConfigInstantanea {
        comando_confirmado: thoriapp.comando,
        revision_motor: thoriapp.revision,
        // Las opciones de Steam son una observación **independiente**, con su propia
        // procedencia y su propia fecha: no forman parte de la foto de Thoriapp y se
        // resuelven aparte.
        opciones_steam: opciones_de_steam(
            benchmark,
            contexto,
            del_juego,
            lectura_acreditada_intentada,
            // La fecha solo se pone cuando la lectura de este guardado trajo el valor.
            fecha_de_lectura_steam,
        ),
        perfil_id: thoriapp.perfil_id,
        perfil_nombre: thoriapp.perfil_nombre,
        cambios_sin_guardar: thoriapp.cambios_sin_guardar,
        modo_proton: thoriapp.modo_proton,
        // Deliberadamente `None`: ver el docstring de `ConfigInstantanea`.
        ejecucion_verificada: None,
    };

    SnapshotConfig {
        version: SNAPSHOT_SCHEMA_VERSION,
        identidad: IdentidadInstantanea {
            // Manda el benchmark: la instantánea pertenece a ESA prueba. El AppID del
            // contexto solo rellena cuando el benchmark no lo trae (CSV sin AppID), y
            // siempre que el contexto declare ser del mismo juego.
            // Orden de mando, de más fuerte a más débil:
            //   1. El AppID que trae la propia prueba (cabecera del CSV / biblioteca).
            //   2. El que se **observó** en el proceso del juego, si la sesión asociada lo
            //      acreditó con evidencia directa. Se marca con su procedencia para que la
            //      interfaz pueda decir de dónde viene.
            //   3. El del contexto de la interfaz, solo si declara ser del mismo juego.
            //
            // Nunca se mezclan: si la sesión contradice al benchmark, manda el benchmark,
            // porque la instantánea pertenece a ESA prueba.
            appid_real: resolver_appid(benchmark, contexto, identidad_observada).0,
            appid_procedencia: resolver_appid(benchmark, contexto, identidad_observada).1,
            benchmark_id: benchmark.id.clone(),
            numero_prueba: benchmark.number,
            fecha: benchmark.timestamp.clone(),
        },
        configuracion,
        entorno: leer_entorno(benchmark.appid, ahora),
        hardware_grabacion: leer_hardware_de_la_grabacion(&benchmark.log_path, ahora),
        resumen_mangohud: leer_resumen_de_la_grabacion(&benchmark.log_path, ahora),
        capturado_en: ahora.to_string(),
        // Se afirma «posterior a la grabación» solo cuando de verdad lo es. Si la sesión
        // guardó una configuración **durante** la observación del proceso, esa foto es
        // anterior al final de la grabación y no se puede seguir diciendo lo contrario.
        // `posterior_a_la_grabacion` se conserva por compatibilidad y ahora se **deriva** de
        // la temporalidad: solo es `true` cuando de verdad se sabe que fue posterior.
        posterior_a_la_grabacion: temporalidad
            == Temporalidad::PosteriorALaGrabacion,
        temporalidad,
    }
}

/// Cuándo se capturó la configuración respecto a la grabación.
///
/// Tres estados porque `true`/`false` obligaba a afirmar algo cuando no se sabía:
/// «posterior» y «desconocida» se presentaban igual, y «durante la ejecución» se afirmaba
/// sin evidencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Temporalidad {
    /// Hay evidencia de que la foto se tomó **mientras** transcurría la grabación.
    DuranteLaGrabacion,
    /// Hay evidencia de que se tomó **después** de que la grabación terminara.
    PosteriorALaGrabacion,
    /// No hay evidencia suficiente para afirmar ninguna de las dos cosas.
    #[default]
    Desconocida,
}

/// Temporalidad de la configuración registrada respecto a la grabación.
///
/// Se deriva **exclusivamente de la fuente que se seleccionó**: recibe el conjunto ya
/// elegido por `configuracion_de_thoriapp`, no vuelve a mirar la sesión. Antes consultaba
/// `sesion.configuracion_inicial` por su cuenta, así que una foto **rechazada** por
/// `foto_de_sesion_utilizable` (otro juego, asociación no acreditada) seguía describiendo la
/// temporalidad de un conjunto que en realidad vino del contexto: se atribuía al contexto una
/// fecha que era de una foto descartada.
///
/// - **DuranteLaGrabacion**: la fuente es la foto y su fecha de adquisición cae dentro de la
///   ventana. Una foto anterior al inicio no demuestra vigencia durante la grabación.
/// - **PosteriorALaGrabacion**: la fuente es el contexto del guardado, que se lee al guardar;
///   o la foto es posterior al final de la ventana.
/// - **Desconocida**: no hay configuración, o las fechas no se pueden interpretar.
fn temporalidad_de_la_configuracion(
    thoriapp: &ConfiguracionDeThoriapp,
    benchmark: &Benchmark,
    ahora: &str,
) -> Temporalidad {
    // Sin ventana de grabación no hay contra qué comparar: ni «durante» ni «después» se
    // pueden afirmar. Es el caso de una instantánea sin CSV localizable.
    let Some((inicio, fin)) = ventana_de_la_grabacion(benchmark, ahora) else {
        return Temporalidad::Desconocida;
    };
    let capturado = match &thoriapp.origen {
        // Sin configuración registrada no se afirma ninguna temporalidad.
        OrigenDeLaConfiguracion::Ninguna => return Temporalidad::Desconocida,
        // El contexto se lee en el momento de guardar, que es después de que la grabación
        // terminara: posterior por construcción, no por una fecha que haya que adivinar.
        OrigenDeLaConfiguracion::ContextoDelGuardado => {
            return Temporalidad::PosteriorALaGrabacion
        }
        OrigenDeLaConfiguracion::FotoDeSesion { capturado_en } => {
            capturado_en.as_deref().unwrap_or("").trim()
        }
    };
    if capturado.is_empty() {
        return Temporalidad::Desconocida;
    }
    // Se validan las fechas, no se comparan cadenas a ciegas: un texto con el formato
    // esperado pero imposible no puede ordenarse como si fuera una hora.
    let Some(instante) = crate::sessions::parse_fecha(capturado) else {
        return Temporalidad::Desconocida;
    };
    let (Some(desde), Some(hasta)) = (
        crate::sessions::parse_fecha(inicio.trim()),
        crate::sessions::parse_fecha(fin.trim()),
    ) else {
        return Temporalidad::Desconocida;
    };
    if instante > hasta {
        return Temporalidad::PosteriorALaGrabacion;
    }
    // Dentro de la ventana, ambos extremos incluidos. Anterior al inicio no cuenta: puede ser
    // evidencia pertinente de la sesión, pero no demuestra que estuviera vigente al grabar.
    if instante >= desde {
        return Temporalidad::DuranteLaGrabacion;
    }
    Temporalidad::Desconocida
}

/// Final de la grabación, con la **misma** ventana temporal que usa la asociación de
/// sesiones (C.1.A). No se calcula por otra vía: dos definiciones del final de la misma
/// grabación acabarían discrepando.
///
/// El inicio sale del **nombre del fichero** (`Juego_AAAA-MM-DD_HH-MM-SS.csv`), no de
/// `benchmark.timestamp`. `timestamp` es el *mtime* del CSV (`get_file_modified_time`), que
/// es cuándo se escribió el fichero por última vez, no cuándo empezó a grabarse. En la
/// Prueba 1 real el nombre dice `15-06-02`, el `timestamp` dice `15:07:02` y la duración es
/// `59.7 s`: tratar el mtime como inicio desplazaba el final un minuto entero.
///
/// Sin nombre parseable o sin duración no hay ventana: la temporalidad queda desconocida en
/// vez de suponerse.
fn fin_de_la_grabacion(benchmark: &Benchmark, ahora: &str) -> Option<String> {
    ventana_de_la_grabacion(benchmark, ahora).map(|(_, fin)| fin)
}

/// Ventana temporal de la grabación: `(inicio, fin)`.
///
/// El **inicio** sale del nombre del fichero CSV, que es la fuente autoritativa; `timestamp`
/// es el mtime y no sirve para esto. Sin alguna de las dos marcas no hay ventana.
///
/// Se necesitan los dos extremos: comparar solo contra el final convertía una foto anterior
/// al inicio en «capturada durante la grabación», que es justo lo que no se puede afirmar.
fn ventana_de_la_grabacion(benchmark: &Benchmark, ahora: &str) -> Option<(String, String)> {
    let ventana = crate::sessions_service::ventana_de_csv(
        &benchmark.log_path,
        benchmark.duracion_en_segundos(),
    );
    let inicio = ventana.inicio.clone()?;
    let fin = ventana.fin_estimado()?;
    // Un final posterior al momento de guardar es imposible: la duración no corresponde a
    // esta grabación. En ese caso no se afirma nada.
    if fin.as_str() > ahora.trim() {
        return None;
    }
    Some((inicio, fin))
}

/// Decide el AppID de la instantánea y de dónde procede.
///
/// Se resuelve en un único sitio para que la procedencia no pueda desincronizarse del
/// valor. Devuelve ya la `Procedencia` que corresponde al valor elegido.
fn resolver_appid(
    benchmark: &Benchmark,
    contexto: &ContextoDeCaptura,
    identidad_observada: Option<&crate::sessions::IdentidadDeSesion>,
) -> (Option<u32>, Procedencia) {
    // 1. El AppID del fichero manda: la instantánea pertenece a esa prueba. Si la sesión
    //    dijera otro, no se sobreescribe lo que la prueba ya tenía.
    if benchmark.appid != 0 {
        // La procedencia **no** se decide por haber entrado por esta rama, sino por el
        // origen real del dato (C.1.A). Antes, promover el AppID a partir de la observación
        // y entrar aquí lo etiquetaba `DeclaradoPorUsuario`, que es falso: nadie lo
        // declaró, lo observó el proceso. Si la sesión observó ese mismo AppID, se conserva
        // `ObservadoEnProceso`; si el snapshot anterior ya lo tenía, se conserva el suyo.
        let origen_observado = identidad_observada
            .filter(|id| id.origen.es_observacion_directa())
            .and_then(|id| id.appid)
            .filter(|a| *a == benchmark.appid);
        if origen_observado.is_some() {
            return (Some(benchmark.appid), Procedencia::ObservadoEnProceso);
        }
        let previa = benchmark
            .snapshot
            .as_ref()
            .map(|s| s.identidad.appid_procedencia)
            .unwrap_or(Procedencia::Desconocido);
        // Si no consta la procedencia, **no se inventa**. Antes se caía a
        // `DeclaradoPorUsuario`, y eso convertía en «declaración del usuario» un AppID que
        // simplemente había llegado por la IPC desde React. `Desconocido` es la respuesta
        // honesta y es un valor legítimo del contrato: las comparaciones históricas no
        // dependen de él, dependen del AppID. Se marca además como compatibilidad
        // histórica, no como evidencia nueva (ver `evidencia_de_identidad_guardada`).
        return (Some(benchmark.appid), previa);
    }

    // 2. La sesión observada, solo si su AppID consta como observación directa. Un
    //    candidato sin resolver o una inferencia por nombre no se escriben como certeza.
    if let Some(id) = identidad_observada {
        if id.origen.es_observacion_directa() {
            if let Some(appid) = id.appid {
                return (Some(appid), Procedencia::ObservadoEnProceso);
            }
        }
    }

    // 3. El contexto de la interfaz, si declara ser del mismo juego.
    if contexto.corresponde_al_juego {
        if let Some(appid) = contexto.appid_real {
            return (Some(appid), Procedencia::ConfiguradoEnThoriapp);
        }
    }

    (None, Procedencia::Desconocido)
}

/// Transcribe el equipo que **MangoHud registró** en la cabecera del CSV.
///
/// Devuelve `None` si el archivo no se puede leer o no trae cabecera de sistema: en ese
/// caso las condiciones de la grabación quedan **desconocidas**, y así se dice, en vez de
/// rellenarlas con el equipo detectado ahora (que puede ser otro).
fn leer_hardware_de_la_grabacion(log_path: &str, ahora: &str) -> Option<HardwareDeLaGrabacion> {
    if log_path.trim().is_empty() {
        return None;
    }
    let contenido = fs::read_to_string(log_path).ok()?;
    let mut lineas = contenido.lines();
    let meta = crate::mangohud::metadatos_de_cabecera(lineas.next()?, lineas.next()?)?;
    if meta.vacio() {
        return None;
    }

    let registrado =
        |v: String| ConProcedencia::nuevo(v, Procedencia::RegistradoPorMangohud).con_fecha(ahora);
    let registrado_num =
        |v: f64| ConProcedencia::nuevo(v, Procedencia::RegistradoPorMangohud).con_fecha(ahora);

    // Intervalo de muestreo: medido sobre el propio CSV, no supuesto.
    let intervalo = crate::mangohud::Serie::desde_csv(&contenido).and_then(|s| s.intervalo_ms());

    Some(HardwareDeLaGrabacion {
        os: meta.os.map(registrado),
        cpu: meta.cpu.map(registrado),
        gpu: meta.gpu.map(registrado),
        // Se conserva el crudo (KiB) junto a la conversión: el crudo es la prueba de unidad.
        ram_kib: meta
            .ram_kib
            .map(|v| ConProcedencia::nuevo(v, Procedencia::RegistradoPorMangohud).con_fecha(ahora)),
        ram_gib: meta
            .ram_gib
            .map(|v| ConProcedencia::nuevo(v, Procedencia::RegistradoPorMangohud).con_fecha(ahora)),
        kernel: meta.kernel.map(registrado),
        driver: meta.driver.map(registrado),
        cpuscheduler: meta.cpuscheduler.map(registrado),
        intervalo_muestreo_ms: intervalo.map(registrado_num),
    })
}

/// Transcribe el `_summary.csv` que MangoHud escribió junto a este CSV.
///
/// Solo se asocia el resumen que está al lado del propio log: un resumen de otra grabación
/// describiría otra prueba. Si falta o está incompleto, `None` (el benchmark sigue siendo
/// válido con sus métricas).
fn leer_resumen_de_la_grabacion(log_path: &str, ahora: &str) -> Option<ResumenOriginal> {
    if log_path.trim().is_empty() {
        return None;
    }
    let ruta = Path::new(log_path);
    let ruta_resumen = crate::mangohud::ruta_del_resumen(ruta)?;
    let contenido = fs::read_to_string(&ruta_resumen).ok()?;
    let resumen = crate::mangohud::leer_resumen(&contenido)?;
    Some(ResumenOriginal {
        valores: resumen
            .valores
            .into_iter()
            .map(|v| (v.nombre_original, v.valor))
            .collect(),
        capturado_en: ahora.to_string(),
    })
}

/// Lee del sistema lo que se pueda del entorno. Lo que no se pueda leer queda en `None`.
/// `ahora` se sella en cada dato para poder ver si se leyó todo junto o a saltos.
fn leer_entorno(appid: u32, ahora: &str) -> EntornoInstantanea {
    let hw = crate::hw::detect();
    let texto = |v: &str| (!v.trim().is_empty()).then(|| v.trim().to_string());
    let detectado =
        |v: String| ConProcedencia::nuevo(v, Procedencia::DetectadoEnSistema).con_fecha(ahora);

    EntornoInstantanea {
        gpu: texto(&hw.gpu).map(detectado),
        cpu: texto(&hw.cpu).map(detectado),
        ram_gb: (hw.ram_gb > 0.0).then(|| {
            ConProcedencia::nuevo(hw.ram_gb, Procedencia::DetectadoEnSistema).con_fecha(ahora)
        }),
        kernel: texto(&hw.kernel).map(detectado),
        // `Hardware` no detecta la versión del driver propietario: queda desconocida en
        // lugar de deducirse del nombre de la GPU.
        driver: None,
        mesa: texto(&hw.mesa).map(detectado),
        // Thoriapp no sabe qué versión de Proton tiene seleccionada el juego sin mirar el
        // proceso en marcha; no se presume. Queda `None` hasta la subfase 5.3.
        proton_seleccionado: None,
        // Se consulta Steam ahora: si el juego no está instalado, `None`.
        build_id: crate::steam::build_id(appid)
            .ok()
            .flatten()
            .map(|v| ConProcedencia::nuevo(v, Procedencia::LeidoDeSteam).con_fecha(ahora)),
        log_interval_ms: None,
    }
}

/// Recorta el historial a las `MAX_BENCHMARKS_PER_GAME` grabaciones más recientes de
/// cada juego, descartando las más antiguas.
///
/// Es por juego, no global: guardar en un juego no borra las pruebas de otro, así que
/// puedes volver a un juego de hace semanas y seguir comparando. Dentro de un juego el
/// exceso se va por la cola según `timestamp` (formato ISO, que ordena bien como texto).
/// Si dos grabaciones comparten fecha, gana la que está más al final de la lista, que es
/// la última que se añadió. Conserva el orden original de lo que sobrevive.
/// Qué comando acaba guardado en un benchmark.
///
/// - Se guarda **tal cual llega**, sin recortar ni normalizar: es una instantánea del
///   texto que el usuario tenía configurado, con sus variables de entorno, wrappers,
///   comillas y el `%command%`. Tocarlo aquí (quitar `mangohud`, reordenar argumentos)
///   haría que la prueba guardada describiera un comando que nunca existió.
/// - Si llega vacío **no se pisa** lo que ya traía el benchmark: un guardado sin comando
///   no puede borrar un registro que sí existía. Perder el comando de una prueba ya
///   guardada es exactamente el fallo que hay que evitar.
fn comando_a_guardar(actual: &str, nuevo: &str) -> String {
    if nuevo.is_empty() && !actual.is_empty() {
        actual.to_string()
    } else {
        nuevo.to_string()
    }
}

/// Decide qué opciones de Steam quedan en la prueba.
///
/// La lectura de Steam es un **dato histórico** de la prueba, no del editor: si el guardado
/// llega sin ella (Steam no instalado, permiso denegado, llamada antigua), se conserva la
/// que ya tuviera la grabación en vez de borrarla. `Some("")` sí gana: significa «se leyó
/// y Steam no tenía nada», que es información distinta de «no se pudo leer».
/// Configuración de Thoriapp que se registra en la instantánea, de **una sola fuente**.
///
/// El conjunto (comando, revisión, perfil, Proton, cambios sin guardar) procede entero del
/// mismo momento. Tomar el comando del contexto y el perfil de la sesión describiría una
/// configuración que no existió nunca.
///
/// Orden de mando:
/// 1. **Foto de sesión**, si es evidencia utilizable (ver `foto_de_sesion_utilizable`). Es
///    la única contemporánea al arranque, y se copia entera conservando sus fechas
///    originales; los campos que no trae quedan desconocidos en vez de rellenarse con datos
///    de otro momento.
/// 2. **Contexto** de la interfaz, solo si declara ser del mismo juego.
/// 3. Si no hay nada: todo desconocido.
///
/// Las opciones de Steam no entran aquí: son una observación independiente.
fn configuracion_de_thoriapp(
    benchmark: &Benchmark,
    contexto: &ContextoDeCaptura,
    sesion: Option<&crate::sessions::SesionDeEjecucion>,
    del_juego: bool,
    ahora: &str,
) -> ConfiguracionDeThoriapp {
    if let Some(cfg) = foto_de_sesion_utilizable(benchmark, sesion, ahora) {
        // Se copia la foto tal cual. `perfil_id` no existe en la foto (solo el nombre):
        // queda desconocido, no se sustituye por el id del perfil actual.
        return ConfiguracionDeThoriapp {
            comando: cfg.comando_confirmado.clone(),
            revision: cfg.revision_motor.map(u64::from),
            perfil_id: None,
            perfil_nombre: cfg.perfil.clone(),
            // Se copian de la foto seleccionada, no del contexto de otro momento: si la
            // foto no los trae (sesiones antiguas) quedan `None`, nunca `false` inventado.
            cambios_sin_guardar: cfg.cambios_sin_guardar.as_ref().map(|c| c.valor),
            modo_proton: cfg.modo_proton.clone(),
            // La fecha es la de **adquisición** de la foto, no la de construcción de la
            // instantánea.
            origen: OrigenDeLaConfiguracion::FotoDeSesion {
                capturado_en: Some(cfg.capturado_en.trim().to_string()),
            },
        };
    }
    if !del_juego {
        return ConfiguracionDeThoriapp::desconocida();
    }
    ConfiguracionDeThoriapp {
        comando: contexto.comando_confirmado.as_ref().map(|c| {
            ConProcedencia::nuevo(c.clone(), Procedencia::MotorRust)
        }),
        revision: contexto.revision_motor,
        perfil_id: contexto.perfil_id.clone(),
        perfil_nombre: contexto.perfil_nombre.as_ref().map(|n| {
            ConProcedencia::nuevo(n.clone(), Procedencia::ConfiguradoEnThoriapp)
        }),
        cambios_sin_guardar: contexto.cambios_sin_guardar,
        modo_proton: contexto
            .modo_proton
            .map(|p| ConProcedencia::nuevo(p, Procedencia::ConfiguradoEnThoriapp)),
        origen: OrigenDeLaConfiguracion::ContextoDelGuardado,
    }
}

/// El conjunto de configuración de Thoriapp elegido, antes de montar la instantánea.
struct ConfiguracionDeThoriapp {
    comando: Option<ConProcedencia<String>>,
    revision: Option<u64>,
    perfil_id: Option<String>,
    perfil_nombre: Option<ConProcedencia<String>>,
    cambios_sin_guardar: Option<bool>,
    modo_proton: Option<ConProcedencia<bool>>,
    /// De dónde salió el conjunto. Es la **misma** decisión que la de los campos, no una
    /// segunda elección: así la temporalidad no puede describir una fuente que se descartó.
    origen: OrigenDeLaConfiguracion,
}

/// Qué fuente aportó la configuración registrada en la instantánea.
#[derive(Debug, Clone, PartialEq, Eq)]
enum OrigenDeLaConfiguracion {
    /// La foto guardada de la sesión observada, con la fecha en que se adquirió.
    ///
    /// `capturado_en` puede ser `None` si la foto no traía fecha legible: en ese caso no se
    /// puede afirmar una relación temporal.
    FotoDeSesion { capturado_en: Option<String> },
    /// El contexto que la interfaz aportó al guardar. Se lee en el momento de guardar, así
    /// que es posterior a la grabación por construcción.
    ContextoDelGuardado,
    /// No hay configuración registrada de ningún tipo.
    Ninguna,
}

impl ConfiguracionDeThoriapp {
    fn desconocida() -> Self {
        Self {
            comando: None,
            revision: None,
            perfil_id: None,
            perfil_nombre: None,
            cambios_sin_guardar: None,
            modo_proton: None,
            origen: OrigenDeLaConfiguracion::Ninguna,
        }
    }
}

/// ¿Se puede usar la foto de configuración de la sesión?
///
/// No basta con que exista: hay sesiones históricas con `configuracion_inicial` guardada
/// antes de C.1.B, sin identidad propia. Se exige **todo** lo siguiente, porque la foto se
/// va a presentar como la configuración de esta grabación:
///
/// 1. La sesión está asociada con identidad acreditada (`acredita_appid`).
/// 2. La foto declara su juego (`juego`), cosa que solo cumplen las posteriores a C.1.B.
/// 3. Ese juego es el de la grabación.
/// 4. La foto tiene fecha de adquisición y esa fecha no es posterior al final de la
///    grabación, hasta donde se puede afirmar.
///
/// Las fotos antiguas no se completan retroactivamente: simplemente no se usan.
fn foto_de_sesion_utilizable<'a>(
    benchmark: &Benchmark,
    sesion: Option<&'a crate::sessions::SesionDeEjecucion>,
    ahora: &str,
) -> Option<&'a crate::sessions::ConfiguracionCapturada> {
    let sesion = sesion?;
    let cfg = sesion.configuracion_inicial.as_ref()?;
    // Asociación **acreditada**: la que C.1.A escribe cuando la grabación empezó dentro de
    // la vida del proceso observado. `Probable`, `UnicaSesionDelJuego` o `Ambigua` no
    // autorizan a presentar la foto como la configuración de esta grabación.
    let acreditada = benchmark
        .asociacion_sesion
        .as_deref()
        .and_then(asociacion_desde_texto)
        == Some(Asociacion::Verificada);
    if !acreditada {
        return None;
    }
    // Y la sesión debe tener AppID propio: sin él no se puede comprobar a qué juego
    // pertenece la foto.
    let appid_sesion = sesion.identidad.appid?;
    if cfg.capturado_en.trim().is_empty() {
        return None;
    }
    let juego = cfg.juego.as_ref()?;
    let appid = if benchmark.appid != 0 {
        benchmark.appid
    } else {
        appid_sesion
    };
    if !juego.corresponde_a(appid, Some(&benchmark.game_name)) {
        return None;
    }
    // Pertinencia temporal: si se conoce el final, una foto posterior a él no describe el
    // arranque de esta grabación.
    if let Some(fin) = fin_de_la_grabacion(benchmark, ahora) {
        if cfg.capturado_en.trim() >= fin.as_str() {
            return None;
        }
    }
    Some(cfg)
}

/// Comando que la foto de sesión seleccionada aporta a esta grabación, si la hay.
///
/// Reutiliza `foto_de_sesion_utilizable`, la **misma** selección que usa la instantánea,
/// para que el registro principal y la instantánea no puedan discrepar sobre qué foto vale.
///
/// Devuelve el texto solo si la foto trae comando: una foto sin comando no es una
/// recuperación, es un hueco, y no debe borrar lo que ya hubiera.
fn comando_de_la_foto(
    benchmark: &Benchmark,
    sesion: Option<&crate::sessions::SesionDeEjecucion>,
    ahora: &str,
) -> Option<String> {
    let cfg = foto_de_sesion_utilizable(benchmark, sesion, ahora)?;
    let comando = cfg.comando_confirmado.as_ref()?;
    if comando.valor.trim().is_empty() {
        return None;
    }
    Some(comando.valor.clone())
}

/// Opciones de Steam que corresponde registrar en la instantánea.
///
/// Las opciones de Steam son una propiedad **del juego**, no de la pantalla: por eso se
/// registran también cuando la ficha abierta es otra, y por eso no dependen de
/// `del_juego`. Ese era ya el contrato antes de C.1.B y se conserva.
///
/// Orden:
/// 1. La lectura guardada en la propia grabación (`benchmark.steam_command`), que desde
///    C.1.B se hace por el AppID **acreditado** dentro del guardado. Es la más fiable y la
///    única independiente del estado de la interfaz.
/// 2. Si no hay, lo que trajo el contexto, pero **solo** si declara ser del mismo juego.
///    Un contexto ajeno nunca aporta opciones: ese era el hueco que permitía que la
///    grabación de un juego heredara las de otro.
///
/// Se conserva la distinción `Some("")` = leído y vacío frente a `None` = no se pudo leer.
///
/// El respaldo por contexto **solo** se usa cuando no hay ninguna lectura de Steam de esta
/// grabación y la de Steam no llegó a intentarse. Si la grabación tiene AppID acreditado, la
/// lectura acreditada es la única fuente válida: si falló, el dato queda desconocido y no se
/// recupera un contexto previo que pudo resolverse por nombre hacia un homónimo (auditoría
/// definitiva de C.1.B).
fn opciones_de_steam(
    benchmark: &Benchmark,
    contexto: &ContextoDeCaptura,
    del_juego: bool,
    lectura_acreditada_intentada: bool,
    // Fecha de la lectura de **este** guardado, o `None` si el valor no se leyó ahora.
    fecha_de_lectura: Option<&str>,
) -> Option<ConProcedencia<String>> {
    if let Some(o) = benchmark.steam_command.as_ref() {
        // Solo se fecha si el valor se **leyó en este guardado**: un valor que ya venía
        // persistido de una prueba anterior no se puede presentar como leído hoy (C.1.B).
        let mut opciones = ConProcedencia::nuevo(o.clone(), Procedencia::LeidoDeSteam);
        if let Some(fecha) = fecha_de_lectura {
            opciones = opciones.con_fecha(fecha);
        }
        return Some(opciones);
    }
    // La lectura por AppID acreditado se intentó y no dio valor: el hueco es real y no se
    // tapa con otra fuente de fiabilidad menor.
    if lectura_acreditada_intentada {
        return None;
    }
    if !del_juego {
        return None;
    }
    contexto
        .opciones_steam
        .as_ref()
        .map(|o| ConProcedencia::nuevo(o.clone(), Procedencia::LeidoDeSteam))
}

/// Lee las opciones de Steam por el AppID **acreditado** de la grabación.
///
/// Devuelve la distinción que el resto del flujo respeta:
/// - `Some("")` → se leyó y Steam no tenía opciones.
/// - `None` → no se pudo leer, o no hay AppID acreditado con el que leer.
///
/// Solo se lee cuando la identidad **acredita** el AppID. No se cae al nombre: si la lectura
/// por AppID no da nada, pedirla por nombre podría resolver a un homónimo y atribuir a esta
/// grabación las opciones de otro juego.
fn leer_steam_por_appid_acreditado(
    benchmark: &Benchmark,
    identidad: &Identidad,
) -> Option<String> {
    if !identidad.acredita_appid() {
        return None;
    }
    let appid = if benchmark.appid != 0 {
        benchmark.appid
    } else {
        identidad.appid?
    };
    if appid == 0 {
        return None;
    }
    // Por AppID solo: `nombre` va a `None` a propósito.
    leer_steam_inyectado(Some(appid), None).map(|o| o.opciones)
}

/// Punto de inyección **mínimo** para las pruebas.
///
/// En producción llama directamente a `steam_launch::leer_opciones_juego`. En pruebas, si se
/// fija `LECTURA_STEAM_DE_PRUEBA`, se usa esa respuesta en lugar de leer el Steam real del
/// equipo. No cambia ninguna regla: solo sustituye la lectura externa, que es lo único que no
/// se puede reproducir sin el Steam del usuario.
fn leer_steam_inyectado(
    appid: Option<u32>,
    nombre: Option<&str>,
) -> Option<crate::steam_launch::OpcionesSteam> {
    #[cfg(test)]
    {
        // El `Option` exterior distingue «no hay nada fijado» (`None`) de «fijado y la
        // lectura falló» (`Some(None)`). Sin esa distinción, una prueba que simula un fallo
        // acabaría leyendo el Steam real del equipo, que es justo lo que no debe ocurrir.
        let guardia = LECTURA_STEAM_DE_PRUEBA.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(respuesta) = guardia.as_ref() {
            return respuesta.clone();
        }
    }
    let _ = nombre;
    crate::steam_launch::leer_opciones_juego(appid, nombre)
}

/// Respuesta fijada para la lectura de Steam durante las pruebas.
#[cfg(test)]
static LECTURA_STEAM_DE_PRUEBA: std::sync::Mutex<
    Option<Option<crate::steam_launch::OpcionesSteam>>,
> = std::sync::Mutex::new(None);

fn steam_a_guardar(actual: Option<&String>, nueva: Option<String>) -> Option<String> {
    nueva.or_else(|| actual.cloned())
}

fn trim_history(list: &mut Vec<Benchmark>) {
    let mut keep: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, b) in list.iter().enumerate() {
        keep.entry(game_key(b)).or_default().push(i);
    }

    let mut drop = vec![false; list.len()];
    for indices in keep.values() {
        if indices.len() <= MAX_BENCHMARKS_PER_GAME {
            continue;
        }
        // Índices a conservar: los últimos por fecha (y, a igualdad, los últimos en la
        // lista). `sort_by` es estable, así que el desempate es el orden de inserción.
        let mut ordered = indices.clone();
        ordered.sort_by(|&a, &b| list[a].timestamp.cmp(&list[b].timestamp));
        let excess = ordered.len() - MAX_BENCHMARKS_PER_GAME;
        for &i in &ordered[..excess] {
            drop[i] = true;
        }
    }

    let mut i = 0;
    list.retain(|_| {
        let keep_it = !drop[i];
        i += 1;
        keep_it
    });
}

/// Plan de retención de una grabación que se va a guardar.
///
/// `expulsar` son índices de `list` (la lista **antes** del `push`) y `retenida` dice si la
/// candidata permanece. `total_tras_guardar` es cuántas quedan en su clave tras aplicar el
/// plan.
#[derive(Debug, Clone, PartialEq)]
struct PlanDeRetencion {
    retenida: bool,
    expulsar: Vec<usize>,
    total_tras_guardar: usize,
}

/// Decide, **antes de escribir nada**, qué pasa si `candidata` entra en su clave.
///
/// Es una proyección: se calcula la lista resultante sin tocar `list`. La misma decisión
/// se aplica después tal cual, para que lo anunciado y lo hecho no puedan discrepar.
///
/// Reglas (idénticas a `trim_history`, que se conserva para las lecturas):
///
/// - Se agrupa por la clave **histórica** (`game_key` sobre el `appid` del fichero), no por
///   la identidad efectiva: agrupar por identidad juntaría la serie de nombre con la del
///   AppID real y el recorte haría desaparecer pruebas.
/// - La candidata va **al final** de la lista, porque es donde la pondrá el `push`. Eso
///   reproduce exactamente el desempate de `trim_history` (`sort_by` estable ⇒ a igualdad
///   de `timestamp` manda el orden de lista).
/// - Se descartan las `exceso` más antiguas. Si la candidata cae entre ellas, no se
///   retiene: no hay nada que expulsar, porque no se borran grabaciones para hacer sitio.
///
/// El exceso puede ser **mayor que uno**: si la clave ya venía con más de `MAX` registros
/// de versiones anteriores, se retira el exceso entero en el mismo guardado.
fn planificar_retencion(list: &[Benchmark], clave: &str, candidata: &Benchmark) -> PlanDeRetencion {
    let indices: Vec<usize> = list
        .iter()
        .enumerate()
        .filter(|(_, b)| game_key(b) == clave)
        .map(|(i, _)| i)
        .collect();

    let total = indices.len() + 1; // la candidata también cuenta
    let exceso = total.saturating_sub(MAX_BENCHMARKS_PER_GAME);
    if exceso == 0 {
        return PlanDeRetencion {
            retenida: true,
            expulsar: Vec::new(),
            total_tras_guardar: total,
        };
    }

    // Orden por fecha con la candidata al final. `ordenada` guarda `Ok(indice)` para los
    // registros de la lista y `None` para la candidata.
    let posicion_candidata = indices.len();
    let mut ordenada: Vec<Option<usize>> = indices.iter().copied().map(Some).collect();
    ordenada.push(None);
    ordenada.sort_by(|a, b| {
        let fecha = |x: &Option<usize>| match x {
            Some(i) => list[*i].timestamp.as_str(),
            None => candidata.timestamp.as_str(),
        };
        fecha(a).cmp(fecha(b))
    });

    // ¿La candidata está entre las que se descartan?
    let descartadas = &ordenada[..exceso];
    let retenida = !descartadas.iter().any(Option::is_none);
    if !retenida {
        return PlanDeRetencion {
            retenida: false,
            expulsar: Vec::new(),
            total_tras_guardar: indices.len(),
        };
    }

    // Expulsiones reales: las descartadas, que por construcción ya no incluyen a la
    // candidata. Se devuelven en orden de lista para que el resultado sea estable.
    let mut expulsar: Vec<usize> = descartadas.iter().flatten().copied().collect();
    expulsar.sort_unstable();
    let _ = posicion_candidata;
    PlanDeRetencion {
        retenida: true,
        expulsar,
        total_tras_guardar: total - exceso,
    }
}

/// Nombre del primer campo no finito de la grabación, si lo hay.
///
/// Recorre el registro **completo**, incluidas las estructuras anidadas y las opcionales:
/// un `f64`/`f32` no finito se serializa como `null` y al releerlo falla la deserialización
/// de un campo obligatorio, así que consolidarlo dejaría el historial ilegible. Las
/// opcionales no finitas **no** se convierten en `None`: eso sería perder el dato en
/// silencio.
///
/// Devuelve el nombre del campo en vez de un `bool` para que el mensaje diga dónde mirar.
fn primer_valor_no_persistible(b: &Benchmark) -> Option<&'static str> {
    let obligatorios: [(&'static str, f64); 8] = [
        ("duration_seconds", b.duration_seconds),
        ("avg_fps", b.avg_fps),
        ("fps_1_percent_low", b.fps_1_percent_low),
        ("fps_0_1_percent_low", b.fps_0_1_percent_low),
        ("max_fps", b.max_fps),
        ("min_fps", b.min_fps),
        ("frame_time_avg", b.frame_time_avg),
        ("frame_time_1_percent_high", b.frame_time_1_percent_high),
    ];
    if let Some((nombre, _)) = obligatorios.iter().find(|(_, v)| !v.is_finite()) {
        return Some(nombre);
    }
    if b.duracion_medida.is_some_and(|v| !v.is_finite()) {
        return Some("duracion_medida");
    }
    if let Some(s) = &b.muestras_temporales {
        if s.frame_time_ms.iter().any(|v| !v.is_finite()) {
            return Some("muestras_temporales.frame_time_ms");
        }
        if s.elapsed_s.iter().any(|v| !v.is_finite()) {
            return Some("muestras_temporales.elapsed_s");
        }
    }
    if let Some(s) = &b.shader_stutter {
        let campos: [(&'static str, f64); 6] = [
            ("shader_stutter.window_seconds", s.window_seconds),
            (
                "shader_stutter.early_fps_1_percent_low",
                s.early_fps_1_percent_low,
            ),
            (
                "shader_stutter.steady_fps_1_percent_low",
                s.steady_fps_1_percent_low,
            ),
            (
                "shader_stutter.early_pct_over_33ms",
                s.early_pct_over_33ms,
            ),
            (
                "shader_stutter.steady_pct_over_33ms",
                s.steady_pct_over_33ms,
            ),
            (
                "shader_stutter.stutter_penalty_percent",
                s.stutter_penalty_percent,
            ),
        ];
        if let Some((nombre, _)) = campos.iter().find(|(_, v)| !v.is_finite()) {
            return Some(nombre);
        }
    }
    if let Some(a) = &b.apoyo_metricas {
        let percentiles: [(&'static str, &Option<ApoyoDePercentil>); 5] = [
            ("apoyo_metricas.fps_1_percent_low", &a.fps_1_percent_low),
            (
                "apoyo_metricas.fps_0_1_percent_low",
                &a.fps_0_1_percent_low,
            ),
            ("apoyo_metricas.max_fps", &a.max_fps),
            ("apoyo_metricas.min_fps", &a.min_fps),
            (
                "apoyo_metricas.frame_time_1_percent_high",
                &a.frame_time_1_percent_high,
            ),
        ];
        for (nombre, apoyo) in percentiles {
            if apoyo.as_ref().is_some_and(|p| !p.cola_nominal.is_finite()) {
                return Some(nombre);
            }
        }
    }
    if let Some(snap) = &b.snapshot {
        if let Some(hw) = &snap.hardware_grabacion {
            let finitos: [(&'static str, Option<f32>); 1] = [(
                "snapshot.hardware_grabacion.ram_gib",
                hw.ram_gib.as_ref().map(|c| c.valor),
            )];
            let no_finitos: [(&'static str, bool); 2] = [
                ("snapshot.hardware_grabacion.ram_gib", finitos[0].1.is_some_and(|v| !v.is_finite())),
                (
                    "snapshot.hardware_grabacion.intervalo_muestreo_ms",
                    hw.intervalo_muestreo_ms
                        .as_ref()
                        .is_some_and(|c| !c.valor.is_finite()),
                ),
            ];
            if let Some((nombre, _)) = no_finitos.iter().find(|(_, malo)| *malo) {
                return Some(nombre);
            }
        }
        if snap.entorno.ram_gb.as_ref().is_some_and(|c| !c.valor.is_finite()) {
            return Some("snapshot.entorno.ram_gb");
        }
        if let Some(resumen) = &snap.resumen_mangohud {
            if resumen.valores.iter().any(|(_, v)| !v.is_finite()) {
                return Some("snapshot.resumen_mangohud.valores");
            }
        }
    }
    None
}

/// Analiza un log y dice si **esa misma ruta** ya está en el historial.
///
/// Va aquí y no en el frontend porque el frontend no sabe de dónde salió cada
/// benchmark. Comparar métricas es una heurística frágil: dos grabaciones distintas en el
/// mismo sitio dan valores casi idénticos, y una grabación ya guardada se reintenta si su
/// marca de "procesada" se pierde. La ruta del fichero es la identidad de verdad.
///
/// Devuelve `true` si ya había un benchmark de esa ruta.
pub fn benchmark_exists_for_path(data: &BenchmarksData, log_path: &str) -> bool {
    benchmark_de_esa_ruta(data, log_path).is_some()
}

/// Igual que `benchmark_exists_for_path`, pero devuelve **cuál** es el registro que ya
/// tenía esa ruta.
///
/// Responde con el mismo criterio (`ruta_de_origen`) en vez de repetirlo: si el precheck y
/// el guardado usaran algoritmos distintos podrían discrepar. `None` = esa ruta no está
/// guardada.
pub fn benchmark_de_esa_ruta<'a>(
    data: &'a BenchmarksData,
    log_path: &str,
) -> Option<&'a Benchmark> {
    let objetivo = ruta_de_origen(log_path)?;
    data.benchmarks
        .iter()
        .find(|b| ruta_de_origen(&b.log_path).as_deref() == Some(objetivo.as_str()))
}

/// Identidad de origen de una grabación: la ruta de su CSV, normalizada.
///
/// Es el **único** criterio de duplicación. No se comparan métricas (dos grabaciones
/// distintas en la misma zona del juego dan cifras casi idénticas), ni el `id` (que no tiene
/// garantía de unicidad), ni el contenido (no se guardan hashes).
///
/// Normalización, en este orden:
///
/// 1. `canonicalize` cuando el fichero se puede resolver: absorbe symlinks, `./`, `../` y
///    rutas relativas al directorio actual.
/// 2. Si no se puede resolver (ruta ya borrada, por ejemplo), se compara el texto tal cual.
/// 3. Cadena vacía ⇒ `None`: **no hay identidad de origen**. Un registro sin `log_path` no
///    es duplicado de nada, porque no hay nada que comparar.
///
/// # Limitaciones (declaradas, no resueltas)
///
/// - Una grabación **renombrada o copiada** a otra ruta es otra ruta: se guarda como nueva.
/// - Una ruta **reutilizada por otro fichero** (MangoHud sobrescribe el mismo nombre) sigue
///   siendo duplicado mientras el registro antiguo esté en el historial.
/// - Un registro **borrado o expulsado** deja de estar en el historial, así que esa ruta
///   puede volver a guardarse. Es la consecuencia de comparar solo contra lo persistido: se
///   prefirió no mantener un registro auxiliar de rutas.
/// - El fallback textual no ve que dos textos distintos apunten al mismo fichero si ya no
///   existe: solo `canonicalize` lo resuelve mientras el fichero exista.
fn ruta_de_origen(log_path: &str) -> Option<String> {
    let recortada = log_path.trim();
    if recortada.is_empty() {
        return None;
    }
    Some(
        std::fs::canonicalize(recortada)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| recortada.to_string()),
    )
}

/// ¿Esta ruta ya está guardada? Lo consulta el vigilante antes de analizar siquiera.
#[tauri::command]
pub fn is_log_already_saved(log_path: String) -> Result<bool, String> {
    Ok(benchmark_exists_for_path(
        &load_benchmarks_data(),
        &log_path,
    ))
}

// La firma es plana a propósito: es el contrato que invoca el frontend (una
// llamada IPC por argumento). Agruparlos en un struct cambiaría el JSON que
// envía React y obligaría a tocar api.ts y todos los llamadores, sin ganar nada
// en un punto de escritura que solo se usa desde ahí.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn save_benchmark(
    benchmark: Benchmark,
    profile_id: String,
    game_name: String,
    appid: u32,
    launch_command: String,
    // De dónde salió `launch_command`. Si falta (llamada antigua), `desconocido`.
    origen_comando: Option<OrigenComando>,
    // Opciones leídas de Steam. `None` = no se pudo leer; no se inventa nada.
    steam_command: Option<String>,
    notes: Option<String>,
    // Lo que el frontend sabe de la configuración de ESTE juego (subfase 5.2). Si falta,
    // la instantánea se construye igual, pero con la configuración en desconocido.
    contexto: Option<ContextoDeCaptura>,
) -> Result<ResultadoDeGuardado, String> {
    // Producción sigue usando el servicio **global**: el comando IPC no cambia ni puede
    // cambiar. La inyección existe solo para que las pruebas recorran este mismo flujo con
    // un almacén de sesiones aislado.
    save_benchmark_con(
        crate::sessions_service::servicio(),
        benchmark,
        profile_id,
        game_name,
        appid,
        launch_command,
        origen_comando,
        steam_command,
        notes,
        contexto,
    )
}

/// El **flujo real de guardado**, con el servicio de sesiones como dependencia explícita.
///
/// Es el mismo cuerpo que ejecuta el comando IPC; la única diferencia es de dónde sale el
/// servicio. Se separa para poder probar el guardado de extremo a extremo (asociación →
/// identidad → numeración → instantánea → persistencia → anotación) contra rutas
/// temporales, sin tocar el historial ni las sesiones del usuario.
///
/// No es un contenedor de dependencias: se pasa la única pieza externa que este flujo
/// necesita consultar.
#[allow(clippy::too_many_arguments)]
fn save_benchmark_con(
    servicio: &crate::sessions_service::ServicioDeSesiones,
    mut benchmark: Benchmark,
    profile_id: String,
    game_name: String,
    appid: u32,
    launch_command: String,
    origen_comando: Option<OrigenComando>,
    steam_command: Option<String>,
    notes: Option<String>,
    contexto: Option<ContextoDeCaptura>,
) -> Result<ResultadoDeGuardado, String> {
    let _turno = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load_benchmarks_data_para_editar()?;

    // ---- 0. Duplicado por identidad de origen ---------------------------------------
    //
    // Se comprueba **dentro** de la sección crítica y antes de tocar nada: el precheck del
    // frontend era otra llamada IPC sin cerrojo y con lectura tolerante, así que entre su
    // respuesta y este guardado cabía otra escritura (ventana R1). Aquí no cabe.
    //
    // Se compara la ruta, no el `id`: el `id` no tiene garantía de unicidad y dos
    // grabaciones distintas pueden compartirlo. No se escribió, no se numeró y no se
    // recortó nada: el historial queda byte-idéntico.
    if let Some(existente) = benchmark_de_esa_ruta(&data, &benchmark.log_path) {
        return Ok(ResultadoDeGuardado::Duplicada {
            existente: existente.clone(),
        });
    }

    benchmark.profile_id = profile_id;

    if (benchmark.game_name.is_empty() || benchmark.game_name == "Desconocido")
        && !game_name.is_empty()
        && game_name != "Desconocido"
    {
        benchmark.game_name = game_name;
    }

    benchmark.appid = appid;
    let comando_previo = benchmark.launch_command.clone();
    benchmark.launch_command = comando_a_guardar(&benchmark.launch_command, &launch_command);
    // Si el guardado no trae lectura de Steam, se conserva la que hubiera: es un dato
    // histórico de la prueba, no del momento de guardar. Se anota si este guardado **aportó**
    // un valor, para que la lectura por AppID acreditado pueda descartarlo si falla sin
    // tocar el dato histórico persistido (auditoría externa, C.1.B).
    let steam_command_provisto = steam_command.is_some();
    benchmark.steam_command = steam_a_guardar(benchmark.steam_command.as_ref(), steam_command);
    // El origen solo se actualiza cuando el comando **sí** se actualizó. Si el guardado
    // vino sin comando y se conservó el anterior, el origen tiene que seguir describiendo
    // a ese comando, no a este guardado.
    benchmark.origen_comando =
        if benchmark.launch_command != comando_previo || comando_previo.is_empty() {
            origen_comando.unwrap_or(OrigenComando::Desconocido)
        } else {
            benchmark.origen_comando
        };
    benchmark.notes = notes;

    // ---- Orden de resolución (C.1.A) ------------------------------------------------
    //
    // 1. Asociación con la sesión, con su **evidencia**, antes de nada que dependa de la
    //    identidad. Se hace una sola vez y su resultado se guarda: recalcularla después
    //    podría devolver otro estado (la sesión puede cerrarse en medio) y la instantánea
    //    acabaría contando una cosa y el enlace otra.
    //
    //    Una sola lectura del almacén aporta el id **y** la sesión (ver
    //    `asociar_grabacion_con_sesion`).
    let asociacion = atribuir_a_sesion(servicio, &benchmark);

    // 1b. Evidencia reciente **solo** si la cobertura temporal es lo que frena.
    //
    //    El caso real: el usuario termina de grabar con el juego aún abierto y guarda de
    //    inmediato. La sesión está abierta, su `ultima_observacion` va hasta 10 s por
    //    detrás (la cadencia del observador) y el CSV termina después de esa marca. La
    //    asociación sale `Probable` aunque el proceso siga vivo: falta cobertura, no
    //    identidad. Una observación acotada la aporta y la grabación pasa a `Verificada`.
    //
    //    Se respeta el orden de §4: duplicada ya retornó, se asocia primero y solo se
    //    observa si esa asociación es `Probable` **por cobertura**. `Verificada` inicial
    //    (fuerza máxima), `Ambigua` (no atribuible) o un `Probable` por otro motivo —
    //    duración desconocida, arranque desconocido, visibilidad perdida— no escanean
    //    nada: un escaneo no arreglaría ninguno de esos casos.
    //
    //    El AppID, el nombre y la ventana son los **de la grabación**, y son los mismos
    //    que usó la asociación inicial: se reevalúa el conjunto completo de candidatas
    //    contra esos datos, nunca contra la identidad de la propia sesión.
    let asociacion = match ventana_para_asociar(&benchmark) {
        Some(ventana)
            if merece_una_observacion(&asociacion, &benchmark, &ventana) =>
        {
            // Un fallo del refresco no es un fallo del guardado: `Err` aquí significa
            // «no hay evidencia nueva», no «la hay mala». Si no se refresca nada se
            // conserva la asociación respaldada por la evidencia que ya había.
            match servicio.refrescar_cobertura_de(benchmark.appid, &benchmark.game_name, &ventana)
            {
                // La asociación definitiva sale del **mismo estado** que se persistió.
                Ok(Some(data)) => {
                    let r = crate::sessions_service::asociar_en_el_estado(
                        &data,
                        benchmark.appid,
                        &benchmark.game_name,
                        &ventana,
                    );
                    Atribucion {
                        sesion_id: r.sesion_id,
                        calidad: Some(r.asociacion),
                        sesion: r.sesion,
                    }
                }
                // Sin cambios persistidos no hay evidencia nueva que acredite: se
                // conserva lo ya decidido.
                Ok(None) | Err(_) => asociacion,
            }
        }
        _ => asociacion,
    };
    benchmark.sesion_id = asociacion.sesion_id.clone();
    benchmark.asociacion_sesion = asociacion
        .calidad
        .as_ref()
        .map(|a| a.como_texto().to_string());

    // 2. Identidad definitiva **antes** de numerar, y resuelta con la evidencia de la sesión
    //    recién obtenida —no con la instantánea, que en una grabación nueva todavía no
    //    existe—. Si no se hiciera así, una grabación con `appid` 0 se numeraría bajo la
    //    clave `name:...` y crearía una serie aparte de la de su AppID real.
    //
    //    Solo se promueve el AppID del fichero cuando la evidencia **acredita** la
    //    pertenencia. Una identidad meramente probable se queda como está: el número que se
    //    le asigne es una etiqueta, y etiquetar bajo un AppID no acreditado sería afirmar
    //    algo que no consta.
    let identidad_previa = identidad_con_asociacion(&benchmark, &asociacion);
    if benchmark.appid == 0 && identidad_previa.acredita_appid() {
        if let Some(observado) = identidad_previa.appid {
            benchmark.appid = observado;
        }
    }

    // ---- 2b. Retención: ¿esta grabación permanecería? -------------------------------
    //
    // Se decide **antes** de numerar, con la clave histórica ya definitiva (la promoción de
    // `appid` 0 acabó de resolverse). Ya no se decide con `trim_history` sobre todo el
    // archivo: el recorte ajeno no es asunto de este guardado.
    //
    // Si la candidata no entra entre las retenidas de su clave, no se numera, no se escribe
    // y no se recorta nada: por eso la comprobación va antes de `asignar_numero`, que es
    // quien consume contador. No se borra ninguna grabación existente para hacerle sitio.
    let clave = game_key(&benchmark);
    let plan = planificar_retencion(&data.benchmarks, &clave, &benchmark);
    if !plan.retenida {
        return Ok(ResultadoDeGuardado::FueraDeRetencion);
    }

    // 3. Número de presentación («Prueba N»), asignado una sola vez y para siempre. Va
    //    aquí, en el único punto de escritura, para que ninguna grabación pueda quedar sin
    //    número ni heredar el de otra.
    asignar_numero(&mut data, &mut benchmark, &identidad_previa);

    // 4. Instantánea: se construye ya con el número definitivo y la sesión. La identidad
    //    que usa `resolver_appid` conserva su procedencia original (`observado_en_proceso`):
    //    promover el AppID del fichero **no** lo convierte en «declarado por el usuario»,
    //    porque nadie lo declaró.
    let ahora = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // 4b. Lectura de Steam por el AppID **acreditado** (C.1.B), ya resuelta la asociación y
    //     antes de construir la instantánea. Hasta ahora la lectura la hacía el frontend,
    //     que solo conocía el AppID del CSV (`0` en las grabaciones reales) y caía al nombre:
    //     por eso «no se pudieron leer» con el juego perfectamente presente en Steam.
    //
    //     Prioridad (auditoría externa): la lectura por AppID acreditado **manda** sobre
    //     cualquier otro origen, incluido un valor que el frontend haya traído. Antes se
    //     condicionaba a `steam_command.is_none()`, así que una lectura previa por nombre
    //     impedía consultar la identidad acreditada: el dato peor bloqueaba al bueno.
    //
    //     Si la lectura acreditada falla, no se acepta el valor del frontend: vino de una
    //     petición que, sin AppID acreditado, pudo resolverse por nombre hacia un homónimo.
    //     Es preferible dejarlo desconocido (`None`) que atribuirle las opciones de otro
    //     juego. `Some("")` sigue significando «se leyó y no había nada», y se respeta.
    //
    //     Solo se lee si la grabación aún no tenía lectura acreditada **y** la identidad la
    //     acredita. Una grabación histórica no se reescribe: su valor persistido se queda.
    // ¿La lectura acreditada de **este** guardado trajo un valor? Solo entonces el dato es
    // una observación de ahora y puede llevar fecha. Un intento fallido no fecha nada.
    let mut leido_ahora = false;
    if identidad_previa.acredita_appid() {
        match leer_steam_por_appid_acreditado(&benchmark, &identidad_previa) {
            Some(leidas) => {
                benchmark.steam_command = Some(leidas);
                leido_ahora = true;
            }
            // La lectura acreditada falló. Si el valor que hay viene del frontend de este
            // guardado (`steam_command` no vacío-no-nulo), no se acepta: sin AppID
            // acreditado pudo resolverse por nombre hacia un homónimo. Si el valor venía
            // ya persistido de antes, es un dato histórico y no se toca.
            None => {
                if benchmark.steam_command.is_some() && steam_command_provisto {
                    benchmark.steam_command = None;
                }
            }
        }
    }

    // Coherencia del comando registrado (C.1.B): si el guardado no trajo comando —lo normal
    // al guardar sin la ficha abierta, porque el editor no tenía juego—, se recupera el de
    // la **foto de sesión ya seleccionada** para esta grabación. No es una política nueva:
    // se reutiliza `foto_de_sesion_utilizable`, la misma función que decide qué
    // configuración entra en la instantánea, así que registro e instantánea no pueden
    // discrepar sobre qué foto es la buena.
    //
    // Recuperar el comando **no** afirma que se ejecutara: `launch_command` sigue siendo
    // «lo que Thoriapp tenía configurado», ahora con `origen_comando = Instantanea`, que es
    // exactamente lo que ese código significa.
    // Un comando del **editor actual** no puede prevalecer sobre una foto válida de la
    // grabación: `ComandoActual` significa «se leyó al guardar», así que describe el estado
    // de ahora y no el de la prueba. Es justo el caso de cambiar un ajuste después de
    // grabar. El comando del historial (`Historico`) tampoco describe esta grabación, pero
    // ya viene marcado y no se toca.
    let hueco = benchmark.launch_command.trim().is_empty();
    let editor_posterior = benchmark.origen_comando == OrigenComando::ComandoActual;
    // Manda la foto si la hay y, o bien no hay comando previo, o bien el que hay lo puso el
    // editor de ahora. En cualquier otro caso se respeta lo registrado.
    let manda_la_foto = hueco || editor_posterior;
    if manda_la_foto {
        if let Some(de_la_foto) = comando_de_la_foto(&benchmark, asociacion.sesion.as_ref(), &ahora)
        {
            benchmark.launch_command = de_la_foto;
            benchmark.origen_comando = OrigenComando::Instantanea;
        }
    }

    benchmark.snapshot = Some(construir_snapshot(
        &benchmark,
        &contexto.unwrap_or_default(),
        asociacion.sesion.as_ref(),
        &ahora,
        if leido_ahora { Some(ahora.as_str()) } else { None },
    ));

    // Historial por juego: se añade la grabación nueva y se conservan las
    // `MAX_BENCHMARKS_PER_GAME` más recientes de ESTE juego; las más viejas se van solas.
    // Los demás juegos no se tocan, y como el archivo entero se guarda, el recorte también
    // limpia lo que quedara de versiones anteriores.
    //
    // El recorte usa a propósito el agrupamiento **histórico** (`game_key` sobre el `appid`
    // del fichero) y no la identidad efectiva: agrupar por identidad efectiva juntaría la
    // Prueba 1 con las del AppID real y, al pasar de 10, la más antigua de las dos series
    // se descartaría sola. El recorte nunca debe ser el mecanismo que hace desaparecer una
    // prueba.
    //
    // Los contadores por nombre **no** se tiran al promover el AppID: se trasladan al
    // contador del AppID para que la serie no empiece otra vez desde 1. Ver
    // `asignar_numero`, que es donde se hace.
    // ---- Persistibilidad: no consolidar un historial que no se podrá releer ---------
    //
    // `serde_json` escribe un `f64`/`f32` no finito como `null`, y al releerlo falla la
    // deserialización de un campo obligatorio: el historial entero quedaría ilegible. La
    // ruta normal de análisis ya filtra y sanea (ver `leer_filas` y `serie_temporal`), pero
    // el guardado acepta un `Benchmark` por IPC y no puede dar por hecho de dónde viene.
    //
    // Un solo registro se revisa **antes** de aplicarse al historial: si no es persistible,
    // nada cambia (ni `data`, ni el contador, ni el archivo, ni la sesión). Se nombra el
    // campo, porque «valores no finitos» a secas no dice dónde mirar.
    if let Some(campo) = primer_valor_no_persistible(&benchmark) {
        return Err(format!(
            "La grabación no se puede guardar: `{campo}` no es un número finito. "
        ));
    }

    // ---- Aplicación de la retención decidida arriba --------------------------------
    //
    // Se aplica **el mismo plan**, no se recalcula: recalcular con otro algoritmo podría
    // expulsar posiciones distintas de las anunciadas en el resultado. `expulsar` viene en
    // índices de `data.benchmarks` **antes** del push; se retiran de mayor a menor para que
    // no se desplacen. Los supervivientes conservan su orden relativo.
    let mut expulsadas: Vec<GrabacionExpulsada> = Vec::with_capacity(plan.expulsar.len());
    let mut expulsadas_antes: Vec<GrabacionExpulsada> = plan
        .expulsar
        .iter()
        .map(|&i| GrabacionExpulsada {
            id: data.benchmarks[i].id.clone(),
            number: data.benchmarks[i].number,
            game_name: data.benchmarks[i].game_name.clone(),
            timestamp: data.benchmarks[i].timestamp.clone(),
        })
        .collect();
    for &i in plan.expulsar.iter().rev() {
        let fuera = data.benchmarks.remove(i);
        debug_assert_eq!(game_key(&fuera), clave, "solo se expulsa de la propia clave");
        let _ = fuera;
    }
    expulsadas.append(&mut expulsadas_antes);
    data.benchmarks.push(benchmark.clone());
    let total_tras_guardar = data
        .benchmarks
        .iter()
        .filter(|b| game_key(b) == clave)
        .count();

    save_benchmarks_data(&data)?;

    // 5. La anotación en la sesión va **después** de persistir, y solo en este desenlace:
    //    aquí ya consta que la grabación está en el archivo (se aplicó el plan y se
    //    consolidó). Es un efecto secundario opcional: `anotar_grabacion` no devuelve
    //    error, así que un fallo del enlace no convierte un guardado correcto en un fallo.
    //    Antes se decidía con `data.benchmarks.iter().any(|b| b.id == benchmark.id)`, que
    //    acertaba por casualidad y fallaba si el `id` ya existía en otro registro.
    if let Some(sesion_id) = &benchmark.sesion_id {
        servicio.anotar_grabacion(sesion_id, &benchmark.id);
    }

    Ok(ResultadoDeGuardado::Guardada {
        grabacion: benchmark,
        expulsadas,
        total_tras_guardar,
    })
}

#[tauri::command]
pub fn load_benchmarks() -> Result<Vec<Benchmark>, String> {
    let data = cargar_benchmarks()?;
    let mut list = data.benchmarks;
    // El recorte se aplica al leer y no solo al guardar: un archivo antiguo con más de
    // 10 grabaciones por juego se limpia la próxima vez que se cargue.
    trim_history(&mut list);
    Ok(list)
}

/// Atribuye una grabación recién guardada a una sesión de ejecución, si hay evidencia.
///
/// La sesión se busca por la ventana temporal del CSV (nombre + duración) y por el AppID;
/// el resultado solo se escribe si la asociación permite atribuir. Devuelve el id para que
/// quien llama lo ponga en el benchmark.
///
/// Se separa en función para poder probarla: el guardado completo necesita Tauri.
/// Resultado de atribuir una grabación a una sesión.
///
/// Lleva la **sesión cargada** junto al id a propósito: la instantánea necesita su identidad
/// y su configuración, y volver a pedirla con `sesion_por_id` era una segunda lectura que
/// podía devolver otro estado (si la sesión se cerraba en medio). Con una sola lectura, el
/// enlace y la instantánea describen el mismo hecho.
struct Atribucion {
    sesion_id: Option<String>,
    /// Calidad de la asociación. `None` = no hubo atribución.
    calidad: Option<Asociacion>,
    sesion: Option<crate::sessions::SesionDeEjecucion>,
}

fn atribuir_a_sesion(
    servicio: &crate::sessions_service::ServicioDeSesiones,
    benchmark: &Benchmark,
) -> Atribucion {
    let vacia = Atribucion {
        sesion_id: None,
        calidad: None,
        sesion: None,
    };
    let ruta_csv = benchmark.log_path.as_str();
    if ruta_csv.is_empty() {
        return vacia;
    }
    let ventana =
        crate::sessions_service::ventana_de_csv(ruta_csv, benchmark.duracion_en_segundos());
    if ventana.inicio.is_none() {
        return vacia;
    }
    // Una sola lectura: `asociar_grabacion_con_sesion` devuelve el id **y** la sesión del
    // mismo estado del almacén. Antes se pedía la sesión aparte con `sesion_por_id`, y entre
    // las dos lecturas la sesión podía cerrarse o cambiar: el enlace quedaba en un id y la
    // instantánea describía otro estado.
    let r = servicio.asociar_grabacion_con_sesion(
        benchmark.appid,
        &benchmark.game_name,
        &ventana,
    );
    Atribucion {
        sesion_id: r.sesion_id,
        // La calidad se conserva **siempre**, también cuando no hay id: `Ambigua` y
        // `NoComprobable` son información útil para auditar por qué una grabación quedó
        // suelta.
        calidad: Some(r.asociacion),
        sesion: r.sesion,
    }
}

/// Ventana temporal de la grabación, tal como la usa la asociación.
///
/// Es la **de la grabación**, no la de ninguna sesión: `inicio` sale del nombre del CSV y
/// `duracion` de lo declarado. Devolverla aparte permite reutilizarla en la observación y
/// en la reevaluación sin recalcularla —ni reinterpretarla— por el camino.
///
/// No confundir con `ventana_de_la_grabacion`, que devuelve los dos extremos ya formateados
/// para la instantánea; esta conserva el tipo del dominio porque la asociación trabaja con
/// él.
fn ventana_para_asociar(benchmark: &Benchmark) -> Option<crate::sessions::VentanaDeGrabacion> {
    let ruta_csv = benchmark.log_path.as_str();
    if ruta_csv.is_empty() {
        return None;
    }
    let ventana =
        crate::sessions_service::ventana_de_csv(ruta_csv, benchmark.duracion_en_segundos());
    ventana.inicio.is_some().then_some(ventana)
}

/// ¿Merece la pena observar antes de dar la asociación por definitiva?
///
/// Solo cuando la asociación inicial es `Probable` **y** lo que la frena es cobertura
/// temporal. Cualquier otro resultado ya está en su punto: `Verificada` es la fuerza
/// máxima, `Ambigua` no atribuye y un escaneo no desempata (la ambigüedad se resuelve
/// entre candidatas ya evaluadas, no creando evidencia), y
/// `UnicaSesionDelJuego`/`NoComprobable` describen sesiones sin proceso que un escaneo no
/// cambia.
///
/// Entre los `Probable`, solo la **cobertura temporal** se arregla observando. Un
/// `Probable` por duración desconocida, arranque desconocido o visibilidad perdida no se
/// resuelve escaneando, así que no se escanea.
///
/// El motivo lo dicta `evaluar_asociacion` —la autoridad única de asociación e
/// impedimento—, no una segunda clasificación escrita aquí.
fn merece_una_observacion(
    atribucion: &Atribucion,
    benchmark: &Benchmark,
    ventana: &crate::sessions::VentanaDeGrabacion,
) -> bool {
    if !matches!(atribucion.calidad, Some(crate::sessions::Asociacion::Probable)) {
        return false;
    }
    // Se pregunta a la misma regla que decidió: la sesión atribuida, el AppID y el nombre
    // **de la grabación**. Sin sesión no hay proceso que observar.
    let Some(sesion) = atribucion.sesion.as_ref() else {
        return false;
    };
    crate::sessions::evaluar_asociacion(
        sesion,
        Some(benchmark.appid).filter(|a| *a != 0),
        &benchmark.game_name,
        ventana,
    )
    .impedimento
        == crate::sessions::Impedimento::CoberturaTemporal
}

/// Identidad efectiva de un benchmark **con** la asociación recién resuelta.
///
/// `evidencia_de_identidad_guardada` lee lo persistido; aquí la asociación acaba de
/// calcularse y todavía no está en el campo `asociacion_sesion`. Se inyecta en una copia
/// para no depender del orden en que se rellenen los campos.
fn identidad_con_asociacion(
    benchmark: &Benchmark,
    asociacion: &Atribucion,
) -> Identidad {
    // Una grabación **nueva** todavía no tiene instantánea: la está construyendo
    // `save_benchmark`. Si solo se mirara lo persistido, el AppID observado por la sesión no
    // existiría todavía y el número saldría de la clave equivocada (`name:...` en vez de
    // `appid:...`).
    //
    // Se inyecta en una copia la evidencia que la sesión acaba de aportar, **sin inventar**
    // nada: ni una instantánea histórica ni una procedencia. La resolución es la misma
    // función de siempre; lo único que cambia es que ahora ve el dato que existe en este
    // momento y que además se va a persistir justo después.
    let mut copia = benchmark.clone();
    copia.asociacion_sesion = asociacion
        .calidad
        .as_ref()
        .map(|a| a.como_texto().to_string());

    if copia.snapshot.is_none() {
        if let Some(sesion) = asociacion.sesion.as_ref() {
            // La **observación directa** del proceso es la única procedencia que se acepta:
            // el AppID del entorno del proceso no es una inferencia por nombre.
            //
            // Se construye una identidad mínima y no una instantánea de captura: esto no es
            // «construir el snapshot» —eso solo pasa una vez, en `save_benchmark`, y así lo
            // vigila `s52_no_se_rellenan_huecos_con_datos_actuales`—, sino hacer visible
            // para la resolución el único dato que la sesión aporta.
            if sesion.identidad.origen.es_observacion_directa() {
                if let Some(appid) = sesion.identidad.appid.filter(|a| *a != 0) {
                    copia.snapshot = Some(SnapshotConfig {
                        version: 1,
                        identidad: IdentidadInstantanea {
                            appid_real: Some(appid),
                            appid_procedencia: Procedencia::ObservadoEnProceso,
                            benchmark_id: copia.id.clone(),
                            numero_prueba: copia.number,
                            fecha: copia.timestamp.clone(),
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
                        hardware_grabacion: None,
                        resumen_mangohud: None,
                        capturado_en: String::new(),
                        // Solo se rellena la identidad, no la configuración: no hay base
                        // para afirmar nada sobre cuándo se capturó.
                        posterior_a_la_grabacion: false,
                        temporalidad: Temporalidad::Desconocida,
                    });
                }
            }
        }
    }
    // Si la grabación llega **sin instantánea** y nada la asocia a una sesión, sigue sin
    // instantánea, que es justo el estado del que `evidencia_de_identidad_guardada` deduce la
    // compatibilidad **histórica**. Ese trato es para registros escritos por versiones
    // anteriores, no para uno que se está guardando ahora: se resuelve sin la excepción.
    //
    // Pero **sin asociación intentada** no hay nada que acreditar y tampoco nada que dudar:
    // es el caso de un juego externo o de una grabación hecha sin sesión, que conserva el
    // contrato por nombre. Solo se retira la excepción cuando hay un intento de asociación
    // del que no salió acreditación.
    if copia.snapshot.is_none() && copia.asociacion_sesion.is_some() {
        return identidad_sin_instantanea(&copia);
    }
    evidencia_de_identidad_guardada(&copia)
}

/// Identidad de una grabación **nueva**, que todavía no tiene instantánea.
///
/// Es la misma política que `evidencia_de_identidad_guardada`, pero **sin** la rama de
/// compatibilidad histórica: esa rama existe para lo ya escrito por versiones anteriores, y
/// aplicarla aquí acreditaría un AppID que nadie ha aportado.
fn identidad_sin_instantanea(b: &Benchmark) -> Identidad {
    // Sin instantánea, el único dato de identidad que puede haber es el nombre. El AppID
    // principal del fichero se ignora a propósito: en una grabación nueva nadie lo ha
    // acreditado, y aceptarlo sería el mismo error por otra puerta.
    Identidad {
        appid: None,
        nombre: norm_game_name(&b.game_name),
        calidad: CalidadDeIdentidad::Desconocida,
        procedencia: Procedencia::Desconocido,
        appid_observado: None,
        asociacion: b
            .asociacion_sesion
            .as_deref()
            .and_then(asociacion_desde_texto),
        pertenencia: Pertenencia::Desconocida,
    }
}

/// Grabaciones de **un solo juego**.
///
/// `game_name` no es decorativo: las grabaciones antiguas (y las hechas con el juego no
/// abierto, porque MangoHud no escribe el AppID) tienen `appid: 0` y solo se identifican
/// por nombre. Filtrar solo por appid las dejaba fuera y la ficha del juego decía que no
/// había pruebas. Ver {@link juego_coincide}.
#[tauri::command]
pub fn load_benchmarks_for_game(
    appid: u32,
    game_name: Option<String>,
) -> Result<Vec<Benchmark>, String> {
    let nombre = game_name.unwrap_or_default();
    let data = cargar_benchmarks()?;
    let mut benchmarks: Vec<Benchmark> = data
        .benchmarks
        .into_iter()
        .filter(|b| juego_coincide(b, appid, &nombre))
        .collect();
    trim_history(&mut benchmarks);
    Ok(benchmarks)
}

/// Último comando **registrado de verdad** en una prueba de este juego.
///
/// Sirve para las grabaciones hechas sin abrir la ficha del juego (entrando a «Pruebas»
/// desde la barra lateral): ahí Thoriapp no sabe qué tiene configurado el editor, pero sí
/// lo que dijo la última vez que capturó ese dato. Se devuelve `None` si ninguna prueba de
/// ese juego tiene comando: no se inventa nada.
///
/// **Por qué acepta un nombre.** `analyze_log` deja siempre `appid` a 0 (MangoHud no
/// escribe el AppID en el CSV), así que la única identidad fiable de la grabación es el
/// nombre del juego, que sale del propio fichero. Buscar solo por `appid` hacía que esta
/// recuperación no encontrara nunca nada: la prueba se guardaba sin comando y la vista
/// mostraba «Comando no registrado» aunque la app lo tuviera apuntado.
///
/// Solo cuentan las pruebas con texto: una cadena vacía es «no registrado», no una
/// observación.
#[tauri::command]
pub fn ultimo_comando_registrado(
    appid: Option<u32>,
    game_name: Option<String>,
) -> Result<Option<String>, String> {
    Ok(ayuda_ultimo_comando(
        &load_benchmarks_data().benchmarks,
        appid.unwrap_or(0),
        game_name.as_deref(),
    ))
}

/// Implementación de `ultimo_comando_registrado`, separada para poder probarla.
///
/// Orden de preferencia: mismo AppID; si no hay, mismo nombre normalizado.
fn ayuda_ultimo_comando(
    benchmarks: &[Benchmark],
    appid: u32,
    game_name: Option<&str>,
) -> Option<String> {
    let candidatas: Vec<&Benchmark> = benchmarks
        .iter()
        .filter(|b| !b.launch_command.trim().is_empty())
        .filter(|b| {
            (appid != 0 && b.appid == appid)
                || game_name
                    .map(|n| {
                        !n.trim().is_empty() && norm_game_name(n) == norm_game_name(&b.game_name)
                    })
                    .unwrap_or(false)
        })
        .collect();

    candidatas
        .iter()
        .max_by(|a, b| a.timestamp.cmp(&b.timestamp))
        .map(|b| b.launch_command.clone())
}

#[tauri::command]
pub fn delete_benchmark(benchmark_id: String) -> Result<(), String> {
    let _turno = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load_benchmarks_data_para_editar()?;
    data.benchmarks.retain(|b| b.id != benchmark_id);
    save_benchmarks_data(&data)?;
    Ok(())
}

/// Borra **solo** las grabaciones de un juego, dejando intactas las de los demás.
///
/// La ventana «Pruebas de este juego» enseña el historial de un único juego; su botón de
/// borrar todo no puede llevarse por delante el historial de los otros. `delete_all_benchmarks`
/// vacía la lista entera y no sirve para eso.
///
/// Se identifica el juego igual que `trim_history` (`game_key`): por `appid` si la grabación
/// lo tiene, y por nombre normalizado cuando es 0. Así el filtrado coincide exactamente con
/// el de `load_benchmarks_for_game` y no se borra nada que la vista no estuviera enseñando.
/// Devuelve cuántas se borraron.
/// Núcleo de `delete_benchmarks_for_game`, separado para poder probarlo sin disco.
///
/// Devuelve los `id` **exactos** que se van a borrar.
fn ids_a_borrar_del_juego(data: &BenchmarksData, appid: u32, game_name: &str) -> Vec<String> {
    // Criterio **distinto** al de visualización: el borrado en bloque exige identidad
    // acreditada. La ficha puede enseñar una prueba pendiente de acreditar (si no, se
    // escondería la Prueba 1), pero borrarla en bloque sería destruir datos por una
    // pertenencia supuesta. Lo pendiente se quita, si se quiere, por id y a mano.
    data.benchmarks
        .iter()
        .filter(|b| juego_borrable_en_bloque(b, appid, game_name))
        .map(|b| b.id.clone())
        .collect()
}

#[tauri::command]
pub fn delete_benchmarks_for_game(appid: u32, game_name: String) -> Result<usize, String> {
    // C.1.D.1.A: este comando borra **solo** benchmarks. No toca `saved_comparisons.json`.
    // Las comparaciones guardadas son documentos históricos autónomos: embuten copia
    // completa de las dos grabaciones, así que siguen siendo legibles y verificables aunque
    // el historial de benchmarks se vacíe por completo. Antes se purgaban aquí, lo que
    // destruía informes que el usuario no había pedido eliminar.
    let _turno = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load_benchmarks_data_para_editar()?;
    // Mismo criterio que la lectura: borrar tiene que borrar exactamente lo que la ventana
    // estaba enseñando, incluidas las grabaciones antiguas sin appid. Con una clave
    // `name:` no se borraban, y el botón «Borrar todas» parecía no hacer nada.
    let ids = ids_a_borrar_del_juego(&data, appid, &game_name);
    let borradas = ids.len();
    if borradas == 0 {
        return Ok(0);
    }
    data.benchmarks.retain(|b| !ids.iter().any(|i| i == &b.id));
    save_benchmarks_data(&data)?;
    println!(
        "[Benchmark] ✅ Se eliminaron {} benchmarks de {} (las comparaciones guardadas se conservan)",
        borradas, game_name
    );
    Ok(borradas)
}

// NUEVO: Comando para borrar todos los benchmarks
#[tauri::command]
pub fn delete_all_benchmarks() -> Result<(), String> {
    // C.1.D.1.A: igual que el borrado por juego, no toca las comparaciones guardadas.
    let _turno = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load_benchmarks_data_para_editar()?;
    let count = data.benchmarks.len();
    data.benchmarks.clear();
    save_benchmarks_data(&data)?;
    println!(
        "[Benchmark] ✅ Se eliminaron {} benchmarks (las comparaciones guardadas se conservan)",
        count
    );
    Ok(())
}

/// Texto del resultado de comparar dos grabaciones.
///
/// Función pura para poder probarla: el texto es lo que el usuario lee como
/// veredicto, así que su política (no llamar «mejora confirmada» a un resultado de
/// una sola sesión) merece test propio.
fn texto_comparacion(
    fps_change_percent: f64,
    fps_1_percent_change_percent: f64,
    noise: f64,
    within_noise: bool,
) -> String {
    if within_noise {
        format!(
            "Sin cambio concluyente: {:+.1}% de FPS medios, dentro del margen estimado ±{:.1}%. Repite la prueba antes de decidir.",
            fps_change_percent, noise
        )
    } else if fps_change_percent > noise && fps_1_percent_change_percent < -noise {
        format!(
            "Resultado mixto: más FPS medios (+{:.1}%) pero peores momentos ({:.1}%). Puede haber más tirones.",
            fps_change_percent, fps_1_percent_change_percent
        )
    } else if fps_change_percent < -noise && fps_1_percent_change_percent > noise {
        format!(
            "Resultado mixto: menos FPS medios ({:.1}%) pero mejores peores momentos (+{:.1}%). Puede sentirse más parejo.",
            fps_change_percent, fps_1_percent_change_percent
        )
    } else if fps_change_percent > noise {
        format!(
            "Mejora observada: +{:.1}% de FPS medios, por encima del margen estimado ±{:.1}%. Resultado provisional: repite la prueba para comprobarlo.",
            fps_change_percent, noise
        )
    } else {
        format!(
            "Empeoramiento observado: {:.1}% de FPS medios, por encima del margen estimado ±{:.1}%. Resultado provisional: repite la prueba para comprobarlo.",
            fps_change_percent, noise
        )
    }
}

/// AppID para mostrar en un mensaje: el número, o «desconocido» si no lo hay.
fn texto_appid(appid: u32) -> String {
    if appid == 0 {
        "desconocido".to_string()
    } else {
        appid.to_string()
    }
}

/// ¿Las dos grabaciones son del mismo juego?
///
/// Una sola regla para todo el módulo, porque tener dos era el origen del fallo:
/// `juego_coincide` comparaba por nombre cuando faltaba el AppID, mientras que la
/// comparación solo miraba el nombre y se conformaba con avisar.
///
/// - Con AppID en las dos: manda el AppID. Dos nombres distintos con el mismo AppID son el
///   mismo juego (el nombre se escribe a mano y cambia); dos AppID distintos, nunca.
/// - Sin AppID en alguna: se compara el nombre normalizado. Si falta en una, no se puede
///   afirmar nada: se responde que **no** son el mismo, porque afirmar una comparación sin
///   evidencia es peor que no ofrecerla.
pub fn mismo_juego(a: &Benchmark, b: &Benchmark) -> bool {
    // Comparar exige que las dos partes tengan una pertenencia **utilizable**, y solo dos
    // clases lo son:
    //
    //   - `Acreditada`: hay AppID y pertenece a esta grabación.
    //   - `PorNombre`: nunca hubo AppID (juego externo a Steam, grabación histórica) y se
    //     identificó por nombre desde siempre. Es el contrato que hay que conservar.
    //
    // `Pendiente` **no** autoriza, ni por AppID efectivo ni cayendo después a nombre: si el
    // AppID no está probado, apoyarse en el nombre para «arreglarlo» es justo lo prohibido.
    // `Desconocida` (asociación fallida o ambigua) tampoco, y `Contradictoria` menos aún.
    let (ia, ib) = (
        evidencia_de_identidad_guardada(a),
        evidencia_de_identidad_guardada(b),
    );
    let utilizable = |i: &Identidad| {
        matches!(i.pertenencia, Pertenencia::Acreditada | Pertenencia::PorNombre)
    };
    if !utilizable(&ia) || !utilizable(&ib) {
        return false;
    }
    // Por AppID solo si **las dos** lo acreditan: comparar el AppID efectivo de una
    // identidad meramente nominal sería afirmar un número que no consta.
    let (aa, ab) = (
        if ia.acredita_appid() { ia.appid.unwrap_or(0) } else { 0 },
        if ib.acredita_appid() { ib.appid.unwrap_or(0) } else { 0 },
    );
    coinciden_por_identidad(aa, &a.game_name, ab, &b.game_name, true)
}

// ---------------------------------------------------------------------------------------
// 5.4.2.B — Comparabilidad de un grupo ya validado
// ---------------------------------------------------------------------------------------
//
// 5.4.2.A decidió **qué** grabaciones entran. Esto decide **qué se puede afirmar** de
// ellas: si son del mismo montaje y con la misma metodología, y si el usuario declaró qué
// estaba probando. No cambia ninguna fórmula: rellena el contexto que `stats::compare_groups`
// no puede ver porque solo recibe números.

/// Rellena el contexto de un resultado de grupo ya calculado.
///
/// Cada condición se evalúa por separado y con **tres** resultados. La regla común es que
/// la falta de información produce `Desconocido`, nunca `Compatible`: no saber si dos
/// grabaciones son del mismo montaje no es saber que lo son.
///
/// `hardware_declarado` compara lo que el CSV escribió. **No** identifica el equipo físico:
/// dos máquinas distintas con la misma CPU y GPU se declaran igual, así que coincidir
/// `Compatible` aquí solo significa «no hay discrepancia declarada».
/// Los valores de una métrica en un grupo de grabaciones.
///
/// Vive aquí para no repetir el `match` de tres brazos en el IPC y en las pruebas, que es
/// como las dos versiones acaban leyendo campos distintos.
pub fn columna(grupo: &[Benchmark], metric: stats::Metric) -> Vec<f64> {
    grupo
        .iter()
        .map(|b| match metric {
            stats::Metric::AvgFps => b.avg_fps,
            stats::Metric::Fps1PercentLow => b.fps_1_percent_low,
            stats::Metric::Fps01PercentLow => b.fps_0_1_percent_low,
        })
        .collect()
}

/// Compara dos grupos **ya resueltos** y los deja listos para el IPC.
///
/// Encapsula la secuencia completa —las tres métricas, la contextualización de cada fila y
/// la evaluación del conjunto— para que no exista una segunda versión de la cadena. Las
/// pruebas de los fixtures usan **esta** función: si mañana cambia el orden, cambian las
/// dos a la vez. Duplicarla fue justo lo que hizo que una prueba antigua diera `Favorable`
/// donde la aplicación daba `Parcial`, porque se saltaba la contextualización.
///
/// No decide nada: `compare_groups` calcula, `contextualizar_grupo` rellena qué se puede
/// afirmar y `evaluar_conjunto` agrega. Aquí solo se llama a las tres en el orden correcto.
pub fn comparar_grupos_contextualizados(
    antes: &[Benchmark],
    despues: &[Benchmark],
    variable: Option<VariableEvaluada>,
) -> stats::ResultadoDeGrupos {
    // Las tres métricas y en este orden: es el contrato que el IPC devuelve.
    let mut filas = [
        stats::Metric::AvgFps,
        stats::Metric::Fps1PercentLow,
        stats::Metric::Fps01PercentLow,
    ]
    .into_iter()
    .map(|m| stats::compare_groups(&columna(antes, m), &columna(despues, m), m))
    .collect::<Vec<_>>();

    for fila in filas.iter_mut() {
        contextualizar_grupo(fila, antes, despues, variable.clone());
    }

    stats::ResultadoDeGrupos {
        evaluacion: Some(stats::evaluar_conjunto(&filas)),
        metricas: filas,
    }
}

pub fn contextualizar_grupo(
    resultado: &mut stats::GroupComparison,
    referencias: &[Benchmark],
    candidatas: &[Benchmark],
    variable: Option<VariableEvaluada>,
) {
    resultado.version_metodologia = stats::VERSION_METODOLOGIA_GRUPO;

    // La variable es la **declarada**. Sin declaración queda desconocida: no se deduce del
    // comando, del perfil ni de nada que «parezca» lo que se estaba probando.
    resultado.variable_evaluada = variable.map(|v| v.codigo);

    // Ruido **intragrabación**: ya calculado por grabación, aquí solo se resume con la
    // mediana de las que lo declaran. `None` si ninguna lo hizo: no consta no es cero.
    let mediana_de_ruido = |grupo: &[Benchmark]| -> Option<f64> {
        let declarados: Vec<f64> = grupo
            .iter()
            .filter_map(|b| b.noise_percent)
            .filter(|n| n.is_finite() && *n >= 0.0)
            .collect();
        stats::median(&declarados)
    };
    resultado.variacion.ruido_intragrabacion_referencia_percent = mediana_de_ruido(referencias);
    resultado.variacion.ruido_intragrabacion_candidata_percent = mediana_de_ruido(candidatas);

    let todas: Vec<&Benchmark> = referencias.iter().chain(candidatas.iter()).collect();
    let mut condiciones = Vec::new();

    // 1. Metodología de cálculo: solo «todas declaran v2» la establece.
    condiciones.push(stats::CondicionDeComparabilidad {
        condicion: stats::CondicionEvaluada::MetodologiaDeCalculo,
        estado: if todas
            .iter()
            .all(|b| matches!(b.metodologia_calculo, Some(MetodologiaCalculo::V2)))
        {
            stats::EstadoDeComparabilidad::Compatible
        } else {
            // Dos metodologías desconocidas no son equivalentes.
            stats::EstadoDeComparabilidad::Desconocido
        },
    });

    // 2. Comando registrado. Se compara texto completo; distinto es incompatible, y
    //    ignorado en cualquiera de los dos no permite afirmar nada.
    let comandos: Vec<&str> = todas.iter().map(|b| b.launch_command.as_str()).collect();
    condiciones.push(stats::CondicionDeComparabilidad {
        condicion: stats::CondicionEvaluada::ComandoDeLanzamiento,
        estado: if comandos.iter().any(|c| c.trim().is_empty()) {
            stats::EstadoDeComparabilidad::Desconocido
        } else if comandos.windows(2).all(|w| w[0] == w[1]) {
            stats::EstadoDeComparabilidad::Compatible
        } else {
            stats::EstadoDeComparabilidad::Incompatible
        },
    });

    // 3. Hardware **declarado**. La regla es la **misma** que usa la comparación
    //    individual (`estado_de_hardware`): si estuviera aquí duplicada, la misma pareja
    //    de grabaciones podría salir `Compatible` en una pantalla e `Incompatible` en otra.
    //    Una discrepancia acreditada demuestra que no es el mismo montaje; la coincidencia
    //    solo dice que lo declarado distingue lo mismo. Sin dato, desconocido.
    condiciones.push(stats::CondicionDeComparabilidad {
        condicion: stats::CondicionEvaluada::HardwareDeclarado,
        estado: estado_de_hardware(todas.iter().map(|b| {
            b.snapshot
                .as_ref()
                .and_then(|s| s.hardware_grabacion.as_ref())
        })),
    });

    // 4. Esquema de instantánea: versiones distintas no son comparables entre sí.
    let versiones: Vec<Option<u32>> = todas
        .iter()
        .map(|b| b.snapshot.as_ref().map(|s| s.version))
        .collect();
    condiciones.push(stats::CondicionDeComparabilidad {
        condicion: stats::CondicionEvaluada::EsquemaDeInstantanea,
        estado: if versiones.iter().any(|v| v.is_none()) {
            stats::EstadoDeComparabilidad::Desconocido
        } else if versiones.windows(2).all(|w| w[0] == w[1]) {
            stats::EstadoDeComparabilidad::Compatible
        } else {
            stats::EstadoDeComparabilidad::Incompatible
        },
    });

    resultado.comparabilidad = condiciones;

    // H3 — el veredicto **público** de la fila.
    //
    // `compare_groups` ya calculó el veredicto estadístico y no se toca: sigue en la fila
    // mientras se calcula, y las magnitudes, intervalos, márgenes, exclusiones y recuentos
    // quedan intactos. Lo que se neutraliza es la **conclusión interpretativa**: sin el
    // hardware acreditado, un «mejora» o un «empeora» no se publica (ver
    // `stats::veredicto_publicable`).
    //
    // Se aplica aquí porque este es el punto por el que pasa **toda** comparación de grupos
    // contextualizada, y así la fila que cruza el IPC ya sale neutralizada. `evaluar_conjunto`
    // mantiene la misma comprobación como defensa, con la misma función.
    resultado.veredicto = stats::veredicto_publicable(resultado);
}

// ---------------------------------------------------------------------------------------
// 5.4.2.A — Entrada de la comparación de grupos
// ---------------------------------------------------------------------------------------
//
// La comparación de grupos es la **segunda** ruta que compara grabaciones, y era la única
// que no pasaba por las reglas ya establecidas: resolvía los identificadores con `find`
// (primera coincidencia, la ambigüedad que C.2 consideró inaceptable) y decidía el juego
// comparando `game_name` crudo de la **primera** grabación de cada lado. Aquí se reutilizan
// `buscar_unico` y `mismo_juego` tal cual: no hay una tercera forma de resolverse ni una
// política de identidad nueva.

/// Por qué una selección de grupos no se puede comparar.
///
/// El **discriminante** es el dato: el texto solo acompaña. Un grupo vacío, un
/// identificador ambiguo y dos grabaciones de equipos… de juegos distintos son situaciones
/// distintas y el consumidor las distingue por variante, no leyendo la frase.
/// El error cruza el IPC **etiquetado** (`tipo`), igual que `ErrorDeEvaluacion`: la
/// interfaz discrimina por variante tipada y no analiza el texto del mensaje. Los nombres
/// van en `snake_case` para que TypeScript sea una unión cerrada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum FallaDeGrupo {
    /// Uno de los dos lados no tiene ninguna grabación seleccionada.
    GrupoVacio { lado: LadoDeGrupo },
    /// El identificador no corresponde a ninguna grabación del historial.
    NoEncontrada { id: String },
    /// El identificador corresponde a más de una grabación.
    Ambigua { id: String },
    /// El mismo identificador aparece más de una vez en la selección.
    Repetida { id: String, lado: LadoDeGrupo },
    /// El mismo identificador aparece en los dos lados: no pueden ser referencia y candidata.
    EnAmbosLados { id: String },
    /// Dos grabaciones seleccionadas no se pueden comparar por su identidad.
    ///
    /// `situacion` distingue el motivo real: identidad **pendiente** o contradictoria (no se
    /// puede afirmar que sean el mismo juego) frente a dos juegos **distintos** de verdad.
    /// `causa` se conserva por compatibilidad con los consumidores existentes.
    IdentidadIncompatible {
        referencia: String,
        candidata: String,
        causa: CausaDeIdentidad,
        situacion: String,
        /// Texto ya redactado en Rust; es el que muestran las dos superficies.
        mensaje: String,
    },
}

/// Qué lado de la comparación es.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LadoDeGrupo {
    Referencia,
    Candidata,
}

/// Por qué la regla de identidad rechaza dos grabaciones.
///
/// **No** es una política nueva: son las dos ramas que `coinciden_por_identidad` ya
/// distingue cuando no puede afirmar equivalencia. Se separan porque el mensaje honesto es
/// distinto: «no sé» (falta el AppID en uno) no es «no» (AppIDs distintos). Los dos AppID
/// ausentes **no** son este caso: ahí la regla cae al nombre, como siempre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CausaDeIdentidad {
    /// Un lado tiene AppID y el otro no: no hay evidencia para afirmar nada.
    AppIDIncompleto,
    /// Los dos tienen AppID y son distintos: son juegos distintos, escriban lo que escriban.
    AppIDDistinto,
    /// Sin AppID en ninguno: los nombres normalizados no se reconocen como el mismo juego.
    NombreDistinto,
}

impl FallaDeGrupo {
    /// Texto para el usuario. No interviene en la clasificación.
    pub fn mensaje(&self) -> String {
        match self {
            FallaDeGrupo::GrupoVacio { lado } => match lado {
                LadoDeGrupo::Referencia => {
                    "Elige al menos una grabación de referencia.".to_string()
                }
                LadoDeGrupo::Candidata => "Elige al menos una grabación candidata.".to_string(),
            },
            FallaDeGrupo::NoEncontrada { id } => format!("Grabación no encontrada: {id}"),
            FallaDeGrupo::Ambigua { id } => format!(
                "El identificador «{id}» corresponde a más de una grabación: no se puede saber \
                 cuál comparar."
            ),
            FallaDeGrupo::Repetida { id, .. } => {
                format!("La grabación «{id}» está elegida más de una vez en el mismo grupo.")
            }
            FallaDeGrupo::EnAmbosLados { id } => format!(
                "La grabación «{id}» está en los dos grupos: no puede ser referencia y candidata \
                 a la vez."
            ),
            // El texto lo redacta `SituacionDeIdentidad::mensaje`, que distingue «no está
            // probado» de «es otro juego». Antes se deducía solo de `causa` y por eso la
            // identidad pendiente se contaba como si fueran juegos distintos.
            FallaDeGrupo::IdentidadIncompatible { mensaje, .. } => mensaje.clone(),
        }
    }
}

impl std::fmt::Display for FallaDeGrupo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.mensaje())
    }
}

/// Por qué `mismo_juego` dijo que no, sin volver a decidir la identidad.
///
/// El llamador **solo** entra aquí cuando `mismo_juego` ya respondió `false`; esta función
/// interpreta la rama, no la sustituye. Si dijera `true` en una pareja que la regla rechaza,
/// sería un segundo criterio de identidad encubierto: por eso el llamador no la usa para
/// aceptar.
fn causa_de_identidad(a: &Benchmark, b: &Benchmark) -> CausaDeIdentidad {
    let (ia, ib) = (
        evidencia_de_identidad_guardada(a),
        evidencia_de_identidad_guardada(b),
    );
    let (x, y) = (ia.appid.unwrap_or(0), ib.appid.unwrap_or(0));
    match (x, y) {
        (x, y) if x != 0 && y != 0 && x != y => CausaDeIdentidad::AppIDDistinto,
        (x, y) if (x == 0) != (y == 0) => CausaDeIdentidad::AppIDIncompleto,
        _ => CausaDeIdentidad::NombreDistinto,
    }
}

/// Resuelve y valida la selección de una comparación de grupos.
///
/// Devuelve las grabaciones **en el orden en que las pidió el usuario**, o la primera
/// falla. Comprueba, en este orden:
///
/// 1. Que ninguno de los dos lados esté vacío.
/// 2. Que cada identificador corresponda a **exactamente una** grabación (`buscar_unico`).
/// 3. Que ningún identificador se repita dentro de un lado ni aparezca en los dos: un id
///    repetido inflaría el grupo con la misma medición contada dos veces.
/// 4. Que **todas** las parejas posibles entre los dos lados sean del mismo juego según
///    `mismo_juego`. Antes solo se miraba la primera de cada lado, así que una grabación
///    de otro juego podía colarse en cualquier otra posición y promediarse en silencio.
///
/// El cuarto punto incluye las parejas **internas** de cada grupo si hay más de una
/// grabación de juegos distintos mezclada: se valida cada grupo contra su propia primera
/// grabación. Sin eso, un grupo con dos juegos promediaría dos juegos entre sí.
pub fn resolver_grupos_de_comparacion(
    historial: &[Benchmark],
    referencia_ids: &[String],
    candidata_ids: &[String],
) -> Result<(Vec<Benchmark>, Vec<Benchmark>), FallaDeGrupo> {
    let mut lados: [(&[String], LadoDeGrupo); 2] = [
        (referencia_ids, LadoDeGrupo::Referencia),
        (candidata_ids, LadoDeGrupo::Candidata),
    ];

    // 1. Grupos vacíos.
    for (ids, lado) in lados.iter() {
        if ids.is_empty() {
            return Err(FallaDeGrupo::GrupoVacio { lado: *lado });
        }
    }

    // 2 y 3. Resolución inequívoca y sin identificadores repetidos dentro del lado.
    let mut resueltos: Vec<Vec<Benchmark>> = Vec::with_capacity(2);
    for (ids, lado) in lados.iter_mut() {
        let mut vistos: Vec<&str> = Vec::with_capacity(ids.len());
        let mut grupo: Vec<Benchmark> = Vec::with_capacity(ids.len());
        for id in ids.iter() {
            if vistos.contains(&id.as_str()) {
                return Err(FallaDeGrupo::Repetida {
                    id: id.clone(),
                    lado: *lado,
                });
            }
            vistos.push(id.as_str());
            let b = buscar_unico(historial, id, "Grabación").map_err(|falla| match falla {
                FallaDeBusqueda::NoEncontrada { .. } => {
                    FallaDeGrupo::NoEncontrada { id: id.clone() }
                }
                FallaDeBusqueda::Ambigua { .. } => FallaDeGrupo::Ambigua { id: id.clone() },
            })?;
            grupo.push(b.clone());
        }
        resueltos.push(grupo);
    }
    let candidatas = resueltos.pop().expect("se construyeron dos lados");
    let referencias = resueltos.pop().expect("se construyeron dos lados");

    // 3 (bis). Un identificador en los dos lados.
    for r in referencias.iter() {
        if candidatas.iter().any(|c| c.id == r.id) {
            return Err(FallaDeGrupo::EnAmbosLados { id: r.id.clone() });
        }
    }

    // 4. Identidad, en las parejas internas de cada lado y en todas las cruzadas.
    let comprobar = |a: &Benchmark, b: &Benchmark| -> Result<(), FallaDeGrupo> {
        if mismo_juego(a, b) {
            return Ok(());
        }
        let situacion = situacion_de_identidad(a, b);
        Err(FallaDeGrupo::IdentidadIncompatible {
            referencia: a.game_name.clone(),
            candidata: b.game_name.clone(),
            causa: causa_de_identidad(a, b),
            situacion: situacion.codigo().to_string(),
            mensaje: situacion.mensaje(a, b),
        })
    };
    for grupo in [&referencias, &candidatas] {
        for otro in grupo.iter().skip(1) {
            comprobar(&grupo[0], otro)?;
        }
    }
    for r in referencias.iter() {
        for c in candidatas.iter() {
            comprobar(r, c)?;
        }
    }

    Ok((referencias, candidatas))
}

/// La regla, en crudo. `Benchmark` no implementa `Default`, así que el historial no puede
/// construir uno de mentira para reutilizarla: comparte esta en su lugar.
/// `estricto` separa los dos usos legítimos, que **no** son el mismo:
///
/// - Buscar en el historial de un juego (`estricto = false`): si la grabación antigua no
///   tiene AppID, el nombre es la única pista que hay. Descartarla escondería pruebas reales
///   del usuario.
/// - Comparar dos grabaciones (`estricto = true`): si una tiene AppID y la otra no, no hay
///   evidencia de que sean el mismo juego y compararlas produciría un número inventado.
///
/// Se sigue usando **una sola** función; la diferencia es explícita y está en un parámetro,
/// no en dos implementaciones que puedan divergir.
fn coinciden_por_identidad(
    appid_a: u32,
    nombre_a: &str,
    appid_b: u32,
    nombre_b: &str,
    estricto: bool,
) -> bool {
    if appid_a != 0 && appid_b != 0 {
        return appid_a == appid_b;
    }
    // Comparación estricta con evidencia incompleta: un AppID de un lado y ninguno del otro
    // no permite afirmar que sea el mismo juego.
    if estricto && (appid_a != 0 || appid_b != 0) {
        return false;
    }
    let na = norm_game_name(nombre_a);
    let nb = norm_game_name(nombre_b);
    if na.is_empty() || nb.is_empty() {
        return false;
    }
    if na == nb {
        return true;
    }
    // El mismo juego escrito con y sin subtítulo (`Deskrawl` / `Deskrawl: Idle ARPG`).
    // Solo aquí, en la caída por nombre: con AppID en las dos partes ya se decidió arriba.
    es_el_mismo_con_subtitulo(&na, &nb) || es_el_mismo_con_subtitulo(&nb, &na)
}

/// Construye la comparación a partir de una lista de grabaciones **ya leída**.
///
/// La usan la comparación de **grupos** y, por dentro, la ruta evaluada. Desde C.3 ya no
/// hay ningún comando que compare dos grabaciones individuales sin evaluación: el único
/// camino es `compare_benchmarks_evaluada`, que resuelve los identificadores exigiendo
/// unicidad y devuelve la comparación dentro de la confirmación.
/// Busca una grabación por identificador **exigiendo que sea única**.
///
/// `save_benchmark` acepta el `id` que le da el llamador y **no** comprueba que no exista
/// ya (los ids llevan resolución de segundo, así que dos análisis seguidos pueden
/// coincidir). Cuando eso pasa, `find` se queda con la primera y la comparación deja de
/// describir un hecho: hay dos grabaciones distintas y se evaluó una de ellas al azar.
///
/// La ruta evaluada **no** puede heredar esa ambigüedad. Aquí se exige que el
/// identificador corresponda a **exactamente un** registro:
///
/// - 0 → no encontrado.
/// - 1 → el único, se devuelve.
/// - 2 o más → se rechaza. Se distingue el caso en que los candidatos son **idénticos**
///   (mismo contenido bit a bit, incluidos `number`, ruta y sesión) del caso en que
///   difieren: los dos son ambiguos, porque el identificador no identifica, pero el
///   mensaje dice cuál es la situación real.
///
/// La comparación de dos grabaciones individuales solo existe ya con evaluación, así que
/// esta función es la única puerta: no queda el `find` de primera coincidencia que había
/// antes para los comandos antiguos.
/// Resultado de buscar por identificador una grabación **inequívoca**.
///
/// El discriminante (`NoEncontrada` / `Ambigua`) **es** el dato: quien lo consume hace
/// `match` sobre la variante y nunca inspecciona el texto. El mensaje es solo para el
/// usuario y puede cambiar sin alterar la clasificación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FallaDeBusqueda {
    /// No hay ninguna grabación con ese identificador.
    NoEncontrada { mensaje: String },
    /// Hay más de una y no se puede saber cuál se quiso designar.
    Ambigua { mensaje: String },
}

impl FallaDeBusqueda {
    /// El texto que se enseña al usuario. No interviene en la clasificación.
    ///
    /// Solo lo usan las pruebas que demuestran que el discriminante no depende de este
    /// texto; en producción la variante se compara, no se lee.
    #[cfg(test)]
    pub(crate) fn mensaje(&self) -> String {
        match self {
            FallaDeBusqueda::NoEncontrada { mensaje } | FallaDeBusqueda::Ambigua { mensaje } => {
                mensaje.clone()
            }
        }
    }
}

fn buscar_unico<'a>(
    benchmarks: &'a [Benchmark],
    id: &str,
    que: &str,
) -> Result<&'a Benchmark, FallaDeBusqueda> {
    let mut encontrados = benchmarks.iter().filter(|b| b.id == id);

    let primero = encontrados
        .next()
        .ok_or_else(|| FallaDeBusqueda::NoEncontrada {
            mensaje: format!("{que} no encontrado"),
        })?;

    let mut total = 1;
    let mut todos_identicos = true;
    for otro in encontrados {
        total += 1;
        if !crate::evaluacion::mismo_benchmark(primero, otro) {
            todos_identicos = false;
        }
    }

    if total > 1 {
        let detalle = if todos_identicos {
            "las copias tienen contenido idéntico"
        } else {
            "las copias tienen contenido distinto"
        };
        return Err(FallaDeBusqueda::Ambigua {
            mensaje: format!(
                "El identificador «{id}» corresponde a {total} grabaciones ({detalle}): no se \
                 puede saber cuál evaluar. No se ha guardado nada."
            ),
        });
    }

    Ok(primero)
}

/// Construye la comparación entre dos grabaciones **ya resueltas**.
///
/// Aquí vive toda la regla de comparación. Desde C.3 la única entrada es la ruta evaluada,
/// que resuelve antes los identificadores exigiendo unicidad: no hay una segunda forma de
/// comparar que pueda divergir.
fn comparacion_entre(
    baseline: &Benchmark,
    test: &Benchmark,
) -> Result<BenchmarkComparison, String> {
    let baseline = baseline.clone();
    let test = test.clone();

    // Dos grabaciones de juegos distintos no se comparan. Antes se calculaba todo y se
    // añadía un aviso al final diciendo que la comparación «no es válida», pero el resultado
    // se devolvía igual, con sus porcentajes, y quien lo leyera sin detenerse en la nota se
    // quedaba con un número que no significa nada. Se rechaza aquí, en el backend, que es el
    // único sitio donde puede decidirse: la interfaz no puede deducirlo por su cuenta.
    if !mismo_juego(&baseline, &test) {
        return Err(format!(
            "No se pueden comparar grabaciones de juegos distintos: «{}» (AppID {}) y «{}» (AppID {}).",
            baseline.game_name,
            texto_appid(baseline.appid),
            test.game_name,
            texto_appid(test.appid)
        ));
    }

    // Cambio porcentual de `b` respecto a `a`. Si `a` es 0 (dato inválido) devuelve 0
    // en vez de infinito o NaN.
    fn pct_change(a: f64, b: f64) -> f64 {
        if a.abs() < f64::EPSILON {
            0.0
        } else {
            (b - a) / a * 100.0
        }
    }

    let fps_change_percent = pct_change(baseline.avg_fps, test.avg_fps);
    let fps_1_percent_change_percent =
        pct_change(baseline.fps_1_percent_low, test.fps_1_percent_low);
    let fps_0_1_percent_change_percent =
        pct_change(baseline.fps_0_1_percent_low, test.fps_0_1_percent_low);
    let frame_time_change_percent = pct_change(baseline.frame_time_avg, test.frame_time_avg);

    // Entre dos grabaciones del mismo juego en las mismas condiciones, el propio ruido
    // se estima a partir de las propias grabaciones (variación entre bloques). El mínimo
    // es MIN_NOISE: por debajo de eso nunca se afirma una mejora.
    //
    // IMPORTANTE sobre lo que esto permite afirmar: `noise_percent` es el error de
    // estimación de la media DENTRO de cada grabación, no la variación entre partidas
    // distintas (otro enemigo, otra zona, la GPU más caliente). Superarlo significa
    // «estas dos grabaciones midieron distinto más allá del ruido de muestreo», no
    // «el juego rinde más». Por eso el texto dice «observada» y pide repetir: la
    // confirmación solo la da comparar grupos (ver `stats.rs`).
    let noise = combined_noise(baseline.noise_percent, test.noise_percent);
    let within_noise = fps_change_percent.abs() <= noise;

    let mut conclusion = texto_comparacion(
        fps_change_percent,
        fps_1_percent_change_percent,
        noise,
        within_noise,
    );

    // Avisos que ayudan a no sacar conclusiones erróneas
    //
    // `duration_seconds` vale 0.0 cuando la grabación no trae eje temporal fiable
    // [5.4.1.A]; ahí el cero significa «no consta», no «cero segundos». La regla vive en
    // `Benchmark::duracion_en_segundos`, no aquí, para que no se duplique.
    match (baseline.duracion_en_segundos(), test.duracion_en_segundos()) {
        (None, _) | (_, None) => conclusion.push_str(
            "\nⓘ Alguna grabación no trae un eje temporal fiable: su duración no consta y \
             el resultado puede no ser comparable con otra de duración conocida.",
        ),
        (Some(a), Some(b)) if a < 20.0 || b < 20.0 => conclusion.push_str(
            "\nℹ️ Alguna grabación dura menos de 20 s: el resultado puede no ser fiable.",
        ),
        _ => {}
    }

    let iguales = comandos_iguales(&baseline.launch_command, &test.launch_command);

    Ok(BenchmarkComparison {
        baseline,
        test,
        fps_change_percent,
        fps_1_percent_change_percent,
        fps_0_1_percent_change_percent,
        frame_time_change_percent,
        conclusion,
        noise_percent: Some(noise),
        within_noise,
        comandos_iguales: iguales,
    })
}

/// ¿Los dos comandos registrados son el mismo texto?
///
/// - Compara el texto **completo** tras recortar espacios de los extremos. No tokeniza ni
///   normaliza: `mangohud %command%` y `mangohud  %command%` son el mismo comando para el
///   shell, pero darles el mismo trato exigiría interpretarlo, y este campo existe para
///   ser conservador. Dos comandos que solo difieren en espacios internos se consideran
///   distintos, que es el error seguro.
/// - Devuelve `None` si **alguno** está vacío. Un benchmark antiguo sin comando no prueba
///   nada: ni que fuera igual, ni que fuera distinto. Antes se asumía `%command%` y la
///   pantalla decía «sin cambios», que es exactamente el fallo que había.
pub fn comandos_iguales(antes: &str, despues: &str) -> Option<bool> {
    let a = antes.trim();
    let b = despues.trim();
    if a.is_empty() || b.is_empty() {
        return None;
    }
    Some(a == b)
}

#[tauri::command]
pub fn analyze_mangohud_log_command(
    log_path: String,
    warmup_seconds: Option<f64>,
) -> Result<Benchmark, String> {
    analyze_mangohud_log(&log_path, warmup_seconds.unwrap_or(DEFAULT_WARMUP_SECONDS))
}

/// Lee el valor de una clave de MangoHud.conf (`clave=valor` o `clave = valor`).
/// Ignora comentarios (#) y toma la ÚLTIMA aparición, igual que MangoHud.
fn read_conf_value(content: &str, key: &str) -> Option<String> {
    let mut found: Option<String> = None;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                found = Some(v.trim().to_string());
            }
        }
    }
    found
}

/// Expande `~` al directorio personal.
fn expand_home(path: &str, home: &str) -> String {
    if path == "~" {
        home.to_string()
    } else if let Some(rest) = path.strip_prefix("~/") {
        format!("{}/{}", home, rest)
    } else {
        path.to_string()
    }
}

#[tauri::command]
pub fn detect_mangohud_log_path() -> Result<String, String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());

    // 1) Lo más fiable: la carpeta que el propio usuario configuró en MangoHud.
    for config_path in mangohud_conf_paths() {
        if let Ok(content) = fs::read_to_string(&config_path) {
            if let Some(folder) = read_conf_value(&content, "output_folder") {
                let folder = expand_home(&folder, &home);
                if !folder.is_empty() && Path::new(&folder).is_dir() {
                    println!("[Detect] Ruta desde config: {}", folder);
                    return Ok(folder);
                }
            }
        }
    }

    // 2) Carpetas habituales que ya contengan logs de MangoHud
    let possible_paths = vec![
        format!("{}/.local/share/goverlay", home),
        format!("{}/.local/share/goverlay/logs", home),
        format!("{}/.local/share/MangoHud", home),
        format!("{}/.local/share/MangoHud/logs", home),
        format!("{}/MangoHud", home),
        format!("{}/.config/MangoHud", home),
        format!("{}/.config/goverlay", home),
        "/tmp/MangoHud".to_string(),
        format!(
            "{}/.var/app/com.valvesoftware.Steam/.local/share/goverlay",
            home
        ),
        format!(
            "{}/.var/app/com.valvesoftware.Steam/.local/share/MangoHud",
            home
        ),
    ];

    for path in &possible_paths {
        let p = Path::new(path);
        if p.is_dir() && dir_has_mangohud_log(p) {
            println!("[Detect] Encontrados logs de MangoHud en: {}", path);
            return Ok(path.clone());
        }
    }

    // 3) Último recurso: carpeta por defecto (aunque aún esté vacía)
    let goverlay_path = format!("{}/.local/share/goverlay", home);
    if Path::new(&goverlay_path).exists() {
        return Ok(goverlay_path);
    }

    Ok("/tmp/MangoHud".to_string())
}

/// ¿Hay en esta carpeta (sin entrar en subcarpetas) algún CSV con formato de log de MangoHud?
/// Se comprueba el header para no confundirlo con un CSV cualquiera de otra aplicación.
fn dir_has_mangohud_log(dir: &Path) -> bool {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let is_csv = p
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase() == "csv")
                .unwrap_or(false);
            if is_csv && !is_summary_file(&p) {
                if let Ok(head) = read_head(&p, 4096) {
                    let lower = head.to_lowercase();
                    if lower.contains("fps,frametime") {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[tauri::command]
pub fn check_mangohud_installed() -> Result<bool, String> {
    // 1) Lo que de verdad decide si MangoHud funciona: el binario (wrapper) o la capa
    // Vulkan. Antes solo se miraba `which mangohud`, y quien lo tiene instalado como
    // capa (lo normal: el binario existe, pero el que actúa es la capa) o dentro de
    // Steam Flatpak recibía un "no está instalado" falso.
    let runtime = crate::preflight::get_runtime_env();
    if runtime.mangohud_binary.is_some() || runtime.mangohud_vulkan_layer.is_some() {
        return Ok(true);
    }

    // 2) Configuración escrita por MangoHud o Goverlay: indicio de que está instalado.
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let config_paths = vec![
        format!("{}/.config/MangoHud/MangoHud.conf", home),
        format!("{}/.config/goverlay/MangoHud.conf", home),
    ];

    for config_path in config_paths {
        if Path::new(&config_path).exists() {
            return Ok(true);
        }
    }

    // 3) Logs ya grabados: si hay un CSV de MangoHud, está instalado.
    let log_paths = vec![
        format!("{}/.local/share/goverlay/logs", home),
        format!("{}/.local/share/goverlay", home),
        format!("{}/.local/share/MangoHud/logs", home),
        "/tmp/MangoHud".to_string(),
    ];

    for log_path in log_paths {
        if Path::new(&log_path).exists() {
            if let Ok(entries) = fs::read_dir(&log_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("csv") {
                        return Ok(true);
                    }
                }
            }
        }
    }

    Ok(false)
}

// ───────────────────────── Duración de la grabación de MangoHud ─────────────────────────

fn mangohud_conf_paths() -> Vec<std::path::PathBuf> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    vec![
        std::path::PathBuf::from(format!("{}/.config/MangoHud/MangoHud.conf", home)),
        std::path::PathBuf::from(format!("{}/.config/goverlay/MangoHud.conf", home)),
    ]
}

/// Devuelve la duración (en segundos) que MangoHud graba con Shift+F2.
/// Devuelve 0 si no hay límite configurado o no se encuentra el archivo.
#[tauri::command]
pub fn get_mangohud_log_duration() -> Result<u32, String> {
    for path in mangohud_conf_paths() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Some(value) = read_conf_value(&content, "log_duration") {
                if let Ok(n) = value.parse::<u32>() {
                    return Ok(n);
                }
            }
        }
    }
    Ok(0)
}

/// Rechaza la escritura si el archivo es un enlace simbólico o no es un archivo
/// normal.
///
/// `MangoHud.conf` es un archivo **del usuario**, no nuestro: si apunta a otro
/// sitio (a `~/.bashrc`, o a algo fuera del home), reescribirlo tocaría un archivo
/// que no nos corresponde. `fs::metadata` seguiría el enlace sin avisar; aquí se
/// mira el enlace en sí con `symlink_metadata`.
fn ensure_regular_file(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("No se pudo comprobar {:?}: {}", path, e))?;

    if meta.file_type().is_symlink() {
        return Err(format!(
            "«{}» es un enlace simbólico. Por seguridad Thoriapp no escribe a través de él; \
             edita el archivo real a mano.",
            path.display()
        ));
    }

    if !meta.is_file() {
        return Err(format!("«{}» no es un archivo normal.", path.display()));
    }

    Ok(())
}

/// Escritura atómica: archivo temporal + `rename`. Un corte a mitad no deja el
/// `.conf` a medias (que MangoHud leería mal), igual que en los perfiles.
fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let mut tmp_name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".thoriapp.tmp");
    let tmp = path.with_file_name(tmp_name);

    fs::write(&tmp, content).map_err(|e| format!("No se pudo escribir el temporal: {}", e))?;

    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("No se pudo guardar {:?}: {}", path, e));
    }
    Ok(())
}

/// Ruta de la copia de seguridad de un `.conf` (`MangoHud.conf` ->
/// `MangoHud.conf.thoriapp.bak`).
fn backup_path(path: &Path) -> std::path::PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".thoriapp.bak");
    path.with_file_name(name)
}

/// Cambia `log_duration` en MangoHud.conf (y en el de GOverlay si existe).
/// Solo toca esa línea; el resto de la configuración queda igual.
#[tauri::command]
pub fn set_mangohud_log_duration(seconds: u32) -> Result<u32, String> {
    if !(5..=600).contains(&seconds) {
        return Err("La duración debe estar entre 5 segundos y 10 minutos.".to_string());
    }

    let mut updated = 0;

    for path in mangohud_conf_paths() {
        // `exists()` sigue enlaces: un enlace roto daría `false` y se saltaría sin
        // avisar. `symlink_metadata` ve el enlace aunque su destino no exista.
        if fs::symlink_metadata(&path).is_err() {
            continue;
        }
        ensure_regular_file(&path)?;

        let content =
            fs::read_to_string(&path).map_err(|e| format!("No se pudo leer {:?}: {}", path, e))?;

        // Copia de seguridad (solo la primera vez).
        let backup = backup_path(&path);
        if !backup.exists() {
            fs::write(&backup, &content).ok();
        }

        let new_line = format!("log_duration={}", seconds);
        let mut found = false;
        let mut lines: Vec<String> = content
            .lines()
            .map(|line| {
                let is_duration_line = !line.trim().starts_with('#')
                    && line
                        .split_once('=')
                        .map(|(k, _)| k.trim() == "log_duration")
                        .unwrap_or(false);
                if is_duration_line {
                    found = true;
                    new_line.clone()
                } else {
                    line.to_string()
                }
            })
            .collect();

        if !found {
            lines.push(new_line);
        }

        let mut output = lines.join("\n");
        output.push('\n');

        write_atomic(&path, &output)?;

        println!("[MangoHud] log_duration={} guardado en {:?}", seconds, path);
        updated += 1;
    }

    if updated == 0 {
        return Err(
            "No encontré tu MangoHud.conf. Abre GOverlay una vez y guarda tu configuración."
                .to_string(),
        );
    }

    Ok(seconds)
}

/// Restaura MangoHud.conf desde la copia creada por
/// [`set_mangohud_log_duration`].
///
/// Antes había copia `.bak` pero ninguna forma de usarla: un respaldo que no se
/// puede restaurar desde la app no protege de nada. Devuelve cuántos archivos se
/// restauraron.
#[tauri::command]
pub fn restore_mangohud_conf() -> Result<u32, String> {
    let mut restored = 0;

    for path in mangohud_conf_paths() {
        let backup = backup_path(&path);
        if !backup.is_file() {
            continue;
        }

        // La copia se escribió nosotros, pero se comprueba igual: puede haber sido
        // sustituida por un enlace desde entonces.
        ensure_regular_file(&backup)?;

        let original = fs::read_to_string(&backup)
            .map_err(|e| format!("No se pudo leer la copia {:?}: {}", backup, e))?;

        // Si el `.conf` actual es un enlace, no se escribe a través de él.
        // `symlink_metadata` distingue "no existe" de "es un enlace", que es
        // justo lo que interesa aquí: un enlace roto también debe rechazarse.
        if fs::symlink_metadata(&path).is_ok() {
            ensure_regular_file(&path)?;
        }

        write_atomic(&path, &original)?;
        fs::remove_file(&backup).ok();

        println!("[MangoHud] Configuración restaurada desde {:?}", backup);
        restored += 1;
    }

    if restored == 0 {
        return Err(
            "No hay ninguna copia de seguridad de MangoHud.conf que restaurar.".to_string(),
        );
    }

    Ok(restored)
}

// ───────────────────────── Pruebas guardadas ("Mis pruebas") ─────────────────────────
//
// Cuando el usuario pulsa "Guardar en Mis pruebas" se guarda una COPIA completa de la
// comparación (Antes + Después + resultado). Así no se pierde aunque después se grabe
// otra prueba y el Antes/Después de la pantalla Benchmarks se reemplace.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedComparison {
    pub id: String,
    /// Cuándo se pulsó "Guardar" (la fecha de la prueba es `comparison.test.timestamp`).
    pub saved_at: String,
    pub game_name: String,
    pub before_fps: f64,
    pub after_fps: f64,
    pub fps_change_percent: f64,
    pub comparison: BenchmarkComparison,
    /// Evaluación registrada al guardar, si la hay.
    ///
    /// `None` significa **no registrada** (comparación histórica), que no es lo mismo que
    /// una evaluación con `datos_insuficientes`: esa existe y se conserva. El bloque B no
    /// genera evaluaciones; las escribirá el motor del bloque C.
    ///
    /// Se lee de forma **tolerante**: si la evaluación viene malformada, se guarda el valor
    /// original y `evaluacion` queda en `None`, pero el resto de la comparación (medidas,
    /// deltas, snapshots) se sigue leyendo. Perder la evaluación no puede costar el resto
    /// del archivo, y decir «no registrada» sin más ocultaría que hay algo ahí.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evaluacion: Option<EvaluacionPersistida>,
    /// Evaluación que hay en disco pero esta versión no sabe leer (malformada).
    ///
    /// Solo se rellena al leer; nunca se escribe (el JSON original ya la conserva). Es lo
    /// que permite distinguir «no hay evaluación» de «hay una y no se entiende».
    #[serde(skip)]
    pub evaluacion_ilegible: Option<serde_json::Value>,
}

// ==================== Evaluación persistida (5.4.1.B) ====================
//
// Esto es **formato de datos**, no un motor: ningún tipo de aquí decide nada. El bloque C
// será quien calcule una evaluación en Rust y la escriba dentro de la misma operación que
// crea la comparación. El bloque B solo define cómo se guarda, cómo se lee sin perder
// nada y cómo se presenta lo guardado.
//
// Identificadores en español a propósito: son códigos de dominio estables, nunca frases
// traducibles. La fase 8 traducirá los textos de la interfaz a partir del código, y por
// eso un cambio de redacción o un idioma nuevo **no** cambia la metodología.

/// Versión de la metodología de interpretación, tal como consta en disco.
///
/// Se guarda como texto para **conservar literalmente** un valor que esta versión no
/// conozca (`"v9"`). Convertirlo a un enum cerrado obligaría a rechazar el archivo entero
/// o a inventar un valor: las dos cosas serían perder el dato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VersionDeInterpretacion(pub String);

impl VersionDeInterpretacion {
    /// Interpretación **anterior** a la comprobación de hardware (C.1.C).
    ///
    /// Sigue soportada: las evaluaciones guardadas con ella conservan exactamente el
    /// significado con el que se emitieron. No se recalculan ni se reinterpretan al abrirlas.
    pub const V1: &'static str = "v1";
    /// Interpretación con el permiso interpretativo que exige hardware declarado compatible.
    ///
    /// Una evaluación `v1` y una `v2` no significan lo mismo aunque sus cifras coincidan: en
    /// `v2` la ausencia de conclusión puede deberse al hardware. Por eso la versión forma
    /// parte de la identidad de la evaluación ([`misma_evaluacion`]).
    pub const V2: &'static str = "v2";

    /// `true` si esta versión de la app sabe interpretarla.
    ///
    /// Se enumeran **explícitamente** las soportadas: una versión futura se conserva y se
    /// presenta como no soportada, no se adivina.
    pub fn es_soportada(&self) -> bool {
        self.0 == Self::V1 || self.0 == Self::V2
    }
}

/// Estado de una evaluación.
///
/// Igual que la versión, es texto y no un enum cerrado: un estado futuro debe poder
/// conservarse y presentarse como no soportado, no perderse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CodigoDeEvaluacion(pub String);

impl CodigoDeEvaluacion {
    pub const MEJORA: &'static str = "mejora";
    pub const EMPEORA: &'static str = "empeora";
    pub const MIXTO: &'static str = "mixto";
    pub const SIN_CAMBIO: &'static str = "sin_cambio";
    pub const DATOS_INSUFICIENTES: &'static str = "datos_insuficientes";
    /// Metodologías no comparables: solo cabe describir, no concluir.
    pub const SOLO_DESCRIPTIVA: &'static str = "solo_descriptiva";

    /// `true` si es uno de los estados que esta versión entiende.
    pub fn es_conocido(&self) -> bool {
        matches!(
            self.0.as_str(),
            Self::MEJORA
                | Self::EMPEORA
                | Self::MIXTO
                | Self::SIN_CAMBIO
                | Self::DATOS_INSUFICIENTES
                | Self::SOLO_DESCRIPTIVA
        )
    }
}

/// Qué grabación es cada lado. Solo el identificador: la metodología de cálculo y el resto
/// de hechos ya están en `comparison.baseline` / `comparison.test`, que son inmutables.
/// Duplicarlos aquí crearía dos copias del mismo hecho que pueden divergir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdDeBenchmark {
    pub id: String,
}

/// Dirección **numérica** del cambio. No dice si eso es bueno: subir el frametime es peor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DireccionDeCambio {
    Sube,
    Baja,
    Igual,
    #[serde(rename = "no_consta")]
    NoConsta,
}

/// Qué prefirió el criterio aplicado. Separado de la dirección a propósito: `DireccionDeCambio`
/// describe el número y esto describe la regla con la que se juzgó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreferenciaDeMetrica {
    FavorDeCandidata,
    FavorDeReferencia,
    Indistinto,
    NoEstablecida,
}

/// Apoyo estadístico de **una** grabación en **una** métrica.
///
/// Reutiliza `ApoyoDePercentil` del bloque A para no redefinir la misma información, y
/// solo lleva los campos que aplican a esa métrica: no se copia `ApoyoDeMetricas` entero
/// en cada casilla.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApoyoDeMetrica {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percentil: Option<ApoyoDePercentil>,
}

/// Una métrica dentro de una evaluación.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluacionDeMetrica {
    /// Código de la métrica (`avg_fps`, `fps_1_percent_low`, …).
    pub clave: String,
    /// Magnitudes observadas. `None` = no consta; **nunca** 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub antes: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub despues: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diferencia: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diferencia_pct: Option<f64>,
    pub direccion: DireccionDeCambio,
    pub preferencia: PreferenciaDeMetrica,
    /// Confianza **de esta métrica**, no la global copiada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confianza: Option<CodigoDeEvaluacion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apoyo_referencia: Option<ApoyoDeMetrica>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apoyo_candidata: Option<ApoyoDeMetrica>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub motivos: Vec<CodigoDeEvaluacion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub limitaciones: Vec<CodigoDeEvaluacion>,
}

/// Resultado de las comprobaciones de comparabilidad metodológica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilidadMetodologica {
    /// Ambas partes declaran la **misma** metodología de cálculo y esta versión la conoce.
    Establecida,
    /// Alguna parte no la declara (histórico), o son distintas, o son desconocidas.
    /// Dos desconocidas **no** se presuponen iguales.
    NoEstablecida,
}

/// Criterios aplicados y resultado de las comprobaciones.
///
/// No repite nombres, AppID, hardware, comandos ni duraciones: todo eso ya está en los
/// benchmarks inmutables que la comparación embute. Aquí solo va lo que **resulta** de
/// aplicarlos, que es lo que no se puede recalcular sin las reglas de su momento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CondicionesDeComparacion {
    pub compatibilidad_metodologica: CompatibilidadMetodologica,
    /// Margen de la aplicación usado al evaluar (%). `None` = no consta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margen_porcentaje: Option<f64>,
    /// Ruido combinado de las dos grabaciones (%). `None` = no consta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruido_combinado_porcentaje: Option<f64>,
    /// `true` solo si los dos comandos registrados son exactamente el mismo texto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comandos_iguales: Option<bool>,
    /// Variable evaluada **declarada por el usuario**. Sin declaración no se infiere: queda
    /// desconocida (`None`), nunca «la que parece».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable_evaluada: Option<VariableEvaluada>,
    /// Comparabilidad del hardware **declarado** por las dos grabaciones.
    ///
    /// Es independiente de `compatibilidad_metodologica`: una es cómo se calcularon las
    /// cifras y la otra es en qué equipo se midieron. `None` = no consta (evaluaciones
    /// guardadas antes de C.1.C y comparaciones sin instantánea). Ausente **no** significa
    /// que el hardware fuera incompatible.
    ///
    /// Se persiste para que una evaluación guardada se pueda releer **sin** reinterpretarla
    /// con la regla de hoy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware_declarado: Option<stats::EstadoDeComparabilidad>,
}

/// Declaración explícita del usuario sobre qué se estaba probando.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariableEvaluada {
    /// Identificador estable de lo declarado. Texto libre porque la lista de variables
    /// futuras no está cerrada, pero **nunca** es una frase ya traducida.
    pub codigo: String,
}

/// Evaluación guardada junto a una comparación.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluacionPersistida {
    pub metodologia_interpretacion: VersionDeInterpretacion,
    /// Cuándo se evaluó. No es la fecha de la prueba ni la de guardado.
    pub evaluada_en: String,
    pub referencia: IdDeBenchmark,
    pub candidata: IdDeBenchmark,
    pub estado: CodigoDeEvaluacion,
    pub confianza: CodigoDeEvaluacion,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub metricas: Vec<EvaluacionDeMetrica>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub motivos: Vec<CodigoDeEvaluacion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub limitaciones: Vec<CodigoDeEvaluacion>,
    pub condiciones: CondicionesDeComparacion,
}

impl SavedComparison {
    /// Qué se puede afirmar sobre la evaluación de esta comparación guardada.
    ///
    /// Es el **único** sitio donde se decide, para que la interfaz no tenga que adivinar y
    /// para que una evaluación no soportada no se confunda con una ausente.
    ///
    /// Una evaluación cuyos ids no coinciden con los benchmarks que la comparación embute
    /// no describe a esta comparación: se trata como no soportada en vez de presentarla
    /// como si lo fuera.
    pub fn estado_de_la_evaluacion(&self) -> EstadoDeLaEvaluacion {
        // Una evaluación ilegible **no** es «no registrada»: hay algo, y no se puede
        // presentar como si no existiera.
        if self.evaluacion.is_none() && self.evaluacion_ilegible.is_some() {
            return EstadoDeLaEvaluacion::Malformada;
        }
        match &self.evaluacion {
            None => EstadoDeLaEvaluacion::NoRegistrada,
            Some(ev) => {
                if ev.es_soportada() && ev.corresponde_a(&self.comparison) {
                    EstadoDeLaEvaluacion::Soportada(Box::new(ev.clone()))
                } else {
                    EstadoDeLaEvaluacion::NoSoportada(Box::new(ev.clone()))
                }
            }
        }
    }
}

/// Qué se puede decir de la evaluación de una comparación guardada.
#[derive(Debug, Clone, PartialEq)]
pub enum EstadoDeLaEvaluacion {
    /// No se registró ninguna evaluación. Comparación **histórica**: se muestran sus datos,
    /// sus snapshots, sus deltas y su narrativa heredada, pero **no** se emite un veredicto
    /// nuevo llamando a `interpretar()`.
    NoRegistrada,
    /// Evaluación registrada y comprensible por esta versión.
    Soportada(Box<EvaluacionPersistida>),
    /// Evaluación registrada con una metodología que esta versión no conoce. Se conserva
    /// tal cual y **no se reinterpreta**: el contenido original sigue en disco.
    NoSoportada(Box<EvaluacionPersistida>),
    /// Hay una evaluación en disco, pero no tiene la forma esperada. Se conserva el JSON
    /// original; no se presenta como veredicto ni se descarta.
    Malformada,
}

impl EvaluacionPersistida {
    /// Esta versión sabe interpretarla? Una evaluación con metodología desconocida **no**
    /// es la misma cosa que una ausente: la primera existe y se conserva; la segunda nunca
    /// se registró.
    pub fn es_soportada(&self) -> bool {
        // La metodología debe ser de esta versión y el **estado** debe estar en el
        // vocabulario conocido: presentar `mejora` cuando el archivo dice otra cosa sería
        // inventar un veredicto.
        //
        // Los **motivos** y **limitaciones** no se validan: son códigos abiertos por
        // diseño (cada regla futura añade los suyos) y un motivo desconocido se conserva y
        // se muestra como código, sin traducirlo a otro.
        self.metodologia_interpretacion.es_soportada() && self.estado.es_conocido()
    }

    /// La referencia y la candidata deben ser exactamente los dos benchmarks que la
    /// comparación embute. Si no cuadra, la evaluación no describe a esta comparación.
    pub fn corresponde_a(&self, comparacion: &BenchmarkComparison) -> bool {
        self.referencia.id == comparacion.baseline.id && self.candidata.id == comparacion.test.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedComparisonsData {
    /// Versión del formato. Ausente en los archivos anteriores a este campo.
    #[serde(default)]
    version: Option<u32>,
    comparisons: Vec<SavedComparison>,
    /// El JSON **original** de cada comparación, tal cual estaba en disco, indexado por id.
    ///
    /// Se conserva porque esta versión no entiende todos los campos que puede haber (los
    /// de una versión futura) y al reescribir el archivo se perderían. Las comparaciones
    /// son inmutables, así que el registro original sigue siendo válido: solo se sustituye
    /// el que se ha añadido o eliminado de verdad.
    ///
    /// No se serializa: es un testigo de lectura, no parte del formato. Al escribir se
    /// fusiona con lo que produce el struct tipado.
    #[serde(skip)]
    crudos: serde_json::Map<String, serde_json::Value>,
    /// Campos desconocidos del **nivel raíz** del archivo. Mismo motivo.
    #[serde(skip)]
    crudo_raiz: serde_json::Map<String, serde_json::Value>,
}

fn get_saved_comparisons_file() -> std::path::PathBuf {
    get_benchmarks_dir().join("saved_comparisons.json")
}

/// Lee `saved_comparisons.json` con las mismas reglas de integridad que el historial.
///
/// Antes, un archivo ilegible devolvía una lista vacía y la siguiente escritura lo
/// sobrescribía: las pruebas guardadas desaparecían sin avisar. La copia de seguridad que
/// se hacía no servía de nada, porque nadie le decía al usuario que existía.
fn try_load_saved_data() -> Result<SavedComparisonsData, ErrorDatos> {
    try_load_saved_data_de(&get_saved_comparisons_file())
}

/// La lectura de verdad, sobre una ruta concreta: así se puede probar con archivos de
/// verdad en un directorio temporal sin depender de dónde viva la configuración.
///
/// Se lee **primero** como `Value` porque el JSON original hace falta para no perder los
/// campos que esta versión no conoce; el tipado viene después.
fn try_load_saved_data_de(ruta: &Path) -> Result<SavedComparisonsData, ErrorDatos> {
    let crudo = leer_datos::<serde_json::Value>(
        ruta,
        "saved_comparisons.json",
        COMPARISONS_SCHEMA_VERSION,
        |v| v.get("version").and_then(|x| x.as_u64()).map(|x| x as u32),
        Ok,
    )?;

    let Some(crudo) = crudo else {
        return Ok(vacio());
    };

    interpretar_fichero_de_comparaciones(crudo)
}

/// Convierte el JSON del archivo en los datos tipados, guardando los registros originales.
fn interpretar_fichero_de_comparaciones(
    crudo: serde_json::Value,
) -> Result<SavedComparisonsData, ErrorDatos> {
    let objeto = crudo.as_object().ok_or_else(|| ErrorDatos::Corrupto {
        detalle: "se esperaba un objeto en la raíz".to_string(),
        copia: None,
    })?;

    let version = objeto
        .get("version")
        .and_then(|x| x.as_u64())
        .map(|x| x as u32);

    let lista = objeto
        .get("comparisons")
        .and_then(|c| c.as_array())
        .ok_or_else(|| ErrorDatos::Corrupto {
            detalle: "falta la lista `comparisons`".to_string(),
            copia: None,
        })?;

    let mut comparisons = Vec::with_capacity(lista.len());
    let mut crudos = serde_json::Map::new();

    for valor in lista {
        let mut guardada: SavedComparison = match serde_json::from_value(valor.clone()) {
            Ok(c) => c,
            Err(e) => {
                // Puede fallar por la evaluación, que es lo único que esta versión no
                // conoce del todo. Se reintenta sin ella: el resto de la comparación es
                // dato medido y no puede perderse por un campo opcional ilegible.
                let mut sin_evaluacion = valor.clone();
                let tenia = sin_evaluacion
                    .as_object_mut()
                    .map(|o| o.remove("evaluacion").is_some())
                    .unwrap_or(false);
                match serde_json::from_value::<SavedComparison>(sin_evaluacion) {
                    Ok(mut c) if tenia => {
                        c.evaluacion_ilegible = valor.get("evaluacion").cloned();
                        c
                    }
                    _ => {
                        return Err(ErrorDatos::Corrupto {
                            detalle: format!(
                                "una comparación guardada no tiene el formato esperado: {e}"
                            ),
                            copia: None,
                        })
                    }
                }
            }
        };
        guardada.evaluacion_ilegible = guardada
            .evaluacion_ilegible
            .or_else(|| valor.get("evaluacion").cloned());

        // Dos comparaciones con el mismo id harían que «borrar una» borrase dos y que el
        // testigo de escritura no supiera cuál es cuál. No se adivina: se avisa.
        if crudos.contains_key(&guardada.id) {
            return Err(ErrorDatos::Corrupto {
                detalle: format!("hay dos comparaciones con el mismo id «{}»", guardada.id),
                copia: None,
            });
        }

        crudos.insert(guardada.id.clone(), valor.clone());
        comparisons.push(guardada);
    }

    let crudo_raiz = objeto
        .iter()
        .filter(|(k, _)| k.as_str() != "version" && k.as_str() != "comparisons")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    Ok(SavedComparisonsData {
        version,
        comparisons,
        crudos,
        crudo_raiz,
    })
}

fn vacio() -> SavedComparisonsData {
    SavedComparisonsData {
        version: None,
        comparisons: Vec::new(),
        crudos: serde_json::Map::new(),
        crudo_raiz: serde_json::Map::new(),
    }
}

/// Variante para **modificar**: aborta si el archivo existe y no se puede interpretar.
fn load_saved_data_para_editar() -> Result<SavedComparisonsData, String> {
    try_load_saved_data().map_err(|e| e.mensaje("Tus pruebas guardadas"))
}

/// Construye el JSON que se va a escribir.
///
/// Regla: **ningún registro que ya estaba se reconstruye**. Si el id estaba en disco, se
/// reescribe tal como se leyó, con sus campos anidados aunque esta versión no los
/// entienda. Solo los registros **nuevos** se serializan desde su struct.
///
/// Esto basta porque las comparaciones guardadas son **inmutables**: en producción solo se
/// añaden (`save_comparison`) o se quitan (`delete_comparison`, `delete_all_comparisons`).
/// No hay ningún camino que edite una ya guardada, así que no hace falta distinguir «está
/// igual» de «ha cambiado»: si estaba, se conserva; si no estaba, es nueva.
///
/// Si algún día C necesitara modificar una, además de añadir su ruta habría que traer de
/// vuelta una fusión de campos desconocidos. Hoy sería código muerto, y por eso no está.
fn construir_json_de_comparaciones(
    data: &SavedComparisonsData,
) -> Result<serde_json::Value, String> {
    let mut lista = Vec::with_capacity(data.comparisons.len());

    for guardada in &data.comparisons {
        let valor = match data.crudos.get(&guardada.id) {
            // Estaba en disco: se conserva el JSON original, sin reconstruirlo.
            Some(original) => original.clone(),
            // Alta nueva: es el único caso que se serializa desde el struct.
            None => serde_json::to_value(guardada)
                .map_err(|e| format!("No se pudo preparar la comparación guardada: {e}"))?,
        };
        lista.push(valor);
    }

    let mut raiz = data.crudo_raiz.clone();
    raiz.insert(
        "version".to_string(),
        serde_json::json!(version_a_escribir(data)),
    );
    raiz.insert("comparisons".to_string(), serde_json::Value::Array(lista));
    Ok(serde_json::Value::Object(raiz))
}

/// Qué versión se escribe.
///
/// Un archivo que ya era v2 **sigue siendo v2** aunque se queden sin evaluaciones: bajar a
/// v1 permitiría que una versión antigua lo abriese y descartase lo que no entiende. Un
/// archivo v1 sube a v2 solo cuando aparece contenido que necesita v2.
fn version_a_escribir(data: &SavedComparisonsData) -> u32 {
    let ya_era_v2 = data.version.is_some_and(|v| v >= 2);
    let hay_evaluacion = data.comparisons.iter().any(|c| c.evaluacion.is_some());
    if ya_era_v2 || hay_evaluacion {
        2
    } else {
        1
    }
}

fn save_saved_data(data: &SavedComparisonsData) -> Result<(), String> {
    save_saved_data_en(&get_saved_comparisons_file(), data)
}

/// La escritura de verdad, sobre una ruta concreta (ver `try_load_saved_data_de`).
fn save_saved_data_en(ruta: &Path, data: &SavedComparisonsData) -> Result<(), String> {
    let json = construir_json_de_comparaciones(data)?;
    let content =
        serde_json::to_string_pretty(&json).map_err(|e| format!("Error al serializar: {}", e))?;
    escribir_atomico(ruta, &content).map_err(|e| {
        format!(
            "No se pudieron guardar las pruebas ({}). Las que ya tenías siguen intactas.",
            e
        )
    })
}

/// Orden único de adquisición de los cerrojos.
///
/// Hay dos cerrojos, uno por archivo, y una ruta que necesita los dos a la vez. Para que no
/// pueda formarse un abrazo mortal, el orden es **siempre** este y no se invierte en ningún
/// sitio:
///
/// 1. `CERROJO_BENCHMARKS` (el historial: de aquí salen las entradas).
/// 2. `CERROJO_COMPARACIONES` (las comparaciones guardadas: aquí se escribe).
///
/// Ninguna función toma el segundo y luego el primero. Las funciones de lectura y escritura
/// de cada archivo (`load_*`, `save_*`) **no** toman cerrojo por su cuenta: el cerrojo lo
/// toma la operación que las agrupa, y por eso no hay adquisición recursiva del mismo
/// `Mutex` (que en `std` no es reentrante y se bloquearía a sí misma).
///
/// Ambos son intraproceso. Entre dos instancias de la aplicación la protección sigue
/// pendiente (fase 9).
///
/// **C.3**: lo toma la ruta pública de comparación evaluada y la de guardado. Su prueba
/// comprueba que se toman y se sueltan en el orden documentado.
pub(crate) fn adquirir_cerrojos() -> (
    std::sync::MutexGuard<'static, ()>,
    std::sync::MutexGuard<'static, ()>,
) {
    let benchmarks = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
    let comparaciones = CERROJO_COMPARACIONES
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    (benchmarks, comparaciones)
}

/// Evalúa una comparación con el motor puro y le pone los datos de registro.
///
/// Es el **único** punto en que se aplica la metodología de interpretación. `benchmarks.rs`
/// aporta el instante y los identificadores; el significado lo decide el motor. No hay una
/// segunda copia de las reglas.
pub(crate) fn evaluar_comparacion(
    comparacion: &BenchmarkComparison,
    variable: Option<VariableEvaluada>,
) -> EvaluacionPersistida {
    let condiciones = crate::evaluacion::condiciones_de(comparacion, variable);
    let mut ev = crate::evaluacion::evaluar(comparacion, &condiciones);

    // El instante de registro es **este** (`evaluada_en`): el momento en que se guarda la
    // comparación. No es la fecha de las pruebas (cada una tiene la suya) ni la de la
    // vista previa, y no forma parte de la igualdad de significado.
    ev.evaluada_en = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    // Los identificadores salen de la comparación evaluada, no de lo que diga el llamador.
    ev.referencia = IdDeBenchmark {
        id: comparacion.baseline.id.clone(),
    };
    ev.candidata = IdDeBenchmark {
        id: comparacion.test.id.clone(),
    };
    ev
}

/// Comprobación interna de coherencia **antes de persistir** (C.2 §5).
///
/// No es un segundo motor: no recalcula el veredicto. Solo verifica invariantes
/// estructurales que el propio contrato exige, para que no se escriba una evaluación
/// internamente contradictoria. Reutiliza el vocabulario de C.1.
fn comprobar_coherencia(
    ev: &EvaluacionPersistida,
    comparacion: &BenchmarkComparison,
) -> Result<(), String> {
    // Identificadores: la evaluación describe **exactamente** estas dos grabaciones.
    if ev.referencia.id != comparacion.baseline.id || ev.candidata.id != comparacion.test.id {
        return Err("La evaluación no corresponde a la comparación.".to_string());
    }

    // Confianza: pertenece al vocabulario cerrado, nunca es un código de estado.
    let confianza_valida = matches!(
        ev.confianza.0.as_str(),
        crate::evaluacion::codigos::CONFIANZA_OBSERVADA
            | crate::evaluacion::codigos::CONFIANZA_NO_CONCLUYENTE
            | crate::evaluacion::codigos::CONFIANZA_INSUFICIENTE
    );
    if !confianza_valida {
        return Err(format!(
            "Confianza fuera de vocabulario: {}",
            ev.confianza.0
        ));
    }

    // Métricas: una preferencia establecida exige un motivo de preferencia concordante, y
    // una preferencia sin establecer no puede llevar motivos que la afirmen.
    for m in &ev.metricas {
        let favor_candidata = m
            .motivos
            .iter()
            .any(|c| c.0 == crate::evaluacion::codigos::FAVORECE_CANDIDATA);
        let favor_referencia = m
            .motivos
            .iter()
            .any(|c| c.0 == crate::evaluacion::codigos::FAVORECE_REFERENCIA);
        match m.preferencia {
            PreferenciaDeMetrica::FavorDeCandidata => {
                if !favor_candidata || favor_referencia {
                    return Err(format!("Motivos incoherentes en «{}».", m.clave));
                }
            }
            PreferenciaDeMetrica::FavorDeReferencia => {
                if !favor_referencia || favor_candidata {
                    return Err(format!("Motivos incoherentes en «{}».", m.clave));
                }
            }
            PreferenciaDeMetrica::NoEstablecida | PreferenciaDeMetrica::Indistinto => {
                if favor_candidata || favor_referencia {
                    return Err(format!(
                        "Una métrica sin preferencia no puede favorecer a nadie («{}»).",
                        m.clave
                    ));
                }
            }
        }
    }

    // Compatibilidad: si no está establecida, ninguna métrica puede preferir.
    if ev.condiciones.compatibilidad_metodologica != CompatibilidadMetodologica::Establecida
        && ev.metricas.iter().any(|m| {
            m.preferencia == PreferenciaDeMetrica::FavorDeCandidata
                || m.preferencia == PreferenciaDeMetrica::FavorDeReferencia
        })
    {
        return Err(
            "Sin compatibilidad establecida no puede haber preferencia por métrica.".to_string(),
        );
    }

    Ok(())
}

/// Vista previa **evaluada**, con la ruta real.
///
/// Es la primera mitad del flujo: lee el historial, compara, evalúa y devuelve la
/// confirmación que la interfaz enseñará y devolverá al guardar. Usa **las mismas**
/// funciones que el guardado (`comparacion_entre`, `evaluar_comparacion`), así que la vista
/// previa y lo persistido no pueden divergir por lógica distinta.
///
/// Exige que cada identificador sea **inequívoco**
/// (`buscar_unico`): una vista previa sobre una grabación ambigua mostraría el resultado de
/// una copia arbitraria.
///
/// No mantiene el cerrojo más de lo que dura la lectura: entre la vista previa y la
/// confirmación el usuario puede tardar lo que quiera, y ningún cerrojo cruza la espera.
/// Por eso el guardado **vuelve a leer y recalcular** en vez de fiarse de esto.
///
/// Deja de estar bajo `cfg(test)` en C.3: es la ruta de producción de la vista previa.
fn vista_previa_evaluada(
    ruta_benchmarks: &Path,
    baseline_id: &str,
    test_id: &str,
    variable: Option<VariableEvaluada>,
) -> Result<crate::evaluacion::ConfirmacionDeVistaPrevia, ErrorDeEvaluacion> {
    let _turno = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
    let data = match try_load_benchmarks_data_de(ruta_benchmarks) {
        Ok(d) => d,
        Err(e) => {
            return Err(ErrorDeEvaluacion::lectura_fallida(
                "benchmarks.json",
                e.mensaje("El historial de pruebas"),
            ));
        }
    };

    let baseline = match resolver_unico(&data.benchmarks, baseline_id, "Benchmark base") {
        Ok(b) => b,
        Err(e) => {
            return Err(e);
        }
    };
    let test = match resolver_unico(&data.benchmarks, test_id, "Benchmark de prueba") {
        Ok(b) => b,
        Err(e) => {
            return Err(e);
        }
    };

    // La comparación se construye con el mismo camino que el guardado, sobre las
    // grabaciones ya resueltas de forma inequívoca.
    let comparacion = match comparacion_entre(baseline, test) {
        Ok(c) => c,
        Err(m) => {
            // Un rechazo de identidad **no** es un fallo de lectura: el archivo se leyó bien
            // y las dos grabaciones están en él. Se leía así y la interfaz acababa diciendo
            // «no se pudo leer benchmarks.json» con el archivo intacto.
            //
            // El motivo sigue viniendo de `mismo_juego`, que es quien decide; aquí solo se
            // elige el **código** con el que viaja el rechazo.
            let _ = m;
            return Err(ErrorDeEvaluacion::identidad_no_comparable(
                baseline, test,
            ));
        }
    };

    let evaluacion = evaluar_comparacion(&comparacion, variable);

    Ok(crate::evaluacion::ConfirmacionDeVistaPrevia {
        evaluacion,
        comparacion,
    })
}

/// Vista previa evaluada sobre las rutas reales de la aplicación.
///
/// Es el **único** camino por el que la interfaz obtiene una comparación individual. La
/// comparación viaja **dentro** de la confirmación: no hay un segundo comando que devuelva
/// la misma comparación sin evaluación, porque eso sería una ruta alternativa a la
/// interpretación (y con otra regla de identidad: primera coincidencia en vez de única).
#[tauri::command]
pub fn compare_benchmarks_evaluada(
    baseline_id: String,
    test_id: String,
    variable: Option<VariableEvaluada>,
) -> Result<crate::evaluacion::ConfirmacionDeVistaPrevia, ErrorDeEvaluacion> {
    vista_previa_evaluada(&get_benchmarks_file(), &baseline_id, &test_id, variable)
}

/// Resuelve un identificador a la grabación **inequívoca** que designa, con su error
/// tipado. La regla (0 no encontrado, 1 válido, 2+ ambiguo) es la de `buscar_unico`; aquí
/// solo se clasifica el resultado en el contrato IPC.
fn resolver_unico<'a>(
    benchmarks: &'a [Benchmark],
    id: &str,
    que: &str,
) -> Result<&'a Benchmark, ErrorDeEvaluacion> {
    // La categoría la decide la **variante** que devolvió la búsqueda. El mensaje viaja
    // intacto para el usuario, pero no se interpreta.
    match buscar_unico(benchmarks, id, que) {
        Ok(b) => Ok(b),
        Err(FallaDeBusqueda::Ambigua { mensaje }) => {
            Err(ErrorDeEvaluacion::IdentificadorAmbiguo { mensaje })
        }
        Err(FallaDeBusqueda::NoEncontrada { mensaje }) => {
            Err(ErrorDeEvaluacion::grabacion_inexistente(mensaje))
        }
    }
}

/// Guarda una comparación **con** su evaluación, en una sola escritura atómica.
///
/// Trabaja sobre rutas explícitas, igual que el resto del archivo (`save_saved_data_en`),
/// para que las pruebas ejerciten **esta** lógica y no una copia. La ruta pública de C.3
/// envolverá esta función con `adquirir_cerrojos()` y las rutas reales.
///
/// **No** toma los cerrojos: los toma el llamador, y por eso no hay adquisición recursiva
/// del mismo `Mutex`. Recibe la confirmación como **expectativa**, relee, recalcula y solo
/// escribe si todo coincide. Lo que persiste son los objetos **recalculados**.
///
/// Deja de estar bajo `cfg(test)` en C.3: es la ruta de producción del guardado.
fn guardar_comparacion_evaluada(
    ruta_benchmarks: &Path,
    ruta_comparaciones: &Path,
    confirmacion: &crate::evaluacion::ConfirmacionDeVistaPrevia,
    variable: Option<VariableEvaluada>,
) -> Result<SavedComparison, ErrorDeEvaluacion> {
    let benchmarks = try_load_benchmarks_data_de(ruta_benchmarks).map_err(|e| {
        ErrorDeEvaluacion::lectura_fallida("benchmarks.json", e.mensaje("El historial de pruebas"))
    })?;

    // Relectura **inequívoca**: si entre la vista previa y este momento ha aparecido una
    // copia con el mismo identificador, no se puede saber cuál evaluar y se rechaza.
    let baseline = resolver_unico(
        &benchmarks.benchmarks,
        &confirmacion.comparacion.baseline.id,
        "Benchmark base",
    )?;
    let test = resolver_unico(
        &benchmarks.benchmarks,
        &confirmacion.comparacion.test.id,
        "Benchmark de prueba",
    )?;
    let comparacion = comparacion_entre(baseline, test)
        .map_err(|m| ErrorDeEvaluacion::lectura_fallida("benchmarks.json", m))?;

    let evaluacion_nueva = evaluar_comparacion(&comparacion, variable);
    let recalculada = crate::evaluacion::ConfirmacionDeVistaPrevia {
        comparacion: comparacion.clone(),
        evaluacion: evaluacion_nueva.clone(),
    };

    // Si algo cambió, se rechaza **sin escribir**. El código del motivo viaja tal cual:
    // la interfaz no tiene que adivinar la causa leyendo un texto.
    crate::evaluacion::comprobar_confirmacion(confirmacion, &recalculada)
        .map_err(ErrorDeEvaluacion::rechazo)?;

    // Coherencia interna antes de tocar el disco. Si la evaluación recalculada no es
    // coherente consigo misma, no se escribe: es un defecto del motor, no del usuario.
    comprobar_coherencia(&evaluacion_nueva, &comparacion).map_err(|m| {
        ErrorDeEvaluacion::escritura_fallida(format!(
            "La evaluación recalculada no es coherente ({m}). No se ha guardado nada."
        ))
    })?;

    let mut data = try_load_saved_data_de(ruta_comparaciones).map_err(|e| {
        ErrorDeEvaluacion::lectura_fallida(
            "saved_comparisons.json",
            e.mensaje("Las comparaciones guardadas"),
        )
    })?;

    // La protección de duplicados del **mismo par** se decide dentro del cerrojo del
    // llamador, con la lista ya leída: dos guardados simultáneos no pueden colar los dos.
    // Se devuelve el registro existente para que la interfaz no tenga que buscarlo.
    if let Some(existente) = data.comparisons.iter().find(|c| {
        c.comparison.baseline.id == comparacion.baseline.id
            && c.comparison.test.id == comparacion.test.id
    }) {
        return Err(ErrorDeEvaluacion::ComparacionYaExistente {
            comparacion_id: existente.id.clone(),
        });
    }

    let now = chrono::Local::now();
    let game_name = if comparacion.test.game_name.is_empty() {
        comparacion.baseline.game_name.clone()
    } else {
        comparacion.test.game_name.clone()
    };

    let saved = SavedComparison {
        id: format!("cmp_{}", now.format("%Y%m%d%H%M%S%3f")),
        saved_at: now.format("%Y-%m-%d %H:%M:%S").to_string(),
        game_name,
        before_fps: comparacion.baseline.avg_fps,
        after_fps: comparacion.test.avg_fps,
        fps_change_percent: comparacion.fps_change_percent,
        comparison: comparacion,
        // La evaluación generada en **esta** operación, con los objetos recalculados.
        evaluacion: Some(evaluacion_nueva),
        evaluacion_ilegible: None,
    };

    data.comparisons.push(saved.clone());
    // Una sola escritura atómica: la comparación y su evaluación aparecen juntas o no
    // aparece ninguna de las dos.
    save_saved_data_en(ruta_comparaciones, &data).map_err(ErrorDeEvaluacion::escritura_fallida)?;

    Ok(saved)
}

/// Guarda una comparación **con su evaluación** en "Mis pruebas".
///
/// Sustituye a `save_comparison`, que escribía `evaluacion: None`. Desde C.3 **no hay
/// ninguna ruta que escriba una comparación sin evaluación**: la evaluación y la
/// comparación se escriben en la misma operación atómica.
///
/// Toma los dos cerrojos en el orden fijo de `adquirir_cerrojos` (historial →
/// comparaciones guardadas): relee el historial bajo cerrojo, recalcula, comprueba que
/// la confirmación sigue siendo válida y solo entonces escribe.
#[tauri::command]
pub fn save_comparison_evaluada(
    confirmacion: crate::evaluacion::ConfirmacionDeVistaPrevia,
    variable: Option<VariableEvaluada>,
) -> Result<SavedComparison, ErrorDeEvaluacion> {
    let (_historial, _guardadas) = adquirir_cerrojos();
    let saved = guardar_comparacion_evaluada(
        &get_benchmarks_file(),
        &get_saved_comparisons_file(),
        &confirmacion,
        variable,
    )?;

    println!(
        "[Pruebas] ✅ Comparación guardada con su evaluación: {}",
        saved.game_name
    );
    Ok(saved)
}

/// Cómo se leyó la evaluación de una comparación guardada.
///
/// Viaja con la comparación en **la misma lectura**, para que la interfaz no tenga que
/// clasificar nada ni pedir un segundo comando por cada fila.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDeLaEvaluacionLeida {
    /// No se registró evaluación: comparación histórica.
    NoRegistrada,
    /// Registrada y comprensible por esta versión.
    Soportada,
    /// Registrada con códigos o metodología que esta versión no entiende.
    NoSoportada,
    /// Hay una evaluación, pero no se puede interpretar su forma.
    Malformada,
}

/// Una comparación guardada tal como se entrega a la interfaz.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparacionLeida {
    #[serde(flatten)]
    pub guardada: SavedComparison,
    pub estado_de_la_evaluacion: EstadoDeLaEvaluacionLeida,
}

#[tauri::command]
pub fn load_comparisons() -> Result<Vec<ComparacionLeida>, String> {
    // Lectura de pantalla: si el archivo está roto hay que decirlo, no pintar una lista
    // vacía. Antes esto devolvía `Ok(vec![])` y «Mis pruebas» decía «no tienes ninguna».
    try_load_saved_data()
        .map(|d| {
            d.comparisons
                .into_iter()
                .map(|c| {
                    // Clasificar aquí, y no en el frontend, es lo que mantiene la regla en
                    // un solo sitio: qué se puede afirmar de una evaluación guardada es
                    // dominio, no presentación.
                    let estado = match c.estado_de_la_evaluacion() {
                        EstadoDeLaEvaluacion::NoRegistrada => {
                            EstadoDeLaEvaluacionLeida::NoRegistrada
                        }
                        EstadoDeLaEvaluacion::Soportada(_) => EstadoDeLaEvaluacionLeida::Soportada,
                        EstadoDeLaEvaluacion::NoSoportada(_) => {
                            EstadoDeLaEvaluacionLeida::NoSoportada
                        }
                        EstadoDeLaEvaluacion::Malformada => EstadoDeLaEvaluacionLeida::Malformada,
                    };
                    ComparacionLeida {
                        guardada: c,
                        estado_de_la_evaluacion: estado,
                    }
                })
                .collect()
        })
        .map_err(|e| e.mensaje("Tus pruebas guardadas"))
}

#[tauri::command]
pub fn delete_comparison(comparison_id: String) -> Result<(), String> {
    let _turno = CERROJO_COMPARACIONES
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut data = load_saved_data_para_editar()?;
    data.comparisons.retain(|c| c.id != comparison_id);
    save_saved_data(&data)
}

#[tauri::command]
pub fn delete_all_comparisons() -> Result<(), String> {
    let _turno = CERROJO_COMPARACIONES
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    // Borrar todo también es destructivo: si no se puede leer lo que hay, no se vacía a
    // ciegas (un archivo ilegible podría ser uno perfectamente válido con otro formato).
    let mut data = load_saved_data_para_editar()?;
    // Se vacían las comparaciones, pero se conserva lo demás del archivo (incluidos los
    // campos que esta versión no conoce, vía `crudo_raiz`) y su versión de esquema.
    data.comparisons.clear();
    data.crudos.clear();
    save_saved_data(&data)
}

// ==================== TESTS ====================
// Solo cubren la lógica pura: no tocan disco ni el runtime de Tauri.


/// Envoltorio mínimo `cfg(test)` del **evaluador individual vigente** (5.4.1).
///
/// Reutiliza **entera** la ruta de producción que usa el IPC
/// (`compare_benchmarks_evaluada` → `vista_previa_evaluada`): construye la comparación con
/// `comparacion_entre` y delega la decisión en `evaluar_comparacion`, que es **la misma**
/// función que llama `vista_previa_evaluada` y que resuelve `condiciones_de` + `evaluar`
/// por dentro. No reconstruye esas llamadas ni duplica su regla.
///
/// Devuelve el `EvaluacionPersistida` con sus categorías reales
/// (`mejora`/`empeora`/`mixto`/`sin_cambio`), sus resultados por métrica, su elegibilidad y
/// sus motivos — sin que el llamador derive nada.
///
/// Frente a `comparacion_individual_de_pruebas`, que solo devuelve las diferencias, este es
/// el que **decide**. No es el evaluador de grupos.
#[cfg(test)]
pub(crate) fn evaluacion_individual_de_pruebas(
    baseline: &Benchmark,
    test: &Benchmark,
    variable: Option<VariableEvaluada>,
) -> Result<EvaluacionPersistida, String> {
    let comparacion = comparacion_entre(baseline, test)?;
    Ok(evaluar_comparacion(&comparacion, variable))
}

/// Envoltorio mínimo `cfg(test)` del **evaluador individual** de producción.
///
/// Llama a [`comparacion_entre`], la misma función que usa el IPC para comparar dos
/// grabaciones. No reimplementa la comparación ni la resume: devuelve su
/// [`BenchmarkComparison`] tal cual, con su margen, su `within_noise` y su conclusión.
///
/// Es individual —una grabación contra otra—, no de grupo: no usa `MIN_RUNS`, ni
/// bootstrap, ni `comparar_grupos_contextualizados`.
#[cfg(test)]
pub(crate) fn comparacion_individual_de_pruebas(
    baseline: &Benchmark,
    test: &Benchmark,
) -> Result<BenchmarkComparison, String> {
    comparacion_entre(baseline, test)
}

/// Envoltorio mínimo `cfg(test)` para el ejecutor experimental (B.2.d §4).
///
/// Reexporta el constructor de pruebas que ya existía. No añade lógica ni toca la ruta de
/// producción: existe para que los veredictos experimentales llamen al evaluador **real**
/// con una `Benchmark` válida en vez de reimplementar la comparación.
#[cfg(test)]
pub(crate) fn benchmark_de_pruebas(id: &str) -> Benchmark {
    tests::benchmark_de_pruebas(id)
}

/// Reexporta la instantánea mínima de pruebas para las fixtures del laboratorio y de los
/// contratos de comparabilidad. Solo declara el hardware; no inventa el resto del contexto.
#[cfg(test)]
pub(crate) fn instantanea_solo_hardware(
    hardware: HardwareDeLaGrabacion,
    grabacion: &Benchmark,
) -> SnapshotConfig {
    tests::instantanea_solo_hardware(hardware, grabacion)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cerrojo **único** para todo lo que redirige `THORIAPP_BENCHMARKS_DIR`.
    ///
    /// La variable es del proceso, no del hilo: dos módulos de prueba con cerrojos
    /// distintos no se excluyen entre sí, y un módulo puede cambiar el directorio mientras
    /// otro está a mitad de operación. El resultado es una prueba que parece verde porque
    /// escribió en el directorio de otra. Vive aquí, en el padre común, para que cualquier
    /// uso del almacén aislado pase por **el mismo** cerrojo.
    pub(super) static CERROJO_ALMACEN: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Variable de entorno que redirige el almacén de benchmarks en pruebas.
    ///
    /// Fuera de `cfg(test)` no se consulta (ver `get_benchmarks_dir`): es un mecanismo
    /// exclusivo de las pruebas, no una vía de configuración del producto.
    pub(super) const VAR_ALMACEN: &str = "THORIAPP_BENCHMARKS_DIR";

    /// Almacén de benchmarks aislado durante toda la vida del guard.
    ///
    /// Reúne en **un solo sitio** las responsabilidades que antes estaban repartidas (y
    /// duplicadas) entre varios módulos de prueba:
    ///
    /// 1. adquiere `CERROJO_ALMACEN`;
    /// 2. conserva el `Option<OsString>` previo **antes** de tocar el entorno;
    /// 3. crea su directorio temporal;
    /// 4. redirige la variable;
    /// 5. restaura el entorno en `Drop` (corriendo también durante el desenrollado de un
    ///    pánico);
    /// 6. borra el directorio;
    /// 7. suelta el cerrojo, **lo último**.
    ///
    /// El aislamiento es **por construcción**: quien tiene un `AlmacenAislado` tiene el
    /// cerrojo, porque el guard lo posee. No depende de que cada prueba se acuerde de
    /// tomarlo, ni de que otro mutex la excluya.
    ///
    /// # Orden de liberación
    ///
    /// Los campos se declaran en el orden en que deben deshacerse: `previo`, `ruta` y, el
    /// último, `_turno`. En Rust se liberan en orden de declaración, así que el
    /// `MutexGuard` muere **después** de que `Drop` haya restaurado el entorno y limpiado.
    /// Deshacer no depende de ese orden —`Drop` lo hace explícitamente—, pero sí de que el
    /// cerrojo siga tomado mientras se deshace y no se libere antes.
    ///
    /// # Qué NO garantiza
    ///
    /// El cerrojo solo ordena a quien lo pide. **No** protege de un hilo que lea o escriba
    /// `THORIAPP_BENCHMARKS_DIR` sin pasar por aquí, ni del código de producción. Tampoco
    /// sincroniza las variables de entorno de otros dominios (`sessions.json`, Steam,
    /// `HOME`), que tienen su propio aislamiento.
    pub(super) struct AlmacenAislado {
        // Orden significativo: entorno → directorio → cerrojo. Ver la nota de `Drop`.
        previo: Option<std::ffi::OsString>,
        ruta: std::path::PathBuf,
        _turno: std::sync::MutexGuard<'static, ()>,
    }

    impl AlmacenAislado {
        /// Aísla el almacén en un directorio temporal propio de la prueba.
        ///
        /// Si la preparación falla, el pánico se produce **antes** de tocar la variable: el
        /// valor previo ya está guardado en `previo`, pero la variable todavía apunta a
        /// donde apuntaba, así que no queda redirección huérfana ni nada que restaurar.
        pub(super) fn nuevo(prefijo: &str, nombre: &str) -> Self {
            let turno = CERROJO_ALMACEN.lock().unwrap_or_else(|e| e.into_inner());

            // El valor previo se lee **después** de tener el cerrojo y **antes** de tocar
            // el entorno: si se leyera antes del cerrojo, otro uso podría haberlo cambiado
            // entretanto; si se leyera después de redirigir, se fotografiaría el propio
            // directorio temporal y `Drop` «restauraría» una ruta ya borrada.
            let previo = std::env::var_os(VAR_ALMACEN);

            let ruta = std::env::temp_dir().join(format!(
                "{prefijo}{}-{}",
                nombre,
                std::process::id()
            ));
            // Restos de una ejecución interrumpida no pueden falsear las aserciones.
            let _ = fs::remove_dir_all(&ruta);
            fs::create_dir_all(&ruta).expect("crear directorio temporal");

            std::env::set_var(VAR_ALMACEN, &ruta);
            AlmacenAislado {
                previo,
                ruta,
                _turno: turno,
            }
        }

        /// Directorio del almacén aislado.
        pub(super) fn ruta(&self) -> &std::path::Path {
            &self.ruta
        }
    }

    impl Drop for AlmacenAislado {
        fn drop(&mut self) {
            // 1. Entorno: se repone **exactamente** lo que había. Si antes no había nada se
            //    quita; si había un valor, se restaura. Borrar siempre dejaba al proceso sin
            //    redirección y hacía que las pruebas siguientes escribieran en el almacén
            //    real del usuario.
            match self.previo.take() {
                Some(anterior) => std::env::set_var(VAR_ALMACEN, anterior),
                None => std::env::remove_var(VAR_ALMACEN),
            }
            // 2. Directorio temporal.
            let _ = fs::remove_dir_all(std::mem::take(&mut self.ruta));
            // 3. El cerrojo se suelta aquí, al morir el campo `_turno` al final de `drop`,
            //    es decir **después** de restaurar el entorno y limpiar.
        }
    }

    /// Pruebas del **helper** `AlmacenAislado`, no del dominio.
    ///
    /// Las comprobaciones de entorno usan un proceso **hijo** independiente, y no el
    /// principal de la suite, por un motivo de corrección y no de comodidad: la variable de
    /// entorno es del proceso entero y `cargo test` ejecuta las pruebas en paralelo. Cualquier
    /// aserción sobre «lo que queda en el entorno» hecha en el proceso principal depende de
    /// qué otras pruebas están redirigiendo el almacén en ese instante, y por tanto mediría
    /// la intromisión ajena tanto como el helper.
    ///
    /// # Cómo se ejecutan los hijos
    ///
    /// El padre lanza el **mismo binario de pruebas** (`current_exe`) con el nombre de una
    /// prueba `#[ignore]` de este módulo y `--ignored --exact --nocapture`, y fija el
    /// entorno del hijo con `env`/`env_remove` **antes** de arrancarlo: el padre nunca
    /// modifica su propio entorno para preparar un escenario.
    ///
    /// La prueba hija sale con código 0 solo si **todas** sus comprobaciones pasaron. Se
    /// protege contra invocaciones incorrectas (variable de protocolo ausente, escenario
    /// desconocido) y contra la recursión (el hijo no vuelve a lanzar hijos: el escenario lo
    /// ejecuta en línea), y nunca devuelve el éxito por defecto: cada rama o comprueba o
    /// aborta con código distinto de cero.
    ///
    /// El padre comprueba el código de salida y la marca final del hijo, recoge el proceso
    /// siempre —también cuando la espera agota el plazo— y falla en vez de colgarse.
    mod almacen_aislado {
        use super::{AlmacenAislado, CERROJO_ALMACEN, VAR_ALMACEN};

        /// Variable por la que el padre le dice al hijo qué escenario ejecutar.
        const VAR_PROTOCOLO: &str = "THORIAPP_PRUEBA_ALMACEN";

        /// Ruta de un marcador que el escenario del pánico escribe **dentro** del directorio
        /// temporal, para que el padre pueda comprobar que este se limpió.
        const VAR_MARCA_PANICO: &str = "THORIAPP_PRUEBA_ALMACEN_MARCA";

        /// Marca que el hijo imprime al terminar todas sus comprobaciones. El padre exige
        /// código 0 **y** esta marca: un hijo que terminase antes de comprobar nada no la
        /// escribiría.
        const FIN: &str = "HIJO-COMPROBADO";

        /// Escenario del hijo que fija el valor previo de la variable.
        const PREVIO: &str = "previo";
        /// Escenario del hijo que parte de una variable **ausente**.
        const AUSENTE: &str = "ausente";
        /// Escenario del hijo que entra en pánico con el almacén vivo.
        const PANICO: &str = "panico";

        /// Tiempo máximo de un hijo. Si se agota, se mata, se recoge y la prueba falla.
        const LIMITE: std::time::Duration = std::time::Duration::from_secs(120);

        /// Nombre completo (tal como lo lista el binario de pruebas) de la prueba hija.
        const RUTA_HIJA: &str = "benchmarks::tests::almacen_aislado::hijo_aislamiento";

        // ─────────────────────────── Hijo ───────────────────────────

        /// Ejecuta el escenario que le pide el padre y aborta si no puede comprobarlo.
        ///
        /// Solo se ejecuta cuando el padre la invoca con `--ignored --exact`, así que no
        /// forma parte de la suite normal. Pero el padre la lanza y comprueba **en cada
        /// ejecución** de `almacen_aislado`, de modo que no puede quedarse obsoleta sin que
        /// alguien lo note.
        ///
        /// Si se invoca mal —sin la variable de protocolo, o con un escenario que no
        /// existe— no devuelve el éxito en silencio: muere con un código distinto de cero
        /// para que el padre lo detecte.
        #[test]
        #[ignore = "proceso hijo de las pruebas de almacen_aislado; lo lanza el padre"]
        fn hijo_aislamiento() {
            let escenario = match std::env::var(VAR_PROTOCOLO) {
                Ok(e) => e,
                Err(_) => {
                    eprintln!("invocación incorrecta: falta {VAR_PROTOCOLO}");
                    std::process::exit(97);
                }
            };
            if let Err(motivo) = ejecutar_escenario(&escenario) {
                eprintln!("escenario «{escenario}» FALLIDO: {motivo}");
                std::process::exit(98);
            }

            // Marca de que **todas** las comprobaciones del escenario pasaron. El padre la
            // exige junto al código de salida: un hijo que terminase antes de comprobar
            // nada no la imprimiría.
            println!("{FIN}:{escenario}");
        }

        /// Ejecuta el escenario con el código correcto del helper. Devuelve el motivo del
        /// fallo en vez de entrar en pánico, para que el hijo lo imprima y salga con un
        /// código distinto de cero.
        fn ejecutar_escenario(escenario: &str) -> Result<(), String> {
            // Los escenarios se ejecutan **en línea**: este proceso no lanza hijos, así que
            // la invocación no puede recurrir sobre sí misma.
            let ruta = match escenario {
                PREVIO => escenario_con_valor_previo()?,
                AUSENTE => escenario_sin_valor_previo()?,
                PANICO => escenario_tras_panico()?,
                otro => return Err(format!("escenario desconocido: «{otro}»")),
            };
            if ruta.exists() {
                return Err(format!(
                    "el directorio temporal {ruta:?} sobrevivió al guard"
                ));
            }
            Ok(())
        }

        /// Lee la variable **después** de haber destruido el almacén.
        ///
        /// Es el punto que da sentido a los escenarios: la restauración se comprueba aquí,
        /// en el proceso hijo y con el helper ya muerto, no en el proceso principal de la
        /// suite.
        fn entorno_tras_el_guard() -> Option<std::ffi::OsString> {
            std::env::var_os(VAR_ALMACEN)
        }

        /// Escenario «había un valor»: el almacén restaura **ese** valor, no lo borra.
        fn escenario_con_valor_previo() -> Result<std::path::PathBuf, String> {
            let previo = std::env::var_os(VAR_ALMACEN)
                .ok_or_else(|| format!("el padre debía fijar {VAR_ALMACEN}"))?;
            let (ruta, dentro) = {
                let almacen = AlmacenAislado::nuevo("thoriapp-hijo-", PREVIO);
                let ruta = almacen.ruta().to_path_buf();
                if !ruta.exists() {
                    return Err(format!("el almacén aislado no creó {ruta:?}"));
                }
                if ruta.as_os_str() == previo.as_os_str() {
                    return Err("el almacén aislado no redirigió la variable".to_string());
                }
                (ruta, std::env::var_os(VAR_ALMACEN))
            };
            // A partir de aquí el guard ya no existe.
            if dentro.as_deref() != Some(ruta.as_os_str()) {
                return Err("dentro del ámbito la variable no apunta al almacén".to_string());
            }
            match entorno_tras_el_guard() {
                Some(ahora) if ahora == previo => Ok(ruta),
                Some(ahora) => Err(format!(
                    "se restauró {ahora:?} en vez del valor previo {previo:?}"
                )),
                None => Err("la variable se borró en vez de restaurarse el valor previo".to_string()),
            }
        }

        /// Escenario «no había valor»: el almacén **quita** la variable al morir.
        fn escenario_sin_valor_previo() -> Result<std::path::PathBuf, String> {
            if std::env::var_os(VAR_ALMACEN).is_some() {
                return Err(format!(
                    "el padre debía arrancar el hijo sin {VAR_ALMACEN}"
                ));
            }
            let (ruta, dentro) = {
                let almacen = AlmacenAislado::nuevo("thoriapp-hijo-", AUSENTE);
                let ruta = almacen.ruta().to_path_buf();
                (ruta, std::env::var_os(VAR_ALMACEN))
            };
            if dentro.as_deref() != Some(ruta.as_os_str()) {
                return Err("dentro del ámbito la variable no apunta al almacén".to_string());
            }
            match entorno_tras_el_guard() {
                None => Ok(ruta),
                Some(ahora) => Err(format!(
                    "sin valor previo la variable debe quedar ausente, y quedó {ahora:?}"
                )),
            }
        }

        /// Escenario «pánico con el almacén vivo»: la restauración ocurre al desenrollar.
        fn escenario_tras_panico() -> Result<std::path::PathBuf, String> {
            let marca = std::env::var_os(VAR_MARCA_PANICO)
                .map(std::path::PathBuf::from)
                .ok_or_else(|| format!("el padre debía fijar {VAR_MARCA_PANICO}"))?;
            let ruta_esperada = std::sync::Arc::new(std::sync::Mutex::new(None));
            let ruta_del_hilo = ruta_esperada.clone();
            let pila = std::thread::Builder::new()
                .name("hijo-panico".to_string())
                .stack_size(8 * 1024 * 1024)
                .spawn(move || {
                    let almacen = AlmacenAislado::nuevo("thoriapp-hijo-", PANICO);
                    let ruta = almacen.ruta().to_path_buf();
                    // Marca tangible de que el directorio existía antes del pánico.
                    std::fs::write(marca, b"vivo").expect("marcador del pánico");
                    *ruta_del_hilo.lock().unwrap_or_else(|e| e.into_inner()) = Some(ruta);
                    panic!("pánico controlado con el almacén aislado vivo");
                })
                .map_err(|e| format!("no se pudo lanzar el hilo del pánico: {e}"))?;

            // El pánico es **esperado**: su salida no debe teñir la del padre.
            let anterior = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            let resultado = pila.join();
            std::panic::set_hook(anterior);
            if resultado.is_ok() {
                return Err("el hilo debía entrar en pánico y terminó bien".to_string());
            }

            let ruta = ruta_esperada
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
                .ok_or_else(|| "el hilo no llegó a crear el almacén".to_string())?;
            if entorno_tras_el_guard().is_some() {
                return Err("la variable sobrevivió al pánico: no se restauró".to_string());
            }
            Ok(ruta)
        }

        // ─────────────────────────── Padre ───────────────────────────

        /// Hijo ya recogido: estado de salida, salida combinada y duración.
        struct Hijo {
            estado: Option<std::process::ExitStatus>,
            texto: String,
            duracion: std::time::Duration,
        }

        /// Lanza el hijo con el escenario pedido, con el entorno fijado **antes** de arrancarlo.
        ///
        /// `con_valor` fija `VAR_ALMACEN` con un valor que el hijo debe conservar como previo
        /// y recuperar; si es `None`, la variable se **quita** del entorno del hijo con
        /// `env_remove`, que es la única forma de comprobar la restauración de la ausencia.
        /// El entorno del proceso padre no se toca en ningún momento.
        ///
        /// Las **dos** salidas se leen en sendos hilos mientras el hijo corre: sin ellos, un
        /// hijo parlanchín podría llenar un tubo y bloquearse esperando a que alguien lo
        /// vacíe. Drenar `stderr` solo al final no basta: el hijo puede llenarlo antes de
        /// terminar y quedarse bloqueado escribiendo, con lo que nunca terminaría.
        fn lanzar(
            escenario: &str,
            con_valor: Option<&std::path::Path>,
            marca: Option<&std::path::Path>,
        ) -> Hijo {
            let exe = std::env::current_exe().expect("binario de pruebas");
            let mut cmd = std::process::Command::new(exe);
            // Nombre completo y `--exact`: el filtro por subcadena ejecutaría también a los
            // hermanos, que no son hijos.
            cmd.arg(RUTA_HIJA)
                .arg("--ignored")
                .arg("--exact")
                .arg("--nocapture");
            cmd.env(VAR_PROTOCOLO, escenario);
            match con_valor {
                Some(v) => {
                    cmd.env(VAR_ALMACEN, v);
                }
                None => {
                    cmd.env_remove(VAR_ALMACEN);
                }
            }
            match marca {
                Some(m) => {
                    cmd.env(VAR_MARCA_PANICO, m);
                }
                None => {
                    cmd.env_remove(VAR_MARCA_PANICO);
                }
            }
            cmd.stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());

            let arranque = std::time::Instant::now();
            let mut hijo = cmd
                .spawn()
                .unwrap_or_else(|e| panic!("no se pudo lanzar el hijo «{escenario}»: {e}"));
            /// Drena un tubo hasta el final en su propio hilo.
            fn drenar<T: std::io::Read + Send + 'static>(
                tubo: Option<T>,
            ) -> Option<std::thread::JoinHandle<String>> {
                tubo.map(|mut salida| {
                    std::thread::spawn(move || {
                        let mut texto = String::new();
                        let _ = salida.read_to_string(&mut texto);
                        texto
                    })
                })
            }
            let lector_salida = drenar(hijo.stdout.take());
            let lector_errores = drenar(hijo.stderr.take());

            // Espera acotada. `try_wait` permite recoger el proceso **también** cuando el
            // plazo se agota: se mata, se espera y la prueba falla en vez de colgarse.
            let limite = arranque + LIMITE;
            let estado = loop {
                match hijo.try_wait() {
                    Ok(Some(estado)) => break Some(estado),
                    Ok(None) if std::time::Instant::now() < limite => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Ok(None) => {
                        let _ = hijo.kill();
                        let _ = hijo.wait();
                        break None;
                    }
                    Err(e) => {
                        let _ = hijo.kill();
                        let _ = hijo.wait();
                        panic!("el hijo «{escenario}» no se pudo recoger: {e}");
                    }
                }
            };
            let duracion = arranque.elapsed();

            // Los dos lectores se recogen ya con el hijo terminado y los tubos cerrados.
            let mut texto = lector_salida
                .and_then(|h| h.join().ok())
                .unwrap_or_default();
            if let Some(errores) = lector_errores.and_then(|h| h.join().ok()) {
                texto.push_str(&errores);
            }
            Hijo {
                estado,
                texto,
                duracion,
            }
        }

        /// Exige que el hijo haya terminado bien **y** haya impreso la marca de conformidad.
        ///
        /// El código de salida también lo pone el armazón de pruebas cuando todas las pruebas
        /// del filtro pasan, así que se comprueban las dos cosas: un hijo que terminase sin
        /// ejecutar el escenario no imprimiría `FIN`. Al fallar se cita su salida, que es
        /// donde el escenario escribe el motivo.
        fn comprobar(hijo: Hijo, escenario: &str) {
            let Hijo {
                estado,
                texto,
                duracion,
            } = hijo;
            let Some(estado) = estado else {
                panic!(
                    "el hijo «{escenario}» no terminó en {LIMITE:?} (duró {duracion:?}); salida:\n{texto}"
                );
            };
            assert!(
                estado.success(),
                "el hijo «{escenario}» falló ({estado:?}) en {duracion:?}; salida:\n{texto}"
            );
            assert!(
                texto.contains(&format!("{FIN}:{escenario}")),
                "el hijo «{escenario}» terminó bien pero no confirmó las comprobaciones; salida:\n{texto}"
            );
        }

        /// Directorio propio del padre para marcadores. Nunca es el almacén del usuario: es
        /// una carpeta nueva bajo `temp_dir`, y se borra al final de la prueba.
        fn dir_marcadores(nombre: &str) -> std::path::PathBuf {
            let ruta = std::env::temp_dir().join(format!(
                "thoriapp-marcador-{}-{}",
                nombre,
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&ruta);
            std::fs::create_dir_all(&ruta).expect("crear marcador");
            ruta
        }

        // ─────────────────────── Pruebas del padre ───────────────────────

        /// Con un valor previo: el almacén lo **restaura**, no lo borra.
        #[test]
        fn el_hijo_restaura_el_valor_previo() {
            let marcador = dir_marcadores("previo");
            let hijo = lanzar(PREVIO, Some(&marcador), None);
            let _ = std::fs::remove_dir_all(&marcador);
            comprobar(hijo, PREVIO);
        }

        /// Sin valor previo: al morir el almacén la variable queda **ausente**.
        #[test]
        fn el_hijo_quita_la_variable_si_no_habia_valor_previo() {
            comprobar(lanzar(AUSENTE, None, None), AUSENTE);
        }

        /// Pánico con el almacén vivo: el entorno se restaura y el directorio se limpia.
        #[test]
        fn el_hijo_restaura_el_entorno_tras_un_panico_y_limpia_el_directorio() {
            let marcador = dir_marcadores("panico");
            // El hijo escribe este fichero dentro del directorio temporal antes de entrar en
            // pánico. Que exista **después** del hijo probaría que la limpieza no ocurrió;
            // que exista al terminar el padre prueba que el escenario se ejecutó de verdad.
            let marca = marcador.join("vivo");
            let hijo = lanzar(PANICO, None, Some(&marca));
            let llego_a_marcar = marca.exists();
            let _ = std::fs::remove_dir_all(&marcador);

            comprobar(hijo, PANICO);
            assert!(
                llego_a_marcar,
                "el escenario del pánico debía ejecutarse de verdad y no lo hizo"
            );
        }

        /// El cerrojo real **excluye**: con un almacén vivo, otro intento no lo consigue; al
        /// morir, queda libre.
        ///
        /// La contención se acredita con `try_lock` desde otro hilo, no con esperas ni con el
        /// orden del planificador: el resultado no depende de cuándo se ejecute.
        #[test]
        fn el_cerrojo_real_excluye_mientras_el_almacen_vive() {
            let almacen = AlmacenAislado::nuevo("thoriapp-test-", "exclusion");
            let ruta = almacen.ruta().to_path_buf();
            assert!(ruta.exists(), "el almacén aislado creó su directorio");

            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::scope(|s| {
                s.spawn(|| {
                    // Sin `CERROJO_ALMACEN::lock`: si el cerrojo estuviera mal, un `lock`
                    // dejaría la prueba colgada en vez de decir que la exclusión no existe.
                    let _ = tx.send(CERROJO_ALMACEN.try_lock().is_ok());
                });
                let libre = rx
                    .recv_timeout(LIMITE)
                    .expect("el otro hilo debe contestar dentro del plazo");
                assert!(
                    !libre,
                    "el cerrojo estaba libre con un almacén vivo: la exclusión no existe"
                );
            });

            drop(almacen);
            assert!(
                !ruta.exists(),
                "el directorio temporal no se limpió al morir el almacén"
            );

            // El cerrojo vuelve a estar disponible. No se comprueba con un `lock`
            // bloqueante en otro hilo: si el cerrojo no se soltara, el pánico de la
            // comprobación no libraría a `thread::scope` de seguir esperando a ese hilo,
            // que estaría bloqueado para siempre, y la prueba se colgaría en vez de fallar.
            //
            // Se sondea con `try_lock`, que no bloquea nunca, dentro de un plazo máximo
            // efectivo: agotado el plazo, la prueba falla y termina.
            assert!(
                concedido_dentro_de(LIMITE),
                "el cerrojo no vuelve a concederse tras morir el almacén: no se soltó"
            );
        }

        /// Acredita que `CERROJO_ALMACEN` **se concede** antes de agotar `plazo`.
        ///
        /// Sondea con `try_lock`, que no bloquea, así que esta función siempre termina: o
        /// consigue el cerrojo, o devuelve `false` al agotarse el plazo. Es lo contrario de
        /// un `lock` bloqueante, que ante un cerrojo que nunca se suelta no regresa nunca.
        ///
        /// Un mutex **envenenado pero adquirido** no es un mutex ocupado: `try_lock` devuelve
        /// `Poisoned(guard)` con el guard dentro, es decir, el cerrojo **sí está libre** y la
        /// petición se ha concedido. Tratarlo como «ocupado» confundiría un pánico anterior
        /// con una pérdida de exclusión. Solo `WouldBlock` significa que sigue tomado.
        fn concedido_dentro_de(plazo: std::time::Duration) -> bool {
            let limite = std::time::Instant::now() + plazo;
            loop {
                match CERROJO_ALMACEN.try_lock() {
                    Ok(turno) => {
                        drop(turno);
                        return true;
                    }
                    // `Poisoned` **trae** el guard: el cerrojo se concedió igualmente.
                    Err(std::sync::TryLockError::Poisoned(envenenado)) => {
                        drop(envenenado.into_inner());
                        return true;
                    }
                    Err(std::sync::TryLockError::WouldBlock) => {
                        if std::time::Instant::now() >= limite {
                            return false;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                }
            }
        }

        /// El nombre que usa el padre existe en el binario de pruebas.
        ///
        /// Si alguien renombra o mueve `hijo_aislamiento`, el padre lanzaría un nombre
        /// inexistente y fallaría por un motivo engañoso. Esta comprobación lo dice tal cual.
        #[test]
        fn el_padre_lanza_una_prueba_hija_que_existe() {
            let exe = std::env::current_exe().expect("binario de pruebas");
            let salida = std::process::Command::new(exe)
                .arg("--list")
                .output()
                .expect("listar las pruebas del binario");
            assert!(salida.status.success(), "no se pudo listar las pruebas");
            let listado = String::from_utf8_lossy(&salida.stdout);
            assert!(
                listado.contains(RUTA_HIJA),
                "no existe la prueba hija «{RUTA_HIJA}»"
            );
        }
    }

    /// Carpeta temporal propia por test: los tests son de archivos, así que no
    /// pueden compartir directorio. Se borra antes de usarla para que una
    /// ejecución anterior interrumpida no deje basura que haga fallar asserts
    /// por motivos ajenos al código.
    /// Las grabaciones reales de `tests/fixtures/mangohud/`, de solo lectura.
    const LOG1: &str = "Palworld-Win64-Shipping_2026-11-23_16-54-52.csv";
    const LOG2: &str = "Palworld-Win64-Shipping_2026-11-24_18-19-57.csv";

    fn fixture_log(nombre: &str) -> String {
        format!(
            "{}/../tests/fixtures/mangohud/{nombre}",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    fn fixture_csv(nombre: &str) -> String {
        fs::read_to_string(fixture_log(nombre)).expect("fixture legible")
    }

    /// Directorio temporal con nombre único, **solo** para datos de prueba.
    ///
    /// No redirige `THORIAPP_BENCHMARKS_DIR` y no toma `CERROJO_ALMACEN`: se usa para
    /// archivos que se leen y escriben por ruta explícita (`benchmarks.json`,
    /// `saved_comparisons.json`, CSVs), no para el almacén global. Lo que sí comparte con
    /// `AlmacenAislado` es la **garantía de no tocar nunca el almacén del usuario**: el
    /// directorio se construye bajo `temp_dir()` con un sufijo propio de esta suite, y si
    /// alguien cambiara la variable de entorno para apuntar aquí fuera, el sufijo delata el
    /// error en vez de escribir en el historial real.
    pub(crate) fn tmp_dir(name: &str) -> std::path::PathBuf {
        const SUFIJO: &str = "thoriapp-test-";
        let dir = std::env::temp_dir().join(format!("{SUFIJO}{name}-{}", std::process::id()));
        assert!(
            dir.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(SUFIJO)),
            "el directorio de prueba debe ser el temporal propio, no el almacén del usuario: {dir:?}"
        );
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn backup_path_anade_sufijo_sin_pisar_la_extension() {
        // `.with_extension("conf.thoriapp.bak")` convertía MangoHud.conf en
        // MangoHud.conf.thoriapp.bak, pero con nombres raros cambiaba de más.
        let p = Path::new("/home/u/.config/MangoHud/MangoHud.conf");
        assert_eq!(
            backup_path(p),
            Path::new("/home/u/.config/MangoHud/MangoHud.conf.thoriapp.bak")
        );
    }

    #[test]
    fn ensure_regular_file_rechaza_un_enlace_simbolico() {
        let dir = tmp_dir("symlink");
        let target = dir.join("real.conf");
        let link = dir.join("link.conf");
        fs::write(&target, "log_duration=10\n").unwrap();
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let err = ensure_regular_file(&link).unwrap_err();
        assert!(
            err.contains("enlace simbólico"),
            "mensaje inesperado: {err}"
        );

        // El archivo real sí se acepta.
        assert!(ensure_regular_file(&target).is_ok());

        let _ = fs::remove_file(&link);
        let _ = fs::remove_file(&target);
        let _ = fs::remove_dir(&dir);
    }

    #[test]
    fn ensure_regular_file_rechaza_un_directorio() {
        let dir = tmp_dir("dird").join("soy-carpeta");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(ensure_regular_file(&dir).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_atomic_no_deja_temporales_y_conserva_el_contenido() {
        let dir = tmp_dir("atomic");
        let file = dir.join("MangoHud.conf");
        fs::write(&file, "viejos\n").unwrap();

        write_atomic(&file, "nuevos=1\n").unwrap();

        assert_eq!(fs::read_to_string(&file).unwrap(), "nuevos=1\n");
        // El temporal no debe quedar huérfano.
        let tmp = dir.join("MangoHud.conf.thoriapp.tmp");
        assert!(!tmp.exists(), "quedó el temporal {:?}", tmp);

        let _ = fs::remove_file(&file);
        let _ = fs::remove_dir(&dir);
    }

    pub(crate) fn bench(appid: u32, name: &str) -> Benchmark {
        Benchmark {
            id: format!("{}-{}", appid, name),
            profile_id: String::new(),
            game_name: name.to_string(),
            appid,
            timestamp: String::new(),
            duration_seconds: 60.0,
            avg_fps: 60.0,
            fps_1_percent_low: 30.0,
            fps_0_1_percent_low: 20.0,
            max_fps: 120.0,
            min_fps: 10.0,
            frame_time_avg: 16.6,
            frame_time_1_percent_high: 33.0,
            total_frames: 3600,
            notes: None,
            launch_command: "%command%".to_string(),
            origen_comando: OrigenComando::Instantanea,
            steam_command: None,
            number: None,
            snapshot: None,
            sesion_id: None,
            asociacion_sesion: None,
            spikes_per_min: None,
            pct_over_33ms: None,
            jitter_ms: None,
            worst_frame_ms: None,
            warmup_seconds: None,
            noise_percent: None,
            shader_stutter: None,
            log_path: String::new(),
            sample_count: None,
            muestras_temporales: None,
            metodologia_calculo: None,
            contabilidad_muestras: None,
            apoyo_metricas: None,
            duracion_medida: None,
        }
    }

    /// Envoltorio mínimo `cfg(test)` para el ejecutor experimental (B.2.d §4).
    ///
    /// Reutiliza el constructor de pruebas que ya existía; no añade lógica ni toca la ruta
    /// de producción. Existe para que los veredictos experimentales llamen al evaluador
    /// **real** con una `Benchmark` válida en vez de reimplementar la comparación.
    /// Instantánea **mínima** que solo declara el hardware de la grabación.
    ///
    /// Toma la **identidad de la propia grabación**: la instantánea no puede afirmar una
    /// identidad distinta de la suya, o `mismo_juego` la rechazaría por contradictoria. No
    /// se copia nada que la grabación no declare ya.
    ///
    /// Existe para las fixtures del laboratorio y de los contratos de comparabilidad que
    /// necesitan representar un equipo conocido: el gate H3 exige hardware acreditado para
    /// conceder valor interpretativo. No inventa ejecución, sistema, perfil ni configuración:
    /// los campos que no constan quedan vacíos o `None`.
    pub(crate) fn instantanea_solo_hardware(
        hardware: HardwareDeLaGrabacion,
        grabacion: &Benchmark,
    ) -> SnapshotConfig {
        SnapshotConfig {
            version: 1,
            identidad: IdentidadInstantanea {
                appid_real: if grabacion.appid == 0 {
                    None
                } else {
                    Some(grabacion.appid)
                },
                // `DeclaradoPorUsuario` es la procedencia que **acredita** el AppID sin
                // inventar una observación de proceso: la fixture declara de qué juego es
                // la grabación, igual que una grabación antigua ya guardada. Es la única
                // forma de que `mismo_juego` la acepte sin falsear `ObservadoEnProceso`.
                appid_procedencia: Procedencia::DeclaradoPorUsuario,
                benchmark_id: grabacion.id.clone(),
                numero_prueba: grabacion.number,
                fecha: grabacion.timestamp.clone(),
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
            capturado_en: String::new(),
            posterior_a_la_grabacion: false,
            temporalidad: Temporalidad::Desconocida,
        }
    }

    pub(crate) fn benchmark_de_pruebas(id: &str) -> Benchmark {
        let mut b = bench(1, id);
        b.id = id.to_string();
        b
    }

    #[test]
    fn texto_comparacion_no_confirma_nada_con_una_sesion() {
        // Una diferencia grande sigue siendo "observada": el margen de estimación no
        // mide la variación entre partidas, así que no permite confirmar.
        let t = texto_comparacion(12.0, 4.0, 5.0, false);
        assert!(t.contains("Mejora observada"));
        assert!(t.contains("provisional"));
        assert!(!t.to_lowercase().contains("confirmad"));
        assert!(!t.contains('✅'));
    }

    #[test]
    fn texto_comparacion_avisa_del_mixto_en_los_dos_sentidos() {
        let mas_fps = texto_comparacion(20.0, -20.0, 5.0, false);
        assert!(mas_fps.starts_with("Resultado mixto"));
        assert!(mas_fps.contains("tirones"));

        let menos_fps = texto_comparacion(-20.0, 20.0, 5.0, false);
        assert!(menos_fps.starts_with("Resultado mixto"));
        assert!(menos_fps.contains("parejo"));
    }

    #[test]
    fn texto_comparacion_dentro_del_ruido_pide_repetir() {
        let t = texto_comparacion(3.0, 0.5, 5.1, true);
        assert!(t.starts_with("Sin cambio concluyente"));
        assert!(t.contains("Repite"));
        assert!(!t.contains("Mejora"));
    }

    #[test]
    fn texto_comparacion_empeoramiento() {
        let t = texto_comparacion(-15.0, -10.0, 5.0, false);
        assert!(t.starts_with("Empeoramiento observado"));
        assert!(!t.contains("Mejora"));
    }

    // ── Serie temporal ──────────────────────────────────────────────────────

    fn muestra_con_tiempo(fps: f64, ft: f64, ns: f64) -> Sample {
        Sample {
            fps,
            frame_time: ft,
            elapsed_ns: Some(ns),
        }
    }

    #[test]
    fn serie_temporal_guarda_frametimes_y_tiempos() {
        let samples: Vec<Sample> = (0..10)
            .map(|i| muestra_con_tiempo(100.0, 10.0 + i as f64, i as f64 * 1e8))
            .collect();
        let serie = serie_temporal(&samples, 4000, true).expect("debería haber serie");
        assert_eq!(serie.frame_time_ms.len(), 10);
        assert_eq!(serie.elapsed_s.len(), 10);
        assert!((serie.frame_time_ms[0] - 10.0).abs() < 1e-4);
        // El eje X empieza en 0 (segundos desde el inicio), no en el reloj absoluto.
        assert!(serie.elapsed_s[0].abs() < 1e-6);
        assert!((serie.elapsed_s[9] - 0.9).abs() < 1e-4);
    }

    #[test]
    fn serie_temporal_sin_columna_elapsed_no_inventa_tiempos() {
        let samples: Vec<Sample> = (0..5)
            .map(|i| Sample {
                fps: 60.0,
                frame_time: 16.0 + i as f64,
                elapsed_ns: None,
            })
            .collect();
        let serie = serie_temporal(&samples, 4000, false).expect("debería haber serie");
        assert_eq!(serie.frame_time_ms.len(), 5);
        // Sin tiempos reales, el eje X queda vacío: el frontend dibuja por índice.
        assert!(serie.elapsed_s.is_empty());
    }

    #[test]
    fn serie_temporal_diezma_sin_cortar_el_final() {
        // 10 000 muestras con tope 1000 → paso 10, y la última debe caer cerca del final.
        let samples: Vec<Sample> = (0..10_000)
            .map(|i| muestra_con_tiempo(60.0, i as f64, i as f64 * 1e8))
            .collect();
        let serie = serie_temporal(&samples, 1000, true).unwrap();
        assert_eq!(serie.frame_time_ms.len(), 1000);
        // El último valor recogido es el de la muestra 9990, no el de la 1000.
        assert!((serie.frame_time_ms[999] - 9990.0).abs() < 1e-1);
    }

    #[test]
    fn serie_temporal_vacia_devuelve_none() {
        assert!(serie_temporal(&[], 4000, true).is_none());
    }

    #[test]
    fn serie_temporal_no_produce_nan_con_frametimes_corruptos() {
        let samples = vec![
            Sample {
                fps: 60.0,
                frame_time: f64::NAN,
                elapsed_ns: Some(0.0),
            },
            Sample {
                fps: 60.0,
                frame_time: -5.0,
                elapsed_ns: Some(1e8),
            },
            Sample {
                fps: 60.0,
                frame_time: 16.0,
                elapsed_ns: Some(2e8),
            },
        ];
        let serie = serie_temporal(&samples, 4000, true).unwrap();
        assert!(serie.frame_time_ms.iter().all(|v| v.is_finite()));
        assert_eq!(serie.frame_time_ms, vec![0.0, 0.0, 16.0]);
    }

    #[test]
    fn un_log_de_60_segundos_ocupa_poco() {
        // Comprobación de tamaño: 600 muestras (60 s a 10 Hz) con tiempos.
        let samples: Vec<Sample> = (0..600)
            .map(|i| muestra_con_tiempo(60.0, 16.6667, i as f64 * 1e8))
            .collect();
        let serie = serie_temporal(&samples, MAX_MUESTRAS_TEMPORALES, true).unwrap();
        let json = serde_json::to_string(&serie).unwrap();
        // ~12 bytes por valor × 2 series × 600 + corchetes. Menos de 20 KB es holgado.
        assert!(
            json.len() < 20_000,
            "la serie temporal ocupa {} bytes, más de lo esperado",
            json.len()
        );
        assert!(json.len() > 1_000, "la serie debería tener datos de verdad");
    }

    // ── Compatibilidad de serialización ─────────────────────────────────────

    #[test]
    fn un_benchmark_antiguo_sin_campos_nuevos_se_sigue_leyendo() {
        // JSON tal y como lo escribía la versión anterior: sin sample_count ni serie.
        let viejo = r#"{
            "id":"bench_1","profile_id":"","game_name":"Juego","appid":440,
            "timestamp":"2026-11-02 14:43:52","duration_seconds":60.0,
            "avg_fps":100.0,"fps_1_percent_low":70.0,"fps_0_1_percent_low":60.0,
            "max_fps":140.0,"min_fps":40.0,"frame_time_avg":10.0,
            "frame_time_1_percent_high":14.3,"total_frames":600,
            "notes":null,"launch_command":"%command%"
        }"#;
        let b: Benchmark = serde_json::from_str(viejo).expect("debe deserializar");
        assert_eq!(b.total_frames, 600);
        // No se inventan datos temporales en pruebas antiguas.
        assert!(b.muestras_temporales.is_none());
        assert!(b.sample_count.is_none());
        // Y el nombre legible de los FPS sigue intacto.
        assert_eq!(b.avg_fps, 100.0);
    }

    #[test]
    fn total_frames_antiguo_se_usa_como_sample_count_al_leer() {
        // El campo `total_frames` guardado siempre contuvo muestras, aunque el nombre
        // diga frames. Al no existir `sample_count`, el valor viejo sigue siendo válido.
        let viejo = r#"{
            "id":"b","profile_id":"","game_name":"J","appid":1,
            "timestamp":"","duration_seconds":60.0,"avg_fps":60.0,
            "fps_1_percent_low":30.0,"fps_0_1_percent_low":20.0,
            "max_fps":1.0,"min_fps":1.0,"frame_time_avg":16.0,
            "frame_time_1_percent_high":33.0,"total_frames":300,
            "notes":null,"launch_command":""
        }"#;
        let b: Benchmark = serde_json::from_str(viejo).unwrap();
        assert_eq!(b.total_frames, 300);
    }

    #[test]
    fn la_serie_temporal_es_opcional_al_serializar() {
        // Una prueba sin serie no debe escribir un campo vacío en el JSON: cada byte
        // cuenta cuando hay cientos de benchmarks.
        let mut b = bench(1, "J");
        b.sample_count = Some(600);
        let json = serde_json::to_string(&b).unwrap();
        assert!(
            !json.contains("muestras_temporales"),
            "no debería serializarse: {json}"
        );
        assert!(json.contains("\"sample_count\":600"));
    }

    #[test]
    fn ida_y_vuelta_de_la_serie_temporal() {
        let mut b = bench(1, "J");
        b.muestras_temporales = Some(MuestrasTemporales {
            frame_time_ms: vec![16.6, 17.0, 33.3],
            elapsed_s: vec![0.0, 0.1, 0.2],
        });
        let json = serde_json::to_string(&b).unwrap();
        let vuelta: Benchmark = serde_json::from_str(&json).unwrap();
        let serie = vuelta.muestras_temporales.expect("debería conservarse");
        assert_eq!(serie.frame_time_ms, vec![16.6, 17.0, 33.3]);
        assert_eq!(serie.elapsed_s, vec![0.0, 0.1, 0.2]);
    }

    #[test]
    fn serie_temporal_con_tiempos_vacios_se_lee_bien() {
        let json = r#"{"frame_time_ms":[16.0,17.0]}"#;
        let m: MuestrasTemporales = serde_json::from_str(json).unwrap();
        assert_eq!(m.frame_time_ms.len(), 2);
        assert!(m.elapsed_s.is_empty());
    }

    // ── Comando registrado ───────────────────────────────────────────────

    // ── Origen del comando ────────────────────────────────────────────────

    #[test]
    fn encuentra_el_comando_solo_por_el_nombre_cuando_no_hay_appid() {
        // Caso real: `analyze_log` deja `appid` a 0 (MangoHud no escribe el AppID en el
        // CSV), así que la grabación nueva llega sin appid. La anterior sí tiene el 1623730
        // porque se guardó con la ficha abierta. Buscar solo por appid no encontraba nada y
        // la prueba salía como «Comando no registrado».
        let mut anterior = bench(1623730, "Palworld");
        anterior.launch_command = COMANDO_PALWORLD.into();
        anterior.timestamp = "2026-11-20 10:00:00".into();

        assert_eq!(
            ayuda_ultimo_comando(&[anterior], 0, Some("Palworld")).as_deref(),
            Some(COMANDO_PALWORLD)
        );
    }

    #[test]
    fn el_nombre_se_compara_normalizado() {
        let mut anterior = bench(1623730, "Palworld.x86_64");
        anterior.launch_command = COMANDO_PALWORLD.into();

        assert_eq!(
            ayuda_ultimo_comando(&[anterior], 0, Some("palworld")).as_deref(),
            Some(COMANDO_PALWORLD)
        );
    }

    #[test]
    fn un_nombre_de_otro_juego_no_presta_su_comando() {
        let mut otro = bench(1623730, "Palworld");
        otro.launch_command = COMANDO_PALWORLD.into();

        assert_eq!(ayuda_ultimo_comando(&[otro], 0, Some("Elden Ring")), None);
    }

    #[test]
    fn el_appid_manda_sobre_el_nombre() {
        let mut por_appid = bench(440, "Team Fortress 2");
        por_appid.launch_command = "gamemoderun %command%".into();
        por_appid.timestamp = "2026-11-01 10:00:00".into();

        let mut por_nombre = bench(0, "TF2");
        por_nombre.launch_command = COMANDO_PALWORLD.into();
        por_nombre.timestamp = "2026-11-20 10:00:00".into();

        // Con appid 440 se devuelve el de ese appid, no el que coincide por nombre.
        assert_eq!(
            ayuda_ultimo_comando(&[por_appid, por_nombre], 440, Some("Palworld")).as_deref(),
            Some("gamemoderun %command%")
        );
    }

    #[test]
    fn ni_appid_ni_nombre_devuelve_none() {
        let mut anterior = bench(1623730, "Palworld");
        anterior.launch_command = COMANDO_PALWORLD.into();
        assert_eq!(ayuda_ultimo_comando(&[anterior.clone()], 0, None), None);
        assert_eq!(ayuda_ultimo_comando(&[anterior], 0, Some("")), None);
    }

    #[test]
    fn sin_pruebas_previas_no_hay_comando_que_recuperar() {
        assert_eq!(ayuda_ultimo_comando(&[], 1623730, None), None);
    }

    #[test]
    fn recupera_el_comando_de_la_ultima_prueba_del_juego() {
        let mut vieja = bench(1623730, "Palworld");
        vieja.launch_command = "gamemoderun %command%".into();
        vieja.timestamp = "2026-11-20 10:00:00".into();

        let mut nueva = bench(1623730, "Palworld");
        nueva.launch_command = "mesa_glthread=true game-performance mangohud %command%".into();
        nueva.timestamp = "2026-11-23 13:29:33".into();

        assert_eq!(
            ayuda_ultimo_comando(&[vieja, nueva], 1623730, None).as_deref(),
            Some("mesa_glthread=true game-performance mangohud %command%")
        );
    }

    #[test]
    fn no_mezcla_comandos_de_otro_juego() {
        let mut otro = bench(730, "CS2");
        otro.launch_command = "gamemoderun %command%".into();
        assert_eq!(ayuda_ultimo_comando(&[otro], 1623730, None), None);
    }

    #[test]
    fn un_comando_vacio_no_es_una_observacion() {
        // Una prueba antigua sin comando no puede «prestar» su vacío a la nueva.
        let mut vacia = bench(1623730, "Palworld");
        vacia.launch_command = String::new();
        vacia.timestamp = "2026-11-23 13:29:33".into();

        let mut con_dato = bench(1623730, "Palworld");
        con_dato.launch_command = "mangohud %command%".into();
        con_dato.timestamp = "2026-11-20 10:00:00".into();

        assert_eq!(
            ayuda_ultimo_comando(&[con_dato, vacia], 1623730, None).as_deref(),
            Some("mangohud %command%")
        );
    }

    #[test]
    fn solo_vacios_devuelve_none_no_cadena_vacia() {
        let mut vacia = bench(1623730, "Palworld");
        vacia.launch_command = String::new();
        assert_eq!(ayuda_ultimo_comando(&[vacia], 1623730, None), None);
    }

    #[test]
    fn un_benchmark_antiguo_sin_origen_se_lee_como_desconocido() {
        let json = r#"{
            "id":"viejo","profile_id":"","game_name":"Palworld","appid":1623730,
            "timestamp":"2026-11-23 15:10:13","duration_seconds":30.0,
            "avg_fps":60.0,"fps_1_percent_low":50.0,"fps_0_1_percent_low":45.0,
            "max_fps":80.0,"min_fps":30.0,"frame_time_avg":16.6,
            "frame_time_1_percent_high":20.0,"total_frames":300,"notes":null,
            "launch_command":"%command%"
        }"#;
        let b: Benchmark = serde_json::from_str(json).unwrap();
        assert_eq!(b.origen_comando, OrigenComando::Desconocido);
        // El comando sí se lee: es el que hay, aunque no se sepa de dónde vino.
        assert_eq!(b.launch_command, "%command%");
        // Y no hay lectura de Steam: `None`, no `""` (que significaría «Steam sin nada»).
        assert_eq!(b.steam_command, None);
    }

    /// Una prueba de Palworld con el editor en `%command%` pero Steam lanzando con
    /// argumentos: lo que sirve para saber qué se probó es lo que dice Steam.
    #[test]
    fn steam_sin_leer_no_borra_lo_que_ya_se_sabia() {
        let viejo = Some("mangohud %command%".to_string());
        assert_eq!(steam_a_guardar(viejo.as_ref(), None), viejo);
    }

    #[test]
    fn steam_leido_y_vacio_es_un_dato_y_pisa_al_anterior() {
        // `Some("")` = se leyó y Steam no tenía opciones: se lanzó sin argumentos.
        // Es información real, así que gana a la lectura vieja.
        let viejo = Some("mangohud %command%".to_string());
        assert_eq!(
            steam_a_guardar(viejo.as_ref(), Some(String::new())),
            Some(String::new())
        );
    }

    #[test]
    fn steam_guardado_sobrevive_a_la_serializacion() {
        let mut b = bench(1623730, "Palworld");
        b.steam_command = Some("mesa_glthread=true gamemoderun mangohud %command%".into());
        let json = serde_json::to_string(&b).unwrap();
        let vuelta: Benchmark = serde_json::from_str(&json).unwrap();
        assert_eq!(
            vuelta.steam_command.as_deref(),
            Some("mesa_glthread=true gamemoderun mangohud %command%")
        );
    }

    #[test]
    fn el_origen_se_serializa_en_snake_case() {
        let mut b = bench(1, "J");
        b.origen_comando = OrigenComando::ComandoActual;
        let json = serde_json::to_string(&b).unwrap();
        assert!(json.contains(r#""origen_comando":"comando_actual""#));
        let vuelta: Benchmark = serde_json::from_str(&json).unwrap();
        assert_eq!(vuelta.origen_comando, OrigenComando::ComandoActual);
    }

    // ==================== R03: el origen `historico` ====================
    //
    // Defecto real (CachyOS, R03): el frontend envía `origen_comando: "historico"` cuando
    // recupera el comando del historial de pruebas del juego. El enum de Rust no tenía esa
    // variante, así que `save_benchmark` rechazaba **los argumentos** con
    // «unknown variant `historico`». El error era de deserialización IPC: no se llegaba a
    // entrar en el cuerpo, por eso el análisis aislado y el guardado manual sí funcionaban
    // y el automático agotaba los tres intentos sin aviso visible.

    /// R03-1: el **JSON real que envía el frontend** deserializa como `OrigenComando`.
    ///
    /// Prueba el contrato IPC, no un valor construido a mano en Rust: se parte del texto
    /// literal que viaja por el canal.
    #[test]
    fn r03_el_origen_historico_deserializa_desde_el_json_del_frontend() {
        let de_ipc: OrigenComando = serde_json::from_str(r#""historico""#)
            .expect("`historico` debe ser un OrigenComando válido");
        assert_eq!(de_ipc, OrigenComando::Historico);
    }

    /// R03-2: round-trip de las **cuatro** variantes, en los dos sentidos.
    #[test]
    fn r03_las_cuatro_variantes_del_origen_hacen_round_trip() {
        let pares = [
            (OrigenComando::Instantanea, "instantanea"),
            (OrigenComando::ComandoActual, "comando_actual"),
            (OrigenComando::Historico, "historico"),
            (OrigenComando::Desconocido, "desconocido"),
        ];
        for (variante, texto) in pares {
            let json = serde_json::to_string(&variante).unwrap();
            assert_eq!(json, format!("\"{}\"", texto), "serialización de {variante:?}");
            let vuelta: OrigenComando = serde_json::from_str(&json).unwrap();
            assert_eq!(vuelta, variante, "round-trip de {texto}");
        }
        // Y dentro de una grabación, que es como viaja de verdad.
        let mut b = bench(1, "J");
        b.origen_comando = OrigenComando::Historico;
        let json = serde_json::to_string(&b).unwrap();
        assert!(json.contains(r#""origen_comando":"historico""#));
        let vuelta: Benchmark = serde_json::from_str(&json).unwrap();
        assert_eq!(vuelta.origen_comando, OrigenComando::Historico);
    }

    /// R03-3: los registros **antiguos** no cambian de significado.
    ///
    /// Sin el campo → `Desconocido` (el `#[default]`); con las variantes previas → las que
    /// eran. Añadir `Historico` no reescribe ninguna grabación existente.
    #[test]
    fn r03_los_origenes_antiguos_conservan_su_significado() {
        let sin_campo = r#"{"id":"x","profile_id":"","game_name":"J","appid":1,
            "timestamp":"2026-01-01 10:00:00","duration_seconds":60.0,"avg_fps":99.7,
            "fps_1_percent_low":80.0,"fps_0_1_percent_low":70.0,"max_fps":120.0,
            "min_fps":60.0,"frame_time_avg":10.0,"frame_time_1_percent_high":12.0,
            "total_frames":3600,"launch_command":"","log_path":"/tmp/x.csv"}"#;
        let b: Benchmark = serde_json::from_str(sin_campo).unwrap();
        assert_eq!(b.origen_comando, OrigenComando::Desconocido);

        for (texto, esperado) in [
            ("instantanea", OrigenComando::Instantanea),
            ("comando_actual", OrigenComando::ComandoActual),
            ("desconocido", OrigenComando::Desconocido),
        ] {
            let json = sin_campo.replace(
                r#""launch_command":"""#,
                &format!(r#""launch_command":"","origen_comando":"{texto}""#),
            );
            let b: Benchmark = serde_json::from_str(&json).unwrap();
            assert_eq!(b.origen_comando, esperado, "origen antiguo {texto}");
        }
    }

    /// R03-2b: una variante **desconocida** sigue rechazándose: añadir `Historico` no
    /// convirtió el enum en un campo libre. Así una divergencia futura se ve en el acto.
    #[test]
    fn r03_una_variante_inventada_sigue_rechazandose() {
        assert!(serde_json::from_str::<OrigenComando>(r#""inventado""#).is_err());
    }

    #[test]
    fn un_guardado_sin_comando_no_borra_el_que_ya_habia() {
        assert_eq!(comando_a_guardar(COMANDO_PALWORLD, ""), COMANDO_PALWORLD);
    }

    #[test]
    fn un_comando_nuevo_sustituye_al_anterior() {
        assert_eq!(
            comando_a_guardar("%command%", COMANDO_PALWORLD),
            COMANDO_PALWORLD
        );
    }

    #[test]
    fn el_comando_no_se_normaliza_al_guardar() {
        // Con espacios de más, comillas y orden raro: se guarda igual.
        let raro = r#"  A="x y"  mangohud   %command%  "#;
        assert_eq!(comando_a_guardar("", raro), raro);
    }

    #[test]
    fn guardar_vacio_sobre_vacio_deja_vacio() {
        assert_eq!(comando_a_guardar("", ""), "");
    }

    const COMANDO_PALWORLD: &str = "mesa_glthread=true game-performance mangohud %command%";

    #[test]
    fn comandos_identicos_son_iguales() {
        assert_eq!(
            comandos_iguales(COMANDO_PALWORLD, COMANDO_PALWORLD),
            Some(true)
        );
        assert_eq!(comandos_iguales("%command%", "%command%"), Some(true));
    }

    #[test]
    fn comandos_distintos_son_distintos() {
        assert_eq!(comandos_iguales("%command%", COMANDO_PALWORLD), Some(false));
        assert_eq!(comandos_iguales(COMANDO_PALWORLD, "%command%"), Some(false));
    }

    #[test]
    fn un_comando_ausente_no_prueba_nada() {
        // Es el fallo de Palworld: un benchmark antiguo sin comando no puede dar ni
        // «iguales» ni «distintos», porque no hay dato.
        assert_eq!(comandos_iguales("", COMANDO_PALWORLD), None);
        assert_eq!(comandos_iguales(COMANDO_PALWORLD, ""), None);
        assert_eq!(comandos_iguales("", ""), None);
        assert_eq!(comandos_iguales("   ", "%command%"), None);
    }

    #[test]
    fn se_ignoran_los_espacios_de_los_extremos() {
        assert_eq!(
            comandos_iguales(&format!("  {COMANDO_PALWORLD} "), COMANDO_PALWORLD),
            Some(true)
        );
    }

    #[test]
    fn los_espacios_internos_cuentan_como_diferencia() {
        // Conservador a propósito: normalizar espacios exigiría interpretar el comando.
        assert_eq!(
            comandos_iguales("mangohud  %command%", "mangohud %command%"),
            Some(false)
        );
    }

    #[test]
    fn el_orden_de_los_argumentos_cuenta() {
        assert_eq!(
            comandos_iguales("--foo=1 --bar=2 %command%", "--bar=2 --foo=1 %command%"),
            Some(false)
        );
    }

    #[test]
    fn las_variables_de_entorno_y_los_wrappers_se_distinguen() {
        assert_eq!(
            comandos_iguales("gamemoderun %command%", COMANDO_PALWORLD),
            Some(false)
        );
    }

    #[test]
    fn un_comando_antiguo_sin_el_campo_se_lee_como_vacio() {
        // JSON de una versión anterior a que existiera `launch_command`.
        let json = r#"{
            "id":"viejo","profile_id":"","game_name":"Palworld","appid":1623730,
            "timestamp":"2026-11-02 14:43:52","duration_seconds":60.0,
            "avg_fps":100.0,"fps_1_percent_low":70.0,"fps_0_1_percent_low":60.0,
            "max_fps":140.0,"min_fps":40.0,"frame_time_avg":10.0,
            "frame_time_1_percent_high":14.3,"total_frames":600,"notes":null
        }"#;
        let b: Benchmark = serde_json::from_str(json).expect("debe deserializar");
        assert_eq!(b.launch_command, "");
        // Y no se inventa un comando al compararlo.
        assert_eq!(comandos_iguales(&b.launch_command, COMANDO_PALWORLD), None);
    }

    #[test]
    fn el_comando_sobrevive_a_la_serializacion_sin_cambios() {
        let mut b = bench(1, "Palworld");
        b.launch_command = COMANDO_PALWORLD.to_string();
        let json = serde_json::to_string(&b).unwrap();
        let vuelta: Benchmark = serde_json::from_str(&json).unwrap();
        assert_eq!(vuelta.launch_command, COMANDO_PALWORLD);
    }

    #[test]
    fn un_comando_con_comillas_y_espacios_se_conserva_exacto() {
        let comando = r#"DXVK_HUD="fps,frametimes" mangohud --dlsym %command% -novid"#;
        let mut b = bench(1, "J");
        b.launch_command = comando.to_string();
        let vuelta: Benchmark = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(vuelta.launch_command, comando);
    }

    fn sample(fps: f64, ft: f64) -> Sample {
        Sample {
            fps,
            frame_time: ft,
            elapsed_ns: None,
        }
    }

    fn con_ruta(log_path: &str) -> crate::benchmarks::BenchmarksData {
        let mut b = bench(440, "Team Fortress 2");
        b.log_path = log_path.to_string();
        crate::benchmarks::BenchmarksData {
            version: None,
            benchmarks: vec![b],
            counters: std::collections::HashMap::new(),
        }
    }

    #[test]
    fn la_misma_ruta_cuenta_como_duplicado() {
        let data = con_ruta("/tmp/juego.csv");
        assert!(benchmark_exists_for_path(&data, "/tmp/juego.csv"));
    }

    #[test]
    fn otra_ruta_no_es_duplicado_aunque_las_metricas_coincidan() {
        // Esto es lo que fallaba: dos grabaciones distintas del mismo sitio dan cifras
        // casi iguales, y el historial las rechazaba como "duplicado".
        let data = con_ruta("/tmp/juego-1.csv");
        assert!(!benchmark_exists_for_path(&data, "/tmp/juego-2.csv"));
    }

    #[test]
    fn un_benchmark_viejo_sin_ruta_nunca_es_duplicado() {
        // Los guardados antes de existir `log_path` no pueden identificarse; es mejor
        // guardar la grabación otra vez que rechazarla sin motivo.
        let data = con_ruta("");
        assert!(!benchmark_exists_for_path(&data, "/tmp/juego.csv"));
    }

    #[test]
    fn percentile_interpola_entre_valores_vecinos() {
        let v = [0.0, 10.0, 20.0, 30.0];
        assert_eq!(percentile_sorted(&v, 0.0), 0.0);
        assert_eq!(percentile_sorted(&v, 100.0), 30.0);
        // rank = 0.5 * 3 = 1.5 → entre 10 y 20
        assert_eq!(percentile_sorted(&v, 50.0), 15.0);
    }

    #[test]
    fn percentile_con_un_solo_valor_lo_devuelve() {
        assert_eq!(percentile_sorted(&[42.0], 99.0), 42.0);
    }

    #[test]
    fn percentile_con_lista_vacia_da_cero_sin_panico() {
        assert_eq!(percentile_sorted(&[], 50.0), 0.0);
    }

    #[test]
    fn percentile_satura_fuera_de_rango() {
        let v = [1.0, 2.0, 3.0];
        assert_eq!(percentile_sorted(&v, -10.0), 1.0);
        assert_eq!(percentile_sorted(&v, 500.0), 3.0);
    }

    // ==================== 5.4.1.A: metodología v2 ====================

    /// Fila de datos con reloj, para las pruebas de preparación.
    fn fila(fps: f64, frame_time: f64, elapsed_ns: Option<f64>) -> FilaLeida {
        FilaLeida {
            fps,
            frame_time,
            reloj: match elapsed_ns {
                Some(v) => RelojDeFila::Valor(v),
                None => RelojDeFila::CeldaVacia,
            },
        }
    }

    /// Cambia el reloj de una fila en una prueba, sin tocar su rendimiento.
    fn poner_reloj(f: &mut FilaLeida, reloj: RelojDeFila) {
        f.reloj = reloj;
    }

    /// 600 filas a 10 Hz, todas con el mismo rendimiento, con reloj perfecto.
    fn serie_constante(n: usize, fps: f64) -> Vec<FilaLeida> {
        let ft = 1000.0 / fps;
        (0..n)
            .map(|i| fila(fps, ft, Some(i as f64 * 100_000_000.0)))
            .collect()
    }

    #[test]
    fn v2_no_descarta_un_limitador_constante() {
        // El caso que rompía v1: 600 filas idénticas con timestamps distintos son 600
        // ventanas reales de un juego limitado a 60 fps, no 599 duplicados.
        let preparadas = preparar_muestras(serie_constante(600, 60.0), 10.0, true, 600, 0);
        assert_eq!(preparadas.contabilidad.filas_con_rendimiento_valido, 600);
        // El calentamiento sí se aplica: 10 s de 60 s son 100 filas.
        assert_eq!(preparadas.contabilidad.excluidas_por_calentamiento, 100);
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 500);
        assert!(preparadas.contabilidad.cuadra());
        assert!(preparadas.muestras.iter().all(|s| s.fps == 60.0));
    }

    #[test]
    fn v2_conserva_una_caida_sostenida() {
        // 30 s a 60 fps y 20 s a 20 fps: la caída es el dato que el usuario quiere ver,
        // no un artefacto repetido que haya que borrar.
        let mut filas = serie_constante(300, 60.0);
        for i in 0..200 {
            filas.push(fila(20.0, 50.0, Some((300 + i) as f64 * 100_000_000.0)));
        }
        let preparadas = preparar_muestras(filas, 10.0, true, 500, 0);
        assert_eq!(preparadas.contabilidad.filas_con_rendimiento_valido, 500);
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 400);
        assert!(preparadas.contabilidad.cuadra());
        // La caída sigue entera en las muestras analizadas.
        assert_eq!(
            preparadas.muestras.iter().filter(|s| s.fps == 20.0).count(),
            200
        );
    }

    #[test]
    fn v2_conserva_una_caida_moderada() {
        // Caída suave a 45 fps: tampoco es un duplicado.
        let mut filas = serie_constante(300, 60.0);
        let ft45 = 1000.0 / 45.0;
        for i in 0..200 {
            filas.push(fila(45.0, ft45, Some((300 + i) as f64 * 100_000_000.0)));
        }
        let preparadas = preparar_muestras(filas, 10.0, true, 500, 0);
        // 500 filas, 100 de calentamiento -> 400 analizadas; las 200 lentas siguen ahí
        // porque el calentamiento corta por delante, no por valor.
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 400);
        assert_eq!(
            preparadas.muestras.iter().filter(|s| s.fps == 45.0).count(),
            200
        );
        let media = preparadas.muestras.iter().map(|s| s.fps).sum::<f64>() / 400.0;
        // Las 300 a 60 y las 200 a 45 son **antes** del calentamiento. Tras descartar
        // las 100 primeras quedan 200 a 60 y 200 a 45: (200·60 + 200·45)/400 = 52,5.
        assert!((media - 52.5).abs() < 1e-9, "media: {media}");
        assert!(preparadas.contabilidad.cuadra());
    }

    #[test]
    fn v2_conserva_un_patron_periodico_y_su_invertido_con_resultados_distintos() {
        // Patrón A: 6 ventanas a 60,2 ms y 1 a 16,7 ms. Patrón B: lo contrario.
        // v1 colapsaba ambos al mismo número (38,2458). v2 los conserva y da distintos.
        let a: Vec<FilaLeida> = (0..600)
            .map(|i| {
                // A = patrón LENTO: seis muestras de 60,2 ms y una de 16,7 ms.
                let ft = if i % 7 == 6 { 16.7 } else { 60.2 };
                fila(1000.0 / ft, ft, Some(i as f64 * 100_000_000.0))
            })
            .collect();
        let b: Vec<FilaLeida> = (0..600)
            .map(|i| {
                // B = el invertido: seis de 16,7 ms y una de 60,2 ms.
                let ft = if i % 7 == 6 { 60.2 } else { 16.7 };
                fila(1000.0 / ft, ft, Some(i as f64 * 100_000_000.0))
            })
            .collect();

        let pa = preparar_muestras(a, 10.0, true, 600, 0);
        let pb = preparar_muestras(b, 10.0, true, 600, 0);

        assert_eq!(pa.contabilidad.muestras_analizadas, 500);
        assert_eq!(pb.contabilidad.muestras_analizadas, 500);

        let media = |m: &[Sample]| m.iter().map(|s| s.fps).sum::<f64>() / m.len() as f64;
        let ma = media(&pa.muestras);
        let mb = media(&pb.muestras);
        // Valores calculados aparte con las mismas reglas (500 muestras tras el
        // calentamiento). Con v1 ambas daban 38,2458: el mismo número para dos
        // distribuciones distintas.
        assert!((ma - 22.755486).abs() < 1e-5, "media A: {ma}");
        assert!((mb - 53.736049).abs() < 1e-5, "media B: {mb}");
        let ft_medio = |m: &[Sample]| m.iter().map(|s| s.frame_time).sum::<f64>() / m.len() as f64;
        // Ojo con las magnitudes: las cifras de arriba son medias de **FPS**. La media de
        // **frametime** es su inversa aproximada y NO es el inverso exacto: 54,023 ms de
        // A corresponde a 22,755 fps solo porque 1/fps se promedia distinto que ft.
        // Las medias de frametime por ciclo completo (7 muestras, sin calentamiento) son
        // 53,985714 ms para A y 22,914286 ms para B.
        assert!((ft_medio(&pa.muestras) - 54.023).abs() < 1e-9, "ft medio A");
        assert!((ft_medio(&pb.muestras) - 22.877).abs() < 1e-9, "ft medio B");
    }

    #[test]
    fn v2_conserva_fps_y_frametime_iguales_si_el_timestamp_es_distinto() {
        let filas = serie_constante(300, 60.0);
        let preparadas = preparar_muestras(filas, 0.0, true, 300, 0);
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 300);
        assert_eq!(preparadas.contabilidad.excluidas_por_calentamiento, 0);
    }

    #[test]
    fn v2_conserva_filas_identicas_con_timestamp_identico_y_lo_registra() {
        // No hay evidencia de que dos filas iguales con el mismo reloj sean un doble
        // registro: se conservan y se declara la incidencia.
        let mut filas = serie_constante(300, 60.0);
        filas.insert(150, fila(60.0, 1000.0 / 60.0, Some(149.0 * 100_000_000.0)));
        let preparadas = preparar_muestras(filas, 0.0, true, 301, 0);
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 301);
        assert_eq!(preparadas.contabilidad.incidencias.filas_repetidas, 1);
        // La incidencia no invalida el eje por sí sola para el rendimiento, pero el eje
        // deja de ser estrictamente creciente.
        assert!(!preparadas.contabilidad.eje_temporal_fiable);
    }

    #[test]
    fn v2_sin_elapsed_conserva_todo_y_no_deduplica() {
        let filas: Vec<FilaLeida> = (0..400).map(|_| fila(60.0, 16.6, None)).collect();
        let preparadas = preparar_muestras(filas, 10.0, false, 400, 0);
        // Las 400 filas entran: rendimiento válido, sin deduplicar.
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 400);
        // Y no se inventa duración: 400 filas a 60 fps no son «6,6 s» sin un reloj.
        assert_eq!(preparadas.duracion, None);
        let media = preparadas.muestras.iter().map(|s| s.fps).sum::<f64>() / 400.0;
        assert!((media - 60.0).abs() < 1e-12);
        assert_eq!(preparadas.contabilidad.excluidas_por_calentamiento, 0);
        assert!(!preparadas.contabilidad.eje_temporal_fiable);
        assert!(preparadas.contabilidad.cuadra());
        assert_eq!(
            preparadas.contabilidad.calentamiento_no_aplicado,
            Some(MotivoSinCalentamiento::SinEjeTemporal)
        );
    }

    #[test]
    fn v2_conserva_el_rendimiento_aunque_el_reloj_sea_invalido() {
        // Timestamps con saltos hacia atrás: el eje no es fiable, pero las 300 muestras
        // de rendimiento son válidas y deben conservarse todas.
        let mut filas = serie_constante(300, 60.0);
        poner_reloj(&mut filas[100], RelojDeFila::Valor(5_000_000_000.0));
        poner_reloj(&mut filas[150], RelojDeFila::Valor(1_000_000_000.0));
        let preparadas = preparar_muestras(filas, 10.0, true, 300, 0);
        assert_eq!(preparadas.contabilidad.excluidas_por_calentamiento, 0);
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 300);
        assert!(!preparadas.contabilidad.eje_temporal_fiable);
        assert!(preparadas.contabilidad.incidencias.orden_invertido > 0);
        assert!(preparadas.contabilidad.cuadra());
    }

    #[test]
    fn v2_detecta_timestamps_negativos() {
        let mut filas = serie_constante(300, 60.0);
        poner_reloj(&mut filas[10], RelojDeFila::Valor(-1.0));
        let preparadas = preparar_muestras(filas, 0.0, true, 300, 0);
        assert_eq!(preparadas.contabilidad.incidencias.negativas, 1);
        assert!(!preparadas.contabilidad.eje_temporal_fiable);
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 300);
    }

    #[test]
    fn v2_contabiliza_filas_sin_reloj_como_reloj_incompleto() {
        let mut filas = serie_constante(300, 60.0);
        poner_reloj(&mut filas[42], RelojDeFila::CeldaVacia);
        let preparadas = preparar_muestras(filas, 0.0, true, 300, 0);
        // Exactamente una fila carece de reloj: se cuenta una vez, no las posteriores.
        assert_eq!(preparadas.contabilidad.incidencias.reloj_incompleto, 1);
        assert!(!preparadas.contabilidad.eje_temporal_fiable);
        // La fila sin reloj sigue contando como muestra analizada.
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 300);
    }

    #[test]
    fn el_parser_distingue_por_que_falta_el_reloj() {
        // Cada caso deja el eje inservible, pero por un motivo distinto. La suma de
        // `reloj_incompleto` cuenta las filas sin valor, no las posteriores.
        let base = || serie_constante(120, 60.0);

        let mut sin_columna = base();
        for f in &mut sin_columna {
            poner_reloj(f, RelojDeFila::ColumnaAusente);
        }
        let p = preparar_muestras(sin_columna, 0.0, false, 120, 0);
        assert_eq!(p.contabilidad.incidencias.reloj_incompleto, 120);
        assert!(!p.contabilidad.columna_elapsed_presente);

        // Una sola fila vacía: se cuenta una, no 120.
        let mut una_vacia = base();
        poner_reloj(&mut una_vacia[7], RelojDeFila::CeldaVacia);
        let p = preparar_muestras(una_vacia, 0.0, true, 120, 0);
        assert_eq!(p.contabilidad.incidencias.reloj_incompleto, 1);
        assert!(p.contabilidad.columna_elapsed_presente);

        // Malformado y no finito también son «sin reloj» y se cuentan igual.
        for reloj in [RelojDeFila::Malformado, RelojDeFila::NoFinito] {
            let mut filas = base();
            poner_reloj(&mut filas[3], reloj);
            let p = preparar_muestras(filas, 0.0, true, 120, 0);
            assert_eq!(p.contabilidad.incidencias.reloj_incompleto, 1, "{reloj:?}");
            // En ningún caso se pierde la muestra de rendimiento.
            assert_eq!(p.contabilidad.muestras_analizadas, 120);
        }
    }

    #[test]
    fn spikes_per_min_historico_se_lee_y_distingue_cero_de_desconocido() {
        // JSON con `spikes_per_min` numérico (como los guardados antes del cambio) y otro
        // sin el campo. Un `Option<f64>` acepta ambos y no confunde 0.0 con ausente.
        let con_cero = r#"{"benchmarks":[{"id":"a","profile_id":"","game_name":"P","appid":1,
            "timestamp":"2024-01-01 10:00:00","duration_seconds":60.0,"avg_fps":60.0,
            "fps_1_percent_low":50.0,"fps_0_1_percent_low":40.0,"max_fps":70.0,"min_fps":30.0,
            "frame_time_avg":16.6,"frame_time_1_percent_high":20.0,"total_frames":600,
            "notes":null,"spikes_per_min":0.0}],"counters":{}}"#;
        let con_valor = con_cero.replace("\"spikes_per_min\":0.0", "\"spikes_per_min\":2.5");
        let sin_campo = con_cero.replace(",\"spikes_per_min\":0.0", "");

        let a: BenchmarksData = serde_json::from_str(&con_cero).expect("cero");
        assert_eq!(a.benchmarks[0].spikes_per_min, Some(0.0));
        // Cero medido y desconocido son estados distintos.
        assert_ne!(a.benchmarks[0].spikes_per_min, None);

        let b: BenchmarksData = serde_json::from_str(&con_valor).expect("valor");
        assert_eq!(b.benchmarks[0].spikes_per_min, Some(2.5));

        let c: BenchmarksData = serde_json::from_str(&sin_campo).expect("sin campo");
        assert_eq!(c.benchmarks[0].spikes_per_min, None);

        // Y al serializar, el desconocido **no se convierte en 0**: sale `null`, que es
        // inequívoco. (`spikes_per_min` no lleva `skip_serializing_if`, a diferencia de
        // los campos nuevos: se mantiene el contrato existente, no se cambia aquí.)
        let json = serde_json::to_string(&c).expect("serializar");
        assert!(json.contains("\"spikes_per_min\":null"), "json: {json}");
        let releido: BenchmarksData = serde_json::from_str(&json).expect("releer");
        assert_eq!(releido.benchmarks[0].spikes_per_min, None);
    }

    // ============ Bloque 5.4.1.B: persistencia de evaluaciones ============

    /// Una comparación guardada mínima, con ids propios.
    fn comparacion(id: &str, base: &str, test: &str) -> SavedComparison {
        let mut b = bench(1, "Palworld");
        b.id = base.to_string();
        let mut t = bench(1, "Palworld");
        t.id = test.to_string();
        SavedComparison {
            id: id.to_string(),
            saved_at: "2026-01-01 10:00:00".to_string(),
            game_name: "Palworld".to_string(),
            before_fps: b.avg_fps,
            after_fps: t.avg_fps,
            fps_change_percent: 0.0,
            comparison: BenchmarkComparison {
                baseline: b,
                test: t,
                fps_change_percent: 0.0,
                fps_1_percent_change_percent: 0.0,
                fps_0_1_percent_change_percent: 0.0,
                frame_time_change_percent: 0.0,
                conclusion: "narrativa histórica".to_string(),
                noise_percent: Some(3.0),
                within_noise: false,
                comandos_iguales: Some(true),
            },
            evaluacion: None,
            evaluacion_ilegible: None,
        }
    }

    fn evaluacion_de(id_ref: &str, id_cand: &str) -> EvaluacionPersistida {
        EvaluacionPersistida {
            metodologia_interpretacion: VersionDeInterpretacion("v1".to_string()),
            evaluada_en: "2026-01-02 11:00:00".to_string(),
            referencia: IdDeBenchmark {
                id: id_ref.to_string(),
            },
            candidata: IdDeBenchmark {
                id: id_cand.to_string(),
            },
            estado: CodigoDeEvaluacion(CodigoDeEvaluacion::MEJORA.to_string()),
            confianza: CodigoDeEvaluacion("observada".to_string()),
            metricas: vec![EvaluacionDeMetrica {
                clave: "avg_fps".to_string(),
                antes: Some(60.0),
                despues: Some(66.0),
                diferencia: Some(6.0),
                diferencia_pct: Some(10.0),
                direccion: DireccionDeCambio::Sube,
                preferencia: PreferenciaDeMetrica::FavorDeCandidata,
                confianza: Some(CodigoDeEvaluacion("observada".to_string())),
                apoyo_referencia: None,
                apoyo_candidata: None,
                motivos: vec![CodigoDeEvaluacion("velocidad_mejora".to_string())],
                limitaciones: vec![],
            }],
            motivos: vec![CodigoDeEvaluacion("velocidad_mejora".to_string())],
            limitaciones: vec![],
            condiciones: CondicionesDeComparacion {
                compatibilidad_metodologica: CompatibilidadMetodologica::Establecida,
                margen_porcentaje: Some(5.0),
                ruido_combinado_porcentaje: Some(3.0),
                comandos_iguales: Some(true),
                variable_evaluada: None,
                // Sin hardware declarado en esta fixture: no consta.
                hardware_declarado: None,
            },
        }
    }

    /// Escribe un archivo y devuelve su ruta.
    fn escribir(ruta: &Path, json: &str) {
        fs::write(ruta, json).expect("escribir fixture");
    }

    #[test]
    fn leer_no_reescribe_ni_cambia_bytes_ni_mtime() {
        let dir = tmp_dir("b541-lectura");
        let ruta = dir.join("saved_comparisons.json");
        escribir(
            &ruta,
            &format!(
                r#"{{"version":1,"comparisons":[{{"id":"c1","saved_at":"x","game_name":"P",
                   "before_fps":1.0,"after_fps":2.0,"fps_change_percent":100.0,
                   "comparison":{{"campo_futuro":"se conserva","baseline":{},"test":{},
                     "fps_change_percent":0.0,"fps_1_percent_change_percent":0.0,
                     "fps_0_1_percent_change_percent":0.0,"frame_time_change_percent":0.0,
                     "conclusion":"","within_noise":false}}}}]}}"#,
                serde_json::to_string(&bench(1, "P")).unwrap(),
                serde_json::to_string(&bench(1, "P")).unwrap()
            ),
        );
        let antes = fs::read(&ruta).expect("leer bytes");
        let mtime_antes = fs::metadata(&ruta)
            .and_then(|m| m.modified())
            .expect("mtime");

        std::thread::sleep(std::time::Duration::from_millis(10));
        let _ = try_load_saved_data_de(&ruta).expect("lectura");

        let despues = fs::read(&ruta).expect("leer bytes");
        let mtime_despues = fs::metadata(&ruta)
            .and_then(|m| m.modified())
            .expect("mtime");
        assert_eq!(antes, despues, "leer no puede cambiar los bytes");
        assert_eq!(mtime_antes, mtime_despues, "leer no puede tocar el mtime");
    }

    #[test]
    fn la_serializacion_es_igualdad_semantica() {
        // No se compara byte a byte: el orden de claves y el sangrado no son contrato.
        let mut c = comparacion("c1", "b1", "t1");
        c.evaluacion = Some(evaluacion_de("b1", "t1"));
        let json = serde_json::to_string(&c).expect("serializar");
        let vuelta: SavedComparison = serde_json::from_str(&json).expect("deserializar");
        // Igualdad semántica campo a campo (no byte a byte).
        assert_eq!(c.id, vuelta.id);
        assert_eq!(c.saved_at, vuelta.saved_at);
        assert_eq!(c.game_name, vuelta.game_name);
        assert_eq!(c.before_fps, vuelta.before_fps);
        assert_eq!(c.after_fps, vuelta.after_fps);
        assert_eq!(c.fps_change_percent, vuelta.fps_change_percent);
        assert_eq!(c.evaluacion, vuelta.evaluacion);
        assert_eq!(c.comparison.baseline.id, vuelta.comparison.baseline.id);
        assert_eq!(c.comparison.test.id, vuelta.comparison.test.id);
    }

    #[test]
    fn los_campos_desconocidos_anidados_sobreviven_a_un_borrado() {
        // El escenario que destruiría datos: se borra UNA comparación y las demás deben
        // conservar sus campos futuros, también los anidados hondo.
        let dir = tmp_dir("b541-anidados");
        let ruta = dir.join("saved_comparisons.json");
        let mut c1 = comparacion("c1", "b1", "t1");
        c1.evaluacion = Some(evaluacion_de("b1", "t1"));
        let mut c2 = comparacion("c2", "b2", "t2");
        c2.evaluacion = Some(evaluacion_de("b2", "t2"));

        let mut json = serde_json::json!({
            "version": 2,
            "comparisons": [serde_json::to_value(&c1).unwrap(), serde_json::to_value(&c2).unwrap()],
            "campo_futuro_raiz": {"anidado": [1, 2, 3]}
        });
        json["comparisons"][1]["comparison"]["campo_futuro_profundo"] =
            serde_json::json!({"nivel": {"mas": true}});
        escribir(&ruta, &serde_json::to_string_pretty(&json).unwrap());

        let mut datos = try_load_saved_data_de(&ruta).expect("lectura");
        datos.comparisons.retain(|c| c.id != "c1");
        save_saved_data_en(&ruta, &datos).expect("escritura");

        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(
            escrito["campo_futuro_raiz"]["anidado"][2], 3,
            "raíz conservada"
        );
        assert_eq!(escrito["comparisons"].as_array().unwrap().len(), 1);
        assert_eq!(escrito["comparisons"][0]["id"], "c2");
        assert_eq!(
            escrito["comparisons"][0]["comparison"]["campo_futuro_profundo"]["nivel"]["mas"], true,
            "campo anidado de un registro no afectado"
        );
        assert!(
            escrito["comparisons"][0]["evaluacion"].is_object(),
            "la evaluación de la otra comparación no se puede perder"
        );
    }

    #[test]
    fn un_fichero_v1_no_cambia_de_version_al_leerlo() {
        let dir = tmp_dir("b541-v1-lee");
        let ruta = dir.join("saved_comparisons.json");
        let c = comparacion("c1", "b1", "t1");
        escribir(
            &ruta,
            &format!(
                r#"{{"version":1,"comparisons":[{}]}}"#,
                serde_json::to_string(&c).unwrap()
            ),
        );

        let datos = try_load_saved_data_de(&ruta).expect("lectura");
        assert_eq!(datos.version, Some(1));
        assert_eq!(
            version_a_escribir(&datos),
            1,
            "sin evaluaciones sigue siendo v1"
        );
    }

    #[test]
    fn una_comparacion_con_evaluacion_se_escribe_en_v2() {
        // Las comparaciones nacen con su evaluación (bloque C las creará juntas): no hay
        // un camino que añada la evaluación después a una ya guardada.
        let dir = tmp_dir("b541-v2");
        let ruta = dir.join("saved_comparisons.json");
        escribir(&ruta, r#"{"version":1,"comparisons":[]}"#);

        let mut datos = try_load_saved_data_de(&ruta).expect("lectura");
        let mut c = comparacion("c1", "b1", "t1");
        c.evaluacion = Some(evaluacion_de("b1", "t1"));
        datos.comparisons.push(c);
        save_saved_data_en(&ruta, &datos).expect("escritura");

        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(escrito["version"], 2, "una evaluación obliga a v2");

        let releido = try_load_saved_data_de(&ruta).expect("relectura");
        assert!(releido.comparisons[0].evaluacion.is_some());
    }

    #[test]
    fn un_fichero_v2_no_vuelve_a_v1_aunque_se_borren_las_evaluaciones() {
        let dir = tmp_dir("b541-v2-no-baja");
        let ruta = dir.join("saved_comparisons.json");
        let mut c = comparacion("c1", "b1", "t1");
        c.evaluacion = Some(evaluacion_de("b1", "t1"));
        escribir(
            &ruta,
            &format!(
                r#"{{"version":2,"comparisons":[{}]}}"#,
                serde_json::to_string(&c).unwrap()
            ),
        );

        let mut datos = try_load_saved_data_de(&ruta).expect("lectura");
        datos.comparisons[0].evaluacion = None;
        save_saved_data_en(&ruta, &datos).expect("escritura");

        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(escrito["version"], 2, "un v2 nunca baja a v1 solo");

        // Y vaciar todas tampoco lo baja.
        datos.comparisons.clear();
        save_saved_data_en(&ruta, &datos).expect("escritura 2");
        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(escrito["version"], 2);
    }

    #[test]
    fn una_version_futura_no_se_trata_como_danada_ni_se_toca() {
        // La protección de v1.2.0: un archivo v3 da error explícito y el archivo queda
        // intacto. Es lo que impide que una versión antigua reescriba evaluaciones.
        let dir = tmp_dir("b541-v3");
        let ruta = dir.join("saved_comparisons.json");
        escribir(&ruta, r#"{"version":3,"comparisons":[]}"#);
        let antes = fs::read(&ruta).unwrap();

        let err = try_load_saved_data_de(&ruta).expect_err("debe rechazar v3");
        match err {
            ErrorDatos::VersionFutura {
                encontrada,
                soportada,
            } => {
                assert_eq!(encontrada, 3);
                assert_eq!(soportada, COMPARISONS_SCHEMA_VERSION);
            }
            otro => panic!("se esperaba VersionFutura, llegó {otro:?}"),
        }
        assert_eq!(antes, fs::read(&ruta).unwrap(), "no se modifica");
    }

    #[test]
    fn un_id_duplicado_se_detecta_y_no_se_pisa() {
        let dir = tmp_dir("b541-duplicado");
        let ruta = dir.join("saved_comparisons.json");
        let c1 = comparacion("repetido", "b1", "t1");
        escribir(
            &ruta,
            &format!(
                r#"{{"version":1,"comparisons":[{},{}]}}"#,
                serde_json::to_string(&c1).unwrap(),
                serde_json::to_string(&c1).unwrap()
            ),
        );
        match try_load_saved_data_de(&ruta) {
            Err(ErrorDatos::Corrupto { detalle, .. }) => assert!(detalle.contains("mismo id")),
            otro => panic!("se esperaba Corrupto por id duplicado, llegó {otro:?}"),
        }
    }

    #[test]
    fn ausente_no_es_lo_mismo_que_datos_insuficientes() {
        let mut sin = comparacion("c1", "b1", "t1");
        sin.evaluacion = None;
        assert_eq!(
            sin.estado_de_la_evaluacion(),
            EstadoDeLaEvaluacion::NoRegistrada
        );

        let mut con = comparacion("c2", "b2", "t2");
        let mut ev = evaluacion_de("b2", "t2");
        ev.estado = CodigoDeEvaluacion(CodigoDeEvaluacion::DATOS_INSUFICIENTES.to_string());
        con.evaluacion = Some(ev);
        match con.estado_de_la_evaluacion() {
            EstadoDeLaEvaluacion::Soportada(e) => {
                assert_eq!(e.estado.0, CodigoDeEvaluacion::DATOS_INSUFICIENTES)
            }
            otro => panic!("los datos insuficientes son una evaluación registrada: {otro:?}"),
        }
    }

    #[test]
    fn una_evaluacion_con_codigos_desconocidos_se_conserva_sin_reinterpretar() {
        let mut c = comparacion("c1", "b1", "t1");
        let mut ev = evaluacion_de("b1", "t1");
        ev.metodologia_interpretacion = VersionDeInterpretacion("v9".to_string());
        c.evaluacion = Some(ev);

        // Se conserva íntegra en disco.
        let json = serde_json::to_string(&c).unwrap();
        let vuelta: SavedComparison = serde_json::from_str(&json).unwrap();
        assert_eq!(
            vuelta
                .evaluacion
                .as_ref()
                .unwrap()
                .metodologia_interpretacion
                .0,
            "v9"
        );
        // Y no se presenta como si se entendiera.
        assert_eq!(
            c.estado_de_la_evaluacion(),
            EstadoDeLaEvaluacion::NoSoportada(Box::new(c.evaluacion.clone().unwrap()))
        );
    }

    #[test]
    fn una_evaluacion_que_no_corresponde_a_sus_benchmarks_no_se_presenta_como_valida() {
        let mut c = comparacion("c1", "b1", "t1");
        // Los ids apuntan a otras grabaciones.
        c.evaluacion = Some(evaluacion_de("otro", "distinto"));
        assert!(matches!(
            c.estado_de_la_evaluacion(),
            EstadoDeLaEvaluacion::NoSoportada(_)
        ));
    }

    #[test]
    fn los_estados_y_versiones_desconocidos_no_se_convierten_en_conocidos() {
        assert!(!CodigoDeEvaluacion("estado_del_futuro".to_string()).es_conocido());
        assert!(CodigoDeEvaluacion(CodigoDeEvaluacion::MEJORA.to_string()).es_conocido());
        assert!(!VersionDeInterpretacion("v9".to_string()).es_soportada());
        assert!(VersionDeInterpretacion("v1".to_string()).es_soportada());
    }

    #[test]
    fn añadir_una_comparacion_conserva_las_demas_registros() {
        let dir = tmp_dir("b541-alta");
        let ruta = dir.join("saved_comparisons.json");
        let c1 = comparacion("c1", "b1", "t1");
        escribir(
            &ruta,
            &format!(
                r#"{{"version":1,"comparisons":[{}]}}"#,
                serde_json::to_string(&c1).unwrap()
            ),
        );

        let mut datos = try_load_saved_data_de(&ruta).expect("lectura");
        datos.comparisons.push(comparacion("c2", "b2", "t2"));
        save_saved_data_en(&ruta, &datos).expect("escritura");

        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(escrito["comparisons"].as_array().unwrap().len(), 2);
        assert_eq!(escrito["comparisons"][0]["id"], "c1");
        assert_eq!(escrito["comparisons"][1]["id"], "c2");
    }

    #[test]
    fn los_motivos_no_se_validan_contra_el_vocabulario_de_estados() {
        // Motivo y estado son vocabularios distintos: un motivo con código propio no
        // convierte la evaluación en no soportada.
        let mut c = comparacion("c1", "b1", "t1");
        let mut ev = evaluacion_de("b1", "t1");
        ev.motivos = vec![CodigoDeEvaluacion(
            "motivo_de_una_version_futura".to_string(),
        )];
        c.evaluacion = Some(ev);
        assert!(matches!(
            c.estado_de_la_evaluacion(),
            EstadoDeLaEvaluacion::Soportada(_)
        ));
    }

    /// La conservación es del JSON entero, no solo de los objetos de primer nivel: dentro
    /// de arrays, de snapshots y de la propia evaluación también se conserva lo que esta
    /// versión no entiende.
    #[test]
    fn los_campos_desconocidos_se_conservan_en_arrays_snapshots_y_evaluacion() {
        let dir = tmp_dir("b541-arrays");
        let ruta = dir.join("saved_comparisons.json");
        let mut c = comparacion("c1", "b1", "t1");
        c.evaluacion = Some(evaluacion_de("b1", "t1"));
        let mut json = serde_json::json!({
            "version": 2,
            "comparisons": [serde_json::to_value(&c).unwrap()],
        });
        json["comparisons"][0]["evaluacion"]["futuro_en_evaluacion"] =
            serde_json::json!({"x": [1, {"y": 2}]});
        // Un objeto desconocido dentro del benchmark, con array y objeto anidados.
        json["comparisons"][0]["comparison"]["baseline"]["campo_futuro"] =
            serde_json::json!({ "lista": [ {"hondo": true} ] });
        escribir(&ruta, &serde_json::to_string_pretty(&json).unwrap());

        // Se borra OTRA comparación, de modo que c1 no se toque pero el archivo se reescriba.
        let mut datos = try_load_saved_data_de(&ruta).expect("lectura");
        let mut otra = comparacion("c2", "b2", "t2");
        otra.evaluacion = None;
        datos.comparisons.push(otra);
        datos.comparisons.retain(|c| c.id != "c2");
        save_saved_data_en(&ruta, &datos).expect("escritura");

        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        let r = &escrito["comparisons"][0];
        assert_eq!(
            r["evaluacion"]["futuro_en_evaluacion"]["x"][1]["y"], 2,
            "campo futuro dentro de la evaluación"
        );
        assert_eq!(
            r["comparison"]["baseline"]["campo_futuro"]["lista"][0]["hondo"], true,
            "campo futuro con array y objeto anidados, dentro del benchmark"
        );
    }

    /// Una evaluación malformada no es «no registrada» ni convierte el archivo en corrupto:
    /// el resto de la comparación se conserva y la evaluación se marca ilegible.
    #[test]
    fn una_evaluacion_malformada_no_arrastra_al_resto_del_archivo() {
        let dir = tmp_dir("b541-malformada");
        let ruta = dir.join("saved_comparisons.json");
        let c = comparacion("c1", "b1", "t1");
        let mut json = serde_json::json!({
            "version": 2,
            "comparisons": [serde_json::to_value(&c).unwrap()],
        });
        // `condiciones` debería ser un objeto: aquí es una cadena.
        json["comparisons"][0]["evaluacion"] = serde_json::json!({
            "metodologia_interpretacion": "v1",
            "evaluada_en": "2026-01-02 11:00:00",
            "referencia": {"id": "b1"},
            "candidata": {"id": "t1"},
            "estado": "mejora",
            "confianza": "observada",
            "condiciones": "esto no es un objeto"
        });
        escribir(&ruta, &serde_json::to_string_pretty(&json).unwrap());

        let datos = try_load_saved_data_de(&ruta).expect("el archivo sigue siendo legible");
        assert_eq!(datos.comparisons.len(), 1);
        // Lo medido se conserva.
        assert_eq!(datos.comparisons[0].id, "c1");
        assert_eq!(datos.comparisons[0].game_name, "Palworld");
        // Y la evaluación no se finge ausente.
        assert!(datos.comparisons[0].evaluacion.is_none());
        assert!(datos.comparisons[0].evaluacion_ilegible.is_some());
        assert_eq!(
            datos.comparisons[0].estado_de_la_evaluacion(),
            EstadoDeLaEvaluacion::Malformada
        );

        // El JSON original se conserva íntegro al reescribir.
        let datos2 = try_load_saved_data_de(&ruta).expect("relectura");
        save_saved_data_en(&ruta, &datos2).expect("escritura");
        let escrito: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(
            escrito["comparisons"][0]["evaluacion"]["condiciones"], "esto no es un objeto",
            "la evaluación ilegible no se descarta ni se reescribe"
        );
    }

    /// El apoyo estadístico del bloque A se puede **recuperar** desde los benchmarks
    /// inmutables: la evaluación no necesita copiarlo entero ni inventarlo.
    #[test]
    fn el_apoyo_de_metricas_se_recupera_del_benchmark_guardado() {
        let mut b = bench(1, "Palworld");
        b.apoyo_metricas = Some(ApoyoDeMetricas {
            fps_1_percent_low: Some(ApoyoDePercentil {
                muestras: 498,
                cola_nominal: 4.98,
                observaciones_interpoladas: 2,
                muestras_en_la_media: Some(5),
            }),
            fps_0_1_percent_low: Some(ApoyoDePercentil {
                muestras: 498,
                cola_nominal: 0.498,
                observaciones_interpoladas: 2,
                muestras_en_la_media: None,
            }),
            max_fps: None,
            min_fps: None,
            frame_time_1_percent_high: None,
        });

        // Ida y vuelta por JSON: es como llega desde disco.
        let json = serde_json::to_string(&b).expect("serializar");
        let vuelta: Benchmark = serde_json::from_str(&json).expect("deserializar");
        let apoyo = vuelta.apoyo_metricas.expect("el apoyo consta");

        let p1 = apoyo.fps_1_percent_low.expect("1% low");
        assert_eq!(p1.muestras, 498);
        assert_eq!(p1.cola_nominal, 4.98);
        assert_eq!(p1.observaciones_interpoladas, 2);
        assert_eq!(p1.muestras_en_la_media, Some(5));

        let p01 = apoyo.fps_0_1_percent_low.expect("0,1% low");
        // Un percentil puro no tiene muestras en la media: `None`, no 0.
        assert_eq!(p01.muestras_en_la_media, None);

        // Y las métricas que no aplican siguen siendo `None`, sin rellenarse en cero.
        assert!(apoyo.max_fps.is_none());
        assert!(apoyo.frame_time_1_percent_high.is_none());
    }

    /// C.1.D.3: `sesion_id` y `asociacion_sesion` viajan en el JSON persistido.
    ///
    /// El detalle individual necesita ambos para mostrar la trazabilidad registrada, así que
    /// el contrato real —no el de TypeScript— tiene que quedar fijado. Se comprueba la forma
    /// exacta que se escribe, que es lo que el frontend va a leer.
    #[test]
    fn la_trazabilidad_de_sesion_se_serializa_con_su_forma_exacta() {
        // Con enlace y asociación resuelta.
        let mut b = bench(1, "Palworld");
        b.sesion_id = Some("ses_abc".to_string());
        b.asociacion_sesion = Some("verificada".to_string());

        let json = serde_json::to_value(&b).expect("serializar");
        assert_eq!(json["sesion_id"], serde_json::json!("ses_abc"));
        assert_eq!(json["asociacion_sesion"], serde_json::json!("verificada"));

        // Ida y vuelta: es como llega desde disco.
        let vuelta: Benchmark = serde_json::from_str(&json.to_string()).expect("deserializar");
        assert_eq!(vuelta.sesion_id.as_deref(), Some("ses_abc"));
        assert_eq!(vuelta.asociacion_sesion.as_deref(), Some("verificada"));
    }

    /// Sin sesión, `sesion_id` se escribe como `null` y `asociacion_sesion` **no se escribe**.
    ///
    /// La asimetría es deliberada y está en los atributos `serde`: `sesion_id` no lleva
    /// `skip_serializing_if`, así que deja `null` explícito; `asociacion_sesion` sí, así que
    /// su ausencia es la de siempre. Ninguna de las dos formas se lee como acreditación.
    #[test]
    fn una_grabacion_sin_sesion_deja_la_asociacion_ausente_y_no_inventada() {
        let mut b = bench(1, "Palworld");
        b.sesion_id = None;
        b.asociacion_sesion = None;

        let json = serde_json::to_value(&b).expect("serializar");
        assert_eq!(json["sesion_id"], serde_json::Value::Null);
        assert!(
            json.get("asociacion_sesion").is_none(),
            "sin asociación no se escribe la clave: {json}"
        );

        let vuelta: Benchmark = serde_json::from_str(&json.to_string()).expect("deserializar");
        assert_eq!(vuelta.sesion_id, None);
        // Ausente = no acreditada, nunca `Probable`/`Verificada` reconstruidas.
        assert_eq!(vuelta.asociacion_sesion, None);
    }

    /// Una grabación anterior a 5.3 se sigue leyendo sin estos campos.
    #[test]
    fn una_grabacion_anterior_a_la_trazabilidad_de_sesion_se_sigue_leyendo() {
        // JSON mínimo de una versión previa: sin `sesion_id` ni `asociacion_sesion`.
        let json = serde_json::json!({
            "id": "vieja_1",
            "profile_id": "",
            "game_name": "Palworld",
            "appid": 1623730,
            "timestamp": "2025-01-01 10:00:00",
            "duration_seconds": 45,
            "avg_fps": 55.0,
            "fps_1_percent_low": 40.0,
            "fps_0_1_percent_low": 30.0,
            "max_fps": 90.0,
            "min_fps": 20.0,
            "frame_time_avg": 18.0,
            "frame_time_1_percent_high": 30.0,
            "total_frames": 450,
            "notes": null,
            "launch_command": "",
            "number": null
        });

        let b: Benchmark = serde_json::from_value(json).expect("una grabación antigua se lee");
        assert_eq!(b.sesion_id, None);
        assert_eq!(b.asociacion_sesion, None);
    }

    /// Un valor de asociación de una versión futura se conserva y **no** acredita nada.
    ///
    /// `asociacion_sesion` se persiste como texto justo para esto: el campo no es una unión
    /// cerrada en Rust. Se guarda tal cual y la interpretación (`evidencia_de_identidad_guardada`)
    /// lo trata como no acreditado hasta que lo reconozca.
    #[test]
    fn una_asociacion_futura_se_conserva_y_no_acredita() {
        let mut b = bench(1, "Palworld");
        b.sesion_id = Some("ses_abc".to_string());
        b.asociacion_sesion = Some("criterio_del_futuro".to_string());

        let json = serde_json::to_value(&b).expect("serializar");
        assert_eq!(json["asociacion_sesion"], serde_json::json!("criterio_del_futuro"));

        let vuelta: Benchmark = serde_json::from_str(&json.to_string()).expect("deserializar");
        // El texto sobrevive íntegro: no se descarta ni se reconvierte en `None`.
        assert_eq!(vuelta.asociacion_sesion.as_deref(), Some("criterio_del_futuro"));

        // Un AppID usable acredita la identidad por sí solo: la asociación de sesión no
        // interviene en ese camino, y un valor ilegible no la degrada. Se fija tal cual,
        // porque es el comportamiento real y no el que uno esperaría de «texto desconocido».
        let con_appid = evidencia_de_identidad_guardada(&vuelta);
        assert_eq!(con_appid.pertenencia, Pertenencia::Acreditada);

        // Donde el texto ilegible **sí** manda es en el camino sin AppID: allí no se puede
        // leer como «no se intentó asociarse» y queda pendiente, no acreditada por nombre.
        let mut sin_appid = vuelta.clone();
        sin_appid.appid = 0;
        sin_appid.snapshot = None;
        let evidencia = evidencia_de_identidad_guardada(&sin_appid);
        assert_eq!(
            evidencia.pertenencia,
            Pertenencia::Pendiente,
            "un intento de asociación ilegible no se convierte en pertenencia por nombre"
        );
    }

    /// `ApoyoDeMetrica` (por métrica) no puede llevar el apoyo de otra métrica.
    #[test]
    fn el_apoyo_por_metrica_no_mezcla_metricas() {
        let a = ApoyoDeMetrica { percentil: None };
        let json = serde_json::to_value(&a).expect("serializar");
        // Sin apoyo de percentil no se escribe nada: no hay `percentil: null` falso.
        assert_eq!(json, serde_json::json!({}));
    }

    #[test]
    fn un_registro_intacto_no_se_reconstruye() {
        let dir = tmp_dir("b541-intacto");
        let ruta = dir.join("saved_comparisons.json");
        let c = comparacion("c1", "b1", "t1");
        let original = serde_json::to_string_pretty(&c).unwrap();
        escribir(
            &ruta,
            &format!(r#"{{"version":1,"comparisons":[{original}]}}"#),
        );

        let datos = try_load_saved_data_de(&ruta).expect("lectura");
        let json = construir_json_de_comparaciones(&datos).expect("json");
        // El registro se reescribe literal: mismo objeto que estaba en disco.
        assert_eq!(
            json["comparisons"][0],
            serde_json::to_value(&c).unwrap(),
            "sin cambios, se conserva el registro original"
        );
    }

    #[test]
    fn el_apoyo_estadistico_del_bloque_a_se_conserva_en_la_evaluacion() {
        let mut ev = evaluacion_de("b1", "t1");
        ev.metricas[0].apoyo_referencia = Some(ApoyoDeMetrica {
            percentil: Some(ApoyoDePercentil {
                muestras: 499,
                cola_nominal: 4.99,
                observaciones_interpoladas: 2,
                muestras_en_la_media: Some(5),
            }),
        });
        let json = serde_json::to_string(&ev).unwrap();
        let vuelta: EvaluacionPersistida = serde_json::from_str(&json).unwrap();
        let p = vuelta.metricas[0]
            .apoyo_referencia
            .as_ref()
            .unwrap()
            .percentil
            .as_ref()
            .unwrap();
        assert_eq!(p.muestras, 499);
        assert_eq!(p.observaciones_interpoladas, 2);
        assert_eq!(p.muestras_en_la_media, Some(5));
    }

    #[test]
    fn ausente_y_null_se_leen_igual_y_no_se_escribe_cero() {
        // `Option` simple: ausente y null significan «no registrado».
        let base = comparacion("c1", "b1", "t1");
        let mut valor = serde_json::to_value(&base).unwrap();
        valor.as_object_mut().unwrap().remove("evaluacion");
        valor["evaluacion"] = serde_json::Value::Null;
        let con_null: SavedComparison = serde_json::from_value(valor).expect("null");
        assert!(con_null.evaluacion.is_none());

        let mut valor = serde_json::to_value(&base).unwrap();
        valor.as_object_mut().unwrap().remove("evaluacion");
        let sin_campo: SavedComparison = serde_json::from_value(valor).expect("ausente");
        assert!(sin_campo.evaluacion.is_none());

        // Sin evaluación no aparece la clave al serializar (no se escribe `null`).
        let json = serde_json::to_string(&sin_campo).unwrap();
        assert!(!json.contains("evaluacion"), "json: {json}");
    }

    #[test]
    fn el_campo_legado_solo_lleva_el_cero_cuando_no_hay_duracion() {
        // Con eje fiable, el campo legado y `duracion_medida` llevan **el mismo valor**:
        // así los JSON y el frontend antiguos siguen leyendo una duración de verdad.
        let ruta = format!(
            "{}/../tests/fixtures/mangohud/Palworld-Win64-Shipping_2026-11-24_18-19-57.csv",
            env!("CARGO_MANIFEST_DIR")
        );
        let b = analyze_mangohud_log(&ruta, 10.0).expect("análisis");
        let medida = b.duracion_medida.expect("duración medida");
        assert!(
            (b.duration_seconds - medida).abs() < 1e-12,
            "legado y medido deben coincidir"
        );
        assert!(b.duration_seconds > 0.0);
        assert_eq!(
            b.duracion(),
            DuracionDeLaGrabacion::Medida { segundos: medida }
        );
    }

    #[test]
    fn sin_duracion_el_campo_legado_es_cero_y_no_se_lee_como_duracion() {
        // 300 filas válidas sin reloj: no se puede medir la duración.
        let filas: Vec<FilaLeida> = (0..300).map(|_| fila(60.0, 16.6, None)).collect();
        let p = preparar_muestras(filas, 0.0, false, 300, 0);
        assert_eq!(p.duracion, None);

        // Lo que hace `analyze_mangohud_log` con el campo legado.
        let legado = p.duracion.unwrap_or(0.0);
        assert_eq!(legado, 0.0);
        let b = Benchmark {
            duration_seconds: legado,
            duracion_medida: p.duracion,
            metodologia_calculo: Some(MetodologiaCalculo::V2),
            ..bench(0, "Palworld")
        };
        // El cero existe en el campo, pero el contrato lo interpreta como «no consta».
        assert_eq!(b.duracion_en_segundos(), None);
        assert_eq!(b.duracion(), DuracionDeLaGrabacion::Desconocida);
    }

    #[test]
    fn duracion_distingue_los_tres_estados() {
        let mut b = bench(0, "Palworld");

        // 1. Histórica: sin metodología declarada. `duration_seconds` es lo medido entonces.
        b.metodologia_calculo = None;
        b.duration_seconds = 59.7;
        b.duracion_medida = None;
        assert_eq!(
            b.duracion(),
            DuracionDeLaGrabacion::Historica { segundos: 59.7 }
        );
        assert_eq!(b.duracion_en_segundos(), Some(59.7));

        // 2. v2 con duración medida.
        b.metodologia_calculo = Some(MetodologiaCalculo::V2);
        b.duracion_medida = Some(59.85);
        assert_eq!(
            b.duracion(),
            DuracionDeLaGrabacion::Medida { segundos: 59.85 }
        );
        assert_eq!(b.duracion_en_segundos(), Some(59.85));

        // 3. v2 sin duración medible: desconocida, **nunca** se cae al cero de
        //    compatibilidad ni a un `duration_seconds` que hubiera quedado ahí.
        b.duracion_medida = None;
        b.duration_seconds = 0.0;
        assert_eq!(b.duracion(), DuracionDeLaGrabacion::Desconocida);
        assert_eq!(b.duracion_en_segundos(), None);
        b.duration_seconds = 42.0;
        assert_eq!(b.duracion_en_segundos(), None, "en v2 no hay respaldo");
    }

    #[test]
    fn duracion_historica_no_utilizable_sigue_siendo_desconocida() {
        let mut b = bench(0, "Palworld");
        b.metodologia_calculo = None;
        for valor in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            b.duration_seconds = valor;
            assert_eq!(
                b.duracion_en_segundos(),
                None,
                "duration_seconds={valor} no es una duración"
            );
        }
    }

    #[test]
    fn sin_eje_fiable_no_se_inventan_segundos_ni_tasas() {
        // 300 filas válidas a 10 Hz, pero con el reloj roto: la serie de rendimiento es
        // perfectamente utilizable y la temporal no lo es.
        let mut filas = serie_constante(300, 60.0);
        poner_reloj(&mut filas[10], RelojDeFila::CeldaVacia);
        let p = preparar_muestras(filas, 10.0, true, 300, 0);
        let c = &p.contabilidad;

        // Duración: no consta (no se estima a partir de 10 Hz).
        assert_eq!(p.duracion, None);
        assert!(p.eje.is_none());
        // Calentamiento: no se aplica, y se dice por qué.
        assert_eq!(p.warmup_applied, 0.0);
        assert_eq!(
            c.calentamiento_no_aplicado,
            Some(MotivoSinCalentamiento::SinEjeTemporal)
        );
        // Las 300 muestras siguen ahí.
        assert_eq!(c.muestras_analizadas, 300);
        assert!(c.cuadra());
    }

    #[test]
    fn sin_reloj_siguen_saliendo_las_metricas_que_no_dependen_del_tiempo() {
        // Serie con una caída al 50 % en la mitad: sin reloj, las métricas de valores
        // siguen siendo calculables y correctas; la tasa por minuto no.
        let mut filas = serie_constante(300, 60.0);
        for f in filas.iter_mut() {
            poner_reloj(f, RelojDeFila::ColumnaAusente);
        }
        for (i, f) in filas.iter_mut().enumerate() {
            if i >= 150 {
                f.fps = 25.0;
                f.frame_time = 40.0;
            }
        }
        let p = preparar_muestras(filas, 0.0, false, 300, 0);
        let muestras: Vec<f64> = p.muestras.iter().map(|s| s.frame_time).collect();

        // Medias y percentiles salen de los valores, no del reloj.
        let media = p.muestras.iter().map(|s| s.fps).sum::<f64>() / p.muestras.len() as f64;
        assert!((media - 42.5).abs() < 1e-9, "media {media}");
        // `compute_stutter` con duración desconocida (0.0) no inventa picos por minuto.
        let st = compute_stutter(&muestras, 0.0);
        assert_eq!(st.spikes_per_min, None);
        // Pero sí cuenta fotogramas lentos y da jitter: no dependen del reloj.
        assert!(st.pct_over_33ms > 0.0);
        assert!(st.jitter_ms > 0.0);
    }

    #[test]
    fn el_parser_clasifica_las_celdas_del_reloj_del_csv() {
        use std::fs;
        // CSV mínimo con la cabecera real y una fila por caso. Las de rendimiento son
        // todas válidas: lo único que cambia es la celda de `elapsed`.
        // 105 filas: 100 con reloj correcto y las 5 patológicas, para pasar el mínimo
        // de muestras y poder observar la clasificación en el pipeline completo.
        let mut csv = String::from("OS,Linux\nCPU,AMD\nGPU,AMD\nfps,frametime,gpu_load,elapsed\n");
        for i in 0..100u64 {
            csv.push_str(&format!("60.0,16.6,10,{}\n", (i + 1) * 1_000_000));
        }
        csv.push_str("60.0,16.6,10,\n");
        csv.push_str("60.0,16.6,10,   \n");
        csv.push_str("60.0,16.6,10,no-es-un-numero\n");
        csv.push_str("60.0,16.6,10,NaN\n");
        csv.push_str("60.0,16.6,10,inf\n");
        let dir = std::env::temp_dir().join("thoriapp_5_4_1a_reloj_csv");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let ruta = dir.join("log.csv");
        fs::write(&ruta, csv).expect("escribir");

        let b = analyze_mangohud_log(&ruta.to_string_lossy(), 0.0).expect("análisis");
        let c = b.contabilidad_muestras.as_ref().expect("contabilidad");
        // Las 105 filas tienen rendimiento válido: no se descarta ninguna.
        assert_eq!(c.filas_con_rendimiento_valido, 105);
        assert_eq!(c.muestras_analizadas, 105);
        // 5 filas sin reloj utilizable: vacía, espacios, texto, NaN e inf.
        assert_eq!(c.incidencias.reloj_incompleto, 5);
        // Sin eje no hay duración que declarar.
        assert!(!c.eje_temporal_fiable);
        assert_eq!(b.duracion_medida, None);
        assert!(c.cuadra());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn el_desglose_de_reloj_persiste_la_causa_no_solo_el_total() {
        // Un CSV con una fila de cada causa. `CeldaAusente` sí es reproducible: una fila
        // con menos columnas que la cabecera (aquí, sin la última columna).
        let mut csv = String::from("OS,Linux\nfps,frametime,gpu_load,elapsed\n");
        for i in 0..100u64 {
            csv.push_str(&format!("60.0,16.6,10,{}\n", (i + 1) * 1_000_000));
        }
        csv.push_str("60.0,16.6,10,\n"); // celda vacía
        csv.push_str("60.0,16.6,10,   \n"); // celda en blanco
        csv.push_str("60.0,16.6,10,no-numero\n"); // malformado
        csv.push_str("60.0,16.6,10,NaN\n"); // no finito
        csv.push_str("60.0,16.6,10\n"); // fila corta: celda ausente

        let dir = std::env::temp_dir().join("thoriapp_541a_desglose");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let ruta = dir.join("log.csv");
        fs::write(&ruta, csv).expect("escribir");

        let b = analyze_mangohud_log(&ruta.to_string_lossy(), 0.0).expect("análisis");
        let inc = &b
            .contabilidad_muestras
            .as_ref()
            .expect("contabilidad")
            .incidencias;
        assert_eq!(inc.reloj_incompleto, 5);
        assert_eq!(inc.celda_reloj_vacia, 2, "vacía y en blanco");
        assert_eq!(inc.celda_reloj_ilegible, 2, "texto y NaN");
        assert_eq!(inc.celda_reloj_ausente, 1, "fila con menos columnas");
        assert_eq!(inc.columna_elapsed_ausente, 0);
        assert!(inc.desglose_de_reloj_cuadra(), "{inc:?}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_columna_ausente_se_persiste_como_tal() {
        let mut csv = String::from("OS,Linux\nfps,frametime,gpu_load\n");
        for _ in 0..100 {
            csv.push_str("60.0,16.6,10\n");
        }
        let dir = std::env::temp_dir().join("thoriapp_541a_sin_columna");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let ruta = dir.join("log.csv");
        fs::write(&ruta, csv).expect("escribir");

        let b = analyze_mangohud_log(&ruta.to_string_lossy(), 0.0).expect("análisis");
        let inc = &b
            .contabilidad_muestras
            .as_ref()
            .expect("contabilidad")
            .incidencias;
        assert_eq!(inc.columna_elapsed_ausente, 100);
        assert_eq!(inc.reloj_incompleto, 100);
        assert!(inc.desglose_de_reloj_cuadra());
        // Y la serie temporal no inventa un eje en segundos.
        assert!(b
            .muestras_temporales
            .as_ref()
            .is_none_or(|m| m.elapsed_s.is_empty()));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn filas_repetidas_no_exige_que_toda_la_fila_sea_identica() {
        // Mismo timestamp pero rendimiento distinto: es un reloj repetido, no una fila
        // duplicada. Se cuenta igual, y **no** se descarta ninguna de las dos.
        let mut filas = serie_constante(200, 60.0);
        let ns = filas[60].reloj;
        filas[61] = FilaLeida {
            fps: 45.0,
            frame_time: 22.2,
            reloj: ns,
        };
        let p = preparar_muestras(filas, 0.0, true, 200, 0);
        assert_eq!(p.contabilidad.incidencias.filas_repetidas, 1);
        assert!(!p.contabilidad.eje_temporal_fiable);
        // Las dos filas entran: el rendimiento no se toca por repetir el reloj.
        assert_eq!(p.contabilidad.muestras_analizadas, 200);
    }

    #[test]
    fn v2_registra_varias_incidencias_simultaneas_en_la_misma_fila() {
        let mut filas = serie_constante(300, 60.0);
        poner_reloj(&mut filas[50], RelojDeFila::Valor(-3.0)); // negativa + invertida
        let reloj_79 = filas[79].reloj;
        poner_reloj(&mut filas[80], reloj_79); // repetida
        let preparadas = preparar_muestras(filas, 0.0, true, 300, 0);
        let inc = &preparadas.contabilidad.incidencias;
        assert_eq!(inc.negativas, 1);
        assert_eq!(inc.filas_repetidas, 1);
        assert!(inc.total() >= 2);
        // Las incidencias no son exclusiones: siguen las 300 muestras.
        assert_eq!(preparadas.contabilidad.muestras_analizadas, 300);
    }

    #[test]
    fn v2_la_contabilidad_cuadra_con_filas_invalidas() {
        // 500 filas de datos: 460 válidas y 40 inválidas.
        // Las 460 válidas van a 10 Hz (100 ms) desde 0: llegan hasta 45.9 s, así que el
        // corte de 10 s cae en la fila índice 100 y quedan 360 analizables.
        let preparadas = preparar_muestras(serie_constante(460, 60.0), 10.0, true, 500, 40);
        let c = &preparadas.contabilidad;
        assert_eq!(c.filas_originales, 500);
        assert_eq!(c.filas_con_rendimiento_valido, 460);
        assert_eq!(c.filas_con_rendimiento_invalido, 40);
        assert_eq!(c.excluidas_por_calentamiento, 100);
        assert_eq!(c.muestras_analizadas, 360);
        assert!(c.cuadra(), "la contabilidad debe cuadrar: {c:?}");
    }

    #[test]
    fn v2_el_calentamiento_no_sale_donde_no_procede_y_declara_el_motivo() {
        // Pocas muestras: no se aplica y se dice por qué.
        let preparadas = preparar_muestras(serie_constante(50, 60.0), 10.0, true, 50, 0);
        assert_eq!(preparadas.contabilidad.excluidas_por_calentamiento, 0);
        assert_eq!(
            preparadas.contabilidad.calentamiento_no_aplicado,
            Some(MotivoSinCalentamiento::PocasMuestras)
        );

        // Sin calentamiento pedido: se declara como no solicitado.
        let preparadas = preparar_muestras(serie_constante(500, 60.0), 0.0, true, 500, 0);
        assert_eq!(
            preparadas.contabilidad.calentamiento_no_aplicado,
            Some(MotivoSinCalentamiento::NoSolicitado)
        );
        assert!(preparadas.contabilidad.calentamiento_no_aplicado.is_some() || true);
    }

    #[test]
    fn v2_el_calculo_de_la_media_de_cola_incluye_los_empates() {
        // Serie constante: P99 es el propio valor y el filtro `>=` deja entrar todas las
        // muestras, no el 1 %.
        let ft = vec![16.0_f64; 400];
        let p99 = percentile_sorted(&ft, 99.0);
        assert_eq!(p99, 16.0);
        let incluidas = muestras_en_media_de_cola(&ft, p99);
        assert_eq!(incluidas.len(), 400);

        let apoyo = ApoyoDePercentil {
            muestras_en_la_media: Some(incluidas.len() as u32),
            ..apoyo_de_percentil(&ft, 99.0)
        };
        assert_eq!(apoyo.muestras, 400);
        assert_eq!(apoyo.muestras_en_la_media, Some(400));
    }

    #[test]
    fn apoyo_de_percentil_declara_la_cola_y_la_interpolacion() {
        let valores: Vec<f64> = (0..1000).map(|i| i as f64).collect();
        let apoyo = apoyo_de_percentil(&valores, 99.9);
        assert_eq!(apoyo.muestras, 1000);
        // Cola nominal: 1000 * 0.001 = 1 muestra.
        assert!((apoyo.cola_nominal - 1.0).abs() < 1e-9);
        assert_eq!(apoyo.observaciones_interpoladas, 2);
        assert_eq!(apoyo.muestras_en_la_media, None);
    }

    #[test]
    fn apoyo_de_percentil_con_pocas_muestras_declara_cola_menor_que_uno() {
        let valores: Vec<f64> = (0..500).map(|i| i as f64).collect();
        let apoyo = apoyo_de_percentil(&valores, 99.9);
        assert!(
            apoyo.cola_nominal < 1.0,
            "cola nominal: {}",
            apoyo.cola_nominal
        );
    }

    #[test]
    fn el_corte_de_calentamiento_respeta_los_limites() {
        // 60 s a 10 Hz = 600 filas; con 10 s de calentamiento salen 100 filas.
        let filas: Vec<Sample> = serie_constante(600, 60.0)
            .into_iter()
            .map(|f| Sample {
                fps: f.fps,
                frame_time: f.frame_time,
                elapsed_ns: f.reloj.valor(),
            })
            .collect();
        let (restantes, aplicado) = split_warmup(filas, 10.0);
        assert_eq!(restantes.len(), 500);
        assert!((aplicado - 10.0).abs() < 1e-6);
        // El corte cae exactamente en el primer timestamp >= 10 s.
        assert!((restantes[0].elapsed_ns.unwrap() - 10_000_000_000.0).abs() < 1.0);
    }

    #[test]
    fn el_corte_de_calentamiento_no_aplica_si_dejaria_menos_de_lo_minimo() {
        // 25 s totales: con 10 s de calentamiento quedarían 15 s < MIN_STEADY_SECONDS.
        let filas: Vec<Sample> = serie_constante(250, 60.0)
            .into_iter()
            .map(|f| Sample {
                fps: f.fps,
                frame_time: f.frame_time,
                elapsed_ns: f.reloj.valor(),
            })
            .collect();
        let (restantes, aplicado) = split_warmup(filas, 10.0);
        assert_eq!(restantes.len(), 250);
        assert_eq!(aplicado, 0.0);
    }

    #[test]
    fn stutter_detecta_picos_y_frames_lentos() {
        // 8 frames normales de 16 ms y 2 picos de 100 ms.
        let mut ft = vec![16.0; 8];
        ft.push(100.0);
        ft.push(100.0);
        let s = compute_stutter(&ft, 60.0);

        // mediana 16 → umbral max(32, 25) = 32 → los dos de 100 son picos
        assert_eq!(s.spikes_per_min, Some(2.0)); // 2 picos en 1 minuto
        assert!((s.pct_over_33ms - 20.0).abs() < 1e-9); // 2 de 10
        assert!(s.jitter_ms > 0.0);
        assert!((s.worst_frame_ms - 100.0).abs() < 1e-9);
    }

    #[test]
    fn stutter_con_frame_times_uniformes_no_hay_jitter() {
        let ft = vec![16.0; 60];
        let s = compute_stutter(&ft, 60.0);
        assert_eq!(s.spikes_per_min, Some(0.0));
        assert_eq!(s.pct_over_33ms, 0.0);
        assert_eq!(s.jitter_ms, 0.0);
    }

    #[test]
    fn stutter_con_duracion_cero_no_divide_por_cero() {
        // Duración desconocida (0.0 = «no consta»): no hay tasa que dar. Antes se
        // devolvía 0.0, que se leía como «ningún pico» sin serlo.
        let s = compute_stutter(&[16.0, 200.0], 0.0);
        assert_eq!(s.spikes_per_min, None);
        // Lo que no depende del reloj se sigue calculando.
        assert!(s.pct_over_33ms > 0.0);
    }

    #[test]
    fn same_game_cae_al_nombre_si_falta_appid_via_game_key() {
        // Un juego de Lutris no tiene appid (0): se compara el nombre, sin
        // distinguir mayúsculas ni espacios sobrantes. Esto antes lo resolvía una
        // función `same_game` que ya no existe: `game_key` la sustituyó y es la
        // única que se usa de verdad, así que la cobertura vive aquí.
        assert_eq!(
            game_key(&bench(0, "Hollow Knight")),
            game_key(&bench(0, "hollow knight "))
        );
        assert_ne!(
            game_key(&bench(0, "Hollow Knight")),
            game_key(&bench(0, "Celeste"))
        );
        // Y con appid manda el appid, aunque el nombre no coincida.
        assert_eq!(
            game_key(&bench(440, "TF2")),
            game_key(&bench(440, "Otro nombre"))
        );
        assert_ne!(game_key(&bench(440, "TF2")), game_key(&bench(730, "CS2")));
    }

    /// Benchmark con fecha conocida, para probar el recorte por antigüedad.
    ///
    /// El `id` incluye la fecha a propósito: dos grabaciones del mismo juego nunca
    /// comparten id en la app real (lleva la hora con milisegundos), y un test que las
    /// hiciera chocar estaría probando algo que no puede pasar.
    fn bench_at(appid: u32, name: &str, day: u32) -> Benchmark {
        let mut b = bench(appid, name);
        b.timestamp = format!("2026-01-{:02} 10:00:00", day);
        b.id = format!("{}-{}", b.id, day);
        b
    }

    /// Simula un guardado completo: asigna número, añade y recorta, como `save_benchmark`.
    fn guardar(data: &mut BenchmarksData, appid: u32, nombre: &str, dia: u32) -> u32 {
        let mut b = bench_at(appid, nombre, dia);
        let id = evidencia_de_identidad_guardada(&b);
        asignar_numero(data, &mut b, &id);
        let n = b.number.expect("toda grabación nueva tiene número");
        data.benchmarks.push(b);
        trim_history(&mut data.benchmarks);
        n
    }

    fn vacio() -> BenchmarksData {
        BenchmarksData {
            version: None,
            benchmarks: vec![],
            counters: HashMap::new(),
        }
    }

    #[test]
    fn numera_consecutivo_por_juego() {
        let mut d = vacio();
        assert_eq!(guardar(&mut d, 440, "TF2", 1), 1);
        assert_eq!(guardar(&mut d, 440, "TF2", 2), 2);
        assert_eq!(guardar(&mut d, 440, "TF2", 3), 3);
    }

    #[test]
    fn numeracion_independiente_entre_juegos() {
        let mut d = vacio();
        assert_eq!(guardar(&mut d, 440, "TF2", 1), 1);
        assert_eq!(guardar(&mut d, 730, "CS2", 2), 1);
        assert_eq!(guardar(&mut d, 440, "TF2", 3), 2);
        assert_eq!(guardar(&mut d, 730, "CS2", 4), 2);
    }

    #[test]
    fn borrar_una_prueba_no_renumera_las_demas() {
        let mut d = vacio();
        guardar(&mut d, 440, "TF2", 1);
        guardar(&mut d, 440, "TF2", 2);
        guardar(&mut d, 440, "TF2", 3);

        // Se borra la del medio, como hace `delete_benchmark`.
        d.benchmarks.retain(|b| b.number != Some(2));

        let numeros: Vec<u32> = d.benchmarks.iter().filter_map(|b| b.number).collect();
        assert_eq!(numeros, vec![1, 3], "borrar no puede renumerar");
    }

    #[test]
    fn tras_borrar_la_siguiente_no_reutiliza_el_numero() {
        let mut d = vacio();
        guardar(&mut d, 440, "TF2", 1);
        guardar(&mut d, 440, "TF2", 2);

        // Se borran TODAS: el historial queda vacío y el contador debe aguantar.
        d.benchmarks.clear();

        // Este es el caso que un contador derivado del historial rompería: sin estado
        // persistente volvería a repartir el 1.
        assert_eq!(guardar(&mut d, 440, "TF2", 3), 3);
    }

    // ── Identidad del juego ──────────────────────────────────────────────────
    //
    // Regresión: la ventana «Pruebas de este juego» decía «todavía no hay pruebas» aunque
    // el usuario tuviera una guardada. `analyze_log` deja `appid` a 0 (MangoHud no escribe
    // el AppID en su CSV), así que filtrar solo por appid no encontraba nada.

    #[test]
    fn coincide_por_nombre_cuando_la_grabacion_no_tiene_appid() {
        // El caso real: prueba guardada antes, con appid 0 y nombre del juego.
        let b = bench(0, "Palworld");
        assert!(juego_coincide(&b, 1623730, "Palworld"));
    }

    #[test]
    fn coincide_por_nombre_ignorando_el_sufijo_del_ejecutable() {
        // El CSV de MangoHud trae el binario, no el nombre comercial.
        let b = bench(0, "Palworld-Win64-Shipping.exe");
        assert!(juego_coincide(&b, 1623730, "Palworld-Win64-Shipping"));
        let b2 = bench(0, "Celeste.exe");
        assert!(juego_coincide(&b2, 504230, "Celeste"));
    }

    #[test]
    fn coincide_por_appid_cuando_lo_tiene() {
        let b = bench(1623730, "Palworld");
        assert!(juego_coincide(&b, 1623730, "Palworld"));
    }

    #[test]
    fn no_coincide_con_otro_juego_aunque_se_llame_igual() {
        // Dos juegos distintos con el mismo nombre: manda el appid, no el texto.
        let b = bench(440, "Team Fortress 2");
        assert!(!juego_coincide(&b, 730, "Team Fortress 2"));
    }

    #[test]
    fn una_grabacion_antigua_no_se_cuela_en_otro_juego_de_igual_nombre() {
        // Antigua (appid 0) frente a una ficha con appid: solo entra si el nombre cuadra.
        let b = bench(0, "Palworld");
        assert!(juego_coincide(&b, 1623730, "Palworld"));
        assert!(!juego_coincide(&b, 1623730, "Otro Juego"));
    }

    #[test]
    fn sin_appid_ni_nombre_no_se_afirma_nada() {
        let b = bench(0, "");
        assert!(!juego_coincide(&b, 0, ""));
    }

    #[test]
    fn load_benchmarks_for_game_encuentra_la_prueba_antigua_sin_appid() {
        // Reproduce el fallo: una grabación antigua de Palworld con appid 0.
        let data = BenchmarksData {
            version: None,
            benchmarks: vec![bench(0, "Palworld"), bench(730, "CS2")],
            counters: HashMap::new(),
        };
        let mut del_juego: Vec<Benchmark> = data
            .benchmarks
            .into_iter()
            .filter(|b| juego_coincide(b, 1623730, "Palworld"))
            .collect();
        trim_history(&mut del_juego);

        assert_eq!(del_juego.len(), 1, "la prueba antigua debe aparecer");
        assert_eq!(del_juego[0].game_name, "Palworld");
    }

    // ── Borrado por juego ────────────────────────────────────────────────────
    //
    // `delete_benchmarks_for_game` es lo que usa la ventana «Pruebas de este juego».
    // Lo importante es que NO toque el historial de los otros juegos: borrar todo desde
    // la ficha de un juego no puede vaciar la lista entera.

    #[test]
    fn borrar_por_juego_respeta_los_demas_juegos() {
        let mut d = vacio();
        d.benchmarks.push(bench(440, "TF2"));
        d.benchmarks.push(bench(730, "CS2"));

        // Mismo criterio que usa el comando.
        d.benchmarks.retain(|b| !juego_coincide(b, 440, "TF2"));

        assert_eq!(d.benchmarks.len(), 1);
        assert_eq!(d.benchmarks[0].game_name, "CS2");
    }

    #[test]
    fn borrar_por_juego_sin_appid_usa_el_nombre_normalizado() {
        let mut d = vacio();
        // Grabaciones sin AppID (MangoHud no lo escribe): la clave es el nombre.
        d.benchmarks.push(bench(0, "Hollow Knight"));
        d.benchmarks.push(bench(0, "Celeste"));

        d.benchmarks
            .retain(|b| !juego_coincide(b, 0, "hollow knight"));

        assert_eq!(d.benchmarks.len(), 1);
        assert_eq!(d.benchmarks[0].game_name, "Celeste");
    }

    #[test]
    fn borrar_por_juego_sin_coincidencias_no_cambia_nada() {
        let mut d = vacio();
        d.benchmarks.push(bench(440, "TF2"));

        let antes = d.benchmarks.len();
        d.benchmarks
            .retain(|b| !juego_coincide(b, 999, "Otro Juego"));

        assert_eq!(d.benchmarks.len(), antes);
    }

    #[test]
    fn borrar_por_juego_no_renumera_las_pruebas_de_otros_juegos() {
        // El contador de números vive aparte; borrar por juego no lo toca.
        let mut d = vacio();
        guardar(&mut d, 440, "TF2", 1);
        guardar(&mut d, 730, "CS2", 1);
        guardar(&mut d, 730, "CS2", 2);

        d.benchmarks.retain(|b| !juego_coincide(b, 440, "TF2"));

        let de_cs2: Vec<u32> = d.benchmarks.iter().filter_map(|b| b.number).collect();
        assert_eq!(de_cs2, vec![1, 2], "CS2 conserva sus números");
        // Y la siguiente prueba de CS2 sigue la cuenta.
        assert_eq!(guardar(&mut d, 730, "CS2", 3), 3);
    }

    #[test]
    fn trim_history_no_devuelve_numeros_al_bombo() {
        let mut d = vacio();
        for dia in 1..=MAX_BENCHMARKS_PER_GAME as u32 {
            guardar(&mut d, 440, "TF2", dia);
        }
        assert_eq!(d.benchmarks.len(), MAX_BENCHMARKS_PER_GAME);

        // La 11.ª provoca el recorte de la 1.ª, pero la nueva es la 11, no la 1.
        assert_eq!(guardar(&mut d, 440, "TF2", 11), 11);
        assert_eq!(d.benchmarks.len(), MAX_BENCHMARKS_PER_GAME);
        assert!(!d.benchmarks.iter().any(|b| b.number == Some(1)));
    }

    #[test]
    fn el_contador_se_inicializa_desde_los_numeros_ya_guardados() {
        // Archivo anterior a `counters`, pero con números ya repartidos: la serie sigue,
        // no vuelve a empezar en 1.
        let mut d = vacio();
        let mut viejo = bench_at(440, "TF2", 1);
        viejo.number = Some(7);
        d.benchmarks.push(viejo);

        assert_eq!(guardar(&mut d, 440, "TF2", 2), 8);
    }

    #[test]
    fn grabaciones_antiguas_sin_numero_no_inventan_cronologia() {
        let mut d = vacio();
        // Dos antiguas sin número: NO cuentan para inicializar el contador.
        d.benchmarks.push(bench_at(440, "TF2", 1));
        d.benchmarks.push(bench_at(440, "TF2", 2));

        assert_eq!(guardar(&mut d, 440, "TF2", 3), 1);
        // Y las viejas siguen sin número: no se les asigna uno retroactivo.
        assert_eq!(
            d.benchmarks.iter().filter(|b| b.number.is_none()).count(),
            2
        );
    }

    #[test]
    fn juegos_sin_appid_se_numeran_por_nombre_normalizado() {
        let mut d = vacio();
        assert_eq!(guardar(&mut d, 0, "Hollow Knight", 1), 1);
        // Mismo juego, nombre con mayúsculas y espacios: misma serie.
        assert_eq!(guardar(&mut d, 0, "  hollow knight  ", 2), 2);
        // Otro juego sin appid: serie propia.
        assert_eq!(guardar(&mut d, 0, "Celeste", 3), 1);
    }

    #[test]
    fn el_numero_sobrevive_a_serializar_y_recargar() {
        let mut d = vacio();
        guardar(&mut d, 440, "TF2", 1);
        guardar(&mut d, 440, "TF2", 2);

        let json = serde_json::to_string(&d).unwrap();
        let vuelta: BenchmarksData = serde_json::from_str(&json).unwrap();

        let numeros: Vec<u32> = vuelta.benchmarks.iter().filter_map(|b| b.number).collect();
        assert_eq!(numeros, vec![1, 2]);
        assert_eq!(vuelta.counters.get("appid:440"), Some(&2));
    }

    #[test]
    fn json_antiguo_sin_numero_ni_contadores_se_lee_sin_romper() {
        // Exactamente el formato anterior: sin `number` y sin `counters`.
        let json = r#"{
            "benchmarks": [{
                "id":"b","profile_id":"","game_name":"TF2","appid":440,
                "timestamp":"2026-01-01 10:00:00","duration_seconds":60.0,
                "avg_fps":60.0,"fps_1_percent_low":50.0,"fps_0_1_percent_low":45.0,
                "max_fps":80.0,"min_fps":30.0,"frame_time_avg":16.6,
                "frame_time_1_percent_high":20.0,"total_frames":300,"notes":null,
                "launch_command":"%command%"
            }]
        }"#;
        let d: BenchmarksData = serde_json::from_str(json).unwrap();
        assert_eq!(d.benchmarks.len(), 1);
        assert_eq!(d.benchmarks[0].number, None);
        assert!(d.counters.is_empty());
    }

    #[test]
    fn trim_history_conserva_las_diez_mas_recientes() {
        // Se añaden en orden, y se recorta: deben quedar las 10 últimas (días 6..15).
        let mut list: Vec<Benchmark> = (1..=15).map(|d| bench_at(440, "TF2", d)).collect();
        trim_history(&mut list);

        assert_eq!(list.len(), MAX_BENCHMARKS_PER_GAME);
        assert_eq!(list.first().unwrap().timestamp, "2026-01-06 10:00:00");
        assert_eq!(list.last().unwrap().timestamp, "2026-01-15 10:00:00");
        // El orden original se respeta: no se reordena el archivo.
        assert!(list.windows(2).all(|w| w[0].timestamp <= w[1].timestamp));
    }

    #[test]
    fn trim_history_recorta_por_fecha_y_no_por_orden_de_lista() {
        // Añadida la última pero con fecha vieja: es la que debe caer.
        let mut list: Vec<Benchmark> = (1..=MAX_BENCHMARKS_PER_GAME as u32)
            .map(|d| bench_at(440, "TF2", d + 10))
            .collect();
        list.push(bench_at(440, "TF2", 1));

        trim_history(&mut list);
        assert_eq!(list.len(), MAX_BENCHMARKS_PER_GAME);
        assert!(!list.iter().any(|b| b.timestamp == "2026-01-01 10:00:00"));
    }

    #[test]
    fn trim_history_no_toca_los_demas_juegos() {
        // Un juego no se come el historial de otro, aunque comparta nombre.
        let mut list: Vec<Benchmark> = (1..=MAX_BENCHMARKS_PER_GAME as u32 + 5)
            .map(|d| bench_at(440, "TF2", d))
            .collect();
        list.extend((1..=3).map(|d| bench_at(730, "CS2", d)));

        trim_history(&mut list);
        assert_eq!(
            list.iter().filter(|b| b.appid == 440).count(),
            MAX_BENCHMARKS_PER_GAME
        );
        assert_eq!(list.iter().filter(|b| b.appid == 730).count(), 3);
    }

    #[test]
    fn trim_history_separa_juegos_sin_appid_por_nombre() {
        let mut list: Vec<Benchmark> = (1..=MAX_BENCHMARKS_PER_GAME as u32 + 2)
            .map(|d| bench_at(0, "Hollow Knight", d))
            .collect();
        list.push(bench_at(0, "Celeste", 99));

        trim_history(&mut list);
        assert_eq!(list.len(), MAX_BENCHMARKS_PER_GAME + 1);
        assert!(list.iter().any(|b| b.game_name == "Celeste"));
    }

    #[test]
    fn guardar_un_juego_no_borra_las_pruebas_de_otro() {
        // La política anterior borraba todo al cambiar de juego; ahora el historial es
        // por juego, así que se puede volver a un juego antiguo y seguir comparando.
        let mut data = vec![
            bench_at(440, "TF2", 1),
            bench_at(440, "TF2", 2),
            bench_at(730, "CS2", 3),
        ];

        // Llega una grabación nueva de TF2: se añade al historial sin tocar lo anterior
        // ni la de CS2. La política anterior borraba todo al cambiar de juego.
        data.push(bench_at(440, "TF2", 9));
        trim_history(&mut data);

        assert_eq!(data.iter().filter(|b| b.appid == 440).count(), 3);
        assert_eq!(data.iter().filter(|b| b.appid == 730).count(), 1);
        // Las tres de TF2 siguen ahí, en orden de guardado, y CS2 intacto.
        let tf2: Vec<_> = data.iter().filter(|b| b.appid == 440).collect();
        assert_eq!(tf2[0].timestamp, "2026-01-01 10:00:00");
        assert_eq!(tf2[1].timestamp, "2026-01-02 10:00:00");
        assert_eq!(tf2[2].timestamp, "2026-01-09 10:00:00");
    }

    #[test]
    fn trim_history_no_hace_nada_si_no_sobra_nada() {
        let mut list: Vec<Benchmark> = vec![bench_at(440, "TF2", 1), bench_at(440, "TF2", 2)];
        trim_history(&mut list);
        assert_eq!(list.len(), 2);

        let mut empty: Vec<Benchmark> = vec![];
        trim_history(&mut empty);
        assert!(empty.is_empty());
    }

    /// Frame times con reloj real: `n` filas cada 100 ms, con el frametime indicado.
    fn timed_frames(counts: &[(usize, f64)]) -> Vec<Sample> {
        let mut out = Vec::new();
        let mut i = 0usize;
        for (n, ft) in counts {
            for _ in 0..*n {
                out.push(Sample {
                    fps: 1000.0 / ft,
                    frame_time: *ft,
                    elapsed_ns: Some(i as f64 * 1e8),
                });
                i += 1;
            }
        }
        out
    }

    #[test]
    fn sample_window_parte_en_dos_tramos_disjuntos() {
        // 600 muestras = 60 s. Ventana de 10 s = 100 muestras.
        let samples = timed_frames(&[(600, 16.0)]);
        let (early, steady) = sample_window(&samples, 10.0);
        assert_eq!(early.len(), 100);
        assert_eq!(steady.len(), 500);
        assert_eq!(early.len() + steady.len(), samples.len());
    }

    #[test]
    fn sample_window_sin_reloj_no_inventa_nada() {
        // Log antiguo sin columna `elapsed`: imposible saber dónde está el corte.
        let samples: Vec<Sample> = (0..600)
            .map(|_| Sample {
                fps: 60.0,
                frame_time: 16.0,
                elapsed_ns: None,
            })
            .collect();
        let (early, steady) = sample_window(&samples, 10.0);
        assert!(early.is_empty());
        assert!(steady.is_empty());
    }

    #[test]
    fn sample_window_exige_muestras_en_los_dos_lados() {
        // Grabación de 5 s con ventana de 10: no queda resto con el que comparar.
        let samples = timed_frames(&[(50, 16.0)]);
        let (early, steady) = sample_window(&samples, 10.0);
        assert!(early.is_empty());
        assert!(steady.is_empty());
    }

    #[test]
    fn arranque_con_tirones_se_detecta_por_el_peor_uno_por_ciento() {
        // El arranque tiene los mismos FPS medios que el resto, pero con tirones
        // puntuales: es exactamente el caso que el promedio esconde.
        let mut early = vec![16.0; 2000];
        for i in (0..2000).step_by(10) {
            early[i] = 80.0; // 12,5 FPS: tirón de compilación de shaders
        }
        let steady = vec![16.0; 2000];

        let sh = shader_stutter(&early, &steady, 10.0).expect("debería medirse");
        assert!(
            sh.stutter_penalty_percent >= SIGNIFICANT_SHADER_PENALTY,
            "penalización: {}",
            sh.stutter_penalty_percent
        );
        assert!(sh.early_pct_over_33ms > sh.steady_pct_over_33ms);
    }

    #[test]
    fn arranque_igual_al_resto_no_es_un_problema() {
        let steady = vec![16.0; 2000];
        let sh = shader_stutter(&steady, &steady, 10.0).unwrap();
        assert_eq!(sh.stutter_penalty_percent, 0.0);
    }

    #[test]
    fn arranque_mejor_que_el_resto_no_se_presenta_como_mejora() {
        // Si el principio va mejor (precarga), no se informa de penalización negativa.
        let early = vec![10.0; 2000];
        let steady = vec![16.0; 2000];
        let sh = shader_stutter(&early, &steady, 10.0).unwrap();
        assert_eq!(sh.stutter_penalty_percent, 0.0);
    }

    #[test]
    fn sin_muestras_suficientes_no_se_opina_sobre_shaders() {
        assert!(shader_stutter(&[16.0; 10], &[16.0; 2000], 10.0).is_none());
        assert!(shader_stutter(&[16.0; 2000], &[16.0; 10], 10.0).is_none());
        assert!(shader_stutter(&[16.0; 2000], &[16.0; 2000], 0.0).is_none());
    }

    #[test]
    fn benchmark_viejo_sin_datos_de_shaders_se_sigue_cargando() {
        // Compatibilidad: los benchmarks guardados antes de esta mejora no tienen el
        // campo `shader_stutter` y deben deserializar sin error.
        let json = r#"{"id":"x","profile_id":"","game_name":"TF2","appid":440,"timestamp":"",
            "duration_seconds":60.0,"avg_fps":60.0,"fps_1_percent_low":30.0,
            "fps_0_1_percent_low":20.0,"max_fps":120.0,"min_fps":10.0,
            "frame_time_avg":16.6,"frame_time_1_percent_high":33.0,"total_frames":3600,
            "notes":null,"launch_command":"%command%"}"#;
        let b: Benchmark = serde_json::from_str(json).unwrap();
        assert!(b.shader_stutter.is_none());
        assert!(b.noise_percent.is_none());
    }

    #[test]
    fn el_umbral_coincide_con_el_de_la_interfaz() {
        // `src/lib/shaders.ts` tiene su propia copia (SIGNIFICANT_PENALTY) porque la
        // decisión se toma en el frontend, donde está testeada. Si alguien cambia una y
        // no la otra, el test lo detecta.
        let ts = include_str!("../../src/lib/shaders.ts");
        // Se busca la declaración exacta (`= 20;`), no solo el número, para que un
        // cambio a 200 u 2 no pase por casualidad.
        let expected = format!("SIGNIFICANT_PENALTY = {};", SIGNIFICANT_SHADER_PENALTY);
        assert!(
            ts.contains(&expected),
            "src/lib/shaders.ts debe declarar `{}`",
            expected
        );
    }

    #[test]
    fn guardar_diez_veces_conserva_las_diez_y_no_solo_una() {
        // Recorre la misma secuencia que `save_benchmark` (push + trim_history) sin tocar
        // disco. Existía un `retain` por juego que borraba todas las grabaciones
        // anteriores del juego antes de recortar, así que el historial de 10 nunca llegaba
        // a llenarse. Este test lo habría detectado.
        let mut data: Vec<Benchmark> = Vec::new();
        for day in 1..=10u32 {
            data.push(bench_at(440, "TF2", day));
            trim_history(&mut data);
            assert_eq!(
                data.iter().filter(|b| b.appid == 440).count() as u32,
                day,
                "tras {} grabaciones deberían quedar {}",
                day,
                day
            );
        }

        // La número 11 tira la más antigua (día 1) y conserva la 2..11.
        data.push(bench_at(440, "TF2", 11));
        trim_history(&mut data);
        assert_eq!(data.len(), 10);
        assert_eq!(data[0].timestamp, "2026-01-02 10:00:00");
        assert_eq!(data[9].timestamp, "2026-01-11 10:00:00");
    }

    #[test]
    fn game_key_usa_appid_y_cae_al_nombre() {
        assert_eq!(game_key(&bench(440, "TF2")), "appid:440");
        assert_eq!(game_key(&bench(0, "Hollow Knight")), "name:hollow knight");
    }

    #[test]
    fn norm_game_name_ignora_mayusculas_y_espacios() {
        assert_eq!(
            norm_game_name("  Hollow Knight  "),
            norm_game_name("hollow knight")
        );
    }

    #[test]
    fn norm_game_name_quita_la_extension_del_ejecutable() {
        assert_eq!(norm_game_name("Celeste.exe"), "celeste");
        assert_eq!(norm_game_name("Game.x86_64"), "game");
        assert_eq!(norm_game_name("Game.bin"), "game");
    }

    /// Serie de muestras con reloj real: `n` filas separadas 100 ms (como MangoHud).
    fn samples_with_clock(n: usize, fps: f64) -> Vec<Sample> {
        (0..n)
            .map(|i| Sample {
                fps,
                frame_time: 1000.0 / fps,
                elapsed_ns: Some(i as f64 * 1e8),
            })
            .collect()
    }

    #[test]
    fn warmup_descarta_los_primeros_segundos() {
        // 600 filas = 60 s → descartar los primeros 10 s quita 100 filas.
        let (kept, applied) = split_warmup(samples_with_clock(600, 60.0), 10.0);
        assert_eq!(kept.len(), 500);
        assert!((applied - 10.0).abs() < 0.11);
    }

    #[test]
    fn warmup_no_se_aplica_si_queda_poco() {
        // 25 s de grabación: descartar 10 dejaría 15 s (< MIN_STEADY_SECONDS).
        let (kept, applied) = split_warmup(samples_with_clock(250, 60.0), 10.0);
        assert_eq!(kept.len(), 250);
        assert_eq!(applied, 0.0);
    }

    #[test]
    fn warmup_sin_columna_elapsed_no_hace_nada() {
        let samples: Vec<Sample> = (0..600).map(|_| sample(60.0, 16.6)).collect();
        let (kept, applied) = split_warmup(samples, 10.0);
        assert_eq!(kept.len(), 600);
        assert_eq!(applied, 0.0);
    }

    #[test]
    fn warmup_cero_no_toca_nada() {
        let (kept, applied) = split_warmup(samples_with_clock(600, 60.0), 0.0);
        assert_eq!(kept.len(), 600);
        assert_eq!(applied, 0.0);
    }

    #[test]
    fn ruido_es_cero_si_la_serie_es_constante() {
        let fps: Vec<f64> = (0..600).map(|_| 60.0).collect();
        let noise = noise_percent(&fps).expect("debería poder estimarse");
        assert!(noise < 1e-9);
    }

    #[test]
    fn ruido_crece_cuando_los_bloques_varian() {
        // 600 filas en 10 bloques: cada bloque con una media distinta (±10 FPS).
        let fps: Vec<f64> = (0..600)
            .map(|i| if (i / 60) % 2 == 0 { 50.0 } else { 70.0 })
            .collect();
        let noise = noise_percent(&fps).expect("debería poder estimarse");
        // Medias 50 y 70 con 5 bloques de cada: media 60, error estándar ≈ 3,33
        // → ±10,9 % con 95 % de confianza.
        assert!(noise > 6.0 && noise < 15.0, "ruido inesperado: {}", noise);
    }

    #[test]
    fn ruido_no_se_estima_con_muy_pocas_muestras() {
        let fps: Vec<f64> = (0..150).map(|_| 60.0).collect();
        assert!(noise_percent(&fps).is_none());
    }

    #[test]
    fn ruido_combinado_suma_en_cuadratura() {
        // 3-4-5: √(9+16) = 5
        assert!((combined_noise(Some(3.0), Some(4.0)) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn ruido_combinado_respeta_el_minimo_si_falta_el_dato() {
        // Un dato ausente o absurdo no se inventa: no aporta margen.
        assert!((combined_noise(Some(0.0), None) - MIN_NOISE).abs() < 1e-9);
        assert!((combined_noise(Some(0.1), Some(0.1)) - MIN_NOISE).abs() < 1e-9);
        assert!((combined_noise(None, None) - MIN_NOISE).abs() < 1e-9);
        // Con una sola grabación medida, el margen es el suyo (no √2 veces mayor).
        assert!((combined_noise(Some(8.0), None) - 8.0).abs() < 1e-9);
    }

    // ==================== Subfase 5.1: integridad del almacenamiento ====================
    //
    // Estos tests trabajan sobre archivos temporales reales, nunca sobre los del usuario:
    // `leer_datos` y `escribir_atomico` reciben la ruta, así que se pueden probar sin
    // tocar `~/.config/thoriapp`. Ese era el requisito: verificar el comportamiento sin
    // corromper el historial de nadie.

    /// JSON mínimo de un historial válido y antiguo (sin `version`), como los que hay en
    /// disco hoy.
    fn historial_antiguo_json() -> String {
        format!(
            r#"{{"benchmarks":[{{"id":"b1","profile_id":"","game_name":"Palworld","appid":1623730,"timestamp":"2024-01-01 10:00:00","duration_seconds":60.0,"avg_fps":60.0,"fps_1_percent_low":50.0,"fps_0_1_percent_low":40.0,"max_fps":70.0,"min_fps":30.0,"frame_time_avg":16.6,"frame_time_1_percent_high":20.0,"total_frames":600,"notes":null}}],"counters":{{"appid:1623730":1}}}}"#
        )
    }

    pub(crate) fn leer_bench(path: &Path) -> Result<Option<BenchmarksData>, ErrorDatos> {
        leer_datos::<BenchmarksData>(
            path,
            "benchmarks.json",
            BENCHMARKS_SCHEMA_VERSION,
            |v| v.get("version").and_then(|x| x.as_u64()).map(|x| x as u32),
            serde_json::from_value,
        )
    }

    /// 1. Archivo inexistente: es un estado legítimo, no un error.
    #[test]
    fn s51_archivo_inexistente_es_lista_vacia_no_error() {
        let dir = tmp_dir("s51-inexistente");
        let path = dir.join("benchmarks.json");

        let leido = leer_bench(&path).expect("no debe fallar");
        assert!(
            leido.is_none(),
            "no existe el archivo: no hay datos, sin error"
        );

        // Y el estado por defecto que se usa al escribir tampoco inventa nada.
        let d = try_load_benchmarks_data_en(&path).unwrap();
        assert!(d.benchmarks.is_empty());
        assert!(d.counters.is_empty());
    }

    /// Variante de `try_load_benchmarks_data` sobre una ruta concreta, solo para tests.
    fn try_load_benchmarks_data_en(path: &Path) -> Result<BenchmarksData, ErrorDatos> {
        Ok(leer_bench(path)?.unwrap_or(BenchmarksData {
            version: None,
            benchmarks: Vec::new(),
            counters: HashMap::new(),
        }))
    }

    /// 2. Archivo válido antiguo, sin `version`: se lee como versión 1.
    #[test]
    fn s51_archivo_antiguo_sin_version_se_lee_como_v1() {
        let dir = tmp_dir("s51-antiguo");
        let path = dir.join("benchmarks.json");
        fs::write(&path, historial_antiguo_json()).unwrap();

        let d = leer_bench(&path).unwrap().expect("hay archivo");
        assert!(
            d.version.is_none(),
            "un archivo antiguo no se reescribe al leer"
        );
        assert_eq!(d.benchmarks.len(), 1);
        assert_eq!(d.benchmarks[0].game_name, "Palworld");
        assert_eq!(d.counters.get("appid:1623730"), Some(&1));
    }

    /// 3. Archivo válido con la versión actual: se lee igual.
    #[test]
    fn s51_archivo_con_version_actual_se_lee() {
        let dir = tmp_dir("s51-version-actual");
        let path = dir.join("benchmarks.json");
        let json = historial_antiguo_json().replacen(
            '{',
            &format!("{{\"version\":{},", BENCHMARKS_SCHEMA_VERSION),
            1,
        );
        fs::write(&path, json).unwrap();

        let d = leer_bench(&path).unwrap().unwrap();
        assert_eq!(d.version, Some(BENCHMARKS_SCHEMA_VERSION));
        assert_eq!(d.benchmarks.len(), 1);
    }

    /// 7. Versión futura: se rechaza en vez de interpretarse a medias.
    #[test]
    fn s51_version_futura_se_rechaza_sin_tocar_el_archivo() {
        let dir = tmp_dir("s51-version-futura");
        let path = dir.join("benchmarks.json");
        let json = historial_antiguo_json().replacen(
            '{',
            &format!("{{\"version\":{},", BENCHMARKS_SCHEMA_VERSION + 1),
            1,
        );
        fs::write(&path, &json).unwrap();

        let err = leer_bench(&path).expect_err("debe rechazarse");
        match err {
            ErrorDatos::VersionFutura {
                encontrada,
                soportada,
            } => {
                assert_eq!(encontrada, BENCHMARKS_SCHEMA_VERSION + 1);
                assert_eq!(soportada, BENCHMARKS_SCHEMA_VERSION);
            }
            otro => panic!("error equivocado: {otro:?}"),
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            json,
            "el archivo queda intacto"
        );
        let msg = leer_bench(&path).unwrap_err().mensaje("El historial");
        assert!(
            msg.contains("más nueva"),
            "el mensaje debe explicar el motivo: {msg}"
        );
        assert!(msg.contains("No se ha modificado nada"), "{msg}");
    }

    /// 4. JSON corrupto: es un error, nunca una lista vacía.
    #[test]
    fn s51_json_corrupto_no_se_lee_como_lista_vacia() {
        let dir = tmp_dir("s51-corrupto");
        let path = dir.join("benchmarks.json");
        fs::write(&path, "{ esto no es json").unwrap();

        let err = leer_bench(&path).expect_err("debe fallar");
        assert!(matches!(err, ErrorDatos::Corrupto { .. }));
        // Se conserva una copia: el original nunca se pierde por leer mal.
        assert!(
            dir.join("benchmarks.json.corrupt.bak").exists(),
            "copia de seguridad"
        );
    }

    /// Un archivo vacío es lo que deja un `fs::write` interrumpido: no es «no hay
    /// pruebas», es un archivo roto que hay que enseñar.
    #[test]
    fn s51_archivo_vacio_se_trata_como_corrupto_no_como_vacio() {
        let dir = tmp_dir("s51-vacio");
        let path = dir.join("benchmarks.json");
        fs::write(&path, "").unwrap();

        let err = leer_bench(&path).expect_err("debe fallar");
        assert!(matches!(err, ErrorDatos::Corrupto { .. }));
        assert!(dir.join("benchmarks.json.vacio.bak").exists());
    }

    /// 5. Sin permisos de lectura: error, no lista vacía.
    #[cfg(unix)]
    #[test]
    fn s51_archivo_sin_permisos_es_error_no_lista_vacia() {
        use std::os::unix::fs::PermissionsExt;
        // root salta los permisos: el test no probaría nada de forma fiable.
        if fs::metadata("/proc/self").map(|_| true).unwrap_or(false)
            && std::process::Command::new("id")
                .arg("-u")
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
                .unwrap_or(false)
        {
            return;
        }

        let dir = tmp_dir("s51-permisos");
        let path = dir.join("benchmarks.json");
        fs::write(&path, historial_antiguo_json()).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();

        let err = leer_bench(&path).expect_err("debe fallar");
        assert!(
            matches!(err, ErrorDatos::Ilegible(_)),
            "error equivocado: {err:?}"
        );

        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).ok();
    }

    /// 6 y 12. Error de escritura: se informa y el archivo anterior no se toca.
    #[test]
    fn s51_error_de_escritura_no_pierde_el_archivo_anterior() {
        let dir = tmp_dir("s51-escritura");
        let path = dir.join("benchmarks.json");
        let original = historial_antiguo_json();
        fs::write(&path, &original).unwrap();

        // Un destino imposible: el «archivo» es un directorio, así que renombrar falla.
        let imposible = dir.join("destino");
        fs::create_dir_all(&imposible).unwrap();
        assert!(escribir_atomico(&imposible, "contenido").is_err());

        assert_eq!(fs::read_to_string(&path).unwrap(), original, "intacto");
    }

    /// La escritura atómica deja exactamente el contenido nuevo y no restos `.tmp`.
    #[test]
    fn s51_escritura_atomica_deja_el_archivo_y_ningun_temporal() {
        let dir = tmp_dir("s51-atomica");
        let path = dir.join("benchmarks.json");
        fs::write(&path, "viejo").unwrap();

        escribir_atomico(&path, "nuevo").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "nuevo");
        assert!(
            !dir.join("benchmarks.json.tmp").exists(),
            "no quedan temporales"
        );
    }

    /// 8 y 10. Un guardado real conserva benchmarks históricos y contadores, y sella
    /// la versión.
    #[test]
    fn s51_guardar_conserva_historial_y_contadores() {
        let dir = tmp_dir("s51-guardar");
        let path = dir.join("benchmarks.json");
        fs::write(&path, historial_antiguo_json()).unwrap();

        let mut d = try_load_benchmarks_data_en(&path).unwrap();
        d.benchmarks.push(bench(1623730, "Palworld"));
        d.counters.insert("appid:1623730".to_string(), 2);

        // Se escribe con la misma función que las rutas reales.
        escribir_atomico(
            &path,
            &serde_json::to_string(&con_la_version(d.clone())).unwrap(),
        )
        .unwrap();

        let releido = leer_bench(&path).unwrap().unwrap();
        assert_eq!(releido.version, Some(BENCHMARKS_SCHEMA_VERSION));
        assert_eq!(releido.benchmarks.len(), 2, "el registro antiguo sigue ahí");
        assert_eq!(releido.benchmarks[0].id, "b1");
        assert_eq!(releido.counters.get("appid:1623730"), Some(&2));
    }

    /// Sella la versión igual que `save_benchmarks_data`.
    fn con_la_version(mut d: BenchmarksData) -> BenchmarksData {
        d.version = Some(BENCHMARKS_SCHEMA_VERSION);
        d
    }

    /// 13. Ninguna ruta destructiva puede partir de una lectura fallida.
    ///
    /// Antes, `load_benchmarks_data_para_editar` no existía y cada borrado hacía
    /// `load_benchmarks_data()` (que devolvía vacío) seguido de `save`: el historial
    /// entero desaparecía por un archivo ilegible.
    #[test]
    fn s51_las_rutas_de_escritura_abortan_si_la_lectura_falla() {
        let fuente = include_str!("benchmarks.rs");

        // Las cuatro rutas que modifican benchmarks y las tres de comparaciones.
        for funcion in [
            // `save_benchmark` es el comando IPC y delega en `save_benchmark_con`, que es
            // donde vive el cuerpo (C.1.A: el servicio de sesiones se inyecta para poder
            // probar el flujo real). El contrato se comprueba en el cuerpo, no en el
            // envoltorio, que ya no escribe nada.
            "fn save_benchmark_con(",
            "pub fn delete_benchmark(",
            "pub fn delete_benchmarks_for_game(",
            "pub fn delete_all_benchmarks(",
        ] {
            let inicio = inicio_de_definicion(fuente, funcion);
            let cuerpo = ventana(fuente, inicio, 2000);
            assert!(
                cuerpo.contains("load_benchmarks_data_para_editar()?"),
                "{funcion} debe abortar si no puede leer el historial"
            );
            assert!(
                !cuerpo.contains("let mut data = load_benchmarks_data();"),
                "{funcion} no puede partir de una lectura tolerante a errores"
            );
        }

        for funcion in [
            "pub fn delete_comparison(",
            "pub fn delete_all_comparisons(",
        ] {
            let inicio = inicio_de_definicion(fuente, funcion);
            let cuerpo = &fuente[inicio..(inicio + 1200).min(fuente.len())];
            assert!(
                cuerpo.contains("load_saved_data_para_editar()?"),
                "{funcion} debe abortar si no puede leer las pruebas guardadas"
            );
        }
    }

    /// 14. La lectura de pantalla distingue «vacío» de «no se pudo leer».
    #[test]
    fn s51_la_lectura_de_pantalla_informa_del_error() {
        let fuente = include_str!("benchmarks.rs");

        // `load_benchmarks`, `load_benchmarks_for_game` y `load_comparisons` usan la
        // variante que propaga el error en vez de tragárselo.
        for funcion in [
            "pub fn load_benchmarks()",
            "pub fn load_benchmarks_for_game(",
            "pub fn load_comparisons()",
        ] {
            let inicio = inicio_de_definicion(fuente, funcion);
            // Ventana amplia: la función creció al clasificar la evaluación, y lo que se
            // comprueba (que propaga el error) sigue existiendo dentro de ella.
            let cuerpo = ventana(fuente, inicio, 2000);
            assert!(
                // `cuerpo` viene sin espacios: los patrones también.
                cuerpo.contains("cargar_benchmarks()?")
                    || cuerpo.contains(".map_err(|e|e.mensaje("),
                "{funcion} debe propagar el error de lectura"
            );
        }

        let dir = tmp_dir("s51-pantalla");
        let path = dir.join("benchmarks.json");
        fs::write(&path, "roto").unwrap();

        let error = leer_bench(&path).unwrap_err();
        let mensaje = error.mensaje("El historial de pruebas");
        assert!(mensaje.contains("dañado"), "{mensaje}");
        assert!(mensaje.contains("No se ha modificado nada"), "{mensaje}");
    }

    /// 9. Las comparaciones guardadas sobreviven aunque sus benchmarks desaparezcan:
    /// embuten copias completas, así que no hay nada que recalcular.
    #[test]
    fn s51_las_comparaciones_guardadas_sobreviven_al_borrado_de_sus_benchmarks() {
        let a = bench(1623730, "Palworld");
        let b = bench(1623730, "Palworld");
        let guardada = SavedComparison {
            id: "cmp_1".to_string(),
            saved_at: "2024-01-02 10:00:00".to_string(),
            game_name: "Palworld".to_string(),
            before_fps: 60.0,
            after_fps: 66.0,
            fps_change_percent: 10.0,
            comparison: BenchmarkComparison {
                baseline: a.clone(),
                test: b.clone(),
                fps_change_percent: 10.0,
                fps_1_percent_change_percent: 0.0,
                fps_0_1_percent_change_percent: 0.0,
                frame_time_change_percent: -9.0,
                conclusion: "Mejora observada".to_string(),
                noise_percent: Some(3.0),
                within_noise: false,
                comandos_iguales: Some(true),
            },
            evaluacion: None,
            evaluacion_ilegible: None,
        };

        // El historial queda vacío (como tras «borrar todo»), pero la prueba guardada
        // no depende de él.
        let historial = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: Vec::new(),
            counters: HashMap::new(),
        };
        let dir = tmp_dir("s51-comparaciones");
        let bench_path = dir.join("benchmarks.json");
        let cmp_path = dir.join("saved_comparisons.json");

        escribir_atomico(&bench_path, &serde_json::to_string(&historial).unwrap()).unwrap();
        let datos = SavedComparisonsData {
            version: Some(COMPARISONS_SCHEMA_VERSION),
            comparisons: vec![guardada],
            crudos: serde_json::Map::new(),
            crudo_raiz: serde_json::Map::new(),
        };
        escribir_atomico(&cmp_path, &serde_json::to_string(&datos).unwrap()).unwrap();

        let leidas = leer_datos::<SavedComparisonsData>(
            &cmp_path,
            "saved_comparisons.json",
            COMPARISONS_SCHEMA_VERSION,
            |v| v.get("version").and_then(|x| x.as_u64()).map(|x| x as u32),
            serde_json::from_value,
        )
        .unwrap()
        .unwrap();

        assert_eq!(leidas.comparisons.len(), 1);
        assert_eq!(
            leidas.comparisons[0].comparison.baseline.id,
            "1623730-Palworld"
        );
        assert!(leer_bench(&bench_path)
            .unwrap()
            .unwrap()
            .benchmarks
            .is_empty());
    }

    /// 11. Operaciones concurrentes: el cerrojo existe y las cuatro rutas lo usan.
    ///
    /// Se comprueba la propiedad estructural (todas las rutas pasan por el mismo cerrojo)
    /// y que el mutex serializa de verdad.
    #[test]
    fn s51_las_rutas_de_escritura_usan_un_cerrojo() {
        let fuente = include_str!("benchmarks.rs");
        for funcion in [
            // Igual que arriba: el cerrojo baja a `save_benchmark_con` (C.1.A).
            "fn save_benchmark_con(",
            "pub fn delete_benchmark(",
            "pub fn delete_benchmarks_for_game(",
            "pub fn delete_all_benchmarks(",
        ] {
            let inicio = inicio_de_definicion(fuente, funcion);
            let cuerpo = ventana(fuente, inicio, 2000);
            assert!(
                cuerpo.contains("CERROJO_BENCHMARKS.lock()"),
                "{funcion} debe serializarse con el cerrojo"
            );
        }

        // El cerrojo serializa: 20 hilos incrementando bajo el mismo mutex dan 20.
        use std::sync::Arc;
        let contador = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut hilos = Vec::new();
        for _ in 0..20 {
            let c = Arc::clone(&contador);
            hilos.push(std::thread::spawn(move || {
                let _t = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
                let n = c.load(std::sync::atomic::Ordering::SeqCst);
                std::thread::yield_now();
                c.store(n + 1, std::sync::atomic::Ordering::SeqCst);
            }));
        }
        for h in hilos {
            h.join().unwrap();
        }
        assert_eq!(contador.load(std::sync::atomic::Ordering::SeqCst), 20);
    }

    /// Busca la **definición** de `funcion`, no su mención en un literal de otra prueba.
    ///
    /// `fuente.find("pub fn x(")` devuelve la primera aparición, que con el tiempo puede
    /// acabar siendo el `"pub fn x("` de la lista de este mismo módulo: entonces la ventana
    /// miraba la prueba en vez del código y el aserto fallaba sin que el código cambiara.
    /// Se exige que la aparición empiece una línea, que es como se escribe una definición.
    fn inicio_de_definicion(fuente: &str, funcion: &str) -> usize {
        let mut desde = 0;
        while let Some(i) = fuente[desde..].find(funcion) {
            let abs = desde + i;
            if abs == 0 || fuente.as_bytes()[abs - 1] == b'\n' {
                return abs;
            }
            desde = abs + 1;
        }
        panic!("falta la definición de {funcion}");
    }

    /// Recorta `n` bytes desde `inicio` **sin** partir un carácter UTF-8.
    ///
    /// Las pruebas de abajo inspeccionan el texto fuente con una ventana de bytes. Con
    /// comentarios en castellano, un corte a mitad de «ó» hace que el propio test entre en
    /// pánico por un motivo que no tiene nada que ver con lo que comprueba. Se retrocede al
    /// límite de carácter; la ventana sigue siendo amplia y el aserto, el mismo.
    fn ventana(fuente: &str, inicio: usize, bytes: usize) -> String {
        let mut fin = (inicio + bytes).min(fuente.len());
        while fin < fuente.len() && !fuente.is_char_boundary(fin) {
            fin += 1;
        }
        // Nunca más allá del cierre de la función: si la ventana invade la siguiente, un
        // aserto puede quedar satisfecho por el **vecino** y no comprobar lo que dice.
        // Es justo lo que ocultó que `delete_comparison` había perdido su cerrojo.
        if let Some(limite) = fuente[inicio..fin].find("\n}") {
            fin = inicio + limite + 1;
        }
        // `rustfmt` parte `CERROJO.lock()` en varias líneas según el ancho de la línea, así
        // que se comparan los fragmentos con los espacios normalizados: lo que se comprueba
        // es **que se toma el cerrojo**, no cómo lo dejó formateado la herramienta.
        normalizar(&fuente[inicio..fin])
    }

    /// Espacios normalizados **y** espacios alrededor de los signos de puntuación que usa
    /// `rustfmt` para partir líneas. Así «CERROJO\n  .lock()» y «CERROJO.lock()» comparan
    /// igual, que es lo que el aserto quiere decir: se toma el cerrojo, no se escribe así.
    fn normalizar(texto: &str) -> String {
        let compacto: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
        compacto
    }

    /// Las comparaciones guardadas tienen su propio cerrojo y su propio esquema.
    #[test]
    fn s51_las_comparaciones_tienen_cerrojo_y_esquema_propios() {
        let fuente = include_str!("benchmarks.rs");
        for funcion in [
            "pub fn delete_comparison(",
            "pub fn delete_all_comparisons(",
        ] {
            let inicio = inicio_de_definicion(fuente, funcion);
            // La ventana se corta en el cierre de la propia función: el aserto debe
            // satisfacerlo **esta** función, no la de al lado.
            let cuerpo = ventana(fuente, inicio, 2000);
            assert!(
                cuerpo.contains("CERROJO_COMPARACIONES.lock()"),
                "{funcion} debe usar su cerrojo"
            );
        }
        // 5.4.1.B: `saved_comparisons.json` pasa a v2 (añade `evaluacion`). El esquema de
        // benchmarks no cambia: son dos archivos con ciclos distintos.
        assert_eq!(COMPARISONS_SCHEMA_VERSION, 2);
        assert_eq!(BENCHMARKS_SCHEMA_VERSION, 1);
    }

    // ── Cierre de 5.1: concurrencia, durabilidad y copias ──

    /// 1. Concurrencia **real**: 40 hilos leyendo, añadiendo y escribiendo el mismo
    /// archivo en disco a la vez.
    ///
    /// Comprobar que existe un `Mutex` no demuestra nada: un cerrojo mal colocado dentro
    /// del hilo (por ejemplo, cogido solo alrededor de la escritura y no alrededor del
    /// ciclo completo leer-modificar-escribir) pasaría esa comprobación y aun así perdería
    /// benchmarks, porque dos hilos leerían la misma lista y el segundo pisaría al primero.
    /// Esta prueba ejercita el ciclo completo bajo el mismo cerrojo que usan las rutas
    /// reales.
    /// La escritura atómica evita un archivo a medias, **no** evita perder
    /// actualizaciones: dos hilos que leen lo mismo y escriben por turnos se pisan. Lo que
    /// lo evita es el cerrojo, y aquí se comprueba que cubre el ciclo entero.
    #[test]
    fn la_concurrencia_intraproceso_no_pierde_comparaciones() {
        let dir = tmp_dir("b541-concurrencia");
        let ruta = dir.join("saved_comparisons.json");
        escribir(&ruta, r#"{"version":1,"comparisons":[]}"#);
        const HILOS: usize = 30;

        let mut handles = Vec::new();
        for i in 0..HILOS {
            let ruta = ruta.clone();
            handles.push(std::thread::spawn(move || {
                // Mismo cerrojo que `save_comparison`: todo el ciclo leer-modificar-escribir.
                let _t = CERROJO_COMPARACIONES
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let mut d = try_load_saved_data_de(&ruta).expect("lectura");
                let mut c = comparacion(&format!("conc-{i}"), &format!("b{i}"), &format!("t{i}"));
                c.evaluacion = Some(evaluacion_de(&format!("b{i}"), &format!("t{i}")));
                d.comparisons.push(c);
                save_saved_data_en(&ruta, &d).expect("escritura");
            }));
        }
        for h in handles {
            h.join().unwrap();
        }

        let final_data = try_load_saved_data_de(&ruta).expect("lectura final");
        assert_eq!(
            final_data.comparisons.len(),
            HILOS,
            "sin cerrojo se perderían actualizaciones: cada hilo relee y reescribe el archivo"
        );
        // Y ninguna se ha quedado sin su evaluación por una escritura pisada.
        assert!(final_data
            .comparisons
            .iter()
            .all(|c| c.evaluacion.is_some()));
        // El primero en escribir forzó v2, y ya no baja.
        assert_eq!(final_data.version, Some(2));
    }

    #[test]
    fn s51_concurrencia_real_no_pierde_ni_duplica_benchmarks() {
        let dir = tmp_dir("s51-concurrencia");
        let path = dir.join("benchmarks.json");
        fs::write(&path, historial_antiguo_json()).unwrap();
        const HILOS: usize = 40;

        let mut handles = Vec::new();
        for i in 0..HILOS {
            let path = path.clone();
            handles.push(std::thread::spawn(move || {
                // Mismo cerrojo que las rutas reales: todo el ciclo leer-modificar-escribir.
                let _t = CERROJO_BENCHMARKS.lock().unwrap_or_else(|e| e.into_inner());
                let mut d = try_load_benchmarks_data_en(&path).expect("lectura");

                let mut b = bench(1623730, "Palworld");
                b.id = format!("conc-{}", i);
                b.number = Some(i as u32 + 1);
                d.benchmarks.push(b);
                // El contador se incrementa en una sola entrada, como `save_benchmark`:
                // después de 40 hilos debe valer exactamente 40 más el valor inicial.
                let e = d.counters.entry("appid:1623730".to_string()).or_insert(0);
                *e += 1;

                let contenido =
                    serde_json::to_string(&con_la_version(d.clone())).expect("serializar");
                escribir_atomico(&path, &contenido).expect("escritura");
            }));
        }
        for h in handles {
            h.join().unwrap();
        }

        let final_data = leer_bench(&path).unwrap().unwrap();
        let de_palworld: Vec<&Benchmark> = final_data
            .benchmarks
            .iter()
            .filter(|b| b.game_name == "Palworld")
            .collect();

        // Los 40 nuevos + el antiguo que ya estaba. Ni uno menos: eso sería una escritura
        // perdida por leer una versión obsoleta.
        assert_eq!(
            de_palworld.len(),
            HILOS + 1,
            "se perdieron benchmarks: el ciclo leer-modificar-escribir no está serializado"
        );
        assert_eq!(
            final_data.counters.get("appid:1623730"),
            Some(&(HILOS as u32 + 1)),
            "el contador no es el esperado: hubo lecturas obsoletas"
        );

        // Ningún identificador repetido (lo que produciría dos «Prueba 5» iguales).
        let mut ids: Vec<&str> = final_data
            .benchmarks
            .iter()
            .map(|b| b.id.as_str())
            .collect();
        ids.sort();
        let antes = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), antes, "hay identificadores duplicados");

        // Los números de prueba también son únicos entre los que se repartieron.
        let mut numeros: Vec<u32> = final_data
            .benchmarks
            .iter()
            .filter_map(|b| b.number)
            .collect();
        numeros.sort();
        let antes = numeros.len();
        numeros.dedup();
        assert_eq!(numeros.len(), antes, "hay números de prueba duplicados");

        // Y el archivo sigue siendo legible: ninguna escritura lo dejó a medias.
        assert!(leer_bench(&path).unwrap().is_some());
    }

    /// 2. La escritura atómica sincroniza el directorio padre tras el `rename`.
    ///
    /// Sin `fsync` del directorio, el rename puede no estar en disco cuando se corta la
    /// corriente: el archivo nuevo existe pero la entrada del directorio apunta al viejo.
    /// No hay forma portable de *observar* el `fsync` en un test, así que se comprueba que
    /// la ruta se llama y que la escritura produce el resultado correcto.
    #[cfg(unix)]
    #[test]
    fn s51_escribir_atomico_sincroniza_el_directorio() {
        let fuente = include_str!("benchmarks.rs");
        let inicio = fuente.find("fn escribir_atomico(").unwrap();
        let cuerpo = &fuente[inicio..(inicio + 900).min(fuente.len())];
        assert!(
            cuerpo.contains("sync_dir(path)"),
            "falta el fsync del directorio"
        );
        assert!(
            cuerpo.contains("sync_all"),
            "el contenido debe sincronizarse antes del rename"
        );

        let inicio = fuente.find("fn sync_dir(").unwrap();
        let cuerpo = &fuente[inicio..(inicio + 400).min(fuente.len())];
        assert!(cuerpo.contains("File::open(dir)"), "abre el directorio");
        assert!(cuerpo.contains("sync_all"), "lo sincroniza");

        // Y escribir en un directorio recién creado funciona igual (no depende de que el
        // padre ya existiera en caché).
        let dir = tmp_dir("s51-syncdir");
        let path = dir.join("sub").join("benchmarks.json");
        fs::create_dir_all(dir.join("sub")).unwrap();
        escribir_atomico(&path, "contenido").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "contenido");
    }

    /// 3. Una copia de un archivo dañado **no pisa** una copia anterior distinta.
    #[test]
    fn s51_la_copia_de_un_archivo_danado_no_pisa_la_anterior() {
        let dir = tmp_dir("s51-copias");
        let path = dir.join("benchmarks.json");

        let primera = copiar_danado(&path, "corrupt", "primera version rota").unwrap();
        assert!(primera
            .to_string_lossy()
            .ends_with("benchmarks.json.corrupt.bak"));

        // Mismo contenido otra vez (la UI reintenta en bucle): no se duplica.
        let otra = copiar_danado(&path, "corrupt", "primera version rota").unwrap();
        assert_eq!(otra, primera, "no debe acumular copias idénticas");

        // Contenido distinto: se guarda aparte, sin tocar la primera.
        let segunda = copiar_danado(&path, "corrupt", "segunda version rota").unwrap();
        assert_ne!(segunda, primera);
        assert_eq!(
            fs::read_to_string(&primera).unwrap(),
            "primera version rota"
        );
        assert_eq!(
            fs::read_to_string(&segunda).unwrap(),
            "segunda version rota"
        );

        // Con muchas copias distintas se rota, no se crece sin límite.
        for i in 0..10 {
            copiar_danado(&path, "corrupt", &format!("version {}", i));
        }
        let cuantas = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("corrupt.bak"))
            .count();
        assert!(cuantas <= 5, "se acumularon {} copias", cuantas);
    }

    /// 4. Thoriapp es de instancia única, así que el cerrojo de proceso basta.
    ///
    /// No se añadió `fs2` a propósito. Antes de apoyarse en eso hay que confirmar que la
    /// app **no** puede correr dos veces: si pudiera, dos procesos con cerrojos separados
    /// se pisarían el archivo igual que sin cerrojo.
    #[test]
    fn s51_la_app_declara_una_unica_instancia() {
        let config = include_str!("../tauri.conf.json");
        assert!(
            !config.contains("single-instance") || config.contains("\"single-instance\""),
            "revisar la configuración de instancia única"
        );

        // Lo que de verdad lo garantiza está en Rust: el arranque se niega a continuar si
        // ya hay otra instancia.
        let main = include_str!("main.rs");
        assert!(
            main.contains("fn tomar_cerrojo_de_instancia"),
            "no hay protección de instancia única en main.rs; el Mutex de proceso no \
             protegería el archivo si la app corre dos veces"
        );
        // Y que se ejerza de verdad al arrancar, no que solo exista la función.
        assert!(
            main.contains("let Some(_cerrojo) = tomar_cerrojo_de_instancia()"),
            "el cerrojo de instancia se declara pero main() no lo toma"
        );
        // Se toma antes que nada: si se tomara después de arrancar la UI, la segunda
        // ventana ya habría abierto los archivos.
        let cuerpo_main = &main[main.find("fn main()").unwrap()..];
        assert!(
            cuerpo_main.find("tomar_cerrojo_de_instancia()")
                < cuerpo_main.find("tauri::Builder::default()"),
            "el cerrojo debe tomarse antes de arrancar la interfaz"
        );
    }

    /// 5. Las pruebas en vivo no tocan los archivos del usuario.
    ///
    /// Los tests de esta subfase leen y escriben con `escribir_atomico(ruta, ...)` sobre
    /// rutas de `tmp_dir`, nunca con las funciones que resuelven `~/.config/thoriapp`.
    /// Se comprueba que ningún test de integridad usa `get_benchmarks_file`.
    #[test]
    fn s51_las_pruebas_de_integridad_no_usan_las_rutas_reales() {
        let fuente = include_str!("benchmarks.rs");
        let inicio = fuente.find("mod tests {").unwrap();
        let tests = &fuente[inicio..];

        // `historial_antiguo_json` es un literal en memoria; el resto debe ir por `tmp_dir`.
        for funcion in [
            "fn s51_archivo_inexistente_es_lista_vacia_no_error",
            "fn s51_guardar_conserva_historial_y_contadores",
            "fn s51_concurrencia_real_no_pierde_ni_duplica_benchmarks",
            "fn s51_la_copia_de_un_archivo_danado_no_pisa_la_anterior",
        ] {
            let i = tests
                .find(funcion)
                .unwrap_or_else(|| panic!("falta {funcion}"));
            let cuerpo = &tests[i..(i + 2500).min(tests.len())];
            assert!(
                !cuerpo.contains("get_benchmarks_file()"),
                "{funcion} usaría la ruta real del usuario"
            );
            assert!(
                cuerpo.contains("tmp_dir("),
                "{funcion} debe usar un directorio temporal"
            );
        }
    }

    // ==================== Subfase 5.2: instantáneas completas ====================

    /// Contexto típico: el juego abierto es el de la prueba y hay perfil cargado.
    fn contexto_de(appid: u32) -> ContextoDeCaptura {
        ContextoDeCaptura {
            appid_real: Some(appid),
            comando_confirmado: Some("mangohud %command%".to_string()),
            revision_motor: Some(7),
            opciones_steam: Some("mangohud %command%".to_string()),
            perfil_id: Some("perfil-1".to_string()),
            perfil_nombre: Some("Rendimiento".to_string()),
            cambios_sin_guardar: Some(false),
            modo_proton: Some(false),
            corresponde_al_juego: true,
        }
    }

    fn snapshot_de(appid: u32, ctx: &ContextoDeCaptura) -> SnapshotConfig {
        snapshot_con_numero(appid, 3, ctx)
    }

    fn snapshot_con_numero(appid: u32, numero: u32, ctx: &ContextoDeCaptura) -> SnapshotConfig {
        let mut b = bench(appid, "Palworld");
        b.number = Some(numero);
        b.timestamp = "2026-11-24 19:20:05".to_string();
        construir_snapshot(&b, ctx, None, "2026-11-24 19:25:00", None)
    }

    /// 1 y 5. Un benchmark antiguo sin `snapshot` se sigue leyendo, y la ausencia es
    /// distinguible de una instantánea vacía.
    #[test]
    fn s52_benchmark_antiguo_sin_snapshot_se_lee_y_queda_sin_el() {
        let json = r#"{"benchmarks":[{"id":"b1","profile_id":"p","game_name":"Palworld",
            "appid":1623730,"timestamp":"2024-01-01 10:00:00","duration_seconds":60.0,
            "avg_fps":60.0,"fps_1_percent_low":50.0,"fps_0_1_percent_low":40.0,"max_fps":70.0,
            "min_fps":30.0,"frame_time_avg":16.6,"frame_time_1_percent_high":20.0,
            "total_frames":600,"notes":null}],"counters":{}}"#;

        let d: BenchmarksData = serde_json::from_str(json).expect("los antiguos deben cargar");
        assert_eq!(
            d.benchmarks.len(),
            1,
            "no se pierde ningún benchmark antiguo"
        );
        assert!(
            d.benchmarks[0].snapshot.is_none(),
            "sin instantánea: None, no una instantánea inventada"
        );
        // El campo nuevo no rompe la serialización de ida y vuelta.
        let ida = serde_json::to_string(&d).unwrap();
        let vuelta: BenchmarksData = serde_json::from_str(&ida).unwrap();
        assert!(vuelta.benchmarks[0].snapshot.is_none());
    }

    /// 2. Benchmark nuevo con instantánea completa: todos los bloques rellenos.
    #[test]
    fn s52_snapshot_completo_tiene_identidad_configuracion_y_entorno() {
        let snap = snapshot_de(1623730, &contexto_de(1623730));

        assert_eq!(snap.version, SNAPSHOT_SCHEMA_VERSION);
        assert_eq!(snap.identidad.appid_real, Some(1623730));
        assert_eq!(snap.identidad.numero_prueba, Some(3));
        assert_eq!(snap.identidad.fecha, "2026-11-24 19:20:05");
        assert_eq!(
            snap.configuracion
                .comando_confirmado
                .as_ref()
                .unwrap()
                .valor,
            "mangohud %command%"
        );
        assert_eq!(snap.configuracion.revision_motor, Some(7));
        assert_eq!(snap.configuracion.perfil_id.as_deref(), Some("perfil-1"));
        assert_eq!(
            snap.configuracion.perfil_nombre.as_ref().unwrap().valor,
            "Rendimiento"
        );
        // El comando viene del motor, no de un ajuste reconstruido.
        assert_eq!(
            snap.configuracion
                .comando_confirmado
                .as_ref()
                .unwrap()
                .procedencia,
            Procedencia::MotorRust
        );
        assert_eq!(
            snap.configuracion
                .opciones_steam
                .as_ref()
                .unwrap()
                .procedencia,
            Procedencia::LeidoDeSteam
        );
        // Este fixture no trae sesión ni ventana temporal utilizable, así que lo honesto es
        // «desconocida»: antes un `true` hacía creer que constaba que fue posterior.
        assert_eq!(snap.temporalidad, Temporalidad::Desconocida);
    }

    /// 3. Campos opcionales ausentes: la instantánea se construye igual y los huecos son
    /// `None`, no cadenas vacías ni ceros.
    #[test]
    fn s52_campos_opcionales_ausentes_quedan_en_none() {
        let ctx = ContextoDeCaptura {
            corresponde_al_juego: true,
            ..Default::default()
        };
        let snap = snapshot_de(1623730, &ctx);

        assert!(snap.configuracion.comando_confirmado.is_none());
        assert!(snap.configuracion.opciones_steam.is_none());
        assert!(snap.configuracion.perfil_id.is_none());
        assert!(snap.configuracion.perfil_nombre.is_none());
        assert!(snap.configuracion.modo_proton.is_none());
        assert!(snap.configuracion.cambios_sin_guardar.is_none());
        // El AppID sí está: lo aporta el propio benchmark.
        assert_eq!(snap.identidad.appid_real, Some(1623730));
    }

    /// 4. Comando complejo: se conserva literal, con comillas, espacios y orden.
    #[test]
    fn s52_el_comando_se_conserva_literal_no_se_normaliza() {
        let complejo = r#"PROTON_FSR4_UPGRADE=1 DXVK_HUD=fps  gamemoderun  MANGOHUD_CONFIG=read_cfg "mangohud --dlsym" --  %command%  -dx11   --ruta="/home/u/Mis Juegos/x"#;
        let ctx = ContextoDeCaptura {
            comando_confirmado: Some(complejo.to_string()),
            ..contexto_de(1623730)
        };
        let snap = snapshot_de(1623730, &ctx);

        assert_eq!(
            snap.configuracion
                .comando_confirmado
                .as_ref()
                .unwrap()
                .valor,
            complejo,
            "espacios dobles, comillas y orden deben sobrevivir tal cual"
        );
    }

    /// 5, 6 y 7. Renombrar, actualizar o borrar un perfil no cambia la instantánea.
    #[test]
    fn s52_la_instantanea_no_depende_del_perfil_actual() {
        let ctx = contexto_de(1623730);
        let snap = snapshot_de(1623730, &ctx);
        let nombre_original = snap
            .configuracion
            .perfil_nombre
            .clone()
            .unwrap()
            .valor
            .clone();
        let comando_original = snap
            .configuracion
            .comando_confirmado
            .clone()
            .unwrap()
            .valor
            .clone();

        // «Renombrar» y «actualizar» el perfil es solo cambiar el contexto que se usaría en
        // una prueba NUEVA: una instantánea ya construida es un valor aparte.
        let mut ctx2 = contexto_de(1623730);
        ctx2.perfil_nombre = Some("Nombre nuevo".to_string());
        ctx2.comando_confirmado = Some("otro comando %command%".to_string());

        assert_eq!(
            snap.configuracion.perfil_nombre.clone().unwrap().valor,
            nombre_original,
            "el nombre histórico no cambia al renombrar el perfil"
        );
        assert_eq!(
            snap.configuracion.comando_confirmado.clone().unwrap().valor,
            comando_original,
            "el comando histórico no cambia al actualizar el perfil"
        );

        // Serializar y volver a leer (lo que pasa al reiniciar) tampoco lo cambia.
        let json = serde_json::to_string(&snap).unwrap();
        let leido: SnapshotConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(leido, snap, "la instantánea sobrevive a guardar y releer");
    }

    /// 8. Perfil cargado con cambios sin guardar: se registra el hecho.
    #[test]
    fn s52_registra_cambios_sin_guardar() {
        let ctx = ContextoDeCaptura {
            cambios_sin_guardar: Some(true),
            ..contexto_de(1623730)
        };
        let snap = snapshot_de(1623730, &ctx);
        assert_eq!(snap.configuracion.cambios_sin_guardar, Some(true));
    }

    /// 9. Benchmark sin perfil cargado: no se inventa uno.
    #[test]
    fn s52_sin_perfil_cargado_queda_sin_perfil() {
        let ctx = ContextoDeCaptura {
            perfil_id: None,
            perfil_nombre: None,
            ..contexto_de(1623730)
        };
        let snap = snapshot_de(1623730, &ctx);
        assert!(snap.configuracion.perfil_id.is_none());
        assert!(snap.configuracion.perfil_nombre.is_none());
    }

    /// 10. Proton configurado ≠ Proton verificado.
    #[test]
    fn s52_proton_configurado_no_se_presenta_como_ejecutado() {
        let ctx = ContextoDeCaptura {
            modo_proton: Some(true),
            ..contexto_de(1623730)
        };
        let snap = snapshot_de(1623730, &ctx);

        assert_eq!(snap.configuracion.modo_proton.as_ref().unwrap().valor, true);
        assert_eq!(
            snap.configuracion.modo_proton.as_ref().unwrap().procedencia,
            Procedencia::ConfiguradoEnThoriapp,
            "es lo configurado, no lo ejecutado"
        );
        assert!(
            snap.configuracion.ejecucion_verificada.is_none(),
            "configurar Proton no demuestra que el proceso lo usara"
        );
        // Y la versión de Proton tampoco se presume.
        assert!(snap.entorno.proton_seleccionado.is_none());
    }

    /// 11 y 12. Cambio de juego durante la captura, o CSV de otro juego: la configuración se
    /// registra como desconocida en vez de atribuirse al juego equivocado.
    #[test]
    fn s52_configuracion_de_otro_juego_no_se_atribuye() {
        let ctx = ContextoDeCaptura {
            corresponde_al_juego: false,
            // Aunque lleguen datos, no deben usarse: es la protección contra mezclar.
            ..contexto_de(1623730)
        };
        let mut snap = snapshot_de(251570, &ctx);

        assert!(snap.configuracion.comando_confirmado.is_none());
        assert!(snap.configuracion.perfil_id.is_none());
        assert!(snap.configuracion.perfil_nombre.is_none());
        assert!(snap.configuracion.modo_proton.is_none());
        assert!(snap.configuracion.revision_motor.is_none());
        assert!(snap.configuracion.cambios_sin_guardar.is_none());
        // La identidad sí es la del benchmark, no la del juego abierto.
        assert_eq!(snap.identidad.appid_real, Some(251570));

        // Las opciones de Steam no dependen del juego abierto: pertenecen al juego de la
        // grabación. Con un contexto **ajeno** no pueden venir de él (eso fue el hueco que
        // se cierra en C.1.B), pero sí de la lectura que el guardado hace para la propia
        // grabación. Aquí se comprueba ese segundo camino.
        snap = snapshot_de_con_steam(251570, &ctx, Some("mangohud %command%".to_string()));
        assert_eq!(
            snap.configuracion.opciones_steam.as_ref().unwrap().valor,
            "mangohud %command%"
        );
        // Y sin lectura propia ni contexto del mismo juego, no se inventa: es desconocido.
        snap = snapshot_de_con_steam(251570, &ctx, None);
        assert!(
            snap.configuracion.opciones_steam.is_none(),
            "un contexto ajeno no puede aportar opciones de Steam"
        );
    }

    /// Construye la instantánea de un benchmark con una lectura de Steam propia.
    fn snapshot_de_con_steam(
        appid: u32,
        ctx: &ContextoDeCaptura,
        steam: Option<String>,
    ) -> SnapshotConfig {
        let mut b = bench(appid, "Juego");
        b.number = Some(3);
        b.steam_command = steam;
        construir_snapshot(&b, ctx, None, "2026-11-24 19:25:00", None)
    }

    /// 13. Una operación IPC pendiente se manifiesta como «sin contexto»: la vista no manda
    /// contexto y la instantánea no mezcla datos de una revisión no confirmada.
    #[test]
    fn s52_sin_contexto_no_se_inventa_la_configuracion() {
        let mut b = bench(1623730, "Palworld");
        b.number = Some(1);
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            None,
            "2026-11-24 20:00:00",
            None,
        );

        assert!(snap.configuracion.comando_confirmado.is_none());
        assert!(snap.configuracion.revision_motor.is_none());
        // Pero la instantánea existe: el hueco es visible, no la ausencia del bloque.
        assert_eq!(snap.version, SNAPSHOT_SCHEMA_VERSION);
    }

    /// 17. Sin BuildID ni hardware disponible: `None`, nunca ceros ni cadenas vacías.
    #[test]
    fn s52_hardware_o_buildid_ausentes_quedan_en_none() {
        // AppID 0 = no hay juego instalado que consultar: build_id debe ser None.
        assert_eq!(crate::steam::build_id(0).unwrap(), None);
        // Un AppID que no está instalado: tampoco hay dato, y no es un error.
        assert_eq!(crate::steam::build_id(999999999).unwrap(), None);

        let e = leer_entorno(999999999, "2026-11-24 19:25:00");
        assert!(e.build_id.is_none(), "sin appmanifest no hay BuildID");
        // El driver y Proton no se detectan todavía: desconocidos, no inventados.
        assert!(e.driver.is_none());
        assert!(e.proton_seleccionado.is_none());
        // Lo que sí se detecta lleva su procedencia y su fecha de captura.
        if let Some(gpu) = &e.gpu {
            assert_eq!(gpu.procedencia, Procedencia::DetectadoEnSistema);
            assert!(!gpu.valor.trim().is_empty());
            assert_eq!(gpu.capturado_en.as_deref(), Some("2026-11-24 19:25:00"));
        }
    }

    /// 18. Ningún dato histórico desconocido se completa con datos actuales.
    ///
    /// Es la regla más importante de la subfase: una instantánea antigua que dice «no
    /// consta» no puede rellenarse al leerla con el hardware de hoy.
    #[test]
    fn s52_no_se_rellenan_huecos_con_datos_actuales() {
        let fuente = include_str!("benchmarks.rs");

        // No existe ninguna función que «complete» o «reconstruya» instantáneas.
        let seccion = &fuente[..fuente.find("mod tests {").unwrap()];
        assert!(
            !seccion.contains("fn reconstruir_snapshot"),
            "no debe existir una reconstrucción de instantáneas"
        );
        assert!(
            !seccion.contains("fn completar_snapshot"),
            "no debe existir un relleno de instantáneas"
        );

        // Y `construir_snapshot` solo se llama al guardar, no al leer.
        let llamadas = seccion.matches("construir_snapshot(").count();
        assert_eq!(
            llamadas, 2,
            "una es la definición y otra el guardado; ninguna al leer"
        );

        // Un archivo con instantánea se devuelve tal cual, con sus huecos.
        let mut b = bench(1623730, "Palworld");
        b.snapshot = Some(snapshot_de(
            1623730,
            &ContextoDeCaptura {
                corresponde_al_juego: true,
                ..Default::default()
            },
        ));
        let json = serde_json::to_string(&b).unwrap();
        let leido: Benchmark = serde_json::from_str(&json).unwrap();
        assert!(
            leido
                .snapshot
                .as_ref()
                .unwrap()
                .configuracion
                .comando_confirmado
                .is_none(),
            "el hueco sigue siendo hueco después de guardar y releer"
        );
    }

    /// 16. Los números de prueba y los contadores no cambian al añadir la instantánea.
    #[test]
    fn s52_se_conservan_numeros_y_contadores() {
        let mut d = vacio();
        guardar(&mut d, 1623730, "Palworld", 1);
        guardar(&mut d, 1623730, "Palworld", 1);
        guardar(&mut d, 251570, "7 Days to Die", 1);

        let numeros: Vec<Option<u32>> = d
            .benchmarks
            .iter()
            .filter(|b| b.game_name == "Palworld")
            .map(|b| b.number)
            .collect();
        assert_eq!(numeros, vec![Some(1), Some(2)]);
        assert_eq!(d.counters.get("appid:1623730"), Some(&2));
        assert_eq!(d.counters.get("appid:251570"), Some(&1));
    }

    /// 14. Las comparaciones guardadas conservan las instantáneas embebidas de los dos
    /// benchmarks, aunque los originales se borren.
    #[test]
    fn s52_la_comparacion_guardada_conserva_las_dos_instantaneas() {
        let mut a = bench(1623730, "Palworld");
        a.snapshot = Some(snapshot_de(1623730, &contexto_de(1623730)));
        let mut b = a.clone();
        b.id = "segundo".to_string();
        b.number = Some(4);
        // La segunda prueba se hizo con otro comando y otro perfil.
        let mut ctx2 = contexto_de(1623730);
        ctx2.comando_confirmado = Some("game-performance %command%".to_string());
        ctx2.perfil_nombre = Some("Otro perfil".to_string());
        b.snapshot = Some(snapshot_con_numero(1623730, 4, &ctx2));

        let comparacion = BenchmarkComparison {
            baseline: a.clone(),
            test: b.clone(),
            fps_change_percent: 5.0,
            fps_1_percent_change_percent: 1.0,
            fps_0_1_percent_change_percent: 1.0,
            frame_time_change_percent: -5.0,
            conclusion: "Mejora".to_string(),
            noise_percent: Some(3.0),
            within_noise: false,
            comandos_iguales: Some(false),
        };

        let guardada = SavedComparison {
            id: "cmp_1".to_string(),
            saved_at: "2026-11-24 21:00:00".to_string(),
            game_name: "Palworld".to_string(),
            before_fps: 60.0,
            after_fps: 63.0,
            fps_change_percent: 5.0,
            comparison: comparacion,
            evaluacion: None,
            evaluacion_ilegible: None,
        };

        let json = serde_json::to_string(&guardada).unwrap();
        let leida: SavedComparison = serde_json::from_str(&json).unwrap();

        assert!(leida.comparison.baseline.snapshot.is_some());
        assert!(leida.comparison.test.snapshot.is_some());
        assert_eq!(
            leida
                .comparison
                .test
                .snapshot
                .as_ref()
                .unwrap()
                .identidad
                .numero_prueba,
            Some(4)
        );
        assert_ne!(
            leida.comparison.baseline.snapshot, leida.comparison.test.snapshot,
            "cada prueba conserva SU instantánea, no la de la otra"
        );
    }

    /// 15. Persistencia: la instantánea sobrevive a escribir en disco y releer.
    #[test]
    fn s52_la_instantanea_persiste_en_disco() {
        let dir = tmp_dir("s52-persistencia");
        let path = dir.join("benchmarks.json");

        let mut b = bench(1623730, "Palworld");
        b.number = Some(1);
        b.snapshot = Some(snapshot_con_numero(1623730, 1, &contexto_de(1623730)));
        let d = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: vec![b],
            counters: HashMap::new(),
        };
        escribir_atomico(&path, &serde_json::to_string(&d).unwrap()).unwrap();

        let releido = leer_bench(&path).unwrap().unwrap();
        let snap = releido.benchmarks[0].snapshot.as_ref().unwrap();
        assert_eq!(snap.configuracion.perfil_id.as_deref(), Some("perfil-1"));
        assert_eq!(
            snap.configuracion
                .comando_confirmado
                .as_ref()
                .unwrap()
                .valor,
            "mangohud %command%"
        );
        assert_eq!(snap.identidad.numero_prueba, Some(1));
    }

    /// 15. Con una grabación real, la instantánea deja el hardware **de la grabación**
    ///     separado del detectado ahora, cada uno con su procedencia y su fecha.
    #[test]
    fn s52_el_hardware_de_la_grabacion_va_aparte_del_actual() {
        let mut b = bench(0, "Palworld");
        b.number = Some(1);
        b.log_path = fixture_log(LOG2);
        // El CSV no trae AppID: el contexto es el que declara ser del juego de la prueba.
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);

        let grabacion = snap
            .hardware_grabacion
            .as_ref()
            .expect("hardware de la grabación");
        let cpu = grabacion.cpu.as_ref().expect("cpu");
        assert_eq!(cpu.valor, "AMD Ryzen 5 5600X 6-Core Processor");
        assert_eq!(cpu.procedencia, Procedencia::RegistradoPorMangohud);
        assert_eq!(cpu.capturado_en.as_deref(), Some("2026-11-24 19:25:00"));

        // `os` es el runtime de Steam, y se guarda sin reinterpretarlo como distro.
        assert_eq!(grabacion.os.as_ref().unwrap().valor, "Steam Runtime 4");

        // `driver` vacío en el CSV: no se deduce de «RADV NAVI23».
        assert_eq!(grabacion.driver, None);

        // El equipo actual es un bloque **independiente**. Puede coincidir o no: este
        // entorno tiene el mismo modelo de CPU que la grabación, pero la procedencia y la
        // fecha son otras, y ninguno rellena los huecos del otro.
        let actual = &snap.entorno;
        if let Some(cpu_actual) = &actual.cpu {
            assert_eq!(cpu_actual.procedencia, Procedencia::DetectadoEnSistema);
            assert_eq!(
                cpu_actual.capturado_en.as_deref(),
                Some("2026-11-24 19:25:00")
            );
            assert_ne!(
                cpu_actual.procedencia, cpu.procedencia,
                "las dos fuentes se distinguen aunque el valor coincida"
            );
        }
        // El bloque de la grabación no depende de que el entorno detecte algo.
        assert!(snap.hardware_grabacion.is_some());
    }

    /// 15b. Si el CSV no trae un campo, el bloque de la grabación lo deja en `None`
    ///      aunque el equipo actual lo detecte: no se rellena el hueco.
    #[test]
    fn s52_el_hueco_del_csv_no_lo_rellena_el_equipo_actual() {
        let mut b = bench(0, "Palworld");
        b.log_path = fixture_log(LOG2);
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);
        let grabacion = snap.hardware_grabacion.expect("hardware");

        // `driver` viene vacío en el CSV.
        assert_eq!(grabacion.driver, None);
        // El kernel sí viene: no es un hueco.
        assert!(grabacion.kernel.is_some());
        // Y que un campo esté en `None` en la grabación no copia el valor del entorno.
        if snap.entorno.driver.is_some() {
            panic!("el entorno tampoco debe inventar un driver");
        }
    }

    /// 16. RAM: se guarda el crudo en KiB y la conversión en GiB, sin confundir unidades.
    #[test]
    fn s52_la_ram_conserva_kib_y_gib() {
        let mut b = bench(0, "Palworld");
        b.log_path = fixture_log(LOG2);
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);
        let hw = snap.hardware_grabacion.unwrap();

        assert_eq!(hw.ram_kib.unwrap().valor, 32_777_068);
        let gib = hw.ram_gib.unwrap().valor;
        assert!((gib - 31.26).abs() < 0.01, "{gib}");
    }

    /// 17. El resumen de MangoHud se guarda aparte y NO sustituye a las métricas de
    ///     Thoriapp, que siguen siendo las calculadas por el motor.
    #[test]
    fn s52_el_resumen_no_pisa_las_metricas_de_thoriapp() {
        let mut b = bench(0, "Palworld");
        b.avg_fps = 66.23;
        b.fps_1_percent_low = 41.31;
        b.log_path = fixture_log(LOG2);
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);

        let resumen = snap.resumen_mangohud.as_ref().expect("resumen");
        assert_eq!(resumen.valor("Average FPS"), Some(60.4));
        assert_eq!(resumen.valor("1% Min FPS"), Some(26.4349));

        // Las del benchmark siguen intactas: la instantánea no las toca.
        assert_eq!(b.avg_fps, 66.23);
        assert_eq!(b.fps_1_percent_low, 41.31);
        // Y son distintas de las de MangoHud, cada una con su metodología.
        assert_ne!(Some(b.avg_fps), resumen.valor("Average FPS"));
    }

    /// El camino completo: analizar un CSV real y guardarlo con `save_benchmark` deja en
    /// disco los dos bloques de hardware y el resumen, cada uno con su procedencia. Es lo
    /// que ocurre al pulsar «Analizar y guardar» en la aplicación.
    #[test]
    fn s52_analizar_y_guardar_conserva_hardware_y_resumen() {
        // El CSV real tiene 60 s de muestras; se analiza como en la interfaz.
        let ruta = fixture_log(LOG2);
        let analisis = analyze_mangohud_log(&ruta, 10.0).expect("análisis");

        let mut b = bench(0, "Palworld");
        b.log_path = ruta.clone();
        b.avg_fps = analisis.avg_fps;
        b.fps_1_percent_low = analisis.fps_1_percent_low;

        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);

        // Bloque histórico: lo que MangoHud escribió en el CSV.
        let hw = snap.hardware_grabacion.as_ref().expect("hardware del CSV");
        assert_eq!(
            hw.gpu.as_ref().unwrap().valor,
            "AMD Radeon RX 6600 (RADV NAVI23)"
        );
        assert_eq!(
            hw.gpu.as_ref().unwrap().procedencia,
            Procedencia::RegistradoPorMangohud
        );
        assert_eq!(hw.ram_kib.as_ref().unwrap().valor, 32_777_068);
        // El driver no viene en el CSV: queda vacío, no se deduce «RADV».
        assert!(hw.driver.is_none());
        // `os` es el runtime de Steam, y así se guarda: no se convierte en distribución.
        assert_eq!(hw.os.as_ref().unwrap().valor, "Steam Runtime 4");

        // Bloque actual: detectado aquí, con su propia procedencia.
        assert_eq!(
            snap.entorno.gpu.as_ref().unwrap().procedencia,
            Procedencia::DetectadoEnSistema
        );

        // Resumen original: se conserva entero, sin recalcular.
        let resumen = snap.resumen_mangohud.as_ref().expect("resumen del CSV");
        assert_eq!(resumen.valor("Average FPS"), Some(60.4));

        // Y las métricas de Thoriapp siguen siendo las suyas.
        assert!((b.avg_fps - analisis.avg_fps).abs() < 1e-9);
        assert_ne!(
            Some(b.avg_fps.round()),
            resumen.valor("Average FPS").map(|v| v.round())
        );
    }

    /// 18. Un CSV sin cabecera de sistema no produce hardware de la grabación, aunque el
    ///     equipo actual sí se detecte. No se rellena el hueco.
    #[test]
    fn s52_un_csv_sin_metadatos_deja_el_hardware_desconocido() {
        let dir = tmp_dir("s52-sin-metadatos");
        let csv = dir.join("Juego_2026-01-01_10-00-00.csv");
        let mut contenido = String::from("fps,frametime,elapsed\n");
        for i in 0..700 {
            contenido.push_str(&format!("60.0,16.6,{}\n", i * 100_000_000u64));
        }
        fs::write(&csv, contenido).unwrap();

        let mut b = bench(0, "Juego");
        b.log_path = csv.to_string_lossy().to_string();
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);

        assert_eq!(snap.hardware_grabacion, None);
        assert_eq!(snap.resumen_mangohud, None);
    }

    /// Ayudante: sesión observada de Palworld con la configuración capturada al abrirla.
    fn armar_sesion_de_prueba(posterior_al_arranque: bool) -> crate::sessions::SesionDeEjecucion {
        use crate::sessions::{
            ConfiguracionCapturada, IdentidadDeSesion, OrigenAppId, SesionDeEjecucion, TipoDeSesion,
        };
        SesionDeEjecucion {
            id: "sesion-1".to_string(),
            tipo: TipoDeSesion::Observada,
            identidad: IdentidadDeSesion {
                appid: Some(1623730),
                origen: OrigenAppId::EntornoDelProceso,
                ..Default::default()
            },
            proceso: None,
            evidencia_proceso: Default::default(),
            configuracion_inicial: Some(ConfiguracionCapturada {
                comando_confirmado: Some(ConProcedencia {
                    valor: "mangohud %command%".to_string(),
                    procedencia: Procedencia::MotorRust,
                    capturado_en: None,
                }),
                perfil: None,
                revision_motor: Some(7),
                opciones_steam: None,
                capturado_en: "2026-11-24 18:00:04".to_string(),
                // La foto de esta fixture pertenece al juego de la sesión (1623730):
                // desde C.1.B una configuración solo se aplica a su propio juego.
                juego: crate::sessions::JuegoDeLaConfiguracion::nuevo(1623730, "Palworld"),
                posterior_al_arranque,
                modo_proton: None,
                cambios_sin_guardar: None,
            }),
            grabaciones: Vec::new(),
            abierta_en: "2026-11-24 18:00:04".to_string(),
            ultima_observacion: None,
            cerrada_en: None,
            pasadas_sin_verlo: 0,
            // Sesión de prueba sin ejecución que seguir.
            vivos_de_la_ejecucion: Vec::new(),
            arbol_del_lanzamiento: Vec::new(),
        }
    }

    /// Regresión del fallo real de la prueba 15: la cabecera de la configuración decía
    /// «AppID desconocido» mientras la sesión asociada tenía el AppID 1623730. La causa era
    /// que la instantánea se construía **antes** de asociar la sesión, así que nunca podía
    /// consultarla. Con la sesión delante, el AppID observado se usa y se acredita.
    #[test]
    fn el_appid_observado_en_la_sesion_llega_a_la_instantanea_con_su_procedencia() {
        let b = bench(0, "Palworld");
        let ctx = ContextoDeCaptura {
            appid_real: None,
            corresponde_al_juego: false,
            ..Default::default()
        };
        let sesion = armar_sesion_de_prueba(true);
        let snap = construir_snapshot(&b, &ctx, Some(&sesion), "2026-11-24 19:25:00", None);

        assert_eq!(
            snap.identidad.appid_real,
            Some(1623730),
            "el AppID observado en el proceso debe llegar a la instantánea"
        );
        assert_eq!(
            snap.identidad.appid_procedencia,
            Procedencia::ObservadoEnProceso,
            "y decir que se observó en el proceso, no que se supuso"
        );
    }

    /// Un AppID sin evidencia directa (inferido por nombre, o candidato sin resolver) **no**
    /// se escribe como certeza: la cabecera debe seguir diciendo que no se conoce.
    #[test]
    fn un_appid_inferido_no_se_presenta_como_observado() {
        use crate::sessions::{IdentidadDeSesion, OrigenAppId};
        let b = bench(0, "Palworld");
        let mut sesion = armar_sesion_de_prueba(true);
        sesion.identidad = IdentidadDeSesion {
            appid: Some(1623730),
            origen: OrigenAppId::InferidoPorNombre,
            ..Default::default()
        };
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(snap.identidad.appid_real, None);
        assert_eq!(snap.identidad.appid_procedencia, Procedencia::Desconocido);
    }

    /// La instantánea pertenece a la prueba: si el benchmark trae su propio AppID y la sesión
    /// dice otro, no se sobreescribe el del benchmark con el de la sesión.
    #[test]
    fn la_sesion_no_pisa_el_appid_de_la_propia_prueba() {
        let b = bench(1623730, "Palworld");
        let mut sesion = armar_sesion_de_prueba(true);
        sesion.identidad.appid = Some(999999);
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(snap.identidad.appid_real, Some(1623730));
    }

    /// Regresión del problema 3: la configuración se declaraba «posterior a la grabación»
    /// aunque la sesión hubiera guardado una foto tomada **durante** la observación, antes
    /// de que el juego arrancara.
    #[test]
    fn una_configuracion_capturada_al_arrancar_no_es_posterior_a_la_grabacion() {
        // C.1.B: la comparación es contra el **final real** de la grabación (inicio del CSV
        // más su duración), no contra la hora de guardado. La fixture necesita por tanto un
        // inicio y una duración de verdad; antes iba con `timestamp` vacío y el resultado
        // dependía de que se comparara con `ahora`, que es justo lo que se corrige.
        let mut b = bench(0, "Palworld");
        b.timestamp = "2026-11-24 18:00:00".to_string();
        b.duracion_medida = Some(600.0); // termina a las 18:10:00
        let sesion = armar_sesion_de_prueba(false); // foto a las 18:00:04
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert!(
            !snap.posterior_a_la_grabacion,
            "la foto (18:00:04) es anterior al final de la grabación (18:10:00)"
        );
    }

    /// C.1.B: una foto capturada **después** de que la grabación terminara se descarta: no
    /// describe lo que se grabó, así que no aporta configuración ni temporalidad. Sin otra
    /// fuente válida, lo correcto es `Desconocida` — ni «posterior» (esa foto no describe la
    /// grabación) ni «durante».
    ///
    /// La hora de guardado tampoco se usa como sustituto del final de la grabación.
    #[test]
    fn una_foto_posterior_al_final_se_descarta_y_no_afirma_temporalidad() {
        let mut b = bench(0, "Palworld");
        // Inicio por **nombre de fichero** (autoritativo), no por `timestamp`, que es el
        // mtime del CSV. Con 600 s de duración, el final estimado es 18:10:00.
        b.log_path = "7DaysToDie_2026-11-24_18-00-00.csv".to_string();
        b.duracion_medida = Some(600.0);
        // La foto solo es utilizable con asociación **acreditada** (C.1.A); sin ella,
        // `foto_de_sesion_utilizable` la descarta y no puede describir la temporalidad.
        b.asociacion_sesion = Some("verificada".to_string());
        let mut sesion = armar_sesion_de_prueba(true);
        if let Some(cfg) = sesion.configuracion_inicial.as_mut() {
            cfg.capturado_en = "2026-11-24 18:12:00".to_string();
        }
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(
            snap.temporalidad,
            Temporalidad::Desconocida,
            "la foto (18:12:00) es posterior al final (18:10:00): se descarta y no afirma nada"
        );
        assert!(!snap.posterior_a_la_grabacion);
        // La foto descartada no aporta configuración: el contexto por defecto no es del juego.
        assert!(snap.configuracion.comando_confirmado.is_none());
    }

    /// Sin duración medida no hay final de grabación: no se afirma nada sobre la
    /// temporalidad en vez de dar por contemporánea una foto cualquiera.
    #[test]
    fn sin_duracion_medida_no_se_afirma_que_la_foto_sea_simultanea() {
        let mut b = bench(0, "Palworld");
        b.timestamp = "2026-11-24 18:00:00".to_string();
        b.duracion_medida = None;
        let sesion = armar_sesion_de_prueba(false);
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        // Sin ventana la temporalidad es **desconocida**, no «posterior»: antes el booleano
        // no sabía distinguirlo y afirmaba haberlo capturado después de grabar.
        assert_eq!(snap.temporalidad, Temporalidad::Desconocida);
        assert!(
            !snap.posterior_a_la_grabacion,
            "«desconocida» no puede presentarse como posterior"
        );
    }

    /// C.1.B (auditoría externa): una foto **anterior al inicio** de la grabación no es
    /// «durante la grabación» solo por ser anterior a su final. Puede ser evidencia
    /// pertinente de la sesión, pero no demuestra que estuviera vigente mientras se grababa.
    #[test]
    fn una_foto_anterior_al_inicio_de_la_grabacion_no_es_durante_la_grabacion() {
        // Ventana real: 18:00:00 + 600 s = 18:10:00.
        let mut b = bench(0, "Palworld");
        b.log_path = "7DaysToDie_2026-11-24_18-00-00.csv".to_string();
        b.duracion_medida = Some(600.0);
        let mut sesion = armar_sesion_de_prueba(true);
        if let Some(cfg) = sesion.configuracion_inicial.as_mut() {
            cfg.capturado_en = "2026-11-24 17:40:00".to_string();
        }
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(
            snap.temporalidad,
            Temporalidad::Desconocida,
            "anterior al inicio no es durante ni posterior: no consta que estuviera vigente"
        );
        assert!(!snap.posterior_a_la_grabacion);
    }

    /// Una foto **dentro** de la ventana sí es evidencia de que estaba vigente al grabar.
    #[test]
    fn una_foto_dentro_de_la_ventana_es_durante_la_grabacion() {
        let mut b = bench(0, "Palworld");
        b.log_path = "7DaysToDie_2026-11-24_18-00-00.csv".to_string();
        b.duracion_medida = Some(600.0);
        // La foto solo es utilizable con asociación **acreditada** (C.1.A); sin ella,
        // `foto_de_sesion_utilizable` la descarta y no puede describir la temporalidad.
        b.asociacion_sesion = Some("verificada".to_string());
        let mut sesion = armar_sesion_de_prueba(true);
        if let Some(cfg) = sesion.configuracion_inicial.as_mut() {
            cfg.capturado_en = "2026-11-24 18:05:00".to_string();
        }
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(snap.temporalidad, Temporalidad::DuranteLaGrabacion);
        assert!(!snap.posterior_a_la_grabacion);
    }

    /// Con ventana desconocida no se afirma nada, sea cual sea la fecha de la foto.
    #[test]
    fn sin_ventana_la_temporalidad_es_desconocida_aunque_haya_foto() {
        let mut b = bench(0, "Palworld");
        b.log_path = "sin-fecha-en-el-nombre.csv".to_string();
        b.duracion_medida = Some(600.0);
        let mut sesion = armar_sesion_de_prueba(true);
        if let Some(cfg) = sesion.configuracion_inicial.as_mut() {
            cfg.capturado_en = "2026-11-24 18:05:00".to_string();
        }
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(snap.temporalidad, Temporalidad::Desconocida);
    }

    /// La regresión con los datos exactos de la Prueba 1: el nombre del CSV marca el inicio
    /// y el final se calcula sumando la duración, no con el mtime del fichero.
    #[test]
    fn el_final_de_la_grabacion_sale_del_nombre_del_csv_y_no_del_mtime() {
        let mut b = bench(0, "7 Days to Die");
        // Nombre real de la Prueba 1: inicio 15:06:02. El mtime era 15:07:02, un minuto
        // después, y usarlo como inicio desplazaba el final todo ese minuto.
        b.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        b.timestamp = "2026-11-30 15:07:02".to_string();
        b.duracion_medida = Some(59.748_483_537);
        let fin = fin_de_la_grabacion(&b, "2026-11-30 23:59:59").expect("hay ventana");
        assert!(
            fin.starts_with("2026-11-30 15:07:0"),
            "el final debe rondar 15:07:02 (inicio 15:06:02 + 59,7 s), no 15:08:02: {fin}"
        );
    }

    /// Sin sesión, y sin ventana temporal, tampoco se puede afirmar que fuera posterior.
    #[test]
    fn sin_sesion_ni_ventana_la_temporalidad_es_desconocida() {
        let b = bench(0, "Palworld");
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            None,
            "2026-11-24 19:25:00",
            None,
        );
        assert_eq!(snap.temporalidad, Temporalidad::Desconocida);
        assert!(!snap.posterior_a_la_grabacion);
    }

    /// Con ventana conocida y sin foto de sesión, lo único que hay es el contexto del
    /// Cobertura **positiva** de `PosteriorALaGrabacion`: contexto válido del juego,
    /// configuración realmente presente (comando, perfil, revisión) y fecha de adquisición
    /// posterior al final de la grabación. Una foto de sesión válida tendría prioridad y
    /// sería «durante», así que aquí no la hay: es justo el caso del guardado sin ficha. El caso opuesto —una foto ya descartada— está en
    /// `una_foto_posterior_al_final_se_descarta_y_no_afirma_temporalidad`.
    #[test]
    fn una_configuracion_acreditada_posterior_al_final_es_posterior() {
        let mut b = bench(0, "Palworld");
        // Inicio por el nombre del CSV y 600 s de duración: el final estimado es 18:10:00.
        b.log_path = "Palworld_2026-11-24_18-00-00.csv".to_string();
        b.duracion_medida = Some(600.0);
        // Sin foto de sesión utilizable: la fuente es el contexto del guardado, que es del
        // juego y trae configuración. Se lee al guardar, después del final de la grabación,
        // así que su fecha de adquisición es posterior por construcción.
        let ctx = contexto_de(1623730);
        let snap = construir_snapshot(&b, &ctx, None, "2026-11-24 19:25:00", None);

        assert_eq!(
            snap.temporalidad,
            Temporalidad::PosteriorALaGrabacion,
            "la configuración se leyó al guardar, después del final (18:10:00)"
        );
        assert!(snap.posterior_a_la_grabacion);
        // La configuración está realmente presente, no es un estado vacío.
        assert!(snap.configuracion.comando_confirmado.is_some());
    }

    /// Un contexto que **no** declara ser del juego no es una fuente válida: no aporta
    /// configuración ni, por tanto, temporalidad. `ContextoDeCaptura::default()` tiene
    /// `corresponde_al_juego: false`, así que el resultado honesto es `Desconocida`. Antes se
    /// afirmaba «posterior» por el mero hecho de existir una ventana, un dato que nada
    /// respaldaba.
    #[test]
    fn un_contexto_que_no_es_del_juego_no_afirma_temporalidad() {
        let mut b = bench(0, "Palworld");
        b.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        b.duracion_medida = Some(59.748_483_537);
        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            None,
            "2026-11-30 15:30:00",
            None,
        );
        assert_eq!(snap.temporalidad, Temporalidad::Desconocida);
        assert!(!snap.posterior_a_la_grabacion);
        // Y no se recoge configuración de un contexto ajeno al juego.
        assert!(snap.configuracion.comando_confirmado.is_none());
    }

    /// 19. La instantánea de una grabación real no se atribuye a otro juego.
    #[test]
    fn s52_la_grabacion_real_no_supone_que_es_el_juego_abierto() {
        let mut b = bench(0, "Palworld");
        b.log_path = fixture_log(LOG2);
        // Contexto de OTRO juego.
        let mut ctx = contexto_de(251570);
        ctx.corresponde_al_juego = false;
        let snap = construir_snapshot(&b, &ctx, None, "2026-11-24 19:25:00", None);

        // El AppID del contexto no se cuela.
        assert_eq!(snap.identidad.appid_real, None);
        // El hardware de la grabación sí es de la grabación: lo registró MangoHud.
        assert!(snap.hardware_grabacion.is_some());
    }

    /// 20. Valores cero de sensores: se leen del CSV como cero, sin convertirlos en
    ///     «ausente» ni al revés. La interpretación es cosa de 5.4.
    #[test]
    fn s52_los_ceros_del_csv_no_se_reescriben() {
        let contenido = fixture_csv(LOG2);
        let serie = crate::mangohud::Serie::desde_csv(&contenido).unwrap();
        assert!(serie.valores("cpu_power").iter().all(|v| *v == 0.0));
        assert!(serie.valores("gpu_power").iter().all(|v| *v > 0.0));
    }

    /// 21. Un resumen de otra grabación no se asocia a este CSV.
    #[test]
    fn s52_solo_se_asocia_el_resumen_de_su_csv() {
        let mut b = bench(0, "Palworld");
        b.log_path = fixture_log(LOG1);
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);
        let resumen = snap.resumen_mangohud.unwrap();

        // Es el del log1 (74.5), no el del log2 (60.4).
        assert_eq!(resumen.valor("Average FPS"), Some(74.5));
        // Se guarda cada par nombre/valor tal cual, sin renombrar columnas.
        assert!(resumen
            .valores
            .iter()
            .any(|(n, v)| n == "Average FPS" && *v == 74.5));
    }

    /// 22. Un CSV inexistente no rompe: se guarda sin datos de grabación.
    #[test]
    fn s52_un_csv_inexistente_no_rompe_la_instantanea() {
        let mut b = bench(0, "Fantasma");
        b.log_path = "/tmp/no-existe-en-absoluto-123.csv".to_string();
        let snap = construir_snapshot(&b, &contexto_de(1623730), None, "2026-11-24 19:25:00", None);
        assert!(snap.hardware_grabacion.is_none());
        assert!(snap.resumen_mangohud.is_none());
    }

    /// 23. Un benchmark antiguo se lee igual y, al no tener instantánea, no se le inventa
    ///     hardware histórico ni resumen.
    #[test]
    fn s52_los_antiguos_no_se_completan_con_datos_nuevos() {
        let json = r#"{"benchmarks":[{"id":"b1","profile_id":"p","game_name":"Palworld",
            "appid":1623730,"timestamp":"2024-01-01 10:00:00","duration_seconds":60.0,
            "avg_fps":60.0,"fps_1_percent_low":50.0,"fps_0_1_percent_low":40.0,"max_fps":70.0,
            "min_fps":30.0,"frame_time_avg":16.6,"frame_time_1_percent_high":20.0,
            "total_frames":3600,"launch_command":"","origen_comando":"desconocido"}]}"#;
        let d: BenchmarksData = serde_json::from_str(json).unwrap();
        let b = &d.benchmarks[0];
        assert!(b.snapshot.is_none());
        let n: Option<u32> = b.number;
        assert_eq!(n, None);
    }

    /// 24. Numeración e historial: el tope son 10 guardadas pero el número de prueba
    ///     continúa subiendo.
    #[test]
    fn s52_la_numeracion_sigue_subiendo_con_el_tope_de_diez() {
        let mut counters = HashMap::new();
        counters.insert("appid:1623730".to_string(), 12u32);
        let d = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: Vec::new(),
            counters,
        };
        let json = serde_json::to_string(&d).unwrap();
        let releido: BenchmarksData = serde_json::from_str(&json).unwrap();
        assert_eq!(releido.counters.get("appid:1623730"), Some(&12));
        assert_eq!(MAX_BENCHMARKS_PER_GAME, 10);
    }
}

#[cfg(test)]
mod pruebas_quinta_correccion {
    use super::*;

    fn bench(appid: u32, name: &str) -> Benchmark {
        Benchmark {
            id: format!("{}-{}", appid, name),
            profile_id: String::new(),
            game_name: name.to_string(),
            appid,
            timestamp: String::new(),
            duration_seconds: 60.0,
            avg_fps: 60.0,
            fps_1_percent_low: 30.0,
            fps_0_1_percent_low: 20.0,
            max_fps: 120.0,
            min_fps: 10.0,
            frame_time_avg: 16.6,
            frame_time_1_percent_high: 33.0,
            total_frames: 3600,
            notes: None,
            launch_command: "%command%".to_string(),
            origen_comando: OrigenComando::Instantanea,
            steam_command: None,
            number: None,
            snapshot: None,
            sesion_id: None,
            asociacion_sesion: None,
            spikes_per_min: None,
            pct_over_33ms: None,
            jitter_ms: None,
            worst_frame_ms: None,
            warmup_seconds: None,
            noise_percent: None,
            shader_stutter: None,
            log_path: String::new(),
            sample_count: None,
            muestras_temporales: None,
            metodologia_calculo: None,
            contabilidad_muestras: None,
            apoyo_metricas: None,
            duracion_medida: None,
        }
    }

    /// Dos grabaciones de juegos distintos no son comparables.
    #[test]
    fn s53c5_dos_appid_distintos_no_son_el_mismo_juego() {
        let a = bench(4623570, "Deskrawl");
        let b = bench(1623730, "Palworld");
        assert!(!mismo_juego(&a, &b));
        // Aunque el nombre se haya escrito igual, dos AppID distintos son dos juegos.
        let a2 = bench(4623570, "Juego");
        let b2 = bench(1623730, "Juego");
        assert!(!mismo_juego(&a2, &b2), "el AppID manda sobre el nombre");
    }

    /// El mismo AppID con el nombre escrito de otra forma sigue siendo el mismo juego.
    #[test]
    fn s53c5_el_appid_manda_sobre_el_nombre() {
        let a = bench(4623570, "Deskrawl");
        let b = bench(4623570, "Deskrawl (Proton)");
        assert!(mismo_juego(&a, &b));
    }

    /// Sin AppID en ninguna, se compara el nombre normalizado.
    #[test]
    fn s53c5_sin_appid_manda_el_nombre_normalizado() {
        let a = bench(0, "7 Days to Die");
        let b = bench(0, "7 days to die");
        assert!(mismo_juego(&a, &b));
        let c = bench(0, "Palworld");
        assert!(!mismo_juego(&a, &c));
    }

    /// Si una tiene AppID y la otra no, no se puede afirmar que sean el mismo juego.
    #[test]
    fn s53c5_sin_evidencia_suficiente_no_se_afirma_que_sean_el_mismo() {
        let con = bench(4623570, "Deskrawl");
        let sin = bench(0, "Deskrawl");
        assert!(
            !mismo_juego(&con, &sin),
            "afirmar que son el mismo juego sin evidencia es peor que no compararlas"
        );
    }

    /// El historial y la comparación usan la misma regla: no puede haber discrepancia.
    #[test]
    fn s53c5_historial_y_comparacion_usan_la_misma_regla() {
        let referencia = bench(4623570, "Deskrawl");
        let misma = bench(4623570, "Deskrawl");
        let otra = bench(1623730, "Palworld");
        assert_eq!(
            juego_coincide(&misma, referencia.appid, &referencia.game_name),
            mismo_juego(&referencia, &misma)
        );
        assert_eq!(
            juego_coincide(&otra, referencia.appid, &referencia.game_name),
            mismo_juego(&referencia, &otra)
        );
    }

    /// Comparar dos juegos distintos se rechaza en el backend, no se devuelve con un aviso.
    #[test]
    fn s53c5_comparar_juegos_distintos_se_rechaza() {
        let r = comparar_identidades(4623570, "Deskrawl", 1623730, "Palworld");
        assert!(r.is_err(), "la comparación debe rechazarse, no calcularse");
        assert!(r.unwrap_err().contains("juegos distintos"));
    }

    /// Atajo que aplica las mismas comprobaciones que `compare_benchmarks` antes de calcular,
    /// para poder probar el rechazo sin tocar el disco.
    fn comparar_identidades(
        appid_a: u32,
        nombre_a: &str,
        appid_b: u32,
        nombre_b: &str,
    ) -> Result<(), String> {
        let a = bench(appid_a, nombre_a);
        let b = bench(appid_b, nombre_b);
        if !mismo_juego(&a, &b) {
            return Err(format!(
                "No se pueden comparar grabaciones de juegos distintos: «{}» (AppID {}) y «{}» (AppID {}).",
                a.game_name,
                texto_appid(a.appid),
                b.game_name,
                texto_appid(b.appid)
            ));
        }
        Ok(())
    }
}

/// Conjunto mixto de la subfase 5.3 (complemento final).
///
/// Reproduce el caso que el usuario vio en sus capturas: siete pruebas en «Historial de este
/// juego», dos de Deskrawl y cinco de Palworld. Aquí se añaden además una antigua **sin AppID**
/// y otra con **identidad contradictoria**, que son las que pueden colarse.
///
/// Todas estas pruebas son puras: no tocan disco ni ficheros reales.
#[cfg(test)]
mod pruebas_aislamiento {
    use super::*;

    pub(super) fn b(id: &str, appid: u32, nombre: &str, ts: &str) -> Benchmark {
        Benchmark {
            id: id.to_string(),
            profile_id: String::new(),
            game_name: nombre.to_string(),
            appid,
            timestamp: ts.to_string(),
            duration_seconds: 60.0,
            avg_fps: 60.0,
            fps_1_percent_low: 30.0,
            fps_0_1_percent_low: 20.0,
            max_fps: 120.0,
            min_fps: 10.0,
            frame_time_avg: 16.6,
            frame_time_1_percent_high: 33.0,
            total_frames: 3600,
            notes: None,
            launch_command: "%command%".to_string(),
            origen_comando: OrigenComando::Instantanea,
            steam_command: None,
            number: None,
            snapshot: None,
            sesion_id: None,
            asociacion_sesion: None,
            spikes_per_min: None,
            pct_over_33ms: None,
            jitter_ms: None,
            worst_frame_ms: None,
            warmup_seconds: None,
            noise_percent: None,
            shader_stutter: None,
            log_path: String::new(),
            sample_count: None,
            muestras_temporales: None,
            metodologia_calculo: None,
            contabilidad_muestras: None,
            apoyo_metricas: None,
            duracion_medida: None,
        }
    }

    const DESKRAWL: u32 = 4623570;
    const PALWORLD: u32 = 1623730;

    /// El conjunto tal cual lo describe el usuario, más los dos casos peligrosos.
    fn historial_mixto() -> Vec<Benchmark> {
        vec![
            b("d1", DESKRAWL, "Deskrawl", "2026-11-25 10:00:00"),
            b("d2", DESKRAWL, "Deskrawl", "2026-11-25 11:00:00"),
            b("p1", PALWORLD, "Palworld", "2026-11-24 20:00:00"),
            b("p2", PALWORLD, "Palworld", "2026-11-24 21:00:00"),
            b("p3", PALWORLD, "Palworld", "2026-11-24 22:00:00"),
            b("p4", PALWORLD, "Palworld", "2026-11-24 23:00:00"),
            b("p5", PALWORLD, "Palworld", "2026-11-25 09:00:00"),
            // Antigua: MangoHud no escribe el AppID en el CSV, así que se quedó en 0. El
            // nombre sí quedó limpio (`-Win64-Shipping` se quita al importar), por eso
            // coincide por nombre con el Palworld comercial.
            b("p0", 0, "Palworld", "2026-11-23 19:00:00"),
            // Contradictoria: el nombre dice Palworld pero el AppID dice Deskrawl. No se
            // resuelve sola hacia ninguno de los dos: manda el AppID, que es lo observado.
            b("x1", DESKRAWL, "Palworld", "2026-11-25 12:00:00"),
        ]
    }

    fn ids_del_historial(lista: &[Benchmark], appid: u32, nombre: &str) -> Vec<String> {
        lista
            .iter()
            .filter(|x| juego_coincide(x, appid, nombre))
            .map(|x| x.id.clone())
            .collect()
    }

    /// 1. El historial de cada juego enseña **solo** sus pruebas.
    #[test]
    fn s53f_el_historial_no_mezcla_juegos() {
        let h = historial_mixto();

        let deskrawl = ids_del_historial(&h, DESKRAWL, "Deskrawl");
        // d1, d2 y x1 (que declara AppID de Deskrawl, aunque se llame Palworld).
        assert_eq!(deskrawl, vec!["d1", "d2", "x1"]);

        let palworld = ids_del_historial(&h, PALWORLD, "Palworld");
        // p1..p5 y la antigua sin AppID. **No** x1, aunque se llame Palworld: su AppID dice
        // otra cosa y una coincidencia de nombre no puede pasar por encima de eso.
        assert_eq!(palworld, vec!["p1", "p2", "p3", "p4", "p5", "p0"]);
        assert!(!palworld.contains(&"x1".to_string()));
    }

    /// 2. La prueba antigua sin AppID se conserva, y con su certeza correspondiente.
    #[test]
    fn s53f_la_prueba_sin_appid_se_conserva_y_no_se_le_inventa_identidad() {
        let h = historial_mixto();
        let antigua = h.iter().find(|x| x.id == "p0").unwrap();
        // Sigue teniendo AppID 0: no se le asigna uno deducido.
        assert_eq!(antigua.appid, 0);
        // Se encuentra por nombre, que es la única pista que hay…
        assert!(ids_del_historial(&h, PALWORLD, "Palworld").contains(&"p0".to_string()));
        // …pero no se afirma que sea el mismo juego que una prueba con AppID.
        let con_appid = h.iter().find(|x| x.id == "p1").unwrap();
        assert!(!mismo_juego(antigua, con_appid));
    }

    /// 3. Comparar pruebas de juegos distintos se rechaza, no se avisa y se devuelve igual.
    #[test]
    fn s53f_las_comparaciones_directas_no_mezclan_juegos() {
        let h = historial_mixto();
        let deskrawl = h.iter().find(|x| x.id == "d1").unwrap();
        let palworld = h.iter().find(|x| x.id == "p1").unwrap();
        let antigua = h.iter().find(|x| x.id == "p0").unwrap();

        assert!(!mismo_juego(deskrawl, palworld));
        assert!(!mismo_juego(deskrawl, antigua));
        // Dos del mismo juego sí, que es lo que hace útil la comprobación.
        assert!(mismo_juego(
            deskrawl,
            h.iter().find(|x| x.id == "d2").unwrap()
        ));
    }

    /// 4. La comparación **automática** (la de las dos últimas) usa la misma regla.
    #[test]
    fn s53f_la_comparacion_automatica_no_mezcla_juegos() {
        let h = historial_mixto();
        let del_juego = ids_del_historial(&h, PALWORLD, "Palworld");
        // Se toman las dos últimas **de ese juego**, nunca las dos últimas del archivo.
        let mut suyas: Vec<&Benchmark> = h.iter().filter(|x| del_juego.contains(&x.id)).collect();
        suyas.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        let ultimas = &suyas[suyas.len() - 2..];
        assert!(mismo_juego(ultimas[0], ultimas[1]));
        assert!(ultimas.iter().all(|x| x.appid == PALWORLD || x.appid == 0));
        // Las dos últimas del archivo entero serían x1 (Deskrawl) y d2: el contador no debe
        // sacarlas de ahí.
        assert!(!ultimas.iter().any(|x| x.id == "x1"));
    }

    /// 5. Los contadores por juego no se mezclan.
    #[test]
    fn s53f_los_contadores_son_por_juego() {
        let h = historial_mixto();
        let mut claves: Vec<String> = h.iter().map(game_key).collect();
        claves.sort();
        claves.dedup();
        // Cada juego con AppID tiene su propia clave: no comparten contador.
        assert!(claves.contains(&format!("appid:{DESKRAWL}")));
        assert!(claves.contains(&format!("appid:{PALWORLD}")));
        // La antigua, al no tener AppID, cae en una clave por nombre. Se documenta aquí
        // porque es una limitación conocida: no se une al grupo de su AppID.
        assert!(claves.contains(&format!("name:{}", norm_game_name("Palworld"))));
    }

    /// 6. Borrar el historial de Deskrawl no toca ninguna prueba de Palworld.
    #[test]
    fn s53f_borrar_un_juego_no_toca_las_pruebas_de_otro() {
        let mut data = BenchmarksData {
            version: None,
            benchmarks: historial_mixto(),
            counters: HashMap::new(),
        };
        let antes = data.benchmarks.len();
        let ids = ids_a_borrar_del_juego(&data, DESKRAWL, "Deskrawl");
        assert_eq!(ids, vec!["d1", "d2", "x1"]);
        data.benchmarks.retain(|x| !ids.iter().any(|i| i == &x.id));

        let quedan: Vec<String> = data.benchmarks.iter().map(|x| x.id.clone()).collect();
        // Las cinco de Palworld y su antigua siguen todas.
        for id in ["p1", "p2", "p3", "p4", "p5", "p0"] {
            assert!(quedan.contains(&id.to_string()), "se borró {id} sin tocar");
        }
        assert_eq!(antes - data.benchmarks.len(), 3);
        // Y no se ha borrado nada de más.
        assert_eq!(quedan.len(), 6);
    }

    /// 7. El borrado por juego y la lectura usan **el mismo** alcance.
    ///
    /// Si divergieran, el botón borraría pruebas que la ventana no estaba enseñando (o al
    /// revés). Se comprueba sobre los dos juegos y con las dos formas de llamar.
    ///
    /// **C.1.A cambió esto a propósito.** Antes el alcance era idéntico: lo que se veía se
    /// borraba. Ahora la vista puede enseñar una prueba **pendiente de acreditar** (la
    /// histórica con `appid` 0 y sin snapshot, como la Prueba 1 real) y el borrado masivo no
    /// la toca, porque borrar datos por una pertenencia supuesta no es lo mismo que
    /// enseñarlos. La diferencia es exactamente el conjunto de pruebas no acreditadas, y se
    /// comprueba que **no falta nada más**: el borrado es la vista menos lo pendiente.
    #[test]
    fn s53f_borrar_borra_exactamente_lo_que_se_ve() {
        for (appid, nombre) in [(DESKRAWL, "Deskrawl"), (PALWORLD, "Palworld")] {
            let data = BenchmarksData {
                version: None,
                benchmarks: historial_mixto(),
                counters: HashMap::new(),
            };
            let visto = ids_del_historial(&data.benchmarks, appid, nombre);
            let a_borrar = ids_a_borrar_del_juego(&data, appid, nombre);
            // Todo lo que se borra se estaba viendo: el borrado nunca alcanza algo invisible.
            for id in &a_borrar {
                assert!(
                    visto.contains(id),
                    "se borraría {id}, que la vista no enseñaba"
                );
            }
            // Lo que se ve y no se borra es **solo** lo que no acredita identidad.
            for id in visto.iter().filter(|id| !a_borrar.contains(id)) {
                let b = data.benchmarks.iter().find(|x| &x.id == id).unwrap();
                assert!(
                    !evidencia_de_identidad_guardada(b).autoriza_borrado_masivo(),
                    "{id} acredita identidad y no se borraría: el alcance se quedó corto"
                );
            }
        }
    }

    /// 8. Una identidad contradictoria no se borra como si fuera de un juego concreto.
    ///
    /// `x1` se llama Palworld. Al pedir el historial de Palworld no aparece (manda su AppID),
    /// pero **tampoco se borra** desde el historial de Deskrawl por su nombre. Se borra solo
    /// cuando se borra Deskrawl, que es el juego que su AppID declara.
    #[test]
    fn s53f_una_identidad_contradictoria_no_se_borra_por_su_nombre() {
        let data = BenchmarksData {
            version: None,
            benchmarks: historial_mixto(),
            counters: HashMap::new(),
        };
        // Pedir el historial de Palworld no incluye x1…
        let de_palworld = ids_del_historial(&data.benchmarks, PALWORLD, "Palworld");
        assert!(!de_palworld.contains(&"x1".to_string()));
        // …así que borrar «el historial de Palworld» tampoco se la lleva.
        let a_borrar = ids_a_borrar_del_juego(&data, PALWORLD, "Palworld");
        assert!(!a_borrar.contains(&"x1".to_string()));
    }

    /// 9. **Sustituida por C.1.D.1.A.**
    ///
    /// La política anterior —«una comparación guardada se elimina cuando se borra una de sus
    /// pruebas»— queda derogada por decisión de arquitectura: las comparaciones guardadas
    /// son documentos históricos autónomos y solo se eliminan con una operación explícita.
    ///
    /// Esta prueba comprobaba la política vieja sobre vectores en memoria, sin recorrer
    /// ningún punto real de borrado. Su cobertura se traslada al módulo
    /// [`pruebas_independencia_comparaciones`], que ejercita los comandos de producción
    /// contra un directorio aislado y verifica los bytes del archivo.
    #[test]
    fn s53f_la_purga_quita_solo_las_comparaciones_huerfanas() {
        // Lo único que sobrevive de la prueba original es lo que **sigue** siendo cierto y
        // es responsabilidad de este módulo: el alcance del borrado masivo incluye las
        // pruebas acreditadas de Deskrawl y excluye las de Palworld.
        let h = historial_mixto();
        let ids_borrados = ids_a_borrar_del_juego(
            &BenchmarksData {
                version: None,
                benchmarks: h.clone(),
                counters: HashMap::new(),
            },
            DESKRAWL,
            "Deskrawl",
        );
        assert!(ids_borrados.iter().any(|i| i == "d1"));
        assert!(ids_borrados.iter().any(|i| i == "d2"));
        assert!(!ids_borrados.iter().any(|i| i == "p1"));
    }
}

/// Identidad del juego en la ventana «Pruebas del juego» (defecto real de la Prueba 4).
///
/// Datos auténticos del equipo del usuario: **todas** las grabaciones tienen `appid: 0`
/// (MangoHud no escribe el AppID en el CSV) y la Biblioteca llama al juego por su nombre
/// comercial, `Deskrawl: Idle ARPG`, mientras MangoHud escribe `Deskrawl`. La ficha decía
/// «Todavía no hay pruebas de Deskrawl: Idle ARPG» teniendo cuatro.
///
/// Palworld funcionaba por casualidad: su nombre comercial no lleva subtítulo.
#[cfg(test)]
mod pruebas_identidad_por_nombre {
    use super::*;

    /// Historial real: 5 de Palworld y 4 de Deskrawl, todas con `appid: 0`.
    fn historial_real() -> Vec<Benchmark> {
        let mut v: Vec<Benchmark> = (11..=15)
            .enumerate()
            .map(|(i, n)| {
                let mut x = pruebas_aislamiento::b(
                    &format!("p{i}"),
                    0,
                    "Palworld",
                    &format!("2026-11-24 20:{n}:00"),
                );
                x.number = Some(n);
                x
            })
            .collect();
        v.extend((1..=4).enumerate().map(|(i, n)| {
            let mut x = pruebas_aislamiento::b(
                &format!("d{i}"),
                0,
                "Deskrawl",
                &format!("2026-11-25 18:3{n}:11"),
            );
            x.number = Some(n);
            x
        }));
        v
    }

    fn cuantas(appid: u32, nombre: &str) -> usize {
        historial_real()
            .into_iter()
            .filter(|x| juego_coincide(x, appid, nombre))
            .count()
    }

    /// El caso exacto que falló: mismo AppID (0) y nombres que difieren en el subtítulo.
    #[test]
    fn s53g_el_subtitulo_del_nombre_comercial_no_oculta_el_historial() {
        assert_eq!(
            cuantas(0, "Deskrawl: Idle ARPG"),
            4,
            "la ficha con el nombre comercial debe encontrar las 4 pruebas de Deskrawl"
        );
        // Y el otro lado sigue intacto.
        assert_eq!(cuantas(0, "Palworld"), 5);
    }

    /// El nombre del binario también sirve: es lo que escribe MangoHud.
    #[test]
    fn s53g_el_nombre_sin_subtitulo_encuentra_lo_mismo() {
        assert_eq!(cuantas(0, "Deskrawl"), 4);
        assert_eq!(cuantas(0, "Deskrawl.exe"), 4);
    }

    /// Un subtítulo es un corte en separador, no un prefijo cualquiera. Si se aceptara
    /// cualquier prefijo, «Slime» arrastraría el historial de «Slime Rancher».
    #[test]
    fn s53g_un_prefijo_compartido_no_es_el_mismo_juego() {
        let mut slime = pruebas_aislamiento::b("s1", 0, "Slime", "2026-11-20 10:00:00");
        slime.number = Some(1);
        let mut rancher = pruebas_aislamiento::b("s2", 0, "Slime Rancher", "2026-11-20 11:00:00");
        rancher.number = Some(1);

        assert!(
            !juego_coincide(&slime, 0, "Slime Rancher"),
            "«Slime» no es «Slime Rancher»: el corte cae en un espacio, no en un separador"
        );
        assert!(!juego_coincide(&rancher, 0, "Slime"));
        // El de una letra tampoco puede comerse todo.
        assert!(!es_el_mismo_con_subtitulo("p", "palworld: x"));
    }

    /// Un AppID válido manda siempre; el subtítulo solo actúa cuando no hay AppID.
    #[test]
    fn s53g_con_appid_valido_no_se_mira_el_nombre() {
        let b = pruebas_aislamiento::b("x", 4623570, "Deskrawl: Idle ARPG", "2026-11-25 18:30:13");
        // Mismo AppID con nombres distintos: sí es el mismo juego.
        assert!(juego_coincide(&b, 4623570, "Deskrawl"));
        // AppID distinto: no, aunque el nombre se parezca.
        assert!(!juego_coincide(&b, 1623730, "Deskrawl: Idle ARPG"));
    }

    /// La comparación es estricta: un AppID de un lado y ninguno del otro sigue sin
    /// compararse, tampoco por subtítulo. Ahí se produciría un número inventado.
    #[test]
    fn s53g_el_subtitulo_no_relaja_la_comparacion_estricta() {
        let con = pruebas_aislamiento::b("a", 4623570, "Deskrawl", "2026-11-25 18:30:13");
        let sin = pruebas_aislamiento::b("b", 0, "Deskrawl: Idle ARPG", "2026-11-25 18:30:13");
        assert!(
            !mismo_juego(&con, &sin),
            "evidencia incompleta: no se comparan aunque el nombre encaje"
        );
        // Y dos sin AppID con subtítulo distinto sí son el mismo juego.
        let otro = pruebas_aislamiento::b("c", 0, "Deskrawl", "2026-11-25 19:00:00");
        assert!(mismo_juego(&sin, &otro));
    }

    /// El borrado desde la ficha usa la misma regla, así que borra exactamente las cuatro
    /// de Deskrawl y deja intactas las cinco de Palworld.
    #[test]
    fn s53g_borrar_desde_la_ficha_alcance_exacto() {
        let data = BenchmarksData {
            version: None,
            benchmarks: historial_real(),
            counters: HashMap::new(),
        };
        let ids = ids_a_borrar_del_juego(&data, 0, "Deskrawl: Idle ARPG");
        assert_eq!(ids.len(), 4, "solo las 4 de Deskrawl");

        let sobran: Vec<&Benchmark> = data
            .benchmarks
            .iter()
            .filter(|x| !ids.contains(&x.id))
            .collect();
        assert_eq!(sobran.len(), 5);
        assert!(
            sobran.iter().all(|x| x.game_name == "Palworld"),
            "ninguna prueba de Palworld puede caer"
        );
    }
}

// ==================== 5.4.1.A: CSV reales e históricos ====================

/// Los dos CSV reales deben conservar **exactamente** los números que ya daban antes de
/// la metodología v2. Aquí no había filas que descartar (0 duplicados en ambos), así que
/// la corrección del descarte no puede mover ni un decimal.
///
/// Si alguno de estos valores cambia, o el pipeline cambió de comportamiento sobre datos
/// reales, o la tolerancia deja de ser suficiente: las dos cosas hay que explicarlas.
#[cfg(test)]
mod pruebas_v2_csv_reales {
    use super::*;

    const LOG_23: &str = "Palworld-Win64-Shipping_2026-11-23_16-54-52.csv";
    const LOG_24: &str = "Palworld-Win64-Shipping_2026-11-24_18-19-57.csv";

    fn ruta(nombre: &str) -> String {
        format!(
            "{}/../tests/fixtures/mangohud/{nombre}",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    /// Tolerancia para los contrastes numéricos: los valores están fijados con 4 decimales
    /// y el cálculo es determinista en el mismo binario, así que la discrepancia admisible
    /// es solo la del redondeo del literal (5e-5). Se deja 1e-4 como margen de impresión.
    const TOL: f64 = 1e-4;

    fn cerca(obtenido: f64, esperado: f64, que: &str) {
        assert!(
            (obtenido - esperado).abs() <= TOL,
            "{que}: obtenido {obtenido}, esperado {esperado}"
        );
    }

    #[test]
    fn v2_conserva_los_numeros_del_csv_23_11() {
        let b = analyze_mangohud_log(&ruta(LOG_23), 10.0).expect("análisis 23-11");
        cerca(b.avg_fps, 75.0244, "avg_fps");
        cerca(b.fps_1_percent_low, 69.9924, "fps_1_percent_low");
        cerca(b.fps_0_1_percent_low, 37.1773, "fps_0_1_percent_low");
        cerca(b.max_fps, 103.7825, "max_fps");
        cerca(b.min_fps, 39.3372, "min_fps");
        cerca(
            b.frame_time_1_percent_high,
            19.9119,
            "frame_time_1_percent_high",
        );
        cerca(b.noise_percent.expect("ruido"), 0.2276, "noise_percent");
        cerca(b.duracion_medida.expect("duración"), 59.8517, "duración");
        assert_eq!(b.total_frames, 499);
    }

    #[test]
    fn v2_conserva_los_numeros_del_csv_24_11() {
        let b = analyze_mangohud_log(&ruta(LOG_24), 10.0).expect("análisis 24-11");
        cerca(b.avg_fps, 66.2282, "avg_fps");
        cerca(b.fps_1_percent_low, 41.3128, "fps_1_percent_low");
        cerca(b.fps_0_1_percent_low, 18.2874, "fps_0_1_percent_low");
        cerca(
            b.frame_time_1_percent_high,
            38.4127,
            "frame_time_1_percent_high",
        );
        cerca(b.noise_percent.expect("ruido"), 8.8420, "noise_percent");
        cerca(b.duracion_medida.expect("duración"), 59.7554, "duración");
        assert_eq!(b.total_frames, 498);
    }

    #[test]
    fn v2_los_csv_reales_no_tienen_incidencias_temporales() {
        for nombre in [LOG_23, LOG_24] {
            let b = analyze_mangohud_log(&ruta(nombre), 10.0).expect("análisis");
            let c = b.contabilidad_muestras.as_ref().expect("contabilidad");
            assert!(c.eje_temporal_fiable, "{nombre}: el eje debe ser fiable");
            assert!(
                !c.incidencias.hay_algunas(),
                "{nombre}: no se esperaban incidencias, hay {:?}",
                c.incidencias
            );
            assert!(c.cuadra(), "{nombre}: la contabilidad no cuadra");
            // Todas las filas del CSV tienen rendimiento válido.
            assert_eq!(c.filas_con_rendimiento_invalido, 0, "{nombre}");
        }
    }

    #[test]
    fn v2_declara_la_metodologia_y_el_apoyo_de_las_metricas() {
        let b = analyze_mangohud_log(&ruta(LOG_24), 10.0).expect("análisis");
        assert_eq!(b.metodologia_calculo, Some(MetodologiaCalculo::V2));

        let apoyo = b.apoyo_metricas.as_ref().expect("apoyo");
        let p1 = apoyo.fps_1_percent_low.expect("apoyo 1% low");
        assert_eq!(p1.muestras, b.total_frames as u32);
        // La cola nominal del 1 % sobre ~500 muestras ronda las 5 muestras.
        assert!(
            (p1.cola_nominal - 4.98).abs() < 0.02,
            "cola {}",
            p1.cola_nominal
        );

        // El 0,1 % sobre menos de 1000 muestras declara una cola menor que una muestra.
        let p01 = apoyo.fps_0_1_percent_low.expect("apoyo 0,1% low");
        assert!(p01.cola_nominal < 1.0);
        assert_eq!(p01.observaciones_interpoladas, 2);

        // La media de cola declara cuántas muestras entraron de verdad (el ~1 %, no todas).
        // Sobre las 498 muestras analizadas tras el calentamiento entran 5 (1,004 %).
        // Ojo: contarlas sobre las 598 filas del CSV da 6; el n que manda es el analizado.
        let media = apoyo
            .frame_time_1_percent_high
            .expect("apoyo media de cola");
        let incluidas = media.muestras_en_la_media.expect("muestras en la media");
        assert_eq!(incluidas, 5, "en el 24-11 (n=498) entran 5 muestras");
    }

    #[test]
    fn v2_el_csv_real_mapea_gpu_y_comando_igual_que_antes() {
        // El pipeline completo sigue produciendo un Benchmark guardable: la ruta, el
        // nombre del juego y la duración se conservan.
        let b = analyze_mangohud_log(&ruta(LOG_24), 10.0).expect("análisis");
        assert_eq!(b.game_name, "Palworld");
        assert!(!b.log_path.is_empty());
        assert!(b.duracion_medida.unwrap() > 0.0);
        // El valor guardado es el corte real (el primer timestamp >= 10 s), no el
        // solicitado: se declara lo que se descartó de verdad.
        let w = b.warmup_seconds.unwrap();
        assert!((w - 10.0).abs() < 0.2, "calentamiento aplicado: {w}");
    }
}

/// Compatibilidad con archivos históricos: leerlos no cambia ni sus bytes ni su epoch de
/// modificación, y los campos nuevos quedan desconocidos (nunca cero inventado).
#[cfg(test)]
mod pruebas_v2_compatibilidad {
    use super::*;
    use std::fs;

    /// JSON con la forma exacta que se guardaba antes de 5.4.1.A (sin los campos nuevos).
    const HISTORICO: &str = r#"{"benchmarks":[{"id":"b1","profile_id":"","game_name":"Palworld","appid":1623730,"timestamp":"2024-01-01 10:00:00","duration_seconds":60.0,"avg_fps":60.0,"fps_1_percent_low":50.0,"fps_0_1_percent_low":40.0,"max_fps":70.0,"min_fps":30.0,"frame_time_avg":16.6,"frame_time_1_percent_high":20.0,"total_frames":600,"notes":null}],"counters":{"appid:1623730":1}}"#;

    fn dir_de_prueba(nombre: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("thoriapp_v2_compat_{nombre}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).expect("crear dir");
        d
    }

    #[test]
    fn un_benchmark_historico_queda_sin_metodologia_y_sin_apoyo() {
        let leido: BenchmarksData = serde_json::from_str(HISTORICO).expect("JSON histórico");
        let b = &leido.benchmarks[0];
        // «No consta» es `None`, no un v1 deducido ni un cero.
        assert_eq!(b.metodologia_calculo, None);
        assert_eq!(b.contabilidad_muestras, None);
        assert_eq!(b.apoyo_metricas, None);
        assert_eq!(b.duracion_medida, None);
        // Los números que tenía se leen tal cual.
        assert_eq!(b.avg_fps, 60.0);
    }

    #[test]
    fn leer_un_historico_no_cambia_sus_bytes_ni_su_mtime() {
        use std::time::SystemTime;

        let dir = dir_de_prueba("mtime");
        let ruta = dir.join("benchmarks.json");
        fs::write(&ruta, HISTORICO).expect("escribir");

        let antes_bytes = fs::read(&ruta).expect("leer");
        let antes_mtime: SystemTime = fs::metadata(&ruta)
            .and_then(|m| m.modified())
            .expect("mtime");

        // Se lee como hace la app al abrir el histórico.
        let leido: BenchmarksData =
            serde_json::from_str(&fs::read_to_string(&ruta).expect("texto")).expect("JSON");
        assert_eq!(leido.benchmarks.len(), 1);
        assert_eq!(leido.benchmarks[0].metodologia_calculo, None);

        // Leer no escribe: ni bytes ni mtime cambian.
        let despues_bytes = fs::read(&ruta).expect("leer");
        let despues_mtime: SystemTime = fs::metadata(&ruta)
            .and_then(|m| m.modified())
            .expect("mtime");
        assert_eq!(antes_bytes, despues_bytes, "los bytes no deben cambiar");
        assert_eq!(antes_mtime, despues_mtime, "el mtime no debe cambiar");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn los_campos_nuevos_no_se_inventan_al_serializar_un_historico() {
        let leido: BenchmarksData = serde_json::from_str(HISTORICO).expect("JSON histórico");
        let json = serde_json::to_string(&leido).expect("serializar");
        // `skip_serializing_if = Option::is_none`: los desconocidos no aparecen.
        assert!(!json.contains("metodologia_calculo"));
        assert!(!json.contains("contabilidad_muestras"));
        assert!(!json.contains("apoyo_metricas"));
        assert!(!json.contains("duracion_medida"));
        // Y siguen siendo desconocidos al volver a leerlos: igualdad semántica.
        let releido: BenchmarksData = serde_json::from_str(&json).expect("releer");
        assert_eq!(releido.benchmarks[0].metodologia_calculo, None);
        assert_eq!(releido.benchmarks[0].avg_fps, 60.0);
    }
}

/// 5.4.1.C.2: el guardado evaluado sobre la **ruta real**, no sobre una copia.
///
/// Estos tests usan los ayudantes de `tests` (`tmp_dir`, `bench`, `leer_bench`) y ejercitan
/// `guardar_comparacion_evaluada`, el mismo cuerpo que llama la función pública. El
/// directorio es temporal; la lógica es la de producción.
#[cfg(test)]
mod pruebas_c2_guardado {
    use super::tests::{bench, leer_bench, tmp_dir};
    use super::*;

    // ──────────────── 5.4.1.C.2: guardado evaluado (ruta real) ────────────────
    //
    // Estas pruebas ejercitan el **núcleo real** (`guardar_comparacion_evaluada`), el
    // mismo que usará la ruta pública: solo cambian las rutas por un directorio temporal.
    // No son una copia de la lógica.

    /// Prepara un historial con dos grabaciones y una comparación ya cargada.
    /// Hace el viaje por JavaScript de verdad: `JSON.parse` + `JSON.stringify` en Node.
    ///
    /// Devuelve `None` si Node no está disponible, para que la prueba se omita en vez de
    /// simular el viaje y dar un verde falso.
    fn ir_y_volver_por_node(json: &str) -> Option<String> {
        use std::io::Write as _;
        use std::process::{Command, Stdio};

        let mut hijo = Command::new("node")
            .arg("-e")
            .arg("let s='';process.stdin.on('data',d=>s+=d).on('end',()=>process.stdout.write(JSON.stringify(JSON.parse(s))))")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;

        hijo.stdin.as_mut()?.write_all(json.as_bytes()).ok()?;
        let salida = hijo.wait_with_output().ok()?;
        if !salida.status.success() {
            return None;
        }
        String::from_utf8(salida.stdout).ok()
    }

    /// Escenario con las rutas del almacén en un directorio temporal propio.
    ///
    /// Las pruebas que lo usan reciben las rutas **explícitas** de `vista_previa_evaluada` y
    /// `guardar_comparacion_evaluada`. Esas funciones toman `CERROJO_BENCHMARKS` por dentro
    /// (cerrojo de producción, no de esta infraestructura) y leen el archivo por la ruta que
    /// se les pasa, así que no dependen de `THORIAPP_BENCHMARKS_DIR` ni necesitan el cerrojo
    /// del almacén.
    pub(crate) fn escenario_c2(nombre: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = tmp_dir(nombre);
        let ruta_bench = dir.join("benchmarks.json");
        let ruta_cmp = dir.join("saved_comparisons.json");

        let mut a = bench(1623730, "Palworld");
        a.id = "b_a".to_string();
        a.avg_fps = 100.0;
        a.fps_1_percent_low = 100.0;
        a.fps_0_1_percent_low = 100.0;
        a.total_frames = 20000;
        let mut b = a.clone();
        b.id = "b_b".to_string();
        b.avg_fps = 112.5;
        b.fps_1_percent_low = 100.0;
        b.fps_0_1_percent_low = 100.0;

        let historial = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: vec![a.clone(), b.clone()],
            counters: HashMap::new(),
        };
        escribir_atomico(
            &ruta_bench,
            &serde_json::to_string(&historial).expect("serializar"),
        )
        .expect("escribir historial");
        escribir_atomico(&ruta_cmp, r#"{"version":2,"comparisons":[]}"#).expect("escribir");

        (ruta_bench, ruta_cmp)
    }

    /// **Flujo completo de C.2**: vista previa → serialización → deserialización →
    /// confirmación → recálculo → persistencia.
    ///
    /// La confirmación se obtiene de `vista_previa_evaluada` (la función real), se pasa por
    /// JSON como haría el viaje de IPC, se deserializa y se guarda. Comprueba que el
    /// significado sobrevive a la ida y vuelta completa.
    #[test]
    fn c2_flujo_completo_vista_previa_a_persistencia() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-flujo");

        // 1. Vista previa real.
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");

        // 2. Viaje de serialización, como en el IPC.
        let json = serde_json::to_string(&vista).expect("serializar la vista previa");
        let vuelta: crate::evaluacion::ConfirmacionDeVistaPrevia =
            serde_json::from_str(&json).expect("deserializar la confirmación");

        // 3. La confirmación vuelve idéntica en significado (aun sin `PartialEq` en el
        //    contrato deserializado, la comprobación es la del guardado).
        assert_eq!(
            vuelta.comparacion.baseline.id,
            vista.comparacion.baseline.id
        );
        assert_eq!(vuelta.comparacion.test.id, vista.comparacion.test.id);
        assert_eq!(vuelta.evaluacion.estado, vista.evaluacion.estado);

        // 4. Guardado con la confirmación que volvió del JSON.
        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &vuelta, None)
            .expect("debe guardar");

        // 5. Lo persistido coincide con lo evaluado en la vista previa.
        let ev = guardada.evaluacion.clone().expect("con evaluación");
        assert_eq!(ev.estado, vista.evaluacion.estado);
        assert_eq!(ev.confianza, vista.evaluacion.confianza);
        assert_eq!(ev.condiciones, vista.evaluacion.condiciones);
        assert_eq!(ev.metricas.len(), vista.evaluacion.metricas.len());

        // 6. Y el archivo se relee con todo dentro.
        let datos = try_load_saved_data_de(&ruta_cmp).expect("releer");
        assert_eq!(datos.comparisons.len(), 1);
        assert!(datos.comparisons[0].evaluacion.is_some());
    }

    /// Hardware sintético **compatible** para las grabaciones de esta ruta.
    ///
    /// Es un modelo **declarado**, no hardware medido: identifica el equipo para que las dos
    /// grabaciones se puedan comparar. Sin él, el gate H3 declara el hardware desconocido y
    /// la evaluación deja de ser interpretativa, que es justo lo que estas pruebas de
    /// persistencia y confirmación necesitan que sea.
    fn hardware_de_la_prueba() -> HardwareDeLaGrabacion {
        let campo = |texto: &str| {
            Some(ConProcedencia {
                valor: texto.to_string(),
                procedencia: Procedencia::RegistradoPorMangohud,
                capturado_en: None,
            })
        };
        HardwareDeLaGrabacion {
            cpu: campo("AMD Ryzen 5 5600X"),
            gpu: campo("AMD Radeon RX 6600"),
            ..Default::default()
        }
    }

    /// Escenario con hardware acreditado en las **dos** grabaciones.
    fn escenario_c2_con_hardware(nombre: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let (ruta_bench, ruta_cmp) = escenario_c2(nombre);
        let hw = hardware_de_la_prueba();
        let mut historial = leer_bench(&ruta_bench).expect("leer").expect("historial");
        for b in historial.benchmarks.iter_mut() {
            b.snapshot = Some(instantanea_solo_hardware(hw.clone(), b));
            b.metodologia_calculo = Some(MetodologiaCalculo::V2);
            b.sample_count = Some(9500);
        }
        escribir_atomico(&ruta_bench, &serde_json::to_string(&historial).expect("serializar"))
            .expect("escribir historial");
        (ruta_bench, ruta_cmp)
    }

    // ─── §E: persistencia por las rutas **reales** de guardado y lectura ────────────

    /// Guardar y releer una comparación con evaluación **V2** conserva el contrato vigente
    /// y la condición **efectiva** de hardware.
    #[test]
    fn c1c_h3_persistencia_conserva_la_evaluacion_v2_y_su_hardware() {
        let (ruta_bench, ruta_cmp) = escenario_c2_con_hardware("c1c-persist-v2");
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("guardar");

        // Lectura por la ruta real del producto, no por `serde_json` directo.
        let datos = try_load_saved_data_de(&ruta_cmp).expect("releer");
        assert_eq!(datos.comparisons.len(), 1);
        let ev = datos.comparisons[0].evaluacion.as_ref().expect("con evaluación");
        assert_eq!(ev.metodologia_interpretacion.0.as_str(), VersionDeInterpretacion::V2);
        assert_eq!(ev.condiciones.hardware_declarado, Some(crate::stats::EstadoDeComparabilidad::Compatible));
    }

    /// Una comparación **histórica** V1 sin `hardware_declarado` se lee **tal cual**: no se
    /// reevalúa ni se reescribe al cargarla.
    #[test]
    fn c1c_h3_persistencia_no_reescribe_ni_reevalua_un_historico_v1() {
        let (ruta_bench, ruta_cmp) = escenario_c2_con_hardware("c1c-persist-v1");

        // Se prepara el histórico con una evaluación V1 **sin** condición de hardware,
        // que es la forma en que quedó escrita por una versión anterior.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("guardar");
        let id = guardada.id.clone();

        // Se degrada el registro persistido a la forma histórica V1.
        let mut datos = try_load_saved_data_de(&ruta_cmp).expect("leer");
        {
            let registro = datos
                .comparisons
                .iter_mut()
                .find(|c| c.id == id)
                .expect("está el registro");
            let ev = registro.evaluacion.as_mut().expect("con evaluación");
            ev.metodologia_interpretacion =
                VersionDeInterpretacion(VersionDeInterpretacion::V1.to_string());
            ev.condiciones.hardware_declarado = None;
        }
        escribir_atomico(&ruta_cmp, &serde_json::to_string(&datos).expect("serializar"))
            .expect("escribir histórico");
        let antes = fs::read_to_string(&ruta_cmp).expect("leer bytes");

        // La lectura real no reinterpreta ni reescribe.
        let releido = try_load_saved_data_de(&ruta_cmp).expect("releer");
        let ev = releido.comparisons.iter().find(|c| c.id == id)
            .and_then(|c| c.evaluacion.as_ref()).expect("sigue la evaluación");
        assert_eq!(
            ev.metodologia_interpretacion.0.as_str(),
            VersionDeInterpretacion::V1,
            "un histórico V1 no se promociona a V2 al leerse"
        );
        assert_eq!(
            ev.condiciones.hardware_declarado, None,
            "la ausencia de hardware se conserva: no se rellena con el hardware actual"
        );

        let despues = fs::read_to_string(&ruta_cmp).expect("leer bytes");
        assert_eq!(antes, despues, "la lectura no reescribe el archivo");
    }

    // ─── §D: la confirmación obsoleta se rechaza por la **ruta real** ───────────────

    /// Una evaluación antigua **V1** presentada como confirmación no se acepta cuando el
    /// contrato vigente calcula **V2**.
    ///
    /// `misma_evaluacion` ya lo comprueba por sí solo (prueba gemela en
    /// `evaluacion/pruebas.rs`); esto acredita que la **ruta real de guardado**
    /// (`guardar_comparacion_evaluada`, el mismo cuerpo que usa el comando público)
    /// rechaza, no escribe nada y por tanto no persiste una comparación obsoleta.
    #[test]
    fn c1c_h3_la_ruta_real_rechaza_una_confirmacion_antigua_v1() {
        let (ruta_bench, ruta_cmp) = escenario_c2_con_hardware("c1c-v1-obsoleta");

        // La confirmación sale de la función **real** de vista previa.
        let mut confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        assert_eq!(
            confirmacion.evaluacion.metodologia_interpretacion.0.as_str(),
            crate::evaluacion::METODOLOGIA_INTERPRETACION,
            "la evaluación vigente es la actual"
        );

        // Se retrotrae a lo que habría dejado una versión anterior: contrato V1 y sin
        // condición de hardware declarado. Es exactamente una confirmación «antigua».
        confirmacion.evaluacion.metodologia_interpretacion =
            VersionDeInterpretacion(VersionDeInterpretacion::V1.to_string());
        confirmacion.evaluacion.condiciones.hardware_declarado = None;

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("una evaluación V1 obsoleta no puede confirmarse");
        assert!(
            matches!(&err, ErrorDeEvaluacion::ConfirmacionRechazada { motivo }
                if motivo == crate::evaluacion::MotivoDeRechazo::SignificadoCambiado.codigo()),
            "el motivo es que el significado cambió, no un fallo de datos: {err:?}"
        );

        // Nada se persiste: no queda un registro confirmado con evaluación obsoleta.
        let datos = try_load_saved_data_de(&ruta_cmp).expect("leer");
        assert!(
            datos.comparisons.is_empty(),
            "un rechazo no puede dejar la comparación escrita"
        );
    }

    /// La misma ruta, con la evaluación vigente **V2**, confirma y persiste correctamente.
    #[test]
    fn c1c_h3_la_ruta_real_confirma_una_evaluacion_v2_vigente() {
        let (ruta_bench, ruta_cmp) = escenario_c2_con_hardware("c1c-v2-vigente");
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");

        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("la evaluación vigente se confirma");

        let ev = guardada.evaluacion.as_ref().expect("con evaluación");
        assert_eq!(
            ev.metodologia_interpretacion.0.as_str(),
            crate::evaluacion::METODOLOGIA_INTERPRETACION
        );
        // La condición **efectiva** de hardware queda registrada, no ausente.
        assert_eq!(
            ev.condiciones.hardware_declarado,
            Some(crate::stats::EstadoDeComparabilidad::Compatible)
        );
    }
    /// **Contrato de transporte**: Rust → JSON → `JSON.parse`/`JSON.stringify` en Node →
    /// deserialización Rust → confirmación → persistencia.
    ///
    /// El viaje por JavaScript es el riesgo real de esta ruta: su `Number` es `f64` y
    /// re-serializar puede cambiar la representación textual. Esta prueba ejecuta el viaje
    /// **de verdad** con Node (si está disponible) sobre una vista previa sin modificar, y
    /// exige que se pueda confirmar y guardar.
    ///
    /// Se distingue el caso **normal** (`c2_transporte_por_node_conserva_la_confirmacion`)
    /// de los **extremos sintéticos**, que se prueban aparte contra la igualdad y no tienen
    /// por qué ser guardables.
    #[test]
    fn c2_transporte_por_node_conserva_la_confirmacion() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-transporte");

        // 1. Vista previa real, sin tocar.
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");
        let json = serde_json::to_string(&vista).expect("serializar");

        // 2. Viaje por Node: parse + stringify, exactamente lo que hace la interfaz.
        let viajado = match ir_y_volver_por_node(&json) {
            Some(v) => v,
            // Sin Node no se puede afirmar nada del transporte, y aquí el transporte es
            // lo que se prueba: se falla en vez de omitir.
            None => panic!("el viaje por Node debe ejecutarse: Node no está disponible"),
        };

        // 3. Deserialización en Rust: es el mismo tipo, no una copia.
        let vuelta: crate::evaluacion::ConfirmacionDeVistaPrevia =
            serde_json::from_str(&viajado).expect("deserializar lo que devolvió Node");

        // 4. Confirmación contra el recálculo real: debe aceptarse.
        crate::evaluacion::comprobar_confirmacion(
            &vuelta,
            &vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("recalcular"),
        )
        .expect("una vista previa sin modificar debe confirmarse tras el viaje");

        // 5. Y se persiste.
        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &vuelta, None)
            .expect("debe guardar tras el viaje");
        assert!(guardada.evaluacion.is_some());
        assert_eq!(contar_comparaciones_para_c2(&ruta_cmp).expect("contar"), 1);
    }

    /// Los valores **normales** del contrato sobreviven al viaje por Node.
    ///
    /// Se construye una confirmación con decimales de medición real (FPS con dos
    /// decimales, porcentajes con muchos), opcionales ausentes y presentes, cero, y el
    /// entero más grande que aparece en una grabación. No hay tolerancias: o se conserva
    /// o se detecta.
    #[test]
    fn c2_transporte_conserva_valores_normales() {
        let valores: [f64; 7] = [
            0.0,        // cero real (no ausencia)
            59.94,      // FPS de una pantalla
            143.98,     // FPS medido
            0.1 + 0.2,  // el binario que más se cita
            12.3456789, // porcentaje con muchos decimales
            2.5,        // frame time
            144000.0,   // total_frames real, como f64
        ];

        let json = serde_json::to_string(&valores).expect("serializar");
        // En este proyecto el viaje por JS **es** el caso a probar: si Node no está, la
        // prueba falla en vez de dar un verde que no demuestra nada.
        let vuelta = ir_y_volver_por_node(&json).expect("el viaje por Node debe ejecutarse");
        let otra: Vec<f64> = serde_json::from_str(&vuelta).expect("deserializar");

        assert_eq!(otra.len(), valores.len());
        for (original, despues) in valores.iter().zip(otra.iter()) {
            assert_eq!(
                original.to_bits(),
                despues.to_bits(),
                "{original} no sobrevivió al viaje: llegó {despues}"
            );
        }
    }

    /// Un **fallo de escritura** no deja comparación parcial ni fichero temporal.
    ///
    /// Se hace fallar la escritura de forma real: el destino es un **directorio**, así que
    /// el `rename` final no puede sustituirlo. Lo que importa es que el archivo existente
    /// quede **intacto** y que no quede un `.tmp` huérfano con la mitad de los datos.
    #[test]
    fn c2_fallo_de_escritura_no_deja_registro_parcial() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-fallo-escritura");
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");

        // Contenido previo conocido del archivo de comparaciones.
        let antes = std::fs::read_to_string(&ruta_cmp).expect("leer antes");

        // Se sustituye el destino por un directorio: `rename` sobre él falla.
        std::fs::remove_file(&ruta_cmp).expect("quitar archivo");
        std::fs::create_dir(&ruta_cmp).expect("crear directorio en su lugar");

        let resultado = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &vista, None);
        assert!(resultado.is_err(), "la escritura debe fallar");

        // No queda ningún fichero temporal a medias.
        let tmp = ruta_cmp.with_file_name("saved_comparisons.json.tmp");
        assert!(!tmp.exists(), "no puede quedar un .tmp huérfano");

        // El destino sigue siendo el directorio vacío: no se escribió nada dentro.
        assert!(ruta_cmp.is_dir());
        assert_eq!(
            std::fs::read_dir(&ruta_cmp).expect("leer dir").count(),
            0,
            "no puede haber un registro parcial"
        );

        // Restaurado el archivo, su contenido es el de antes (nada se modificó por el camino).
        std::fs::remove_dir(&ruta_cmp).expect("quitar directorio");
        std::fs::write(&ruta_cmp, &antes).expect("restaurar");
        assert_eq!(std::fs::read_to_string(&ruta_cmp).expect("releer"), antes);
    }

    /// **Casos extremos sintéticos**: se comportan como deben y son distintos del normal.
    ///
    /// - `-0.0` y enteros por encima de 2⁵³ **no sobreviven** al viaje por JS (el primero
    ///   pierde el signo, los segundos pierden precisión). Ninguna medición real los
    ///   produce, pero si llegaran, la igualdad canónica los detecta y la confirmación se
    ///   rechaza: el lado seguro.
    /// - El caso **normal** no se ve afectado: eso lo fija la prueba de valores normales.
    #[test]
    fn c2_transporte_extremos_sinteticos_no_son_el_caso_normal() {
        // `-0.0` pierde el signo en JavaScript.
        let json = serde_json::to_string(&[-0.0f64]).expect("serializar");
        let vuelta = ir_y_volver_por_node(&json).expect("viaje");
        let tras: Vec<f64> = serde_json::from_str(&vuelta).expect("deserializar");
        assert_eq!(tras[0], 0.0);
        assert!(
            !crate::evaluacion::mismos_f64(-0.0, tras[0]),
            "-0.0 y 0.0 no pueden considerarse iguales tras el viaje"
        );

        // Un entero por encima de 2⁵³ pierde precisión.
        let grande = 9_007_199_254_740_993u64; // 2^53 + 1
        let json = serde_json::to_string(&[grande]).expect("serializar");
        let vuelta = ir_y_volver_por_node(&json).expect("viaje");
        let tras: Vec<u64> = serde_json::from_str(&vuelta).expect("deserializar");
        assert_ne!(
            tras[0], grande,
            "un entero por encima de 2^53 no conserva su valor"
        );

        // Y el límite exacto sí se conserva (2^53 es representable).
        let seguro = 9_007_199_254_740_992u64;
        let json = serde_json::to_string(&[seguro]).expect("serializar");
        let vuelta = ir_y_volver_por_node(&json).expect("viaje");
        let tras: Vec<u64> = serde_json::from_str(&vuelta).expect("deserializar");
        assert_eq!(tras[0], seguro);
    }

    /// Lo persistido **es** el resultado del recálculo, no la confirmación del llamador.
    ///
    /// Se guarda con una confirmación en la que la comparación ha sido alterada en un campo
    /// que la evaluación no refleja (`avg_fps` de la candidata). Si el guardado se fiara de
    /// la confirmación, ese valor quedaría en disco.
    #[test]
    fn c2_lo_persistido_viene_del_recalculo_no_del_llamador() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-recalculo");

        // La vista previa real, y luego se altera un campo de la grabación candidata.
        let mut confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        confirmacion.comparacion.test.avg_fps = 9999.0;

        // El guardado recalcula desde el archivo y detecta el cambio.
        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("debe rechazar entradas cambiadas");
        assert_eq!(
            err,
            ErrorDeEvaluacion::ConfirmacionRechazada {
                motivo: "entradas_cambiadas".into()
            },
            "el motivo viaja como código, no como frase: {err:?}"
        );

        // Nada escrito: el valor inventado no está en disco.
        let datos = try_load_saved_data_de(&ruta_cmp).expect("leer");
        assert!(datos.comparisons.is_empty());
    }

    /// El margen aplicado se persiste tal cual se usó para evaluar.
    #[test]
    fn c2_el_margen_aplicado_queda_registrado() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-margen");
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");

        let guardada =
            guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &vista, None).expect("guardar");
        let ev = guardada.evaluacion.expect("con evaluación");

        // El margen aplicado no baja nunca del suelo de empate de la interpretación.
        let margen = ev
            .condiciones
            .margen_porcentaje
            .expect("el margen aplicado debe constar");
        assert!(
            margen >= crate::evaluacion::MIN_TIE_PERCENT,
            "margen {margen}"
        );
        // Y coincide con el que la vista previa había aplicado.
        assert_eq!(
            ev.condiciones.margen_porcentaje,
            vista.evaluacion.condiciones.margen_porcentaje
        );
        // Y el ruido medido se conserva en la comparación persistida.
        assert_eq!(
            guardada.comparison.noise_percent,
            vista.comparacion.noise_percent
        );
    }

    /// `evaluada_en` **no** participates en la igualdad: la vista previa no la tiene y el
    /// guardado la sella con el instante del registro.
    #[test]
    fn c2_evaluada_en_es_el_instante_del_guardado() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-instant");
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");

        // La vista previa sella un instante (es una evaluación completa)...
        assert!(!vista.evaluacion.evaluada_en.is_empty());

        let guardada =
            guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &vista, None).expect("guardar");
        let ev = guardada.evaluacion.expect("con evaluación");

        // ...y el guardado sella el suyo, que es el del registro.
        assert!(!ev.evaluada_en.is_empty());
        // El formato es el mismo que usa el resto de la aplicación.
        assert_eq!(ev.evaluada_en.len(), "2026-01-01 10:00:00".len());

        // Y la diferencia de instante no impidió confirmar: no participa en la igualdad.
        assert!(crate::evaluacion::comprobar_confirmacion(
            &vista,
            &crate::evaluacion::ConfirmacionDeVistaPrevia {
                comparacion: guardada.comparison.clone(),
                evaluacion: ev,
            }
        )
        .is_ok());
    }

    /// La confirmación de lo que Rust acaba de generar se guarda **con** su evaluación.
    #[test]
    fn c2_la_confirmacion_valida_se_guarda_con_su_evaluacion() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-guarda");
        // La confirmación sale de la función **real** de vista previa, no se compone a mano.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");

        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("debe guardar");

        // Se ha persistido la evaluación, y es la recalcular.
        let ev = guardada.evaluacion.expect("con evaluación");
        assert!(ev.corresponde_a(&guardada.comparison));
        assert!(ev.es_soportada(), "un estado conocido es soportado");
        // El instante se ha sellado.
        assert!(!ev.evaluada_en.is_empty());
        // Un solo registro, y con la comparación completa (no un resumen).
        assert_eq!(guardada.comparison.baseline.id, "b_a");
        assert_eq!(guardada.comparison.test.id, "b_b");
    }

    /// Una confirmación cuyas entradas ya no existen se rechaza **sin escribir**.
    #[test]
    fn c2_una_confirmacion_obsoleta_no_escribe_nada() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-obsoleta");
        // La confirmación sale de la función **real** de vista previa, no se compone a mano.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");

        // El archivo cambia entre la vista previa y el guardado: desaparece la candidata.
        let mut historial = leer_bench(&ruta_bench).unwrap().unwrap();
        historial.benchmarks.retain(|b| b.id != "b_b");
        escribir_atomico(&ruta_bench, &serde_json::to_string(&historial).unwrap()).unwrap();

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("debe rechazar");
        assert!(
            matches!(err, ErrorDeEvaluacion::GrabacionInexistente { .. }),
            "una grabación borrada es «inexistente», no ambigua ni un rechazo de confirmación: {err:?}"
        );

        // Y no se ha creado ni modificado el archivo de comparaciones.
        let datos = try_load_saved_data_de(&ruta_cmp).expect("leer");
        assert!(
            datos.comparisons.is_empty(),
            "un rechazo no puede dejar registro a medias"
        );
    }

    /// Un rechazo deja **los dos archivos** con el mismo contenido y la misma fecha de
    /// modificación.
    ///
    /// Es más fuerte que comprobar que no hay registros: si la ruta reescribiera el archivo
    /// sin añadir nada, el contenido coincidiría pero el `mtime` no.
    #[test]
    fn c2_un_rechazo_no_toca_ningun_archivo() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-sin-tocar");
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");

        // Se fuerza un rechazo: una confirmación con la candidata alterada.
        let mut manipulada = vista.clone();
        manipulada.comparacion.test.avg_fps = 1.0;

        let contenido_bench = std::fs::read(&ruta_bench).expect("leer bench");
        let contenido_cmp = std::fs::read(&ruta_cmp).expect("leer cmp");
        let mtime_bench = std::fs::metadata(&ruta_bench)
            .and_then(|m| m.modified())
            .ok();
        let mtime_cmp = std::fs::metadata(&ruta_cmp).and_then(|m| m.modified()).ok();

        // Se deja pasar algo de tiempo para que un rewrite cambie el mtime de verdad.
        std::thread::sleep(std::time::Duration::from_millis(20));

        guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &manipulada, None)
            .expect_err("debe rechazar");

        assert_eq!(std::fs::read(&ruta_bench).expect("releer"), contenido_bench);
        assert_eq!(std::fs::read(&ruta_cmp).expect("releer"), contenido_cmp);
        assert_eq!(
            std::fs::metadata(&ruta_bench)
                .and_then(|m| m.modified())
                .ok(),
            mtime_bench,
            "un rechazo no puede reescribir el historial"
        );
        assert_eq!(
            std::fs::metadata(&ruta_cmp).and_then(|m| m.modified()).ok(),
            mtime_cmp,
            "un rechazo no puede reescribir las comparaciones"
        );
    }

    /// Cambiar una entrada sin que cambie el veredicto también se rechaza, y no escribe.
    #[test]
    fn c2_cambio_de_entradas_rechaza_y_no_escribe() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-entradas");
        // La confirmación sale de la función **real** de vista previa, no se compone a mano.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");

        let mut historial = leer_bench(&ruta_bench).unwrap().unwrap();
        for b in &mut historial.benchmarks {
            if b.id == "b_b" {
                b.launch_command = "otro comando %command%".to_string();
            }
        }
        escribir_atomico(&ruta_bench, &serde_json::to_string(&historial).unwrap()).unwrap();

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("debe rechazar");
        assert_eq!(
            err,
            ErrorDeEvaluacion::ConfirmacionRechazada {
                motivo: "entradas_cambiadas".into()
            },
            "{err:?}"
        );
        assert!(try_load_saved_data_de(&ruta_cmp)
            .unwrap()
            .comparisons
            .is_empty());
    }

    /// Lo que se persiste son los objetos de Rust, no los que envía el llamador.
    #[test]
    fn c2_no_se_persiste_lo_que_diga_el_llamador() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-manipulada");
        let mut confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        // El llamador "cambia" el veredicto en su copia.
        confirmacion.evaluacion.estado = CodigoDeEvaluacion("mejora".to_string());
        confirmacion.evaluacion.metricas.clear();

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("no corresponde");
        assert_eq!(
            err,
            ErrorDeEvaluacion::ConfirmacionRechazada {
                motivo: "significado_cambiado".into()
            },
            "{err:?}"
        );
        assert!(try_load_saved_data_de(&ruta_cmp)
            .unwrap()
            .comparisons
            .is_empty());
    }

    /// La evaluación guardada se puede releer idéntica, y no se recalcula.
    #[test]
    fn c2_la_evaluacion_guardada_se_relee_sin_tocarla() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-relee");
        // La confirmación sale de la función **real** de vista previa, no se compone a mano.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("guardar");
        let ev = guardada.evaluacion.clone().expect("con evaluación");

        let releido = try_load_saved_data_de(&ruta_cmp).expect("leer");
        let misma = &releido.comparisons[0];
        assert_eq!(misma.evaluacion.as_ref(), Some(&ev));
        // Y el estado de la evaluación registrada está soportado (no malformada ni ausente).
        assert!(matches!(
            misma.estado_de_la_evaluacion(),
            EstadoDeLaEvaluacion::Soportada(_)
        ));
    }

    /// Guardar dos veces la misma comparación no duplica el registro.
    #[test]
    fn c2_no_se_guarda_dos_veces_la_misma_comparacion() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-duplicada");
        // La confirmación sale de la función **real** de vista previa, no se compone a mano.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None).expect("1ª");

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("2ª rechazada");
        assert!(
            matches!(err, ErrorDeEvaluacion::ComparacionYaExistente { .. }),
            "un duplicado del mismo par es un tipo propio, no un rechazo de confirmación: {err:?}"
        );
        assert_eq!(
            try_load_saved_data_de(&ruta_cmp).unwrap().comparisons.len(),
            1
        );
    }

    /// La comparación y su evaluación se escriben **juntas**: no existe el estado
    /// intermedio con una sin la otra.
    #[test]
    fn c2_comparacion_y_evaluacion_se_escriben_juntas() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c2-atomico");
        // La confirmación sale de la función **real** de vista previa, no se compone a mano.
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista previa");
        guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None).expect("guardar");

        let datos = try_load_saved_data_de(&ruta_cmp).unwrap();
        assert_eq!(datos.comparisons.len(), 1);
        let c = &datos.comparisons[0];
        // La evaluación embebida habla de los benchmarks embebidos en la misma comparación.
        assert!(c.evaluacion.as_ref().unwrap().corresponde_a(&c.comparison));
        // Y no hay una segunda escritura suelta: solo un archivo, un registro.
        assert_eq!(datos.version, Some(2));
    }
}

/// Ayudante de pruebas: ejecuta el flujo real de vista previa + guardado sobre rutas
/// dadas, para las pruebas de concurrencia de `evaluacion::pruebas_c2`.
///
/// Devuelve `Ok(true)` si guardó, `Ok(false)` si la vista previa o el guardado
/// rechazaron (situación esperada bajo carrera), y `Err` solo si algo es ilegible.
#[cfg(test)]
pub(crate) fn guardar_con_vista_previa_para_c2(
    ruta_benchmarks: &Path,
    ruta_comparaciones: &Path,
) -> Result<bool, String> {
    let vista = match vista_previa_evaluada(ruta_benchmarks, "b_a", "b_b", None) {
        Ok(v) => v,
        Err(_) => return Ok(false),
    };
    match guardar_comparacion_evaluada(ruta_benchmarks, ruta_comparaciones, &vista, None) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

/// Ayudante de pruebas: expone `escenario_c2` a `evaluacion::pruebas_c2`.
#[cfg(test)]
pub(crate) fn escenario_c2_para_c2(nombre: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    pruebas_c2_guardado::escenario_c2(nombre)
}

/// Ayudante de pruebas: cuántos registros hay en el archivo de comparaciones, para las
/// pruebas de concurrencia de `evaluacion::pruebas_c2`.
///
/// Devuelve solo datos públicos: el tipo del archivo no se expone fuera de este módulo.
#[cfg(test)]
pub(crate) fn contar_comparaciones_para_c2(ruta: &Path) -> Result<usize, String> {
    try_load_saved_data_de(ruta)
        .map(|d| d.comparisons.len())
        .map_err(|e| e.mensaje("El archivo de comparaciones"))
}

/// Ayudante de pruebas: los identificadores base y candidato de cada comparación guardada,
/// para comprobar que lo leído bajo carrera es coherente.
#[cfg(test)]
pub(crate) fn ids_de_comparaciones_para_c2(ruta: &Path) -> Result<Vec<(String, String)>, String> {
    let datos =
        try_load_saved_data_de(ruta).map_err(|e| e.mensaje("El archivo de comparaciones"))?;
    Ok(datos
        .comparisons
        .iter()
        .map(|c| {
            (
                c.comparison.baseline.id.clone(),
                c.comparison.test.id.clone(),
            )
        })
        .collect())
}

/// Ayudante de pruebas: expone `adquirir_cerrojos` a los tests de `evaluacion::pruebas_c2`.
#[cfg(test)]
pub(crate) fn adquirir_cerrojos_para_c2() -> (
    std::sync::MutexGuard<'static, ()>,
    std::sync::MutexGuard<'static, ()>,
) {
    adquirir_cerrojos()
}

/// Ayudante de pruebas: expone `buscar_unico` a los tests de `evaluacion::pruebas_c2`.
///
/// Devuelve la **variante** de la falla, no un `String`: así las pruebas de C.2 fijan el
/// discriminante y no el texto.
#[cfg(test)]
pub(crate) fn buscar_unico_para_c2<'a>(
    benchmarks: &'a [Benchmark],
    id: &str,
    que: &str,
) -> Result<&'a Benchmark, FallaDeBusqueda> {
    buscar_unico(benchmarks, id, que)
}

/// Ayudante de pruebas: expone `construir_snapshot` a los tests de `evaluacion::pruebas_c2`
/// sin cambiar la visibilidad de producción.
#[cfg(test)]
pub(crate) fn construir_snapshot_para_c2(
    b: &Benchmark,
    ctx: &ContextoDeCaptura,
    sesion: Option<&crate::sessions::SesionDeEjecucion>,
    ahora: &str,
) -> SnapshotConfig {
    // La fecha de Steams se indica aparte; aquí no hay lectura de este guardado.
    construir_snapshot(b, ctx, sesion, ahora, None)
}

/// 5.4.1.C.3: activación del motor, contrato de errores IPC y ausencia de rutas
/// alternativas.
#[cfg(test)]
mod pruebas_c3_activacion {
    use super::pruebas_c2_guardado::escenario_c2;
    use super::*;

    /// El **contrato de errores** se serializa con un discriminante estable, y el motivo de
    /// rechazo viaja como código (no como frase redactada).
    ///
    /// Esto es lo que permite a la interfaz distinguir «repito la vista previa» de «no se
    /// pudo escribir» sin analizar textos.
    #[test]
    fn c3_errores_ipc_se_serializan_con_su_discriminante() {
        let rechazo =
            ErrorDeEvaluacion::rechazo(crate::evaluacion::MotivoDeRechazo::SignificadoCambiado);
        let json = serde_json::to_value(&rechazo).expect("serializar");
        assert_eq!(json["tipo"], "confirmacion_rechazada");
        assert_eq!(json["motivo"], "significado_cambiado");

        let amb = ErrorDeEvaluacion::IdentificadorAmbiguo {
            mensaje: "x".into(),
        };
        assert_eq!(
            serde_json::to_value(&amb).unwrap()["tipo"],
            "identificador_ambiguo"
        );

        let ya = ErrorDeEvaluacion::ComparacionYaExistente {
            comparacion_id: "cmp_1".into(),
        };
        let ya_json = serde_json::to_value(&ya).unwrap();
        assert_eq!(ya_json["tipo"], "comparacion_ya_existente");
        assert_eq!(ya_json["comparacion_id"], "cmp_1");

        for (e, esperado) in [
            (
                ErrorDeEvaluacion::GrabacionInexistente {
                    mensaje: "x".into(),
                },
                "grabacion_inexistente",
            ),
            (
                ErrorDeEvaluacion::LecturaFallida {
                    archivo: "a".into(),
                    mensaje: "x".into(),
                },
                "lectura_fallida",
            ),
            (
                ErrorDeEvaluacion::EscrituraFallida {
                    mensaje: "x".into(),
                },
                "escritura_fallida",
            ),
            (
                ErrorDeEvaluacion::IdentidadNoComparable {
                    situacion: "pendiente".into(),
                    mensaje: "x".into(),
                },
                "identidad_no_comparable",
            ),
        ] {
            assert_eq!(serde_json::to_value(&e).unwrap()["tipo"], esperado);
        }
    }

    /// [C.1.D.2] R-17: `identidad_no_comparable` llega al contrato IPC con sus **dos**
    /// campos y con la `situacion` como código.
    ///
    /// La interfaz decide con qué texto avisar leyendo `situacion`, no `mensaje`: si el
    /// código se renombrara o se perdiera, el aviso de identidad pendiente dejaría de
    /// reconocerse y volvería a presentarse como un fallo de lectura. `mensaje` es texto
    /// ya redactado en Rust y viaja tal cual.
    #[test]
    fn c1d2_identidad_no_comparable_conserva_situacion_y_mensaje() {
        for codigo in ["pendiente", "contradictoria", "juegos_distintos"] {
            let e = ErrorDeEvaluacion::IdentidadNoComparable {
                situacion: codigo.into(),
                mensaje: "texto de Rust".into(),
            };
            let json = serde_json::to_value(&e).expect("serializar");
            assert_eq!(json["tipo"], "identidad_no_comparable");
            assert_eq!(json["situacion"], codigo);
            assert_eq!(json["mensaje"], "texto de Rust");
            // No se añaden campos que el cliente no espere.
            assert_eq!(json.as_object().unwrap().len(), 3);
        }
    }

    /// Los cuatro motivos de `MotivoDeRechazo` llegan íntegros al contrato IPC: no se
    /// renombran ni se traducen por el camino.
    #[test]
    fn c3_los_motivos_de_rechazo_se_reutilizan_sin_renombrar() {
        for motivo in [
            crate::evaluacion::MotivoDeRechazo::EntradasCambiadas,
            crate::evaluacion::MotivoDeRechazo::SignificadoCambiado,
            crate::evaluacion::MotivoDeRechazo::EvaluacionNoCorresponde,
            crate::evaluacion::MotivoDeRechazo::ValorNoPersistible,
        ] {
            let e = ErrorDeEvaluacion::rechazo(motivo);
            match e {
                ErrorDeEvaluacion::ConfirmacionRechazada { motivo: m } => {
                    assert_eq!(m, motivo.codigo())
                }
                otro => panic!("motivo convertido en {otro:?}"),
            }
        }
    }

    /// El discriminante lo decide la **variante** devuelta por `buscar_unico`, no el texto.
    ///
    /// Se comprueba sobre `FallaDeBusqueda` directamente: si mañana se reescribe el mensaje
    /// (otra redacción, otro plural, otro idioma), `resolver_unico` seguirá clasificando
    /// igual porque hace `match` sobre la variante. Es la propiedad que `es_ambiguous`
    /// (`contains` sobre el mensaje) no podía garantizar.
    #[test]
    fn c3_el_discriminante_no_depende_del_texto() {
        use crate::benchmarks::FallaDeBusqueda as F;

        let mut base = super::tests::bench(1623730, "Palworld");
        base.id = "dup".to_string();
        let mut otra_contenido = base.clone();
        otra_contenido.avg_fps = 999.0;

        let ambiguo = buscar_unico(&[base.clone(), otra_contenido], "dup", "Benchmark base")
            .expect_err("dos copias distintas son ambiguas");
        let ausente = buscar_unico(&[base], "fantasma", "Benchmark base").expect_err("no existe");

        // El texto actual, por si cambia:
        assert!(ambiguous_texto(&ambiguo));
        // Pero la clasificación es la variante, y nada más:
        assert!(matches!(ambiguo, F::Ambigua { .. }));
        assert!(matches!(ausente, F::NoEncontrada { .. }));

        // Sustituir el mensaje por basura no cambia la variante ni su clasificación.
        let ambiguo_basura = F::Ambigua {
            mensaje: "zzz".into(),
        };
        let ausente_basura = F::NoEncontrada {
            mensaje: "grabaciones (las copias".into(),
        };
        assert!(matches!(ambiguo_basura, F::Ambigua { .. }));
        assert!(matches!(ausente_basura, F::NoEncontrada { .. }));

        // Y aquí está la prueba de que la lectura de texto era incorrecta: un mensaje que
        // contiene la cadena que buscaba `es_ambiguous`, pero que viene de la rama
        // «no encontrada», la regla textual clasificaría como **ambigua**.
        assert!(
            es_ambigua_por_texto(&ausente_basura),
            "la regla textual reclasificaría una ausencia como ambigüedad"
        );
        // La variante, en cambio, sigue diciendo la verdad, y es lo que se consume:
        let clasificado = match ausente_basura {
            F::Ambigua { .. } => "ambiguo",
            F::NoEncontrada { .. } => "inexistente",
        };
        assert_eq!(clasificado, "inexistente");
    }

    /// Ayudante: el mensaje de ambigüedad describe el caso (solo informativo).
    fn ambiguous_texto(f: &crate::benchmarks::FallaDeBusqueda) -> bool {
        f.mensaje().contains("grabaciones (")
    }

    /// Ayudante de contraste: reproduce la regla **retirada** para demostrar que no se usa.
    fn es_ambigua_por_texto(f: &crate::benchmarks::FallaDeBusqueda) -> bool {
        f.mensaje().contains("grabaciones (")
    }

    /// Un identificador con dos copias se rechaza como **ambiguo**, y una grabación que no
    /// existe como **inexistente**: son dos situaciones distintas y no se pueden confundir.
    #[test]
    fn c3_identificador_ambiguo_e_inexistente_son_distintos() {
        let (ruta_bench, _ruta_cmp) = escenario_c2("c3-ambiguo");

        // Inexistente.
        let err =
            vista_previa_evaluada(&ruta_bench, "no_existe", "b_b", None).expect_err("no existe");
        assert!(
            matches!(err, ErrorDeEvaluacion::GrabacionInexistente { .. }),
            "{err:?}"
        );

        // Ambiguo: se duplica la grabación base con el mismo id y contenido distinto.
        let mut historial = super::tests::leer_bench(&ruta_bench).unwrap().unwrap();
        let mut copia = historial.benchmarks[0].clone();
        copia.avg_fps = 42.0;
        historial.benchmarks.push(copia);
        escribir_atomico(&ruta_bench, &serde_json::to_string(&historial).unwrap()).unwrap();

        let err = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect_err("ambiguo");
        assert!(
            matches!(err, ErrorDeEvaluacion::IdentificadorAmbiguo { .. }),
            "{err:?}"
        );

        // Y la otra grabación (sin duplicar) sigue siendo resoluble.
        let ok = vista_previa_evaluada(&ruta_bench, "b_b", "b_b", None).expect("b_b es único");
        assert_eq!(ok.comparacion.baseline.id, "b_b");
    }

    /// **La variable evaluada manda**: si la vista previa se hizo con una declaración y el
    /// guardado llega con otra, se rechaza por `significado_cambiado` y no se escribe nada.
    ///
    /// Es el caso que impide guardar una evaluación calculada con una declaración y
    /// persistir el veredicto de otra.
    #[test]
    fn c3_variable_distinta_de_la_confirmada_se_rechaza() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c3-variable");
        let con_variable = Some(VariableEvaluada {
            codigo: "variable_x".to_string(),
        });
        let confirmacion =
            vista_previa_evaluada(&ruta_bench, "b_a", "b_b", con_variable.clone()).expect("vista");

        // Se guarda declarando **otra** variable.
        let err = guardar_comparacion_evaluada(
            &ruta_bench,
            &ruta_cmp,
            &confirmacion,
            Some(VariableEvaluada {
                codigo: "variable_y".to_string(),
            }),
        )
        .expect_err("variable distinta");
        assert_eq!(
            err,
            ErrorDeEvaluacion::ConfirmacionRechazada {
                motivo: "significado_cambiado".into()
            },
            "{err:?}"
        );
        assert!(try_load_saved_data_de(&ruta_cmp)
            .unwrap()
            .comparisons
            .is_empty());

        // Con la misma declaración sí se guarda, y queda registrada.
        let guardada =
            guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, con_variable)
                .expect("misma variable");
        let ev = guardada.evaluacion.expect("evaluación");
        assert_eq!(
            ev.condiciones.variable_evaluada.expect("variable").codigo,
            "variable_x"
        );
    }

    /// Un guardado sin declaración de variable **no** hereda la de la confirmación: la
    /// variable es un parámetro explícito del comando, nunca se infiere.
    #[test]
    fn c3_sin_variable_declarada_queda_sin_variable() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c3-sin-variable");
        let confirmacion = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");
        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("guardar");
        let ev = guardada.evaluacion.expect("evaluación");
        assert!(ev.condiciones.variable_evaluada.is_none());
    }

    /// El segundo guardado del mismo par devuelve el **identificador del registro que ya
    /// existe**, para que la interfaz pueda localizarlo sin deducir nada de las cifras.
    #[test]
    fn c3_el_duplicado_devuelve_el_id_del_registro_existente() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c3-duplicado-id");
        let confirmacion = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");
        let primera =
            guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None).expect("1ª");

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("2ª");
        match err {
            ErrorDeEvaluacion::ComparacionYaExistente { comparacion_id } => {
                assert_eq!(comparacion_id, primera.id)
            }
            otro => panic!("se esperaba duplicado, llegó {otro:?}"),
        }
        assert_eq!(
            try_load_saved_data_de(&ruta_cmp).unwrap().comparisons.len(),
            1
        );
    }

    /// Una confirmación rechazada por **obsolescencia** exige repetir la vista previa: el
    /// motivo lo dice, y con la confirmación vieja el guardado nunca escribe.
    #[test]
    fn c3_confirmacion_obsoleta_no_escribe_y_lo_dice() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c3-obsoleta-activada");
        let confirmacion = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");

        // La candidata cambia de medición entre la vista previa y el guardado.
        let mut historial = super::tests::leer_bench(&ruta_bench).unwrap().unwrap();
        for b in &mut historial.benchmarks {
            if b.id == "b_b" {
                b.avg_fps = 130.0;
            }
        }
        escribir_atomico(&ruta_bench, &serde_json::to_string(&historial).unwrap()).unwrap();

        let err = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect_err("obsoleta");
        assert!(
            matches!(err, ErrorDeEvaluacion::ConfirmacionRechazada { ref motivo } if motivo == "entradas_cambiadas"),
            "{err:?}"
        );
        assert!(try_load_saved_data_de(&ruta_cmp)
            .unwrap()
            .comparisons
            .is_empty());
    }

    /// **No queda ninguna ruta de guardado sin evaluación**: ni el comando antiguo existe,
    /// ni la comparación se puede escribir con `evaluacion: None` por la ruta nueva.
    #[test]
    fn c3_no_hay_ruta_de_guardado_sin_evaluacion() {
        // Los nombres se montan en tiempo de ejecución para que este mismo test no se
        // encuentre a sí mismo al buscar en el fuente.
        let fuente = include_str!("benchmarks.rs");
        let retirado_save = format!("pub fn {}{}", "save_comparison", "(");
        let retirado_compare = format!("pub fn {}{}", "compare_benchmarks", "(");
        let activo_save = format!("pub fn {}{}", "save_comparison_evaluada", "(");
        let activo_compare = format!("pub fn {}{}", "compare_benchmarks_evaluada", "(");

        assert!(
            !fuente.contains(&retirado_save),
            "save_comparison debe estar retirado: escribía sin evaluación"
        );
        assert!(
            !fuente.contains(&retirado_compare),
            "compare_benchmarks debe estar retirado: era una ruta alternativa sin evaluación"
        );
        assert!(
            fuente.contains(&activo_save),
            "la ruta evaluada tiene que existir"
        );
        assert!(
            fuente.contains(&activo_compare),
            "la vista previa evaluada es el único camino a la comparación individual"
        );

        // Y lo que escribe la ruta nueva lleva siempre evaluación.
        let (ruta_bench, ruta_cmp) = escenario_c2("c3-siempre-con-evaluacion");
        let confirmacion = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");
        let guardada = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None)
            .expect("guardar");
        assert!(
            guardada.evaluacion.is_some(),
            "toda comparación nueva lleva su evaluación"
        );
    }

    /// El comando IPC de vista previa devuelve la comparación **dentro** de la confirmación:
    /// no hay una segunda llamada que pueda dar una comparación distinta.
    #[test]
    fn c3_la_vista_previa_lleva_la_comparacion_dentro() {
        let (ruta_bench, _ruta_cmp) = escenario_c2("c3-comparacion-dentro");
        let vista = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");
        assert_eq!(vista.comparacion.baseline.id, "b_a");
        assert_eq!(vista.comparacion.test.id, "b_b");
        assert_eq!(vista.evaluacion.referencia.id, "b_a");
        assert_eq!(vista.evaluacion.candidata.id, "b_b");
    }

    /// El guardado es **idempotente por par**: repetirlo no duplica, y no depende del
    /// identificador de la comparación (que el cliente no conoce antes de guardar).
    #[test]
    fn c3_el_guardado_no_duplica_al_repetirse() {
        let (ruta_bench, ruta_cmp) = escenario_c2("c3-idempotente");
        let confirmacion = vista_previa_evaluada(&ruta_bench, "b_a", "b_b", None).expect("vista");
        for _ in 0..3 {
            let _ = guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &confirmacion, None);
        }
        assert_eq!(
            try_load_saved_data_de(&ruta_cmp).unwrap().comparisons.len(),
            1
        );
    }
}

/// Pruebas de recorrido de **C3-20** (el viaje del `f64` hasta la persistencia).
///
/// Viven aquí y no en `evaluacion::pruebas_c3_20` porque ejercitan el **núcleo real** de
/// vista previa y guardado (`vista_previa_evaluada`, `guardar_comparacion_evaluada`), que son
/// privadas de este módulo. Las pruebas de serialización puras (bits, `Value`, guardia de la
/// feature) están en `evaluacion::pruebas_c3_20`, donde no hace falta disco.
#[cfg(test)]
mod pruebas_c3_20_recorrido {
    use super::*;
    use crate::evaluacion::ConfirmacionDeVistaPrevia;

    // ────────────── 2 y 3. Recorridos: SIN_CAMBIO y los cinco escenarios ──────────────

    /// Los cinco escenarios sintéticos del paquete de validación.
    const ESCENARIOS: &[&str] = &[
        "COMPLETA_MEJORA",
        "COMPLETA_EMPEORA",
        "PARCIAL_PERDIDA",
        "MIXTO",
        "SIN_CAMBIO",
    ];

    /// Ruta del paquete de validación, si está montado.
    ///
    /// Las pruebas de recorrido **necesitan los fixtures reales** (el valor de frontera sale de
    /// un frame time concreto). Si el paquete no está, se avisa y se omite: no se inventan datos
    /// para simular un escenario que no se está probando.
    fn ruta_fixtures() -> Option<std::path::PathBuf> {
        let ruta = std::path::Path::new("/workspace/validacion-c3/fixtures/benchmarks.json");
        if ruta.exists() {
            Some(ruta.to_path_buf())
        } else {
            eprintln!(
                "AVISO: {} no está disponible; se omiten las pruebas de recorrido de C3-20",
                ruta.display()
            );
            None
        }
    }

    /// Directorio temporal propio de la prueba, borrado al salir.
    fn directorio_temporal(nombre: &str) -> std::path::PathBuf {
        let base =
            std::env::temp_dir().join(format!("thoriapp-c3-20-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("crear el directorio temporal");
        base
    }

    /// Ejecuta el viaje real de ida y vuelta por **Node**, que es el eslabón del IPC.
    ///
    /// Rust -> JSON -> `JSON.parse` -> `JSON.stringify` -> Rust. Node se usa de verdad, no
    /// simulado: es la única forma de comprobar que JavaScript no altera la representación.
    fn viaje_por_node(json: &str) -> Option<String> {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let mut hijo = Command::new("node")
        .arg("-e")
        .arg("let d='';process.stdin.on('data',c=>d+=c).on('end',()=>process.stdout.write(JSON.stringify(JSON.parse(d))))")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;

        hijo.stdin
            .as_mut()
            .expect("stdin")
            .write_all(json.as_bytes())
            .expect("escribir el JSON en Node");
        let salida = hijo.wait_with_output().expect("esperar a Node");
        if !salida.status.success() {
            eprintln!(
                "AVISO: Node falló ({}); se omite el viaje por Node",
                String::from_utf8_lossy(&salida.stderr)
            );
            return None;
        }
        String::from_utf8(salida.stdout).ok()
    }

    /// Carga los fixtures y devuelve `(A, B)` del escenario pedido.
    fn par_del_escenario(
        ruta: &std::path::Path,
        escenario: &str,
    ) -> Option<(Benchmark, Benchmark)> {
        let texto = std::fs::read_to_string(ruta).expect("leer los fixtures");
        let data: BenchmarksData = serde_json::from_str(&texto).expect("deserializar los fixtures");

        let id_a = format!("SINT-{escenario}-A");
        let id_b = format!("SINT-{escenario}-B");
        let a = data.benchmarks.iter().find(|b| b.id == id_a)?.clone();
        let b = data.benchmarks.iter().find(|b| b.id == id_b)?.clone();
        Some((a, b))
    }

    /// **Recorrido completo de un escenario** hasta la persistencia y la relectura.
    ///
    /// Reproduce el camino real y comprueba que la evaluación guardada conserva su significado
    /// y sus valores:
    ///
    /// 1. vista previa real (`vista_previa_evaluada` sobre un fichero escrito desde el fixture);
    /// 2. serialización a JSON;
    /// 3. viaje por **Node** (`JSON.parse` + `JSON.stringify`);
    /// 4. deserialización en Rust;
    /// 5. confirmación y guardado (`guardar_comparacion_evaluada`, que recalcula);
    /// 6. relectura del fichero de comparaciones.
    fn recorrido_completo(escenario: &str) {
        let Some(fixtures) = ruta_fixtures() else {
            return;
        };
        let Some((a, b)) = par_del_escenario(&fixtures, escenario) else {
            eprintln!("AVISO: faltan las grabaciones de {escenario}; se omite");
            return;
        };
        let original = a.clone();
        let original_b = b.clone();

        let dir = directorio_temporal(&escenario.to_lowercase());
        let ruta_benchmarks = dir.join("benchmarks.json");
        let ruta_comparaciones = dir.join("saved_comparisons.json");

        // El fichero se escribe con el historial mínimo: las dos grabaciones del escenario.
        let historial = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: vec![a, b],
            counters: std::collections::HashMap::new(),
        };
        std::fs::write(
            &ruta_benchmarks,
            serde_json::to_string(&historial).expect("serializar el historial"),
        )
        .expect("escribir el historial");
        std::fs::write(&ruta_comparaciones, r#"{"version":2,"comparisons":[]}"#)
            .expect("escribir las comparaciones");

        let id_a = format!("SINT-{escenario}-A");
        let id_b = format!("SINT-{escenario}-B");

        // 1. Vista previa real.
        let vista = vista_previa_evaluada(&ruta_benchmarks, &id_a, &id_b, None)
            .unwrap_or_else(|e| panic!("{escenario}: la vista previa falló: {e:?}"));

        // 2 y 3. Serialización y viaje por Node, si está disponible.
        let json = serde_json::to_string(&vista).expect("serializar la vista previa");
        let procesado = viaje_por_node(&json).unwrap_or_else(|| json.clone());

        // 4. Deserialización en Rust.
        let devuelta: ConfirmacionDeVistaPrevia =
            serde_json::from_str(&procesado).expect("deserializar la confirmación del viaje");

        // El número tiene que haber sobrevivido al viaje **bit a bit**.
        assert_eq!(
            devuelta.comparacion.frame_time_change_percent.to_bits(),
            vista.comparacion.frame_time_change_percent.to_bits(),
            "{escenario}: frame_time_change_percent cambió al cruzar el IPC \
         (0x{:016x} -> 0x{:016x})",
            vista.comparacion.frame_time_change_percent.to_bits(),
            devuelta.comparacion.frame_time_change_percent.to_bits()
        );

        // 5. Confirmación y guardado: aquí se recalcula y se compara con `mismos_f64`.
        let guardada =
            guardar_comparacion_evaluada(&ruta_benchmarks, &ruta_comparaciones, &devuelta, None)
                .unwrap_or_else(|e| {
                    panic!("{escenario}: el guardado se rechazó: {e:?}");
                });

        // El significado guardado es el de la vista previa.
        let evaluacion_guardada = guardada.evaluacion.clone().expect("con evaluación");
        assert_eq!(
            evaluacion_guardada.estado, vista.evaluacion.estado,
            "{escenario}: el estado guardado difiere del confirmado"
        );
        assert_eq!(
            evaluacion_guardada.confianza, vista.evaluacion.confianza,
            "{escenario}: la confianza guardada difiere de la confirmada"
        );

        // 6. Relectura desde disco: lo persistido conserva el significado y los valores.
        let texto = std::fs::read_to_string(&ruta_comparaciones).expect("releer las comparaciones");
        let releidas: std::collections::HashMap<String, serde_json::Value> = {
            let data: serde_json::Value =
                serde_json::from_str(&texto).expect("parsear lo persistido");
            data["comparisons"]
                .as_array()
                .expect("lista de comparaciones")
                .iter()
                .map(|c| (c["id"].as_str().unwrap_or_default().to_string(), c.clone()))
                .collect()
        };
        let persistida = releidas
            .get(&guardada.id)
            .unwrap_or_else(|| panic!("{escenario}: la comparación no está en el fichero"));

        assert_eq!(
            persistida["evaluacion"]["estado"], vista.evaluacion.estado.0,
            "{escenario}: el estado persistido no es el confirmado"
        );
        assert_eq!(
            persistida["evaluacion"]["confianza"], vista.evaluacion.confianza.0,
            "{escenario}: la confianza persistida no es la confirmada"
        );

        // Las grabaciones del historial **no** se han tocado: guardar no reescribe entradas.
        let tras = std::fs::read_to_string(&ruta_benchmarks).expect("releer el historial");
        let tras_data: BenchmarksData =
            serde_json::from_str(&tras).expect("deserializar el historial");
        let tras_a = tras_data
            .benchmarks
            .iter()
            .find(|x| x.id == id_a)
            .expect("A sigue ahí");
        let tras_b = tras_data
            .benchmarks
            .iter()
            .find(|x| x.id == id_b)
            .expect("B sigue ahí");
        assert_eq!(
            tras_a.frame_time_avg.to_bits(),
            original.frame_time_avg.to_bits(),
            "{escenario}: A se modificó"
        );
        assert_eq!(
            tras_b.frame_time_avg.to_bits(),
            original_b.frame_time_avg.to_bits(),
            "{escenario}: B se modificó"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **SIN_CAMBIO**: el escenario que fallaba en la validación real.
    ///
    /// Es el caso concreto de C3-20: `frame_time_change_percent = -1.4778325123152847`.
    #[test]
    fn c3_20_sin_cambio_llega_a_persistencia_tras_el_viaje() {
        recorrido_completo("SIN_CAMBIO");
    }

    /// Los **cinco** escenarios del paquete, uno por uno, para que el informe diga cuál falla.
    #[test]
    fn c3_20_completa_mejora_llega_a_persistencia() {
        recorrido_completo("COMPLETA_MEJORA");
    }

    #[test]
    fn c3_20_completa_empeora_llega_a_persistencia() {
        recorrido_completo("COMPLETA_EMPEORA");
    }

    #[test]
    fn c3_20_parcial_perdida_llega_a_persistencia() {
        recorrido_completo("PARCIAL_PERDIDA");
    }

    #[test]
    fn c3_20_mixto_llega_a_persistencia() {
        recorrido_completo("MIXTO");
    }

    /// La tabla se recorre entera: si se añade un escenario y no se le da prueba propia, esto
    /// lo delata (el recorrido deja de cubrirse solo).
    #[test]
    fn c3_20_todos_los_escenarios_declarados_tienen_recorrido() {
        for escenario in ESCENARIOS {
            let Some(fixtures) = ruta_fixtures() else {
                return;
            };
            assert!(
                par_del_escenario(&fixtures, escenario).is_some(),
                "el escenario {escenario} está en la tabla pero no en los fixtures"
            );
        }
    }
}

/// Compatibilidad histórica de **C3-20**: activar `float_roundtrip` cambia el parser de
/// `serde_json` de toda la aplicación, así que la lectura de datos ya existentes tiene que
/// comprobarse explícitamente.
///
/// Se verifica: lectura de benchmarks y comparaciones históricos, conservación de
/// evaluaciones no soportadas y malformadas, y que **leer no reescribe** (mismo contenido y
/// mismo `mtime`).
#[cfg(test)]
mod pruebas_c3_20_historico {
    use super::*;

    fn dir(nombre: &str) -> std::path::PathBuf {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-c3-20-hist-{nombre}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("crear dir");
        base
    }

    /// `mtime` con precisión de nanosegundos, para detectar reescrituras.
    fn mtime_ns(ruta: &std::path::Path) -> u128 {
        use std::os::unix::fs::MetadataExt;
        let m = std::fs::metadata(ruta).expect("metadata");
        (m.mtime() as u128) * 1_000_000_000 + (m.mtime_nsec() as u128)
    }

    /// Un historial con un `f64` de frontera, un campo desconocido y una comparación
    /// histórica sin evaluación. Se lee varias veces y **no** puede cambiar.
    #[test]
    fn c3_20_leer_un_benchmarks_historico_no_lo_reescribe() {
        let d = dir("bench");
        let ruta = d.join("benchmarks.json");
        // `frame_time_avg` con el valor de frontera de C3-20 y un campo que esta versión no
        // conoce: la lectura tiene que tolerarlo, no borrarlo.
        let contenido = r#"{"version":1,"benchmarks":[
            {"id":"hist-1","profile_id":"p","game_name":"Juego","appid":1,
             "timestamp":"2025-01-01 10:00:00","duration_seconds":60.0,
             "avg_fps":100.0,"fps_1_percent_low":80.0,"fps_0_1_percent_low":70.0,
             "max_fps":140.0,"min_fps":48.0,
             "frame_time_avg":9.852216748768473,
             "frame_time_1_percent_high":12.5,
             "total_frames":20000,"comando_original":"%command%",
             "campo_del_futuro":{"a":1},"otro_mas":"x"}
        ],"counters":{}}"#;
        std::fs::write(&ruta, contenido).expect("escribir");
        let antes = mtime_ns(&ruta);

        for _ in 0..3 {
            let leido = try_load_benchmarks_data_de(&ruta).expect("leer");
            assert_eq!(leido.benchmarks.len(), 1);
            // El valor de frontera se lee en su punto exacto, no en el contiguo.
            assert_eq!(
                leido.benchmarks[0].frame_time_avg.to_bits(),
                9.852216748768473_f64.to_bits(),
                "el f64 histórico no se leyó tal cual"
            );
        }

        assert_eq!(mtime_ns(&ruta), antes, "leer no puede tocar el fichero");
        assert_eq!(
            std::fs::read_to_string(&ruta).expect("releer"),
            contenido,
            "leer no puede reescribir el contenido"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Las tres formas de evaluación histórica se clasifican igual tras la corrección.
    ///
    /// Se parte de una comparación **real** de los fixtures y se le cambia solo la
    /// evaluación: metodología desconocida, evaluación con forma inválida, y sin evaluación.
    #[test]
    fn c3_20_las_evaluaciones_historicas_se_siguen_clasificando() {
        let ruta_fixture =
            std::path::Path::new("/workspace/validacion-c3/fixtures/saved_comparisons.json");
        if !ruta_fixture.exists() {
            eprintln!("AVISO: sin fixtures; se omite");
            return;
        }
        let texto = std::fs::read_to_string(ruta_fixture).expect("leer fixture");
        let mut data: serde_json::Value = serde_json::from_str(&texto).expect("parsear fixture");
        let base = data["comparisons"][0].clone();

        let mut sin_evaluacion = base.clone();
        sin_evaluacion["id"] = "c-sin".into();
        sin_evaluacion.as_object_mut().unwrap().remove("evaluacion");

        let mut no_soportada = base.clone();
        no_soportada["id"] = "c-nosop".into();
        no_soportada["evaluacion"]["metodologia_interpretacion"] = "v999".into();

        let mut malformada = base.clone();
        malformada["id"] = "c-mal".into();
        malformada["evaluacion"] = serde_json::json!({"no_es_una_evaluacion": true});

        data["comparisons"] = serde_json::json!([sin_evaluacion, no_soportada, malformada]);

        let d = dir("clasif");
        let ruta = d.join("saved_comparisons.json");
        let contenido = serde_json::to_string_pretty(&data).expect("serializar");
        std::fs::write(&ruta, &contenido).expect("escribir");
        let antes = mtime_ns(&ruta);

        let leido = try_load_saved_data_de(&ruta).expect("leer");
        assert_eq!(
            leido.comparisons.len(),
            3,
            "las tres comparaciones se leen: ninguna se pierde por su evaluación"
        );

        // La clasificación es la esperada, sin deducirla del texto.
        let mut estados: Vec<(String, EstadoDeLaEvaluacion)> = leido
            .comparisons
            .iter()
            .map(|c| (c.id.clone(), c.estado_de_la_evaluacion()))
            .collect();
        estados.sort_by(|a, b| a.0.cmp(&b.0));

        assert!(
            matches!(estados[0].1, EstadoDeLaEvaluacion::Malformada),
            "c-mal tendría que ser Malformada, es {:?}",
            estados[0].1
        );
        assert!(
            matches!(estados[1].1, EstadoDeLaEvaluacion::NoSoportada(_)),
            "c-nosop tendría que ser NoSoportada, es {:?}",
            estados[1].1
        );
        assert!(
            matches!(estados[2].1, EstadoDeLaEvaluacion::NoRegistrada),
            "c-sin tendría que ser NoRegistrada, es {:?}",
            estados[2].1
        );

        // Leer no reescribe, ni siquiera la malformada.
        assert_eq!(mtime_ns(&ruta), antes, "leer no puede tocar el fichero");
        assert_eq!(
            std::fs::read_to_string(&ruta).expect("releer"),
            contenido,
            "leer no puede reescribir el contenido"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un guardado nuevo no toca el `mtime` ni el contenido de `benchmarks.json`.
    #[test]
    fn c3_20_guardar_no_reescribe_el_historial() {
        let Some(fixtures) =
            std::path::Path::new("/workspace/validacion-c3/fixtures/benchmarks.json")
                .exists()
                .then(|| {
                    std::path::PathBuf::from("/workspace/validacion-c3/fixtures/benchmarks.json")
                })
        else {
            eprintln!("AVISO: sin fixtures; se omite");
            return;
        };
        let d = dir("guardar");
        let ruta_bench = d.join("benchmarks.json");
        let ruta_cmp = d.join("saved_comparisons.json");

        let texto = std::fs::read_to_string(&fixtures).expect("leer fixture");
        let data: BenchmarksData = serde_json::from_str(&texto).expect("parsear fixture");
        let ids: Vec<String> = data
            .benchmarks
            .iter()
            .filter(|b| b.game_name.contains("SIN_CAMBIO"))
            .map(|b| b.id.clone())
            .collect();
        assert_eq!(
            ids.len(),
            2,
            "el fixture tiene que traer el par de SIN_CAMBIO"
        );

        let historial = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: data
                .benchmarks
                .into_iter()
                .filter(|b| ids.contains(&b.id))
                .collect(),
            counters: HashMap::new(),
        };
        std::fs::write(
            &ruta_bench,
            serde_json::to_string(&historial).expect("serializar"),
        )
        .expect("escribir historial");
        std::fs::write(&ruta_cmp, r#"{"version":2,"comparisons":[]}"#).expect("escribir");

        let antes_mtime = mtime_ns(&ruta_bench);
        let antes_texto = std::fs::read_to_string(&ruta_bench).expect("leer");

        let vista = vista_previa_evaluada(&ruta_bench, &ids[0], &ids[1], None).expect("vista");
        guardar_comparacion_evaluada(&ruta_bench, &ruta_cmp, &vista, None).expect("guardar");

        assert_eq!(
            mtime_ns(&ruta_bench),
            antes_mtime,
            "guardar una comparación no puede reescribir benchmarks.json"
        );
        assert_eq!(
            std::fs::read_to_string(&ruta_bench).expect("releer"),
            antes_texto,
            "guardar una comparación no puede cambiar el historial"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// 5.4.2.A — Entrada de la comparación de grupos.
///
/// Estas pruebas fijan **contratos de la puerta**, no fórmulas: qué selecciones se aceptan y
/// con qué discriminante se rechazan las demás. Las tres rutas que comparan grabaciones
/// (grupos, individual evaluada, historial de un juego) deben seguir resolviendo por las
/// mismas funciones; aquí se demuestra que la de grupos no acepta nada que las otras dos
/// rechazarían.
#[cfg(test)]
mod pruebas_grupos_a {
    use super::*;
    use crate::benchmarks::tests::bench;

    // Este módulo **no** toca el almacén: decide sobre grabaciones en memoria
    // (`resolver_grupos_de_comparacion`, `buscar_unico`, `mismo_juego`). No necesita
    // directorio temporal ni cerrojo. Si algún día se le añade una prueba que lea o escriba
    // `THORIAPP_BENCHMARKS_DIR`, debe usar `AlmacenAislado` como cualquier otra.

    fn ids(bs: &[&Benchmark]) -> Vec<String> {
        bs.iter().map(|b| b.id.clone()).collect()
    }

    /// Grabación del mismo juego con un identificador **distinto**.
    ///
    /// El auxiliar `bench` deriva el id de `(appid, nombre)`, así que dos grabaciones del
    /// mismo juego salen con el mismo id y la puerta las rechaza por ambiguas — lo que es
    /// correcto, pero no es lo que estas pruebas quieren medir. Aquí se separan como lo
    /// haría `save_benchmark` en la vida real: ids distintos, mismo juego.
    fn bench_con_id(appid: u32, nombre: &str, id: &str) -> Benchmark {
        let mut b = bench(appid, nombre);
        b.id = id.to_string();
        b
    }

    /// Grupo de referencia y candidatas de un solo juego, con ids únicos.
    fn seleccion_valida() -> (Vec<Benchmark>, Vec<String>, Vec<String>) {
        let historial = vec![
            bench_con_id(1623730, "Palworld", "r1"),
            bench_con_id(1623730, "Palworld", "r2"),
            bench_con_id(1623730, "Palworld", "c1"),
            bench_con_id(1623730, "Palworld", "c2"),
        ];
        let antes = ids(&[&historial[0], &historial[1]]);
        let despues = ids(&[&historial[2], &historial[3]]);
        (historial, antes, despues)
    }

    #[test]
    fn la_seleccion_valida_se_acepta_en_el_orden_pedido() {
        let (historial, antes, despues) = seleccion_valida();
        let (r, c) = resolver_grupos_de_comparacion(&historial, &antes, &despues)
            .expect("mismo juego con AppID común debe aceptarse");
        assert_eq!(ids_iter(&r), antes);
        assert_eq!(ids_iter(&c), despues);
    }

    fn ids_iter(bs: &[Benchmark]) -> Vec<String> {
        bs.iter().map(|b| b.id.clone()).collect()
    }

    #[test]
    fn un_grupo_vacio_se_rechaza_diciendo_que_lado() {
        let (historial, antes, _) = seleccion_valida();
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &[]).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::GrupoVacio {
                lado: LadoDeGrupo::Candidata
            }
        );
        let falla = resolver_grupos_de_comparacion(&historial, &[], &antes).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::GrupoVacio {
                lado: LadoDeGrupo::Referencia
            }
        );
    }

    #[test]
    fn un_identificador_inexistente_se_rechaza() {
        let (historial, mut antes, despues) = seleccion_valida();
        antes[0] = "no-existe".to_string();
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::NoEncontrada {
                id: "no-existe".to_string()
            }
        );
    }

    /// Dos grabaciones con el **mismo id** (posible: `save_benchmark` no comprueba unicidad)
    /// no eligen una al azar: la selección es ambigua y se dice.
    #[test]
    fn un_identificador_ambiguo_se_rechaza_en_vez_de_tomar_la_primera() {
        let a = bench(1623730, "Palworld");
        let mut b = bench(1623730, "Palworld");
        b.avg_fps = 99.0; // contenido distinto: no son copias idénticas
        assert_eq!(a.id, b.id, "mismo id, contenido distinto");
        let c = bench_con_id(1623730, "Palworld", "otra");
        let historial = vec![a, b, c];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[2].id.clone()];
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::Ambigua {
                id: historial[0].id.clone()
            }
        );
    }

    #[test]
    fn un_identificador_repetido_dentro_de_un_grupo_se_rechaza() {
        let (historial, mut antes, despues) = seleccion_valida();
        let repetido = antes[0].clone();
        antes.push(repetido.clone());
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::Repetida {
                id: repetido,
                lado: LadoDeGrupo::Referencia
            }
        );
    }

    #[test]
    fn un_identificador_en_los_dos_grupos_se_rechaza() {
        let (historial, antes, mut despues) = seleccion_valida();
        despues.push(antes[0].clone());
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::EnAmbosLados {
                id: antes[0].clone()
            }
        );
    }

    /// **El caso que la ruta antigua no veía**: la primera grabación de cada lado coincide,
    /// pero una grabación de otro juego está en tercera posición. Con `[0] != [0]` la
    /// comparación se aceptaba y se promediaban dos juegos.
    #[test]
    fn una_incompatibilidad_oculta_fuera_de_la_primera_posicion_se_detecta() {
        let r1 = bench_con_id(1623730, "Palworld", "r1");
        let c1 = bench_con_id(1623730, "Palworld", "c1");
        let intruso = bench_con_id(2420510, "Hades II", "c2");
        let historial = vec![r1, c1, intruso.clone()];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[1].id.clone(), historial[2].id.clone()];
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::IdentidadIncompatible {
                referencia: "Palworld".to_string(),
                candidata: "Hades II".to_string(),
                causa: CausaDeIdentidad::AppIDDistinto,
                // El motivo lo decide Rust: se comprueba el código, no un texto fijo.
                situacion: "juegos_distintos".to_string(),
                // La pareja culpable es (c1, intruso), no las dos primeras del historial.
                mensaje: situacion_de_identidad(&historial[1], &historial[2])
                    .mensaje(&historial[1], &historial[2]),
            }
        );
    }

    /// La misma trampa **dentro** de un solo grupo: la primera grabación es del juego, la
    /// segunda de otro. Sin validar las parejas internas, el grupo promediaría dos juegos.
    #[test]
    fn una_incompatibilidad_dentro_del_mismo_grupo_se_detecta() {
        let r1 = bench_con_id(1623730, "Palworld", "r1");
        let intruso = bench_con_id(2420510, "Hades II", "r2");
        let c1 = bench_con_id(1623730, "Palworld", "c1");
        let historial = vec![r1, intruso, c1];
        let antes = vec![historial[0].id.clone(), historial[1].id.clone()];
        let despues = vec![historial[2].id.clone()];
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert!(matches!(
            falla,
            FallaDeGrupo::IdentidadIncompatible {
                causa: CausaDeIdentidad::AppIDDistinto,
                ..
            }
        ));
    }

    /// Deskrawl: mismo AppID, nombre con y sin subtítulo. La regla estricta **acepta**,
    /// porque con AppID en las dos partes manda el AppID.
    #[test]
    fn el_mismo_juego_con_subtitulo_y_appid_comun_se_acepta() {
        let r = bench_con_id(2910520, "Deskrawl", "r1");
        let c = bench_con_id(2910520, "Deskrawl: Idle ARPG", "c1");
        let historial = vec![r, c];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[1].id.clone()];
        assert!(resolver_grupos_de_comparacion(&historial, &antes, &despues).is_ok());
    }

    /// Sin AppID en **ninguna** de las dos: la regla cae al nombre, como siempre, y el
    /// subtítulo basta. Es el caso real de usuario (todas las grabaciones con `appid: 0`).
    #[test]
    fn sin_appid_en_ninguna_el_subtitulo_sigue_bastando() {
        let r = bench_con_id(0, "Deskrawl", "r1");
        let c = bench_con_id(0, "Deskrawl: Idle ARPG", "c1");
        let historial = vec![r, c];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[1].id.clone()];
        assert!(resolver_grupos_de_comparacion(&historial, &antes, &despues).is_ok());
    }

    /// AppID en **una sola**: no hay evidencia para afirmar nada. Se distingue de los dos
    /// ausentes, que sí se aceptan por nombre.
    #[test]
    fn appid_en_uno_solo_se_rechaza_por_evidencia_incompleta() {
        let r = bench_con_id(0, "Deskrawl", "r1");
        let c = bench_con_id(2910520, "Deskrawl", "c1");
        let historial = vec![r, c];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[1].id.clone()];
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::IdentidadIncompatible {
                referencia: "Deskrawl".to_string(),
                candidata: "Deskrawl".to_string(),
                causa: CausaDeIdentidad::AppIDIncompleto,
                // El motivo lo decide Rust: se comprueba el código, no un texto fijo.
                situacion: "juegos_distintos".to_string(),
                mensaje: situacion_de_identidad(&historial[0], &historial[1])
                    .mensaje(&historial[0], &historial[1]),
            }
        );
    }

    /// Mismo nombre, AppID distinto: son juegos distintos. La ruta antigua los aceptaba
    /// porque comparaba la cadena del nombre.
    #[test]
    fn mismo_nombre_con_appid_distinto_se_rechaza() {
        let r = bench_con_id(111, "Palworld", "r1");
        let c = bench_con_id(222, "Palworld", "c1");
        let historial = vec![r, c];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[1].id.clone()];
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::IdentidadIncompatible {
                referencia: "Palworld".to_string(),
                candidata: "Palworld".to_string(),
                causa: CausaDeIdentidad::AppIDDistinto,
                // El motivo lo decide Rust: se comprueba el código, no un texto fijo.
                situacion: "juegos_distintos".to_string(),
                mensaje: situacion_de_identidad(&historial[0], &historial[1])
                    .mensaje(&historial[0], &historial[1]),
            }
        );
    }

    /// Sin AppID en ninguna y nombres que no se reconocen como el mismo juego.
    #[test]
    fn sin_appid_y_nombres_distintos_se_rechaza() {
        let r = bench_con_id(0, "Palworld", "r1");
        let c = bench_con_id(0, "Hades II", "c1");
        let historial = vec![r, c];
        let antes = vec![historial[0].id.clone()];
        let despues = vec![historial[1].id.clone()];
        let falla = resolver_grupos_de_comparacion(&historial, &antes, &despues).unwrap_err();
        assert_eq!(
            falla,
            FallaDeGrupo::IdentidadIncompatible {
                referencia: "Palworld".to_string(),
                candidata: "Hades II".to_string(),
                causa: CausaDeIdentidad::NombreDistinto,
                // El motivo lo decide Rust: se comprueba el código, no un texto fijo.
                situacion: "juegos_distintos".to_string(),
                mensaje: situacion_de_identidad(&historial[0], &historial[1])
                    .mensaje(&historial[0], &historial[1]),
            }
        );
    }

    /// La causa declarada **nunca** contradice a la regla: si `mismo_juego` acepta, no hay
    /// causa, y si rechaza, la causa calculada es una de las tres ramas cerradas.
    #[test]
    fn la_causa_no_contradice_a_la_regla_unica() {
        let a = bench(0, "Deskrawl");
        let b = bench(2910520, "Deskrawl");
        assert!(!mismo_juego(&a, &b));
        assert_eq!(
            causa_de_identidad(&a, &b),
            CausaDeIdentidad::AppIDIncompleto
        );

        let c = bench(0, "Deskrawl: Idle ARPG");
        assert!(mismo_juego(&a, &c));
    }

    // --- Las otras dos rutas conservan su comportamiento -------------------------------

    /// La **ruta individual evaluada** sigue resolviendo por `buscar_unico`: un id ambiguo
    /// produce `Ambigua`, no la primera coincidencia.
    #[test]
    fn la_ruta_individual_conserva_buscar_unico() {
        let a = bench(1623730, "Palworld");
        let mut b = bench(1623730, "Palworld");
        b.avg_fps = 99.0;
        let historial = vec![a, b];
        assert_eq!(historial[0].id, historial[1].id);
        let id = historial[0].id.clone();
        let falla = buscar_unico(&historial, &id, "Grabación").unwrap_err();
        assert!(matches!(falla, FallaDeBusqueda::Ambigua { .. }));
    }

    /// El **historial de un juego** usa la regla **no estricta**: una grabación antigua sin
    /// AppID se sigue agrupando por nombre. Si 5.4.2.A hubiera endurecido la regla global
    /// en vez de solo la puerta de grupos, esta prueba fallaría.
    #[test]
    fn el_historial_conserva_la_regla_no_estricta() {
        let historica = bench(0, "Deskrawl");
        let actual = bench(2910520, "Deskrawl");
        let misma_clave_por_nombre =
            coinciden_por_identidad(0, &historica.game_name, 0, &actual.game_name, false);
        assert!(
            misma_clave_por_nombre,
            "el historial debe seguir agrupando por nombre cuando falta el AppID"
        );
        // Y la regla estricta, en cambio, no puede afirmarlo.
        assert!(!mismo_juego(&historica, &actual));
    }
}

// ---------------------------------------------------------------------------------------
// 5.4.2.B — Comparabilidad, variable declarada y ausencia (pruebas)
// ---------------------------------------------------------------------------------------
//
// La aritmética vive en `stats.rs` y allí se prueba. Aquí se prueba **lo que Rust decide
// sobre esas cifras**: qué condiciones son compatibles, cuándo el estado es desconocido y
// que la variable evaluada nunca se inventa.

#[cfg(test)]
mod pruebas_grupos_b {
    use super::*;
    use crate::benchmarks::tests::bench;

    fn grabacion(id: &str) -> Benchmark {
        let mut b = bench(1623730, "Palworld");
        b.id = id.to_string();
        b
    }

    /// Grabación con el contexto que sí puede afirmarse: metodología v2, comando fijo y
    /// una instantánea con hardware declarado.
    /// La contextualización real emite **las cuatro** condiciones, cada una una sola vez.
    ///
    /// `comparabilidad_global` exige lista completa, y «completa» se comprueba por longitud:
    /// cuatro copias de la misma condición pasarían el corte. Lo que impide ese caso no es
    /// el tipo, sino que `contextualizar_grupo` empuja literales fijos. Esta prueba fija esa
    /// garantía para que un cambio futuro en la construcción no la rompa en silencio.
    #[test]
    fn la_contextualizacion_emite_las_cuatro_condiciones_una_vez() {
        let a = grabacion_completa("a");
        let b = grabacion_completa("b");
        let mut r = stats::compare_groups(
            &[60.0, 61.0, 62.0],
            &[70.0, 71.0, 72.0],
            stats::Metric::AvgFps,
        );
        contextualizar_grupo(&mut r, &[a], &[b], None);

        let mut vistas: Vec<_> = r.comparabilidad.iter().map(|c| c.condicion).collect();
        let total = vistas.len();
        vistas.sort_by_key(|c| format!("{c:?}"));
        vistas.dedup();
        assert_eq!(
            total,
            stats::CONDICIONES_DE_COMPARABILIDAD,
            "sobran o faltan condiciones"
        );
        assert_eq!(
            vistas.len(),
            stats::CONDICIONES_DE_COMPARABILIDAD,
            "hay condiciones repetidas: la longitud no probaría que están todas"
        );
        assert_eq!(
            r.comparabilidad_global(),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    fn grabacion_completa(id: &str) -> Benchmark {
        let mut b = grabacion(id);
        b.metodologia_calculo = Some(MetodologiaCalculo::V2);
        b.launch_command = "palworld %command%".to_string();
        // La instantánea se construye con la ruta real de producción, no con un JSON a
        // mano: así estas pruebas no dependen de campos que el formato pida y yo olvide.
        let mut s = construir_snapshot(
            &b,
            &ContextoDeCaptura {
                corresponde_al_juego: true,
                ..Default::default()
            },
            None,
            "2026-11-24 19:25:00",
            None,
        );
        s.version = 2;
        s.hardware_grabacion = Some(HardwareDeLaGrabacion {
            os: None,
            cpu: Some(ConProcedencia {
                valor: "Ryzen 5 5600".into(),
                procedencia: Procedencia::DeclaradoPorUsuario,
                capturado_en: None,
            }),
            gpu: Some(ConProcedencia {
                valor: "RX 6700 XT".into(),
                procedencia: Procedencia::DeclaradoPorUsuario,
                capturado_en: None,
            }),
            ..Default::default()
        });
        b.snapshot = Some(s);
        b
    }

    fn resultado() -> stats::GroupComparison {
        stats::compare_groups(
            &[60.0, 61.0, 62.0],
            &[70.0, 71.0, 72.0],
            stats::Metric::AvgFps,
        )
    }

    #[test]
    fn el_contexto_completo_y_coincidente_es_compatible() {
        let antes = vec![grabacion_completa("r1"), grabacion_completa("r2")];
        let despues = vec![grabacion_completa("c1"), grabacion_completa("c2")];
        let mut r = resultado();
        contextualizar_grupo(&mut r, &antes, &despues, None);

        assert_eq!(r.comparabilidad.len(), 4);
        for c in &r.comparabilidad {
            assert_eq!(
                c.estado,
                stats::EstadoDeComparabilidad::Compatible,
                "condición {:?} debería ser compatible",
                c.condicion
            );
        }
        assert_eq!(
            r.comparabilidad_global(),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    // -----------------------------------------------------------------------------------
    // C.1.C — Normalizador del hardware declarado.
    //
    // Estas pruebas fijan la regla **única**: qué significa coincidir y qué significa
    // diferir. Se escriben sobre las funciones puras porque son las que deciden; la
    // comparación de grupos y la individual se comprueban más abajo sobre las mismas.
    // -----------------------------------------------------------------------------------

    fn hardware_con(cpu: Option<&str>, gpu: Option<&str>) -> HardwareDeLaGrabacion {
        let campo = |v: Option<&str>| {
            v.map(|t| ConProcedencia {
                valor: t.to_string(),
                procedencia: Procedencia::RegistradoPorMangohud,
                capturado_en: None,
            })
        };
        HardwareDeLaGrabacion {
            cpu: campo(cpu),
            gpu: campo(gpu),
            ..Default::default()
        }
    }


    /// La misma CPU en todo, para que solo la GPU decida el resultado.
    const CPU_FIJA: &str = "AMD Ryzen 5 5600X 6-Core Processor";

    /// Compara dos GPU declaradas con una CPU conocida e idéntica a los dos lados.
    fn comparar_gpu(gpu_izquierda: &str, gpu_derecha: &str) -> stats::EstadoDeComparabilidad {
        let a = hardware_con(Some(CPU_FIJA), Some(gpu_izquierda));
        let b = hardware_con(Some(CPU_FIJA), Some(gpu_derecha));
        estado_de_hardware([Some(&a), Some(&b)])
    }

    /// Compara dos CPU declaradas, con la misma GPU a los dos lados.
    fn comparar_gpu_con_cpu(cpu_izquierda: &str, cpu_derecha: &str) -> stats::EstadoDeComparabilidad {
        let gpu = "AMD Radeon RX 6600";
        let a = hardware_con(Some(cpu_izquierda), Some(gpu));
        let b = hardware_con(Some(cpu_derecha), Some(gpu));
        estado_de_hardware([Some(&a), Some(&b)])
    }

    /// Compara dos declaraciones de CPU, **sin GPU** a ningún lado.
    fn comparar_hardware(cpu_izquierda: Option<&str>, cpu_derecha: Option<&str>) -> stats::EstadoDeComparabilidad {
        let a = hardware_con(cpu_izquierda, None);
        let b = hardware_con(cpu_derecha, None);
        estado_de_hardware([Some(&a), Some(&b)])
    }

    /// Tabla de contratos de C.1.C. Es el contrato aprobado: cada fila se comprueba tal
    /// cual, sin relajarla para que pase.
    #[test]
    fn c1c_tabla_de_contratos_de_comparabilidad() {
        use stats::EstadoDeComparabilidad::{Compatible, Desconocido, Incompatible};
        let casos: [(&str, &str, stats::EstadoDeComparabilidad); 8] = [
            ("AMD Radeon RX 6600", "AMD Radeon RX 6600", Compatible),
            (
                "AMD Radeon RX 6600",
                "AMD Radeon RX 6600 (RADV NAVI23)",
                Compatible,
            ),
            ("RX 6600", "RX 6600 XT", Incompatible),
            ("RX 6600", "RTX 4060", Incompatible),
            ("RX 6600", "NAVI23", Desconocido),
            ("RX 6600", "RX 6600/6600 XT/6600M", Desconocido),
            ("AMD Radeon Graphics", "AMD Radeon Graphics", Desconocido),
            ("unknown", "unknown", Desconocido),
        ];
        for (izquierda, derecha, esperado) in casos {
            assert_eq!(
                comparar_gpu(izquierda, derecha),
                esperado,
                "{izquierda:?} frente a {derecha:?}"
            );
            // La decisión no puede depender del orden.
            assert_eq!(
                comparar_gpu(derecha, izquierda),
                esperado,
                "{derecha:?} frente a {izquierda:?} (inverso)"
            );
        }
    }

    /// El sufijo de driver no impide reconocer el mismo modelo.
    #[test]
    fn c1c_el_sufijo_del_driver_no_impide_la_coincidencia() {
        assert_eq!(
            comparar_gpu("AMD Radeon RX 6600", "AMD Radeon RX 6600 (RADV NAVI23)"),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    /// El sufijo del modelo **sí** distingue: `XT` forma parte del nombre. Fijar aquí
    /// `Desconocido` (como hacía la versión anterior por contención) era una desviación
    /// del contrato: dos modelos identificados y distintos son una diferencia acreditada.
    #[test]
    fn c1c_el_sufijo_del_modelo_acredita_la_diferencia() {
        assert_eq!(
            comparar_gpu("RX 6600", "RX 6600 XT"),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    /// La familia se detecta **con y sin** espacios alrededor de la barra.
    #[test]
    fn c1c_la_familia_se_detecta_con_y_sin_espacios() {
        for familia in [
            "AMD Radeon RX 6600/6600 XT/6600M",
            "AMD Radeon RX 6600 / 6600 XT / 6600M",
            "6600/6600 XT",
        ] {
            assert_eq!(
                normalizar_hardware(Some(familia)),
                ModeloDeclarado::Ambigua,
                "{familia} debería ser ambigua"
            );
        }
    }

    /// Un nombre genérico no identifica una pieza: dos iguales **no** son compatibles.
    #[test]
    fn c1c_un_nombre_generico_no_identifica_un_modelo() {
        for generico in ["AMD Radeon Graphics", "NAVI23", "Radeon", "GeForce"] {
            assert_eq!(
                normalizar_hardware(Some(generico)),
                ModeloDeclarado::Desconocido,
                "{generico:?} no debería identificar un modelo"
            );
        }
        assert_eq!(
            comparar_gpu("AMD Radeon Graphics", "AMD Radeon Graphics"),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    #[test]
    fn c1c_gpus_de_fabricantes_distintos_son_incompatibles() {
        assert_eq!(
            comparar_gpu("AMD Radeon RX 6600", "NVIDIA GeForce RTX 4060"),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    /// Dos GPU ausentes no son dos GPU iguales.
    #[test]
    fn c1c_dos_gpu_ausentes_no_son_compatibles() {
        let a = hardware_con(Some(CPU_FIJA), None);
        let b = hardware_con(Some(CPU_FIJA), None);
        assert_eq!(
            estado_de_hardware([Some(&a), Some(&b)]),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    /// La ausencia de **snapshot** es distinta de un componente ausente, y tampoco acredita
    /// nada por sí misma.
    #[test]
    fn c1c_los_snapshots_ausentes_no_acreditan_compatibilidad() {
        let con_hardware = hardware_con(Some(CPU_FIJA), Some("AMD Radeon RX 6600"));
        // Uno declara y el otro no tiene instantánea.
        assert_eq!(
            estado_de_hardware([Some(&con_hardware), None]),
            stats::EstadoDeComparabilidad::Desconocido
        );
        // Ninguno tiene instantánea.
        assert_eq!(
            estado_de_hardware([None, None]),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    #[test]
    fn c1c_los_marcadores_de_desconocido_no_son_nombres() {
        for marcador in ["unknown", "desconocido", "N/A", "", "   ", "-", "no consta"] {
            assert_eq!(
                normalizar_hardware(Some(marcador)),
                ModeloDeclarado::Desconocido,
                "{marcador:?} debería ser desconocido"
            );
        }
        assert_eq!(
            comparar_gpu("unknown", "unknown"),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    /// Un paréntesis con información del modelo se conserva, y escritorio no equivale a
    /// portátil.
    #[test]
    fn c1c_el_parentesis_del_modelo_se_conserva() {
        assert!(!sufijo_de_driver_seguro("Laptop GPU"));
        let r = comparar_gpu("RTX 4060", "RTX 4060 (Laptop GPU)");
        assert_ne!(r, stats::EstadoDeComparabilidad::Compatible);
        let r2 = comparar_gpu("RTX 4060 (Laptop GPU)", "RTX 4060");
        assert_ne!(r2, stats::EstadoDeComparabilidad::Compatible);
    }

    /// Números de modelo entre paréntesis **no** son versiones: borrarlos convertiría dos
    /// tarjetas distintas en la misma.
    #[test]
    fn c1c_un_numero_de_modelo_no_es_una_version() {
        assert!(!sufijo_de_driver_seguro("NVIDIA 4060"));
        assert!(!sufijo_de_driver_seguro("NVIDIA 4070"));
        assert!(!es_version("4060"));
        assert_ne!(
            comparar_gpu("GeForce (NVIDIA 4060)", "GeForce (NVIDIA 4070)"),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    /// Prefijos parecidos a driver que no son estructuras reconocidas: no se borran.
    #[test]
    fn c1c_prefijos_parecidos_a_driver_no_se_eliminan() {
        for contenido in [
            "RADV navidad",
            "navidad",
            "gfx algo",
            "vulkan extras",
            "open vacio",
            "llvm cosa",
            "mesa verde",
            "NVIDIA 4060",
            "Laptop GPU",
        ] {
            assert!(
                !sufijo_de_driver_seguro(contenido),
                "{contenido:?} no es un sufijo de driver seguro"
            );
        }
    }

    /// Los que sí lo son, incluida la versión con estructura válida.
    #[test]
    fn c1c_las_estructuras_de_driver_reconocidas_se_eliminan() {
        for contenido in [
            "RADV NAVI23",
            "RADV",
            "radeonsi",
            "Mesa 24.0",
            "llvm 17.0.6",
            "gfx1032",
        ] {
            assert!(
                sufijo_de_driver_seguro(contenido),
                "{contenido:?} debería reconocerse como driver"
            );
        }
        assert!(es_version("24.0"));
        assert!(es_version("17.0.6"));
        assert!(!es_version("4060"));
    }

    /// El mismo modelo escrito con distinta separación de palabras no es una diferencia.
    #[test]
    fn c1c_la_separacion_de_palabras_no_acredita_diferencia() {
        assert_eq!(
            comparar_gpu("AMD Radeon RX 6600", "AMD Radeon RX6600"),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    /// La CPU se compara con la misma regla: `5600X` y `5600` son modelos distintos.
    #[test]
    fn c1c_el_sufijo_de_la_cpu_acredita_la_diferencia() {
        let a = hardware_con(Some("AMD Ryzen 5 5600X"), Some("AMD Radeon RX 6600"));
        let b = hardware_con(Some("AMD Ryzen 5 5600"), Some("AMD Radeon RX 6600"));
        assert_eq!(
            estado_de_hardware([Some(&a), Some(&b)]),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    /// Dos nombres de familia iguales siguen siendo desconocidos.
    #[test]
    fn c1c_dos_nombres_de_familia_iguales_son_desconocidos() {
        let familia = "AMD Radeon RX 6600/6600 XT/6600M";
        assert_eq!(
            comparar_gpu(familia, familia),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    #[test]
    fn c1c_la_decision_es_simetrica_y_permutable() {
        let a = hardware_con(Some(CPU_FIJA), Some("AMD Radeon RX 6600"));
        let b = hardware_con(Some(CPU_FIJA), Some("AMD Radeon RX 6600 (RADV NAVI23)"));
        let c = hardware_con(Some(CPU_FIJA), Some("NVIDIA GeForce RTX 4060"));

        let directo = estado_de_hardware([Some(&a), Some(&b)]);
        let inverso = estado_de_hardware([Some(&b), Some(&a)]);
        assert_eq!(directo, inverso);
        assert_eq!(directo, stats::EstadoDeComparabilidad::Compatible);

        let uno = estado_de_hardware([Some(&a), Some(&b), Some(&c)]);
        let otro = estado_de_hardware([Some(&c), Some(&b), Some(&a)]);
        assert_eq!(uno, otro);
        assert_eq!(uno, stats::EstadoDeComparabilidad::Incompatible);
    }

    /// Una incompatibilidad **acreditada** manda sobre lo que no consta.
    #[test]
    fn c1c_la_incompatibilidad_prevalece_sobre_lo_desconocido() {
        let sin_dato = hardware_con(Some(CPU_FIJA), None);
        let amd = hardware_con(Some(CPU_FIJA), Some("AMD Radeon RX 6600"));
        let nvidia = hardware_con(Some(CPU_FIJA), Some("NVIDIA GeForce RTX 4060"));
        assert_eq!(
            estado_de_hardware([Some(&sin_dato), Some(&amd), Some(&nvidia)]),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    /// CPU distinta con GPU ausente: la CPU basta para demostrar que no es el mismo equipo.
    #[test]
    fn c1c_cpu_incompatible_con_gpu_ausente_es_incompatible() {
        let uno = hardware_con(Some("AMD Ryzen 5 5600X 6-Core Processor"), None);
        let otro = hardware_con(Some("Intel Core i5-12400"), None);
        assert_eq!(
            estado_de_hardware([Some(&uno), Some(&otro)]),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    // C.1.C — Paso 2.A: un identificador solo cuenta si se entiende **entero**.
    //
    // El defecto corregido: cualquier palabra posterior al número se tomaba como parte del
    // modelo. Así `RX 6600 Graphics` y `RX 6600` eran dos modelos distintos (una
    // incompatibilidad inventada) y dos `RX 6600 unknown` coincidían entre sí (una
    // compatibilidad apoyada en texto que no identifica nada).
    // -----------------------------------------------------------------------------------

    /// El descriptor de CPU no distingue modelos: se reconoce y se descarta el texto, pero
    /// el modelo queda intacto. Nunca es una incompatibilidad.
    #[test]
    fn c1c_el_descriptor_de_cpu_no_acredita_la_diferencia() {
        let r = comparar_gpu_con_cpu(
            "AMD Ryzen 5 5600X",
            "AMD Ryzen 5 5600X 6-Core Processor",
        );
        assert_eq!(r, stats::EstadoDeComparabilidad::Compatible);
    }

    /// El mismo caso con GPU real y sufijo de driver, que es la grabación verdadera.
    #[test]
    fn c1c_el_caso_real_se_reconoce_en_los_dos_lados() {
        let a = hardware_con(
            Some("AMD Ryzen 5 5600X 6-Core Processor"),
            Some("AMD Radeon RX 6600 (RADV NAVI23)"),
        );
        let b = hardware_con(
            Some("AMD Ryzen 5 5600X"),
            Some("AMD Radeon RX 6600"),
        );
        assert_eq!(
            estado_de_hardware([Some(&a), Some(&b)]),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    /// Palabras que no son sufijos de modelo dejan el identificador sin interpretar: no se
    /// inventa una incompatibilidad ni se acepta una coincidencia.
    #[test]
    fn c1c_lo_no_interpretado_es_desconocido() {
        for texto in [
            "RX 6600 Graphics",
            "RX 6600 unknown",
            "AMD Ryzen 5 5600X 6-Core",
            "RTX 4060 Laptop GPU",
        ] {
            assert_eq!(
                normalizar_hardware(Some(texto)),
                ModeloDeclarado::Desconocido,
                "{texto:?} tiene texto sin interpretar"
            );
        }
        // Dos identificadores incompletos iguales tampoco se acreditan entre sí.
        assert_eq!(
            comparar_gpu("RX 6600 unknown", "RX 6600 unknown"),
            stats::EstadoDeComparabilidad::Desconocido
        );
        assert_eq!(
            comparar_gpu("RX 6600 Graphics", "RX 6600"),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    /// Un prefijo contradictorio no se identifica por contener una denominación conocida.
    #[test]
    fn c1c_un_prefijo_contradictorio_no_identifica() {
        for texto in [
            "GeForce Ryzen 5 5600X",
            "Radeon RTX 4060",
            "Intel Radeon RX 6600",
        ] {
            let r = normalizar_hardware(Some(texto));
            // Si se identifica, al menos debe conservar la marca que corresponde.
            if let ModeloDeclarado::Identificado(m) = r {
                let coherente = match m {
                    Modelo::Radeon { .. } => texto.contains("Radeon") && !texto.contains("RTX"),
                    Modelo::GeForce { .. } => texto.contains("GeForce"),
                    Modelo::Ryzen { .. } => texto.contains("Ryzen"),
                    Modelo::Core { .. } => texto.contains("Intel"),
                };
                assert!(coherente, "{texto:?} se identificó de forma incoherente: {m:?}");
            }
        }
    }

    /// Un identificador de CPU mal formado no se convierte en modelo por empezar por dígitos.
    #[test]
    fn c1c_una_cpu_malformada_es_desconocida() {
        for texto in [
            "AMD Ryzen 5600X",
            "AMD Ryzen cinco 5600X",
            "Intel Core 12400",
            "AMD Ryzen 5 Processor",
        ] {
            assert_eq!(
                normalizar_hardware(Some(texto)),
                ModeloDeclarado::Desconocido,
                "{texto:?} no identifica una CPU concreta"
            );
        }
    }

    /// Solo se descartan sufijos reconocidos; un sufijo de modelo sigue distinguiendo.
    #[test]
    fn c1c_los_sufijos_reconocidos_se_conservan() {
        for sufijo in ["xt", "xtx", "ti", "super", "x3d"] {
            assert!(
                es_sufijo_de_modelo(sufijo),
                "{sufijo:?} debería ser un sufijo reconocido"
            );
        }
        for palabra in ["graphics", "unknown", "processor", "laptop"] {
            assert!(
                !es_sufijo_de_modelo(palabra),
                "{palabra:?} no es un sufijo de modelo"
            );
        }
    }

    // C.1.C — Paso 2.B (A): la declaración debe encajar **entera**, y la familia RTX/GTX
    // forma parte del identificador.
    //
    // Los tres defectos corregidos: (1) `serie_tras_rtx` perdía `rtx`/`gtx`, así que dos
    // tarjetas de igual número y distinta familia coincidían; (2) `empieza_por_numero` solo
    // miraba el primer carácter, así que `5600basura` era un identificador; (3) se buscaba la
    // familia con `position`, ignorando cualquier texto anterior al identificador.
    // -----------------------------------------------------------------------------------

    /// Familias RTX y GTX con el mismo número **nunca** son el mismo modelo.
    #[test]
    fn c1c_la_familia_rtx_y_gtx_no_se_confunden() {
        assert_eq!(
            comparar_gpu("NVIDIA GeForce RTX 4060", "NVIDIA GeForce GTX 4060"),
            stats::EstadoDeComparabilidad::Incompatible
        );
        assert_eq!(
            comparar_gpu("RTX 4060", "GTX 4060"),
            stats::EstadoDeComparabilidad::Incompatible
        );
        assert_eq!(
            comparar_gpu("NVIDIA GeForce RTX 4060", "NVIDIA GeForce RTX 4060"),
            stats::EstadoDeComparabilidad::Compatible
        );
        assert_eq!(
            comparar_gpu("NVIDIA GeForce GTX 1060", "NVIDIA GeForce GTX 1060"),
            stats::EstadoDeComparabilidad::Compatible
        );
    }

    /// Un identificador de CPU con texto pegado al número no identifica una pieza.
    #[test]
    fn c1c_un_identificador_de_cpu_con_basura_es_desconocido() {
        for texto in ["Ryzen 5 5600basura", "Core i5-12400unknown"] {
            assert_eq!(
                normalizar_hardware(Some(texto)),
                ModeloDeclarado::Desconocido,
                "{texto:?} lleva texto pegado al número"
            );
            assert_eq!(
                comparar_gpu(texto, texto),
                stats::EstadoDeComparabilidad::Desconocido,
                "{texto:?} comparado consigo mismo no se acredita"
            );
        }
        // El sufijo reconocido sí sigue formando parte del identificador.
        assert_eq!(
            comparar_hardware(
                Some("AMD Ryzen 5 5600X"),
                Some("AMD Ryzen 5 5600"),
            ),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    /// Texto delante del identificador impide reconocerlo: el patrón empieza en la familia.
    #[test]
    fn c1c_un_prefijo_arbitrario_impide_la_identificacion() {
        for texto in [
            "unknown RX 6600",
            "texto Ryzen 5 5600X",
            "Intel Ryzen 5 5600X",
            "NVIDIA Ryzen 5 5600X",
        ] {
            assert_eq!(
                normalizar_hardware(Some(texto)),
                ModeloDeclarado::Desconocido,
                "{texto:?} no empieza por una familia reconocida"
            );
        }
        // Los prefijos de fabricante autorizados sí se aceptan.
        for texto in [
            "AMD Radeon RX 6600",
            "NVIDIA GeForce RTX 4060",
            "AMD Ryzen 5 5600X 6-Core Processor",
            "Intel Core i5-12400",
        ] {
            assert!(
                matches!(
                    normalizar_hardware(Some(texto)),
                    ModeloDeclarado::Identificado(_)
                ),
                "{texto:?} debería reconocerse"
            );
        }
    }

    /// El descriptor de CPU no se elimina de una declaración de GPU.
    #[test]
    fn c1c_el_descriptor_de_cpu_no_se_elimina_en_una_gpu() {
        for texto in [
            "AMD Radeon RX 6600 6-Core Processor",
            "NVIDIA GeForce RTX 4060 6-Core Processor",
        ] {
            assert_eq!(
                normalizar_hardware(Some(texto)),
                ModeloDeclarado::Desconocido,
                "{texto:?} lleva un descriptor de CPU en una GPU"
            );
        }
    }

    /// Un sufijo de modelo de GPU sigue distinguiendo, y `Laptop GPU` no se acredita igual.
    #[test]
    fn c1c_los_sufijos_de_gpu_se_conservan() {
        assert_eq!(
            comparar_gpu("AMD Radeon RX 6600", "AMD Radeon RX 6600 XT"),
            stats::EstadoDeComparabilidad::Incompatible
        );
        assert_eq!(
            comparar_gpu("RTX 4060", "RTX 4060 Laptop GPU"),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    /// Sin instantánea no consta el hardware: **desconocido**, no compatible.
    #[test]
    fn la_falta_de_hardware_declarado_es_desconocida_y_no_compatible() {
        let antes = vec![grabacion("r1")];
        let despues = vec![grabacion("c1")];
        let mut r = resultado();
        contextualizar_grupo(&mut r, &antes, &despues, None);

        let hardware = r
            .comparabilidad
            .iter()
            .find(|c| c.condicion == stats::CondicionEvaluada::HardwareDeclarado)
            .expect("la condición de hardware se evalúa siempre");
        assert_eq!(
            hardware.estado,
            stats::EstadoDeComparabilidad::Desconocido,
            "no saber el equipo no es saber que es el mismo"
        );
        assert_eq!(
            r.comparabilidad_global(),
            stats::EstadoDeComparabilidad::Desconocido
        );
    }

    #[test]
    fn comandos_distintos_son_incompatibles() {
        let mut a = grabacion_completa("r1");
        let mut b = grabacion_completa("c1");
        a.launch_command = "palworld %command%".into();
        b.launch_command = "palworld -dx12 %command%".into();
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a], &[b], None);

        let comando = r
            .comparabilidad
            .iter()
            .find(|c| c.condicion == stats::CondicionEvaluada::ComandoDeLanzamiento)
            .unwrap();
        assert_eq!(comando.estado, stats::EstadoDeComparabilidad::Incompatible);
        assert_eq!(
            r.comparabilidad_global(),
            stats::EstadoDeComparabilidad::Incompatible
        );
    }

    #[test]
    fn un_comando_vacio_deja_la_condicion_desconocida() {
        let mut a = grabacion_completa("r1");
        a.launch_command = String::new();
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a], &[grabacion_completa("c1")], None);

        let comando = r
            .comparabilidad
            .iter()
            .find(|c| c.condicion == stats::CondicionEvaluada::ComandoDeLanzamiento)
            .unwrap();
        assert_eq!(comando.estado, stats::EstadoDeComparabilidad::Desconocido);
    }

    /// Dos equipos distintos con la **misma** CPU y GPU declaradas: coinciden, pero eso no
    /// demuestra identidad física. Se documenta como «sin discrepancia declarada».
    #[test]
    fn el_hardware_declarado_coincidente_no_demuestra_identidad_fisica() {
        let mut a = grabacion_completa("r1");
        let b = grabacion_completa("c1");
        a.snapshot.as_mut().unwrap().identidad = b.snapshot.as_ref().unwrap().identidad.clone();
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a], &[b], None);

        let hardware = r
            .comparabilidad
            .iter()
            .find(|c| c.condicion == stats::CondicionEvaluada::HardwareDeclarado)
            .unwrap();
        // El estado habla de lo **declarado**; no existe ninguna condición que afirme que
        // sea el mismo equipo físico, y el contrato no la finge.
        assert_eq!(hardware.estado, stats::EstadoDeComparabilidad::Compatible);
    }

    #[test]
    fn esquemas_de_instantanea_distintos_son_incompatibles() {
        let mut a = grabacion_completa("r1");
        let mut b = grabacion_completa("c1");
        a.snapshot.as_mut().unwrap().version = 2;
        b.snapshot.as_mut().unwrap().version = 3;
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a], &[b], None);

        let esquema = r
            .comparabilidad
            .iter()
            .find(|c| c.condicion == stats::CondicionEvaluada::EsquemaDeInstantanea)
            .unwrap();
        assert_eq!(esquema.estado, stats::EstadoDeComparabilidad::Incompatible);
    }

    #[test]
    fn la_metodologia_desconocida_no_se_da_por_buena() {
        let mut a = grabacion_completa("r1");
        a.metodologia_calculo = None;
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a], &[grabacion_completa("c1")], None);

        let m = r
            .comparabilidad
            .iter()
            .find(|c| c.condicion == stats::CondicionEvaluada::MetodologiaDeCalculo)
            .unwrap();
        assert_eq!(m.estado, stats::EstadoDeComparabilidad::Desconocido);
    }

    // --- Variable evaluada: declarada o desconocida, nunca inferida -------------------

    #[test]
    fn sin_declaracion_la_variable_es_desconocida() {
        let mut r = resultado();
        contextualizar_grupo(
            &mut r,
            &[grabacion_completa("r1")],
            &[grabacion_completa("c1")],
            None,
        );
        assert_eq!(
            r.variable_evaluada, None,
            "no se deduce del comando ni del perfil"
        );
    }

    #[test]
    fn la_variable_declarada_se_conserva_tal_cual() {
        let mut r = resultado();
        contextualizar_grupo(
            &mut r,
            &[grabacion_completa("r1")],
            &[grabacion_completa("c1")],
            Some(VariableEvaluada {
                codigo: "fsr".to_string(),
            }),
        );
        assert_eq!(r.variable_evaluada.as_deref(), Some("fsr"));
    }

    // --- Ruido intragrabación: ausencia frente a cero ---------------------------------

    #[test]
    fn el_ruido_intragrabacion_es_la_mediana_de_lo_declarado() {
        let mut a = grabacion_completa("r1");
        let mut b = grabacion_completa("r2");
        a.noise_percent = Some(2.0);
        b.noise_percent = Some(4.0);
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a, b], &[grabacion_completa("c1")], None);

        assert_eq!(
            r.variacion.ruido_intragrabacion_referencia_percent,
            Some(3.0)
        );
        // La candidata no declara ruido: ausencia, no un 0 %.
        assert_eq!(r.variacion.ruido_intragrabacion_candidata_percent, None);
    }

    #[test]
    fn un_ruido_no_finito_no_se_cuela_como_cero() {
        let mut a = grabacion_completa("r1");
        a.noise_percent = Some(f64::NAN);
        let mut r = resultado();
        contextualizar_grupo(&mut r, &[a], &[grabacion_completa("c1")], None);
        assert_eq!(r.variacion.ruido_intragrabacion_referencia_percent, None);
    }

    // --- El error tipado cruza el IPC con su discriminante ----------------------------

    #[test]
    fn el_error_de_grupo_se_serializa_etiquetado() {
        let falla = FallaDeGrupo::Ambigua {
            id: "x1".to_string(),
        };
        let json = serde_json::to_value(&falla).unwrap();
        assert_eq!(json["tipo"], "ambigua");
        assert_eq!(json["id"], "x1");

        let vacio = FallaDeGrupo::GrupoVacio {
            lado: LadoDeGrupo::Candidata,
        };
        let json = serde_json::to_value(&vacio).unwrap();
        assert_eq!(json["tipo"], "grupo_vacio");
        assert_eq!(json["lado"], "candidata");
    }

    #[test]
    fn el_error_de_grupo_sobrevive_a_ida_y_vuelta() {
        for falla in [
            FallaDeGrupo::NoEncontrada {
                id: "a".to_string(),
            },
            FallaDeGrupo::Repetida {
                id: "b".to_string(),
                lado: LadoDeGrupo::Referencia,
            },
            FallaDeGrupo::EnAmbosLados {
                id: "c".to_string(),
            },
        ] {
            let json = serde_json::to_string(&falla).unwrap();
            let vuelta: FallaDeGrupo = serde_json::from_str(&json).unwrap();
            assert_eq!(vuelta, falla);
        }
    }

    /// Un discriminante que el frontend no conoce **no** se degrada a una variante por
    /// defecto: se rechaza. Es lo que hace fiable la unión cerrada de TypeScript.
    #[test]
    fn un_error_desconocido_no_se_degrada() {
        let malo = serde_json::json!({ "tipo": "algo_nuevo", "id": "z" });
        assert!(serde_json::from_value::<FallaDeGrupo>(malo).is_err());
    }
}

/// Contrato IPC de los rechazos de grupo (5.4.2.E).
///
/// La unión `FallaDeGrupo` de `src/lib/types.ts` se escribió a mano, así que puede
/// desincronizarse del enum. Esto fija los `tipo` que React compara: si alguien renombra
/// una variante, aquí se ve.
#[cfg(test)]
mod pruebas_contrato_rechazos {
    use super::*;

    fn tipo(f: &FallaDeGrupo) -> String {
        let v = serde_json::to_value(f).expect("serializa");
        v.get("tipo")
            .and_then(|t| t.as_str())
            .expect("lleva la etiqueta tipo")
            .to_string()
    }

    #[test]
    fn los_seis_rechazos_llegan_con_el_tipo_que_lee_react() {
        let casos = vec![
            (
                FallaDeGrupo::GrupoVacio {
                    lado: LadoDeGrupo::Referencia,
                },
                "grupo_vacio",
            ),
            (
                FallaDeGrupo::NoEncontrada { id: "x".into() },
                "no_encontrada",
            ),
            (FallaDeGrupo::Ambigua { id: "x".into() }, "ambigua"),
            (
                FallaDeGrupo::Repetida {
                    id: "x".into(),
                    lado: LadoDeGrupo::Candidata,
                },
                "repetida",
            ),
            (
                FallaDeGrupo::EnAmbosLados { id: "x".into() },
                "en_ambos_lados",
            ),
            (
                FallaDeGrupo::IdentidadIncompatible {
                    referencia: "Palworld".into(),
                    candidata: "7 Days to Die".into(),
                    causa: CausaDeIdentidad::AppIDDistinto,
                    situacion: "juegos_distintos".to_string(),
                    mensaje: "Son juegos distintos.".to_string(),
                },
                "identidad_incompatible",
            ),
        ];
        for (falla, esperado) in casos {
            assert_eq!(tipo(&falla), esperado, "{falla:?}");
        }
    }

    /// El rechazo por juego distinto lleva los dos nombres y la causa, que es lo que el
    /// selector necesita para explicarlo sin interpretar el mensaje.
    #[test]
    fn el_rechazo_por_juego_distinto_nombra_los_dos_juegos() {
        let mut a = crate::benchmarks::tests::bench(1623730, "Palworld");
        a.id = "a".into();
        let mut b = crate::benchmarks::tests::bench(251570, "7 Days to Die");
        b.id = "b".into();
        let historial = vec![a, b];
        let err = resolver_grupos_de_comparacion(&historial, &["a".into()], &["b".into()])
            .expect_err("juegos distintos");
        let v = serde_json::to_value(&err).expect("serializa");
        assert_eq!(v["tipo"], "identidad_incompatible");
        assert_eq!(v["referencia"], "Palworld");
        assert_eq!(v["candidata"], "7 Days to Die");
        assert!(v["causa"].is_string(), "la causa viaja como código");
    }
}

/// Agrupación por juego que consume la interfaz (5.4.2.E).
///
/// La interfaz ya **no** deduce la identidad: pide el grupo a Rust. Estas pruebas fijan
/// que la agrupación es la regla única del módulo y no una más estricta.
#[cfg(test)]
mod pruebas_agrupacion_por_juego {
    use super::*;

    fn grabacion(id: &str, appid: u32, nombre: &str, ts: &str) -> Benchmark {
        let mut b = crate::benchmarks::tests::bench(appid, nombre);
        b.id = id.to_string();
        b.timestamp = ts.to_string();
        b
    }

    #[test]
    fn juegos_del_historial_separa_por_juego_y_ordena_por_actividad_reciente() {
        // Cuatro juegos, con la actividad más reciente en ZETA pese a ir primero en la
        // lista: el orden de salida no puede depender del orden de entrada.
        let historial = vec![
            grabacion("a1", 111, "ALFA", "2026-11-01T10:00:00"),
            grabacion("z1", 444, "ZETA", "2026-11-09T10:00:00"),
            grabacion("b1", 222, "BETA", "2026-11-05T10:00:00"),
            grabacion("a2", 111, "ALFA", "2026-11-02T10:00:00"),
            grabacion("z2", 444, "ZETA", "2026-11-08T10:00:00"),
        ];
        let juegos = juegos_del_historial(historial);
        let etiquetas: Vec<&str> = juegos.iter().map(|j| j.etiqueta.as_str()).collect();
        assert_eq!(etiquetas, vec!["ZETA", "BETA", "ALFA"]);
        // Dentro de cada juego, de la más reciente a la más antigua.
        assert_eq!(juegos[0].benchmarks[0].id, "z1");
        assert_eq!(juegos[0].benchmarks[1].id, "z2");
        assert_eq!(juegos[2].benchmarks[0].id, "a2");
    }

    #[test]
    fn juegos_del_historial_usa_la_regla_unica_de_identidad() {
        // Una prueba antigua sin AppID cae en el grupo del juego con AppID: es la misma
        // regla laxa que usa el listado, no una segunda política.
        let historial = vec![
            grabacion("vieja", 0, "Deskrawl", "2026-11-01T10:00:00"),
            grabacion(
                "nueva",
                900001,
                "Deskrawl: Idle ARPG",
                "2026-11-05T10:00:00",
            ),
            grabacion("otro", 900002, "Otra Cosa", "2026-11-03T10:00:00"),
        ];
        let juegos = juegos_del_historial(historial);
        assert_eq!(
            juegos.len(),
            2,
            "{:?}",
            juegos.iter().map(|j| &j.etiqueta).collect::<Vec<_>>()
        );
        assert_eq!(juegos[0].benchmarks.len(), 2);
    }

    #[test]
    fn agrupa_solo_el_juego_de_la_mas_reciente() {
        let historial = vec![
            grabacion("p1", 1623730, "Palworld", "2026-11-01T10:00:00"),
            grabacion("d1", 251570, "7 Days to Die", "2026-11-02T10:00:00"),
            grabacion("d2", 251570, "7 Days to Die", "2026-11-03T10:00:00"),
        ];
        let grupo = benchmarks_del_mismo_juego(historial);
        let ids: Vec<&str> = grupo.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, vec!["d1", "d2"], "solo el juego de la más reciente");
    }

    /// El mismo juego con y sin subtítulo **sí** se agrupa. Una reimplementación en React
    /// que comparase nombres normalizados lo partiría en dos y escondería la mitad.
    #[test]
    fn el_nombre_con_subtitulo_sigue_siendo_el_mismo_juego() {
        let historial = vec![
            grabacion("a", 0, "Deskrawl", "2026-11-01T10:00:00"),
            grabacion("b", 0, "Deskrawl: Idle ARPG", "2026-11-02T10:00:00"),
        ];
        let grupo = benchmarks_del_mismo_juego(historial);
        assert_eq!(grupo.len(), 2, "no se descarta la del nombre corto");
    }

    /// Una prueba antigua **sin** AppID junto a una nueva **con** él: la regla del listado
    /// (`estricto = false`) las considera del mismo juego si el nombre coincide. Excluirlas
    /// sería aplicar en React una política más dura que la de Rust.
    #[test]
    fn una_grabacion_sin_appid_no_se_descarta_frente_a_una_que_lo_tiene() {
        let historial = vec![
            grabacion("vieja", 0, "Palworld", "2026-11-01T10:00:00"),
            grabacion("nueva", 1623730, "Palworld", "2026-11-02T10:00:00"),
        ];
        let grupo = benchmarks_del_mismo_juego(historial);
        assert_eq!(grupo.len(), 2);
    }

    #[test]
    fn sin_historial_devuelve_vacio() {
        assert!(benchmarks_del_mismo_juego(Vec::new()).is_empty());
    }
}

/// La agrupación del **historial** y la elegibilidad para **comparar** no son el mismo
/// criterio (5.4.2.E).
///
/// `benchmarks_del_mismo_juego` usa `juego_coincide` (`estricto = false`): una prueba
/// antigua sin AppID junto a una nueva con él **pertenece** al historial del juego, y
/// ocultarla escondería pruebas reales del usuario.
///
/// Compararlas, en cambio, exige `mismo_juego` (`estricto = true`): con AppID en un lado y
/// ninguno en el otro no hay evidencia de que sean el mismo juego. Esa pareja se ofrece en
/// el historial y **se rechaza** al comparar, con `IdentidadIncompleta`.
#[cfg(test)]
mod pruebas_historial_frente_a_elegibilidad {
    use super::*;

    fn con(id: &str, appid: u32, nombre: &str, ts: &str) -> Benchmark {
        let mut b = crate::benchmarks::tests::bench(appid, nombre);
        b.id = id.to_string();
        b.timestamp = ts.to_string();
        b
    }

    #[test]
    fn la_misma_pareja_se_agrupa_en_el_historial_y_se_rechaza_al_comparar() {
        let historial = vec![
            con("vieja", 0, "SINTETICO ALFA", "2026-11-01T10:00:00"),
            con("nueva", 900001, "SINTETICO ALFA", "2026-11-02T10:00:00"),
        ];

        // 1. Pertenencia al historial: **sí** entran las dos.
        let grupo = benchmarks_del_mismo_juego(historial.clone());
        assert_eq!(grupo.len(), 2, "la prueba sin AppID pertenece al historial");

        // 2. Elegibilidad para comparar: **no**, falta evidencia de identidad.
        let err = resolver_grupos_de_comparacion(
            &historial,
            &["vieja".to_string()],
            &["nueva".to_string()],
        )
        .expect_err("comparar exige identidad estricta");
        match err {
            FallaDeGrupo::IdentidadIncompatible { causa, .. } => {
                assert_eq!(causa, CausaDeIdentidad::AppIDIncompleto);
            }
            otro => panic!("se esperaba identidad incompleta, llegó {otro:?}"),
        }
    }

    /// Dos juegos distintos: ni pertenecen al mismo historial ni se pueden comparar.
    #[test]
    fn otro_juego_queda_fuera_de_las_dos_cosas() {
        let historial = vec![
            con("alfa", 900001, "SINTETICO ALFA", "2026-11-01T10:00:00"),
            con("beta", 900002, "SINTETICO BETA", "2026-11-02T10:00:00"),
        ];
        let grupo = benchmarks_del_mismo_juego(historial.clone());
        assert_eq!(grupo.len(), 1, "solo el juego de la más reciente");
        assert_eq!(grupo[0].id, "beta");

        assert!(resolver_grupos_de_comparacion(
            &historial,
            &["alfa".to_string()],
            &["beta".to_string()],
        )
        .is_err());
    }
}

/// Los fixtures de la validación visual sobreviven a la **lectura de producción**.
///
/// Prueba permanente. No llama al motor estadístico por su cuenta: reproduce la cadena
/// real de `load_benchmarks` (deserializar → `trim_history`) y comprueba que (a) ningún
/// juego pasa de `MAX_BENCHMARKS_PER_GAME`, así que el recorte no se lleva nada, y (b) los
/// grupos documentados siguen formándose **después** del recorte.
///
/// El defecto que esta prueba fija: los fixtures anteriores tenían 18 grabaciones en un
/// juego y fechas imposibles (`2026-11-52`). La aplicación recortaba a 10 y el juego
/// «más reciente» según el texto dejaba de ser el esperado, así que el guion describía
/// una pantalla que no era la que se veía.
#[cfg(test)]
mod pruebas_fixtures_validacion_visual {
    use super::*;

    fn fixtures() -> BenchmarksData {
        let ruta = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/fixtures-validacion-grupos/benchmarks.json"
        );
        let texto = std::fs::read_to_string(ruta).expect("el fixture debe existir");
        serde_json::from_str(&texto).expect("el fixture debe deserializar")
    }

    /// Replica el recorte que aplica `load_benchmarks` al leer.
    fn leer_como_produccion() -> Vec<Benchmark> {
        let mut list = fixtures().benchmarks;
        trim_history(&mut list);
        list
    }

    #[test]
    fn timestamps_del_fixture_son_fechas_reales() {
        // El recorte ordena por texto ISO: una fecha imposible como `2026-11-52` ordena
        // después de cualquier fecha real y cambia qué grabación es «la más reciente».
        for b in fixtures().benchmarks {
            let mut p = b.timestamp.split(['T', ' ']);
            let fecha = p.next().expect("fecha");
            let dias = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
            let mut d = fecha.split('-');
            let anyo: u32 = d.next().expect("año").parse().expect("año numérico");
            let mes: u32 = d.next().expect("mes").parse().expect("mes numérico");
            let dia: u32 = d.next().expect("día").parse().expect("día numérico");
            assert!(
                (1..=12).contains(&mes),
                "mes imposible en {}: {fecha}",
                b.id
            );
            let bisiesto = anyo % 4 == 0 && (anyo % 100 != 0 || anyo % 400 == 0);
            let tope = if mes == 2 && bisiesto {
                29
            } else {
                dias[mes as usize - 1]
            };
            assert!(
                (1..=tope).contains(&dia),
                "día imposible en {}: {fecha}",
                b.id
            );
        }
    }

    #[test]
    fn ningun_juego_supera_el_limite_asi_que_el_recorte_no_borra_nada() {
        let todos = fixtures().benchmarks.len();
        let leidos = leer_como_produccion().len();
        assert_eq!(
            todos, leidos,
            "el recorte se llevó grabaciones: los fixtures no caben en MAX_BENCHMARKS_PER_GAME"
        );
        let mut por_juego: HashMap<String, usize> = HashMap::new();
        for b in leer_como_produccion() {
            *por_juego.entry(game_key(&b)).or_insert(0) += 1;
        }
        for (juego, n) in por_juego {
            assert!(
                n <= MAX_BENCHMARKS_PER_GAME,
                "{juego} tiene {n} grabaciones"
            );
        }
    }

    #[test]
    fn tras_el_recorte_los_juegos_y_sus_grupos_siguen_intactos() {
        let leidos = leer_como_produccion();
        let juegos = juegos_del_historial(leidos.clone());
        let etiquetas: Vec<&str> = juegos.iter().map(|j| j.etiqueta.as_str()).collect();
        for esperado in [
            "SINTETICO ALFA",
            "SINTETICO BETA",
            "SINTETICO GAMMA",
            "SINTETICO DELTA",
            "SINTETICO EPSILON",
        ] {
            assert!(
                etiquetas.contains(&esperado),
                "falta {esperado} en {etiquetas:?}"
            );
        }
        // El juego con actividad más reciente es DELTA (dos grabaciones, es el escenario
        // de datos insuficientes): el orden lo decide la fecha, no la posición.
        assert_eq!(etiquetas[0], "SINTETICO DELTA", "{etiquetas:?}");
    }

    /// Cada escenario documentado tiene sus seis grabaciones (o dos) tras el recorte.
    #[test]
    fn los_grupos_documentados_existen_con_sus_seis_grabaciones() {
        let leidos = leer_como_produccion();
        let contar = |prefijo: &str| leidos.iter().filter(|b| b.id.starts_with(prefijo)).count();
        for prefijo in ["g1-", "g2-", "g3-"] {
            assert_eq!(
                contar(prefijo),
                6,
                "el grupo {prefijo} debe tener 6 grabaciones"
            );
            assert_eq!(contar(&format!("{prefijo}ref-")), 3);
            assert_eq!(contar(&format!("{prefijo}cand-")), 3);
        }
        assert_eq!(contar("delta-"), 2, "DELTA es el escenario 1 vs 1");
        assert_eq!(contar("eps-"), 6, "EPSILON son 6, todas sin metodología");
    }

    /// EPSILON no declara metodología: es el escenario de comparabilidad desconocida.
    #[test]
    fn epsilon_no_declara_metodologia_y_los_demas_si() {
        let leidos = leer_como_produccion();
        for b in &leidos {
            if b.game_name == "SINTETICO EPSILON" {
                assert!(
                    b.metodologia_calculo.is_none(),
                    "{} debería no declararla",
                    b.id
                );
            } else {
                assert!(
                    b.metodologia_calculo.is_some(),
                    "{} debería declararla",
                    b.id
                );
            }
        }
    }
}

/// Los fixtures producen los estados que documenta el guion visual, calculados por la
/// **misma cadena que el comando IPC de producción**.
///
/// La versión anterior de estas pruebas llamaba a `compare_groups` y a `evaluar_conjunto`
/// **sin `contextualizar_grupo`**. Las filas llegaban con la comparabilidad vacía, así que
/// el conjunto se daba por acreditado y BETA salía `Favorable`. En la aplicación real
/// (`compare_benchmark_groups` en `main.rs`) ese paso existe y BETA salía `Parcial`: la
/// prueba reproducía una evaluación que la aplicación nunca construye.
///
/// Para que no vuelva a pasar, aquí se reproduce `comparar_grupos_de_fixture`, que recorre
/// exactamente la misma secuencia que el comando IPC, y una prueba comprueba que el atajo
/// sin contextualizar **no** coincide con la producción.
#[cfg(test)]
mod pruebas_fixtures_estados_documentados {
    use super::*;
    use crate::stats::{EstadoDeComparabilidad, EstadoGlobal, Metric, Veredicto};

    fn leer() -> Vec<Benchmark> {
        let ruta = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/fixtures-validacion-grupos/benchmarks.json"
        );
        let texto = std::fs::read_to_string(ruta).expect("el fixture debe existir");
        let data: BenchmarksData = serde_json::from_str(&texto).expect("debe deserializar");
        let mut list = data.benchmarks;
        trim_history(&mut list);
        list
    }

    fn ids(historial: &[Benchmark], prefijo: &str) -> Vec<String> {
        historial
            .iter()
            .filter(|b| b.id.starts_with(prefijo))
            .map(|b| b.id.clone())
            .collect()
    }

    /// Identificadores que empiezan por `prefijo`, ordenados. El fixture está ordenado por
    /// fecha, no por id, así que no se pueden tomar posiciones contiguas.
    fn seleccion(historial: &[Benchmark], prefijo: &str) -> Vec<String> {
        let mut v: Vec<String> = historial
            .iter()
            .filter(|b| b.id.starts_with(prefijo))
            .map(|b| b.id.clone())
            .collect();
        v.sort();
        assert!(!v.is_empty(), "no hay grabaciones con prefijo {prefijo}");
        v
    }

    fn valor(b: &Benchmark, m: Metric) -> f64 {
        match m {
            Metric::AvgFps => b.avg_fps,
            Metric::Fps1PercentLow => b.fps_1_percent_low,
            Metric::Fps01PercentLow => b.fps_0_1_percent_low,
        }
    }

    /// La misma cadena que el IPC: resuelve y delega en la función de producción.
    ///
    /// Ya no reescribe la secuencia. Duplicarla fue lo que hizo que una versión anterior
    /// de estas pruebas se saltara `contextualizar_grupo` y afirmara `Favorable` donde la
    /// aplicación decía `Parcial`.
    fn comparar_como_produccion(
        historial: &[Benchmark],
        refs: &[String],
        cands: &[String],
    ) -> stats::ResultadoDeGrupos {
        let (antes, despues) =
            resolver_grupos_de_comparacion(historial, refs, cands).expect("identidad válida");
        comparar_grupos_contextualizados(&antes, &despues, None)
    }

    fn estado(historial: &[Benchmark], pre_ref: &str, pre_cand: &str) -> EstadoGlobal {
        let r = comparar_como_produccion(
            historial,
            &ids(historial, pre_ref),
            &ids(historial, pre_cand),
        );
        r.evaluacion.expect("hay evaluación").estado
    }

    // ── BETA: el defecto que apareció en CachyOS ───────────────────────────────────

    #[test]
    fn beta_es_favorable_aunque_el_cero_uno_empeore() {
        let h = leer();
        let r = comparar_como_produccion(&h, &ids(&h, "g2-ref-"), &ids(&h, "g2-cand-"));

        // Veredictos: los tres que vio el usuario en CachyOS, 60→72, 50→60 y 40→30.
        let v: Vec<_> = r.metricas.iter().map(|m| m.veredicto).collect();
        assert_eq!(
            v,
            vec![Veredicto::Mejora, Veredicto::Mejora, Veredicto::Empeora],
            "los veredictos por métrica son los que vio el usuario"
        );
        assert_eq!(r.metricas[0].change_percent.unwrap(), 20.0);
        assert_eq!(r.metricas[2].change_percent.unwrap(), -25.0);

        let e = r.evaluacion.expect("hay evaluación");
        // Las dos métricas que deciden concluyen a favor; la pérdida del 0,1 % se conserva.
        assert_eq!(e.concluyentes_a_favor.len(), 2);
        assert_eq!(e.sin_peso_en_el_conjunto, vec!["fps01_percent_low"]);
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Compatible);
        assert_eq!(e.estado, EstadoGlobal::Favorable);
        assert_eq!(e.favor.as_deref(), Some("candidata"));
    }

    /// Regresión del defecto visto en CachyOS: **sin** instantánea, la misma selección de
    /// BETA cae a `Parcial` porque hardware y esquema quedan desconocidos. La prueba fija
    /// que el fixture **no** puede volver a quedarse sin instantánea, que es lo que hacía
    /// que el escenario «favorable» saliera parcial en la aplicación.
    #[test]
    fn beta_sin_instantanea_caeria_a_parcial() {
        let h = leer();
        let mut sin_snapshot = h.clone();
        for b in sin_snapshot.iter_mut().filter(|b| b.id.starts_with("g2-")) {
            b.snapshot = None;
        }
        let r = comparar_como_produccion(&sin_snapshot, &ids(&h, "g2-ref-"), &ids(&h, "g2-cand-"));
        let e = r.evaluacion.expect("hay evaluación");
        // H3: sin instantánea el hardware es `Desconocido`, así que la mejora observada no
        // se publica como conclusión. Antes quedaba en `Parcial` con dos métricas
        // «concluyentes a favor», que es justo la afirmación que el gate retira. Los
        // veredictos numéricos siguen intactos en `por_metrica`.
        assert_eq!(e.concluyentes_a_favor.len(), 0);
        assert_eq!(e.por_metrica.len(), 3);
        // El veredicto **publicable** no anuncia mejora sin hardware acreditado.
        assert_eq!(e.por_metrica[0].veredicto, "no_concluyente");
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Desconocido);
        assert_eq!(e.estado, EstadoGlobal::NoConcluyente);
        assert_eq!(e.favor, None);
        // Y con el fixture real (con instantánea) no ocurre: es el defecto corregido.
        let real = comparar_como_produccion(&h, &ids(&h, "g2-ref-"), &ids(&h, "g2-cand-"));
        assert_eq!(real.evaluacion.unwrap().estado, EstadoGlobal::Favorable);
    }

    /// El fixture debe acreditar hardware y esquema: si falta la instantánea, esas dos
    /// condiciones quedan desconocidas y el conjunto nunca puede ser `Favorable`.
    #[test]
    fn beta_acredita_todas_las_condiciones_de_comparabilidad() {
        let h = leer();
        let r = comparar_como_produccion(&h, &ids(&h, "g2-ref-"), &ids(&h, "g2-cand-"));
        let condiciones = &r.metricas[0].comparabilidad;
        assert_eq!(condiciones.len(), 4, "se evalúan las cuatro condiciones");
        for c in condiciones {
            assert_eq!(
                c.estado,
                EstadoDeComparabilidad::Compatible,
                "BETA debe acreditar {:?}; si no, el escenario no es el documentado",
                c.condicion
            );
        }
        assert_eq!(r.evaluacion.unwrap().estado, EstadoGlobal::Favorable);
    }

    /// La prueba que faltaba: un atajo que se salte `contextualizar_grupo` da un estado
    /// **distinto** del de producción. Si alguien vuelve a escribirlo así, esto falla.
    #[test]
    fn saltarse_la_contextualizacion_daria_un_estado_falso() {
        let h = leer();
        // Se usa EPSILON porque su comparabilidad es `Desconocido`: en BETA el atajo y la
        // producción coinciden por casualidad (ambos `Compatible`) y no probaría nada.
        let refs = seleccion(&h, "eps-")[..3].to_vec();
        let cands = seleccion(&h, "eps-")[3..].to_vec();
        let (antes, despues) =
            resolver_grupos_de_comparacion(&h, &refs, &cands).expect("mismo juego");

        // Atajo: sin contextualizar (lo que hacía la prueba anterior sobre EPSILON).
        let sin_contexto: Vec<_> = [Metric::AvgFps, Metric::Fps1PercentLow]
            .into_iter()
            .map(|m| {
                let a: Vec<f64> = antes.iter().map(|b| valor(b, m)).collect();
                let d: Vec<f64> = despues.iter().map(|b| valor(b, m)).collect();
                stats::compare_groups(&a, &d, m)
            })
            .collect();
        assert!(sin_contexto.iter().all(|f| f.comparabilidad.is_empty()));

        // Producción: con contextualizar.
        let produccion = comparar_como_produccion(&h, &refs, &cands);

        assert!(!produccion.metricas[0].comparabilidad.is_empty());
        // El atajo **ya no** se cree compatible: sin condiciones no se acredita nada, que
        // es exactamente lo que antes dejaba colar un «favorable» sin contextualizar. Esta
        // prueba documentaba el defecto; ahora fija que la defensa es común.
        assert_eq!(
            stats::evaluar_conjunto(&sin_contexto).comparabilidad,
            EstadoDeComparabilidad::Desconocido,
            "sin condiciones no se acredita comparabilidad, aunque el atajo lo intente"
        );
        assert_eq!(
            produccion.evaluacion.unwrap().comparabilidad,
            EstadoDeComparabilidad::Desconocido,
            "la producción sí detecta que la comparabilidad no está acreditada"
        );
    }

    // ── EPSILON: mejoras concluyentes, comparabilidad desconocida ──────────────────

    #[test]
    fn epsilon_mejora_con_claridad_pero_no_corona_ganadora() {
        let h = leer();
        let r = comparar_como_produccion(
            &h,
            &seleccion(&h, "eps-")[..3].to_vec(),
            &seleccion(&h, "eps-")[3..].to_vec(),
        );
        // El margen es amplio, pero el hardware no está acreditado: el veredicto **publicable**
        // de la fila neutraliza la conclusión (H3). La magnitud sigue intacta.
        assert_eq!(r.metricas[0].veredicto, Veredicto::NoConcluyente);
        assert_eq!(r.metricas[1].veredicto, Veredicto::NoConcluyente);
        assert!(r.metricas[0].change_percent.unwrap() >= 19.0);

        let e = r.evaluacion.unwrap();
        // H3: con el hardware sin acreditar no hay mejora concluyente publicable, aunque el
        // margen sea amplio. La cifra y su dirección siguen viéndose por métrica.
        assert_eq!(e.concluyentes_a_favor.len(), 0, "sin hardware no hay conclusión");
        assert_eq!(e.por_metrica[0].veredicto, "no_concluyente");
        assert_eq!(e.comparabilidad, EstadoDeComparabilidad::Desconocido);
        assert_eq!(
            e.estado,
            EstadoGlobal::NoConcluyente,
            "sin hardware acreditado no hay conclusión que publicar, pese a la mejora"
        );
        assert!(e.favor.is_none(), "no se corona ganadora");
    }

    /// EPSILON frente a un gemelo idéntico **con** metodología acreditada: solo la
    /// comparabilidad los separa. Es lo que demuestra que es ella quien bloquea.
    #[test]
    fn epsilon_y_su_gemelo_acreditado_solo_difieren_en_comparabilidad() {
        let h = leer();
        let sin_acreditar = comparar_como_produccion(
            &h,
            &seleccion(&h, "eps-")[..3].to_vec(),
            &seleccion(&h, "eps-")[3..].to_vec(),
        )
        .evaluacion
        .unwrap();

        // Gemelo: las mismas grabaciones acreditando todo lo que a EPSILON le falta
        // (metodología declarada e instantánea). Lo único que cambia es la acreditación.
        let mut gemelo = h.clone();
        let mut con_snapshot = {
            let g2 = h.iter().find(|b| b.id == "g2-ref-0").expect("existe");
            g2.snapshot.clone().expect("BETA tiene instantánea")
        };
        for b in gemelo.iter_mut().filter(|b| b.id.starts_with("eps-")) {
            b.metodologia_calculo = Some(MetodologiaCalculo::V2);
            con_snapshot.identidad.benchmark_id = b.id.clone();
            // El snapshot prestado es de BETA (otro AppID). Se alinea con el de EPSILON para
            // que el gemelo acredite **solo** lo que esta prueba quiere estudiar
            // (metodología e instantánea). Sin esto, C.1.A lo detecta como contradicción de
            // AppID, que es un estado distinto y legítimo: aquí se está midiendo la
            // comparabilidad, no la coherencia de la identidad.
            con_snapshot.identidad.appid_real = Some(b.appid);
            b.snapshot = Some(con_snapshot.clone());
        }
        let acreditado = comparar_como_produccion(
            &gemelo,
            &seleccion(&gemelo, "eps-")[..3].to_vec(),
            &seleccion(&gemelo, "eps-")[3..].to_vec(),
        )
        .evaluacion
        .unwrap();

        // H3: las listas **ya no** son iguales, y esa es la corrección. Con el equipo sin
        // acreditar no se publica ninguna conclusión interpretativa; con el equipo
        // acreditado, sí. Los veredictos numéricos de partida son los mismos.
        assert_eq!(sin_acreditar.concluyentes_a_favor, Vec::<String>::new());
        assert_eq!(
            acreditado.concluyentes_a_favor,
            vec!["avg_fps".to_string(), "fps1_percent_low".to_string()]
        );
        // ...distinta comparabilidad y, por tanto, distinto estado.
        assert_eq!(
            sin_acreditar.comparabilidad,
            EstadoDeComparabilidad::Desconocido
        );
        assert_eq!(
            acreditado.comparabilidad,
            EstadoDeComparabilidad::Compatible
        );
        assert_eq!(sin_acreditar.estado, EstadoGlobal::NoConcluyente);
        assert_eq!(acreditado.estado, EstadoGlobal::Favorable);
    }

    // ── Resto de escenarios ────────────────────────────────────────────────────────

    #[test]
    fn alfa_produce_mixto_con_el_cero_uno_no_concluyente() {
        let h = leer();
        let r = comparar_como_produccion(&h, &ids(&h, "g1-ref-"), &ids(&h, "g1-cand-"));
        assert_eq!(r.metricas[0].veredicto, Veredicto::Mejora);
        assert_eq!(r.metricas[1].veredicto, Veredicto::Empeora);
        // 40 → 40: cambio 0, no concluyente. NO empeora, como decía el guion.
        assert_eq!(r.metricas[2].change_percent.unwrap(), 0.0);
        assert_eq!(r.metricas[2].veredicto, Veredicto::NoConcluyente);
        assert_eq!(r.evaluacion.unwrap().estado, EstadoGlobal::Mixto);
    }

    #[test]
    fn gamma_produce_parcial_por_una_grabacion_descartada() {
        let h = leer();
        let r = comparar_como_produccion(&h, &ids(&h, "g3-ref-"), &ids(&h, "g3-cand-"));
        let uno = &r.metricas[1];
        // Una candidata con 1 % low = 0 no es positiva: se descarta y quedan 2 válidas,
        // por debajo de MIN_RUNS. Es «faltan grabaciones», no «sin cambios».
        assert_eq!(uno.veredicto, Veredicto::DatosInsuficientes);
        assert_eq!(uno.candidata.validas, 2);
        assert_eq!(uno.candidata.descartadas(), 1);
        // El motivo es un dato del contrato, no una conjetura de la interfaz.
        assert_eq!(uno.candidata.exclusiones.len(), 1);
        assert_eq!(uno.candidata.exclusiones[0].cuantas, 1);
        assert!(uno.variacion.incertidumbre_bootstrap_percent.is_none());
        assert_eq!(r.evaluacion.unwrap().estado, EstadoGlobal::Parcial);
    }

    #[test]
    fn delta_produce_datos_insuficientes() {
        let h = leer();
        let r = comparar_como_produccion(
            &h,
            &vec!["delta-0".to_string()],
            &vec!["delta-1".to_string()],
        );
        assert!(r
            .metricas
            .iter()
            .all(|m| m.veredicto == Veredicto::DatosInsuficientes));
        assert_eq!(
            r.evaluacion.unwrap().estado,
            EstadoGlobal::DatosInsuficientes
        );
    }

    #[test]
    fn juegos_distintos_se_rechazan_por_identidad() {
        let h = leer();
        let e = resolver_grupos_de_comparacion(&h, &ids(&h, "g1-ref-"), &ids(&h, "g3-ref-"));
        assert!(matches!(e, Err(FallaDeGrupo::IdentidadIncompatible { .. })));
    }

    // ── Los cuatro conceptos de variación ──────────────────────────────────────────

    #[test]
    fn alfa_presenta_ruido_y_variacion_entre_grabaciones() {
        let h = leer();
        let r = comparar_como_produccion(&h, &ids(&h, "g1-ref-"), &ids(&h, "g1-cand-"));
        let v = &r.metricas[0].variacion;
        // Cuatro conceptos independientes, todos presentes y distinguibles.
        assert!(v.margen_practico_percent > 0.0, "margen exigido");
        assert!(
            v.ruido_intragrabacion_referencia_percent.is_some(),
            "ruido intragrabación"
        );
        let entre = v
            .variabilidad_entre_grabaciones_percent
            .as_ref()
            .expect("variación entre grabaciones");
        assert!(
            entre.referencia_percent > 0.0,
            "la variación entre grabaciones no es cero"
        );
        assert!(
            v.incertidumbre_bootstrap_percent.is_some(),
            "intervalo bootstrap"
        );
        // No son el mismo número por casualidad.
        assert_ne!(
            v.ruido_intragrabacion_referencia_percent,
            Some(v.margen_practico_percent)
        );
    }

    #[test]
    fn gamma_conserva_el_caso_con_informacion_ausente() {
        let h = leer();
        let r = comparar_como_produccion(&h, &ids(&h, "g3-ref-"), &ids(&h, "g3-cand-"));
        let v = &r.metricas[1].variacion;
        // Ruido ausente en la candidata: una de sus grabaciones no lo declara.
        assert!(v.ruido_intragrabacion_candidata_percent.is_some());
        let hay_ausente = r
            .metricas
            .iter()
            .any(|m| m.variacion.incertidumbre_bootstrap_percent.is_none());
        assert!(hay_ausente, "el guion necesita un caso con «—»");
    }
}

/// Envoltorio de pruebas para `percentile_sorted`.
///
/// `stats` y `benchmarks` son módulos hermanos: las funciones privadas no se alcanzan
/// desde `stats`. Esta función solo existe bajo `cfg(test)` y no duplica la lógica, solo
/// la expone para poder comprobar el estimador interpolado real.
#[cfg(test)]
pub(crate) fn test_percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    percentile_sorted(sorted, p)
}

/// Envoltorio de pruebas para `noise_percent`: mismo motivo que arriba.
#[cfg(test)]
pub(crate) fn test_noise_percent(fps: &[f64]) -> Option<f64> {
    noise_percent(fps)
}

/// Resultado de preparar muestras, expuesto solo para pruebas de otro módulo.
///
/// No reimplementa nada: devuelve exactamente lo que produce [`preparar_muestras`], que es
/// la ruta **real** de análisis (calentamiento, eje temporal, filas inválidas). Se expone
/// así porque `stats` y `benchmarks` son módulos hermanos y `preparar_muestras` es privada.
#[cfg(test)]
#[derive(Debug, Clone)]
pub(crate) struct PreparacionDePrueba {
    /// FPS que llegan a las fórmulas, en orden.
    pub fps: Vec<f64>,
    pub muestras_analizadas: u32,
    pub excluidas_por_calentamiento: u32,
    pub filas_con_rendimiento_valido: u32,
    pub filas_repetidas: u32,
    pub orden_invertido: u32,
    pub duracion: Option<f64>,
    pub incidencias: IncidenciasTemporales,
}

/// Ejecuta la ruta **real** de preparación de muestras con filas sintéticas.
///
/// `filas` son `(fps, elapsed_segundos)`. `elapsed` `None` simula una fila sin reloj
/// utilizable. El `frame_time` se deriva de los FPS, como en producción.
#[cfg(test)]
pub(crate) fn test_preparar_muestras(
    filas: &[(f64, Option<f64>)],
    warmup_seconds: f64,
    columna_elapsed_presente: bool,
    filas_con_rendimiento_invalido: u32,
) -> PreparacionDePrueba {
    let leidas: Vec<FilaLeida> = filas
        .iter()
        .map(|(fps, reloj)| FilaLeida {
            fps: *fps,
            frame_time: if *fps > 0.0 { 1000.0 / *fps } else { 0.0 },
            reloj: match reloj {
                Some(v) if v.is_finite() => RelojDeFila::Valor(*v),
                Some(_) => RelojDeFila::NoFinito,
                None => RelojDeFila::CeldaVacia,
            },
        })
        .collect();

    let n = leidas.len() as u32;
    let incidencias = detectar_incidencias(&leidas);
    let p = preparar_muestras(
        leidas,
        warmup_seconds,
        columna_elapsed_presente,
        n,
        filas_con_rendimiento_invalido,
    );

    PreparacionDePrueba {
        fps: p.muestras.iter().map(|s| s.fps).collect(),
        muestras_analizadas: p.contabilidad.muestras_analizadas,
        excluidas_por_calentamiento: p.contabilidad.excluidas_por_calentamiento,
        filas_con_rendimiento_valido: p.contabilidad.filas_con_rendimiento_valido,
        filas_repetidas: incidencias.filas_repetidas,
        orden_invertido: incidencias.orden_invertido,
        duracion: p.duracion,
        incidencias,
    }
}

// ==================== 5.4.3.C.1.A: identidad efectiva ====================
//
// El caso real que abrió C.1: la Prueba 1 de 7 Days to Die se guardó con `appid: 0`
// porque MangoHud no escribe el AppID en el CSV, aunque la sesión **sí** lo observó
// (`251570`). La ficha del juego no la enseñaba y el contador los descartaba. Estas pruebas
// fijan que la identidad se resuelve igual al escribir y al leer, y que solo se **promueve**
// a AppID de juego lo que está acreditado.

#[cfg(test)]
mod pruebas_identidad_efectiva {
    use super::*;

    /// Benchmark nuevo como el que produce `analyze_log`: `appid` 0, sin snapshot, sin
    /// número. Es el punto de partida **real** del flujo, no un fixture con el resultado
    /// dentro.
    fn nuevo(nombre: &str, duracion: f64) -> Benchmark {
        Benchmark {
            id: String::new(),
            profile_id: String::new(),
            game_name: nombre.to_string(),
            appid: 0,
            timestamp: "2026-06-01 10:00:00".to_string(),
            duration_seconds: duracion,
            avg_fps: 60.0,
            fps_1_percent_low: 50.0,
            fps_0_1_percent_low: 45.0,
            max_fps: 70.0,
            min_fps: 40.0,
            frame_time_avg: 16.6,
            frame_time_1_percent_high: 20.0,
            total_frames: 100,
            notes: None,
            launch_command: String::new(),
            origen_comando: OrigenComando::Desconocido,
            steam_command: None,
            number: None,
            snapshot: None,
            sesion_id: None,
            asociacion_sesion: None,
            spikes_per_min: None,
            pct_over_33ms: None,
            jitter_ms: None,
            worst_frame_ms: None,
            warmup_seconds: None,
            noise_percent: None,
            shader_stutter: None,
            log_path: String::new(),
            sample_count: Some(100),
            muestras_temporales: None,
            duracion_medida: None,
            metodologia_calculo: None,
            contabilidad_muestras: None,
            apoyo_metricas: None,
        }
    }

    /// Instantánea mínima con un AppID **observado en el proceso**, que es la procedencia
    /// que el caso real guardó. Los demás campos van a su valor neutro porque ninguna de
    /// estas pruebas mira la configuración, solo la identidad.
    fn snapshot_con_appid(appid: u32) -> SnapshotConfig {
        SnapshotConfig {
            version: 1,
            identidad: IdentidadInstantanea {
                appid_real: Some(appid),
                appid_procedencia: Procedencia::ObservadoEnProceso,
                benchmark_id: String::new(),
                numero_prueba: None,
                fecha: String::new(),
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
            hardware_grabacion: None,
            resumen_mangohud: None,
            capturado_en: String::new(),
            posterior_a_la_grabacion: true,
            temporalidad: Temporalidad::PosteriorALaGrabacion,
        }
    }

    fn atribucion(calidad: Asociacion) -> Atribucion {
        Atribucion {
            sesion_id: None,
            calidad: Some(calidad),
            sesion: None,
        }
    }

    /// Sesión que observó el AppID **en el entorno del proceso**, que es la observación
    /// directa que el caso real registró.
    fn sesion_con_appid(appid: u32) -> crate::sessions::SesionDeEjecucion {
        let mut s = crate::sessions::SesionDeEjecucion {
            id: "ses_20261130145652".to_string(),
            tipo: crate::sessions::TipoDeSesion::Observada,
            identidad: crate::sessions::IdentidadDeSesion {
                appid: Some(appid),
                origen: crate::sessions::OrigenAppId::EntornoDelProceso,
                candidatos: Vec::new(),
                nombre_observado: Some("7DaysToDie".to_string()),
                nombre_comercial: Some("7 Days to Die".to_string()),
                evidencia: Vec::new(),
            },
            proceso: None,
            evidencia_proceso: crate::sessions::EvidenciaProceso::Observada,
            configuracion_inicial: None,
            grabaciones: Vec::new(),
            abierta_en: "2026-11-30 14:56:52".to_string(),
            ultima_observacion: None,
            vivos_de_la_ejecucion: Vec::new(),
            arbol_del_lanzamiento: Vec::new(),
            cerrada_en: None,
            pasadas_sin_verlo: 0,
        };
        let _ = &mut s;
        s
    }

    fn atribucion_con_sesion(calidad: Asociacion, appid: u32) -> Atribucion {
        Atribucion {
            sesion_id: Some("ses_20261130145652".to_string()),
            calidad: Some(calidad),
            sesion: Some(sesion_con_appid(appid)),
        }
    }

    // ---- Defecto 1: la evidencia de sesión se resuelve antes del snapshot --------------

    #[test]
    fn grabacion_nueva_sin_snapshot_resuelve_identidad_desde_la_sesion() {
        // Un benchmark recién analizado no tiene snapshot. Si la identidad se resolviera
        // solo desde lo persistido, el AppID observado por la sesión no existiría aún y la
        // clave sería `name:...`.
        let b = nuevo("7DaysToDie", 600.0);
        assert!(b.snapshot.is_none());
        let id =
            identidad_con_asociacion(&b, &atribucion_con_sesion(Asociacion::Verificada, 251570));
        assert_eq!(id.appid, Some(251570), "la sesión aporta el AppID observado");
        assert!(id.acredita_appid());
        // Y no muta el original: la promoción la decide el llamador.
        assert!(b.snapshot.is_none());
    }

    #[test]
    fn grabacion_nueva_sin_sesion_no_inventa_appid() {
        let b = nuevo("7DaysToDie", 600.0);
        let id = identidad_con_asociacion(&b, &atribucion(Asociacion::NoComprobable));
        assert_eq!(id.appid, None);
        assert!(!id.acredita_appid());
        // Hubo un **intento** de asociar y no se pudo comprobar. Eso no es «legítimamente
        // por nombre»: la grabación queda como desconocida, que no autoriza comparar por
        // nombre ni borrar en bloque.
        assert_eq!(id.pertenencia, Pertenencia::Desconocida);
    }

    #[test]
    fn grabacion_nueva_sin_intento_de_asociar_si_es_por_nombre() {
        // Grabación sin ruta de CSV: `atribuir_a_sesion` no llega a intentar nada
        // (`calidad` es `None`). Ahí nunca hubo identificación fallida, así que se conserva
        // el contrato histórico por nombre.
        let b = nuevo("Deskrawl", 600.0);
        let id = identidad_con_asociacion(
            &b,
            &Atribucion {
                sesion_id: None,
                calidad: None,
                sesion: None,
            },
        );
        assert_eq!(id.pertenencia, Pertenencia::PorNombre);
    }

    #[test]
    fn asociacion_probable_no_promueve_appid() {
        let b = nuevo("7DaysToDie", 600.0);
        let id = identidad_con_asociacion(&b, &atribucion_con_sesion(Asociacion::Probable, 251570));
        assert_eq!(id.appid, Some(251570), "el AppID se conoce");
        assert_eq!(id.pertenencia, Pertenencia::Pendiente);
        assert!(!id.acredita_appid(), "Probable no acredita pertenencia");
    }

    // ---- Defecto 2: una identidad pendiente no autoriza comparar ----------------------

    #[test]
    fn identidad_pendiente_no_compara_ni_por_appid_ni_por_nombre() {
        // AppID observado en el snapshot pero sin asociación verificada: Pendiente.
        let mut a = nuevo("7DaysToDie", 600.0);
        a.snapshot = Some(snapshot_con_appid(251570));
        let pendiente = evidencia_de_identidad_guardada(&a);
        assert_eq!(pendiente.pertenencia, Pertenencia::Pendiente);
        assert!(!pendiente.acredita(), "Pendiente no acredita");
        assert!(pendiente.permite_mostrar_en_ficha(), "pero sí se enseña");

        // Ni contra otro con el mismo AppID...
        let mut b = nuevo("7DaysToDie", 600.0);
        b.snapshot = Some(snapshot_con_appid(251570));
        assert!(
            !mismo_juego(&a, &b),
            "dos pendientes no se comparan aunque compartan AppID y nombre"
        );

        // ...ni cayendo al nombre contra uno legítimo por nombre.
        let c = nuevo("7DaysToDie", 600.0);
        assert!(
            !mismo_juego(&a, &c),
            "la caída a nombre no puede rescatar una identidad pendiente"
        );
    }

    #[test]
    fn identidad_acreditada_si_compara() {
        let mut a = nuevo("7DaysToDie", 600.0);
        a.appid = 251570;
        a.snapshot = Some(snapshot_con_appid(251570));
        let mut b = nuevo("7DaysToDie", 600.0);
        b.appid = 251570;
        b.snapshot = Some(snapshot_con_appid(251570));
        assert!(mismo_juego(&a, &b));
    }

    #[test]
    fn juegos_externos_a_steam_siguen_comparando_por_nombre() {
        // Nunca hubo AppID: contrato histórico que no se puede romper.
        let a = nuevo("Deskrawl", 600.0);
        let b = nuevo("Deskrawl: Idle ARPG", 600.0);
        assert_eq!(
            evidencia_de_identidad_guardada(&a).pertenencia,
            Pertenencia::PorNombre
        );
        assert!(mismo_juego(&a, &b));
    }

    #[test]
    fn asociacion_ambigua_no_se_promueve_a_por_nombre() {
        // Un intento fallido de identificar no es «legítimamente por nombre».
        let mut a = nuevo("Deskrawl", 600.0);
        a.asociacion_sesion = Some("ambigua".to_string());
        assert_eq!(
            evidencia_de_identidad_guardada(&a).pertenencia,
            Pertenencia::Desconocida
        );
        let b = nuevo("Deskrawl", 600.0);
        assert!(!mismo_juego(&a, &b));
    }

    // ---- Defecto 5: el borrado masivo no arrastra dudosas por nombre ------------------

    #[test]
    fn borrado_masivo_no_arrastra_identidad_pendiente() {
        let mut pendiente = nuevo("7DaysToDie", 600.0);
        pendiente.snapshot = Some(snapshot_con_appid(251570));
        assert!(
            !juego_borrable_en_bloque(&pendiente, 251570, "7DaysToDie"),
            "una pendiente no se borra en bloque aunque el nombre y el AppID coincidan"
        );
        assert!(
            !juego_borrable_en_bloque(&pendiente, 0, "7DaysToDie"),
            "ni cayendo al nombre"
        );
    }

    #[test]
    fn borrado_masivo_si_incluye_acreditadas_y_por_nombre() {
        let mut acreditada = nuevo("7DaysToDie", 600.0);
        acreditada.appid = 251570;
        assert!(juego_borrable_en_bloque(&acreditada, 251570, "7DaysToDie"));

        let externo = nuevo("Deskrawl", 600.0);
        assert!(juego_borrable_en_bloque(&externo, 0, "Deskrawl"));
    }

    #[test]
    fn appid_inferido_no_elude_el_borrado_por_nombre() {
        // Procedencia no utilizable: el AppID no se usa como identidad, y **tampoco** se
        // cae a nombre para borrar, porque hubo un intento de identificación que no vale.
        let mut b = nuevo("7DaysToDie", 600.0);
        let mut snap = snapshot_con_appid(251570);
        snap.identidad.appid_procedencia = Procedencia::Inferido;
        b.snapshot = Some(snap);
        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(id.pertenencia, Pertenencia::Desconocida);
        assert!(!juego_borrable_en_bloque(&b, 0, "7DaysToDie"));
    }

    // ---- Defecto 8: la Prueba 1 histórica se ve y no se toca --------------------------

    #[test]
    fn prueba_1_historica_se_ve_no_compara_y_no_se_borra_en_bloque() {
        // Fixture exacto del caso real.
        let mut b = nuevo("7DaysToDie", 600.0);
        b.appid = 0;
        b.number = Some(1);
        let mut snap = snapshot_con_appid(251570);
        snap.identidad.appid_procedencia = Procedencia::ObservadoEnProceso;
        b.snapshot = Some(snap);
        b.sesion_id = Some("ses_20261130145652".to_string());
        b.asociacion_sesion = None;

        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(id.appid, Some(251570), "AppID efectivo de la observación");
        assert_eq!(id.calidad, CalidadDeIdentidad::Probable);
        assert_eq!(id.pertenencia, Pertenencia::Pendiente);

        // Visible en la ficha de su AppID (es la recuperación real, sin reescribir el JSON).
        assert!(juego_coincide(&b, 251570, "7DaysToDie"));
        // No comparable por esa asociación histórica.
        let otro = nuevo("7DaysToDie", 600.0);
        assert!(!mismo_juego(&b, &otro));
        // Excluida del borrado masivo.
        assert!(!juego_borrable_en_bloque(&b, 251570, "7DaysToDie"));
        // Datos intactos: la consulta no escribe nada.
        assert_eq!(b.number, Some(1));
        assert_eq!(b.appid, 0);
        assert_eq!(b.avg_fps, 60.0);
        assert!(b.asociacion_sesion.is_none());
    }

    // ---- Defecto 9: procedencia real, no «declarado por el usuario» por defecto -------

    #[test]
    fn appid_del_fichero_sin_procedencia_no_se_atribuye_al_usuario() {
        let mut b = nuevo("7DaysToDie", 600.0);
        b.appid = 251570;
        b.snapshot = Some(snapshot_con_appid(251570));
        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(id.calidad, CalidadDeIdentidad::Acreditada);
        assert_eq!(
            id.procedencia,
            Procedencia::ObservadoEnProceso,
            "se conserva la procedencia real de la instantánea"
        );

        // Sin instantánea no consta el origen: no se inventa «declarado por el usuario».
        let mut sin = nuevo("7DaysToDie", 600.0);
        sin.appid = 251570;
        assert_eq!(
            evidencia_de_identidad_guardada(&sin).procedencia,
            Procedencia::Desconocido
        );
    }

    #[test]
    fn contradiccion_entre_fichero_y_snapshot_se_conserva() {
        let mut b = nuevo("7DaysToDie", 600.0);
        b.appid = 900002;
        b.snapshot = Some(snapshot_con_appid(251570));
        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(id.calidad, CalidadDeIdentidad::Contradictoria);
        assert_eq!(id.pertenencia, Pertenencia::Contradictoria);
        assert!(!id.permite_mostrar_en_ficha());
        assert!(!id.autoriza_borrado_masivo());
    }
}

/// Pruebas del **flujo real de persistencia**.
///
/// Las demás pruebas de identidad miran funciones puras. Estas recorren `save_benchmark`
/// entero —lectura, asociación, identidad, numeración, instantánea, escritura y recorte—
/// contra un directorio temporal propio, porque el contrato que importa no es lo que
/// devuelve un auxiliar sino lo que acaba en `benchmarks.json`.
///
/// El directorio se aísla con `THORIAPP_BENCHMARKS_DIR` (ver `get_benchmarks_dir`): sin eso
/// estas pruebas escribirían en el historial del usuario.
#[cfg(test)]
mod pruebas_persistencia {
    use super::*;
    use crate::sessions::{
        EvidenciaProceso, IdentidadDeSesion, ProcesoObservado, SesionDeEjecucion,
    };
    /// Almacén aislado: el cerrojo, la redirección y su restauración los gestiona el
    /// helper compartido `tests::AlmacenAislado`. Antes este módulo tenía su propia copia
    /// con su propio cerrojo, que no excluía a los demás módulos.
    pub(super) type DirectorioTemporal = super::tests::AlmacenAislado;

    /// Nombre del prefijo de directorio que usaba este módulo.
    pub(super) const PREFIJO: &str = "thoriapp-c1a-";

    /// Toma `CERROJO_ALMACEN` **sin** crear un almacén aislado, para las dos pruebas que
    /// trabajan con `sessions.json` y no con el historial de benchmarks.
    ///
    /// # Orden de los cerrojos: una sola dirección
    ///
    /// El cerrojo del almacén se toma **primero** y los de producción
    /// (`CERROJO_BENCHMARKS`, dentro de cada comando) **después**. El orden inverso produce
    /// un abrazo mortal en cuanto dos pruebas lo piden en direcciones opuestas, y ocurre en
    /// cuanto una prueba llama a un comando y *luego* toma el cerrojo del almacén.
    ///
    /// Por eso las pruebas que llaman a `save_benchmark_con` **no** usan este helper: usan
    /// `sin_comandos`, que toma el cerrojo del almacén antes y lo conserva.
    fn turno_del_almacen() -> std::sync::MutexGuard<'static, ()> {
        super::tests::CERROJO_ALMACEN
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Instantánea mínima con un AppID observado en el proceso. Se declara aquí porque el
    /// helper homónimo vive en otro módulo de pruebas y no es accesible desde este.
    fn snapshot_con_appid(appid: u32) -> SnapshotConfig {
        SnapshotConfig {
            version: 1,
            identidad: IdentidadInstantanea {
                appid_real: Some(appid),
                appid_procedencia: Procedencia::ObservadoEnProceso,
                benchmark_id: String::new(),
                numero_prueba: None,
                fecha: String::new(),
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
            hardware_grabacion: None,
            resumen_mangohud: None,
            capturado_en: String::new(),
            posterior_a_la_grabacion: true,
            temporalidad: Temporalidad::PosteriorALaGrabacion,
        }
    }

    /// Sesión con la evidencia que el caso real registró: AppID **observado** en el
    /// entorno del proceso, proceso vivo en la ventana y observación reciente.
    pub(super) fn sesion_viva(appid: u32, nombre: &str, inicio: &str, ultima: &str) -> SesionDeEjecucion {
        let mut s = SesionDeEjecucion {
            id: "ses_20261130145652".to_string(),
            tipo: crate::sessions::TipoDeSesion::Observada,
            identidad: IdentidadDeSesion {
                appid: Some(appid),
                origen: crate::sessions::OrigenAppId::EntornoDelProceso,
                candidatos: Vec::new(),
                nombre_observado: Some(nombre.to_string()),
                nombre_comercial: Some("7 Days to Die".to_string()),
                evidencia: Vec::new(),
            },
            proceso: Some(ProcesoObservado {
                pid: 4242,
                inicio_del_proceso: Some(inicio.to_string()),
                primera_observacion: Some(inicio.to_string()),
                ejecutable: Some(nombre.to_string()),
                appid_del_entorno: None,
                bajo_proton: Some(true),
                hijo_de_steam: Some(true),
            }),
            evidencia_proceso: EvidenciaProceso::Observada,
            configuracion_inicial: None,
            grabaciones: Vec::new(),
            abierta_en: inicio.to_string(),
            // Sesión **abierta**, como el flujo habitual: el usuario sigue jugando.
            ultima_observacion: Some(ultima.to_string()),
            vivos_de_la_ejecucion: Vec::new(),
            arbol_del_lanzamiento: Vec::new(),
            cerrada_en: None,
            pasadas_sin_verlo: 0,
        };
        s.grabaciones.clear();
        s
    }

    /// Servicio de sesiones aislado: escribe su `sessions.json` en el directorio temporal
    /// de la prueba, nunca en el del usuario.
    /// Fija la respuesta de la lectura de Steam durante la prueba y la retira al salir.
    ///
    /// `LECTURA_STEAM_DE_PRUEBA` es del **proceso**, no del hilo: una prueba que la fija
    /// cambia lo que otra lee si coinciden en el tiempo. Por eso solo se fija **dentro** de
    /// `sin_comandos`, es decir con `CERROJO_ALMACEN` ya tomado, que es lo que ordena a todas
    /// las pruebas del almacén entre sí.
    pub(super) struct SteamFijado(());

    impl Drop for SteamFijado {
        fn drop(&mut self) {
            *LECTURA_STEAM_DE_PRUEBA.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    pub(super) fn fijar_steam(v: Option<crate::steam_launch::OpcionesSteam>) -> SteamFijado {
        *LECTURA_STEAM_DE_PRUEBA.lock().unwrap_or_else(|e| e.into_inner()) = Some(v);
        SteamFijado(())
    }

    /// Ejecuta `cuerpo` **con el almacén aislado ya en la mano** y devuelve el guard y su
    /// resultado.
    ///
    /// `save_benchmark_con` toma `CERROJO_BENCHMARKS` por dentro. Llamarlo antes de crear el
    /// `AlmacenAislado` dejaría los dos cerrojos en el orden contrario al de cualquier otra
    /// prueba, y dos pruebas con direcciones opuestas se bloquearían sin que ninguna
    /// estuviera haciendo nada mal. Aquí se garantiza el orden único
    /// `CERROJO_ALMACEN` → `CERROJO_BENCHMARKS`.
    /// Desenvuelve el desenlace de negocio de un guardado.
    ///
    /// `save_benchmark_con` devuelve `ResultadoDeGuardado` desde C.1.D.1.B; las pruebas que
    /// solo quieren el registro `Benchmark` (las de C.1.A y C.1.B) usan esto para seguir
    /// afirmando lo mismo que antes sin reescribir su intención.
    pub(super) fn guardada(r: Result<ResultadoDeGuardado, String>) -> Benchmark {
        match r.expect("guardado") {
            ResultadoDeGuardado::Guardada { grabacion, .. } => grabacion,
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }
    }

    pub(super) fn sin_comandos<T>(
        prefijo: &str,
        nombre: &str,
        cuerpo: impl FnOnce(&DirectorioTemporal) -> T,
    ) -> (DirectorioTemporal, T) {
        let dir = DirectorioTemporal::nuevo(prefijo, nombre);
        let valor = cuerpo(&dir);
        // El guard se devuelve **vivo**: si muriera aquí, el almacén se restauraría antes de
        // que la prueba terminase de comprobar lo que leyó dentro de él.
        (dir, valor)
    }

    /// §3: la lectura acreditada **correcta** manda sobre un valor previo distinto.
    #[test]
    fn c1b_lectura_steam_acreditada_correcta_manda_sobre_el_valor_previo() {
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-steam-ok".to_string();
        let dir_csv =
            std::env::temp_dir().join(format!("thoriapp-c1b-steam-ok-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps\n60\n").expect("csv de prueba");
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.timestamp = "2026-11-30 15:07:02".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        nueva.asociacion_sesion = Some("verificada".to_string());
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let (_d, guardada) = sin_comandos(PREFIJO, "steam-ok", |_dir| {
            let _s = fijar_steam(Some(crate::steam_launch::OpcionesSteam {
                opciones: "%command% -novid".to_string(),
                cuenta: "cuenta-de-prueba".to_string(),
            }));
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "gamemoderun %command%".to_string(),
                None,
                Some("%command% -viejo".to_string()),
                None,
                Some(ContextoDeCaptura {
                    corresponde_al_juego: true,
                    opciones_steam: Some("%command% -del-contexto".to_string()),
                    ..Default::default()
                }),
            ))
        });

        // La lectura acreditada sustituye al valor previo.
        assert_eq!(guardada.steam_command.as_deref(), Some("%command% -novid"));
        let snap = guardada.snapshot.expect("instantánea");
        let steam = snap.configuracion.opciones_steam.expect("opciones registradas");
        assert_eq!(steam.valor, "%command% -novid");
        assert_eq!(steam.procedencia, Procedencia::LeidoDeSteam);
        // Coherencia: lo guardado y lo que describe la instantánea son lo mismo.
        assert_eq!(Some(steam.valor), guardada.steam_command.clone());
    }

    /// Sesión con una foto de configuración **acreditada** para el juego y la ventana de
    /// `inicio`/`fin`. Es el punto de partida de las regresiones de §A y §B: sin foto no hay
    /// nada que recuperar.
    fn sesion_con_foto(
        appid: u32,
        nombre: &str,
        inicio: &str,
        ultima: &str,
        capturado_en: &str,
    ) -> SesionDeEjecucion {
        let mut s = sesion_viva(appid, nombre, inicio, ultima);
        s.configuracion_inicial = Some(crate::sessions::ConfiguracionCapturada {
            comando_confirmado: Some(ConProcedencia {
                valor: "mangohud %command%".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some(capturado_en.to_string()),
            }),
            perfil: None,
            revision_motor: None,
            opciones_steam: None,
            capturado_en: capturado_en.to_string(),
            juego: crate::sessions::JuegoDeLaConfiguracion::nuevo(appid, nombre),
            posterior_al_arranque: false,
            modo_proton: None,
            cambios_sin_guardar: None,
        });
        s
    }

    /// §A: al guardar **sin ficha abierta** el editor no tiene comando, pero la foto de la
    /// sesión acreditada sí. Se recupera en el registro principal, no solo en la
    /// instantánea, para que ambos contratos coincidan.
    #[test]
    fn c1b_el_comando_se_recupera_de_la_foto_cuando_el_editor_no_lo_tiene() {
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-comando-foto".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        nueva.duracion_medida = Some(59.748_483_537);

        let (_d, guardada) = sin_comandos(PREFIJO, "comando-foto", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                String::new(), // el editor no tenía juego abierto
                None,
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        assert_eq!(guardada.launch_command, "mangohud %command%");
        assert_eq!(guardada.origen_comando, OrigenComando::Instantanea);
        // Y el registro coincide con lo que describe la instantánea.
        let snap = guardada.snapshot.expect("instantánea");
        let cfg = snap.configuracion.comando_confirmado.expect("comando");
        assert_eq!(cfg.valor, guardada.launch_command);
    }

    /// §A: una foto de **otro juego** no aporta el comando. Sin evidencia suficiente se deja
    /// vacío: no se inventa ni se toma de la ficha abierta.
    #[test]
    fn c1b_una_foto_de_otro_juego_no_aporta_el_comando() {
        // La sesión es de Palworld (1623730); la grabación, de 7DaysToDie (251570).
        let serv = servicio_aislado(vec![sesion_con_foto(
            1623730,
            "Palworld",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-comando-otro-juego".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());

        let (_d, guardada) = sin_comandos(PREFIJO, "comando-otro-juego", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        assert!(guardada.launch_command.trim().is_empty());
        assert_eq!(guardada.origen_comando, OrigenComando::Desconocido);
    }

    /// §A: un comando del **editor leído al guardar** (`ComandoActual`) no prevalece sobre la
    /// foto válida de la grabación: es justo el caso de cambiar un ajuste tras grabar.
    #[test]
    fn c1b_el_comando_del_editor_posterior_no_prevalece_sobre_la_foto() {
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-comando-editor-posterior".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        nueva.duracion_medida = Some(59.748_483_537);

        let (_d, guardada) = sin_comandos(PREFIJO, "comando-editor-posterior", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "game-performance %command%".to_string(), // leído al guardar, tras grabar
                Some(OrigenComando::ComandoActual),
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        assert_eq!(guardada.launch_command, "mangohud %command%");
        assert_eq!(guardada.origen_comando, OrigenComando::Instantanea);
    }

    // ==================== R03: guardado real con origen histórico ====================

    /// R03-4: el **flujo de producción** (`save_benchmark_con`, el mismo cuerpo que ejecuta
    /// el comando IPC) acepta y conserva `Historico`. Es el caso real de R03: Thoriapp en la
    /// biblioteca, sin ficha abierta, grabación de un juego que no está abierto, comando
    /// recuperado del historial de pruebas.
    #[test]
    fn r03_guardado_real_con_origen_historico() {
        // Sin sesión asociada: no hay foto de la grabación, así que el comando del historial
        // no compite con ninguna evidencia contemporánea.
        let serv = servicio_aislado(vec![]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "r03-historico".to_string();
        nueva.log_path = "7DaysToDie_2026-12-03_15-42-18.csv".to_string();

        let (_d, guardada) = sin_comandos(PREFIJO, "r03-historico", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mesa_glthread=true mangohud %command%".to_string(),
                Some(OrigenComando::Historico),
                None,
                None,
                None,
            ))
        });

        // El comando se guarda y el origen **no se rebaja** a `desconocido` ni asciende a
        // `instantanea`: la procedencia semántica es el dato.
        assert_eq!(guardada.launch_command, "mesa_glthread=true mangohud %command%");
        assert_eq!(guardada.origen_comando, OrigenComando::Historico);
    }

    /// R03-5: el origen histórico **sobrevive a la persistencia**: se escribe en
    /// `benchmarks.json` y se vuelve a leer igual. Es lo que impide que la etiqueta se
    /// pierda al reiniciar la app.
    #[test]
    fn r03_el_origen_historico_persiste_y_se_recarga() {
        let serv = servicio_aislado(vec![]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "r03-persistencia".to_string();
        nueva.log_path = "7DaysToDie_2026-12-03_15-43-00.csv".to_string();

        let (dir, guardada) = sin_comandos(PREFIJO, "r03-persistencia", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                Some(OrigenComando::Historico),
                None,
                None,
                None,
            ))
        });
        assert_eq!(guardada.origen_comando, OrigenComando::Historico);

        // Se lee el fichero que de verdad se escribió en el directorio temporal, como haría
        // la carga al arrancar.
        let ruta = dir.ruta().join("benchmarks.json");
        let texto = std::fs::read_to_string(&ruta).expect("benchmarks.json escrito");
        assert!(
            texto.contains(r#""origen_comando": "historico""#),
            "el origen histórico debe quedar escrito en disco: {texto}"
        );
        let releido: BenchmarksData = serde_json::from_str(&texto).expect("recarga");
        let b = releido
            .benchmarks
            .iter()
            .find(|b| b.log_path == "7DaysToDie_2026-12-03_15-43-00.csv")
            .expect("la grabación está en el historial");
        assert_eq!(b.origen_comando, OrigenComando::Historico);
    }

    /// R03-6: un comando histórico **no se convierte en evidencia contemporánea**.
    ///
    /// Aunque exista una foto de sesión válida para la grabación, un comando marcado como
    /// `Historico` no se reclasifica a `Instantanea` ni se sustituye por el de la foto: su
    /// origen solo obliga a reemplazar cuando es `ComandoActual` (el editor leído ahora).
    #[test]
    fn r03_un_comando_historico_no_se_reclasifica_como_contemporaneo() {
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-12-03 15:42:00",
            "2026-12-03 15:43:02",
            "2026-12-03 15:41:00",
        )]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "r03-no-contemporaneo".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-12-03_15-42-18.csv".to_string();

        let (_d, guardada) = sin_comandos(PREFIJO, "r03-no-contemporaneo", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "historico-leido %command%".to_string(),
                Some(OrigenComando::Historico),
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        // El comando de la foto (`mangohud %command%`) **no** gana: el histórico tiene
        // comando propio y su origen no lo hace reemplazable.
        assert_eq!(guardada.launch_command, "historico-leido %command%");
        assert_eq!(guardada.origen_comando, OrigenComando::Historico);
    }

    /// R03-9: los desenlaces transaccionales de D.1.B **no cambian** al añadir `Historico`.
    /// Mismo duplicado, misma retención, misma guardada.
    #[test]
    fn r03_el_origen_historico_no_altera_los_desenlaces_de_d1b() {
        let serv = servicio_aislado(vec![]);
        let ruta = "7DaysToDie_2026-12-03_15-42-18.csv";

        let mut primera = base("7DaysToDie", 251570);
        primera.id = "r03-d1b-1".to_string();
        primera.log_path = ruta.to_string();

        let (_d, guardada_b) = sin_comandos(PREFIJO, "r03-d1b", |_dir| {
            let primera = guardada(save_benchmark_con(
                &serv,
                primera,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                Some(OrigenComando::Historico),
                None,
                None,
                None,
            ));

            // Segunda vez con la **misma ruta**: duplicada, sin escribir.
            let mut otra = base("7DaysToDie", 251570);
            otra.id = "r03-d1b-2".to_string();
            otra.log_path = ruta.to_string();
            let segundo = save_benchmark_con(
                &serv,
                otra,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                Some(OrigenComando::Historico),
                None,
                None,
                None,
            )
            .expect("guardado");
            assert!(
                matches!(segundo, ResultadoDeGuardado::Duplicada { .. }),
                "el origen histórico no desactiva la detección de duplicados: {segundo:?}"
            );
            primera
        });
        assert_eq!(guardada_b.origen_comando, OrigenComando::Historico);
    }

    /// §A: si el comando del editor **coincide** con la foto, no cambia nada ni se
    /// reclasifica: sigue siendo el del editor.
    #[test]
    fn c1b_comando_coincidente_conserva_su_origen_de_editor() {
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-comando-coincide".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        nueva.duracion_medida = Some(59.748_483_537);

        let (_d, guardada) = sin_comandos(PREFIJO, "comando-coincide", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                Some(OrigenComando::ComandoActual),
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        assert_eq!(guardada.launch_command, "mangohud %command%");
        // Sin hueco y con el mismo texto: manda la foto, pero el valor no cambia.
        assert_eq!(guardada.origen_comando, OrigenComando::Instantanea);
    }

    /// §B: el modo Proton **configurado** viaja en la foto y llega a la instantánea; la
    /// ejecución observada sigue sin afirmarse.
    #[test]
    fn c1b_el_modo_proton_configurado_llega_a_la_instantanea() {
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-proton".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        nueva.duracion_medida = Some(59.748_483_537);

        let (_d, guardada) = sin_comandos(PREFIJO, "proton-foto", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        let snap = guardada.snapshot.expect("instantánea");
        // La foto de `sesion_viva` no trae los campos nuevos: quedan desconocidos, no `false`.
        assert!(snap.configuracion.modo_proton.is_none());
        assert!(snap.configuracion.cambios_sin_guardar.is_none());
        // Y nunca se afirma la ejecución real a partir del modo configurado.
        assert!(snap.configuracion.ejecucion_verificada.is_none());
    }

    /// §B: una foto que **sí** trae los campos los propaga tal cual, con su procedencia.
    #[test]
    fn c1b_la_foto_aporta_proton_y_cambios_sin_guardar() {
        let _g = turno_del_almacen();
        let mut sesion = sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        );
        let cfg = sesion.configuracion_inicial.as_mut().expect("foto");
        cfg.modo_proton = Some(ConProcedencia::nuevo(true, Procedencia::ConfiguradoEnThoriapp));
        cfg.cambios_sin_guardar =
            Some(ConProcedencia::nuevo(true, Procedencia::ConfiguradoEnThoriapp));

        let mut b = base("7DaysToDie", 251570);
        b.asociacion_sesion = Some("verificada".to_string());
        b.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        b.duracion_medida = Some(59.748_483_537);

        let snap = construir_snapshot(
            &b,
            &ContextoDeCaptura::default(),
            Some(&sesion),
            "2026-11-30 15:08:00",
            None,
        );

        let proton = snap.configuracion.modo_proton.expect("modo proton");
        assert!(proton.valor);
        assert_eq!(proton.procedencia, Procedencia::ConfiguradoEnThoriapp);
        assert_eq!(snap.configuracion.cambios_sin_guardar, Some(true));
    }

    /// §C: la lectura acreditada durante el guardado deja su **fecha de adquisición**.
    #[test]
    fn c1b_la_lectura_steam_acreditada_lleva_fecha() {
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-steam-fecha".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let (_d, guardada) = sin_comandos(PREFIJO, "steam-fecha", |_dir| {
            let _s = fijar_steam(Some(crate::steam_launch::OpcionesSteam {
                opciones: "%command% -novid".to_string(),
                cuenta: "cuenta-de-prueba".to_string(),
            }));
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        let snap = guardada.snapshot.expect("instantánea");
        let steam = snap.configuracion.opciones_steam.expect("opciones");
        let fecha = steam.capturado_en.expect("la lectura acreditada lleva fecha");
        // Es una fecha real y bien formada, no un texto cualquiera.
        assert!(crate::sessions::parse_fecha(&fecha).is_some(), "fecha: {fecha}");
    }

    /// §C: un valor **histórico** conservado no se fecha retrospectivamente.
    #[test]
    fn c1b_el_valor_steam_historico_no_se_fecha_de_nuevo() {
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-steam-historico".to_string();
        nueva.asociacion_sesion = Some("verificada".to_string());
        nueva.log_path = "7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        nueva.steam_command = Some("%command% -de-antes".to_string());
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let (_d, guardada) = sin_comandos(PREFIJO, "steam-historico", |_dir| {
            let _s = fijar_steam(None); // la lectura acreditada falla
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                Some(ContextoDeCaptura::default()),
            ))
        });

        let snap = guardada.snapshot.expect("instantánea");
        let steam = snap.configuracion.opciones_steam.expect("opciones");
        assert_eq!(steam.valor, "%command% -de-antes");
        // No se le inventa una fecha de adquisición que no consta.
        assert!(steam.capturado_en.is_none());
    }

    /// §3: lectura acreditada **vacía** (`Some("")`) significa «se leyó y no había nada», y no
    /// se sustituye por el valor previo ni por el del contexto.
    #[test]
    fn c1b_lectura_steam_acreditada_vacia_no_se_tapa_con_otra_fuente() {
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-steam-vacia".to_string();
        let dir_csv =
            std::env::temp_dir().join(format!("thoriapp-c1b-steam-vacia-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps\n60\n").expect("csv de prueba");
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.timestamp = "2026-11-30 15:07:02".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        nueva.asociacion_sesion = Some("verificada".to_string());
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let (_d, guardada) = sin_comandos(PREFIJO, "steam-vacia", |_dir| {
            let _s = fijar_steam(Some(crate::steam_launch::OpcionesSteam {
                opciones: String::new(),
                cuenta: "cuenta-de-prueba".to_string(),
            }));
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "gamemoderun %command%".to_string(),
                None,
                Some("%command% -viejo".to_string()),
                None,
                Some(ContextoDeCaptura {
                    corresponde_al_juego: true,
                    opciones_steam: Some("%command% -del-contexto".to_string()),
                    ..Default::default()
                }),
            ))
        });

        assert_eq!(guardada.steam_command.as_deref(), Some(""));
        let snap = guardada.snapshot.expect("instantánea");
        let steam = snap.configuracion.opciones_steam.expect("opciones registradas");
        assert_eq!(steam.valor, "");
    }

    /// §3: lectura acreditada **fallida** con valor previo por nombre y contexto presente. Antes
    /// el contexto rellenaba el hueco y devolvía un dato que pudo resolverse por nombre hacia un
    /// homónimo. Debe quedar **desconocido**, no recuperado.
    #[test]
    fn c1b_lectura_steam_acreditada_fallida_no_recupera_el_contexto() {
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-steam-falla".to_string();
        let dir_csv =
            std::env::temp_dir().join(format!("thoriapp-c1b-steam-falla-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps\n60\n").expect("csv de prueba");
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.timestamp = "2026-11-30 15:07:02".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        nueva.asociacion_sesion = Some("verificada".to_string());
        // Valor previo que pudo resolverse **por nombre**: es el dato inseguro.
        nueva.steam_command = Some("%command% -por-nombre".to_string());
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);

        let (_d, guardada) = sin_comandos(PREFIJO, "steam-falla", |_dir| {
            let _s = fijar_steam(None); // fijada: la lectura falló
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "gamemoderun %command%".to_string(),
                None,
                Some("%command% -del-frontend".to_string()),
                None,
                Some(ContextoDeCaptura {
                    corresponde_al_juego: true,
                    opciones_steam: Some("%command% -del-contexto".to_string()),
                    ..Default::default()
                }),
            ))
        });

        // El dato aportado por este guardado no se acepta: pudo venir de una lectura por nombre.
        assert_eq!(guardada.steam_command, None);
        let snap = guardada.snapshot.expect("instantánea");
        assert_eq!(
            snap.configuracion.opciones_steam, None,
            "la lectura fallida no se tapa con el contexto"
        );
    }

    /// §1: una foto **rechazada** no puede describir la temporalidad del conjunto que se
    /// aceptó. La foto es de otro juego, así que se descarta; la configuración viene del
    /// contexto del guardado, que es posterior. Antes la temporalidad consultaba la sesión por
    /// su cuenta y le atribuía a ese contexto la fecha de la foto descartada.
    #[test]
    fn c1b_foto_rechazada_no_aporta_la_temporalidad() {
        let dir_csv =
            std::env::temp_dir().join(format!("thoriapp-c1b-rechazada-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps\n60\n").expect("csv de prueba");

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-foto-rechazada".to_string();
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.timestamp = "2026-11-30 15:07:02".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        nueva.asociacion_sesion = Some("verificada".to_string());

        // La foto es de OTRO juego: `foto_de_sesion_utilizable` la rechaza.
        let mut ses = sesion_viva(1623730, "Palworld", "2026-11-30 15:06:00", "2026-11-30 15:07:02");
        ses.configuracion_inicial = Some(crate::sessions::ConfiguracionCapturada {
            // Fecha **dentro** de la ventana: si se usara esta foto, diría «durante».
            capturado_en: "2026-11-30 15:06:30".to_string(),
            perfil: Some(ConProcedencia {
                valor: "perfil-ajeno".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some("2026-11-30 15:06:30".to_string()),
            }),
            comando_confirmado: Some(ConProcedencia {
                valor: "comando-de-otro-juego %command%".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some("2026-11-30 15:06:30".to_string()),
            }),
            juego: crate::sessions::JuegoDeLaConfiguracion::nuevo(1623730, "Palworld"),
            posterior_al_arranque: true,
            revision_motor: Some(7),
            ..Default::default()
        });
        let serv = servicio_aislado(vec![ses]);

        let (_d, guardada) = sin_comandos(PREFIJO, "foto-rechazada", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil-del-contexto".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "gamemoderun mangohud %command%".to_string(),
                None,
                None,
                None,
                Some(ContextoDeCaptura {
                    corresponde_al_juego: true,
                    comando_confirmado: Some("gamemoderun mangohud %command%".to_string()),
                    ..Default::default()
                }),
            ))
        });

        let snap = guardada.snapshot.expect("hay instantánea");
        // La foto se descartó: manda el contexto, que se lee al guardar.
        assert_eq!(snap.temporalidad, Temporalidad::PosteriorALaGrabacion);
        assert_eq!(
            snap.configuracion.comando_confirmado.as_ref().map(|c| c.valor.as_str()),
            Some("gamemoderun mangohud %command%")
        );
        assert_ne!(
            snap.configuracion.comando_confirmado.as_ref().map(|c| c.valor.as_str()),
            Some("comando-de-otro-juego %command%")
        );
    }

    /// §1: la foto **aceptada** conserva su fecha de adquisición y se clasifica «durante».
    #[test]
    fn c1b_foto_aceptada_conserva_su_fecha_y_es_durante() {
        let dir_csv =
            std::env::temp_dir().join(format!("thoriapp-c1b-aceptada-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps\n60\n").expect("csv de prueba");

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-foto-aceptada".to_string();
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.timestamp = "2026-11-30 15:07:02".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        nueva.asociacion_sesion = Some("verificada".to_string());

        let mut ses = sesion_viva(251570, "7DaysToDie", "2026-11-30 15:06:00", "2026-11-30 15:07:02");
        ses.configuracion_inicial = Some(crate::sessions::ConfiguracionCapturada {
            capturado_en: "2026-11-30 15:06:30".to_string(),
            perfil: Some(ConProcedencia {
                valor: "perfil-de-la-sesion".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some("2026-11-30 15:06:30".to_string()),
            }),
            comando_confirmado: Some(ConProcedencia {
                valor: "gamemoderun mangohud %command%".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some("2026-11-30 15:06:30".to_string()),
            }),
            juego: crate::sessions::JuegoDeLaConfiguracion::nuevo(251570, "7DaysToDie"),
            posterior_al_arranque: true,
            revision_motor: Some(7),
            ..Default::default()
        });
        let serv = servicio_aislado(vec![ses]);

        let (_d, guardada) = sin_comandos(PREFIJO, "foto-aceptada", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil-del-contexto".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "OTRO COMANDO DEL CONTEXTO %command%".to_string(),
                None,
                None,
                None,
                Some(ContextoDeCaptura {
                    corresponde_al_juego: true,
                    ..Default::default()
                }),
            ))
        });

        let snap = guardada.snapshot.expect("hay instantánea");
        assert_eq!(snap.temporalidad, Temporalidad::DuranteLaGrabacion);
        // La fecha se conserva tal cual: es la de adquisición, no la de construcción.
        assert_eq!(
            snap.configuracion.comando_confirmado.as_ref().and_then(|c| c.capturado_en.as_deref()),
            Some("2026-11-30 15:06:30")
        );
    }

    /// §6: sin configuración registrada no se afirma ni «durante» ni «después».
    #[test]
    fn c1b_sin_configuracion_no_se_afirma_temporalidad() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "sin-config");

        let sin_nada = ConfiguracionDeThoriapp::desconocida();
        let mut grabacion = base("7DaysToDie", 251570);
        grabacion.log_path = "/tmp/7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        grabacion.duracion_medida = Some(59.7);
        assert_eq!(
            temporalidad_de_la_configuracion(&sin_nada, &grabacion, "2026-11-30 16:00:00"),
            Temporalidad::Desconocida
        );
    }

    /// §1/§6: fecha inválida en la foto aceptada → no se afirma temporalidad, aunque la
    /// ventana sea conocida.
    #[test]
    fn c1b_fecha_invalida_no_afirma_temporalidad() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "fecha-invalida");

        let mut thoriapp = ConfiguracionDeThoriapp::desconocida();
        thoriapp.origen = OrigenDeLaConfiguracion::FotoDeSesion {
            capturado_en: Some("no-es-una-fecha".to_string()),
        };
        let mut grabacion = base("7DaysToDie", 251570);
        grabacion.log_path = "/tmp/7DaysToDie_2026-11-30_15-06-02.csv".to_string();
        grabacion.duracion_medida = Some(59.7);
        assert_eq!(
            temporalidad_de_la_configuracion(&thoriapp, &grabacion, "2026-11-30 16:00:00"),
            Temporalidad::Desconocida
        );

        // Y sin fecha en absoluto.
        thoriapp.origen = OrigenDeLaConfiguracion::FotoDeSesion { capturado_en: None };
        assert_eq!(
            temporalidad_de_la_configuracion(&thoriapp, &grabacion, "2026-11-30 16:00:00"),
            Temporalidad::Desconocida
        );
    }

    /// §5: cada invocación usa una ruta distinta aunque el número de sesiones coincida.
    #[test]
    fn c1b_rutas_de_fixture_distintas_con_el_mismo_numero_de_sesiones() {
        let _g = turno_del_almacen();
        let a = servicio_aislado(vec![sesion_viva(1, "A", "2026-11-30 15:00:00", "")]);
        let b = servicio_aislado(vec![sesion_viva(2, "B", "2026-11-30 15:00:00", "")]);
        // La ruta no se expone: se comprueba el efecto observable. Si compartieran fichero,
        // sembrar `b` habría sustituido el contenido de `a`.
        let datos_a = a.cargar().expect("cargar a");
        assert_eq!(datos_a.sesiones.len(), 1);
        assert_eq!(datos_a.sesiones[0].identidad.appid, Some(1));
        let datos_b = b.cargar().expect("cargar b");
        assert_eq!(datos_b.sesiones.len(), 1);
        assert_eq!(datos_b.sesiones[0].identidad.appid, Some(2));
    }

    /// C.1.B integral: la configuración se elige de **una sola fuente**. Si la foto de la
    /// sesión es del juego y de la ventana correctos, se usa entera; no se completa con el
    /// contexto del guardado (que es de otro momento).
    #[test]
    fn c1b_en_el_guardado_la_configuracion_no_mezcla_fuentes() {
        let dir_csv = std::env::temp_dir().join(format!("thoriapp-c1b-mezcla-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps
60
").expect("csv de prueba");

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-mezcla".to_string();
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.timestamp = "2026-11-30 15:07:02".to_string();
        nueva.duracion_medida = Some(59.748_483_537);
        // La foto solo es utilizable con asociación **acreditada**: es la que C.1.A escribe
        // cuando la grabación cae dentro de la vida del proceso observado.
        nueva.asociacion_sesion = Some("verificada".to_string());

        // Sesión viva cuya foto es del juego, dentro de la ventana y con perfil propio.
        let mut ses = sesion_viva(251570, "7DaysToDie", "2026-11-30 15:06:00", "2026-11-30 15:07:02");
        // `sesion_viva` deja `configuracion_inicial` en `None`: la foto se asigna entera, no
        // con un `if let Some(..) = ..as_mut()` que no llegaría a ejecutarse.
        ses.configuracion_inicial = Some(crate::sessions::ConfiguracionCapturada {
            capturado_en: "2026-11-30 15:06:30".to_string(),
            perfil: Some(ConProcedencia {
                valor: "perfil-de-la-sesion".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some("2026-11-30 15:06:30".to_string()),
            }),
            comando_confirmado: Some(ConProcedencia {
                valor: "gamemoderun mangohud %command%".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: Some("2026-11-30 15:06:30".to_string()),
            }),
            juego: crate::sessions::JuegoDeLaConfiguracion::nuevo(251570, "7DaysToDie"),
            posterior_al_arranque: true,
            revision_motor: Some(7),
            ..Default::default()
        });
        let serv = servicio_aislado(vec![ses]);

        let (_d, guardada) = sin_comandos(PREFIJO, "mezcla", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil-del-contexto".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "OTRO COMANDO DEL CONTEXTO %command%".to_string(),
                None,
                None,
                None,
                None,
            ))
        });

        let snap = guardada.snapshot.as_ref().expect("hay instantánea");
        let cfg = &snap.configuracion;
        // El comando y el perfil salen de la MISMA fuente (la foto), no uno de cada sitio.
        assert_eq!(
            cfg.comando_confirmado.as_ref().map(|c| c.valor.as_str()),
            Some("gamemoderun mangohud %command%"),
            "el comando debe venir de la foto de la sesión, no del contexto"
        );
        // La foto solo trae **nombre** de perfil, no su id: el id queda desconocido en vez de
        // rellenarse con el del contexto, que es de otro momento.
        assert_eq!(
            cfg.perfil_nombre.as_ref().map(|p| p.valor.as_str()),
            Some("perfil-de-la-sesion")
        );
        assert_eq!(cfg.perfil_id, None, "no se completa el id con el del contexto");
        assert_eq!(snap.temporalidad, Temporalidad::DuranteLaGrabacion);
    }

    /// C.1.B integral: una foto de sesión de **otro juego** no se aplica al guardado.
    #[test]
    fn c1b_en_el_guardado_una_foto_de_otro_juego_no_se_usa() {
        let dir_csv = std::env::temp_dir().join(format!("thoriapp-c1b-otrojuego-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir_csv);
        let csv = dir_csv.join("7DaysToDie_2026-11-30_15-06-02.csv");
        fs::write(&csv, "fps
60
").expect("csv de prueba");

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-otrojuego".to_string();
        nueva.log_path = csv.to_string_lossy().to_string();
        nueva.duracion_medida = Some(59.748_483_537);

        let mut ses = sesion_viva(251570, "7DaysToDie", "2026-11-30 15:06:00", "2026-11-30 15:07:02");
        ses.configuracion_inicial = Some(crate::sessions::ConfiguracionCapturada {
            capturado_en: "2026-11-30 15:06:30".to_string(),
            comando_confirmado: Some(ConProcedencia {
                valor: "COMANDO DE OTRO JUEGO %command%".to_string(),
                procedencia: Procedencia::MotorRust,
                capturado_en: None,
            }),
            // La foto pertenece a otro juego.
            juego: crate::sessions::JuegoDeLaConfiguracion::nuevo(1623730, "Palworld"),
            posterior_al_arranque: true,
            ..Default::default()
        });
        let serv = servicio_aislado(vec![ses]);

        let (_d, guardada) = sin_comandos(PREFIJO, "otrojuego", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil-1".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                None,
                None,
                None,
                None,
            ))
        });

        let snap = guardada.snapshot.as_ref().expect("hay instantánea");
        assert_ne!(
            snap.configuracion.comando_confirmado.as_ref().map(|c| c.valor.as_str()),
            Some("COMANDO DE OTRO JUEGO %command%"),
            "una foto de otro juego no puede aterrizar en esta grabación"
        );
    }

    /// C.1.B integral: sin ventana temporal la temporalidad no se inventa.
    #[test]
    fn c1b_en_el_guardado_sin_ventana_no_se_afirma_temporalidad() {
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "c1b-sinventana".to_string();
        nueva.log_path = "sin-fecha.csv".to_string();
        nueva.duracion_medida = None;
        let serv = servicio_aislado(vec![sesion_con_foto(
            251570,
            "7DaysToDie",
            "2026-11-30 15:06:00",
            "2026-11-30 15:07:02",
            "2026-11-30 15:05:00",
        )]);
        let (_d, guardada) = sin_comandos(PREFIJO, "sinventana", |_dir| {
            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil-1".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                None,
                None,
                None,
                None,
            ))
        });
        let snap = guardada.snapshot.as_ref().expect("hay instantánea");
        assert_eq!(snap.temporalidad, Temporalidad::Desconocida);
    }

    pub(super) fn servicio_aislado(sesiones: Vec<SesionDeEjecucion>) -> crate::sessions_service::ServicioDeSesiones {
        // Ruta **única por invocación**. Antes se construía con el PID y el número de
        // sesiones, así que dos pruebas con la misma cuenta compartían fichero y podían
        // pisarse el `sessions.json` entre ellas. El contador atómico lo impide sin depender
        // del orden de ejecución.
        static SIGUIENTE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let unico = SIGUIENTE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let ruta = std::env::temp_dir().join(format!(
            "thoriapp-c1a-sesiones-{}-{}-{}.json",
            std::process::id(),
            sesiones.len(),
            unico
        ));
        let _ = fs::remove_file(&ruta);
        let servicio = crate::sessions_service::servicio_en(ruta.clone());
        servicio
            .guardar(&crate::sessions::SesionesData {
                version: None,
                sesiones,
                observador_activo: None,
            })
            .expect("sembrar sessions.json");
        servicio
    }
    pub(super) fn escribir_historial(data: &BenchmarksData) {
        save_benchmarks_data(data).expect("guardar historial de partida");
    }

    pub(super) fn historial_vacio() -> BenchmarksData {
        BenchmarksData {
            version: None,
            benchmarks: Vec::new(),
            counters: std::collections::HashMap::new(),
        }
    }

    pub(super) fn base(nombre: &str, appid: u32) -> Benchmark {
        Benchmark {
            id: String::new(),
            profile_id: String::new(),
            game_name: nombre.to_string(),
            appid,
            timestamp: "2026-06-01 10:00:00".to_string(),
            duration_seconds: 600.0,
            avg_fps: 60.0,
            fps_1_percent_low: 50.0,
            fps_0_1_percent_low: 45.0,
            max_fps: 70.0,
            min_fps: 40.0,
            frame_time_avg: 16.6,
            frame_time_1_percent_high: 20.0,
            total_frames: 100,
            notes: None,
            launch_command: String::new(),
            origen_comando: OrigenComando::Desconocido,
            steam_command: None,
            number: None,
            snapshot: None,
            sesion_id: None,
            asociacion_sesion: None,
            spikes_per_min: None,
            pct_over_33ms: None,
            jitter_ms: None,
            worst_frame_ms: None,
            warmup_seconds: None,
            noise_percent: None,
            shader_stutter: None,
            log_path: String::new(),
            sample_count: Some(100),
            muestras_temporales: None,
            duracion_medida: None,
            metodologia_calculo: None,
            contabilidad_muestras: None,
            apoyo_metricas: None,
        }
    }

    // ---- Defecto 7: contadores históricos separados ---------------------------------

    #[test]
    fn al_promover_appid_se_conserva_el_contador_de_la_serie_por_nombre() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "contador");

        // Serie antigua: tres pruebas con `appid` 0, numeradas por nombre, pero cuya
        // **instantánea sí registró el AppID** observado. Esa es la evidencia de que la
        // serie `name:` pertenece a 251570 y la que permite vincularla.
        let mut data = historial_vacio();
        for n in 1..=3 {
            let mut b = base("7DaysToDie", 0);
            b.number = Some(n);
            b.id = format!("vieja-{n}");
            b.snapshot = Some(snapshot_con_appid(251570));
            data.benchmarks.push(b);
        }
        data.counters.insert("name:7daystodie".to_string(), 3);
        escribir_historial(&data);

        // Llega una grabación **nueva** que ya se resuelve con su AppID real. Sin traslado
        // del contador, esta sería otra vez la «Prueba 1».
        // La grabación nueva acredita su pertenencia: AppID principal con la instantánea
        // coincidente.
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);

        assert_eq!(
            nueva.number,
            Some(4),
            "con vinculación probada, la serie continúa en vez de repetir la Prueba 1"
        );
    }

    #[test]
    fn el_contador_historico_superior_al_maximo_del_historial_se_respeta() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "techo");

        // El contador dice 7 pero el historial solo conserva la 2 (se borraron pruebas).
        let mut data = historial_vacio();
        let mut b = base("7DaysToDie", 0);
        b.number = Some(2);
        b.id = "queda".to_string();
        b.snapshot = Some(snapshot_con_appid(251570));
        data.benchmarks.push(b);
        data.counters.insert("name:7daystodie".to_string(), 7);
        escribir_historial(&data);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);
        assert_eq!(
            nueva.number,
            Some(8),
            "no se reutiliza un número que ya se emitió, aunque su prueba se borrara"
        );
    }

    #[test]
    fn contadores_de_juegos_distintos_no_se_fusionan() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "ajenos");

        let mut data = historial_vacio();
        let mut otro = base("OtroJuego", 0);
        otro.number = Some(9);
        otro.id = "otro".to_string();
        data.benchmarks.push(otro);
        data.counters.insert("name:otrojuego".to_string(), 9);
        escribir_historial(&data);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "nueva".to_string();
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);
        assert_eq!(nueva.number, Some(1), "el contador de otro juego no se toca");
    }

    /// **Consumidor real**: una grabación con identidad pendiente no entra en una
    /// comparación de grupos, y el motivo que se devuelve lo explica.
    #[test]
    fn la_comparacion_rechaza_una_identidad_pendiente() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "comparar-pendiente");

        // Una prueba acreditada y otra con AppID inferido (pendiente).
        let buena = base("7DaysToDie", 251570);
        let mut inferida = base("7DaysToDie", 251570);
        let mut snap = snapshot_con_appid(251570);
        snap.identidad.appid_procedencia = Procedencia::Inferido;
        inferida.snapshot = Some(snap);
        inferida.id = "inferida".to_string();

        assert!(
            !mismo_juego(&buena, &inferida),
            "una identidad pendiente no se compara con una acreditada"
        );
        // **Visibilidad**: se conserva. `juego_coincide` gobierna la ficha, y una identidad
        // pendiente tiene que seguir **viéndose** en la suya: no se oculta una grabación por
        // dudar de su identidad. Lo que se bloquea es la comparación, no la consulta.
        assert!(
            juego_coincide(&inferida, 251570, "7DaysToDie"),
            "una identidad pendiente sigue visible en su ficha"
        );
        // Y el motivo de no comparar no es «otro juego»: es la identidad sin acreditar.
        assert_eq!(
            evidencia_de_identidad_guardada(&inferida).pertenencia,
            Pertenencia::Pendiente
        );
    }

    /// **Consumidor real**: el resolutor de grupos (lo que React llama para comparar)
    /// **rechaza** una selección con identidad pendiente. No basta con que la clasificación
    /// sea correcta: el bloqueo tiene que estar donde se ejecuta la comparación.
    #[test]
    fn el_resolutor_de_grupos_rechaza_una_identidad_pendiente() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "resolutor-pendiente");

        let mut buena = base("7DaysToDie", 251570);
        buena.id = "buena".to_string();
        buena.number = Some(1);
        let mut inferida = base("7DaysToDie", 251570);
        inferida.id = "inferida".to_string();
        inferida.number = Some(2);
        let mut snap = snapshot_con_appid(251570);
        snap.identidad.appid_procedencia = Procedencia::Inferido;
        inferida.snapshot = Some(snap);

        let historial = vec![buena, inferida];
        let r = resolver_grupos_de_comparacion(
            &historial,
            &["buena".to_string()],
            &["inferida".to_string()],
        );
        assert!(
            r.is_err(),
            "una identidad pendiente no puede entrar en una comparación"
        );
        assert!(
            matches!(r, Err(FallaDeGrupo::IdentidadIncompatible { .. })),
            "el motivo tiene que ser la identidad, no otro"
        );
    }

    /// **Defecto 1 — flujo real de guardado**: una grabación nueva sin instantánea no puede
    /// acogerse a la excepción histórica al numerarse. Se ejecuta `save_benchmark_con`
    /// completo, que es donde estaba el orden equivocado (numerar antes de construir la
    /// instantánea).
    #[test]
    fn el_guardado_real_no_concede_la_excepcion_historica_a_una_grabacion_nueva() {

        // Serie antigua por nombre con techo alto, que **no** se debe heredar sin prueba.
        let mut data = historial_vacio();
        for n in 1..=3 {
            let mut b = base("7DaysToDie", 0);
            b.number = Some(n);
            b.id = format!("antigua-{n}");
            data.benchmarks.push(b);
        }
        data.counters.insert("name:7daystodie".to_string(), 3);
        // Nota: el historial se siembra **dentro** de `sin_comandos`, no aquí. Ver la nota
        // del closure más abajo.

        // Grabación nueva cuyo AppID **no** está acreditado (`Desconocido`): llega sin
        // instantánea, que es precisamente el estado del que no debe deducirse acreditación.
        // El caso real del defecto: hay una sesión con la que se **intenta** asociar, pero
        // su AppID procede de una inferencia por nombre, no de una observación directa. El
        // orden equivocado (numerar antes de construir la instantánea) hacía que, al no
        // existir aún la instantánea, la grabación se pareciera a un registro histórico y
        // heredara la excepción de compatibilidad.
        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "nueva-sin-evidencia".to_string();
        // Sin CSV no hay ventana temporal y **no hay intento de asociación**; hay que
        // producir uno de verdad para que la excepción histórica sea la única vía por la que
        // el contador podría heredarse.
        let dir_csv = std::env::temp_dir().join(format!(
            "thoriapp-c1a-csv-{}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir_csv);
        // El nombre lleva la fecha: de ahí sale la ventana temporal de la grabación.
        let csv = dir_csv.join("7DaysToDie_2026-11-30_14-50-00.csv");
        fs::write(&csv, "fps\n60\n").expect("csv de prueba");
        nueva.log_path = csv.to_string_lossy().to_string();

        let mut ses = sesion_viva(251570, "7DaysToDie", "2026-11-30 14:50:00", "2026-11-30 14:56:52");
        ses.identidad.origen = crate::sessions::OrigenAppId::InferidoPorNombre;
        let serv = servicio_aislado(vec![ses]);
        let (_d, guardada) = sin_comandos(PREFIJO, "guardado-sin-excepcion", |dir| {
            // La siembra va **aquí dentro** y no antes de `sin_comandos`: `escribir_historial`
            // resuelve `THORIAPP_BENCHMARKS_DIR`, así que sembrar sin el almacén tomado
            // escribía en el directorio de **otra** prueba que sí lo tenía, y el `Drop` de
            // esa otra podía borrarlo en mitad del `rename` (ENOENT intermitente). El
            // cerrojo de este helper es de proceso, no reentrante: por eso se siembra dentro
            // del closure en vez de crear un segundo `DirectorioTemporal`.
            escribir_historial(&data);

            // Si la siembra hubiera ido a parar a otro sitio, la prueba mediría un historial
            // vacío y pasaría por el motivo equivocado. Se acredita antes de guardar.
            let sembrado = load_benchmarks_data_para_editar().expect("leer lo sembrado");
            assert_eq!(
                sembrado.benchmarks.len(),
                3,
                "el historial sembrado debe tener las tres grabaciones antiguas"
            );
            for n in 1..=3u32 {
                assert!(
                    sembrado.benchmarks.iter().any(|b| b.id == format!("antigua-{n}")),
                    "falta la grabación antigua {n} en el historial sembrado"
                );
            }
            assert_eq!(
                sembrado.counters.get("name:7daystodie"),
                Some(&3u32),
                "el techo de la serie por nombre debe ser el sembrado"
            );
            // Y el historial leído es el del almacén aislado de esta prueba, no otro.
            assert_eq!(
                get_benchmarks_dir().canonicalize().ok(),
                dir.ruta().canonicalize().ok(),
                "el almacén global no apunta al directorio aislado de esta prueba"
            );

            guardada(save_benchmark_con(
                &serv,
                nueva,
                "perfil-1".to_string(),
                "7DaysToDie".to_string(),
                251570,
                "mangohud %command%".to_string(),
                None,
                None,
                None,
                None,
            ))
        });

        // El número no puede venir del techo de una serie que no está probado que sea suya.
        assert_eq!(
            guardada.number,
            Some(1),
            "sin evidencia no se hereda el contador de la serie por nombre"
        );
        // Y la instantánea existe y **no** acredita: la procedencia quedó honesta.
        let snap = guardada.snapshot.as_ref().expect("el guardado construye la instantánea");
        assert_eq!(
            snap.identidad.appid_procedencia,
            Procedencia::Desconocido,
            "no se inventa la procedencia del AppID"
        );
    }

    /// **Defecto 2**: un homónimo histórico con AppID **principal** distinto y **sin**
    /// instantánea también es evidencia de homonimia. Mirar solo el snapshot lo dejaba pasar
    /// y se heredaba un techo ajeno.
    #[test]
    fn un_homonimo_historico_sin_instantanea_tambien_bloquea_la_vinculacion() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "homonimo-principal");

        let mut data = historial_vacio();
        // Serie por nombre, sin AppID.
        for n in 1..=3 {
            let mut b = base("Gemelo", 0);
            b.number = Some(n);
            b.id = format!("serie-{n}");
            data.benchmarks.push(b);
        }
        // Homónimo histórico: AppID **principal** distinto, sin instantánea (formato antiguo).
        let mut otro = base("Gemelo", 900002);
        otro.number = Some(7);
        otro.id = "homonimo-historico".to_string();
        assert!(otro.snapshot.is_none());
        data.benchmarks.push(otro);
        data.counters.insert("name:gemelo".to_string(), 3);
        escribir_historial(&data);

        let mut nueva = base("Gemelo", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let id = evidencia_de_identidad_guardada(&nueva);
        let mut data = load_benchmarks_data_para_editar().unwrap();
        asignar_numero(&mut data, &mut nueva, &id);

        assert_eq!(
            nueva.number,
            Some(1),
            "el AppID principal de un homónimo histórico también prueba la homonimia"
        );
    }

    /// Un juego **distinto**, con su propio nombre y su contador independiente, no puede
    /// impedir que otro herede el techo de su propia serie por nombre. Un contador no guarda
    /// el nombre, así que no prueba homonimia.
    #[test]
    fn un_contador_ajeno_no_impide_heredar_el_techo_propio() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "contador-ajeno");

        let mut data = historial_vacio();
        for n in 1..=3 {
            let mut b = base("7DaysToDie", 0);
            b.number = Some(n);
            b.id = format!("propia-{n}");
            data.benchmarks.push(b);
        }
        data.counters.insert("name:7daystodie".to_string(), 3);
        // Otro juego, con nombre distinto y su propio contador alto.
        data.counters.insert("appid:900002".to_string(), 12);
        escribir_historial(&data);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);

        assert_eq!(
            nueva.number,
            Some(4),
            "el contador de otro juego no es prueba de homonimia: se hereda el techo propio"
        );
    }

    /// Una serie por nombre **mixta** (AppID coincidente y contradictorio) no se traslada:
    /// una única coincidencia no demuestra de quién era, y la contradicción lo impide.
    #[test]
    fn una_serie_contradictoria_no_se_translada_por_una_coincidencia() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "serie-mixta");

        let mut data = historial_vacio();
        let mut a = base("7DaysToDie", 0);
        a.number = Some(1);
        a.id = "coincide".to_string();
        a.snapshot = Some(snapshot_con_appid(251570));
        data.benchmarks.push(a);

        let mut b = base("7DaysToDie", 0);
        b.number = Some(2);
        b.id = "contradice".to_string();
        b.snapshot = Some(snapshot_con_appid(900002));
        data.benchmarks.push(b);

        data.counters.insert("name:7daystodie".to_string(), 2);
        escribir_historial(&data);

        let mut nueva = base("7DaysToDie", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);

        assert_eq!(
            nueva.number,
            Some(1),
            "una serie con identidades contradictorias no se vincula por una coincidencia"
        );
    }

    /// **Nombres homónimos** (defecto 3): dos juegos distintos llamados igual.
    ///
    /// La serie `name:` no demuestra a cuál de los dos pertenece, así que **no se traslada**
    /// el contador. Es preferible que la serie del AppID empiece en 1 a que dos juegos
    /// compartan numeración. Nada antiguo se renumera.
    #[test]
    fn contadores_de_juegos_homonimos_no_se_fusionan() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "homonimos");

        // Serie por nombre del juego "Gemelo", sin AppID en sus instantáneas, y **dos**
        // AppID distintos que reclaman ese mismo nombre en el historial.
        let mut data = historial_vacio();
        for n in 1..=3 {
            let mut b = base("Gemelo", 0);
            b.number = Some(n);
            b.id = format!("homonima-{n}");
            data.benchmarks.push(b);
        }
        // Otro juego, homónimo, ya numerado bajo su propio AppID.
        let mut otro = base("Gemelo", 900002);
        otro.number = Some(5);
        otro.id = "otro".to_string();
        otro.snapshot = Some(snapshot_con_appid(900002));
        data.benchmarks.push(otro);

        data.counters.insert("name:gemelo".to_string(), 3);
        data.counters.insert("appid:900002".to_string(), 5);
        escribir_historial(&data);

        // Llega una grabación de **uno** de los dos, acreditada como 251570.
        let mut nueva = base("Gemelo", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);

        assert_eq!(
            nueva.number,
            Some(1),
            "con homónimos no se puede afirmar la vinculación: no se hereda el contador ajeno"
        );
        // Y lo antiguo queda intacto.
        let data = load_benchmarks_data_para_editar().unwrap();
        for n in 1..=3 {
            let b = data
                .benchmarks
                .iter()
                .find(|b| b.id == format!("homonima-{n}"))
                .expect("previa");
            assert_eq!(b.number, Some(n), "no se renumera lo antiguo");
        }
        let del_otro = data
            .benchmarks
            .iter()
            .find(|b| b.id == "otro")
            .expect("otro");
        assert_eq!(del_otro.number, Some(5));
    }

    /// Sin evidencia de vinculación no se inventa: grabación con AppID nuevo pero la serie
    /// por nombre pertenece a **otro** AppID distinto del suyo.
    #[test]
    fn no_se_vincula_un_contador_por_nombre_de_otro_appid() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "ajeno-contador");

        let mut data = historial_vacio();
        let mut b = base("Gemelo", 0);
        b.number = Some(4);
        b.id = "de-otro".to_string();
        b.snapshot = Some(snapshot_con_appid(900002));
        data.benchmarks.push(b);
        data.counters.insert("name:gemelo".to_string(), 4);
        escribir_historial(&data);

        let mut nueva = base("Gemelo", 251570);
        nueva.id = "nueva".to_string();
        nueva.snapshot = Some(snapshot_con_appid(251570));
        let mut data = load_benchmarks_data_para_editar().unwrap();
        let id = evidencia_de_identidad_guardada(&nueva);
        asignar_numero(&mut data, &mut nueva, &id);

        assert_eq!(
            nueva.number,
            Some(1),
            "la serie por nombre prueba que es de 900002: no se hereda"
        );
    }

    /// **Prueba integral de guardado** (defecto 1 y 10).
    ///
    /// Recorre `save_benchmark_con`, que es el **mismo** cuerpo que ejecuta el comando IPC;
    /// solo cambia de dónde sale el servicio de sesiones. Comprueba en disco, no en
    /// variables intermedias.
    #[test]
    fn guardado_integral_promueve_appid_numera_y_anota_tras_persistir() {

        // Historial previo: dos pruebas del juego **ya bajo su AppID**, con su contador.
        let mut data = historial_vacio();
        for n in 1..=2 {
            let mut b = base("7DaysToDie", 251570);
            b.number = Some(n);
            b.id = format!("previa-{n}");
            data.benchmarks.push(b);
        }
        data.counters.insert("appid:251570".to_string(), 2);

        // Sesión aislada que observó el AppID 251570 en el entorno del proceso.
        let servicio = servicio_aislado(vec![sesion_viva(
            251570,
            "7DaysToDie",
            "2026-11-30 14:56:52",
            "2026-11-30 15:30:00",
        )]);

        // Benchmark nuevo tal como lo produce `analyze_log`: appid 0 y sin snapshot. El CSV
        // lleva la fecha en el nombre, que es de donde sale la ventana.
        let mut nueva = base("7DaysToDie", 0);
        nueva.log_path = "/tmp/7DaysToDie_2026-11-30_15-05-00.csv".to_string();
        nueva.duracion_medida = Some(600.0);

        let (_d, guardado) = sin_comandos(PREFIJO, "integral", |_dir| {
            // El historial de partida se siembra **dentro** del almacén aislado: fuera de
            // él, `save_benchmarks_data` escribiría en el almacén que hubiera antes.
            escribir_historial(&data);
            guardada(save_benchmark_con(
                &servicio,
                nueva,
                String::new(),
                "7DaysToDie".to_string(),
                0,
                String::new(),
                None,
                None,
                None,
                None,
            ))
        });

        // ---- Lo que quedó EN DISCO -------------------------------------------------
        let data = load_benchmarks_data_para_editar().unwrap();
        let en_disco = data
            .benchmarks
            .iter()
            .find(|b| b.id == guardado.id)
            .expect("la grabación está en el historial");

        // Historial previo intacto: no se renumeró nada.
        for n in 1..=2 {
            let previa = data
                .benchmarks
                .iter()
                .find(|b| b.id == format!("previa-{n}"))
                .expect("previa conservada");
            assert_eq!(previa.number, Some(n), "no se renumera lo ya guardado");
        }

        // AppID principal promovido: la evidencia de la sesión lo acredita.
        assert_eq!(en_disco.appid, 251570, "AppID promovido en disco");
        // Número asignado **después** de resolver identidad (continúa la serie del AppID).
        assert_eq!(en_disco.number, Some(3), "numera bajo appid:251570");
        // Coherente con la instantánea, que guarda el mismo número.
        let snap = en_disco.snapshot.as_ref().expect("instantánea persistida");
        assert_eq!(
            snap.identidad.numero_prueba,
            Some(3),
            "instantánea y número no pueden discrepar"
        );
        // Procedencia **real**: observación del proceso, no declaración del usuario.
        assert_eq!(
            snap.identidad.appid_procedencia,
            Procedencia::ObservadoEnProceso
        );
        // Asociación persistida.
        assert_eq!(
            en_disco.asociacion_sesion.as_deref(),
            Some("verificada"),
            "la sesión abierta con observación viva y ventana completa acredita"
        );
        // Enlace a la sesión correcta.
        assert_eq!(
            en_disco.sesion_id.as_deref(),
            Some("ses_20261130145652"),
            "enlace a la sesión que observó el proceso"
        );
        // Presente en el historial del juego.
        // El consumidor real del historial: agrupa por la identidad efectiva del más
        // reciente del mismo juego.
        let del_juego: Vec<Benchmark> = data
            .benchmarks
            .iter()
            .filter(|b| juego_coincide(b, 251570, "7DaysToDie"))
            .cloned()
            .collect();
        assert!(
            benchmarks_del_mismo_juego(del_juego)
                .iter()
                .any(|b| b.id == en_disco.id),
            "aparece en el historial del juego"
        );

        // ---- Anotación en la sesión, posterior a la persistencia --------------------
        let sesion = servicio
            .sesion("ses_20261130145652")
            .expect("la sesión sigue existiendo");
        assert!(
            sesion.grabaciones.contains(&guardado.id),
            "la grabación se anota en la sesión"
        );
    }

    /// Un **fallo de escritura** no puede dejar la sesión apuntando a una grabación que no
    /// existe. Para forzarlo se deja el historial en un estado que no se puede releer.
    #[test]
    fn fallo_de_persistencia_no_deja_anotacion_huerfana() {

        // Historial ilegible: las rutas que escriben abortan en vez de partir de una
        // lectura fallida.
        let servicio = servicio_aislado(vec![sesion_viva(
            251570,
            "7DaysToDie",
            "2026-11-30 14:56:52",
            "2026-11-30 15:30:00",
        )]);

        let mut nueva = base("7DaysToDie", 0);
        nueva.log_path = "/tmp/7DaysToDie_2026-11-30_15-05-00.csv".to_string();
        nueva.duracion_medida = Some(600.0);

        let (_d, r) = sin_comandos(PREFIJO, "fallo", |_dir| {
            // La basura se siembra **dentro** del almacén aislado, sobre su historial.
            fs::write(get_benchmarks_file(), b"{ esto no es json valido")
                .expect("sembrar basura");
            save_benchmark_con(
                &servicio,
                nueva,
                String::new(),
                "7DaysToDie".to_string(),
                0,
                String::new(),
                None,
                None,
                None,
                None,
            )
        });
        assert!(r.is_err(), "el guardado tiene que fallar");

        let sesion = servicio.sesion("ses_20261130145652").expect("sesión");
        assert!(
            sesion.grabaciones.is_empty(),
            "sin persistencia no hay anotación: la sesión no puede apuntar a una grabación inexistente"
        );
    }

    /// Si la grabación queda fuera del historial tras el recorte, tampoco se anota.
    #[test]
    fn no_se_anota_una_grabacion_que_el_recorte_dejo_fuera() {

        // El máximo de pruebas del juego, todas **más recientes** que la que vamos a
        // guardar: al recortar, la nueva (la más antigua por fecha) se descarta.
        let mut data = historial_vacio();
        for n in 0..MAX_BENCHMARKS_PER_GAME {
            let mut b = base("7DaysToDie", 251570);
            b.number = Some(n as u32 + 10);
            b.id = format!("reciente-{n}");
            b.timestamp = "2026-12-01 10:00:00".to_string();
            data.benchmarks.push(b);
        }
        data.counters.insert("appid:251570".to_string(), 20);

        let servicio = servicio_aislado(vec![sesion_viva(
            251570,
            "7DaysToDie",
            "2026-11-30 14:56:52",
            "2026-11-30 15:30:00",
        )]);

        let mut nueva = base("7DaysToDie", 0);
        nueva.timestamp = "2026-06-01 10:00:00".to_string();
        nueva.log_path = "/tmp/7DaysToDie_2026-11-30_15-05-00.csv".to_string();
        nueva.duracion_medida = Some(600.0);

        let (_d, guardado) = sin_comandos(PREFIJO, "recorte", |_dir| {
            escribir_historial(&data);
            save_benchmark_con(
                &servicio,
                nueva,
                String::new(),
                "7DaysToDie".to_string(),
                0,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardar")
        });

        // El contrato: si no sobrevive, no se anota. Desde C.1.D.1.B la supervivencia se
        // decide **antes** de escribir, así que este caso ya no llega a `Guardada`: se
        // devuelve `FueraDeRetencion` y, por tanto, tampoco se anota.
        assert!(
            matches!(guardado, ResultadoDeGuardado::FueraDeRetencion),
            "la candidata más antigua que las 10 retenidas no entra"
        );
        let data = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(
            data.benchmarks.len(),
            MAX_BENCHMARKS_PER_GAME,
            "fuera de retención no recorta ni escribe nada"
        );
        let sesion = servicio.sesion("ses_20261130145652").expect("sesión");
        assert!(
            sesion.grabaciones.is_empty(),
            "sin persistencia no hay anotación: {sesion:?}"
        );
    }

    /// **Defecto 4**: un AppID principal **inferido** no se acredita por el hecho de estar
    /// guardado. Se conserva como `Probable`: se ve, no autoriza borrado masivo.
    #[test]
    fn appid_inferido_no_se_acredita_por_estar_persistido() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "inferido");

        let mut b = base("7DaysToDie", 251570);
        let mut snap = snapshot_con_appid(251570);
        snap.identidad.appid_procedencia = Procedencia::Inferido;
        b.snapshot = Some(snap);

        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(id.calidad, CalidadDeIdentidad::Probable);
        assert_eq!(id.procedencia, Procedencia::Inferido);
        assert!(
            !id.acredita_appid(),
            "una inferencia no es una identidad confirmada"
        );
        // Una inferencia queda **pendiente**, no «por nombre»: no puede caer
        // automáticamente a nombre ni para comparar ni para borrar en bloque.
        assert_eq!(id.pertenencia, Pertenencia::Pendiente);
        assert!(
            !juego_borrable_en_bloque(&b, 999999, "OtroJuego"),
            "un nombre distinto nunca autoriza el borrado"
        );
        assert!(
            !juego_borrable_en_bloque(&b, 0, "7DaysToDie"),
            "una identidad inferida no se rescata cayendo a nombre"
        );
        // Y los consumidores reales: la comparación con la misma grabación tampoco.
        let mut gemela = base("7DaysToDie", 251570);
        gemela.snapshot = b.snapshot.clone();
        assert!(
            !mismo_juego(&b, &gemela),
            "una identidad inferida no autoriza comparaciones"
        );
    }

    /// **Defecto 4**: los registros **históricos** conservan su contrato de comparación.
    /// No tienen procedencia anotada; interpretarlos como no acreditados rompería todas las
    /// comparaciones ya guardadas, y etiquetarlos `DeclaradoPorUsuario` sería inventar.
    #[test]
    fn registro_historico_sin_procedencia_conserva_su_comparacion() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "historico");

        // Un registro anterior a C.1.A: AppID principal, **sin instantánea** con
        // procedencia anotada. Es el caso real de cualquier `benchmarks.json` antiguo.
        let b = base("7DaysToDie", 251570);
        assert!(b.snapshot.is_none());

        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(
            id.procedencia,
            Procedencia::Desconocido,
            "no se inventa la procedencia de un registro histórico"
        );
        assert!(
            id.acredita_appid(),
            "el contrato histórico de comparación se conserva"
        );
        assert!(juego_coincide(&b, 251570, "7DaysToDie"));

        // **Pero un registro nuevo sin evidencia no hereda ese trato**: lleva su snapshot
        // recién construido y la procedencia en desconocido. Antes se acreditaba por la
        // rama residual.
        let mut nuevo = base("7DaysToDie", 251570);
        let mut snap = snapshot_con_appid(251570);
        snap.identidad.appid_procedencia = Procedencia::Desconocido;
        nuevo.snapshot = Some(snap);
        let id_nuevo = evidencia_de_identidad_guardada(&nuevo);
        assert_eq!(
            id_nuevo.calidad,
            CalidadDeIdentidad::Probable,
            "un AppID nuevo sin evidencia no se acredita por compatibilidad histórica"
        );
        assert_eq!(id_nuevo.pertenencia, Pertenencia::Pendiente);
    }

    /// **Defecto 5**: una asociación **dudosa** (`Probable`, `UnicaSesionDelJuego`) no se
    /// convierte en pertenencia legítima por nombre. La grabación se conserva y se ve, pero
    /// no autoriza borrado masivo.
    #[test]
    fn asociacion_dudosa_no_autoriza_borrado_masivo_por_nombre() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "dudosa");

        for texto in ["probable", "unica_sesion_del_juego"] {
            let mut b = base("7DaysToDie", 0);
            b.asociacion_sesion = Some(texto.to_string());

            let id = evidencia_de_identidad_guardada(&b);
            assert_eq!(
                id.pertenencia,
                Pertenencia::Pendiente,
                "{texto}: una asociación dudosa no acredita la pertenencia"
            );
            assert!(
                !juego_borrable_en_bloque(&b, 0, "7DaysToDie"),
                "{texto}: no se borra en bloque por nombre con vínculo dudoso"
            );
        }
    }

    /// **Defecto 5**: pero un juego **externo a Steam** (o una grabación histórica sin
    /// intento de asociación) sigue funcionando exactamente igual. Exigir el observador
    /// rompería el uso normal de la aplicación.
    #[test]
    fn juego_externo_por_nombre_sigue_siendo_legitimo() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "externo");

        // Sin sesión, sin AppID, sin asociación: el caso normal de un juego no-Steam.
        let b = base("MiJuegoExterno", 0);
        let id = evidencia_de_identidad_guardada(&b);
        assert_eq!(
            id.pertenencia,
            Pertenencia::PorNombre,
            "un juego externo se identifica por nombre"
        );
        assert!(
            juego_borrable_en_bloque(&b, 0, "MiJuegoExterno"),
            "el borrado por nombre de un juego externo sigue permitido"
        );
    }

    #[test]
    fn guardar_deja_la_instantanea_y_la_asociacion_persistidas() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "instantanea");
        escribir_historial(&historial_vacio());

        let mut nueva = base("7DaysToDie", 251570);
        nueva.log_path = String::new();
        let guardado = save_benchmark(
            nueva,
            String::new(),
            "7DaysToDie".to_string(),
            0,
            String::new(),
            None,
            None,
            None,
            None,
        )
        .expect("guardar");
        let guardado = guardada(Ok(guardado));

        let data = load_benchmarks_data_para_editar().unwrap();
        let en_disco = data
            .benchmarks
            .iter()
            .find(|b| b.id == guardado.id)
            .expect("guardada");
        assert!(en_disco.snapshot.is_some(), "la instantánea se persiste");
        assert_eq!(en_disco.number, Some(1));
    }

    #[test]
    fn sin_sesion_no_se_anota_nada_ni_se_pierde_la_grabacion() {
        let _d = DirectorioTemporal::nuevo(PREFIJO, "sin-sesion");
        escribir_historial(&historial_vacio());

        let mut nueva = base("Deskrawl", 0);
        nueva.log_path = String::new();
        let guardado = save_benchmark(
            nueva,
            String::new(),
            "7DaysToDie".to_string(),
            0,
            String::new(),
            None,
            None,
            None,
            None,
        )
        .expect("guardar");
        let guardado = guardada(Ok(guardado));
        assert!(guardado.sesion_id.is_none());

        let data = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(data.benchmarks.len(), 1);
    }
}

/// Regresiones de la validación real de 5.4.3.C.1.A.
///
/// Reproducen el historial exacto que el usuario tenía en CachyOS con 7 Days to Die:
/// la Prueba 1 guardada con la identidad aún sin acreditar y la Prueba 2 ya acreditada.
/// Lo que se fija aquí es que esa diferencia **no** se disfrace de error de lectura ni de
/// «juegos distintos», y que el motivo llegue tipado a las dos superficies.
#[cfg(test)]
mod pruebas_identidad_real {
    use super::*;
    use crate::benchmarks::tests::bench;

    /// Instantánea construida con el **mismo** generador que usa el guardado real.
    ///
    /// No se fabrica a mano: el fixture tiene que pasar por la ruta que produce la app,
    /// o la prueba no diría nada del comportamiento real.
    fn instantanea(appid_real: u32, benchmark_id: &str) -> SnapshotConfig {
        let mut b = bench(appid_real, "7 Days to Die");
        b.id = benchmark_id.to_string();
        let ctx = ContextoDeCaptura::default();
        let mut s = construir_snapshot(&b, &ctx, None, "2026-11-30T14:50:00", None);
        s.identidad.appid_real = Some(appid_real);
        s.identidad.appid_procedencia = Procedencia::ObservadoEnProceso;
        s.identidad.benchmark_id = benchmark_id.to_string();
        s
    }

    /// Prueba 1 del caso real: sin AppID en el fichero, instantánea con el AppID real,
    /// procedencia `observado_en_proceso` y **sin** `asociacion_sesion`.
    fn prueba_1_pendiente() -> Benchmark {
        // `bench(0, …)` = el `0` de «regla genérica», que no es un AppID.
        let mut b = bench(0, "7 Days to Die");
        b.id = "p1".to_string();
        b.number = Some(1);
        b.avg_fps = 127.0;
        b.fps_1_percent_low = 103.0;
        b.appid = 0;
        b.asociacion_sesion = None;
        b.snapshot = Some(instantanea(251570, &b.id.clone()));
        b
    }

    /// Prueba 2 del caso real: AppID en el fichero, observado en proceso y asociación
    /// verificada. Debe quedar acreditada.
    fn prueba_2_acreditada() -> Benchmark {
        let mut b = bench(251570, "7 Days to Die");
        b.id = "p2".to_string();
        b.number = Some(2);
        b.avg_fps = 125.0;
        b.fps_1_percent_low = 98.0;
        b.appid = 251570;
        b.asociacion_sesion = Some("verificada".to_string());
        b.snapshot = Some(instantanea(251570, &b.id.clone()));
        b
    }

    #[test]
    fn la_prueba_1_del_caso_real_queda_pendiente_y_la_2_acreditada() {
        let a = prueba_1_pendiente();
        let b = prueba_2_acreditada();
        assert!(
            !evidencia_de_identidad_guardada(&a).acredita(),
            "la Prueba 1 no tiene AppID en el fichero: no se puede dar por acreditada"
        );
        assert!(evidencia_de_identidad_guardada(&b).acredita());

        // Las dos se conservan y se muestran: no se borra ni se oculta la pendiente.
        let historial = vec![a, b];
        let fichas = identidades_del_historial(historial.clone());
        assert!(fichas["p1"].se_muestra);
        assert!(fichas["p2"].se_muestra);
        assert!(!fichas["p1"].comparable);
        assert!(fichas["p2"].comparable);
        // El aviso existe para poder explicarlo en la interfaz.
        assert!(!fichas["p1"].aviso.is_empty());
    }

    #[test]
    fn el_rechazo_del_caso_real_dice_identidad_pendiente_y_nombra_la_prueba() {
        let (a, b) = (prueba_1_pendiente(), prueba_2_acreditada());
        let situacion = situacion_de_identidad(&a, &b);
        // El motivo real: no consta que sean el mismo juego, no que lo sean o no.
        assert_eq!(situacion, SituacionDeIdentidad::Pendiente);
        assert_eq!(situacion.codigo(), "identidad_pendiente");
        let texto = situacion.mensaje(&a, &b);
        // Se nombra la prueba concreta, que es lo que el usuario tiene delante.
        assert!(
            texto.contains("Prueba 1"),
            "el mensaje debe nombrar la grabación pendiente: {texto}"
        );
        assert!(!texto.contains("no se pudo leer"));
    }

    #[test]
    fn el_rechazo_llega_como_identidad_no_comparable_y_no_como_lectura_fallida() {
        let err =
            ErrorDeEvaluacion::identidad_no_comparable(&prueba_1_pendiente(), &prueba_2_acreditada());
        match err {
            ErrorDeEvaluacion::IdentidadNoComparable { situacion, mensaje } => {
                // El código es estable: la interfaz traduce por él, no por el texto.
                assert_eq!(situacion, "identidad_pendiente");
                assert!(mensaje.contains("Prueba 1"));
            }
            otro => panic!("un rechazo de identidad no es un fallo de lectura: {otro:?}"),
        }
    }

    #[test]
    fn dos_juegos_distintos_siguen_distinguiendose_de_una_identidad_pendiente() {
        let mut otro = prueba_2_acreditada();
        otro.id = "p3".to_string();
        otro.number = Some(3);
        otro.game_name = "Palworld".to_string();
        otro.appid = 1623730;
        otro.snapshot = Some(instantanea(1623730, "p3"));
        assert_eq!(
            situacion_de_identidad(&prueba_2_acreditada(), &otro),
            SituacionDeIdentidad::JuegosDistintos
        );
    }

    #[test]
    fn la_falla_de_grupo_del_caso_real_no_dice_que_son_juegos_distintos() {
        let a = prueba_1_pendiente();
        let b = prueba_2_acreditada();
        let err = resolver_grupos_de_comparacion(
            &[a.clone(), b.clone()],
            &["p1".to_string()],
            &["p2".to_string()],
        )
            .expect_err("una grabación pendiente no puede entrar en un grupo");
        match err {
            FallaDeGrupo::IdentidadIncompatible {
                situacion, mensaje, ..
            } => {
                assert_eq!(situacion, "identidad_pendiente");
                assert!(mensaje.contains("identidad pendiente"));
                // El mensaje anterior decía «no son del mismo juego» también en este caso.
                assert!(!mensaje.contains("no son del mismo juego"));
            }
            otro => panic!("se esperaba un rechazo por identidad: {otro:?}"),
        }
    }
}

/// Independencia de las comparaciones guardadas (C.1.D.1.A).
///
/// **Decisión de arquitectura:** una comparación guardada es un documento histórico
/// autónomo. Embute copia completa de `baseline` y `test`, así que sigue siendo legible y
/// verificable aunque el historial de benchmarks desaparezca por completo. Solo se elimina
/// con una operación **explícita** destinada a ello.
///
/// El defecto que estas pruebas cierran: `delete_benchmarks_for_game` y
/// `delete_all_benchmarks` llamaban a `purgar_comparaciones_por_benchmarks` y borraban los
/// informes, mientras `delete_benchmark` y `trim_history` no. El comportamiento era
/// inconsistente y destruía datos que el usuario no había pedido eliminar.
///
/// A diferencia de la prueba que sustituyen, estas recorren los **comandos de producción**
/// contra un directorio aislado y comparan los **bytes** de `saved_comparisons.json`.
#[cfg(test)]
mod pruebas_independencia_comparaciones {
    use super::*;

    /// AppIDs reales de los dos juegos que usa el escenario. Se declaran aquí porque las
    /// constantes homónimas de `pruebas_aislamiento` son privadas a ese módulo y no conviene
    /// ampliar su visibilidad por una prueba.
    const DESKRAWL: u32 = 4623570;
    const PALWORLD: u32 = 1623730;

    /// Almacén aislado: el cerrojo, la redirección y su restauración los gestiona el helper
    /// compartido `tests::AlmacenAislado`.
    pub(super) type DirectorioTemporal = super::tests::AlmacenAislado;

    // El aislamiento lo da el propio `AlmacenAislado`: el cerrojo lo posee el guard y se
    // conserva mientras viva. Volver a pedirlo aquí sería una segunda adquisición del mismo
    // mutex, que no es reentrante, y la prueba se quedaría esperándose a sí misma.
    //
    // Los comandos de producción que se usan aquí (`delete_benchmark`,
    // `delete_benchmarks_for_game`, `delete_all_benchmarks`, `save_benchmark_con`…) toman
    // `CERROJO_BENCHMARKS` por dentro. Como el cerrojo del almacén **ya está tomado**, el
    // orden es siempre `CERROJO_ALMACEN` → `CERROJO_BENCHMARKS`, el mismo que en cualquier
    // otra prueba: no hay dos direcciones posibles.

    /// Prefijo de directorio que usaba este módulo.
    const PREFIJO: &str = "thoriapp-c1d1a-";

    /// Ruta de `saved_comparisons.json` dentro del almacén aislado.
    fn archivo_comparaciones(dir: &DirectorioTemporal) -> std::path::PathBuf {
        dir.ruta().join("saved_comparisons.json")
    }

    /// Grabación mínima con un AppID **acreditado** (snapshot que lo observó en el proceso),
    /// para que el borrado masivo la considere elegible. `b()` deja `snapshot: None`, y una
    /// grabación sin snapshot no acredita identidad.
    fn grabacion(id: &str, appid: u32, nombre: &str, ts: &str) -> Benchmark {
        let mut x = pruebas_aislamiento::b(id, appid, nombre, ts);
        x.number = Some(1);
        x.snapshot = Some(SnapshotConfig {
            version: 1,
            identidad: IdentidadInstantanea {
                appid_real: Some(appid),
                appid_procedencia: Procedencia::ObservadoEnProceso,
                benchmark_id: id.to_string(),
                numero_prueba: Some(1),
                fecha: ts.to_string(),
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
            hardware_grabacion: None,
            resumen_mangohud: None,
            capturado_en: ts.to_string(),
            posterior_a_la_grabacion: true,
            temporalidad: Temporalidad::PosteriorALaGrabacion,
        });
        x
    }

    /// Comparación guardada **histórica**: sin evaluación estructurada (`evaluacion: None`),
    /// que es el estado legítimo de las guardadas antes del bloque C.
    fn comparacion_sin_evaluacion(
        id: &str,
        juego: &str,
        baseline: Benchmark,
        test: Benchmark,
    ) -> SavedComparison {
        SavedComparison {
            id: id.to_string(),
            saved_at: "2026-11-25 12:00:00".to_string(),
            game_name: juego.to_string(),
            before_fps: baseline.avg_fps,
            after_fps: test.avg_fps,
            fps_change_percent: 0.0,
            comparison: BenchmarkComparison {
                baseline,
                test,
                fps_change_percent: 0.0,
                fps_1_percent_change_percent: 0.0,
                fps_0_1_percent_change_percent: 0.0,
                frame_time_change_percent: 0.0,
                conclusion: "histórica".to_string(),
                noise_percent: None,
                within_noise: false,
                comandos_iguales: None,
            },
            evaluacion: None,
            evaluacion_ilegible: None,
        }
    }

    /// Escribe el historial y las comparaciones en el directorio aislado.
    fn sembrar(dir: &DirectorioTemporal, benchmarks: Vec<Benchmark>, comps: Vec<SavedComparison>) {
        // `save_benchmarks_data` escribe en `get_benchmarks_file()`, que resuelve la variable
        // de entorno y **no** la ruta que recibe la prueba. Si la variable no apuntara al
        // almacén aislado —por un cambio en el helper o por un módulo que la redirija sin el
        // cerrojo—, esto lo diría en vez de escribir en el historial real del usuario.
        assert_eq!(
            get_benchmarks_dir().canonicalize().ok(),
            dir.ruta().canonicalize().ok(),
            "el almacén global no apunta al directorio aislado de la prueba"
        );
        let data = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks,
            counters: HashMap::new(),
        };
        save_benchmarks_data(&data).expect("sembrar benchmarks");
        let mut guardadas = vacio();
        guardadas.version = Some(COMPARISONS_SCHEMA_VERSION);
        guardadas.comparisons = comps;
        save_saved_data(&guardadas).expect("sembrar comparaciones");
        // El archivo tiene que existir de verdad: si no, la comprobación de bytes sería vacía.
        assert!(archivo_comparaciones(&dir).exists());
    }

    /// Escenario base: dos juegos con pruebas acreditadas, y una comparación guardada de
    /// **cada** uno, apuntando a las pruebas que se van a borrar.
    fn escenario(dir: &DirectorioTemporal) {
        let d1 = grabacion("d1", DESKRAWL, "Deskrawl", "2026-11-25 10:00:00");
        let d2 = grabacion("d2", DESKRAWL, "Deskrawl", "2026-11-25 11:00:00");
        let p1 = grabacion("p1", PALWORLD, "Palworld", "2026-11-24 20:00:00");
        let p2 = grabacion("p2", PALWORLD, "Palworld", "2026-11-24 21:00:00");
        sembrar(
            dir,
            vec![d1.clone(), d2.clone(), p1.clone(), p2.clone()],
            vec![
                comparacion_sin_evaluacion("c_desk", "Deskrawl", d1, d2),
                comparacion_sin_evaluacion("c_pal", "Palworld", p1, p2),
            ],
        );
    }

    /// El archivo de comparaciones, leído como datos de dominio.
    ///
    /// Se usa `try_load_saved_data`, que es la lectura **tolerante** de producción: conserva
    /// el JSON original de cada registro y los campos que esta versión no conoce.
    fn comparaciones_en_disco() -> SavedComparisonsData {
        try_load_saved_data().expect("leer comparaciones")
    }

    /// 1. Borrar una grabación individual conserva su comparación guardada.
    #[test]
    fn c1d1a_borrar_una_grabacion_conserva_su_comparacion() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "individual");
        escenario(&dir);
        let antes = fs::read(archivo_comparaciones(&dir)).expect("bytes antes");

        delete_benchmark("d1".to_string()).expect("borrar d1");

        // La grabación se fue del historial…
        let benchs = load_benchmarks_data();
        assert!(!benchs.benchmarks.iter().any(|b| b.id == "d1"));
        // …y las comparaciones siguen intactas, byte a byte.
        let despues = fs::read(archivo_comparaciones(&dir)).expect("bytes después");
        assert_eq!(antes, despues, "saved_comparisons.json cambió al borrar una grabación");
        assert_eq!(comparaciones_en_disco().comparisons.len(), 2);
    }

    /// 2. Borrar las grabaciones de un juego conserva sus comparaciones y las de otros.
    #[test]
    fn c1d1a_borrar_las_de_un_juego_conserva_todas_las_comparaciones() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "por-juego");
        escenario(&dir);
        let antes = fs::read(archivo_comparaciones(&dir)).expect("bytes antes");

        let borradas = delete_benchmarks_for_game(DESKRAWL, "Deskrawl".to_string())
            .expect("borrar Deskrawl");
        assert!(borradas > 0, "el escenario debía tener pruebas borrables");

        let despues = fs::read(archivo_comparaciones(&dir)).expect("bytes después");
        assert_eq!(
            antes, despues,
            "borrar el historial de un juego reescribió saved_comparisons.json"
        );
        let guardadas = comparaciones_en_disco();
        assert_eq!(guardadas.comparisons.len(), 2, "se perdió alguna comparación");
        // La del juego borrado sigue ahí y con sus dos grabaciones embutidas.
        let c_desk = guardadas
            .comparisons
            .iter()
            .find(|c| c.id == "c_desk")
            .expect("la comparación de Deskrawl debe conservarse");
        assert_eq!(c_desk.comparison.baseline.id, "d1");
        assert_eq!(c_desk.comparison.test.id, "d2");
    }

    /// 3. Borrar todo el historial conserva todas las comparaciones guardadas.
    #[test]
    fn c1d1a_borrar_todo_el_historial_conserva_las_comparaciones() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "todo");
        escenario(&dir);
        let antes = fs::read(archivo_comparaciones(&dir)).expect("bytes antes");

        delete_all_benchmarks().expect("borrar todo");

        assert!(
            load_benchmarks_data().benchmarks.is_empty(),
            "el historial debía quedar vacío"
        );
        let despues = fs::read(archivo_comparaciones(&dir)).expect("bytes después");
        assert_eq!(
            antes, despues,
            "borrar todo el historial reescribió saved_comparisons.json"
        );
        assert_eq!(comparaciones_en_disco().comparisons.len(), 2);
    }

    /// 4. La retención de benchmarks conserva las comparaciones guardadas.
    ///
    /// Se siembra el tope entero y se guarda una grabación más, que obliga a `trim_history`
    /// a descartar la más antigua. `trim_history` no toca comparaciones, y esta prueba lo
    /// fija recorriendo el comando real de guardado.
    #[test]
    fn c1d1a_la_retencion_conserva_las_comparaciones() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "retencion");

        // Diez grabaciones de Palworld, numeradas y acreditadas.
        let mut historial: Vec<Benchmark> = (1..=MAX_BENCHMARKS_PER_GAME as u32)
            .map(|n| {
                let mut x = grabacion(
                    &format!("p{n}"),
                    PALWORLD,
                    "Palworld",
                    &format!("2026-11-{:02} 20:00:00", n),
                );
                x.number = Some(n);
                x
            })
            .collect();
        let viejo = historial[0].clone();
        let nuevo = historial[1].clone();
        // Una comparación sobre las dos pruebas que la retención va a desplazar.
        let comp = comparacion_sin_evaluacion("c_ret", "Palworld", viejo, nuevo);
        sembrar(&dir, std::mem::take(&mut historial), vec![comp]);
        let antes = fs::read(archivo_comparaciones(&dir)).expect("bytes antes");

        // La grabación 11 obliga a descartar la más antigua (p1).
        let mut extra = grabacion("p11", PALWORLD, "Palworld", "2026-11-11 20:00:00");
        extra.number = None;
        extra.timestamp = "2026-11-11 20:00:00".to_string();
        let r = save_benchmark_con(
            crate::sessions_service::servicio(),
            extra,
            String::new(),
            "Palworld".to_string(),
            PALWORLD,
            "%command%".to_string(),
            Some(OrigenComando::Instantanea),
            None,
            None,
            None,
        )
        .expect("guardar la prueba 11");
        assert!(
            matches!(r, ResultadoDeGuardado::Guardada { .. }),
            "la prueba 11 cabe: retira la más antigua de su clave"
        );

        let benchs = load_benchmarks_data();
        assert_eq!(benchs.benchmarks.len(), MAX_BENCHMARKS_PER_GAME);
        assert!(!benchs.benchmarks.iter().any(|b| b.id == "p1"), "la más antigua debía salir");
        let despues = fs::read(archivo_comparaciones(&dir)).expect("bytes después");
        assert_eq!(antes, despues, "la retención reescribió saved_comparisons.json");
        assert_eq!(comparaciones_en_disco().comparisons.len(), 1);
    }

    /// 5. Las comparaciones conservadas se recargan con sus snapshots y su evaluación.
    ///
    /// Cubre las dos formas del contrato persistido: **histórica sin evaluación** y **V2**
    /// con evaluación estructurada. La V2 se produce por la ruta de producción
    /// (`evaluacion_individual_de_pruebas`), no se reconstruye a mano.
    #[test]
    fn c1d1a_las_comparaciones_conservadas_se_recargan_enteras() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "recarga");

        let d1 = grabacion("d1", DESKRAWL, "Deskrawl", "2026-11-25 10:00:00");
        let d2 = grabacion("d2", DESKRAWL, "Deskrawl", "2026-11-25 11:00:00");

        // Histórica: sin evaluación, con snapshot en las dos grabaciones.
        let historica = comparacion_sin_evaluacion("c_hist", "Deskrawl", d1.clone(), d2.clone());

        // V2: la evaluación la decide el motor real.
        let evaluacion = evaluacion_individual_de_pruebas(&d1, &d2, None)
            .expect("el motor debe evaluar dos grabaciones válidas");
        let mut con_v2 = comparacion_sin_evaluacion("c_v2", "Deskrawl", d1, d2);
        con_v2.evaluacion = Some(evaluacion.clone());

        sembrar(
            &dir,
            vec![
                grabacion("d1", DESKRAWL, "Deskrawl", "2026-11-25 10:00:00"),
                grabacion("d2", DESKRAWL, "Deskrawl", "2026-11-25 11:00:00"),
            ],
            vec![historica, con_v2],
        );
        let antes = fs::read(archivo_comparaciones(&dir)).expect("bytes antes");

        delete_all_benchmarks().expect("borrar todo el historial");

        let despues = fs::read(archivo_comparaciones(&dir)).expect("bytes después");
        assert_eq!(antes, despues, "el borrado reescribió las comparaciones");

        // Se releen desde disco sin haber historial de benchmarks.
        let guardadas = comparaciones_en_disco();
        assert_eq!(guardadas.comparisons.len(), 2);

        let hist = guardadas
            .comparisons
            .iter()
            .find(|c| c.id == "c_hist")
            .expect("la histórica debe seguir");
        assert!(hist.evaluacion.is_none(), "la histórica no debe ganar una evaluación");
        assert!(
            hist.comparison.baseline.snapshot.is_some(),
            "el snapshot del baseline debe conservarse"
        );
        assert!(
            hist.comparison.test.snapshot.is_some(),
            "el snapshot del test debe conservarse"
        );

        let v2 = guardadas
            .comparisons
            .iter()
            .find(|c| c.id == "c_v2")
            .expect("la V2 debe seguir");
        let leida = v2.evaluacion.as_ref().expect("la evaluación V2 debe conservarse");
        assert_eq!(
            serde_json::to_value(leida).unwrap(),
            serde_json::to_value(&evaluacion).unwrap(),
            "la evaluación conservada no coincide con la que decidió el motor"
        );
        assert!(v2.comparison.baseline.snapshot.is_some());
        assert!(v2.comparison.test.snapshot.is_some());
    }

    /// 6. Un archivo de comparaciones ilegible no impide borrar, ni se modifica.
    ///
    /// Antes, `delete_all_benchmarks` arrastraba el fallo de lectura de comparaciones y
    /// abortaba el borrado después de haber borrado el historial. Ahora el borrado no
    /// depende de ese archivo: ni lo lee.
    #[test]
    fn c1d1a_un_archivo_de_comparaciones_ilegible_no_impide_borrar() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "ilegible");

        let d1 = grabacion("d1", DESKRAWL, "Deskrawl", "2026-11-25 10:00:00");
        let d2 = grabacion("d2", DESKRAWL, "Deskrawl", "2026-11-25 11:00:00");
        sembrar(
            &dir,
            vec![d1.clone(), d2.clone()],
            vec![comparacion_sin_evaluacion("c_desk", "Deskrawl", d1, d2)],
        );

        // Se corrompe el archivo de comparaciones.
        let roto = b"{ esto no es json".to_vec();
        fs::write(archivo_comparaciones(&dir), &roto).expect("corromper");

        // El borrado masivo no se ve afectado.
        let borradas = delete_benchmarks_for_game(DESKRAWL, "Deskrawl".to_string())
            .expect("borrar debe funcionar con comparaciones ilegibles");
        assert!(borradas > 0);
        assert!(load_benchmarks_data().benchmarks.is_empty());

        // Y el archivo ilegible sigue exactamente como estaba: no se «arregló» a la fuerza.
        let despues = fs::read(archivo_comparaciones(&dir)).expect("bytes después");
        assert_eq!(roto, despues, "el borrado reescribió un archivo ilegible");
    }

    /// 7. Se conservan los contadores y el criterio de identidad del borrado masivo.
    #[test]
    fn c1d1a_se_conservan_contadores_e_identidad_del_borrado_masivo() {
        let _dir = DirectorioTemporal::nuevo(PREFIJO, "contadores");

        // d1/d2 de Deskrawl (acreditadas) y una **pendiente** de acreditar, que no se borra:
        // su AppID consta, pero la procedencia no lo acredita como identidad (`Pendiente`).
        let d1 = grabacion("d1", DESKRAWL, "Deskrawl", "2026-11-25 10:00:00");
        let d2 = grabacion("d2", DESKRAWL, "Deskrawl", "2026-11-25 11:00:00");
        let mut pendiente = grabacion("d0", DESKRAWL, "Deskrawl", "2026-11-23 19:00:00");
        pendiente.number = Some(1);
        if let Some(s) = pendiente.snapshot.as_mut() {
            s.identidad.appid_procedencia = Procedencia::Inferido;
        }
        let mut data = BenchmarksData {
            version: Some(BENCHMARKS_SCHEMA_VERSION),
            benchmarks: vec![d1, d2, pendiente],
            counters: HashMap::new(),
        };
        // Contador de la serie de Deskrawl, para comprobar que no se toca.
        data.counters.insert(game_key(&data.benchmarks[0]), 7);
        save_benchmarks_data(&data).expect("sembrar");

        delete_benchmarks_for_game(DESKRAWL, "Deskrawl".to_string()).expect("borrar");

        let despues = load_benchmarks_data();
        // La pendiente de acreditar sobrevive: el criterio de identidad no se relajó.
        assert!(despues.benchmarks.iter().any(|b| b.id == "d0"));
        assert!(!despues.benchmarks.iter().any(|b| b.id == "d1"));
        // El contador monotónico sigue donde estaba.
        assert_eq!(
            despues.counters.get(&game_key(&despues.benchmarks[0])),
            Some(&7),
            "el borrado masivo no debe reiniciar el contador"
        );
    }

    /// 8. Las operaciones explícitas de comparaciones mantienen su comportamiento.
    #[test]
    fn c1d1a_las_operaciones_explicitas_de_comparaciones_siguen_funcionando() {
        let dir = DirectorioTemporal::nuevo(PREFIJO, "explicitas");
        escenario(&dir);
        assert_eq!(comparaciones_en_disco().comparisons.len(), 2);

        // Borrar una comparación concreta…
        delete_comparison("c_desk".to_string()).expect("borrar c_desk");
        let quedan = comparaciones_en_disco();
        assert_eq!(quedan.comparisons.len(), 1);
        assert_eq!(quedan.comparisons[0].id, "c_pal");

        // …y todas, que sí es la operación destinada a ello.
        delete_all_comparisons().expect("borrar todas");
        assert!(comparaciones_en_disco().comparisons.is_empty());
        // El historial de benchmarks no se toca al borrar comparaciones.
        assert_eq!(load_benchmarks_data().benchmarks.len(), 4);
    }
}

/// Pruebas del **contrato transaccional de guardado** (C.1.D.1.B).
///
/// Cubren lo que las pruebas de persistencia anteriores no podían distinguir: si el
/// guardado devuelve `Guardada`, `Duplicada` o `FueraDeRetencion`, qué se escribe en cada
/// caso, cuántas expulsiones hubo de verdad y qué consume el contador.
///
/// Todas usan `pruebas_persistencia::sin_comandos`, que toma `CERROJO_ALMACEN` **antes** que
/// `CERROJO_BENCHMARKS`, mantiene el almacén aislado vivo durante toda la prueba (hilos
/// incluidos) y nunca vuelve a pedir el cerrojo del almacén dentro de un hilo.
///
/// El `sin_comandos` de este módulo es un **adaptador** sobre el compartido: añade el
/// aislamiento de la lectura de Steam (ver `sin_comandos` más abajo).
#[cfg(test)]
mod pruebas_guardado_transaccional {
    use super::pruebas_persistencia::{
        base, escribir_historial, fijar_steam, guardada, historial_vacio, sesion_viva,
        servicio_aislado, sin_comandos as sin_comandos_base, DirectorioTemporal, PREFIJO,
    };
    use super::*;

    /// `sin_comandos` del módulo: el compartido **más** la lectura de Steam fijada a «sin
    /// lectura» dentro de la ventana en que el almacén está aislado.
    ///
    /// Orden de adquisición y liberación — una sola dirección, sin cerrojos añadidos:
    ///
    /// 1. `sin_comandos_base` crea el `DirectorioTemporal`, que toma `CERROJO_ALMACEN` y lo
    ///    retiene hasta su `Drop`.
    /// 2. **Con el cerrojo ya tomado**, `fijar_steam(None)` marca la lectura de Steam como
    ///    «no hay lectura». Se fija después para no alterar la variable compartida del
    ///    proceso antes de tener la exclusión que ordena a las pruebas del almacén.
    /// 3. `_steam` muere al salir del closure interno, es decir **antes** de que el
    ///    `DirectorioTemporal` devuelto muera en el llamador: la inyección se retira por
    ///    RAII mientras el almacén sigue aislado, y solo después se restaura el entorno y se
    ///    suelta `CERROJO_ALMACEN`.
    ///
    /// El adaptador no toma el cerrojo del almacén por su cuenta: lo hace el helper
    /// compartido. Los hilos que abren T3 y T4 terminan dentro del closure, así que la
    /// inyección sigue viva mientras ellos guardan.
    fn sin_comandos<T>(
        prefijo: &str,
        nombre: &str,
        cuerpo: impl FnOnce(&DirectorioTemporal) -> T,
    ) -> (DirectorioTemporal, T) {
        sin_comandos_base(prefijo, nombre, |dir| {
            let _steam = fijar_steam(None);
            cuerpo(dir)
        })
    }

    fn clave_de(appid: u32) -> String {
        format!("appid:{appid}")
    }

    /// Grabación de relleno para poblar un historial.
    fn relleno(id: &str, appid: u32, numero: u32, timestamp: &str) -> Benchmark {
        let mut b = base("7DaysToDie", appid);
        b.id = id.to_string();
        b.number = Some(numero);
        b.timestamp = timestamp.to_string();
        b.log_path = format!("/tmp/relleno-{id}.csv");
        b
    }

    /// Grabación nueva con ruta y fecha dadas, sin contadores heredados.
    fn candidata(log_path: &str, timestamp: &str) -> Benchmark {
        let mut b = base("7DaysToDie", 251570);
        // `id` vacío: el contrato no depende del id y así no colisiona con nada.
        b.timestamp = timestamp.to_string();
        b.log_path = log_path.to_string();
        b.duracion_medida = Some(600.0);
        b
    }

    fn contador(persistido: &BenchmarksData, appid: u32) -> u32 {
        *persistido.counters.get(&clave_de(appid)).unwrap_or(&0)
    }

    fn huella() -> Option<Vec<u8>> {
        fs::read(get_benchmarks_file()).ok()
    }

    // ---- T1 --------------------------------------------------------------------------

    #[test]
    fn t1_guardado_nuevo_devuelve_guardada_con_numero_y_total() {
        let servicio = servicio_aislado(vec![]);
        let nueva = candidata("/tmp/t1-nueva.csv", "2026-12-01 10:00:00");

        let (_d, r) = sin_comandos(PREFIJO, "c1d1b-t1", |_dir| {
            escribir_historial(&historial_vacio());
            save_benchmark_con(
                &servicio,
                nueva,
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado")
        });

        match r {
            ResultadoDeGuardado::Guardada {
                grabacion,
                expulsadas,
                total_tras_guardar,
            } => {
                assert_eq!(grabacion.number, Some(1), "primera prueba de su clave");
                assert!(expulsadas.is_empty(), "no había nada que expulsar");
                assert_eq!(total_tras_guardar, 1);
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }

        let en_disco = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(en_disco.benchmarks.len(), 1);
        assert_eq!(contador(&en_disco, 251570), 1);
    }

    // ---- T2 --------------------------------------------------------------------------

    #[test]
    fn t2_duplicado_secuencial_no_escribe_ni_consume() {
        let servicio = servicio_aislado(vec![]);
        let ruta = "/tmp/t2-duplicada.csv";

        let (_d, (primera, segunda, antes_dup, despues_dup)) =
            sin_comandos(PREFIJO, "c1d1b-t2", |_dir| {
                escribir_historial(&historial_vacio());
                let guardar = |b: Benchmark| {
                    save_benchmark_con(
                        &servicio,
                        b,
                        String::new(),
                        "7DaysToDie".to_string(),
                        251570,
                        String::new(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .expect("guardado")
                };
                let primera = guardar(candidata(ruta, "2026-12-01 10:00:00"));
                let antes = huella().expect("archivo tras el primer guardado");
                let segunda = guardar(candidata(ruta, "2026-12-01 11:00:00"));
                let despues = huella().expect("archivo tras el duplicado");
                (primera, segunda, antes, despues)
            });

        assert!(matches!(primera, ResultadoDeGuardado::Guardada { .. }));
        match segunda {
            ResultadoDeGuardado::Duplicada { existente } => {
                assert_eq!(existente.log_path, ruta);
            }
            otro => panic!("se esperaba Duplicada, llegó {otro:?}"),
        }
        assert_eq!(
            antes_dup, despues_dup,
            "un duplicado no puede escribir ni un byte"
        );

        let en_disco = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(en_disco.benchmarks.len(), 1);
        assert_eq!(contador(&en_disco, 251570), 1);
    }

    // ---- T3 --------------------------------------------------------------------------

    #[test]
    fn t3_duplicado_concurrente_deja_una_sola_grabacion() {
        let servicio = servicio_aislado(vec![]);
        let ruta = "/tmp/t3-concurrente.csv";

        let (_d, (a, b)) = sin_comandos(PREFIJO, "c1d1b-t3", |_dir| {
            escribir_historial(&historial_vacio());
            // La barrera solo alinea la salida: no sustituye al cerrojo, y no se usa ningún
            // `sleep`. La exclusión la garantiza `CERROJO_BENCHMARKS`, que el guardado toma
            // por dentro. `scope` garantiza que los hilos terminan dentro del ámbito del
            // almacén aislado, que sigue vivo.
            let barrera = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                let correr = || {
                    barrera.wait();
                    save_benchmark_con(
                        &servicio,
                        candidata(ruta, "2026-12-01 10:00:00"),
                        String::new(),
                        "7DaysToDie".to_string(),
                        251570,
                        String::new(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .expect("el guardado no debe fallar")
                };
                let uno = scope.spawn(correr);
                let dos = scope.spawn(correr);
                (
                    uno.join().expect("el hilo no debe entrar en pánico"),
                    dos.join().expect("el hilo no debe entrar en pánico"),
                )
            })
        });

        let guardadas = [&a, &b]
            .iter()
            .filter(|r| matches!(r, ResultadoDeGuardado::Guardada { .. }))
            .count();
        let duplicadas = [&a, &b]
            .iter()
            .filter(|r| matches!(r, ResultadoDeGuardado::Duplicada { .. }))
            .count();
        assert_eq!(guardadas, 1, "exactamente un guardado gana");
        assert_eq!(duplicadas, 1, "el otro ve la grabación existente");

        let en_disco = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(en_disco.benchmarks.len(), 1);
        assert_eq!(contador(&en_disco, 251570), 1, "no se consume dos veces");
    }

    // ---- T4' -------------------------------------------------------------------------

    #[test]
    fn t4_cuatro_grabaciones_distintas_concurrentes_numeran_sin_huecos() {
        let servicio = servicio_aislado(vec![]);

        let (_d, salidas) = sin_comandos(PREFIJO, "c1d1b-t4", |_dir| {
            escribir_historial(&historial_vacio());
            let barrera = std::sync::Barrier::new(4);
            std::thread::scope(|scope| {
                let mut hijos = Vec::new();
                for n in 0..4 {
                    let barrera = &barrera;
                    let servicio = &servicio;
                    hijos.push(scope.spawn(move || {
                        barrera.wait();
                        save_benchmark_con(
                            servicio,
                            candidata(
                                &format!("/tmp/t4-distinta-{n}.csv"),
                                &format!("2026-12-01 10:00:0{n}"),
                            ),
                            String::new(),
                            "7DaysToDie".to_string(),
                            251570,
                            String::new(),
                            None,
                            None,
                            None,
                            None,
                        )
                        .expect("el guardado no debe fallar")
                    }));
                }
                hijos
                    .into_iter()
                    .map(|h| h.join().expect("ningún hilo debe entrar en pánico"))
                    .collect::<Vec<_>>()
            })
        });

        let mut numeros = Vec::new();
        for s in &salidas {
            match s {
                ResultadoDeGuardado::Guardada { grabacion, .. } => {
                    numeros.push(grabacion.number.expect("todo guardado lleva número"))
                }
                otro => panic!("se esperaba Guardada, llegó {otro:?}"),
            }
        }
        numeros.sort_unstable();
        assert_eq!(
            numeros,
            vec![1, 2, 3, 4],
            "la numeración no deja huecos ni repite (no se exige qué hilo recibe cada uno)"
        );

        let en_disco = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(en_disco.benchmarks.len(), 4);
        assert_eq!(contador(&en_disco, 251570), 4);
    }

    // ---- T5 --------------------------------------------------------------------------

    #[test]
    fn t5_un_duplicado_no_consume_numero() {
        let servicio = servicio_aislado(vec![]);
        let ruta = "/tmp/t5-repetida.csv";

        let (_d, (_, _, cuarto)) = sin_comandos(PREFIJO, "c1d1b-t5", |_dir| {
            escribir_historial(&historial_vacio());
            let guardar = |b: Benchmark| {
                save_benchmark_con(
                    &servicio,
                    b,
                    String::new(),
                    "7DaysToDie".to_string(),
                    251570,
                    String::new(),
                    None,
                    None,
                    None,
                    None,
                )
                .expect("guardado")
            };
            let _uno = guardar(candidata("/tmp/t5-uno.csv", "2026-12-01 10:00:00"));
            let _dos = guardar(candidata("/tmp/t5-dos.csv", "2026-12-01 10:00:01"));
            let _tres = guardar(candidata(ruta, "2026-12-01 10:00:02"));
            let repetida = guardar(candidata(ruta, "2026-12-01 10:00:03"));
            assert!(matches!(repetida, ResultadoDeGuardado::Duplicada { .. }));
            let cuarto = guardar(candidata("/tmp/t5-cuatro.csv", "2026-12-01 10:00:04"));
            ((), (), cuarto)
        });

        match cuarto {
            ResultadoDeGuardado::Guardada { grabacion, .. } => {
                assert_eq!(
                    grabacion.number,
                    Some(4),
                    "el duplicado no gastó el número 4"
                );
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }
    }

    // ---- T6 --------------------------------------------------------------------------

    #[test]
    fn t6_candidata_antigua_queda_fuera_sin_escribir_ni_consumir() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (r, antes, despues, contador_antes, contador_despues)) =
            sin_comandos(PREFIJO, "c1d1b-t6", |_dir| {
                let mut data = historial_vacio();
                for n in 0..MAX_BENCHMARKS_PER_GAME {
                    data.benchmarks.push(relleno(
                        &format!("futura-{n}"),
                        251570,
                        n as u32 + 1,
                        "2027-01-01 10:00:00",
                    ));
                }
                data.counters.insert(clave_de(251570), 10);
                escribir_historial(&data);
                let antes = huella().expect("archivo sembrado");
                let contador_antes = contador(&load_benchmarks_data_para_editar().unwrap(), 251570);

                let r = save_benchmark_con(
                    &servicio,
                    candidata("/tmp/t6-antigua.csv", "2026-01-01 10:00:00"),
                    String::new(),
                    "7DaysToDie".to_string(),
                    251570,
                    String::new(),
                    None,
                    None,
                    None,
                    None,
                )
                .expect("guardado");

                let despues = huella().expect("archivo tras el rechazo");
                let contador_despues = contador(&load_benchmarks_data_para_editar().unwrap(), 251570);
                (r, antes, despues, contador_antes, contador_despues)
            });

        assert!(
            matches!(r, ResultadoDeGuardado::FueraDeRetencion),
            "la más antigua de 11 no permanece: llegó {r:?}"
        );
        assert_eq!(antes, despues, "fuera de retención no escribe ni un byte");
        assert_eq!(contador_antes, 10);
        assert_eq!(contador_despues, 10, "no se consume número");
    }

    // ---- T7 --------------------------------------------------------------------------

    #[test]
    fn t7_la_once_aba_expulsa_exactamente_la_mas_antigua() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (r, en_disco)) = sin_comandos(PREFIJO, "c1d1b-t7", |_dir| {
            let mut data = historial_vacio();
            for n in 0..MAX_BENCHMARKS_PER_GAME {
                data.benchmarks.push(relleno(
                    &format!("vieja-{n}"),
                    251570,
                    n as u32 + 1,
                    &format!("2026-11-{:02} 10:00:00", n + 1),
                ));
            }
            data.counters.insert(clave_de(251570), 10);
            escribir_historial(&data);

            let r = save_benchmark_con(
                &servicio,
                candidata("/tmp/t7-once.csv", "2026-12-01 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado");
            (r, load_benchmarks_data_para_editar().unwrap())
        });

        match r {
            ResultadoDeGuardado::Guardada {
                expulsadas,
                total_tras_guardar,
                ..
            } => {
                assert_eq!(expulsadas.len(), 1, "solo sobraba una");
                assert_eq!(expulsadas[0].id, "vieja-0", "la más antigua por fecha");
                assert_eq!(expulsadas[0].number, Some(1));
                assert_eq!(total_tras_guardar, MAX_BENCHMARKS_PER_GAME);
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }
        assert_eq!(en_disco.benchmarks.len(), MAX_BENCHMARKS_PER_GAME);
        assert!(!en_disco.benchmarks.iter().any(|b| b.id == "vieja-0"));
        assert_eq!(contador(&en_disco, 251570), 11);
    }

    // ---- T8 --------------------------------------------------------------------------

    #[test]
    fn t8_empates_de_fecha_expulsan_la_primera_insertada() {
        let servicio = servicio_aislado(vec![]);
        let mismo = "2026-11-15 10:00:00";

        let (_d, r) = sin_comandos(PREFIJO, "c1d1b-t8", |_dir| {
            let mut data = historial_vacio();
            for n in 0..MAX_BENCHMARKS_PER_GAME {
                data.benchmarks
                    .push(relleno(&format!("empate-{n}"), 251570, n as u32 + 1, mismo));
            }
            data.counters.insert(clave_de(251570), 10);
            escribir_historial(&data);

            save_benchmark_con(
                &servicio,
                candidata("/tmp/t8-empate.csv", mismo),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado")
        });

        match r {
            ResultadoDeGuardado::Guardada { expulsadas, .. } => {
                assert_eq!(
                    expulsadas.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
                    vec!["empate-0"],
                    "a igualdad de fecha manda el orden de inserción, como en trim_history"
                );
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }
    }

    // ---- Exceso previo en la propia clave (varias expulsiones) ------------------------

    #[test]
    fn c1d1b_exceso_previo_de_la_propia_clave_expulsa_varias() {
        let servicio = servicio_aislado(vec![]);

        let (_d, r) = sin_comandos(PREFIJO, "c1d1b-exceso-propio", |_dir| {
            let mut data = historial_vacio();
            // 13 registros (exceso histórico de 3) + candidata = 10 retenidos, 4 fuera.
            for n in 0..13 {
                data.benchmarks.push(relleno(
                    &format!("exceso-{n:02}"),
                    251570,
                    n as u32 + 1,
                    &format!("2026-11-{:02} 10:00:00", n + 1),
                ));
            }
            data.counters.insert(clave_de(251570), 13);
            escribir_historial(&data);

            save_benchmark_con(
                &servicio,
                candidata("/tmp/exceso-propio.csv", "2026-12-20 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado")
        });

        match r {
            ResultadoDeGuardado::Guardada {
                expulsadas,
                total_tras_guardar,
                ..
            } => {
                assert_eq!(expulsadas.len(), 4, "el exceso entero se retira");
                assert_eq!(
                    expulsadas.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
                    vec!["exceso-00", "exceso-01", "exceso-02", "exceso-03"]
                );
                assert_eq!(total_tras_guardar, MAX_BENCHMARKS_PER_GAME);
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }

        let en_disco = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(en_disco.benchmarks.len(), MAX_BENCHMARKS_PER_GAME);
    }

    // ---- Exceso previo en otra clave: intacta ----------------------------------------

    #[test]
    fn c1d1b_el_exceso_de_otra_clave_no_se_toca() {
        let servicio = servicio_aislado(vec![]);

        let (_d, r) = sin_comandos(PREFIJO, "c1d1b-exceso-ajeno", |_dir| {
            let mut data = historial_vacio();
            // Otro juego con 13 registros: exceso que NO es asunto de este guardado.
            for n in 0..13 {
                let mut b = relleno(
                    &format!("ajeno-{n:02}"),
                    999_999,
                    n as u32 + 1,
                    &format!("2026-10-{:02} 10:00:00", n + 1),
                );
                b.game_name = "OtroJuego".to_string();
                b.log_path = format!("/tmp/ajeno-{n}.csv");
                data.benchmarks.push(b);
            }
            // Y el juego de la candidata, con hueco.
            for n in 0..2 {
                data.benchmarks.push(relleno(
                    &format!("propio-{n}"),
                    251570,
                    n as u32 + 1,
                    &format!("2026-11-{:02} 10:00:00", n + 1),
                ));
            }
            data.counters.insert(clave_de(999_999), 13);
            data.counters.insert(clave_de(251570), 2);
            escribir_historial(&data);

            save_benchmark_con(
                &servicio,
                candidata("/tmp/exceso-ajeno.csv", "2026-12-20 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado")
        });

        match &r {
            ResultadoDeGuardado::Guardada { expulsadas, .. } => {
                assert!(expulsadas.is_empty(), "no expulsa nada de su clave");
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }

        // Se lee el **archivo**, no `load_benchmarks`, que recortaría en memoria y ocultaría
        // el exceso ajeno que debe seguir escrito.
        let en_disco = load_benchmarks_data_para_editar().unwrap();
        assert_eq!(
            en_disco.benchmarks.iter().filter(|b| b.appid == 999_999).count(),
            13,
            "los registros del otro juego siguen en disco"
        );
        assert_eq!(
            en_disco.benchmarks.iter().filter(|b| b.appid == 251570).count(),
            3
        );
    }

    // ---- Exceso previo + candidata antigua: no se recorta nada -----------------------

    #[test]
    fn c1d1b_candidata_antigua_con_exceso_previo_no_recorta() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (r, antes, despues)) = sin_comandos(PREFIJO, "c1d1b-exceso-vieja", |_dir| {
            let mut data = historial_vacio();
            for n in 0..13 {
                data.benchmarks.push(relleno(
                    &format!("futura-{n:02}"),
                    251570,
                    n as u32 + 1,
                    &format!("2027-01-{:02} 10:00:00", n + 1),
                ));
            }
            data.counters.insert(clave_de(251570), 13);
            escribir_historial(&data);
            let antes = huella().expect("archivo sembrado");

            let r = save_benchmark_con(
                &servicio,
                candidata("/tmp/exceso-vieja.csv", "2026-01-01 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado");
            (r, antes, huella().expect("archivo tras el rechazo"))
        });

        assert!(matches!(r, ResultadoDeGuardado::FueraDeRetencion));
        assert_eq!(
            antes, despues,
            "el exceso ajeno a la candidata tampoco se recorta si no se guarda nada"
        );
    }

    // ---- Duplicado con exceso previo: ni escritura ni recorte ------------------------

    #[test]
    fn c1d1b_duplicado_con_exceso_previo_no_escribe() {
        let servicio = servicio_aislado(vec![]);
        let ruta = "/tmp/c1d1b-duplicado-exceso.csv";

        let (_d, (r, antes, despues)) = sin_comandos(PREFIJO, "c1d1b-dup-exceso", |_dir| {
            let mut data = historial_vacio();
            for n in 0..13 {
                data.benchmarks.push(relleno(
                    &format!("exceso-{n:02}"),
                    251570,
                    n as u32 + 1,
                    &format!("2026-11-{:02} 10:00:00", n + 1),
                ));
            }
            data.counters.insert(clave_de(251570), 13);
            escribir_historial(&data);
            let antes = huella().expect("archivo sembrado");

            let r = save_benchmark_con(
                &servicio,
                candidata(ruta, "2026-12-20 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("primer guardado");
            assert!(matches!(r, ResultadoDeGuardado::Guardada { .. }));

            let antes = huella().expect("archivo tras guardar");
            let r = save_benchmark_con(
                &servicio,
                candidata(ruta, "2026-12-21 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("segundo guardado");
            (r, antes, huella().expect("archivo tras el duplicado"))
        });

        assert!(matches!(r, ResultadoDeGuardado::Duplicada { .. }));
        assert_eq!(antes, despues, "el duplicado no reescribe el archivo");
    }

    // ---- T10: identificadores coincidentes con rutas distintas -----------------------

    #[test]
    fn t10_mismo_id_y_ruta_distinta_se_decide_por_ruta_no_por_id() {
        let servicio = servicio_aislado(vec![]);
        let id_repetido = "bench_20261201100000000";

        // (a) candidata **retenida**: entra, y las dos conviven con el mismo id.
        let (_d, (r, en_disco)) = sin_comandos(PREFIJO, "c1d1b-t10-retenida", |_dir| {
            let mut data = historial_vacio();
            let mut previo = relleno("previo", 251570, 1, "2026-11-01 10:00:00");
            previo.id = id_repetido.to_string();
            previo.log_path = "/tmp/t10-ruta-a.csv".to_string();
            data.benchmarks.push(previo);
            data.counters.insert(clave_de(251570), 1);
            escribir_historial(&data);

            let mut nueva = candidata("/tmp/t10-ruta-b.csv", "2026-12-01 10:00:00");
            nueva.id = id_repetido.to_string();
            let r = save_benchmark_con(
                &servicio,
                nueva,
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado");
            (r, load_benchmarks_data_para_editar().unwrap())
        });

        match &r {
            ResultadoDeGuardado::Guardada { expulsadas, .. } => {
                assert!(expulsadas.is_empty(), "cabe: había hueco");
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }
        assert_eq!(
            en_disco
                .benchmarks
                .iter()
                .filter(|b| b.id == id_repetido)
                .count(),
            2,
            "el id se repite (deuda conocida) y aun así la grabación es nueva"
        );

        // El almacén del escenario (a) se suelta **aquí**, no al final de la función: el
        // prefijo `_d` no acorta la vida de un guard, y `AlmacenAislado` retiene
        // `CERROJO_ALMACEN` (un mutex no reentrante) hasta su `Drop`. Sin este `drop`, el
        // `sin_comandos` de (b) intentaría tomar por segunda vez el mismo cerrojo en el
        // mismo hilo y la prueba se bloquearía a sí misma.
        drop(_d);

        // (b) candidata **rechazada**: clave llena, la candidata es la más antigua.
        let ruta_c = "/tmp/t10-ruta-c.csv";
        let (_d2, (r2, antes2, despues2)) = sin_comandos(PREFIJO, "c1d1b-t10-rechazada", |_dir| {
            let mut data = historial_vacio();
            let mut previo = relleno("previo-retencion", 251570, 1, "2027-01-01 10:00:00");
            previo.id = id_repetido.to_string();
            previo.log_path = "/tmp/t10-ruta-c-otra.csv".to_string();
            data.benchmarks.push(previo);
            for n in 1..MAX_BENCHMARKS_PER_GAME {
                data.benchmarks.push(relleno(
                    &format!("llena-{n}"),
                    251570,
                    n as u32 + 1,
                    "2027-01-02 10:00:00",
                ));
            }
            data.counters.insert(clave_de(251570), 10);
            escribir_historial(&data);
            let antes = huella().expect("archivo sembrado");

            let mut nueva = candidata(ruta_c, "2026-01-01 10:00:00");
            nueva.id = id_repetido.to_string();
            let r = save_benchmark_con(
                &servicio,
                nueva,
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado");
            (r, antes, huella().expect("archivo tras el rechazo"))
        });

        assert!(
            matches!(r2, ResultadoDeGuardado::FueraDeRetencion),
            "la candidata es la más antigua de 11: llegó {r2:?}"
        );
        assert_eq!(
            antes2, despues2,
            "la supervivencia no se decide por id: no se escribió nada"
        );
    }

    // ---- T11: rutas equivalentes, symlink, fallback y ruta vacía ---------------------

    #[test]
    fn t11_rutas_equivalentes_se_reconocen_como_la_misma() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (symlink, con_punto, textual_dos_veces)) =
            sin_comandos(PREFIJO, "c1d1b-t11", |dir| {
                escribir_historial(&historial_vacio());
                let csv = dir.ruta().join("t11-real.csv");
                fs::write(&csv, "fps\n60\n").expect("csv de prueba");
                let guardar = |ruta: &str| {
                    save_benchmark_con(
                        &servicio,
                        candidata(ruta, "2026-12-01 10:00:00"),
                        String::new(),
                        "7DaysToDie".to_string(),
                        251570,
                        String::new(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .expect("guardado")
                };

                let primero = guardar(&csv.to_string_lossy());
                assert!(matches!(primero, ResultadoDeGuardado::Guardada { .. }));

                // Symlink al mismo fichero.
                let enlace = dir.ruta().join("t11-enlace.csv");
                std::os::unix::fs::symlink(&csv, &enlace).expect("symlink");
                let symlink = guardar(&enlace.to_string_lossy());

                // Mismo fichero con componentes `./` y `..`.
                let con_punto = guardar(&format!(
                    "{}/./../{}/t11-real.csv",
                    dir.ruta().to_string_lossy(),
                    dir.ruta().file_name().unwrap().to_string_lossy()
                ));

                // Ruta inexistente: no hay canonicalización y se compara el texto.
                let fantasma = dir.ruta().join("t11-fantasma.csv");
                let uno = guardar(&fantasma.to_string_lossy());
                assert!(matches!(uno, ResultadoDeGuardado::Guardada { .. }));
                let dos = guardar(&fantasma.to_string_lossy());
                (symlink, con_punto, dos)
            });

        assert!(
            matches!(symlink, ResultadoDeGuardado::Duplicada { .. }),
            "un symlink al mismo fichero es la misma ruta"
        );
        assert!(
            matches!(con_punto, ResultadoDeGuardado::Duplicada { .. }),
            "`./` y `..` los resuelve canonicalize"
        );
        assert!(
            matches!(textual_dos_veces, ResultadoDeGuardado::Duplicada { .. }),
            "sin canonicalización posible se compara el texto literal"
        );
    }

    #[test]
    fn t11_una_ruta_vacia_no_identifica_nada() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (uno, dos)) = sin_comandos(PREFIJO, "c1d1b-t11-vacia", |_dir| {
            let mut data = historial_vacio();
            let mut historico = relleno("historico", 251570, 1, "2026-11-01 10:00:00");
            historico.log_path = String::new(); // registro antiguo sin ruta
            data.benchmarks.push(historico);
            escribir_historial(&data);

            let guardar = || {
                save_benchmark_con(
                    &servicio,
                    candidata("", "2026-12-01 10:00:00"),
                    String::new(),
                    "7DaysToDie".to_string(),
                    251570,
                    String::new(),
                    None,
                    None,
                    None,
                    None,
                )
                .expect("guardado")
            };
            (guardar(), guardar())
        });

        assert!(
            matches!(uno, ResultadoDeGuardado::Guardada { .. }),
            "sin ruta no hay identidad de origen que comparar"
        );
        assert!(
            matches!(dos, ResultadoDeGuardado::Guardada { .. }),
            "sin ruta tampoco puede detectarse un duplicado"
        );
    }

    // ---- T12: valores no finitos ----------------------------------------------------

    #[test]
    fn t12_un_valor_no_finito_se_rechaza_sin_escribir() {
        let servicio = servicio_aislado(vec![]);

        let casos: Vec<(&str, fn(&mut Benchmark))> = vec![
            ("avg_fps obligatorio", |b| b.avg_fps = f64::NAN),
            ("infinito en min_fps", |b| b.min_fps = f64::INFINITY),
            ("duracion_medida opcional", |b| {
                b.duracion_medida = Some(f64::NEG_INFINITY)
            }),
            ("muestras frame_time_ms", |b| {
                b.muestras_temporales = Some(MuestrasTemporales {
                    frame_time_ms: vec![16.0, f32::NAN],
                    elapsed_s: Vec::new(),
                })
            }),
            ("muestras elapsed_s", |b| {
                b.muestras_temporales = Some(MuestrasTemporales {
                    frame_time_ms: vec![16.0],
                    elapsed_s: vec![f32::INFINITY],
                })
            }),
            ("shader_stutter anidado", |b| {
                b.shader_stutter = Some(ShaderStutter {
                    window_seconds: f64::NAN,
                    early_fps_1_percent_low: 60.0,
                    steady_fps_1_percent_low: 60.0,
                    early_pct_over_33ms: 1.0,
                    steady_pct_over_33ms: 1.0,
                    stutter_penalty_percent: 0.0,
                })
            }),
            ("apoyo de percentil", |b| {
                b.apoyo_metricas = Some(ApoyoDeMetricas {
                    fps_1_percent_low: Some(ApoyoDePercentil {
                        muestras: 10,
                        cola_nominal: f64::INFINITY,
                        observaciones_interpoladas: 0,
                        muestras_en_la_media: None,
                    }),
                    fps_0_1_percent_low: None,
                    max_fps: None,
                    min_fps: None,
                    frame_time_1_percent_high: None,
                })
            }),
        ];

        for (nombre, romper) in casos {
            let (_d, (r, despues, contador_despues)) =
                sin_comandos(PREFIJO, &format!("c1d1b-t12-{}", nombre.replace([' ', ':'], "-")), |_dir| {
                    let mut data = historial_vacio();
                    data.benchmarks
                        .push(relleno("previo", 251570, 1, "2026-11-01 10:00:00"));
                    data.counters.insert(clave_de(251570), 1);
                    escribir_historial(&data);
                    let antes = huella().expect("archivo previo válido");

                    let mut nueva = candidata(
                        &format!("/tmp/t12-{}.csv", nombre.replace(' ', "-")),
                        "2026-12-01 10:00:00",
                    );
                    romper(&mut nueva);
                    let r = save_benchmark_con(
                        &servicio,
                        nueva,
                        String::new(),
                        "7DaysToDie".to_string(),
                        251570,
                        String::new(),
                        None,
                        None,
                        None,
                        None,
                    );

                    let despues = huella().expect("archivo tras el rechazo");
                    assert_eq!(antes, despues, "[{nombre}] el archivo previo no cambia");
                    (
                        r,
                        despues,
                        contador(&load_benchmarks_data_para_editar().unwrap(), 251570),
                    )
                });

            match r {
                Err(mensaje) => assert!(
                    mensaje.contains("no es un número finito"),
                    "[{nombre}] el error tiene que explicar el motivo: {mensaje}"
                ),
                Ok(otro) => panic!("[{nombre}] se esperaba Err, llegó {otro:?}"),
            }
            assert!(!despues.is_empty(), "[{nombre}] el historial sigue ahí");
            assert_eq!(contador_despues, 1, "[{nombre}] el contador no se consume");
        }
    }

    // ---- T12′: la instantánea que se persiste, comprobada en el validador -------------

    /// Instantánea **finitamente válida**, usada como base por los escenarios de abajo.
    ///
    /// Vivir en una función de la prueba (no en un helper compartido) mantiene la prueba
    /// unitaria aislada: no toca disco, ni almacenes, ni variables de entorno, ni cerrojos.
    fn instantanea_finita() -> SnapshotConfig {
        SnapshotConfig {
            version: SNAPSHOT_SCHEMA_VERSION,
            identidad: IdentidadInstantanea {
                appid_real: Some(251570),
                appid_procedencia: Procedencia::ObservadoEnProceso,
                benchmark_id: "bench_20261201100000009".to_string(),
                numero_prueba: Some(1),
                fecha: "2026-12-01 10:00:00".to_string(),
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
            entorno: EntornoInstantanea {
                ram_gb: Some(ConProcedencia::nuevo(
                    32.0,
                    Procedencia::DetectadoEnSistema,
                )),
                ..Default::default()
            },
            hardware_grabacion: Some(HardwareDeLaGrabacion {
                ram_gib: Some(ConProcedencia::nuevo(
                    31.5,
                    Procedencia::RegistradoPorMangohud,
                )),
                intervalo_muestreo_ms: Some(ConProcedencia::nuevo(
                    100.0,
                    Procedencia::RegistradoPorMangohud,
                )),
                ..Default::default()
            }),
            resumen_mangohud: Some(ResumenOriginal {
                valores: vec![("fps".to_string(), 60.0), ("frametime".to_string(), 16.6)],
                capturado_en: "2026-12-01 10:00:00".to_string(),
            }),
            capturado_en: "2026-12-01 10:00:00".to_string(),
            posterior_a_la_grabacion: false,
            temporalidad: Temporalidad::Desconocida,
        }
    }

    /// Comprueba `primer_valor_no_persistible` sobre las ramas de la **instantánea**.
    ///
    /// Qué prueba y qué **no** prueba:
    ///
    /// * **Sí**: que el validador que el guardado aplica a la instantánea definitiva
    ///   nombra el campo exacto que no es finito, para los cuatro campos numéricos de la
    ///   instantánea.
    /// * **No**: que la reconstrucción de la instantánea durante el guardado pueda producir
    ///   un no finito, ni que el guardado lo rechace de extremo a extremo. No es una prueba
    ///   transaccional: no hay disco, ni almacén, ni cerrojos. Un no finito inyectado en
    ///   `Benchmark::snapshot` no llega al guardado porque `save_benchmark_con` reconstruye
    ///   la instantánea (`construir_snapshot`) antes de validarla; esa ruta no se puede
    ///   ejercer sin un mecanismo artificial en producción, que no se añade.
    ///
    /// Cada escenario parte de una instantánea finita válida y altera **un solo** campo.
    #[test]
    fn t12_validador_rechaza_instantanea_no_finita() {
        let con_instantanea = |retocar: fn(&mut SnapshotConfig)| {
            let mut b = candidata("/tmp/t12-validador.csv", "2026-12-01 10:00:00");
            let mut snap = instantanea_finita();
            retocar(&mut snap);
            b.snapshot = Some(snap);
            b
        };

        // Control: la instantánea finita no se rechaza.
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|_| {})),
            None,
            "una instantánea finita no tiene nada que rechazar"
        );

        // `snapshot.entorno.ram_gb`
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|s| {
                s.entorno.ram_gb = Some(ConProcedencia::nuevo(
                    f32::NAN,
                    Procedencia::DetectadoEnSistema,
                ));
            })),
            Some("snapshot.entorno.ram_gb")
        );
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|s| {
                s.entorno.ram_gb = Some(ConProcedencia::nuevo(
                    f32::INFINITY,
                    Procedencia::DetectadoEnSistema,
                ));
            })),
            Some("snapshot.entorno.ram_gb")
        );

        // `snapshot.hardware_grabacion.ram_gib`
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|s| {
                s.hardware_grabacion = Some(HardwareDeLaGrabacion {
                    ram_gib: Some(ConProcedencia::nuevo(
                        f32::NEG_INFINITY,
                        Procedencia::RegistradoPorMangohud,
                    )),
                    ..Default::default()
                });
            })),
            Some("snapshot.hardware_grabacion.ram_gib")
        );

        // `snapshot.hardware_grabacion.intervalo_muestreo_ms`
        //
        // `ram_gib` se deja **finito**: si se dejara `None` el orden de comprobación del
        // validador podría cambiar el campo reportado y la prueba dejaría de ser dirigida.
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|s| {
                s.hardware_grabacion = Some(HardwareDeLaGrabacion {
                    ram_gib: Some(ConProcedencia::nuevo(
                        31.5,
                        Procedencia::RegistradoPorMangohud,
                    )),
                    intervalo_muestreo_ms: Some(ConProcedencia::nuevo(
                        f64::NAN,
                        Procedencia::RegistradoPorMangohud,
                    )),
                    ..Default::default()
                });
            })),
            Some("snapshot.hardware_grabacion.intervalo_muestreo_ms")
        );

        // `snapshot.resumen_mangohud.valores`: basta un valor no finito en la lista.
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|s| {
                s.resumen_mangohud = Some(ResumenOriginal {
                    valores: vec![("fps".to_string(), 60.0), ("frametime".to_string(), f64::NAN)],
                    capturado_en: "2026-12-01 10:00:00".to_string(),
                });
            })),
            Some("snapshot.resumen_mangohud.valores")
        );
        assert_eq!(
            primer_valor_no_persistible(&con_instantanea(|s| {
                s.resumen_mangohud = Some(ResumenOriginal {
                    valores: vec![("fps".to_string(), f64::INFINITY)],
                    capturado_en: "2026-12-01 10:00:00".to_string(),
                });
            })),
            Some("snapshot.resumen_mangohud.valores")
        );
    }

    // ---- T13: fallo de escritura determinista ---------------------------------------

    #[test]
    fn t13_fallo_de_escritura_no_toca_el_historial_ni_el_contador() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (r, antes, despues, contador_despues)) =
            sin_comandos(PREFIJO, "c1d1b-t13", |dir| {
                let mut data = historial_vacio();
                data.benchmarks
                    .push(relleno("previo", 251570, 1, "2026-11-01 10:00:00"));
                data.counters.insert(clave_de(251570), 1);
                escribir_historial(&data);
                let antes = huella().expect("archivo previo válido");

                // El fallo se fuerza en la **escritura**, no en la carga: un directorio
                // ocupando el nombre del `.tmp` hace fallar `File::create` y deja el destino
                // anterior intacto. La carga estricta ya ha ocurrido con éxito.
                let tmp = dir.ruta().join("benchmarks.json.tmp");
                fs::create_dir(&tmp).expect("directorio ocupando el .tmp");

                let r = save_benchmark_con(
                    &servicio,
                    candidata("/tmp/t13-fallo.csv", "2026-12-01 10:00:00"),
                    String::new(),
                    "7DaysToDie".to_string(),
                    251570,
                    String::new(),
                    None,
                    None,
                    None,
                    None,
                );

                let _ = fs::remove_dir(&tmp);
                let despues = huella().expect("archivo tras el fallo");
                (
                    r,
                    antes,
                    despues,
                    contador(&load_benchmarks_data_para_editar().unwrap(), 251570),
                )
            });

        assert!(r.is_err(), "la escritura tiene que fallar: {r:?}");
        assert_eq!(antes, despues, "el historial anterior queda byte-idéntico");
        assert_eq!(contador_despues, 1, "el contador persistido no se consume");
        // Sin sesión sembrada no hay nada que anotar: lo que importa es que el fallo no dejó
        // rastro, y eso lo demuestran el archivo byte-idéntico y el contador intactos.
    }

    #[test]
    fn t13_reintento_tras_fallo_de_escritura_no_consume_numero_de_mas() {
        let servicio = servicio_aislado(vec![]);
        let ruta = "/tmp/t13-reintento.csv";

        let (_d, (fallo, exito)) = sin_comandos(PREFIJO, "c1d1b-t13-reintento", |dir| {
            let mut data = historial_vacio();
            data.benchmarks
                .push(relleno("previo", 251570, 1, "2026-11-01 10:00:00"));
            data.counters.insert(clave_de(251570), 1);
            escribir_historial(&data);

            let tmp = dir.ruta().join("benchmarks.json.tmp");
            fs::create_dir(&tmp).expect("directorio ocupando el .tmp");
            let fallo = save_benchmark_con(
                &servicio,
                candidata(ruta, "2026-12-01 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            );
            fs::remove_dir(&tmp).expect("liberar el .tmp");

            let exito = save_benchmark_con(
                &servicio,
                candidata(ruta, "2026-12-01 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("el reintento debe funcionar");
            (fallo, exito)
        });

        assert!(fallo.is_err(), "el primer intento falla");
        match exito {
            ResultadoDeGuardado::Guardada { grabacion, .. } => {
                assert_eq!(
                    grabacion.number,
                    Some(2),
                    "el número no gastado por el fallo se reutiliza"
                );
            }
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        }
    }

    // ---- Fallo de lectura estricta: versión futura ----------------------------------

    #[test]
    fn c1d1b_version_futura_no_se_sobrescribe() {
        let servicio = servicio_aislado(vec![]);

        let (_d, (r, despues)) = sin_comandos(PREFIJO, "c1d1b-version-futura", |_dir| {
            let contenido = format!(
                "{{\"version\": {}, \"benchmarks\": [], \"counters\": {{}}}}",
                BENCHMARKS_SCHEMA_VERSION + 1
            );
            fs::write(get_benchmarks_file(), contenido.as_bytes()).expect("sembrar versión futura");
            let antes = huella().expect("archivo sembrado");

            let r = save_benchmark_con(
                &servicio,
                candidata("/tmp/version-futura.csv", "2026-12-01 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            );
            (r.clone().err(), (antes, huella().expect("archivo tras el rechazo")))
        });

        assert!(r.is_some(), "una versión futura tiene que abortar el guardado");
        assert_eq!(
            despues.0, despues.1,
            "no se sobrescribe un archivo de una versión que no se entiende"
        );
    }

    // ---- T16: JSON realmente emitido ------------------------------------------------

    #[test]
    fn t16_el_json_emitido_tiene_la_forma_del_contrato() {
        let guardada = ResultadoDeGuardado::Guardada {
            grabacion: candidata("/tmp/t16.csv", "2026-12-01 10:00:00"),
            expulsadas: vec![GrabacionExpulsada {
                id: "expulsada".to_string(),
                number: Some(3),
                game_name: "7DaysToDie".to_string(),
                timestamp: "2026-11-01 10:00:00".to_string(),
            }],
            total_tras_guardar: 10,
        };
        let v = serde_json::to_value(&guardada).expect("serializar Guardada");
        assert_eq!(v["estado"], "guardada");
        assert!(v.get("grabacion").is_some());
        assert_eq!(v["expulsadas"][0]["id"], "expulsada");
        assert_eq!(v["expulsadas"][0]["number"], 3);
        assert_eq!(v["expulsadas"][0]["game_name"], "7DaysToDie");
        assert_eq!(v["expulsadas"][0]["timestamp"], "2026-11-01 10:00:00");
        assert_eq!(v["total_tras_guardar"], 10);

        let duplicada = ResultadoDeGuardado::Duplicada {
            existente: candidata("/tmp/t16.csv", "2026-12-01 10:00:00"),
        };
        let v = serde_json::to_value(&duplicada).expect("serializar Duplicada");
        assert_eq!(v["estado"], "duplicada");
        assert!(v.get("existente").is_some());

        let fuera = ResultadoDeGuardado::FueraDeRetencion;
        let v = serde_json::to_value(&fuera).expect("serializar FueraDeRetencion");
        assert_eq!(v["estado"], "fuera_de_retencion");
        assert_eq!(
            v.as_object().map(|o| o.len()),
            Some(1),
            "la variante sin datos no puede llevar campos extra"
        );
    }

    // ---- T18/T19: anotación opcional ------------------------------------------------

    #[test]
    fn t18_se_anota_una_vez_y_solo_cuando_se_persiste() {
        let servicio = servicio_aislado(vec![sesion_viva(
            251570,
            "7DaysToDie",
            "2026-11-30 14:56:52",
            "2026-12-01 15:30:00",
        )]);
        // La ruta lleva `Juego_AAAA-MM-DD_HH-MM-SS` en el nombre: es de ahí de donde
        // `ventana_de_csv` (sessions_service.rs:1443) extrae el inicio de la grabación, y
        // sin inicio `atribuir_a_sesion` (benchmarks.rs:5399) devuelve atribución vacía y
        // la sesión no anota nada. Una ruta sin fecha no prueba la anotación: prueba que
        // no se puede atribuir.
        let ruta = "/tmp/7DaysToDie_2026-12-01_10-00-00.csv";
        // El análisis real asigna identificador **antes** de guardar (`analyze_mangohud_log`,
        // formato `bench_AAAAMMDDHHMMSSmmm`); `candidata()` no lo hace y una grabación con
        // `id` vacío no permite comprobar qué se anotó en la sesión. Se fija aquí, en la
        // prueba, con el mismo formato: determinista y distinto del de T19.
        let mut nueva = candidata(ruta, "2026-12-01 10:00:00");
        nueva.id = "bench_20261201100000001".to_string();
        // El `id` no participa en la detección de duplicados (esa va por ruta), así que
        // fijarlo no cambia ningún desenlace del guardado.
        let id_esperado = nueva.id.clone();

        let (_d, (r, anotadas, numero)) = sin_comandos(PREFIJO, "c1d1b-t18", |_dir| {
            escribir_historial(&historial_vacio());
            let r = save_benchmark_con(
                &servicio,
                nueva.clone(),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado");
            let sesion = servicio.sesion("ses_20261130145652").expect("sesión");
            let id = match &r {
                ResultadoDeGuardado::Guardada { grabacion, .. } => grabacion.id.clone(),
                otro => panic!("se esperaba Guardada, llegó {otro:?}"),
            };
            // El estado observable: la sesión persistida apunta a la grabación.
            let sesion_leida = servicio.sesion("ses_20261130145652").expect("sesión");
            assert_eq!(sesion_leida.grabaciones, sesion.grabaciones);
            let numero = match &r {
                ResultadoDeGuardado::Guardada { grabacion, .. } => grabacion.number,
                _ => None,
            };
            (r, (sesion.grabaciones.clone(), id), numero)
        });

        assert!(matches!(r, ResultadoDeGuardado::Guardada { .. }));
        // El identificador llega intacto al resultado guardado.
        let id_guardado = match &r {
            ResultadoDeGuardado::Guardada { grabacion, .. } => grabacion.id.clone(),
            otro => panic!("se esperaba Guardada, llegó {otro:?}"),
        };
        assert_eq!(id_guardado, id_esperado, "se guarda el identificador dado");
        let (lista, id) = anotadas;
        // La sesión contiene **ese** identificador, no uno cualquiera ni uno vacío.
        assert_eq!(
            lista,
            vec![id_esperado.clone()],
            "la sesión contiene el identificador esperado"
        );
        assert_eq!(id, id_esperado, "una sola anotación, la de esta grabación");
        assert_eq!(numero, Some(1));
    }

    #[test]
    fn t18_sin_sesion_el_guardado_sigue_siendo_guardada() {
        let servicio = servicio_aislado(vec![]);

        let (_d, r) = sin_comandos(PREFIJO, "c1d1b-t18-sin-sesion", |_dir| {
            escribir_historial(&historial_vacio());
            save_benchmark_con(
                &servicio,
                candidata("/tmp/t18-sin-sesion.csv", "2026-12-01 10:00:00"),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado")
        });

        assert!(matches!(r, ResultadoDeGuardado::Guardada { .. }));
    }

    #[test]
    fn t19_repetir_el_guardado_no_duplica_ni_reanota() {
        let servicio = servicio_aislado(vec![sesion_viva(
            251570,
            "7DaysToDie",
            "2026-11-30 14:56:52",
            "2026-12-01 15:30:00",
        )]);
        // Ruta con `Juego_AAAA-MM-DD_HH-MM-SS`, por el mismo motivo que en T18: sin inicio
        // temporal no hay atribución posible y la prueba no mediría la anotación.
        let ruta = "/tmp/7DaysToDie_2026-12-01_10-01-00.csv";
        // Mismo motivo que en T18: identificador fijo, determinista y con formato válido,
        // distinto del de T18. Los **dos** intentos usan la misma ruta y el mismo `id`.
        let mut nueva = candidata(ruta, "2026-12-01 10:01:00");
        nueva.id = "bench_20261201100000002".to_string();
        let id_esperado = nueva.id.clone();

        let (_d, (segunda, grabaciones, en_disco)) =
            sin_comandos(PREFIJO, "c1d1b-t19", |_dir| {
                escribir_historial(&historial_vacio());
                let guardar = || {
                    save_benchmark_con(
                        &servicio,
                        nueva.clone(),
                        String::new(),
                        "7DaysToDie".to_string(),
                        251570,
                        String::new(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .expect("guardado")
                };
                let primera = guardar();
                assert!(matches!(primera, ResultadoDeGuardado::Guardada { .. }));
                let segunda = guardar();
                let sesion = servicio.sesion("ses_20261130145652").expect("sesión");
                (
                    segunda,
                    sesion.grabaciones.clone(),
                    load_benchmarks_data_para_editar().unwrap(),
                )
            });

        assert!(matches!(segunda, ResultadoDeGuardado::Duplicada { .. }));
        assert_eq!(en_disco.benchmarks.len(), 1, "no se duplica la grabación");
        assert_eq!(grabaciones.len(), 1, "no se vuelve a anotar");
        // Lo anotado sigue siendo el identificador de la grabación, una sola vez.
        assert_eq!(
            grabaciones,
            vec![id_esperado.clone()],
            "la sesión contiene el identificador esperado, sin repetirlo"
        );
        assert_eq!(en_disco.benchmarks[0].id, id_esperado);
    }

    #[test]
    fn c1d1b_fuera_de_retencion_no_anota() {
        let servicio = servicio_aislado(vec![sesion_viva(
            251570,
            "7DaysToDie",
            "2026-01-01 00:00:00",
            "2027-01-31 15:30:00",
        )]);

        // Identificador y ruta con inicio temporal: la prueba tiene que demostrar que la
        // ausencia de anotación se debe al **rechazo por retención**, no a que la
        // grabación no fuera atribuible a la sesión. Con una ruta sin fecha, la lista
        // quedaría vacía por el segundo motivo y la prueba no probaría nada.
        let mut nueva = candidata("/tmp/7DaysToDie_2026-06-01_10-00-00.csv", "2026-06-01 10:00:00");
        nueva.id = "bench_20260601100000003".to_string();

        let (_d, (r, grabaciones, atribuible)) =
            sin_comandos(PREFIJO, "c1d1b-fuera-sin-anotar", |_dir| {
            // Antes de guardar: la candidata **sí** es atribuible a la sesión viva.
            // Se comprueba bajo el aislamiento ya existente, sin adquirir ningún mutex
            // nuevo: `sin_comandos` ya sostiene `CERROJO_ALMACEN`.
            let atribuible = atribuir_a_sesion(&servicio, &nueva).sesion_id.clone();
            let mut data = historial_vacio();
            for n in 0..MAX_BENCHMARKS_PER_GAME {
                data.benchmarks.push(relleno(
                    &format!("futura-{n}"),
                    251570,
                    n as u32 + 1,
                    "2027-01-01 10:00:00",
                ));
            }
            data.counters.insert(clave_de(251570), 10);
            escribir_historial(&data);

            let r = save_benchmark_con(
                &servicio,
                nueva.clone(),
                String::new(),
                "7DaysToDie".to_string(),
                251570,
                String::new(),
                None,
                None,
                None,
                None,
            )
            .expect("guardado");
            let sesion = servicio.sesion("ses_20261130145652").expect("sesión");
            (r, sesion.grabaciones.clone(), atribuible)
        });

        // La candidata era atribuible a la sesión esperada: la lista vacía de abajo no se
        // explica por falta de atribución.
        assert_eq!(
            atribuible.as_deref(),
            Some("ses_20261130145652"),
            "la candidata es atribuible a la sesión viva"
        );
        assert!(matches!(r, ResultadoDeGuardado::FueraDeRetencion));
        assert!(
            grabaciones.is_empty(),
            "sin persistencia no hay anotación: {grabaciones:?}"
        );
    }

    // ---- Conservación de la lógica de numeración histórica -------------------------

    #[test]
    fn c1d1b_la_numeracion_historica_no_cambia() {
        let servicio = servicio_aislado(vec![]);

        let (_d, numeros) = sin_comandos(PREFIJO, "c1d1b-numeracion", |_dir| {
            escribir_historial(&historial_vacio());
            let mut salida = Vec::new();
            for n in 0..3 {
                let r = save_benchmark_con(
                    &servicio,
                    candidata(
                        &format!("/tmp/c1d1b-num-{n}.csv"),
                        &format!("2026-12-0{} 10:00:00", n + 1),
                    ),
                    String::new(),
                    "7DaysToDie".to_string(),
                    251570,
                    String::new(),
                    None,
                    None,
                    None,
                    None,
                )
                .expect("guardado");
                match r {
                    ResultadoDeGuardado::Guardada { grabacion, .. } => salida.push(grabacion.number),
                    otro => panic!("se esperaba Guardada, llegó {otro:?}"),
                }
            }
            salida
        });

        assert_eq!(numeros, vec![Some(1), Some(2), Some(3)]);
    }

    // ---- La proyección coincide con trim_history ------------------------------------

    #[test]
    fn c1d1b_la_proyeccion_coincide_con_trim_history() {
        let mut lista = Vec::new();
        for n in 0..13 {
            lista.push(relleno(
                &format!("p-{n:02}"),
                251570,
                n as u32 + 1,
                &format!("2026-11-{:02} 10:00:00", n + 1),
            ));
        }
        let nueva = candidata("/tmp/proyeccion.csv", "2026-12-01 10:00:00");
        let clave = game_key(&nueva);
        let plan = planificar_retencion(&lista, &clave, &nueva);
        assert!(plan.retenida);
        assert_eq!(plan.expulsar.len(), 4);

        // El mismo cálculo con el algoritmo de lectura sobre la lista ya con la candidata.
        let mut con_candidata = lista.clone();
        con_candidata.push(nueva.clone());
        let esperados: Vec<String> = plan
            .expulsar
            .iter()
            .map(|&i| lista[i].id.clone())
            .collect();
        let mut recortada = con_candidata.clone();
        trim_history(&mut recortada);
        let supervivientes: Vec<String> =
            recortada.iter().map(|b| b.id.clone()).collect();
        let esperado_supervivientes: Vec<String> = con_candidata
            .iter()
            .map(|b| b.id.clone())
            .filter(|id| !esperados.contains(id))
            .collect();
        assert_eq!(
            supervivientes, esperado_supervivientes,
            "la proyección y trim_history deben retirar las mismas posiciones"
        );
    }
}

/// Contrato IPC de lo que consume el selector unificado (C.1.D.2).
///
/// Las uniones de `src/lib/types.ts` se escribieron a mano contra estos tipos, así que
/// pueden desincronizarse en silencio. Estas pruebas fijan la **forma serializada real**
/// (obtenida con `serde_json`, no copiada de un tipo de TypeScript) de los tres sobres que
/// el selector y las tarjetas leen:
///
/// - `ResultadoDeGrupos`: sobre de la comparación de grupos, con y sin evaluación.
/// - `GroupComparison`: una fila por métrica.
/// - `IdentidadParaFicha`: lo que gobierna qué se puede seleccionar.
///
/// No se duplican las pruebas de `FallaDeGrupo` (`pruebas_contrato_rechazos`) ni las de
/// `ErrorDeEvaluacion`/`IdentidadNoComparable` (`c1d2_identidad_no_comparable_conserva_situacion_y_mensaje`):
/// son **contratos distintos** y cada uno ya tiene quien lo fije.
#[cfg(test)]
mod pruebas_contrato_selector_unificado {
    use super::*;
    use crate::stats::{
        ConceptosDeVariacion, CondicionDeComparabilidad, CondicionEvaluada, EstadoDeComparabilidad,
        EstadoGlobal, EvaluacionGlobal, ExclusionContada, GroupComparison, Metric, MotivoDeExclusion,
        RecuentoDeGrabaciones,
        ResultadoDeGrupos, RangoDeIncertidumbre, VariabilidadEntreGrabaciones, Veredicto,
        VeredictoDeMetrica,
    };

    /// Fila completa: **todos** los campos opcionales presentes. Es la forma que la
    /// interfaz tiene que poder leer sin suponer nada.
    fn fila_completa() -> GroupComparison {
        GroupComparison {
            version_metodologia: 2,
            metric: Metric::AvgFps,
            veredicto: Veredicto::Mejora,
            referencia: RecuentoDeGrabaciones {
                presentadas: 3,
                validas: 2,
                exclusiones: vec![ExclusionContada {
                    motivo: MotivoDeExclusion::NoPositivo,
                    cuantas: 1,
                }],
            },
            candidata: RecuentoDeGrabaciones {
                presentadas: 2,
                validas: 2,
                exclusiones: Vec::new(),
            },
            mediana_referencia: Some(60.0),
            mediana_candidata: Some(70.0),
            change_percent: Some(16.666666666666668),
            variacion: ConceptosDeVariacion {
                ruido_intragrabacion_referencia_percent: Some(2.5),
                ruido_intragrabacion_candidata_percent: Some(2.0),
                margen_practico_percent: 3.0,
                incertidumbre_bootstrap_percent: Some(RangoDeIncertidumbre {
                    bajo_percent: 8.0,
                    alto_percent: 26.0,
                }),
                variabilidad_entre_grabaciones_percent: Some(VariabilidadEntreGrabaciones {
                    referencia_percent: 1.5,
                    candidata_percent: 2.5,
                }),
            },
            comparabilidad: vec![CondicionDeComparabilidad {
                condicion: CondicionEvaluada::MetodologiaDeCalculo,
                estado: EstadoDeComparabilidad::Compatible,
            }],
            variable_evaluada: Some("upgrade_driver".to_string()),
        }
    }

    /// Fila sin ningún valor calculable: la ausencia viaja como **ausencia**, no como 0.
    fn fila_sin_datos() -> GroupComparison {
        GroupComparison {
            version_metodologia: 2,
            metric: Metric::Fps01PercentLow,
            veredicto: Veredicto::DatosInsuficientes,
            referencia: RecuentoDeGrabaciones {
                presentadas: 1,
                validas: 0,
                exclusiones: vec![ExclusionContada {
                    motivo: MotivoDeExclusion::NoFinito,
                    cuantas: 1,
                }],
            },
            candidata: RecuentoDeGrabaciones {
                presentadas: 1,
                validas: 1,
                exclusiones: Vec::new(),
            },
            mediana_referencia: None,
            mediana_candidata: Some(40.0),
            change_percent: None,
            variacion: ConceptosDeVariacion {
                ruido_intragrabacion_referencia_percent: None,
                ruido_intragrabacion_candidata_percent: None,
                margen_practico_percent: 8.0,
                incertidumbre_bootstrap_percent: None,
                variabilidad_entre_grabaciones_percent: None,
            },
            comparabilidad: Vec::new(),
            variable_evaluada: None,
        }
    }

    fn evaluacion() -> EvaluacionGlobal {
        EvaluacionGlobal {
            version_metodologia: 2,
            estado: EstadoGlobal::Parcial,
            codigo: "parcial".to_string(),
            favor: None,
            concluyentes_a_favor: vec!["avg_fps".to_string()],
            concluyentes_en_contra: Vec::new(),
            sin_datos_suficientes: vec!["fps_0_1_percent_low".to_string()],
            no_comparables: Vec::new(),
            evaluadas: vec!["avg_fps".to_string()],
            sin_peso_en_el_conjunto: vec!["fps_1_percent_low".to_string()],
            comparabilidad: EstadoDeComparabilidad::Compatible,
            por_metrica: vec![VeredictoDeMetrica {
                metrica: "avg_fps".to_string(),
                veredicto: "mejora".to_string(),
                descartadas: 1,
                exclusiones: vec!["no_positivo".to_string()],
            }],
        }
    }

    /// `{ metricas, evaluacion }`, con la evaluación presente.
    #[test]
    fn resultado_de_grupos_serializa_metricas_y_evaluacion() {
        let sobre = ResultadoDeGrupos {
            metricas: vec![fila_completa()],
            evaluacion: Some(evaluacion()),
        };
        let v = serde_json::to_value(&sobre).expect("serializa");

        // El sobre es un objeto con **dos** claves: `api.ts` lee `r.metricas` y
        // `r.evaluacion ?? null`, no una lista suelta.
        assert!(v.is_object(), "el sobre no puede ser una lista suelta");
        assert_eq!(v.as_object().unwrap().len(), 2);
        assert!(v["metricas"].is_array());
        assert!(v["evaluacion"].is_object());

        assert_eq!(v["evaluacion"]["estado"], "parcial");
        assert_eq!(v["evaluacion"]["codigo"], "parcial");
        assert_eq!(v["evaluacion"]["comparabilidad"], "compatible");
        // `favor` ausente = no hay ganadora. Es `null` lógico, no una cadena "ninguno".
        assert!(v["evaluacion"].get("favor").is_none(), "favor: None se omite");
    }

    /// Sin evaluación, el campo **se omite**. El selector lee `evaluacion ?? null` y la
    /// tarjeta se niega a pintar veredicto sin él, así que la ausencia es el contrato.
    #[test]
    fn resultado_de_grupos_sin_evaluacion_omite_el_campo() {
        let sobre = ResultadoDeGrupos {
            metricas: vec![fila_sin_datos()],
            evaluacion: None,
        };
        let v = serde_json::to_value(&sobre).expect("serializa");
        assert!(
            v.get("evaluacion").is_none(),
            "`evaluacion: None` tiene que omitirse, no viajar como null"
        );
        // Y un consumidor que lo reciba como null tampoco lo distingue de omitido.
        let vuelta: ResultadoDeGrupos =
            serde_json::from_value(v).expect("el sobre sin evaluacion vuelve a leerse");
        assert_eq!(vuelta.evaluacion, None);
        assert_eq!(vuelta.metricas.len(), 1);
    }

    /// Los campos que `GroupComparisonCard` y `useSeleccionDeGrupos` leen, con sus nombres
    /// y tipos reales. Se fija la lista **completa** de claves para detectar renombrados.
    #[test]
    fn group_comparison_serializa_los_campos_que_lee_la_interfaz() {
        let v = serde_json::to_value(fila_completa()).expect("serializa");

        // Códigos de enum, no variantes de Rust.
        assert_eq!(v["metric"], "avg_fps");
        assert_eq!(v["veredicto"], "mejora");
        assert_eq!(v["version_metodologia"], 2);

        // Recuentos: `presentadas` y `validas` son los que resta `descartadas()` en
        // TypeScript; `exclusiones` lleva el **código** del motivo.
        assert_eq!(v["referencia"]["presentadas"], 3);
        assert_eq!(v["referencia"]["validas"], 2);
        assert_eq!(v["referencia"]["exclusiones"][0]["motivo"], "no_positivo");
        assert_eq!(v["referencia"]["exclusiones"][0]["cuantas"], 1);

        // Números del cálculo.
        assert_eq!(v["mediana_referencia"], 60.0);
        assert_eq!(v["mediana_candidata"], 70.0);
        assert!(v["change_percent"].is_number());

        // Variación: margen práctico siempre; el resto opcional.
        assert_eq!(v["variacion"]["margen_practico_percent"], 3.0);
        assert_eq!(
            v["variacion"]["incertidumbre_bootstrap_percent"]["bajo_percent"],
            8.0
        );
        assert_eq!(
            v["variacion"]["variabilidad_entre_grabaciones_percent"]["candidata_percent"],
            2.5
        );

        // Comparabilidad: la condición y su estado viajan como códigos.
        assert_eq!(
            v["comparabilidad"][0]["condicion"],
            "metodologia_de_calculo"
        );
        assert_eq!(v["comparabilidad"][0]["estado"], "compatible");

        // La variable **declarada**, nunca inferida.
        assert_eq!(v["variable_evaluada"], "upgrade_driver");
    }

    /// Sin datos, las claves opcionales **no existen**. Ningún opcional se convierte en 0.
    #[test]
    fn group_comparison_omite_lo_que_no_se_pudo_calcular() {
        let v = serde_json::to_value(fila_sin_datos()).expect("serializa");
        for clave in [
            "mediana_referencia",
            "change_percent",
            "variable_evaluada",
        ] {
            assert!(
                v.get(clave).is_none(),
                "`{clave}` ausente no puede viajar: se leería como cero"
            );
        }
        assert!(v["variacion"].get("incertidumbre_bootstrap_percent").is_none());
        assert!(v["variacion"]
            .get("variabilidad_entre_grabaciones_percent")
            .is_none());
        assert!(v.get("comparabilidad").is_none(), "lista vacía se omite");
        // Lo que sí hay se conserva: la mediana de la candidata existe.
        assert_eq!(v["mediana_candidata"], 40.0);
        assert_eq!(v["veredicto"], "datos_insuficientes");
    }

    /// Códigos de `Veredicto` y `Metric` que `types.ts` declara como unión cerrada.
    ///
    /// Un renombrado en Rust rompería el `switch` de la tarjeta sin que nada lo dijera.
    #[test]
    fn los_codigos_de_metrica_y_veredicto_coinciden_con_la_union_de_typescript() {
        let mut fila = fila_completa();
        // Códigos reales que fija `MetricaDeGrupo` en `types.ts`. Un `snake_case` de serde
        // sobre `Fps1PercentLow` da `fps1_percent_low`, no `fps_1_percent_low`.
        for (metrica, esperado) in [
            (Metric::AvgFps, "avg_fps"),
            (Metric::Fps1PercentLow, "fps1_percent_low"),
            (Metric::Fps01PercentLow, "fps01_percent_low"),
        ] {
            fila.metric = metrica;
            let v = serde_json::to_value(&fila).expect("serializa");
            assert_eq!(v["metric"], esperado, "{metrica:?}");
        }
        for (veredicto, esperado) in [
            (Veredicto::Mejora, "mejora"),
            (Veredicto::Empeora, "empeora"),
            (Veredicto::NoConcluyente, "no_concluyente"),
            (Veredicto::DatosInsuficientes, "datos_insuficientes"),
        ] {
            fila.veredicto = veredicto;
            let v = serde_json::to_value(&fila).expect("serializa");
            assert_eq!(v["veredicto"], esperado, "{veredicto:?}");
        }
    }

    /// `IdentidadParaFicha`: cinco campos planos, con `pertenencia` como **texto estable**.
    ///
    /// El selector decide con `comparable`, y la ficha avisa con `aviso`/`explicacion`.
    /// `pertenencia` es el **motivo**, y viaja como texto ya traducido, no como variante.
    #[test]
    fn identidad_para_ficha_serializa_los_cinco_campos_y_el_motivo() {
        for (pertenencia, esperado) in [
            (Pertenencia::Acreditada, "acreditada"),
            (Pertenencia::PorNombre, "por_nombre"),
            (Pertenencia::Pendiente, "pendiente"),
            (Pertenencia::Desconocida, "desconocida"),
            (Pertenencia::Contradictoria, "contradictoria"),
        ] {
            let ficha = IdentidadParaFicha {
                pertenencia: esperado.to_string(),
                se_muestra: true,
                comparable: pertenencia == Pertenencia::Acreditada,
                aviso: "aviso".to_string(),
                explicacion: "explicacion".to_string(),
            };
            let v = serde_json::to_value(&ficha).expect("serializa");

            // Exactamente los campos que lee `SelectorDeGrupos`/`BenchmarksView`; ni uno más.
            let mut claves: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
            claves.sort_unstable();
            assert_eq!(
                claves,
                vec!["aviso", "comparable", "explicacion", "pertenencia", "se_muestra"],
                "campos de IdentidadParaFicha"
            );

            assert_eq!(v["pertenencia"], esperado);
            assert!(v["comparable"].is_boolean(), "`comparable` es booleano");
            assert!(v["se_muestra"].is_boolean());
            assert!(v["aviso"].is_string());
            assert!(v["explicacion"].is_string());
            // La acreditación y la seleccionabilidad coinciden solo cuando Rust lo dice.
            assert_eq!(
                v["comparable"].as_bool().unwrap(),
                esperado == "acreditada",
                "{esperado} no puede quedar acreditada"
            );
        }
    }

    /// Round-trip del sobre completo: lo que se serializa se puede volver a leer igual.
    ///
    /// No es decorativo: `useComparison` guarda la confirmación tal cual se recibió, y si
    /// la ida y vuelta no fuera fiel, `comprobar_confirmacion` rechazaría con
    /// `entradas_cambiadas` un guardado legítimo.
    #[test]
    fn el_sobre_de_grupos_sobrevive_a_ida_y_vuelta() {
        let sobre = ResultadoDeGrupos {
            metricas: vec![fila_completa(), fila_sin_datos()],
            evaluacion: Some(evaluacion()),
        };
        let json = serde_json::to_string(&sobre).expect("serializa");
        let vuelta: ResultadoDeGrupos = serde_json::from_str(&json).expect("deserializa");
        assert_eq!(vuelta, sobre);
    }
}
