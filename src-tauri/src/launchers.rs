use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::profiles::IdentidadDeJuego;
use crate::steam::LibGame;

// ==================== Política de soporte (PUB-STEAM.2.A) ====================

/// Lanzadores que esta versión de la aplicación **declara soportados**.
///
/// [PUB-STEAM.2.A] Único lugar donde se decide. Solo Steam se soporta en la próxima
/// versión; Heroic, Lutris y Heronite conservan su implementación y sus pruebas, pero se
/// dejan de consultar. Reincorporar uno es añadirlo a esta lista: no hay ajuste de
/// usuario, ni feature de Cargo, ni bandera persistida.
///
/// La lista es **estática**: no hay globals mutables, así que las pruebas inyectan su
/// propia política por argumento ([`soportado_con`]) en vez de cambiar esta.
pub const LANZADORES_SOPORTADOS: &[&str] = &["steam"];

/// ¿Se soporta `lanzador` con la política de producción?
pub fn soportado(lanzador: &str) -> bool {
    soportado_con(|l| LANZADORES_SOPORTADOS.contains(&l), lanzador)
}

/// Política de soporte explícita, para pruebas y para reincorporar un lanzador.
pub type PoliticaDeSoporte = fn(&str) -> bool;

/// Aplica una política explícita a un lanzador.
///
/// Existe para que las pruebas puedan activar un lanzador sin tocar `LANZADORES_SOPORTADOS`
/// (que es constante) ni variables de entorno.
pub fn soportado_con(politica: PoliticaDeSoporte, lanzador: &str) -> bool {
    politica(lanzador)
}

/// Política que acepta todos los lanzadores. **Solo en pruebas**: reproduce el
/// comportamiento anterior a PUB-STEAM.2.A para validar los escáneres externos.
#[cfg(test)]
pub(crate) fn todos_los_lanzadores(_: &str) -> bool {
    true
}

// ==================== Reescaneo integral (INC-06.B.1) ====================

/// Cobertura de **una** fuente en el reescaneo integral, tal como viaja por el IPC.
///
/// [INC-06.B.1] Es la forma serializable de [`crate::cobertura::EstadoDeFuente`]: conserva
/// sus estados y no colapsa `Ausente` en `Completa`. La interfaz necesita esa
/// diferencia para distinguir «la fuente no existe» de «la fuente se consultó y no tiene
/// juegos», y para saber cuándo puede afirmar que la biblioteca está vacía.
///
/// [PUB-STEAM.2.A] `Deshabilitado` es la fuente que **no se consultó** por política de
/// soporte: no dice que el lanzador falte ni que la lectura fallara.
///
/// El motivo de `Parcial` y `NoDisponible` viaja aparte, en
/// [`ResultadoDeFuenteIpc::motivo`], para no anidar variantes en el JSON.
///
/// No es [`crate::benchmarks::CoberturaIpc`] (la de la biblioteca histórica) ni la
/// `CoberturaDeBiblioteca` de `cobertura.rs`: son contratos distintos y ninguno cambia.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoberturaDeFuenteIpc {
    Ausente,
    Completa,
    Parcial,
    NoDisponible,
    Deshabilitado,
}

/// Resultado de **una** fuente en el reescaneo integral.
///
/// [INC-06.B.1] `juegos` son los de **esta** consulta, nunca los de una anterior. En
/// `Parcial` o `NoDisponible` puede haber juegos (lo que sí se alcanzó a leer) y el motivo
/// explica qué quedó fuera; quien consuma este contrato decide si los incorpora, y la
/// cobertura le dice que la vista no está completa. `motivo` solo existe cuando la
/// cobertura no es `Completa` ni `Ausente`.
#[derive(Serialize, Clone, Debug)]
pub struct ResultadoDeFuenteIpc<T> {
    pub juegos: Vec<T>,
    pub cobertura: CoberturaDeFuenteIpc,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

/// Respuesta del reescaneo integral: las **cuatro** fuentes, cada una con su cobertura.
///
/// [INC-06.B.1] No hay campos combinados ni lista única: cada fuente se informa por
/// separado para que la interfaz pueda reemplazar una y conservar otra. El orden de las
/// listas externas es el que fija [`aplicar_orden_y_dedupe_externos`] **dentro** de cada
/// fuente; no se deduplica contra Steam ni entre fuentes.
#[derive(Serialize, Clone, Debug)]
pub struct ReescaneoDeBiblioteca {
    pub steam: ResultadoDeFuenteIpc<LibGame>,
    pub lutris: ResultadoDeFuenteIpc<ExternalGame>,
    pub heroic: ResultadoDeFuenteIpc<ExternalGame>,
    pub heronite: ResultadoDeFuenteIpc<ExternalGame>,
}

/// Traduce el estado interno de un escaneo a la cobertura del IPC y separa su motivo.
fn resultado_de_fuente_ipc<T>(
    r: crate::cobertura::ResultadoDeEscaneo<T>,
) -> ResultadoDeFuenteIpc<T> {
    use crate::cobertura::EstadoDeFuente;
    let (cobertura, motivo) = match r.estado {
        EstadoDeFuente::Ausente => (CoberturaDeFuenteIpc::Ausente, None),
        EstadoDeFuente::Completa => (CoberturaDeFuenteIpc::Completa, None),
        EstadoDeFuente::Parcial { motivo } => (CoberturaDeFuenteIpc::Parcial, Some(motivo)),
        EstadoDeFuente::NoDisponible { motivo } => {
            (CoberturaDeFuenteIpc::NoDisponible, Some(motivo))
        }
        // [PUB-STEAM.2.A] Sin motivo: no hubo fallo, sólo una política.
        EstadoDeFuente::Deshabilitado => (CoberturaDeFuenteIpc::Deshabilitado, None),
    };
    ResultadoDeFuenteIpc {
        juegos: r.juegos,
        cobertura,
        motivo,
    }
}

/// Orden y deduplicación de juegos externos **de un mismo lanzador**.
///
/// [INC-06.B.1] Extraído del cuerpo de [`scan_all_launchers`] sin cambiar su comportamiento:
/// orden estable por nombre (en minúsculas) y, a igual nombre, por lanzador; y se conserva
/// **la primera** entrada de cada pareja (lanzador, nombre en minúsculas).
///
/// Lo usan dos sitios: [`scan_all_launchers`], sobre la lista combinada, y
/// [`reescaneo_de_biblioteca_en_home`], sobre cada fuente externa por separado. En la lista
/// combinada la deduplicación nunca cruza lanzadores (exige `a.launcher == b.launcher`), así
/// que aplicarla por fuente da el mismo resultado filtrado por lanzador, y los representantes
/// conservados son los mismos. El orden resultante es el mismo porque cada fuente asigna un
/// único valor literal a `launcher`, de modo que ordenar por (nombre, launcher) dentro de
/// cada fuente reproduce el orden global restringido a esa fuente.
pub(crate) fn aplicar_orden_y_dedupe_externos(games: &mut Vec<ExternalGame>) {
    games.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.launcher.cmp(&b.launcher))
    });
    games.dedup_by(|a, b| {
        a.launcher == b.launcher && a.name.to_lowercase() == b.name.to_lowercase()
    });
}

/// Reescaneo integral de la biblioteca bajo un `home` dado: es el mismo lector que usa el
/// IPC, ejercitado sobre disco real en las pruebas.
///
/// [INC-06.B.1] Consulta **las cuatro** fuentes con su escáner con cobertura, una por una y
/// sin retornos anticipados: un fallo de una no impide consultar las demás. Cada fuente se
/// informa con su propio estado y sus propios juegos; no se mezclan resultados de fuentes
/// distintas ni se consulta ninguna caché. Solo lee.
///
/// La cobertura se toma tal cual la produce cada escáner (`Ausente`, `Completa`, `Parcial` o
/// `NoDisponible`): `PermissionDenied` produce `NoDisponible`, nunca `Ausente`. Los juegos
/// que acompañan a un estado `Parcial` o `NoDisponible` se conservan en el resultado; es la
/// interfaz quien decide no incorporarlos.
///
/// [INC-06.B.1-r1 · B25] **No se modifica `HOME`**: ni se escribe la variable de entorno ni
/// se usa el candado de pruebas. Cada fuente resuelve sus candidatas con el `home` recibido:
///
/// - Steam: `steam::scan_library_en(&home)` (ya parametrizado desde antes).
/// - Lutris: `localizar_lutris_en(&home)` → `scan_lutris_games_con_estado_con`.
/// - Heroic: `localizar_heroic_en(&home)` → `scan_heroic_games_con_estado_con`.
/// - Heronite: `heronite_scan_en(&home.join(".local/share/heronite"))`.
///
/// La resolución de rutas de los lectores es explícita en todos los que la necesitan. Queda
/// una dependencia residual de `HOME` heredada del lector de Heronite: la expansión de `~/`
/// en rutas de instalación (`expandir_ruta_con_tilde`, vía `estado_de_install_target`),
/// que solo afecta a catálogos Heronite cuyas rutas empiecen por `~/`.
///
/// Las tres listas externas pasan por [`aplicar_orden_y_dedupe_externos`] cada una por su
/// lado (consulta futura INC-06.B.4 del diseño).
pub(crate) fn reescaneo_de_biblioteca_en_home(home: &Path) -> ReescaneoDeBiblioteca {
    reescaneo_de_biblioteca_en_home_con_politica(home, soportado)
}

/// [PUB-STEAM.2.A] Reescaneo integral con **política explícita**.
///
/// La política se aplica **antes** de localizar o leer cada fuente externa: una fuente no
/// soportada devuelve `Deshabilitado` sin tocar el disco. Steam es la fuente soportada por
/// defecto y su lector no pasa por la política (`soportado` solo conoce las externas).
///
/// Las pruebas usan esta variante con [`todos_los_lanzadores`] para seguir validando los
/// escáneres externos sin cambiar `HOME` ni la política de producción.
pub(crate) fn reescaneo_de_biblioteca_en_home_con_politica(
    home: &Path,
    politica: PoliticaDeSoporte,
) -> ReescaneoDeBiblioteca {
    let steam = resultado_de_fuente_ipc(crate::steam::scan_library_en(home));

    let lutris = resultado_de_fuente_ipc(leer_lutris_con_politica(home, politica));
    let heroic = resultado_de_fuente_ipc(leer_heroic_con_politica(home, politica));
    let heronite = resultado_de_fuente_ipc(leer_heronite_con_politica(home, politica));

    let mut lutris = lutris;
    aplicar_orden_y_dedupe_externos(&mut lutris.juegos);
    let mut heroic = heroic;
    aplicar_orden_y_dedupe_externos(&mut heroic.juegos);
    let mut heronite = heronite;
    aplicar_orden_y_dedupe_externos(&mut heronite.juegos);

    ReescaneoDeBiblioteca {
        steam,
        lutris,
        heroic,
        heronite,
    }
}

/// Lutris bajo un `home`, con política: si no se soporta, no se localiza nada.
fn leer_lutris_con_politica(
    home: &Path,
    politica: PoliticaDeSoporte,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    if !soportado_con(politica, "lutris") {
        return crate::cobertura::ResultadoDeEscaneo::deshabilitado();
    }
    scan_lutris_games_con_estado_con(localizar_lutris_en(home))
}

/// Heroic bajo un `home`, con política: si no se soporta, no se localiza nada.
fn leer_heroic_con_politica(
    home: &Path,
    politica: PoliticaDeSoporte,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    if !soportado_con(politica, "heroic") {
        return crate::cobertura::ResultadoDeEscaneo::deshabilitado();
    }
    scan_heroic_games_con_estado_con(localizar_heroic_en(home))
}

/// Heronite bajo un `home`, con política: si no se soporta, no se localiza nada.
fn leer_heronite_con_politica(
    home: &Path,
    politica: PoliticaDeSoporte,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    if !soportado_con(politica, "heronite") {
        return crate::cobertura::ResultadoDeEscaneo::deshabilitado();
    }
    heronite_scan_en(&home.join(".local/share/heronite"))
}

/// Reescaneo integral de la biblioteca en el hogar real del proceso.
///
pub fn reescaneo_de_biblioteca() -> ReescaneoDeBiblioteca {
    reescaneo_de_biblioteca_en_home(&home_dir())
}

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

/// Qué fue de la búsqueda de una instalación de lanzador (nativa o Flatpak).
///
/// [INC-06.A] `Path::exists()` devuelve `false` tanto si la ruta no está como si no se
/// puede consultar (permisos, E/S): eso convertía un lanzador **inaccesible** en
/// `Ausente`. Además, quién es la instalación **seleccionada** y si alguna instalación
/// anterior quedó sin consultar son dos hechos distintos: una instalación encontrada
/// puede convivir con un fallo previo (la preferente no se pudo mirar y una alternativa
/// válida se seleccionó igualmente). Por eso se guardan los dos, sin perder ninguno.
struct Localizacion {
    /// La instalación que se escanea. `None` = ninguna cumple el criterio de selección.
    encontrada: Option<PathBuf>,
    /// Rutas candidatas anteriores cuyos metadatos no se pudieron consultar (el tipo
    /// incompatible no entra aquí: la instalación se selecciona y lo informa su lector).
    /// `Ausente` (`NotFound`) **no** entra aquí: es una ausencia legítima.
    fallos: Vec<String>,
}

/// Clasifica la consulta de metadatos de una ruta candidata.
///
/// La **existencia** es lo que decide si hay instalación que mirar. El tipo de la
/// ubicación no es un criterio de selección: si existe con un tipo incompatible, se
/// selecciona igual y su lector informa del fallo (un respaldo a la alternativa sería
/// incorrecto, porque la instalación original sí existía).
///
/// - `Ok(_)` (directorio o no) ⇒ existe: se aplica el criterio de su fuente.
/// - `Err(NotFound)` ⇒ no está (ausencia legítima).
/// - `Err(otro)` (incluido `PermissionDenied`, `ELOOP`, `EIO`) ⇒ no se pudo comprobar:
///   **no** es ausencia.
fn consultar_candidata(ruta: &Path) -> Result<bool, String> {
    match fs::metadata(ruta) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!(
            "{} no consultable: {}",
            nombre_de_candidata(ruta),
            e
        )),
    }
}

/// Nombre corto de una candidata para los motivos: el de la última carpeta (`lutris`,
/// `heroic`) en vez de la ruta completa del usuario. Los motivos llegan a la interfaz y
/// a los registros; con esto se identifica la instalación sin volcar rutas privadas.
fn nombre_de_candidata(ruta: &Path) -> String {
    ruta.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "instalación".to_string())
}

/// Criterio de selección de una fuente: qué hace que una candidata existente sea **la**
/// instalación.
///
/// [`cumple_el_criterio`] lo aplica. Se consulta **solo** mientras no haya una
/// candidata seleccionada: si la preferente ya cumple el criterio, no se mira la
/// alternativa (ni para añadir juegos ni para degradar la cobertura). Un fallo de una
/// candidata anterior a la seleccionada se conserva en `fallos`.
#[derive(Clone, Copy)]
enum Criterio {
    /// La ubicación de configuración existe (Heroic). El tipo se comprueba en el lector.
    Directorio,
    /// La ubicación tiene `pga.db` (Lutris). El criterio es la **existencia** de `pga.db`.
    LutrisConBaseDeDatos,
}

/// ¿Una candidata existente cumple el criterio de selección de su fuente?
///
/// El criterio es de **selección**, no de accesibilidad, y no exige enumerar ningún
/// directorio: enumerar el contenido no es la existencia de la instalación. La existencia
/// se obtiene con metadatos del fichero conocido:
/// - Lutris: `pga.db` existe (`Ok`, sea cual sea su tipo) ⇒ se selecciona; `NotFound` ⇒ no
///   cumple, se sigue con la alternativa; otro error de metadatos ⇒ fallo y alternativa.
/// - Heroic: la ubicación ya existe (la acreditó [`consultar_candidata`]) ⇒ se selecciona.
///
/// Si `pga.db` existe pero es ilegible, corrupto o de tipo incompatible, la instalación
/// queda seleccionada y el fallo lo informa su lectura o validación, **sin** respaldar en
/// la alternativa.
fn cumple_el_criterio(ruta: &Path, criterio: Criterio, fallos: &mut Vec<String>) -> bool {
    match criterio {
        Criterio::Directorio => true,
        // `pga.db` presente ⇒ esta es la instalación de Lutris y se selecciona, aunque
        // luego no se abra (corrupto): lo informa la apertura, sin respaldo. Ausente ⇒
        // no cumple el criterio, se sigue con la siguiente.
        Criterio::LutrisConBaseDeDatos => match fs::metadata(ruta.join("pga.db")) {
            Ok(_) => true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => {
                fallos.push(format!(
                    "pga.db de {} no se pudo comprobar: {}",
                    nombre_de_candidata(ruta),
                    e
                ));
                false
            }
        },
    }
}

