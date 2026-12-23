//! Sesiones de ejecución: qué se pudo observar de un juego mientras corría.
//!
//! # Qué es y qué no es
//!
//! Una **sesión** agrupa los datos de una ejecución del juego: qué proceso se vio, qué
//! configuración tenía Thoriapp en ese momento, qué opciones decía Steam, y qué
//! grabaciones se le atribuyen con evidencia suficiente.
//!
//! No es «lo que pasó». Es **lo que se pudo observar**. Cada dato lleva su procedencia y
//! su instante, y lo que no se observó se queda en `None` en vez de rellenarse con el
//! estado actual. La regla del proyecto vale también aquí:
//!
//! > La ausencia de evidencia nunca se convierte en evidencia de ausencia.
//!
//! Por eso `EvidenciaProceso::SinVisibilidad` (Docker, otro usuario, kernel con `hidepid`)
//! **no** significa «el juego no estaba corriendo»: significa «no se pudo mirar». La
//! interfaz distingue las dos cosas.
//!
//! # Por qué un módulo aparte
//!
//! `benchmarks.rs` almacena y calcula; esto **observa** y decide a qué sesión pertenece
//! una grabación. Son responsabilidades distintas y con reglas de evidencia propias. Aquí
//! vive el dominio (tipos y reglas, sin E/S); la lectura real de `/proc` está en
//! `proceso_linux` detrás del puerto [`ObservadorDeProcesos`], para poder probar todo con
//! un observador simulado.

// El dominio se escribe entero antes de que la interfaz lo consuma: los tipos y las reglas
// de asociación están completos y probados, y su cableado a React llega en esta misma
// subfase. Sin esto, `cargo build` avisaría de cada variante aún no construida y taparía
// los avisos que importan.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::benchmarks::ConProcedencia;

/// Versión del esquema de sesiones guardadas.
///
/// Se sube solo si cambia la forma de lo persistido. Los ficheros sin `version` se tratan
/// como la primera.
pub const SESSIONS_SCHEMA_VERSION: u32 = 1;

// ==================== EVIDENCIA DE PROCESO ====================

/// ¿Se pudo ver el proceso del juego?
///
/// La distinción es el corazón de la subfase: un proceso que no se ve no es un proceso que
/// no exista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenciaProceso {
    /// Se vio un proceso del juego y se le siguió.
    Observada,
    /// No hay visibilidad (contenedor, otro usuario, `hidepid`). **No** es «no corre».
    SinVisibilidad,
    /// Se listaron procesos pero no se pudo leer lo necesario de los candidatos.
    SinPermisos,
    /// Se observó antes, pero en esta pasada no se le vio.
    ///
    /// **No** es lo mismo que `Terminada`: `/proc` puede fallar, el proceso puede estar
    /// bloqueado o el escaneo puede haber llegado antes de que se montara el árbol. Se
    /// mantiene la sesión abierta y se reintenta; solo tras varias pasadas seguidas sin
    /// verlo se pasa a `Terminada`.
    VisibilidadPerdida,
    /// Se observó antes, pero el proceso ya no está: la sesión terminó.
    Terminada,
    /// No se buscó (observador desactivado por el usuario).
    #[default]
    NoObservada,
}

impl EvidenciaProceso {
    /// ¿Esta situación autoriza a decir «el juego no está corriendo»?
    ///
    /// Solo `Terminada`: sabemos que existía y que se fue. Con `SinVisibilidad` la
    /// respuesta honesta es «no se puede saber».
    pub fn permite_afirmar_que_no_corre(&self) -> bool {
        matches!(self, EvidenciaProceso::Terminada)
    }

    /// ¿La sesión sigue considerándose en curso?
    ///
    /// `VisibilidadPerdida` cuenta: el juego puede seguir ahí y solo haberse perdido de
    /// vista. Cerrar por una pasada sin verlo inventaría finalizaciones.
    pub fn sigue_en_curso(&self) -> bool {
        matches!(
            self,
            EvidenciaProceso::Observada | EvidenciaProceso::VisibilidadPerdida
        )
    }
}

// ==================== IDENTIDAD DEL JUEGO ====================

/// De dónde salió el AppID de una sesión.
///
/// Una coincidencia por nombre **no** es lo mismo que el AppID que el juego puso en su
/// entorno, y ambas cosas son distintas de que el usuario lo confirme a mano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrigenAppId {
    /// `SteamAppId`/`SteamGameId` leídos del entorno del proceso observado.
    EntornoDelProceso,
    /// Del ejecutable observado (coincide con un juego de la biblioteca).
    Ejecutable,
    /// De la carpeta `steamapps/common/<installdir>` donde vive el ejecutable.
    DirectorioDeInstalacion,
    /// Sin observación directa: el nombre del ejecutable o del CSV coincide con **un
    /// único** juego de la biblioteca. Es una inferencia, no una observación.
    InferidoPorNombre,
    /// Del catálogo multi-lanzador (Lutris, Heroic, Heronite o Steam), cruzando la carpeta
    /// declarada, el prefijo de Wine o el ejecutable configurado.
    ///
    /// No lleva `appid` de Steam porque el juego puede no ser de Steam: la identidad es el
    /// título del catálogo, no un AppID. Es una observación, no una inferencia por nombre.
    CatalogoDeLanzador,
    /// Lo fijó el usuario a mano.
    ConfimadoPorUsuario,
    /// No se pudo determinar.
    #[default]
    Desconocido,
}

impl OrigenAppId {
    /// ¿Es una observación directa (el AppID se leyó tal cual del proceso)?
    pub fn es_observacion_directa(&self) -> bool {
        matches!(
            self,
            OrigenAppId::EntornoDelProceso
                | OrigenAppId::Ejecutable
                | OrigenAppId::DirectorioDeInstalacion
                | OrigenAppId::CatalogoDeLanzador
        )
    }

    /// Nombre estable del origen, el que se escribe en el diagnóstico.
    pub fn como_texto(&self) -> &'static str {
        match self {
            OrigenAppId::EntornoDelProceso => "entorno_del_proceso",
            OrigenAppId::Ejecutable => "ejecutable",
            OrigenAppId::DirectorioDeInstalacion => "directorio_de_instalacion",
            OrigenAppId::InferidoPorNombre => "inferido_por_nombre",
            OrigenAppId::CatalogoDeLanzador => "catalogo_de_lanzador",
            OrigenAppId::ConfimadoPorUsuario => "confirmado_por_usuario",
            OrigenAppId::Desconocido => "desconocido",
        }
    }
}

/// Identidad del juego de una sesión, con la incertidumbre a la vista.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct IdentidadDeSesion {
    /// AppID si se conoce. Un candidato no confirmado no se escribe aquí.
    pub appid: Option<u32>,
    /// Cómo se obtuvo `appid`.
    pub origen: OrigenAppId,
    /// Candidatos que quedaron sin resolver. Si hay más de uno, `appid` es `None`.
    #[serde(default)]
    pub candidatos: Vec<u32>,
    /// Nombre del juego tal como aparecía en la evidencia (ejecutable o CSV).
    ///
    /// Es el nombre **observado**, no el comercial: puede ser `Palworld-Win64-Shipping.exe`.
    /// No sirve para enseñarlo al usuario, solo para comparar y auditar.
    pub nombre_observado: Option<String>,
    /// Nombre **comercial** del juego, resuelto por AppID contra la biblioteca de Steam.
    ///
    /// Es el único nombre que la interfaz puede enseñar como «el juego». Si el AppID no
    /// consta en la biblioteca, queda `None`: se dice «identidad desconocida» en vez de
    /// caer al nombre del ejecutable o del envoltorio.
    #[serde(default)]
    pub nombre_comercial: Option<String>,
    /// Qué evidencia se reunió, en palabras, para poder auditar la decisión.
    #[serde(default)]
    pub evidencia: Vec<String>,
}

impl IdentidadDeSesion {
    /// Identidad desconocida: no se sabe de qué juego era.
    ///
    /// Se usa cuando no hay prueba suficiente, **aunque** la interfaz tenga un juego
    /// abierto: eso no es evidencia.
    pub fn desconocida() -> Self {
        Self::default()
    }

    pub fn con_appid(appid: u32, origen: OrigenAppId) -> Self {
        Self {
            appid: Some(appid),
            origen,
            ..Self::default()
        }
    }

    /// ¿La identidad es una observación directa, o solo una inferencia?
    pub fn es_observada(&self) -> bool {
        self.appid.is_some() && self.origen.es_observacion_directa()
    }

    /// ¿Quedó ambigua (varios candidatos y ninguno confirmado)?
    pub fn es_ambigua(&self) -> bool {
        self.appid.is_none() && self.candidatos.len() > 1
    }
}

// ==================== PROCESO OBSERVADO ====================

/// Lo que se pudo leer de un proceso del juego.
///
/// Solo nombres y datos mínimos: nunca el entorno completo, ni credenciales, ni rutas
/// personales. Ver la lista blanca en [`crate::proceso_linux`].
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProcesoObservado {
    pub pid: u32,
    /// Instante de arranque según el sistema (campo 22 de `/proc/<pid>/stat` convertido a
    /// fecha). Es lo que hace al proceso identificable aunque el PID se reutilice.
    pub inicio_del_proceso: Option<String>,
    /// Momento en que Thoriapp lo vio por primera vez. Puede ser mucho después de que
    /// arrancara (si Thoriapp se abrió después).
    pub primera_observacion: Option<String>,
    /// Nombre del ejecutable (basename), no la ruta completa.
    pub ejecutable: Option<String>,
    /// AppID que el propio proceso lleva en su entorno, si lo lleva.
    pub appid_del_entorno: Option<EvidenciaAppId>,
    /// ¿El proceso parece correr bajo Proton/Wine?
    pub bajo_proton: Option<bool>,
    /// ¿Es un proceso hijo de Steam?
    pub hijo_de_steam: Option<bool>,
}

impl ProcesoObservado {
    /// Clave que identifica la ejecución aunque el PID se reutilice o el sistema se
    /// reinicie: `pid` + instante de arranque.
    pub fn clave(&self) -> String {
        match &self.inicio_del_proceso {
            Some(t) => format!("{}@{}", self.pid, t),
            // Sin instante de arranque no hay forma de distinguir dos usos del mismo PID:
            // se dice explícitamente que falta en vez de inventar uno.
            None => format!("{}@desconocido", self.pid),
        }
    }
}

/// `SteamAppId`/`SteamGameId` tal como aparecían en el entorno del proceso.
///
/// Se guardan los dos por separado porque **pueden discrepar**: `SteamAppId` a veces
/// identifica al cliente de Steam y no al juego. Si discrepan y no hay otra evidencia, se
/// conserva la contradicción en vez de elegir uno.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EvidenciaAppId {
    pub steam_app_id: Option<String>,
    pub steam_game_id: Option<String>,
}

impl EvidenciaAppId {
    pub fn vacia(&self) -> bool {
        self.steam_app_id.is_none() && self.steam_game_id.is_none()
    }

    /// AppID consensuado por las dos variables.
    ///
    /// `Ok(Some(id))` si coinciden, `Ok(None)` si no hay ninguna, `Err(ids)` si discrepan.
    /// El error no es un fallo: es el resultado honesto cuando la evidencia se contradice.
    ///
    /// **`0` es ausencia, no identidad.** UMU y algunos lanzadores exportan
    /// `SteamAppId=0`/`SteamGameId=0` para decir «este juego no es de Steam». Aceptarlo como
    /// identificador hacía que todos los juegos externos compartieran el AppID 0 y que la
    /// identidad resolviera a un juego que no es. Un `0` no identifica ningún juego de Steam,
    /// así que se devuelve `None`, igual que si la variable no estuviera.
    pub fn appid_consensuado(&self) -> Result<Option<u32>, (Option<String>, Option<String>)> {
        let valido = |v: &str| match v.trim().parse::<u32>() {
            Ok(0) => None,
            otro => otro.ok(),
        };
        match (&self.steam_app_id, &self.steam_game_id) {
            (None, None) => Ok(None),
            (Some(a), None) => Ok(valido(a)),
            (None, Some(g)) => Ok(valido(g)),
            // Dos ceros coinciden, pero siguen sin ser una identidad.
            (Some(a), Some(g)) if a.trim() == g.trim() => Ok(valido(a)),
            (Some(a), Some(g)) => Err((Some(a.clone()), Some(g.clone()))),
        }
    }
}

// ==================== CONFIGURACIÓN CAPTURADA ====================

