use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::profiles::IdentidadDeJuego;

#[derive(Serialize, Clone, Debug)]
pub struct ExternalGame {
    pub name: String,
    pub appid: Option<u32>,
    /// Identificador **interno** del lanzador, cuando lo tiene.
    ///
    /// Es la identidad estable de un juego que no es de Steam: Lutris numera sus entradas en
    /// `pga.db` (`id`), y ese número no cambia aunque se renombre el juego o se mueva su
    /// carpeta. **No es un AppID**: no identifica nada en Steam y nunca debe presentarse como
    /// tal. Se guarda aparte justamente para no confundirlos.
    pub id_de_lanzador: Option<String>,
    /// Espacio de origen **dentro** del lanzador, cuando el lanzador agrupa varias tiendas.
    ///
    /// Heroic reúne Epic, GOG, Amazon y los juegos añadidos a mano (sideload), y sus
    /// identificadores **no comparten espacio**: un sideload puede llamarse `epic-123` y
    /// colisionar con el `epic-123` de la Epic Store, porque el sideload usa el `app_name`
    /// del usuario tal cual. Sin distinguir el origen no hay forma de saber si dos entradas
    /// con el mismo `id_de_lanzador` son el mismo juego o dos juegos distintos.
    ///
    /// `None` en los lanzadores que no agrupan tiendas (Lutris, Heronite): allí el
    /// identificador del lanzador ya es único en su propio espacio.
    pub origen_tienda: Option<String>,
    /// Clave canónica de identidad del juego, ya calculada por Rust.
    ///
    /// Se construye con **el mismo contrato** que usa `profiles.rs` para identificar un
    /// perfil (`IdentidadDeJuego::clave`), de modo que un juego y su perfil no puedan
    /// discrepar sobre qué juego son. El frontend no la concatena ni la reinterpreta: la
    /// recibe hecha y la usa tal cual como clave.
    ///
    /// `None` = el juego **no tiene identidad acreditada** (por ejemplo un juego externo
    /// sin `id_de_lanzador`). Un juego sin identidad no comparte clave con ningún otro:
    /// `None` nunca se considera igual a `None`.
    pub juego_id: Option<String>,
    /// Identidad **estructurada** del juego, construida por Rust.
    ///
    /// `juego_id` es su forma canónica serializada, cómoda como clave de mapa o de React.
    /// Esto es lo que hace falta para **devolverla** al backend (guardar, cargar o borrar
    /// los perfiles del juego) sin recomponerla en React a partir del AppID.
    ///
    /// Se calcula con la misma llamada que `juego_id`, así que las dos no pueden discrepar.
    /// `SinIdentidad` = el juego no tiene identidad acreditada.
    pub identidad: IdentidadDeJuego,
    pub launcher: String,
    pub install_path: Option<String>,
    pub runner: Option<String>,
    /// Clave con la que el launcher guarda la carátula en disco (slug de Lutris,
    /// app_name de Heroic, clave del library.json de Heronite). Necesaria para
    /// localizar su portada real, incluidas las que el usuario cambió a mano.
    pub cover_key: Option<String>,
    /// Prefijo de Wine, cuando el lanzador lo conoce (Lutris lo guarda en su `.yml`).
    ///
    /// Sirve para correlacionar un proceso con su entrada de catálogo cuando `install_path`
    /// falta: en Lutris, `directory` viene vacío en los juegos añadidos a mano, así que el
    /// prefijo es la única carpeta que se conoce de verdad.
    pub wine_prefix: Option<String>,
    /// Ejecutable configurado por el lanzador, si lo declara.
    ///
    /// Es la evidencia más directa para saber **qué** proceso es el juego, por delante de
    /// cualquier heurística sobre el nombre.
    pub exec: Option<String>,
    /// Runtime con el que el lanzador dice que ejecutará el juego.
    ///
    /// **Configurado, no observado.** Que Heroic tenga Proton configurado no demuestra que el
    /// proceso esté usando esa versión. No se mezcla con `runner` (que dice cómo lo gestiona
    /// el lanzador: `sideload`, `legendary`…) porque son dos cosas distintas.
    pub runtime_configurado: Option<String>,
}

// ==================== GamesConfig (Heronite y Heroic) ====================

/// Lo que Heronite y Heroic guardan por juego en su `GamesConfig`.
///
/// Los dos lanzadores son del mismo linaje y escriben el mismo esquema: un objeto con la
/// versión de Wine y el prefijo. Se lee con **una** función y un **mismo** tipo, no con dos
/// adaptadores paralelos.
///
/// Se busca por **claves**, no por posición: los datos que se conocen vienen de un recorrido
/// recursivo y no está confirmado que estén en la raíz del documento. Por eso la lectura
/// desciende por los objetos del JSON, pero **solo** dentro del fichero de esa entrada: nunca
/// busca en otros ficheros del directorio, que es como se acabaría cogiendo la configuración
/// de otro juego.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigDelJuego {
    /// Ruta del prefijo de Wine, tal cual la escribe el lanzador.
    ///
    /// En el equipo real es el directorio **base** (`…/Prefixes/eslabong`), mientras que el
    /// proceso declara `…/pfx`. Esa diferencia la resuelve `normalizar_prefijo`, no este
    /// lector: aquí se guarda lo configurado, sin retocar.
    pub wine_prefix: Option<String>,
    /// Binario del runtime configurado (`…/proton`), si lo hay.
    pub runtime_bin: Option<String>,
    /// Nombre del runtime configurado (`proton-cachyos-slr`).
    pub runtime_name: Option<String>,
    /// Tipo de runtime configurado (`proton`, `wine`…).
    pub runtime_type: Option<String>,
}

impl ConfigDelJuego {
    /// ¿Hay algo aprovechable? Un fichero vacío no aporta.
    pub fn esta_vacio(&self) -> bool {
        self.wine_prefix.is_none()
            && self.runtime_bin.is_none()
            && self.runtime_name.is_none()
            && self.runtime_type.is_none()
    }
}

/// Lee la configuración de **un** juego desde su `GamesConfig/<id>.json`.
///
/// El documento es un **mapa de identificador a configuración**:
///
/// ```text
/// { "5WzVLqXjCNJWsvmPCz4M4N": { "wineVersion": {...}, "winePrefix": "..." }, "otro": {...} }
/// ```
///
/// Se busca la clave del identificador pedido y **solo** esa. No se recorre el documento: dos
/// juegos pueden compartir fichero, y quedarse con "el primer prefijo que aparezca" asignaría a
/// un juego la configuración de otro.
///
/// Tolera lo que hay en una instalación real: fichero ausente, JSON inválido, campos
/// opcionales. Nada de eso es un error, es un juego sin configuración de lanzamiento.
pub fn leer_config_del_juego(ruta: &Path, id: &str) -> Option<ConfigDelJuego> {
    let texto = fs::read_to_string(ruta).ok()?;
    let json: serde_json::Value = serde_json::from_str(&texto).ok()?;
    let entrada = json.get(id)?;
    let config = ConfigDelJuego {
        wine_prefix: texto_de(entrada, "winePrefix"),
        runtime_bin: entrada.get("wineVersion").and_then(|w| texto_de(w, "bin")),
        runtime_name: entrada.get("wineVersion").and_then(|w| texto_de(w, "name")),
        runtime_type: entrada.get("wineVersion").and_then(|w| texto_de(w, "type")),
    };
    (!config.esta_vacio()).then_some(config)
}

/// Cadena no vacía de un campo, recortada. Sin el campo, `None`.
fn texto_de(v: &serde_json::Value, clave: &str) -> Option<String> {
    v.get(clave)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

// ==================== HELPERS ====================

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// true si el string es una ruta no vacía que existe en disco
fn path_exists(p: &Option<String>) -> bool {
    p.as_deref()
        .map(|s| !s.is_empty() && Path::new(s).exists())
        .unwrap_or(false)
}

/// Lee un archivo JSON de forma segura
fn read_json(path: &Path) -> Option<serde_json::Value> {
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

/// Extrae un string de un valor JSON
fn json_str(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(String::from)
}

// ==================== LUTRIS ====================

/// Encuentra el directorio de datos de Lutris (nativo o Flatpak) que contiene pga.db
fn find_lutris_dir() -> Option<PathBuf> {
    let home = home_dir();
    [
        home.join(".local/share/lutris"),
        home.join(".var/app/net.lutris.Lutris/data/lutris"),
    ]
    .into_iter()
    .find(|p| p.join("pga.db").exists())
}

/// Lo que un `.yml` de Lutris sabe del juego y sirve para reconocerlo.
///
/// `pga.db` no basta: en un juego añadido a mano `directory` viene **vacío**, y `service` y
/// `service_id` son `NULL`. El `id` local identifica la entrada, pero no dice nada de qué
/// proceso es. El `.yml` sí: guarda el ejecutable configurado y el prefijo de Wine.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LutrisConfig {
    /// `game.exe`: el ejecutable que el usuario configuró. Es la evidencia más directa.
    pub exe: Option<String>,
    /// `game.prefix`: prefijo de Wine. Correlaciona aunque el exe sea un nombre genérico.
    pub prefix: Option<String>,
    /// `game.working_dir`.
    pub working_dir: Option<String>,
    /// `game.directory`, si Lutris lo trae.
    pub directory: Option<String>,
}

/// Lee un valor escalar de YAML, quitando comillas y comentarios.
///
/// Se lee a mano en vez de añadir `serde_yaml`: hace falta una docena de claves planas de un
/// fichero que escribe Lutris, no un YAML completo. Se respeta la anidación por sangría para
/// no confundir `game.exe` con un `exe:` de otra sección.
fn valor_yaml(linea: &str, clave: &str, sangria_seccion: usize) -> Option<String> {
    // La sección `game:` está a una sangría concreta; sus claves van un nivel más adentro.
    let recortada = linea.trim_start();
    let sangria = linea.len() - recortada.len();
    // Dentro de `game:` las claves van un nivel más adentro; sin sección van en la raíz.
    // Se aceptan ambas, pero **solo** esas dos: así un `exe:` metido en otra sección no
    // pasa por el del juego.
    if sangria != sangria_seccion + 2 && sangria != sangria_seccion {
        return None;
    }
    let resto = recortada.strip_prefix(clave)?.strip_prefix(':')?;
    let valor = resto.trim();
    if valor.is_empty() {
        return None;
    }
    // Comentario al final, solo si no va entre comillas.
    let valor = if valor.starts_with('"') || valor.starts_with('\'') {
        valor.trim_matches('"').trim_matches('\'').to_string()
    } else {
        valor.split(" #").next().unwrap_or(valor).trim().to_string()
    };
    (!valor.is_empty()).then_some(valor)
}

/// Extrae de un `.yml` de Lutris los datos que sirven para identificar el juego.
///
/// Se buscan dentro de la sección `game:`. Si el `.yml` no la tiene (formato antiguo, con las
/// claves en la raíz), se busca en la raíz: Lutris escribió los dos formatos y rechazar el
/// viejo dejaría sin datos a instalaciones reales.
pub fn leer_config_de_lutris(yml: &Path) -> Option<LutrisConfig> {
    let contenido = fs::read_to_string(yml).ok()?;
    let mut config = LutrisConfig::default();
    let mut sangria_de_game: Option<usize> = None;

    for linea in contenido.lines() {
        let recortada = linea.trim_start();
        if recortada.starts_with('#') || recortada.is_empty() {
            continue;
        }
        let sangria = linea.len() - recortada.len();
        if recortada.starts_with("game:") && recortada.trim() == "game:" {
            sangria_de_game = Some(sangria);
            continue;
        }
        // Se acaba la sección cuando aparece otra clave con la misma sangría que `game:`.
        if let Some(g) = sangria_de_game {
            if sangria <= g && !recortada.starts_with('-') {
                sangria_de_game = None;
            }
        }
        let base = sangria_de_game.unwrap_or(0);
        if config.exe.is_none() {
            config.exe = valor_yaml(linea, "exe", base);
        }
        if config.prefix.is_none() {
            config.prefix = valor_yaml(linea, "prefix", base);
        }
        if config.working_dir.is_none() {
            config.working_dir = valor_yaml(linea, "working_dir", base);
        }
        if config.directory.is_none() {
            config.directory = valor_yaml(linea, "directory", base);
        }
    }

    (config != LutrisConfig::default()).then_some(config)
}

/// ¿Hay al menos una biblioteca de lanzador instalada?
///
/// Sirve para distinguir «este usuario no tiene juegos» de «no se pudo leer nada». No lee
/// ningún catálogo: solo comprueba que exista el directorio de datos de algún lanzador.
pub fn hay_alguna_biblioteca() -> bool {
    find_lutris_dir().is_some()
        || find_heroic_dir().is_some()
        || home_dir().join(".local/share/heronite").is_dir()
}

/// Escanea juegos de Lutris.
/// La fuente de verdad es pga.db (installed = 1), NO los .yml de games/,
/// porque Lutris deja .yml huérfanos al desinstalar.
/// Nombre con el que Lutris guarda la carátula de un juego.
///
/// Se juega con varias formas porque en disco conviven:
///   - juegos de servicio: `configpath` es el slug limpio (`soulmask`)
///   - juegos añadidos a mano: `configpath` es `soulmask-1700000000`
///   - la imagen real acaba siendo `soulmask.jpg` (slug) o `<id>.jpg`
///
/// Se devuelven todas separadas por `|` y el lado Rust prueba cada una.
fn build_lutris_cover_key(name: &str, configpath: Option<&str>, db_id: Option<i64>) -> String {
    let mut keys: Vec<String> = Vec::new();

    if let Some(cp) = configpath.filter(|c| !c.is_empty()) {
        keys.push(cp.to_string());
        // `slug-timestamp` -> `slug`. Se exige un timestamp real (más de 8
        // dígitos) para no destrozar títulos que acaban en número: `half-life-2`
        // es el slug completo, no `half-life` + timestamp.
        if let Some((slug, stamp)) = cp.rsplit_once('-') {
            let es_timestamp = stamp.len() >= 9 && stamp.chars().all(|c| c.is_ascii_digit());
            if !slug.is_empty() && es_timestamp {
                keys.push(slug.to_string());
            }
        }
    }

    // Slug derivado del nombre, con las mismas reglas que `lutris.util.strings.slugify`
    let derived = slugify(name);
    if !derived.is_empty() {
        keys.push(derived);
    }

    if let Some(id) = db_id {
        keys.push(id.to_string());
    }

    // Sin duplicados y en orden de preferencia (`dedup` solo quita
    // consecutivos, y "half-life-2" puede generar "half-life-2" dos veces).
    let mut seen = std::collections::HashSet::new();
    keys.retain(|k| seen.insert(k.clone()));
    keys.join("|")
}

/// Réplica simplificada de `slugify` de Lutris: minúsculas, sin acentos, los
/// caracteres no alfanuméricos fuera y espacios convertidos en guiones.
fn slugify(value: &str) -> String {
    let ascii: String = value
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .filter(|c| c.is_ascii_alphanumeric() || c.is_whitespace() || *c == '-')
        .collect();

    let mut slug = String::new();
    let mut last_dash = false;
    for c in ascii.chars() {
        if c.is_whitespace() || c == '-' {
            if !slug.is_empty() && !last_dash {
                slug.push('-');
                last_dash = true;
            }
        } else {
            slug.push(c);
            last_dash = false;
        }
    }
    slug.trim_matches('-').to_string()
}

/// Escanea juegos de Lutris informando de lo que no se pudo leer.
///
/// Única implementación: [`scan_lutris_games`] es un adaptador. Antes, una base de datos
/// corrupta, un error de consulta o una fila ilegible devolvían una lista vacía o
/// incompleta indistinguible de «no hay juegos», que es justo lo que hacía imposible saber
/// si faltaba un homónimo.
pub fn scan_lutris_games_con_estado() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    match find_lutris_dir() {
        Some(dir) => scan_lutris_games_con_estado_en(&dir),
        // Ni nativa ni Flatpak: Lutris no está instalado. No es un fallo.
        None => crate::cobertura::ResultadoDeEscaneo::ausente(),
    }
}

/// Lector productivo sobre un directorio de Lutris concreto.
///
/// Existe para poder probarlo contra una `pga.db` real creada en un directorio temporal:
/// es la misma función, no una reimplementación con estados inventados.
pub(crate) fn scan_lutris_games_con_estado_en(
    lutris_dir: &Path,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    use crate::cobertura::ResultadoDeEscaneo;

    let mut games = Vec::new();
    let mut fallos: Vec<String> = Vec::new();

    let db_path = lutris_dir.join("pga.db");
    let fuente = db_path.display().to_string();

    // Solo lectura: nunca modifica ni bloquea la base de datos de Lutris
    let conn = match Connection::open_with_flags(
        &db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        Ok(c) => c,
        Err(e) => {
            println!("[Lutris] ⚠ Error abriendo la base de datos: {}", e);
            return ResultadoDeEscaneo::no_disponible(
                games,
                vec![fuente],
                format!("pga.db no se pudo abrir: {}", e),
            );
        }
    };

    // Base corrupta o con esquema distinto: la consulta puede fallar aquí.
    let mut stmt = match conn.prepare(
        "SELECT name, runner, directory, configpath, service, service_id, id
         FROM games WHERE installed = 1",
    ) {
        Ok(s) => s,
        Err(e) => {
            println!("[Lutris] ⚠ Error en la consulta: {}", e);
            return ResultadoDeEscaneo::no_disponible(
                games,
                vec![fuente],
                format!("consulta a pga.db falló: {}", e),
            );
        }
    };

    let mut rows = match stmt.query_map([], |row| {
        Ok((
            row.get::<_, Option<String>>(0)?, // name
            row.get::<_, Option<String>>(1)?, // runner
            row.get::<_, Option<String>>(2)?, // directory
            row.get::<_, Option<String>>(3)?, // configpath
            row.get::<_, Option<String>>(4)?, // service
            row.get::<_, Option<String>>(5)?, // service_id
            row.get::<_, Option<i64>>(6)?,    // id
        ))
    }) {
        Ok(r) => r,
        Err(e) => {
            println!("[Lutris] ⚠ Error leyendo filas: {}", e);
            return ResultadoDeEscaneo::no_disponible(
                games,
                vec![fuente],
                format!("lectura de filas de pga.db falló: {}", e),
            );
        }
    };

    // `flatten` descartaba las filas con error. Una fila ilegible puede ser un juego, así
    // que se cuenta y se informa en lugar de desaparecer.
    loop {
        let row = match rows.next() {
            None => break,
            Some(Ok(r)) => r,
            Some(Err(e)) => {
                fallos.push(format!("fila ilegible en pga.db: {}", e));
                continue;
            }
        };

        let (name, runner, directory, configpath, service, service_id, db_id) = row;

        let Some(name) = name.filter(|n| !n.trim().is_empty()) else {
            continue;
        };

        // Si tiene configpath, su .yml debe existir; si no, el registro está roto
        let yml = configpath
            .as_deref()
            .filter(|c| !c.is_empty())
            .map(|c| lutris_dir.join("games").join(format!("{}.yml", c)));

        if let Some(y) = &yml {
            if !y.exists() {
                println!("[Lutris] Ignorado (sin .yml): {}", name);
                continue;
            }
        }

        // appid de Steam: service_id, o el número dentro de "steam-<appid>-<timestamp>"
        let is_steam = service.as_deref() == Some("steam") || runner.as_deref() == Some("steam");
        let appid = if is_steam {
            service_id
                .as_deref()
                .and_then(|id| id.parse::<u32>().ok())
                .or_else(|| {
                    configpath
                        .as_deref()
                        .and_then(|c| c.strip_prefix("steam-"))
                        .and_then(|c| c.split('-').next())
                        .and_then(|id| id.parse::<u32>().ok())
                })
        } else {
            None
        };

        // El `.yml` es la única fuente que tiene el ejecutable configurado y el prefijo.
        // Se lee una vez y se reutiliza: no se vuelve a abrir por cada campo.
        let config = yml.as_deref().and_then(leer_config_de_lutris);

        // `directory` viene vacío en casi todos los juegos de Wine: se usa el exe del .yml
        let install_path = directory
            .filter(|d| !d.is_empty())
            .or_else(|| config.as_ref().and_then(|c| c.exe.clone()));

        // Nombre de la carátula en disco. No basta con `configpath`: para un
        // juego añadido a mano el .yml se llama `<slug>-<timestamp>`, mientras
        // que la imagen es `<slug>.jpg`. Se prueban las dos formas más el id
        // numérico de la base de datos, que Lutris también usa como nombre.
        let cover_key = build_lutris_cover_key(&name, configpath.as_deref(), db_id);

        println!(
            "[Lutris] ✓ {} (AppID: {:?}) [carátula: {}]",
            name, appid, cover_key
        );

        // La identidad se calcula una sola vez: de ella salen la clave canónica y la
        // forma estructurada, así que no pueden discrepar.
        let identidad = super::profiles::identidad_de_juego_de_biblioteca(
            "lutris",
            None,
            db_id.map(|i| i.to_string()).as_deref(),
            None,
        );
        // La clave se calcula **antes** de mover la identidad al campo:
        let clave_de_identidad = identidad.clave();
        games.push(ExternalGame {
            name,
            appid,
            // El `id` de `pga.db` es la identidad estable de Lutris: no cambia al renombrar
            // el juego ni al mover su carpeta. Es lo que permite distinguir dos juegos que
            // compartan instalación sin inventarles un AppID de Steam.
            id_de_lanzador: db_id.map(|i| i.to_string()),
            identidad,
            juego_id: clave_de_identidad,
            // Lutris no agrupa tiendas: su `id` ya es único en su propio espacio.
            origen_tienda: None,
            launcher: "lutris".to_string(),
            install_path,
            runner,
            cover_key: Some(cover_key),
            wine_prefix: config.as_ref().and_then(|c| c.prefix.clone()),
            exec: config.as_ref().and_then(|c| c.exe.clone()),
            // Lutris lo pone en el `.yml` con otro esquema; no se inventa aquí.
            runtime_configurado: None,
        });
    }

    println!("[Lutris] Total juegos encontrados: {}", games.len());

    if fallos.is_empty() {
        ResultadoDeEscaneo::completa(games, vec![fuente])
    } else {
        ResultadoDeEscaneo::parcial(games, vec![fuente], fallos.join("; "))
    }
}

/// Adaptador de la API anterior: solo los juegos.
pub fn scan_lutris_games() -> Vec<ExternalGame> {
    scan_lutris_games_con_estado().juegos
}
// ==================== HEROIC ====================

