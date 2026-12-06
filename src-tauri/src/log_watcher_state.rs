//! Estado del vigilante: qué grabaciones ya se conocen y si hay que recogerlas.
//!
//! Esto es lo único que necesita recordar la app entre sondeos. Se guarda en disco para
//! que reiniciar Thoriapp no vuelva a analizar (ni a duplicar en el historial) todas las
//! grabaciones de la carpeta, y para que la preferencia de recogida sobreviva al cierre.
//!
//! # Qué distingue este estado (C.1.D.1.C)
//!
//! - **Ya conocido** (`seen`): la ruta ya se procesó o ya existía al establecer la
//!   referencia. No se vuelve a ofrecer como nueva.
//! - **Preferencia** (`activo`): `None` = nunca se decidió; `Some(false)` = el usuario la
//!   apagó explícitamente. La diferencia importa: activada por defecto, pero una
//!   desactivación explícita se respeta.
//! - **Carpeta de referencia** (`carpeta`): para qué carpeta vale `seen`. Cambiar de carpeta
//!   exige una referencia nueva; las marcas de otra carpeta no describen esta.
//!
//! # Limitaciones declaradas (no resueltas)
//!
//! - **Identidad por ruta, no por contenido.** No se guardan hashes. Si MangoHud reutiliza
//!   exactamente una ruta ya desconocida (mismo nombre de fichero), la grabación nueva no se
//!   recoge sola: la ruta ya consta. Es el precio de no leer el contenido de cada CSV.
//! - **El registro crece sin límite.** Antes se recordaban 500 rutas y se olvidaban las más
//!   viejas; al olvidarlas, una grabación borrada o expulsada del historial volvía a
//!   recogerse sola. Ahora no se olvida ninguna, a costa de un fichero que crece con el uso
//!   (unas decenas de bytes por ruta).
//! - **No hay transacción conjunta** entre el historial (`benchmarks.json`) y este fichero.
//!   El guardado del benchmark puede confirmarse y la marca perderse; el sistema se
//!   recupera porque el siguiente sondeo obtiene `Duplicada` y entonces sí marca.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::benchmarks::escribir_atomico;

/// Por qué no se pudo leer el estado.
///
/// La distinción es obligatoria: «no existe» es un estado legítimo (primer arranque) y se
/// trata como estado vacío; «está roto» o «no se pudo leer» **no** pueden convertirse en
/// estado vacío, porque el siguiente guardado sobrescribiría lo que hay en disco.
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorDeEstado {
    /// El fichero existe y no se puede leer (permisos, E/S, enlace roto).
    Ilegible(String),
    /// El fichero existe y se leyó, pero no es el JSON esperado.
    Corrupto(String),
}

impl ErrorDeEstado {
    /// Situación, en lenguaje del usuario: qué ha pasado y qué **no** ha pasado.
    ///
    /// [T5] El texto de usuario y el detalle técnico van **separados**. Antes el error de
    /// E/S se interpolaba dentro de la misma frase que la explicación, así que un mensaje
    /// como «No se pudo leer el registro de grabaciones (No such file or directory (os
    /// error 2)). La recogida automática queda suspendida…» mezclaba en un solo párrafo lo
    /// que el usuario necesita entender y el código de sistema que solo sirve para
    /// diagnosticar.
    ///
    /// Aquí solo hay frase; el detalle va en [`ErrorDeEstado::detalle`]. Se mantiene
    /// además **distinción de causa**: corrupto (se leyó y no es el JSON esperado) no es
    /// lo mismo que ilegible (no se pudo leer).
    pub fn mensaje(&self) -> String {
        match self {
            ErrorDeEstado::Ilegible(_) => "No se pudo leer el registro de grabaciones. \
                 La recogida automática queda suspendida para no sobrescribirlo; \
                 tus grabaciones guardadas no se tocan. Revisa los permisos del archivo \
                 o vuelve a intentarlo."
                .to_string(),
            ErrorDeEstado::Corrupto(_) => "El registro de grabaciones está dañado: se pudo \
                 leer, pero su contenido no es el que Thoriapp espera. La recogida \
                 automática queda suspendida para no sobrescribirlo; tus grabaciones \
                 guardadas no se tocan."
                .to_string(),
        }
    }