/// Configuración de Thoriapp tal como estaba en un instante concreto.
///
/// Se guarda con su instante para no hacerla pasar por «lo que estaba activo durante el
/// juego». Capturarla después de que el juego arrancara no prueba nada sobre el arranque.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ConfiguracionCapturada {
    /// Comando confirmado por el motor de Rust.
    pub comando_confirmado: Option<ConProcedencia<String>>,
    /// Perfil cargado en Thoriapp.
    pub perfil: Option<ConProcedencia<String>>,
    /// Revisión del motor. `None` mientras el motor no publique una revisión estable:
    /// no se inventa un número.
    pub revision_motor: Option<u32>,
    /// Texto de `LaunchOptions` que Steam tenía en ese momento.
    pub opciones_steam: Option<ConProcedencia<String>>,
    /// Cuándo se tomó esta foto (`YYYY-MM-DD HH:MM:SS`).
    ///
    /// Es la fecha **real de adquisición** del dato, no la de incorporación a una sesión
    /// (C.1.B). Una configuración capturada a las 18:00 y asignada a una sesión a las 18:05
    /// conserva las 18:00: si se reescribiera, una foto antigua pasaría por recién leída.
    pub capturado_en: String,
    /// Juego al que pertenece esta foto: AppID y nombre, tal como los conocía la interfaz.
    ///
    /// Sin esto, la configuración era **global**: `fijar_configuracion` guardaba una sola y
    /// la sesión que se detectara después se la quedaba, fuera del juego que fuera. Con
    /// identidad propia, una foto solo se aplica al juego al que dice pertenecer.
    ///
    /// `None` en configuraciones guardadas antes de C.1.B: no se les inventa identidad
    /// retrospectivamente, y por eso no se aplican a ninguna sesión.
    #[serde(default)]
    pub juego: Option<JuegoDeLaConfiguracion>,
    /// ¿La foto se tomó **después** de que arrancara el proceso observado?
    ///
    /// Si es `true`, la configuración describe lo que había puesto más tarde, no
    /// necesariamente lo que se usó al arrancar. La interfaz no debe presentarla como
    /// «comando de arranque».
    pub posterior_al_arranque: bool,
    /// ¿Estaba activado «Probar con Proton» cuando se tomó la foto? (C.1.B)
    ///
    /// Es el modo **configurado**, no la ejecución observada: que el toggle estuviera
    /// puesto no demuestra que el juego corriera bajo Proton, y viceversa. Un proceso
    /// observado bajo Proton no rellena este campo.
    ///
    /// `None` en fotos guardadas antes de este cambio: se desconoce, y un dato ausente no
    /// se convierte en `false`.
    #[serde(default)]
    pub modo_proton: Option<ConProcedencia<bool>>,
    /// ¿Había cambios sin guardar respecto al perfil cargado cuando se tomó la foto?
    ///
    /// `None` si no consta o si no había perfil cargado; no se presume `false`.
    #[serde(default)]
    pub cambios_sin_guardar: Option<ConProcedencia<bool>>,
}

/// Identidad del juego al que pertenece una configuración capturada (C.1.B).
///
/// Es lo que la **interfaz** sabía cuando tomó la foto: el juego seleccionado en la
/// biblioteca. No es evidencia de identidad de ninguna grabación —de eso se encarga C.1.A—
/// sino el alcance de la foto: a qué juego se puede aplicar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JuegoDeLaConfiguracion {
    /// AppID de la ficha abierta. `0` = no se conocía.
    #[serde(default)]
    pub appid: u32,
    /// Nombre de la ficha abierta, normalizado para comparar.
    #[serde(default)]
    pub nombre: String,
}

impl JuegoDeLaConfiguracion {
    pub fn nuevo(appid: u32, nombre: &str) -> Option<Self> {
        let nombre = crate::benchmarks::norm_game_name(nombre);
        if appid == 0 && nombre.is_empty() {
            return None;
        }
        Some(Self { appid, nombre })
    }

    /// ¿Esta foto corresponde al juego indicado?
    ///
    /// Se exige coincidencia **única y positiva**: mismo AppID cuando ambos lo conocen, o
    /// mismo nombre normalizado. Si no hay forma de afirmarlo, no corresponde: una foto sin
    /// identidad acreditada no se le asigna a un juego por descarte.
    pub fn corresponde_a(&self, appid: u32, nombre: Option<&str>) -> bool {
        if self.appid != 0 && appid != 0 {
            return self.appid == appid;
        }
        let Some(suyo) = (!self.nombre.is_empty()).then_some(self.nombre.as_str()) else {
            return false;
        };
        let Some(ajeno) = nombre.map(crate::benchmarks::norm_game_name) else {
            return false;
        };
        !ajeno.is_empty() && suyo == ajeno
    }
}

// ==================== RASGOS DE PROCESO (entrada del puerto) ====================

/// Datos mínimos de un proceso, tal como los entrega el puerto.
///
/// Es deliberadamente pequeño: el adaptador real filtra en `/proc` antes de construir
/// esto, y solo lee `environ` cuando ya hay un candidato claro.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RasgosDeProceso {
    pub pid: u32,
    /// Nombre del ejecutable (basename).
    pub ejecutable: Option<String>,
    /// Ruta completa del ejecutable, solo para reconocer `steamapps/common`.
    pub ruta_ejecutable: Option<String>,
    /// Instante de arranque ya formateado.
    pub inicio_del_proceso: Option<String>,
    pub ppid: Option<u32>,
    /// AppID del entorno. `None` si no se consultó (para no leer `environ` sin motivo).
    pub appid_del_entorno: Option<EvidenciaAppId>,
    /// ¿Corre **específicamente** bajo Proton? `None` si no se pudo determinar.
    ///
    /// Es información de **runtime**, no de clasificación: Wine genérico no es Proton.
    pub bajo_proton: Option<bool>,
    /// ¿Ejecuta un binario Windows bajo **una capa de compatibilidad** (Wine o Proton)?
    ///
    /// Es la pregunta que necesita la detección, y es distinta de `bajo_proton`: Star Valor
    /// (Lutris + Wine) tiene `bajo_compatibilidad = true` y `bajo_proton = false`.
    pub bajo_compatibilidad: Option<bool>,
    /// Nombre del ejecutable **del juego**, que en Proton no es el ejecutable Linux.
    ///
    /// En un lanzamiento Proton el proceso visible desde `/proc` corre el preloader de
    /// Wine; el juego de verdad (`.exe` de Windows) aparece en los argumentos. Guardar los
    /// dos por separado es lo que evita decir «el juego es wine64-preloader».
    pub ejecutable_del_juego: Option<String>,
    /// Ruta del ejecutable del juego tal como se leyó (puede ser de Windows).
    ///
    /// De una ruta Windows solo se conserva el **nombre del fichero**: el resto es la ruta
    /// del usuario y no hace falta para nada.
    pub ruta_del_juego: Option<String>,
    /// ¿El ejecutable del juego de este proceso pertenece al **sistema Windows**
    /// (`C:\windows\…`)?
    ///
    /// Es la evidencia estructural que **no** sobrevive a la normalización del nombre: la ruta
    /// original se descarta por privacidad, así que la pertenencia se decide cuando la ruta
    /// aún está a la vista y viaja como indicador asociado al **ejecutable elegido de este
    /// proceso**, nunca como hecho de la línea de comandos completa.
    ///
    /// `true` solo si hay evidencia positiva: es lo que impide que un componente del sistema
    /// invitado sea `EjecutableDelJuego` o represente al juego. `false` (por defecto, ruta
    /// desconocida o dato ausente) **no** es evidencia de nada y no descarta al proceso.
    pub ejecutable_del_juego_del_sistema: bool,
    /// La carpeta que el proceso **declara** como su instalación
    /// (`STEAM_COMPAT_INSTALL_PATH`, ya reducida a `steamapps/common/<carpeta>`).
    ///
    /// Es la única evidencia explícita de «esta es la instalación de la que salgo». Bajo
    /// Proton el ejecutable Linux es el preloader de Wine, cuya ruta está en
    /// `compatibilitytools.d/`, no en `steamapps/common`; sin esta variable la carpeta solo
    /// podía deducirse de la línea de comandos, que cualquier envoltorio también menciona.
    pub carpeta_declarada: Option<String>,
    /// Prefijo de Wine que el proceso declara en su entorno (`WINEPREFIX`), ya normalizado.
    ///
    /// Es la segunda vía de correlación con el catálogo, y la que queda cuando el lanzador no
    /// guarda carpeta de instalación: en Lutris `directory` viene vacío en casi todos los
    /// juegos de Wine, así que sin el prefijo no habría nada que comparar.
    ///
    /// `None` cuando el proceso no lo lleva o no se pudo leer: la ausencia no es un descarte.
    pub wine_prefix: Option<String>,
    /// Directorio de trabajo del proceso (`/proc/<pid>/cwd`), sin normalizar.
    ///
    /// Es la única evidencia que tienen los juegos que arrancan por un **intérprete**: el
    /// script de Lutris lanza `bash starsector.sh`, y ese a su vez `java …`. Ni el entorno ni
    /// la línea de comandos de esos procesos dicen qué juego son; su directorio de trabajo sí,
    /// porque arrancan desde la carpeta del juego. Por sí solo no confirma nada: un `bash` en
    /// `/` también tiene un `cwd`.
    pub cwd: Option<String>,
    /// El proceso es un auxiliar del juego (wineserver, winedevice, y similares), no el
    /// juego. Nunca abre sesión por sí mismo.
    pub auxiliar: bool,
    /// AppID leído de la línea de comandos (`AppId=1623730` del `reaper` de Steam).
    ///
    /// Es evidencia del lanzamiento, no del entorno: sirve cuando el proceso del juego no
    /// heredó `SteamAppId`, que es lo habitual en un árbol de Proton.
    pub appid_de_argumentos: Option<u32>,
    /// ¿El `.exe` de `ejecutable_del_juego` lo **ejecuta** este proceso, o solo aparece
    /// mencionado en su línea de comandos?
    ///
    /// Es la diferencia entre «este proceso es el juego» y «este proceso pasa el juego a
    /// otro». El envoltorio de Proton (`pv-adverb`, `srt-bwrap`, el script `proton`) lleva
    /// `…/Deskrawl.exe` como argumento porque se lo reenvía al runtime; el proceso del juego
    /// es el que recibe ese `.exe` ya resuelto.
    ///
    /// Mencionar un `.exe` **no** demuestra ejecutarlo, así que esta distinción decide quién
    /// puede ser representante. `None` cuando no se puede afirmar (el dato no se leyó).
    pub ejecuta_de_verdad: Option<bool>,
}

/// Catálogo de juegos conocidos, mínimo, para cruzar evidencia.
///
/// Se construye una vez por pasada desde `steam::scan_library`; aquí es un dato plano para
/// que el dominio no dependa de la E/S de Steam.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JuegoDeBiblioteca {
    pub appid: u32,
    pub nombre: String,
    /// Carpeta dentro de `steamapps/common`, si se conoce.
    pub installdir: Option<String>,
}

/// Resultado de buscar el proceso del juego.
#[derive(Debug, Clone, PartialEq)]
pub enum BusquedaDeProceso {
    /// Un proceso claro.
    Encontrado(Box<RasgosDeProceso>),
    /// Ningún candidato.
    Ninguno,
    /// Varios candidatos igual de plausibles: no se elige.
    Ambiguo(Vec<u32>),
    /// No se pudo mirar (contenedor, permisos).
    SinVisibilidad(String),
}

/// Puerto de observación de procesos.
///
/// La implementación real lee `/proc`; la de pruebas devuelve lo que se le diga. Nada más
/// del módulo sabe de Linux.
pub trait ObservadorDeProcesos: Send + Sync {
    /// Mira `/proc` y devuelve los procesos que podrían ser un juego, ya agrupados.
    ///
    /// **No recibe un nombre**: cuando la 5.3 pedía «busca el proceso llamado X», solo
    /// encontraba juegos nativos que se llamaran X desde Linux. Un juego bajo Proton corre
    /// un preloader de Wine cuyo `comm` es `GameThread` y cuya ruta está dentro de
    /// `compatibilitytools.d`; el nombre X solo aparece en los argumentos. La detección
    /// tiene que mirar la evidencia, no esperar que le digan qué buscar.
    fn escanear(&self) -> EscaneoDeProcesos;

    /// ¿El proceso de `clave` sigue vivo? Se usa para cerrar sesiones.
    fn sigue_vivo(&self, clave: &str) -> bool;
}

/// Lo que una pasada de `/proc` ha permitido ver.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EscaneoDeProcesos {
    /// Grupos de procesos que podrían ser un juego (uno por juego, no uno por proceso).
    pub grupos: Vec<GrupoDeProcesos>,
    /// Procesos del mismo usuario que no se pudieron leer (permisos). No es un fallo: es
    /// el motivo por el que puede faltar evidencia.
    pub inaccesibles: usize,
    /// No se pudo mirar nada (sin `/proc`, contenedor aislado, sin UID propio).
    pub sin_visibilidad: Option<String>,
}

/// Un juego y los procesos que lo componen.
///
/// Un juego bajo Proton son varios procesos: el preloader que se ve desde Linux, el
/// `.exe` del juego y sus hilos con nombre propio. Son la **misma** sesión; si cada uno
/// abriera la suya, la lista de pruebas se llenaría de fantasmas.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GrupoDeProcesos {
    /// Procesos del grupo, ya recolectados. Uno de ellos es el principal.
    pub miembros: Vec<RasgosDeProceso>,
    /// PID del proceso que representa al juego.
    pub principal: u32,
    /// Evidencia reunida, en texto legible, para poder explicar la decisión.
    pub evidencia: Vec<String>,
    /// AppID acordado por la evidencia del grupo, si lo hay.
    pub appid: Option<u32>,
    /// El AppID se contradice entre miembros.
    pub appid_contradictorio: bool,
    /// Nombres de juego candidatos (del ejecutable Windows o del nativo), únicos.
    pub nombres: Vec<String>,
    /// Rutas `steamapps/common/<dir>` vistas en el grupo.
    pub install_dirs: Vec<String>,
    /// ¿Algún miembro va bajo Proton?
    pub bajo_proton: bool,
}

