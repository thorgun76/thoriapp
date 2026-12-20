use serde::Serialize;
use std::{env, fs, path::PathBuf};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct LibGame {
    pub appid: u32,
    pub name: String,
    /// Carpeta del juego dentro de `steamapps/common`, según el `appmanifest`.
    ///
    /// Es lo único que el `.acf` garantiza sobre el contenido del juego: el nombre de la
    /// carpeta. **No** se deduce ni se lista qué ejecutables hay dentro, porque el
    /// manifiesto no los trae y suponerlos inventaría identidad.
    #[serde(default)]
    pub install_dir: Option<String>,
    /// Identidad **estructurada** del juego, construida por Rust.
    ///
    /// Para un juego de Steam es su AppID real. Se envía hecha para que el frontend no tenga
    /// que decidir en React qué es identidad de Steam y qué no: si el AppID fuera 0, aquí
    /// llegaría `SinIdentidad`, nunca un juego de Steam inventado.
    pub identidad: crate::profiles::IdentidadDeJuego,
    /// Clave canónica derivada de la identidad (`steam:<appid>`), calculada por Rust.
    ///
    /// Es la misma que la de sus perfiles, así que juego y perfil no pueden discrepar.
    /// `None` = sin identidad acreditada.
    pub juego_id: Option<String>,
}

/// Raíces de Steam bajo un `home` dado.
///
/// Existe para poder probar el lector con un árbol temporal real, sin tocar el `HOME` del
/// proceso ni inventar estados a mano.
fn steam_roots_en(home: &std::path::Path) -> Vec<PathBuf> {
    vec![
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ]
}

// ==================== LECTOR VDF ESTRUCTURAL (F19.3) ====================
//
// Antes, la extracción de campos se hacía con un lector por líneas que contaba comillas y se
// quedaba con la cuarta: aceptaba un fichero truncado, un contenedor equivocado o un campo
// fuera de su bloque como si fueran válidos. Se sustituye por el lector de abajo, que
// acredita la estructura **antes** de usar ningún campo.
//
// Se revisó el repositorio antes de escribir nada: `steam_launch::siguiente_token` es un
// recorrido de llaves que sí entiende escapes y profundidad, pero solo devuelve la *posición*
// de los tokens: no construye un árbol, no detecta truncamiento ni valida contenedores. No
// sirve para acreditar la estructura que F19.3 exige, así que aquí va el mínimo necesario.
// Sin dependencias nuevas.

/// Nodo de un VDF: clave → valor, o clave → bloque.
#[derive(Debug, Clone, PartialEq)]
enum NodoVdf {
    /// Par `"clave" "valor"`.
    Cadena(String),
    /// `"clave" { ... }`
    Bloque(Vec<(String, NodoVdf)>),
    /// Bloque cuya llave de cierre **nunca se leyó** (fichero truncado).
    ///
    /// Conserva los hijos ya cerrados para no perder entradas completas anteriores al corte,
    /// pero se distingue de `Bloque` para que `cadena()` y `bloque()` no lo traten como
    /// estructura acreditada: sin la llave de cierre no se sabe si el fichero seguía
    /// declarando campos, así que su contenido no presta identidad ni rutas.
    BloqueIncompleto(Vec<(String, NodoVdf)>),
}

impl NodoVdf {
    /// Convierte un bloque en bloque **incompleto**, conservando sus hijos.
    fn incompleto(self) -> Self {
        match self {
            NodoVdf::Bloque(hijos) => NodoVdf::BloqueIncompleto(hijos),
            otro => otro,
        }
    }