/// Encuentra el directorio de Heroic (nativo o Flatpak)
fn find_heroic_dir() -> Option<PathBuf> {
    let home = home_dir();
    [
        home.join(".config/heroic"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
    ]
    .into_iter()
    .find(|p| p.exists())
}

/// Escanea juegos de Epic instalados en Heroic
/// Ejecutable declarado en la **biblioteca de la tienda** (`store_cache/legendary_library.json`),
/// buscado por el identificador **exacto** de Epic.
///
/// Existe como complemento, no como fuente principal. El registro de instalación
/// (`legendaryConfig/legendary/installed.json`) es el que manda, pero durante una instalación
/// o una actualización puede traer `install.executable` a `null` mientras el ejecutable ya
/// está en disco. La biblioteca, que se escribe al listar la tienda, sí lo conserva.
///
/// La búsqueda es por `app_name` (o su `id`), **nunca por título**: dos juegos diferentes
/// pueden llamarse parecido, y emparejar por nombre atribuiría el ejecutable de uno al otro.
/// Si la biblioteca no nombra ese id, se devuelve `None` y no se inventa nada.
fn ejecutable_en_biblioteca_de_la_tienda(dir: &Path, epic_id: &str) -> Option<String> {
    let ruta = dir.join("store_cache/legendary_library.json");
    let value = read_json(&ruta)?;
    // La forma es `{"library": [{ "app_name": "...", "executable": "..." }, ...]}`; se
    // acepta también un array en la raíz por si la versión instalada lo escribe así.
    let lista = value
        .get("library")
        .and_then(|v| v.as_array())
        .or_else(|| value.as_array())?;
    for entrada in lista {
        // Solo el id exacto: `app_name` es el identificador de Epic y es lo que usa Heroic.
        let coincide = entrada
            .get("app_name")
            .and_then(|v| v.as_str())
            .map(|a| a == epic_id)
            .unwrap_or(false)
            || entrada
                .get("id")
                .and_then(|v| v.as_str())
                .map(|a| a == epic_id)
                .unwrap_or(false);
        if !coincide {
            continue;
        }
        // El campo puede llamarse `executable` o venir anidado en `install`.
        let exec = entrada
            .get("executable")
            .and_then(|v| v.as_str())
            .or_else(|| {
                entrada
                    .get("install")
                    .and_then(|i| i.get("executable"))
                    .and_then(|v| v.as_str())
            })
            .filter(|s| !s.is_empty())?;
        return Some(exec.to_string());
    }
    None
}

/// Usa legendaryConfig/legendary/installed.json (archivo central de juegos instalados)
///
/// Adaptador: la lectura es la misma que la de la versión con estado.
///
/// Solo lo usan las pruebas; la ruta productiva es la variante con estado.
#[cfg(test)]
fn scan_heroic_epic_games(dir: &Path) -> Vec<ExternalGame> {
    scan_heroic_epic_games_con_estado(dir).0
}

/// Igual que [`scan_heroic_epic_games`], informando de lo que no se pudo leer.
///
/// Antes, «el fichero no existe» y «el fichero está corrupto» acababan en `None` y
/// devolvían lo mismo: una lista vacía. Un catálogo corrupto puede ocultar juegos, así que
/// no puede pasar por «no hay juegos».
fn scan_heroic_epic_games_con_estado(
    dir: &Path,
) -> (
    Vec<ExternalGame>,
    crate::cobertura::EstadoDeFuente,
) {
    use crate::cobertura::EstadoDeFuente;
    let mut games = Vec::new();

    let installed_file = dir.join("legendaryConfig/legendary/installed.json");
    println!("[Heroic] Buscando Epic en: {:?}", installed_file);

    if !installed_file.exists() {
        // `NotFound` legítimo: Epic no está configurado en este Heroic.
        return (games, EstadoDeFuente::Ausente);
    }

    let value = match fs::read_to_string(&installed_file) {
        Ok(txt) => match serde_json::from_str::<serde_json::Value>(&txt) {
            Ok(v) => v,
            Err(e) => {
                println!("[Heroic] ⚠ Error parseando installed.json: {}", e);
                return (
                    games,
                    EstadoDeFuente::NoDisponible {
                        motivo: format!("installed.json de Epic ilegible: {}", e),
                    },
                );
            }
        },
        Err(e) => {
            println!("[Heroic] ⚠ No se pudo leer installed.json: {}", e);
            return (
                games,
                EstadoDeFuente::NoDisponible {
                    motivo: format!("installed.json de Epic no se pudo leer: {}", e),
                },
            );
        }
    };

    let Some(map) = value.as_object() else {
        println!("[Heroic] ⚠ installed.json no es un objeto");
        return (
            games,
            EstadoDeFuente::NoDisponible {
                motivo: "installed.json de Epic no es un objeto".to_string(),
            },
        );
    };

    for (id, game_data) in map {
        // Saltar DLCs
        if game_data
            .get("is_dlc")
            .and_then(|d| d.as_bool())
            .unwrap_or(false)
        {
            continue;
        }

        let title = json_str(game_data, "title").unwrap_or_else(|| id.clone());
        // `install` es el objeto que trae lo declarado por la tienda: `install_path` y
        // `executable`. Buscarlos en la raíz devolvía `None` y, con `install_path` a `None`,
        // el juego se descartaba como "carpeta no existe" —que es exactamente lo que pasaba
        // con Tattoo Tycoon—. Se mantiene el respaldo en la raíz porque
        // `legendaryConfig/legendary/installed.json` sí los escribía ahí.
        let install = game_data.get("install").unwrap_or(&serde_json::Value::Null);
        let install_path =
            json_str(install, "install_path").or_else(|| json_str(game_data, "install_path"));

        // Si la carpeta se borró a mano, el registro queda huérfano
        if !path_exists(&install_path) {
            println!("[Heroic] Ignorado (carpeta no existe): {}", title);
            continue;
        }

        // La configuración de **este** juego: el fichero se llama igual que su `app_name`.
        // Es donde Heroic guarda el prefijo y el runtime; la biblioteca de la tienda no los
        // tiene, y por eso salían a `null` y no se podía correlacionar.
        let config =
            leer_config_del_juego(&dir.join("GamesConfig").join(format!("{}.json", id)), id);

        // El ejecutable de Epic viene **relativo** a la instalación (`Tattoo Tycoon.exe`),
        // con espacios dentro del nombre. Se resuelve contra `install_path` tal cual: no se
        // parte por espacios ni se recorta nada.
        //
        // Va dentro de `install`: buscarlo en la raíz devolvía `None` y el juego quedaba sin
        // ejecutable (que es justo lo que impedía reconocerlo en el proceso).
        let exec = install
            .get("executable")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            // Respaldo: el registro de instalación puede no traer el ejecutable todavía
            // (instalación en curso, actualización), pero la física sí está y la biblioteca
            // de la tienda lo recuerda por id exacto.
            .or_else(|| {
                let e = ejecutable_en_biblioteca_de_la_tienda(dir, id)?;
                println!("[Heroic] exec desde la biblioteca de la tienda: {} -> {}", id, e);
                Some(e)
            })
            .map(|e| {
                if e.starts_with('/') {
                    e
                } else {
                    match install_path.as_deref() {
                        Some(base) => format!("{}/{}", base.trim_end_matches('/'), e),
                        None => e,
                    }
                }
            });

        println!(
            "[Heroic] ✓ Epic: {} (id: {}, prefijo: {:?}, exec: {:?})",
            title,
            id,
            config.as_ref().and_then(|c| c.wine_prefix.clone()),
            exec
        );
        crate::diagnostico_procesos::rastro_del_ejecutable(format!(
            "heroic/epic {}: id={} install_path={:?} install.executable={:?}              install_path_en_raiz={:?} exec_resuelto={:?}",
            title,
            id,
            install.get("install_path").and_then(|v| v.as_str()),
            install.get("executable").and_then(|v| v.as_str()),
            game_data.get("install_path").and_then(|v| v.as_str()),
            exec
        ));

        // La identidad se calcula una sola vez: de ella salen la clave canónica y la
        // forma estructurada, así que no pueden discrepar.
        let identidad = super::profiles::identidad_de_juego_de_biblioteca(
            "heroic",
            None,
            Some(&format!("epic-{}", id)),
            Some("epic"),
        );
        // La clave se calcula **antes** de mover la identidad al campo:
        let clave_de_identidad = identidad.clave();
        games.push(ExternalGame {
            name: title,
            appid: None,
            // El identificador estable es el de **Epic** (`app_name`), no el de Steam: este
            // juego no está en Steam. Se prefija con la tienda para no confundirlo con el de
            // otro lanzador que use un id parecido.
            id_de_lanzador: Some(format!("epic-{}", id)),
            identidad,
            juego_id: clave_de_identidad,
            origen_tienda: Some("epic".to_string()),
            launcher: "heroic".to_string(),
            install_path,
            // `legendary` es con qué lo **gestiona** Heroic; el runtime de ejecución es el de
            // `GamesConfig` y no se presenta como si fuera lo mismo.
            runner: Some(format!("epic-{}", id)),
            cover_key: Some(id.clone()),
            wine_prefix: config.as_ref().and_then(|c| c.wine_prefix.clone()),
            exec,
            // El runtime **configurado** por Heroic para este juego.
            runtime_configurado: config.as_ref().and_then(|c| c.runtime_name.clone()),
        });
    }

    println!("[Heroic] Total Epic: {}", games.len());
    (games, crate::cobertura::EstadoDeFuente::Completa)
}

/// Carga el mapa app_name -> install_path de los juegos GOG realmente instalados.
/// Heroic lo guarda en gog_store/installed.json ({ "installed": [ {appName, install_path}, ... ] }).
/// Qué se encontró al buscar `installed.json` de GOG.
///
/// Antes ambos fallos eran `None`, así que un fichero **corrupto** activaba el mismo respaldo
/// heurístico que uno **ausente**. No es lo mismo: ausente es un Heroic sin GOG o una versión
/// que no lo escribe; corrupto es un catálogo que existe y no se pudo entender, y da por
/// instalado lo que puede no estarlo.
#[derive(Debug)]
enum EstadoGogInstalled {
    /// No hay fichero. Se usa el respaldo legítimo.
    Ausente,
    /// Leído y entendido.
    Leido(HashMap<String, String>),
    /// Existe y no se pudo leer o entender.
    Ilegible(String),
}

fn load_gog_installed(dir: &Path) -> EstadoGogInstalled {
    let file = dir.join("gog_store/installed.json");
    if !file.exists() {
        return EstadoGogInstalled::Ausente;
    }

    let txt = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => return EstadoGogInstalled::Ilegible(format!("no se pudo leer: {}", e)),
    };
    let value: serde_json::Value = match serde_json::from_str(&txt) {
        Ok(v) => v,
        Err(e) => return EstadoGogInstalled::Ilegible(format!("JSON inválido: {}", e)),
    };
    let arr = match value
        .get("installed")
        .and_then(|a| a.as_array())
        .or_else(|| value.as_array())
    {
        Some(a) => a,
        None => {
            return EstadoGogInstalled::Ilegible(
                "no trae una lista `installed` ni es un array".to_string(),
            )
        }
    };

    let mut map = HashMap::new();
    for item in arr {
        let id = json_str(item, "appName").or_else(|| json_str(item, "app_name"));
        let path = json_str(item, "install_path");
        if let (Some(id), Some(path)) = (id, path) {
            map.insert(id, path);
        }
    }
    EstadoGogInstalled::Leido(map)
}

/// Escanea juegos de GOG instalados en Heroic
fn scan_heroic_gog_games(
    dir: &Path,
) -> (Vec<ExternalGame>, Option<String>) {
    let mut games = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // Si existe installed.json es la fuente de verdad de lo instalado
    let (installed_map, fallo_installed) = match load_gog_installed(dir) {
        EstadoGogInstalled::Ausente => (None, None),
        EstadoGogInstalled::Leido(m) => (Some(m), None),
        EstadoGogInstalled::Ilegible(m) => (None, Some(m)),
    };

    // La librería (títulos) puede estar en varias ubicaciones según la versión
    let gog_paths = [
        dir.join("gog_store/library.json"),
        dir.join("gogStore/library.json"),
        dir.join("GOGGames/library.json"),
        dir.join("store/gog/library.json"),
    ];

    for gog_file in gog_paths {
        if !gog_file.exists() {
            continue;
        }

        println!("[Heroic] Buscando GOG en: {:?}", gog_file);

        let Some(value) = read_json(&gog_file) else {
            continue;
        };

        // Puede ser un array directo o un objeto con clave "games"
        let games_array = if let Some(arr) = value.as_array() {
            arr.clone()
        } else if let Some(arr) = value.get("games").and_then(|g| g.as_array()) {
            arr.clone()
        } else {
            continue;
        };

        for game_data in &games_array {
            let Some(title) = json_str(game_data, "title") else {
                continue;
            };
            let app_name = json_str(game_data, "app_name").unwrap_or_default();

            if !seen.insert(app_name.clone()) {
                continue; // ya visto en otra ubicación
            }

            // Ruta de instalación: installed.json manda; si no existe, se usa la propia librería
            let install_path = match &installed_map {
                Some(map) => match map.get(&app_name) {
                    Some(p) => Some(p.clone()),
                    None => continue, // en la librería pero no instalado
                },
                None => {
                    // Sin installed.json, exigir is_installed == true explícito
                    let is_installed = game_data
                        .get("is_installed")
                        .and_then(|i| i.as_bool())
                        .unwrap_or(false);
                    if !is_installed {
                        continue;
                    }
                    json_str(game_data, "install_path")
                        .or_else(|| json_str(game_data, "folder_name"))
                }
            };

            if !path_exists(&install_path) {
                println!("[Heroic] Ignorado (carpeta no existe): {}", title);
                continue;
            }

            println!("[Heroic] ✓ GOG: {} (app: {})", title, app_name);

            // La identidad se calcula una sola vez: de ella salen la clave canónica y la
            // forma estructurada, así que no pueden discrepar.
            let identidad = super::profiles::identidad_de_juego_de_biblioteca(
                "heroic",
                None,
                Some(&format!("gog-{}", app_name)),
                Some("gog"),
            );
            // La clave se calcula **antes** de mover la identidad al campo:
            let clave_de_identidad = identidad.clave();
            games.push(ExternalGame {
                name: title,
                appid: None,
                id_de_lanzador: Some(format!("gog-{}", app_name)),
                identidad,
                juego_id: clave_de_identidad,
                origen_tienda: Some("gog".to_string()),
                launcher: "heroic".to_string(),
                install_path,
                runner: Some(format!("gog-{}", app_name)),
                cover_key: Some(app_name.clone()),
                wine_prefix: None,
                exec: None,
                runtime_configurado: None,
            });
        }
    }

    if games.is_empty() {
        println!("[Heroic] ⚠ No se encontraron juegos de GOG");
    } else {
        println!("[Heroic] Total GOG: {}", games.len());
    }

    (games, fallo_installed)
}

/// Resultado de leer un catálogo JSON de Heroic, sin confundir causas.
///
/// `read_json` devuelve `None` tanto si el fichero no se pudo leer como si el JSON es
/// inválido, y ese `None` acababa siendo el mismo «no hay nada» que un fichero ausente.
/// Aquí las cuatro causas se distinguen. **No se toca `read_json`**: es compartido y el
/// cambio se limita a los catálogos de Amazon y Sideload.
///
/// `Ausente` no es un fallo: es un Heroic sin esa tienda o una versión que no escribe el
/// fichero, y el escaneo sigue por las demás rutas.
#[derive(Debug)]
enum LecturaDeCatalogo {
    /// El fichero no existe.
    Ausente,
    /// Leído y parseado.
    Leido(serde_json::Value),
    /// Existe y no se pudo leer (permisos, E/S, ruta inaccesible).
    Ilegible(String),
    /// Existe, se leyó, y no es JSON válido.
    Corrupto(String),
}

/// ¿El error de lectura significa «no está» o «no se pudo leer»?
///
/// Se mira `ErrorKind` en lugar de `exists()`: una comprobación previa de existencia
/// convierte un `EACCES` en «archivo ausente», que es justo el error que se corrige.
fn naturaleza_de_lectura(e: &std::io::Error) -> LecturaDeCatalogo {
    match e.kind() {
        std::io::ErrorKind::NotFound => LecturaDeCatalogo::Ausente,
        _ => LecturaDeCatalogo::Ilegible(e.to_string()),
    }
}

/// Lee un catálogo JSON distinguiendo ausencia, error de acceso y JSON corrupto.
fn leer_catalogo(path: &Path) -> LecturaDeCatalogo {
    let txt = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => return naturaleza_de_lectura(&e),
    };
    match serde_json::from_str(&txt) {
        Ok(v) => LecturaDeCatalogo::Leido(v),
        Err(e) => LecturaDeCatalogo::Corrupto(e.to_string()),
    }
}

/// Estado de una ruta de instalación declarada por un catálogo.
///
/// `Path::exists()` devuelve `false` tanto si el fichero no está como si no se puede
/// consultar (permisos, E/S). Eso convertía una ruta **inaccesible** en un juego
/// «desinstalado» y la ocultaba. Aquí se separa consultando el motivo del error.
enum EstadoDeRuta {
    /// La ruta existe y es accesible.
    Presente,
    /// No existe: el juego se borró a mano. Exclusión legítima.
    Ausente,
    /// No se puede comprobar si existe.
    Inaccesible(String),
}

/// Comprueba una ruta de instalación sin confundir ausencia con falta de acceso.
///
/// No se usa `path_exists` (compartido, con la semántica antigua): esto es local a los
/// catálogos de Heroic que se están corrigiendo.
fn ruta_de_instalacion(p: &str) -> EstadoDeRuta {
    if p.is_empty() {
        return EstadoDeRuta::Ausente;
    }
    match fs::metadata(p) {
        Ok(_) => EstadoDeRuta::Presente,
        Err(e) => match e.kind() {
            // Un componente intermedio sin permiso de ejecución da `PermissionDenied`;
            // un padre inexistente, `NotFound`.
            std::io::ErrorKind::NotFound => EstadoDeRuta::Ausente,
            _ => EstadoDeRuta::Inaccesible(format!(
                "la ruta de instalación no se pudo comprobar: {}",
                e
            )),
        },
    }
}

/// Motivo de una entrada malformada, **sin** contenido del catálogo.
///
/// Se informa lo justo para localizarla: tienda, fichero relativo, posición ordinal y
/// naturaleza del defecto. No se vuelca el valor JSON ni identificadores privados del
/// usuario: un motivo de cobertura acaba en la interfaz y en los registros.
fn motivo_de_entrada(tienda: &str, fichero: &str, posicion: usize, naturaleza: &str) -> String {
    format!(
        "{} {} entrada {} malformada: {}",
        tienda,
        fichero,
        posicion + 1,
        naturaleza
    )
}

/// Qué fue de una entrada del catálogo.
///
/// Antes solo había `Option<ExternalGame>`: `None` mezclaba tres cosas —entrada
/// malformada, exclusión legítima y ruta inaccesible—, así que un catálogo con entradas
/// rotas pasaba por un catálogo sano de juegos desinstalados.
enum EntradaDeCatalogo {
    /// Se pudo construir el juego.
    Juego(Box<ExternalGame>),
    /// Juego real que ya no está instalado. No es un fallo.
    Excluida,
    /// La entrada no cumple el contrato. Lleva la naturaleza, **sin** su contenido.
    Malformada(String),
}

/// Convierte una entrada de Amazon en un juego, diciendo qué pasó con ella.
///
/// `id` es el identificador que aporta el catálogo. En el formato objeto lo pone la clave
/// del mapa; en el array, el campo `id` o `app_name`. **Si no hay identificador utilizable
/// la entrada es malformada**: antes se generaba `amazon-` con la parte vacía, que producía
/// una identidad inventada y compartida por todas las entradas sin id.
fn amazon_entry(id: Option<&str>, game_data: &serde_json::Value) -> EntradaDeCatalogo {
    // Una entrada tiene que ser un objeto; un escalar, un array o `null` no lo son.
    if !game_data.is_object() {
        return EntradaDeCatalogo::Malformada("no es un objeto".to_string());
    }

    let Some(id) = id.filter(|s| !s.is_empty()) else {
        return EntradaDeCatalogo::Malformada("sin identificador".to_string());
    };

    // `json_str` ya descarta cadenas vacías: un `title` presente pero inservible es
    // malformado, no un juego sin nombre.
    let Some(title) = json_str(game_data, "title") else {
        return EntradaDeCatalogo::Malformada("sin título válido".to_string());
    };

    let install_path = json_str(game_data, "install_path").or_else(|| json_str(game_data, "path"));

    // Ausencia legítima (la carpeta ya no está) frente a ruta inaccesible.
    if let Some(p) = &install_path {
        match ruta_de_instalacion(p) {
            EstadoDeRuta::Presente => {}
            EstadoDeRuta::Ausente => {
                println!("[Heroic] Ignorado (carpeta no existe): {}", title);
                return EntradaDeCatalogo::Excluida;
            }
            EstadoDeRuta::Inaccesible(m) => return EntradaDeCatalogo::Malformada(m),
        }
    }

    println!("[Heroic] ✓ Amazon: {} (id: {})", title, id);

    // La identidad se calcula una sola vez: de ella salen la clave canónica y la
    // forma estructurada, así que no pueden discrepar.
    let identidad = super::profiles::identidad_de_juego_de_biblioteca(
        "heroic",
        None,
        Some(&format!("amazon-{}", id)),
        Some("amazon"),
    );
    // La clave se calcula **antes** de mover la identidad al campo:
    let clave_de_identidad = identidad.clave();
    EntradaDeCatalogo::Juego(Box::new(ExternalGame {
        name: title,
        appid: None,
        id_de_lanzador: Some(format!("amazon-{}", id)),
        identidad,
        juego_id: clave_de_identidad,
        origen_tienda: Some("amazon".to_string()),
        launcher: "heroic".to_string(),
        install_path,
        runner: Some(format!("amazon-{}", id)),
        cover_key: Some(id.to_string()),
        wine_prefix: None,
        exec: None,
        runtime_configurado: None,
    }))
}

/// Escanea juegos de Amazon instalados en Heroic.
///
/// Devuelve los juegos válidos **y** los fallos relevantes. Un fichero que falla no
/// interrumpe el escaneo de los demás: se acumula el motivo y se sigue.
///
/// Se conservan las tres rutas y los dos formatos (objeto y array) que ya se admitían.
fn scan_heroic_amazon_games(dir: &Path) -> (Vec<ExternalGame>, Vec<String>) {
    let mut games = Vec::new();
    let mut fallos: Vec<String> = Vec::new();

    let amazon_paths = [
        dir.join("nile_config/nile/installed.json"),
        dir.join("amazonStore/library.json"),
        dir.join("store/amazon/library.json"),
    ];

    for amazon_file in amazon_paths {
        let relativa = amazon_file
            .strip_prefix(dir)
            .unwrap_or(&amazon_file)
            .display()
            .to_string();

        let value = match leer_catalogo(&amazon_file) {
            // Ausencia legítima de un fichero opcional: no es un fallo ni degrada.
            LecturaDeCatalogo::Ausente => continue,
            LecturaDeCatalogo::Ilegible(m) => {
                fallos.push(format!(
                    "Amazon {} no se pudo leer: {}",
                    relativa, m
                ));
                continue;
            }
            LecturaDeCatalogo::Corrupto(m) => {
                fallos.push(format!("Amazon {} es JSON inválido: {}", relativa, m));
                continue;
            }
            LecturaDeCatalogo::Leido(v) => v,
        };

        println!("[Heroic] Buscando Amazon en: {:?}", amazon_file);

        // Puede ser un objeto (como installed.json de Epic) o un array
        if let Some(map) = value.as_object() {
            for (posicion, (id, game_data)) in map.iter().enumerate() {
                match amazon_entry(Some(id.as_str()), game_data) {
                    EntradaDeCatalogo::Juego(g) => games.push(*g),
                    // Juego real ya desinstalado: no es un fallo.
                    EntradaDeCatalogo::Excluida => {}
                    EntradaDeCatalogo::Malformada(naturaleza) => fallos.push(motivo_de_entrada(
                        "Amazon",
                        &relativa,
                        posicion,
                        &naturaleza,
                    )),
                }
            }
        } else if let Some(arr) = value.as_array() {
            for (posicion, game_data) in arr.iter().enumerate() {
                // El identificador puede venir en `id` o en `app_name`; si falta, la
                // entrada es malformada y **no** se inventa uno.
                let id = json_str(game_data, "id").or_else(|| json_str(game_data, "app_name"));
                match amazon_entry(id.as_deref(), game_data) {
                    EntradaDeCatalogo::Juego(g) => games.push(*g),
                    EntradaDeCatalogo::Excluida => {}
                    EntradaDeCatalogo::Malformada(naturaleza) => fallos.push(motivo_de_entrada(
                        "Amazon",
                        &relativa,
                        posicion,
                        &naturaleza,
                    )),
                }
            }
        } else {
            // El fichero existe y es JSON válido, pero su forma no es ninguna de las
            // admitidas: es una estructura incompatible, no un catálogo vacío.
            fallos.push(format!(
                "Amazon {} tiene una estructura incompatible: se esperaba un objeto o \
                 un array",
                relativa
            ));
        }
    }

    if games.is_empty() {
        println!("[Heroic] ⚠ No se encontraron juegos de Amazon");
    } else {
        println!("[Heroic] Total Amazon: {}", games.len());
    }

    (games, fallos)
}

/// Escanea juegos sideloaded en Heroic.
///
/// Devuelve los juegos válidos y los fallos relevantes, con la misma distinción que
/// Amazon: ausencia legítima, error de lectura, JSON corrupto, estructura incompatible y
/// entradas inválidas. Un fichero que falla no descarta los juegos ya leídos.
fn scan_heroic_sideload_games(dir: &Path) -> (Vec<ExternalGame>, Vec<String>) {
    let mut games = Vec::new();
    let mut fallos: Vec<String> = Vec::new();

    // Ruta relativa estable para los motivos: la del catálogo, sin el prefijo del usuario.
    let ruta_sideload = "sideload_apps/library.json";
    let sideload_file = dir.join(ruta_sideload);
    println!("[Heroic] Buscando sideloaded en: {:?}", sideload_file);

    let value = match leer_catalogo(&sideload_file) {
        // Fichero opcional ausente: no es un fallo ni degrada.
        LecturaDeCatalogo::Ausente => {
            println!("[Heroic] ⚠ sideload_apps/library.json no existe");
            return (games, fallos);
        }
        LecturaDeCatalogo::Ilegible(m) => {
            fallos.push(format!(
                "Sideload sideload_apps/library.json no se pudo leer: {}",
                m
            ));
            return (games, fallos);
        }
        LecturaDeCatalogo::Corrupto(m) => {
            fallos.push(format!(
                "Sideload sideload_apps/library.json es JSON inválido: {}",
                m
            ));
            return (games, fallos);
        }
        LecturaDeCatalogo::Leido(v) => v,
    };

    // La estructura es { "games": [...] }
    let Some(games_array) = value.get("games").and_then(|a| a.as_array()) else {
        fallos.push(
            "Sideload sideload_apps/library.json tiene una estructura incompatible: se \
             esperaba {\"games\": [...]}"
                .to_string(),
        );
        return (games, fallos);
    };

    for (posicion, game_data) in games_array.iter().enumerate() {
        // Una entrada tiene que ser un objeto con `app_name`. Un escalar, `null` o un
        // objeto vacío no son un juego: antes se convertían en uno con identidad vacía.
        if !game_data.is_object() {
            fallos.push(motivo_de_entrada(
                "Sideload",
                ruta_sideload,
                posicion,
                "no es un objeto",
            ));
            continue;
        }
        let Some(id) = json_str(game_data, "app_name") else {
            fallos.push(motivo_de_entrada(
                "Sideload",
                ruta_sideload,
                posicion,
                "sin identificador válido (app_name)",
            ));
            continue;
        };

        // Solo incluir juegos instalados.
        //
        // Campo ausente = se supone instalado (comportamiento documentado y conservado).
        // Un valor **malformado** (no booleano) no es evidencia de nada: antes se trataba
        // como «instalado» por el `unwrap_or(true)` y así una entrada rota entraba en la
        // biblioteca como si constara. Ahora se excluye y se informa.
        match game_data.get("is_installed").and_then(|v| v.as_bool()) {
            Some(true) => {}
            // Exclusión legítima: el usuario lo desinstaló.
            Some(false) => continue,
            None => {
                if game_data.get("is_installed").is_some() {
                    // Presente pero no booleano: se informa de la naturaleza, **sin** el valor.
                    fallos.push(motivo_de_entrada(
                        "Sideload",
                        ruta_sideload,
                        posicion,
                        "is_installed no booleano: se omite y no se afirma que esté instalada",
                    ));
                    continue;
                }
            }
        }

        // Fallback admitido: sin `title` se usa el `app_name`.
        let title = json_str(game_data, "title").unwrap_or_else(|| id.clone());
        let install_path = json_str(game_data, "folder_name");

        // Si la ruta es absoluta y ya no está, el juego se borró a mano: exclusión
        // legítima. Si existe o podría existir y no se puede comprobar, **no** es lo mismo.
        if let Some(p) = &install_path {
            if Path::new(p).is_absolute() {
                match ruta_de_instalacion(p) {
                    EstadoDeRuta::Presente => {}
                    EstadoDeRuta::Ausente => {
                        println!("[Heroic] Ignorado (carpeta no existe): {}", title);
                        continue;
                    }
                    EstadoDeRuta::Inaccesible(m) => {
                        fallos.push(motivo_de_entrada(
                            "Sideload",
                            ruta_sideload,
                            posicion,
                            &m,
                        ));
                        continue;
                    }
                }
            }
        }

        println!("[Heroic] ✓ Sideloaded: {} (id: {})", title, id);

        // La identidad se calcula una sola vez: de ella salen la clave canónica y la
        // forma estructurada, así que no pueden discrepar.
        let identidad = super::profiles::identidad_de_juego_de_biblioteca(
            "heroic",
            None,
            Some(&id),
            Some("sideload"),
        );
        // La clave se calcula **antes** de mover la identidad al campo:
        let clave_de_identidad = identidad.clave();
        games.push(ExternalGame {
            name: title,
            appid: None,
            id_de_lanzador: Some(id.clone()),
            identidad,
            juego_id: clave_de_identidad,
            // Sideload: lo añadió el usuario, no lo compró en ninguna tienda. Su id es el
            // `app_name` que él eligió, así que puede llamarse `epic-123` y colisionar con
            // el de la Epic Store. Este espacio lo separa.
            origen_tienda: Some("sideload".to_string()),
            launcher: "heroic".to_string(),
            install_path,
            runner: Some("sideloaded".to_string()),
            cover_key: Some(id),
            wine_prefix: None,
            exec: None,
            runtime_configurado: None,
        });
    }

    println!("[Heroic] Total Sideloaded: {}", games.len());
    (games, fallos)
}