    /// Detalle técnico de la causa, para diagnóstico.
    ///
    /// **No** es el texto para el usuario: es el error del sistema o del lector de JSON,
    /// que se enseña en un segundo plano plegable. Se conserva íntegro porque es lo único
    /// que permite distinguir un permiso denegado de un enlace roto o de un JSON truncado.
    pub fn detalle(&self) -> String {
        match self {
            ErrorDeEstado::Ilegible(e) | ErrorDeEstado::Corrupto(e) => e.clone(),
        }
    }

    /// Mensaje para los comandos que **solo** pueden devolver un `String`.
    ///
    /// [F1] Varios comandos del vigilante (`scan_new_mangohud_logs`,
    /// `mark_logs_processed`, `processed_logs_count`) devolvían `e.mensaje()` y perdían el
    /// detalle técnico: el error de E/S o de JSON desaparecía, y con él la única pista para
    /// saber *por qué* el registro no se pudo leer. La firma de esos comandos no cambia (no
    /// se amplía el IPC); lo que cambia es que el `String` que ya devolvían lleva también el
    /// detalle, en una línea aparte y rotulado, para que no se confunda con la explicación.
    ///
    /// Sigue siendo **una sola cadena**: el texto de usuario va primero y el detalle después.
    /// La separación en campos (`mensaje`/`detalle`/`corrupto`) es la de [`EstadoDeRecogida`],
    /// que es donde la interfaz puede presentarlos por separado.
    pub fn mensaje_con_detalle(&self) -> String {
        let detalle = self.detalle();
        if detalle.trim().is_empty() {
            return self.mensaje();
        }
        format!("{} Detalle técnico: {}", self.mensaje(), detalle)
    }

    /// ¿El registro se leyó y su contenido no es válido?
    ///
    /// Distinguir esto de «no se pudo leer» es obligatorio: un archivo ilegible puede estar
    /// intacto (un problema de permisos) y uno corrupto no.
    pub fn es_corrupto(&self) -> bool {
        matches!(self, ErrorDeEstado::Corrupto(_))
    }
}

/// Estado persistido del vigilante.
///
/// # Compatibilidad con el formato anterior (obligatoria)
///
/// El formato anterior solo tenía `seen`. `activo` y `carpeta` son posteriores, así que
/// **deben** ser opcionales con `#[serde(default)]`. `seen` **no**: un objeto ajeno que no
/// traiga `seen` no es un estado de Thoriapp, y aceptarlo como válido lo convertiría en «no
/// se ha visto nada» —es decir, autorizaría una reimportación masiva—. Por eso está marcado
/// `#[serde(default)]` a nivel de struct pero `seen` se declara obligatorio mediante
/// `deserialize_with` (ver `seen_obligatorio`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WatchState {
    /// Rutas ya conocidas (ya procesadas o ya presentes al establecer la referencia).
    ///
    /// Se conservan todas: no hay tope ni expulsión. Ver la nota sobre crecimiento en el
    /// comentario del módulo.
    ///
    /// Se **acumulan** entre referencias: cambiar de carpeta añade marcas, no las borra.
    ///
    /// **Sin `#[serde(default)]`**: es el campo que distingue un estado real de un JSON
    /// cualquiera. Aceptarlo ausente lo leería como «no se ha visto nada» —es decir,
    /// autorizaría una reimportación masiva—. Un objeto ajeno (`{"otra": 1}`) falla aquí y
    /// se trata como corrupto.
    seen: Vec<String>,
    /// Preferencia de recogida automática. `None` = nunca se decidió.
    ///
    /// Opcional para leer el formato anterior, que no lo tenía.
    #[serde(default)]
    activo: Option<bool>,
    /// Carpeta a la que se refiere la referencia vigente. `None` = todavía no hay, así que
    /// la primera inicialización debe establecerla antes de recoger nada.
    ///
    /// Opcional para leer el formato anterior, que no lo tenía.
    #[serde(default)]
    carpeta: Option<String>,
}