    /// Valor del primer par `clave` de este bloque (comparación sin distinguir mayúsculas).
    ///
    /// Un bloque incompleto devuelve `None`: no está acreditado.
    fn cadena(&self, clave: &str) -> Option<&str> {
        let NodoVdf::Bloque(hijos) = self else {
            return None;
        };
        hijos.iter().find_map(|(k, v)| match v {
            NodoVdf::Cadena(s) if k.eq_ignore_ascii_case(clave) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Bloque hijo con esa clave. Un bloque incompleto no cuenta como bloque.
    fn bloque(&self, clave: &str) -> Option<&NodoVdf> {
        let NodoVdf::Bloque(hijos) = self else {
            return None;
        };
        hijos
            .iter()
            .find(|(k, v)| k.eq_ignore_ascii_case(clave) && matches!(v, NodoVdf::Bloque(_)))
            .map(|(_, v)| v)
    }
}

/// Lista de pares clave → nodo de un bloque.
///
/// Necesita nombre propio porque es a la vez el resultado correcto y la parte ya acreditada
/// de un fallo: escrito en línea, la firma de [`pares`] se vuelve ilegible.
type Pares = Vec<(String, NodoVdf)>;

/// Por qué un VDF no se pudo acreditar.
#[derive(Debug, Clone, PartialEq)]
enum FalloVdf {
    /// Se acabó el texto con llaves abiertas: el fichero está cortado.
    Truncado,
    /// Una llave de cierre sin apertura.
    CierreSinApertura,
    /// Comilla sin cerrar antes del fin del texto.
    ComillaSinCerrar,
    /// Clave sin valor ni bloque.
    ClaveSinValor(String),
    /// Texto que no es ni llave, ni comentario, ni cadena.
    TokenInesperado(String),
    /// Anidamiento más profundo de lo que se admite: no se puede acreditar sin riesgo de pila.
    ProfundidadExcesiva,
}

impl FalloVdf {
    /// Descripción para el motivo de cobertura. **No** incluye contenido del fichero.
    fn motivo(&self) -> String {
        match self {
            FalloVdf::Truncado => "estructura truncada".to_string(),
            FalloVdf::CierreSinApertura => "llave de cierre sin apertura".to_string(),
            FalloVdf::ComillaSinCerrar => "comilla sin cerrar".to_string(),
            FalloVdf::ClaveSinValor(_) => "clave sin valor ni bloque".to_string(),
            FalloVdf::TokenInesperado(_) => "token inesperado".to_string(),
            FalloVdf::ProfundidadExcesiva => "anidamiento excesivo".to_string(),
        }
    }
}

/// Un token del VDF.
enum Token {
    Abre,
    Cierra,
    /// Cadena ya desescapada, con un indicador de si estaba entre comillas.
    Texto(String, bool),
}

/// Profundidad máxima de bloques anidados que se admite.
///
/// El parser es recursivo: sin límite, un documento con miles de llaves abiertas agota la pila
/// y **aborta el proceso**, que no es un error de cobertura sino una caída. Steam no anida
/// bloques a más de tres o cuatro niveles en la práctica, así que 64 deja margen de sobra para
/// datos legítimos y convierte la entrada maliciosa o corrupta en un fallo controlado.
const PROFUNDIDAD_MAXIMA_VDF: usize = 64;

/// Convierte el texto en tokens, admitiendo comentarios de línea (`//`) y de bloque (`/* */`).
///
/// Los comentarios son sintaxis del formato VDF de Valve; ignorarlos es lo correcto, no una
/// comodidad. Los escapes admitidos son los de Valve (`\\`, `\"`, `\n`, `\t`).
///
/// **Se recorre el texto por caracteres, no por bytes.** Recorrer `as_bytes()` y hacer
/// `push(byte as char)` reinterpreta cada byte de un carácter multibyte como un `char`
/// independiente y corrompe cualquier texto no ASCII: títulos de juego con acentos, rutas de
/// biblioteca con caracteres no latinos, etc. Como el texto de entrada ya es `&str` (UTF-8
/// validado), aquí solo hay que respetar sus límites de carácter.
fn tokenizar_vdf(texto: &str) -> Result<Vec<Token>, (Vec<Token>, FalloVdf)> {
    let b = texto.as_bytes();
    // `j` siempre avanza de límite de carácter en límite de carácter, salvo dentro de los
    // constructos ASCII (`{`, `}`, comillas, `//`, `/*`), donde un byte es un carácter.
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < b.len() {
        match b[i] {
            c if c.is_ascii_whitespace() => i += 1,
            b'{' => {
                out.push(Token::Abre);
                i += 1;
            }
            b'}' => {
                out.push(Token::Cierra);
                i += 1;
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'/' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'*' => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                if i + 1 >= b.len() {
                    // Comentario de bloque sin cerrar: el fichero no está íntegro.
                    return Err((out, FalloVdf::Truncado));
                }
                i += 2;
            }
            b'"' => {
                let mut j = i + 1;
                let mut s = String::new();
                loop {
                    if j >= b.len() {
                        // Los tokens anteriores son buenos: se devuelven con el fallo para
                        // que la parte completa del fichero se pueda seguir usando.
                        return Err((out, FalloVdf::ComillaSinCerrar));
                    }
                    match b[j] {
                        b'\\' if j + 1 < b.len() => {
                            // El escape ocupa un byte, pero el carácter escapado puede ser
                            // multibyte: se toma el carácter completo a partir de `j + 1`.
                            let Some(resto) = texto.get(j + 1..) else {
                                return Err((out, FalloVdf::ComillaSinCerrar));
                            };
                            let Some(c) = resto.chars().next() else {
                                return Err((out, FalloVdf::ComillaSinCerrar));
                            };
                            s.push(match c {
                                'n' => '\n',
                                't' => '\t',
                                '\\' => '\\',
                                '"' => '"',
                                // Cualquier otro escape se conserva tal cual, sin inventar
                                // semántica que Valve no define.
                                otro => otro,
                            });
                            j += 1 + c.len_utf8();
                        }
                        b'"' => {
                            j += 1;
                            break;
                        }
                        _ => {
                            // Un carácter completo (1–4 bytes), nunca un byte suelto.
                            let Some(resto) = texto.get(j..) else {
                                return Err((out, FalloVdf::ComillaSinCerrar));
                            };
                            let Some(c) = resto.chars().next() else {
                                return Err((out, FalloVdf::ComillaSinCerrar));
                            };
                            s.push(c);
                            j += c.len_utf8();
                        }
                    }
                }
                out.push(Token::Texto(s, true));
                i = j;
            }
            _ => {
                // Token sin comillas: Valve lo admite para números, pero aquí basta con
                // reconocerlo para informar; las claves y los valores que nos importan van
                // entre comillas. El corte posterior se hace por bytes ASCII y luego se
                // valida el límite, así que el texto no ASCII llega íntegro.
                let ini = i;
                while i < b.len()
                    && !b[i].is_ascii_whitespace()
                    && b[i] != b'{'
                    && b[i] != b'}'
                    && b[i] != b'"'
                {
                    i += 1;
                }
                // `i` cae justo después de un byte ASCII delimitador o al final, que siempre
                // es límite de carácter: nunca parte un carácter multibyte.
                let t = texto[ini..i].to_string();
                out.push(Token::Texto(t, false));
            }
        }
    }
    Ok(out)
}

/// Un documento VDF parseado, con lo que se pudo acreditar y lo que no.
///
/// La raíz **siempre** existe: aunque haya un fallo, se conservan los pares completos que se
/// leyeron antes de él. Así, truncar por la mitad no descarta la biblioteca que sí estaba
/// entera (requisito de F19.3), pero tampoco se toma el fragmento como si fuera el final.
struct DocumentoVdf {
    raiz: NodoVdf,
    fallo: Option<FalloVdf>,
}

impl NodoVdf {
    /// Hijos del nodo, sea `Bloque` o `BloqueIncompleto`.
    ///
    /// Solo para leer **hermanos ya cerrados** de un contenedor cortado: el nodo en sí no queda
    /// acreditado por esto, y quien lo use debe filtrar entrada por entrada.
    fn hijos_cualquiera(&self) -> Option<&[(String, NodoVdf)]> {
        match self {
            NodoVdf::Bloque(h) | NodoVdf::BloqueIncompleto(h) => Some(h.as_slice()),
            NodoVdf::Cadena(_) => None,
        }
    }

    /// Hijo con esa clave **aunque** su bloque esté incompleto.
    ///
    /// Es lo que permite conservar las entradas cerradas de un `libraryfolders` truncado sin
    /// declarar íntegro el contenedor: `bibliotecas_declaradas` sigue rechazando cada entrada
    /// que no sea un `Bloque` completo.
    fn contenedor(&self, clave: &str) -> Option<&NodoVdf> {
        let hijos = self.hijos_cualquiera()?;
        hijos
            .iter()
            .find(|(k, v)| {
                k.eq_ignore_ascii_case(clave)
                    && matches!(v, NodoVdf::Bloque(_) | NodoVdf::BloqueIncompleto(_))
            })
            .map(|(_, v)| v)
    }
}

impl DocumentoVdf {
    /// Contenedor acreditado o, si solo se cerró a medias, sus hijos cerrados.
    fn contenedor(&self, clave: &str) -> Option<&NodoVdf> {
        self.raiz.contenedor(clave)
    }
}

/// Construye el árbol de un VDF, conservando lo completo y **informando** del fallo.
///
/// Un texto bien formado devuelve `fallo: None`. Si aparece un problema, se devuelve todo lo
/// acreditado hasta ese punto con `fallo: Some(..)`: eso es lo que permite distinguir un
/// fichero cortado de uno válido sin tirar la parte buena.
fn parsear_vdf_documento(texto: &str) -> DocumentoVdf {
    // Si el lexer falla, devuelve lo que ya había tokenizado: un fichero cortado a la mitad
    // conserva la parte completa en vez de perderse entero.
    let (tokens, fallo_lexico) = match tokenizar_vdf(texto) {
        Ok(t) => (t, None),
        Err((t, f)) => (t, Some(f)),
    };
    let mut pos = 0usize;
    // La raíz es el nivel 0; cada `{` abre un nivel más.
    match pares(&tokens, &mut pos, false, 0) {
        Ok(hijos) => {
            let fallo = match (fallo_lexico, pos != tokens.len()) {
                (Some(f), _) => Some(f),
                (None, true) => Some(FalloVdf::TokenInesperado("sobrante".to_string())),
                (None, false) => None,
            };
            DocumentoVdf {
                raiz: NodoVdf::Bloque(hijos),
                fallo,
            }
        }
        // El fallo de estructura manda; si no lo hubiera, queda el léxico (el corte de
        // comillas que impidió seguir leyendo).
        Err((hijos, f)) => DocumentoVdf {
            raiz: NodoVdf::Bloque(hijos),
            fallo: Some(f),
        },
    }
}

/// Acredita la estructura de un VDF.
///
/// Devuelve `Err` si **algo** falló: sirve para los manifiestos, donde un fichero a medias no
/// debe prestar identidad. Para localizar bibliotecas se usa [`parsear_vdf_documento`], que
/// conserva lo completo.
fn parsear_vdf(texto: &str) -> Result<NodoVdf, FalloVdf> {
    let doc = parsear_vdf_documento(texto);
    match doc.fallo {
        None => Ok(doc.raiz),
        Some(f) => Err(f),
    }
}

/// Lee pares hasta el final o hasta un fallo, devolviendo lo acreditado.
///
/// `profundidad` es el nivel de anidamiento del bloque que se está leyendo. Superar
/// [`PROFUNDIDAD_MAXIMA_VDF`] se trata como un fallo controlado del documento.
fn pares(
    tokens: &[Token],
    pos: &mut usize,
    en_bloque: bool,
    profundidad: usize,
) -> Result<Pares, (Pares, FalloVdf)> {
    let mut hijos: Pares = Vec::new();
    if profundidad > PROFUNDIDAD_MAXIMA_VDF {
        return Err((hijos, FalloVdf::ProfundidadExcesiva));
    }
    // Al fallar se devuelve también lo ya acreditado: un bloque completo **anterior** al
    // problema sigue siendo válido, y perderlo ocultaría bibliotecas reales.
    macro_rules! fallo {
        ($f:expr) => {
            return Err((hijos, $f))
        };
    }
    loop {
        let Some(tok) = tokens.get(*pos) else {
            // Fin del texto: si quedaba un bloque abierto, está truncado.
            if en_bloque {
                fallo!(FalloVdf::Truncado);
            } else {
                return Ok(hijos);
            }
        };
        match tok {
            Token::Cierra => {
                if en_bloque {
                    *pos += 1;
                    return Ok(hijos);
                }
                fallo!(FalloVdf::CierreSinApertura);
            }
            Token::Abre => fallo!(FalloVdf::TokenInesperado("{".to_string())),
            Token::Texto(clave, entre_comillas) => {
                if !entre_comillas {
                    fallo!(FalloVdf::TokenInesperado(clave.clone()));
                }
                let clave = clave.clone();
                *pos += 1;
                match tokens.get(*pos) {
                    Some(Token::Abre) => {
                        *pos += 1;
                        match pares(tokens, pos, true, profundidad + 1) {
                            Ok(sub) => hijos.push((clave, NodoVdf::Bloque(sub))),
                            // Bloque cortado. Se conservan sus hijos **ya cerrados** bajo la
                            // misma clave, porque son entradas completas acreditadas y
                            // descartarlas ocultaría bibliotecas reales (requisito de F19.3: un
                            // `libraryfolders` truncado al final no debe perder sus entradas
                            // previas). Lo que **no** se hace es presentar el bloque como
                            // íntegro: `NodoVdf::Bloque` lo consumen `cadena()` y `bloque()` como
                            // si estuviera cerrado, y eso dejaría que `bibliotecas_declaradas`
                            // tomara el `path` de una entrada que nunca se cerró.
                            //
                            // Por eso se marca el nodo como incompleto: conserva sus hijos para
                            // el contenedor, pero ningún acceso por clave lo trata como bloque
                            // acreditado. El corte se informa además por el `fallo` del documento.
                            Err((sub, f)) => {
                                hijos.push((clave, NodoVdf::Bloque(sub).incompleto()));
                                fallo!(f)
                            }
                        }
                    }
                    Some(Token::Texto(valor, _)) => {
                        let valor = valor.clone();
                        *pos += 1;
                        hijos.push((clave, NodoVdf::Cadena(valor)));
                    }
                    Some(Token::Cierra) | None => fallo!(FalloVdf::ClaveSinValor(clave)),
                }
            }
        }
    }
}

/// Qué hay en una ruta que se esperaba accesible.
///
/// `Path::exists()` devuelve `false` tanto si la ruta no está como si no se puede consultar,
/// de modo que una raíz sin permisos se confundía con Steam no instalado.
enum EstadoDeRuta {
    /// Existe y es accesible.
    Presente,
    /// No existe: exclusión legítima.
    Ausente,
    /// Existe, pero no es del tipo esperado (un fichero donde va una carpeta, o al revés).
    TipoIncompatible(String),
    /// Existe o podría existir y no se pudo comprobar (permisos, E/S).
    Inaccesible(String),
}

/// Clasifica una ruta con `metadata`, separando ausencia, tipo y error de acceso.
///
/// No se usa `exists()`: no distingue `NotFound` de `PermissionDenied`.
fn clasificar_ruta(p: &std::path::Path, espera_directorio: bool) -> EstadoDeRuta {
    match fs::metadata(p) {
        Ok(m) => {
            if espera_directorio && !m.is_dir() {
                EstadoDeRuta::TipoIncompatible(format!(
                    "se esperaba una carpeta y hay otra cosa: {}",
                    p.display()
                ))
            } else if !espera_directorio && m.is_dir() {
                EstadoDeRuta::TipoIncompatible(format!(
                    "se esperaba un fichero y hay una carpeta: {}",
                    p.display()
                ))
            } else {
                EstadoDeRuta::Presente
            }
        }
        Err(e) => match e.kind() {
            std::io::ErrorKind::NotFound => EstadoDeRuta::Ausente,
            // Sin permiso de ejecución sobre un padre, `metadata` da `PermissionDenied`.
            std::io::ErrorKind::PermissionDenied => EstadoDeRuta::Inaccesible(format!(
                "sin permiso de acceso: {}",
                p.display()
            )),
            _ => EstadoDeRuta::Inaccesible(format!(
                "no se pudo comprobar {}: {}",
                p.display(),
                e
            )),
        },
    }
}

/// Bibliotecas declaradas por un `libraryfolders.vdf` ya parseado.
///
/// Devuelve las rutas **utilizables** y los motivos de las entradas rechazadas. Solo se
/// aceptan `path` que aparezcan dentro de un bloque de entrada de `libraryfolders`: un
/// `path` de otro nivel (por ejemplo el de una entrada dentro de `apps`) no es una
/// biblioteca.
fn bibliotecas_declaradas(cont: &NodoVdf) -> (Vec<PathBuf>, Vec<String>) {
    let mut rutas = Vec::new();
    let mut fallos = Vec::new();

    // Se aceptan las entradas de un contenedor íntegro **o** de uno truncado: en el segundo
    // caso solo cuentan los hijos que sí se cerraron (más abajo cada entrada se exige
    // `Bloque` completo). Descartar el contenedor entero perdería bibliotecas reales.
    let Some(entradas) = cont.hijos_cualquiera() else {
        fallos.push("libraryfolders no es un bloque: estructura incompatible".to_string());
        return (rutas, fallos);
    };

    for (indice, (clave, entrada)) in entradas.iter().enumerate() {
        // Cada entrada debe ser un bloque con su propio `path`.
        let NodoVdf::Bloque(_) = entrada else {
            fallos.push(format!(
                "libraryfolders entrada {} («{}») no es un bloque: se omite",
                indice + 1,
                clave
            ));
            continue;
        };
        let Some(p) = entrada.cadena("path") else {
            fallos.push(format!(
                "libraryfolders entrada {} («{}») sin el campo «path»: se omite",
                indice + 1,
                clave
            ));
            continue;
        };
        let p = p.trim();
        if p.is_empty() {
            fallos.push(format!(
                "libraryfolders entrada {} («{}») con «path» vacío: se omite",
                indice + 1,
                clave
            ));
            continue;
        }
        let ruta = std::path::Path::new(p);
        if !ruta.is_absolute() {
            fallos.push(format!(
                "libraryfolders entrada {} («{}») con «path» relativo: se omite",
                indice + 1,
                clave
            ));
            continue;
        }
        rutas.push(ruta.join("steamapps"));
    }

    (rutas, fallos)
}

/// Localiza las carpetas `steamapps`, informando de lo que no se pudo leer.
///
/// Única implementación: [`bibliotecas`] y [`bibliotecas_con_estado`] salen de aquí, para no
/// tener dos versiones de la regla. Antes, un `libraryfolders.vdf` ilegible se descartaba en
/// silencio y la biblioteca secundaria desaparecía sin dejar rastro.
fn localizar_bibliotecas() -> (Vec<PathBuf>, crate::cobertura::EstadoDeFuente) {
    let home = PathBuf::from(env::var("HOME").unwrap_or_default());
    localizar_bibliotecas_en(&home)
}

/// Igual que [`localizar_bibliotecas`], bajo un `home` dado (para pruebas con disco real).
fn localizar_bibliotecas_en(
    home: &std::path::Path,
) -> (Vec<PathBuf>, crate::cobertura::EstadoDeFuente) {
    use crate::cobertura::EstadoDeFuente;

    let mut libs: Vec<PathBuf> = Vec::new();
    let mut fallos: Vec<String> = Vec::new();
    let mut alguna_raiz = false;

    for root in steam_roots_en(home) {
        let apps = root.join("steamapps");
        // Se conservan las tres raíces; solo se clasifica su estado.
        match clasificar_ruta(&apps, true) {
            // Este Steam no está instalado aquí: no es un fallo.
            EstadoDeRuta::Ausente => continue,
            EstadoDeRuta::Inaccesible(m) => {
                alguna_raiz = true;
                fallos.push(format!("biblioteca principal inaccesible ({}): {}", root.display(), m));
                continue;
            }
            EstadoDeRuta::TipoIncompatible(m) => {
                alguna_raiz = true;
                fallos.push(format!("steamapps incompatible ({}): {}", root.display(), m));
                continue;
            }
            EstadoDeRuta::Presente => {}
        }
        alguna_raiz = true;
        libs.push(apps.clone());

        let vdf = apps.join("libraryfolders.vdf");
        // Ausencia legítima: sin este fichero solo hay biblioteca principal.
        let texto = match clasificar_ruta(&vdf, false) {
            EstadoDeRuta::Ausente => continue,
            EstadoDeRuta::TipoIncompatible(m) => {
                fallos.push(format!("libraryfolders.vdf incompatible: {}", m));
                continue;
            }
            EstadoDeRuta::Inaccesible(m) => {
                fallos.push(format!("libraryfolders.vdf ilegible: {}", m));
                continue;
            }
            EstadoDeRuta::Presente => match fs::read_to_string(&vdf) {
                Ok(t) => t,
                Err(e) => {
                    fallos.push(format!("libraryfolders.vdf ilegible: {}", e));
                    continue;
                }
            },
        };

        // La estructura se acredita antes de usar ningún campo. Se conserva lo que esté
        // completo: un bloque entero antes de un truncamiento sigue siendo una biblioteca
        // declarada, y descartarlo ocultaría rutas reales (V6/V10).
        let doc = parsear_vdf_documento(&texto);
        if let Some(cont) = doc.contenedor("libraryfolders") {
            let (declaradas, mut fallos_vdf) = bibliotecas_declaradas(cont);
            libs.extend(declaradas);
            fallos.append(&mut fallos_vdf);
        } else if doc.fallo.is_some() || doc.raiz.bloque("libraryfolders").is_none() {
            // O el fichero no tiene el contenedor esperado, o no se pudo ni empezar.
            fallos.push(
                "libraryfolders.vdf sin el contenedor «libraryfolders» utilizable: se conserva la \
                 biblioteca principal"
                    .to_string(),
            );
        }
        // Un fallo estructural se informa siempre, aunque se haya podido conservar algo.
        if let Some(f) = &doc.fallo {
            fallos.push(format!(
                "libraryfolders.vdf incompleto ({}): se conservan las entradas completas",
                f.motivo()
            ));
        }
    }

    if !alguna_raiz {
        return (libs, EstadoDeFuente::Ausente);
    }

    libs.sort();
    libs.dedup();

    let estado = if fallos.is_empty() {
        EstadoDeFuente::Completa
    } else {
        EstadoDeFuente::Parcial {
            motivo: fallos.join("; "),
        }
    };
    (libs, estado)
}

/// Carpetas `steamapps` de todas las bibliotecas de Steam instaladas.
///
/// Adaptador de la API anterior: quien solo quiere las rutas no cambia. La lectura es la
/// misma que la de [`bibliotecas_con_estado`]; no hay un segundo recorrido.
pub fn bibliotecas() -> Vec<PathBuf> {
    let (libs, _) = localizar_bibliotecas();
    libs
}


/// Catálogo reducido para resolver identidad de sesiones.
///
/// `install_dir` es la pista fuerte: la ruta del ejecutable
/// (`.../steamapps/common/<dir>/...`) se cruza con este campo. Cuando el manifiesto no lo
/// trae, queda `None` y se conserva la incertidumbre en vez de inventarlo.
pub fn catalogo_para_identidad() -> Vec<crate::sessions::JuegoDeBiblioteca> {
    scan_library()
        .into_iter()
        .map(|g| crate::sessions::JuegoDeBiblioteca {
            appid: g.appid,
            nombre: g.name,
            installdir: g.install_dir,
        })
        .collect()
}

/// Escaneo completo de la biblioteca de Steam, con el estado de lo que se pudo leer.
///
/// Es la **única** implementación: [`scan_library`] es un adaptador que devuelve solo los
/// juegos. Antes se descartaban en silencio un `read_dir` fallido, las entradas que
/// producían error (`flatten`), los manifiestos ilegibles y los que no traían `appid` o
/// `name`, de modo que una biblioteca a medio leer era indistinguible de una vacía.
///
/// Un manifiesto inválido **no** inventa ni fusiona identidad: la entrada se omite, y el
/// hecho de que faltaba se anota en el estado.
pub fn scan_library_con_estado() -> crate::cobertura::ResultadoDeEscaneo<LibGame> {
    let home = PathBuf::from(env::var("HOME").unwrap_or_default());
    scan_library_en(&home)
}

/// Escaneo bajo un `home` dado: es el mismo lector, usado por las pruebas con disco real.
pub(crate) fn scan_library_en(home: &std::path::Path) -> crate::cobertura::ResultadoDeEscaneo<LibGame> {
    use crate::cobertura::{EstadoDeFuente, ResultadoDeEscaneo};

    let (libs, estado_localizacion) = localizar_bibliotecas_en(home);

    if libs.is_empty() {
        // Sin ninguna raíz utilizable. El estado de localización **ya distingue** los casos:
        // ausencia legítima, fallo parcial y fuente que existe pero no se pudo consultar.
        // Antes, un `NoDisponible` caía en la rama genérica y se devolvía `Ausente`, es
        // decir, un fallo de lectura se convertía en «aquí no hay Steam».
        return match estado_localizacion {
            // Fallo de acceso o estructura, sin ninguna biblioteca utilizable: se informa y
            // se conservan los motivos.
            EstadoDeFuente::Parcial { motivo } | EstadoDeFuente::NoDisponible { motivo } => {
                ResultadoDeEscaneo::no_disponible(Vec::new(), Vec::new(), motivo)
            }
            // Todas las raíces legítimamente ausentes: no hay Steam que consultar.
            EstadoDeFuente::Ausente => ResultadoDeEscaneo::ausente(),
            // Consultada y sin bibliotecas que aportar: sigue siendo una consulta válida.
            EstadoDeFuente::Completa => ResultadoDeEscaneo::completa(Vec::new(), Vec::new()),
            // [PUB-STEAM.2.A] Steam es soportado como fuente: hoy nunca llega aquí
            // deshabilitado. Si llegara, no se inventa ausencia ni un fallo.
            EstadoDeFuente::Deshabilitado => ResultadoDeEscaneo::deshabilitado(),
        };
    }

    let mut out: Vec<LibGame> = vec![];
    let mut consultadas: Vec<String> = Vec::new();
    let mut fallos: Vec<String> = Vec::new();
    let mut alguna_leida = false;

    for lib in &libs {
        // Una biblioteca secundaria declarada pero no disponible es **cobertura incompleta**,
        // no ausencia legítima: el usuario declaró que existe. Se distingue «no está» de
        // «no se puede leer», que `exists()` confundía.
        match clasificar_ruta(lib, true) {
            EstadoDeRuta::Ausente => {
                fallos.push(format!(
                    "biblioteca declarada no disponible: {}",
                    lib.display()
                ));
                continue;
            }
            EstadoDeRuta::TipoIncompatible(m) => {
                fallos.push(format!("biblioteca incompatible: {}", m));
                continue;
            }
            EstadoDeRuta::Inaccesible(m) => {
                fallos.push(format!("biblioteca inaccesible: {}", m));
                continue;
            }
            EstadoDeRuta::Presente => {}
        }
        let rd = match fs::read_dir(lib) {
            Ok(rd) => rd,
            Err(e) => {
                fallos.push(format!("no se pudo listar {}: {}", lib.display(), e));
                continue;
            }
        };
        alguna_leida = true;
        consultadas.push(lib.display().to_string());

        for e in rd {
            let e = match e {
                Ok(e) => e,
                Err(err) => {
                    // `flatten` lo descartaba: una entrada ilegible puede ser un juego.
                    fallos.push(format!("entrada ilegible en {}: {}", lib.display(), err));
                    continue;
                }
            };
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let txt = match fs::read_to_string(e.path()) {
                Ok(t) => t,
                Err(err) => {
                    // Puede ser un juego: el manifiesto existe y no se pudo leer.
                    fallos.push(format!("manifiesto ilegible {}: {}", n, err));
                    continue;
                }
            };
            // El manifiesto se acredita estructuralmente antes de usar ningún campo: un
            // `.acf` truncado no debe prestar identidad con un `appid` y un `name` que
            // casualmente aparezcan a medias.
            let arbol = match parsear_vdf(&txt) {
                Ok(a) => a,
                Err(f) => {
                    fallos.push(format!(
                        "manifiesto no acreditable {} ({}): se omite",
                        n,
                        f.motivo()
                    ));
                    continue;
                }
            };
            // `AppState` es el contenedor que Valve usa para los `appmanifest`.
            let Some(app) = arbol.bloque("AppState") else {
                fallos.push(format!(
                    "manifiesto no acreditable {} (sin «AppState»): se omite",
                    n
                ));
                continue;
            };
            // El AppID se toma del manifiesto, nunca del nombre del fichero.
            let appid = app.cadena("appid").and_then(|v| v.trim().parse::<u32>().ok());
            // Un nombre vacío o de solo espacios no identifica nada: se trata como ausente para
            // que el manifiesto cuente como incompleto en vez de entrar en la biblioteca con un
            // nombre en blanco. Cuando el nombre es válido se conserva **tal cual**, sin
            // recortarlo, porque los espacios interiores y los bordes forman parte del original.
            let name = app
                .cadena("name")
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string());
            // `installdir` es opcional: si falta, la incertidumbre se conserva.
            let install_dir = app.cadena("installdir").map(|s| s.to_string());
            match (appid, name) {
                (Some(appid), Some(name)) => {
                    let skip = name.starts_with("Proton")
                        || name.starts_with("Steam Linux Runtime")
                        || name.starts_with("Steamworks Common");
                    if !skip && !out.iter().any(|g| g.appid == appid) {
                        let identidad = crate::profiles::identidad_de_juego_de_biblioteca(
                            "steam",
                            Some(appid),
                            None,
                            None,
                        );
                        let juego_id = identidad.clave();
                        out.push(LibGame {
                            appid,
                            name,
                            install_dir,
                            identidad,
                            juego_id,
                        });
                    }
                }
                // Manifiesto sin los campos necesarios: corrupto o escrito a medias.
                _ => fallos.push(format!("manifiesto incompleto: {}", n)),
            }
        }
    }

    out.sort_by_key(|a| a.name.to_lowercase());

    // Un fallo al localizar (p. ej. `libraryfolders.vdf` ilegible) acota la vista igual que
    // un fallo de lectura dentro de una biblioteca.
    if let EstadoDeFuente::Parcial { motivo } = &estado_localizacion {
        fallos.push(motivo.clone());
    } else if let EstadoDeFuente::NoDisponible { motivo } = &estado_localizacion {
        fallos.push(motivo.clone());
    }

    if !fallos.is_empty() {
        if alguna_leida {
            ResultadoDeEscaneo::parcial(out, consultadas, fallos.join("; "))
        } else {
            ResultadoDeEscaneo::no_disponible(out, consultadas, fallos.join("; "))
        }
    } else {
        ResultadoDeEscaneo::completa(out, consultadas)
    }
}

/// Adaptador de la API anterior: solo los juegos.
///
/// Los consumidores actuales (`anticheat`, `steam_launch`, catálogo de sesiones) siguen
/// funcionando igual; el estado se consulta con [`scan_library_con_estado`], y no se lee dos
/// veces porque ambas salen de la misma implementación.
pub fn scan_library() -> Vec<LibGame> {
    scan_library_con_estado().juegos
}

fn get_json(url: &str) -> Result<serde_json::Value, String> {
    // Con tope de tamaño: la respuesta de Steam no la controla la app.
    crate::net::fetch_json(url, std::time::Duration::from_secs(10))
}

pub fn search_store(term: &str) -> Result<Vec<LibGame>, String> {
    let t: String = term.chars().map(|c| if c.is_alphanumeric() { c.to_string() } else { format!("%{:02X}", c as u32 % 256) }).collect();
    let v = get_json(&format!("https://store.steampowered.com/api/storesearch/?term={t}&cc=us&l=english"))?;
    Ok(v["items"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|i| i["type"] == "app")
                .filter_map(|i| {
                    let appid = i["id"].as_u64()? as u32;
                    let name = i["name"].as_str()?.to_string();
                    // Igual que en el escaneo local: la identidad la calcula Rust.
                    let identidad = crate::profiles::identidad_de_juego_de_biblioteca(
                        "steam",
                        Some(appid),
                        None,
                        None,
                    );
                    let juego_id = identidad.clave();
                    Some(LibGame {
                        appid,
                        name,
                        install_dir: None,
                        identidad,
                        juego_id,
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

#[derive(Serialize, Default)]
pub struct GameInfo {
    pub name: Option<String>,
    pub native: Option<bool>,
    pub tier: Option<String>,
    pub score: Option<f64>,
    pub total: Option<u64>,
    pub confidence: Option<String>,
    pub errors: Vec<String>,
}

/// Requisitos de sistema publicados por Steam para un juego.
///
/// **Steam ignora `pc_requirements` si es el único filtro** y responde
/// `{"data":[]}` (39 bytes) aunque el juego sí tenga requisitos publicados. Hay
/// que pedir `filters=basic,pc_requirements` para que devuelva la ficha. Sin
/// `basic` esta función decía "Steam no publica requisitos" en juegos que sí los
/// tienen, que es peor que no enseñar nada.
///
/// El campo llega como objeto `{minimum, recommended}` con el HTML **ya
/// encabezado** (`<strong>Minimum:</strong><ul>...`), así que no se le añade
/// ningún marcador: hacerlo duplicaba el encabezado.
pub fn pc_requirements(appid: u32) -> Vec<crate::requirements::Requirement> {
    // `cc=es&l=spanish` para que Steam devuelva los textos en español: sin esto
    // la tarjeta mezclaba castellano con "55 GB available space". Si un juego no
    // tiene traducción, Steam cae al inglés por su cuenta.
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={appid}&cc=es&l=spanish&filters=basic,pc_requirements"
    );
    let Ok(v) = get_json(&url) else { return Vec::new() };
    let data = &v[appid.to_string()]["data"];
    // `data` puede ser `[]` (array) en vez de un objeto: se trata como "sin datos".
    if data.is_array() {
        return Vec::new();
    }
    let req = &data["pc_requirements"];

    let mut raw = Vec::new();
    for tier in ["minimum", "recommended"] {
        let Some(html) = req[tier].as_str() else { continue };
        // El HTML de Steam trae su propio encabezado; se quita y se re-inyecta el
        // del tier que se está leyendo para que `parse_pc_requirements` sepa a qué
        // bloque pertenece cada línea.
        let body = strip_tier_heading(html);
        let wrapped = format!("<strong>{tier}:</strong>{body}");
        raw.extend(
            crate::requirements::parse_pc_requirements(&wrapped)
                .into_iter()
                .map(|r| crate::requirements::Requirement {
                    tier: tier.to_string(),
                    ..r
                }),
        );
    }
    raw
}

/// Quita el encabezado que Steam mete dentro de cada bloque
/// (`<strong>Minimum:</strong>`, `<strong>Mínimo:</strong>`…).
fn strip_tier_heading(html: &str) -> String {
    let lower = html.to_lowercase();
    for marker in ["minimum:", "mínimo:", "minimo:", "recommended:", "recomendado:"] {
        if let Some(pos) = lower.find(marker) {
            // El encabezado va dentro de una etiqueta; se corta tras el `>` que
            // cierre esa etiqueta, no en medio del HTML.
            let after = pos + marker.len();
            if let Some(close) = html[after..].find('>') {
                return html[after + close + 1..].to_string();
            }
        }
    }
    html.to_string()
}

pub fn game_info(appid: u32) -> GameInfo {
    let mut info = GameInfo::default();
    match get_json(&format!("https://store.steampowered.com/api/appdetails?appids={appid}&filters=basic,platforms")) {
        Ok(v) => {
            let d = &v[appid.to_string()]["data"];
            info.name = d["name"].as_str().map(String::from);
            info.native = d["platforms"]["linux"].as_bool();
        }
        Err(e) => info.errors.push(format!("Steam: {e}")),
    }
    match get_json(&format!("https://www.protondb.com/api/v1/reports/summaries/{appid}.json")) {
        Ok(v) => {
            info.tier = v["tier"].as_str().map(String::from);
            info.score = v["score"].as_f64();
            info.total = v["total"].as_u64();
            info.confidence = v["confidence"].as_str().map(String::from);
        }
        Err(e) => info.errors.push(format!("ProtonDB: {e}")),
    }
    info
}

#[cfg(test)]
mod tests {
    use super::strip_tier_heading;

    /// HTML real de Steam (`pc_requirements.minimum`): trae su propio encabezado
    /// dentro del campo, con `<br>` y `<ul class="bb_ul">`.
    const REAL_MINIMUM: &str = "<strong>Minimum:</strong><br><ul class=\"bb_ul\"><li>Requires a 64-bit processor and operating system<br></li><li><strong>OS:</strong> Windows 10<br></li><li><strong>Processor:</strong> INTEL CORE I5-8400 or AMD RYZEN 3 3300X<br></li><li><strong>Memory:</strong> 12 GB RAM<br></li><li><strong>Graphics:</strong> NVIDIA GEFORCE GTX 1060 3 GB or AMD RADEON RX 580 4 GB<br></li><li><strong>DirectX:</strong> Version 12<br></li><li><strong>Storage:</strong> 60 GB available space<br></li></ul>";

    #[test]
    fn quita_el_encabezado_que_ya_trae_steam() {
        let body = strip_tier_heading(REAL_MINIMUM);
        // El encabezado duplicado hacia que el parser viera el tier mal.
        assert!(!body.to_lowercase().starts_with("<strong>minimum"));
        assert!(body.contains("Windows 10"));
    }

    #[test]
    fn el_html_sin_encabezado_se_deja_igual() {
        let sin = "<ul><li><strong>OS:</strong> Windows 10</li></ul>";
        assert_eq!(strip_tier_heading(sin), sin);
    }

    #[test]
    fn el_html_real_produce_los_campos_esperados() {
        let body = strip_tier_heading(REAL_MINIMUM);
        let wrapped = format!("<strong>minimum:</strong>{body}");
        let parsed = crate::requirements::parse_pc_requirements(&wrapped);

        let kinds: Vec<&str> = parsed.iter().map(|r| r.kind.as_str()).collect();
        assert!(kinds.contains(&"os"));
        assert!(kinds.contains(&"cpu"));
        assert!(kinds.contains(&"ram"));
        assert!(kinds.contains(&"gpu"));
        assert!(kinds.contains(&"directx"));
        assert!(kinds.contains(&"storage"));

        let ram = parsed.iter().find(|r| r.kind == "ram").unwrap();
        assert_eq!(ram.text, "12 GB RAM");
        assert_eq!(ram.tier, "minimum");
    }

    #[test]
    fn la_linea_sin_dos_puntos_no_rompe() {
        // "Requires a 64-bit processor..." no tiene `:` y no debe clasificarse.
        let body = strip_tier_heading(REAL_MINIMUM);
        let wrapped = format!("<strong>minimum:</strong>{body}");
        let parsed = crate::requirements::parse_pc_requirements(&wrapped);
        assert!(!parsed.iter().any(|r| r.text.contains("64-bit")));
    }
}

/// `buildid` del `appmanifest_<appid>.acf`, que identifica la **versión instalada** del
/// juego.
///
/// Sirve para saber si dos pruebas se hicieron con la misma versión: tras un parche, una
/// mejora de rendimiento puede venir del juego y no del ajuste probado.
///
/// `Ok(None)` = el juego no está instalado en ninguna biblioteca (dato legítimo: puede
/// probarse con un juego ya desinstalado). `Err` = hay un `appmanifest` pero no se pudo
/// leer, que es distinto de «no existe».
pub fn build_id(appid: u32) -> Result<Option<String>, String> {
    if appid == 0 {
        // 0 no es un AppID real: es el que llevan los CSV cuando MangoHud no lo escribe.
        return Ok(None);
    }
    let nombre = format!("appmanifest_{}.acf", appid);
    let mut encontrado = false;
    for lib in bibliotecas() {
        let ruta = lib.join(&nombre);
        // Un manifiesto inaccesible **no** es «no está instalado»: eso convertiría un error
        // de permisos en una afirmación sobre la versión del juego.
        match clasificar_ruta(&ruta, false) {
            EstadoDeRuta::Ausente => continue,
            EstadoDeRuta::Inaccesible(m) => {
                return Err(format!("no se pudo comprobar {}: {}", ruta.display(), m))
            }
            EstadoDeRuta::TipoIncompatible(m) => {
                return Err(format!("{} no es un manifiesto: {}", ruta.display(), m))
            }
            EstadoDeRuta::Presente => {}
        }
        encontrado = true;
        let txt = match fs::read_to_string(&ruta) {
            Ok(t) => t,
            Err(e) => return Err(format!("no se pudo leer {}: {}", ruta.display(), e)),
        };
        // Igual que en el escaneo: sin estructura acreditada no se extrae ningún campo.
        match parsear_vdf(&txt) {
            Ok(arbol) => {
                if let Some(v) = arbol.bloque("AppState").and_then(|a| a.cadena("buildid")) {
                    return Ok(Some(v.to_string()));
                }
            }
            // Fichero cortado: no se inventa la versión, pero el juego puede estar instalado.
            Err(_) => return Ok(None),
        }
    }
    if encontrado {
        // El archivo existe pero no trae `buildid`: Steam no lo ha rellenado (instalación
        // recién empezada). No se inventa una versión.
        Ok(None)
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod pruebas_escaneo_steam {
    //! [F18-r8] Pruebas con **árbol de disco real** en un directorio temporal.
    //!
    //! No se construyen estados de cobertura a mano: se crean ficheros de verdad y se llama
    //! al mismo lector que usa la aplicación. Así se ejercitan las rutas de error reales
    //! (fichero ilegible, manifiesto corrupto) y no solo la lógica que las interpreta.
    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::fs;

    struct Arbol(std::path::PathBuf);

    impl Arbol {
        fn nuevo(etiqueta: &str) -> Self {
            // Directorio único por prueba: sin colisiones entre pruebas paralelas.
            let base = std::env::temp_dir().join(format!(
                "thoriapp-r8-steam-{}-{}",
                etiqueta,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(base.join(".local/share/Steam/steamapps")).unwrap();
            Self(base)
        }
        fn steamapps(&self) -> std::path::PathBuf {
            self.0.join(".local/share/Steam/steamapps")
        }
        fn manifiesto(&self, appid: u32, nombre: &str) -> std::path::PathBuf {
            let p = self.steamapps().join(format!("appmanifest_{}.acf", appid));
            fs::write(
                &p,
                format!(
                    "\"AppState\"\n{{\n\t\"appid\"\t\t\"{}\"\n\t\"name\"\t\t\"{}\"\n\t\"installdir\"\t\"juego\"\n}}\n",
                    appid, nombre
                ),
            )
            .unwrap();
            p
        }
    }

    impl Drop for Arbol {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// 1. Steam leído y **sin** lanzadores externos es cobertura completa.
    #[test]
    fn r8_steam_sin_lanzadores_es_completo() {
        let a = Arbol::nuevo("solo-steam");
        a.manifiesto(1623730, "Palworld");
        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].appid, 1623730);
        assert_eq!(r.juegos[0].juego_id.as_deref(), Some("steam:1623730"));
    }

    /// 2. Biblioteca **vacía pero válida**: cero juegos no es un error.
    #[test]
    fn r8_biblioteca_vacia_valida_no_es_error() {
        let a = Arbol::nuevo("vacia");
        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert!(r.juegos.is_empty());
        assert!(r.estado.permite_afirmar_ausencia());
    }

    /// 3. `libraryfolders.vdf` ilegible o inválido no es «no hay bibliotecas».
    #[test]
    fn r8_libraryfolders_ilegible_degrada_cobertura() {
        let a = Arbol::nuevo("vdf-ilegible");
        a.manifiesto(1623730, "Palworld");
        let vdf = a.steamapps().join("libraryfolders.vdf");
        // VDF válido textualmente pero con rutas a una biblioteca que no existe: la
        // biblioteca secundaria queda inaccesible, que es el caso 4.
        fs::write(&vdf, "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/ruta/que/no/existe\"\n\t}\n}\n").unwrap();
        let r = scan_library_en(&a.0);
        assert!(
            r.estado.es_fallo(),
            "una biblioteca secundaria inaccesible no es cobertura completa"
        );
        // Pero lo que sí se leyó se conserva.
        assert_eq!(r.juegos.len(), 1);
    }

    /// 4. Biblioteca secundaria inaccesible: no se pierde la principal.
    #[test]
    fn r8_biblioteca_secundaria_inaccesible() {
        let a = Arbol::nuevo("secundaria");
        a.manifiesto(251570, "7 Days to Die");
        let vdf = a.steamapps().join("libraryfolders.vdf");
        fs::write(&vdf, "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/mnt/desmontado\"\n\t}\n}\n").unwrap();
        let r = scan_library_en(&a.0);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }));
        assert_eq!(r.juegos.len(), 1, "la principal sí se lee");
    }

    /// 5. Manifiesto inválido: no inventa identidad y no pasa por biblioteca vacía.
    #[test]
    fn r8_manifiesto_invalido_no_inventa_identidad() {
        let a = Arbol::nuevo("manifiesto");
        a.manifiesto(1623730, "Palworld");
        // Manifiesto sin `name`: incompleto.
        fs::write(
            a.steamapps().join("appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n}\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }));
        assert_eq!(r.juegos.len(), 1, "no se inventa el juego 999");
        assert_eq!(r.juegos[0].appid, 1623730);
    }

    /// 5b. Manifiesto con basura: tampoco inventa.
    #[test]
    fn r8_manifiesto_basura() {
        let a = Arbol::nuevo("basura");
        fs::write(a.steamapps().join("appmanifest_1.acf"), "esto no es vdf\n").unwrap();
        let r = scan_library_en(&a.0);
        assert!(r.juegos.is_empty());
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }));
    }

    /// 12. Fallo de configuración opcional que **no** afecta a la identidad.
    #[test]
    fn r8_sin_libraryfolders_es_completo() {
        let a = Arbol::nuevo("sin-vdf");
        a.manifiesto(4623570, "Deskrawl: Idle ARPG");
        // No hay `libraryfolders.vdf`: es legítimo, solo existe la principal.
        let r = scan_library_en(&a.0);
        assert!(
            !r.estado.es_fallo(),
            "la ausencia de un archivo opcional no es un fallo de cobertura"
        );
        assert_eq!(r.juegos[0].juego_id.as_deref(), Some("steam:4623570"));
    }

    /// Sin ninguna raíz de Steam, la fuente está ausente y eso no es un fallo.
    #[test]
    fn r8_sin_steam_es_ausente() {
        let base = std::env::temp_dir().join(format!("thoriapp-r8-sin-steam-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let r = scan_library_en(&base);
        assert_eq!(r.estado, EstadoDeFuente::Ausente);
        let _ = fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod pruebas_f193 {
    //! [F19.3] Regresiones de **localización, VDF, manifiestos y cobertura** de Steam.
    //!
    //! Todas usan árboles temporales reales y llaman al lector productivo
    //! (`localizar_bibliotecas_en` y `scan_library_en`) con una ruta explícita. **No** se
    //! modifica `HOME` del proceso.
    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// Árbol temporal con la raíz nativa de Steam ya creada.
    pub(super) struct Arbol(pub(super) PathBuf);

    impl Arbol {
        pub(super) fn nuevo(etiqueta: &str) -> Self {
            let base = std::env::temp_dir().join(format!(
                "thoriapp-f193-{}-{}",
                etiqueta,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(base.join(".local/share/Steam/steamapps")).unwrap();
            Self(base)
        }

        pub(super) fn apps(&self) -> PathBuf {
            self.0.join(".local/share/Steam/steamapps")
        }

        /// VDF con una biblioteca secundaria declarada en la ruta indicada.
        pub(super) fn vdf_con(&self, rutas: &[&str]) -> PathBuf {
            let mut s = String::from("\"libraryfolders\"\n{\n");
            for (i, r) in rutas.iter().enumerate() {
                s.push_str(&format!(
                    "\t\"{}\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n",
                    i + 1,
                    r
                ));
            }
            s.push_str("}\n");
            let p = self.apps().join("libraryfolders.vdf");
            fs::write(&p, s).unwrap();
            p
        }

        pub(super) fn escribir_vdf(&self, texto: &str) -> PathBuf {
            let p = self.apps().join("libraryfolders.vdf");
            fs::write(&p, texto).unwrap();
            p
        }

        /// Manifiesto bien formado.
        pub(super) fn acf(&self, appid: u32, nombre: &str) -> PathBuf {
            self.acf_en(&self.apps(), appid, nombre)
        }

        pub(super) fn acf_en(&self, dir: &Path, appid: u32, nombre: &str) -> PathBuf {
            let p = dir.join(format!("appmanifest_{}.acf", appid));
            fs::write(
                &p,
                format!(
                    "\"AppState\"\n{{\n\t\"appid\"\t\t\"{}\"\n\t\"name\"\t\t\"{}\"\n\t\"installdir\"\t\"juego\"\n}}\n",
                    appid, nombre
                ),
            )
            .unwrap();
            p
        }
    }

    impl Drop for Arbol {
        fn drop(&mut self) {
            // Restaurar permisos para poder borrar lo que alguna prueba cerró.
            let _ = std::process::Command::new("chmod")
                .arg("-R")
                .arg("u+rwx")
                .arg(&self.0)
                .output();
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Biblioteca secundaria completa (con su `steamapps`) en `base/sec`.
    pub(super) fn crear_biblioteca(base: &Path, nombre: &str) -> PathBuf {
        let apps = base.join(nombre).join("steamapps");
        fs::create_dir_all(&apps).unwrap();
        apps
    }

    /// Cierra una carpeta con `chmod 000` y comprueba que el entorno produce `EACCES` real.
    /// Devuelve `false` si el entorno puede leer igualmente (escenario omitido).
    fn cerrar_carpeta(p: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(p).unwrap().permissions();
        perms.set_mode(0o000);
        fs::set_permissions(p, perms).unwrap();
        // Si aun así se puede leer, el entorno no permite reproducir `EACCES`.
        fs::read_dir(p).is_err()
    }

    fn abrir_carpeta(p: &Path) {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(m) = fs::metadata(p) {
            let mut perms = m.permissions();
            perms.set_mode(0o755);
            let _ = fs::set_permissions(p, perms);
        }
    }

    // ================= LOCALIZACIÓN =================

    /// L1 — Todas las raíces ausentes ⇒ `Ausente`, sin fallos.
    #[test]
    fn f193_l1_todas_las_raices_ausentes() {
        let base = std::env::temp_dir().join(format!("thoriapp-f193-l1-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let r = scan_library_en(&base);
        assert_eq!(r.estado, EstadoDeFuente::Ausente);
        assert!(r.estado.permite_afirmar_ausencia());
        let _ = fs::remove_dir_all(&base);
    }

    /// L2 — Raíz existente, accesible y vacía ⇒ `Completa` con cero juegos (C3).
    #[test]
    fn f193_l2_raiz_vacia_accesible() {
        let a = Arbol::nuevo("l2");
        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert!(r.juegos.is_empty());
        assert!(r.estado.permite_afirmar_ausencia());
    }

    /// L3 — Raíz inaccesible y sin otras bibliotecas ⇒ `NoDisponible`, **nunca** `Ausente` (C1).
    #[test]
    fn f193_l3_raiz_inaccesible_no_es_ausente() {
        let a = Arbol::nuevo("l3");
        let steamapps = a.apps();
        if !cerrar_carpeta(&steamapps) {
            println!("OMITIDA f193_l3: el entorno no reproduce EACCES");
            abrir_carpeta(&steamapps);
            return;
        }
        let r = scan_library_en(&a.0);
        abrir_carpeta(&steamapps);

        assert!(
            !matches!(r.estado, EstadoDeFuente::Ausente),
            "un fallo de acceso no es ausencia: {:?}",
            r.estado
        );
        assert!(
            matches!(r.estado, EstadoDeFuente::NoDisponible { .. }),
            "sin bibliotecas utilizables y con fallo ⇒ NoDisponible: {:?}",
            r.estado
        );
        assert!(
            !r.estado.permite_afirmar_ausencia(),
            "no se puede afirmar ausencia"
        );
    }

    /// L4 — Una raíz válida y otra inaccesible ⇒ `Parcial`, conservando lo leído (C2).
    #[test]
    fn f193_l4_una_valida_y_otra_inaccesible() {
        let a = Arbol::nuevo("l4");
        a.acf(1623730, "Palworld");
        // Segunda raíz (`~/.steam/steam`) inaccesible.
        let segunda = a.0.join(".steam/steam/steamapps");
        fs::create_dir_all(&segunda).unwrap();
        if !cerrar_carpeta(&segunda) {
            println!("OMITIDA f193_l4: el entorno no reproduce EACCES");
            abrir_carpeta(&segunda);
            return;
        }
        let r = scan_library_en(&a.0);
        abrir_carpeta(&segunda);

        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "se leyó una parte ⇒ Parcial: {:?}",
            r.estado
        );
        assert_eq!(r.juegos.len(), 1, "lo leído se conserva");
        assert!(!r.estado.permite_afirmar_ausencia(), "C2: Parcial no afirma ausencia");
    }

    /// L5 — `steamapps` de tipo incompatible (es un fichero) ⇒ fallo, no ausencia.
    #[test]
    fn f193_l5_steamapps_tipo_incompatible() {
        let base = std::env::temp_dir().join(format!("thoriapp-f193-l5-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let steamapps = base.join(".local/share/Steam/steamapps");
        fs::create_dir_all(steamapps.parent().unwrap()).unwrap();
        fs::write(&steamapps, "no soy una carpeta").unwrap();

        let r = scan_library_en(&base);
        assert!(
            !matches!(r.estado, EstadoDeFuente::Ausente),
            "un tipo incompatible no es ausencia: {:?}",
            r.estado
        );
        assert!(r.estado.es_fallo(), "se informa: {:?}", r.estado);
        let _ = fs::remove_dir_all(&base);
    }

    /// L6 — VDF opcional ausente con biblioteca principal válida ⇒ `Completa` (C3).
    #[test]
    fn f193_l6_vdf_ausente_es_completo() {
        let a = Arbol::nuevo("l6");
        a.acf(4623570, "Deskrawl");
        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
    }

    /// L7 — VDF inaccesible ⇒ `Parcial` con motivo; la principal se conserva.
    ///
    /// El VDF es un fichero que existe pero no se deja leer (`chmod 000` sobre él, no sobre la
    /// carpeta): así la biblioteca principal **sí** se puede listar y el fallo queda acotado al
    /// fichero opcional, que es el caso que se quiere discriminar. Cerrar la carpeta entera
    /// dejaría sin leer también la principal, y entonces `NoDisponible` sería la respuesta
    /// correcta (lo cubre L3).
    #[test]
    fn f193_l7_vdf_inaccesible() {
        use std::os::unix::fs::PermissionsExt;

        let a = Arbol::nuevo("l7");
        a.acf(1623730, "Palworld");
        let vdf = a.vdf_con(&["/mnt/otra"]);
        let mut perms = fs::metadata(&vdf).unwrap().permissions();
        perms.set_mode(0o000);
        fs::set_permissions(&vdf, perms).unwrap();
        if fs::read_to_string(&vdf).is_ok() {
            println!("OMITIDA f193_l7: el entorno no reproduce EACCES");
            let mut p = fs::metadata(&vdf).unwrap().permissions();
            p.set_mode(0o644);
            let _ = fs::set_permissions(&vdf, p);
            return;
        }

        let r = scan_library_en(&a.0);
        let mut p = fs::metadata(&vdf).unwrap().permissions();
        p.set_mode(0o644);
        let _ = fs::set_permissions(&vdf, p);

        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "VDF ilegible ⇒ Parcial: {:?}",
            r.estado
        );
        assert_eq!(r.juegos.len(), 1, "la principal sigue disponible");
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(
                motivo.contains("ilegible"),
                "el motivo nombra el fichero, no lo confunde con ausencia: {}",
                motivo
            );
            assert!(
                !motivo.contains("no hay") && !motivo.contains("ausente"),
                "un fallo de acceso no se redacta como ausencia: {}",
                motivo
            );
        }
    }

    /// L8 — Biblioteca secundaria válida declarada en el VDF ⇒ se usa.
    #[test]
    fn f193_l8_biblioteca_secundaria_valida() {
        let a = Arbol::nuevo("l8");
        a.acf(1623730, "Palworld");
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        a.vdf_con(&[ruta.as_str()]);
        a.acf_en(&sec, 251570, "7 Days to Die");

        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        let appids: Vec<u32> = r.juegos.iter().map(|j| j.appid).collect();
        assert!(appids.contains(&1623730), "principal: {:?}", appids);
        assert!(appids.contains(&251570), "secundaria: {:?}", appids);
    }

    /// L9 — Biblioteca secundaria declarada pero inexistente ⇒ cobertura incompleta (C2).
    #[test]
    fn f193_l9_biblioteca_declarada_no_disponible() {
        let a = Arbol::nuevo("l9");
        a.acf(1623730, "Palworld");
        // Declarada en el VDF, pero el punto de montaje no está.
        a.vdf_con(&["/mnt/desmontado"]);

        let r = scan_library_en(&a.0);
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "declarada y no disponible ⇒ Parcial: {:?}",
            r.estado
        );
        assert!(!r.estado.permite_afirmar_ausencia(), "C2");
        assert_eq!(r.juegos.len(), 1, "la principal se conserva");
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(
                motivo.contains("no disponible"),
                "el motivo distingue «declarada no disponible»: {}",
                motivo
            );
        }
    }

    // ================= VDF =================

    /// V1 — Estructura válida actualmente soportada.
    #[test]
    fn f193_v1_vdf_valido() {
        let a = Arbol::nuevo("v1");
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        a.vdf_con(&[ruta.as_str()]);
        let arbol = parsear_vdf(&fs::read_to_string(a.apps().join("libraryfolders.vdf")).unwrap())
            .expect("estructura válida");
        let (rutas, fallos) = bibliotecas_declaradas(arbol.bloque("libraryfolders").unwrap());
        assert!(fallos.is_empty(), "{:?}", fallos);
        assert_eq!(rutas.len(), 1);
        assert_eq!(rutas[0], sec);
    }

    /// V2 — Variaciones legítimas de espacios, tabuladores y saltos de línea.
    #[test]
    fn f193_v2_espacios_y_saltos() {
        let a = Arbol::nuevo("v2");
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        // Todo en una línea, sin tabuladores, con espacios múltiples.
        a.escribir_vdf(&format!(
            "\"libraryfolders\"   {{   \"1\"  {{  \"path\"   \"{}\"  }}   }}",
            ruta
        ));
        let arbol = parsear_vdf(&fs::read_to_string(a.apps().join("libraryfolders.vdf")).unwrap())
            .expect("estructura válida");
        let (rutas, fallos) = bibliotecas_declaradas(arbol.bloque("libraryfolders").unwrap());
        assert!(fallos.is_empty(), "{:?}", fallos);
        assert_eq!(rutas, vec![sec]);
    }

    /// V3 — Fichero vacío o basura: no se interpreta y la principal se conserva.
    #[test]
    fn f193_v3_vdf_vacio_o_basura() {
        for (etiqueta, cuerpo) in [("vacio", ""), ("basura", "esto no es vdf en absoluto")] {
            let a = Arbol::nuevo(etiqueta);
            a.acf(1623730, "Palworld");
            a.escribir_vdf(cuerpo);
            let r = scan_library_en(&a.0);
            assert!(
                matches!(r.estado, EstadoDeFuente::Parcial { .. }),
                "{}: ⇒ Parcial: {:?}",
                etiqueta,
                r.estado
            );
            assert_eq!(r.juegos.len(), 1, "{}: la principal sobrevive", etiqueta);
        }
    }

    /// V4 — Contenedor incorrecto: no hay `libraryfolders`, así que no es el fichero esperado.
    #[test]
    fn f193_v4_contenedor_incorrecto() {
        let a = Arbol::nuevo("v4");
        a.acf(1623730, "Palworld");
        a.escribir_vdf("\"otra_cosa\"\n{\n\t\"path\"\t\t\"/mnt/falsa\"\n}\n");
        let r = scan_library_en(&a.0);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        // Y la ruta ajena **no** se ha tomado como biblioteca.
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(
                motivo.contains("libraryfolders"),
                "se informa del contenedor: {}",
                motivo
            );
        }
    }

    /// V5 — Truncamiento sin rutas recuperables: no se inventa ninguna.
    #[test]
    fn f193_v5_truncamiento_sin_rutas() {
        let a = Arbol::nuevo("v5");
        a.acf(1623730, "Palworld");
        // Bloque abierto sin cerrar, con la ruta a medias.
        a.escribir_vdf("\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/mnt/trunc");
        let r = scan_library_en(&a.0);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1, "no se sintetiza la biblioteca truncada");
        assert_eq!(
            r.fuentes_consultadas.len(),
            1,
            "solo se consultó la principal: {:?}",
            r.fuentes_consultadas
        );
    }

    /// V6 — Truncamiento **después** de un bloque completo: se conserva lo acreditado (V10/C4).
    #[test]
    fn f193_v6_truncamiento_tras_bloque_completo() {
        let a = Arbol::nuevo("v6");
        a.acf(1623730, "Palworld");
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        a.acf_en(&sec, 251570, "7 Days to Die");
        // Primer bloque completo; el segundo queda cortado.
        a.escribir_vdf(&format!(
            "\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"2\"\n\t{{\n\t\t\"path\"\t\t\"/mnt/cort",
            ruta
        ));

        let r = scan_library_en(&a.0);
        let appids: Vec<u32> = r.juegos.iter().map(|j| j.appid).collect();
        assert!(appids.contains(&251570), "se conserva el bloque completo: {:?}", appids);
        assert!(
            matches!(r.estado, EstadoDeFuente::Completa | EstadoDeFuente::Parcial { .. }),
            "no se degrada más de lo debido: {:?}",
            r.estado
        );
        // No se inventa ninguna ruta a partir del bloque cortado.
        assert!(
            !r.fuentes_consultadas.iter().any(|f| f.contains("cort")),
            "no se reconstruye el bloque incompleto: {:?}",
            r.fuentes_consultadas
        );
    }

    /// V7 — Rutas relativas o vacías se rechazan y se informan.
    #[test]
    fn f193_v7_rutas_relativas_o_vacias() {
        let a = Arbol::nuevo("v7");
        a.acf(1623730, "Palworld");
        a.vdf_con(&["ruta/relativa", "", "."]);
        let r = scan_library_en(&a.0);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(
            r.fuentes_consultadas.len(),
            1,
            "ninguna ruta relativa se consulta: {:?}",
            r.fuentes_consultadas
        );
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("relativo") || motivo.contains("vacío"), "{}", motivo);
        }
    }

    /// V8 — Un `path` fuera de su contexto no es una biblioteca.
    #[test]
    fn f193_v8_path_fuera_de_contexto() {
        let a = Arbol::nuevo("v8");
        a.acf(1623730, "Palworld");
        // `path` en la raíz del documento, y otro anidado dentro de una entrada como valor
        // de otra clave: ninguno de los dos declara una biblioteca.
        a.escribir_vdf(
            "\"libraryfolders\"\n{\n\t\"path\"\t\t\"/mnt/falsa\"\n\t\"1\"\n\t{\n\t\t\"apps\"\n\t\t{\n\t\t\t\"path\"\t\t\"/mnt/otra\"\n\t\t}\n\t}\n}\n",
        );
        let r = scan_library_en(&a.0);
        let consultadas = &r.fuentes_consultadas;
        assert_eq!(consultadas.len(), 1, "solo la principal: {:?}", consultadas);
        assert!(
            !consultadas.iter().any(|f| f.contains("falsa") || f.contains("otra")),
            "un path de otro nivel no es biblioteca: {:?}",
            consultadas
        );
    }

    /// V9 — Cadenas escapadas y comentarios admitidos por el formato.
    #[test]
    fn f193_v9_escapes_y_comentarios() {
        let a = Arbol::nuevo("v9");
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        a.escribir_vdf(&format!(
            "// comentario de línea\n\"libraryfolders\"\n{{\n\t/* bloque\n\t   de comentario */\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\" // tras la ruta\n\t}}\n}}\n",
            ruta
        ));
        let arbol = parsear_vdf(&fs::read_to_string(a.apps().join("libraryfolders.vdf")).unwrap())
            .expect("comentarios admitidos");
        let (rutas, fallos) = bibliotecas_declaradas(arbol.bloque("libraryfolders").unwrap());
        assert!(fallos.is_empty(), "{:?}", fallos);
        assert_eq!(rutas, vec![sec]);

        // Escape de comilla dentro de un valor: se desescapa, no rompe el bloque.
        let arbol2 = parsear_vdf("\"raiz\"\n{\n\t\"k\"\t\t\"a\\\"b\"\n}\n").expect("escape");
        assert_eq!(arbol2.cadena("raiz").is_none(), true);
        assert_eq!(
            arbol2.bloque("raiz").and_then(|r| r.cadena("k")),
            Some("a\"b")
        );
    }

    /// V10 — Una entrada inválida no descarta las válidas.
    #[test]
    fn f193_v10_entrada_invalida_conserva_validas() {
        let a = Arbol::nuevo("v10");
        a.acf(1623730, "Palworld");
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        a.acf_en(&sec, 251570, "7 Days to Die");
        a.escribir_vdf(&format!(
            "\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"2\"\n\t{{\n\t\t\"otra\"\t\t\"sin path\"\n\t}}\n}}\n",
            ruta
        ));

        let r = scan_library_en(&a.0);
        let appids: Vec<u32> = r.juegos.iter().map(|j| j.appid).collect();
        assert!(appids.contains(&251570), "la válida se conserva: {:?}", appids);
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "la entrada inválida se informa: {:?}",
            r.estado
        );
    }

    // ================= MANIFIESTOS =================

    /// M1 — Manifiesto válido: AppID, nombre, installdir e identidad.
    #[test]
    fn f193_m1_manifiesto_valido() {
        let a = Arbol::nuevo("m1");
        a.acf(1623730, "Palworld");
        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].appid, 1623730);
        assert_eq!(r.juegos[0].name, "Palworld");
        assert_eq!(r.juegos[0].install_dir.as_deref(), Some("juego"));
        assert_eq!(r.juegos[0].juego_id.as_deref(), Some("steam:1623730"));
    }

    /// M2 — Manifiesto corrupto **con** `appid` y `name` aparentemente válidos: no acredita.
    #[test]
    fn f193_m2_manifiesto_corrupto_con_campos_validos() {
        let a = Arbol::nuevo("m2");
        // Bloque sin cerrar: los campos están, la estructura no se sostiene.
        fs::write(
            a.apps().join("appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n\t\"name\"\t\t\"Juego Fantasma\"\n\t\"installdir\"\t\"fantasma\"\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        assert!(r.juegos.is_empty(), "no se acredita: {:?}", r.juegos);
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "se informa: {:?}",
            r.estado
        );
    }

    /// M3 — Campos requeridos ausentes o inválidos.
    #[test]
    fn f193_m3_campos_requeridos_invalidos() {
        let a = Arbol::nuevo("m3");
        // Sin `name`.
        fs::write(
            a.apps().join("appmanifest_1.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"1\"\n}\n",
        )
        .unwrap();
        // `appid` no numérico.
        fs::write(
            a.apps().join("appmanifest_2.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"dos\"\n\t\"name\"\t\t\"X\"\n}\n",
        )
        .unwrap();
        // Sin `AppState`.
        fs::write(
            a.apps().join("appmanifest_3.acf"),
            "\"otra\"\n{\n\t\"appid\"\t\t\"3\"\n\t\"name\"\t\t\"Y\"\n}\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        assert!(r.juegos.is_empty(), "ninguno acredita: {:?}", r.juegos);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
    }

    /// M4 — `installdir` opcional: ausente ⇒ `None`, no se inventa.
    #[test]
    fn f193_m4_installdir_opcional() {
        let a = Arbol::nuevo("m4");
        fs::write(
            a.apps().join("appmanifest_440.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"440\"\n\t\"name\"\t\t\"Team Fortress 2\"\n}\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].install_dir, None, "no se inventa installdir");
    }

    /// M5 — AppID cero no acredita identidad de Steam (contrato existente).
    #[test]
    fn f193_m5_appid_cero_no_es_identidad() {
        let a = Arbol::nuevo("m5");
        fs::write(
            a.apps().join("appmanifest_0.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"0\"\n\t\"name\"\t\t\"Cero\"\n\t\"installdir\"\t\"cero\"\n}\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        // Si llegara a la lista, no debe tener clave de identidad.
        for j in &r.juegos {
            if j.appid == 0 {
                assert_eq!(j.juego_id, None, "el AppID 0 no produce clave steam:0");
            }
        }
        // Y el contrato de la identidad se mantiene.
        assert_eq!(crate::profiles::IdentidadDeJuego::Steam { appid: 0 }.clave(), None);
    }

    /// M6 — Exclusiones legítimas de herramientas de Steam.
    #[test]
    fn f193_m6_exclusiones_de_herramientas() {
        let a = Arbol::nuevo("m6");
        a.acf(1493710, "Proton Experimental");
        a.acf(1826330, "Steam Linux Runtime - Sniper");
        a.acf(228980, "Steamworks Common Redistributables");
        a.acf(1623730, "Palworld");
        let r = scan_library_en(&a.0);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["Palworld"], "solo el juego: {:?}", nombres);
    }

    /// M7 — Válidos e inválidos mezclados: se conservan los juegos y la cobertura es Parcial.
    #[test]
    fn f193_m7_mezcla_conserva_juegos() {
        let a = Arbol::nuevo("m7");
        a.acf(1623730, "Palworld");
        a.acf(251570, "7 Days to Die");
        fs::write(
            a.apps().join("appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        assert_eq!(r.juegos.len(), 2, "se conservan los válidos: {:?}", r.juegos);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
    }

    /// M8 — Deduplicación por AppID y ordenación por nombre se conservan.
    #[test]
    fn f193_m8_dedup_y_orden() {
        let a = Arbol::nuevo("m8");
        a.acf(730, "Zeta");
        a.acf(440, "alfa");
        a.acf(570, "Beta");
        // Mismo AppID en una biblioteca secundaria: no se duplica.
        let sec = crear_biblioteca(&a.0, "sec");
        let ruta = sec.parent().unwrap().display().to_string();
        a.vdf_con(&[ruta.as_str()]);
        a.acf_en(&sec, 730, "Zeta");

        let r = scan_library_en(&a.0);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["alfa", "Beta", "Zeta"], "orden sin distinguir mayúsculas");
        assert_eq!(
            r.juegos.iter().filter(|j| j.appid == 730).count(),
            1,
            "dedup por AppID"
        );
    }

    // ================= COBERTURA =================

    /// C1 — `NoDisponible` nunca se convierte en `Ausente`.
    #[test]
    fn f193_c1_no_disponible_no_es_ausente() {
        let a = Arbol::nuevo("c1");
        let steamapps = a.apps();
        if !cerrar_carpeta(&steamapps) {
            println!("OMITIDA f193_c1: el entorno no reproduce EACCES");
            abrir_carpeta(&steamapps);
            return;
        }
        let r = scan_library_en(&a.0);
        abrir_carpeta(&steamapps);
        assert!(
            !matches!(r.estado, EstadoDeFuente::Ausente),
            "un fallo de lectura no es ausencia: {:?}",
            r.estado
        );
        assert!(!r.estado.permite_afirmar_ausencia());
    }

    /// C2 — `Parcial` nunca permite afirmar ausencia.
    #[test]
    fn f193_c2_parcial_no_afirma_ausencia() {
        let a = Arbol::nuevo("c2");
        a.acf(1623730, "Palworld");
        a.vdf_con(&["/mnt/desmontado"]);
        let r = scan_library_en(&a.0);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert!(!r.estado.permite_afirmar_ausencia());
    }

    /// C3 — `Completa` con cero juegos es legítima.
    #[test]
    fn f193_c3_completa_con_cero_juegos() {
        let a = Arbol::nuevo("c3");
        let r = scan_library_en(&a.0);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert!(r.juegos.is_empty());
        assert!(r.estado.permite_afirmar_ausencia(), "cero juegos es un hecho");
    }

    /// C4 — Los motivos de varios fallos se conservan juntos.
    #[test]
    fn f193_c4_motivos_de_varios_fallos() {
        let a = Arbol::nuevo("c4");
        a.acf(1623730, "Palworld");
        // VDF con una entrada inválida (sin path) y una biblioteca declarada inexistente.
        a.escribir_vdf(
            "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/mnt/desmontado\"\n\t}\n\t\"2\"\n\t{\n\t\t\"otra\"\t\t\"x\"\n\t}\n}\n",
        );
        // Y un manifiesto inválido.
        fs::write(
            a.apps().join("appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n",
        )
        .unwrap();

        let r = scan_library_en(&a.0);
        let EstadoDeFuente::Parcial { motivo } = &r.estado else {
            panic!("se esperaba Parcial: {:?}", r.estado);
        };
        assert!(
            motivo.contains("no disponible"),
            "motivo de la biblioteca: {}",
            motivo
        );
        assert!(
            motivo.contains("sin el campo"),
            "motivo de la entrada: {}",
            motivo
        );
        assert!(
            motivo.contains("manifiesto"),
            "motivo del manifiesto: {}",
            motivo
        );
        assert_eq!(r.juegos.len(), 1, "el juego válido se conserva");
    }

    /// El lector no vuelca contenido privado en los motivos.
    #[test]
    fn f193_motivos_no_exponen_contenido() {
        let a = Arbol::nuevo("privacidad");
        fs::write(
            a.apps().join("appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n\t\"comentario\"\t\"dato-privado-xyz\"\n",
        )
        .unwrap();
        let r = scan_library_en(&a.0);
        let texto = format!("{:?}", r.estado);
        assert!(
            !texto.contains("dato-privado-xyz"),
            "el motivo no vuelca el contenido: {}",
            texto
        );
    }
}

/// [F19.3 r2] Regresiones de las correcciones de la auditoría de r1.
///
/// Cubren cuatro defectos reales de r1: corrupción de UTF-8 al tokenizar, acreditación de
/// entradas VDF que nunca se cerraron, desbordamiento de pila con anidamiento profundo y
/// admisión de manifiestos con nombre en blanco.
#[cfg(test)]
mod pruebas_f193_r2 {
    use super::pruebas_f193::{crear_biblioteca, Arbol};
    use super::*;

    /// R1 — Un título con caracteres multibyte se conserva **exactamente**.
    ///
    /// En r1 `tokenizar_vdf` recorría los bytes y hacía `push(byte as char)`, de modo que
    /// «Pokémon» llegaba como «PokÃ©mon» (mojibake) y el nombre quedaba corrompido.
    #[test]
    fn r2_utf8_titulo_se_conserva_exacto() {
        let a = Arbol::nuevo("r2-utf8-titulo");
        a.acf(700, "Pokémon Ñandú — 日本語 🎮");
        let r = scan_library_en(&a.0);
        assert_eq!(r.juegos.len(), 1, "el manifiesto debe acreditarse: {:?}", r.estado);
        assert_eq!(
            r.juegos[0].name, "Pokémon Ñandú — 日本語 🎮",
            "el título debe conservarse byte a byte"
        );
        // Y no debe haberse degradado a pérdidas de UTF-8.
        assert!(
            !r.juegos[0].name.contains('\u{FFFD}'),
            "no debe haber caracteres de reemplazo"
        );
    }

    /// R1 — Una biblioteca secundaria con ruta Unicode se localiza de verdad.
    #[test]
    fn r2_utf8_ruta_de_biblioteca() {
        let a = Arbol::nuevo("r2-utf8-ruta");
        let apps = crear_biblioteca(&a.0, "Biblioteca de Juegos · 日本語 🎮");
        a.acf_en(&apps, 701, "Juego");
        a.vdf_con(&[apps.parent().unwrap().to_str().unwrap()]);

        let r = scan_library_en(&a.0);
        assert_eq!(
            r.juegos.len(),
            1,
            "la biblioteca con ruta Unicode debe localizarse: {:?}",
            r.estado
        );
        assert_eq!(r.juegos[0].appid, 701);
    }

    /// R2 — Una entrada truncada con `path` presente **no** se acredita.
    ///
    /// En r1, `pares` publicaba el bloque incompleto como si estuviera cerrado, así que
    /// `bibliotecas_declaradas` leía su `path` y contaba como declarada una biblioteca que el
    /// fichero nunca llegó a cerrar.
    #[test]
    fn r2_entrada_truncada_no_se_acredita() {
        let a = Arbol::nuevo("r2-truncada");
        let apps = crear_biblioteca(&a.0, "fantasma");
        // La entrada 1 declara `path` pero le falta la llave de cierre.
        a.escribir_vdf(&format!(
            "\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n",
            apps.parent().unwrap().display()
        ));

        let (rutas, _) = localizar_bibliotecas_en(&a.0);
        let encontrada = rutas.iter().any(|p| p.ends_with("fantasma/steamapps"));
        assert!(
            !encontrada,
            "una entrada sin cerrar no debe acreditar su path: {:?}",
            rutas
        );
    }

    /// R2 — La entrada **completa** anterior al truncamiento sí se conserva.
    ///
    /// Es el contrapeso de la prueba anterior: al descartar el bloque incompleto no se debe
    /// perder lo que ya estaba cerrado.
    #[test]
    fn r2_entrada_completa_previa_se_conserva() {
        let a = Arbol::nuevo("r2-previa");
        let buena = crear_biblioteca(&a.0, "buena");
        let mala = crear_biblioteca(&a.0, "mala");
        // Entrada 1 completa; entrada 2 con `path` pero sin llave de cierre.
        a.escribir_vdf(&format!(
            "\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"2\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n",
            buena.parent().unwrap().display(),
            mala.parent().unwrap().display()
        ));

        let (rutas, _) = localizar_bibliotecas_en(&a.0);
        assert!(
            rutas.iter().any(|p| p.ends_with("buena/steamapps")),
            "la entrada completa anterior al corte debe conservarse: {:?}",
            rutas
        );
        assert!(
            !rutas.iter().any(|p| p.ends_with("mala/steamapps")),
            "la entrada incompleta no debe conservarse: {:?}",
            rutas
        );
    }

    /// R3 — Un anidamiento desmedido se rechaza de forma **controlada**, sin desbordar la pila.
    ///
    /// Sin el límite de profundidad, el parser recursivo terminaría abortando el proceso; la
    /// prueba solo puede comprobar el resultado porque la llamada regresa.
    #[test]
    fn r2_profundidad_excesiva_es_fallo_controlado() {
        let a = Arbol::nuevo("r2-profundidad");
        // Mucho más profundo que PROFUNDIDAD_MAXIMA_VDF.
        let n = PROFUNDIDAD_MAXIMA_VDF * 4;
        let mut s = String::new();
        for i in 0..n {
            s.push_str(&format!("\"k{}\"\n{{\n", i));
        }
        // Se cierra deliberadamente mal: aunque cerrara bien, debe rechazarse por profundidad.
        a.escribir_vdf(&s);

        // Si esto desbordara la pila, el test no llegaría a esta línea.
        let doc = parsear_vdf_documento(&s);
        assert_eq!(
            doc.fallo,
            Some(FalloVdf::ProfundidadExcesiva),
            "el anidamiento excesivo debe informarse como fallo"
        );
        // Y a través del lector de cobertura, no revienta ni acredita juegos.
        let r = scan_library_en(&a.0);
        assert!(r.juegos.is_empty(), "no se inventan juegos");
        let texto = format!("{:?}", r.estado);
        assert!(
            texto.contains("anidamiento excesivo"),
            "el motivo debe explicar el fallo: {}",
            texto
        );
    }

    /// R4 — Un nombre vacío o de solo espacios no acredita el manifiesto.
    #[test]
    fn r2_nombre_vacio_o_en_blanco() {
        let a = Arbol::nuevo("r2-nombre-vacio");
        // Nombre vacío.
        a.acf(710, "");
        // Nombre de solo espacios y tabulaciones.
        a.acf(711, "   \t  ");
        let r = scan_library_en(&a.0);
        assert!(
            r.juegos.is_empty(),
            "un nombre en blanco no identifica un juego: {:?}",
            r.juegos.len()
        );
        let texto = format!("{:?}", r.estado);
        assert!(
            texto.contains("incompleto"),
            "debe contarse como manifiesto incompleto: {}",
            texto
        );

        // Contraste: un nombre válido con espacios interiores se conserva tal cual.
        let b = Arbol::nuevo("r2-nombre-valido");
        b.acf(712, "  Juego Con Espacios  ");
        let rb = scan_library_en(&b.0);
        assert_eq!(rb.juegos.len(), 1, "el nombre válido se acredita");
        assert_eq!(
            rb.juegos[0].name, "  Juego Con Espacios  ",
            "el nombre original se conserva sin recortar"
        );
    }
}