// ==================== SESIÓN ====================

/// Qué tipo de sesión es. Distinguir estas dos cosas evita presentar una agrupación por
/// nombre como si fuera una ejecución observada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoDeSesion {
    /// Se observó un proceso y se le siguió.
    Observada,
    /// Grabaciones del mismo juego agrupadas sin proceso identificado.
    #[default]
    AgrupadaSinProceso,
}

/// Una ejecución de un juego, con lo que se pudo observar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SesionDeEjecucion {
    pub id: String,
    pub tipo: TipoDeSesion,
    pub identidad: IdentidadDeSesion,
    pub proceso: Option<ProcesoObservado>,
    pub evidencia_proceso: EvidenciaProceso,
    /// Configuración de Thoriapp capturada **al abrir la sesión** (cuando se vio el
    /// proceso por primera vez). No se reescribe después.
    pub configuracion_inicial: Option<ConfiguracionCapturada>,
    /// Grabaciones atribuidas (ids de benchmark).
    #[serde(default)]
    pub grabaciones: Vec<String>,
    /// Primera vez que se vio.
    pub abierta_en: String,
    /// Última vez que se vio el proceso vivo. `None` mientras siga abierta.
    pub ultima_observacion: Option<String>,
    /// Claves (`pid@starttime`) de **todos** los procesos vistos en la ejecución, no solo del
    /// representante.
    ///
    /// Es lo que da continuidad a la sesión: una ejecución sigue siendo la misma mientras
    /// viva cualquiera de sus procesos. El representante puede cambiar entre pasadas sin que
    /// cambie la ejecución, y confundir ambos fue el fallo real de Deskrawl (210465 → 210612,
    /// una sola partida, dos sesiones).
    ///
    /// Vacío en sesiones guardadas antes de existir este campo: para ellas se sigue usando la
    /// clave del representante, sin reescribir nada histórico.
    #[serde(default)]
    pub vivos_de_la_ejecucion: Vec<String>,
    /// Claves (`pid@starttime`) del **árbol de lanzamiento** visto al abrir la sesión.
    ///
    /// Son los envoltorios y auxiliares que rodeaban al juego (`wine64-preloader`, `pv-adverb`,
    /// el propio `dolphin` si el juego se lanzó desde él). **No acreditan ejecución**: un
    /// envoltorio sobrevive a la partida y por eso este campo nunca decide si la sesión sigue
    /// viva.
    ///
    /// Sirve para una sola cosa: reconocer que dos pasadas hablan de la **misma** partida
    /// cuando el representante cambia (`210465` → `210612`, misma ejecución de Deskrawl). Es
    /// la continuidad de instancia, que es distinta de la evidencia de ejecución y no puede
    /// confundirse con ella. Separar ambas fue lo que faltaba: cuando la lista de ejecución
    /// guardaba todo el árbol, la continuidad funcionaba pero también mantenía viva la sesión
    /// para siempre; al filtrarla, la sesión dejaba de mantenerse por los auxiliares, pero se
    /// perdía la señal de continuidad.
    #[serde(default)]
    pub arbol_del_lanzamiento: Vec<String>,
    pub cerrada_en: Option<String>,
    /// Pasadas seguidas en las que no se le ha visto.
    ///
    /// Una sola pasada sin verlo no cierra la sesión: `/proc` puede fallar o el escaneo
    /// llegar antes de que el árbol esté montado. Se cierra tras varias seguidas, y el
    /// contador vuelve a cero en cuanto se le ve otra vez. `serde(default)` para que las
    /// sesiones ya guardadas se lean sin migración.
    #[serde(default)]
    pub pasadas_sin_verlo: u32,
}

impl SesionDeEjecucion {
    /// Sesión observada a partir de un proceso.
    pub fn observada(
        id: String,
        rasgos: RasgosDeProceso,
        identidad: IdentidadDeSesion,
        ahora: &str,
    ) -> Self {
        let proceso = ProcesoObservado {
            pid: rasgos.pid,
            inicio_del_proceso: rasgos.inicio_del_proceso.clone(),
            primera_observacion: Some(ahora.to_string()),
            ejecutable: rasgos.ejecutable.clone(),
            appid_del_entorno: rasgos.appid_del_entorno.clone(),
            bajo_proton: rasgos.bajo_proton,
            // Tener padre no demuestra ser hijo de Steam: eso necesita el árbol de
            // procesos, que aquí no se tiene. Se deja sin afirmar.
            hijo_de_steam: None,
        };
        Self {
            id,
            tipo: TipoDeSesion::Observada,
            identidad,
            proceso: Some(proceso),
            evidencia_proceso: EvidenciaProceso::Observada,
            configuracion_inicial: None,
            grabaciones: Vec::new(),
            abierta_en: ahora.to_string(),
            ultima_observacion: Some(ahora.to_string()),
            cerrada_en: None,
            // Recién vista: ninguna pasada sin verla.
            pasadas_sin_verlo: 0,
            // Solo se conoce al representante; el grupo lo añade el servicio.
            vivos_de_la_ejecucion: Vec::new(),
            // Sin grupo no hay árbol de lanzamiento que recordar.
            arbol_del_lanzamiento: Vec::new(),
        }
    }

    /// Agrupación de grabaciones sin proceso conocido.
    ///
    /// Se marca como tal para que la interfaz no la presente como una ejecución
    /// observada. Es lo que queda cuando el observador no ve nada (Docker, juego cerrado,
    /// grabación importada de otro equipo).
    pub fn agrupada(id: String, identidad: IdentidadDeSesion, ahora: &str) -> Self {
        Self {
            id,
            tipo: TipoDeSesion::AgrupadaSinProceso,
            identidad,
            proceso: None,
            evidencia_proceso: EvidenciaProceso::SinVisibilidad,
            configuracion_inicial: None,
            grabaciones: Vec::new(),
            abierta_en: ahora.to_string(),
            ultima_observacion: None,
            cerrada_en: None,
            pasadas_sin_verlo: 0,
            // Sin proceso no hay ejecución que seguir.
            vivos_de_la_ejecucion: Vec::new(),
            arbol_del_lanzamiento: Vec::new(),
        }
    }

    pub fn esta_abierta(&self) -> bool {
        self.cerrada_en.is_none() && self.evidencia_proceso == EvidenciaProceso::Observada
    }

    /// Clave de identidad del proceso, si lo hay.
    pub fn clave_proceso(&self) -> Option<String> {
        self.proceso.as_ref().map(|p| p.clave())
    }
}

// ==================== ASOCIACIÓN DE GRABACIONES ====================

/// Qué se sabe de la relación entre una grabación y una sesión.
///
/// No es un booleano a propósito: «no se pudo comprobar» y «no coincide» son cosas
/// distintas, y confundirlas es justo lo que produce atribuciones falsas.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asociacion {
    /// La grabación empezó dentro de la vida del proceso. Es lo más fuerte que puede
    /// lograrse sin instrumentalizar el juego.
    Verificada,
    /// Encaja razonablemente, pero con margen de error (por ejemplo, el proceso es
    /// anterior a Thoriapp y no se sabe cuándo empezó la grabación con precisión).
    Probable,
    /// Una sola sesión posible para ese juego, sin datos del proceso.
    UnicaSesionDelJuego,
    /// Varias sesiones plausibles: no se elige.
    Ambigua,
    /// Hay proceso, pero la grabación es muy anterior o posterior: no se atribuye.
    NoCoincide,
    /// No hay forma de comprobarlo (sin proceso observado, grabación importada).
    #[default]
    NoComprobable,
}

impl Asociacion {
    /// ¿Se puede guardar la grabación con esta sesión sin mentir?
    ///
    /// `Ambigua` y `NoCoincide` no se atribuyen automáticamente. `NoComprobable` sí
    /// permite guardar, pero como agrupación sin proceso.
    pub fn permite_atribuir(&self) -> bool {
        matches!(
            self,
            Asociacion::Verificada | Asociacion::Probable | Asociacion::UnicaSesionDelJuego
        )
    }

    /// ¿La identidad del juego está **acreditada** por esta asociación?
    ///
    /// Es la pregunta que separa «sé de qué juego es la grabación» de «cae en la misma
    /// ventana de tiempo». Solo `Verificada` lo garantiza: exige evidencia identitaria
    /// **y** que la grabación cupiera entera dentro de la vida del proceso. `Probable` y
    /// `UnicaSesionDelJuego` permiten atribuir para no perder el enlace, pero **no**
    /// autorizan a comparar ni a borrar en bloque.
    pub fn acredita_identidad(&self) -> bool {
        matches!(self, Asociacion::Verificada)
    }

    /// Nombre estable, para persistirlo junto a la grabación.
    ///
    /// Se guarda como texto y no como el enum serializado para que un archivo escrito por
    /// una versión futura con más variantes no rompa la lectura de las que ya existen: al
    /// leer, una variante desconocida se queda como «no acreditada». Ver
    /// `benchmarks::asociacion_desde_texto`.
    pub fn como_texto(&self) -> &'static str {
        match self {
            Asociacion::Verificada => "verificada",
            Asociacion::Probable => "probable",
            Asociacion::UnicaSesionDelJuego => "unica_sesion_del_juego",
            Asociacion::Ambigua => "ambigua",
            Asociacion::NoCoincide => "no_coincide",
            Asociacion::NoComprobable => "no_comprobable",
        }
    }
}

/// Evidencia identitaria reunida para casar una grabación con una sesión.
///
/// Separada de la ventana temporal a propósito: la compatibilidad de tiempos no dice de
/// qué juego es una grabación, y hasta ahora era lo único que se comprobaba cuando el CSV
/// llegaba con AppID 0 (que es siempre, porque MangoHud no lo escribe).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenciaDeIdentidad {
    /// Los dos AppID se conocen y coinciden. Lo más firme que hay sin instrumentar.
    AppIdCoincide,
    /// Los dos AppID se conocen y **difieren**: son ejecuciones distintas, sin discusión.
    AppIdContradice,
    /// La grabación no trae AppID, pero su nombre casa con el que la sesión observó.
    NombreCoincide,
    /// La grabación no trae AppID y el nombre no casa (o no hay nombre que comparar).
    SinEvidencia,
}

impl EvidenciaDeIdentidad {
    pub fn como_texto(&self) -> &'static str {
        match self {
            EvidenciaDeIdentidad::AppIdCoincide => "app_id_coincide",
            EvidenciaDeIdentidad::AppIdContradice => "app_id_contradice",
            EvidenciaDeIdentidad::NombreCoincide => "nombre_coincide",
            EvidenciaDeIdentidad::SinEvidencia => "sin_evidencia",
        }
    }
}

impl Impedimento {
    /// Nombre estable del impedimento, el que se escribe en el diagnóstico.
    pub fn como_texto(&self) -> &'static str {
        match self {
            Impedimento::Ninguno => "ninguno",
            Impedimento::CoberturaTemporal => "cobertura_temporal",
            Impedimento::Otro => "otro",
        }
    }
}

/// Nombres que **no** identifican un juego: son el runtime, el envoltorio o el lanzador.
///
/// Si la única pista que queda para casar una grabación es `wine`, `steam` o `proton`,
/// entonces no hay pista. Se comparan ya normalizados (sin sufijos técnicos, ver
/// [`normalizar_nombre`]).
const NOMBRES_GENERICOS: &[&str] = &[
    "wine",
    "wine64",
    "winepreloader",
    "proton",
    "steam",
    "steamlaunch",
    "steamwebhelper",
    "gamescope",
    "gamemode",
    "mangohud",
    "goverlay",
    "lutris",
    "heroic",
    "bottles",
    "pressurevessel",
    "reaper",
    "explorer",
    "services",
    "rungameid",
    "reapersteamlaunch",
];

/// ¿Este nombre designa a un juego, o solo al runtime que lo envuelve?
///
/// Un nombre genérico no puede acreditar la identidad de una grabación: `wine` arranca
/// todos los juegos bajo Proton, así que casar por él asociaría cualquier cosa con
/// cualquier cosa.
pub fn es_nombre_generico(nombre: &str) -> bool {
    let n = normalizar_nombre(nombre);
    n.is_empty() || NOMBRES_GENERICOS.contains(&n.as_str())
}