/// Función principal para escanear todos los juegos de Heroic, con estado.
///
/// Cada tienda de Heroic (Epic, GOG, Amazon, Sideload) informa por separado; el estado
/// conjunto es el peor de ellos, porque un catálogo corrupto de una tienda puede ocultar
/// justo el juego que interesa identificar.
pub fn scan_heroic_games_con_estado() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    let Some(heroic_dir) = find_heroic_dir() else {
        let home = home_dir();
        println!("[Heroic] ✗ No se encontró la carpeta de Heroic");
        println!("[Heroic]   Buscado en:");
        println!("[Heroic]   - {}/.config/heroic", home.display());
        println!(
            "[Heroic]   - {}/.var/app/com.heroicgameslauncher.hgl/config/heroic",
            home.display()
        );
        return crate::cobertura::ResultadoDeEscaneo::ausente();
    };
    scan_heroic_en(&heroic_dir)
}

/// Escanea **un** directorio de Heroic, explícito.
///
/// Localizar el directorio es responsabilidad de `scan_heroic_games_con_estado`; el
/// escaneo en sí no depende de `$HOME`. Así se puede ejercitar el lector productivo
/// sobre una ruta temporal sin alterar la variable de entorno del proceso.
fn scan_heroic_en(heroic_dir: &Path) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    use crate::cobertura::{EstadoDeFuente, ResultadoDeEscaneo};
    let mut all_games = Vec::new();

    println!("[Heroic] ============================================");
    println!("[Heroic] Directorio encontrado: {:?}", heroic_dir);
    println!("[Heroic] ============================================");

    let fuente = heroic_dir.display().to_string();
    let (epic, estado_epic) = scan_heroic_epic_games_con_estado(heroic_dir);
    let (gog, fallo_gog) = scan_heroic_gog_games(heroic_dir);
    let (amazon, fallos_amazon) = scan_heroic_amazon_games(heroic_dir);
    let (sideload, fallos_sideload) = scan_heroic_sideload_games(heroic_dir);
    all_games.extend(epic);
    all_games.extend(gog);
    all_games.extend(amazon);
    all_games.extend(sideload);

    println!("[Heroic] ============================================");
    println!("[Heroic] Total juegos de Heroic: {}", all_games.len());
    println!("[Heroic] ============================================");

    // El estado de Heroic es el peor de sus tiendas: Epic puede estar corrupta y GOG no.
    let mut fallos: Vec<String> = Vec::new();
    match estado_epic {
        EstadoDeFuente::Parcial { motivo } | EstadoDeFuente::NoDisponible { motivo } => {
            fallos.push(motivo)
        }
        _ => {}
    }
    if let Some(m) = fallo_gog {
        fallos.push(format!("GOG installed.json ilegible: {}", m));
    }
    // Amazon y Sideload solo informan cuando de verdad no se pudo leer o entender algo:
    // un fichero opcional ausente o un catálogo válido vacío no producen motivo.
    fallos.extend(fallos_amazon);
    fallos.extend(fallos_sideload);

    if fallos.is_empty() {
        ResultadoDeEscaneo::completa(all_games, vec![fuente])
    } else {
        ResultadoDeEscaneo::parcial(all_games, vec![fuente], fallos.join("; "))
    }
}

/// Adaptador de la API anterior: solo los juegos.
pub fn scan_heroic_games() -> Vec<ExternalGame> {
    scan_heroic_games_con_estado().juegos
}

// ==================== HERONITE ====================

/// Entradas de `library.json`, con la clave con la que Heronite las indexa.
///
/// El formato ha cambiado entre versiones: las nuevas guardan un objeto
/// `{"games": {"<clave>": {...}}}` y las antiguas un array
/// `{"games": [{...}]}`, donde la clave es el `appName` del propio juego. Sin
/// soportar los dos, el `is_installed` de las entradas del array nunca se leía
/// y los juegos desinstalados seguían apareciendo.
fn heronite_entries(games: serde_json::Value) -> Vec<(String, serde_json::Value)> {
    match games {
        serde_json::Value::Object(map) => map.into_iter().collect(),
        serde_json::Value::Array(list) => list
            .into_iter()
            .map(|entry| {
                let key = entry
                    .get("appName")
                    .or_else(|| entry.get("app_name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                (key, entry)
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[derive(Deserialize, Debug)]
struct HeroniteGame {
    title: String,
    // Puede venir como string o como número según la versión. Las fuentes de
    // Heronite lo escriben en snake_case (`steam_app_id`, como `GameInfo`);
    // `local_library` y el JSON de Heroic usan camelCase.
    #[serde(rename = "steam_app_id", alias = "steamAppId", default)]
    steam_app_id: Option<serde_json::Value>,
    #[serde(default)]
    runner: Option<String>,
    /// Identificador interno del juego en Heronite (`5WzVLqXjCNJWsvmPCz4M4N`).
    /// Es el nombre que usan sus archivos de arte.
    // Ojo: `sideload_apps/library.json` y las cachés escriben `app_name`
    // (snake_case, el nombre de `GameInfo`); `local_library` usa `appName`.
    // Leyendo solo `appName` el valor salía siempre `None` y la clave de
    // carátula quedaba vacía.
    #[serde(rename = "app_name", alias = "appName", default)]
    app_name: Option<String>,
    /// Heronite no borra la entrada al desinstalar: la marca `false` para
    /// conservar horas y estado. Sin leerlo aparecen juegos ya desinstalados.
    #[serde(rename = "is_installed", default)]
    is_installed: Option<bool>,
    /// Carpeta donde está instalado. Heronite solo la comprueba para las
    /// tiendas (Epic/GOG/Amazon); si el usuario borró el juego por fuera, el
    /// JSON sigue diciendo `is_installed: true` y sin este `stat` el juego
    /// aparece como instalado.
    #[serde(default)]
    install: Option<serde_json::Value>,
    #[serde(rename = "folder_name", default)]
    folder_name: Option<String>,
    /// Ejecutable **original** que declara la instalación (`install.executable`).
    ///
    /// Solo aparece en `sideload_apps/library.json`. Cuando el usuario cambia el ejecutable
    /// desde la interfaz de Heronite, el valor nuevo va a `remappedExecutable` de
    /// `local_library/library.json` y **este no se toca**: por eso el remapeado tiene
    /// precedencia, y por eso se lee aparte en vez de dejarse pisar.
    #[serde(rename = "remappedExecutable", default)]
    remapped_executable: Option<String>,
}

impl HeroniteGame {
    /// La carpeta de instalación que guarda el launcher, si la hay.
    fn install_folder(&self) -> Option<&str> {
        let field = |key: &str| {
            self.install
                .as_ref()
                .and_then(|i| i.get(key))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|p| !p.is_empty())
        };
        // `install_path` es lo que guardan las tiendas; los juegos añadidos a
        // mano solo tienen el ejecutable, y su carpeta es la de al lado.
        field("install_path")
            .or_else(|| {
                self.folder_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
            })
            .or_else(|| field("executable"))
    }

    /// El ejecutable concreto que lanza Heronite, si lo hay.
    ///
    /// Hace falta aparte de [`Self::install_folder`]: en `sideload_apps` el
    /// `install_path` es la carpeta (`/home/jugador/Descargas`), así que solo el
    /// ejecutable dice que el "juego" es en realidad `EAappInstaller.exe`.
    fn executable(&self) -> Option<&str> {
        self.install
            .as_ref()
            .and_then(|i| i.get("executable"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|p| !p.is_empty())
    }

    /// El ejecutable que Heronite lanzará **de verdad**.
    ///
    /// Precedencia: `remappedExecutable` manda sobre `install.executable`. No es una
    /// preferencia de estilo, es lo que hace el lanzador: el usuario cambia el ejecutable
    /// desde su interfaz, Heronite guarda la elección en `remappedExecutable`
    /// (`local_library/library.json`) y deja intacto el original de la instalación
    /// (`sideload_apps/library.json`, `install.executable`). Lanzar el original cuando hay
    /// remapeo sería ejecutar otra cosa que la que el usuario eligió.
    ///
    /// Los dos se conservan por separado: el original sigue diciendo de qué instalación
    /// viene el juego, y se usa para deducir la carpeta cuando `folder_name` no ayuda.
    fn ejecutable_efectivo(&self) -> Option<&str> {
        self.remapped_executable
            .as_deref()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .or_else(|| self.executable())
    }

    /// Carpeta de instalación declarada, con el ejecutable ya resuelto como respaldo.
    fn carpeta_de_instalacion(&self) -> Option<String> {
        if let Some(f) = self
            .folder_name
            .as_deref()
            .map(str::trim)
            .filter(|f| !f.is_empty())
        {
            return Some(f.to_string());
        }
        // `install_path` de las tiendas, si lo hay.
        if let Some(i) = self.install_folder() {
            return Some(i.to_string());
        }
        // Último recurso: la carpeta que contiene el ejecutable.
        self.ejecutable_efectivo()
            .and_then(crate::evidencia_proceso::ruta_padre)
    }
}

fn parse_app_id(v: &Option<serde_json::Value>) -> Option<u32> {
    match v.as_ref()? {
        serde_json::Value::String(s) => s.trim().parse::<u32>().ok(),
        serde_json::Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        _ => None,
    }
}

/// Juegos que el usuario quitó de la Colección de Heronite: se guardan en
/// `local_library/launcher-imports.json` como `removed: {"<launcher>": [...]}`
/// (y los de las tiendas de clientes en `local_library/clients.json`).
/// Heronite los deja fuera de su biblioteca, así que aquí también.
/// `true` si la ruta que guarda Heronite sigue en el disco.
///
/// Para un ejecutable vale con que exista el archivo; para una carpeta, con
/// que exista el directorio. Las rutas con `~` se expanden antes de mirar.
fn install_target_exists(raw: &str) -> bool {
    let expanded = if let Some(rest) = raw.strip_prefix("~/") {
        home_dir().join(rest)
    } else {
        PathBuf::from(raw)
    };
    expanded.exists()
}

/// Runners de tienda: los que Heronite sincroniza desde un cliente externo
/// (`legendary` = Epic, `gog`, `nile` = Amazon). Solo para ellos tiene sentido
/// mirar si la carpeta de instalación desapareció.
fn is_store_runner(runner: Option<&str>) -> bool {
    matches!(runner, Some("legendary" | "gog" | "nile" | "zoom"))
}

/// Nombres de ejecutable que son instaladores o clientes de tienda, no juegos.
///
/// Un juego añadido a mano puede apuntar a cualquier cosa, y a veces se añade el
/// instalador del launcher (`EAappInstaller.exe`) en vez de un juego. Se comparan
/// en minúsculas y sin ruta: solo el nombre del archivo.
const NO_ES_UN_JUEGO: &[&str] = &[
    // Clientes de tienda
    "eaapp.exe",
    "eadesktop.exe",
    "origin.exe",
    "steam.exe",
    "steam.sh",
    "steam",
    "epicgameslauncher.exe",
    "galaxyclient.exe",
    "battle.net.exe",
    "ubisoftconnect.exe",
    "socialclubhelper.exe",
    "lutris",
    "heroic",
    "bottles",
    "faugus-launcher",
    // Instaladores (terminan en `installer.exe` o son el conocido de EA)
    "eaappinstaller.exe",
    "eadesktopinstaller.exe",
    "origininstaller.exe",
    "epicgameslauncherinstaller.exe",
    "battle.net-setup.exe",
    "ubisoftconnectinstaller.exe",
];

/// `true` si el ejecutable del juego es en realidad un launcher o un instalador.
///
/// Heronite no lo filtra (los muestra en su Colección), pero en Thoriapp un
/// "juego" que abre el instalador de EA no sirve: no se le puede aplicar un
/// perfil ni lanzarlo.
fn is_not_a_game_executable(raw: &str) -> bool {
    let path = Path::new(raw.trim());
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let name = name.to_lowercase();

    NO_ES_UN_JUEGO.contains(&name.as_str())
        // Un instalador cualquiera (`*installer.exe`, `*setup.exe`).
        || (name.ends_with(".exe") && (name.contains("installer") || name.ends_with("setup.exe")))
}

/// `dir` es la carpeta `local_library` de Heronite.
fn heronite_removed_apps(local_library: &Path) -> HashSet<String> {
    let mut removed = HashSet::new();
    for file in ["launcher-imports.json", "clients.json"] {
        let Ok(text) = fs::read_to_string(local_library.join(file)) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let Some(groups) = json.get("removed").and_then(|r| r.as_object()) else {
            continue;
        };
        for apps in groups.values() {
            for app in apps.as_array().into_iter().flatten() {
                if let Some(name) = app.as_str() {
                    removed.insert(name.to_string());
                }
            }
        }
    }
    removed
}

/// Juegos que Heronite tiene en `library.json` pero marcados como
/// desinstalados. Se guardan para poder avisar al usuario en vez de que
/// sospechen que la app les ha perdido juegos.
static HERONITE_DESINSTALADOS: AtomicUsize = AtomicUsize::new(0);

/// Cuántos juegos de Heronite se descartaron por estar desinstalados en el
/// último escaneo.
pub fn heronite_desinstalados() -> usize {
    HERONITE_DESINSTALADOS.load(Ordering::Relaxed)
}

/// Convierte una entrada de `library.json` en un juego, o `None` si no debe
/// listarse.
///
/// Heronite no borra la entrada al desinstalar: la deja en `library.json` con
/// `is_installed: false` para conservar horas y estado. Sin este filtro la
/// biblioteca mostraba juegos ya desinstalados (o que nunca estuvieron
/// instalados) como si se pudieran lanzar.
#[cfg(test)]
mod pruebas_lutris_yml {
    use super::*;

    /// Escribe un `.yml` temporal. Se usa `std::env::temp_dir()` como el resto de pruebas
    /// del fichero, para no añadir una dependencia solo por esto.
    struct Temporal(std::path::PathBuf);

    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn escribir(nombre: &str, contenido: &str) -> Temporal {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let ruta = std::env::temp_dir().join(format!(
            "thoriapp-yml-{}-{}-{}.yml",
            std::process::id(),
            n,
            nombre
        ));
        std::fs::write(&ruta, contenido).expect("escribir el yml");
        Temporal(ruta)
    }

    /// Bloque F: el respaldo de la biblioteca de la tienda empareja por **id exacto**.
    ///
    /// El caso real es Tattoo Tycoon: la carpeta existe y el ejecutable está en disco, pero el
    /// registro de instalación trae `install.executable` a `None` durante la lectura. La
    /// biblioteca sí lo guarda y se busca por `app_name`, nunca por título.
    #[test]
    fn ejecutable_de_la_biblioteca_por_id_exacto() {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-heroic-bib-{}-{}",
            std::process::id(),
            std::sync::atomic::AtomicUsize::new(0).fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ));
        std::fs::create_dir_all(base.join("store_cache")).expect("crear store_cache");
        std::fs::write(
            base.join("store_cache/legendary_library.json"),
            r#"{"library":[
                {"app_name":"epic-a","executable":"Juego A.exe"},
                {"app_name":"epic-b","executable":"Juego B.exe"}
            ]}"#,
        )
        .expect("escribir biblioteca");

        // Acierta por el id exacto, no por parecido de nombre.
        assert_eq!(
            super::ejecutable_en_biblioteca_de_la_tienda(&base, "epic-b").as_deref(),
            Some("Juego B.exe")
        );
        // Un id que no está no se inventa.
        assert_eq!(
            super::ejecutable_en_biblioteca_de_la_tienda(&base, "epic-c"),
            None
        );
        // Un título no es un id: `Juego B.exe` no empareja con nada.
        assert_eq!(
            super::ejecutable_en_biblioteca_de_la_tienda(&base, "Juego B.exe"),
            None
        );
        // Sin la biblioteca no revienta: simplemente no hay respaldo.
        assert_eq!(
            super::ejecutable_en_biblioteca_de_la_tienda(&base.join("no-existe"), "epic-a"),
            None
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// **Bloque F, de extremo a extremo**: el ejecutable que sale del `legendary_library.json`
    /// tiene que llegar al catálogo que usa el observador, no quedarse en el adaptador.
    ///
    /// El caso real es Tattoo Tycoon: `install.executable` viene vacío, la carpeta y el `.exe`
    /// existen en disco, y sin este respaldo el juego se quedaba sin ejecutable y el observador
    /// no podía reconocer su proceso.
    #[test]
    fn el_ejecutable_de_la_biblioteca_llega_al_catalogo_del_observador() {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-heroic-pipeline-{}-{}",
            std::process::id(),
            std::sync::atomic::AtomicUsize::new(0).fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ));
        let instalacion = base.join("Games/TattooTycoon");
        std::fs::create_dir_all(&instalacion).expect("crear instalación");
        std::fs::write(instalacion.join("Tattoo Tycoon.exe"), b"")
            .expect("crear ejecutable");
        std::fs::create_dir_all(base.join("legendaryConfig/legendary")).expect("leg. config");
        std::fs::create_dir_all(base.join("store_cache")).expect("store_cache");

        // `installed.json` sin `install.executable`: hay que resolverlo por la biblioteca.
        std::fs::write(
            base.join("legendaryConfig/legendary/installed.json"),
            format!(
                r#"{{"epic-tattoo":{{"title":"Tattoo Tycoon","install":{{"install_path":"{}"}}}}}}"#,
                instalacion.display()
            ),
        )
        .expect("escribir installed.json");
        std::fs::write(
            base.join("store_cache/legendary_library.json"),
            r#"{"library":[{"app_name":"epic-tattoo","executable":"Tattoo Tycoon.exe"}]}"#,
        )
        .expect("escribir biblioteca");

        // 1) El adaptador de Heroic resuelve el ejecutable contra `install_path`.
        let juegos = super::scan_heroic_epic_games(&base);
        let juego = juegos
            .iter()
            .find(|j| j.id_de_lanzador.as_deref() == Some("epic-epic-tattoo"))
            .expect("el juego tiene que aparecer");
        let esperado = instalacion.join("Tattoo Tycoon.exe");
        assert_eq!(
            juego.exec.as_deref(),
            Some(esperado.to_string_lossy().as_ref()),
            "el ejecutable de la biblioteca se resuelve contra la instalación"
        );

        // 2) Ese mismo ejecutable llega al catálogo del observador. Se construye la entrada
        //    igual que `catalogo_lanzadores` a partir del `ExternalGame` ya resuelto.
        let entrada = crate::evidencia_proceso::EntradaDeCatalogo {
            id_plataforma: juego.id_de_lanzador.clone(),
            plataforma: Some("epic".to_string()),
            launcher: juego.launcher.clone(),
            runner: juego.runner.clone(),
            titulo: juego.name.clone(),
            install_dir: juego.install_path.clone(),
            wine_prefix: juego.wine_prefix.clone(),
            exec: juego.exec.clone(),
            runtime_configurado: juego.runtime_configurado.clone(),
        };
        assert_eq!(
            entrada.exec.as_deref(),
            Some(esperado.to_string_lossy().as_ref()),
            "el catálogo recibe el ejecutable resuelto, no el vacío"
        );

        // 3) El índice que usa el observador la reconoce: el eslabón de extremo a extremo.
        //    Se pregunta por la vía pública (`admite`), que es la que usa la detección real.
        let indice = crate::proceso_linux::IndiceDelCatalogo::de_catalogo(&[entrada]);
        let prueba = crate::proceso_linux::PruebaDeProceso {
            comm: Some("Tattoo Tycoon.exe".to_string()),
            exe: Some(esperado.to_string_lossy().to_string()),
            argumentos: Vec::new(),
            cwd: Some(instalacion.to_string_lossy().to_string()),
            wine_prefix: None,
        };
        assert!(
            indice.admite(&prueba).is_some(),
            "el observador reconoce el ejecutable del juego"
        );

                let _ = std::fs::remove_dir_all(&base);
    }

    /// Caso real de CachyOS: `directory` vacío en `pga.db`, pero el `.yml` guarda el `exe`.
    #[test]
    fn lee_el_exe_el_prefijo_y_el_directorio_de_trabajo() {
        let f = escribir(
            "exe_prefijo",
            "game:\n  exe: /home/jugador/Games/Eslabong/eslabong.exe\n  prefix: /home/jugador/Games/Heronite/Prefixes/eslabong\n  working_dir: /home/jugador/Games/Eslabong\n  args: ''\n",
        );
        let c = leer_config_de_lutris(&f.0).expect("se lee");
        assert_eq!(
            c.exe.as_deref(),
            Some("/home/jugador/Games/Eslabong/eslabong.exe")
        );
        assert_eq!(
            c.prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/eslabong")
        );
        assert_eq!(c.working_dir.as_deref(), Some("/home/jugador/Games/Eslabong"));
        assert_eq!(c.directory, None, "no estaba en el fichero");
    }

    /// Los `args` no se usan nunca: la app no ejecuta nada que lea de aquí.
    #[test]
    fn los_argumentos_no_se_leen() {
        let f = escribir(
            "args",
            "game:\n  exe: /games/a.exe\n  args: -windowed -dx11\n",
        );
        let c = leer_config_de_lutris(&f.0).expect("se lee");
        assert!(c.exe.is_some());
        assert!(
            !format!("{c:?}").contains("-windowed"),
            "los argumentos de lanzamiento no deben recuperarse"
        );
    }

    /// No se confunde un `exe:` de otra sección con el del juego.
    #[test]
    fn no_confunde_claves_de_otras_secciones() {
        let f = escribir(
            "secciones",
            "game:\n  exe: /games/real.exe\ncustom:\n  exe: /otro/falso.exe\n",
        );
        let c = leer_config_de_lutris(&f.0).expect("se lee");
        assert_eq!(
            c.exe.as_deref(),
            Some("/games/real.exe"),
            "manda el de la sección game:"
        );
    }

    /// Formato antiguo: claves en la raíz, sin sección `game:`.
    #[test]
    fn acepta_el_formato_sin_seccion_game() {
        let f = escribir("raiz", "exe: /juegos/viejo.exe\nprefix: /prefijos/viejo\n");
        let c = leer_config_de_lutris(&f.0).expect("se lee");
        assert_eq!(c.exe.as_deref(), Some("/juegos/viejo.exe"));
        assert_eq!(c.prefix.as_deref(), Some("/prefijos/viejo"));
    }

    /// Comillas y comentarios al final.
    #[test]
    fn limpia_comillas_y_comentarios() {
        let f = escribir(
            "comillas",
            "game:\n  exe: \"/games/con espacios/a.exe\"\n  prefix: /p # comentario\n  directory: /games/instalado\n",
        );
        let c = leer_config_de_lutris(&f.0).expect("se lee");
        assert_eq!(c.exe.as_deref(), Some("/games/con espacios/a.exe"));
        assert_eq!(c.prefix.as_deref(), Some("/p"));
        assert_eq!(c.directory.as_deref(), Some("/games/instalado"));
    }

    /// Un `.yml` sin datos útiles no inventa nada.
    #[test]
    fn un_fichero_sin_datos_no_devuelve_nada() {
        let f = escribir("vacio", "game:\n  args: ''\n");
        assert_eq!(leer_config_de_lutris(&f.0), None);
    }
}

#[cfg(test)]
fn heronite_game_from_entry(
    key: &str,
    raw: serde_json::Value,
) -> Result<Option<ExternalGame>, String> {
    heronite_game_con_config(key, raw, &HashSet::new(), None)
}

/// Entrada que **debe** producir un juego. Falla el test si se excluye o si es inválida.
///
/// [F19.4] Con `Result<Option<…>>` un `Option` ya no distingue «excluida» de «rota», así que
/// las pruebas que afirman sobre un juego lo piden explícitamente por aquí.
#[cfg(test)]
fn heronite_entrada_valida(key: &str, raw: serde_json::Value) -> ExternalGame {
    match heronite_game_from_entry(key, raw) {
        Ok(Some(juego)) => juego,
        Ok(None) => panic!("la entrada '{}' se excluyó, y debía listarse", key),
        Err(e) => panic!("la entrada '{}' no se pudo interpretar: {}", key, e),
    }
}

/// ¿La entrada se **excluyó** legítimamente? Falla el test si además está rota.
///
/// Es el predicado de los filtros (desinstalado, carpeta ausente, instalador, retirado):
/// probar solo `is_none` sobre el `Result` aceptaría una entrada corrupta como exclusión.
#[cfg(test)]
fn heronite_se_excluye(key: &str, raw: serde_json::Value) -> bool {
    match heronite_game_from_entry(key, raw) {
        Ok(Some(_)) => false,
        Ok(None) => true,
        Err(e) => panic!("la entrada '{}' se esperaba excluida y está rota: {}", key, e),
    }
}

/// Igual, con la `GamesConfig` de **esa** entrada.
///
/// La configuración se lee fuera y se pasa ya resuelta: así no hay forma de que una entrada
/// acabe con la configuración de otra, que es el riesgo de buscar "el JSON que tenga prefijo".
///
/// [F19.4] Distingue tres salidas que antes eran el mismo `None`:
///
/// - `Ok(Some(juego))`: entrada válida.
/// - `Ok(None)`: exclusión legítima (desinstalado, carpeta ausente, instalador, retirado).
/// - `Err(motivo)`: entrada **no interpretable**; degrada la cobertura.
///
/// Confundir la tercera con la segunda presentaba un catálogo roto como un catálogo sano.
fn heronite_game_con_config(
    key: &str,
    raw: serde_json::Value,
    removed: &HashSet<String>,
    config: Option<&ConfigDelJuego>,
) -> Result<Option<ExternalGame>, String> {
    let game: HeroniteGame = match serde_json::from_value(raw) {
        Ok(g) => g,
        Err(e) => {
            println!("[Heronite] Ignorada entrada '{}': {}", key, e);
            return Err(format!("entrada '{}' no interpretable: {}", key, e));
        }
    };

    if game.is_installed == Some(false) {
        println!(
            "[Heronite] - {} descartado: is_installed = false",
            game.title
        );
        HERONITE_DESINSTALADOS.fetch_add(1, Ordering::Relaxed);
        return Ok(None);
    }

    // Heronite solo comprueba que la carpeta siga existiendo en las tiendas
    // (Epic, GOG, Amazon). Un juego borrado por fuera —desde Steam o a mano—
    // conserva `is_installed: true` en su JSON; el disco es la verdad.
    if let (Some(folder), true) = (game.install_folder(), game.is_installed == Some(true)) {
        if is_store_runner(game.runner.as_deref()) && !install_target_exists(folder) {
            println!(
                "[Heronite] - {} descartado: su carpeta ya no existe ({})",
                game.title, folder
            );
            HERONITE_DESINSTALADOS.fetch_add(1, Ordering::Relaxed);
            return Ok(None);
        }
    }

    // Un instalador o el propio cliente de la tienda no es un juego: no se
    // puede lanzar ni tiene perfiles. Heronite sí los lista; aquí no aportan.
    let ejecutable = game.ejecutable_efectivo().or_else(|| game.install_folder());
    if ejecutable.is_some_and(is_not_a_game_executable) {
        println!(
            "[Heronite] - {} descartado: su ejecutable es un instalador o un launcher",
            game.title
        );
        HERONITE_DESINSTALADOS.fetch_add(1, Ordering::Relaxed);
        return Ok(None);
    }

    // El usuario lo quitó de la Colección de Heronite: tampoco aquí.
    let app_name = game.app_name.as_deref().unwrap_or(key);
    if removed.contains(app_name) || removed.contains(key) {
        println!(
            "[Heronite] - {} descartado: quitado de la Colección",
            game.title
        );
        HERONITE_DESINSTALADOS.fetch_add(1, Ordering::Relaxed);
        return Ok(None);
    }

    let appid = parse_app_id(&game.steam_app_id);

    // Se calculan **antes** de mover campos del struct. El prefijo lo configura Heronite; el
    // proceso declarará `…/pfx`, y emparejarlos es cosa de `normalizar_prefijo`.
    let carpeta = game.carpeta_de_instalacion();
    let ejecutable = game.ejecutable_efectivo().map(str::to_string);
    let prefijo = config.and_then(|c| c.wine_prefix.clone());

    println!(
        "[Heronite] ✓ {} (AppID: {:?}, prefijo: {:?}, exec: {:?})",
        game.title, appid, prefijo, ejecutable
    );

    // La identidad se calcula una sola vez: de ella salen la clave canónica y la
    // forma estructurada, así que no pueden discrepar.
    let identidad = super::profiles::identidad_de_juego_de_biblioteca(
        "heronite",
        None,
        Some(key),
        None,
    );
    // La clave se calcula **antes** de mover la identidad al campo:
    let clave_de_identidad = identidad.clave();
    Ok(Some(ExternalGame {
        name: game.title.clone(),
        appid,
        // La clave del `library.json` es lo único estable de Heronite. Su `appName` puede
        // cambiar; la clave no.
        id_de_lanzador: Some(key.to_string()),
        identidad,
        juego_id: clave_de_identidad,
        // Heronite no agrupa tiendas: la clave de su `library.json` es única.
        origen_tienda: None,
        launcher: "heronite".to_string(),
        // La carpeta de instalación, no los argumentos de lanzamiento: `launcher_args` es la
        // línea con la que Heronite arranca el juego y no dice dónde está instalado.
        install_path: carpeta,
        // `runner` de Heronite (`sideload`, `legendary`…) dice **quién lo gestiona**, no con
        // qué se ejecuta. El runtime de verdad es el de `GamesConfig`.
        runner: game.runner,
        // Se envían varias candidatas separadas por `|`: el `appName`
        // interno, la clave del library.json y el título (Heronite también
        // nombra el arte por título en algunos casos).
        cover_key: Some(
            [
                game.app_name.as_deref(),
                Some(key),
                Some(game.title.as_str()),
            ]
            .into_iter()
            .flatten()
            .filter(|k| !k.trim().is_empty())
            .collect::<Vec<_>>()
            .join("|"),
        ),
        // El prefijo y el ejecutable **no** están en la biblioteca: están en
        // `GamesConfig/<appName>.json`, que hasta ahora no se leía. Por eso las ocho entradas
        // de Heronite salían con `wine_prefix` y `exec` a `null` y eslabong no correlacionaba.
        wine_prefix: prefijo,
        // El ejecutable que el lanzador ejecutará de verdad (remapeado si lo hay).
        exec: ejecutable,
        runtime_configurado: config.and_then(|c| c.runtime_name.clone()),
    }))
}

/// Juegos que Heronite muestra en su Colección, leyendo las **fuentes reales**.
///
/// `local_library/library.json` NO es la biblioteca: es un fichero de
/// metadatos (título, runner, appName, argumentos) que ni siquiera tiene
/// `is_installed`. Los juegos están en:
///
/// - `sideload_apps/library.json`    → juegos locales/importados (Steam, Lutris…)
/// - `store_cache/legendary_library.json` → Epic
/// - `store_cache/gog_library.json`       → GOG
/// - `store_cache/nile_library.json`      → Amazon
///
/// Es el mismo conjunto que arma `Library::load` en Heronite. Leer solo
/// `local_library/library.json` mostraba entradas fantasma: juegos borrados
/// cuya metadata sobrevivía (Fortnite, NBA 2K21, AION 2…).
/// Un catálogo de Heronite **presente** en disco, y si su metadata se pudo consultar.
///
/// [F19.4] `heronite_library_files` filtraba con `is_file()`, que devuelve `false` tanto
/// cuando el catálogo no existe (legítimo) como cuando existe y no se puede consultar
/// (`PermissionDenied`, tipo incorrecto, error de E/S). Los dos casos acababan idénticos y un
/// catálogo ilegible se presentaba como «no hay juegos».
#[derive(Debug, Clone, PartialEq, Eq)]
struct CatalogoDeHeronite {
    ruta: PathBuf,
    /// Motivo por el que no se puede abrir. `None` = archivo regular, listo para leer.
    motivo_de_metadata: Option<String>,
}

/// Los catálogos de Heronite que **existen**, en el orden de siempre.
///
/// Un catálogo ausente no entra: no haber creado `store_cache/gog_library.json` es una
/// instalación sin juegos de GOG, no un fallo. Uno presente pero inaccesible o de tipo
/// incorrecto **sí** entra, con su motivo, para que el estado lo declare.
///
/// La metadata no se confunde con la lectura: aquí solo se decide **qué** se intenta abrir.
/// Un archivo regular puede fallar luego al leerlo, y eso lo informa
/// [`heronite_store_entries_con_estado`].
/// ¿El identificador de una entrada sirve como **un único** componente de ruta?
///
/// [F19.4 r1] El identificador se usa para componer `GamesConfig/<id>.json`. Aceptarlo
/// «limpiándolo» sería inventar una identidad que Heronite no tiene, así que solo se acepta
/// lo que ya es un nombre de archivo simple:
///
/// - no vacío ni solo espacios;
/// - sin `/` (separador de ruta) ni `NUL` (trunca el nombre en la capa del sistema);
/// - distinto de `.` y `..` (navegación a la carpeta superior).
///
/// Un identificador **absoluto** queda rechazado por el mismo motivo que cualquier otro con
/// `/`: al unirse a `GamesConfig` dejaría de apuntar dentro de esa carpeta.
fn es_identificador_de_games_config(id: &str) -> bool {
    !id.trim().is_empty() && id != "." && id != ".." && !id.contains('/') && !id.contains('\0')
}

fn heronite_library_files(data_dir: &Path) -> Vec<CatalogoDeHeronite> {
    [
        "sideload_apps/library.json",
        "store_cache/legendary_library.json",
        "store_cache/gog_library.json",
        "store_cache/nile_library.json",
    ]
    .iter()
    .map(|rel| data_dir.join(rel))
    .filter_map(|ruta| match fs::metadata(&ruta) {
        Ok(m) if m.is_file() => Some(CatalogoDeHeronite {
            ruta,
            motivo_de_metadata: None,
        }),
        Ok(_) => {
            // Un directorio, un FIFO o un dispositivo no se abren: leer un FIFO puede
            // bloquear el escaneo indefinidamente.
            println!("[Heronite] ⚠ {} no es un archivo regular", ruta.display());
            let motivo = format!("{} no es un archivo regular", ruta.display());
            Some(CatalogoDeHeronite {
                ruta,
                motivo_de_metadata: Some(motivo),
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("[Heronite] - {} no existe (opcional)", ruta.display());
            None
        }
        Err(e) => {
            println!("[Heronite] ⚠ {} no consultable: {}", ruta.display(), e);
            let motivo = format!("{} inaccesible: {}", ruta.display(), e);
            Some(CatalogoDeHeronite {
                ruta,
                motivo_de_metadata: Some(motivo),
            })
        }
    })
    .collect()
}

/// Lee una fuente y devuelve sus entradas, aceptando objeto (`games`) y array
/// (`library` / `games`), que es como escriben las distintas versiones.
///
/// Adaptador: la lectura es la misma que la de la versión con estado.
///
/// Solo lo usan las pruebas; la ruta productiva es la variante con estado.
#[cfg(test)]
fn heronite_store_entries(path: &Path) -> Vec<(String, serde_json::Value)> {
    heronite_store_entries_con_estado(path).0
}

/// Igual que [`heronite_store_entries`], informando de lo que no se pudo leer.
///
/// Antes, un catálogo ilegible o con JSON inválido devolvía una lista vacía sin más: el
/// juego desaparecía de la vista sin dejar constancia. [F19.4] Además, un documento con
/// estructura desconocida (sin la clave `games`/`library`, o con un contenido que no es
/// objeto ni array) se trataba como catálogo vacío; `gog_store/installed.json` y Epic ya lo
/// consideraban ilegible, y aquí se aplica el mismo criterio.
fn heronite_store_entries_con_estado(
    path: &Path,
) -> (Vec<(String, serde_json::Value)>, Option<String>) {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            println!("[Heronite] ⚠ No se pudo leer {}: {}", path.display(), e);
            return (Vec::new(), Some(format!("{} ilegible: {}", path.display(), e)));
        }
    };
    let json: serde_json::Value = match serde_json::from_str(&text) {
        Ok(j) => j,
        Err(e) => {
            println!("[Heronite] ⚠ JSON inválido en {}: {}", path.display(), e);
            return (
                Vec::new(),
                Some(format!("{} con JSON inválido: {}", path.display(), e)),
            );
        }
    };
    // Precedencia de siempre: `games` antes que `library`.
    let Some(pool) = json.get("games").or_else(|| json.get("library")) else {
        return (
            Vec::new(),
            Some(format!(
                "{} sin clave games/library: estructura no reconocida",
                path.display()
            )),
        );
    };
    // `null`, un escalar o cualquier otro tipo no soportado no es un catálogo vacío.
    if !pool.is_object() && !pool.is_array() {
        return (
            Vec::new(),
            Some(format!(
                "{} con contenido no soportado en games/library",
                path.display()
            )),
        );
    }
    (heronite_entries(pool.clone()), None)
}

/// Directorio de datos de Heronite **soporte acreditado**: solo la instalación nativa.
///
/// [F19.4] El Flatpak no es soporte acreditado ni requisito: no se descubre su ruta.
fn heronite_data_dir() -> PathBuf {
    home_dir().join(".local/share/heronite")
}

/// Única ruta productiva del escáner de Heronite, con el directorio ya resuelto.
///
/// [F19.4] Concentra la comprobación del directorio **y** el escaneo. Las dos entradas
/// públicas llaman aquí, así que no hay dos recorridos ni una segunda comprobación que
/// pueda discrepar de la primera. Al no depender de `$HOME`, se puede ejercitar sobre una
/// ruta temporal sin tocar la variable global del proceso.
///
/// La metadata del directorio se mira **antes** de leer nada, y distingue tres cosas que
/// antes eran dos:
///
/// - `NotFound`: Heronite no está instalado. `Ausente`.
/// - Error de acceso (p. ej. `PermissionDenied`) o tipo incorrecto: la fuente existe y no se
///   pudo consultar. `NoDisponible`, **nunca** `Ausente`: no poder mirar no es no tener.
/// - Directorio válido: se escanea.
fn heronite_scan_en(data_dir: &Path) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    use crate::cobertura::ResultadoDeEscaneo;

    let fuente = data_dir.display().to_string();
    match fs::metadata(data_dir) {
        Ok(m) if m.is_dir() => {}
        Ok(_) => {
            println!("[Heronite] ✗ {} no es un directorio", data_dir.display());
            return ResultadoDeEscaneo::no_disponible(
                Vec::new(),
                vec![fuente.clone()],
                format!("{} no es un directorio", fuente),
            );
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("[Heronite] ✗ No hay instalación nativa en {}", fuente);
            return ResultadoDeEscaneo::ausente();
        }
        Err(e) => {
            println!("[Heronite] ✗ {} no consultable: {}", fuente, e);
            return ResultadoDeEscaneo::no_disponible(
                Vec::new(),
                vec![fuente.clone()],
                format!("{} inaccesible: {}", fuente, e),
            );
        }
    }

    let (juegos, estado) = heronite_scan_con_estado(data_dir);
    ResultadoDeEscaneo {
        juegos,
        estado,
        fuentes_consultadas: vec![fuente],
    }
}

pub fn scan_heronite_games_con_estado() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    heronite_scan_en(&heronite_data_dir())
}

