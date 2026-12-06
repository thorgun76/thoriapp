//! Vigilancia de la carpeta de logs de MangoHud para recoger grabaciones solas.
//!
//! El usuario graba como siempre: pulsa Shift+F2 dentro del juego y MangoHud escribe un
//! CSV en `output_folder`. Este módulo se limita a **detectar que la grabación ha
//! terminado** para poder analizarla sin que haya que ir a buscar el fichero a mano.
//!
//! # Por qué no se usa `log_duration` ni se arranca la grabación
//!
//! Arrancar la grabación al abrir el juego mediría la carga del nivel, los logos y la
//! compilación inicial de shaders, que no es lo que se quiere comparar. El usuario
//! decide cuándo empezar (dentro de la escena) y cuándo parar, y MangoHud trata
//! `log_duration` como **máximo**, no como duración fija: pulsar Shift+F2 otra vez corta
//! antes. Por eso aquí no se programa nada, solo se escucha.
//!
//! # Cómo se sabe que una grabación terminó
//!
//! MangoHud escribe, al cerrar la grabación, un segundo fichero `<nombre>_summary.csv`.
//! Ese fichero es la señal fiable de cierre. **No se afirma cuánto tarda en aparecer**: no
//! hay medición que lo respalde, y de hecho da igual, porque la recogida tolera que los dos
//! ficheros no estén a la vez (ver más abajo); por eso no se fía del tiempo ni del tamaño del
//! CSV de datos, solo de la existencia del summary:
//!
//! ```text
//! Palworld-Win64-Shipping_2026-11-02_14-43-52.csv          ← datos
//! Palworld-Win64-Shipping_2026-11-02_14-43-52_summary.csv  ← señal de cierre
//! ```
//!
//! Un CSV **sin** `_summary.csv` es una grabación que no llegó a cerrarse (el juego se
//! cerró de golpe, por ejemplo). Se ignora a propósito: analizarla daría métricas de una
//! grabación truncada.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Sufijo del fichero que MangoHud escribe al cerrar una grabación.
const SUMMARY_SUFFIX: &str = "_summary.csv";
/// Extensión de los CSV de datos.
const DATA_SUFFIX: &str = ".csv";

/// Una grabación de MangoHud ya cerrada, lista para analizar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishedLog {
    /// Ruta del CSV de datos (no del `_summary.csv`).
    pub path: String,
    /// Nombre del ejecutable tal cual lo usa MangoHud, sin extensión ni fecha.
    /// Ej.: `Palworld-Win64-Shipping`, `7DaysToDie.x86_64`.
    pub program: String,
    /// Marca de tiempo del nombre del fichero, en formato `YYYY-MM-DD_HH-MM-SS`.
    pub timestamp: String,
}

/// ¿Es `name` un CSV de datos válido? Descarta los `_summary.csv`, que son la señal y no
/// los datos.
fn is_data_file(name: &str) -> bool {
    name.ends_with(DATA_SUFFIX) && !name.ends_with(SUMMARY_SUFFIX)
}

/// Nombre del fichero de resumen que acompaña a `data_file`.
fn summary_name_of(data_file: &str) -> String {
    let stem = data_file.strip_suffix(DATA_SUFFIX).unwrap_or(data_file);
    format!("{}{}", stem, SUMMARY_SUFFIX)
}

/// Separa `Palworld-Win64-Shipping_2026-11-02_14-43-52` en programa y fecha.
///
/// El nombre del programa puede llevar puntos (`7DaysToDie.x86_64`) y guiones
/// (`Palworld-Win64-Shipping`), así que no se puede partir por el primer `_` ni por el
/// primero de cualquier cosa. La fecha tiene una forma fija y conocida
/// (`YYYY-MM-DD_HH-MM-SS`, 19 caracteres), así que se busca **desde el final**.
fn split_stem(stem: &str) -> Option<(String, String)> {
    // Se corta por caracteres, no por bytes: `split_at` sobre un índice que caiga dentro de
    // un carácter multibyte (un juego con «ñ», «é» o un emoji en el nombre) entraría en
    // pánico. El formato de la fecha son 19 caracteres ASCII, que ocupan 19 bytes.
    let caracteres = stem.chars().count();
    if caracteres < 20 {
        return None;
    }
    let split_at = caracteres - 19;
    let mut iter = stem.char_indices().skip(split_at);
    let (byte_inicio_fecha, _) = iter.next()?;
    let (program, rest) = stem.split_at(byte_inicio_fecha);
    let program = program.strip_suffix('_')?;
    let timestamp = rest;

    // Se comprueba la forma de la fecha para no aceptar ficheros que solo se parezcan:
    // un `algo_2026-11-02_14-43-52` sí, un `notas_importantes_aqui.csv` no.
    let bytes = timestamp.as_bytes();
    let shape_ok = bytes.len() == 19
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'_'
        && bytes[13] == b'-'
        && bytes[16] == b'-'
        && [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
            .iter()
            .all(|&i| bytes[i].is_ascii_digit());
    if !shape_ok || program.is_empty() {
        return None;
    }
    Some((program.to_string(), timestamp.to_string()))
}

/// Lista las grabaciones **cerradas** de una carpeta.
///
/// El orden es de la más antigua a la más reciente, por nombre (que lleva la fecha), para
/// que el llamador pueda quedarse con las nuevas comparando con lo que ya conocía.
pub fn scan_folder(folder: &Path) -> Result<Vec<FinishedLog>, String> {
    scan_folder_detallado(folder).map(|(encontradas, _)| encontradas)
}

/// Igual que `scan_folder`, pero informa además de si la enumeración fue **completa**.
///
/// `false` significa que alguna entrada del directorio no se pudo leer (un `read_dir` por
/// entrada falló, o un nombre no era UTF-8 válido). A efectos de recoger grabaciones da
/// igual —lo ilegible no se puede analizar—, pero **no** para establecer la referencia
/// inicial: tomar una enumeración incompleta como referencia haría que las entradas
/// omitidas parecieran nuevas en el siguiente sondeo y se importaran en masa.
pub fn scan_folder_detallado(folder: &Path) -> Result<(Vec<FinishedLog>, bool), String> {
    let entries = fs::read_dir(folder)
        .map_err(|e| format!("No se pudo leer la carpeta de logs {}: {}", folder.display(), e))?;

    // Se recogen los nombres primero: hacen falta los dos ficheros de cada grabación
    // (datos y resumen) para decidir si está cerrada.
    let mut names: HashSet<String> = HashSet::new();
    let mut completa = true;
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => {
                // Una entrada ilegible puede ser justamente un CSV: la enumeración no sirve
                // como referencia aunque el resto se pueda leer.
                completa = false;
                continue;
            }
        };
        // Los directorios se ignoran: solo interesan ficheros sueltos.
        //
        // Pero un **error** al determinar el tipo no es lo mismo que «no es un fichero»: la
        // entrada podría ser justo un CSV. Se distingue para no dar por completa una
        // enumeración que no lo es (si se tomara como referencia, lo omitido parecería nuevo
        // en el siguiente sondeo y se importaría en masa).
        match entry.file_type() {
            Ok(t) if t.is_file() => {}
            Ok(_) => continue,
            Err(_) => {
                completa = false;
                continue;
            }
        }
        match entry.file_name().into_string() {
            Ok(name) => {
                names.insert(name);
            }
            Err(_) => completa = false,
        }
    }

    let mut found: Vec<FinishedLog> = names
        .iter()
        .filter(|n| is_data_file(n))
        .filter(|n| names.contains(&summary_name_of(n)))
        .filter_map(|n| {
            let stem = n.strip_suffix(DATA_SUFFIX)?;
            let (program, timestamp) = split_stem(stem)?;
            Some(FinishedLog {
                path: folder.join(n).to_string_lossy().to_string(),
                program,
                timestamp,
            })
        })
        .collect();

    // Orden estable por nombre de fichero (equivale al orden temporal, porque la fecha
    // va en el nombre con dígitos de ancho fijo).
    found.sort_by(|a, b| a.path.cmp(&b.path));
    Ok((found, completa))
}