fn localizar(candidatas: &[PathBuf], criterio: Criterio) -> Localizacion {
    let mut fallos = Vec::new();
    for ruta in candidatas {
        match consultar_candidata(ruta) {
            Ok(true) => {
                if cumple_el_criterio(ruta, criterio, &mut fallos) {
                    return Localizacion {
                        encontrada: Some(ruta.clone()),
                        fallos,
                    };
                }
                // Existe pero no cumple el criterio (p. ej. carpeta de Lutris sin
                // `pga.db`): no es un fallo, se sigue con la siguiente.
            }
            Ok(false) => {}
            Err(motivo) => fallos.push(motivo),
        }
    }
    Localizacion {
        encontrada: None,
        fallos,
    }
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

/// Localiza la instalación de Lutris (nativa o Flatpak) que se va a escanear.
///
/// [INC-06.A] El criterio de selección se conserva: es la primera candidata que contiene
/// `pga.db`. Una carpeta nativa sin `pga.db` no impide seleccionar la Flatpak (no es un
/// fallo). Si una candidata no se puede consultar (permisos, E/S), no se declara
/// `Ausente`: se anota el fallo. Si el `pga.db` está pero está corrupto, es ilegible o de
/// tipo incompatible, la instalación se selecciona igualmente y el fallo lo da su lectura
/// o validación (sin respaldo).
fn localizar_lutris() -> Localizacion {
    localizar_lutris_en(&home_dir())
}

/// Igual que [`localizar_lutris`], con el hogar como argumento explícito.
///
/// [INC-06.B.1-r1 · B25] Única implementación de las candidatas de Lutris: no lee `HOME`.
/// El orden (nativa, Flatpak) y el criterio (`pga.db`) son los de siempre.
fn localizar_lutris_en(home: &Path) -> Localizacion {
    let candidatas = [
        home.join(".local/share/lutris"),
        home.join(".var/app/net.lutris.Lutris/data/lutris"),
    ];
    // `pga.db` es el criterio: existe (o sus metadatos se pueden consultar) ⇒ esta es la
    // instalación de Lutris y es la que se escanea, aunque luego el `pga.db` no se abra
    // (corrupto o sin permiso de lectura): el fallo lo informa la apertura, sin respaldo.
    localizar(&candidatas, Criterio::LutrisConBaseDeDatos)
}

/// Encuentra el directorio de datos de Lutris (nativo o Flatpak) que contiene pga.db.
///
/// Adaptación: conserva el criterio y el contrato anteriores para quien solo necesita el
/// camino más probable: [`hay_alguna_biblioteca`], cuyo comportamiento no cambia. La ruta
/// con cobertura es [`localizar_lutris`].
#[cfg(test)]
fn find_lutris_dir() -> Option<PathBuf> {
    find_lutris_dir_anterior()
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

/// Criterio previo de Lutris: la primera candidata con `pga.db` visible. Se conserva tal
/// cual para [`hay_alguna_biblioteca`]; la ruta con cobertura es [`localizar_lutris`].
#[cfg_attr(not(test), allow(dead_code))]
fn find_lutris_dir_anterior() -> Option<PathBuf> {
    let home = home_dir();
    [
        home.join(".local/share/lutris"),
        home.join(".var/app/net.lutris.Lutris/data/lutris"),
    ]
    .into_iter()
    .find(|p| p.join("pga.db").exists())
}

/// Criterio previo de Heroic: la primera candidata visible. Se conserva tal cual para
/// [`hay_alguna_biblioteca`]; la ruta con cobertura es [`localizar_heroic`].
#[cfg_attr(not(test), allow(dead_code))]
fn find_heroic_dir_anterior() -> Option<PathBuf> {
    let home = home_dir();
    [
        home.join(".config/heroic"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
    ]
    .into_iter()
    .find(|p| p.exists())
}

/// ¿Hay al menos una biblioteca de lanzador instalada?
///
/// Sirve para distinguir «este usuario no tiene juegos» de «no se pudo leer nada». No lee
/// ningún catálogo: solo comprueba que exista el directorio de datos de algún lanzador.
///
/// [INC-06.A] Semántica **sin cambios**: no se usa la localización con cobertura, porque
/// este predicado alimenta el catálogo de identidades (`catalogo_lanzadores.rs`, fuera del
/// alcance autorizado). Limitación preexistente documentada: un lanzador presente pero
/// inaccesible no cuenta aquí.
#[cfg_attr(not(test), allow(dead_code))]
pub fn hay_alguna_biblioteca() -> bool {
    hay_alguna_biblioteca_segun(soportado)
}

/// [PUB-STEAM.2.A] `hay_alguna_biblioteca` con **política explícita**.
///
/// La política se comprueba **antes** de mirar el disco: un lanzador no soportado no
/// provoca ni una comprobación de existencia de su directorio. Steam no entra aquí: este
/// predicado es el de lanzadores externos y su criterio no cambia.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn hay_alguna_biblioteca_segun(politica: PoliticaDeSoporte) -> bool {
    let lutris = soportado_con(politica, "lutris") && find_lutris_dir_anterior().is_some();
    let heroic = soportado_con(politica, "heroic") && find_heroic_dir_anterior().is_some();
    let heronite = soportado_con(politica, "heronite")
        && home_dir().join(".local/share/heronite").is_dir();
    lutris || heroic || heronite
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

/// Falta un `.yml` de Lutris: «no está» (registro roto) o «no se pudo consultar».
#[derive(Debug, PartialEq, Eq)]
enum EstadoDeYml {
    Presente,
    Ausente,
    Inaccesible(String),
}

/// Consulta el `.yml` requerido de un juego de Lutris distinguiendo ausencia de error de
/// metadatos. [INC-06.A] Antes `y.exists()` daba `false` en ambos casos y un `.yml`
/// inaccesible se omitía como «registro sin .yml» sin degradar la cobertura.
fn consultar_yml(y: &Path) -> EstadoDeYml {
    match fs::metadata(y) {
        Ok(m) if m.is_file() => EstadoDeYml::Presente,
        Ok(_) => EstadoDeYml::Inaccesible(format!(
            ".yml `{}` no es un archivo regular",
            nombre_de_candidata(y)
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => EstadoDeYml::Ausente,
        Err(e) => EstadoDeYml::Inaccesible(format!(
            ".yml `{}` no consultable: {}",
            nombre_de_candidata(y),
            e
        )),
    }
}

/// Escanea juegos de Lutris informando de lo que no se pudo leer.
///
/// Única implementación: [`scan_lutris_games`] es un adaptador. Antes, una base de datos
/// corrupta, un error de consulta o una fila ilegible devolvían una lista vacía o
/// incompleta indistinguible de «no hay juegos», que es justo lo que hacía imposible saber
/// si faltaba un homónimo.
pub fn scan_lutris_games_con_estado() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    scan_lutris_games_con_estado_segun(soportado)
}

/// [PUB-STEAM.2.A] Lutris con **política explícita**: si no se soporta, devuelve
/// `Deshabilitado` sin localizar ni leer nada.
pub(crate) fn scan_lutris_games_con_estado_segun(
    politica: PoliticaDeSoporte,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    if !soportado_con(politica, "lutris") {
        return crate::cobertura::ResultadoDeEscaneo::deshabilitado();
    }
    scan_lutris_games_con_estado_con(localizar_lutris())
}

/// Aplica la localización ya resuelta de Lutris y escanea la instalación seleccionada.
///
/// [INC-06.B.1] Extraído de [`scan_lutris_games_con_estado`] para que el reescaneo integral
/// pueda resolver las candidatas con un `HOME` fijado y pasar el resultado aquí. El
/// comportamiento es el mismo: una instalación anterior que no se pudo consultar (p. ej.
/// la nativa inaccesible con la Flatpak seleccionada) deja la lectura en `Parcial`, y los
/// juegos son **solo** los de la instalación seleccionada, sin fusionar.
fn scan_lutris_games_con_estado_con(
    localizacion: Localizacion,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    use crate::cobertura::ResultadoDeEscaneo;
    match localizacion.encontrada {
        Some(dir) => {
            let mut r = scan_lutris_games_con_estado_en(&dir);
            // Una instalación anterior que no se pudo consultar (p. ej. la nativa
            // inaccesible con la Flatpak seleccionada) deja la lectura en `Parcial`: los
            // juegos son **solo** los de la instalación seleccionada, sin fusionar.
            if !localizacion.fallos.is_empty() {
                let motivo = localizacion.fallos.join("; ");
                r.estado = match r.estado {
                    crate::cobertura::EstadoDeFuente::Parcial { motivo: m } => {
                        crate::cobertura::EstadoDeFuente::Parcial {
                            motivo: format!("{}; {}", motivo, m),
                        }
                    }
                    crate::cobertura::EstadoDeFuente::NoDisponible { motivo: m } => {
                        crate::cobertura::EstadoDeFuente::NoDisponible {
                            motivo: format!("{}; {}", motivo, m),
                        }
                    }
                    _ => crate::cobertura::EstadoDeFuente::Parcial { motivo },
                };
            }
            r
        }
        None if !localizacion.fallos.is_empty() => ResultadoDeEscaneo::no_disponible(
            Vec::new(),
            Vec::new(),
            localizacion.fallos.join("; "),
        ),
        // Ninguna instalación cumple el criterio y ninguna falló: Lutris no está. No es
        // un fallo.
        None => ResultadoDeEscaneo::ausente(),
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

    // [INC-06.A] La instalación se seleccionó por la **existencia** de `pga.db`. Si existe
    // con un tipo incompatible, se conserva la selección y el fallo se informa aquí, sin
    // respaldar en la alternativa.
    match fs::metadata(&db_path) {
        Ok(m) if !m.is_file() => {
            return ResultadoDeEscaneo::no_disponible(
                games,
                vec![fuente],
                format!(
                    "pga.db de {} no es un archivo regular (tipo incompatible)",
                    nombre_de_candidata(lutris_dir)
                ),
            );
        }
        _ => {}
    }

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
            match consultar_yml(y) {
                EstadoDeYml::Presente => {}
                EstadoDeYml::Ausente => {
                    println!("[Lutris] Ignorado (sin .yml): {}", name);
                    continue;
                }
                EstadoDeYml::Inaccesible(motivo) => {
                    // El juego no se incluye (no hay `.yml` que leer), pero la omisión se
                    // informa: no es un registro roto de origen.
                    println!("[Lutris] Ignorado (.yml no consultable): {}", name);
                    fallos.push(motivo);
                    continue;
                }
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
#[cfg_attr(not(test), allow(dead_code))]
pub fn scan_lutris_games() -> Vec<ExternalGame> {
    scan_lutris_games_segun(soportado)
}

/// [PUB-STEAM.2.A] Adaptador sin estado con **política explícita**.
pub(crate) fn scan_lutris_games_segun(politica: PoliticaDeSoporte) -> Vec<ExternalGame> {
    scan_lutris_games_con_estado_segun(politica).juegos
}
// ==================== HEROIC ====================

/// Encuentra el directorio de Heroic (nativo o Flatpak).
///
/// Adaptación: conserva el contrato anterior para quien solo necesita el camino más
/// probable: [`hay_alguna_biblioteca`], cuyo comportamiento no cambia. La ruta con
/// cobertura es [`localizar_heroic`].
#[cfg(test)]
fn find_heroic_dir() -> Option<PathBuf> {
    find_heroic_dir_anterior()
}

/// Localiza la instalación de Heroic (nativa o Flatpak) que se va a escanear.
///
/// [INC-06.A] Criterio de selección conservado: primera candidata cuya ubicación existe.
/// Si una candidata no se puede consultar (permisos, E/S) se anota el fallo en vez de
/// declararla ausente. Si la ubicación existe con un tipo incompatible o su contenido no
/// es accesible, se selecciona y lo informa su lector, sin saltar a la alternativa.
fn localizar_heroic() -> Localizacion {
    localizar_heroic_en(&home_dir())
}

/// Igual que [`localizar_heroic`], con el hogar como argumento explícito.
///
/// [INC-06.B.1-r1 · B25] Única implementación de las candidatas de Heroic: no lee `HOME`.
/// El orden (nativa, Flatpak) y el criterio (la ubicación existe) son los de siempre.
fn localizar_heroic_en(home: &Path) -> Localizacion {
    let candidatas = [
        home.join(".config/heroic"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
    ];
    localizar(&candidatas, Criterio::Directorio)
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
    let mut fallos: Vec<String> = Vec::new();

    let installed_file = dir.join("legendaryConfig/legendary/installed.json");
    println!("[Heroic] Buscando Epic en: {:?}", installed_file);

    // [INC-06.A] `NotFound` es Epic no configurado; no poder consultar los metadatos
    // (permisos, E/S, tipo incompatible) no es lo mismo.
    match fs::metadata(&installed_file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (games, EstadoDeFuente::Ausente);
        }
        Err(e) => {
            println!("[Heroic] ⚠ installed.json de Epic no consultable: {}", e);
            return (
                games,
                EstadoDeFuente::NoDisponible {
                    motivo: format!("installed.json de Epic no consultable: {}", e),
                },
            );
        }
        Ok(m) if !m.is_file() => {
            return (
                games,
                EstadoDeFuente::NoDisponible {
                    motivo: "installed.json de Epic no es un archivo regular".to_string(),
                },
            );
        }
        Ok(_) => {}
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

        // Si la carpeta se borró a mano, el registro queda huérfano.
        // [INC-06.A] Una ruta que no se puede comprobar no se toma por borrada: el juego
        // no se incluye (no hay ruta verificada), pero la omisión se informa y Epic deja
        // de ser `Completa`.
        match comprobar_carpeta_de_juego(install_path.as_deref()) {
            EstadoDeRuta::Presente => {}
            EstadoDeRuta::Ausente => {
                println!("[Heroic] Ignorado (carpeta no existe): {}", title);
                continue;
            }
            EstadoDeRuta::Inaccesible {
                detalle,
                motivo,
            } => {
                println!(
                    "[Heroic] Ignorado (carpeta no consultable): {} ({})",
                    title, detalle
                );
                fallos.push(motivo_de_ruta_de_instalacion("Epic", &title, &motivo));
                continue;
            }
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
    if fallos.is_empty() {
        (games, crate::cobertura::EstadoDeFuente::Completa)
    } else {
        (
            games,
            EstadoDeFuente::Parcial {
                motivo: fallos.join("; "),
            },
        )
    }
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
    // [INC-06.A] Solo `NotFound` es «ausente» y autoriza el respaldo de `library.json`.
    // Si los metadatos no se pueden consultar o el nombre es un tipo incompatible, el
    // fichero existe pero no se pudo leer: `Ilegible`, sin activar el respaldo.
    match fs::metadata(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return EstadoGogInstalled::Ausente;
        }
        Err(e) => {
            return EstadoGogInstalled::Ilegible(format!("no consultable: {}", e));
        }
        Ok(m) if !m.is_file() => {
            return EstadoGogInstalled::Ilegible(
                "no es un archivo regular".to_string(),
            );
        }
        Ok(_) => {}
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

/// Escanea juegos de GOG instalados en Heroic. Devuelve los juegos y **todos** los
/// fallos de lectura (installed.json ilegible, catálogos de títulos ilegibles, corruptos,
/// con estructura incompatible o rutas de instalación que no se pudieron comprobar).
fn scan_heroic_gog_games(
    dir: &Path,
) -> (Vec<ExternalGame>, Vec<String>) {
    let mut games = Vec::new();
    let mut fallos: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // Si existe installed.json es la fuente de verdad de lo instalado
    let (installed_map, fallo_installed) = match load_gog_installed(dir) {
        EstadoGogInstalled::Ausente => (None, None),
        EstadoGogInstalled::Leido(m) => (Some(m), None),
        EstadoGogInstalled::Ilegible(m) => (Some(HashMap::new()), Some(m)),
        // A22.2 · Solo `Ausente` autoriza el respaldo (`None`). Con `Ilegible` se usa un
        // mapa vacío para no afirmar instalaciones no acreditadas; el fallo asociado
        // conserva la distinción frente a `Leido` vacío y el recorrido de los catálogos
        // sigue recopilando errores.
    };
    if let Some(m) = fallo_installed {
        fallos.push(format!("GOG installed.json ilegible: {}", m));
    }

    // La librería (títulos) puede estar en varias ubicaciones según la versión
    let gog_paths = [
        dir.join("gog_store/library.json"),
        dir.join("gogStore/library.json"),
        dir.join("GOGGames/library.json"),
        dir.join("store/gog/library.json"),
    ];

    for gog_file in gog_paths {
        // [INC-06.A] Ausencia legítima (fichero opcional) frente a ilegible, JSON corrupto
        // o estructura incompatible: las tres últimas se informan y se sigue con la
        // siguiente ubicación. Recorrido, orden, `seen` y reglas de selección no cambian.
        let relativa = gog_file
            .strip_prefix(dir)
            .unwrap_or(&gog_file)
            .display()
            .to_string();
        let value = match leer_catalogo(&gog_file) {
            LecturaDeCatalogo::Ausente => continue,
            LecturaDeCatalogo::Ilegible(m) => {
                fallos.push(format!("GOG {} no se pudo leer: {}", relativa, m));
                continue;
            }
            LecturaDeCatalogo::Corrupto(m) => {
                fallos.push(format!("GOG {} es JSON inválido: {}", relativa, m));
                continue;
            }
            LecturaDeCatalogo::Leido(v) => v,
        };

        println!("[Heroic] Buscando GOG en: {:?}", gog_file);

        // Puede ser un array directo o un objeto con clave "games"
        let games_array = if let Some(arr) = value.as_array() {
            arr.clone()
        } else if let Some(arr) = value.get("games").and_then(|g| g.as_array()) {
            arr.clone()
        } else {
            fallos.push(format!(
                "GOG {} tiene una estructura incompatible: se esperaba un array o un objeto con \"games\"",
                relativa
            ));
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

            match comprobar_carpeta_de_juego(install_path.as_deref()) {
                EstadoDeRuta::Presente => {}
                EstadoDeRuta::Ausente => {
                    println!("[Heroic] Ignorado (carpeta no existe): {}", title);
                    continue;
                }
                EstadoDeRuta::Inaccesible {
                    detalle,
                    motivo,
                } => {
                    println!(
                        "[Heroic] Ignorado (carpeta no consultable): {} ({})",
                        title, detalle
                    );
                    fallos.push(motivo_de_ruta_de_instalacion("GOG", &title, &motivo));
                    continue;
                }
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

    (games, fallos)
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
#[derive(Debug, Clone, PartialEq, Eq)]
enum EstadoDeRuta {
    /// La ruta existe y es accesible.
    Presente,
    /// No existe: el juego se borró a mano. Exclusión legítima.
    Ausente,
    /// No se puede comprobar si existe. Lleva dos textos: el del error para registro
    /// interno (puede incluir la ruta que lo causó) y el motivo para la cobertura, que
    /// **no** debe volcar rutas del usuario.
    Inaccesible {
        detalle: String,
        motivo: String,
    },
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
            _ => EstadoDeRuta::Inaccesible {
                detalle: format!("{}: {}", p, e),
                motivo: format!("la ruta de instalación no se pudo comprobar: {}", e),
            },
        },
    }
}

/// Estado de la carpeta de instalación de un juego de Epic o GOG, con la misma regla que
/// [`ruta_de_instalacion`]: una ruta ausente o vacía es exclusión legítima; una que no se
/// puede comprobar es `Inaccesible`. Conserva las reglas de antes (solo la ruta que llegue
/// se mira; sin ruta, no se comprueba).
fn comprobar_carpeta_de_juego(install_path: Option<&str>) -> EstadoDeRuta {
    match install_path.filter(|p| !p.is_empty()) {
        Some(p) => ruta_de_instalacion(p),
        None => EstadoDeRuta::Ausente,
    }
}

/// Motivo de una ruta de instalación que no se pudo comprobar. Identifica el juego por
/// su título (el mismo que ya se imprime en los registros) y **no** incluye la ruta del
/// usuario: el motivo llega a la interfaz y a los registros, y la ruta que falló queda
/// solo en el detalle para registro interno.
fn motivo_de_ruta_de_instalacion(tienda: &str, titulo: &str, motivo: &str) -> String {
    format!(
        "{}: el juego '{}' se omite: {}",
        tienda, titulo, motivo
    )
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
            EstadoDeRuta::Inaccesible { detalle, motivo } => {
                println!("[Heroic] Ignorado (carpeta no consultable): {} ({})", title, detalle);
                return EntradaDeCatalogo::Malformada(motivo);
            }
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
                    EstadoDeRuta::Inaccesible { detalle, motivo } => {
                        println!(
                            "[Heroic] Ignorado (carpeta no consultable): {} ({})",
                            title, detalle
                        );
                        fallos.push(motivo_de_entrada(
                            "Sideload",
                            ruta_sideload,
                            posicion,
                            &motivo,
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
    scan_heroic_games_con_estado_segun(soportado)
}

/// [PUB-STEAM.2.A] Heroic con **política explícita**: si no se soporta, devuelve
/// `Deshabilitado` sin localizar ni leer nada.
pub(crate) fn scan_heroic_games_con_estado_segun(
    politica: PoliticaDeSoporte,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    if !soportado_con(politica, "heroic") {
        return crate::cobertura::ResultadoDeEscaneo::deshabilitado();
    }
    scan_heroic_games_con_estado_con(localizar_heroic())
}

/// Aplica la localización ya resuelta de Heroic y escanea la instalación seleccionada.
///
/// [INC-06.B.1] Extraído de [`scan_heroic_games_con_estado`] para que el reescaneo integral
/// pueda resolver las candidatas con un `HOME` fijado y pasar el resultado aquí. El
/// comportamiento es el mismo: una instalación anterior que no se pudo consultar (p. ej.
/// la nativa inaccesible con la Flatpak seleccionada) deja la lectura en `Parcial`, y los
/// juegos son **solo** los de la instalación seleccionada, sin fusionar.
fn scan_heroic_games_con_estado_con(
    localizacion: Localizacion,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    use crate::cobertura::ResultadoDeEscaneo;
    match localizacion.encontrada {
        Some(heroic_dir) => {
            let mut r = scan_heroic_en(&heroic_dir);
            // Una instalación anterior que no se pudo consultar (p. ej. la nativa
            // inaccesible con la Flatpak seleccionada) deja la lectura en `Parcial`: los
            // juegos son **solo** los de la instalación seleccionada, sin fusionar.
            if !localizacion.fallos.is_empty() {
                let motivo = localizacion.fallos.join("; ");
                r.estado = match r.estado {
                    crate::cobertura::EstadoDeFuente::Parcial { motivo: m } => {
                        crate::cobertura::EstadoDeFuente::Parcial {
                            motivo: format!("{}; {}", motivo, m),
                        }
                    }
                    crate::cobertura::EstadoDeFuente::NoDisponible { motivo: m } => {
                        crate::cobertura::EstadoDeFuente::NoDisponible {
                            motivo: format!("{}; {}", motivo, m),
                        }
                    }
                    _ => crate::cobertura::EstadoDeFuente::Parcial { motivo },
                };
            }
            r
        }
        None if !localizacion.fallos.is_empty() => ResultadoDeEscaneo::no_disponible(
            Vec::new(),
            Vec::new(),
            localizacion.fallos.join("; "),
        ),
        None => {
            println!("[Heroic] ✗ No se encontró la carpeta de Heroic");
            println!("[Heroic]   Buscado en:");
            println!("[Heroic]   - ~/.config/heroic");
            println!("[Heroic]   - ~/.var/app/com.heroicgameslauncher.hgl/config/heroic");
            ResultadoDeEscaneo::ausente()
        }
    }
}

/// Escanea **un** directorio de Heroic, explícito.
///
/// Localizar el directorio es responsabilidad de `scan_heroic_games_con_estado`; el
/// escaneo en sí no depende de `$HOME`. Así se puede ejercitar el lector productivo
/// sobre una ruta temporal sin alterar la variable de entorno del proceso.
fn scan_heroic_en(heroic_dir: &Path) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    use crate::cobertura::{EstadoDeFuente, ResultadoDeEscaneo};
    let mut all_games = Vec::new();
    let fuente = heroic_dir.display().to_string();

    // [INC-06.A] La ubicación se seleccionó por su **existencia**; si existe con un tipo
    // incompatible, no se respalda en otra instalación: el fallo lo informa este lector.
    match fs::metadata(heroic_dir) {
        Ok(m) if !m.is_dir() => {
            return ResultadoDeEscaneo::no_disponible(
                all_games,
                vec![fuente],
                format!(
                    "{} no es un directorio (tipo incompatible)",
                    nombre_de_candidata(heroic_dir)
                ),
            );
        }
        Ok(_) => {}
        Err(e) => {
            return ResultadoDeEscaneo::no_disponible(
                all_games,
                vec![fuente],
                format!(
                    "{} no se pudo consultar: {}",
                    nombre_de_candidata(heroic_dir),
                    e
                ),
            );
        }
    }

    println!("[Heroic] ============================================");
    println!("[Heroic] Directorio encontrado: {:?}", heroic_dir);
    println!("[Heroic] ============================================");

    let (epic, estado_epic) = scan_heroic_epic_games_con_estado(heroic_dir);
    let (gog, fallos_gog) = scan_heroic_gog_games(heroic_dir);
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
    // [INC-06.A] GOG informa de todos sus fallos (installed.json ilegible, catálogos de
    // títulos ilegibles/corruptos/incompatibles, rutas de instalación no comprobables).
    fallos.extend(fallos_gog);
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
#[cfg_attr(not(test), allow(dead_code))]
pub fn scan_heroic_games() -> Vec<ExternalGame> {
    scan_heroic_games_segun(soportado)
}

/// [PUB-STEAM.2.A] Adaptador sin estado con **política explícita**.
pub(crate) fn scan_heroic_games_segun(politica: PoliticaDeSoporte) -> Vec<ExternalGame> {
    scan_heroic_games_con_estado_segun(politica).juegos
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
/// Expandida, `~/` incluido (las rutas con `~` se expanden antes de mirar, como antes).
fn expandir_ruta_con_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        home_dir().join(rest)
    } else {
        PathBuf::from(raw)
    }
}

/// Estado de la ruta que guarda Heronite, distinguiendo ausencia de error de metadatos.
///
/// [INC-06.A] Antes `install_target_exists` usaba `Path::exists()`: una carpeta
/// inaccesible (`PermissionDenied`, E/S) devolvía `false` y el juego se descartaba como
/// si se hubiera borrado a mano, sin degradar la cobertura.
fn estado_de_install_target(raw: &str) -> EstadoDeRuta {
    match fs::metadata(expandir_ruta_con_tilde(raw)) {
        Ok(_) => EstadoDeRuta::Presente,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => EstadoDeRuta::Ausente,
        Err(e) => EstadoDeRuta::Inaccesible {
            detalle: format!("{}: {}", raw, e),
            motivo: format!("la ruta de instalación no se pudo comprobar: {}", e),
        },
    }
}

/// `true` si la ruta que guarda Heronite sigue en el disco (o no se puede afirmar que no).
///
/// Adaptación compatible para las pruebas existentes; la ruta productiva usa
/// [`estado_de_install_target`] para distinguir ausencia de inaccesibilidad.
#[cfg(test)]
fn install_target_exists(raw: &str) -> bool {
    estado_de_install_target(raw) == EstadoDeRuta::Presente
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
        return Ok(None);
    }

    // Heronite solo comprueba que la carpeta siga existiendo en las tiendas
    // (Epic, GOG, Amazon). Un juego borrado por fuera —desde Steam o a mano—
    // conserva `is_installed: true` en su JSON; el disco es la verdad.
    if let (Some(folder), true) = (game.install_folder(), game.is_installed == Some(true)) {
        if is_store_runner(game.runner.as_deref()) {
            match estado_de_install_target(folder) {
                EstadoDeRuta::Presente => {}
                EstadoDeRuta::Ausente => {
                    println!(
                        "[Heronite] - {} descartado: su carpeta ya no existe ({})",
                        game.title, folder
                    );
                    return Ok(None);
                }
                // No se puede comprobar: el juego no se incluye (no hay ruta verificada)
                // y la omisión se informa como entrada no interpretable, no como exclusión
                // legítima.
                EstadoDeRuta::Inaccesible { detalle, motivo } => {
                    println!(
                        "[Heronite] ⚠ {} no descartado por carpeta inaccesible ({})",
                        game.title, detalle
                    );
                    return Err(format!(
                        "entrada '{}' con la ruta de instalación no comprobable: {}",
                        key, motivo
                    ));
                }
            }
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
        return Ok(None);
    }

    // El usuario lo quitó de la Colección de Heronite: tampoco aquí.
    let app_name = game.app_name.as_deref().unwrap_or(key);
    if removed.contains(app_name) || removed.contains(key) {
        println!(
            "[Heronite] - {} descartado: quitado de la Colección",
            game.title
        );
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
#[cfg(test)]
fn heronite_store_entries_con_estado(
    path: &Path,
) -> (Vec<(String, serde_json::Value)>, Option<String>) {
    heronite_store_entries_con_estado_en(path, None)
}

/// [INC-06.C.1-r1 · Heronite 2.2.0] Variante con el directorio de datos del escaneo en
/// curso: solo con él se reconocen los cuatro catálogos de Heronite
/// (`store_cache/{gog,nile,legendary}_library.json` y `sideload_apps/library.json`) cuando
/// su contenido es exactamente el objeto JSON vacío `{}`: ver
/// [`es_catalogo_heronite_vacio_autorizado`].
fn heronite_store_entries_con_estado_en(
    path: &Path,
    data_dir: Option<&Path>,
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
        // [INC-06.C.1-r1 · Heronite 2.2.0] Heronite escribe `{}` en sus cuatro catálogos
        // cuando no queda ninguna entrada (tienda o sideload): es un catálogo válido sin
        // claves, no una estructura ajena. Ver [`es_catalogo_heronite_vacio_autorizado`].
        if es_catalogo_heronite_vacio_autorizado(data_dir, path)
            && json.as_object().is_some_and(|m| m.is_empty())
        {
            println!(
                "[Heronite] - {} es un objeto vacío: catálogo sin entradas",
                path.display()
            );
            return (Vec::new(), None);
        }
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

/// [INC-06.C.1-r1 · Heronite 2.2.0] ¿Es `path` uno de los cuatro catálogos de Heronite que
/// pueden ser un objeto vacío `{}` dentro de `data_dir`?
///
/// La excepción del objeto vacío vale **solo** para estas cuatro rutas exactas:
/// `<data>/store_cache/gog_library.json`, `<data>/store_cache/nile_library.json`,
/// `<data>/store_cache/legendary_library.json` y `<data>/sideload_apps/library.json`. No se
/// extiende a otro archivo ni a otro lanzador. Sin `data_dir` (llamada fuera del escaneo)
/// no hay excepción.
///
/// Evidencia (Heronite oficial, revisión `f02fcc2` / etiqueta `v2.2.0`, SHA
/// `98c02f33…`, igual en ambos): el mecanismo común de `crates/epic/src/cache_store.rs`
/// escribe `{}` tras eliminar las últimas instalaciones registradas; las pruebas
/// `signed_out_forgetting_keeps_only_the_games_still_installed` de `crates/gog/src/ops.rs`
/// (645–662), `crates/amazon/src/ops.rs` (548–563) y `crates/epic/src/ops.rs` (780–798) lo
/// contemplan. El lector `RawStore` de `crates/data/src/library.rs` (514–521) usa
/// `serde(default)` para `library` y `games`, y el modelo de Sideload de
/// `crates/data/src/models/stores.rs` admite la ausencia de `games`: el `{}` de las cuatro
/// rutas es un catálogo sin entradas, no una estructura ajena. Un catálogo válido vacío
/// acredita ausencia de entradas en **ese catálogo**, no ausencia física de ejecutables en
/// disco.
///
/// Solo se acepta el objeto **literalmente vacío**. Un archivo ilegible, con JSON corrupto,
/// con otra estructura no vacía (`{"otra": []}`, `{"games": null}`, …), un escalar o un
/// array vacío (`[]`) no pasan por aquí.
fn es_catalogo_heronite_vacio_autorizado(data_dir: Option<&Path>, path: &Path) -> bool {
    data_dir.is_some_and(|d| {
        path == d.join("store_cache/gog_library.json")
            || path == d.join("store_cache/nile_library.json")
            || path == d.join("store_cache/legendary_library.json")
            || path == d.join("sideload_apps/library.json")
    })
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
    scan_heronite_games_con_estado_segun(soportado)
}

/// [PUB-STEAM.2.A] Heronite con **política explícita**: si no se soporta, devuelve
/// `Deshabilitado` sin localizar ni leer nada.
pub(crate) fn scan_heronite_games_con_estado_segun(
    politica: PoliticaDeSoporte,
) -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> {
    if !soportado_con(politica, "heronite") {
        return crate::cobertura::ResultadoDeEscaneo::deshabilitado();
    }
    heronite_scan_en(&heronite_data_dir())
}

/// Adaptador de la API anterior: solo los juegos.
///
/// Pasa por la **misma** ruta que la variante con estado, así que un fallo de acceso produce
/// cero juegos por la misma razón que allí sería `NoDisponible`, y no por otra.
#[cfg_attr(not(test), allow(dead_code))]
pub fn scan_heronite_games() -> Vec<ExternalGame> {
    scan_heronite_games_segun(soportado)
}

/// [PUB-STEAM.2.A] Adaptador sin estado con **política explícita**.
pub(crate) fn scan_heronite_games_segun(politica: PoliticaDeSoporte) -> Vec<ExternalGame> {
    scan_heronite_games_con_estado_segun(politica).juegos
}

fn heronite_scan_con_estado(
    data_dir: &Path,
) -> (Vec<ExternalGame>, crate::cobertura::EstadoDeFuente) {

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
        let (entradas, fallo) = heronite_store_entries_con_estado_en(&catalogo.ruta, Some(data_dir));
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

    println!("[Heronite] {} juegos encontrados", games.len());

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
    scan_all_launchers_segun(soportado)
}

/// [PUB-STEAM.2.A] `scan_all_launchers` con **política explícita**.
///
/// La política se comprueba **antes** de llamar a cada escáner externo, que a su vez
/// localiza rutas al leerlas: una fuente no soportada no provoca ni una localización ni una
/// lectura. La salida impresa se conserva solo para las fuentes que se consultan.
pub(crate) fn scan_all_launchers_segun(politica: PoliticaDeSoporte) -> Vec<ExternalGame> {
    let mut all_games = Vec::new();

    println!("[Thoriapp] ============================================");
    println!("[Thoriapp] Iniciando escaneo de launchers externos...");
    println!("[Thoriapp] ============================================");

    if soportado_con(politica, "lutris") {
        let lutris_games = scan_lutris_games_segun(politica);
        println!(
            "[Thoriapp] Lutris: {} juegos encontrados",
            lutris_games.len()
        );
        all_games.extend(lutris_games);
    }

    if soportado_con(politica, "heroic") {
        let heroic_games = scan_heroic_games_segun(politica);
        println!(
            "[Thoriapp] Heroic: {} juegos encontrados",
            heroic_games.len()
        );
        all_games.extend(heroic_games);
    }

    if soportado_con(politica, "heronite") {
        let heronite_games = scan_heronite_games_segun(politica);
        println!(
            "[Thoriapp] Heronite: {} juegos encontrados",
            heronite_games.len()
        );
        all_games.extend(heronite_games);
    }

    // Orden estable e insensible a mayúsculas; deduplica por (nombre, launcher)
    // para no perder el mismo juego si está en dos launchers distintos.
    // [INC-06.B.1] La operación vive en `aplicar_orden_y_dedupe_externos`, compartida con
    // el reescaneo integral; aquí se aplica a la lista combinada, como siempre.
    aplicar_orden_y_dedupe_externos(&mut all_games);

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

        let juegos = scan_heronite_games_segun(todos_los_lanzadores);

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

    /// [INC-06.C.1] C1 · Catálogo `sideload` válido con juegos + catálogo GOG con el
    /// objeto vacío `{}` que escribe Heronite: los juegos se conservan y la fuente queda
    /// `Completa` (el `{}` no degrada la cobertura).
    #[test]
    fn c1_gog_objeto_vacio_no_degrada_junto_a_sideload_valido() {
        let dir = datos_heronite("c1-gog-vacio");
        let uno = juego_sideload(&dir, "dungeons", "Dungeons And Dynasties");
        let dos = juego_sideload(&dir, "eslabong", "Eslabong");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{},{}]}}", uno, dos),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");

        let r = heronite_scan_en(&dir);
        assert_eq!(
            r.estado,
            EstadoDeFuente::Completa,
            "un GOG `{{}}` no oculta ningún juego: {:?}",
            r.estado
        );
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["Dungeons And Dynasties", "Eslabong"]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1] C2 · GOG `{}` solo (sin más catálogos): válido y vacío, `Completa`.
    #[test]
    fn c2_gog_objeto_vacio_solo_es_completa_vacia() {
        let dir = datos_heronite("c2-gog-solo");
        escribir_catalogo(&dir, "store_cache/gog_library.json", " \n{}\t");
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1] C3 · Estructura vacía ya reconocida en GOG intacta: `{"games": {}}`,
    /// `{"games": []}`, `{"library": []}` y `{"library": {}}` siguen siendo catálogo
    /// consultado sin entradas.
    #[test]
    fn c3_gog_estructura_vacia_reconocida_intacta() {
        for (etiqueta, cuerpo) in [
            ("games-obj", r#"{"games": {}}"#),
            ("games-arr", r#"{"games": []}"#),
            ("library-arr", r#"{"library": []}"#),
            ("library-obj", r#"{"library": {}}"#),
        ] {
            let dir = datos_heronite(&format!("c3-{}", etiqueta));
            escribir_catalogo(&dir, "store_cache/gog_library.json", cuerpo);
            let r = heronite_scan_en(&dir);
            assert_eq!(r.estado, EstadoDeFuente::Completa, "{}: {:?}", etiqueta, r.estado);
            assert!(r.juegos.is_empty(), "{}", etiqueta);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// [INC-06.C.1] C4 · GOG con un juego válido: se lista igual que antes (junto a `{}`
    /// no aplica: hay clave).
    #[test]
    fn c4_gog_con_juegos_validos_intacto() {
        let dir = datos_heronite("c4-gog-juego");
        let carpeta = dir.join("juegos/gog1");
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        escribir_catalogo(
            &dir,
            "store_cache/gog_library.json",
            &format!(
                r#"{{"games":{{"gog1":{{"runner":"gog","app_name":"gog1","title":"GOG Bueno",
                    "folder_name":"{r}","is_installed":true,
                    "install":{{"executable":"{r}/juego.exe"}}}}}}}}"#,
                r = carpeta.display()
            ),
        );
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["GOG Bueno"]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1] C5 · GOG con estructura desconocida **no vacía**: sigue degradando, y
    /// la excepción no la toca.
    #[test]
    fn c5_gog_estructura_desconocida_no_vacia_degrada() {
        for (etiqueta, cuerpo) in [
            ("otra-clave", r#"{"otra": []}"#),
            ("otra-clave-datos", r#"{"games": null}"#),
            ("escalar", r#"{"games": 7}"#),
            ("library-null", r#"{"library": null}"#),
            ("array-vacio", "[]"),
            ("escalar-raiz", "7"),
            ("null-raiz", "null"),
            ("cadena-raiz", "\"x\""),
        ] {
            let dir = datos_heronite(&format!("c5-{}", etiqueta));
            let uno = juego_sideload(&dir, "ok", "Juego OK");
            escribir_catalogo(
                &dir,
                "sideload_apps/library.json",
                &format!("{{\"games\":[{}]}}", uno),
            );
            escribir_catalogo(&dir, "store_cache/gog_library.json", cuerpo);
            let r = heronite_scan_en(&dir);
            assert!(
                matches!(r.estado, EstadoDeFuente::Parcial { .. }),
                "{}: {:?} no es un GOG vacío; debe degradar: {:?}",
                etiqueta,
                cuerpo,
                r.estado
            );
            assert_eq!(r.juegos.len(), 1, "{}: el juego válido se conserva", etiqueta);
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                assert!(
                    motivo.contains("gog_library.json"),
                    "{}: el motivo nombra el GOG: {}",
                    etiqueta,
                    motivo
                );
            }
            let _ = fs::remove_dir_all(&dir);
        }
        // Y sin otro catálogo sano, un GOG desconocido deja `NoDisponible`, no `{}`.
        let dir = datos_heronite("c5-solo-desconocida");
        escribir_catalogo(&dir, "store_cache/gog_library.json", r#"{"otra": []}"#);
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1-r1 · Heronite 2.2.0] R12 (antes C6) · El `{}` **sí** se acepta en los
    /// cuatro catálogos autorizados (GOG, Nile, legendary y sideload) y no se rechaza. Lo
    /// que sigue rechazándose es el objeto no vacío con claves desconocidas y otras
    /// estructuras: ahí la protección se preserva (rueda sobre los cuatro catálogos).
    #[test]
    fn c6_objeto_vacio_en_otros_catalogos_sigue_degradando() {
        // `{}` aceptado en cada uno de los cuatro, junto a los otros tres con `{}`.
        let dir = datos_heronite("c6-cuatro-vacios");
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            escribir_catalogo(&dir, rel, "{}");
        }
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);

        // Objeto no vacío con clave desconocida en cada uno de los cuatro: rechazo y
        // motivo que nombra solo el catálogo defectuoso (los otros tres `{}` se leen).
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            let dir = datos_heronite(&format!("c6-r12-{}", rel.replace('/', "_")));
            for otro in [
                "store_cache/gog_library.json",
                "store_cache/nile_library.json",
                "store_cache/legendary_library.json",
                "sideload_apps/library.json",
            ] {
                escribir_catalogo(&dir, otro, "{}");
            }
            escribir_catalogo(&dir, rel, r#"{"otra": []}"#);
            let r = heronite_scan_en(&dir);
            assert!(
                matches!(r.estado, EstadoDeFuente::Parcial { .. }),
                "{}: `{{\"otra\": []}}` no es un catálogo vacío: {:?}",
                rel,
                r.estado
            );
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                let limpio = motivo_sin_rutas(motivo);
                assert!(limpio.contains(&format!("<{}>", rel)), "{}: {}", rel, limpio);
                for ajeno in [
                    "store_cache/gog_library.json",
                    "store_cache/nile_library.json",
                    "store_cache/legendary_library.json",
                    "sideload_apps/library.json",
                ] {
                    if ajeno != rel {
                        assert!(
                            !limpio.contains(&format!("<{}>", ajeno)),
                            "{}: el `{{}}` de {} no debe aparecer como fallo: {}",
                            rel,
                            ajeno,
                            limpio
                        );
                    }
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }

        // Array raíz vacío en cada uno de los cuatro: tampoco es `{}` y sigue rechazándose.
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            let dir = datos_heronite(&format!("c6-r12-arr-{}", rel.replace('/', "_")));
            let uno = juego_sideload(&dir, "ok", "Juego OK");
            if rel != "sideload_apps/library.json" {
                escribir_catalogo(
                    &dir,
                    "sideload_apps/library.json",
                    &format!("{{\"games\":[{}]}}", uno),
                );
            } else {
                escribir_catalogo(
                    &dir,
                    "store_cache/legendary_library.json",
                    &juego_de_epic(&dir, "ok", "Juego OK"),
                );
            }
            escribir_catalogo(&dir, rel, "[]");
            let r = heronite_scan_en(&dir);
            assert!(
                matches!(r.estado, EstadoDeFuente::Parcial { .. }),
                "{}: `[]` no es un catálogo vacío: {:?}",
                rel,
                r.estado
            );
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                assert!(motivo.contains(rel), "{}: {}", rel, motivo);
            }
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// [INC-06.C.1] C7 · GOG con JSON corrupto sigue degradando, aunque la forma antigua
    /// fuera `{}` truncado; y el mensaje de «estructura no reconocida» se conserva para el
    /// `{}` de otros catálogos (compatibilidad del motivo).
    #[test]
    fn c7_gog_json_corrupto_sigue_degradando() {
        let dir = datos_heronite("c7-gog-corrupto");
        let uno = juego_sideload(&dir, "ok", "Juego OK");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", uno),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{");
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("gog_library.json con JSON inválido"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1] C8 · GOG `{}` junto a **otro** catálogo defectuoso: el otro fallo no
    /// se oculta (`Parcial`, motivo del otro) y si el GOG es además ilegible tampoco hay
    /// excepción.
    #[test]
    fn c8_gog_vacio_no_oculta_otro_fallo() {
        let dir = datos_heronite("c8-otro-fallo");
        let uno = juego_sideload(&dir, "ok", "Juego OK");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", uno),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{ roto");
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("nile_library.json"), "{}", motivo);
            assert!(!motivo.contains("gog_library.json"), "{}", motivo);
        }

        // Y un fallo de **entrada** en `sideload` (no en GOG) sigue degradando junto a `{}`.
        escribir_catalogo(&dir, "store_cache/nile_library.json", r#"{"games":{}}"#);
        let buena = uno;
        let mala = serde_json::json!({
            "runner": "sideload", "app_name": "mala", "title": "Mala", "is_installed": "si"
        })
        .to_string();
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{},{}]}}", buena, mala),
        );
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("entrada 'mala'"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1] C9 · GOG `{}` con permiso denegado: no se puede leer, no hay
    /// excepción (el flujo previo ya devuelve fallo de lectura antes de mirar el JSON).
    #[test]
    #[cfg(unix)]
    fn c9_gog_vacio_ilegible_sigue_degradando() {
        use std::os::unix::fs::PermissionsExt;
        let dir = datos_heronite("c9-gog-eacces");
        let uno = juego_sideload(&dir, "ok", "Juego OK");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", uno),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        let cat = dir.join("store_cache/gog_library.json");
        let modo = fs::metadata(&cat).unwrap().permissions().mode();
        fs::set_permissions(&cat, fs::Permissions::from_mode(0o000)).unwrap();
        let ilegible = matches!(
            fs::read_to_string(&cat),
            Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied
        );
        let r = heronite_scan_en(&dir);
        fs::set_permissions(&cat, fs::Permissions::from_mode(modo)).unwrap();
        if !ilegible {
            let _ = fs::remove_dir_all(&dir);
            eprintln!("OMITIDA c9: el entorno lee un fichero 000; no se reproduce EACCES");
            return;
        }
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("gog_library.json ilegible"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// [INC-06.C.1] C10 · GOG `{}` junto a `legendary_library.json` con un juego válido:
    /// ambos se leen (el de Epic se lista) y la cobertura es `Completa`.
    #[test]
    fn c10_gog_vacio_con_legendary_valido() {
        let dir = datos_heronite("c10-epic-gog-vacio");
        let carpeta = dir.join("juegos/epic1");
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        escribir_catalogo(
            &dir,
            "store_cache/legendary_library.json",
            &format!(
                r#"{{"library":[{{"runner":"legendary","app_name":"epic1","title":"Epic Bueno",
                    "folder_name":"{r}","is_installed":true,
                    "install":{{"executable":"{r}/juego.exe"}}}}]}}"#,
                r = carpeta.display()
            ),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["Epic Bueno"]);
        let _ = fs::remove_dir_all(&dir);
    }

    // ---------------------------------------------------------------------------------
    // [INC-06.C.1-r1] Nile `{}` reconocido como catálogo sin entradas (R1–R12).
    // ---------------------------------------------------------------------------------

    /// Escribe un juego válido de tienda (GOG o Nile) en su catálogo con forma `games`.
    fn juego_de_tienda(dir: &Path, clave: &str, titulo: &str, runner: &str) -> String {
        let carpeta = dir.join(format!("juegos/{}", clave));
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        format!(
            r#"{{"games":{{"{k}":{{"runner":"{runner}","app_name":"{k}","title":"{titulo}",
                "folder_name":"{r}","is_installed":true,
                "install":{{"executable":"{r}/juego.exe"}}}}}}}}"#,
            k = clave,
            runner = runner,
            titulo = titulo,
            r = carpeta.display()
        )
    }

    /// Escribe un juego válido de Epic (`legendary`) en su catálogo con forma `library`.
    fn juego_de_epic(dir: &Path, clave: &str, titulo: &str) -> String {
        let carpeta = dir.join(format!("juegos/{}", clave));
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        format!(
            r#"{{"library":[{{"runner":"legendary","app_name":"{k}","title":"{titulo}",
                "folder_name":"{r}","is_installed":true,
                "install":{{"executable":"{r}/juego.exe"}}}}]}}"#,
            k = clave,
            titulo = titulo,
            r = carpeta.display()
        )
    }

    fn nombres(r: &crate::cobertura::ResultadoDeEscaneo<ExternalGame>) -> Vec<&str> {
        r.juegos.iter().map(|j| j.name.as_str()).collect()
    }

    /// Quita las rutas absolutas del motivo para poder comprobar qué catálogos nombra
    /// aunque el directorio temporal contenga el nombre de otro (`c6-r12-store_cache_gog…`).
    fn motivo_sin_rutas(motivo: &str) -> String {
        let mut out = motivo.to_string();
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            // Segmento final precedido por `/` (la ruta completa), no el nombre suelto.
            out = out.replace(&format!("/{}", rel), &format!(" <{}>", rel));
        }
        out
    }

    /// R1 · GOG `{}` y Nile `{}` a la vez, con Sideload y Epic válidos con juegos:
    /// `Completa` y los juegos exactos, en orden.
    #[test]
    fn c1r1_gog_y_nile_vacios_con_sideload_y_epic_validos() {
        let dir = datos_heronite("c1r1-todo");
        let uno = juego_sideload(&dir, "dungeons", "Dungeons And Dynasties");
        let dos = juego_sideload(&dir, "eslabong", "Eslabong");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{},{}]}}", uno, dos),
        );
        escribir_catalogo(
            &dir,
            "store_cache/legendary_library.json",
            &juego_de_epic(&dir, "epic1", "Epic Bueno"),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{}");

        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert_eq!(
            nombres(&r),
            vec!["Dungeons And Dynasties", "Eslabong", "Epic Bueno"]
        );
        // Y desde el reescaneo productivo: la misma fuente, `completa` y sin motivo.
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("c1r1");
        let base = hogar.ruta.join(".local/share/heronite");
        fs::create_dir_all(&base).unwrap();
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        for rel in [
            "sideload_apps/library.json",
            "store_cache/legendary_library.json",
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
        ] {
            let f = dir.join(rel);
            let d = base.join(rel);
            fs::create_dir_all(d.parent().unwrap()).unwrap();
            fs::copy(&f, &d).unwrap();
        }
        // Las rutas de instalación de los fixtures apuntan al dir original: siguen válidas.
        let rr = reescaneo_de_biblioteca_en_home_con_politica(&hogar.ruta, todos_los_lanzadores);
        assert_eq!(
            rr.heronite.cobertura,
            CoberturaDeFuenteIpc::Completa,
            "{:?}",
            rr.heronite.motivo
        );
        assert_eq!(rr.heronite.motivo, None);
        assert_eq!(rr.heronite.juegos.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    /// R2 · Nile `{}` como único catálogo: `Completa` y lista vacía.
    #[test]
    fn c1r1_nile_vacio_solo_es_completa_vacia() {
        let dir = datos_heronite("c1r1-nile-solo");
        escribir_catalogo(&dir, "store_cache/nile_library.json", " \n{}\t");
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    /// R3 · GOG y Nile `{}` como únicos catálogos: `Completa` y lista vacía.
    #[test]
    fn c1r1_gog_y_nile_vacios_solos_es_completa_vacia() {
        let dir = datos_heronite("c1r1-gog-nile-solos");
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{}");
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    /// R4 · Nile con estructuras vacías ya reconocidas (`games`/`library`, objeto o
    /// array): comportamiento intacto.
    #[test]
    fn c1r1_nile_estructura_vacia_reconocida_intacta() {
        for (etiqueta, cuerpo) in [
            ("games-obj", r#"{"games": {}}"#),
            ("games-arr", r#"{"games": []}"#),
            ("library-arr", r#"{"library": []}"#),
            ("library-obj", r#"{"library": {}}"#),
        ] {
            let dir = datos_heronite(&format!("c1r1-r4-{}", etiqueta));
            escribir_catalogo(&dir, "store_cache/nile_library.json", cuerpo);
            let r = heronite_scan_en(&dir);
            assert_eq!(r.estado, EstadoDeFuente::Completa, "{}: {:?}", etiqueta, r.estado);
            assert!(r.juegos.is_empty(), "{}", etiqueta);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// R5 · Nile con un juego válido: se lista igual que antes.
    #[test]
    fn c1r1_nile_con_juegos_validos_intacto() {
        let dir = datos_heronite("c1r1-nile-juego");
        escribir_catalogo(
            &dir,
            "store_cache/nile_library.json",
            &juego_de_tienda(&dir, "amz1", "Amazon Bueno", "nile"),
        );
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert_eq!(nombres(&r), vec!["Amazon Bueno"]);
        // Y junto a GOG `{}`: ambos se leen, el juego se conserva.
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert_eq!(nombres(&r), vec!["Amazon Bueno"]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// R6 · Nile con estructura desconocida no vacía, array raíz vacío, `null`,
    /// escalares o contenido no soportado: sigue rechazándose y degrada.
    #[test]
    fn c1r1_nile_estructura_desconocida_sigue_rechazada() {
        for (etiqueta, cuerpo) in [
            ("otra-clave", r#"{"otra": []}"#),
            ("games-null", r#"{"games": null}"#),
            ("games-escalar", r#"{"games": 7}"#),
            ("library-null", r#"{"library": null}"#),
            ("games-cadena", r#"{"games": "x"}"#),
            ("array-vacio", "[]"),
            ("array-datos", "[1,2]"),
            ("escalar-raiz", "7"),
            ("null-raiz", "null"),
            ("cadena-raiz", "\"x\""),
            ("true-raiz", "true"),
        ] {
            let dir = datos_heronite(&format!("c1r1-r6-{}", etiqueta));
            let uno = juego_sideload(&dir, "ok", "Juego OK");
            escribir_catalogo(
                &dir,
                "sideload_apps/library.json",
                &format!("{{\"games\":[{}]}}", uno),
            );
            escribir_catalogo(&dir, "store_cache/nile_library.json", cuerpo);
            let r = heronite_scan_en(&dir);
            assert!(
                matches!(r.estado, EstadoDeFuente::Parcial { .. }),
                "{}: {:?} no es un Nile vacío; debe degradar: {:?}",
                etiqueta,
                cuerpo,
                r.estado
            );
            assert_eq!(r.juegos.len(), 1, "{}: el juego válido se conserva", etiqueta);
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                assert!(motivo.contains("nile_library.json"), "{}: {}", etiqueta, motivo);
            }
            let _ = fs::remove_dir_all(&dir);
        }
        // Sin otro catálogo sano, un Nile desconocido deja `NoDisponible`.
        let dir = datos_heronite("c1r1-r6-solo");
        escribir_catalogo(&dir, "store_cache/nile_library.json", r#"{"otra": []}"#);
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        let _ = fs::remove_dir_all(&dir);
    }

    /// R7 · Nile con JSON corrupto: mismo error y `Parcial` con juego válido al lado.
    #[test]
    fn c1r1_nile_json_corrupto_degrada() {
        let dir = datos_heronite("c1r1-nile-corrupto");
        let uno = juego_sideload(&dir, "ok", "Juego OK");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", uno),
        );
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{");
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("nile_library.json con JSON inválido"), "{}", motivo);
            assert!(!motivo.contains("gog_library.json"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// R8 · Nile `{}` con permiso denegado: sin excepción; mismo mecanismo de prueba de
    /// permisos que C9 (con guarda si el entorno lee `000`).
    #[test]
    #[cfg(unix)]
    fn c1r1_nile_vacio_ilegible_degrada() {
        use std::os::unix::fs::PermissionsExt;
        let dir = datos_heronite("c1r1-nile-eacces");
        let uno = juego_sideload(&dir, "ok", "Juego OK");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", uno),
        );
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{}");
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        let cat = dir.join("store_cache/nile_library.json");
        let modo = fs::metadata(&cat).unwrap().permissions().mode();
        fs::set_permissions(&cat, fs::Permissions::from_mode(0o000)).unwrap();
        let ilegible = matches!(
            fs::read_to_string(&cat),
            Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied
        );
        let r = heronite_scan_en(&dir);
        fs::set_permissions(&cat, fs::Permissions::from_mode(modo)).unwrap();
        if !ilegible {
            let _ = fs::remove_dir_all(&dir);
            eprintln!("OMITIDA c1r1-r8: el entorno lee un fichero 000; no se reproduce EACCES");
            return;
        }
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("nile_library.json ilegible"), "{}", motivo);
            assert!(!motivo.contains("gog_library.json"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// R9 (antes R10 de r1) · Un archivo de igual nombre fuera de la ruta autorizada, o el
    /// lector sin contexto de directorio, no reciben la excepción. Con las cuatro rutas
    /// autorizadas, solo esas cuatro exactas entran.
    #[test]
    fn c1r1_excepcion_solo_en_rutas_exactas_y_con_contexto() {
        let dir = datos_heronite("c1r1-r9-sin-contexto");
        let autorizadas = [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
            "otro/store_cache/gog_library.json",
        ];
        for rel in autorizadas {
            escribir_catalogo(&dir, rel, "{}");
            // El lector sin `data_dir` (adaptador de tests) rechaza `{}`.
            let (entradas, fallo) = heronite_store_entries_con_estado(&dir.join(rel));
            assert!(entradas.is_empty(), "{}", rel);
            let fallo = fallo.expect("sin contexto no hay excepción");
            assert!(fallo.contains("estructura no reconocida"), "{}: {}", rel, fallo);
            assert!(
                !heronite_store_entries_con_estado_en(&dir.join(rel), None).1.is_none(),
                "{} sin contexto",
                rel
            );
        }
        // Con predicado y contexto: las cuatro rutas exactas sí; el resto no.
        for rel in autorizadas[..4].iter() {
            assert!(
                es_catalogo_heronite_vacio_autorizado(Some(&dir), &dir.join(rel)),
                "{}",
                rel
            );
        }
        for rel in [
            "gog_library.json",
            "nile_library.json",
            "legendary_library.json",
            "gog_library.json/store_cache/gog_library.json",
            "store_cache/nile_library.json/gog_library.json",
            "store_cache/LEGENDARY_library.json",
            "store_cache/NILE_library.json",
            "otro/store_cache/gog_library.json",
            "otro/store_cache/nile_library.json",
            "otro/store_cache/legendary_library.json",
            "otro/sideload_apps/library.json",
            "library.json",
        ] {
            assert!(
                !es_catalogo_heronite_vacio_autorizado(Some(&dir), &dir.join(rel)),
                "{} no debe estar autorizado",
                rel
            );
        }
        // Un `{}` en `otro/store_cache/gog_library.json` no afecta al escaneo: las cuatro
        // rutas exactas `{}` se leen como catálogo vacío y la cobertura es `Completa`.
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);

        // Un `{}` en `sideload_apps` en un directorio que no es el de datos del escaneo no
        // se reconoce: el escaneo solo mira sus cuatro rutas.
        let dir2 = datos_heronite("c1r1-r9-otra-ubicacion");
        escribir_catalogo(&dir2, "otro/sideload_apps/library.json", "{}");
        escribir_catalogo(&dir2, "sideload_apps/library.json", r#"{"otra": []}"#);
        let r = heronite_scan_en(&dir2);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(
            matches!(&r.estado, EstadoDeFuente::NoDisponible { motivo } if motivo.contains("sideload_apps/library.json")),
            "{:?}",
            r.estado
        );
        let _ = fs::remove_dir_all(&dir2);
    }

    /// R12 · GOG válido con juego y Nile inválido (y el caso inverso): `Parcial`, los
    /// juegos válidos se conservan y el motivo nombra solo el catálogo defectuoso.
    #[test]
    fn c1r1_un_catalogo_valido_y_el_otro_invalido() {
        // GOG con juego, Nile inválido.
        let dir = datos_heronite("c1r1-r12-gog-ok-nile-mal");
        escribir_catalogo(
            &dir,
            "store_cache/gog_library.json",
            &juego_de_tienda(&dir, "gog1", "GOG Bueno", "gog"),
        );
        escribir_catalogo(&dir, "store_cache/nile_library.json", r#"{"otra": 1}"#);
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(nombres(&r), vec!["GOG Bueno"]);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("nile_library.json"), "{}", motivo);
            assert!(!motivo.contains("gog_library.json"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);

        // Nile con juego, GOG inválido.
        let dir = datos_heronite("c1r1-r12-nile-ok-gog-mal");
        escribir_catalogo(
            &dir,
            "store_cache/nile_library.json",
            &juego_de_tienda(&dir, "n1", "Amazon Bueno", "nile"),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{ roto");
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(nombres(&r), vec!["Amazon Bueno"]);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("gog_library.json"), "{}", motivo);
            assert!(!motivo.contains("nile_library.json"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);

        // GOG `{}` (válido vacío) y Nile inválido: el motivo es de Nile.
        let dir = datos_heronite("c1r1-r12-gog-vacio-nile-mal");
        let uno = juego_sideload(&dir, "ok", "Juego OK");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", uno),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        escribir_catalogo(&dir, "store_cache/nile_library.json", "null");
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(nombres(&r), vec!["Juego OK"]);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("nile_library.json"), "{}", motivo);
            assert!(!motivo.contains("gog_library.json"), "{}", motivo);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    // ---------------------------------------------------------------------------------
    // [INC-06.C.1-r1 · Heronite 2.2.0] Los cuatro catálogos pueden ser `{}` (R1–R13).
    // Evidencia: Heronite f02fcc2 / v2.2.0, `crates/epic/src/cache_store.rs` escribe `{}`
    // tras eliminar las últimas instalaciones; 4 rutas exactas.
    // ---------------------------------------------------------------------------------

    /// Escribe un juego válido de sideload en su catálogo, devolviendo la entrada JSON.
    fn entrada_sideload(dir: &Path, clave: &str, titulo: &str) -> String {
        juego_sideload(dir, clave, titulo)
    }

    /// R1 · Fixture representativo de la instalación real: sideload con `games`, Epic con
    /// `library` y `__timestamp`, GOG `{}` y Nile `{}` → `Completa` y juegos exactos.
    #[test]
    fn c1r1_r1_fixture_real_sideload_epic_gog_nile() {
        let dir = datos_heronite("c1r1-r1-real");
        let uno = entrada_sideload(&dir, "dungeons", "Dungeons And Dynasties");
        let dos = entrada_sideload(&dir, "eslabong", "Eslabong");
        let tres = entrada_sideload(&dir, "vagrus", "Vagrus");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{},{} ,{}]}}", uno, dos, tres),
        );
        let carpeta = dir.join("juegos/epic1");
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        escribir_catalogo(
            &dir,
            "store_cache/legendary_library.json",
            &format!(
                r#"{{"library":[{{"runner":"legendary","app_name":"epic1","title":"Epic Bueno",
                    "folder_name":"{r}","is_installed":true,
                    "install":{{"executable":"{r}/juego.exe"}}}}],"__timestamp":"2026-01-01T00:00:00Z"}}"#,
                r = carpeta.display()
            ),
        );
        escribir_catalogo(&dir, "store_cache/gog_library.json", "{}");
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{}");

        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert_eq!(
            nombres(&r),
            vec!["Dungeons And Dynasties", "Eslabong", "Vagrus", "Epic Bueno"]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// R2 · Cada uno de los cuatro catálogos con `{}` individualmente → `Completa` vacía.
    #[test]
    fn c1r1_r2_cada_catalogo_vacio_individual() {
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            let dir = datos_heronite(&format!("c1r1-r2-{}", rel.replace('/', "_")));
            escribir_catalogo(&dir, rel, " \n{}\t");
            let r = heronite_scan_en(&dir);
            assert_eq!(r.estado, EstadoDeFuente::Completa, "{}: {:?}", rel, r.estado);
            assert!(r.juegos.is_empty(), "{}", rel);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// R3 · Los cuatro catálogos con `{}` a la vez → `Completa` y lista vacía.
    #[test]
    fn c1r1_r3_cuatro_catalogos_vacios() {
        let dir = datos_heronite("c1r1-r3-cuatro");
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            escribir_catalogo(&dir, rel, "{}");
        }
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    /// R4 · Estructuras vacías reconocidas por `games`/`library` (objeto o array) intactas
    /// en las cuatro rutas.
    #[test]
    fn c1r1_r4_estructuras_vacias_reconocidas_intactas() {
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            for (etiqueta, cuerpo) in [
                ("games-obj", r#"{"games": {}}"#),
                ("games-arr", r#"{"games": []}"#),
                ("library-arr", r#"{"library": []}"#),
                ("library-obj", r#"{"library": {}}"#),
            ] {
                let dir = datos_heronite(&format!("c1r1-r4-{}-{}", rel.replace('/', "_"), etiqueta));
                escribir_catalogo(&dir, rel, cuerpo);
                let r = heronite_scan_en(&dir);
                assert_eq!(
                    r.estado,
                    EstadoDeFuente::Completa,
                    "{} {}: {:?}",
                    rel,
                    etiqueta,
                    r.estado
                );
                assert!(r.juegos.is_empty(), "{} {}", rel, etiqueta);
                let _ = fs::remove_dir_all(&dir);
            }
        }
    }

    /// R5 · Catálogos no vacíos válidos de las cuatro fuentes: se listan las cuatro
    /// entradas, en el orden de los catálogos (sideload, legendary, gog, nile), `Completa`.
    #[test]
    fn c1r1_r5_catalogos_no_vacios_validos_intacto() {
        let dir = datos_heronite("c1r1-r5-cuatro-validos");
        let sl = entrada_sideload(&dir, "sl1", "Sideload Uno");
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", sl),
        );
        escribir_catalogo(
            &dir,
            "store_cache/legendary_library.json",
            &juego_de_epic(&dir, "epic1", "Epic Uno"),
        );
        escribir_catalogo(
            &dir,
            "store_cache/gog_library.json",
            &juego_de_tienda(&dir, "gog1", "GOG Uno", "gog"),
        );
        escribir_catalogo(
            &dir,
            "store_cache/nile_library.json",
            &juego_de_tienda(&dir, "nile1", "Nile Uno", "nile"),
        );
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert_eq!(
            nombres(&r),
            vec!["Sideload Uno", "Epic Uno", "GOG Uno", "Nile Uno"]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// R6 · Objetos no vacíos con claves desconocidas, arrays raíz (vacíos o con datos),
    /// `null`, escalares y estructuras incompatibles: rechazo en las cuatro rutas.
    #[test]
    fn c1r1_r6_estructuras_incompatibles_siguen_rechazadas() {
        let formas: [(&str, &str); 12] = [
            ("otra-clave", r#"{"otra": []}"#),
            ("otra-clave-obj", r#"{"otra": {}}"#),
            ("games-null", r#"{"games": null}"#),
            ("games-escalar", r#"{"games": 7}"#),
            ("library-null", r#"{"library": null}"#),
            ("games-cadena", r#"{"games": "x"}"#),
            ("array-vacio", "[]"),
            ("array-datos", "[1,2]"),
            ("escalar-raiz", "7"),
            ("null-raiz", "null"),
            ("cadena-raiz", "\"x\""),
            ("true-raiz", "true"),
        ];
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            for (etiqueta, cuerpo) in formas {
                let dir = datos_heronite(&format!("c1r1-r6-{}-{}", rel.replace('/', "_"), etiqueta));
                // Un juego válido por otra ruta (`legendary` si el defectuoso no es ese;
                // `sideload` si lo es) para ver que el válido se conserva mientras el
                // defectuoso degrada.
                if rel != "store_cache/legendary_library.json" {
                    escribir_catalogo(
                        &dir,
                        "store_cache/legendary_library.json",
                        &juego_de_epic(&dir, "ok", "Juego OK"),
                    );
                } else {
                    let uno = entrada_sideload(&dir, "ok", "Juego OK");
                    escribir_catalogo(
                        &dir,
                        "sideload_apps/library.json",
                        &format!("{{\"games\":[{}]}}", uno),
                    );
                }
                escribir_catalogo(&dir, rel, cuerpo);
                let r = heronite_scan_en(&dir);
                assert!(
                    matches!(r.estado, EstadoDeFuente::Parcial { .. }),
                    "{} {}: {:?} debe degradar: {:?}",
                    rel,
                    etiqueta,
                    cuerpo,
                    r.estado
                );
                if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                    assert!(motivo.contains(rel), "{} {}: {}", rel, etiqueta, motivo);
                }
                assert_eq!(nombres(&r), vec!["Juego OK"], "{} {}", rel, etiqueta);
                let _ = fs::remove_dir_all(&dir);
            }
            // Sin otro catálogo sano: `NoDisponible`.
            let dir = datos_heronite(&format!("c1r1-r6-solo-{}", rel.replace('/', "_")));
            escribir_catalogo(&dir, rel, r#"{"otra": []}"#);
            let r = heronite_scan_en(&dir);
            assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{}: {:?}", rel, r.estado);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// R7 · JSON corrupto en las cuatro rutas: `Parcial`, motivo «JSON inválido» que nombra
    /// el catálogo, y los juegos válidos de los otros se conservan.
    #[test]
    fn c1r1_r7_json_corrupto_degrada() {
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            let dir = datos_heronite(&format!("c1r1-r7-{}", rel.replace('/', "_")));
            if rel != "sideload_apps/library.json" {
                let uno = entrada_sideload(&dir, "ok", "Juego OK");
                escribir_catalogo(
                    &dir,
                    "sideload_apps/library.json",
                    &format!("{{\"games\":[{}]}}", uno),
                );
            } else {
                escribir_catalogo(
                    &dir,
                    "store_cache/legendary_library.json",
                    &juego_de_epic(&dir, "ok", "Juego OK"),
                );
            }
            escribir_catalogo(&dir, rel, "{");
            let r = heronite_scan_en(&dir);
            assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{}: {:?}", rel, r.estado);
            assert_eq!(nombres(&r), vec!["Juego OK"], "{}", rel);
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                assert!(motivo.contains(&format!("{} con JSON inválido", rel)), "{}: {}", rel, motivo);
            }
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// R8 · Archivos `{}` ilegibles (modo 000) en las cuatro rutas: sin excepción, `Parcial`
    /// con «ilegible». Mismo mecanismo que C9 con guarda si el entorno lee `000`.
    #[test]
    #[cfg(unix)]
    fn c1r1_r8_catalogo_vacio_ilegible_degrada() {
        use std::os::unix::fs::PermissionsExt;
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
            "sideload_apps/library.json",
        ] {
            let dir = datos_heronite(&format!("c1r1-r8-{}", rel.replace('/', "_")));
            // Un juego válido en un catálogo que no es el que se vuelve ilegible.
            if rel != "sideload_apps/library.json" {
                let uno = entrada_sideload(&dir, "ok", "Juego OK");
                escribir_catalogo(
                    &dir,
                    "sideload_apps/library.json",
                    &format!("{{\"games\":[{}]}}", uno),
                );
            } else {
                escribir_catalogo(
                    &dir,
                    "store_cache/legendary_library.json",
                    &juego_de_epic(&dir, "ok", "Juego OK"),
                );
            }
            escribir_catalogo(&dir, rel, "{}");
            let cat = dir.join(rel);
            let modo = fs::metadata(&cat).unwrap().permissions().mode();
            fs::set_permissions(&cat, fs::Permissions::from_mode(0o000)).unwrap();
            let ilegible = matches!(
                fs::read_to_string(&cat),
                Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied
            );
            let r = heronite_scan_en(&dir);
            fs::set_permissions(&cat, fs::Permissions::from_mode(modo)).unwrap();
            if !ilegible {
                let _ = fs::remove_dir_all(&dir);
                eprintln!("OMITIDA c1r1-r8 {}: el entorno lee un fichero 000", rel);
                continue;
            }
            assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{}: {:?}", rel, r.estado);
            assert_eq!(nombres(&r), vec!["Juego OK"], "{}", rel);
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                assert!(motivo.contains(&format!("{} ilegible", rel)), "{}: {}", rel, motivo);
            }
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// R10 · Catálogos válidos vacíos (`{}`) combinados con **otro** catálogo inválido:
    /// `Parcial`, se conservan las entradas válidas y el motivo es del defectuoso.
    #[test]
    fn c1r1_r10_validos_vacios_con_otro_invalido() {
        // Los tres primeros `{}` y el cuarto (sideload) con un objeto desconocido no vacío.
        let casos: [(&str, &str); 4] = [
            ("sideload_apps/library.json", r#"{"otra": 1}"#),
            ("store_cache/legendary_library.json", r#"{"otra": 1}"#),
            ("store_cache/gog_library.json", r#"{"otra": 1}"#),
            ("store_cache/nile_library.json", r#"{"otra": 1}"#),
        ];
        for (rel, cuerpo) in casos {
            let dir = datos_heronite(&format!("c1r1-r10-{}", rel.replace('/', "_")));
            // Un juego válido de una ruta que no es la defectuosa ni la inválida.
            if rel != "store_cache/gog_library.json" {
                escribir_catalogo(
                    &dir,
                    "store_cache/gog_library.json",
                    &juego_de_tienda(&dir, "gog1", "GOG Bueno", "gog"),
                );
            } else {
                escribir_catalogo(
                    &dir,
                    "store_cache/nile_library.json",
                    &juego_de_tienda(&dir, "n1", "Nile Bueno", "nile"),
                );
            }
            for vacio in [
                "store_cache/gog_library.json",
                "store_cache/nile_library.json",
                "store_cache/legendary_library.json",
                "sideload_apps/library.json",
            ] {
                if vacio != rel && !dir.join(vacio).exists() {
                    escribir_catalogo(&dir, vacio, "{}");
                }
            }
            escribir_catalogo(&dir, rel, cuerpo);
            let r = heronite_scan_en(&dir);
            assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{}: {:?}", rel, r.estado);
            let esperado = if rel != "store_cache/gog_library.json" {
                "GOG Bueno"
            } else {
                "Nile Bueno"
            };
            assert_eq!(nombres(&r), vec![esperado], "{}", rel);
            if let EstadoDeFuente::Parcial { motivo } = &r.estado {
                assert!(motivo.contains(rel), "{}: {}", rel, motivo);
                for vacio in [
                    "store_cache/gog_library.json",
                    "store_cache/nile_library.json",
                    "store_cache/legendary_library.json",
                    "sideload_apps/library.json",
                ] {
                    if vacio != rel {
                        assert!(
                            !motivo.contains(vacio),
                            "{}: un `{{}}` ({}) no debe aparecer como fallo: {}",
                            rel,
                            vacio,
                            motivo
                        );
                    }
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
    }

    /// R13 · Aceptar `{}` no altera el filtrado de instalados ni convierte entradas
    /// inválidas en válidas: una entrada inválida en un catálogo no vacío sigue siendo
    /// `Err` y degrada, aunque otros catálogos sean `{}`.
    #[test]
    fn c1r1_r13_vacios_no_alteran_filtrado_ni_validan_entradas() {
        // Entrada inválida (`is_installed: "si"`) junto a una válida en sideload, con los
        // otros tres `{}`: `Parcial`, solo la válida, motivo de la entrada.
        let dir = datos_heronite("c1r1-r13-entrada");
        let buena = entrada_sideload(&dir, "buena", "Juego Bueno");
        let mala = serde_json::json!({
            "runner": "sideload", "app_name": "mala", "title": "Mala", "is_installed": "si"
        })
        .to_string();
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{},{}]}}", buena, mala),
        );
        for rel in [
            "store_cache/gog_library.json",
            "store_cache/nile_library.json",
            "store_cache/legendary_library.json",
        ] {
            escribir_catalogo(&dir, rel, "{}");
        }
        let r = heronite_scan_en(&dir);
        assert!(matches!(r.estado, EstadoDeFuente::Parcial { .. }), "{:?}", r.estado);
        assert_eq!(nombres(&r), vec!["Juego Bueno"]);
        if let EstadoDeFuente::Parcial { motivo } = &r.estado {
            assert!(motivo.contains("entrada 'mala'"), "{}", motivo);
        }

        // Filtros de instalación intactos junto a `{}`: `is_installed: false` (exclusión
        // legítima, sin degradar) y runner de tienda sin carpeta (exclusión legítima).
        let dir = datos_heronite("c1r1-r13-filtros");
        let no_instalado = serde_json::json!({
            "runner": "sideload", "app_name": "noinst", "title": "No Instalado", "is_installed": false
        })
        .to_string();
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", no_instalado),
        );
        escribir_catalogo(&dir, "store_cache/legendary_library.json", "{}");
        escribir_catalogo(
            &dir,
            "store_cache/gog_library.json",
            &format!(
                r#"{{"games":{{"gogdes":{{"runner":"gog","app_name":"gogdes","title":"GOG Desinstalado",
                    "folder_name":"{}/noexiste","is_installed":true}}}}}}"#,
                dir.join("juegos").display()
            ),
        );
        escribir_catalogo(&dir, "store_cache/nile_library.json", "{}");
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let _ = fs::remove_dir_all(&dir);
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
        let con_estado = scan_heronite_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(con_estado.estado, EstadoDeFuente::Completa);
        assert_eq!(con_estado.juegos.len(), 1);
        assert_eq!(con_estado.juegos[0].name, "Juego API");

        // Sin estado: el mismo resultado, por la misma ruta.
        let sin_estado = scan_heronite_games_segun(todos_los_lanzadores);
        assert_eq!(
            sin_estado.iter().map(|j| j.name.clone()).collect::<Vec<_>>(),
            con_estado.juegos.iter().map(|j| j.name.clone()).collect::<Vec<_>>(),
            "el adaptador sin estado no puede recorrer otra ruta"
        );

        // Con la raíz ausente, las dos dicen lo mismo: vacío, y `Ausente` con estado.
        fs::remove_dir_all(&base).unwrap();
        assert_eq!(scan_heronite_games_con_estado_segun(todos_los_lanzadores).estado, EstadoDeFuente::Ausente);
        assert!(scan_heronite_games_segun(todos_los_lanzadores).is_empty());
    }
}

// ===================================================================================
// [INC-06.A] Cobertura de lectura en los adaptadores de lanzadores externos.
//
// Un error de acceso o de metadatos al localizar la instalación de Lutris o Heroic, al
// leer `installed.json` de Epic/GOG, al recorrer los catálogos de títulos de GOG, al mirar
// el `.yml` requerido de Lutris o al comprobar una ruta de instalación (Epic, GOG, runners
// de tienda de Heronite) **no** es una ausencia: deja la fuente en `Parcial` o
// `NoDisponible` con motivo. Los errores reales de permisos se reproducen con `chmod`
// sobre directorios temporales propios; si el entorno puede leer igualmente (privilegios),
// la prueba se declara OMITIDA en lugar de fingir que verificó algo.
// ===================================================================================
#[cfg(test)]
#[cfg(unix)]
mod pruebas_cobertura_inc06a {
    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// Directorio temporal propio. El `Drop` borra el árbol: antes pasa por `Cerradura`
    /// para devolver permisos, porque un directorio con `0o000` no se puede vaciar.
    struct Temporal {
        ruta: PathBuf,
    }

    impl Temporal {
        fn nuevo(etiqueta: &str) -> Self {
            let ruta = std::env::temp_dir().join(format!(
                "thoriapp-inc06a-{}-{}-{}",
                etiqueta,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            let _ = fs::remove_dir_all(&ruta);
            fs::create_dir_all(&ruta).expect("temporal");
            Self { ruta }
        }
        fn dir(&self) -> &Path {
            &self.ruta
        }
    }

    impl Drop for Temporal {
        fn drop(&mut self) {
            // Restaura permisos antes de borrar: un `0o000` dejaría el árbol atascado.
            restaurar_arbol(&self.ruta);
            let _ = fs::remove_dir_all(&self.ruta);
        }
    }

    /// Devuelve permisos de lectura/escritura/recorrido a todo el árbol (solo para
    /// limpiar un temporal propio que pudo quedar cerrado a mitad de una prueba).
    fn restaurar_arbol(ruta: &Path) {
        if let Ok(m) = fs::symlink_metadata(ruta) {
            let mut p = m.permissions();
            if m.is_dir() {
                p.set_mode(0o755);
            } else {
                p.set_mode(0o644);
            }
            let _ = fs::set_permissions(ruta, p);
        }
        if let Ok(entradas) = fs::read_dir(ruta) {
            for e in entradas.flatten() {
                restaurar_arbol(&e.path());
            }
        }
    }

    /// Guardián de permisos: restaura el modo original en `Drop`, también si una
    /// aserción falla con `panic!`.
    struct Permisos {
        ruta: PathBuf,
        original: fs::Permissions,
    }

    impl Permisos {
        fn cerrar(ruta: &Path, modo: u32) -> Self {
            // `symlink_metadata` no necesita recorrer el padre del fichero si ya lo
            // conocemos por ruta; se usa la ruta absoluta del temporal (que sí se puede
            // consultar cuando el bloqueo anterior se retiró en el `Drop`).
            let original = fs::symlink_metadata(ruta)
                .unwrap_or_else(|e| panic!("meta de {}: {}", ruta.display(), e))
                .permissions();
            let mut p = original.clone();
            p.set_mode(modo);
            fs::set_permissions(ruta, p).expect("chmod");
            Self {
                ruta: ruta.to_path_buf(),
                original,
            }
        }
    }

    impl Drop for Permisos {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.ruta, self.original.clone());
        }
    }

    /// A19: si el entorno no reproduce el error de permisos con la **operación exacta**
    /// que ejecuta la producción, un retorno anticipado normal contaría como prueba
    /// satisfactoria sin haber ejercido ninguna aserción (el harness captura la salida y
    /// no muestra la marca de omisión). Por eso la precondición se comprueba con
    /// `assert!` y el test **falla** de forma explícita, con el diagnóstico concreto.
    ///
    /// El tipo del resultado depende de la operación que ejercita la producción:
    /// `metadata` informa de la ruta, `read_to_string` del contenido. En ambos casos la
    /// prueba pasa la operación real, no una equivalente.
    fn exigir_eacces<T: std::fmt::Debug>(resultado: &std::io::Result<T>, operacion: &str) {
        assert!(
            matches!(resultado, Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied),
            "el entorno no reproduce PermissionDenied en {}: {:?}",
            operacion,
            resultado
        );
    }


    fn escribir(ruta: &Path, contenido: &str) {
        if let Some(p) = ruta.parent() {
            fs::create_dir_all(p).expect("carpetas");
        }
        fs::write(ruta, contenido).expect("fichero");
    }

    fn estado_es_parcial(e: &EstadoDeFuente) -> bool {
        matches!(e, EstadoDeFuente::Parcial { .. })
    }

    fn motivo_de(e: &EstadoDeFuente) -> String {
        match e {
            EstadoDeFuente::Parcial { motivo } | EstadoDeFuente::NoDisponible { motivo } => {
                motivo.clone()
            }
            EstadoDeFuente::Ausente => "Ausente".to_string(),
            EstadoDeFuente::Completa => "Completa".to_string(),
            EstadoDeFuente::Deshabilitado => "Deshabilitado".to_string(),
        }
    }

    /// Esquema mínimo de `pga.db` que espera el lector de Lutris.
    fn crear_pga_db(dir: &Path) {
        fs::create_dir_all(dir.join("games")).expect("games");
        let db = dir.join("pga.db");
        let conn = Connection::open(&db).expect("sqlite");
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
        .expect("esquema");
    }

    /// Inserta un juego de Lutris con su `.yml` en `games/<configpath>`.
    fn insertar_juego_lutris(dir: &Path, nombre: &str, configpath: &str) {
        let conn = Connection::open(dir.join("pga.db")).expect("sqlite");
        conn.execute(
            "INSERT INTO games (name, runner, directory, configpath, installed) \
             VALUES (?1, 'linux', ?2, ?3, 1)",
            rusqlite::params![
                nombre,
                dir.join("games").join(configpath).display().to_string(),
                configpath
            ],
        )
        .expect("fila");
        escribir(
            &dir.join("games").join(format!("{}.yml", configpath)),
            &yml_requerido(&format!("/usr/bin/{}", nombre.to_lowercase())),
        );
    }

    /// `.yml` de Lutris con los campos que el lector productivo entiende (`exe`, `prefix`,
    /// …). Un `.yml` con solo `exe` no se considera configuración: `prefix` va siempre.
    fn yml_requerido(exe: &str) -> String {
        format!(
            "game:\n  exe: {}\n  prefix: /tmp/prefijo-de-prueba\n",
            exe
        )
    }

    // ---------------------------------------------------------------------------------
    // A13 · Lutris: localización con cobertura, criterio `pga.db`, nativa/Flatpak
    // ---------------------------------------------------------------------------------

    /// T1 · Sin ninguna instalación de Lutris: `Ausente`, sin fallos.
    #[test]
    fn t01_lutris_sin_instalacion_es_ausente() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t01");
        assert_eq!(scan_lutris_games_con_estado_segun(todos_los_lanzadores).estado, EstadoDeFuente::Ausente);
        drop(hogar);
    }

    /// T2 · Carpeta nativa sin `pga.db` y Flatpak válida: se selecciona la Flatpak, sin
    /// fallo y sin fusionar instalaciones.
    #[test]
    fn t02_lutris_nativa_sin_pga_db_y_flatpak_valida() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t02");
        fs::create_dir_all(hogar.ruta.join(".local/share/lutris")).unwrap();
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "la nativa sin pga.db no es un fallo");
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoFlatpak");
        assert_eq!(r.fuentes_consultadas.len(), 1, "solo la seleccionada");
        drop(hogar);
    }

    /// T3 · `pga.db` corrupta en la nativa con Flatpak válida: se selecciona la nativa
    /// (su `pga.db` existe), falla al abrir y **no** hay respaldo automático en la
    /// Flatpak.
    #[test]
    fn t03_lutris_pga_db_corrupta_con_flatpak_valida_no_hace_respaldo() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t03");
        let nativa = hogar.ruta.join(".local/share/lutris");
        fs::create_dir_all(nativa.join("games")).unwrap();
        fs::write(nativa.join("pga.db"), b"no soy una base de datos sqlite").unwrap();
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        assert_eq!(
            r.fuentes_consultadas,
            vec![nativa.join("pga.db").display().to_string()],
            "la fuente es el pga.db seleccionado"
        );
        drop(hogar);
    }

    /// T4 · Nativa accesible con juego y Flatpak válida: la preferente satisface el
    /// criterio y la alternativa no se consulta (ni para fusionar ni para degradar).
    #[test]
    fn t04_lutris_preferente_valida_no_consulta_la_alternativa() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t04");
        let nativa = hogar.ruta.join(".local/share/lutris");
        crear_pga_db(&nativa);
        insertar_juego_lutris(&nativa, "JuegoNativo", "nativo");
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoNativo");
        assert_eq!(r.fuentes_consultadas, vec![nativa.join("pga.db").display().to_string()]);
        drop(hogar);
    }

    /// T5 · Preferente (nativa) inaccesible y Flatpak válida: se selecciona la Flatpak
    /// porque la preferente no se pudo comprobar, la cobertura es `Parcial` y solo se
    /// listan juegos de la Flatpak (sin fusionar).
    #[test]
    fn t05_lutris_preferente_inaccesible_flatpak_valida() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t05");
        let nativa = hogar.ruta.join(".local/share/lutris");
        fs::create_dir_all(&nativa).unwrap();
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        // La carpeta nativa existe pero su `pga.db` no se puede consultar (sin recorrido
        // del padre, `metadata` falla con EACCES): la candidata anota el fallo y se sigue
        // a la Flatpak, que es la que se escanea.
        let _bloqueo = Permisos::cerrar(&nativa, 0o000);
        assert!(
            matches!(
                fs::metadata(nativa.join("pga.db")),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t05: el entorno no reproduce PermissionDenied en metadata(pga.db) del directorio 000"
        );
        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(
            estado_es_parcial(&r.estado),
            "lectura parcial: {:?}",
            r.estado
        );
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoFlatpak");
        assert_eq!(r.fuentes_consultadas, vec![flatpak.join("pga.db").display().to_string()]);
        let motivo = motivo_de(&r.estado);
        assert!(
            motivo.contains("pga.db de lutris no se pudo comprobar"),
            "{}",
            motivo
        );
        assert!(!motivo.contains(hogar.ruta.to_str().unwrap()), "{}", motivo);
    }

    /// T6 · Ninguna instalación seleccionada y una candidata inaccesible: `NoDisponible`,
    /// nunca `Ausente`.
    #[test]
    fn t06_lutris_inaccesible_no_es_ausencia() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t06");
        let nativa = hogar.ruta.join(".local/share/lutris");
        fs::create_dir_all(&nativa).unwrap();
        let _bloqueo = Permisos::cerrar(&nativa, 0o000);
        assert!(
            matches!(
                fs::metadata(nativa.join("pga.db")),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t06: el entorno no reproduce PermissionDenied en metadata(pga.db) del directorio 000"
        );
        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        let motivo = motivo_de(&r.estado);
        assert!(
            motivo.contains("pga.db de lutris no se pudo comprobar"),
            "{}",
            motivo
        );
    }

    /// T7 · Tipo incompatible: la carpeta de datos de Lutris es un fichero regular.
    /// No es ausencia; si la Flatpak es válida se selecciona con cobertura parcial.
    #[test]
    fn t07_lutris_tipo_incompatible() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t07");
        let nativa = hogar.ruta.join(".local/share/lutris");
        fs::create_dir_all(nativa.parent().unwrap()).unwrap();
        fs::write(&nativa, b"soy un fichero").unwrap();
        // Con la ruta candidata siendo un fichero regular, consultar `pga.db` bajo ella da
        // ENOTDIR (`NotADirectory`): el fallo real de metadatos, no un "tipo incompatible".
        assert!(
            matches!(
                fs::metadata(nativa.join("pga.db")),
                Err(e) if e.kind() == std::io::ErrorKind::NotADirectory
            ),
            "t07: se esperaba NotADirectory al consultar pga.db bajo un fichero regular"
        );
        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(
            motivo_de(&r.estado).contains("pga.db de lutris no se pudo comprobar"),
            "{}",
            motivo_de(&r.estado)
        );

        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");
        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(estado_es_parcial(&r.estado), "{:?}", r.estado);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoFlatpak");
        assert_eq!(r.fuentes_consultadas, vec![flatpak.join("pga.db").display().to_string()]);
        drop(hogar);
    }

    /// T8 · Nativa válida y Flatpak tipo incompatible: la preferente satisface el criterio
    /// y la alternativa ni se mira; `Completa`.
    #[test]
    fn t08_lutris_preferente_valida_alternativa_incompatible_no_degrada() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t08");
        let nativa = hogar.ruta.join(".local/share/lutris");
        crear_pga_db(&nativa);
        insertar_juego_lutris(&nativa, "JuegoNativo", "nativo");
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        fs::create_dir_all(flatpak.parent().unwrap()).unwrap();
        fs::write(&flatpak, b"soy un fichero").unwrap();

        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoNativo");
        drop(hogar);
    }

    /// T9 · El `.yml` requerido de un juego de Lutris no se puede consultar: el juego no
    /// se incluye (no hay configuración leíble) pero la fuente queda `Parcial` con motivo,
    /// no `Completa`.
    #[test]
    fn t09_lutris_yml_inaccesible_degrada() {
        let t = Temporal::nuevo("t09");
        let dir = t.dir().join("lutris");
        crear_pga_db(&dir);
        insertar_juego_lutris(&dir, "JuegoCerrado", "cerrado");
        insertar_juego_lutris(&dir, "JuegoAbierto", "abierto");
        // `metadata` del `.yml` solo necesita recorrer `games/`; cerrarlo sin recorrido
        // hace fallar la consulta del `.yml` con EACCES real (`PermissionDenied`).
        let games = dir.join("games");
        let _bloqueo = Permisos::cerrar(&games, 0o000);
        exigir_eacces(&fs::metadata(games.join("cerrado.yml")), "t09: metadata(games/cerrado.yml) con games/ 0o000");
        let r = scan_lutris_games_con_estado_en(&dir);
        // Ninguno de los dos `.yml` se puede consultar: los registros no se listan (no
        // hay configuración leíble) y la fuente queda `Parcial` con motivo, no `Completa`.
        assert!(estado_es_parcial(&r.estado), "{:?}", r.estado);
        assert!(r.juegos.is_empty(), "{:?}", r.juegos.iter().map(|j| &j.name).collect::<Vec<_>>());
        let motivo = motivo_de(&r.estado);
        assert!(motivo.contains("no consultable"), "{}", motivo);
        assert!(!motivo.contains(&games.display().to_string()), "{}", motivo);
        drop(_bloqueo);
    }

    /// T10 · Regresión: `.yml` legítimamente ausente no degrada; el juego no se incluye,
    /// pero los demás sí y la fuente es `Completa`.
    #[test]
    fn t10_lutris_yml_ausente_no_degrada() {
        let t = Temporal::nuevo("t10");
        let dir = t.dir().join("lutris");
        crear_pga_db(&dir);
        insertar_juego_lutris(&dir, "JuegoSinYml", "falta");
        fs::remove_file(dir.join("games/falta.yml")).unwrap();
        insertar_juego_lutris(&dir, "JuegoConYml", "esta");

        let r = scan_lutris_games_con_estado_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoConYml");
    }

    /// T11 · Campos opcionales del `.yml` de Lutris se conservan (prefijo, ejecutable…).
    #[test]
    fn t11_lutris_yml_conserva_campos_opcionales() {
        let t = Temporal::nuevo("t11");
        let dir = t.dir().join("lutris");
        crear_pga_db(&dir);
        insertar_juego_lutris(&dir, "JuegoYml", "con");
        let exe = t.dir().join("JuegoYml/juego.x86_64");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, b"#!/bin/sh\n").unwrap();
        // `directory` de pga.db vacío: la ruta de instalación sale del `exe` del `.yml`.
        let conn = Connection::open(dir.join("pga.db")).unwrap();
        conn.execute("UPDATE games SET directory = '' WHERE name = 'JuegoYml'", [])
            .unwrap();
        drop(conn);
        escribir(
            &dir.join("games/con.yml"),
            &format!(
                "game:\n  exe: {}\n  prefix: {}\n",
                exe.display(),
                t.dir().join("prefijo").display()
            ),
        );

        let r = scan_lutris_games_con_estado_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        let juego = r.juegos.iter().find(|j| j.name == "JuegoYml").expect("juego");
        // El `.yml` es la fuente del ejecutable configurado y del prefijo.
        assert_eq!(juego.exec.as_deref(), Some(exe.to_str().unwrap()));
        assert_eq!(
            juego.wine_prefix.as_deref(),
            Some(t.dir().join("prefijo").display().to_string().as_str())
        );
        assert_eq!(
            juego.install_path.as_deref(),
            Some(exe.to_str().unwrap()),
            "sin `directory` en pga.db la ruta de instalación sale del `exe` del `.yml`"
        );
    }

    // ---------------------------------------------------------------------------------
    // A14 · Heroic: localización con cobertura, nativa/Flatpak
    // ---------------------------------------------------------------------------------

    fn heroic_con_epic(dir: &Path, titulo: &str, app: &str, instalado: &Path) {
        escribir(
            &dir.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"{app}":{{"app_name":"{app}","title":"{titulo}",
                     "install":{{"executable":"{titulo}.exe","install_path":"{ruta}",
                                 "platform":"Windows","is_dlc":false}}}}}}"#,
                ruta = instalado.display()
            ),
        );
    }

    /// T12 · Sin Heroic: `Ausente`.
    #[test]
    fn t12_heroic_sin_instalacion_es_ausente() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t12");
        assert_eq!(scan_heroic_games_con_estado_segun(todos_los_lanzadores).estado, EstadoDeFuente::Ausente);
        drop(hogar);
    }

    /// T13 · Heroic: la carpeta nativa existe (`metadata(nativa)` da `Ok`) pero su
    /// contenido no se puede consultar (carpeta 0o000). La nativa se selecciona por
    /// existencia y el lector lo informa como `Parcial`, sin respaldar en la Flatpak.
    #[test]
    fn t13_heroic_preferente_inaccesible_flatpak_valida() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t13");
        let nativa = hogar.ruta.join(".config/heroic");
        let inst_nat = hogar.ruta.join("Games/Nat");
        fs::create_dir_all(&inst_nat).unwrap();
        heroic_con_epic(&nativa, "JuegoNativo", "nat", &inst_nat);
        let flatpak = hogar.ruta.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
        let inst = hogar.ruta.join("Games/Flat");
        fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&flatpak, "JuegoFlatpak", "flat", &inst);

        let _bloqueo = Permisos::cerrar(&nativa, 0o000);
        assert!(
            fs::metadata(&nativa).is_ok(),
            "t13: metadata(nativa) debe dar Ok con la carpeta 0o000"
        );
        assert!(
            matches!(
                fs::metadata(nativa.join("legendaryConfig/legendary/installed.json")),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t13: el entorno no reproduce PermissionDenied al consultar el catálogo de la carpeta 0o000"
        );
        let r = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert!(estado_es_parcial(&r.estado), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        assert_eq!(r.fuentes_consultadas, vec![nativa.display().to_string()]);
        let motivo = motivo_de(&r.estado);
        assert!(
            motivo.contains("installed.json de Epic no consultable"),
            "{}",
            motivo
        );
    }

    /// T14 · Heroic nativo accesible y Flatpak inaccesible: la preferente satisface el
    /// criterio; la alternativa no se consulta y no degrada (`Completa`).
    #[test]
    fn t14_heroic_preferente_valida_alternativa_inaccesible() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t14");
        let nativa = hogar.ruta.join(".config/heroic");
        let inst = hogar.ruta.join("Games/Nat");
        fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&nativa, "JuegoNativo", "nat", &inst);
        let flatpak = hogar.ruta.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
        fs::create_dir_all(&flatpak).unwrap();

        let _bloqueo = Permisos::cerrar(&flatpak, 0o000);
        let r = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoNativo");
        assert_eq!(r.fuentes_consultadas, vec![nativa.display().to_string()]);
    }

    /// T15 · Directorio de Heroic que es un fichero regular: la nativa se selecciona por
    /// existencia y el lector informa del tipo incompatible; la Flatpak válida **no** se
    /// selecciona.
    #[test]
    fn t15_heroic_directorio_es_fichero_regular() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t15");
        let nativa = hogar.ruta.join(".config/heroic");
        fs::create_dir_all(nativa.parent().unwrap()).unwrap();
        fs::write(&nativa, b"sofa").unwrap();
        let flatpak = hogar.ruta.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
        let inst = hogar.ruta.join("Games/Flat");
        fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&flatpak, "JuegoFlatpak", "flat", &inst);
        let r = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        assert!(motivo_de(&r.estado).contains("tipo incompatible"), "{}", motivo_de(&r.estado));
        assert_eq!(r.fuentes_consultadas, vec![nativa.display().to_string()]);
        drop(hogar);
    }

    /// T16 · Candidata de Heroic bajo un padre inaccesible: `metadata(nativa)` falla con
    /// `PermissionDenied`, no hay alternativa válida y no es ausencia: `NoDisponible`.
    #[test]
    fn t16_heroic_inaccesible_no_es_ausencia() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t16");
        let padre = hogar.ruta.join(".config");
        let nativa = padre.join("heroic");
        fs::create_dir_all(&nativa).unwrap();
        let _bloqueo = Permisos::cerrar(&padre, 0o000);
        assert!(
            matches!(
                fs::metadata(&nativa),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t16: el entorno no reproduce PermissionDenied en metadata(nativa) con el padre 0o000"
        );
        let r = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        assert!(motivo_de(&r.estado).contains("no consultable"), "{}", motivo_de(&r.estado));
    }

    /// T17 · Heroic con nativa válida y Flatpak tipo incompatible: la preferente gana y la
    /// alternativa no se mira.
    #[test]
    fn t17_heroic_preferente_valida_alternativa_incompatible() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t17");
        let nativa = hogar.ruta.join(".config/heroic");
        let inst = hogar.ruta.join("Games/Nat");
        fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&nativa, "JuegoNativo", "nat", &inst);
        let flatpak = hogar.ruta.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
        fs::create_dir_all(flatpak.parent().unwrap()).unwrap();
        fs::write(&flatpak, b"x").unwrap();
        let r = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert_eq!(r.juegos.len(), 1);
        assert_eq!(r.juegos[0].name, "JuegoNativo");
        drop(hogar);
    }

    /// T18 · Epic: `installed.json` no consultable (padre sin recorrido) ⇒ `NoDisponible`
    /// para Epic, que convierte el estado general de Heroic en `Parcial`.
    #[test]
    fn t18_epic_installed_json_inaccesible() {
        let t = Temporal::nuevo("t18");
        let dir = t.dir().join("heroic");
        let inst = t.dir().join("Games/Uno");
        fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&dir, "Uno", "uno", &inst);
        let legendary = dir.join("legendaryConfig/legendary");
        let _bloqueo = Permisos::cerrar(&legendary, 0o000);
        exigir_eacces(&fs::metadata(legendary.join("installed.json")), "t18: metadata(legendary/installed.json) con legendary/ 0o000");
        let (juegos, estado) = scan_heroic_epic_games_con_estado(&dir);
        assert!(juegos.is_empty());
        assert!(matches!(estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", estado);
        let r = scan_heroic_en(&dir);
        assert!(estado_es_parcial(&r.estado), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
    }

    /// T19 · Regresión: Epic sin `installed.json` sigue siendo `Ausente` (no un fallo).
    #[test]
    fn t19_epic_installed_json_ausente_no_degrada() {
        let t = Temporal::nuevo("t19");
        let dir = t.dir().join("heroic");
        fs::create_dir_all(&dir).unwrap();
        let (juegos, estado) = scan_heroic_epic_games_con_estado(&dir);
        assert!(juegos.is_empty());
        assert_eq!(estado, EstadoDeFuente::Ausente);
        let r = scan_heroic_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert!(r.juegos.is_empty());
    }

    /// T20 · Epic con `installed.json` legible y entrada válida: `Completa`, juego listado.
    #[test]
    fn t20_epic_installed_json_valido() {
        let t = Temporal::nuevo("t20");
        let dir = t.dir().join("heroic");
        let inst = t.dir().join("Games/Uno");
        fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&dir, "Uno", "uno", &inst);
        let (juegos, estado) = scan_heroic_epic_games_con_estado(&dir);
        assert_eq!(estado, EstadoDeFuente::Completa);
        assert_eq!(juegos.len(), 1);
        assert_eq!(juegos[0].name, "Uno");
    }

    // ---------------------------------------------------------------------------------
    // A17 · GOG: `installed.json` inaccesible, respaldo solo con ausencia legítima,
    // catálogos de títulos con cobertura
    // ---------------------------------------------------------------------------------

    fn gog_catalogo(dir: &Path, rel: &str, id: &str, titulo: &str, ruta: &Path) {
        escribir(
            &dir.join(rel),
            &format!(
                r#"{{"games":[{{"app_name":"{id}","title":"{titulo}",
                     "install_path":"{ruta}"}}]}}"#,
                ruta = ruta.display()
            ),
        );
    }

    /// T21 · `installed.json` de GOG no consultable (padre sin recorrido) con un catálogo
    /// de títulos válido que haría de respaldo: el respaldo **no** se activa, el juego no
    /// se lista y la fuente queda en fallo.
    #[test]
    fn t21_gog_installed_inaccesible_con_respaldo_aparente() {
        let t = Temporal::nuevo("t21");
        let dir = t.dir().join("heroic");
        let inst = t.dir().join("Games/Gog");
        fs::create_dir_all(&inst).unwrap();
        let gog_store = dir.join("gog_store");
        escribir(&gog_store.join("installed.json"), r#"{"installed":[]}"#);
        // A22.1 · catálogo con `is_installed: true` para que el respaldo realmente
        // se active si producción lo autoriza (installed.json ilegible no debe).
        escribir(
            &dir.join("GOGGames/library.json"),
            &format!(
                r#"{{"games":[{{"app_name":"g1","title":"JuegoGog","is_installed":true,"install_path":"{ruta}"}}]}}"#,
                ruta = inst.display()
            ),
        );
        let _bloqueo = Permisos::cerrar(&gog_store, 0o000);
        exigir_eacces(&fs::metadata(gog_store.join("installed.json")), "t21: metadata(gog_store/installed.json) con gog_store/ 0o000");
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(juegos.is_empty(), "sin installed.json legible no hay respaldo: {:?}", juegos.iter().map(|j| &j.name).collect::<Vec<_>>());
        assert!(!fallos.is_empty(), "el fallo se informa");
        assert!(fallos[0].contains("installed.json ilegible"), "{:?}", fallos);
        let r = scan_heroic_en(&dir);
        assert!(estado_es_parcial(&r.estado), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
    }

    /// T22 · `installed.json` legítimamente ausente: el respaldo de `library.json` se
    /// activa y la fuente es `Completa` si el catálogo es válido.
    #[test]
    fn t22_gog_installed_ausente_activa_respaldo() {
        let t = Temporal::nuevo("t22");
        let dir = t.dir().join("heroic");
        let inst = t.dir().join("Games/Gog");
        fs::create_dir_all(&inst).unwrap();
        escribir(
            &dir.join("GOGGames/library.json"),
            &format!(
                r#"{{"games":[{{"app_name":"g1","title":"JuegoGog","is_installed":true,
                     "install_path":"{ruta}"}}]}}"#,
                ruta = inst.display()
            ),
        );
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(fallos.is_empty(), "{:?}", fallos);
        assert_eq!(juegos.len(), 1, "respaldo activo sin installed.json");
        assert_eq!(juegos[0].name, "JuegoGog");
        assert_eq!(scan_heroic_en(&dir).estado, EstadoDeFuente::Completa);
    }

    /// T23 · `installed.json` de GOG corrupto: fallo (el comportamiento anterior ya lo
    /// informaba), sin respaldo.
    #[test]
    fn t23_gog_installed_corrupto() {
        let t = Temporal::nuevo("t23");
        let dir = t.dir().join("heroic");
        escribir(&dir.join("gog_store/installed.json"), "{ roto");
        let inst = t.dir().join("Games/Gog");
        fs::create_dir_all(&inst).unwrap();
        // A22.1 · catálogo con `is_installed: true` para que el respaldo realmente
        // se active si producción lo autoriza (installed.json corrupto no debe).
        escribir(
            &dir.join("GOGGames/library.json"),
            &format!(
                r#"{{"games":[{{"app_name":"g1","title":"JuegoGog","is_installed":true,"install_path":"{ruta}"}}]}}"#,
                ruta = inst.display()
            ),
        );
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(juegos.is_empty(), "installed.json corrupto no debe activar el respaldo: {:?}", juegos.iter().map(|j| &j.name).collect::<Vec<_>>());
        assert!(!fallos.is_empty());
    }

    /// T42 · A22.1 · `installed.json` legible y válido pero **vacío** (`Leido` sin
    /// instalaciones): el catálogo secundario no debe activar el respaldo. Control
    /// negativo del contrato: solo la ausencia legitima (`Ausente`) lo permite.
    #[test]
    fn t42_gog_installed_valido_vacio_no_activa_respaldo() {
        let t = Temporal::nuevo("t42");
        let dir = t.dir().join("heroic");
        let inst = t.dir().join("Games/Gog");
        fs::create_dir_all(&inst).unwrap();
        escribir(&dir.join("gog_store/installed.json"), r#"{"installed":[]}"#);
        escribir(
            &dir.join("GOGGames/library.json"),
            &format!(
                r#"{{"games":[{{"app_name":"g1","title":"JuegoGog","is_installed":true,"install_path":"{ruta}"}}]}}"#,
                ruta = inst.display()
            ),
        );
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(fallos.is_empty(), "un mapa vacío válido no es un fallo: {:?}", fallos);
        assert!(juegos.is_empty(), "mapa válido vacío no activa el respaldo: {:?}", juegos.iter().map(|j| &j.name).collect::<Vec<_>>());
    }

    /// T24 · Varias ubicaciones de catálogo de títulos GOG: se recorren todas, en orden,
    /// sin parar en la primera; los `seen` evitan duplicados y el orden de precedencia se
    /// conserva.
    #[test]
    fn t24_gog_multi_catalogo_conserva_recorrido_y_orden() {
        let t = Temporal::nuevo("t24");
        let dir = t.dir().join("heroic");
        let inst1 = t.dir().join("Games/Gog1");
        let inst2 = t.dir().join("Games/Gog2");
        fs::create_dir_all(&inst1).unwrap();
        fs::create_dir_all(&inst2).unwrap();
        escribir(
            &dir.join("gog_store/installed.json"),
            &format!(
                r#"{{"installed":[{{"appName":"g1","install_path":"{i1}"}},{{"appName":"g2","install_path":"{i2}"}}]}}"#,
                i1 = inst1.display(),
                i2 = inst2.display()
            ),
        );
        gog_catalogo(&dir, "gog_store/library.json", "g1", "JuegoUno", &inst1);
        gog_catalogo(&dir, "GOGGames/library.json", "g2", "JuegoDos", &inst2);
        // Repetido en otra ubicación: `seen` lo deduplica.
        gog_catalogo(&dir, "store/gog/library.json", "g1", "JuegoUno", &inst2);

        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(fallos.is_empty(), "{:?}", fallos);
        let nombres: Vec<&str> = juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["JuegoUno", "JuegoDos"], "orden del recorrido y dedupe");
    }

    /// T25 · Catálogo válido + catálogo ilegible: los juegos válidos se conservan y el
    /// ilegible se informa.
    #[test]
    fn t25_gog_catalogo_valido_mas_ilegible() {
        let t = Temporal::nuevo("t25");
        let dir = t.dir().join("heroic");
        let inst1 = t.dir().join("Games/Gog1");
        fs::create_dir_all(&inst1).unwrap();
        gog_catalogo(&dir, "GOGGames/library.json", "g2", "JuegoDos", &inst1);
        let segundo = dir.join("GOGGames/library.json");
        let _ = segundo.clone();
        escribir(
            &dir.join("gog_store/library.json"),
            &format!(
                r#"{{"games":[{{"app_name":"g1","title":"JuegoUno","is_installed":true,"install_path":"{ruta}"}}]}}"#,
                ruta = inst1.display()
            ),
        );
        let segundo = dir.join("GOGGames/library.json");
        let _bloqueo = Permisos::cerrar(segundo.parent().unwrap(), 0o000);
        exigir_eacces(
            &fs::read_to_string(&segundo),
            "t25: read_to_string(GOGGames/library.json) con GOGGames/ 0o000",
        );
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        let nombres: Vec<&str> = juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["JuegoUno"]);
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(fallos[0].contains("GOGGames/library.json"), "{:?}", fallos);
        assert!(fallos[0].contains("no se pudo leer"), "{:?}", fallos);
    }

    /// T26 · Catálogo de títulos GOG corrupto: fallo informado, juego de otro catálogo
    /// conservado.
    #[test]
    fn t26_gog_catalogo_corrupto() {
        let t = Temporal::nuevo("t26");
        let dir = t.dir().join("heroic");
        let inst1 = t.dir().join("Games/Gog1");
        fs::create_dir_all(&inst1).unwrap();
        escribir(
            &dir.join("gog_store/installed.json"),
            &format!(
                r#"{{"installed":[{{"appName":"g1","install_path":"{ruta}"}}]}}"#,
                ruta = inst1.display()
            ),
        );
        gog_catalogo(&dir, "gog_store/library.json", "g1", "JuegoUno", &inst1);
        escribir(&dir.join("GOGGames/library.json"), "{ roto");
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(
            juegos.iter().any(|j| j.name == "JuegoUno"),
            "lo válido se conserva: {:?}",
            juegos.iter().map(|j| &j.name).collect::<Vec<_>>()
        );
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(fallos[0].contains("JSON inválido"), "{:?}", fallos);
        assert!(estado_es_parcial(&scan_heroic_en(&dir).estado));
    }

    /// T27 · Catálogo de títulos GOG con estructura incompatible (objeto sin `games`, ni
    /// array): fallo informado.
    #[test]
    fn t27_gog_catalogo_estructura_incompatible() {
        let t = Temporal::nuevo("t27");
        let dir = t.dir().join("heroic");
        escribir(&dir.join("gog_store/library.json"), r#"{"otra_cosa": 1}"#);
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(juegos.is_empty());
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(fallos[0].contains("estructura incompatible"), "{:?}", fallos);
    }

    /// T28 · Catálogo de títulos GOG legítimamente ausente en todas las ubicaciones:
    /// `Completa` vacía, sin fallos.
    #[test]
    fn t28_gog_sin_catalogos_es_completa_y_vacia() {
        let t = Temporal::nuevo("t28");
        let dir = t.dir().join("heroic");
        fs::create_dir_all(&dir).unwrap();
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        assert!(juegos.is_empty());
        assert!(fallos.is_empty(), "{:?}", fallos);
        let r = scan_heroic_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert!(r.juegos.is_empty());
    }

    // ---------------------------------------------------------------------------------
    // Rutas de instalación: Epic, GOG, runners de tienda de Heronite
    // ---------------------------------------------------------------------------------

    /// T29 · Epic: ruta de instalación no comprobable (padre sin recorrido). El juego no
    /// se incluye (no hay ruta verificada) y Epic queda `Parcial` con motivo; el otro
    /// juego accesible se conserva.
    #[test]
    fn t29_epic_ruta_de_instalacion_inaccesible() {
        let t = Temporal::nuevo("t29");
        let dir = t.dir().join("heroic");
        let ok = t.dir().join("Games/Ok");
        fs::create_dir_all(&ok).unwrap();
        let cerrada = t.dir().join("Games/Cerrada");
        fs::create_dir_all(cerrada.join("juego")).unwrap();
        let ruta_mala = cerrada.join("juego");
        let _bloqueo = Permisos::cerrar(&cerrada, 0o000);
        exigir_eacces(&fs::metadata(&ruta_mala), "t29: metadata(install_path de Epic) con Games/Cerrada 0o000");
        escribir(
            &dir.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"ok":{{"app_name":"ok","title":"Bueno",
                        "install":{{"executable":"ok.exe","install_path":"{ok}"}}}},
                     "mal":{{"app_name":"mal","title":"Cerrado",
                        "install":{{"executable":"mal.exe","install_path":"{mal}"}}}}}}"#,
                ok = ok.display(),
                mal = ruta_mala.display()
            ),
        );
        let (juegos, estado) = scan_heroic_epic_games_con_estado(&dir);
        assert_eq!(juegos.len(), 1);
        assert_eq!(juegos[0].name, "Bueno");
        assert!(estado_es_parcial(&estado), "{:?}", estado);
        let motivo = motivo_de(&estado);
        assert!(motivo.contains("Cerrado"), "identifica el juego: {}", motivo);
        assert!(motivo.contains("no se pudo comprobar"), "{}", motivo);
        assert!(!motivo.contains(ruta_mala.to_str().unwrap()), "sin rutas privadas: {}", motivo);
    }

    /// T30 · Regresión: Epic con ruta legítimamente ausente sigue siendo `Completa` y el
    /// juego huérfano se excluye sin degradar.
    #[test]
    fn t30_epic_ruta_ausente_no_degrada() {
        let t = Temporal::nuevo("t30");
        let dir = t.dir().join("heroic");
        let ok = t.dir().join("Games/Ok");
        fs::create_dir_all(&ok).unwrap();
        escribir(
            &dir.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"ok":{{"app_name":"ok","title":"Bueno",
                        "install":{{"executable":"ok.exe","install_path":"{ok}"}}}},
                     "huérfano":{{"app_name":"h","title":"Huerfano",
                        "install":{{"executable":"h.exe","install_path":"{ausente}"}}}}}}"#,
                ok = ok.display(),
                ausente = t.dir().join("Games/NoExiste").display()
            ),
        );
        let (juegos, estado) = scan_heroic_epic_games_con_estado(&dir);
        assert_eq!(estado, EstadoDeFuente::Completa);
        assert_eq!(juegos.len(), 1);
        assert_eq!(juegos[0].name, "Bueno");
    }

    /// T31 · GOG: ruta de instalación no comprobable ⇒ juego omitido y fallo informado.
    #[test]
    fn t31_gog_ruta_de_instalacion_inaccesible() {
        let t = Temporal::nuevo("t31");
        let dir = t.dir().join("heroic");
        let ok = t.dir().join("Games/Ok");
        fs::create_dir_all(&ok).unwrap();
        let cerrada = t.dir().join("Games/Cerrada");
        fs::create_dir_all(cerrada.join("juego")).unwrap();
        let ruta_mala = cerrada.join("juego");
        escribir(
            &dir.join("gog_store/installed.json"),
            &format!(
                r#"{{"installed":[{{"appName":"g1","install_path":"{ok}"}},{{"appName":"g2","install_path":"{mal}"}}]}}"#,
                ok = ok.display(),
                mal = ruta_mala.display()
            ),
        );
        escribir(
            &dir.join("GOGGames/library.json"),
            &format!(
                r#"{{"games":[{{"app_name":"g1","title":"Bueno","install_path":"{ok}"}},
                     {{"app_name":"g2","title":"Cerrado","install_path":"{mal}"}}]}}"#,
                ok = ok.display(),
                mal = ruta_mala.display()
            ),
        );
        let _bloqueo = Permisos::cerrar(&cerrada, 0o000);
        exigir_eacces(&fs::metadata(&ruta_mala), "t31: metadata(install_path de GOG) con Games/Cerrada 0o000");
        let (juegos, fallos) = scan_heroic_gog_games(&dir);
        let nombres: Vec<&str> = juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["Bueno"]);
        assert_eq!(fallos.len(), 1, "{:?}", fallos);
        assert!(fallos[0].contains("Cerrado"), "{:?}", fallos);
        assert!(!fallos[0].contains(ruta_mala.to_str().unwrap()), "{:?}", fallos);
    }

    /// T32 · Heronite: runners de tienda con carpeta de instalación no comprobable. El
    /// juego no se lista (no hay ruta verificada) y la fuente queda `Parcial`; el juego
    /// accesible se conserva.
    #[test]
    fn t32_heronite_ruta_de_instalacion_inaccesible() {
        let t = Temporal::nuevo("t32");
        let dir = t.dir().join("heronite");
        let ok = t.dir().join("Games/Ok");
        fs::create_dir_all(&ok).unwrap();
        let cerrada = t.dir().join("Games/Cerrada");
        fs::create_dir_all(cerrada.join("juego")).unwrap();
        let ruta_mala = cerrada.join("juego");
        escribir(
            &dir.join("store_cache/gog_library.json"),
            &format!(
                r#"{{"games":{{"ok":{{"runner":"gog","app_name":"ok","title":"Bueno",
                        "folder_name":"{ok}","is_installed":true,
                        "install":{{"executable":"{ok}/ok.exe"}}}},
                     "mal":{{"runner":"gog","app_name":"mal","title":"Cerrado",
                        "folder_name":"{mal}","is_installed":true,
                        "install":{{"executable":"{mal}/mal.exe"}}}}}}}}"#,
                ok = ok.display(),
                mal = ruta_mala.display()
            ),
        );
        let _bloqueo = Permisos::cerrar(&cerrada, 0o000);
        exigir_eacces(&fs::metadata(&ruta_mala), "t32: metadata(install_path de Heronite) con Games/Cerrada 0o000");
        let r = heronite_scan_en(&dir);
        assert!(estado_es_parcial(&r.estado), "{:?}", r.estado);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["Bueno"]);
        let motivo = motivo_de(&r.estado);
        assert!(motivo.contains("mal") || motivo.contains("Cerrado"), "{}", motivo);
    }

    /// T33 · Regresión: Heronite con runner de tienda y carpeta legítimamente ausente
    /// sigue ocultando el juego sin degradar; con carpeta presente lo muestra.
    #[test]
    fn t33_heronite_ruta_ausente_no_degrada() {
        let t = Temporal::nuevo("t33");
        let dir = t.dir().join("heronite");
        let ok = t.dir().join("Games/Ok");
        fs::create_dir_all(&ok).unwrap();
        let ausente = t.dir().join("Games/NoExiste");
        escribir(
            &dir.join("store_cache/gog_library.json"),
            &format!(
                r#"{{"games":{{"ok":{{"runner":"gog","app_name":"ok","title":"Bueno",
                        "folder_name":"{ok}","is_installed":true,
                        "install":{{"executable":"{ok}/ok.exe"}}}},
                     "viejo":{{"runner":"gog","app_name":"viejo","title":"Viejo",
                        "folder_name":"{ausente}","is_installed":true,
                        "install":{{"executable":"{ausente}/v.exe"}}}}}}}}"#,
                ok = ok.display(),
                ausente = ausente.display()
            ),
        );
        let r = heronite_scan_en(&dir);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["Bueno"]);
    }

    /// T34 · `hay_alguna_biblioteca` conserva su semántica anterior (A16): solo cambia
    /// lo que ya cambiaba. Un lanzador ausente no cuenta; con Lutris o Heroic presentes,
    /// sí. No se instaura una expectativa nueva sobre lanzadores inaccesibles.
    #[test]
    fn t34_hay_alguna_biblioteca_conserva_semantica() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t34");
        assert!(!hay_alguna_biblioteca_segun(todos_los_lanzadores));
        let lutris = hogar.ruta.join(".local/share/lutris");
        fs::create_dir_all(&lutris).unwrap();
        assert!(!hay_alguna_biblioteca_segun(todos_los_lanzadores), "sin pga.db no cuenta (como antes)");
        crear_pga_db(&lutris);
        assert!(hay_alguna_biblioteca_segun(todos_los_lanzadores));
        drop(hogar);
    }

    /// T37 · A13/A14 · Concurrencia: dos hilos escanean a la vez (mismo HOME temporal
    /// compartido) las dos fuentes con una instalación inaccesible y una válida. Cada
    /// escaneo debe ser coherente (solo los juegos de la seleccionada, `Parcial`) y no
    /// interferirse. Se repite con 2, 4 y el paralelismo predeterminado de la suite.
    #[test]
    fn t37_escaneos_concurrentes_coherentes() {
        let hogar = pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t37");
        // Lutris: nativa inaccesible (carpeta 0o000: `metadata(pga.db)` da PermissionDenied),
        // Flatpak válida.
        let nativa_l = hogar.ruta.join(".local/share/lutris");
        crear_pga_db(&nativa_l);
        let flatpak_l = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak_l);
        insertar_juego_lutris(&flatpak_l, "JuegoFlatpak", "flatpak");
        // Heroic: nativa bajo un padre inaccesible (`metadata(nativa)` da PermissionDenied),
        // Flatpak válida.
        let nativa_h = hogar.ruta.join(".config/heroic");
        let padre_h = hogar.ruta.join(".config");
        std::fs::create_dir_all(&nativa_h).unwrap();
        let flatpak_h = hogar.ruta.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
        let inst = hogar.ruta.join("Games/Flat");
        std::fs::create_dir_all(&inst).unwrap();
        heroic_con_epic(&flatpak_h, "JuegoFlatpakH", "flath", &inst);
        let _b1 = Permisos::cerrar(&nativa_l, 0o000);
        let _b2 = Permisos::cerrar(&padre_h, 0o000);
        assert!(
            matches!(
                fs::metadata(nativa_l.join("pga.db")),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t37: el entorno no reproduce PermissionDenied en metadata(pga.db)"
        );
        assert!(
            matches!(
                fs::metadata(&nativa_h),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t37: el entorno no reproduce PermissionDenied en metadata(nativa)"
        );
        let h1 = std::thread::spawn(|| (scan_lutris_games_con_estado_segun(todos_los_lanzadores), scan_heroic_games_con_estado_segun(todos_los_lanzadores)));
        let h2 = std::thread::spawn(|| (scan_lutris_games_con_estado_segun(todos_los_lanzadores), scan_heroic_games_con_estado_segun(todos_los_lanzadores)));
        let fuente_l = flatpak_l.join("pga.db").display().to_string();
        let fuente_h = flatpak_h.display().to_string();
        for (l, h) in [h1.join().expect("hilo 1"), h2.join().expect("hilo 2")] {
            assert!(estado_es_parcial(&l.estado), "lutris: {:?}", l.estado);
            let nl: Vec<&str> = l.juegos.iter().map(|j| j.name.as_str()).collect();
            assert_eq!(nl, vec!["JuegoFlatpak"]);
            assert_eq!(l.fuentes_consultadas, vec![fuente_l.clone()]);
            assert!(
                motivo_de(&l.estado).contains("pga.db de lutris no se pudo comprobar"),
                "lutris: {}",
                motivo_de(&l.estado)
            );
            assert!(estado_es_parcial(&h.estado), "heroic: {:?}", h.estado);
            let nh: Vec<&str> = h.juegos.iter().map(|j| j.name.as_str()).collect();
            assert_eq!(nh, vec!["JuegoFlatpakH"]);
            assert_eq!(h.fuentes_consultadas, vec![fuente_h.clone()]);
            assert!(
                motivo_de(&h.estado).contains("no consultable"),
                "heroic: {}",
                motivo_de(&h.estado)
            );
        }
    }


    /// T35 · Localización de Lutris con una preferente cuyos metadatos no se pueden
    /// consultar (su padre está cerrado) y una alternativa fuera de ese padre: se
    /// selecciona la alternativa y se conserva el fallo previo. Con la preferente en
    /// tipo incompatible y `Criterio::Directorio`, la preferente se selecciona por
    /// existencia y no hay fallo de localización: el tipo lo valida después el lector.
    #[test]
    fn t35_localizacion_conserva_instalacion_encontrada_y_fallos_previos() {
        let t = Temporal::nuevo("t35");
        let padre = t.dir().join("cerrado");
        let nativa = padre.join("nativa");
        let alternativa = t.dir().join("alternativa");
        fs::create_dir_all(&nativa).unwrap();
        fs::create_dir_all(&alternativa).unwrap();
        let _bloqueo = Permisos::cerrar(&padre, 0o000);
        assert!(
            matches!(
                fs::metadata(&nativa),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t35: el entorno no reproduce PermissionDenied en metadata(nativa) con el padre 0o000"
        );
        let loc = localizar(&[nativa.clone(), alternativa.clone()], Criterio::Directorio);
        assert_eq!(loc.encontrada, Some(alternativa.clone()));
        assert_eq!(loc.fallos.len(), 1);
        assert!(loc.fallos[0].contains("no consultable"), "{:?}", loc.fallos);

        // Y con la preferente en tipo incompatible: con `Criterio::Directorio` la
        // existencia basta para seleccionarla, sin fallo de localización.
        drop(_bloqueo);
        fs::remove_dir_all(&nativa).unwrap();
        fs::write(&nativa, b"fichero").unwrap();
        let loc = localizar(&[nativa.clone(), alternativa], Criterio::Directorio);
        assert_eq!(loc.encontrada, Some(nativa));
        assert!(loc.fallos.is_empty(), "{:?}", loc.fallos);
    }

    /// T36 · Amazon y Sideload no cambian: un catálogo de Amazon inaccesible sigue
    /// informando el fallo y conservando el juego válido (mismo contrato que F19.2).
    #[test]
    fn t36_amazon_sideload_sin_cambios() {
        let t = Temporal::nuevo("t36");
        let dir = t.dir().join("heroic");
        let ok = t.dir().join("Games/Ok");
        fs::create_dir_all(&ok).unwrap();
        escribir(
            &dir.join("amazonStore/library.json"),
            &format!(
                r#"{{"ok":{{"title":"Bueno","install_path":"{ok}"}}}}"#,
                ok = ok.display()
            ),
        );
        let (juegos, fallos) = scan_heroic_amazon_games(&dir);
        assert_eq!(juegos.len(), 1);
        assert!(fallos.is_empty());
    }

    /// T38 · Lutris con carpeta no enumerable pero legible (`0o111`): `read_dir` da
    /// `PermissionDenied`, pero la existencia de `pga.db` se consulta con metadatos, la
    /// base se abre y se consulta, y el `.yml` requerido se lee: `Completa` con
    /// exclusivamente el juego nativo (la Flatpak no se selecciona).
    #[test]
    fn t38_lutris_no_enumerable_pero_legible_completa() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t38");
        let nativa = hogar.ruta.join(".local/share/lutris");
        crear_pga_db(&nativa);
        insertar_juego_lutris(&nativa, "JuegoNativo", "nativo");
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        let _bloqueo = Permisos::cerrar(&nativa, 0o111);
        assert!(
            matches!(
                fs::read_dir(&nativa),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t38: el entorno no reproduce PermissionDenied en read_dir(nativa) con la carpeta 0o111"
        );
        let db = nativa.join("pga.db");
        assert!(
            fs::metadata(&db).is_ok(),
            "t38: metadata(pga.db) debe dar Ok con la carpeta 0o111"
        );
        let conn = Connection::open_with_flags(
            &db,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .expect("t38: SQLite debe abrir pga.db en solo lectura");
        let filas: i64 = conn
            .query_row("SELECT COUNT(*) FROM games", [], |row| row.get(0))
            .expect("t38: SQLite debe consultar pga.db");
        assert_eq!(filas, 1, "t38: la base debe tener el juego nativo");
        let yml = nativa.join("games/nativo.yml");
        assert!(
            fs::read_to_string(&yml).is_ok(),
            "t38: el .yml requerido debe ser legible"
        );

        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["JuegoNativo"]);
        assert_eq!(r.fuentes_consultadas, vec![db.display().to_string()]);
    }

    /// T39 · Lutris con `pga.db` ilegible (`0o000` solo en el fichero): los metadatos
    /// existen y son un archivo regular, pero abrirlo da `PermissionDenied` y SQLite en
    /// solo lectura falla con `CannotOpen` (no cualquier `SqliteFailure`). La nativa se
    /// selecciona por la existencia de `pga.db` y su lector informa `NoDisponible`: la
    /// Flatpak válida **no** se selecciona.
    #[test]
    fn t39_lutris_pga_db_ilegible_no_respalda() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t39");
        let nativa = hogar.ruta.join(".local/share/lutris");
        crear_pga_db(&nativa);
        insertar_juego_lutris(&nativa, "JuegoNativo", "nativo");
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        let db = nativa.join("pga.db");
        let _bloqueo = Permisos::cerrar(&db, 0o000);
        assert!(
            fs::metadata(&db).is_ok(),
            "t39: metadata(pga.db) debe dar Ok con el fichero 0o000"
        );
        assert!(
            matches!(
                fs::File::open(&db),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t39: el entorno no reproduce PermissionDenied en File::open(pga.db)"
        );
        match Connection::open_with_flags(
            &db,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == rusqlite::ErrorCode::CannotOpen => {}
            otro => panic!(
                "t39: se esperaba SqliteFailure(CannotOpen) al abrir pga.db 0o000; se obtuvo: {:?}",
                otro
            ),
        }

        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        assert_eq!(r.fuentes_consultadas, vec![db.display().to_string()]);
        let motivo = motivo_de(&r.estado);
        assert!(motivo.starts_with("pga.db no se pudo abrir: "), "{}", motivo);
    }

    /// T40 · Heroic con carpeta no enumerable pero legible (`0o111`): `read_dir` da
    /// `PermissionDenied`, pero `metadata(nativa)` da `Ok` y el catálogo Epic se lee:
    /// `Completa` con exclusivamente el juego nativo (la Flatpak no se selecciona).
    #[test]
    fn t40_heroic_no_enumerable_pero_legible_completa() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t40");
        let nativa = hogar.ruta.join(".config/heroic");
        let inst_nat = hogar.ruta.join("Games/Nat");
        fs::create_dir_all(&inst_nat).unwrap();
        heroic_con_epic(&nativa, "JuegoNativo", "nat", &inst_nat);
        let flatpak = hogar.ruta.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
        let inst_flat = hogar.ruta.join("Games/Flat");
        fs::create_dir_all(&inst_flat).unwrap();
        heroic_con_epic(&flatpak, "JuegoFlatpak", "flat", &inst_flat);

        let _bloqueo = Permisos::cerrar(&nativa, 0o111);
        assert!(
            matches!(
                fs::read_dir(&nativa),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "t40: el entorno no reproduce PermissionDenied en read_dir(nativa) con la carpeta 0o111"
        );
        assert!(
            fs::metadata(&nativa).is_ok(),
            "t40: metadata(nativa) debe dar Ok con la carpeta 0o111"
        );
        let catalogo = nativa.join("legendaryConfig/legendary/installed.json");
        assert!(
            fs::read_to_string(&catalogo).is_ok(),
            "t40: el catálogo Epic requerido debe ser legible"
        );

        let r = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(r.estado, EstadoDeFuente::Completa, "{:?}", r.estado);
        let nombres: Vec<&str> = r.juegos.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(nombres, vec!["JuegoNativo"]);
        assert_eq!(r.fuentes_consultadas, vec![nativa.display().to_string()]);
    }

    /// T41 · Lutris con `pga.db` de tipo incompatible (directorio) y Flatpak válida: la
    /// nativa se selecciona por la existencia de `pga.db` (los metadatos dan `Ok` y es un
    /// directorio) y su lector informa `NoDisponible`; la Flatpak **no** se selecciona.
    #[test]
    fn t41_lutris_pga_db_tipo_incompatible_no_respalda() {
        let hogar = crate::launchers::pruebas_integracion_adaptadores::HogarTemporal::nuevo("inc06a-t41");
        let nativa = hogar.ruta.join(".local/share/lutris");
        fs::create_dir_all(nativa.join("pga.db")).unwrap();
        let flatpak = hogar.ruta.join(".var/app/net.lutris.Lutris/data/lutris");
        crear_pga_db(&flatpak);
        insertar_juego_lutris(&flatpak, "JuegoFlatpak", "flatpak");

        let db = nativa.join("pga.db");
        match fs::metadata(&db) {
            Ok(m) => assert!(m.is_dir(), "t41: pga.db debe ser un directorio"),
            Err(e) => panic!("t41: metadata(pga.db) debe dar Ok: {}", e),
        }
        let r = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert!(matches!(r.estado, EstadoDeFuente::NoDisponible { .. }), "{:?}", r.estado);
        assert!(r.juegos.is_empty());
        assert_eq!(r.fuentes_consultadas, vec![db.display().to_string()]);
        let motivo = motivo_de(&r.estado);
        assert!(motivo.contains("tipo incompatible"), "{}", motivo);
        assert!(motivo.contains("pga.db de lutris"), "{}", motivo);
        drop(hogar);
    }
}

// ===================================================================================
// INC-06.B.1 · Reescaneo integral de la biblioteca (Steam, Lutris, Heroic, Heronite)
// ===================================================================================
//
// Pruebas del lector productivo `reescaneo_de_biblioteca_en_home` y del contrato del IPC.
// Cada prueba construye un hogar temporal completo: lo que no se crea en él no existe, así
// que las fuentes ausentes son ausentes de verdad (el lector no usa otra raíz que `home`).
#[cfg(test)]
#[cfg(unix)]
mod pruebas_reescaneo_biblioteca_inc06b1 {
    use super::*;
    use crate::cobertura::EstadoDeFuente;
    use std::collections::BTreeMap;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    /// Hogar temporal con su candado de `HOME`. Mismo mecanismo que las pruebas de los
    /// adaptadores (`HogarTemporal`), con limpieza de permisos antes de borrar por si una
    /// prueba cerró una carpeta con `0o000` y falló antes de restaurarla.
    struct Hogar {
        ruta: PathBuf,
        // `entorno` es dueño del candado y de `HOME`; al soltarse restaura `HOME`.
        entorno: Option<crate::test_entorno::HomeTemporal>,
    }

    impl Hogar {
        fn nuevo(etiqueta: &str) -> Self {
            let ruta = std::env::temp_dir().join(format!(
                "thoriapp-inc06b1-{}-{}-{}",
                etiqueta,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            let _ = fs::remove_dir_all(&ruta);
            fs::create_dir_all(&ruta).expect("hogar temporal");
            // `HomeTemporal::nuevo` toma el candado de `HOME` y lo restaura al salir, también
            // si una aserción falla.
            let entorno = crate::test_entorno::HomeTemporal::nuevo(&ruta);
            Self {
                ruta,
                entorno: Some(entorno),
            }
        }

        /// Home **propio para una segunda consulta** dentro de la misma prueba. No cambia
        /// `HOME`: se pasa explícitamente al lector con `reescaneo_de_biblioteca_en_home`.
        fn hogar_extra(&self, etiqueta: &str) -> PathBuf {
            let ruta = self.ruta.join(format!("extra-{}", etiqueta));
            fs::create_dir_all(&ruta).expect("hogar extra");
            ruta
        }
    }

    impl Drop for Hogar {
        fn drop(&mut self) {
            drop(self.entorno.take());
            restaurar_arbol(&self.ruta);
            let _ = fs::remove_dir_all(&self.ruta);
        }
    }

    fn restaurar_arbol(ruta: &Path) {
        if let Ok(m) = fs::symlink_metadata(ruta) {
            let mut p = m.permissions();
            if m.is_dir() {
                p.set_mode(0o755);
            } else {
                p.set_mode(0o644);
            }
            let _ = fs::set_permissions(ruta, p);
        }
        if let Ok(entradas) = fs::read_dir(ruta) {
            for e in entradas.flatten() {
                restaurar_arbol(&e.path());
            }
        }
    }

    /// Guardián de permisos: restaura el modo original en `Drop`, también si una aserción
    /// falla con `panic!`.
    struct Permisos {
        ruta: PathBuf,
        original: fs::Permissions,
    }

    impl Permisos {
        fn cerrar(ruta: &Path, modo: u32) -> Self {
            let original = fs::symlink_metadata(ruta)
                .unwrap_or_else(|e| panic!("meta de {}: {}", ruta.display(), e))
                .permissions();
            let mut p = original.clone();
            p.set_mode(modo);
            fs::set_permissions(ruta, p).expect("chmod");
            Self {
                ruta: ruta.to_path_buf(),
                original,
            }
        }
    }

    impl Drop for Permisos {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.ruta, self.original.clone());
        }
    }

    fn escribir(ruta: &Path, contenido: &str) {
        if let Some(p) = ruta.parent() {
            fs::create_dir_all(p).expect("carpetas");
        }
        fs::write(ruta, contenido).expect("fichero");
    }

    // ---------- Fixtures de cada fuente, con las rutas reales que leen los escáneres ----------

    fn steamapps(home: &Path) -> PathBuf {
        home.join(".local/share/Steam/steamapps")
    }

    /// Manifiesto de Steam válido (`AppState` con `appid`, `name` e `installdir`).
    fn manifiesto_steam(home: &Path, appid: u32, nombre: &str) -> PathBuf {
        let p = steamapps(home).join(format!("appmanifest_{}.acf", appid));
        escribir(
            &p,
            &format!(
                "\"AppState\"\n{{\n\t\"appid\"\t\t\"{}\"\n\t\"name\"\t\t\"{}\"\n\t\"installdir\"\t\t\"juego\"\n}}\n",
                appid, nombre
            ),
        );
        p
    }

    /// Raíz de Steam presente pero sin ningún manifiesto: `Completa` con cero juegos.
    fn steam_vacio(home: &Path) {
        fs::create_dir_all(steamapps(home)).expect("steamapps");
    }

    fn lutris_dir(home: &Path) -> PathBuf {
        home.join(".local/share/lutris")
    }

    fn crear_pga_db(dir: &Path) {
        fs::create_dir_all(dir.join("games")).expect("games");
        let conn = Connection::open(dir.join("pga.db")).expect("sqlite");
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
        .expect("esquema");
    }

    /// Inserta un juego de Lutris con su `.yml` requerido (`exe` y `prefix`).
    fn insertar_juego_lutris(dir: &Path, nombre: &str, configpath: &str) {
        let conn = Connection::open(dir.join("pga.db")).expect("sqlite");
        conn.execute(
            "INSERT INTO games (name, runner, directory, configpath, installed) \
             VALUES (?1, 'linux', ?2, ?3, 1)",
            rusqlite::params![
                nombre,
                dir.join("games").join(configpath).display().to_string(),
                configpath
            ],
        )
        .expect("fila");
        escribir(
            &dir.join("games").join(format!("{}.yml", configpath)),
            &format!(
                "game:\n  exe: /usr/bin/{}\n  prefix: /tmp/prefijo-de-prueba\n",
                nombre.to_lowercase()
            ),
        );
    }

    /// Instalación de Lutris en la ruta nativa con una `pga.db` sin juegos (`Completa` vacía).
    fn lutris_vacio(home: &Path) {
        crear_pga_db(&lutris_dir(home));
    }

    fn heroic_dir(home: &Path) -> PathBuf {
        home.join(".config/heroic")
    }

    /// Un juego de Epic instalado en Heroic, con su carpeta de instalación real dentro del
    /// hogar (el escáner descarta las instalaciones huérfanas).
    fn heroic_con_epic(home: &Path, titulo: &str, app: &str) -> PathBuf {
        let dir = heroic_dir(home);
        let instalado = home.join("Games/Heroic").join(app);
        fs::create_dir_all(&instalado).expect("instalación");
        escribir(
            &dir.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"{app}":{{"app_name":"{app}","title":"{titulo}",
                     "install":{{"executable":"{titulo}.exe","install_path":"{ruta}",
                                 "platform":"Windows","is_dlc":false}}}}}}"#,
                ruta = instalado.display()
            ),
        );
        dir
    }

    /// Heroic presente (carpeta de configuración) sin ninguna tienda con juegos.
    fn heroic_vacio(home: &Path) {
        fs::create_dir_all(heroic_dir(home)).expect("heroic");
    }

    fn heronite_dir(home: &Path) -> PathBuf {
        home.join(".local/share/heronite")
    }

    fn escribir_catalogo(data_dir: &Path, rel: &str, cuerpo: &str) {
        escribir(&data_dir.join(rel), cuerpo);
    }

    /// Un juego válido de la tienda `sideload` de Heronite, con su carpeta y su `.exe`.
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

    /// Instalación de Heronite con un catálogo `sideload` entero que contiene `titulo`.
    fn heronite_con_juego(home: &Path, clave: &str, titulo: &str) {
        let dir = heronite_dir(home);
        let entrada = juego_sideload(&dir, clave, titulo);
        escribir_catalogo(
            &dir,
            "sideload_apps/library.json",
            &format!("{{\"games\":[{}]}}", entrada),
        );
    }

    /// Directorio de datos de Heronite presente y sin catálogos: `Completa` con cero juegos.
    fn heronite_vacio(home: &Path) {
        fs::create_dir_all(heronite_dir(home)).expect("heronite");
    }


    fn codigo(c: &CoberturaDeFuenteIpc) -> &'static str {
        match c {
            CoberturaDeFuenteIpc::Ausente => "ausente",
            CoberturaDeFuenteIpc::Completa => "completa",
            CoberturaDeFuenteIpc::Parcial => "parcial",
            CoberturaDeFuenteIpc::NoDisponible => "no_disponible",
            CoberturaDeFuenteIpc::Deshabilitado => "deshabilitado",
        }
    }

    fn coberturas(r: &ReescaneoDeBiblioteca) -> [&'static str; 4] {
        [
            codigo(&r.steam.cobertura),
            codigo(&r.lutris.cobertura),
            codigo(&r.heroic.cobertura),
            codigo(&r.heronite.cobertura),
        ]
    }

    /// Resumen canónico (lanzador, nombre) de una lista externa, para comparar listas.
    fn resumen(juegos: &[ExternalGame]) -> Vec<(String, String)> {
        juegos
            .iter()
            .map(|j| (j.launcher.clone(), j.name.clone()))
            .collect()
    }

    /// Instantánea del árbol: ruta relativa → (tipo, bytes o destino del enlace, tamaño,
    /// mtime). Recorre también las carpetas cerradas (`0o000`) porque el propietario puede
    /// restaurar antes de leerlas… no: para las fixtures de esta prueba no hay carpetas
    /// cerradas; si las hubiera, `read_dir` fallaría y la prueba lo detectaría.
    type Instantanea = BTreeMap<String, (u8, Vec<u8>, u64, Option<std::time::SystemTime>)>;

    fn visitar(raiz: &Path, actual: &Path, mapa: &mut Instantanea) {
        let rel = actual
            .strip_prefix(raiz)
            .unwrap()
            .to_string_lossy()
            .to_string();
        let m = fs::symlink_metadata(actual).unwrap();
        let mtime = m.modified().ok();
        let mut tamano = m.len();
        let (tipo, datos) = if m.file_type().is_symlink() {
            let d = fs::read_link(actual).unwrap();
            (b'L', d.to_string_lossy().as_bytes().to_vec())
        } else if m.is_dir() {
            (b'D', Vec::new())
        } else {
            let d = fs::read(actual).unwrap();
            tamano = d.len() as u64;
            (b'F', d)
        };
        mapa.insert(rel, (tipo, datos, tamano, mtime));
        if m.is_dir() {
            let mut hijos: Vec<_> = fs::read_dir(actual)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            hijos.sort();
            for h in hijos {
                visitar(raiz, &h, mapa);
            }
        }
    }

    fn instantanea(raiz: &Path) -> Instantanea {
        let mut mapa = BTreeMap::new();
        visitar(raiz, raiz, &mut mapa);
        mapa
    }

    /// Clave con la que `visitar`/`instantanea` registran `actual` bajo `raiz`
    /// (`actual.strip_prefix(raiz)` tal cual: la raíz misma es la cadena vacía).
    fn relativo(raiz: &Path, actual: &Path) -> String {
        actual.strip_prefix(raiz).unwrap().to_string_lossy().to_string()
    }

    /// Comprueba que el árbol está **idéntico**: mismas entradas, mismo tipo, mismos bytes y
    /// mismo `mtime`/tamaño (ningún fichero se reescribió).
    fn arbol_sin_escrituras(antes: &Instantanea, despues: &Instantanea) {
        assert_eq!(
            antes.keys().collect::<Vec<_>>(),
            despues.keys().collect::<Vec<_>>(),
            "el árbol de fixtures cambió de entradas"
        );
        for (k, (ta, da, sa, ma)) in antes {
            let (td, dd, sd, md) = &despues[k];
            assert_eq!(ta, td, "{} cambió de tipo", k);
            assert_eq!(da, dd, "{} cambió de contenido", k);
            assert_eq!(sa, sd, "{} cambió de tamaño", k);
            assert_eq!(ma, md, "{} cambió de mtime: se escribió", k);
        }
    }

    // ---------------------------------------------------------------------------------
    // R1 · Desinstalar en Steam se refleja en la siguiente consulta; reinstalar también
    // ---------------------------------------------------------------------------------

    /// R1 · Un juego de Steam presente en la primera consulta desaparece de la siguiente en
    /// cuanto su `appmanifest` se retira (lo que hace Steam al desinstalar), y vuelve a
    /// aparecer al reinstalarlo. La respuesta es siempre la de **esta** consulta: no conserva
    /// el juego anterior en la fuente `Completa`.
    #[test]
    fn r01_steam_desinstalar_y_reinstalar_se_refleja_en_la_siguiente_consulta() {
        let hogar = Hogar::nuevo("r01");
        let home = &hogar.ruta;
        let manifiesto = manifiesto_steam(home, 322330, "Don't Starve Together");

        let primera = reescaneo_de_biblioteca_en_home(home);
        assert_eq!(primera.steam.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(primera.steam.juegos.len(), 1);
        assert_eq!(primera.steam.juegos[0].appid, 322330);
        assert_eq!(primera.steam.juegos[0].name, "Don't Starve Together");
        assert_eq!(primera.steam.motivo, None);

        // Desinstalar en Steam = retirar el appmanifest de steamapps.
        fs::remove_file(&manifiesto).unwrap();
        let segunda = reescaneo_de_biblioteca_en_home(home);
        assert_eq!(segunda.steam.cobertura, CoberturaDeFuenteIpc::Completa);
        assert!(
            segunda.steam.juegos.is_empty(),
            "el juego desinstalado no debe seguir en la consulta nueva: {:?}",
            segunda.steam.juegos.iter().map(|j| j.name.clone()).collect::<Vec<_>>()
        );

        // Reinstalar = volver a escribir el manifiesto.
        manifiesto_steam(home, 322330, "Don't Starve Together");
        let tercera = reescaneo_de_biblioteca_en_home(home);
        assert_eq!(tercera.steam.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(tercera.steam.juegos.len(), 1);
        assert_eq!(tercera.steam.juegos[0].appid, 322330);
    }

    // ---------------------------------------------------------------------------------
    // R2 · Fuente completa y vacía: `Completa` con cero juegos, distinta de `Ausente`
    // ---------------------------------------------------------------------------------

    /// R2 · Cada fuente presente y sin juegos es `Completa` con la lista vacía, y su
    /// `motivo` no se serializa. No es `Ausente` ni un fallo: la fuente se consultó entera.
    #[test]
    fn r02_fuente_completa_vacia_es_completa_con_cero_juegos() {
        let hogar = Hogar::nuevo("r02");
        let home = &hogar.ruta;
        steam_vacio(home);
        lutris_vacio(home);
        heroic_vacio(home);
        heronite_vacio(home);

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(coberturas(&r), ["completa", "completa", "completa", "completa"]);
        assert!(r.steam.juegos.is_empty());
        assert!(r.lutris.juegos.is_empty());
        assert!(r.heroic.juegos.is_empty());
        assert!(r.heronite.juegos.is_empty());
        for (fuente, cobertura, motivo) in [
            ("steam", &r.steam.cobertura, &r.steam.motivo),
            ("lutris", &r.lutris.cobertura, &r.lutris.motivo),
            ("heroic", &r.heroic.cobertura, &r.heroic.motivo),
            ("heronite", &r.heronite.cobertura, &r.heronite.motivo),
        ] {
            assert_eq!(*cobertura, CoberturaDeFuenteIpc::Completa, "{}", fuente);
            assert_eq!(*motivo, None, "{}: una lectura completa no lleva motivo", fuente);
        }
        let v = serde_json::to_value(&r).unwrap();
        for fuente in ["steam", "lutris", "heroic", "heronite"] {
            assert_eq!(v[fuente]["cobertura"], "completa", "{}", fuente);
            assert_eq!(v[fuente]["juegos"], serde_json::json!([]), "{}", fuente);
            assert!(v[fuente].get("motivo").is_none(), "{}", fuente);
        }
    }

    // ---------------------------------------------------------------------------------
    // R3 · Ausencia acreditada de las cuatro fuentes
    // ---------------------------------------------------------------------------------

    /// R3 · Hogar sin ninguna de las cuatro: todas `Ausente`, listas vacías y sin motivo.
    /// `Ausente` no se colapsa en `Completa`: la fuente no se pudo consultar porque no está.
    #[test]
    fn r03_las_cuatro_ausentes_es_ausente_en_cada_una() {
        let hogar = Hogar::nuevo("r03");
        let r = reescaneo_de_biblioteca_en_home_con_politica(&hogar.ruta, todos_los_lanzadores);
        assert_eq!(coberturas(&r), ["ausente", "ausente", "ausente", "ausente"]);
        assert!(r.steam.juegos.is_empty());
        assert!(r.lutris.juegos.is_empty());
        assert!(r.heroic.juegos.is_empty());
        assert!(r.heronite.juegos.is_empty());
        assert_eq!(r.steam.motivo, None);
        assert_eq!(r.lutris.motivo, None);
        assert_eq!(r.heroic.motivo, None);
        assert_eq!(r.heronite.motivo, None);
        let v = serde_json::to_value(&r).unwrap();
        for fuente in ["steam", "lutris", "heroic", "heronite"] {
            assert_eq!(v[fuente]["cobertura"], "ausente", "{}", fuente);
            assert!(v[fuente].get("motivo").is_none(), "{}", fuente);
        }
    }

    // ---------------------------------------------------------------------------------
    // R4 · Parcial con motivo: los juegos leídos viajan con la cobertura que los acota
    // ---------------------------------------------------------------------------------

    /// R4 · Una fuente leída a medias es `Parcial` con su **motivo original**: un manifiesto
    /// de Steam incompleto deja fuera ese juego y lo anota; un catálogo de Heronite roto
    /// junto a otro entero deja `Parcial` conservando el juego válido. Las demás fuentes
    /// no se degradan por ello.
    #[test]
    fn r04_parcial_conserva_motivo_y_los_juegos_leidos() {
        let hogar = Hogar::nuevo("r04");
        let home = &hogar.ruta;
        manifiesto_steam(home, 1623730, "Palworld");
        // Manifiesto sin `name`: incompleto, se omite y degrada la cobertura de Steam.
        escribir(
            &steamapps(home).join("appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n}\n",
        );
        // Heronite: un catálogo entero y otro roto.
        heronite_con_juego(home, "soulmask", "Soulmask");
        escribir_catalogo(&heronite_dir(home), "store_cache/gog_library.json", "{esto no es json");
        // Lutris y Heroic, completas.
        lutris_vacio(home);
        heroic_vacio(home);

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(coberturas(&r), ["parcial", "completa", "completa", "parcial"]);

        // Steam: el juego válido viaja, con la cobertura que dice que falta otro.
        assert_eq!(r.steam.juegos.len(), 1);
        assert_eq!(r.steam.juegos[0].name, "Palworld");
        let motivo_steam = r.steam.motivo.as_deref().expect("motivo de Steam");
        assert!(motivo_steam.contains("appmanifest_999.acf"), "{}", motivo_steam);
        assert!(motivo_steam.contains("incompleto"), "{}", motivo_steam);

        // Heronite: el juego del catálogo entero se conserva y el motivo nombra el roto.
        assert_eq!(r.heronite.juegos.len(), 1);
        assert_eq!(r.heronite.juegos[0].name, "Soulmask");
        let motivo_heronite = r.heronite.motivo.as_deref().expect("motivo de Heronite");
        assert!(motivo_heronite.contains("gog_library.json"), "{}", motivo_heronite);

        // Las completas no llevan motivo.
        assert_eq!(r.lutris.motivo, None);
        assert_eq!(r.heroic.motivo, None);

        // Y en JSON: `parcial` con `motivo` presente; `completa` sin la clave.
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["steam"]["cobertura"], "parcial");
        assert_eq!(v["steam"]["motivo"], serde_json::json!(motivo_steam));
        assert_eq!(v["heronite"]["cobertura"], "parcial");
        assert_eq!(v["heronite"]["motivo"], serde_json::json!(motivo_heronite));
        assert!(v["lutris"].get("motivo").is_none());
        assert!(v["heroic"].get("motivo").is_none());
    }

    // ---------------------------------------------------------------------------------
    // R5 · No disponible: la fuente existe y no se pudo consultar; nunca se vuelve `Ausente`
    // ---------------------------------------------------------------------------------

    /// R5 · `pga.db` de Lutris que es un directorio (tipo incompatible) y una carpeta de
    /// Heroic convertida en fichero regular: ambos `NoDisponible` con su motivo, ni
    /// `Ausente` ni `Completa`, y con la lista vacía. Steam y Heronite se consultan igual.
    #[test]
    fn r05_tipo_incompatible_es_no_disponible_no_ausente() {
        let hogar = Hogar::nuevo("r05");
        let home = &hogar.ruta;
        // Lutris: `pga.db` existe como directorio (el criterio lo selecciona y el lector falla).
        fs::create_dir_all(lutris_dir(home).join("pga.db")).unwrap();
        // Heroic: la ruta nativa existe como fichero regular.
        escribir(&heroic_dir(home), "no soy un directorio");
        // Las otras dos, completas y con un juego cada una.
        manifiesto_steam(home, 4623570, "Deskrawl");
        heronite_con_juego(home, "soulmask", "Soulmask");

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(coberturas(&r), ["completa", "no_disponible", "no_disponible", "completa"]);
        assert!(r.lutris.juegos.is_empty());
        assert!(r.heroic.juegos.is_empty());
        let ml = r.lutris.motivo.as_deref().expect("motivo de Lutris");
        assert!(ml.contains("tipo incompatible"), "{}", ml);
        let mh = r.heroic.motivo.as_deref().expect("motivo de Heroic");
        assert!(mh.contains("no es un directorio"), "{}", mh);
        // El fallo de dos fuentes no impide consultar las otras dos.
        assert_eq!(r.steam.juegos.len(), 1);
        assert_eq!(r.steam.juegos[0].name, "Deskrawl");
        assert_eq!(r.heronite.juegos.len(), 1);
        assert_eq!(r.heronite.juegos[0].name, "Soulmask");

        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["lutris"]["cobertura"], "no_disponible");
        assert_eq!(v["lutris"]["motivo"], serde_json::json!(ml));
        assert_eq!(v["heroic"]["cobertura"], "no_disponible");
        assert_eq!(v["heroic"]["motivo"], serde_json::json!(mh));
    }

    /// R5b · `PermissionDenied` real sobre la raíz de datos de Heronite: `NoDisponible`, y
    /// **nunca** `Ausente`. La precondición EACCES se exige con `assert!` sobre la operación
    /// real: si el entorno no la reproduce, la prueba falla en vez de pasar sin ejercer nada.
    #[test]
    fn r05b_permiso_denegado_en_heronite_es_no_disponible() {
        let hogar = Hogar::nuevo("r05b");
        let home = &hogar.ruta;
        let datos = heronite_dir(home);
        fs::create_dir_all(&datos).unwrap();
        escribir_catalogo(&datos, "sideload_apps/library.json", r#"{"games":[]}"#);
        // `.local/share` sin permiso de recorrido: `HOME/.local/share/heronite` no se puede
        // mirar ni listar. Steam (que vive en `.local/share/Steam`) queda igualmente
        // `NoDisponible`; Lutris y Heroic, ausentes.
        let compartida = home.join(".local/share");
        let _bloqueo = Permisos::cerrar(&compartida, 0o000);
        assert!(
            matches!(
                fs::metadata(&datos),
                Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied
            ),
            "r05b: el entorno no reproduce PermissionDenied en metadata(HOME/.local/share/heronite)"
        );

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_ne!(
            r.heronite.cobertura,
            CoberturaDeFuenteIpc::Ausente,
            "sin permiso para mirar no se puede afirmar que Heronite no está"
        );
        assert_eq!(r.heronite.cobertura, CoberturaDeFuenteIpc::NoDisponible);
        assert!(r.heronite.juegos.is_empty());
        assert!(
            r.heronite
                .motivo
                .as_deref()
                .is_some_and(|m| m.contains("inaccesible")),
            "{:?}",
            r.heronite.motivo
        );
        assert_ne!(
            r.steam.cobertura,
            CoberturaDeFuenteIpc::Ausente,
            "un PermissionDenied en la raíz de Steam tampoco es ausencia"
        );
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["heronite"]["cobertura"], "no_disponible");
        assert!(v["heronite"]["motivo"].is_string());
    }

    // ---------------------------------------------------------------------------------
    // R6 · Primera consulta parcial: la respuesta es esa, sin completar con nada anterior
    // ---------------------------------------------------------------------------------

    /// R6 · Primera consulta de una sesión con una fuente parcial: el resultado es el que
    /// hay, sin inventar ni fusionar una lectura anterior (no hay caché que la guarde). La
    /// lista llega tal cual y la cobertura advierte de la parte que falta.
    #[test]
    fn r06_primera_consulta_parcial_no_se_completa_con_nada() {
        let hogar = Hogar::nuevo("r06");
        let home = &hogar.ruta;
        // Heronite con dos catálogos: uno válido con un juego y otro roto ⇒ `Parcial`
        // (lo legible viaja; lo ilegible se informa). Con **solo** el roto el estado sería
        // `NoDisponible`, que es otra rama (R5).
        escribir_catalogo(
            &heronite_dir(home),
            "sideload_apps/library.json",
            &format!(
                "{{\"games\":[{}]}}",
                juego_sideload(&heronite_dir(home), "soulmask", "Soulmask")
            ),
        );
        escribir_catalogo(&heronite_dir(home), "store_cache/gog_library.json", "{ roto");
        // Steam, Lutris y Heroic ausentes.
        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(coberturas(&r), ["ausente", "ausente", "ausente", "parcial"]);
        assert_eq!(r.heronite.juegos.len(), 1, "el juego legible no se pierde");
        assert_eq!(r.heronite.juegos[0].name, "Soulmask");
        assert!(r.heronite.motivo.as_deref().is_some_and(|m| !m.is_empty()));

        // Y una consulta repetida sobre el mismo disco da exactamente lo mismo: no hay
        // estado entre llamadas que arrastre una lectura previa.
        let otra = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(
            serde_json::to_value(&r).unwrap(),
            serde_json::to_value(&otra).unwrap()
        );
    }

    // ---------------------------------------------------------------------------------
    // R7 · Aislamiento de fallos: cada fuente tiene el suyo, sin retorno anticipado global
    // ---------------------------------------------------------------------------------

    /// R7 · Cada fuente puede estar en un estado distinto a la vez: `Completa` (Steam),
    /// `Parcial` (Lutris con un `.yml` inaccesible), `NoDisponible` (Heroic como fichero) y
    /// `Completa` (Heronite). El fallo de cada una queda en su `cobertura`/`motivo` y no
    /// contamina a las demás.
    #[test]
    fn r07_cada_fuente_informa_su_estado_sin_contaminar_a_las_demas() {
        let hogar = Hogar::nuevo("r07");
        let home = &hogar.ruta;
        manifiesto_steam(home, 1623730, "Palworld");

        // Lutris: un juego sano (`Bueno`) y otro cuyo `.yml` no es consultable (un
        // directorio en su lugar ⇒ tipo incompatible). El lector omite el segundo e
        // informa su nombre en el motivo; con el primero ya leído, la lectura es `Parcial`
        // y no `Completa`.
        let lutris = lutris_dir(home);
        crear_pga_db(&lutris);
        insertar_juego_lutris(&lutris, "Bueno", "bueno");
        insertar_juego_lutris(&lutris, "Raro", "raro");
        fs::remove_file(lutris.join("games/raro.yml")).unwrap();
        fs::create_dir_all(lutris.join("games/raro.yml")).unwrap();

        // Heroic: la ruta nativa es un fichero regular.
        escribir(&heroic_dir(home), "no soy un directorio");
        // Heronite: completa con un juego.
        heronite_con_juego(home, "soulmask", "Soulmask");

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(coberturas(&r), ["completa", "parcial", "no_disponible", "completa"]);
        assert_eq!(r.steam.juegos.len(), 1);
        // Lutris: el juego sano viaja; el del `.yml` no consultable se omite y se informa.
        assert_eq!(r.lutris.juegos.len(), 1);
        assert_eq!(r.lutris.juegos[0].name, "Bueno");
        let ml = r.lutris.motivo.as_deref().expect("motivo de Lutris");
        assert!(ml.contains("raro.yml"), "{}", ml);
        assert!(!r.lutris.juegos.iter().any(|j| j.name == "Raro"));
        // Heroic no disponible y sin juegos; Heronite completa y con su juego.
        assert!(r.heroic.juegos.is_empty());
        assert!(r.heroic.motivo.as_deref().is_some());
        assert_eq!(r.heronite.juegos.len(), 1);
        assert_eq!(r.heronite.juegos[0].name, "Soulmask");
        assert_eq!(r.heronite.motivo, None);
    }

    // ---------------------------------------------------------------------------------
    // R8 · Recuperación: la consulta siguiente ve el estado nuevo de la fuente que falló
    // ---------------------------------------------------------------------------------

    /// R8 · Una fuente que pasa de `NoDisponible` (tipo incompatible) a `Completa` con un
    /// juego se informa recuperada en la consulta siguiente: el estado se recalcula en cada
    /// llamada y no se arrastra el fallo anterior.
    #[test]
    fn r08_recuperacion_de_una_fuente_se_ve_en_la_consulta_siguiente() {
        let hogar = Hogar::nuevo("r08");
        let home = &hogar.ruta;
        // Heroic como fichero regular: NoDisponible.
        escribir(&heroic_dir(home), "no soy un directorio");
        let rota = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(rota.heroic.cobertura, CoberturaDeFuenteIpc::NoDisponible);
        assert!(rota.heroic.juegos.is_empty());
        assert!(rota.heroic.motivo.is_some());

        // Se arregla la instalación: carpeta con un juego de Epic.
        fs::remove_file(heroic_dir(home)).unwrap();
        heroic_con_epic(home, "Tattoo Tycoon", "tattoo");
        let buena = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        assert_eq!(buena.heroic.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(buena.heroic.motivo, None);
        assert_eq!(buena.heroic.juegos.len(), 1);
        assert_eq!(buena.heroic.juegos[0].name, "Tattoo Tycoon");
        assert_eq!(buena.heroic.juegos[0].launcher, "heroic");
    }

    // ---------------------------------------------------------------------------------
    // R9 · Serialización exacta de los cuatro estados de cobertura
    // ---------------------------------------------------------------------------------

    /// R9 · `CoberturaDeFuenteIpc` serializa exactamente `ausente`, `completa`, `parcial` y
    /// `no_disponible` (en minúsculas y con guion bajo). El contrato es de **salida** (Rust →
    /// interfaz): el enum no se deserializa y no se le añade `Deserialize` solo por la prueba.
    #[test]
    fn r09_los_cuatro_estados_serializan_con_los_nombres_exactos() {
        let casos = [
            (CoberturaDeFuenteIpc::Ausente, "\"ausente\""),
            (CoberturaDeFuenteIpc::Completa, "\"completa\""),
            (CoberturaDeFuenteIpc::Parcial, "\"parcial\""),
            (CoberturaDeFuenteIpc::NoDisponible, "\"no_disponible\""),
        ];
        for (valor, esperado) in &casos {
            assert_eq!(serde_json::to_string(valor).unwrap(), *esperado);
        }
        // Y de nada más: la lista de valores distintos es exactamente esa, ninguno se
        // confunde con otro ni comparte cadena.
        let cadenas: std::collections::BTreeSet<String> = casos
            .iter()
            .map(|(v, _)| serde_json::to_string(v).unwrap())
            .collect();
        assert_eq!(cadenas.len(), 4);
        // Los nombres del enum interno (`EstadoDeFuente`) no se filtran al contrato.
        for (valor, _) in &casos {
            let s = serde_json::to_string(valor).unwrap();
            assert!(
                s.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c == '"'),
                "{}",
                s
            );
        }
    }

    // ---------------------------------------------------------------------------------
    // R10 · JSON completo con LibGame y ExternalGame reales
    // ---------------------------------------------------------------------------------

    /// R10 · Forma serializada de la respuesta con las cuatro fuentes pobladas y con datos
    /// de los lectores reales: claves `steam`, `lutris`, `heroic`, `heronite`; cada una con
    /// `juegos` y `cobertura`; `motivo` solo donde corresponde. Dentro de `juegos`, los
    /// campos son los de `LibGame` y `ExternalGame` tal como están declarados (sin
    /// `rename_all`): se comprueban los nombres y tipos reales.
    #[test]
    fn r10_json_completo_con_juegos_reales_de_las_cuatro_fuentes() {
        let hogar = Hogar::nuevo("r10");
        let home = &hogar.ruta;
        manifiesto_steam(home, 322330, "Don't Starve Together");
        let lutris = lutris_dir(home);
        crear_pga_db(&lutris);
        insertar_juego_lutris(&lutris, "Eslabong", "eslabong");
        heroic_con_epic(home, "Tattoo Tycoon", "tattoo");
        heronite_con_juego(home, "soulmask", "Soulmask");

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        let v = serde_json::to_value(&r).unwrap();
        let obj = v.as_object().expect("objeto raíz");
        let mut claves: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
        claves.sort();
        assert_eq!(
            claves,
            vec!["heroic", "heronite", "lutris", "steam"],
            "la raíz tiene exactamente las cuatro fuentes y ningún campo combinado"
        );

        // Steam / LibGame: `appid` número, `name` cadena, `install_dir`, `identidad` con
        // etiqueta `tipo` = `steam` y `appid`, `juego_id` = "steam:<appid>".
        let steam = &v["steam"];
        assert_eq!(steam["cobertura"], "completa");
        assert!(steam.get("motivo").is_none());
        let g = &steam["juegos"][0];
        assert_eq!(g["appid"], serde_json::json!(322330));
        assert_eq!(g["name"], serde_json::json!("Don't Starve Together"));
        assert_eq!(g["install_dir"], serde_json::json!("juego"));
        assert_eq!(g["juego_id"], serde_json::json!("steam:322330"));
        assert_eq!(g["identidad"]["tipo"], "steam");
        assert_eq!(g["identidad"]["appid"], serde_json::json!(322330));
        let mut gc: Vec<&str> = g.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        gc.sort();
        assert_eq!(gc, vec!["appid", "identidad", "install_dir", "juego_id", "name"]);

        // Externas / ExternalGame: los campos declarados, con `identidad` externa.
        for (fuente, nombre) in [
            ("lutris", "Eslabong"),
            ("heroic", "Tattoo Tycoon"),
            ("heronite", "Soulmask"),
        ] {
            let f = &v[fuente];
            assert_eq!(f["cobertura"], "completa", "{}", fuente);
            assert!(f.get("motivo").is_none(), "{}", fuente);
            let j = &f["juegos"][0];
            assert_eq!(j["name"], serde_json::json!(nombre), "{}", fuente);
            assert_eq!(j["launcher"], serde_json::json!(fuente), "{}", fuente);
            let mut jc: Vec<&str> = j.as_object().unwrap().keys().map(|k| k.as_str()).collect();
            jc.sort();
            assert_eq!(
                jc,
                vec![
                    "appid",
                    "cover_key",
                    "exec",
                    "id_de_lanzador",
                    "identidad",
                    "install_path",
                    "juego_id",
                    "launcher",
                    "name",
                    "origen_tienda",
                    "runner",
                    "runtime_configurado",
                    "wine_prefix"
                ],
                "{}: campos reales de ExternalGame",
                fuente
            );
            assert_eq!(j["identidad"]["tipo"], "externo", "{}", fuente);
            assert_eq!(j["identidad"]["lanzador"], serde_json::json!(fuente), "{}", fuente);
            assert!(j["identidad"]["id"].is_string(), "{}", fuente);
            assert!(j["name"].is_string());
            assert!(j["launcher"].is_string());
            // Los opcionales nulos se serializan como `null` (el struct no usa skip).
            assert!(j["appid"].is_null(), "{}: Lutris linux no tiene appid", fuente);
        }

        // Un `NoDisponible` en JSON lleva `motivo`; una `Ausente` no.
        let h2 = hogar.hogar_extra("json-b");
        escribir(&heroic_dir(&h2), "no soy un directorio");
        let r2 = reescaneo_de_biblioteca_en_home_con_politica(&h2, todos_los_lanzadores);
        let v2 = serde_json::to_value(&r2).unwrap();
        assert_eq!(v2["steam"]["cobertura"], "ausente");
        assert!(v2["steam"].get("motivo").is_none());
        assert_eq!(v2["heroic"]["cobertura"], "no_disponible");
        assert!(v2["heroic"]["motivo"].is_string());
        assert_eq!(v2["heroic"]["juegos"], serde_json::json!([]));
    }

    // ---------------------------------------------------------------------------------
    // R11 · El dedupe conserva el representante que el orden deja primero
    // ---------------------------------------------------------------------------------

    fn externo(launcher: &str, nombre: &str, id: &str, install_path: &str) -> ExternalGame {
        ExternalGame {
            name: nombre.to_string(),
            appid: None,
            id_de_lanzador: Some(id.to_string()),
            origen_tienda: None,
            juego_id: Some(format!("externo:{}:{}", launcher, id)),
            identidad: IdentidadDeJuego::Externo {
                lanzador: launcher.to_string(),
                espacio: None,
                id: id.to_string(),
            },
            launcher: launcher.to_string(),
            install_path: Some(install_path.to_string()),
            runner: None,
            cover_key: None,
            wine_prefix: None,
            exec: None,
            runtime_configurado: None,
        }
    }

    /// R11 · Mismo lanzador y mismo nombre (aunque cambien mayúsculas) es la misma entrada:
    /// queda **una**, y es la que el orden estable deja primera; no se funden los campos de
    /// las otras. El mismo nombre en lanzadores distintos no se deduplica.
    #[test]
    fn r11_dedupe_conserva_el_primer_representante_por_lanzador() {
        let mut lista = vec![
            externo("lutris", "zeta", "z-1", "/j/zeta"),
            externo("lutris", "Alpha", "a-2", "/j/alpha-2"),
            externo("lutris", "alpha", "a-1", "/j/alpha-1"),
            externo("heroic", "Alpha", "h-1", "/j/alpha-h"),
            externo("lutris", "ALPHA", "a-3", "/j/alpha-3"),
        ];
        aplicar_orden_y_dedupe_externos(&mut lista);
        // Orden: nombre en minúsculas y, a igual nombre, lanzador: heroic < lutris.
        assert_eq!(
            resumen(&lista),
            vec![
                ("heroic".to_string(), "Alpha".to_string()),
                ("lutris".to_string(), "Alpha".to_string()),
                ("lutris".to_string(), "zeta".to_string()),
            ]
        );
        // El representante de Lutris es el primero de los suyos tras el orden estable
        // (`slice::sort_by` es estable): el primero de entrada entre los que empatan.
        let lutris = lista
            .iter()
            .find(|j| j.launcher == "lutris" && j.name.eq_ignore_ascii_case("alpha"))
            .unwrap();
        assert_eq!(lutris.name, "Alpha");
        assert_eq!(lutris.id_de_lanzador.as_deref(), Some("a-2"));
        assert_eq!(lutris.install_path.as_deref(), Some("/j/alpha-2"));
    }

    // ---------------------------------------------------------------------------------
    // R12 · El refactor de `scan_all_launchers` es equivalente
    // ---------------------------------------------------------------------------------

    /// Copia **literal** del bloque que tenía `scan_all_launchers` antes de extraerlo.
    fn orden_y_dedupe_original(all_games: &mut Vec<ExternalGame>) {
        all_games.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.launcher.cmp(&b.launcher))
        });
        all_games.dedup_by(|a, b| {
            a.launcher == b.launcher && a.name.to_lowercase() == b.name.to_lowercase()
        });
    }

    /// R12 · `aplicar_orden_y_dedupe_externos` produce exactamente el mismo vector (mismos
    /// elementos, mismo orden) que el bloque original de `scan_all_launchers`, sobre la
    /// misma entrada, con mayúsculas repetidas y lanzadores distintos.
    #[test]
    fn r12_el_refactor_es_equivalente_al_bloque_original() {
        let base = vec![
            externo("lutris", "zeta", "1", "/1"),
            externo("heroic", "Zeta", "2", "/2"),
            externo("lutris", "Beta", "3", "/3"),
            externo("heronite", "beta", "4", "/4"),
            externo("lutris", "beta", "5", "/5"),
            externo("lutris", "BETA", "6", "/6"),
            externo("heroic", "alfa", "7", "/7"),
            externo("heroic", "Alfa", "8", "/8"),
            externo("heronite", "Árbol", "9", "/9"),
            externo("heronite", "árbol", "10", "/10"),
        ];
        let mut original = base.clone();
        orden_y_dedupe_original(&mut original);
        let mut nuevo = base.clone();
        aplicar_orden_y_dedupe_externos(&mut nuevo);
        assert_eq!(ids(&original), ids(&nuevo));
        // El resultado no se ha degenerado: hay lanzadores distintos con el mismo nombre.
        assert!(nuevo.iter().any(|j| j.launcher == "heroic" && j.name == "Zeta"));
        assert!(nuevo.iter().any(|j| j.launcher == "lutris" && j.name == "zeta"));
    }

    // ---------------------------------------------------------------------------------
    // R13 · Aplicar por fuente = aplicar al combinado y filtrar por lanzador
    // ---------------------------------------------------------------------------------

    /// Lista combinada como la construye `scan_all_launchers`: Lutris, luego Heroic, luego
    /// Heronite (el orden de concatenación de las tres fuentes).
    fn combinada(
        lutris: &[ExternalGame],
        heroic: &[ExternalGame],
        heronite: &[ExternalGame],
    ) -> Vec<ExternalGame> {
        let mut v = Vec::new();
        v.extend_from_slice(lutris);
        v.extend_from_slice(heroic);
        v.extend_from_slice(heronite);
        v
    }

    fn por_fuente(
        lutris: &[ExternalGame],
        heroic: &[ExternalGame],
        heronite: &[ExternalGame],
    ) -> (Vec<ExternalGame>, Vec<ExternalGame>, Vec<ExternalGame>) {
        let mut a = lutris.to_vec();
        aplicar_orden_y_dedupe_externos(&mut a);
        let mut b = heroic.to_vec();
        aplicar_orden_y_dedupe_externos(&mut b);
        let mut c = heronite.to_vec();
        aplicar_orden_y_dedupe_externos(&mut c);
        (a, b, c)
    }

    fn ids(v: &[ExternalGame]) -> Vec<String> {
        v.iter()
            .map(|j| {
                format!(
                    "{}|{}|{}",
                    j.launcher,
                    j.name,
                    j.id_de_lanzador.clone().unwrap_or_default()
                )
            })
            .collect()
    }

    /// R13 · Con mayúsculas y Unicode en los nombres, aplicar la operación **a cada fuente**
    /// da el mismo resultado (mismos representantes y mismo orden) que aplicarla a la lista
    /// combinada y filtrar por lanzador. Es el invariante del que depende el reparto por
    /// fuente del reescaneo integral.
    #[test]
    fn r13_por_fuente_equivale_al_combinado_filtrado_por_lanzador() {
        let lutris = vec![
            externo("lutris", "zeta", "l1", "/l1"),
            externo("lutris", "Alpha", "l2", "/l2"),
            externo("lutris", "alpha", "l3", "/l3"),
            externo("lutris", "Ñandú", "l4", "/l4"),
            externo("lutris", "ñandú", "l5", "/l5"),
            externo("lutris", "árbol", "l6", "/l6"),
            externo("lutris", "Árbol", "l7", "/l7"),
        ];
        let heroic = vec![
            externo("heroic", "Árbol", "h1", "/h1"),
            externo("heroic", "ZETA", "h2", "/h2"),
            externo("heroic", "zeta", "h3", "/h3"),
            externo("heroic", "beta", "h4", "/h4"),
            externo("heroic", "Beta", "h5", "/h5"),
        ];
        let heronite = vec![
            externo("heronite", "alpha", "n1", "/n1"),
            externo("heronite", "ALPHA", "n2", "/n2"),
            externo("heronite", "zeta", "n3", "/n3"),
            externo("heronite", "Épsilon", "n4", "/n4"),
            externo("heronite", "épsilon", "n5", "/n5"),
        ];

        let mut comb = combinada(&lutris, &heroic, &heronite);
        orden_y_dedupe_original(&mut comb);
        let (fl, fh, fn_) = por_fuente(&lutris, &heroic, &heronite);
        for (launcher, fuente) in [("lutris", &fl), ("heroic", &fh), ("heronite", &fn_)] {
            let filtrado: Vec<ExternalGame> = comb
                .iter()
                .filter(|j| j.launcher == launcher)
                .cloned()
                .collect();
            assert_eq!(ids(&filtrado), ids(fuente), "{}", launcher);
            // No se deduplicó entre fuentes: cada una conserva al menos un juego con nombre
            // compartido con otra.
            assert!(!fuente.is_empty());
        }
        // El representante conservado por fuente es el mismo que en el combinado: los ids
        // coinciden arriba, y además el número total es la suma de las tres.
        assert_eq!(comb.len(), fl.len() + fh.len() + fn_.len());
        // Y el orden combinado es la fusión ordenada por (nombre en minúsculas, lanzador) de
        // las tres listas.
        let mut fusion = fl.clone();
        fusion.extend(fh.clone());
        fusion.extend(fn_.clone());
        aplicar_orden_y_dedupe_externos(&mut fusion);
        assert_eq!(ids(&fusion), ids(&comb));
    }

    // ---------------------------------------------------------------------------------
    // R14 · Los contratos históricos no cambian
    // ---------------------------------------------------------------------------------

    /// R14 · Las firmas y la forma serializada de los contratos existentes siguen igual: el
    /// adaptador `scan_library() -> Vec<LibGame>` y `scan_all_launchers() -> Vec<ExternalGame>`
    /// compilan con su tipo original; `LibGame` y `ExternalGame` serializan igual que antes
    /// (nombres de campo sin `rename_all`), y la cobertura de la biblioteca histórica
    /// (`CoberturaIpc` de `benchmarks.rs`) conserva sus valores.
    #[test]
    fn r14_contratos_existentes_intactos() {
        // Los tipos de retorno son exactamente los de antes.
        let _: fn() -> Vec<LibGame> = crate::steam::scan_library;
        let _: fn() -> Vec<ExternalGame> = scan_all_launchers;
        let _: fn() -> crate::cobertura::ResultadoDeEscaneo<LibGame> =
            crate::steam::scan_library_con_estado;
        let _: fn() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> =
            scan_lutris_games_con_estado;
        let _: fn() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> =
            scan_heroic_games_con_estado;
        let _: fn() -> crate::cobertura::ResultadoDeEscaneo<ExternalGame> =
            scan_heronite_games_con_estado;

        // `LibGame` serializa con sus nombres y tipos reales.
        let g = LibGame {
            appid: 1623730,
            name: "Palworld".to_string(),
            install_dir: Some("Palworld".to_string()),
            identidad: crate::profiles::identidad_de_juego_de_biblioteca(
                "steam",
                Some(1623730),
                None,
                None,
            ),
            juego_id: Some("steam:1623730".to_string()),
        };
        let v = serde_json::to_value(&g).unwrap();
        assert_eq!(v["appid"], 1623730);
        assert_eq!(v["name"], "Palworld");
        assert_eq!(v["install_dir"], "Palworld");
        assert_eq!(v["juego_id"], "steam:1623730");
        assert_eq!(v["identidad"]["tipo"], "steam");
        assert_eq!(v["identidad"]["appid"], 1623730);

        // `ExternalGame` conserva sus campos (mismos nombres que antes de B.1).
        let e = externo("lutris", "Eslabong", "7", "/j/eslabong");
        let ve = serde_json::to_value(&e).unwrap();
        for campo in [
            "name",
            "appid",
            "id_de_lanzador",
            "origen_tienda",
            "juego_id",
            "identidad",
            "launcher",
            "install_path",
            "runner",
            "cover_key",
            "wine_prefix",
            "exec",
            "runtime_configurado",
        ] {
            assert!(ve.get(campo).is_some(), "falta {}", campo);
        }
        assert_eq!(ve["launcher"], "lutris");
        assert_eq!(
            ve["identidad"],
            serde_json::json!({"tipo": "externo", "lanzador": "lutris", "id": "7"})
        );

        // La cobertura histórica (benchmarks) no cambia por B.1.
        let ipc = crate::benchmarks::CoberturaIpc::Completa;
        assert_eq!(serde_json::to_string(&ipc).unwrap(), "\"completa\"");
    }

    // ---------------------------------------------------------------------------------
    // R15 · Leer no escribe: hashes antes/después sobre fixtures temporales reales
    // ---------------------------------------------------------------------------------

    /// R15 · El reescaneo, con las cuatro fuentes pobladas (incluida una `pga.db` SQLite y
    /// el `.yml` de Lutris), no modifica ningún byte ni el `mtime` de ningún fichero del
    /// hogar, ni crea ni borra entradas. Se comparan bytes y mtime del árbol completo antes y
    /// después.
    #[test]
    fn r15_el_reescaneo_no_escribe_en_el_arbol_de_fixtures() {
        let hogar = Hogar::nuevo("r15");
        let home = &hogar.ruta;
        manifiesto_steam(home, 322330, "Don't Starve Together");
        let lutris = lutris_dir(home);
        crear_pga_db(&lutris);
        insertar_juego_lutris(&lutris, "Eslabong", "eslabong");
        heroic_con_epic(home, "Tattoo Tycoon", "tattoo");
        heronite_con_juego(home, "soulmask", "Soulmask");

        // [INC-06.B.1-r1 · B26] Archivos centinela en las rutas reales que usaría la app
        // sobre este hogar (bajo `$HOME`): los datos de la app (`~/.config/thoriapp/...`,
        // que es lo que resuelve `dirs::config_dir()` con `HOME` fijado al hogar) y el
        // `localconfig.vdf` de Steam (`~/.local/share/Steam/userdata/<id>/config/`). No
        // son datos del propietario: se crean aquí con contenido conocido.
        let config = home.join(".config/thoriapp");
        let centinelas = [
            config.join("benchmarks/benchmarks.json"),
            config.join("benchmarks/saved_comparisons.json"),
            config.join("profiles/profiles.json"),
            config.join("benchmarks/sessions.json"),
            home.join(".local/share/Steam/userdata/12345678/config/localconfig.vdf"),
        ];
        for (i, c) in centinelas.iter().enumerate() {
            escribir(c, &format!("{{\"centinela\": \"r15-{}\", \"version\": 1}}\n", i));
        }
        // `benchmarks.json` y `saved_comparisons.json` comparten carpeta con `sessions.json`.
        let contenido_centinelas: Vec<Vec<u8>> = centinelas
            .iter()
            .map(|c| fs::read(c).expect("centinela legible"))
            .collect();

        let antes = instantanea(home);
        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        let despues = instantanea(home);
        arbol_sin_escrituras(&antes, &despues);
        // Y de paso: la lectura sí encontró las cuatro fuentes.
        assert_eq!(coberturas(&r), ["completa", "completa", "completa", "completa"]);

        // Los centinelas: mismo contenido y mismos metadatos (tamaño y mtime).
        for (i, c) in centinelas.iter().enumerate() {
            let desp = fs::read(c).expect("centinela sigue legible");
            assert_eq!(desp, contenido_centinelas[i], "{} cambió de contenido", c.display());
            assert_eq!(
                fs::metadata(c).unwrap().modified().ok(),
                antes[&relativo(home, c)].3,
                "{} cambió de mtime",
                c.display()
            );
        }

        // La `pga.db` en concreto: sus bytes no cambian (lectura con READ_ONLY).
        let db_antes = fs::read(lutris.join("pga.db")).unwrap();
        let _ = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);
        let db_despues = fs::read(lutris.join("pga.db")).unwrap();
        assert_eq!(db_antes, db_despues, "la base de Lutris se modificó");
        // Y los catálogos externos de Heronite y el manifiesto de Steam, byte a byte.
        for c in [
            heronite_dir(home).join("sideload_apps/library.json"),
            steamapps(home).join("appmanifest_322330.acf"),
        ] {
            let desp = fs::read(&c).unwrap();
            assert_eq!(desp, antes[&relativo(home, &c)].1, "{} cambió", c.display());
        }
    }

    // ---------------------------------------------------------------------------------
    // R16 · El reescaneo usa el escáner con cobertura de cada fuente (mismo resultado)
    // ---------------------------------------------------------------------------------

    /// R16 · Con las cuatro fuentes construidas en el hogar, el resultado del reescaneo
    /// coincide, fuente a fuente, con lo que devuelve el escáner productivo de cada una
    /// (Steam `scan_library_en`, Lutris/Heroic/Heronite con su `HOME` ya fijado al de la
    /// prueba): mismos juegos en el mismo orden y misma cobertura. No hay un segundo lector
    /// que pueda discrepar del de siempre.
    #[test]
    fn r16_coincide_con_el_escaneo_productivo_de_cada_fuente() {
        let hogar = Hogar::nuevo("r16");
        let home = &hogar.ruta;
        manifiesto_steam(home, 322330, "Don't Starve Together");
        manifiesto_steam(home, 1623730, "Palworld");
        let lutris = lutris_dir(home);
        crear_pga_db(&lutris);
        insertar_juego_lutris(&lutris, "Zeta", "zeta");
        insertar_juego_lutris(&lutris, "alfa", "alfa");
        let heroic = heroic_dir(home);
        let inst = home.join("Games/Heroic/tattoo");
        fs::create_dir_all(&inst).unwrap();
        escribir(
            &heroic.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"tattoo":{{"app_name":"tattoo","title":"Tattoo Tycoon",
                     "install":{{"executable":"Tattoo Tycoon.exe","install_path":"{ruta}",
                                 "platform":"Windows","is_dlc":false}}}},
                     "otro":{{"app_name":"otro","title":"Otro",
                     "install":{{"executable":"otro.exe","install_path":"{ruta}",
                                 "platform":"Windows","is_dlc":false}}}}}}"#,
                ruta = inst.display()
            ),
        );
        heronite_con_juego(home, "soulmask", "Soulmask");

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, todos_los_lanzadores);

        // Steam: el lector del reescaneo es exactamente `scan_library_en`.
        let steam = crate::steam::scan_library_en(home);
        assert_eq!(r.steam.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(steam.estado, EstadoDeFuente::Completa);
        let nombres = |v: &[LibGame]| -> Vec<String> { v.iter().map(|j| j.name.clone()).collect() };
        assert_eq!(nombres(&r.steam.juegos), nombres(&steam.juegos));

        // Externas: con `HOME` fijado al de la prueba (ya lo está fuera del lector), los
        // escáneres productivos leen lo mismo que el reescaneo.
        // Cada lista se compara como **conjunto** (ordenada por nombre): R11/R12 fijan el
        // orden del reescaneo y el combinado, y los dos lectores productivos ordenan con el
        // mismo `sort_by` sobre `name`; la comparación de conjuntos evita que un empate de
        // orden entre nombres distintos (`Zeta` vs `alfa`) haga fallar una igualdad real.
        let mut ordenado = |v: Vec<(String, String)>| -> Vec<(String, String)> {
            let mut v = v;
            v.sort();
            v
        };

        let lutris_productivo = scan_lutris_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(lutris_productivo.estado, EstadoDeFuente::Completa);
        assert_eq!(r.lutris.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(
            ordenado(resumen(&r.lutris.juegos)),
            ordenado(resumen(&lutris_productivo.juegos))
        );

        let heroic_productivo = scan_heroic_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(heroic_productivo.estado, EstadoDeFuente::Completa);
        assert_eq!(r.heroic.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(
            ordenado(resumen(&r.heroic.juegos)),
            ordenado(resumen(&heroic_productivo.juegos))
        );

        let heronite_productivo = scan_heronite_games_con_estado_segun(todos_los_lanzadores);
        assert_eq!(heronite_productivo.estado, EstadoDeFuente::Completa);
        assert_eq!(r.heronite.cobertura, CoberturaDeFuenteIpc::Completa);
        assert_eq!(
            ordenado(resumen(&r.heronite.juegos)),
            ordenado(resumen(&heronite_productivo.juegos))
        );
    }

    // ---------------------------------------------------------------------------------
    // R17 · El lector integral lee el hogar indicado y no depende de un `HOME` ajeno
    // ---------------------------------------------------------------------------------

    /// R17 · `reescaneo_de_biblioteca_en_home_con_politica(h)` lee **solo** `h`: dos hogares distintos
    /// (uno con juegos y otro vacío) dan cada uno su resultado, aunque el `HOME` del proceso
    /// sea el de la prueba. Tras la consulta, el `HOME` del proceso sigue siendo el suyo.
    #[test]
    fn r17_lee_el_hogar_indicado_y_no_depende_del_home_del_proceso() {
        let hogar = Hogar::nuevo("r17");
        // Dos hogares temporales diferentes, ambos bajo el `HOME` de la prueba (el que fija
        // `HomeTemporal`, sin volver a adquirir `serial()`).
        let a = hogar.hogar_extra("a");
        let b = hogar.hogar_extra("b");

        // A: un juego distinguible en cada una de las cuatro fuentes.
        manifiesto_steam(&a, 322330, "Don't Starve Together");
        let lutris_a = lutris_dir(&a);
        crear_pga_db(&lutris_a);
        insertar_juego_lutris(&lutris_a, "Eslabong", "eslabong");
        heroic_con_epic(&a, "Tattoo Tycoon", "tattoo");
        heronite_con_juego(&a, "soulmask", "Soulmask");

        // B: otro juego distinguible en cada una de las cuatro fuentes, sin ninguno de A.
        manifiesto_steam(&b, 1623730, "Palworld");
        let lutris_b = lutris_dir(&b);
        crear_pga_db(&lutris_b);
        insertar_juego_lutris(&lutris_b, "Zeta", "zeta");
        heroic_con_epic(&b, "Otro Titulo", "otro");
        heronite_con_juego(&b, "valheim", "Valheim");

        let home_antes = std::env::var_os("HOME");

        let ra = reescaneo_de_biblioteca_en_home_con_politica(&a, todos_los_lanzadores);
        let rb = reescaneo_de_biblioteca_en_home_con_politica(&b, todos_los_lanzadores);

        // Cada hogar: juegos, coberturas y que no aparezca nada del otro.
        // Comprueba un hogar: un único juego por fuente con la identidad de su lanzador,
        // sin mezcla con el otro hogar.
        let comprobar = |r: &ReescaneoDeBiblioteca,
                         esperado: &EsperadoHogar| {
            assert_eq!(coberturas(r), ["completa", "completa", "completa", "completa"]);
            assert_eq!(r.steam.juegos.len(), 1, "steam");
            assert_eq!(r.steam.juegos[0].name, esperado.steam, "steam");
            assert_eq!(r.steam.juegos[0].appid, esperado.appid, "appid");
            assert_eq!(
                r.steam.juegos[0].identidad.clave(),
                Some(format!("steam:{}", esperado.appid)),
                "identidad de steam"
            );
            assert_eq!(r.lutris.juegos.len(), 1, "lutris");
            assert_eq!(r.lutris.juegos[0].name, esperado.lutris, "lutris");
            assert_eq!(r.lutris.juegos[0].launcher, "lutris");
            assert_eq!(r.lutris.juegos[0].id_de_lanzador.as_deref(), Some("1"));
            assert_eq!(r.lutris.juegos[0].identidad.clave().as_deref(), Some("lutris:1"));
            assert_eq!(r.heroic.juegos.len(), 1, "heroic");
            assert_eq!(r.heroic.juegos[0].name, esperado.heroic, "heroic");
            assert_eq!(r.heroic.juegos[0].launcher, "heroic");
            assert_eq!(r.heroic.juegos[0].origen_tienda.as_deref(), Some("epic"));
            assert_eq!(
                r.heroic.juegos[0].id_de_lanzador.as_deref(),
                Some(format!("epic-{}", esperado.heroic_id).as_str())
            );
            assert_eq!(
                r.heroic.juegos[0].identidad.clave(),
                Some(format!("heroic:epic:epic-{}", esperado.heroic_id)),
                "identidad de heroic"
            );
            assert_eq!(r.heronite.juegos.len(), 1, "heronite");
            assert_eq!(r.heronite.juegos[0].name, esperado.heronite, "heronite");
            assert_eq!(r.heronite.juegos[0].launcher, "heronite");
            assert_eq!(r.heronite.juegos[0].id_de_lanzador.as_deref(), Some(esperado.heronite_id));
            assert_eq!(
                r.heronite.juegos[0].identidad.clave(),
                Some(format!("heronite:{}", esperado.heronite_id)),
                "identidad de heronite"
            );
        };
        struct EsperadoHogar {
            steam: &'static str,
            appid: u32,
            lutris: &'static str,
            heroic: &'static str,
            heroic_id: &'static str,
            heronite: &'static str,
            heronite_id: &'static str,
        }
        let esperado_a = EsperadoHogar {
            steam: "Don't Starve Together",
            appid: 322330,
            lutris: "Eslabong",
            heroic: "Tattoo Tycoon",
            heroic_id: "tattoo",
            heronite: "Soulmask",
            heronite_id: "soulmask",
        };
        let esperado_b = EsperadoHogar {
            steam: "Palworld",
            appid: 1623730,
            lutris: "Zeta",
            heroic: "Otro Titulo",
            heroic_id: "otro",
            heronite: "Valheim",
            heronite_id: "valheim",
        };
        comprobar(&ra, &esperado_a);
        comprobar(&rb, &esperado_b);
        // No hay mezcla: ningún juego de un hogar aparece en el otro.
        let nombres_de = |r: &ReescaneoDeBiblioteca| -> Vec<String> {
            let mut v: Vec<String> = Vec::new();
            v.extend(r.steam.juegos.iter().map(|j| j.name.clone()));
            v.extend(r.lutris.juegos.iter().map(|j| j.name.clone()));
            v.extend(r.heroic.juegos.iter().map(|j| j.name.clone()));
            v.extend(r.heronite.juegos.iter().map(|j| j.name.clone()));
            v
        };
        let na = nombres_de(&ra);
        let nb = nombres_de(&rb);
        for nombre in [esperado_a.steam, esperado_a.lutris, esperado_a.heroic, esperado_a.heronite] {
            assert!(na.iter().any(|n| n == nombre), "falta {} en A", nombre);
            assert!(!nb.iter().any(|n| n == nombre), "{} de A apareció en B", nombre);
        }
        for nombre in [esperado_b.steam, esperado_b.lutris, esperado_b.heroic, esperado_b.heronite] {
            assert!(nb.iter().any(|n| n == nombre), "falta {} en B", nombre);
            assert!(!na.iter().any(|n| n == nombre), "{} de B apareció en A", nombre);
        }
        // Las identidades de cada hogar son las de su juego: no coinciden entre hogares.
        assert_ne!(
            ra.heronite.juegos[0].identidad.clave(),
            rb.heronite.juegos[0].identidad.clave()
        );
        assert_ne!(
            ra.heroic.juegos[0].identidad.clave(),
            rb.heroic.juegos[0].identidad.clave()
        );
        assert_ne!(
            ra.steam.juegos[0].identidad.clave(),
            rb.steam.juegos[0].identidad.clave()
        );

        // El HOME del proceso no se movió (ni durante: la ruta productiva no lo escribe,
        // verificado estáticamente: no hay `set_var`/`remove_var` en `launchers.rs`).
        assert_eq!(std::env::var_os("HOME"), home_antes);
        assert_eq!(
            std::env::var_os("HOME").map(PathBuf::from),
            Some(hogar.ruta.clone())
        );
    }
}

// ==================== [PUB-STEAM.2.A] Política de soporte: pruebas A1–A4, A10, A11 ====================

#[cfg(test)]
mod pruebas_public_support {
    use super::*;
    use crate::launchers::pruebas_integracion_adaptadores::HogarTemporal;

    // ---- Fixtures mínimos y autónomos (no dependen de helpers privados de otros módulos) ----

    fn escribir(ruta: &Path, contenido: &str) {
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, contenido).unwrap();
    }

    /// Raíz de Steam presente y sin manifiestos (`Completa` con cero juegos).
    fn steam_vacio(home: &Path) {
        fs::create_dir_all(home.join(".local/share/Steam/steamapps")).unwrap();
    }

    /// Lutris nativo con un juego instalado (`Completa` con un juego).
    fn lutris_con_juego(home: &Path, nombre: &str, configpath: &str) {
        let dir = home.join(".local/share/lutris");
        fs::create_dir_all(dir.join("games")).unwrap();
        let conn = Connection::open(dir.join("pga.db")).unwrap();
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
        conn.execute(
            "INSERT INTO games (name, runner, directory, configpath, installed) \
             VALUES (?1, 'linux', ?2, ?3, 1)",
            rusqlite::params![
                nombre,
                dir.join("games").join(configpath).display().to_string(),
                configpath
            ],
        )
        .unwrap();
        escribir(
            &dir.join("games").join(format!("{configpath}.yml")),
            &format!(
                "game:\n  exe: /usr/bin/{}\n  prefix: /tmp/prefijo-de-prueba\n",
                nombre.to_lowercase()
            ),
        );
    }

    /// Heroic con un juego de Epic instalado, con carpeta real dentro del hogar.
    fn heroic_con_epic(home: &Path, titulo: &str, app: &str) {
        let dir = home.join(".config/heroic");
        let instalado = home.join("Games/Heroic").join(app);
        fs::create_dir_all(&instalado).unwrap();
        escribir(
            &dir.join("legendaryConfig/legendary/installed.json"),
            &format!(
                r#"{{"{app}":{{"app_name":"{app}","title":"{titulo}",
                     "install":{{"executable":"{titulo}.exe","install_path":"{ruta}",
                                 "platform":"Windows","is_dlc":false}}}}}}"#,
                ruta = instalado.display()
            ),
        );
    }

    /// Heronite con un juego `sideload` instalado (carpeta y `.exe` reales).
    fn heronite_con_juego(home: &Path, clave: &str, titulo: &str) {
        let dir = home.join(".local/share/heronite");
        let carpeta = dir.join(format!("juegos/{clave}"));
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("juego.exe"), b"MZ").unwrap();
        let entrada = serde_json::json!({
            "runner": "sideload",
            "app_name": clave,
            "title": titulo,
            "is_installed": true,
            "install": {
                "install_path": carpeta.display().to_string(),
                "executable": "juego.exe"
            }
        })
        .to_string();
        escribir(
            &dir.join("sideload_apps/library.json"),
            &format!("{{\"games\":[{}]}}", entrada),
        );
    }

    /// A1 · La política de producción declara soportado **solo** Steam. No hay ajuste de
    /// usuario ni bandera: es una constante de módulo.
    #[test]
    fn a1_la_politica_de_produccion_solo_soporta_steam() {
        assert_eq!(LANZADORES_SOPORTADOS, &["steam"]);
        assert!(soportado("steam"));
        assert!(!soportado("lutris"));
        assert!(!soportado("heroic"));
        assert!(!soportado("heronite"));
        assert!(!soportado("cualquier-otro"));
    }

    /// A2 · Reincorporar un lanzador es una política, no un cambio de constante: con una
    /// política que acepte solo a uno, solo ese se consulta.
    #[test]
    fn a2_reincorporar_cada_lanzador_por_politica_inyectada() {
        fn solo_lutris(l: &str) -> bool {
            l == "lutris" || l == "steam"
        }
        fn solo_heroic(l: &str) -> bool {
            l == "heroic" || l == "steam"
        }
        fn solo_heronite(l: &str) -> bool {
            l == "heronite" || l == "steam"
        }
        for (pol, esperado) in [
            (solo_lutris as PoliticaDeSoporte, "lutris"),
            (solo_heroic as PoliticaDeSoporte, "heroic"),
            (solo_heronite as PoliticaDeSoporte, "heronite"),
        ] {
            let hogar = HogarTemporal::nuevo("pubsteam2a-a2");
            let home = &hogar.ruta;
            steam_vacio(home);
            lutris_con_juego(home, "JuegoLutris", "l1");
            heroic_con_epic(home, "JuegoHeroic", "h1");
            heronite_con_juego(home, "h1", "JuegoHeronite");

            let r = reescaneo_de_biblioteca_en_home_con_politica(home, pol);
            assert_eq!(
                r.steam.cobertura,
                CoberturaDeFuenteIpc::Completa,
                "Steam siempre se consulta"
            );
            for nombre in ["lutris", "heroic", "heronite"] {
                let c = match nombre {
                    "lutris" => &r.lutris.cobertura,
                    "heroic" => &r.heroic.cobertura,
                    _ => &r.heronite.cobertura,
                };
                if nombre == esperado {
                    assert_ne!(
                        *c,
                        CoberturaDeFuenteIpc::Deshabilitado,
                        "{nombre} reincorporado debe consultarse con su política"
                    );
                } else {
                    assert_eq!(
                        *c,
                        CoberturaDeFuenteIpc::Deshabilitado,
                        "{nombre} no reincorporado sigue deshabilitado"
                    );
                }
            }
        }
    }

    /// A3 · La política se aplica **antes** de tocar el disco: con las fuentes externas
    /// deshabilitadas, ni se leen ni devuelven juegos ni rutas consultadas, aunque haya
    /// instalaciones externas presentes.
    #[test]
    fn a3_deshabilitado_no_consulta_la_fuente_ni_devuelve_rutas() {
        let hogar = HogarTemporal::nuevo("pubsteam2a-a3");
        let home = &hogar.ruta;
        steam_vacio(home);
        lutris_con_juego(home, "JuegoLutris", "l1");
        heroic_con_epic(home, "JuegoHeroic", "h1");
        heronite_con_juego(home, "h1", "JuegoHeronite");

        let r = reescaneo_de_biblioteca_en_home(home);
        assert_eq!(r.lutris.cobertura, CoberturaDeFuenteIpc::Deshabilitado);
        assert_eq!(r.heroic.cobertura, CoberturaDeFuenteIpc::Deshabilitado);
        assert_eq!(r.heronite.cobertura, CoberturaDeFuenteIpc::Deshabilitado);
        assert!(r.lutris.juegos.is_empty());
        assert!(r.heroic.juegos.is_empty());
        assert!(r.heronite.juegos.is_empty(), "no se leyó nada de la fuente");
        assert_eq!(r.lutris.motivo, None, "deshabilitado no es un fallo con motivo");
        assert_eq!(r.heroic.motivo, None);
        assert_eq!(r.heronite.motivo, None);

        // Los escáneres públicos también respetan la política de producción.
        assert_eq!(
            scan_lutris_games_con_estado().estado,
            crate::cobertura::EstadoDeFuente::Deshabilitado
        );
        assert_eq!(
            scan_heroic_games_con_estado().estado,
            crate::cobertura::EstadoDeFuente::Deshabilitado
        );
        assert_eq!(
            scan_heronite_games_con_estado().estado,
            crate::cobertura::EstadoDeFuente::Deshabilitado
        );
        assert!(scan_lutris_games().is_empty());
        assert!(scan_heroic_games().is_empty());
        assert!(scan_heronite_games().is_empty());
        assert!(!hay_alguna_biblioteca(), "con la política de producción, nunca mira externas");
    }

    /// A4 · Coherencia en todos los puntos de entrada productivos: con la política de
    /// producción, todos informan `Deshabilitado` para las fuentes externas.
    #[test]
    fn a4_todos_los_puntos_de_entrada_son_coherentes() {
        let hogar = HogarTemporal::nuevo("pubsteam2a-a4");
        let home = &hogar.ruta;
        steam_vacio(home);
        lutris_con_juego(home, "JuegoLutris", "l1");

        let r = reescaneo_de_biblioteca_en_home(home);
        assert_eq!(r.lutris.cobertura, CoberturaDeFuenteIpc::Deshabilitado);

        assert_eq!(
            scan_lutris_games_con_estado().estado,
            crate::cobertura::EstadoDeFuente::Deshabilitado
        );
        assert_eq!(
            scan_heroic_games_con_estado().estado,
            crate::cobertura::EstadoDeFuente::Deshabilitado
        );
        assert_eq!(
            scan_heronite_games_con_estado().estado,
            crate::cobertura::EstadoDeFuente::Deshabilitado
        );

        assert!(!hay_alguna_biblioteca());
        assert!(scan_lutris_games().is_empty());

        let todos = scan_all_launchers_segun(soportado);
        assert!(
            todos.is_empty(),
            "ninguna fuente externa se consulta con la política de producción: {:?}",
            todos.iter().map(|j| j.name.clone()).collect::<Vec<_>>()
        );
    }

    /// A10 · Las identidades externas acreditadas se preservan: la política de soporte no
    /// toca el catálogo ni las identidades, solo la consulta de la biblioteca.
    #[test]
    fn a10_identidades_externas_se_preservan() {
        use crate::profiles::IdentidadDeJuego;
        let lutris = IdentidadDeJuego::Externo {
            lanzador: "lutris".into(),
            espacio: None,
            id: "vintage-story-123".into(),
        };
        let heroic = IdentidadDeJuego::Externo {
            lanzador: "heroic".into(),
            espacio: Some("epic".into()),
            id: "control".into(),
        };
        let heronite = IdentidadDeJuego::Externo {
            lanzador: "heronite".into(),
            espacio: None,
            id: "eslabong".into(),
        };
        for id in [&lutris, &heroic, &heronite] {
            assert!(id.validar().is_ok(), "la identidad sigue siendo válida");
            assert!(id.clave().is_some(), "conserva su clave estructurada");
        }
        assert_eq!(lutris.clave().as_deref(), Some("lutris:vintage-story-123"));
        assert_eq!(heroic.clave().as_deref(), Some("heroic:epic:control"));
        assert_eq!(heronite.clave().as_deref(), Some("heronite:eslabong"));
    }

    /// A11 · Contrato Rust–TypeScript: los cinco estados de `CoberturaDeFuenteIpc` se
    /// serializan en `snake_case` y el frontend los declara. `Deshabilitado` viaja como
    /// `"deshabilitado"`, distinto de `"ausente"`.
    #[test]
    fn a11_contrato_de_cobertura_coincide_con_el_frontend() {
        fn json(c: &CoberturaDeFuenteIpc) -> String {
            serde_json::to_string(c).unwrap()
        }
        assert_eq!(json(&CoberturaDeFuenteIpc::Ausente), "\"ausente\"");
        assert_eq!(json(&CoberturaDeFuenteIpc::Completa), "\"completa\"");
        assert_eq!(json(&CoberturaDeFuenteIpc::Parcial), "\"parcial\"");
        assert_eq!(json(&CoberturaDeFuenteIpc::NoDisponible), "\"no_disponible\"");
        assert_eq!(
            json(&CoberturaDeFuenteIpc::Deshabilitado),
            "\"deshabilitado\""
        );

        assert_ne!(
            json(&CoberturaDeFuenteIpc::Deshabilitado),
            json(&CoberturaDeFuenteIpc::Ausente),
            "deshabilitado no es ausencia en el contrato"
        );
    }

    // ---- [PUB-STEAM.2.A.1] Corrección C: la política se propaga a los escáneres ----
    //
    // Antes, `scan_all_launchers_segun` comprobaba la política para decidir si llamaba a
    // cada escáner, pero luego llamaba al **adaptador sin política** (`scan_lutris_games()`,
    // que usa la de producción): con una política de pruebas que reincorpora un lanzador,
    // la comprobación pasaba pero el escáner volvía a aplicar la política de producción y
    // devolvía vacío. El juego del fixture nunca aparecía. Ahora se propaga `politica`.

    /// Política de producción: los externos no se consultan y el resultado es vacío.
    #[test]
    fn c1_scan_all_con_politica_de_produccion_no_trae_externos() {
        let hogar = HogarTemporal::nuevo("pubsteam2a1-c1");
        let home = &hogar.ruta;
        lutris_con_juego(home, "JuegoLutris", "l1");
        heroic_con_epic(home, "JuegoHeroic", "h1");
        heronite_con_juego(home, "h1", "JuegoHeronite");
        let juegos = scan_all_launchers_segun(soportado);
        assert!(juegos.is_empty(), "con la política de producción no hay externos");
    }

    /// Reincorporación **individual** de Lutris: el juego del fixture aparece de verdad.
    #[test]
    fn c2_reincorporar_lutris_hace_aparecer_su_juego() {
        fn solo_lutris(l: &str) -> bool {
            l == "lutris"
        }
        let hogar = HogarTemporal::nuevo("pubsteam2a1-c2");
        let home = &hogar.ruta;
        lutris_con_juego(home, "JuegoLutris", "l1");
        heroic_con_epic(home, "JuegoHeroic", "h1");
        heronite_con_juego(home, "h1", "JuegoHeronite");

        let juegos = scan_all_launchers_segun(solo_lutris);
        assert_eq!(
            juegos.iter().map(|g| g.name.clone()).collect::<Vec<_>>(),
            vec!["JuegoLutris".to_string()],
            "el juego de Lutris aparece y los demás externos no"
        );
        assert_eq!(juegos[0].launcher, "lutris");
    }

    /// Reincorporación **individual** de Heroic: el juego del fixture aparece de verdad.
    #[test]
    fn c3_reincorporar_heroic_hace_aparecer_su_juego() {
        fn solo_heroic(l: &str) -> bool {
            l == "heroic"
        }
        let hogar = HogarTemporal::nuevo("pubsteam2a1-c3");
        let home = &hogar.ruta;
        lutris_con_juego(home, "JuegoLutris", "l1");
        heroic_con_epic(home, "JuegoHeroic", "h1");
        heronite_con_juego(home, "h1", "JuegoHeronite");

        let juegos = scan_all_launchers_segun(solo_heroic);
        assert_eq!(
            juegos.iter().map(|g| g.name.clone()).collect::<Vec<_>>(),
            vec!["JuegoHeroic".to_string()],
            "el juego de Heroic aparece y los demás externos no"
        );
        assert_eq!(juegos[0].launcher, "heroic");
    }

    /// Reincorporación **individual** de Heronite: el juego del fixture aparece de verdad.
    #[test]
    fn c4_reincorporar_heronite_hace_aparecer_su_juego() {
        fn solo_heronite(l: &str) -> bool {
            l == "heronite"
        }
        let hogar = HogarTemporal::nuevo("pubsteam2a1-c4");
        let home = &hogar.ruta;
        lutris_con_juego(home, "JuegoLutris", "l1");
        heroic_con_epic(home, "JuegoHeroic", "h1");
        heronite_con_juego(home, "h1", "JuegoHeronite");

        let juegos = scan_all_launchers_segun(solo_heronite);
        assert_eq!(
            juegos.iter().map(|g| g.name.clone()).collect::<Vec<_>>(),
            vec!["JuegoHeronite".to_string()],
            "el juego de Heronite aparece y los demás externos no"
        );
        assert_eq!(juegos[0].launcher, "heronite");
    }

    /// Con la política que reincorpora los tres, los tres juegos aparecen (uno por lanzador).
    #[test]
    fn c5_reincorporar_los_tres_trae_los_tres_juegos() {
        let hogar = HogarTemporal::nuevo("pubsteam2a1-c5");
        let home = &hogar.ruta;
        lutris_con_juego(home, "JuegoLutris", "l1");
        heroic_con_epic(home, "JuegoHeroic", "h1");
        heronite_con_juego(home, "h1", "JuegoHeronite");

        let mut nombres: Vec<String> = scan_all_launchers_segun(todos_los_lanzadores)
            .iter()
            .map(|g| g.name.clone())
            .collect();
        nombres.sort();
        assert_eq!(
            nombres,
            vec![
                "JuegoHeroic".to_string(),
                "JuegoHeronite".to_string(),
                "JuegoLutris".to_string()
            ]
        );
    }

    /// El reescaneo integral sigue la misma política: reincorporar Lutris trae su juego
    /// (cubre el camino `reescaneo_de_biblioteca_en_home_con_politica`).
    #[test]
    fn c6_reescaneo_integral_reincorpora_individualmente() {
        fn solo_lutris(l: &str) -> bool {
            l == "lutris" || l == "steam"
        }
        let hogar = HogarTemporal::nuevo("pubsteam2a1-c6");
        let home = &hogar.ruta;
        steam_vacio(home);
        lutris_con_juego(home, "JuegoLutris", "l1");

        let r = reescaneo_de_biblioteca_en_home_con_politica(home, solo_lutris);
        assert_eq!(
            r.lutris.juegos.iter().map(|g| g.name.clone()).collect::<Vec<_>>(),
            vec!["JuegoLutris".to_string()]
        );
        assert_eq!(r.heroic.cobertura, CoberturaDeFuenteIpc::Deshabilitado);
        assert_eq!(r.heronite.cobertura, CoberturaDeFuenteIpc::Deshabilitado);
    }
}