/// Adaptador de la API anterior: solo los juegos.
///
/// Pasa por la **misma** ruta que la variante con estado, así que un fallo de acceso produce
/// cero juegos por la misma razón que allí sería `NoDisponible`, y no por otra.
pub fn scan_heronite_games() -> Vec<ExternalGame> {
    scan_heronite_games_con_estado().juegos
}

fn heronite_scan_con_estado(
    data_dir: &Path,
) -> (Vec<ExternalGame>, crate::cobertura::EstadoDeFuente) {
    HERONITE_DESINSTALADOS.store(0, Ordering::Relaxed);

    // Metadata de presentación (título/runner) para los juegos cuyo fichero de
    // tienda no los trae.
    let meta = heronite_local_meta(data_dir);
    let removed = heronite_removed_apps(&data_dir.join("local_library"));

    let mut games = Vec::new();
    let mut fallos: Vec<String> = Vec::new();
    let mut catalogos_presentes = 0usize;
    let mut catalogos_leidos = 0usize;
    for catalogo in heronite_library_files(data_dir) {
        catalogos_presentes += 1;
        // Un catálogo presente que no se puede ni abrir cuenta como fallo, no como ausencia.
        if let Some(motivo) = &catalogo.motivo_de_metadata {
            fallos.push(motivo.clone());
            continue;
        }
        println!("[Heronite] Escaneando: {:?}", catalogo.ruta);
        let (entradas, fallo) = heronite_store_entries_con_estado(&catalogo.ruta);
        match fallo {
            // Estructura y lectura correctas: el catálogo quedó consultado entero.
            None => catalogos_leidos += 1,
            Some(f) => fallos.push(f),
        }
        for (key, raw) in entradas {
            // El identificador de la entrada es el mismo en las tres fuentes
            // (`sideload_apps` `app_name`, `local_library` `appName`, y el nombre del fichero
            // de `GamesConfig`). Se relaciona por ese valor **exacto**, nunca por título: dos
            // juegos pueden llamarse igual y un título puede cambiar sin cambiar el juego.
            let id_de_heronite = raw
                .get("app_name")
                .or_else(|| raw.get("appName"))
                .and_then(|v| v.as_str())
                .unwrap_or(&key)
                .to_string();
            // [F19.4] Sin identificador utilizable no se construye ni identidad ni ruta de
            // `GamesConfig`: inventarlo asociaría a este juego la configuración de otro. La
            // entrada se declara no interpretable.
            //
            // [F19.4 r1] Tampoco sirve un identificador que **salga** de `GamesConfig`. El
            // valor se usa para componer `GamesConfig/<id>.json`, así que `..`, un `/` o un
            // `NUL` construirían otra ruta. No se sanea ni se normaliza: se rechaza, porque
            // convertir `a/b` en `a_b` sería inventar un identificador que Heronite no tiene.
            if !es_identificador_de_games_config(&id_de_heronite) {
                println!(
                    "[Heronite] ⚠ identificador no utilizable en {:?}: {:?}",
                    catalogo.ruta, id_de_heronite
                );
                fallos.push(format!(
                    "{} con un identificador no utilizable: {:?}",
                    catalogo.ruta.display(),
                    id_de_heronite
                ));
                continue;
            }
            // La metadata manda para el título: es la que el usuario ve.
            let mut merged = heronite_merge_meta(raw, &meta);
            // `remappedExecutable` vive en `local_library`, no en la entrada de la tienda: se
            // completa aquí para que la precedencia remapeado > original funcione.
            if let Some(m) = meta.get(&id_de_heronite) {
                if let (Some(dst), Some(src)) = (merged.as_object_mut(), m.as_object()) {
                    if let Some(remap) = src.get("remappedExecutable") {
                        dst.entry("remappedExecutable".to_string())
                            .or_insert_with(|| remap.clone());
                    }
                }
            }
            // La configuración de **este** juego: una ruta construida con su identificador.
            // Nunca se busca "el JSON que tenga un prefijo", que cogería el de otro.
            // Un fichero **por juego**, en `GamesConfig/<id>.json`, no un documento único.
            let config = leer_config_del_juego(
                &data_dir
                    .join("GamesConfig")
                    .join(format!("{}.json", id_de_heronite)),
                &id_de_heronite,
            );
            match heronite_game_con_config(&id_de_heronite, merged, &removed, config.as_ref()) {
                // Entrada válida: se conserva aunque **otras** entren mal.
                Ok(Some(game)) => games.push(game),
                // Exclusión legítima (desinstalado, carpeta ausente, instalador, retirado):
                // no oculta nada y no degrada la cobertura.
                Ok(None) => {}
                // Entrada que Heronite tiene y no se puede interpretar: falta un juego, así
                // que la vista deja de ser completa.
                Err(motivo) => fallos.push(motivo),
            }
        }
    }

    println!(
        "[Heronite] {} juegos, {} desinstalados ocultos",
        games.len(),
        heronite_desinstalados()
    );

    // [F19.4] La cobertura sale de **cuántos catálogos presentes se leyeron enteros**, nunca
    // del número de juegos encontrados: cero juegos con todo leído es un hecho, no una avería.
    //
    // - Sin fallos: `Completa`, aunque no hubiera catálogos (instalado sin juegos).
    // - Con fallos y alguno leído: `Parcial`.
    // - Con fallos y ningún catálogo leído (o solo fallidos): `NoDisponible`.
    let estado = if fallos.is_empty() {
        crate::cobertura::EstadoDeFuente::Completa
    } else if catalogos_presentes >= 1 && catalogos_leidos == 0 {
        crate::cobertura::EstadoDeFuente::NoDisponible {
            motivo: fallos.join("; "),
        }
    } else {
        crate::cobertura::EstadoDeFuente::Parcial {
            motivo: fallos.join("; "),
        }
    };
    (games, estado)
}

/// `local_library/library.json` por `appName`, para completar título y runner.
fn heronite_local_meta(data_dir: &Path) -> HashMap<String, serde_json::Value> {
    let Ok(text) = fs::read_to_string(data_dir.join("local_library/library.json")) else {
        return HashMap::new();
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
        return HashMap::new();
    };
    let Some(pool) = json.get("games") else {
        return HashMap::new();
    };
    heronite_entries(pool.clone()).into_iter().collect()
}

/// Completa la entrada de la tienda con la metadata local sin pisar lo que ya
/// trae (el estado de instalación y la ruta son de la tienda).
fn heronite_merge_meta(
    entry: serde_json::Value,
    meta: &HashMap<String, serde_json::Value>,
) -> serde_json::Value {
    let Some(obj) = entry.as_object() else {
        return entry;
    };
    let app_name = obj
        .get("appName")
        .or_else(|| obj.get("app_name"))
        .and_then(|v| v.as_str());
    let Some(m) = app_name
        .and_then(|a| meta.get(a))
        .and_then(|v| v.as_object())
    else {
        return entry;
    };
    let mut out = obj.clone();
    for (k, v) in m {
        // `appName`/`app_name` son la clave: no se tocan.
        if k == "appName" || k == "app_name" {
            continue;
        }
        out.entry(k.clone()).or_insert_with(|| v.clone());
    }
    serde_json::Value::Object(out)
}

// ==================== SCAN ALL ====================