/// Reúne la evidencia identitaria entre una grabación y una sesión.
///
/// Solo se comparan **con igualdad estricta** de nombres normalizados
/// ([`normalizar_nombre`]): se descarta a propósito la tolerancia a prefijos de
/// [`nombres_compatibles`], que en el historial de benchmarks serviría para fusionar
/// juegos distintos (`doom` / `doom eternal` comparten prefijo y no son el mismo).
pub fn evidencia_de_identidad(
    sesion: &SesionDeEjecucion,
    appid_grabacion: Option<u32>,
    nombre_grabacion: &str,
) -> EvidenciaDeIdentidad {
    let appid_grabacion = appid_grabacion.filter(|a| *a != 0);
    // Con AppID en los dos lados, manda el AppID: el nombre no puede desdecir un número.
    if let (Some(a), Some(b)) = (appid_grabacion, sesion.identidad.appid) {
        return if a == b {
            EvidenciaDeIdentidad::AppIdCoincide
        } else {
            EvidenciaDeIdentidad::AppIdContradice
        };
    }
    // Sin AppID en la grabación: el nombre es la única evidencia posible, y solo vale si
    // es una observación del juego (no de un envoltorio).
    //
    // Un nombre observado **genérico** (`wine`, `proton`, `steam`, `gamescope`, `lutris`)
    // no identifica el juego, pero **no invalida la sesión**: si se conoce el nombre
    // comercial —lo que el usuario ve y lo que pone el CSV—, esa es la evidencia buena.
    // Antes se salía aquí y una sesión con envoltorio + nombre comercial conocido quedaba
    // sin evidencia alguna, que es justo el caso del lanzador Proton.
    if nombre_grabacion.trim().is_empty() || es_nombre_generico(nombre_grabacion) {
        return EvidenciaDeIdentidad::SinEvidencia;
    }
    let observado_util = sesion
        .identidad
        .nombre_observado
        .as_deref()
        .filter(|n| !n.trim().is_empty())
        .filter(|n| !es_nombre_generico(n));
    let comercial_util = sesion
        .identidad
        .nombre_comercial
        .as_deref()
        .filter(|n| !n.trim().is_empty())
        .filter(|n| !es_nombre_generico(n));
    if observado_util.is_none() && comercial_util.is_none() {
        return EvidenciaDeIdentidad::SinEvidencia;
    }
    // Se prueban las dos formas normalizadas: la del ejecutable (`Palworld-Win64-Shipping`)
    // y la del nombre comercial guardado en la sesión, que es como aparece en el CSV.
    let objetivo = normalizar_nombre(nombre_grabacion);
    if objetivo.chars().count() < MIN_CARACTERES_NOMBRE_EVIDENCIA {
        return EvidenciaDeIdentidad::SinEvidencia;
    }
    let formas: Vec<String> = [observado_util, comercial_util]
        .into_iter()
        .flatten()
        .map(normalizar_nombre)
        .filter(|n| !n.is_empty())
        .collect();
    if formas.contains(&objetivo) {
        EvidenciaDeIdentidad::NombreCoincide
    } else {
        EvidenciaDeIdentidad::SinEvidencia
    }
}

/// Margen tolerado entre el nombre del CSV y la ventana del proceso.
///
/// El nombre del fichero lleva la hora de **inicio** de la grabación con resolución de
/// segundos, y `elapsed` del CSV dice cuánto duró. Con eso se reconstruye la ventana. Los
/// 60 s de holgura absorben cierres lentos, diferencias de reloj y el propio sondeo.
pub const MARGEN_ASOCIACION_SEGUNDOS: i64 = 60;

/// Mínimo de caracteres que debe tener un nombre para considerarse evidencia.
///
/// Es un umbral de la **asociación**, no de la metodología estadística: un nombre de dos
/// letras casaría con casi cualquier cosa por accidente.
const MIN_CARACTERES_NOMBRE_EVIDENCIA: usize = 3;

/// Ventana temporal de una grabación, reconstruida con lo que se sabe.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VentanaDeGrabacion {
    /// Inicio según el nombre del fichero (`YYYY-MM-DD HH:MM:SS`).
    pub inicio: Option<String>,
    /// Duración grabada, según `elapsed` del CSV.
    pub duracion_segundos: Option<f64>,
}

impl VentanaDeGrabacion {
    /// Fin estimado. `None` si falta algún dato: no se supone una duración.
    pub fn fin_estimado(&self) -> Option<String> {
        let inicio = self.inicio.as_ref()?;
        let dur = self.duracion_segundos?;
        let t = parse_fecha(inicio)?;
        Some(epoch_a_fecha(t + dur as i64))
    }
}

/// `YYYY-MM-DD HH:MM:SS` → segundos desde la época (UTC, tratando la fecha como UTC para
/// que la resta sea consistente; ambas fechas salen de la misma fuente).
pub fn parse_fecha(s: &str) -> Option<i64> {
    let s = s.trim();
    // Solo se cambia el separador entre la fecha y la hora: los guiones de la fecha y los
    // dos puntos de la hora se quedan. El nombre del CSV usa `_` entre ambas
    // (`2026-11-24_18-19-57`), y ese `_` es el único que se convierte en espacio.
    let normalizada = match s.split_once('_') {
        Some((fecha, resto)) => format!("{} {}", fecha, resto.replace('_', ":")),
        None => s.to_string(),
    };
    let s = normalizada;
    // La hora del nombre del CSV viene con guiones (`18-19-57`); la del resto de la app, con
    // dos puntos. Se aceptan las dos formas en el segundo campo.
    let (fecha, hora) = s.split_once(' ')?;
    let hora = if hora.contains('-') {
        hora.replace('-', ":")
    } else {
        hora.to_string()
    };
    let hora = hora.as_str();
    let mut fd = fecha.split('-');
    let (y, m, d) = (
        fd.next()?.parse::<i32>().ok()?,
        fd.next()?.parse::<u32>().ok()?,
        fd.next()?.parse::<u32>().ok()?,
    );
    let mut fh = hora.split(':');
    let (hh, mm) = (
        fh.next()?.parse::<u32>().ok()?,
        fh.next()?.parse::<u32>().ok()?,
    );
    // Los segundos pueden venir con fracción (`HH:MM:SS.mmm`).
    let ss = fh.next().unwrap_or("0");
    let ss = ss.split('.').next()?.parse::<u32>().ok()?;
    if !(1..=12).contains(&m) || d == 0 || d > 31 || hh > 23 || mm > 59 || ss > 60 {
        return None;
    }
    let dias = dias_desde_epoca(y, m, d);
    Some(dias * 86_400 + hh as i64 * 3_600 + mm as i64 * 60 + ss as i64)
}

/// Días desde 1970-01-01 para una fecha civil. Algoritmo de Howard Hinnant, sin tablas.
fn dias_desde_epoca(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = (y - era * 400) as i64;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era as i64 * 146_097 + doe - 719_468
}

/// Segundos desde la época → `YYYY-MM-DD HH:MM:SS`.
pub fn epoch_a_fecha(t: i64) -> String {
    let dias = t.div_euclid(86_400);
    let resto = t.rem_euclid(86_400);
    let (y, m, d) = fecha_desde_dias(dias);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        y,
        m,
        d,
        resto / 3_600,
        (resto % 3_600) / 60,
        resto % 60
    )
}

fn fecha_desde_dias(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

/// Decide si una grabación puede atribuirse a una sesión.
///
/// Se apoya en dos cosas, que **no** son intercambiables:
///
/// 1. **Identidad**: el juego de la grabación y el de la sesión tienen que poder ser el
///    mismo. Es la condición que **acredita**; sin ella no hay atribución.
/// 2. **Temporal**: la ventana de la grabación cae dentro de la vida del proceso. Solo
///    **filtra** candidatas: una grabación de hace un mes no encaja en un proceso de hace
///    una hora. No acredita nada por sí sola, aunque la holgura de 60 s sea generosa.
///
/// Antes se comprobaba únicamente el tiempo cuando el CSV llegaba sin AppID (que es
/// siempre: MangoHud no lo escribe). Una única sesión temporalmente compatible de **otro**
/// juego se atribuía, y con ella la grabación heredaba la identidad equivocada. Ahora la
/// falta de evidencia identitaria da `NoComprobable`, no `Verificada`.
/// Por qué una asociación no llega a `Verificada`.
///
/// Existe solo para que el guardado pueda preguntar «¿mejoraría con evidencia más
/// reciente?» **sin reconstruir las guardas** de [`evaluar_asociacion`]. No se
/// persiste, no sale por IPC y no cambia ningún texto: [`Asociacion::como_texto`]
/// sigue siendo la única forma de nombrar una asociación hacia fuera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Impedimento {
    /// Llegó a `Verificada`: no hay nada que una observación nueva pueda mejorar.
    Ninguno,
    /// La grabación termina después de la última vez que se vio vivo el proceso, y esa
    /// última marca es una observación real. Un escaneo **sí** puede resolverlo.
    CoberturaTemporal,
    /// Cualquier otro motivo. Ninguno se arregla observando: ni la duración
    /// desconocida, ni el arranque desconocido, ni la pérdida de visibilidad, ni una
    /// contradicción de identidad.
    Otro,
}

/// Resultado interno de evaluar una sesión contra una grabación.
///
/// `Asociacion` no es `Copy`, así que esto tampoco: se mueve, no se copia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluacion {
    pub asociacion: Asociacion,
    pub impedimento: Impedimento,
}

impl Evaluacion {
    /// Copia de `asociacion`, `impedimento` y la evidencia que la regla uso, para el
    /// diagnostico. No recalcula nada: esto es lo que la regla ya decidio.
    pub fn evidencia_de_identidad(
        sesion: &SesionDeEjecucion,
        appid_grabacion: Option<u32>,
        nombre_grabacion: &str,
    ) -> EvidenciaDeIdentidad {
        evidencia_de_identidad(sesion, appid_grabacion, nombre_grabacion)
    }
}