impl WatchState {
    /// Carga el estado desde disco, distinguiendo los cuatro casos.
    ///
    /// `Ok(None)` = el fichero no existe (primer arranque de una instalación nueva).
    /// `Err(_)` = existe pero no se puede usar tal cual, y **no debe sobrescribirse**.
    pub fn load(path: &Path) -> Result<Option<Self>, ErrorDeEstado> {
        let contenido = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(ErrorDeEstado::Ilegible(e.to_string())),
        };
        serde_json::from_str(&contenido)
            .map(Some)
            .map_err(|e| ErrorDeEstado::Corrupto(e.to_string()))
    }

    /// Escribe el estado con la escritura atómica del repositorio.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear la carpeta de estado: {}", e))?;
        }
        let content = serde_json::to_string(self)
            .map_err(|e| format!("Error al serializar el estado: {}", e))?;
        escribir_atomico(path, &content)
            .map_err(|e| format!("No se pudo guardar el registro de grabaciones: {}", e))
    }

    /// ¿Ya se conoce esta ruta?
    pub fn contains(&self, path: &str) -> bool {
        self.seen.iter().any(|p| p == path)
    }

    /// Marca una ruta como conocida. Sin tope y sin expulsión.
    pub fn mark(&mut self, path: &str) {
        if self.contains(path) {
            return;
        }
        self.seen.push(path.to_string());
    }

    /// Marca un conjunto de rutas de una vez (la referencia inicial).
    pub fn mark_all<I: IntoIterator<Item = String>>(&mut self, paths: I) {
        for p in paths {
            self.mark(&p);
        }
    }

    /// Preferencia guardada. `None` = nunca se decidió.
    pub fn activo(&self) -> Option<bool> {
        self.activo
    }

    /// ¿Hay que recoger? Solo si se decidió que sí; `None`/`Some(false)` no.
    pub fn recoge(&self) -> bool {
        self.activo == Some(true)
    }

    pub fn fijar_activo(&mut self, activo: bool) {
        self.activo = Some(activo);
    }

    pub fn fijar_carpeta(&mut self, carpeta: &str) {
        self.carpeta = Some(carpeta.to_string());
    }

    /// ¿La referencia describe esta carpeta?
    pub fn referencia_vigente_para(&self, carpeta: &str) -> bool {
        self.carpeta.as_deref() == Some(carpeta)
    }

    /// Establece una referencia nueva **sin borrar las marcas anteriores**.
    ///
    /// Sustituye a `reemplazar_rutas`, que hacía `seen.clear()` y por tanto perdía las rutas
    /// de la carpeta anterior: al volver a ella, sus grabaciones antiguas se recogían como
    /// nuevas. Aquí se **acumula**: las marcas viejas siguen valiendo para sus rutas, aunque
    /// sus ficheros no estén presentes ahora, y `carpeta` pasa a describir la nueva.
    pub fn establecer_referencia<I: IntoIterator<Item = String>>(&mut self, carpeta: &str, paths: I) {
        self.mark_all(paths);
        self.fijar_carpeta(carpeta);
    }

    pub fn len(&self) -> usize {
        self.seen.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }
}