pub fn scan_all_launchers() -> Vec<ExternalGame> {
    let mut all_games = Vec::new();

    println!("[Thoriapp] ============================================");
    println!("[Thoriapp] Iniciando escaneo de launchers externos...");
    println!("[Thoriapp] ============================================");

    let lutris_games = scan_lutris_games();
    println!(
        "[Thoriapp] Lutris: {} juegos encontrados",
        lutris_games.len()
    );
    all_games.extend(lutris_games);

    let heroic_games = scan_heroic_games();
    println!(
        "[Thoriapp] Heroic: {} juegos encontrados",
        heroic_games.len()
    );
    all_games.extend(heroic_games);

    let heronite_games = scan_heronite_games();
    println!(
        "[Thoriapp] Heronite: {} juegos encontrados",
        heronite_games.len()
    );
    all_games.extend(heronite_games);

    // Orden estable e insensible a mayúsculas; deduplica por (nombre, launcher)
    // para no perder el mismo juego si está en dos launchers distintos
    all_games.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.launcher.cmp(&b.launcher))
    });
    all_games.dedup_by(|a, b| {
        a.launcher == b.launcher && a.name.to_lowercase() == b.name.to_lowercase()
    });

    println!("[Thoriapp] ============================================");
    println!(
        "[Thoriapp] Total: {} juegos únicos de launchers externos",
        all_games.len()
    );
    println!("[Thoriapp] ============================================");

    all_games
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **F19/F20**: la identidad estructurada que transporta el juego de biblioteca coincide
    /// con su clave, y sale del mismo contrato que usan los perfiles.
    ///
    /// Se comprueba sobre una entrada **real** de Heronite (la función que construye el
    /// `ExternalGame`), no sobre una fixture inventada a mano: si el campo `identidad` o la
    /// clave se rellenaran con otra regla, este test lo detecta.
    #[test]
    fn un_juego_de_heronite_lleva_su_identidad_y_su_clave() {
        let raw = serde_json::json!({
            "title": "Eslabong",
            "app_name": "eslabong",
            "runner": "sideload",
            "install": { "install_path": "/tmp/no-existe-a-proposito" },
            "is_installed": true
        });
        let juego = heronite_entrada_valida("clave-estable", raw);

        // La identidad estructurada es la del contrato existente, no una copia local.
        assert_eq!(
            juego.identidad,
            super::super::profiles::identidad_de_juego_de_biblioteca(
                "heronite",
                None,
                Some("clave-estable"),
                None,
            )
        );
        // Y la clave es exactamente la que deriva esa identidad.
        assert_eq!(juego.juego_id, juego.identidad.clave());
        assert_eq!(juego.juego_id.as_deref(), Some("heronite:clave-estable"));
    }

    /// Un juego externo **sin** identificador de lanzador no acredita identidad: no puede
    /// heredar la de otro ni inventarse un AppID. Es la garantía que impedía confundir dos
    /// juegos bajo el AppID 0.
    #[test]
    fn un_juego_externo_sin_identificador_no_acredita_identidad() {
        let identidad = super::super::profiles::identidad_de_juego_de_biblioteca(
            "heroic",
            None,
            None,
            Some("sideload"),
        );
        assert_eq!(identidad, IdentidadDeJuego::SinIdentidad);
        assert_eq!(identidad.clave(), None);
    }

    /// Dos entradas de Heroic con el **mismo** id pero distinto espacio de tienda no son el
    /// mismo juego: la clave las separa. Sin el espacio, un sideload llamado `epic-123`
    /// colisionaría con el juego `epic-123` de la Epic Store.
    #[test]
    fn el_mismo_id_en_dos_tiendas_de_heroic_da_claves_distintas() {
        let epic = super::super::profiles::identidad_de_juego_de_biblioteca(
            "heroic",
            None,
            Some("epic-123"),
            Some("epic"),
        );
        let sideload = super::super::profiles::identidad_de_juego_de_biblioteca(
            "heroic",
            None,
            Some("epic-123"),
            Some("sideload"),
        );
        assert_ne!(epic, sideload);
        assert_ne!(epic.clave(), sideload.clave());
    }

    #[test]
    fn slugify_imita_a_lutris() {
        // Mismas reglas que lutris.util.strings.slugify
        assert_eq!(slugify("Soulmask"), "soulmask");
        assert_eq!(slugify("Assassin's Creed"), "assassins-creed");
        assert_eq!(slugify("Pokémon Edición"), "pokemon-edicion");
        assert_eq!(slugify("  Muchos   espacios  "), "muchos-espacios");
        assert_eq!(slugify("***"), "");
    }

    #[test]
    fn clave_de_lutris_para_juego_de_steam() {
        // Juegos de servicio: configpath ya es el slug limpio
        let key = build_lutris_cover_key("Soulmask", Some("soulmask"), Some(12));
        assert_eq!(key, "soulmask|12");
    }

    #[test]
    fn clave_de_lutris_para_juego_anadido_a_mano() {
        // Regresión: el .yml se llama `<slug>-<timestamp>` pero la carátula que
        // el usuario ve en Lutris es `<slug>.jpg`. Antes se buscaba solo el
        // configpath completo y los juegos manuales salían sin carátula.
        let key = build_lutris_cover_key("Soulmask", Some("soulmask-1700000000"), Some(7));
        assert_eq!(key, "soulmask-1700000000|soulmask|7");
    }

    #[test]
    fn clave_de_lutris_sin_configpath_usa_el_nombre() {
        let key = build_lutris_cover_key("Mi Juego", None, Some(3));
        assert_eq!(key, "mi-juego|3");
    }

    #[test]
    fn clave_de_lutris_sin_nada_utilizable() {
        // Nombre solo con símbolos y sin id: no hay nada que probar.
        assert_eq!(build_lutris_cover_key("***", None, None), "");
    }

    #[test]
    fn un_timestamp_no_se_confunde_con_un_slug() {
        // "half-life-2" acaba en dígito pero NO es un timestamp: no se recorta
        // a "half-life", que sería otro slug y otra carátula.
        let key = build_lutris_cover_key("Half-Life 2", Some("half-life-2"), None);
        assert_eq!(key, "half-life-2");
    }

    // ==================== HERONITE: JUEGOS DESINSTALADOS ====================

    #[test]
    fn heronite_descarta_juegos_desinstalados() {
        // Regresión: al borrar un juego, Heronite NO quita la entrada de
        // library.json, solo la marca `is_installed: false` (conserva horas y
        // estado). Thoriapp listaba esos juegos como si se pudieran lanzar
        // (Aion 2, Geoplanetical...).
        let raw = serde_json::json!({
            "title": "Aion 2",
            "appName": "5WzVLqXjCNJWsvmPCz4M4N",
            "runner": "sideload",
            "is_installed": false
        });

        assert!(heronite_se_excluye("5WzVLqXjCNJWsvmPCz4M4N", raw));
    }

    #[test]
    fn heronite_conserva_los_juegos_instalados() {
        let raw = serde_json::json!({
            "title": "Soulmask",
            "appName": "steam_2646460",
            "runner": "sideload",
            "steamAppId": "2646460",
            "is_installed": true
        });

        let game = heronite_entrada_valida("steam_2646460", raw);
        assert_eq!(game.name, "Soulmask");
        assert_eq!(game.appid, Some(2646460));
        assert_eq!(game.launcher, "heronite");
        assert_eq!(game.runner.as_deref(), Some("sideload"));
    }

    #[test]
    fn heronite_sin_el_campo_is_installed_se_lista() {
        // Versiones antiguas de Heronite no escribían `is_installed`. Descartar
        // por defecto dejaría la biblioteca vacía tras una actualización, así
        // que solo se descarta el `false` explícito.
        let raw = serde_json::json!({
            "title": "Juego Antiguo",
            "appName": "abc"
        });

        heronite_entrada_valida("abc", raw);
    }

    #[test]
    fn heronite_sin_runner_pero_instalado_se_lista() {
        // Los juegos de Steam importados no tienen runner, pero se listan.
        let raw = serde_json::json!({
            "title": "Fortnite",
            "appName": "Fortnite",
            "source": "epic",
            "is_installed": true
        });

        let game = heronite_entrada_valida("Fortnite", raw);
        assert!(game.runner.is_none());
    }

    #[test]
    fn heronite_un_juego_desinstalado_no_aporta_candidatas_de_caratula() {
        // Si se filtrase después de construir el juego, el diagnóstico y el
        // contador seguirían viéndolo. Debe cortarse antes de construir nada.
        let raw = serde_json::json!({
            "title": "NBA 2K21",
            "appName": "steam_1091500",
            "steamAppId": 1091500,
            "is_installed": false
        });

        assert!(heronite_se_excluye("steam_1091500", raw));
        assert!(heronite_se_excluye(
            "steam_1091500",
            serde_json::json!({ "title": "NBA 2K21", "is_installed": false })
        ));
    }

    /// Carpeta temporal única por test: los tests de Rust corren en paralelo.
    fn dir_temporal_launchers(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "thoriapp_launchers_{}_{}",
            nombre,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    // ==================== HERONITE: FORMATO DE library.json ====================

    #[test]
    fn heronite_lee_el_formato_de_objeto_indexado_por_clave() {
        // Versiones nuevas: {"games": {"<clave>": {...}}}.
        let games = serde_json::json!({
            "steam_2646460": { "title": "Soulmask", "is_installed": true },
            "Fortnite": { "title": "Fortnite", "is_installed": true }
        });

        let entries = heronite_entries(games);
        assert_eq!(entries.len(), 2);
        assert!(entries
            .iter()
            .any(|(k, v)| k == "steam_2646460" && v["title"] == "Soulmask"));
    }

    #[test]
    fn heronite_lee_el_formato_de_array_con_appname() {
        // Versiones antiguas: {"games": [{...}]}, la clave es el `appName`.
        let games = serde_json::json!([
            { "appName": "steam_400", "title": "Portal", "is_installed": false },
            { "appName": "abc", "title": "Otro", "is_installed": true }
        ]);

        let entries = heronite_entries(games);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].0, "steam_400");
        assert_eq!(entries[1].0, "abc");
    }

    #[test]
    fn heronite_un_array_con_desinstalados_se_filtra_igual() {
        // El bug: al leer solo el formato de objeto, el array se descartaba
        // entero (o el `is_installed` nunca se miraba) y los desinstalados
        // seguían apareciendo.
        let games = serde_json::json!([
            { "appName": "aion2", "title": "AION 2", "is_installed": false },
            { "appName": "dune", "title": "Dune Awakening", "is_installed": true }
        ]);

        let listed: Vec<String> = heronite_entries(games)
            .into_iter()
            .filter_map(|(k, raw)| match heronite_game_from_entry(&k, raw) {
                Ok(Some(g)) => Some(g.name),
                Ok(None) => None,
                Err(e) => panic!("entrada válida rechazada: {}", e),
            })
            .collect();

        assert_eq!(listed, vec!["Dune Awakening"]);
    }

    #[test]
    fn heronite_sin_games_no_rompe() {
        assert!(heronite_entries(serde_json::json!({})).is_empty());
        assert!(heronite_entries(serde_json::json!(null)).is_empty());
        assert!(heronite_entries(serde_json::json!("texto")).is_empty());
    }

    // ==================== HERONITE: QUITADOS DE LA COLECCIÓN ====================

    #[test]
    fn heronite_descarta_los_juegos_quitados_de_la_coleccion() {
        // El usuario los quitó con "Remove from Collection": Heronite los
        // guarda en `launcher-imports.json` -> `removed` y deja de listarlos.
        let base = dir_temporal_launchers("heronite_removed");
        let dir = base.join("local_library");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("launcher-imports.json"),
            serde_json::json!({ "removed": { "lutris": ["lutris_7", "lutris_9"] } }).to_string(),
        )
        .unwrap();

        let removed = heronite_removed_apps(&dir);
        assert!(removed.contains("lutris_7"));
        assert!(removed.contains("lutris_9"));

        let raw = serde_json::json!({ "title": "Heroes III", "appName": "lutris_7", "is_installed": true });
        assert!(matches!(
            heronite_game_con_config("lutris_7", raw, &removed, None),
            Ok(None)
        ));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn heronite_descarta_los_quitados_de_una_tienda() {
        // clients.json guarda los quitados de Epic/Battle.net/etc. por cliente.
        let base = dir_temporal_launchers("heronite_removed_clients");
        let dir = base.join("local_library");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("clients.json"),
            serde_json::json!({ "removed": { "battlenet": ["battlenet_wow"] } }).to_string(),
        )
        .unwrap();

        let removed = heronite_removed_apps(&dir);
        assert!(removed.contains("battlenet_wow"));

        let raw =
            serde_json::json!({ "title": "WoW", "appName": "battlenet_wow", "is_installed": true });
        assert!(matches!(
            heronite_game_con_config("battlenet_wow", raw, &removed, None),
            Ok(None)
        ));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn heronite_sin_archivos_de_quitados_no_descarta_nada() {
        let base = dir_temporal_launchers("heronite_removed_vacio");
        fs::create_dir_all(base.join("local_library")).unwrap();

        assert!(heronite_removed_apps(&base.join("local_library")).is_empty());

        let raw = serde_json::json!({ "title": "Soulmask", "appName": "steam_2646460", "is_installed": true });
        heronite_entrada_valida("steam_2646460", raw);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn un_quitado_mal_formado_no_tira_abajo_el_escaneo() {
        let base = dir_temporal_launchers("heronite_removed_roto");
        let dir = base.join("local_library");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("launcher-imports.json"), "{ no es json").unwrap();

        assert!(heronite_removed_apps(&dir).is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    // ==================== HERONITE: CARPETA DE INSTALACIÓN ====================

    #[test]
    fn heronite_oculta_un_juego_de_tienda_borrado_por_fuera() {
        // Regresión (Fortnite / NBA 2K21): Epic deja `is_installed: true` en el
        // JSON, pero la carpeta de instalación ya no está. Heronite lo detecta
        // con `install_folder_missing()` (un `stat`); sin eso, Thoriapp los
        // listaba como instalados.
        let raw = serde_json::json!({
            "title": "NBA 2K21",
            "appName": "639977eecfd2497c941b71af949b5067",
            "runner": "legendary",
            "is_installed": true,
            "install": { "install_path": "/juegos/que/ya/no/existe/NBA2K21" }
        });

        assert!(heronite_se_excluye("nba", raw));
    }

    #[test]
    fn heronite_muestra_un_juego_de_tienda_cuya_carpeta_existe() {
        // El caso contrario: si la carpeta sigue en disco, se lista.
        let base = dir_temporal_launchers("heronite_instalado");
        let raw = serde_json::json!({
            "title": "Fortnite",
            "appName": "Fortnite",
            "runner": "legendary",
            "is_installed": true,
            "install": { "install_path": base.to_string_lossy() }
        });

        let game = heronite_entrada_valida("Fortnite", raw);
        assert_eq!(game.name, "Fortnite");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn heronite_sin_carpeta_de_instalacion_se_lista() {
        // Sin ruta no hay nada que comprobar: no se puede asumir que falta.
        // (Antes de tener `install_path` Heronite no lo guardaba.)
        let raw = serde_json::json!({
            "title": "Juego",
            "appName": "x",
            "runner": "legendary",
            "is_installed": true
        });

        heronite_entrada_valida("x", raw);
    }

    #[test]
    fn heronite_un_sideload_no_se_oculta_por_la_ruta() {
        // Los juegos añadidos a mano guardan en `executable` un comando
        // (`wine`, `flatpak`, un script), no una carpeta: comprobarlo ocultaría
        // juegos que funcionan.
        let raw = serde_json::json!({
            "title": "AION 2",
            "appName": "steam_3393110",
            "runner": "sideload",
            "is_installed": true,
            "install": { "executable": "steam steam://rungameid/3393110" }
        });

        heronite_entrada_valida("steam_3393110", raw);
    }

    #[test]
    fn heronite_expande_la_tilde_en_la_carpeta() {
        // Heronite guarda a veces `~/Games/...`; sin expandir nunca existiría y
        // ocultaría juegos instalados de verdad.
        let base = dir_temporal_launchers("heronite_tilde");
        let name = base.file_name().unwrap().to_string_lossy().to_string();

        {
            // Sin el guardián, este test pisaba el `HOME` de los de `steam_launch.rs`.
            let _entorno = crate::test_entorno::HomeTemporal::nuevo(base.parent().unwrap());
            assert!(install_target_exists(&format!("~/{name}")));
            assert!(!install_target_exists("~/carpeta_que_no_existe_xyz"));
        }

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn solo_los_runners_de_tienda_comprueban_la_carpeta() {
        assert!(is_store_runner(Some("legendary")));
        assert!(is_store_runner(Some("gog")));
        assert!(is_store_runner(Some("nile")));
        assert!(!is_store_runner(Some("sideload")));
        assert!(!is_store_runner(None));
    }

    // ==================== HERONITE: FUENTES REALES ====================

    #[test]
    fn heronite_lee_los_juegos_de_sideload_y_no_de_la_metadata() {
        // Regresión del bug de los juegos fantasma: `local_library/library.json`
        // es SOLO metadata (no tiene `is_installed`). Los juegos están en
        // `sideload_apps/library.json`. Leyendo la metadata aparecían juegos ya
        // borrados (Fortnite, NBA 2K21, AION 2...).
        let base = dir_temporal_launchers("heronite_fuentes");
        fs::create_dir_all(base.join("local_library")).unwrap();
        fs::create_dir_all(base.join("sideload_apps")).unwrap();

        // Metadata: 3 entradas, una de ellas un juego ya borrado.
        fs::write(
            base.join("local_library/library.json"),
            serde_json::json!({
                "games": {
                    "steam_2646460": { "title": "Soulmask", "runner": "sideload", "appName": "steam_2646460" },
                    "borrado": { "title": "AION 2", "runner": "sideload", "appName": "borrado" }
                }
            })
            .to_string(),
        )
        .unwrap();

        // Biblioteca real: solo Soulmask.
        fs::write(
            base.join("sideload_apps/library.json"),
            serde_json::json!({
                "games": [
                    { "appName": "steam_2646460", "title": "Soulmask", "runner": "sideload", "is_installed": true }
                ]
            })
            .to_string(),
        )
        .unwrap();

        let files = heronite_library_files(&base);
        assert_eq!(files.len(), 1, "solo la fuente que existe");
        assert!(files[0].ruta.ends_with("sideload_apps/library.json"));
        assert!(
            files[0].motivo_de_metadata.is_none(),
            "un archivo regular se intenta leer: {:?}",
            files[0]
        );

        let entries = heronite_store_entries(&files[0].ruta);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "steam_2646460");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn heronite_lee_el_library_de_epic_y_sus_desinstalados() {
        // `store_cache/legendary_library.json` usa la clave `library`.
        let base = dir_temporal_launchers("heronite_epic");
        fs::create_dir_all(base.join("store_cache")).unwrap();
        fs::write(
            base.join("store_cache/legendary_library.json"),
            serde_json::json!({
                "library": [
                    { "app_name": "Fortnite", "title": "Fortnite", "is_installed": false },
                    { "app_name": "abc", "title": "Otro", "is_installed": true }
                ]
            })
            .to_string(),
        )
        .unwrap();

        let entries = heronite_store_entries(&base.join("store_cache/legendary_library.json"));
        assert_eq!(entries.len(), 2);

        // Fortnite está desinstalado: no debe listarse.
        let raw = entries
            .into_iter()
            .find(|(k, _)| k == "Fortnite")
            .unwrap()
            .1;
        assert!(heronite_se_excluye("Fortnite", raw));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn heronite_la_metadata_completa_pero_no_pisa_el_estado() {
        // La metadata da el título bueno; el estado y la ruta son de la tienda.
        let mut meta = HashMap::new();
        meta.insert(
            "steam_480".to_string(),
            serde_json::json!({ "title": "Spacewar", "runner": "sideload", "appName": "steam_480" }),
        );

        let merged = heronite_merge_meta(
            serde_json::json!({ "app_name": "steam_480", "is_installed": false }),
            &meta,
        );

        assert_eq!(merged["title"], "Spacewar");
        assert_eq!(merged["runner"], "sideload");
        // Lo que trae la tienda manda: no se pisa el estado.
        assert_eq!(merged["is_installed"], false);
    }

    #[test]
    fn heronite_sin_ficheros_de_tienda_no_devuelve_juegos() {
        let base = dir_temporal_launchers("heronite_vacio");
        fs::create_dir_all(base.join("local_library")).unwrap();
        fs::write(
            base.join("local_library/library.json"),
            serde_json::json!({ "games": { "x": { "title": "Fantasma" } } }).to_string(),
        )
        .unwrap();

        // Sin `sideload_apps` ni `store_cache` no hay biblioteca real.
        assert!(heronite_library_files(&base).is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    // ==================== HERONITE: INSTALADORES Y LAUNCHERS ====================

    #[test]
    fn heronite_descarta_el_instalador_de_ea_app() {
        // Regresión: el usuario añadió `EAappInstaller.exe` como juego y salía
        // en la biblioteca como si fuera un juego jugable.
        // Claves exactas que escribe Heronite en `sideload_apps/library.json`
        // (snake_case: `app_name`, `canRunOffline`… ver `build_game`).
        let raw = serde_json::json!({
            "runner": "sideload",
            "app_name": "q3iWPNp1GJwvxLb7kovdjo",
            "title": "EA App",
            "install": {
                "executable": "/home/jugador/Descargas/EAappInstaller.exe",
                "platform": "linux",
                "is_dlc": false,
                "install_path": "/home/jugador/Descargas"
            },
            "folder_name": "/home/jugador/Descargas",
            "is_installed": true,
            "canRunOffline": true,
            "browserUrl": "",
            "launchFullScreen": false,
            "is_linux_native": false
        });

        assert!(heronite_se_excluye("q3iWPNp1GJwvxLb7kovdjo", raw));
    }

    #[test]
    fn heronite_descarta_clientes_de_tienda_anadidos_como_juego() {
        // Añadir el cliente de la tienda en vez de un juego es el mismo error.
        for exe in [
            "C:/Program Files (x86)/Steam/steam.exe",
            "/usr/bin/steam",
            "C:/Program Files (x86)/Epic Games/Launcher/EpicGamesLauncher.exe",
            "C:/Program Files (x86)/GOG Galaxy/GalaxyClient.exe",
        ] {
            let raw = serde_json::json!({
                "title": "Cliente",
                "appName": "x",
                "runner": "sideload",
                "is_installed": true,
                "install": { "executable": exe }
            });
            assert!(
                heronite_se_excluye("x", raw),
                "{exe} debería descartarse"
            );
        }
    }

    #[test]
    fn heronite_descarta_cualquier_instalador() {
        assert!(is_not_a_game_executable("/home/u/Descargas/setup.exe"));
        assert!(is_not_a_game_executable(
            "/home/u/Descargas/GameInstaller.exe"
        ));
        assert!(is_not_a_game_executable("UbisoftConnectInstaller.exe"));
    }

    #[test]
    fn heronite_conserva_los_juegos_de_verdad() {
        // Los ejecutables reales del usuario no se tocan.
        for exe in [
            "/home/jugador/Games/Dune Awakening/DuneSandbox.exe",
            "/home/jugador/Games/Ostranauts/Ostranauts.exe",
            "/home/jugador/Games/ZERO Sievert/ZERO Sievert.exe",
            "/home/jugador/Games/Eslabong/eslabong.exe",
            "/home/jugador/Games/Esports Manager 2026/EsportsManager.exe",
            "/home/jugador/Games/Into the Dead/IntoTheDeadOurDarkestDays.exe",
            "/home/jugador/Games/Probably Stolen/Probably Stolen.exe",
        ] {
            assert!(
                !is_not_a_game_executable(exe),
                "{exe} es un juego y no debe descartarse"
            );
        }
    }

    #[test]
    fn un_juego_de_steam_abierto_desde_heronite_se_conserva() {
        // `steam_1623730` es Palworld lanzado con `/usr/bin/steam`: el ejecutable
        // es el cliente, así que se descarta; pero eso lo decide la ruta, no el
        // nombre del juego.
        let palworld = serde_json::json!({
            "title": "Palworld",
            "appName": "steam_1623730",
            "runner": "sideload",
            "is_installed": true,
            "install": { "executable": "/usr/bin/steam" }
        });
        assert!(heronite_se_excluye("steam_1623730", palworld));

        // Con su ejecutable real sí se lista.
        let real = serde_json::json!({
            "title": "Palworld",
            "appName": "steam_1623730",
            "runner": "sideload",
            "is_installed": true,
            "install": { "executable": "/home/jugador/Games/Palworld/Palworld.exe" }
        });
        heronite_entrada_valida("steam_1623730", real);
    }

    // ==================== HERONITE: CLAVES SNAKE_CASE ====================

    #[test]
    fn heronite_lee_app_name_en_snake_case() {
        // Regresión: las fuentes de Heronite escriben `app_name` (snake_case,
        // nombre de `GameInfo`), no `appName`. Leyendo solo `appName` salía
        // siempre `None` y esto además despistaba al diagnóstico.
        let raw = serde_json::json!({
            "runner": "sideload",
            "app_name": "steam_2646460",
            "title": "Soulmask",
            "is_installed": true,
            "install": { "executable": "/home/jugador/Games/Soulmask/Soulmask.exe" }
        });

        let game = heronite_entrada_valida("otra-clave", raw);
        assert_eq!(
            game.cover_key.as_deref(),
            Some("steam_2646460|otra-clave|Soulmask")
        );
    }

    #[test]
    fn heronite_acepta_app_name_en_camel_case() {
        // `local_library/library.json` y Heroic sí usan `appName`.
        let raw = serde_json::json!({
            "runner": "sideload",
            "appName": "steam_2646460",
            "title": "Soulmask",
            "is_installed": true,
            "install": { "executable": "/home/jugador/Games/Soulmask/Soulmask.exe" }
        });

        let game = heronite_entrada_valida("k", raw);
        assert!(game.cover_key.unwrap().starts_with("steam_2646460|"));
    }

    #[test]
    fn heronite_lee_steam_app_id_en_snake_case() {
        // El AppID es lo que permite buscar la carátula en SteamGridDB.
        let raw = serde_json::json!({
            "runner": "sideload",
            "app_name": "steam_2646460",
            "title": "Soulmask",
            "steam_app_id": "2646460",
            "is_installed": true,
            "install": { "executable": "/home/jugador/Games/Soulmask/Soulmask.exe" }
        });

        assert_eq!(
            heronite_entrada_valida("k", raw).appid,
            Some(2646460)
        );
    }

    #[test]
    fn heronite_usa_el_ejecutable_y_no_la_carpeta_para_detectar_instaladores() {
        // `install_path` es la carpeta que contiene el instalador: solo el
        // ejecutable revela que no es un juego.
        let raw = serde_json::json!({
            "runner": "sideload",
            "app_name": "q3iWPNp1GJwvxLb7kovdjo",
            "title": "EA App",
            "is_installed": true,
            "install": {
                "executable": "/home/jugador/Descargas/EAappInstaller.exe",
                "install_path": "/home/jugador/Descargas"
            },
            "folder_name": "/home/jugador/Descargas"
        });

        let g: HeroniteGame = serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(
            g.install_folder(),
            Some("/home/jugador/Descargas"),
            "la carpeta es la buena para el stat"
        );
        assert_eq!(
            g.executable(),
            Some("/home/jugador/Descargas/EAappInstaller.exe")
        );
        assert!(heronite_se_excluye("q3iWPNp1GJwvxLb7kovdjo", raw));
    }

    #[test]
    fn heronite_no_confunde_un_juego_en_la_carpeta_de_descargas_con_un_instalador() {
        // Un juego de verdad puede vivir en Descargas: se mira el ejecutable.
        let raw = serde_json::json!({
            "runner": "sideload",
            "app_name": "x",
            "title": "Indie",
            "is_installed": true,
            "install": {
                "executable": "/home/jugador/Descargas/Indie/Indie.exe",
                "install_path": "/home/jugador/Descargas/Indie"
            }
        });

        heronite_entrada_valida("x", raw);
    }
}

/// Adaptadores Heronite y Heroic con los datos **reales** de CachyOS.
///
/// Los documentos de aquí son transcripciones de los ficheros del equipo, no inventos: si
/// algún día el lanzador cambia su esquema, es esta prueba la que avisa.
#[cfg(test)]
mod pruebas_adaptadores_reales {
    use super::*;
    use std::fs;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "thoriapp_adaptadores_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&d).expect("tmp");
        d
    }

    /// `GamesConfig` real de Heronite: mapa de identificador a configuración.
    ///
    /// Reproduce la estructura confirmada en el equipo: la clave del objeto raíz **es** el
    /// identificador del juego. Se incluyen dos entradas para que la prueba sirva de algo: si
    /// el lector se quedara con "la primera configuración que encuentre", el prefijo de
    /// eslabong aparecería al pedir cualquier otro juego.
    const GAMECONFIG_HERONITE: &str = r#"{
      "5WzVLqXjCNJWsvmPCz4M4N": {
        "wineVersion": {
          "bin": "/home/jugador/.local/share/Steam/compatibilitytools.d/proton-cachyos-10.0-20260102-slr-x86_64/proton",
          "name": "proton-cachyos-10.0-20260102-slr-x86_64",
          "type": "proton"
        },
        "winePrefix": "/home/jugador/Games/Heronite/Prefixes/eslabong"
      },
      "OtRoJuEgO0000000000000": {
        "wineVersion": {
          "bin": "/usr/bin/wine",
          "name": "wine-ge",
          "type": "wine"
        },
        "winePrefix": "/home/jugador/Games/Heronite/Prefixes/otro"
      }
    }"#;

    const GAMECONFIG_HEROIC: &str = r#"{
      "e75733d7dbb0463f9942ed6a2cd4acfb": {
        "wineVersion": {
          "bin": "/usr/share/steam/compatibilitytools.d/proton-cachyos-slr/proton",
          "name": "proton-cachyos-slr",
          "type": "proton"
        },
        "winePrefix": "/home/jugador/Games/Heroic/Prefixes/default/Tattoo Tycoon"
      }
    }"#;

    fn escribir_config(nombre: &str, contenido: &str) -> (PathBuf, PathBuf) {
        let d = tmp();
        let f = d.join(nombre);
        fs::write(&f, contenido).expect("config");
        (d, f)
    }

    #[test]
    fn config_de_heronite_produce_prefijo_y_runtime() {
        let (d, f) = escribir_config("GamesConfig.json", GAMECONFIG_HERONITE);
        let c = leer_config_del_juego(&f, "5WzVLqXjCNJWsvmPCz4M4N")
            .expect("la configuración debe leerse");
        assert_eq!(
            c.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/eslabong")
        );
        assert_eq!(
            c.runtime_name.as_deref(),
            Some("proton-cachyos-10.0-20260102-slr-x86_64")
        );
        assert_eq!(c.runtime_type.as_deref(), Some("proton"));
        assert!(c.runtime_bin.unwrap().ends_with("/proton"));
        fs::remove_dir_all(&d).ok();
    }

    /// Con varios identificadores en el **mismo** documento, cada uno recibe el suyo.
    ///
    /// Es la regresión que impide volver a una búsqueda "del primer prefijo que aparezca".
    #[test]
    fn varios_identificadores_en_el_mismo_documento_no_se_mezclan() {
        let (d, f) = escribir_config("GamesConfig.json", GAMECONFIG_HERONITE);

        let a = leer_config_del_juego(&f, "5WzVLqXjCNJWsvmPCz4M4N").unwrap();
        let b = leer_config_del_juego(&f, "OtRoJuEgO0000000000000").unwrap();

        assert_eq!(
            a.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/eslabong")
        );
        assert_eq!(
            b.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/otro")
        );
        // El runtime tampoco se cruza.
        assert_eq!(a.runtime_type.as_deref(), Some("proton"));
        assert_eq!(b.runtime_type.as_deref(), Some("wine"));
        assert_ne!(a.wine_prefix, b.wine_prefix);

        // Un identificador que no está en el documento no hereda ninguna configuración.
        assert!(leer_config_del_juego(&f, "no_existe").is_none());
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn config_de_heroic_produce_prefijo_con_espacios() {
        let (d, f) = escribir_config("GamesConfig.json", GAMECONFIG_HEROIC);
        let c = leer_config_del_juego(&f, "e75733d7dbb0463f9942ed6a2cd4acfb").unwrap();
        // El espacio en "Tattoo Tycoon" no debe romper nada.
        assert_eq!(
            c.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heroic/Prefixes/default/Tattoo Tycoon")
        );
        assert_eq!(c.runtime_name.as_deref(), Some("proton-cachyos-slr"));
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn fichero_ausente_json_invalido_o_campos_opcionales_no_rompen() {
        let d = tmp();

        // Fichero ausente: un juego sin configuración de lanzamiento, no un error.
        assert!(leer_config_del_juego(&d.join("no_existe.json"), "x").is_none());

        // JSON inválido.
        let roto = d.join("roto.json");
        fs::write(&roto, "{ esto no es json").unwrap();
        assert!(leer_config_del_juego(&roto, "x").is_none());

        // Documento válido pero sin la entrada pedida.
        let sin_entrada = d.join("vacio.json");
        fs::write(&sin_entrada, r#"{"otroId":{}}"#).unwrap();
        assert!(leer_config_del_juego(&sin_entrada, "x").is_none());

        // Entrada con solo el prefijo: los campos de `wineVersion` son opcionales.
        let parcial = d.join("parcial.json");
        fs::write(&parcial, r#"{"x":{"winePrefix":"/pfx"}}"#).unwrap();
        let c = leer_config_del_juego(&parcial, "x").unwrap();
        assert_eq!(c.wine_prefix.as_deref(), Some("/pfx"));
        assert!(c.runtime_name.is_none() && c.runtime_bin.is_none());

        // Entrada sin nada aprovechable: no se devuelve una configuración vacía.
        let vacia = d.join("vacia.json");
        fs::write(&vacia, r#"{"x":{"otraCosa":1}}"#).unwrap();
        assert!(leer_config_del_juego(&vacia, "x").is_none());

        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn eslabong_rellena_prefijo_y_ejecutable_remapeado() {
        // La entrada de la tienda NO tiene `remappedExecutable`; está en `local_library`.
        let store: serde_json::Value = serde_json::from_str(
            r#"{
              "runner": "sideload",
              "app_name": "5WzVLqXjCNJWsvmPCz4M4N",
              "title": "eslabong",
              "install": {
                "executable": "/home/jugador/Games/Eslabong/eslabong.exe",
                "platform": "Windows",
                "is_dlc": false
              },
              "folder_name": "/home/jugador/Games/Eslabong",
              "is_installed": true,
              "is_linux_native": false
            }"#,
        )
        .unwrap();
        let config = ConfigDelJuego {
            wine_prefix: Some("/home/jugador/Games/Heronite/Prefixes/eslabong".into()),
            runtime_name: Some("proton-cachyos-10.0-20260102-slr-x86_64".into()),
            ..Default::default()
        };

        let juego = heronite_game_con_config(
            "5WzVLqXjCNJWsvmPCz4M4N",
            store,
            &HashSet::new(),
            Some(&config),
        )
        .expect("la entrada es válida")
        .expect("no es una exclusión");

        assert_eq!(juego.name, "eslabong");
        assert_eq!(
            juego.install_path.as_deref(),
            Some("/home/jugador/Games/Eslabong")
        );
        assert_eq!(
            juego.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/eslabong")
        );
        assert_eq!(
            juego.exec.as_deref(),
            Some("/home/jugador/Games/Eslabong/eslabong.exe")
        );
        // `sideload` dice quién lo gestiona, no con qué se ejecuta.
        assert_eq!(juego.runner.as_deref(), Some("sideload"));
        assert_eq!(
            juego.runtime_configurado.as_deref(),
            Some("proton-cachyos-10.0-20260102-slr-x86_64")
        );
        // Sin AppID de Steam: las portadas no son identidad.
        assert_eq!(juego.appid, None);
        assert_eq!(
            juego.id_de_lanzador.as_deref(),
            Some("5WzVLqXjCNJWsvmPCz4M4N")
        );
    }

    #[test]
    fn remapped_executable_manda_sobre_el_original() {
        // El usuario cambió el ejecutable en Heronite: manda el remapeado.
        let entrada: serde_json::Value = serde_json::from_str(
            r#"{
              "runner": "sideload",
              "app_name": "abc",
              "title": "Juego",
              "install": { "executable": "/games/original.exe" },
              "folder_name": "/games/juego",
              "remappedExecutable": "/games/otro.exe"
            }"#,
        )
        .unwrap();

        let juego = heronite_entrada_valida("abc", entrada);
        assert_eq!(juego.exec.as_deref(), Some("/games/otro.exe"));
    }

    #[test]
    fn sin_remapeo_se_usa_el_ejecutable_de_la_instalacion() {
        let entrada: serde_json::Value = serde_json::from_str(
            r#"{
              "app_name": "abc",
              "title": "Juego",
              "install": { "executable": "/games/original.exe" },
              "folder_name": "/games/juego"
            }"#,
        )
        .unwrap();

        let juego = heronite_entrada_valida("abc", entrada);
        assert_eq!(juego.exec.as_deref(), Some("/games/original.exe"));
    }

    #[test]
    fn tattoo_tycoon_usa_el_ejecutable_de_install_relativo_con_espacios() {
        // El ejecutable de Epic viene **dentro de `install`**, relativo y con espacios.
        // Se comprueba sobre el dato real: `json_str` es plano y buscar `executable` en la
        // raíz devolvía `None`, que era el fallo que dejaba al juego sin reconocer.
        let entrada = serde_json::json!({
            "app_name": "e75733d7dbb0463f9942ed6a2cd4acfb",
            "title": "Tattoo Tycoon",
            "runner": "legendary",
            "install": {
                "executable": "Tattoo Tycoon.exe",
                "install_path": "/home/jugador/Games/Heroic/TattooTycoon",
                "platform": "Windows"
            }
        });
        // `install_path` está en la raíz; `executable`, dentro de `install`.
        assert_eq!(json_str(&entrada, "install_path").as_deref(), None);

        let install = entrada.get("install").unwrap();
        let base = json_str(install, "install_path")
            .or_else(|| json_str(&entrada, "install_path"))
            .unwrap();
        let rel = install
            .get("executable")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap();
        let resuelto = format!("{}/{}", base.trim_end_matches('/'), rel);
        assert_eq!(
            resuelto,
            "/home/jugador/Games/Heroic/TattooTycoon/Tattoo Tycoon.exe"
        );
    }

    #[test]
    fn un_campo_bin_fuera_de_wine_version_no_es_el_runtime() {
        let d = tmp();
        let f = d.join("cfg.json");
        fs::write(&f, r#"{"x":{"otraCosa":{"bin":"/usr/bin/lo-que-sea"}}}"#).unwrap();
        // Se lee `wineVersion.bin`, no cualquier `bin` del documento.
        assert!(leer_config_del_juego(&f, "x").is_none());
        fs::remove_dir_all(&d).ok();
    }
}

/// Integración: árbol de directorios **real** y adaptadores de producción.
///
/// Las pruebas anteriores llaman al lector con una ruta ya construida, así que no habrían
/// detectado que el adaptador buscara el fichero en el sitio equivocado. Estas sí: crean la
/// estructura que los lanzadores tienen en disco y ejecutan `scan_heronite_games` y
/// `scan_heroic_epic_games` de verdad, con `HOME` apuntando a ese árbol.
#[cfg(test)]
mod pruebas_integracion_adaptadores {
    use super::*;
    use std::fs;

    /// Escribe `cuerpo` en `base/ruta`, creando las carpetas intermedias.
    fn escribir_bajo(base: &Path, ruta: &str, cuerpo: &str) {
        let f = base.join(ruta);
        if let Some(p) = f.parent() {
            fs::create_dir_all(p).expect("carpetas");
        }
        fs::write(&f, cuerpo).expect("fichero");
    }

    /// `HOME` propio y exclusivo, con su directorio temporal.
    ///
    /// [F19.4] Antes esto era un `HogarTemporal` con su **propio** mutex, mientras
    /// `crate::test_entorno::HomeTemporal` usaba otro: dos candados distintos protegiendo la
    /// misma variable global, que por tanto no se excluían entre sí. Ahora se reutiliza el
    /// mecanismo de `test_entorno`, así que hay **un único** candado para todo el proceso.
    ///
    /// Orden de la limpieza: el `Drop` de esta estructura corre **antes** que el de sus
    /// campos, así que borrar el directorio aquí lo haría con `HOME` todavía apuntando a él.
    /// Por eso el guardián vive en un `Option` y se suelta explícitamente al principio del
    /// `Drop`: primero se restaura `HOME` (y se libera el candado), y solo después se borra
    /// el directorio.
    /// `pub(crate)` para que las pruebas de F19.4 puedan usarlo desde su propio módulo: es el
    /// mecanismo compartido de `HOME`, y duplicarlo volvería a partir el candado.
    pub(crate) struct HogarTemporal {
        pub(crate) ruta: PathBuf,
        _entorno: Option<crate::test_entorno::HomeTemporal>,
    }

    impl HogarTemporal {
        pub(crate) fn nuevo(nombre: &str) -> Self {
            let ruta = std::env::temp_dir().join(format!(
                "thoriapp_home_{}_{}_{}",
                nombre,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            fs::create_dir_all(&ruta).expect("home temporal");
            // Adquiere el candado global y restaura `HOME` al salir, incluso ante `panic!`.
            let entorno = crate::test_entorno::HomeTemporal::nuevo(&ruta);
            Self {
                ruta,
                _entorno: Some(entorno),
            }
        }
    }

    impl Drop for HogarTemporal {
        fn drop(&mut self) {
            // Primero el guardián: restaura `HOME` y libera el candado. Después el directorio.
            drop(self._entorno.take());
            fs::remove_dir_all(&self.ruta).ok();
        }
    }

    fn escribir(ruta: &Path, contenido: &str) {
        if let Some(p) = ruta.parent() {
            fs::create_dir_all(p).expect("carpetas");
        }
        fs::write(ruta, contenido).expect("fichero");
    }

    /// Heronite, con la estructura confirmada: `GamesConfig/<id>.json`, **un fichero por
    /// juego**, y la clave de dentro es el propio id.
    ///
    /// El juego no existe en disco, así que el escaneo no valida la ruta de instalación: lo que
    /// se comprueba es que el prefijo y el ejecutable llegan desde la configuración.
    #[test]
    fn heronite_lee_gamesconfig_por_juego_desde_el_directorio_real() {
        let hogar = HogarTemporal::nuevo("heronite");
        let base = hogar.ruta.join(".local/share/heronite");

        escribir(
            &base.join("sideload_apps/library.json"),
            r#"{"games":{"5WzVLqXjCNJWsvmPCz4M4N":{
                 "runner":"sideload",
                 "app_name":"5WzVLqXjCNJWsvmPCz4M4N",
                 "title":"eslabong",
                 "install":{"executable":"/home/jugador/Games/Eslabong/eslabong.exe",
                            "platform":"Windows","is_dlc":false},
                 "folder_name":"/home/jugador/Games/Eslabong",
                 "is_installed":true,"is_linux_native":false}}}"#,
        );
        // Un **segundo** juego con su propio fichero: si el adaptador leyera uno solo o se
        // quedara con el primero, este heredaría el prefijo de eslabong.
        escribir(
            &base.join("sideload_apps/library.json"),
            r#"{"games":{
                 "5WzVLqXjCNJWsvmPCz4M4N":{
                   "runner":"sideload","app_name":"5WzVLqXjCNJWsvmPCz4M4N","title":"eslabong",
                   "install":{"executable":"/home/jugador/Games/Eslabong/eslabong.exe","platform":"Windows","is_dlc":false},
                   "folder_name":"/home/jugador/Games/Eslabong","is_installed":true,"is_linux_native":false},
                 "OtRoJuEgO0000000000000":{
                   "runner":"sideload","app_name":"OtRoJuEgO0000000000000","title":"otro",
                   "install":{"executable":"/home/jugador/Games/Otro/otro.exe","platform":"Windows","is_dlc":false},
                   "folder_name":"/home/jugador/Games/Otro","is_installed":true,"is_linux_native":false}}}"#,
        );
        escribir(
            &base.join("GamesConfig/5WzVLqXjCNJWsvmPCz4M4N.json"),
            r#"{"5WzVLqXjCNJWsvmPCz4M4N":{
                 "wineVersion":{"bin":"/home/jugador/.local/share/Steam/compatibilitytools.d/proton-cachyos-10.0-20260102-slr-x86_64/proton",
                                "name":"proton-cachyos-10.0-20260102-slr-x86_64","type":"proton"},
                 "winePrefix":"/home/jugador/Games/Heronite/Prefixes/eslabong"}}"#,
        );
        escribir(
            &base.join("GamesConfig/OtRoJuEgO0000000000000.json"),
            r#"{"OtRoJuEgO0000000000000":{
                 "wineVersion":{"bin":"/usr/bin/wine","name":"wine-ge","type":"wine"},
                 "winePrefix":"/home/jugador/Games/Heronite/Prefixes/otro"}}"#,
        );

        let juegos = scan_heronite_games();

        let eslabong = juegos
            .iter()
            .find(|j| j.name == "eslabong")
            .expect("eslabong debe estar en el catálogo");
        assert_eq!(
            eslabong.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/eslabong")
        );
        assert_eq!(
            eslabong.exec.as_deref(),
            Some("/home/jugador/Games/Eslabong/eslabong.exe")
        );
        assert_eq!(
            eslabong.runtime_configurado.as_deref(),
            Some("proton-cachyos-10.0-20260102-slr-x86_64")
        );

        let otro = juegos
            .iter()
            .find(|j| j.name == "otro")
            .expect("otro juego");
        assert_eq!(
            otro.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heronite/Prefixes/otro")
        );
        assert_eq!(otro.runtime_configurado.as_deref(), Some("wine-ge"));
        // Cada uno con el suyo: no se cruzan.
        assert_ne!(eslabong.wine_prefix, otro.wine_prefix);
    }

    /// Heroic Epic con la estructura real: `GamesConfig/<app_name>.json`.
    #[test]
    fn heroic_lee_gamesconfig_desde_el_directorio_real() {
        let hogar = HogarTemporal::nuevo("heroic");
        let base = hogar.ruta.join(".config/heroic");

        // La carpeta de instalación debe existir: el escáner descarta las huérfanas.
        let instalado = hogar.ruta.join("Games/Heroic/TattooTycoon");
        fs::create_dir_all(&instalado).expect("instalación");

        escribir(
            &base.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"e75733d7dbb0463f9942ed6a2cd4acfb":{{
                     "app_name":"e75733d7dbb0463f9942ed6a2cd4acfb",
                     "title":"Tattoo Tycoon",
                     "install":{{"executable":"Tattoo Tycoon.exe",
                                 "install_path":"{}",
                                 "platform":"Windows","is_dlc":false}}}}}}"#,
                instalado.display()
            ),
        );
        escribir(
            &base.join("GamesConfig/e75733d7dbb0463f9942ed6a2cd4acfb.json"),
            r#"{"e75733d7dbb0463f9942ed6a2cd4acfb":{
                 "wineVersion":{"bin":"/usr/share/steam/compatibilitytools.d/proton-cachyos-slr/proton",
                                "name":"proton-cachyos-slr","type":"proton"},
                 "winePrefix":"/home/jugador/Games/Heroic/Prefixes/default/Tattoo Tycoon"}}"#,
        );

        let juegos = scan_heroic_epic_games(&base);

        let tattoo = juegos
            .iter()
            .find(|j| j.name == "Tattoo Tycoon")
            .expect("Tattoo Tycoon debe estar en el catálogo");
        assert_eq!(
            tattoo.wine_prefix.as_deref(),
            Some("/home/jugador/Games/Heroic/Prefixes/default/Tattoo Tycoon")
        );
        assert_eq!(
            tattoo.exec.as_deref(),
            Some(format!("{}/Tattoo Tycoon.exe", instalado.display()).as_str())
        );
        assert_eq!(
            tattoo.runtime_configurado.as_deref(),
            Some("proton-cachyos-slr")
        );
        assert_eq!(
            tattoo.id_de_lanzador.as_deref(),
            Some("epic-e75733d7dbb0463f9942ed6a2cd4acfb")
        );
        // Sin AppID de Steam: es de Epic.
        assert_eq!(tattoo.appid, None);
    }

    // ===================================================================================
    // [F19.2] Integración: los fallos de Amazon y Sideload llegan al estado de Heroic.
    //
    // Nota: las pruebas de integración de F19.2 se movieron a `pruebas_heroic_f192`, que
    // llama a `scan_heroic_en(&dir)` y **no** modifica `HOME`.
    // ===================================================================================
}