/// Evalúa una grabación contra una sesión y dice, además, **qué la frena**.
///
/// Es la única implementación de las reglas de asociación: [`decidir_asociacion`]
/// delega aquí y devuelve solo la asociación, con la misma firma y el mismo
/// comportamiento que antes. Así la pregunta «¿esto lo arregla un escaneo?» se
/// responde con las condiciones reales y no con una segunda copia que podría
/// desviarse.
pub fn evaluar_asociacion(
    sesion: &SesionDeEjecucion,
    appid_grabacion: Option<u32>,
    nombre_grabacion: &str,
    ventana: &VentanaDeGrabacion,
) -> Evaluacion {
    let evidencia = evidencia_de_identidad(sesion, appid_grabacion, nombre_grabacion);

    // Una contradicción de AppID cierra el caso: son ejecuciones distintas, haya o no
    // tiempo compatible. Se comprueba antes que la ventana para que el motivo sea el
    // correcto aunque falten fechas.
    if evidencia == EvidenciaDeIdentidad::AppIdContradice {
        return Evaluacion {
            asociacion: Asociacion::NoCoincide,
            impedimento: Impedimento::Otro,
        };
    }

    // Una grabación de la que no se sabe **cuándo** ocurrió no se puede contrastar con un
    // proceso, aunque la identidad coincida.
    let Some(inicio) = ventana.inicio.as_deref().and_then(parse_fecha) else {
        return Evaluacion {
            asociacion: Asociacion::NoComprobable,
            impedimento: Impedimento::Otro,
        };
    };

    match &sesion.proceso {
        Some(proc) => {
            // ---- 1. Identidad primero (C.1.A) ---------------------------------------
            //
            // Antes se comprobaba la fecha de arranque y, si faltaba, se devolvía
            // `Probable` **sin haber mirado la identidad**. Una sesión de otro juego sin
            // arranque conocido quedaba atribuible. El orden importa: sin evidencia
            // identitaria no hay atribución posible, falte lo que falte después.
            let identidad_ok = matches!(
                evidencia,
                EvidenciaDeIdentidad::AppIdCoincide | EvidenciaDeIdentidad::NombreCoincide
            );
            if !identidad_ok {
                return Evaluacion {
                    asociacion: Asociacion::NoComprobable,
                    impedimento: Impedimento::Otro,
                };
            }

            // ---- 2. Ventana temporal ------------------------------------------------
            //
            // Sin instante de arranque no hay ventana que comparar: como mucho, `Probable`,
            // que ya no acredita identidad y por tanto no promueve ningún AppID.
            let Some(arranque) = proc.inicio_del_proceso.as_deref().and_then(parse_fecha) else {
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::Otro,
                };
            };

            // Sin duración conocida no se puede afirmar que la grabación cupiera entera en
            // el proceso: **no** se sustituye por cero (una grabación con duración
            // desconocida pasaba por `Verificada` porque `fin == inicio` siempre cabía).
            // Cero, negativa y no finita se tratan como desconocidas a propósito: una
            // duración de 0 s no demuestra nada y no debe acreditar nada más que una
            // desconocida.
            let duracion = ventana
                .duracion_segundos
                .filter(|d| d.is_finite() && *d > 0.0);

            // ---- 3. ¿Hasta cuándo sabemos que la sesión estaba viva? -----------------
            //
            // El flujo habitual de Thoriapp es: el usuario graba, la grabación termina y
            // **sigue jugando**. En ese momento la sesión está abierta (`cerrada_en` es
            // `None`) y la grabación ya está completa. Rechazarla por estar abierta
            // obligaría a cerrar el juego para guardar una prueba, que no es lo que hace
            // nadie.
            //
            // Lo que permite resolverlo no es la hora actual —eso sería inventar
            // continuidad— sino la última vez que el observador **vio vivo** el proceso
            // (`ultima_observacion`). Esa marca la escribe el servicio en cada pasada que
            // confirma el proceso por `pid` + instante de arranque. No se fabrica ninguna
            // fecha de cierre: si la sesión está cerrada se usa su cierre, y si sigue
            // abierta se usa la última observación real.
            let (fin_sesion, cerrada) = match sesion.cerrada_en.as_deref().and_then(parse_fecha) {
                Some(fin) => (Some(fin), true),
                None => (
                    sesion
                        .ultima_observacion
                        .as_deref()
                        .and_then(parse_fecha),
                    false,
                ),
            };

            // La grabación tiene que empezar después del arranque (con holgura por los
            // desfases de reloj) y no después del último instante de vida conocido.
            let empieza_despues_del_arranque = inicio + MARGEN_ASOCIACION_SEGUNDOS >= arranque;
            let empieza_antes_del_fin = match fin_sesion {
                Some(fin) => inicio <= fin + MARGEN_ASOCIACION_SEGUNDOS,
                None => true,
            };
            if !(empieza_despues_del_arranque && empieza_antes_del_fin) {
                return Evaluacion {
                    asociacion: Asociacion::NoCoincide,
                    impedimento: Impedimento::Otro,
                };
            }

            // `Verificada` exige, además del tiempo, saber que la grabación **entera**
            // cabía dentro de la vida observada del proceso. Sin duración o sin ningún
            // instante de vida conocido eso no se sabe, y la respuesta honesta es
            // `Probable`.
            let Some(fin) = fin_sesion else {
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::Otro,
                };
            };
            let Some(duracion) = duracion else {
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::Otro,
                };
            };
            let Some(fin_grabacion) = fin_de_ventana(inicio, duracion) else {
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::Otro,
                };
            };
            if fin_grabacion > fin + MARGEN_ASOCIACION_SEGUNDOS {
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::Otro,
                };
            }

            // Una sesión **cerrada** con la grabación entera dentro es la evidencia más
            // firme: no depende de que el observador siguiera mirando.
            if cerrada {
                return Evaluacion {
                    asociacion: Asociacion::Verificada,
                    impedimento: Impedimento::Ninguno,
                };
            }

            // Sesión **abierta**: la ventana se apoya en la última observación real, y hay
            // dos razones para no llegar a `Verificada`.
            //
            //   1. `VisibilidadPerdida`: el proceso dejó de verse en la última pasada. No es
            //      lo mismo que «se vio vivo»: pudo cerrarse justo después. Que la grabación
            //      quepa hasta la última marca no demuestra que el proceso siguiera ahí.
            //   2. La grabación termina **después** de la última vez que se vio el proceso.
            //      Mientras el observador no vuelva a confirmarlo, no hay prueba de que
            //      siguiera vivo durante la grabación.
            //
            // En los dos casos la evidencia identitaria es buena, así que se atribuye para
            // no perder el enlace, pero no se acredita la pertenencia.
            if sesion.evidencia_proceso != EvidenciaProceso::Observada {
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::Otro,
                };
            }
            if fin_grabacion > fin {
                // Este es el único `Probable` que un escaneo puede deshacer: la
                // grabación termina después de la última vez que se vio vivo el
                // proceso, así que una observación posterior extiende la cobertura.
                return Evaluacion {
                    asociacion: Asociacion::Probable,
                    impedimento: Impedimento::CoberturaTemporal,
                };
            }
            Evaluacion {
                asociacion: Asociacion::Verificada,
                impedimento: Impedimento::Ninguno,
            }
        }
        None => {
            // Sin proceso: solo se justifica agrupar si el **AppID** de la sesión consta y
            // el nombre de la grabación casa con el observado. Una coincidencia de nombre
            // por sí sola no acredita una ejecución: devuelve `UnicaSesionDelJuego`, que
            // permite enlazar pero **no** comparar ni borrar en bloque.
            //
            // Se usa `evidencia_de_identidad`, que exige igualdad estricta, en lugar de
            // `nombres_compatibles`, cuya tolerancia a prefijos fusionaría juegos
            // distintos.
            let nombre_acredita = matches!(
                evidencia,
                EvidenciaDeIdentidad::AppIdCoincide | EvidenciaDeIdentidad::NombreCoincide
            );
            if sesion.identidad.appid.is_some() && nombre_acredita {
                Evaluacion {
                    asociacion: Asociacion::UnicaSesionDelJuego,
                    impedimento: Impedimento::Otro,
                }
            } else {
                Evaluacion {
                    asociacion: Asociacion::NoComprobable,
                    impedimento: Impedimento::Otro,
                }
            }
        }
    }
}

/// Decide la asociación de una grabación con una sesión.
///
/// Firma y comportamiento sin cambios: delega en [`evaluar_asociacion`], que es la
/// única implementación de las reglas. La variante con motivo existe para el guardado,
/// que necesita saber si un escaneo arreglaría algo antes de gastarlo.
pub fn decidir_asociacion(
    sesion: &SesionDeEjecucion,
    appid_grabacion: Option<u32>,
    nombre_grabacion: &str,
    ventana: &VentanaDeGrabacion,
) -> Asociacion {
    evaluar_asociacion(sesion, appid_grabacion, nombre_grabacion, ventana).asociacion
}

/// Fin de la ventana a partir del inicio y la duración, sin desbordar.
///
/// Devuelve `None` si la duración no es un número utilizable: el llamador la trata como
/// desconocida en vez de convertirla en cero.
fn fin_de_ventana(inicio: i64, duracion: f64) -> Option<i64> {
    if !duracion.is_finite() || duracion < 0.0 {
        return None;
    }
    let segundos = duracion.round();
    // Fuera de este rango la suma desbordaría; una grabación de 58 000 años no existe.
    if segundos > 1.0e9 {
        return None;
    }
    Some(inicio + segundos as i64)
}

// ==================== NORMALIZACIÓN DE NOMBRES ====================

/// Sufijos técnicos que MangoHud y los ejecutables añaden al nombre del juego. Es la misma
/// lista que usa `benchmarks`, aplicada aquí para poder comparar sin acoplar módulos.
const SUFIJOS_TECNICOS: &[&str] = &[
    "-win64-shipping",
    "-win32-shipping",
    "-shipping",
    "-win64",
    "-win32",
    "-x64",
    "-linux64",
    "-linux",
    "-macos",
    "-mac",
    "-client",
    "-server",
    ".x86_64",
    ".x86",
    ".exe",
    ".bin",
    ".sh",
];

/// Normaliza un nombre de juego para comparar.
///
/// Convierte a minúsculas y **elimina** espacios, guiones y guiones bajos, porque unos
/// sitios escriben `7 Days to Die`, otros `7DaysToDie` y otros `7-days-to-die`, y los tres
/// son el mismo juego. También quita el sufijo técnico (`-Win64-Shipping`, `.x86_64`).
///
/// Lo que **no** hace: decidir a qué juego pertenece el resultado. Eso es cosa de
/// [`resolver_identidad`], que exige que la coincidencia sea única.
pub fn normalizar_nombre(nombre: &str) -> String {
    let mut n = nombre.trim().to_lowercase();
    // Sufijo primero, sobre el nombre con separadores: `Palworld-Win64-Shipping`.
    for suf in SUFIJOS_TECNICOS {
        if n.ends_with(suf) {
            n.truncate(n.len() - suf.len());
            break;
        }
    }
    n.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
}

/// ¿Dos nombres pueden referirse al mismo juego?
///
/// Se compara la forma normalizada y se admite que uno empiece por el otro, pero **solo si
/// el trozo añadido no lo convierte en otro juego distinto**: se exige que el más corto
/// tenga al menos 4 caracteres y que el más largo no aporte más de 12 caracteres de cola.
/// Con eso `palworld` casa con `palworldwin64shipping` pero `doom` no casa con `doometernal`.
pub fn nombres_compatibles(a: &str, b: &str) -> bool {
    let na = normalizar_nombre(a);
    let nb = normalizar_nombre(b);
    if na.is_empty() || nb.is_empty() {
        return false;
    }
    if na == nb {
        return true;
    }
    let (corto, largo) = if na.len() <= nb.len() {
        (&na, &nb)
    } else {
        (&nb, &na)
    };
    if corto.len() < 4 || !largo.starts_with(corto.as_str()) {
        return false;
    }
    // Lo que sobra solo puede ser un sufijo de forma de ejecutable, no otro título:
    // `PalworldWin64Shipping` sí, `DoomEternal` no. Se exige que el resto empiece por una
    // palabra técnica conocida; si no, serían dos juegos distintos que comparten prefijo.
    let resto = &largo[corto.len()..];
    const CONTINUACIONES: &[&str] = &[
        "win64",
        "win32",
        "shipping",
        "x64",
        "x86",
        "linux",
        "macos",
        "mac",
        "client",
        "server",
        "shippingexe",
        "bg",
        "game",
    ];
    CONTINUACIONES.iter().any(|c| resto.starts_with(c))
}

/// Resuelve la identidad del juego cruzando las evidencias disponibles.
///
/// Reglas, en orden de fuerza:
///
/// 1. **Entorno del proceso**: si `SteamAppId` y `SteamGameId` coinciden, manda ese AppID.
///    Si discrepan, no se elige: queda ambiguo con los dos candidatos.
/// 2. **Ejecutable**: si la ruta está dentro de `steamapps/common/<installdir>` y ese
///    installdir es **de un solo** juego instalado, se toma su AppID.
/// 3. **Nombre**: si el nombre normalizado casa con **un único** juego de la biblioteca,
///    es `InferidoPorNombre` (una inferencia, no una observación).
/// 4. Varias coincidencias → `Ambiguo`. Ninguna → `Desconocido`.
///
/// El juego abierto en la interfaz **no** entra aquí: no es evidencia.
/// Resuelve la identidad de un juego a partir de la evidencia observada.
///
/// `catalogo` es el catálogo multi-lanzador (Steam + Lutris + Heroic + Heronite), ya
/// cacheado. Es el parámetro que faltaba: sin él, esta función **solo** entendía Steam, y un
/// juego de Lutris o Heronite quedaba sin identificar por mucho que el catálogo lo conociera.
/// Se pasa como `&[EntradaDeCatalogo]` y no se lee de la caché aquí dentro, para que la
/// función siga siendo pura y probable con datos de un equipo real.
pub fn resolver_identidad(
    nombre_observado: Option<&str>,
    rasgos: Option<&RasgosDeProceso>,
    biblioteca: &[JuegoDeBiblioteca],
) -> IdentidadDeSesion {
    resolver_identidad_con_catalogo(nombre_observado, rasgos, biblioteca, &[])
}