/// Ruta del fichero de estado dentro del directorio de configuración de la app.
pub fn state_file(config_dir: &Path) -> PathBuf {
    config_dir.join("watch_state.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Carpeta temporal propia de esta prueba. Se borra al empezar y al acabar.
    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("thoriapp-ws-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn recordar_y_preguntar() {
        let mut st = WatchState::default();
        assert!(!st.contains("/a.csv"));
        assert!(st.is_empty());
        st.mark("/a.csv");
        assert!(st.contains("/a.csv"));
        assert_eq!(st.len(), 1);
    }

    #[test]
    fn marcar_dos_veces_no_duplica() {
        let mut st = WatchState::default();
        st.mark("/a.csv");
        st.mark("/a.csv");
        assert_eq!(st.len(), 1);
    }

    #[test]
    fn conserva_mas_de_500_rutas() {
        // Antes había un tope de 500 con expulsión de las más viejas: al olvidarlas, una
        // grabación borrada del historial volvía a recogerse sola.
        let mut st = WatchState::default();
        for i in 0..1200 {
            st.mark(&format!("/log-{}.csv", i));
        }
        assert_eq!(st.len(), 1200);
        assert!(st.contains("/log-0.csv"), "la primera no se olvida");
        assert!(st.contains("/log-1199.csv"));
    }

    #[test]
    fn sobrevive_a_guardar_y_cargar() {
        let dir = temp_dir("persist");
        let file = dir.join("watch_state.json");
        let mut st = WatchState::default();
        st.mark("/uno.csv");
        st.mark("/dos.csv");
        st.fijar_activo(true);
        st.fijar_carpeta("/logs");
        st.save(&file).unwrap();

        let leido = WatchState::load(&file).unwrap().unwrap();
        assert!(leido.contains("/uno.csv"));
        assert!(leido.contains("/dos.csv"));
        assert_eq!(leido.len(), 2);
        assert_eq!(leido.activo(), Some(true));
        assert!(leido.referencia_vigente_para("/logs"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn un_fichero_corrupto_se_distingue_y_no_se_traga() {
        // El comportamiento anterior lo trataba como vacío y lo sobrescribía en el
        // siguiente guardado. Ahora es un error explícito: quien llama decide.
        let dir = temp_dir("corrupto");
        let file = dir.join("watch_state.json");
        std::fs::write(&file, "{ esto no es json").unwrap();
        match WatchState::load(&file) {
            Err(ErrorDeEstado::Corrupto(_)) => {}
            otro => panic!("se esperaba Corrupto, llegó {:?}", otro),
        }
        // El fichero sigue intacto: no se ha tocado.
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "{ esto no es json"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn un_fichero_que_no_existe_no_es_un_error() {
        let st = WatchState::load(Path::new("/no/existe/watch_state.json")).unwrap();
        assert!(st.is_none(), "ausente = primer arranque, no error");
    }

    #[test]
    fn un_fichero_ilegible_es_ilegible_no_corrupto() {
        // Un directorio con el nombre del fichero: existe, no se puede leer como texto.
        let dir = temp_dir("ilegible");
        let file = dir.join("watch_state.json");
        std::fs::create_dir_all(&file).unwrap();
        match WatchState::load(&file) {
            Err(ErrorDeEstado::Ilegible(_)) => {}
            otro => panic!("se esperaba Ilegible, llegó {:?}", otro),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lee_el_formato_anterior_sin_campos_nuevos() {
        // `watch_state.json` de antes de C.1.D.1.C: solo `seen`.
        let dir = temp_dir("compat");
        let file = dir.join("watch_state.json");
        std::fs::write(&file, r#"{"seen":["/viejo/a.csv","/viejo/b.csv"]}"#).unwrap();

        let st = WatchState::load(&file).unwrap().unwrap();
        assert_eq!(st.len(), 2);
        assert!(st.contains("/viejo/a.csv"));
        // Sin preferencia decidida y sin carpeta de referencia: la primera inicialización
        // tiene que sembrar aunque el estado anterior ya exista.
        assert_eq!(st.activo(), None, "nunca decidido");
        assert!(!st.referencia_vigente_para("/logs"), "sin referencia");
        assert!(!st.referencia_vigente_para("/logs"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_desactivacion_explicita_se_conserva() {
        let dir = temp_dir("pref");
        let file = dir.join("watch_state.json");
        let mut st = WatchState::default();
        st.fijar_activo(false);
        st.save(&file).unwrap();

        let leido = WatchState::load(&file).unwrap().unwrap();
        assert_eq!(leido.activo(), Some(false), "apagado explícito, no «sin decidir»");
        assert!(!leido.recoge());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sin_preferencia_no_recoge() {
        let st = WatchState::default();
        assert_eq!(st.activo(), None);
        assert!(!st.recoge(), "sin decisión no se recoge hasta sembrar");
    }

    #[test]
    fn la_referencia_es_por_carpeta() {
        let mut st = WatchState::default();
        st.fijar_carpeta("/a");
        assert!(st.referencia_vigente_para("/a"));
        assert!(!st.referencia_vigente_para("/b"));
    }

    #[test]
    fn establecer_referencia_acumula_y_no_borra_marcas() {
        // Regresión A3: `reemplazar_rutas` hacía `seen.clear()`, así que cambiar de carpeta
        // perdía las marcas de la anterior y al volver se recogía su historial otra vez.
        let mut st = WatchState::default();
        st.mark_all(vec!["/a/1.csv".to_string(), "/a/2.csv".to_string()]);

        st.establecer_referencia("/b", vec!["/b/1.csv".to_string()]);

        assert!(st.contains("/a/1.csv"), "la marca anterior se conserva");
        assert!(st.contains("/a/2.csv"), "la marca anterior se conserva");
        assert!(st.contains("/b/1.csv"));
        assert!(st.referencia_vigente_para("/b"));
        assert!(!st.referencia_vigente_para("/a"));
    }

    #[test]
    fn guardar_deja_lo_anterior_intacto_si_falla_la_carpeta() {
        // La carpeta padre es un fichero: no se puede crear. No debe perderse nada.
        let dir = temp_dir("fallo");
        let bloqueada = dir.join("no-es-carpeta");
        std::fs::write(&bloqueada, "x").unwrap();
        let file = bloqueada.join("watch_state.json");

        let mut st = WatchState::default();
        st.mark("/a.csv");
        assert!(st.save(&file).is_err());
        assert_eq!(std::fs::read_to_string(&bloqueada).unwrap(), "x");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn guardar_no_deja_temporales_sueltos() {
        let dir = temp_dir("tmp");
        let file = dir.join("watch_state.json");
        let mut st = WatchState::default();
        st.mark("/a.csv");
        st.save(&file).unwrap();
        let sobrantes: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(sobrantes.is_empty(), "quedaron temporales: {:?}", sobrantes);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ─────────────────── T5 · mensaje de usuario vs detalle técnico ───────────────────

    #[test]
    fn t5_el_mensaje_de_usuario_no_interpola_el_error_del_sistema() {
        // El defecto: el error de E/S iba dentro de la misma frase que la explicación, así
        // que el usuario leía «No se pudo leer (No such file or directory (os error 2))».
        let e = ErrorDeEstado::Ilegible("No such file or directory (os error 2)".to_string());
        let msg = e.mensaje();
        assert!(!msg.contains("os error"), "el código de sistema no va en la frase: {msg}");
        assert!(!msg.contains("No such file"), "el error crudo no va en la frase: {msg}");
        // Y sigue diciendo lo importante: qué pasa y que no se pierde nada.
        assert!(msg.contains("suspendida"), "{msg}");
        assert!(msg.contains("no se tocan"), "{msg}");
    }

    #[test]
    fn t5_el_detalle_tecnico_si_conserva_el_error_crudo() {
        let raw = "Permission denied (os error 13)";
        let e = ErrorDeEstado::Ilegible(raw.to_string());
        // Es lo único que permite distinguir un permiso denegado de un enlace roto.
        assert_eq!(e.detalle(), raw);
        assert!(!e.mensaje().contains(raw));
    }

    #[test]
    fn t5_corrupto_e_ilegible_se_dicen_distinto() {
        // «Se leyó y no vale» no es «no se pudo leer»: se corrige de otra forma.
        let ilegible = ErrorDeEstado::Ilegible("io".into());
        let corrupto = ErrorDeEstado::Corrupto("json".into());
        assert_ne!(ilegible.mensaje(), corrupto.mensaje());
        assert!(corrupto.mensaje().contains("dañado"), "{}", corrupto.mensaje());
        assert!(!ilegible.mensaje().contains("dañado"), "{}", ilegible.mensaje());
        // La clasificación la decide Rust, no el frontend a partir del texto.
        assert!(!ilegible.es_corrupto());
        assert!(corrupto.es_corrupto());
    }

    #[test]
    fn t5_ningun_mensaje_de_usuario_expone_la_causa_tecnica() {
        for e in [
            ErrorDeEstado::Ilegible("disk quota exceeded".into()),
            ErrorDeEstado::Corrupto("expected value at line 1 column 1".into()),
        ] {
            let msg = e.mensaje();
            assert!(!msg.contains("disk quota"), "{msg}");
            assert!(!msg.contains("expected value"), "{msg}");
            assert!(!msg.contains("column"), "{msg}");
            // El mensaje no está vacío ni es solo el detalle.
            assert!(msg.len() > 40, "mensaje demasiado corto: {msg}");
        }
    }

    #[test]
    fn f1_mensaje_con_detalle_conserva_la_causa_tecnica() {
        // [F1] Los comandos que solo pueden devolver un `String` perdían el detalle: se
        // quedaban con `mensaje()` y el error de E/S o de JSON desaparecía. La regresión
        // era invisible en la interfaz porque el comando que sí devuelve el estado ya
        // enviaba el detalle aparte.
        for (e, esperado) in [
            (ErrorDeEstado::Ilegible("os error 13".into()), "os error 13"),
            (
                ErrorDeEstado::Corrupto("expected value at line 1 column 1".into()),
                "expected value at line 1 column 1",
            ),
        ] {
            let completo = e.mensaje_con_detalle();
            // El detalle ya no se pierde.
            assert!(completo.contains(esperado), "se perdió el detalle: {completo}");
            // Y sigue conteniendo la explicación del usuario íntegra.
            assert!(completo.contains(&e.mensaje()), "{completo}");
            // El texto de usuario no se altera: el contrato de `mensaje()` no cambia.
            assert!(!e.mensaje().contains(esperado), "{}", e.mensaje());
        }
    }

    #[test]
    fn f1_sin_detalle_no_se_añade_ruido() {
        // Un detalle vacío no debe dejar un rótulo huérfano («Detalle técnico: »).
        let e = ErrorDeEstado::Ilegible("   ".into());
        assert_eq!(e.mensaje_con_detalle(), e.mensaje());
    }
}