#[cfg(test)]
mod pruebas_escaneo_lanzadores {
    //! [F18-r8] Pruebas con **artefactos de disco reales** en directorios temporales:
    //! bases SQLite de verdad, JSON corruptos de verdad y configuraciones nativa y Flatpak
    //! simultáneas. Se llama al lector productivo; no se construyen estados a mano.
    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::fs;

    struct Home(std::path::PathBuf);

    impl Home {
        fn nuevo(etiqueta: &str) -> Self {
            let base = std::env::temp_dir().join(format!(
                "thoriapp-r8-lanz-{}-{}",
                etiqueta,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(&base).unwrap();
            Self(base)
        }
        /// Crea `~/.local/share/lutris/pga.db` con el esquema que espera el escáner.
        fn lutris(&self) -> std::path::PathBuf {
            let dir = self.0.join(".local/share/lutris");
            fs::create_dir_all(dir.join("games")).unwrap();
            let db = dir.join("pga.db");
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch(
                "CREATE TABLE games (
                    id INTEGER PRIMARY KEY,
                    name TEXT CHECK (name IS NOT NULL),
                    runner TEXT,
                    directory TEXT,
                    configpath TEXT,
                    service TEXT,
                    service_id TEXT,
                    installed INTEGER
                );",
            )
            .unwrap();
            drop(conn);
            dir
        }
        fn heroic(&self) -> std::path::PathBuf {
            let dir = self.0.join(".config/heroic");
            fs::create_dir_all(dir.join("legendaryConfig/legendary")).unwrap();
            fs::create_dir_all(dir.join("gog_store")).unwrap();
            dir
        }
        fn heronite(&self) -> std::path::PathBuf {
            let dir = self.0.join(".local/share/heronite");
            fs::create_dir_all(dir.join("store_cache")).unwrap();
            fs::create_dir_all(dir.join("local_library")).unwrap();
            dir
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn fila_lutris(dir: &Path, id: i64, nombre: &str, configpath: &str) {
        let conn = Connection::open(dir.join("pga.db")).unwrap();
        conn.execute(
            "INSERT INTO games (id, name, runner, directory, configpath, service, service_id, installed)
             VALUES (?1, ?2, 'linux', '/juego', ?3, NULL, NULL, 1)",
            rusqlite::params![id, nombre, configpath],
        )
        .unwrap();
    }

    /// 6. Lutris con base de datos **corrupta**: no es «no hay juegos».
    #[test]
    fn r8_lutris_db_corrupta_no_es_ausencia() {
        let h = Home::nuevo("lutris-corrupta");
        let dir = h.lutris();
        // Se sustituye la base por basura, que es lo que deja un disco a medias.
        fs::write(dir.join("pga.db"), b"no soy una base de datos sqlite").unwrap();
        // `find_lutris_dir` exige que exista `pga.db`; ya existe, y está rota.
        let r = scan_lutris_games_con_estado_en(&dir);
        assert!(
            r.estado.es_fallo(),
            "una base corrupta no puede pasar por biblioteca vacía: {:?}",
            r.estado
        );
    }

    /// 7. Lutris **correcto** con un juego instalado: se lee y la cobertura es completa.
    #[test]
    fn r8_lutris_correcta_lee_el_juego() {
        let h = Home::nuevo("lutris-ok");
        let dir = h.lutris();
        fila_lutris(&dir, 1, "Juego de Lutris", "1");
        fs::write(dir.join("games/1.yml"), "game:\n  exe: /juego/bin/juego\n").unwrap();
        let r = scan_lutris_games_con_estado_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "Juego de Lutris");
    }

    /// 7b. Lutris sin `.yml` del juego: la entrada se omite, pero eso no es un fallo de
    /// lectura (el registro está roto de origen, y es el comportamiento ya documentado).
    #[test]
    fn r8_lutris_yml_ausente_se_omite_sin_romper() {
        let h = Home::nuevo("lutris-sin-yml");
        let dir = h.lutris();
        fila_lutris(&dir, 2, "Sin yml", "2");
        let r = scan_lutris_games_con_estado_en(&dir);
        assert!(r.juegos.is_empty());
        assert_eq!(r.estado, EstadoDeFuente::Completa, "la consulta sí se pudo hacer");
    }

    /// 8. Heroic con catálogo Epic **corrupto** frente a ausente.
    #[test]
    fn r8_heroic_catalogo_corrupto_frente_a_ausente() {
        let h = Home::nuevo("heroic-corrupto");
        let dir = h.heroic();
        // Ausente: no es un fallo.
        let (_, estado_ausente) = scan_heroic_epic_games_con_estado(&dir);
        assert_eq!(estado_ausente, EstadoDeFuente::Ausente);

        // Corrupto: sí lo es.
        fs::write(
            dir.join("legendaryConfig/legendary/installed.json"),
            "{ esto no es json",
        )
        .unwrap();
        let (juegos, estado_roto) = scan_heroic_epic_games_con_estado(&dir);
        assert!(juegos.is_empty());
        assert!(
            matches!(estado_roto, EstadoDeFuente::NoDisponible { .. }),
            "un JSON corrupto no puede pasar por catálogo ausente: {:?}",
            estado_roto
        );
    }

    /// 9. GOG: `installed.json` **ausente** frente a **corrupto**.
    ///
    /// Era el defecto explícito: ambos acababan en `None`, y el corrupto activaba el mismo
    /// respaldo que el ausente.
    #[test]
    fn r8_gog_ausente_frente_a_corrupto() {
        let h = Home::nuevo("gog");
        let dir = h.heroic();
        let f = dir.join("gog_store/installed.json");

        assert!(matches!(
            load_gog_installed(&dir),
            EstadoGogInstalled::Ausente
        ));

        fs::write(&f, "{ roto").unwrap();
        match load_gog_installed(&dir) {
            EstadoGogInstalled::Ilegible(m) => assert!(m.contains("JSON")),
            otro => panic!("un installed.json corrupto debe distinguirse: {:?}", otro),
        }

        fs::write(&f, "{\"installed\": [{\"appName\": \"g1\", \"install_path\": \"/j\"}]}").unwrap();
        match load_gog_installed(&dir) {
            EstadoGogInstalled::Leido(m) => assert_eq!(m.get("g1").map(String::as_str), Some("/j")),
            otro => panic!("debe leerse: {:?}", otro),
        }
    }

    /// 9b. Un `installed.json` que existe y no trae lista tampoco inventa: es ilegible.
    #[test]
    fn r8_gog_sin_lista_es_ilegible() {
        let h = Home::nuevo("gog-sin-lista");
        let dir = h.heroic();
        fs::write(dir.join("gog_store/installed.json"), "{\"otra\": 1}").unwrap();
        assert!(matches!(
            load_gog_installed(&dir),
            EstadoGogInstalled::Ilegible(_)
        ));
    }

    /// 10. Heronite con catálogo ilegible.
    #[test]
    fn r8_heronite_catalogo_ilegible() {
        let h = Home::nuevo("heronite");
        let dir = h.heronite();
        let f = dir.join("store_cache/legendary_library.json");
        fs::write(&f, "{ roto").unwrap();
        let (entradas, fallo) = heronite_store_entries_con_estado(&f);
        assert!(entradas.is_empty());
        assert!(fallo.is_some(), "un catálogo ilegible debe informar");

        // Y uno válido no informa de fallo.
        fs::write(&f, "{\"games\": []}").unwrap();
        let (_, fallo) = heronite_store_entries_con_estado(&f);
        assert!(fallo.is_none());
    }

    /// 11. Nativa y Flatpak **simultáneas**: no se puede declarar completa si una falla.
    #[test]
    fn r8_nativa_y_flatpak_simultaneas() {
        use crate::cobertura::ResultadoDeEscaneo;
        let nativa = ResultadoDeEscaneo::completa(vec![1u8], vec!["nativa".into()]);
        let flatpak = ResultadoDeEscaneo::no_disponible(vec![], vec!["flatpak".into()], "sin leer");
        let c = ResultadoDeEscaneo::combinar(vec![nativa, flatpak]);
        assert!(c.estado.es_fallo());
        assert_eq!(c.juegos, vec![1], "lo leído se conserva");

        // Las dos bien: completa y con los dos juegos, sin fusionarlos.
        let a = ResultadoDeEscaneo::completa(vec![1u8], vec!["nativa".into()]);
        let b = ResultadoDeEscaneo::completa(vec![2u8], vec!["flatpak".into()]);
        let c = ResultadoDeEscaneo::combinar(vec![a, b]);
        assert_eq!(c.estado, EstadoDeFuente::Completa);
        assert_eq!(c.juegos, vec![1, 2]);
        assert_eq!(c.fuentes_consultadas.len(), 2);
    }

    /// 12. Fallo de configuración **opcional** que no afecta al catálogo de identidades.
    #[test]
    fn r8_fallo_opcional_no_degrada() {
        let h = Home::nuevo("opcional");
        let dir = h.heroic();
        // Catálogo válido; sin GameConfig, sin carátulas, sin prefijos Wine.
        fs::write(
            dir.join("legendaryConfig/legendary/installed.json"),
            "{}",
        )
        .unwrap();
        let (_, estado) = scan_heroic_epic_games_con_estado(&dir);
        assert_eq!(
            estado,
            EstadoDeFuente::Completa,
            "la falta de configuración opcional no es un fallo de cobertura"
        );
    }

}
/// [F19.2] Amazon y Sideload: distinguir ausencia legítima de fallo relevante.
///
/// Módulo **aislado**: no toca `HOME`. Cada prueba recibe un directorio temporal propio y
/// llama al escáner con esa ruta explícita, así que se ejecuta en paralelo sin candado.
/// Las pruebas de **integración** (estado conjunto de Heroic) necesitan `HOME`, porque
/// `scan_heroic_games_con_estado` descubre el directorio por ahí: viven en
/// `pruebas_integracion_adaptadores`, junto al `HogarTemporal` y el `CANDADO`.
#[cfg(test)]
mod pruebas_heroic_f192 {
    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::fs;