/// Igual que `resolver_identidad`, con el catálogo multi-lanzador disponible.
///
/// El orden de las vías no es casual: primero lo que el proceso **declara** (AppID y carpeta
/// de Steam), y solo después el catálogo. Cuando la evidencia directa habla, manda.
pub fn resolver_identidad_con_catalogo(
    nombre_observado: Option<&str>,
    rasgos: Option<&RasgosDeProceso>,
    biblioteca: &[JuegoDeBiblioteca],
    catalogo: &[crate::evidencia_proceso::EntradaDeCatalogo],
) -> IdentidadDeSesion {
    let mut evidencia: Vec<String> = Vec::new();
    let nombre = nombre_observado.map(|n| n.to_string());

    // 1. Entorno del proceso.
    if let Some(env) = rasgos.and_then(|r| r.appid_del_entorno.as_ref()) {
        if !env.vacia() {
            match env.appid_consensuado() {
                Ok(Some(id)) => {
                    evidencia.push(format!("SteamAppId y SteamGameId coinciden en {}", id));
                    // El AppID dice **qué** juego es; el título lo pone el catálogo. Antes se
                    // devolvía sin nombre y el nombre se rellenaba después en el servicio.
                    // Al dejar de pisarlo allí, un juego de Steam se quedaba sin título y la
                    // interfaz mostraba «juego sin identificar»: esa fue la regresión.
                    //
                    // Se resuelve aquí, con el **mismo** catálogo y el mismo criterio con el
                    // que se resuelven los juegos externos: no hay un segundo motor.
                    let nombre_comercial = catalogo
                        .iter()
                        .find(|e| e.id_plataforma.as_deref() == Some(id.to_string().as_str()))
                        .map(|e| e.titulo.clone());
                    if let Some(t) = &nombre_comercial {
                        evidencia.push(format!("el catálogo llama a ese AppID «{}»", t));
                    }
                    return IdentidadDeSesion {
                        appid: Some(id),
                        origen: OrigenAppId::EntornoDelProceso,
                        candidatos: vec![id],
                        nombre_observado: nombre,
                        nombre_comercial,
                        evidencia,
                    };
                }
                Ok(None) => {}
                Err((a, g)) => {
                    // Contradicción: se conservan los dos, no se elige.
                    evidencia.push(format!(
                        "SteamAppId={:?} y SteamGameId={:?} no coinciden",
                        a, g
                    ));
                    let mut cands: Vec<u32> = [a, g]
                        .iter()
                        .flatten()
                        .filter_map(|v| v.trim().parse::<u32>().ok())
                        .collect();
                    cands.sort_unstable();
                    cands.dedup();
                    return IdentidadDeSesion {
                        appid: None,
                        origen: OrigenAppId::Desconocido,
                        candidatos: cands,
                        nombre_observado: nombre,
                        nombre_comercial: None,
                        evidencia,
                    };
                }
            }
        }
    }

    // 2. Directorio de instalación del ejecutable.
    if let Some(ruta) = rasgos.and_then(|r| r.ruta_ejecutable.as_deref()) {
        if let Some(installdir) = installdir_de_ruta(ruta) {
            let coincidencias: Vec<&JuegoDeBiblioteca> = biblioteca
                .iter()
                .filter(|j| {
                    j.installdir
                        .as_deref()
                        .map(|d| normalizar_nombre(d) == normalizar_nombre(&installdir))
                        .unwrap_or(false)
                })
                .collect();
            match coincidencias.as_slice() {
                [unico] => {
                    evidencia.push(format!(
                        "el ejecutable está en steamapps/common/{}",
                        installdir
                    ));
                    return IdentidadDeSesion {
                        appid: Some(unico.appid),
                        origen: OrigenAppId::DirectorioDeInstalacion,
                        candidatos: vec![unico.appid],
                        nombre_observado: nombre,
                        nombre_comercial: None,
                        evidencia,
                    };
                }
                [] => {}
                varios => {
                    let mut cands: Vec<u32> = varios.iter().map(|j| j.appid).collect();
                    cands.sort_unstable();
                    evidencia.push(format!("varios juegos comparten la carpeta {}", installdir));
                    return IdentidadDeSesion {
                        appid: None,
                        origen: OrigenAppId::Desconocido,
                        candidatos: cands,
                        nombre_observado: nombre,
                        nombre_comercial: None,
                        evidencia,
                    };
                }
            }
        }
    }

    // 3 y 4. Por nombre, exigiendo coincidencia única.
    let candidato_nombre = nombre
        .as_deref()
        .or_else(|| rasgos.and_then(|r| r.ejecutable.as_deref()));

    if let Some(n) = candidato_nombre {
        let mut cands: Vec<u32> = biblioteca
            .iter()
            .filter(|j| nombres_compatibles(&j.nombre, n))
            .map(|j| j.appid)
            .collect();
        cands.sort_unstable();
        cands.dedup();
        match cands.as_slice() {
            [unico] => {
                evidencia.push(format!(
                    "el nombre {:?} coincide con un único juego de la biblioteca",
                    n
                ));
                return IdentidadDeSesion {
                    appid: Some(*unico),
                    origen: OrigenAppId::InferidoPorNombre,
                    candidatos: vec![*unico],
                    nombre_observado: nombre,
                    nombre_comercial: None,
                    evidencia,
                };
            }
            [] => {
                evidencia.push(format!(
                    "ningún juego de la biblioteca coincide con {:?}",
                    n
                ));
            }
            varios => {
                evidencia.push(format!(
                    "{:?} coincide con {} juegos: no se elige",
                    n,
                    varios.len()
                ));
                return IdentidadDeSesion {
                    appid: None,
                    origen: OrigenAppId::Desconocido,
                    candidatos: cands,
                    nombre_observado: nombre,
                    nombre_comercial: None,
                    evidencia,
                };
            }
        }
    }

    // 5. Catálogo multi-lanzador: carpeta declarada, prefijo de Wine y ejecutable.
    //
    // Es la única vía que puede identificar un juego que no es de Steam. Devuelve identidad
    // real (no solo el nombre comercial) usando el identificador estable del lanzador.
    if !catalogo.is_empty() {
        let mut coincidencias: Vec<&crate::evidencia_proceso::EntradaDeCatalogo> = Vec::new();

        // 5a. Por la carpeta que el propio proceso declara.
        if let Some(carpeta) = rasgos.and_then(|r| r.carpeta_declarada.as_deref()) {
            coincidencias = catalogo
                .iter()
                .filter(|e| {
                    e.install_dir
                        .as_deref()
                        .map(|d| crate::evidencia_proceso::misma_carpeta(d, carpeta))
                        .unwrap_or(false)
                })
                .collect();
            if !coincidencias.is_empty() {
                evidencia.push(format!(
                    "la carpeta declarada {:?} coincide con el catálogo",
                    carpeta
                ));
            }
        }

        // 5b. Por el prefijo de Wine, solo si la carpeta no decidió.
        if coincidencias.is_empty() {
            if let Some(prefijo) = rasgos.and_then(|r| r.wine_prefix.as_deref()) {
                coincidencias = catalogo
                    .iter()
                    .filter(|e| e.comparte_prefijo(prefijo) == Some(true))
                    .collect();
                if !coincidencias.is_empty() {
                    evidencia.push(format!(
                        "el prefijo de Wine {:?} coincide con el catálogo",
                        prefijo
                    ));
                }
            }
        }

        // 5b bis. Por el directorio de trabajo del proceso.
        //
        // Es la vía de los juegos que arrancan por un intérprete. En el árbol real de
        // Starsector (`lutris-wrapper` → `starsector.sh` → `java`) ninguno de los tres
        // procesos nombra el juego ni lleva variables del lanzador; lo único que los sitúa es
        // que trabajan en la carpeta del juego. Sin esta vía no hay con qué identificarlos.
        if coincidencias.is_empty() {
            if let Some(cwd) = rasgos.and_then(|r| r.cwd.as_deref()) {
                let c = cwd.trim_end_matches('/');
                coincidencias = catalogo
                    .iter()
                    .filter(|e| {
                        [e.install_dir.as_deref(), e.exec.as_deref()]
                            .into_iter()
                            .flatten()
                            .filter_map(crate::evidencia_proceso::ruta_padre)
                            .any(|padre| padre.trim_end_matches('/') == c)
                    })
                    .collect();
                if !coincidencias.is_empty() {
                    evidencia.push(format!(
                        "el directorio de trabajo {:?} es la carpeta del juego en el catálogo",
                        cwd
                    ));
                }
            }
        }

        // 5c. Por el ejecutable configurado del lanzador.
        if coincidencias.is_empty() {
            if let Some(exe) = rasgos
                .and_then(|r| r.ejecutable_del_juego.as_deref())
                .or(nombre.as_deref())
            {
                coincidencias = catalogo
                    .iter()
                    .filter(|e| {
                        e.exec
                            .as_deref()
                            .map(|c| crate::evidencia_proceso::mismo_ejecutable(c, exe))
                            .unwrap_or(false)
                    })
                    .collect();
                if !coincidencias.is_empty() {
                    evidencia.push(format!(
                        "el ejecutable {:?} es el configurado en el catálogo",
                        exe
                    ));
                }
            }
        }

        match coincidencias.as_slice() {
            [] => {}
            [unica] => {
                // Puede ser el mismo juego en dos lanzadores: se agrupa por título, que es
                // la identidad compartida, en vez de por identificador de plataforma.
                return IdentidadDeSesion {
                    appid: None,
                    origen: OrigenAppId::CatalogoDeLanzador,
                    candidatos: Vec::new(),
                    nombre_observado: nombre,
                    nombre_comercial: Some(unica.titulo.clone()),
                    evidencia,
                };
            }
            varias => {
                // Si todas son el mismo juego (Steam + Lutris), no hay ambigüedad.
                let mismo = varias
                    .iter()
                    .all(|e| normalizar_nombre(&e.titulo) == normalizar_nombre(&varias[0].titulo));
                if mismo {
                    return IdentidadDeSesion {
                        appid: None,
                        origen: OrigenAppId::CatalogoDeLanzador,
                        candidatos: Vec::new(),
                        nombre_observado: nombre,
                        nombre_comercial: Some(varias[0].titulo.clone()),
                        evidencia,
                    };
                }
                evidencia.push(format!(
                    "{} juegos del catálogo coinciden: no se elige",
                    varias.len()
                ));
            }
        }
    }

    IdentidadDeSesion {
        appid: None,
        origen: OrigenAppId::Desconocido,
        candidatos: Vec::new(),
        nombre_observado: nombre,
        nombre_comercial: None,
        evidencia,
    }
}

/// Extrae `installdir` de una ruta tipo `.../steamapps/common/<dir>/.../juego.exe`.
fn installdir_de_ruta(ruta: &str) -> Option<String> {
    let partes: Vec<&str> = ruta.split('/').collect();
    let pos = partes.iter().position(|p| *p == "common")?;
    // Se exige que justo antes esté `steamapps`, para no confundirlo con otra `common`.
    if pos == 0 || partes[pos - 1] != "steamapps" {
        return None;
    }
    partes.get(pos + 1).map(|s| s.to_string())
}

// ==================== PERSISTENCIA ====================

/// Lo que se guarda en disco de las sesiones.
///
/// Se limita en tamaño: las sesiones no crecen sin fin. Se conservan las más recientes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SesionesData {
    /// Versión del esquema. Ausente en los ficheros de la primera versión.
    #[serde(default)]
    pub version: Option<u32>,
    #[serde(default)]
    pub sesiones: Vec<SesionDeEjecucion>,
    /// Preferencia del usuario sobre el observador de procesos.
    ///
    /// `None` = nunca lo ha decidido (instalación nueva), y entonces manda el valor por
    /// defecto, que es **desactivado**. Se guarda la ausencia en vez de un `false` para poder
    /// distinguir «nunca eligió» de «eligió apagarlo»: es justo lo que no se podía saber
    /// cuando el observador se activaba solo al arrancar.
    #[serde(default)]
    pub observador_activo: Option<bool>,
}

impl SesionesData {
    /// ¿Debe arrancar activo el observador?
    ///
    /// Solo si el usuario lo dejó explícitamente activado. En una instalación nueva no hay
    /// preferencia guardada, y mirar `/proc` sin que nadie lo haya pedido no es aceptable.
    pub fn observador_deberia_estar_activo(&self) -> bool {
        self.observador_activo.unwrap_or(false)
    }
}

/// Máximo de sesiones guardadas. Más allá de esto se descartan las cerradas más antiguas.
pub const MAX_SESIONES: usize = 100;

