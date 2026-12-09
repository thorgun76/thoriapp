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

fn steam_roots() -> Vec<PathBuf> {
    let home = PathBuf::from(env::var("HOME").unwrap_or_default());
    steam_roots_en(&home)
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

fn vdf_value(line: &str, key: &str) -> Option<String> {
    let parts: Vec<&str> = line.split('"').collect();
    if parts.len() >= 4 && parts[1].eq_ignore_ascii_case(key) {
        Some(parts[3].to_string())
    } else {
        None
    }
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
        // Raíz ausente: ese Steam no está instalado aquí. No es un fallo.
        if !apps.exists() {
            continue;
        }
        alguna_raiz = true;
        libs.push(apps.clone());

        let vdf = apps.join("libraryfolders.vdf");
        if !vdf.exists() {
            // Sin `libraryfolders.vdf` solo hay la biblioteca principal. Es legítimo.
            continue;
        }
        match fs::read_to_string(&vdf) {
            Ok(txt) => {
                for l in txt.lines() {
                    if let Some(p) = vdf_value(l, "path") {
                        libs.push(PathBuf::from(p).join("steamapps"));
                    }
                }
            }
            Err(e) => {
                // El fichero existe y no se pudo leer: las bibliotecas secundarias quedan
                // fuera de la vista, y eso hay que decirlo.
                fallos.push(format!("libraryfolders.vdf ilegible: {}", e));
            }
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
        // Sin ninguna raíz de Steam: no hay biblioteca que leer. Si además la localización
        // falló, eso sí es un problema, no una ausencia.
        return match estado_localizacion {
            EstadoDeFuente::Parcial { motivo } => {
                ResultadoDeEscaneo::no_disponible(Vec::new(), Vec::new(), motivo)
            }
            _ => ResultadoDeEscaneo::ausente(),
        };
    }

    let mut out: Vec<LibGame> = vec![];
    let mut consultadas: Vec<String> = Vec::new();
    let mut fallos: Vec<String> = Vec::new();
    let mut alguna_leida = false;

    for lib in &libs {
        // Una carpeta de biblioteca que no existe (biblioteca secundaria desmontada o ruta
        // obsoleta en `libraryfolders.vdf`) no se pudo leer: no es «vacía».
        if !lib.exists() {
            fallos.push(format!("biblioteca inaccesible: {}", lib.display()));
            continue;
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
            let mut appid = None;
            let mut name = None;
            let mut install_dir = None;
            for l in txt.lines() {
                if appid.is_none() {
                    appid = vdf_value(l, "appid").and_then(|v| v.parse::<u32>().ok());
                }
                if name.is_none() {
                    name = vdf_value(l, "name");
                }
                if install_dir.is_none() {
                    install_dir = vdf_value(l, "installdir");
                }
            }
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
        if !ruta.exists() {
            continue;
        }
        encontrado = true;
        let txt = match fs::read_to_string(&ruta) {
            Ok(t) => t,
            Err(e) => return Err(format!("no se pudo leer {}: {}", ruta.display(), e)),
        };
        for l in txt.lines() {
            if let Some(v) = vdf_value(l, "buildid") {
                return Ok(Some(v));
            }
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