    /// Directorio temporal propio, borrado al salir. **No** toca `HOME`.
    struct Directorio(std::path::PathBuf);

    impl Directorio {
        fn nuevo(etiqueta: &str) -> Self {
            let ruta = std::env::temp_dir().join(format!(
                "thoriapp-f192-{}-{}-{}",
                etiqueta,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            fs::create_dir_all(&ruta).expect("directorio temporal");
            Self(ruta)
        }
        fn dir(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Directorio {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Escribe `cuerpo` en `dir/ruta`, creando las carpetas intermedias.
    fn poner(dir: &Path, ruta: &str, cuerpo: &str) {
        let f = dir.join(ruta);
        if let Some(p) = f.parent() {
            fs::create_dir_all(p).expect("carpetas");
        }
        fs::write(&f, cuerpo).expect("fichero");
    }

    // ===================================================================================
    // F19.2 — Amazon y Sideload: distinguir ausencia legítima de fallo relevante.
    //
    // Antes de la corrección, `scan_heroic_amazon_games` y `scan_heroic_sideload_games`
    // devolvían solo `Vec<ExternalGame>`: no había canal para informar de nada, así que un
    // catálogo corrupto, inaccesible o con estructura incompatible era indistinguible de
    // «esta tienda no tiene juegos». La cobertura se quedaba en `Completa`.
    // ===================================================================================

    /// A1 — Amazon: los ficheros opcionales ausentes no son fallo.
    #[test]
    fn f192_amazon_ausente_no_es_fallo() {
        let d = Directorio::nuevo("a1");
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "la ausencia legítima no informa: {:?}", fallos);
    }

    /// A2 — Amazon: objeto válido vacío no degrada ni informa.
    #[test]
    fn f192_amazon_objeto_vacio() {
        let d = Directorio::nuevo("a2");
        poner(d.dir(), "nile_config/nile/installed.json", "{}");
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "un catálogo válido vacío no es fallo: {:?}", fallos);
    }

    /// A3 — Amazon: array válido vacío tampoco.
    #[test]
    fn f192_amazon_array_vacio() {
        let d = Directorio::nuevo("a3");
        poner(d.dir(), "store/amazon/library.json", "[]");
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "un array válido vacío no es fallo: {:?}", fallos);
    }

    /// A4 — Amazon: JSON corrupto **sí** informa (y no pasa por ausente).
    #[test]
    fn f192_amazon_json_corrupto() {
        let d = Directorio::nuevo("a4");
        poner(d.dir(), "amazonStore/library.json", "{ esto no es json");
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty());
        assert_eq!(fallos.len(), 1, "un único fichero roto: {:?}", fallos);
        assert!(fallos[0].contains("Amazon"), "el motivo nombra la tienda: {}", fallos[0]);
        assert!(
            fallos[0].contains("library.json"),
            "el motivo nombra el fichero: {}",
            fallos[0]
        );
        assert!(
            fallos[0].contains("JSON inválido"),
            "el motivo dice la naturaleza: {}",
            fallos[0]
        );
    }

    /// A5 — Amazon: JSON válido con forma no admitida = estructura incompatible.
    #[test]
    fn f192_amazon_estructura_incompatible() {
        let d = Directorio::nuevo("a5");
        poner(d.dir(), "store/amazon/library.json", "\"texto\"");
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(
            fallos[0].contains("estructura incompatible"),
            "no es un catálogo vacío: {}",
            fallos[0]
        );
    }

    /// A6 — Amazon: fichero inaccesible **sí** informa como ilegible, no como ausente.
    #[test]
    #[cfg(unix)]
    fn f192_amazon_archivo_inaccesible() {
        use std::os::unix::fs::PermissionsExt;
        let d = Directorio::nuevo("a6");
        poner(d.dir(), "store/amazon/library.json", "{}");
        let f = d.dir().join("store/amazon/library.json");
        let original = fs::metadata(&f).unwrap().permissions();
        fs::set_permissions(&f, fs::Permissions::from_mode(0o000)).unwrap();

        // Si el entorno puede leer pese a los permisos (root), el escenario no es
        // reproducible y se declara en lugar de fingir que pasó.
        match fs::read_to_string(&f) {
            Ok(_) => {
                fs::set_permissions(&f, original).unwrap();
                eprintln!(
                    "OMITIDA f192_amazon_archivo_inaccesible: el entorno puede leer un \
                     fichero 000; no se reproduce EACCES"
                );
                return;
            }
            Err(_) => {}
        }

        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        fs::set_permissions(&f, original).unwrap();

        assert!(juegos.is_empty());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(
            fallos[0].contains("no se pudo leer"),
            "un fichero sin permisos no es ausencia: {}",
            fallos[0]
        );
    }

    /// A7 — Amazon: entradas válidas e inválidas en el mismo archivo, conservando válidas.
    #[test]
    fn f192_amazon_entradas_mezcladas() {
        // A7 — Tres desenlaces distintos en un mismo catálogo:
        //   `bueno`            → juego válido, se conserva
        //   `sin_titulo`       → entrada malformada, se informa (antes desaparecía en silencio)
        //   `sin_id`           → malformada: no se inventa un id vacío
        //   `carpeta_borrada`  → exclusión legítima, no degrada
        let d = Directorio::nuevo("a7");
        poner(
            d.dir(),
            "nile_config/nile/installed.json",
            r#"{
                "bueno": {"title": "Juego Bueno", "install_path": "/tmp"},
                "sin_titulo": {"install_path": "/tmp"},
                "carpeta_borrada": {"title": "Fantasma", "install_path": "/no/existe/jamas"}
            }"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert_eq!(juegos.len(), 1, "solo la entrada válida: {:?}", juegos.len());
        assert_eq!(juegos[0].name, "Juego Bueno");

        // Una entrada malformada **sí** es un fallo y se informa una sola vez.
        assert_eq!(
            fallos.len(),
            1,
            "la entrada sin título debe informarse: {:?}",
            fallos
        );
        // La posición es la del recorrido del mapa, que es ordenado por clave
        // (`carpeta_borrada`, `bueno`, `sin_titulo`): por eso `sin_titulo` es la 3.
        assert!(
            fallos[0].contains("entrada 3") && fallos[0].contains("título"),
            "el motivo sitúa la entrada y dice qué falla: {:?}",
            fallos
        );
        // La exclusión legítima no se convierte en fallo.
        assert!(
            !fallos.iter().any(|f| f.contains("Fantasma")),
            "la carpeta borrada es exclusión legítima: {:?}",
            fallos
        );
    }

    /// A7b — Amazon: un array sin identificador no genera `amazon-` vacío.
    #[test]
    fn f192_amazon_array_sin_id_no_inventa_identidad() {
        let d = Directorio::nuevo("a7b");
        poner(
            d.dir(),
            "amazonStore/library.json",
            r#"[{"title": "Sin Id", "install_path": "/tmp"}]"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(
            juegos.is_empty(),
            "no se inventa una identidad: {:?}",
            juegos.iter().map(|j| &j.name).collect::<Vec<_>>()
        );
        assert_eq!(fallos.len(), 1, "se informa: {:?}", fallos);
        assert!(
            fallos[0].contains("identificador"),
            "el motivo dice que falta el id: {:?}",
            fallos
        );
    }

    /// A7c — Amazon: escalares y `null` en el array no son juegos.
    #[test]
    fn f192_amazon_escalares_no_son_juegos() {
        let d = Directorio::nuevo("a7c");
        poner(
            d.dir(),
            "amazonStore/library.json",
            r#"["texto", 42, null, true, {"id": "ok", "title": "Bueno", "install_path": "/tmp"}]"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert_eq!(juegos.len(), 1, "solo el objeto válido: {:?}", juegos.len());
        assert_eq!(juegos[0].name, "Bueno");
        assert_eq!(fallos.len(), 4, "cuatro entradas malformadas: {:?}", fallos);
        for f in &fallos {
            assert!(
                f.contains("no es un objeto"),
                "la naturaleza es la esperada: {:?}",
                f
            );
        }
    }

    /// A7d — Amazon: un título presente pero inservible es malformado, no un juego.
    #[test]
    fn f192_amazon_titulo_invalido() {
        let d = Directorio::nuevo("a7d");
        poner(
            d.dir(),
            "amazonStore/library.json",
            r#"{"a": {"title": "", "install_path": "/tmp"}, "b": {"title": 7}}"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty(), "ningún juego válido: {:?}", juegos.len());
        assert_eq!(fallos.len(), 2, "dos entradas malformadas: {:?}", fallos);
    }

    /// A7e — Amazon: ruta de instalación inaccesible ≠ ruta inexistente.
    #[test]
    fn f192_amazon_ruta_inaccesible_no_es_ausencia() {
        let d = Directorio::nuevo("a7e");
        let cerrada = d.dir().join("cerrada");
        fs::create_dir_all(&cerrada).expect("cerrada");
        let mut perms = fs::metadata(&cerrada).expect("meta").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o000);
        fs::set_permissions(&cerrada, perms).expect("chmod");
        // Sin permiso de ejecución no se puede consultar el hijo.
        let inaccesible = cerrada.join("juego");
        if fs::metadata(&inaccesible).is_ok() {
            println!("OMITIDA a7e: el entorno puede leer igualmente");
            let mut p = fs::metadata(&cerrada).expect("meta").permissions();
            std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
            let _ = fs::set_permissions(&cerrada, p);
            return;
        }
        poner(
            d.dir(),
            "amazonStore/library.json",
            &format!(
                r#"{{"ok": {{"title": "Bueno", "install_path": "/tmp"}},
                     "raro": {{"title": "Raro", "install_path": "{}"}}}}"#,
                inaccesible.display()
            ),
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        let mut p = fs::metadata(&cerrada).expect("meta").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
        let _ = fs::set_permissions(&cerrada, p);

        assert_eq!(juegos.len(), 1, "el juego accesible se conserva: {:?}", juegos.len());
        assert_eq!(
            fallos.len(),
            1,
            "la ruta inaccesible se informa, no se toma por borrada: {:?}",
            fallos
        );
        assert!(
            fallos[0].contains("no se pudo comprobar"),
            "el motivo distingue inaccesible: {:?}",
            fallos
        );
    }

    /// A7f — Amazon: el motivo no vuelca el contenido del catálogo.
    #[test]
    fn f192_motivo_no_expone_contenido() {
        let d = Directorio::nuevo("a7f");
        poner(
            d.dir(),
            "amazonStore/library.json",
            r#"{"a": {"title": "", "secreto": "clave-privada-123"}}"#,
        );
        let (_, fallos) = scan_heroic_amazon_games(d.dir());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(
            !fallos[0].contains("clave-privada-123") && !fallos[0].contains("secreto"),
            "el motivo no expone el contenido: {:?}",
            fallos
        );
        assert!(
            fallos[0].contains("amazonStore/library.json"),
            "pero sí el fichero relativo: {:?}",
            fallos
        );
    }

    /// A8 — Amazon: un fichero corrupto y otro válido ⇒ se conserva el válido.
    #[test]
    fn f192_amazon_uno_corrupto_otro_valido() {
        let d = Directorio::nuevo("a8");
        poner(d.dir(), "amazonStore/library.json", "{ roto");
        poner(
            d.dir(),
            "store/amazon/library.json",
            r#"[{"id": "a2", "title": "De Array", "install_path": "/tmp"}]"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert_eq!(juegos.len(), 1, "no se interrumpe el escaneo: {:?}", juegos.len());
        assert_eq!(juegos[0].name, "De Array");
        assert_eq!(fallos.len(), 1, "el corrupto sí informa: {:?}", fallos);
    }

    /// A9 — Amazon: ambos formatos producen la misma identidad estructurada.
    #[test]
    fn f192_amazon_ambos_formatos_conservan_identidad() {
        let d = Directorio::nuevo("a9");
        poner(
            d.dir(),
            "nile_config/nile/installed.json",
            r#"{"mismo": {"title": "Objeto", "install_path": "/tmp"}}"#,
        );
        poner(
            d.dir(),
            "amazonStore/library.json",
            r#"[{"id": "mismo", "title": "Array", "install_path": "/tmp"}]"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(fallos.is_empty(), "{:?}", fallos);
        assert_eq!(juegos.len(), 2, "cada fichero aporta su entrada");
        for j in &juegos {
            assert_eq!(j.id_de_lanzador.as_deref(), Some("amazon-mismo"));
            assert_eq!(
                j.juego_id.as_deref(),
                Some("heroic:amazon:amazon-mismo"),
                "la identidad de Amazon no cambia"
            );
            assert_eq!(j.origen_tienda.as_deref(), Some("amazon"));
        }
    }

    /// A10 — Amazon: exclusión legítima (carpeta borrada) sin degradar cobertura.
    #[test]
    fn f192_amazon_exclusion_legitima() {
        let d = Directorio::nuevo("a10");
        poner(
            d.dir(),
            "store/amazon/library.json",
            r#"[{"id": "x", "title": "Borrado", "install_path": "/no/existe"}]"#,
        );
        let (juegos, fallos) = scan_heroic_amazon_games(d.dir());
        assert!(juegos.is_empty());
        assert!(
            fallos.is_empty(),
            "un juego desinstalado no es un fallo de lectura: {:?}",
            fallos
        );
    }

    /// S1 — Sideload: archivo opcional ausente no es fallo.
    #[test]
    fn f192_sideload_ausente() {
        let d = Directorio::nuevo("s1");
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "{:?}", fallos);
    }

    /// S2 — Sideload: `{"games": []}` válido y vacío no informa.
    #[test]
    fn f192_sideload_vacio() {
        let d = Directorio::nuevo("s2");
        poner(d.dir(), "sideload_apps/library.json", r#"{"games": []}"#);
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "{:?}", fallos);
    }

    /// S3 — Sideload: JSON corrupto informa.
    #[test]
    fn f192_sideload_corrupto() {
        let d = Directorio::nuevo("s3");
        poner(d.dir(), "sideload_apps/library.json", "{ roto");
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert!(juegos.is_empty());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(fallos[0].contains("Sideload"), "{}", fallos[0]);
        assert!(fallos[0].contains("JSON inválido"), "{}", fallos[0]);
    }

    /// S4 — Sideload: `games` ausente o de tipo incorrecto = estructura incompatible.
    #[test]
    fn f192_sideload_estructura_incompatible() {
        for (caso, cuerpo) in [
            ("sin games", r#"{"otra": 1}"#),
            ("games no es array", r#"{"games": {"a": 1}}"#),
            ("games es texto", r#"{"games": "x"}"#),
        ] {
            let d = Directorio::nuevo("s4");
            poner(d.dir(), "sideload_apps/library.json", cuerpo);
            let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
            assert!(juegos.is_empty(), "{}", caso);
            assert_eq!(fallos.len(), 1, "{}: {:?}", caso, fallos);
            assert!(
                fallos[0].contains("estructura incompatible"),
                "{}: {}",
                caso,
                fallos[0]
            );
        }
    }

    /// S5 — Sideload: archivo inaccesible informa como ilegible.
    #[test]
    #[cfg(unix)]
    fn f192_sideload_inaccesible() {
        use std::os::unix::fs::PermissionsExt;
        let d = Directorio::nuevo("s5");
        poner(d.dir(), "sideload_apps/library.json", r#"{"games": []}"#);
        let f = d.dir().join("sideload_apps/library.json");
        let original = fs::metadata(&f).unwrap().permissions();
        fs::set_permissions(&f, fs::Permissions::from_mode(0o000)).unwrap();

        match fs::read_to_string(&f) {
            Ok(_) => {
                fs::set_permissions(&f, original).unwrap();
                eprintln!(
                    "OMITIDA f192_sideload_inaccesible: el entorno puede leer un fichero \
                     000; no se reproduce EACCES"
                );
                return;
            }
            Err(_) => {}
        }

        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        fs::set_permissions(&f, original).unwrap();
        assert!(juegos.is_empty());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(
            fallos[0].contains("no se pudo leer"),
            "no es ausencia: {}",
            fallos[0]
        );
    }

    /// S6 — Sideload: entradas válidas e inválidas mezcladas; se conservan las válidas.
    #[test]
    fn f192_sideload_entradas_mezcladas() {
        // S6 — Cuatro desenlaces distintos en el mismo catálogo:
        //   `bueno` / `sin_is_installed` → juegos válidos (campo ausente = instalado)
        //   escalares y objetos incompletos → malformados, se informan
        //   `malo`                        → exclusión legítima (carpeta borrada)
        let d = Directorio::nuevo("s6");
        poner(
            d.dir(),
            "sideload_apps/library.json",
            r#"{"games": [
                {"app_name": "bueno", "title": "Bueno", "folder_name": "/tmp"},
                {"app_name": "malo", "title": "Malo", "folder_name": "/no/existe/jamas"},
                "texto",
                null,
                {},
                {"title": "Sin app_name"}
            ]}"#,
        );
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert_eq!(juegos.len(), 1, "solo el juego válido: {:?}", juegos.len());
        assert_eq!(juegos[0].name, "Bueno");

        // Cuatro entradas realmente malformadas; la carpeta borrada no está entre ellas.
        assert_eq!(
            fallos.len(),
            4,
            "cada entrada malformada se informa: {:?}",
            fallos
        );
        assert!(
            !fallos.iter().any(|f| f.contains("Malo")),
            "la carpeta borrada es exclusión legítima, no fallo: {:?}",
            fallos
        );
        let texto = fallos.join(" | ");
        assert!(texto.contains("entrada 3") && texto.contains("no es un objeto"));
        assert!(texto.contains("entrada 5") && texto.contains("no es un objeto"));
        assert!(texto.contains("identificador"));
    }

    /// S6b — Sideload: los escalares, `null` y los objetos vacíos nunca son juegos.
    #[test]
    fn f192_sideload_escalares_no_son_juegos() {
        let d = Directorio::nuevo("s6b");
        poner(
            d.dir(),
            "sideload_apps/library.json",
            r#"{"games": [17, true, [], null, {}, {"app_name": "ok"}]}"#,
        );
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert_eq!(juegos.len(), 1, "solo el válido: {:?}", juegos.len());
        assert_eq!(juegos[0].name, "ok", "sin title, se usa app_name");
        assert_eq!(fallos.len(), 5, "cinco malformadas: {:?}", fallos);
    }

    /// S6c — Sideload: el motivo no expone el contenido de la entrada.
    #[test]
    fn f192_motivo_sideload_no_expone_contenido() {
        let d = Directorio::nuevo("s6c");
        poner(
            d.dir(),
            "sideload_apps/library.json",
            r#"{"games": [{"app_name": "privado-xyz", "is_installed": "si-raro"}]}"#,
        );
        let (_, fallos) = scan_heroic_sideload_games(d.dir());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(
            !fallos[0].contains("si-raro") && !fallos[0].contains("privado-xyz"),
            "el motivo no expone el valor ni el id privado: {:?}",
            fallos
        );
        assert!(
            fallos[0].contains("sideload_apps/library.json"),
            "pero sí el fichero relativo: {:?}",
            fallos
        );
    }

    /// S6d — Sideload: ruta inaccesible ≠ ruta inexistente.
    #[test]
    fn f192_sideload_ruta_inaccesible_no_es_ausencia() {
        let d = Directorio::nuevo("s6d");
        let cerrada = d.dir().join("cerrada");
        fs::create_dir_all(&cerrada).expect("cerrada");
        let mut perms = fs::metadata(&cerrada).expect("meta").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o000);
        fs::set_permissions(&cerrada, perms).expect("chmod");
        let inaccesible = cerrada.join("juego");
        if fs::metadata(&inaccesible).is_ok() {
            println!("OMITIDA s6d: el entorno puede leer igualmente");
            let mut p = fs::metadata(&cerrada).expect("meta").permissions();
            std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
            let _ = fs::set_permissions(&cerrada, p);
            return;
        }
        poner(
            d.dir(),
            "sideload_apps/library.json",
            &format!(
                r#"{{"games": [{{"app_name": "ok", "folder_name": "/tmp"}},
                              {{"app_name": "raro", "folder_name": "{}"}}]}}"#,
                inaccesible.display()
            ),
        );
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        let mut p = fs::metadata(&cerrada).expect("meta").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
        let _ = fs::set_permissions(&cerrada, p);

        assert_eq!(juegos.len(), 1, "el accesible se conserva: {:?}", juegos.len());
        assert_eq!(
            fallos.len(),
            1,
            "la ruta inaccesible no se toma por borrada: {:?}",
            fallos
        );
        assert!(
            fallos[0].contains("no se pudo comprobar"),
            "se distingue inaccesible: {:?}",
            fallos
        );
    }