/// Recorta la lista conservando las más recientes y, a igualdad, las abiertas.
pub fn recortar_sesiones(sesiones: &mut Vec<SesionDeEjecucion>) {
    if sesiones.len() <= MAX_SESIONES {
        return;
    }
    // Abiertas primero (nunca se tiran), luego por fecha de apertura descendente.
    sesiones.sort_by(|a, b| {
        b.esta_abierta()
            .cmp(&a.esta_abierta())
            .then_with(|| b.abierta_en.cmp(&a.abierta_en))
    });
    sesiones.truncate(MAX_SESIONES);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ahora() -> &'static str {
        "2026-11-24 19:00:00"
    }

    // ---------- fechas ----------

    #[test]
    fn las_fechas_van_y_vuelven() {
        let casos = [
            "1970-01-01 00:00:00",
            "2026-11-24 18:19:57",
            "2000-02-29 12:00:00",
            "2026-01-01 00:00:00",
        ];
        for c in casos {
            let t = parse_fecha(c).unwrap();
            assert_eq!(epoch_a_fecha(t), c, "ida y vuelta de {:?}", c);
        }
    }

    #[test]
    fn la_fecha_del_csv_se_entiende_con_guion_bajo() {
        let a = parse_fecha("2026-11-24_18-19-57").unwrap();
        let b = parse_fecha("2026-11-24 18:19:57").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn una_fecha_imposible_no_se_acepta() {
        assert!(parse_fecha("2026-13-01 00:00:00").is_none());
        assert!(parse_fecha("2026-01-01 25:00:00").is_none());
        assert!(parse_fecha("basura").is_none());
        assert!(parse_fecha("").is_none());
    }

    #[test]
    fn el_fin_estimado_necesita_los_dos_datos() {
        let mut v = VentanaDeGrabacion {
            inicio: Some("2026-11-24 18:19:57".into()),
            duracion_segundos: Some(60.0),
        };
        assert_eq!(v.fin_estimado().as_deref(), Some("2026-11-24 18:20:57"));
        // Sin duración no se inventa el final.
        v.duracion_segundos = None;
        assert!(v.fin_estimado().is_none());
    }

    // ---------- normalización ----------

    #[test]
    fn los_tres_formatos_de_7_days_to_die_coinciden() {
        // El defecto que motivó esta función: la biblioteca dice "7 Days to Die" y el CSV
        // dice "7DaysToDie"; sin normalizar los separadores no casaban.
        let a = normalizar_nombre("7DaysToDie");
        assert_eq!(a, "7daystodie");
        assert_eq!(normalizar_nombre("7 Days to Die"), a);
        assert_eq!(normalizar_nombre("7-days-to-die"), a);
        assert!(nombres_compatibles("7DaysToDie", "7 Days to Die"));
        assert!(nombres_compatibles("7DaysToDie.x86_64", "7 Days to Die"));
    }

    #[test]
    fn palworld_casa_aunque_lleve_sufijo_de_ejecutable() {
        assert!(nombres_compatibles("Palworld-Win64-Shipping", "Palworld"));
        assert!(nombres_compatibles("Palworld.exe", "Palworld"));
        assert_eq!(normalizar_nombre("Palworld-Win64-Shipping"), "palworld");
    }

    #[test]
    fn nombres_cortos_no_casan_por_prefijo() {
        // "doom" y "doometernal" son juegos distintos: el prefijo solo vale si el trozo
        // que sobra parece un sufijo técnico, no otro título.
        assert!(!nombres_compatibles("doom", "doometernal"));
        assert!(!nombres_compatibles("d", "doom"));
        assert!(!nombres_compatibles("", ""));
    }

    // ---------- entorno ----------

    #[test]
    fn steam_app_id_y_game_id_que_coinciden_dan_un_appid() {
        let e = EvidenciaAppId {
            steam_app_id: Some("251570".into()),
            steam_game_id: Some("251570".into()),
        };
        assert_eq!(e.appid_consensuado(), Ok(Some(251570)));
    }

    #[test]
    fn si_las_dos_variables_discrepan_no_se_elige() {
        let e = EvidenciaAppId {
            steam_app_id: Some("753".into()),     // el cliente
            steam_game_id: Some("251570".into()), // el juego
        };
        assert!(e.appid_consensuado().is_err());
    }

    #[test]
    fn con_una_sola_variable_se_usa_esa() {
        let e = EvidenciaAppId {
            steam_app_id: None,
            steam_game_id: Some("251570".into()),
        };
        assert_eq!(e.appid_consensuado(), Ok(Some(251570)));
    }

    // ---------- resolución de identidad ----------

    fn biblioteca() -> Vec<JuegoDeBiblioteca> {
        vec![
            JuegoDeBiblioteca {
                appid: 251570,
                nombre: "7 Days to Die".into(),
                installdir: Some("7 Days To Die".into()),
            },
            JuegoDeBiblioteca {
                appid: 1623730,
                nombre: "Palworld".into(),
                installdir: Some("Palworld".into()),
            },
            JuegoDeBiblioteca {
                appid: 1091500,
                nombre: "Cyberpunk 2077".into(),
                installdir: Some("Cyberpunk 2077".into()),
            },
        ]
    }

    #[test]
    fn el_entorno_manda_sobre_el_nombre() {
        let rasgos = RasgosDeProceso {
            pid: 10,
            ejecutable: Some("Palworld-Win64-Shipping.exe".into()),
            appid_del_entorno: Some(EvidenciaAppId {
                steam_app_id: Some("1623730".into()),
                steam_game_id: Some("1623730".into()),
            }),
            ..Default::default()
        };
        let id = resolver_identidad(
            Some("Palworld-Win64-Shipping"),
            Some(&rasgos),
            &biblioteca(),
        );
        assert_eq!(id.appid, Some(1623730));
        assert_eq!(id.origen, OrigenAppId::EntornoDelProceso);
        assert!(
            id.es_observada(),
            "leerlo del proceso sí es observación directa"
        );
    }

    #[test]
    fn un_entorno_contradictorio_deja_la_identidad_ambigua() {
        let rasgos = RasgosDeProceso {
            pid: 11,
            appid_del_entorno: Some(EvidenciaAppId {
                steam_app_id: Some("753".into()),
                steam_game_id: Some("251570".into()),
            }),
            ..Default::default()
        };
        let id = resolver_identidad(Some("7DaysToDie"), Some(&rasgos), &biblioteca());
        assert_eq!(id.appid, None, "no se elige uno de los dos");
        assert!(id.es_ambigua());
        assert_eq!(id.candidatos, vec![753, 251570]);
    }

    #[test]
    fn la_carpeta_de_instalacion_resuelve_sin_entorno() {
        let rasgos = RasgosDeProceso {
            pid: 12,
            ruta_ejecutable: Some(
                "/home/x/.local/share/Steam/steamapps/common/Palworld/Palworld.exe".into(),
            ),
            ..Default::default()
        };
        let id = resolver_identidad(Some("Palworld"), Some(&rasgos), &biblioteca());
        assert_eq!(id.appid, Some(1623730));
        assert_eq!(id.origen, OrigenAppId::DirectorioDeInstalacion);
    }

    #[test]
    fn una_coincidencia_unica_por_nombre_es_solo_inferida() {
        let id = resolver_identidad(Some("7DaysToDie"), None, &biblioteca());
        assert_eq!(id.appid, Some(251570));
        assert_eq!(id.origen, OrigenAppId::InferidoPorNombre);
        assert!(!id.es_observada(), "inferir no es observar");
    }

    #[test]
    fn varios_juegos_parecidos_dejan_la_identidad_ambigua() {
        let biblio = vec![
            JuegoDeBiblioteca {
                appid: 1,
                nombre: "Doom".into(),
                installdir: None,
            },
            JuegoDeBiblioteca {
                appid: 2,
                nombre: "Doom Eternal".into(),
                installdir: None,
            },
        ];
        // Exactamente "Doom" casa con uno: se admite, pero como inferencia.
        let id = resolver_identidad(Some("Doom"), None, &biblio);
        assert_eq!(id.appid, Some(1));
        assert_eq!(id.origen, OrigenAppId::InferidoPorNombre);

        // Y "DoomEternal" es el otro: el prefijo compartido no confunde.
        let id2 = resolver_identidad(Some("DoomEternal"), None, &biblio);
        assert_eq!(id2.appid, Some(2));

        // Un nombre que no es ninguno no resuelve, y «no encontrarlo» no es ambigüedad.
        let id3 = resolver_identidad(Some("JuegoRaro"), None, &biblio);
        assert_eq!(id3.appid, None);
        assert!(!id3.es_ambigua(), "no encontrarlo no es ambigüedad");
    }

    #[test]
    fn sin_evidencia_no_se_inventa_el_juego_abierto() {
        // El caso prohibido: hay un juego seleccionado en la interfaz, pero nada que
        // demuestre que la grabación sea suya.
        let id = resolver_identidad(Some("JuegoDesconocido"), None, &biblioteca());
        assert_eq!(id.appid, None);
        assert_eq!(id.origen, OrigenAppId::Desconocido);
    }

    // ---------- asociación ----------

    fn sesion_con_proceso(arranque: &str, fin: Option<&str>) -> SesionDeEjecucion {
        let mut s = SesionDeEjecucion::observada(
            "s1".into(),
            RasgosDeProceso {
                pid: 100,
                inicio_del_proceso: Some(arranque.into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(251570, OrigenAppId::EntornoDelProceso),
            arranque,
        );
        s.cerrada_en = fin.map(|f| f.to_string());
        if let Some(f) = fin {
            s.ultima_observacion = Some(f.to_string());
        }
        s
    }

    fn ventana(inicio: &str, dur: f64) -> VentanaDeGrabacion {
        VentanaDeGrabacion {
            inicio: Some(inicio.into()),
            duracion_segundos: Some(dur),
        }
    }

    #[test]
    fn una_grabacion_dentro_del_proceso_se_verifica() {
        let s = sesion_con_proceso("2026-11-24 18:00:00", Some("2026-11-24 18:30:00"));
        let a = decidir_asociacion(
            &s,
            Some(251570),
            "7DaysToDie",
            &ventana("2026-11-24 18:10:00", 60.0),
        );
        assert_eq!(a, Asociacion::Verificada);
    }

    #[test]
    fn una_grabacion_muy_posterior_no_se_atribuye() {
        // El juego estuvo abierto a las 18:00 y la grabación es de dos horas después.
        let s = sesion_con_proceso("2026-11-24 18:00:00", Some("2026-11-24 18:30:00"));
        let a = decidir_asociacion(
            &s,
            Some(251570),
            "7DaysToDie",
            &ventana("2026-11-24 20:00:00", 60.0),
        );
        assert_eq!(a, Asociacion::NoCoincide);
    }

    #[test]
    fn una_grabacion_anterior_al_arranque_no_se_atribuye() {
        let s = sesion_con_proceso("2026-11-24 18:00:00", None);
        let a = decidir_asociacion(
            &s,
            Some(251570),
            "7DaysToDie",
            &ventana("2026-11-24 17:00:00", 60.0),
        );
        assert_eq!(a, Asociacion::NoCoincide);
    }

    #[test]
    fn un_juego_distinto_no_se_atribuye_aunque_coincida_la_hora() {
        let s = sesion_con_proceso("2026-11-24 18:00:00", Some("2026-11-24 18:30:00"));
        let a = decidir_asociacion(
            &s,
            Some(1623730),
            "Palworld",
            &ventana("2026-11-24 18:10:00", 60.0),
        );
        assert_eq!(a, Asociacion::NoCoincide);
    }

    #[test]
    fn sin_proceso_solo_se_agrupa_si_el_nombre_encaja() {
        let s = SesionDeEjecucion::agrupada(
            "g1".into(),
            IdentidadDeSesion {
                appid: Some(251570),
                origen: OrigenAppId::InferidoPorNombre,
                candidatos: vec![251570],
                nombre_observado: Some("7DaysToDie".into()),
                nombre_comercial: None,
                evidencia: vec![],
            },
            ahora(),
        );
        assert_eq!(
            decidir_asociacion(
                &s,
                None,
                "7DaysToDie",
                &ventana("2026-11-24 18:10:00", 60.0)
            ),
            Asociacion::UnicaSesionDelJuego
        );
        assert_eq!(
            decidir_asociacion(&s, None, "Palworld", &ventana("2026-11-24 18:10:00", 60.0)),
            Asociacion::NoComprobable
        );
    }

    #[test]
    fn sin_ventana_no_hay_atribucion_automatica() {
        let s = sesion_con_proceso("2026-11-24 18:00:00", None);
        let v = VentanaDeGrabacion::default();
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::NoComprobable
        );
    }

    // ---------- evidencia de proceso ----------

    #[test]
    fn la_invisibilidad_no_permite_decir_que_no_corre() {
        // El caso Docker: no se ve el proceso del anfitrión. Eso NO es «no está corriendo».
        assert!(!EvidenciaProceso::SinVisibilidad.permite_afirmar_que_no_corre());
        assert!(!EvidenciaProceso::SinPermisos.permite_afirmar_que_no_corre());
        assert!(!EvidenciaProceso::NoObservada.permite_afirmar_que_no_corre());
        assert!(EvidenciaProceso::Terminada.permite_afirmar_que_no_corre());
    }

    #[test]
    fn la_clave_del_proceso_usa_pid_y_arranque() {
        let p = ProcesoObservado {
            pid: 42,
            inicio_del_proceso: Some("2026-11-24 18:00:00".into()),
            ..Default::default()
        };
        assert_eq!(p.clave(), "42@2026-11-24 18:00:00");

        // Sin instante de arranque se dice que falta, no se inventa: el PID solo no
        // distingue dos ejecuciones distintas.
        let sin = ProcesoObservado {
            pid: 42,
            ..Default::default()
        };
        assert_eq!(sin.clave(), "42@desconocido");
    }

    // ---------- sesión ----------

    #[test]
    fn la_configuracion_posterior_al_arranque_se_marca() {
        let cfg = ConfiguracionCapturada {
            comando_confirmado: None,
            perfil: None,
            revision_motor: None,
            opciones_steam: None,
            capturado_en: "2026-11-24 18:05:00".into(),
            juego: None,
            posterior_al_arranque: true,
            modo_proton: None,
            cambios_sin_guardar: None,
        };
        // La marca existe para que la interfaz no lo llame "comando de arranque".
        assert!(cfg.posterior_al_arranque);
        assert!(cfg.revision_motor.is_none(), "no se inventa revisión");
    }

    #[test]
    fn una_sesion_agrupada_no_se_presenta_como_observada() {
        let s = SesionDeEjecucion::agrupada("g".into(), IdentidadDeSesion::desconocida(), ahora());
        assert_eq!(s.tipo, TipoDeSesion::AgrupadaSinProceso);
        assert!(!s.esta_abierta());
        assert!(s.proceso.is_none());
    }

    #[test]
    fn las_sesiones_se_recortan_conservando_las_abiertas() {
        let mut lista: Vec<SesionDeEjecucion> = (0..MAX_SESIONES + 20)
            .map(|i| {
                let mut s = SesionDeEjecucion::agrupada(
                    format!("s{}", i),
                    IdentidadDeSesion::desconocida(),
                    &format!("2026-01-01 00:{:02}:00", i % 60),
                );
                s.evidencia_proceso = EvidenciaProceso::Terminada;
                s.cerrada_en = Some("2026-01-02 00:00:00".into());
                s
            })
            .collect();
        // Una abierta al final, que no debe perderse.
        let mut abierta = SesionDeEjecucion::observada(
            "viva".into(),
            RasgosDeProceso::default(),
            IdentidadDeSesion::desconocida(),
            "2020-01-01 00:00:00",
        );
        abierta.evidencia_proceso = EvidenciaProceso::Observada;
        lista.push(abierta);

        recortar_sesiones(&mut lista);
        assert_eq!(lista.len(), MAX_SESIONES);
        assert!(
            lista.iter().any(|s| s.id == "viva"),
            "las abiertas se conservan"
        );
    }
}

// ==================== 5.4.3.C.1.A: evidencia de identidad ====================
//
// La asociación deja de ser una cuestión de proximidad temporal. Para atribuir una
// grabación se exige **evidencia de que es ese juego**. Estas pruebas fijan la regla.

#[cfg(test)]
mod pruebas_evidencia_de_identidad {
    use super::*;

    /// **Casos límite de evidencia** (punto 6 de la ronda C.1.A).
    ///
    /// AppID cero equivale a «no consta» en los dos lados: no se toma como un número que
    /// pueda coincidir ni contradecir.
    #[test]
    fn appid_cero_no_es_evidencia_en_ningun_lado() {
        // Cero en la grabación y sin AppID en la sesión: cae a nombre, y el nombre no casa.
        let s = sesion(None, "otro-juego", None);
        assert_eq!(
            evidencia_de_identidad(&s, Some(0), "7DaysToDie"),
            EvidenciaDeIdentidad::SinEvidencia
        );

        // Cero en la grabación **no** contradice el AppID de la sesión: cae a nombre.
        let s = sesion(Some(251570), "7DaysToDie", None);
        assert_eq!(
            evidencia_de_identidad(&s, Some(0), "7DaysToDie"),
            EvidenciaDeIdentidad::NombreCoincide
        );

        // Y con AppID en los dos lados, el número manda.
        assert_eq!(
            evidencia_de_identidad(&s, Some(251570), "otro-nombre"),
            EvidenciaDeIdentidad::AppIdCoincide
        );
    }

    /// El nombre **comercial** vale cuando el observado es genérico. Es lo que permite casar
    /// el CSV (`7DaysToDie`) con una sesión cuyo ejecutable es un envoltorio.
    #[test]
    fn el_nombre_comercial_cubre_un_nombre_observado_generico() {
        // El proceso observado es un envoltorio: por sí solo no identifica nada.
        let s = sesion(None, "wine", Some("7 Days to Die"));
        assert_eq!(
            evidencia_de_identidad(&s, None, "7DaysToDie"),
            EvidenciaDeIdentidad::NombreCoincide,
            "el nombre comercial sostiene la evidencia cuando el observado es genérico"
        );

        // Sin nombre comercial, un genérico no es evidencia.
        let s = sesion(None, "wine", None);
        assert_eq!(
            evidencia_de_identidad(&s, None, "7DaysToDie"),
            EvidenciaDeIdentidad::SinEvidencia
        );
    }

    /// Coincidir por **nombre** no es lo mismo que **observar** el AppID: el nombre es una
    /// evidencia más débil y no convierte el origen en observación directa.
    #[test]
    fn coincidencia_por_nombre_no_equivale_a_observacion_directa() {
        let mut s = sesion(None, "7DaysToDie", None);
        s.identidad.origen = OrigenAppId::Desconocido;
        assert_eq!(
            evidencia_de_identidad(&s, None, "7DaysToDie"),
            EvidenciaDeIdentidad::NombreCoincide
        );
        assert!(
            !s.identidad.origen.es_observacion_directa(),
            "el nombre no convierte el origen en una observación del proceso"
        );
    }

    fn sesion(
        appid: Option<u32>,
        observado: &str,
        comercial: Option<&str>,
    ) -> SesionDeEjecucion {
        let mut s = SesionDeEjecucion::observada(
            "s1".into(),
            RasgosDeProceso {
                pid: 100,
                inicio_del_proceso: Some("2026-11-30 14:56:52".into()),
                ..Default::default()
            },
            IdentidadDeSesion {
                appid,
                origen: OrigenAppId::EntornoDelProceso,
                candidatos: Vec::new(),
                nombre_observado: Some(observado.to_string()),
                nombre_comercial: comercial.map(|c| c.to_string()),
                evidencia: Vec::new(),
            },
            "2026-11-30 14:56:52",
        );
        s.cerrada_en = Some("2026-11-30 15:00:00".into());
        s.ultima_observacion = Some("2026-11-30 15:00:00".into());
        s
    }

    /// Ventana de grabación de las pruebas de asociación. Se declara aquí porque el helper
    /// homónimo vive en otro módulo de pruebas y no es accesible desde este.
    fn ventana(inicio: &str, dur: Option<f64>) -> VentanaDeGrabacion {
        VentanaDeGrabacion {
            inicio: Some(inicio.into()),
            duracion_segundos: dur,
        }
    }

    /// El AppID manda sobre el nombre: si los dos existen y no coinciden, no es ese juego.
    #[test]
    fn el_appid_distinto_contradice_aunque_el_nombre_coincida() {
        let s = sesion(Some(251570), "7DaysToDie.exe", Some("7 Days to Die"));
        assert_eq!(
            evidencia_de_identidad(&s, Some(4623570), "7 Days to Die"),
            EvidenciaDeIdentidad::AppIdContradice,
            "un nombre igual no tapa un AppID distinto"
        );
    }

    #[test]
    fn el_appid_igual_es_evidencia_aunque_el_nombre_no_se_parezca() {
        let s = sesion(Some(251570), "7DaysToDie.exe", None);
        assert_eq!(
            evidencia_de_identidad(&s, Some(251570), "cualquier cosa"),
            EvidenciaDeIdentidad::AppIdCoincide
        );
    }

    /// El caso real de la Prueba 1: el CSV no trae AppID (`appid: 0`) pero el juego
    /// observado es el mismo. La evidencia es el nombre, que sí consta en la sesión.
    #[test]
    fn sin_appid_en_la_grabacion_manda_el_nombre_observado() {
        let s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        assert_eq!(
            evidencia_de_identidad(&s, None, "7DaysToDie"),
            EvidenciaDeIdentidad::NombreCoincide
        );
        // Y también por el nombre comercial, que es como aparece en el CSV.
        assert_eq!(
            evidencia_de_identidad(&s, None, "7 Days to Die"),
            EvidenciaDeIdentidad::NombreCoincide
        );
    }

    /// Un envoltorio no es evidencia: casi cualquier juego corre bajo `wine` o `proton`.
    #[test]
    fn un_nombre_generico_no_es_evidencia() {
        let s = sesion(Some(0), "wine", Some("wine"));
        assert_eq!(
            evidencia_de_identidad(&s, None, "Palworld"),
            EvidenciaDeIdentidad::SinEvidencia
        );
        // Ni siquiera si la grabación también se llama igual que el envoltorio.
        assert_eq!(
            evidencia_de_identidad(&s, None, "wine"),
            EvidenciaDeIdentidad::SinEvidencia
        );
        assert!(es_nombre_generico("Proton"));
        assert!(es_nombre_generico("Steam"));
        assert!(!es_nombre_generico("Palworld"));
    }

    /// Un nombre distinto no es evidencia. La tolerancia de `nombres_compatibles` (que es
    /// de presentación) **no** se usa aquí: emparejaría juegos que solo comparten prefijo.
    #[test]
    fn el_nombre_distinto_no_es_evidencia() {
        let s = sesion(Some(251570), "Deskrawl", Some("Deskrawl"));
        assert_eq!(
            evidencia_de_identidad(&s, None, "Palworld"),
            EvidenciaDeIdentidad::SinEvidencia
        );
    }

    /// Un nombre demasiado corto casaría por accidente.
    #[test]
    fn un_nombre_corto_no_es_evidencia() {
        let s = sesion(Some(251570), "AB", Some("AB"));
        assert_eq!(
            evidencia_de_identidad(&s, None, "AB"),
            EvidenciaDeIdentidad::SinEvidencia
        );
    }

    /// Solo `Verificada` acredita. Es lo que separa «estuvo corriendo» de «esta grabación
    /// es suya».
    #[test]
    fn solo_la_asociacion_verificada_acredita_identidad() {
        assert!(Asociacion::Verificada.acredita_identidad());
        for a in [
            Asociacion::Probable,
            Asociacion::UnicaSesionDelJuego,
            Asociacion::Ambigua,
            Asociacion::NoComprobable,
            Asociacion::NoCoincide,
        ] {
            assert!(!a.acredita_identidad(), "{a:?} no puede acreditar identidad");
        }
    }

    /// El texto persistido tiene que poder leerse de vuelta sin mentir: lo desconocido se
    /// lee como no acreditado, nunca como verificado.
    #[test]
    fn el_texto_de_la_asociacion_va_y_vuelve() {
        for a in [
            Asociacion::Verificada,
            Asociacion::Probable,
            Asociacion::UnicaSesionDelJuego,
            Asociacion::Ambigua,
            Asociacion::NoComprobable,
            Asociacion::NoCoincide,
        ] {
            let texto = a.como_texto();
            assert_eq!(
                crate::benchmarks::asociacion_desde_texto(texto),
                Some(a),
                "{texto}"
            );
        }
        assert_eq!(crate::benchmarks::asociacion_desde_texto(""), None);
        assert_eq!(
            crate::benchmarks::asociacion_desde_texto("inventado"),
            None,
            "una variante desconocida no se lee como acreditada"
        );
    }

    // ---- Defecto 3: sesiones abiertas ------------------------------------------------

    /// Sesión **abierta** (el usuario sigue jugando) con observación viva reciente: la
    /// grabación ya terminó y cabe en lo observado, así que se acredita.
    #[test]
    fn sesion_abierta_con_observacion_viva_acredita() {
        let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        s.cerrada_en = None;
        s.evidencia_proceso = EvidenciaProceso::Observada;
        s.ultima_observacion = Some("2026-11-30 15:30:00".into());
        let v = ventana("2026-11-30 15:05:00", Some(600.0));
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::Verificada,
            "la última observación real sostiene la ventana; no hace falta cerrar la sesión"
        );
    }

    /// Si la grabación termina **después** de la última vez que se vio el proceso, no hay
    /// prueba de que siguiera vivo mientras grababa.
    #[test]
    fn sesion_abierta_con_grabacion_posterior_a_la_ultima_observacion_es_probable() {
        let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        s.cerrada_en = None;
        s.evidencia_proceso = EvidenciaProceso::Observada;
        s.ultima_observacion = Some("2026-11-30 15:10:00".into());
        let v = ventana("2026-11-30 15:05:00", Some(1800.0));
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::Probable
        );
    }

    /// `VisibilidadPerdida` **no** es ejecución observada: el proceso dejó de verse en la
    /// última pasada y pudo cerrarse justo después.
    #[test]
    fn visibilidad_perdida_no_acredita_aunque_la_ventana_quepa() {
        let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        s.cerrada_en = None;
        s.evidencia_proceso = EvidenciaProceso::VisibilidadPerdida;
        s.ultima_observacion = Some("2026-11-30 15:30:00".into());
        let v = ventana("2026-11-30 15:05:00", Some(600.0));
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::Probable
        );
    }

    /// Duración desconocida no acredita: sin ella no se sabe si la grabación cupo entera.
    #[test]
    fn duracion_desconocida_no_acredita() {
        let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        s.cerrada_en = None;
        s.evidencia_proceso = EvidenciaProceso::Observada;
        s.ultima_observacion = Some("2026-11-30 15:30:00".into());
        let v = ventana("2026-11-30 15:05:00", None);
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::Probable
        );
    }

    /// Cero, negativa y no finita se tratan como desconocidas, no como «dura 0».
    #[test]
    fn duracion_cero_negativa_o_no_finita_no_acredita() {
        for d in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
            s.cerrada_en = None;
            s.evidencia_proceso = EvidenciaProceso::Observada;
            s.ultima_observacion = Some("2026-11-30 15:30:00".into());
            let v = ventana("2026-11-30 15:05:00", Some(d));
            assert_eq!(
                decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
                Asociacion::Probable,
                "duración {d} no puede acreditar"
            );
        }
    }

    // ---- Defecto 4: sin arranque fue del proceso, pero con identidad ------------------

    /// Sin `inicio_del_proceso` **y** sin identidad: no se atribuye. Antes se devolvía
    /// `Probable` sin haber mirado la identidad.
    #[test]
    fn sin_arranque_y_sin_identidad_no_se_atribuye() {
        let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        s.proceso = Some(ProcesoObservado {
            pid: 100,
            inicio_del_proceso: None,
            primera_observacion: None,
            ejecutable: None,
            appid_del_entorno: None,
            bajo_proton: None,
            hijo_de_steam: None,
        });
        let v = ventana("2026-11-30 15:05:00", Some(600.0));
        // La sesión **no** tiene nombre que sirva como evidencia (envoltorio) y la
        // grabación no trae AppID: no hay ninguna evidencia identitaria. Con el orden
        // antiguo, la falta de arranque devolvía `Probable` **antes** de mirar esto y la
        // grabación de otro juego quedaba atribuida; ahora gana el `NoComprobable`.
        s.identidad.nombre_observado = Some("wine".to_string());
        s.identidad.nombre_comercial = None;
        s.identidad.appid = None;
        assert_eq!(
            decidir_asociacion(&s, None, "OtroJuego", &v),
            Asociacion::NoComprobable,
            "la identidad se comprueba primero, falte lo que falte después"
        );
    }

    /// Sin arranque pero con identidad buena: `Probable`, nunca `Verificada`.
    #[test]
    fn sin_arranque_con_identidad_es_probable() {
        let mut s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        s.proceso = Some(ProcesoObservado {
            pid: 100,
            inicio_del_proceso: None,
            primera_observacion: None,
            ejecutable: None,
            appid_del_entorno: None,
            bajo_proton: None,
            hijo_de_steam: None,
        });
        let v = ventana("2026-11-30 15:05:00", Some(600.0));
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::Probable,
            "sin ventana temporal no hay acreditación"
        );
    }

    /// Ventanas incompatibles: la grabación empieza antes de que arrancara el proceso.
    #[test]
    fn ventana_incompatible_no_coincide() {
        let s = sesion(Some(251570), "7DaysToDie", Some("7 Days to Die"));
        let v = ventana("2026-11-30 14:00:00", Some(600.0));
        assert_eq!(
            decidir_asociacion(&s, Some(251570), "7DaysToDie", &v),
            Asociacion::NoCoincide
        );
    }
}