/// Normaliza una ruta igual que `benchmarks::ruta_de_origen`: `canonicalize` si el fichero
/// existe, y si no el texto recortado.
///
/// Se usa el mismo criterio que la deduplicación del historial para que «la ruta que el
/// vigilante conoce» y «la ruta que el historial considera guardada» coincidan. Si la
/// normalización falla, se devuelve el texto original: **nunca** se descarta una marca
/// existente por no poder resolverla.
pub fn ruta_normalizada(path: &str) -> String {
    let recortada = path.trim();
    std::fs::canonicalize(recortada)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| recortada.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    fn touch(dir: &Path, name: &str, content: &str) {
        let mut f = fs::File::create(dir.join(name)).unwrap();
        f.write_all(content.as_bytes()).unwrap();
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "thoriapp-watch-{}-{}",
            tag,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn solo_se_considera_cerrada_la_grabacion_con_summary() {
        let dir = temp_dir("cerrada");
        touch(&dir, "Palworld_2026-11-02_14-43-52.csv", "fps,frametime\n");
        touch(&dir, "Palworld_2026-11-02_14-43-52_summary.csv", "avg\n");
        // Esta se quedó sin cerrar (el juego se cerró de golpe).
        touch(&dir, "Palworld_2026-11-02_15-00-00.csv", "fps,frametime\n");

        let found = scan_folder(&dir).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].path.ends_with("2026-11-02_14-43-52.csv"));
        assert_eq!(found[0].program, "Palworld");
        assert_eq!(found[0].timestamp, "2026-11-02_14-43-52");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn el_summary_no_se_confunde_con_una_grabacion() {
        let dir = temp_dir("summary");
        touch(&dir, "Juego_2026-11-02_14-43-52_summary.csv", "avg\n");
        let found = scan_folder(&dir).unwrap();
        assert!(found.is_empty(), "un summary sin sus datos no es una grabación");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn el_nombre_del_programa_puede_llevar_puntos_y_guiones() {
        // Casos reales sacados de una instalación de Goverlay.
        let casos = [
            ("7DaysToDie_2026-10-30_16-56-40", "7DaysToDie"),
            ("7DaysToDie.x86_64_2026-11-02_11-49-37", "7DaysToDie.x86_64"),
            ("Palworld-Win64-Shipping_2026-11-02_14-43-52", "Palworld-Win64-Shipping"),
            ("AION2_2026-11-03_10-46-42", "AION2"),
        ];
        for (stem, esperado) in casos {
            let (program, _) = split_stem(stem).unwrap_or_else(|| panic!("falló con {}", stem));
            assert_eq!(program, esperado);
        }
    }

    #[test]
    fn se_extrae_la_fecha_del_nombre() {
        let (_, ts) = split_stem("AION2_2026-11-03_10-46-42").unwrap();
        assert_eq!(ts, "2026-11-03_10-46-42");
    }

    #[test]
    fn un_nombre_sin_fecha_no_cuenta() {
        assert!(split_stem("notas_importantes_aqui").is_none());
        assert!(split_stem("resumen").is_none());
        // Se parece a una fecha pero no lo es.
        assert!(split_stem("juego_2026-11-03_XX-46-42").is_none());
    }

    #[test]
    fn el_orden_es_del_mas_antiguo_al_mas_reciente() {
        let dir = temp_dir("orden");
        for ts in ["2026-11-02_16-00-00", "2026-11-02_14-00-00", "2026-11-02_15-00-00"] {
            touch(&dir, &format!("J_{}.csv", ts), "x\n");
            touch(&dir, &format!("J_{}_summary.csv", ts), "x\n");
        }
        let all = scan_folder(&dir).unwrap();
        let ts: Vec<&str> = all.iter().map(|l| l.timestamp.as_str()).collect();
        assert_eq!(ts, vec!["2026-11-02_14-00-00", "2026-11-02_15-00-00", "2026-11-02_16-00-00"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn una_carpeta_que_no_existe_da_error_explicado() {
        let err = scan_folder(Path::new("/no/existe/esta/carpeta")).unwrap_err();
        assert!(err.contains("No se pudo leer"));
    }

    #[test]
    fn los_subdirectorios_se_ignoran() {
        let dir = temp_dir("subdir");
        fs::create_dir_all(dir.join("Juego_2026-11-02_14-00-00.csv")).unwrap();
        fs::create_dir_all(dir.join("Juego_2026-11-02_14-00-00_summary.csv")).unwrap();
        assert!(scan_folder(&dir).unwrap().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn se_filtra_por_ruta_completa_no_por_nombre_suelto() {
        // Dos carpetas distintas pueden tener un log con el mismo nombre: una no debe
        // "tapar" a la otra solo porque el nombre coincida.
        let dir_a = temp_dir("ruta-a");
        let dir_b = temp_dir("ruta-b");
        for d in [&dir_a, &dir_b] {
            touch(d, "J_2026-11-02_10-00-00.csv", "x\n");
            touch(d, "J_2026-11-02_10-00-00_summary.csv", "x\n");
        }
        let a = scan_folder(&dir_a).unwrap();
        let b = scan_folder(&dir_b).unwrap();
        assert_eq!(a[0].timestamp, b[0].timestamp);
        assert_ne!(a[0].path, b[0].path, "la ruta completa distingue las dos");
        let _ = fs::remove_dir_all(&dir_a);
        let _ = fs::remove_dir_all(&dir_b);
    }

    #[test]
    fn una_enumeracion_completa_se_informa_como_tal() {
        let dir = temp_dir("completa");
        touch(&dir, "J_2026-11-02_10-00-00.csv", "x\n");
        touch(&dir, "J_2026-11-02_10-00-00_summary.csv", "x\n");
        let (encontradas, completa) = scan_folder_detallado(&dir).unwrap();
        assert_eq!(encontradas.len(), 1);
        assert!(completa, "todo se pudo leer");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_normalizacion_no_pierde_una_ruta_inexistente() {
        // Si el fichero ya no está, `canonicalize` falla: se conserva el texto tal cual en
        // vez de devolver algo vacío, que borraría la marca.
        let texto = "/no/existe/Juego_2026-11-02_10-00-00.csv";
        assert_eq!(ruta_normalizada(texto), texto);
    }

    #[test]
    fn dos_textos_de_la_misma_carpeta_normalizan_igual() {
        // El alias con `/./` y la ruta limpia describen el mismo fichero: la marca debe
        // reconocerlo para que no se reanalice.
        let dir = temp_dir("alias");
        touch(&dir, "J_2026-11-02_10-00-00.csv", "x\n");
        let limpia = dir.join("J_2026-11-02_10-00-00.csv");
        let con_punto = dir.join(".").join("J_2026-11-02_10-00-00.csv");
        assert_eq!(
            ruta_normalizada(&limpia.to_string_lossy()),
            ruta_normalizada(&con_punto.to_string_lossy())
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

// ==================== COMANDOS DE TAURI ====================
// La lógica de arriba es pura (recibe rutas y devuelve datos); estas funciones solo
// atan esa lógica al disco y a la configuración de la app.

use crate::log_watcher_state::{state_file, ErrorDeEstado, WatchState};
use std::sync::Mutex;

/// Cerrojo **propio** del estado del vigilante.
///
/// No se comparte con `CERROJO_BENCHMARKS` ni con `CERROJO_SESIONES`: son ficheros
/// distintos y no hay ninguna razón para serializar el sondeo con el guardado. Tampoco se
/// mantiene mientras se analiza o se guarda un benchmark: las operaciones de aquí son
/// leer-modificar-escribir un JSON pequeño, y sostenerlo durante el análisis bloquearía el
/// sondeo entero sin proteger nada más.
///
/// Orden de cerrojos: **este cerrojo nunca se toma dentro de `CERROJO_BENCHMARKS` ni al
/// revés**. Las funciones de este módulo no llaman a las de `benchmarks.rs` más que para
/// escribir bytes (`escribir_atomico`/`copiar_danado`), que no toman cerrojo alguno.
static CERROJO_RECOGIDA: Mutex<()> = Mutex::new(());

fn con_cerrojo<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let _turno = CERROJO_RECOGIDA.lock().unwrap_or_else(|e| e.into_inner());
    f()
}

/// Carpeta de configuración de la app, donde se guarda el estado del vigilante.
fn config_dir() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("thoriapp")
}

fn state_path() -> std::path::PathBuf {
    state_file(&config_dir())
}

/// Lo que la interfaz necesita saber para decidir si sondea. Decidido **en Rust**.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EstadoDeRecogida {
    /// `true` recoge, `false` no. Una desactivación explícita prevalece.
    pub activo: bool,
    /// ¿Se decidió alguna vez? `false` = nunca (primera inicialización pendiente).
    pub decidido: bool,
    /// ¿La referencia de rutas describe `folder`? Si no, hay que establecerla antes de
    /// recoger nada de esa carpeta.
    pub referencia_vigente: bool,
    /// El estado en disco no se pudo usar: la recogida queda suspendida y **no** se
    /// escribe encima.
    ///
    /// [T5] Texto para el **usuario**: dice qué pasó y qué no pasó, sin códigos del sistema.
    pub suspendida: Option<String>,
    /// [T5] Detalle técnico de la causa, en segundo plano.
    ///
    /// Es el error de E/S o del lector de JSON. Nunca se presenta como la explicación
    /// principal, y **no** sustituye a `suspendida`: un registro dañado y uno que no se pudo
    /// leer se dicen distinto en `suspendida` y aquí solo viaja la causa literal.
    ///
    /// Ausente cuando no hay suspensión, lo que lo hace distinguible de una cadena vacía.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detalle: Option<String>,
    /// [T5] El registro se leyó y su contenido no es válido (frente a «no se pudo leer»).
    ///
    /// Lo decide Rust, que es quien abrió el archivo: el frontend no clasifica el error a
    /// partir del texto. Ausente cuando no hay suspensión.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corrupto: Option<bool>,
}

/// Estado de la recogida automática para `folder`.
///
/// No escribe nada: solo informa. Nunca convierte un estado corrupto en «vacío»: en ese
/// caso devuelve `suspendida` con el motivo y `activo: false`.
#[tauri::command]
pub fn estado_recogida(folder: Option<String>) -> Result<EstadoDeRecogida, String> {
    estado_recogida_en(&state_path(), folder)
}

/// Núcleo de `estado_recogida`, con la ruta del estado inyectada (pruebas incluidas).
fn estado_recogida_en(
    file: &Path,
    folder: Option<String>,
) -> Result<EstadoDeRecogida, String> {
    con_cerrojo(|| {
        let folder = folder.unwrap_or_default();
        match WatchState::load(file) {
            Ok(estado) => {
                let st = estado.unwrap_or_default();
                let decidido = st.activo().is_some();
                Ok(EstadoDeRecogida {
                    activo: st.recoge(),
                    decidido,
                    referencia_vigente: !folder.is_empty() && st.referencia_vigente_para(&folder),
                    suspendida: None,
                    detalle: None,
                    corrupto: None,
                })
            }
            Err(e) => Ok(suspendido(&e)),
        }
    })
}

/// Inicializa la recogida la **primera** vez que se sabe algo de ella.
///
/// Separa semánticamente dos cosas que antes iban mezcladas en `configurar_recogida`:
///
/// - **Inicialización / migración**: decidir la preferencia cuando Rust aún no tiene
///   ninguna, aplicando —solo entonces— la heredada de `localStorage`.
/// - **Cambio explícito**: el usuario enciende o apaga el interruptor
///   (`configurar_recogida`), que manda sobre lo heredado.
///
/// Reglas de la preferencia (`heredada`: `None` = no había clave):
///
/// | Decisión persistida | Clave heredada | Resultado |
/// |---|---|---|
/// | ninguna | ausente | **activo** (por defecto) |
/// | ninguna | `'1'` | activo |
/// | ninguna | `'0'` | inactivo |
/// | existe | cualquiera | **prevalece Rust** |
///
/// Cuando el resultado es activo y la carpeta tiene referencia vigente, **no se siembra**:
/// volver a sembrar aquí perdería las grabaciones hechas con la app cerrada mientras la
/// recogida estaba activa. Si no hay referencia vigente (instalación nueva, carpeta nueva)
/// se establece, si la enumeración es completa.
///
/// Un estado corrupto o ilegible **no** se sobrescribe: se devuelve `suspendida` y el
/// frontend conserva la clave heredada, porque una respuesta suspendida **no** acredita que
/// la decisión quedara persistida.
#[tauri::command]
pub fn inicializar_recogida(
    folder: Option<String>,
    heredada: Option<bool>,
) -> Result<EstadoDeRecogida, String> {
    inicializar_recogida_en(&state_path(), folder, heredada)
}

/// Núcleo de `inicializar_recogida`, con la ruta del estado inyectada.
fn inicializar_recogida_en(
    file: &Path,
    folder: Option<String>,
    heredada: Option<bool>,
) -> Result<EstadoDeRecogida, String> {
    let folder = folder.unwrap_or_default();
    con_cerrojo(|| {
        let mut st = match WatchState::load(file) {
            Ok(e) => e.unwrap_or_default(),
            Err(e) => return Ok(suspendido(&e)),
        };

        // Ya hay decisión: no se toca. La primera inicialización no la pisa.
        if st.activo().is_none() {
            st.fijar_activo(heredada.unwrap_or(true));
        }

        if st.recoge() && !folder.trim().is_empty() && !st.referencia_vigente_para(&folder) {
            let (encontradas, completa) = scan_folder_detallado(Path::new(&folder))?;
            if !completa {
                return Err(ENUMERACION_INCOMPLETA.to_string());
            }
            st.establecer_referencia(
                &folder,
                encontradas.into_iter().map(|l| ruta_normalizada(&l.path)),
            );
        }

        st.save(file)?;
        Ok(estado_de(&st, &folder))
    })
}

/// Enciende o apaga la recogida: decisión **explícita** del usuario.
///
/// Activar establece referencia si la carpeta no tiene una vigente (transición
/// `false → true`, primer uso o cambio de carpeta) y **no** la toca si ya era válida
/// (reinicio con la recogida activa no resiembra). Las marcas se **acumulan** siempre: no se
/// borra ninguna ruta conocida.
///
/// Sin carpeta válida la desactivación **sí** se persiste: apagar no necesita enumerar nada.
#[tauri::command]
pub fn configurar_recogida(folder: String, activo: bool) -> Result<EstadoDeRecogida, String> {
    configurar_recogida_en(&state_path(), &folder, activo)
}

/// Núcleo de `configurar_recogida`, con la ruta del estado inyectada.
fn configurar_recogida_en(
    file: &Path,
    folder: &str,
    activo: bool,
) -> Result<EstadoDeRecogida, String> {
    con_cerrojo(|| {
        let mut st = match WatchState::load(file) {
            Ok(e) => e.unwrap_or_default(),
            Err(e) => return Ok(suspendido(&e)),
        };

        // `false → true` explícito: es una reactivación, no un reinicio. Distinguirlas es lo
        // que permite cumplir las dos reglas a la vez, que si no se contradicen:
        //
        // - **Reactivar** (`estaba_apagada`): se marca lo cerrado durante el periodo apagado
        //   para **excluirlo**; el usuario no lo estaba recogiendo.
        // - **Reiniciar con la recogida activa** (no estaba apagada, referencia vigente): no
        //   se toca la referencia, o se perderían las grabaciones hechas con la app cerrada.
        let estaba_apagada = st.activo() == Some(false);

        if !activo {
            st.fijar_activo(false);
            st.save(file)?;
            return Ok(estado_de(&st, folder));
        }

        if folder.trim().is_empty() {
            // Se guarda la intención aunque no haya carpeta; sin referencia no se sondea.
            st.fijar_activo(true);
            st.save(file)?;
            return Ok(estado_de(&st, folder));
        }

        // Se siembra si no hay referencia de esta carpeta (primera vez, cambio de carpeta) o
        // si es una reactivación explícita. Nunca se borran marcas: `establecer_referencia`
        // acumula.
        if estaba_apagada || !st.referencia_vigente_para(folder) {
            let (encontradas, completa) = scan_folder_detallado(Path::new(folder))?;
            if !completa {
                return Err(ENUMERACION_INCOMPLETA.to_string());
            }
            st.establecer_referencia(
                folder,
                encontradas.into_iter().map(|l| ruta_normalizada(&l.path)),
            );
        }
        st.fijar_activo(true);
        st.save(file)?;
        Ok(estado_de(&st, folder))
    })
}

/// Mensaje único para una enumeración incompleta. Está en una constante para que las
/// pruebas y los avisos no dependan de copiar el texto a mano.
const ENUMERACION_INCOMPLETA: &str =
    "No se pudo leer la carpeta de grabaciones entera: la recogida automática no se ha \
     activado para no importar de golpe lo que no se pudo enumerar. Vuelve a intentarlo.";

/// Estado suspendido por un registro que no se puede usar. No escribe nada.
///
/// [T5] El texto de usuario (`suspendida`) y el detalle técnico (`detalle`) viajan en campos
/// separados, y `corrupto` deja que el frontend distinga «se leyó y no es válido» de «no se
/// pudo leer» sin inspeccionar el texto del error.
fn suspendido(e: &ErrorDeEstado) -> EstadoDeRecogida {
    EstadoDeRecogida {
        activo: false,
        decidido: false,
        referencia_vigente: false,
        suspendida: Some(e.mensaje()),
        detalle: Some(e.detalle()),
        corrupto: Some(e.es_corrupto()),
    }
}

/// Traduce el estado persistido a lo que ve el frontend para `folder`.
fn estado_de(st: &WatchState, folder: &str) -> EstadoDeRecogida {
    EstadoDeRecogida {
        activo: st.recoge(),
        decidido: st.activo().is_some(),
        referencia_vigente: !folder.trim().is_empty() && st.referencia_vigente_para(folder),
        suspendida: None,
        detalle: None,
        corrupto: None,
    }
}

/// Grabaciones cerradas que hay en la carpeta y que Thoriapp **todavía no conoce**.
///
/// Devuelve solo las nuevas para que el frontend no vuelva a analizar (ni a duplicar en
/// el historial) lo que ya procesó. No marca nada como visto: eso lo hace
/// `mark_logs_processed` cuando el resultado es terminal. Así, si el análisis falla, la
/// grabación se reintenta en un sondeo posterior en vez de perderse.
///
/// Si el estado no se puede leer, **no** se devuelve la carpeta entera: se suspende con un
/// error explícito. Devolver todo convertiría un fichero roto en una importación masiva.
#[tauri::command]
pub fn scan_new_mangohud_logs(folder: String) -> Result<Vec<FinishedLog>, String> {
    scan_new_mangohud_logs_en(&state_path(), &folder)
}

/// Núcleo de `scan_new_mangohud_logs`, con la ruta del estado inyectada.
///
/// **Rust es la autoridad del sondeo**, no el frontend: solo devuelve candidatas si hay una
/// decisión persistida de recoger, la recogida está encendida, existe referencia y esa
/// referencia **es de esta carpeta**. En cualquier otro caso devuelve una lista vacía.
///
/// Un estado ausente **no** es permiso: antes se hacía `unwrap_or_default()` y la primera
/// pasada devolvía la carpeta entera. Tampoco se sondea sobre un estado corrupto: se falla
/// con el motivo, porque «no se pudo leer» no puede significar «todo es nuevo».
///
/// La consulta manual de grabaciones no pasa por aquí: es `list_mangohud_logs`.
fn scan_new_mangohud_logs_en(file: &Path, folder: &str) -> Result<Vec<FinishedLog>, String> {
    con_cerrojo(|| {
        let st = match WatchState::load(file) {
            Ok(Some(st)) => st,
            Ok(None) => return Ok(Vec::new()),
            Err(e) => return Err(e.mensaje_con_detalle()),
        };
        if !st.recoge() || !st.referencia_vigente_para(folder) {
            return Ok(Vec::new());
        }
        let all = scan_folder(Path::new(folder))?;
        let nuevas: Vec<FinishedLog> = all
            .into_iter()
            .filter(|l| !st.contains(&ruta_normalizada(&l.path)))
            .collect();
        Ok(nuevas)
    })
}

/// Todas las grabaciones cerradas de la carpeta, sin filtrar por lo ya procesado.
///
/// Se usa al elegir carpeta y para el botón de "revisar ahora": el usuario quiere ver lo
/// que hay, no solo lo nuevo.
#[tauri::command]
pub fn list_mangohud_logs(folder: String) -> Result<Vec<FinishedLog>, String> {
    scan_folder(Path::new(&folder))
}

/// Marca rutas como conocidas. Se llama **después** de un desenlace terminal.
///
/// También la usa la recogida manual: si el usuario guarda un CSV a mano, su ruta queda
/// marcada para que no reaparezca sola después de borrarla del historial.
///
/// Un estado ilegible o corrupto **no se sobrescribe**: marcar sobre un fichero roto lo
/// convertiría en un registro nuevo y perdería el anterior.
#[tauri::command]
pub fn mark_logs_processed(paths: Vec<String>) -> Result<(), String> {
    mark_logs_processed_en(&state_path(), paths)
}

/// Núcleo de `mark_logs_processed`, con la ruta del estado inyectada.
fn mark_logs_processed_en(file: &Path, paths: Vec<String>) -> Result<(), String> {
    con_cerrojo(|| {
        let mut st = WatchState::load(file)
            .map_err(|e| e.mensaje_con_detalle())?
            .unwrap_or_default();
        for p in paths {
            st.mark(&ruta_normalizada(&p));
        }
        st.save(file)
    })
}

/// Cuántas rutas hay apuntadas como conocidas (para diagnóstico y tests).
#[tauri::command]
pub fn processed_logs_count() -> Result<usize, String> {
    processed_logs_count_en(&state_path())
}

/// Núcleo de `processed_logs_count`, con la ruta del estado inyectada.
fn processed_logs_count_en(file: &Path) -> Result<usize, String> {
    con_cerrojo(|| {
        let st = WatchState::load(file)
            .map_err(|e| e.mensaje_con_detalle())?
            .unwrap_or_default();
        Ok(st.len())
    })
}

#[cfg(test)]
mod pruebas_recogida {
    //! Pruebas de la capa que decide **cuándo** se recoge.
    //!
    //! Todas inyectan la ruta del estado y la carpeta de logs: no tocan `~/.config`, no usan
    //! variables de entorno globales y por tanto no pueden contaminarse entre ellas ni con
    //! el resto de la suite.

    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    fn dir_unico(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("thoriapp-recogida-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Crea una grabación cerrada (datos + summary) en `dir`.
    fn grabacion(dir: &Path, programa: &str, ts: &str) -> String {
        for sufijo in ["", "_summary"] {
            let nombre = format!("{}_{}{}.csv", programa, ts, sufijo);
            let mut f = fs::File::create(dir.join(&nombre)).unwrap();
            f.write_all(b"fps,frametime\n").unwrap();
        }
        dir.join(format!("{}_{}.csv", programa, ts))
            .to_string_lossy()
            .to_string()
    }

    struct Entorno {
        raiz: PathBuf,
        logs: PathBuf,
        estado: PathBuf,
    }

    impl Entorno {
        fn nuevo(tag: &str) -> Self {
            let raiz = dir_unico(tag);
            let logs = raiz.join("logs");
            fs::create_dir_all(&logs).unwrap();
            let estado = raiz.join("watch_state.json");
            Entorno { raiz, logs, estado }
        }
        fn carpeta(&self) -> String {
            self.logs.to_string_lossy().to_string()
        }
        fn estado_de(&self) -> WatchState {
            WatchState::load(&self.estado).unwrap().unwrap_or_default()
        }
    }

    impl Drop for Entorno {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.raiz);
        }
    }

    // ===================== A1/A2: inicialización y migración =====================

    #[test]
    fn instalacion_nueva_sin_preferencia_queda_activa_y_sembrada() {
        let e = Entorno::nuevo("nueva");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");

        // Sin decisión persistida y sin clave heredada.
        let est = inicializar_recogida_en(&e.estado, Some(e.carpeta()), None).unwrap();
        assert!(est.activo, "activada por defecto");
        assert!(est.decidido);
        assert!(est.referencia_vigente);
        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().is_empty());
    }

    #[test]
    fn la_migracion_respeta_las_tres_preferencias_anteriores() {
        for (heredada, esperado) in [(None, true), (Some(true), true), (Some(false), false)] {
            let e = Entorno::nuevo(&format!("migra-{:?}", heredada));
            let est = inicializar_recogida_en(&e.estado, Some(e.carpeta()), heredada).unwrap();
            assert_eq!(est.activo, esperado, "heredada {:?}", heredada);
            assert!(est.decidido);
        }
    }

    #[test]
    fn la_decision_de_rust_prevalece_sobre_la_heredada() {
        let e = Entorno::nuevo("prevalece");
        // El usuario apagó explícitamente; luego reaparece una clave heredada activada.
        configurar_recogida_en(&e.estado, &e.carpeta(), false).unwrap();
        let est = inicializar_recogida_en(&e.estado, Some(e.carpeta()), Some(true)).unwrap();
        assert!(!est.activo, "lo decidido en Rust manda");
    }

    #[test]
    fn inicializar_con_referencia_vigente_no_resiembra() {
        // Clave: lo grabado con la app cerrada no puede perderse al volver a inicializar.
        let e = Entorno::nuevo("no-resiembra");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        inicializar_recogida_en(&e.estado, Some(e.carpeta()), Some(true)).unwrap();

        // Con la app cerrada se grabaron dos más.
        grabacion(&e.logs, "Juego", "2026-11-02_10-00-00");
        grabacion(&e.logs, "Juego", "2026-11-03_10-00-00");

        inicializar_recogida_en(&e.estado, Some(e.carpeta()), Some(true)).unwrap();
        let nuevas = scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap();
        assert_eq!(nuevas.len(), 2, "no se resembró y se recogen las del cierre");
    }

    #[test]
    fn la_desactivacion_heredada_se_persiste_sin_carpeta_valida() {
        let e = Entorno::nuevo("sin-carpeta");
        // Sin carpeta, apagar debe quedar guardado igualmente.
        let est = inicializar_recogida_en(&e.estado, None, Some(false)).unwrap();
        assert!(!est.activo);
        assert!(est.decidido);
        assert!(!est.referencia_vigente);
        assert_eq!(e.estado_de().activo(), Some(false));
    }

    // ===================== A3: reactivación y conservación de marcas =====================

    #[test]
    fn reactivar_excluye_las_grabaciones_del_periodo_apagado() {
        let e = Entorno::nuevo("periodo-apagado");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();

        configurar_recogida_en(&e.estado, &e.carpeta(), false).unwrap();
        // Grabadas mientras la recogida estaba apagada: no se recogen al reactivar.
        grabacion(&e.logs, "Juego", "2026-11-02_10-00-00");
        grabacion(&e.logs, "Juego", "2026-11-03_10-00-00");

        let est = configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();
        assert!(est.activo);
        let nuevas = scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap();
        assert!(nuevas.is_empty(), "el periodo apagado queda excluido");

        // Pero lo grabado **después** de reactivar sí entra.
        grabacion(&e.logs, "Juego", "2026-11-04_10-00-00");
        assert_eq!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().len(), 1);
    }

    #[test]
    fn cambiar_de_carpeta_conserva_las_marcas_anteriores() {
        let e = Entorno::nuevo("conserva");
        let otra = e.raiz.join("otra");
        fs::create_dir_all(&otra).unwrap();
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        grabacion(&otra, "Otro", "2026-11-01_10-00-00");
        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();

        let marca_vieja = ruta_normalizada(&e.logs.join("Juego_2026-11-01_10-00-00.csv").to_string_lossy());
        assert!(e.estado_de().contains(&marca_vieja));

        let otra_s = otra.to_string_lossy().to_string();
        configurar_recogida_en(&e.estado, &otra_s, true).unwrap();

        let st = e.estado_de();
        assert!(st.contains(&marca_vieja), "no se borran marcas anteriores");
        assert!(st.referencia_vigente_para(&otra_s), "la referencia es la nueva");
        assert!(scan_new_mangohud_logs_en(&e.estado, &otra_s).unwrap().is_empty());
    }

    #[test]
    fn un_archivo_conocido_ausente_y_reaparecido_no_se_reanaliza() {
        let e = Entorno::nuevo("reaparece");
        let ruta = grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();
        let marca = ruta_normalizada(&ruta);

        let otra = e.raiz.join("otra");
        fs::create_dir_all(&otra).unwrap();
        let otra_s = otra.to_string_lossy().to_string();

        // Se cambia de carpeta mientras el archivo antiguo ya no está en disco.
        fs::remove_file(&ruta).unwrap();
        fs::remove_file(&format!("{}{}", ruta.trim_end_matches(".csv"), "_summary.csv")).ok();
        configurar_recogida_en(&e.estado, &otra_s, true).unwrap();
        assert!(e.estado_de().contains(&marca), "la marca sobrevive a la ausencia");

        // Reaparece (mismo nombre): sigue constando como conocida.
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        assert!(e.estado_de().contains(&marca));
        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().len() <= 1);
    }

    // ===================== A9: Rust es la autoridad del sondeo =====================

    #[test]
    fn sin_decision_persistida_no_hay_candidatos() {
        let e = Entorno::nuevo("sin-decision");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        // Estado inexistente: antes `unwrap_or_default()` devolvía la carpeta entera.
        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().is_empty());

        // Estado existente pero sin preferencia decidida.
        fs::write(&e.estado, r#"{"seen":[]}"#).unwrap();
        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().is_empty());
    }

    #[test]
    fn con_la_recogida_apagada_no_hay_candidatos() {
        let e = Entorno::nuevo("apagada");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();
        configurar_recogida_en(&e.estado, &e.carpeta(), false).unwrap();
        grabacion(&e.logs, "Juego", "2026-11-02_10-00-00");

        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().is_empty());
    }

    #[test]
    fn con_referencia_de_otra_carpeta_no_hay_candidatos() {
        let e = Entorno::nuevo("otra-ref");
        let otra = e.raiz.join("otra");
        fs::create_dir_all(&otra).unwrap();
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();
        grabacion(&otra, "Otro", "2026-11-01_10-00-00");

        // La referencia es de `logs`; `otra` no tiene referencia y no se sondea.
        assert!(scan_new_mangohud_logs_en(&e.estado, &otra.to_string_lossy())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn list_mangohud_logs_sigue_siendo_independiente() {
        // La consulta manual no depende de la preferencia: debe seguir viendo la carpeta.
        let e = Entorno::nuevo("listar");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        assert_eq!(scan_folder(&e.logs).unwrap().len(), 1);
    }

    // ===================== A7/A9: marcas de guardados confirmados =====================

    #[test]
    fn una_marca_se_persiste_aunque_la_recogida_este_apagada() {
        let e = Entorno::nuevo("marca-apagada");
        let ruta = grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        configurar_recogida_en(&e.estado, &e.carpeta(), false).unwrap();

        mark_logs_processed_en(&e.estado, vec![ruta.clone()]).unwrap();
        assert!(e.estado_de().contains(&ruta_normalizada(&ruta)));
        assert_eq!(e.estado_de().activo(), Some(false), "no resucita la preferencia");
    }

    // ===================== A10/A11: estados y enumeración =====================

    #[test]
    fn un_estado_corrupto_suspende_y_no_se_sobrescribe() {
        let e = Entorno::nuevo("corrupto");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        fs::write(&e.estado, "{ roto").unwrap();

        let est = estado_recogida_en(&e.estado, Some(e.carpeta())).unwrap();
        assert!(!est.activo);
        assert!(est.suspendida.is_some(), "se informa del motivo");
        // [T5] El motivo de usuario y el detalle técnico van separados, y Rust clasifica la
        // causa: el frontend no tiene que adivinarla leyendo el texto.
        assert_eq!(est.corrupto, Some(true), "se leyó y no vale");
        assert!(est.detalle.is_some(), "el detalle técnico viaja aparte");
        let mensaje = est.suspendida.clone().unwrap();
        let detalle = est.detalle.clone().unwrap();
        assert_ne!(mensaje, detalle, "no son el mismo texto");
        assert!(!mensaje.contains(&detalle), "el detalle no se cuela en la frase");

        // Ni inicializar, ni configurar, ni escanear, ni marcar lo sobrescriben.
        assert!(inicializar_recogida_en(&e.estado, Some(e.carpeta()), Some(true))
            .unwrap()
            .suspendida
            .is_some());
        assert!(configurar_recogida_en(&e.estado, &e.carpeta(), true)
            .unwrap()
            .suspendida
            .is_some());
        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).is_err());
        assert!(mark_logs_processed_en(&e.estado, vec!["/x.csv".into()]).is_err());
        assert_eq!(fs::read_to_string(&e.estado).unwrap(), "{ roto");
    }

    #[test]
    fn un_estado_legible_no_lleva_detalle_ni_causa() {
        // [T5] Los campos nuevos distinguen «no hay suspensión» de «hay suspensión con causa»:
        // un `None` en los tres, no una cadena vacía que se pudiera pintar como aviso.
        let e = Entorno::nuevo("legible");
        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();
        let est = estado_recogida_en(&e.estado, Some(e.carpeta())).unwrap();
        assert!(est.suspendida.is_none());
        assert!(est.detalle.is_none());
        assert!(est.corrupto.is_none());
    }

    #[test]
    fn un_objeto_ajeno_no_se_acepta_como_estado_valido() {
        // Sin `seen` no es un estado de Thoriapp: aceptarlo como vacío autorizaría una
        // reimportación masiva.
        let e = Entorno::nuevo("ajeno");
        fs::write(&e.estado, r#"{"otra_cosa":1}"#).unwrap();
        assert!(matches!(
            WatchState::load(&e.estado),
            Err(ErrorDeEstado::Corrupto(_))
        ));

        // El formato anterior (`seen` solo) **sí** se acepta: compatibilidad obligatoria.
        let e2 = Entorno::nuevo("formato-antiguo");
        fs::write(&e2.estado, r#"{"seen":["/a.csv"]}"#).unwrap();
        let st = WatchState::load(&e2.estado).unwrap().unwrap();
        assert!(st.contains("/a.csv"));
        assert_eq!(st.activo(), None, "sin preferencia: nunca decidida");
    }

    #[test]
    fn una_enumeracion_incompleta_no_persiste_referencia() {
        let e = Entorno::nuevo("incompleta");
        grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        // Un nombre que no es UTF-8 válido invalida la enumeración como referencia.
        let nombre_malo = {
            use std::os::unix::ffi::OsStrExt;
            std::ffi::OsStr::from_bytes(b"Juego_\xff\xfe_2026-11-02_10-00-00.csv")
        };
        fs::File::create(e.logs.join(nombre_malo)).unwrap();

        let r = configurar_recogida_en(&e.estado, &e.carpeta(), true);
        assert!(r.is_err(), "no se activa con enumeración incompleta");
        // No quedó referencia: el estado no llegó a escribir carpeta.
        let guardado = WatchState::load(&e.estado).unwrap();
        let sin_referencia = guardado
            .map(|st| !st.referencia_vigente_para(&e.carpeta()))
            .unwrap_or(true);
        assert!(sin_referencia, "no quedó referencia");
    }

    #[test]
    fn nombres_unicode_ajenos_al_formato_no_provocan_panic() {
        // Antes se partía por índices de bytes: un programa multibyte en la posición del
        // corte entraba en pánico.
        for nombre in [
            "Juegoñ_2026-11-01_10-00-00",
            "日本語のゲーム_2026-11-01_10-00-00",
            "🎮_2026-11-01_10-00-00",
            "Juego_2026-11-01_10-00-00",
        ] {
            let r = std::panic::catch_unwind(|| split_stem(nombre));
            assert!(r.is_ok(), "pánico con {:?}", nombre);
            let (programa, ts) = r.unwrap().expect("debería reconocer la fecha");
            assert_eq!(ts, "2026-11-01_10-00-00");
            assert!(!programa.is_empty());
        }
        // Y lo que no es una grabación devuelve None sin pánico.
        assert!(split_stem("notas_importantes_aqui").is_none());
    }

    #[test]
    fn la_desactivacion_explicita_sobrevive_a_reiniciar() {
        let e = Entorno::nuevo("persiste");
        configurar_recogida_en(&e.estado, &e.carpeta(), false).unwrap();
        let est = estado_recogida_en(&e.estado, Some(e.carpeta())).unwrap();
        assert!(!est.activo);
        assert!(est.decidido);
        assert_eq!(e.estado_de().activo(), Some(false));
    }

    // ===================== Concurrencia y normalización =====================

    #[test]
    fn las_marcas_concurrentes_no_se_pierden() {
        let e = Entorno::nuevo("concurrente");
        let estado = e.estado.clone();
        let hilos: Vec<_> = (0..8)
            .map(|i| {
                let estado = estado.clone();
                std::thread::spawn(move || {
                    mark_logs_processed_en(&estado, vec![format!("/log-{}.csv", i)]).unwrap();
                })
            })
            .collect();
        for h in hilos {
            h.join().unwrap();
        }
        let st = e.estado_de();
        for i in 0..8 {
            assert!(st.contains(&format!("/log-{}.csv", i)), "se perdió /log-{}.csv", i);
        }
    }

    #[test]
    fn marcar_normaliza_igual_que_el_historial() {
        let e = Entorno::nuevo("alias");
        let ruta = grabacion(&e.logs, "Juego", "2026-11-01_10-00-00");
        let alias = format!(
            "/{}/./{}.csv",
            e.logs.to_string_lossy().trim_start_matches('/'),
            "Juego_2026-11-01_10-00-00"
        );
        mark_logs_processed_en(&e.estado, vec![alias]).unwrap();

        configurar_recogida_en(&e.estado, &e.carpeta(), true).unwrap();
        assert!(scan_new_mangohud_logs_en(&e.estado, &e.carpeta()).unwrap().is_empty());
        assert!(e.estado_de().contains(&ruta_normalizada(&ruta)));
    }

    #[test]
    fn una_carpeta_que_no_existe_no_activa_la_recogida() {
        let e = Entorno::nuevo("inexistente");
        let fantasma = e.raiz.join("no-existe");
        let r = configurar_recogida_en(&e.estado, &fantasma.to_string_lossy(), true);
        assert!(r.is_err(), "sin poder enumerar no se activa");
        assert!(!e.estado_de().recoge());
    }
}