    /// S7 — Sideload: juego legítimamente desinstalado (`is_installed: false`) se excluye
    /// sin informar de fallo.
    #[test]
    fn f192_sideload_desinstalado() {
        let d = Directorio::nuevo("s7");
        poner(
            d.dir(),
            "sideload_apps/library.json",
            r#"{"games": [
                {"app_name": "ido", "title": "Ido", "is_installed": false, "folder_name": "/tmp"}
            ]}"#,
        );
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "desinstalar no es un fallo: {:?}", fallos);
    }

    /// S8 — Sideload: campos opcionales y fallbacks admitidos se conservan.
    #[test]
    fn f192_sideload_campos_opcionales() {
        let d = Directorio::nuevo("s8");
        // Sin `title`: cae al `app_name`. Sin `is_installed`: se supone instalado.
        // Sin `folder_name`: no hay ruta, pero la entrada es válida.
        poner(
            d.dir(),
            "sideload_apps/library.json",
            r#"{"games": [{"app_name": "sin_titulo"}]}"#,
        );
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert!(fallos.is_empty(), "{:?}", fallos);
        assert_eq!(juegos.len(), 1);
        assert_eq!(juegos[0].name, "sin_titulo", "fallback de título");
        assert_eq!(juegos[0].install_path, None);
        assert_eq!(
            juegos[0].juego_id.as_deref(),
            Some("heroic:sideload:sin_titulo"),
            "la identidad de sideload no cambia"
        );
        assert_eq!(juegos[0].runner.as_deref(), Some("sideloaded"));
    }

    /// S9 — Sideload: `is_installed` malformado no se toma como evidencia válida.
    ///
    /// Antes, `as_bool().unwrap_or(true)` hacía que un valor roto contara como
    /// **instalado**. Ahora se omite la entrada y se informa.
    #[test]
    fn f192_sideload_is_installed_malformado() {
        let d = Directorio::nuevo("s9");
        poner(
            d.dir(),
            "sideload_apps/library.json",
            r#"{"games": [
                {"app_name": "roto", "title": "Roto", "is_installed": "si", "folder_name": "/tmp"},
                {"app_name": "bueno", "title": "Bueno", "is_installed": true, "folder_name": "/tmp"}
            ]}"#,
        );
        let (juegos, fallos) = scan_heroic_sideload_games(d.dir());
        assert_eq!(juegos.len(), 1, "solo el booleano válido: {:?}", juegos.len());
        assert_eq!(juegos[0].name, "Bueno");
        assert_eq!(fallos.len(), 1, "el malformado informa: {:?}", fallos);
        assert!(
            fallos[0].contains("is_installed no booleano"),
            "{}",
            fallos[0]
        );
    }



    // ===================================================================================
    // Integración [F19.2]: los fallos de Amazon y Sideload llegan al estado de Heroic.
    //
    // Se llama a `scan_heroic_en(&dir)`, el lector productivo por directorio explícito.
    // **No** se toca `HOME`: estas pruebas no compiten con las que sí lo hacen ni necesitan
    // serializarse con un candado global.
    // ===================================================================================

    /// I1 — Amazon corrupto + otra tienda válida ⇒ cobertura Parcial y juegos conservados.
    #[test]
    fn f192_integracion_amazon_corrupto() {
        let d = Directorio::nuevo("i1");
        let dir = d.dir();
        poner(
            dir,
            "legendaryConfig/legendary/installed.json",
            r#"{"epic1": {"title": "Epic Uno", "install_path": "/tmp"}}"#,
        );
        poner(dir, "amazonStore/library.json", "{ roto");
        let r = scan_heroic_en(dir);
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "un Amazon corrupto degrada a Parcial: {:?}",
            r.estado
        );
        assert!(
            r.juegos.iter().any(|j| j.name == "Epic Uno"),
            "los juegos válidos se conservan: {:?}",
            r.juegos.iter().map(|j| &j.name).collect::<Vec<_>>()
        );
    }

    /// I2 — Sideload corrupto + otra tienda válida ⇒ Parcial y juegos conservados.
    #[test]
    fn f192_integracion_sideload_corrupto() {
        let d = Directorio::nuevo("i2");
        let dir = d.dir();
        poner(
            dir,
            "legendaryConfig/legendary/installed.json",
            r#"{"epic1": {"title": "Epic Uno", "install_path": "/tmp"}}"#,
        );
        poner(dir, "sideload_apps/library.json", "{ roto");
        let r = scan_heroic_en(dir);
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "un Sideload corrupto degrada a Parcial: {:?}",
            r.estado
        );
        assert!(r.juegos.iter().any(|j| j.name == "Epic Uno"));
    }

    /// I3 — Amazon y Sideload ausentes legítimamente: la cobertura **no** se degrada.
    ///
    /// Es la regresión central: antes, la ausencia de estos catálogos era indistinguible
    /// de un fallo, y el estado no podía reflejar ninguno de los dos casos.
    #[test]
    fn f192_integracion_ausentes_no_degradan() {
        let d = Directorio::nuevo("i3");
        let dir = d.dir();
        poner(
            dir,
            "legendaryConfig/legendary/installed.json",
            r#"{"epic1": {"title": "Epic Uno", "install_path": "/tmp"}}"#,
        );
        let r = scan_heroic_en(dir);
        assert_eq!(
            r.estado,
            EstadoDeFuente::Completa,
            "sin Amazon ni Sideload no hay nada que degradar: {:?}",
            r.estado
        );
        assert!(r.juegos.iter().any(|j| j.name == "Epic Uno"));
    }

    /// I4 — Errores simultáneos de Amazon y Sideload: **ambos** motivos se conservan.
    #[test]
    fn f192_integracion_ambos_fallos() {
        let d = Directorio::nuevo("i4");
        let dir = d.dir();
        poner(dir, "amazonStore/library.json", "{ roto");
        poner(dir, "sideload_apps/library.json", "{ roto");
        let r = scan_heroic_en(dir);
        let motivo = match &r.estado {
            EstadoDeFuente::Parcial { motivo } => motivo.clone(),
            otro => panic!("se esperaba Parcial: {:?}", otro),
        };
        assert!(motivo.contains("Amazon"), " motivo: {}", motivo);
        assert!(motivo.contains("Sideload"), " motivo: {}", motivo);
    }

    /// I5 — Las identidades y datos de las entradas válidas no cambian.
    #[test]
    fn f192_integracion_identidades_conservadas() {
        let d = Directorio::nuevo("i5");
        let dir = d.dir();
        poner(
            dir,
            "amazonStore/library.json",
            r#"[{"id": "amz", "title": "De Amazon", "install_path": "/tmp"}]"#,
        );
        poner(
            dir,
            "sideload_apps/library.json",
            r#"{"games": [{"app_name": "side", "title": "De Sideload", "folder_name": "/tmp"}]}"#,
        );
        let r = scan_heroic_en(dir);
        let amazon = r
            .juegos
            .iter()
            .find(|j| j.name == "De Amazon")
            .expect("Amazon presente");
        assert_eq!(amazon.id_de_lanzador.as_deref(), Some("amazon-amz"));
        assert_eq!(amazon.juego_id.as_deref(), Some("heroic:amazon:amazon-amz"));
        assert_eq!(amazon.origen_tienda.as_deref(), Some("amazon"));
        assert_eq!(amazon.launcher, "heroic");

        let side = r
            .juegos
            .iter()
            .find(|j| j.name == "De Sideload")
            .expect("Sideload presente");
        assert_eq!(side.id_de_lanzador.as_deref(), Some("side"));
        assert_eq!(side.juego_id.as_deref(), Some("heroic:sideload:side"));
        assert_eq!(side.origen_tienda.as_deref(), Some("sideload"));
        assert_eq!(side.runner.as_deref(), Some("sideloaded"));
    }

    /// I6 — Las regresiones de Epic y GOG siguen intactas (comprobación de humo: el
    /// contrato de estado por tienda no se ha visto afectado por el cambio).
    #[test]
    fn f192_integracion_epic_y_gog_intactos() {
        let d = Directorio::nuevo("i6");
        let dir = d.dir();
        poner(
            dir,
            "legendaryConfig/legendary/installed.json",
            r#"{"epic1": {"title": "Epic Uno", "install_path": "/tmp"}}"#,
        );
        let (epic, estado_epic) = scan_heroic_epic_games_con_estado(&dir);
        assert_eq!(estado_epic, EstadoDeFuente::Completa);
        assert_eq!(epic.len(), 1);

        // GOG corrupto sigue distinguiéndose de ausente.
        assert!(matches!(
            load_gog_installed(&dir),
            EstadoGogInstalled::Ausente
        ));
        poner(dir, "gog_store/installed.json", "{ roto");
        assert!(matches!(
            load_gog_installed(&dir),
            EstadoGogInstalled::Ilegible(_)
        ));
    }
}

#[cfg(test)]
mod pruebas_heronite_f194 {
    //! F19.4 — Cobertura y ausencia del escáner **nativo** de Heronite.
    //!
    //! Vive en su propio módulo para no mezclarse con las pruebas de fases anteriores. La
    //! mayoría llama a `heronite_scan_en(data_dir)`, que recibe la ruta: así no se toca
    //! `HOME` ni se compite por la variable global del proceso.

    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::fs;

    /// Datos de Heronite en un directorio temporal propio de la prueba.
    fn datos_heronite(etiqueta: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f194-{}-{}-{}",
            etiqueta,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("store_cache")).unwrap();
        fs::create_dir_all(base.join("local_library")).unwrap();
        base
    }

    fn escribir_catalogo(data_dir: &Path, rel: &str, cuerpo: &str) {
        let f = data_dir.join(rel);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, cuerpo).unwrap();
    }

    /// Un juego válido de la tienda `sideload` con su carpeta real y un `.exe` dentro.
    fn juego_sideload(data_dir: &Path, clave: &str, titulo: &str) -> String {
        let carpeta = data_dir.join(format!("juegos/{}", clave));
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        serde_json::json!({
            "runner": "sideload",
            "app_name": clave,
            "title": titulo,
            "is_installed": true,
            "install": {
                "install_path": carpeta.display().to_string(),
                "executable": "juego.exe"
            }
        })
        .to_string()
    }

    /// T1 · Sin instalación nativa: `Ausente`, no un fallo.
    #[test]
    fn f194_t1_sin_instalacion_es_ausente() {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f194-inexistente-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let r = heronite_scan_en(&base);
        assert_eq!(r.estado, EstadoDeFuente::Ausente);
        assert!(r.juegos.is_empty());
        assert!(!r.estado.es_fallo());
    }

    /// T2 · Directorio de datos que **existe** pero no es un directorio.
    ///
    /// `fs::metadata` devuelve `Ok` y el fallo se decide por el tipo, que es una rama
    /// **distinta** de la de `PermissionDenied` (alli `metadata` devuelve `Err`). Ambas
    /// ramas deben producir el mismo estado esperado —`NoDisponible`, nunca `Ausente`—, pero
    /// no se recorren por el mismo camino. El caso EACCES real se ejerce en T11.
    #[test]
    fn f194_t2_directorio_de_datos_que_no_es_directorio_no_es_ausente() {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f194-archivo-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(base.parent().unwrap()).unwrap();
        fs::write(&base, b"no soy un directorio").unwrap();

        // El tipo se decide tras un `Ok`, no tras un `Err`: escenario distinto de EACCES.
        assert!(fs::metadata(&base).is_ok(), "metadata funciona; falla el tipo");

        let r = heronite_scan_en(&base);
        assert_ne!(
            r.estado,
            EstadoDeFuente::Ausente,
            "existir y no poder mirarse no es no tener Heronite"
        );
        assert!(r.estado.es_fallo());
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }));
        assert!(r.juegos.is_empty());
        let _ = fs::remove_file(&base);
    }

    /// T3 · Instalación sin catálogos: `Completa` con cero juegos. Cero no es avería.
    #[test]
    fn f194_t3_sin_catalogos_es_completa_y_vacia() {
        let dir = datos_heronite("sin-catalogos");
        let r = heronite_scan_en(&dir);
        assert_eq!(
            r.estado,
            EstadoDeFuente::Completa,
            "un directorio presente y vacío está consultado, no averiado"
        );
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    /// T4 · Juego válido con su catálogo entero: `Completa`.
    #[test]
    fn f194_t4_catalogo_entero_es_completa() {
        let dir = datos_heronite("completa");
        let entrada = juego_sideload(&dir, "soulmask", "Soulmask");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", entrada),
        );

        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "Soulmask");
        assert_eq!(r.fuentes_consultadas.len(), 1, "una sola fuente nativa");
        let _ = fs::remove_dir_all(&dir);
    }

    /// T5 · Un catálogo ilegible y otro entero: `Parcial`, y el juego válido **se conserva**.
    #[test]
    fn f194_t5_un_catalogo_roto_y_otro_entero_es_parcial() {
        let dir = datos_heronite("parcial");
        let entrada = juego_sideload(&dir, "dune", "Dune Awakening");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", entrada),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{ roto");

        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }));
        assert_eq!(r.juegos.len(), 1, "lo leído no se pierde por lo roto");
        assert_eq!(r.juegos[0].name, "Dune Awakening");
        let _ = fs::remove_dir_all(&dir);
    }

    /// T6 · Todos los catálogos presentes fallan: `NoDisponible`, nunca `Ausente`.
    #[test]
    fn f194_t6_todos_los_catalogos_rotos_es_no_disponible() {
        let dir = datos_heronite("no-disponible");
        escribir_catalogo(&dir, "sideload_apps/library.json", "{ roto");
        escribir_catalogo(&dir, "store_cache/gog_library.json", "tampoco");

        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }));
        assert!(
            r.estado.es_fallo(),
            "Heronite está instalado y no se pudo leer: es un fallo declarado"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// T7 · Catálogo con estructura no reconocida: no es un catálogo vacío.
    #[test]
    fn f194_t7_estructura_desconocida_degrada_la_cobertura() {
        for (etiqueta, cuerpo) in [
            ("sin-clave", r#"{"otra": []}"#),
            ("null", r#"{"games": null}"#),
            ("escalar", r#"{"games": 7}"#),
            ("library-null", r#"{"library": null}"#),
        ] {
            let dir = datos_heronite(etiqueta);
            escribir_catalogo(&dir, "sideload_apps/library.json", cuerpo);
            let r = heronite_scan_en(&dir);
            assert!(
                matches!(r.estado, EstadoDeFuente::NoDisponible { .. }),
                "{}: {:?} no es un catálogo vacío",
                etiqueta,
                cuerpo
            );
            let _ = fs::remove_dir_all(&dir);
        }

        // Un objeto y un array **vacíos** sí son válidos: catálogo vacío, no roto.
        for (etiqueta, cuerpo) in [
            ("games-vacio", r#"{"games": {}}"#),
            ("library-vacio", r#"{"library": []}"#),
        ] {
            let dir = datos_heronite(etiqueta);
            escribir_catalogo(&dir, "sideload_apps/library.json", cuerpo);
            let r = heronite_scan_en(&dir);
            assert_eq!(
                r.estado,
                EstadoDeFuente::Completa,
                "{}: vacío literal es un catálogo consultado",
                etiqueta
            );
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// T8 · Catálogo **presente** pero no consultable (directorio): falla, no es ausente.
    #[test]
    fn f194_t8_catalogo_que_no_es_archivo_degrada() {
        let dir = datos_heronite("catalogo-directorio");
        fs::create_dir_all(dir.join("store_cache/gog_library.json")).unwrap();

        let files = heronite_library_files(&dir);
        assert_eq!(files.len(), 1, "existe: entra en el inventario");
        assert!(
            files[0].motivo_de_metadata.is_some(),
            "un directorio con nombre de catálogo no se abre"
        );

        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    /// T9 · Entrada inválida suelta: no tumba las válidas y degrada a `Parcial`.
    #[test]
    fn f194_t9_entrada_invalida_conserva_las_validas_y_degrada() {
        let dir = datos_heronite("entrada-invalida");
        let buena = juego_sideload(&dir, "buena", "Juego Bueno");
        // `is_installed` como texto donde se espera booleano: no se puede interpretar.
        let mala = serde_json::json!({
            "runner": "sideload",
            "app_name": "mala",
            "title": "Juego Malo",
            "is_installed": "si"
        })
        .to_string();
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{},{},{}]}}", buena, mala, buena),
        );

        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }));
        assert_eq!(
            r.juegos.len(),
            2,
            "una entrada inválida no puede ocultar las válidas"
        );
        assert!(
            r.juegos.iter().all(|j| j.name == "Juego Bueno"),
            "solo se listan las válidas: {:?}",
            r.juegos.iter().map(|j| &j.name).collect::<Vec<_>>()
        );
        assert!(
            !r.juegos.iter().any(|j| j.name == "Juego Malo"),
            "la inválida no se lista"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// T10 · Exclusión legítima no degrada; fallo de lectura sí. Las dos, en el mismo catálogo.
    #[test]
    fn f194_t10_exclusion_legitima_no_degrada() {
        let dir = datos_heronite("exclusion");
        // Desinstalado: se oculta y no es un fallo de la fuente.
        let desinstalado = serde_json::json!({
            "runner": "sideload",
            "app_name": "viejo",
            "title": "Viejo",
            "is_installed": false
        })
        .to_string();
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", desinstalado),
        );

        let r = heronite_scan_en(&dir);
        assert_eq!(
            r.estado,
            EstadoDeFuente::Completa,
            "que el usuario tenga un juego desinstalado no es un fallo de Heronite"
        );
        assert!(r.juegos.is_empty());

        // Pero un catálogo que existe y no se puede leer sí degrada: se distinguen.
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{ roto");
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    /// T11 · EACCES real: directorio raíz sin permiso de recorrido y catálogo sin lectura.
    ///
    /// Se fuerza con `chmod` sobre directorios temporales propios, como usuario sin
    /// privilegios. Antes de afirmar nada se comprueba que el sistema **realmente** devuelve
    /// `PermissionDenied`; si el entorno puede leer igualmente (p. ej. `root`), la prueba se
    /// declara omitida en lugar de fingir que verificó algo.
    ///
    /// Los permisos se restauran siempre, también si una aserción falla a mitad.
    #[test]
    #[cfg(unix)]
    fn f194_t11_permiso_denegado_no_es_ausencia() {
        use std::os::unix::fs::PermissionsExt;

        // --- Caso A: la raíz de datos no se puede recorrer. ---
        let base = std::env::temp_dir().join(format!(
            "thoriapp-f194-eacces-raiz-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let padre = base.join("padre");
        let datos = padre.join("heronite");
        fs::create_dir_all(&datos).unwrap();
        escribir_catalogo(&datos, "sideload_apps/library.json", r#"{"games":[]}"#);

        let modo_padre = fs::metadata(&padre).unwrap().permissions().mode();
        fs::set_permissions(&padre, fs::Permissions::from_mode(0o000)).unwrap();

        // ¿El entorno devuelve EACCES de verdad? Si no, no hay nada que acreditar.
        let denegado = matches!(
            fs::metadata(&datos),
            Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied
        );
        if !denegado {
            fs::set_permissions(&padre, fs::Permissions::from_mode(modo_padre)).unwrap();
            let _ = fs::remove_dir_all(&base);
            eprintln!(
                "OMITIDA f194_t11: el entorno puede recorrer un directorio 000; \
                 no se reproduce EACCES"
            );
            return;
        }

        let r = heronite_scan_en(&datos);
        fs::set_permissions(&padre, fs::Permissions::from_mode(modo_padre)).unwrap();

        assert_ne!(
            r.estado,
            EstadoDeFuente::Ausente,
            "sin permiso para mirar, no se puede afirmar que Heronite no está"
        );
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }));
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&base);

        // --- Caso B: la raíz se recorre, pero un catálogo no se puede leer. ---
        let dir = datos_heronite("eacces-catalogo");
        escribir_catalogo(&dir, "store_cache/gog_library.json", r#"{"games":[]}"#);
        let cat = dir.join("store_cache/gog_library.json");
        let modo_cat = fs::metadata(&cat).unwrap().permissions().mode();
        fs::set_permissions(&cat, fs::Permissions::from_mode(0o000)).unwrap();

        let ilegible = matches!(
            fs::read_to_string(&cat),
            Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied
        );
        if !ilegible {
            fs::set_permissions(&cat, fs::Permissions::from_mode(modo_cat)).unwrap();
            let _ = fs::remove_dir_all(&dir);
            eprintln!(
                "OMITIDA f194_t11 (caso B): el entorno lee un fichero 000; \
                 no se reproduce EACCES"
            );
            return;
        }

        let r = heronite_scan_en(&dir);
        fs::set_permissions(&cat, fs::Permissions::from_mode(modo_cat)).unwrap();

        // Existe y no se pudo leer: no es «no hay juegos», es un fallo declarado.
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    // ---------------------------------------------------------------------------------
    // R1 · Identificadores utilizables para `GamesConfig/<id>.json`.
    // ---------------------------------------------------------------------------------

    /// Identificadores que **no** pueden usarse para componer una ruta de `GamesConfig`.
    ///
    /// Cubre: vacío, solo espacios, separadores, componentes de navegación, absoluto y NUL.
    const IDS_INVALIDOS: &[(&str, &str)] = &[
        ("vacio", ""),
        ("espacios", "   "),
        ("tabulador", "\t"),
        ("barra", "a/b"),
        ("barra-inicial", "/etc/passwd"),
        ("absoluto", "/tmp/juego"),
        ("punto", "."),
        ("punto-punto", ".."),
        ("navegacion", "../fuera"),
        ("navegacion-doble", "../../fuera"),
        ("navegacion-interna", "a/../b"),
        ("nul", "a\0b"),
        ("solo-barra", "/"),
    ];

    /// R1a · La comprobación rechaza lo que no es un único componente de ruta.
    #[test]
    fn f194_r1_identificador_invalido_se_rechaza() {
        for (etiqueta, id) in IDS_INVALIDOS {
            assert!(
                !es_identificador_de_games_config(id),
                "{}: {:?} no debería aceptarse",
                etiqueta,
                id
            );
        }
    }

    /// R1b · Los identificadores válidos se aceptan **exactamente**, sin normalizar.
    #[test]
    fn f194_r1_identificador_valido_se_conserva() {
        for id in [
            "steam_2646460",
            "5WzVLqXjCNJWsvmPCz4M4N",
            "lutris_7",
            "a.b",
            "..a",
            "a..",
            "con espacio dentro",
            "ñandú",
        ] {
            assert!(
                es_identificador_de_games_config(id),
                "{:?} es un único componente y debe aceptarse",
                id
            );
        }
    }

    /// R1c · En el escaneo real: las entradas con identificador inválido se declaran no
    /// interpretables, **no crean archivos fuera** de `GamesConfig` y no ocultan la válida.
    #[test]
    fn f194_r1_identificadores_invalidos_no_escapan_de_gamesconfig() {
        let dir = datos_heronite("id-invalidos");
        let buena = juego_sideload(&dir, "buena", "Juego Bueno");

        // Una entrada por cada identificador inválido, más la válida al final.
        let mut entradas: Vec<String> = IDS_INVALIDOS
            .iter()
            .map(|(_, id)| {
                serde_json::json!({
                    "runner": "sideload",
                    "app_name": id,
                    "title": format!("Malo {:?}", id),
                    "is_installed": true
                })
                .to_string()
            })
            .collect();
        entradas.push(buena);
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", entradas.join(",")),
        );

        let r = heronite_scan_en(&dir);

        // La válida sobrevive; ninguna inválida se lista.
        assert_eq!(r.juegos.len(), 1, "solo la entrada válida es un juego");
        assert_eq!(r.juegos[0].name, "Juego Bueno");
        assert!(
            r.juegos.iter().all(|j| !j.name.starts_with("Malo")),
            "ninguna entrada con identificador inválido puede listarse"
        );
        // Y la cobertura lo declara: hay entradas que no se pudieron interpretar.
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "unas entradas ilegibles dejan la vista incompleta: {:?}",
            r.estado
        );

        // Nada se escribió fuera de `GamesConfig`: el escaneo solo lee.
        assert!(
            !dir.join("GamesConfig").exists(),
            "el escaneo no crea configuración"
        );
    }

    /// R1d · Entrada de array **sin ningún** identificador: no se inventa uno.
    ///
    /// En un array, `heronite_entries` toma la clave de `appName`/`app_name` y, si no hay
    /// ninguna, deja la cadena **vacía**. Esa cadena vacía es justo lo que R1 rechaza, así
    /// que la entrada se declara no interpretable en lugar de recibir un identificador
    /// inventado (el índice, o un nombre derivado de la ruta) que la asociaría a la
    /// configuración de otro juego. El catálogo queda degradado, no vacío.
    #[test]
    fn f194_r1_entrada_de_array_sin_identificador_no_inventa() {
        let dir = datos_heronite("array-sin-id");
        let carpeta = dir.join("juegos/sin-id");
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();

        // La entrada no declara `app_name` ni `appName`.
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!(
                "{{\"games\":[{}]}}",
                serde_json::json!({
                    "runner": "sideload",
                    "title": "Sin Identificador",
                    "is_installed": true,
                    "install": {
                        "install_path": carpeta.display().to_string(),
                        "executable": "juego.exe"
                    }
                })
            ),
        );

        let r = heronite_scan_en(&dir);
        assert!(
            r.juegos.is_empty(),
            "sin identificador no se lista: no se le inventa uno"
        );
        assert!(
            matches!(r.estado, EstadoDeFuente::Parcial { .. }),
            "la entrada existe y no se pudo interpretar: {:?}",
            r.estado
        );
        // Y nada quedó escrito: no se creó configuración para un id inventado.
        assert!(!dir.join("GamesConfig").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// R1e · `app_name` y `appName` son el **mismo** campo (`serde` con alias), así que no
    /// pueden discrepar: enviar los dos es un error de JSON duplicado. Lo que se comprueba
    /// es que ambos nombres de campo se aceptan indistintamente y se conservan tal cual.
    #[test]
    fn f194_r1_ambos_nombres_de_identificador_se_conservan() {
        for (etiqueta, campo, id) in [
            ("snake", "app_name", "steam_2646460"),
            ("camel", "appName", "steam_2646460"),
        ] {
            let dir = datos_heronite(&format!("alias-{}", etiqueta));
            let carpeta = dir.join("juegos/prec");
            fs::create_dir_all(&carpeta).unwrap();
            fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();

            let mut entrada = serde_json::json!({
                "runner": "sideload",
                "title": "Alias",
                "is_installed": true,
                "install": {
                    "install_path": carpeta.display().to_string(),
                    "executable": "juego.exe"
                }
            });
            entrada[campo] = serde_json::Value::String(id.to_string());
            escribir_catalogo(
                &dir,
                "sideload_apps/library.json",
                &format!("{{\"games\":[{}]}}", entrada),
            );

            let r = heronite_scan_en(&dir);
            assert_eq!(r.juegos.len(), 1, "{}: el juego debe listarse", etiqueta);
            assert_eq!(
                r.juegos[0].id_de_lanzador.as_deref(),
                Some(id),
                "{}: el identificador se conserva literal",
                etiqueta
            );
            let _ = fs::remove_dir_all(&dir);
        }
    }

    // ---------------------------------------------------------------------------------
    // API pública: ambos adaptadores comparten el recorrido.
    // ---------------------------------------------------------------------------------

    /// Las dos funciones públicas se ejercitan de verdad, con `HOME` apuntando a un hogar
    /// temporal: `scan_heronite_games_con_estado` y `scan_heronite_games`.
    #[test]
    fn f194_api_publica_ambas_usan_el_mismo_escaneo() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("f194-api");
        let base = hogar.ruta.join(".local/share/heronite");
        fs::create_dir_all(base.join("store_cache")).unwrap();
        fs::create_dir_all(base.join("local_library")).unwrap();

        let carpeta = base.join("juegos/api");
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        escribir_catalogo(
            &base,
            "sideload_apps/library.json",
            &format!(
                "{{\"games\":[{}]}}",
                serde_json::json!({
                    "runner": "sideload",
                    "app_name": "api_1",
                    "title": "Juego API",
                    "is_installed": true,
                    "install": {
                        "install_path": carpeta.display().to_string(),
                        "executable": "juego.exe"
                    }
                })
            ),
        );

        // Con estado.
        let con_estado = scan_heronite_games_con_estado();
        assert_eq!(con_estado.estado, EstadoDeFuente::Completa);
        assert_eq!(con_estado.juegos.len(), 1);
        assert_eq!(con_estado.juegos[0].name, "Juego API");

        // Sin estado: el mismo resultado, por la misma ruta.
        let sin_estado = scan_heronite_games();
        assert_eq!(
            sin_estado.iter().map(|j| j.name.clone()).collect::<Vec<_>>(),
            con_estado.juegos.iter().map(|j| j.name.clone()).collect::<Vec<_>>(),
            "el adaptador sin estado no puede recorrer otra ruta"
        );

        // Con la raíz ausente, las dos dicen lo mismo: vacío, y `Ausente` con estado.
        fs::remove_dir_all(&base).unwrap();
        assert_eq!(scan_heronite_games_con_estado().estado, EstadoDeFuente::Ausente);
        assert!(scan_heronite_games().is_empty());
    }
}
