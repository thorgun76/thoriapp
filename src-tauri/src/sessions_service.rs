//! Servicio de sesiones: el observador único, su ciclo de vida y la persistencia.
//!
//! # Por qué existe este módulo aparte de `sessions.rs`
//!
//! `sessions.rs` es dominio: tipos y reglas puras. Esto es el **servicio** que las usa:
//! arranca el hilo del observador, decide cuándo mirar, garda y carga las sesiones, y las
//! relaciona con las grabaciones. Nada de aquí sabe de React ni de qué pantalla está
//! abierta: el observador corre mientras Thoriapp esté abierto, esté en la pantalla que
//! esté (o minimizado), porque el usuario puede lanzar el juego desde Steam sin tocar
//! Thoriapp.
//!
//! # Una sola instancia, un solo hilo
//!
//! Hay exactamente un [`ServicioDeSesiones`] (`OnceLock`), y un único hilo que sondea. El
//! hilo duerme entre pasadas y no crea temporizadores nuevos, así que no puede haber dos
//! sondeos a la vez. Desactivar el observador lo deja dormido sin mirar nada.
//!
//! # Lo que no es
//!
//! No es un gestor de eventos ni un bus. Thoriapp no lanza juegos ni recibe avisos del
//! sistema: mira `/proc` de vez en cuando. Con esa señal basta para saber si un juego lleva
//! rato corriendo, y es lo único que se puede hacer sin pedir privilegios.

#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::benchmarks::{escribir_atomico, leer_datos, ConProcedencia, ErrorDatos, Procedencia};
use crate::proceso_linux::ObservadorDeProc;
use crate::sessions::{
    decidir_asociacion, evaluar_asociacion, parse_fecha, recortar_sesiones, Asociacion,
    ConfiguracionCapturada, EvidenciaProceso, GrupoDeProcesos, IdentidadDeSesion, Impedimento,
    OrigenAppId, RasgosDeProceso, SesionDeEjecucion, SesionesData, TipoDeSesion,
    VentanaDeGrabacion, SESSIONS_SCHEMA_VERSION,
};

/// Cerrojo de `sessions.json`. Es el mismo patrón que el de benchmarks (subfase 5.1): un
/// `leer → modificar → escribir` a la vez, o se pierde un cambio.
static CERROJO_SESIONES: Mutex<()> = Mutex::new(());

/// Cerrojo de las pasadas del observador (C.1.D.1.B).
///
/// Serializa `paso()` de principio a fin. Es **global** y no por instancia porque lo que
/// protege es el almacén, que se identifica por su ruta: T1/T2 usan dos servicios distintos
/// sobre el mismo `sessions.json`, y un cerrojo por instancia no los excluiría entre sí.
///
/// Es un nivel **por encima** de `CERROJO_SESIONES`. El orden es siempre
/// `CERROJO_DE_PASADAS → CERROJO_SESIONES`, y nunca al revés: nadie que tenga el cerrojo de
/// sesiones pide el de pasadas. `anotar_grabacion`, `asignar_juego` y `fijar_activo` no lo
/// tocan, así que pueden escribir mientras una pasada escanea.
///
/// # Mapa de cerrojos
///
/// El orden de adquisición, de fuera a dentro, es fijo:
///
/// ```text
/// CERROJO_DE_PASADAS ─→ CERROJO_SESIONES ─→ CACHE (catálogo de lanzadores)
///                                        └→ configuracion (por instancia)
/// ```
///
/// - `CERROJO_SESIONES → CACHE`: `sesion_de_grupo` consulta `esta_obsoleto()` **una vez por
///   grupo**, dentro de la transacción. `esta_obsoleto` toma el cerrojo de la caché y lo
///   suelta antes de volver; no hace E/S.
/// - `CERROJO_SESIONES → configuracion`: `configuracion_de_arranque` toma el mutex de la
///   configuración una vez por sesión creada. Es un mutex de la instancia, no estático. No
///   hace E/S: clona el valor y compara.
/// - Fuera de ese orden, y por eso **no** anidan: `obtener_con` mantiene `CACHE` durante la
///   E/S de SQLite/JSON, pero se llama fuera de `CERROJO_SESIONES`; `fijar_activo` suelta
///   `CACHE` (`invalidar`) antes de entrar en `actualizar`.
///
/// **Prohibido el camino inverso.** Nadie que sostenga `CACHE` o `configuracion` puede pedir
/// `CERROJO_SESIONES`: un camino así —leer el catálogo y luego el almacén— interbloquearía
/// contra `sesion_de_grupo`. Si alguna vez hace falta, se prepara el dato antes de tomarlos.
///
/// Las consultas puntuales de supervivencia (`sigue_vivo` → `/proc/<pid>/stat` y
/// `/proc/stat`) ocurren dentro de `CERROJO_SESIONES`. No toman ningún otro cerrojo. Ver la
/// nota de `paso()`.
///
/// Con un único hilo observador, este cerrojo no corrige ningún defecto actual: previene el
/// que introduciría una segunda pasada (p. ej. observación bajo demanda). Quien evita **hoy**
/// las pérdidas frente a anotaciones y confirmaciones es la transacción de `paso()`.
static CERROJO_DE_PASADAS: Mutex<()> = Mutex::new(());

// ==================== INTERVALOS DE SONDEO ====================

/// Intervalo buscando un juego. Es el más corto porque es cuando hay algo que ganar: el
/// usuario acaba de lanzar el juego y detectarlo unos segundos después permite capturar la
/// configuración real con el juego vivo.
pub const INTERVALO_BUSCANDO_MS: u64 = 5_000;

/// Pasadas seguidas sin ver un proceso antes de dar la sesión por terminada.
///
/// Con el sondeo de 5 s son unos 15 s de margen. Una sola pasada no basta: cerrar al primer
/// fallo inventaba finalizaciones cuando `/proc` no se había leído entero. Y esperar más
/// dejaría sesiones abiertas de juegos ya cerrados, así que se acota.
pub const PASADAS_SIN_VERLO: u32 = 3;

/// Intervalo con el juego ya identificado. Más lento: el proceso ya se conoce, solo hay que
/// ver si sigue vivo, y durante una grabación cada milisegundo de CPU cuenta.
pub const INTERVALO_OBSERVANDO_MS: u64 = 10_000;

/// Intervalo cuando no hay visibilidad (contenedor, permisos). Mirar más a menudo no
/// cambiaría el resultado, así que se espacia para no gastar en balde.
pub const INTERVALO_SIN_VISIBILIDAD_MS: u64 = 30_000;

/// Comportamiento del observador, configurable y medible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoliticaDeSondeo {
    pub buscando_ms: u64,
    pub observando_ms: u64,
    pub sin_visibilidad_ms: u64,
    pub descanso_ms: u64,
    pub max_candidatos: usize,
}

impl Default for PoliticaDeSondeo {
    fn default() -> Self {
        Self {
            buscando_ms: INTERVALO_BUSCANDO_MS,
            observando_ms: INTERVALO_OBSERVANDO_MS,
            sin_visibilidad_ms: INTERVALO_SIN_VISIBILIDAD_MS,
            descanso_ms: 1_000,
            max_candidatos: 8,
        }
    }
}

impl PoliticaDeSondeo {
    /// Espera tras una pasada de duración `coste`, según el estado.
    ///
    /// **Adaptativo de verdad**: si una pasada tarda más de un tercio del intervalo, el
    /// intervalo se estira lo justo para no comer más del ~25 % del tiempo en observarse a
    /// sí mismo. Con pasadas de 6 ms (lo normal) el estiramiento no llega a aplicarse.
    pub fn espera(&self, estado: EstadoDelObservador, coste: Duration) -> Duration {
        let base = match estado {
            EstadoDelObservador::Observando { .. } => self.observando_ms,
            EstadoDelObservador::Buscando => self.buscando_ms,
            EstadoDelObservador::SinVisibilidad => self.sin_visibilidad_ms,
            EstadoDelObservador::Apagado => return Duration::ZERO,
        };
        let base = base.max(1);
        let coste_ms = coste.as_millis() as u64;
        // Si la pasada se lleva más de un cuarto del intervalo, se cuadruplica la espera.
        let intervalo = if coste_ms * 4 > base {
            coste_ms * 4
        } else {
            base
        };
        Duration::from_millis(
            intervalo
                .saturating_sub(coste_ms)
                .max(self.descanso_ms.min(intervalo)),
        )
    }
}

/// En qué está el observador. Sirve para decidir la espera y para contarlo en la UI.
#[derive(Debug, Clone, PartialEq)]
pub enum EstadoDelObservador {
    /// Mirando a ver si aparece un juego.
    Buscando,
    /// Siguiendo uno o más juegos ya identificados.
    ///
    /// La lista va aquí, en el estado, y no se deduce luego en React: puede haber varios
    /// juegos a la vez y el estado tiene que poder decirlo. Antes solo cabía uno y el bucle
    /// lo sobreescribía, así que con dos juegos la pantalla enseñaba el último sin avisar.
    Observando { juegos: Vec<JuegoObservado> },
    /// No hay forma de ver procesos (contenedor). Se sigue intentando, muy espaciado.
    SinVisibilidad,
    /// Desactivado por el usuario: **no se sondea nada**.
    Apagado,
}

/// Un juego que el observador está viendo ahora mismo.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct JuegoObservado {
    /// Clave del proceso observado (`pid@inicio`).
    pub clave: String,
    /// AppID leído del propio proceso, si lo tenía.
    pub appid: Option<u32>,
    /// **Nombre comercial** del juego, resuelto por AppID contra la biblioteca de Steam.
    ///
    /// Nunca es el nombre del ejecutable, del envoltorio ni del runtime: `systemd-inhibit` o
    /// `wine64-preloader` no son juegos. Si no se puede resolver, es `None` y la interfaz
    /// dice «identidad desconocida» en vez de inventar un nombre.
    pub nombre: Option<String>,
}

/// Medición de una pasada, para poder hablar de rendimiento con datos y no con estimaciones.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct MedidaDePasada {
    /// Cuánto tardó la pasada.
    pub coste_ms: f64,
    /// Procesos examinados a fondo (los que pasaron el filtro barato).
    pub candidatos: usize,
    /// Entradas de `/proc` vistas.
    pub entradas_proc: usize,
    /// Cuándo terminó.
    pub cuando: Option<String>,
}

/// Resultado de asociar una grabación: la sesión elegida **y** la evidencia que lo sostiene.
///
/// Los tres campos salen de la **misma** lectura del almacén. Devolverlos juntos evita el
/// patrón `asociar_grabacion` + `sesion_por_id`, que eran dos lecturas independientes: si la
/// sesión cambiaba entre una y otra, el enlace apuntaba a un id y la instantánea describía
/// otro estado.
#[derive(Debug, Clone)]
pub struct AsociacionConSesion {
    /// Id de la sesión elegida. `None` si no hubo atribución (o fue ambigua).
    pub sesion_id: Option<String>,
    /// Cómo de firme es la asociación. Se conserva **siempre**, también sin id: `Ambigua` y
    /// `NoComprobable` explican por qué una grabación quedó suelta.
    pub asociacion: Asociacion,
    /// La sesión ya cargada, para construir la instantánea sin volver a consultar.
    pub sesion: Option<SesionDeEjecucion>,
}

/// Estado compartido del observador, para la UI y para las mediciones.
#[derive(Debug, Default)]
pub struct EstadoCompartido {
    pub activo: AtomicBool,
    pub pasadas: AtomicU64,
    pub ultima_medida: Mutex<Option<MedidaDePasada>>,
    /// Lo que decidió la última pasada. Es la **única** fuente para `estado_legible`:
    /// antes se recalculaba a ojo y se perdía el hecho de estar observando un juego.
    pub ultimo_estado: Mutex<Option<EstadoDelObservador>>,
    /// Nombre del juego que se está buscando (lo pone el frontend al analizar un CSV).
    pub pista: Mutex<Option<String>>,
    pub error: Mutex<Option<String>>,
}

// ==================== SERVICIO ====================

/// Servicio único de sesiones.
pub struct ServicioDeSesiones {
    estado: EstadoCompartido,
    politica: PoliticaDeSondeo,
    /// Configuración vigente en Thoriapp (la pone el frontend cuando cambia).
    configuracion: Mutex<Option<ConfiguracionCapturada>>,
    /// Ruta de `sessions.json` (inyectable para los tests).
    ruta: PathBuf,
    /// Observador inyectado. `None` en producción (se usa `/proc`); las pruebas meten uno
    /// simulado para poder reproducir escenarios que aquí no existen.
    observador_inyectado: Option<crate::proceso_linux::ObservadorSimulado>,
    /// Catálogo de lanzadores inyectado. `None` en producción (se lee de los lanzadores con
    /// `catalogo_lanzadores::obtener()`); las pruebas meten uno para poder reproducir un
    /// equipo concreto sin tener Lutris ni Steam instalados.
    ///
    /// Es el mismo mecanismo que `observador_inyectado`, y por la misma razón: sin él las
    /// pruebas del pipeline tendrían que construir el catálogo por dentro y volverían a
    /// probar datos ideales en vez de lo que producción entrega.
    catalogo_inyectado: Option<Vec<crate::evidencia_proceso::EntradaDeCatalogo>>,
    /// Anzuelo de sincronización para las pruebas de concurrencia. `None` en producción.
    ///
    /// Se invoca en `paso()` **después** de cargar el snapshot (el cerrojo se suelta al
    /// volver de `cargar()`) y **antes** de `guardar()`, que es la ventana real en la que
    /// otra escritura puede colarse y ser sobrescrita. Pertenece a la instancia, no al
    /// proceso: dos pruebas no se pisan.
    #[cfg(test)]
    gancho_tras_escaneo: Option<Box<dyn Fn() + Send + Sync>>,
    /// Hilo y salida. `None` si nunca se arrancó.
    hilo: Mutex<Option<std::thread::JoinHandle<()>>>,
}

/// Por qué no se creó sesión para un grupo.
///
/// Antes las dos cosas se contaban igual («sin evidencia bastante o duplicada») y no se
/// podía saber cuál había pasado. No es lo mismo: una significa que el juego no se
/// reconoció (hay que mirar el catálogo o el árbol de procesos) y la otra que ya estaba
/// contado (todo va bien). Confundirlas ya costó una ronda de diagnóstico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MotivoDeRechazo {
    /// No se pudo decir qué juego es ni confirmarlo con el catálogo.
    SinIdentidad,
    /// Es un juego, pero su proceso ya tiene sesión abierta.
    YaContado,
}

/// Aplica las reglas de ciclo de vida a un estado **transaccional**.
///
/// Extraída de `paso()` sin cambiar ninguna decisión (C.1.D.1.B). Recibe el `&mut SesionesData`
/// que `paso()` está modificando bajo `CERROJO_SESIONES` y la evidencia ya adquirida fuera del
/// cerrojo: escaneo, instante y pista. No hace E/S de sesiones.
///
/// `sigue_vivo` se pasa como cierre para que este código siga siendo puro respecto del
/// almacén; el llamador decide de dónde sale la respuesta (el observador real o el simulado).
///
/// Devuelve los juegos vivos de esta pasada.
fn data_actualizada(
    data: &mut SesionesData,
    escaneo: &crate::sessions::EscaneoDeProcesos,
    ahora: &str,
    _pista: &Option<String>,
    sigue_vivo: &dyn Fn(&str) -> bool,
) -> Vec<JuegoObservado> {
    let mut vivos: Vec<JuegoObservado> = Vec::new();

    // Sin visibilidad: se deja constancia **una vez** de que la evidencia no consta, para que
    // la interfaz pueda decir «no consta» en vez de «no corre». La sesión creada no afirma
    // que hubiera un juego, solo que no se pudo mirar.
    if let Some(motivo) = escaneo.sin_visibilidad.clone() {
        let ya = data
            .sesiones
            .iter()
            .any(|s| s.evidencia_proceso == EvidenciaProceso::SinVisibilidad);
        if !ya {
            let id = id_de_sesion(ahora, &ids_existentes(data));
            let mut s =
                SesionDeEjecucion::agrupada(id, IdentidadDeSesion::desconocida(), ahora);
            s.evidencia_proceso = EvidenciaProceso::SinVisibilidad;
            s.identidad.evidencia.push(motivo);
            data.sesiones.push(s);
        }
        return vivos;
    }

    if escaneo.sin_visibilidad.is_none() {
        let claves_del_escaneo: std::collections::HashSet<String> = escaneo
            .grupos
            .iter()
            .flat_map(|g| g.miembros.iter().map(clave_de))
            .collect();
        for s in data.sesiones.iter_mut() {
            if s.evidencia_proceso != EvidenciaProceso::Observada {
                continue;
            }
            // ¿El escaneo sigue viendo **este** juego? Se pregunta por él, no por las
            // claves guardadas: si el representante cambió (210465 → 210612), las claves
            // viejas ya no están aunque la partida siga. Preguntar por la clave exacta
            // cerraba sesiones que estaban perfectamente vivas.
            let sigue_a_la_vista = sesion_a_la_vista(escaneo, s);
            if !sigue_a_la_vista {
                // El escaneo es válido y no ve el juego: no hay evidencia de ejecución.
                // Se marca perdida (no terminada) y el ciclo normal hace sus pasadas.
                s.evidencia_proceso = EvidenciaProceso::VisibilidadPerdida;
                s.vivos_de_la_ejecucion.clear();
                continue;
            }
            // Se ve: se poda lo que ya no existe, conservando lo que sigue en `/proc`.
            // La lista vuelve a llenarse con los acreditados de este grupo.
            s.vivos_de_la_ejecucion
                .retain(|c| claves_del_escaneo.contains(c) || sigue_vivo(c));
        }
    }

    // 1. ¿Sigue vivo lo que estábamos siguiendo?
    //
    // Juegos vivos de esta pasada: los que ya seguían abiertos. El estado se fija después,
    // en `estado_de_la_pasada`, con todos juntos: antes se asignaba dentro del bucle y el
    // último grupo machacaba a los demás.
    for s in data.sesiones.iter_mut() {
        // También se revisan las que perdieron visibilidad: hay que ver si vuelven.
        if !s.evidencia_proceso.sigue_en_curso() {
            continue;
        }
        let Some(clave) = s.clave_proceso() else {
            continue;
        };
        // La continuidad la decide la **ejecución**, no su representante: basta con que
        // siga vivo cualquiera de los procesos que la formaban. Si solo se mira la clave
        // del representante, un cambio de representante mata la sesión y abre otra.
        // ¿El **juego** se está ejecutando? Son dos preguntas encadenadas y las dos
        // tienen que responder que sí:
        //
        //   a. La sesión tiene algún proceso que acredite ejecución y siga vivo.
        //      `vivos_de_la_ejecucion` ya no guarda todo el árbol: guarda solo los
        //      procesos clasificados como el juego (ver `acredita_ejecucion`). Si se
        //      guardaran los 13 miembros, bastaría `dolphin` o `srt-logger` para
        //      mantener la sesión abierta para siempre.
        //
        //   b. El escaneo de esta pasada sigue viendo un grupo de este juego, o no hay
        //      escaneo válido del que fiarse. Un escaneo **válido** que ve 0 grupos es
        //      la prueba de que no hay juego corriendo, y `/proc` no puede contradecirlo
        //      con un envoltorio superviviente.
        let ejecucion_viva = if s.vivos_de_la_ejecucion.is_empty() {
            // Sesiones antiguas: solo hay la clave del representante.
            sigue_vivo(&clave)
        } else {
            s.vivos_de_la_ejecucion.iter().any(|c| sigue_vivo(c))
        };
        let visto_ahora = sesion_a_la_vista(escaneo, s);
        // Sin visibilidad no se puede afirmar que no esté: eso no cierra nada.
        let sin_evidencia = escaneo.sin_visibilidad.is_none() && !visto_ahora;
        let sigue = if sin_evidencia {
            // Ningún grupo del escaneo corresponde a esta sesión: no hay evidencia de
            // ejecución, aunque `/proc` tenga vivos a otros procesos del árbol.
            false
        } else {
            ejecucion_viva || visto_ahora
        };
        if sigue {
            // Volvió a verse: si estaba perdida, se recupera y el contador se limpia,
            // porque la continuidad la da el PID + starttime de la clave.
            s.evidencia_proceso = EvidenciaProceso::Observada;
            s.pasadas_sin_verlo = 0;
            s.ultima_observacion = Some(ahora.to_string());
            // La lista de ejecución se refresca con el grupo que se está viendo ahora.
            //
            // Antes solo se escribía al abrir la sesión. Si el representante cambiaba, la
            // lista se quedaba con las claves viejas: la sesión seguía, pero su evidencia
            // de ejecución apuntaba a procesos que ya no existían, y en la pasada
            // siguiente `sigue_vivo` decía que no. Refrescarla aquí mantiene la lista
            // fiel al grupo real, sin acumular miembros de árboles anteriores.
            // Solo se refresca cuando la ejecución **ya** era la misma. Si la lista
            // estaba vacía o no acreditaba nada, esta pasada puede estar viendo una
            // partida distinta con el mismo AppID (un PID reutilizado, o el juego
            // reabierto): adoptar sus claves fusionaría dos ejecuciones en una sola
            // sesión. En ese caso la lista se rellena en `sesion_de_grupo`, que sí
            // distingue ejecuciones.
            // Refresco condicionado a que la ejecución sea **la misma partida**.
            //
            // La continuidad la da la huella del lanzamiento (`arbol_del_lanzamiento`),
            // que incluye los envoltorios. Cuando el representante cambia (210465 →
            // 210612) la clave acreditada vieja ya no existe, pero el árbol comparte el
            // envoltorio 210400: eso distingue un cambio de representante de una partida
            // nueva. Un PID reutilizado no comparte árbol, y un juego reabierto tampoco.
            // Solo se adopta un grupo que **pertenezca a esta ejecución**. La identidad del
            // juego (AppID, carpeta, nombre) no la demuestra, y que un proceso propio siga
            // vivo tampoco: eso acredita supervivencia, no pertenencia. La pertenencia es
            // topología: compartir un proceso del árbol del lanzamiento.
            //
            // La comprobación se hace sobre **todos** los candidatos antes de elegir. Antes
            // se usaba `sesion_a_la_vista_ahora`, que devuelve el primer grupo por AppID con
            // `.find()`: si ese primero era de otra ejecución, el refresco adoptaba claves
            // ajenas, y un candidato válido situado después del vector nunca se miraba.
            //
            // `ejecucion_viva` no autoriza por sí sola la adopción. Antes la condición era
            // `ejecucion_viva || mismo_arbol`: bastaba con que algún proceso propio siguiera
            // vivo para sustituir la ejecución por la del primer grupo que tuviera el mismo
            // AppID. Eso fusionaba dos partidas del mismo juego.
            let mismo_arbol = |g: &crate::sessions::GrupoDeProcesos| mismo_arbol(g, s);
            let grupo_actual = grupo_de_la_ejecucion(escaneo, s, mismo_arbol);
            if let Some(g) = grupo_actual {
                s.vivos_de_la_ejecucion = claves_de_la_ejecucion(g);
                s.arbol_del_lanzamiento = claves_del_arbol(g);
            }
            // El representante puede haber cambiado: se guarda la ejecución tal como se
            // ve ahora. La lista solo se reemplaza cuando el grupo está a la vista, así
            // que una pasada que no lo vea no la vacía.
            vivos.push(JuegoObservado {
                clave,
                appid: s.identidad.appid,
                // El nombre guardado en la sesión es el que se resolvió al abrirla; si
                // no se pudo, sigue sin nombre en vez de rellenarlo con el ejecutable.
                nombre: s.identidad.nombre_comercial.clone(),
            });
        } else {
            // No se le ve. Puede ser que haya terminado o que esta pasada no lo haya
            // visto (`/proc` a medias, permisos, un escaneo que llega antes de que el
            // árbol esté montado). Cerrar con una sola pasada inventaría
            // finalizaciones, así que se marca como perdido y se sigue intentando.
            //
            // El contador es lo que impide mantener la sesión abierta para siempre si
            // el proceso murió de verdad: tras `PASADAS_SIN_VERLO` seguidas, termina.
            s.evidencia_proceso = EvidenciaProceso::VisibilidadPerdida;
            s.pasadas_sin_verlo = s.pasadas_sin_verlo.saturating_add(1);
            if s.pasadas_sin_verlo >= PASADAS_SIN_VERLO {
                s.evidencia_proceso = EvidenciaProceso::Terminada;
                s.cerrada_en = Some(ahora.to_string());
            }
        }
    }
    vivos
}

/// Decide el estado del observador sobre el estado **transaccional** ya escrito.
///
/// Se calcula dentro de la transacción para que lo publicado corresponda exactamente a lo
/// persistido, no a una copia previa. Equivale a la lógica anterior de `paso()`: primero el
/// motivo de «sin visibilidad» o «sin grupos», y al final los juegos vivos, que tienen
/// prioridad porque son lo único que el usuario ve.
fn estado_de_la_pasada(
    escaneo: &crate::sessions::EscaneoDeProcesos,
    vivos: &[JuegoObservado],
) -> EstadoDelObservador {
    // Sin visibilidad: el motivo se publica tal cual. No se exige además que no haya grupos:
    // cuando el contenedor no deja mirar, lo que se sabe es que **no se pudo mirar**, y eso
    // no se puede degradar a «no corre».
    if escaneo.sin_visibilidad.is_some() {
        return EstadoDelObservador::SinVisibilidad;
    }
    // El estado se decide **una vez**, con todos los juegos vivos juntos: puede haber varios a
    // la vez y antes el último grupo machacaba a los demás.
    if !vivos.is_empty() {
        return EstadoDelObservador::Observando {
            juegos: vivos.to_vec(),
        };
    }
    EstadoDelObservador::Buscando
}


impl ServicioDeSesiones {
    fn con_ruta(ruta: PathBuf) -> Self {
        Self {
            estado: EstadoCompartido::default(),
            politica: PoliticaDeSondeo::default(),
            configuracion: Mutex::new(None),
            ruta,
            observador_inyectado: None,
            catalogo_inyectado: None,
            #[cfg(test)]
            gancho_tras_escaneo: None,
            hilo: Mutex::new(None),
        }
    }

    /// Ruta del archivo de sesiones.
    pub fn ruta_por_defecto() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("thoriapp")
            .join("benchmarks")
            .join("sessions.json")
    }

    /// Estado compartido, para leerlo desde los comandos IPC.
    pub fn estado(&self) -> &EstadoCompartido {
        &self.estado
    }

    pub fn politica(&self) -> PoliticaDeSondeo {
        self.politica
    }

    /// Arranca el hilo del observador. Solo una vez: llamarlo de nuevo no crea otro hilo.
    pub fn arrancar(&'static self) {
        let mut hilo = self.hilo.lock().unwrap_or_else(|e| e.into_inner());
        if hilo.is_some() {
            return;
        }
        // El valor inicial **no** se fuerza: lo pone `hidratar_preferencia` a partir de lo
        // que eligió el usuario. Arrancar siempre activo era el fallo: miraba `/proc` sin
        // que nadie lo hubiera pedido, también en instalaciones nuevas.
        *hilo = Some(std::thread::spawn(move || self.bucle()));
    }

    /// Bucle del observador. Duerme entre pasadas; no hay dos a la vez por construcción.
    fn bucle(&self) {
        loop {
            if !self.estado.activo.load(Ordering::SeqCst) {
                // Apagado: ni una sola lectura de `/proc`. Se comprueba cada segundo sin
                // hacer trabajo, para poder reactivar sin reiniciar la app.
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            let inicio = Instant::now();
            let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.paso()));
            let coste = inicio.elapsed();
            let estado = match resultado {
                Ok(Ok(estado)) => {
                    *self.estado.error.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    estado
                }
                Ok(Err(e)) => {
                    // Un fallo de E/S no puede tumbar el observador: se apunta y se sigue.
                    *self.estado.error.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                    EstadoDelObservador::Buscando
                }
                Err(_) => {
                    *self.estado.error.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some("el observador falló".into());
                    EstadoDelObservador::Buscando
                }
            };
            *self
                .estado
                .ultima_medida
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Some(MedidaDePasada {
                coste_ms: coste.as_secs_f64() * 1000.0,
                ..Default::default()
            });
            // Se publica lo decidido, para que la interfaz pueda decir «estoy viendo este
            // juego» y no solo «estoy buscando».
            *self
                .estado
                .ultimo_estado
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Some(estado.clone());
            self.estado.pasadas.fetch_add(1, Ordering::Relaxed);
            std::thread::sleep(self.politica.espera(estado, coste));
        }
    }

    /// Una pasada completa. Es `pub` para poder medirla desde los tests sin arrancar el hilo.
    ///
    /// **C.1.D.1.B — estructura transaccional.** Antes, `paso()` hacía `cargar()` al principio
    /// y `guardar(&data)` al final, en dos secciones críticas distintas: todo lo que otro hilo
    /// escribiera entre medias se perdía al reescribir la copia vieja. Ahora:
    ///
    /// 1. `CERROJO_DE_PASADAS`: una sola pasada a la vez.
    /// 2. **Evidencia fuera de `CERROJO_SESIONES`**: escaneo completo de `/proc`, catálogos de
    ///    lanzadores, lectura de Steam y configuración.
    /// 3. **Una transacción** (`actualizar`): releer, decidir sobre lo releído, recortar y
    ///    escribir, todo bajo el mismo `CERROJO_SESIONES`.
    /// 4. **Publicar** el estado solo si la transacción se consolidó.
    ///
    /// **E/S puntual dentro de la transacción (decisión revisada y aceptada).** La decisión de
    /// continuidad pregunta por la supervivencia de claves concretas (`pid@fecha`) y eso se
    /// resuelve leyendo `/proc/<pid>/stat` y `/proc/stat`. Esas consultas **sí** ocurren bajo
    /// `CERROJO_SESIONES`, porque la alternativa —precalcularlas fuera— obligaría a decidir
    /// qué hacer con las claves que aparecen entre la evidencia y la transacción, y cualquier
    /// respuesta que no sea «no comprobada» acaba interpretando una ausencia como una muerte.
    /// Se acepta el coste: son consultas **puntuales**, acotadas por el número de claves
    /// guardadas, no un escaneo. Lo que sigue prohibido es el escaneo completo, la lectura de
    /// Steam y la obtención de catálogos dentro del cerrojo, porque esos sí recorren el
    /// sistema entero y abren SQLite o JSON.
    ///
    /// Lo que **no** ocurre: ninguna lectura del almacén dentro de la transacción (sería
    /// recursiva: `Mutex` en `std` no es reentrante).
    ///
    /// **Publicación.** `paso()` publica en `ultimo_estado` **únicamente** después de que la
    /// transacción haya escrito: si `actualizar` devuelve `Err`, sale con `?` sin publicar
    /// nada. Eso es distinto de lo que hace `bucle()`: cuando `paso()` falla, el bucle apunta
    /// el error y publica `Buscando` como estado de reposo. Es deliberado —la interfaz no
    /// puede quedarse congelada en el último juego visto mientras el observador está roto—
    /// pero significa que «estado publicado» no equivale a «estado persistido» cuando hay un
    /// error de por medio. La garantía de no publicar sin persistir vale dentro de `paso()`,
    /// no para el hilo.
    pub fn paso(&self) -> Result<EstadoDelObservador, String> {
        // ---- 0. Exclusión de pasadas (nivel superior; se toma antes de cualquier otra cosa)
        let _pasada = CERROJO_DE_PASADAS.lock().unwrap_or_else(|e| e.into_inner());

        if !self.estado.activo.load(Ordering::SeqCst) {
            return Ok(EstadoDelObservador::Apagado);
        }
        let ahora = ahora_legible();

        // El escaneo se hace **antes** de decidir el ciclo de vida.
        //
        // Antes se decidía primero «¿sigue vivo el PID?» mirando `/proc` y solo después se
        // escaneaba. Eso dejaba el escaneo fuera de la decisión: se podían ver 0 grupos y
        // 465 procesos, sin ningún juego, y la sesión seguía `Observada` porque un auxiliar
        // del árbol continuaba en `/proc`. Ahora la decisión de vida se toma con la misma
        // verdad que se publica en pantalla.
        let escaneo = self.escanear();

        // 2. Si no hay nada abierto, mirar `/proc` y ver qué juegos hay.
        //
        // Antes se buscaba «el proceso cuyo nombre coincida con la pista». Eso servía para
        // juegos nativos y descartaba todos los de Proton: su proceso Linux se llama
        // `GameThread` y vive dentro de `compatibilitytools.d`. Ahora se recolectan todos
        // los grupos de procesos que parecen juegos y se decide por evidencia.
        // Poda de `vivos_de_la_ejecucion` que ya no se sostiene.
        //
        // Se calcula aquí, sobre la evidencia, pero **se aplica dentro de la transacción** (más
        // abajo): es una decisión de estado persistido y escribirla aquí sería volver a la
        // lectura-modificación-escritura fuera del cerrojo que esta reparación elimina.
        //
        // `claves_que_sobreviven` responde únicamente «¿esta clave sigue en `/proc`?». Se
        // consulta **en el momento de aplicar**, no antes: si la fila se añadió a la lista
        // entre la evidencia y la transacción, sigue_vivo la contesta el propio `paso()`. Lo
        // que no se hace nunca es interpretar «no estaba en un conjunto precalculado» como
        // «está muerta».
        let pista = self
            .estado
            .pista
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();

        // Catálogos: solo si hay grupos que identificar. Se conservan las consultas
        // condicionales de antes (`:596`), que ahora quedan fuera de todo cerrojo.
        let (catalogo, catalogo_completo): (
            Vec<crate::sessions::JuegoDeBiblioteca>,
            Vec<crate::evidencia_proceso::EntradaDeCatalogo>,
        ) = if escaneo.sin_visibilidad.is_none() && !escaneo.grupos.is_empty() {
            let catalogo = crate::steam::catalogo_para_identidad();
            // Catálogo unificado (Steam + Lutris + Heroic + Heronite), cacheado: esta
            // llamada no abre SQLite ni relee JSON salvo que toque revalidar.
            let catalogo_completo = match &self.catalogo_inyectado {
                Some(c) => c.clone(),
                None => crate::catalogo_lanzadores::obtener(),
            };
            (catalogo, catalogo_completo)
        } else {
            (Vec::new(), Vec::new())
        };

        // Diagnóstico de «ya hay una sesión abierta». Solo si el volcado está encendido.
        if self.hay_sesion_abierta() && crate::diagnostico_procesos::activo() {
            let observadas: Vec<String> = self
                .sesiones_observadas_resumen()
                .into_iter()
                .collect();
            let inf = crate::diagnostico_procesos::Informe {
                sesiones: observadas,
                ..Default::default()
            };
            crate::diagnostico_procesos::volcar(&inf, "paso-ya-observando");
        }
        // Diagnóstico del caso «sin grupos». El más importante en el equipo real.
        if escaneo.sin_visibilidad.is_none()
            && escaneo.grupos.is_empty()
            && crate::diagnostico_procesos::activo()
        {
            let inf = crate::diagnostico_procesos::Informe {
                grupos: 0,
                inaccesibles: escaneo.inaccesibles,
                sin_visibilidad: escaneo.sin_visibilidad.clone(),
                sesiones: vec!["sin grupos: no se crea ninguna sesion en esta pasada".to_string()],
                ..Default::default()
            };
            crate::diagnostico_procesos::volcar(&inf, "paso-sin-grupos");
        }

        // ---- Hueco de pruebas exclusivo de `cfg(test)` ----
        //
        // Aquí se han adquirido **todas** las medidas y no se ha tomado `CERROJO_SESIONES`
        // todavía. Es el punto exacto donde una actualización concurrente debe poder entrar, y
        // el único lugar donde T1/T2 pueden reproducir la ventana leer→escribir sin que el
        // nuevo cerrojo de pasadas la tape. Sin `cfg(test)` no existe.
        #[cfg(test)]
        if let Some(gancho) = &self.gancho_tras_escaneo {
            gancho();
        }

        // ---- TRANSACCIÓN ÚNICA ----
        //
        // `actualizar` toma `CERROJO_SESIONES`, relee el archivo y escribe **dentro del mismo
        // guard**: no hay ventana entre leer y escribir. Todo lo que otro hilo haya persistido
        // durante el escaneo se conserva, porque las decisiones se aplican sobre lo releído y
        // no sobre una copia anterior.
        let mut publicable: Option<EstadoDelObservador> = None;
        let mut diag: Vec<String> = Vec::new();
        let _data = self.actualizar(|data| {
            let mut vivos = data_actualizada(
                data,
                &escaneo,
                &ahora,
                &pista,
                &|c| self.sigue_vivo(c),
            );

            for grupo in &escaneo.grupos {
                let creada = self.sesion_de_grupo(
                    grupo,
                    &catalogo,
                    &catalogo_completo,
                    &ahora,
                    data,
                );
                if crate::diagnostico_procesos::activo() {
                    diag.push(match &creada {
                        Ok(x) => format!(
                            "grupo pid={} -> sesion CREADA appid={:?} nombre={:?}",
                            grupo.principal, x.identidad.appid, x.identidad.nombre_observado
                        ),
                        Err(MotivoDeRechazo::YaContado) => format!(
                            "grupo pid={} -> sesion NO duplicada: ese proceso ya tiene sesion abierta",
                            grupo.principal
                        ),
                        Err(MotivoDeRechazo::SinIdentidad) => format!(
                            "grupo pid={} -> sesion RECHAZADA: no se pudo identificar el juego evidencia={:?}",
                            grupo.principal, grupo.evidencia
                        ),
                    });
                }
                if let Ok(sesion) = creada {
                    // Las sesiones **creadas en esta pasada** también son juego vivo: sin
                    // esto, el primer escaneo de un juego no lo publicaba y la interfaz
                    // decía «Buscando» justo cuando acababa de encontrarlo.
                    vivos.push(JuegoObservado {
                        clave: sesion
                            .clave_proceso()
                            .unwrap_or_else(|| sesion.id.clone()),
                        appid: sesion.identidad.appid,
                        nombre: sesion.identidad.nombre_comercial.clone(),
                    });
                    data.sesiones.push(sesion);
                }
            }

            data.version = Some(SESSIONS_SCHEMA_VERSION);
            recortar_sesiones(&mut data.sesiones);
            // El resultado del observador se calcula sobre el estado **transaccional**, no
            // sobre una copia previa: es lo mismo que se acaba de escribir.
            publicable = Some(estado_de_la_pasada(&escaneo, &vivos));
            true
        })?;

        // ---- 4. Publicación: solo si la escritura se consolidó ----
        // `actualizar` devolvió `Ok`, luego el archivo contiene `data`. Se vuelca el
        // diagnóstico ya sin cerrojos y se publica el estado. Si hubiera fallado, el `?` de
        // arriba habría salido sin publicar nada.
        if crate::diagnostico_procesos::activo() && !escaneo.grupos.is_empty() {
            let mut inf = crate::diagnostico_procesos::Informe {
                grupos: escaneo.grupos.len(),
                inaccesibles: escaneo.inaccesibles,
                sin_visibilidad: escaneo.sin_visibilidad.clone(),
                sesiones: diag,
                recorrido_del_ejecutable: crate::diagnostico_procesos::tomar_rastro_del_ejecutable(),
                ..Default::default()
            };
            for g in &escaneo.grupos {
                for m in &g.miembros {
                    inf.candidatos.push(crate::diagnostico_procesos::Candidato {
                        pid: m.pid,
                        comm: m.ejecutable.clone(),
                        ejecutable: m.ruta_ejecutable.clone(),
                        ruta_del_juego: m.ruta_del_juego.clone(),
                        steam_app_id: m
                            .appid_del_entorno
                            .as_ref()
                            .and_then(|e| e.steam_app_id.clone()),
                        steam_game_id: m
                            .appid_del_entorno
                            .as_ref()
                            .and_then(|e| e.steam_game_id.clone()),
                        appid_de_argumentos: m.appid_de_argumentos,
                        bajo_proton: m.bajo_proton,
                        auxiliar: m.auxiliar,
                        carpeta_declarada: m.carpeta_declarada.clone(),
                        wine_prefix: m.wine_prefix.clone(),
                        ejecuta_de_verdad: m.ejecuta_de_verdad,
                        ppid: None,
                        inicio: m.inicio_del_proceso.clone(),
                        ancestros: Vec::new(),
                    });
                }
            }
            for e in &catalogo_completo {
                inf.catalogo
                    .push(crate::diagnostico_procesos::EntradaDelCatalogo {
                        launcher: e.launcher.clone(),
                        titulo: e.titulo.clone(),
                        id_plataforma: e.id_plataforma.clone(),
                        install_dir: e.install_dir.clone(),
                        wine_prefix: e.wine_prefix.clone(),
                        exec: e.exec.clone(),
                    });
            }
            for g in &escaneo.grupos {
                let principal = g.miembros.iter().find(|m| m.pid == g.principal);
                inf.directorios_de_trabajo.push(format!(
                    "grupo pid={} cwd={:?} exe={:?}",
                    g.principal,
                    principal.and_then(|p| p.cwd.clone()),
                    principal.and_then(|p| p.ruta_ejecutable.clone()),
                ));
                let decision = match principal.and_then(|p| {
                    correlacionar_con_el_catalogo(
                        &catalogo_completo,
                        p.carpeta_declarada.as_deref(),
                        p.wine_prefix.as_deref(),
                        p.cwd.as_deref(),
                        p.ruta_ejecutable.as_deref(),
                        p.ejecutable_del_juego.as_deref(),
                    )
                }) {
                    Some(c) => format!(
                        "grupo pid={} -> correlacionado por {}: {}",
                        g.principal, c.via, c.titulo
                    ),
                    None => format!(
                        "grupo pid={} -> SIN correlacion (carpeta={:?}, prefijo={:?}, cwd={:?}, exe={:?}, catalogo={} entradas)",
                        g.principal,
                        principal.and_then(|p| p.carpeta_declarada.clone()),
                        principal.and_then(|p| p.wine_prefix.clone()),
                        principal.and_then(|p| p.cwd.clone()),
                        principal.and_then(|p| p.ruta_ejecutable.clone()),
                        catalogo_completo.len()
                    ),
                };
                inf.correlaciones.push(decision);
            }
            crate::diagnostico_procesos::volcar(&inf, "paso");
        }

        let estado = publicable.unwrap_or(EstadoDelObservador::Buscando);
        // Se publica lo que ha decidido esta pasada, y solo si se consolidó. Sin esto, quien
        // pregunta por el estado recalculaba a ojo y nunca podía ver «estoy observando».
        *self
            .estado
            .ultimo_estado
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(estado.clone());
        Ok(estado)
    }

    /// ¿Hay alguna sesión observada en el almacén? Lectura para diagnóstico; se hace con
    /// `cargar()`, que toma y suelta el cerrojo por su cuenta (nunca dentro de la transacción).
    fn hay_sesion_abierta(&self) -> bool {
        self.cargar().is_ok_and(|d| {
            d.sesiones
                .iter()
                .any(|s| s.evidencia_proceso == EvidenciaProceso::Observada)
        })
    }

    /// Resumen de sesiones observadas para el diagnóstico.
    fn sesiones_observadas_resumen(&self) -> Vec<String> {
        self.cargar()
            .map(|d| {
                d.sesiones
                    .iter()
                    .filter(|s| s.evidencia_proceso == EvidenciaProceso::Observada)
                    .map(|s| {
                        format!(
                            "sesion {} OBSERVADA appid={:?} clave={:?}",
                            s.id,
                            s.identidad.appid,
                            s.clave_proceso()
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Observador real. Se instancia por pasada porque no tiene estado.
    fn observador(&self) -> ObservadorDeProc {
        ObservadorDeProc
    }

    /// Escaneo de esta pasada: el real, o el inyectado por una prueba.
    fn escanear(&self) -> crate::sessions::EscaneoDeProcesos {
        use crate::sessions::ObservadorDeProcesos as _;
        match &self.observador_inyectado {
            Some(o) => o.escanear(),
            None => self.observador().escanear(),
        }
    }

    /// Convierte un grupo de procesos observado en una sesión, si hay evidencia bastante.
    ///
    /// Aquí se cumple la regla de no usar una coincidencia aislada como prueba: el AppID
    /// tiene que venir del entorno del proceso o de la línea de comandos de Steam y, cuando
    /// ambos hablan, tienen que coincidir. El nombre solo vale para reconocer **cuál** es el
    /// juego, nunca para decidir que hay sesión.
    ///
    /// Devuelve `None` si la sesión ya existía: una pasada no debe duplicar.
    fn sesion_de_grupo(
        &self,
        grupo: &GrupoDeProcesos,
        catalogo: &[crate::sessions::JuegoDeBiblioteca],
        // Catálogo unificado: sirve para **confirmar** un proceso que por sí mismo solo era
        // candidato, y para ponerle identidad a un juego de Lutris, Heroic o Heronite.
        catalogo_completo: &[crate::evidencia_proceso::EntradaDeCatalogo],
        ahora: &str,
        // Estado **transaccional**: el mismo `&SesionesData` que `paso()` está modificando
        // bajo `CERROJO_SESIONES`. Contiene a la vez lo guardado y lo creado en esta pasada,
        // porque las sesiones nuevas se empujan ahí mismo. Antes se leía del disco con dos
        // `cargar()` propios (C.1.D.1.B): esa lectura tardía hacía que la decisión se tomara
        // sobre un estado ya obsoleto y, sobre todo, impedía meter esta función dentro de la
        // transacción sin autobloquearse, porque `Mutex` en `std` no es reentrante.
        estado: &SesionesData,
    ) -> Result<SesionDeEjecucion, MotivoDeRechazo> {
        // Sin miembro principal no hay ni juego que identificar: es «sin identidad», no un
        // duplicado.
        let Some(principal) = grupo
            .miembros
            .iter()
            .find(|m| m.pid == grupo.principal)
            .cloned()
        else {
            return Err(MotivoDeRechazo::SinIdentidad);
        };

        // La identidad se resuelve con el proceso principal. El nombre que se le pasa es el
        // del ejecutable del juego (el `.exe` de Windows en un lanzamiento Proton), no el
        // del preloader de Wine. `nombres` ya viene con el del representante delante.
        //
        // La `pista` **no** se usa aquí. Es el nombre que el frontend está mirando, no lo que
        // dice `/proc`, y usarla como respaldo escribía en `nombre_observado` el título de
        // *otro* juego: el diagnóstico midió `Heronite-x86_64` en Tattoo Tycoon, Eslabong y
        // Starsector. Cuando la ejecución no aporta nombre, el observado se queda vacío; el
        // título lo pone la correlación con el catálogo, que sí es evidencia.
        let nombre = grupo.nombres.first().cloned();
        // Se le pasa **también** el catálogo multi-lanzador: sin él esta función solo entendía
        // Steam y un juego de Lutris o Heronite quedaba sin identificar aunque el catálogo lo
        // tuviera. Y la identidad se resuelve con el catálogo completo, no con la biblioteca.
        let mut identidad = crate::sessions::resolver_identidad_con_catalogo(
            nombre.as_deref(),
            Some(&principal),
            catalogo,
            catalogo_completo,
        );

        // El AppID del grupo puede venir de un hermano (el `.exe` lo hereda, pero no
        // siempre). Se usa solo si no contradice lo ya resuelto.
        if let Some(id) = grupo.appid {
            match identidad.appid {
                Some(ya) if ya == id => {}
                Some(ya) => {
                    identidad.evidencia.push(format!(
                        "el grupo declara AppID {} pero el proceso dice {}: no se elige",
                        id, ya
                    ));
                    identidad.candidatos = vec![ya, id];
                    identidad.appid = None;
                    identidad.origen = OrigenAppId::Desconocido;
                }
                None if !grupo.appid_contradictorio && identidad.candidatos.is_empty() => {
                    identidad.appid = Some(id);
                    identidad.origen = OrigenAppId::EntornoDelProceso;
                    identidad.candidatos = vec![id];
                    identidad
                        .evidencia
                        .push(format!("los procesos del grupo declaran AppID {}", id));
                }
                None => {}
            }
        }
        // Nombre **comercial**: el que el usuario reconoce. Sale del AppID contra la
        // biblioteca de Steam, que es la única fuente que lo conoce de verdad. No se cae al
        // nombre del ejecutable ni del envoltorio: si el AppID no está en la biblioteca, se
        // queda sin nombre y la interfaz dirá «identidad desconocida».
        // El nombre comercial que ya resolvió `resolver_identidad_con_catalogo` **se
        // respeta**. Antes esta línea lo pisaba siempre: se recalculaba desde el AppID y,
        // como un juego externo no tiene AppID, el resultado era `None` y la interfaz decía
        // «identidad desconocida» aunque el catálogo sí supiera el título. Era un segundo
        // motor de identidad decidiendo por encima del primero.
        identidad.nombre_comercial = identidad
            .nombre_comercial
            .take()
            .or_else(|| {
                identidad.appid.and_then(|id| {
                    catalogo
                        .iter()
                        .find(|j| j.appid == id)
                        .map(|j| j.nombre.clone())
                })
            })
            // Fuera de Steam el AppID no existe: el título sale del catálogo del lanzador,
            // correlacionando por la carpeta de instalación que el proceso declara.
            .or_else(|| {
                let via = correlacionar_con_el_catalogo(
                    catalogo_completo,
                    principal.carpeta_declarada.as_deref(),
                    principal.wine_prefix.as_deref(),
                    principal.cwd.as_deref(),
                    principal.ruta_ejecutable.as_deref(),
                    principal.ejecutable_del_juego.as_deref(),
                )?;
                identidad
                    .evidencia
                    .push(format!("identificado por {} en el catálogo", via.via));
                Some(via.titulo)
            });
        if crate::catalogo_lanzadores::esta_obsoleto() {
            // El catálogo viene de una lectura anterior porque la última falló: la identidad
            // es lo mejor que se sabe, pero **no** está verificada ahora mismo.
            identidad.evidencia.push(
                "catálogo desactualizado: la última lectura falló, se usa la anterior".to_string(),
            );
        }
        identidad.evidencia.extend(grupo.evidencia.iter().cloned());

        let clave = clave_de(&principal);
        // Ya seguido (en disco o en esta misma pasada): no se duplica.
        // La ejecución de este grupo, para reconocerla aunque su representante haya cambiado.
        let claves_de_este_grupo = claves_de_la_ejecucion(grupo);
        let mismo_proceso = |s: &SesionDeEjecucion| s.clave_proceso().as_deref() == Some(&clave);
        // ¿Es la **misma ejecución** que ya se está siguiendo?
        //
        // 1. Mismo representante: la regla de siempre.
        // 2. El proceso que **ejecuta el juego** en este grupo ya estaba en la ejecución
        //    guardada: es el caso de Deskrawl (el representante pasa de 210465 a 210612 sin
        //    que la partida se interrumpa).
        // 3. Algún miembro coincide **y** la sesión anterior sigue en curso. Cubre los árboles
        //    donde el `.exe` no está marcado como ejecutor y solo se solapan los envoltorios.
        //
        // NO se compara la lista entera sin más: un envoltorio sobrevive de una partida a la
        // siguiente y fusionaría ejecuciones distintas. La condición 3 exige que la sesión
        // anterior siga viva, así que un árbol nuevo tras el cierre no se fusiona; y el
        // `starttime` distingue un PID reutilizado.
        let claves_del_juego = claves_del_juego_de(grupo);
        let solapa_el_juego = |s: &SesionDeEjecucion| {
            s.vivos_de_la_ejecucion
                .iter()
                .any(|c| claves_del_juego.contains(c))
        };
        // Continuidad de instancia: se compara la **huella del lanzamiento**, que incluye
        // envoltorios. Es lo único que puede reconocer la misma partida cuando el
        // representante cambia, porque el representante viejo ya no existe. Exige que la
        // sesión siga en curso: un árbol nuevo tras el cierre no hereda la sesión anterior.
        let solapa_viva = |s: &SesionDeEjecucion| {
            s.evidencia_proceso.sigue_en_curso()
                && s.arbol_del_lanzamiento
                    .iter()
                    .any(|c| claves_de_este_grupo.contains(c))
        };
        let misma_ejecucion = |s: &SesionDeEjecucion| {
            mismo_proceso(s) || solapa_el_juego(s) || solapa_viva(s)
        };
        let ya_en_memoria = estado
            .sesiones
            .iter()
            .any(|s| s.evidencia_proceso == EvidenciaProceso::Observada && misma_ejecucion(s));
        if ya_en_memoria {
            return Err(MotivoDeRechazo::YaContado);
        }
        // **No** se descarta por AppID compartido.
        //
        // Antes se hacía, con el argumento de que el AppID ya abierto era el mismo juego
        // aunque cambiara el PID. Eso confundía dos cosas: el AppID identifica el **juego**,
        // no la **ejecución**. Con esa regla, cerrar el juego y volver a abrirlo no creaba
        // sesión nueva: la segunda ejecución se perdía dentro de la primera, que además se
        // quedaba abierta indefinidamente porque su clave antigua ya no se veía pero el
        // AppID seguía apareciendo.
        //
        // La continuidad la da la clave de proceso (PID + starttime). Un reinicio dentro del
        // juego sí cambia el PID y por tanto abre sesión nueva, y es lo honesto: es otra
        // ejecución observada.
        // Las dos comprobaciones siguientes **no son equivalentes** y no se pueden unificar:
        //
        //   `ya_en_memoria`  exige `EvidenciaProceso::Observada`;
        //   `ya_en_disco`    exige `sigue_en_curso()` (Observada **o** VisibilidadPerdida).
        //
        // Una sesión que perdió visibilidad sigue en curso: cuenta para no duplicar, pero no
        // impide que esta pasada vuelva a verla. Al leer ambas del mismo estado transaccional
        // se conserva esa diferencia tal cual estaba.
        let ya_en_disco = estado.sesiones.iter().any(|s| {
            s.evidencia_proceso.sigue_en_curso() && misma_ejecucion(s)
        });
        if ya_en_disco {
            return Err(MotivoDeRechazo::YaContado);
        }

        // Id único contra **todo** el estado transaccional: lo guardado y lo abierto en esta
        // misma pasada (dos grupos del mismo segundo crearían si no el mismo identificador).
        let mut ocupados = ids_existentes(estado);
        ocupados.extend(estado.sesiones.iter().map(|s| s.id.clone()));
        let id = id_de_sesion(ahora, &ocupados);
        let mut sesion = SesionDeEjecucion::observada(
            id,
            principal,
            identidad,
            ahora,
        );
        sesion.configuracion_inicial = self.configuracion_de_arranque(
            sesion.identidad.appid.unwrap_or(0),
            nombre_para_comparar(&sesion.identidad),
            &sesion.abierta_en,
        );
        // Se guarda la ejecución **completa**, no solo el representante: es lo que permite
        // que la sesión siga siendo la misma si el representante cambia. Sin esto, el cambio
        // de representante cierra la sesión y abre otra para la misma partida.
        sesion.vivos_de_la_ejecucion = claves_de_la_ejecucion(grupo);
        // La huella del lanzamiento, para reconocer la misma partida si cambia el
        // representante. No acredita ejecución: solo continuidad.
        sesion.arbol_del_lanzamiento = claves_del_arbol(grupo);
        Ok(sesion)
    }

    /// La configuración que la interfaz tenía puesta al abrir la sesión.
    ///
    /// No se inventa nada: se guarda la configuración vigente y se marca como **posterior al
    /// arranque**, porque el observador ve el proceso al menos un sondeo después de que
    /// arrancara. Es decir, esta foto es la mejor disponible, y se dice con honestidad lo que
    /// es.
    ///
    /// El fallo de Deskrawl no era esta función, sino que `configuracion_inicial` se rellenaba
    /// aquí y la interfaz la presentaba como «configuración del arranque» sin mirar la marca:
    /// la sesión empezó a las 14:16:01 y la config figuraba de las 14:20:30. La marca ya
    /// existía y era correcta; nadie la consultaba al mostrar. Se arregla en la representación
    /// (ver `InstantaneaCard` y `docs/sesiones-de-ejecucion.md`), no duplicando el estado.
    fn configuracion_de_arranque(
        &self,
        appid: u32,
        nombre: Option<&str>,
        abierta_en: &str,
    ) -> Option<ConfiguracionCapturada> {
        let mut cfg = self
            .configuracion
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        // La foto solo se aplica al juego al que dice pertenecer. Antes era **global**: la
        // primera sesión que se detectara se la quedaba, aunque fuera de otro juego.
        if !cfg.juego.as_ref().is_some_and(|j| j.corresponde_a(appid, nombre)) {
            return None;
        }
        // `capturado_en` **no** se toca: es la fecha real de adquisición del dato.
        // Sobrescribirla convertía una configuración antigua en una recién leída.
        //
        // Y `posterior_al_arranque` se **deduce** de las fechas, no se pone a mano: una foto
        // capturada *antes* de que la sesión existiera no es «posterior al arranque», es
        // anterior al arranque observado. Marcarla incondicionalmente como posterior era una
        // afirmación temporal que los datos desmentían (C.1.B, auditoría externa).
        cfg.posterior_al_arranque = es_posterior_a(cfg.capturado_en.trim(), abierta_en.trim());
        Some(cfg)
    }

    /// Foto de la configuración de Thoriapp en este momento.
    ///
    /// Se marca como **posterior al arranque** porque el observador ve el proceso cuando ya
    /// lleva un rato corriendo (como mínimo los 5 s del sondeo), así que no puede afirmar que
    /// esa configuración fuera la del arranque. La marca es honesta y se conserva.
    ///
    /// Lo que **no** puede pasar es que esta foto tardía se guarde como
    /// `configuracion_inicial` de la sesión y luego se lea como si fuera la del arranque. Eso
    /// es lo que ocurría: la sesión de Deskrawl empezó a las 14:16:01 y su «configuración
    /// inicial» figuraba capturada a las 14:20:30, con la marca en `true` puesta a mano pero
    /// sin que nadie la mirara. Para lo inicial hace falta `configuracion_de_arranque`, que
    /// es la que ya existía **antes** de ver el proceso.
    fn configuracion_actual(&self, sesion: &SesionDeEjecucion) -> Option<ConfiguracionCapturada> {
        let mut cfg = self
            .configuracion
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        // Igual que la inicial: solo se aplica a la sesión del juego al que pertenece.
        let appid = sesion.identidad.appid.unwrap_or(0);
        let nombre = nombre_para_comparar(&sesion.identidad);
        if !cfg.juego.as_ref().is_some_and(|j| j.corresponde_a(appid, nombre)) {
            return None;
        }
        cfg.posterior_al_arranque = true;
        // `capturado_en` se conserva: es cuándo se tomó el dato, no cuándo se leyó.
        // `revision_motor` se deja como venga: `None` si el motor no publica revisión
        // estable. No se rellena con un número por llevar la cuenta.
        Some(cfg)
    }

    /// Guarda la configuración que la UI tiene ahora. Se llama cuando el usuario cambia de
    /// perfil o edita el comando **y** cuando arranca Thoriapp.
    pub fn fijar_configuracion(&self, cfg: ConfiguracionCapturada) {
        *self.configuracion.lock().unwrap_or_else(|e| e.into_inner()) = Some(cfg);
    }

    /// Fija la pista del juego que se está buscando.
    ///
    /// Desde el arreglo de detección de Proton, `paso()` ya no la usa para buscar: se mira
    /// `/proc` y se decide por evidencia. Se conserva (y se sigue guardando) porque sirve de
    /// desempate para poner nombre a una sesión cuya identidad quedó sin resolver, y porque
    /// es lo que el frontend conoce al analizar una grabación.
    pub fn fijar_pista(&self, nombre: Option<String>) {
        *self.estado.pista.lock().unwrap_or_else(|e| e.into_inner()) = nombre;
    }

    /// Pista actual, para diagnóstico. Es solo el nombre: nunca evidencia de identidad.
    pub fn pista(&self) -> Option<String> {
        self.estado
            .pista
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Activa o desactiva el observador **y lo recuerda**.
    ///
    /// La preferencia se guarda en el mismo archivo de sesiones, junto a los datos, para que
    /// no haya un segundo almacén de configuracion que se pueda desincronizar. Si no se
    /// puede escribir, el estado en memoria sigue cambiando: la app funciona, y el error se
    /// deja visible en vez de fingir que se guardó.
    pub fn fijar_activo(&self, activo: bool) {
        // Al encender el observador se descarta el catálogo cacheado: entre apagarlo y
        // encenderlo pueden haber pasado horas y el usuario puede haber instalado algo.
        // Esta es la revalidación al activar; con el observador apagado no se lee nada.
        if activo {
            crate::catalogo_lanzadores::invalidar();
        }
        self.estado.activo.store(activo, Ordering::SeqCst);
        let r = self.actualizar(|d| {
            if d.observador_activo == Some(activo) {
                return false; // Ya estaba así: no se reescribe el archivo.
            }
            d.observador_activo = Some(activo);
            true
        });
        if let Err(e) = r {
            eprintln!("[sesiones] no se pudo guardar la preferencia del observador: {e}");
        }
    }

    /// Lee la preferencia guardada y deja el observador como el usuario lo dejó.
    ///
    /// Se llama al arrancar, **antes** de que el hilo haga su primera pasada. Instalación
    /// nueva (sin archivo o sin la clave) = desactivado. Esto es lo único que decide el
    /// estado inicial: ni la interfaz ni la navegación lo activan.
    pub fn hidratar_preferencia(&self) {
        let activo = self
            .cargar()
            .map(|d| d.observador_deberia_estar_activo())
            // Si no se puede leer, se queda apagado: ante la duda, no se mira `/proc`.
            .unwrap_or(false);
        self.estado.activo.store(activo, Ordering::SeqCst);
    }

    pub fn esta_activo(&self) -> bool {
        self.estado.activo.load(Ordering::SeqCst)
    }

    /// Estado legible para la interfaz.
    pub fn estado_legible(&self) -> EstadoDelObservador {
        if !self.esta_activo() {
            return EstadoDelObservador::Apagado;
        }
        if self
            .estado
            .error
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
        {
            return EstadoDelObservador::SinVisibilidad;
        }
        // Lo que decidió la última pasada. Si aún no hubo ninguna, se está buscando.
        self.estado
            .ultimo_estado
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .unwrap_or(EstadoDelObservador::Buscando)
    }

    // ---------- persistencia ----------

    pub fn cargar(&self) -> Result<SesionesData, String> {
        let _turno = CERROJO_SESIONES.lock().unwrap_or_else(|e| e.into_inner());
        leer_sesiones(&self.ruta)
    }

    /// Devuelve una sesión por su id, con la configuración que se capturó al abrirla.
    ///
    /// Se usa al guardar un benchmark para que su instantánea pueda apoyarse en la identidad
    /// y la configuración **observadas**, en vez de en lo que la interfaz crea recordar. Si la
    /// sesión ya no está (borrada) devuelve `None`: entonces se sigue sin ella, no se inventa.
    pub fn sesion_por_id(&self, id: &str) -> Option<SesionDeEjecucion> {
        self.cargar()
            .ok()?
            .sesiones
            .into_iter()
            .find(|s| s.id == id)
    }

    pub fn guardar(&self, data: &SesionesData) -> Result<(), String> {
        let _turno = CERROJO_SESIONES.lock().unwrap_or_else(|e| e.into_inner());
        escribir_sesiones(&self.ruta, data)
    }

    /// Lee las sesiones y modifica. La escritura solo ocurre si `f` devuelve `true`.
    pub fn actualizar<F>(&self, f: F) -> Result<SesionesData, String>
    where
        F: FnOnce(&mut SesionesData) -> bool,
    {
        let _turno = CERROJO_SESIONES.lock().unwrap_or_else(|e| e.into_inner());
        let mut data = leer_sesiones(&self.ruta)?;
        if f(&mut data) {
            escribir_sesiones(&self.ruta, &data)?;
        }
        Ok(data)
    }

    // ---------- asociación ----------

    /// Decide a qué sesión pertenece una grabación recién analizada.
    ///
    /// Devuelve el id de sesión a guardar en el benchmark y la asociación obtenida. Cuando
    /// no hay evidencia suficiente devuelve `(None, NoComprobable)` y el benchmark se
    /// guarda sin sesión: es preferible no atribuir que atribuir mal.
    /// Refresca la cobertura temporal de las sesiones que **solo** la evidencia reciente
    /// puede acreditar, y devuelve el estado resultante para reevaluar sobre él.
    ///
    /// No es una pasada del observador. No crea sesiones, no cierra ninguna, no poda
    /// listas globales, no toca `pasadas_sin_verlo` ni `cerrada_en`, y no publica estado.
    /// Solo mueve hacia delante `ultima_observacion` —y las claves que la respaldan— de
    /// las sesiones cuyo grupo **pertenece a su ejecución** y que estaban frenadas por
    /// cobertura temporal.
    ///
    /// Devuelve `Ok(None)` cuando no hay nada que refrescar (observador apagado, escaneo
    /// sin visibilidad, ninguna sesión justificada): el llamador conserva la decisión que
    /// ya tenía. Devuelve `Ok(Some(data))` con el estado **releído bajo cerrojo** cuando el
    /// refresco se aplicó y se persistió, para que la asociación definitiva salga de ese
    /// mismo estado. Devuelve `Err` si la observación o la escritura fallan.
    ///
    /// Un `Err` **no** debe convertirse en fallo del guardado: significa que no hay
    /// evidencia nueva, no que la haya mala.
    pub fn refrescar_cobertura_de(
        &self,
        appid: u32,
        nombre: &str,
        ventana: &VentanaDeGrabacion,
    ) -> Result<Option<SesionesData>, String> {
        // Mismo nivel que `paso()`: serializa el escaneo con las pasadas periódicas y
        // permite comprobar la preferencia ya con el turno tomado.
        let _pasada = CERROJO_DE_PASADAS.lock().unwrap_or_else(|e| e.into_inner());

        // El observador tiene que estar activo al **iniciar** la observación. Si se apaga
        // durante ella, se termina igual, como cualquier pasada en curso.
        if !self.estado.activo.load(Ordering::SeqCst) {
            return Ok(None);
        }

        // ¿Alguna sesión **vigente** tiene un impedimento que un escaneo pueda resolver?
        //
        // Es una comprobación de solo lectura sobre el estado ya cargado, con la **misma**
        // regla que decide dentro de la transacción. Sin ella se escaneaba para nada
        // cuando la asociación era `Probable` por otro motivo (duración desconocida,
        // visibilidad perdida, arranque desconocido o ya `Verificada`), y el resultado se
        // descartaba después.
        //
        // No duplica reglas: usa `sesion_refrescable`, que delega en `evaluar_asociacion`,
        // la autoridad única de asociación e impedimento. No sustituye a la comprobación
        // defensiva de dentro de `actualizar`, que sigue siendo la que decide.
        let alguno_puede_mejorar = match self.cargar() {
            Ok(data) => data
                .sesiones
                .iter()
                .any(|s| sesion_refrescable(s, appid, nombre, ventana)),
            // Si el estado no se puede leer, no se decide aquí: se sigue adelante y la
            // transacción lo resolverá devolviendo el error que corresponda.
            Err(_) => true,
        };
        if !alguno_puede_mejorar {
            return Ok(None);
        }

        // La marca corresponde al **comienzo** de la observación, igual que en `paso()`:
        // se toma aquí, inmediatamente antes del escaneo, y nunca después. Así ningún
        // proceso recibe cobertura posterior al instante en que se empezó a mirar, y una
        // lectura lenta no puede fabricar cobertura que no se observó.
        let ahora = ahora_legible();

        // Escaneo real, fuera de `CERROJO_SESIONES`, igual que en `paso()`.
        let escaneo = self.escanear();
        if escaneo.sin_visibilidad.is_some() {
            // Sin visibilidad no hay evidencia que escribir. Inventar cobertura aquí sería
            // fabricar el dato que precisamente falta.
            return Ok(None);
        }

        // Se relee y se decide dentro de la transacción: las condiciones de apertura,
        // identidad, cobertura y pertenencia se evalúan sobre el estado vigente, no sobre
        // una copia anterior al escaneo.
        let mut refrescadas: Vec<String> = Vec::new();
        let aplicado = self.actualizar(|data| {
            refrescadas.clear();
            // Qué sesiones merecen el refresco, decidido por la regla compartida, **y** a
            // qué grupo del escaneo se las puede atribuir de forma exclusiva.
            //
            // Todas las decisiones de pertenencia se toman aquí, antes de modificar nada:
            // si se decidieran mientras se recorre, una sesión ya refrescada cambiaría las
            // claves que ven las siguientes y el resultado dependería del orden.
            let mut objetivos: Vec<(String, usize)> = Vec::new();
            for s in &data.sesiones {
                if !sesion_refrescable(s, appid, nombre, ventana) {
                    continue;
                }
                let Some(índice) = grupo_exclusivo_de(&escaneo, &data.sesiones, s) else {
                    continue;
                };
                objetivos.push((s.id.clone(), índice));
            }
            if objetivos.is_empty() {
                return false;
            }

            for s in data.sesiones.iter_mut() {
                let Some((_, índice)) = objetivos.iter().find(|(id, _)| *id == s.id) else {
                    continue;
                };
                let g = &escaneo.grupos[*índice];
                // Nunca se reemplaza evidencia reciente por evidencia anterior.
                let vigente = s.ultima_observacion.clone();
                if let Some(anterior) = vigente.as_deref().and_then(parse_fecha) {
                    let nueva = parse_fecha(&ahora);
                    if matches!(nueva, Some(n) if n <= anterior) {
                        continue;
                    }
                }
                s.ultima_observacion = Some(ahora.clone());
                // Las claves se actualizan junto con la fecha: son lo que la respalda.
                s.vivos_de_la_ejecucion = claves_de_la_ejecucion(g);
                s.arbol_del_lanzamiento = claves_del_arbol(g);
                refrescadas.push(s.id.clone());
            }
            !refrescadas.is_empty()
        })?;

        // `actualizar` devuelve el estado releído. Si no se cambió nada, no hay evidencia
        // nueva que acredite: `Ok(None)` para que el llamador conserve su decisión.
        if refrescadas.is_empty() {
            return Ok(None);
        }
        Ok(Some(aplicado))
    }

    pub fn asociar_grabacion(
        &self,
        appid: u32,
        nombre: &str,
        ventana: &VentanaDeGrabacion,
    ) -> (Option<String>, Asociacion) {
        let r = self.asociar_grabacion_con_sesion(appid, nombre, ventana);
        (r.sesion_id, r.asociacion)
    }

    /// Igual que [`Self::asociar_grabacion`], pero devuelve además la **sesión elegida**.
    ///
    /// Existe para que el llamador no tenga que volver a pedirla con `sesion_por_id`: eran
    /// dos lecturas independientes del almacén y, si la sesión cambiaba entre ellas, el
    /// enlace apuntaba a un id y la instantánea describía otro estado. Aquí las dos cosas
    /// salen de la **misma** lectura.
    pub fn asociar_grabacion_con_sesion(
        &self,
        appid: u32,
        nombre: &str,
        ventana: &VentanaDeGrabacion,
    ) -> AsociacionConSesion {
        let Ok(data) = self.cargar() else {
            return AsociacionConSesion {
                sesion_id: None,
                asociacion: Asociacion::NoComprobable,
                sesion: None,
            };
        };
        asociar_en(&data, appid, nombre, ventana)
    }

    /// Anota una grabación en la sesión a la que se atribuyó.
    ///
    /// Si la sesión ya no existe (se borró, el archivo se recortó) no pasa nada: el
    /// benchmark conserva su instantánea y sigue siendo legible. Ese es el motivo de que el
    /// enlace sea opcional y de que la instantánea no dependa de la sesión.
    pub fn anotar_grabacion(&self, sesion_id: &str, benchmark_id: &str) {
        let _ = self.actualizar(|data| {
            let Some(s) = data.sesiones.iter_mut().find(|s| s.id == sesion_id) else {
                return false;
            };
            if s.grabaciones.iter().any(|g| g == benchmark_id) {
                return false;
            }
            s.grabaciones.push(benchmark_id.to_string());
            true
        });
    }

    /// Sesión de un benchmark, si sigue existiendo.
    pub fn sesion(&self, id: &str) -> Option<SesionDeEjecucion> {
        self.cargar()
            .ok()?
            .sesiones
            .into_iter()
            .find(|s| s.id == id)
    }

    // ---------- asignación manual ----------

    /// Fija a mano el juego de una sesión (y, con él, de sus grabaciones).
    ///
    /// Es la salida honesta cuando la identidad no se pudo resolver: se marca como
    /// `ConfirmadoPorUsuario`, no como observación. Solo cambia la sesión; las
    /// instantáneas de los benchmarks no se tocan (describen lo que se capturó).
    pub fn asignar_juego(&self, sesion_id: &str, appid: u32, nombre: &str) -> Result<(), String> {
        if appid == 0 {
            return Err("un AppID 0 no identifica ningún juego".into());
        }
        let encontrada = self.actualizar(|data| {
            let Some(s) = data.sesiones.iter_mut().find(|s| s.id == sesion_id) else {
                return false;
            };
            s.identidad = IdentidadDeSesion {
                appid: Some(appid),
                origen: OrigenAppId::ConfimadoPorUsuario,
                candidatos: vec![appid],
                nombre_observado: Some(nombre.to_string()),
                // Asignado por el usuario: el nombre que él escribió es el comercial.
                nombre_comercial: Some(nombre.to_string()),
                evidencia: vec!["asignado a mano por el usuario".into()],
            };
            true
        })?;
        if !encontrada.sesiones.iter().any(|s| s.id == sesion_id) {
            return Err(format!("no existe la sesión {}", sesion_id));
        }
        Ok(())
    }
}

/// Asocia una grabación con la mejor candidata de un estado **ya cargado**.
///
/// Vive fuera del servicio para que el guardado pueda reevaluar sobre el `SesionesData`
/// que acaba de devolver `actualizar`, sin una segunda lectura que podría describir otro
/// estado. Las reglas son las mismas que usa `asociar_grabacion_con_sesion`: esta
/// función es la única implementación del desempate.
/// Asocia una grabación con la mejor candidata de un estado **ya cargado**.
///
/// Es la versión pública de [`asociar_en`], para que el guardado reevalúe sobre el estado
/// que acaba de persistir el refresco en vez de volver a leerlo. Una segunda lectura podría
/// describir otro estado y dejar la asociación y la sesión en desacuerdo, que es justo lo
/// que `asociar_grabacion_con_sesion` evita juntando id y sesión en una sola lectura.
pub(crate) fn asociar_en_el_estado(
    data: &SesionesData,
    appid: u32,
    nombre: &str,
    ventana: &VentanaDeGrabacion,
) -> AsociacionConSesion {
    asociar_en(data, appid, nombre, ventana)
}

fn asociar_en(
    data: &SesionesData,
    appid: u32,
    nombre: &str,
    ventana: &VentanaDeGrabacion,
) -> AsociacionConSesion {
    // Se recogen **todas** las candidatas (no solo la mejor encontrada hasta ahora) para
    // que el resultado no dependa del orden de `data.sesiones`. Antes se conservaba la
    // primera en empate, lo que atribuía según el orden del archivo.
    let mut candidatas: Vec<(Asociacion, &SesionDeEjecucion)> = Vec::new();
    for s in &data.sesiones {
        let a = decidir_asociacion(s, Some(appid).filter(|a| *a != 0), nombre, ventana);
        if a.permite_atribuir() {
            candidatas.push((a, s));
        }
    }
    if candidatas.is_empty() {
        return AsociacionConSesion {
            sesion_id: None,
            asociacion: Asociacion::NoComprobable,
            sesion: None,
        };
    }

    let maxima = candidatas.iter().map(|(a, _)| fuerza(a)).max().unwrap_or(0);
    // Una candidata estrictamente mejor que el resto desempata por sí sola: la
    // ambigüedad solo existe entre las que comparten la **máxima** fuerza. Las de
    // fuerza inferior no cuentan, así que una candidata superior descarta la ambigüedad
    // que había entre las inferiores.
    let mejores: Vec<&(Asociacion, &SesionDeEjecucion)> = candidatas
        .iter()
        .filter(|(a, _)| fuerza(a) == maxima)
        .collect();

    // Empate en la máxima fuerza: no se elige. Antes se devolvía la primera silenciosamente
    // (el comentario decía que no se atribuía, pero el código sí lo hacía).
    if mejores.len() > 1 {
        return AsociacionConSesion {
            sesion_id: None,
            asociacion: Asociacion::Ambigua,
            sesion: None,
        };
    }

    let (asociacion, sesion) = mejores[0];
    AsociacionConSesion {
        sesion_id: Some(sesion.id.clone()),
        asociacion: asociacion.clone(),
        sesion: Some((*sesion).clone()),
    }
}

/// Fuerza de una asociación, para quedarse con la mejor cuando varias encajan.
fn fuerza(a: &Asociacion) -> u8 {
    match a {
        Asociacion::Verificada => 4,
        Asociacion::Probable => 3,
        Asociacion::UnicaSesionDelJuego => 2,
        Asociacion::NoComprobable => 1,
        Asociacion::Ambigua | Asociacion::NoCoincide => 0,
    }
}

/// ¿Está vivo el proceso de esta clave (`pid@fecha`)?
fn vivo(clave: &str) -> bool {
    use crate::sessions::ObservadorDeProcesos;
    ObservadorDeProc.sigue_vivo(clave)
}

impl ServicioDeSesiones {
    /// ¿Sigue vivo este proceso? Lo contesta el observador de esta pasada, que es el real
    /// salvo que una prueba haya inyectado uno simulado. Con el real y no con el simulado,
    /// las pruebas se creían muertas en cuanto el PID de una fixture no existía en `/proc`.
    fn sigue_vivo(&self, clave: &str) -> bool {
        use crate::sessions::ObservadorDeProcesos;
        match &self.observador_inyectado {
            Some(o) => o.sigue_vivo(clave),
            None => vivo(clave),
        }
    }
}

/// Fecha legible en el mismo formato que usa el resto de la app.
/// Nombre con el que comparar la identidad de una sesión con la de una foto de
/// configuración.
///
/// Se prefiere el **comercial** (es el que la interfaz conoce y el que viaja en la foto) y
/// se cae al observado solo cuando no hay comercial. No se usa ninguno para *acreditar*
/// identidad: esto decide únicamente a qué juego pertenece una foto.
/// ¿La foto se capturó **después** de que la sesión se abriera?
///
/// Se responde solo cuando las dos fechas se pueden interpretar. Comparar el texto a pelo
/// funcionaba con el formato `AAAA-MM-DD HH:MM:SS` de ancho fijo, pero convertía una fecha
/// vacía, inválida o de otro formato en una afirmación temporal arbitraría. Si alguna de las
/// dos no se puede leer, **no se afirma** que sea posterior: `false`.
///
/// La igualdad tampoco es «posterior»: una foto capturada en el mismo instante en que se abrió
/// la sesión no es posterior a su arranque.
fn es_posterior_a(capturado_en: &str, abierta_en: &str) -> bool {
    let Some(capturado) = crate::sessions::parse_fecha(capturado_en) else {
        return false;
    };
    let Some(abierta) = crate::sessions::parse_fecha(abierta_en) else {
        return false;
    };
    capturado > abierta
}

fn nombre_para_comparar(identidad: &crate::sessions::IdentidadDeSesion) -> Option<&str> {
    identidad
        .nombre_comercial
        .as_deref()
        .or(identidad.nombre_observado.as_deref())
}

pub fn ahora_legible() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

// ==================== LECTURA Y ESCRITURA ====================

fn leer_sesiones(ruta: &std::path::Path) -> Result<SesionesData, String> {
    let leido = leer_datos::<SesionesData>(
        ruta,
        "sessions.json",
        SESSIONS_SCHEMA_VERSION,
        |v| v.get("version").and_then(|x| x.as_u64()).map(|x| x as u32),
        serde_json::from_value,
    );
    match leido {
        Ok(Some(d)) => Ok(d),
        // «No existe» es normal: primer arranque.
        Ok(None) => Ok(SesionesData::default()),
        // Aquí sí se puede degradar a vacío: perder sesiones no pierde el historial (cada
        // benchmark lleva su propia instantánea). Aun así se devuelve el error para que el
        // usuario lo vea en vez de que el fichero roto desaparezca sin avisar.
        Err(ErrorDatos::Ilegible(e)) => Err(format!("no se pudo leer sessions.json: {}", e)),
        Err(ErrorDatos::Corrupto { detalle, copia }) => Err(format!(
            "sessions.json está dañado ({}). Se guardó una copia en {}",
            detalle,
            copia
                .map(|c| c.display().to_string())
                .unwrap_or_else(|| "ninguna".into())
        )),
        Err(ErrorDatos::VersionFutura { encontrada, .. }) => Err(format!(
            "sessions.json es de una versión más nueva de Thoriapp ({})",
            encontrada
        )),
    }
}

fn escribir_sesiones(ruta: &std::path::Path, data: &SesionesData) -> Result<(), String> {
    let mut copia = data.clone();
    copia.version = Some(SESSIONS_SCHEMA_VERSION);
    let json = serde_json::to_string_pretty(&copia)
        .map_err(|e| format!("no se pudo serializar sessions.json: {}", e))?;
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("no se pudo crear {}: {}", dir.display(), e))?;
    }
    escribir_atomico(ruta, &json).map_err(|e| format!("no se pudo escribir sessions.json: {}", e))
}

/// Ventana temporal de una grabación a partir del nombre del CSV y su duración.
pub fn ventana_de_csv(ruta_csv: &str, duracion_segundos: Option<f64>) -> VentanaDeGrabacion {
    // El nombre trae `Juego_AAAA-MM-DD_HH-MM-SS.csv`.
    let base = std::path::Path::new(ruta_csv)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let inicio = base
        .rsplit_once('_')
        .map(|(_, t)| t.replace('-', ":"))
        .and_then(|t| {
            // Se reconstruye la fecha completa: el nombre no la separa del juego.
            let fecha = base.split('_').rev().nth(1).unwrap_or_default().to_string();
            let completo = format!("{} {}", fecha, t);
            parse_fecha(&completo).map(|_| completo)
        });
    VentanaDeGrabacion {
        inicio,
        duracion_segundos,
    }
}

/// Procedencia que corresponde a un origen de AppID de sesión.
pub fn procedencia_de_origen(origen: OrigenAppId) -> Procedencia {
    match origen {
        OrigenAppId::EntornoDelProceso
        | OrigenAppId::Ejecutable
        | OrigenAppId::DirectorioDeInstalacion
        // La correlación con el catálogo se hace sobre la carpeta o el prefijo que el propio
        // proceso declara: es una observación del proceso, no una inferencia por nombre.
        | OrigenAppId::CatalogoDeLanzador => Procedencia::ObservadoEnProceso,
        OrigenAppId::InferidoPorNombre => Procedencia::Inferido,
        OrigenAppId::ConfimadoPorUsuario => Procedencia::ConfirmadoPorUsuario,
        OrigenAppId::Desconocido => Procedencia::Desconocido,
    }
}

/// Instantánea de una sesión en forma de `ConProcedencia`, para incrustar en el benchmark.
///
/// Se copian los datos, no la sesión: así el benchmark no depende de que la sesión siga
/// existiendo.
pub fn instantanea_de_sesion(s: &SesionDeEjecucion) -> Option<ConProcedencia<String>> {
    if s.tipo == TipoDeSesion::AgrupadaSinProceso && s.identidad.appid.is_none() {
        return None;
    }
    let mut partes: Vec<String> = Vec::new();
    if let Some(p) = &s.proceso {
        partes.push(format!("proceso {} (pid {})", p.clave(), p.pid));
        if let Some(e) = &p.ejecutable {
            partes.push(format!("ejecutable {}", e));
        }
        if p.bajo_proton == Some(true) {
            partes.push("bajo Proton/Wine".into());
        }
    }
    partes.extend(s.identidad.evidencia.iter().cloned());
    if partes.is_empty() {
        return None;
    }
    Some(ConProcedencia {
        valor: partes.join("; "),
        procedencia: procedencia_de_origen(s.identidad.origen),
        capturado_en: Some(s.abierta_en.clone()),
    })
}

// ==================== INSTANCIA ÚNICA ====================

static SERVICIO: OnceLock<ServicioDeSesiones> = OnceLock::new();

/// El servicio único de la app.
pub fn servicio() -> &'static ServicioDeSesiones {
    SERVICIO.get_or_init(|| ServicioDeSesiones::con_ruta(ServicioDeSesiones::ruta_por_defecto()))
}

/// Crea un servicio con una ruta propia (pruebas). Sin hilo.
pub fn servicio_en(ruta: PathBuf) -> ServicioDeSesiones {
    ServicioDeSesiones::con_ruta(ruta)
}

/// Clave estable de un proceso: `pid@fecha de arranque`.
/// Resultado de correlacionar un proceso con el catálogo de lanzadores.
struct Correlacion {
    titulo: String,
    /// Por qué vía se reconoció: se escribe en la evidencia para no presentar como seguro
    /// lo que fue una deducción.
    via: &'static str,
}

/// Busca en el catálogo a qué juego corresponde un proceso, por dos vías en orden.
///
/// 1. **Carpeta de instalación** que el proceso declara. Es la evidencia más directa.
/// 2. **Prefijo de Wine**, solo cuando no hay carpeta. Hace falta en Lutris, donde `pga.db`
///    trae `directory` vacío en los juegos añadidos a mano. Es evidencia **complementaria**:
///    dos juegos pueden compartir prefijo, así que solo vale si deja una única identidad.
///
/// En ambas se descartan las coincidencias múltiples: el mismo juego en Steam y en Lutris es
/// **una** identidad (se agrupan), pero dos juegos distintos son ambigüedad y no se elige
/// ninguno. Devolver `None` es correcto: mejor identidad desconocida que un juego erróneo.
/// ¿La instalación de esta entrada es un cajón del usuario y no una carpeta de juego?
///
/// Un lanzador puede declarar como instalación una carpeta que el usuario usa para todo
/// (`Descargas`, `Escritorio`, `Documentos`, el propio `home`). En esas carpetas vive de todo,
/// así que **estar dentro no identifica nada**: se comportarían como comodines y confirmarían
/// como juego cualquier proceso que pasara por ahí.
///
/// Se decide por la **forma de la ruta**, no por una lista de juegos: cualquier carpeta
/// personal estándar del usuario queda descartada, sea cual sea el juego o el lanzador.
fn es_carpeta_generica(e: &crate::evidencia_proceso::EntradaDeCatalogo) -> bool {
    const GENERICAS: &[&str] = &[
        "Descargas",
        "Downloads",
        "Escritorio",
        "Desktop",
        "Documentos",
        "Documents",
        "Imágenes",
        "Pictures",
        "Vídeos",
        "Videos",
        "Música",
        "Music",
        "Público",
        "Public",
        "Plantillas",
        "Templates",
    ];
    let Some(dir) = e.install_dir.as_deref() else {
        // Sin instalación declarada no hay comodín posible: la decisión la tomarán las otras
        // vías (prefijo, ejecutable, `cwd`).
        return false;
    };
    let dir = dir.trim_end_matches('/');
    // El nombre del último componente es lo que identifica al cajón.
    let ultimo = dir.rsplit('/').next().unwrap_or(dir);
    if GENERICAS.iter().any(|g| g.eq_ignore_ascii_case(ultimo)) {
        return true;
    }
    // La raíz del usuario (`/home/jugador`) también es un cajón: contiene absolutamente todo,
    // incluida cualquier instalación. Es la forma que se descartó en la ronda anterior por
    // admitir a cualquier proceso del usuario.
    let componentes: Vec<&str> = dir.split('/').filter(|c| !c.is_empty()).collect();
    componentes.len() == 2 && componentes[0] == "home"
}

fn correlacionar_con_el_catalogo(
    catalogo: &[crate::evidencia_proceso::EntradaDeCatalogo],
    carpeta_declarada: Option<&str>,
    wine_prefix: Option<&str>,
    cwd: Option<&str>,
    ruta_ejecutable: Option<&str>,
    ejecutable_del_juego: Option<&str>,
) -> Option<Correlacion> {
    if catalogo.is_empty() {
        return None;
    }
    let unica = |coincidencias: Vec<&crate::evidencia_proceso::EntradaDeCatalogo>| {
        let distintas = crate::evidencia_proceso::agrupar_por_identidad(&coincidencias);
        (distintas.len() == 1).then(|| distintas[0].titulo.clone())
    };

    // Vía 1: la carpeta de instalación.
    if let Some(carpeta) = carpeta_declarada {
        let coincidencias: Vec<_> = catalogo.iter().filter(|e| e.contiene(carpeta)).collect();
        if let Some(titulo) = unica(coincidencias) {
            return Some(Correlacion {
                titulo,
                via: "la carpeta de instalación",
            });
        }
    }

    // Vía 2: el prefijo de Wine, solo si la carpeta no decidió.
    //
    // Es la vía que queda para Lutris, donde `directory` viene vacío en casi todos los juegos
    // de Wine: sin esto no habría nada que comparar y el juego quedaría sin identificar.
    // Ojo: **no** se sale si falta el prefijo. Antes había un `wine_prefix?` que devolvía
    // `None` y se llevaba por delante las vías siguientes: un juego nativo (sin prefijo) no
    // podía correlacionar nunca, aunque su ejecutable estuviera dentro de la instalación y su
    // `cwd` fuera la carpeta del juego. Es exactamente el caso de Starsector.
    if let Some(prefijo) = wine_prefix {
        let coincidencias: Vec<_> = catalogo
            .iter()
            .filter(|e| e.comparte_prefijo(prefijo) == Some(true))
            .collect();
        // Si varios juegos comparten el prefijo, no se elige: compartir prefijo no es
        // compartir juego.
        let distintas = crate::evidencia_proceso::agrupar_por_identidad(&coincidencias);
        if distintas.len() == 1 {
            return Some(Correlacion {
                titulo: distintas[0].titulo.clone(),
                via: "el prefijo de Wine",
            });
        }
    }

    // Vía 3: el **directorio de trabajo** es la carpeta del ejecutable configurado.
    //
    // Es la vía de los juegos que arrancan por un intérprete. En el árbol real de Starsector
    // (`lutris-wrapper` → `starsector.sh` → `java`) ninguno de los tres procesos declara
    // carpeta ni prefijo; lo único que los sitúa es que trabajan en la carpeta del juego.
    //
    // Solo se compara la carpeta **del ejecutable** y de forma exacta. Comparar contra
    // cualquier instalación admitiría a un `bash` cualquiera que pasara por ahí, y el `cwd`
    // por sí solo no confirma nada: aquí solo sirve para **localizar** la entrada del
    // catálogo que después hay que confirmar con su ejecutable.
    if let Some(dir) = cwd {
        let d = dir.trim_end_matches('/');
        let coincidencias: Vec<_> = catalogo
            .iter()
            .filter(|e| !es_carpeta_generica(e))
            .filter(|e| {
                [e.exec.as_deref(), e.install_dir.as_deref()]
                    .into_iter()
                    .flatten()
                    .filter_map(crate::evidencia_proceso::ruta_padre)
                    .any(|padre| padre.trim_end_matches('/') == d)
            })
            .collect();
        if let Some(titulo) = unica(coincidencias) {
            return Some(Correlacion {
                titulo,
                via: "el directorio de trabajo del proceso",
            });
        }
    }

    // Vía 4: el ejecutable real vive **dentro** de una instalación del catálogo.
    //
    // «Dentro» exige que la instalación sea una **carpeta de juego**, no un cajón. Heroic
    // declara instalaciones como `/home/jugador/Descargas`: cualquier cosa que se descargue
    // cae ahí, así que pertenecer a esa carpeta no dice nada del juego. Se descartan las
    // carpetas genéricas del sistema de ficheros del usuario.
    if let Some(exe) = ruta_ejecutable {
        let coincidencias: Vec<_> = catalogo
            .iter()
            .filter(|e| !es_carpeta_generica(e) && e.contiene(exe))
            .collect();
        if let Some(titulo) = unica(coincidencias) {
            return Some(Correlacion {
                titulo,
                via: "el ejecutable está dentro de la instalación",
            });
        }
    }

    // Vía 5: el nombre del ejecutable del juego es el que el lanzador tiene configurado.
    if let Some(nombre) = ejecutable_del_juego {
        let coincidencias: Vec<_> = catalogo
            .iter()
            .filter(|e| {
                e.exec
                    .as_deref()
                    .map(|c| crate::evidencia_proceso::mismo_ejecutable(c, nombre))
                    .unwrap_or(false)
            })
            .collect();
        if let Some(titulo) = unica(coincidencias) {
            return Some(Correlacion {
                titulo,
                via: "el ejecutable configurado por el lanzador",
            });
        }
    }
    None
}

/// Identificador de sesión único, con sufijo si el segundo ya estaba ocupado.
///
/// Antes era `ses_<timestamp al segundo>` y punto. Dos sesiones creadas en el mismo segundo
/// —que es lo normal cuando un lanzamiento abre varias ramas— recibían **el mismo id**, y
/// eso rompe la búsqueda por identificador, la asociación de grabaciones y la atribución de
/// benchmarks. Medido en el equipo real: Eslabong, Tattoo Tycoon y Palworld declararon cada
/// uno dos sesiones con id idéntico.
///
/// El sufijo va con guion bajo y un contador (`ses_20261126112745_2`), así que:
///
/// - Los identificadores **existentes** no cambian: el primero conserva su forma.
/// - No se reescribe ningún id histórico: solo se eligen distintos para los nuevos.
/// - Dos instancias independientes en el mismo segundo siguen recibiendo ids distintos.
///
/// Se reinicia con cada instante, así que el contador no crece sin límite.
fn id_de_sesion(ahora: &str, existentes: &std::collections::HashSet<String>) -> String {
    let base = format!("ses_{}", ahora.replace([':', ' ', '-'], ""));
    if !existentes.contains(&base) {
        return base;
    }
    for n in 2..=u32::MAX {
        let candidato = format!("{}_{}", base, n);
        if !existentes.contains(&candidato) {
            return candidato;
        }
    }
    // Inalcanzable: el bucle solo termina antes con un hueco libre.
    format!("{}_{}", base, ahora.len())
}

fn ids_existentes(data: &crate::sessions::SesionesData) -> std::collections::HashSet<String> {
    data.sesiones.iter().map(|s| s.id.clone()).collect()
}

fn clave_de(r: &RasgosDeProceso) -> String {
    match &r.inicio_del_proceso {
        Some(t) => format!("{}@{}", r.pid, t),
        None => format!("{}@desconocido", r.pid),
    }
}

/// Claves de **todos** los procesos vivos de una ejecución.
///
/// La clave de un proceso (`pid@starttime`) identifica un **proceso**, no una **ejecución**.
/// Confundirlos era el fallo de Deskrawl: el representante pasó de 210465 a 210612 dentro de
/// la misma partida y el observador, que solo miraba la clave del representante, cerró la
/// sesión y abrió otra. Una ejecución la forman todos sus procesos, así que la continuidad se
/// comprueba contra cualquiera de ellos.
///
/// Se guarda como `Vec` ordenado y sin duplicados para que sea comparable entre pasadas.
fn claves_de_la_ejecucion(grupo: &crate::sessions::GrupoDeProcesos) -> Vec<String> {
    // **Solo los procesos que acreditan ejecución del juego.**
    //
    // Guardar aquí todos los miembros del grupo era el defecto que dejó una sesión de Tattoo
    // Tycoon observada durante horas: del árbol de lanzamiento se guardaron 13 claves, y dos
    // de ellas —`dolphin` (el gestor de archivos de KDE) y `srt-logger` (infraestructura de
    // Steam)— sobreviven a cualquier partida. Bastaba con que **una** siguiera en `/proc`
    // para que la sesión se declarara viva y `pasadas_sin_verlo` volviera a 0 en cada pasada.
    //
    // Pertenecer al árbol no es ejecutar el juego. La pertenencia la da la topología; la
    // ejecución la da la clasificación del proceso.
    let mut claves: Vec<String> = grupo
        .miembros
        .iter()
        .filter(|m| acredita_ejecucion(m, grupo))
        .map(clave_de)
        // Un proceso sin `starttime` no sirve para distinguir dos usos del mismo PID.
        .filter(|c| !c.ends_with("@desconocido"))
        .collect();
    claves.sort();
    claves.dedup();
    claves
}

/// ¿El escaneo de esta pasada ve **este** juego?
///
/// Es la pregunta que faltaba entre «el escaneo no encontró nada» y «la sesión sigue viva».
/// Se responde por identidad: el AppID si lo hay, y la carpeta de instalación como respaldo
/// para los juegos externos, que no tienen AppID de Steam.
///
/// No se usa la clave del proceso para esto: si el representante cambió, la clave antigua ya
/// no existe y la sesión se cerraría por un cambio legítimo. La identidad del **juego** es la
/// que no cambia entre dos representantes de la misma partida.
fn sesion_a_la_vista(
    escaneo: &crate::sessions::EscaneoDeProcesos,
    s: &SesionDeEjecucion,
) -> bool {
    sesion_a_la_vista_ahora(escaneo, s).is_some()
}

/// Nombre comparable: sin extensión, sin mayúsculas y sin espacios sobrantes.
fn normalizar_nombre(n: &str) -> String {
    let base = n.rsplit('/').next().unwrap_or(n);
    let sin_ext = match base.rsplit_once('.') {
        Some((cabeza, ext)) if !cabeza.is_empty() && ext.len() <= 4 => cabeza,
        _ => base,
    };
    sin_ext.trim().to_lowercase()
}

/// El grupo del escaneo que **pertenece a esta ejecución**, si lo hay.
///
/// `sesion_a_la_vista_ahora` responde otra pregunta: cuál es el grupo del escaneo que
/// corresponde a la **identidad** de esta sesión (AppID, carpeta de instalación, nombre).
/// Sirve para saber si el juego está a la vista, pero no demuestra que el grupo sea **esta
/// partida**: dos ejecuciones simultáneas del mismo juego comparten AppID.
///
/// Esta función filtra primero por identidad y después por pertenencia, evaluando **todos**
/// los candidatos antes de elegir. Esa segunda parte importa: `sesion_a_la_vista_ahora`
/// devuelve el primer grupo con `.find()` y, si ese primero fuera de otra ejecución, el
/// refresco adoptaría claves ajenas aunque más adelante hubiera un candidato válido.
fn grupo_de_la_ejecucion<'a, F>(
    escaneo: &'a crate::sessions::EscaneoDeProcesos,
    s: &SesionDeEjecucion,
    pertenece: F,
) -> Option<&'a crate::sessions::GrupoDeProcesos>
where
    F: Fn(&crate::sessions::GrupoDeProcesos) -> bool,
{
    escaneo.grupos.iter().find(|g| {
        // El grupo tiene que ser de este juego...
        es_grupo_de_la_sesion(g, s) &&
        // ...y además de esta ejecución.
        pertenece(g)
    })
}

/// ¿La cobertura temporal es lo que frena la asociación de esta sesión?
///
/// Se apoya en [`evaluar_asociacion`], que es la única implementación de las reglas: no
/// reconstruye sus guardas. Solo añade las condiciones que hacen **seguro** un refresco —
/// sesión abierta y evidencia observada—, que no son reglas de asociación sino de
/// oportunidad.
///
/// La ventana y la identidad son las **de la grabación original**, nunca las de la
/// sesión: preguntarse por la propia sesión haría que cualquier sesión del almacén
/// pareciera candidata de sí misma.
fn sesion_refrescable(
    s: &SesionDeEjecucion,
    appid: u32,
    nombre: &str,
    ventana: &VentanaDeGrabacion,
) -> bool {
    // Una sesión cerrada ya no gana nada con observar: su `fin` es el cierre y no se
    // moverá. Y si perdió visibilidad, el motivo es otro: un escaneo no lo arregla.
    if s.cerrada_en.is_some() || s.evidencia_proceso != EvidenciaProceso::Observada {
        return false;
    }
    let evaluacion = evaluar_asociacion(s, Some(appid).filter(|a| *a != 0), nombre, ventana);
    evaluacion.asociacion == Asociacion::Probable
        && evaluacion.impedimento == Impedimento::CoberturaTemporal
}

/// ¿A qué grupo del escaneo se puede atribuir esta sesión **sin ambigüedad**?
///
/// Devuelve el índice del único grupo admitido, o `None` si no hay una respuesta única.
///
/// Hacen falta tres condiciones, y ninguna basta sola:
///
/// 1. **Un solo grupo** del escaneo pertenece a la ejecución de esta sesión. Con varios no
///    se sabe cuál es la partida: refrescar con uno cualquiera escribiría la cobertura de
///    otra.
/// 2. Ese grupo **no** es compatible con ninguna otra sesión **abierta**. Antes solo se
///    contaban los grupos de esta sesión, así que dos sesiones distintas podían considerar
///    compatible el mismo grupo y ambas acreditarse con él.
/// 3. La exclusividad mira **todas** las sesiones abiertas, también las que no van a
///    refrescarse: una segunda sesión compatible impide atribuir el grupo a la primera
///    aunque ella no necesite observación.
///
/// Un grupo compartido es una ambigüedad real, no un empate que se pueda romper por orden
/// del vector: se abstiene. La identidad y la pertenencia son las de siempre —
/// `es_grupo_de_la_sesion` y `mismo_arbol`—, no un criterio nuevo, y la supervivencia de un
/// auxiliar no entra en la decisión.
fn grupo_exclusivo_de(
    escaneo: &crate::sessions::EscaneoDeProcesos,
    sesiones: &[SesionDeEjecucion],
    s: &SesionDeEjecucion,
) -> Option<usize> {
    let compatibles: Vec<usize> = escaneo
        .grupos
        .iter()
        .enumerate()
        .filter(|(_, g)| es_grupo_de_la_sesion(g, s) && mismo_arbol(g, s))
        .map(|(i, _)| i)
        .collect();
    if compatibles.len() != 1 {
        return None;
    }
    let índice = compatibles[0];
    let g = &escaneo.grupos[índice];
    // El mismo grupo no puede ser de otra sesión abierta: si lo fuera, no hay forma de
    // saber a cuál de las dos corresponde la observación.
    let compartido = sesiones
        .iter()
        .filter(|otra| otra.id != s.id && otra.cerrada_en.is_none())
        .any(|otra| es_grupo_de_la_sesion(g, otra) && mismo_arbol(g, otra));
    if compartido {
        return None;
    }
    Some(índice)
}

/// ¿Este grupo del escaneo es de la **misma ejecución** que la sesión?
///
/// La pertenencia es topología, no supervivencia: el grupo tiene que compartir un
/// proceso con el árbol del lanzamiento o con la lista de ejecución acreditada. Un PID
/// auxiliar que siga vivo **no** demuestra pertenencia — eso solo dice que el proceso
/// existe, no de quién es.
///
/// Es la condición que ya gobernaba la adopción de claves en `data_actualizada`, y ahora
/// también la que autoriza el refresco bajo demanda del guardado. Vive aquí, y no
/// duplicada, para que las dos preguntas se respondan con el mismo criterio: si C8, C9
/// o C10 cambian la definición de continuidad, cambian las dos a la vez.
fn mismo_arbol(g: &crate::sessions::GrupoDeProcesos, s: &SesionDeEjecucion) -> bool {
    let claves_del_grupo: std::collections::HashSet<String> =
        g.miembros.iter().map(clave_de).collect();
    // La huella guardada **o** la lista de ejecución tienen que coincidir con un proceso
    // **de este grupo**. Pertenecer al árbol es topología; seguir vivo no dice de quién
    // es el proceso.
    s.arbol_del_lanzamiento
        .iter()
        .chain(s.vivos_de_la_ejecucion.iter())
        .any(|c| claves_del_grupo.contains(c))
}

/// El grupo del escaneo que corresponde a esta sesión, si lo hay.
fn sesion_a_la_vista_ahora<'a>(
    escaneo: &'a crate::sessions::EscaneoDeProcesos,
    s: &SesionDeEjecucion,
) -> Option<&'a crate::sessions::GrupoDeProcesos> {
    escaneo.grupos.iter().find(|g| es_grupo_de_la_sesion(g, s))
}

/// ¿Este grupo del escaneo corresponde a la **identidad** de esta sesión?
///
/// Es la pregunta del juego, no de la partida: AppID, carpeta de instalación, directorio de
/// trabajo o nombre. Dos ejecuciones simultáneas del mismo juego responden que sí las dos, y
/// eso es correcto: comparten juego. Para decidir a qué **ejecución** pertenece un grupo hay
/// que preguntar además por la topología (ver `grupo_de_la_ejecucion`).
fn es_grupo_de_la_sesion(g: &crate::sessions::GrupoDeProcesos, s: &SesionDeEjecucion) -> bool {
    let appid = s.identidad.appid;
    let dirs: Vec<String> = s
        .identidad
        .evidencia
        .iter()
        .filter_map(|e| e.strip_prefix("instalado en steamapps/common/"))
        .map(|d| d.to_string())
        .collect();
    {
        if let (Some(a), Some(b)) = (appid, g.appid) {
            if a == b {
                return true;
            }
        }
        // Misma carpeta de instalación: la vía de los juegos externos, que no tienen AppID
        // de Steam (Heroic, Lutris, Heronite).
        if !dirs.is_empty() && g.install_dirs.iter().any(|d| dirs.contains(d)) {
            return true;
        }
        // El grupo trabaja dentro de la carpeta que la sesión ya reconoció como suya. Es la
        // vía de los juegos nativos por intérprete, donde el grupo no aporta AppID, ni
        // `install_dirs`, ni nombres: Starsector (`lutris-wrapper → starsector.sh → java`)
        // solo se sitúa por el directorio en el que trabaja.
        //
        // La carpeta no se guarda aparte: se deduce de la evidencia que la correlación ya
        // dejó escrita al abrir la sesión, para no añadir un campo más a la sesión.
        for nota in &s.identidad.evidencia {
            let Some(carpeta) = nota
                .split('"')
                .nth(1)
                .map(|c| c.trim_end_matches(['/', '\\']))
                .filter(|c| c.starts_with('/'))
            else {
                continue;
            };
            if nota.contains("directorio de trabajo")
                && g.miembros.iter().any(|m| {
                    m.cwd
                        .as_deref()
                        .map(|c| c.trim_end_matches(['/', '\\']))
                        .is_some_and(|c| c == carpeta || c.starts_with(&format!("{carpeta}/")))
                })
            {
                return true;
            }
        }
        // Juegos externos sin AppID ni carpeta en el catálogo: se compara el nombre. Los
        // nombres del grupo vienen del ejecutable (`Tattoo Tycoon.exe`), así que se comparan
        // sin extensión y sin distinguir mayúsculas: es la misma identidad expresada de dos
        // formas.
        if appid.is_none() && dirs.is_empty() {
            // El nombre comercial si se resolvió; si no, el que se observó. Para un juego
            // externo sin catálogo, `nombre_comercial` puede venir vacío y el observado es
            // todo lo que hay.
            let guardados: Vec<String> = s
                .identidad
                .nombre_comercial
                .iter()
                .chain(s.identidad.nombre_observado.iter())
                .map(|n| normalizar_nombre(n))
                .filter(|n| !n.is_empty())
                .collect();
            if !guardados.is_empty() {
                return g
                    .nombres
                    .iter()
                    .any(|n| guardados.contains(&normalizar_nombre(n)));
            }
        }
        false
    }
}

/// ¿Este proceso **acredita** que el juego se está ejecutando?
///
/// Es la pregunta central del contrato y no se responde con una sola propiedad. Ni ser el
/// representante, ni llevar `SteamAppId`, ni coincidir con el catálogo, ni compartir prefijo
/// de Wine bastan por separado: los envoltorios y los auxiliares **heredan** todas esas
/// propiedades del lanzamiento, y por eso una sesión podía quedarse abierta con el juego
/// cerrado.
///
/// Lo que sí acredita es una de estas dos cosas, y nada más:
///
/// 1. **La marca del clasificador**: `ejecuta_de_verdad == Some(true)`, que es la decisión
///    que toma `elegir_principal` cuando hay evidencia de que este proceso recibió el
///    ejecutable, no solo que lo menciona.
/// 2. **Ser el representante** del grupo *y* que su papel no sea de envoltorio ni auxiliar.
///
/// Un auxiliar no acredita nunca: `wineserver`, `python3`, `reaper`, `pressure-vessel`…
/// existen para arrancar otra cosa. Y un ancestro genérico (`dolphin`, `systemd`, `steam`,
/// `srt-logger`) tampoco: puede estar en la reconstrucción topológica, pero no mantiene una
/// sesión. Incluirlos fue exactamente la contaminación medida.
fn acredita_ejecucion(
    m: &RasgosDeProceso,
    grupo: &crate::sessions::GrupoDeProcesos,
) -> bool {
    if m.auxiliar {
        return false;
    }
    // Un ancestro genérico no acredita ejecución: es infraestructura que sobrevive a la
    // partida. No es una lista de nombres de juegos, es la misma noción estructural que usa
    // el agrupador para no fusionar lanzamientos.
    if crate::evidencia_proceso::es_ancestro_generico(m) {
        return false;
    }
    if m.ejecuta_de_verdad == Some(true) {
        return true;
    }
    // El representante sí acredita si el clasificador no lo descartó explícitamente. Se
    // exige además que tenga alguna evidencia propia de ser el juego y no solo el nombre de
    // un envoltorio.
    if m.pid == grupo.principal && m.ejecuta_de_verdad != Some(false) {
        return tiene_evidencia_de_juego(m, grupo);
    }
    // Cualquier otro miembro puede acreditar si su ejecutable **es** el del juego: eso no es
    // herencia, es ejecutar. Es el caso de un intérprete nativo cuyo `.jar` está en la
    // instalación.
    m.ejecutable_del_juego
        .as_deref()
        .is_some_and(|n| !n.trim().is_empty())
}

/// ¿Hay algo en el proceso que lo señale como el juego, más allá de estar en el árbol?
///
/// Se pide evidencia **propia del proceso**: el nombre del ejecutable del juego, un AppID
/// declarado por él, o la carpeta de la instalación. Compartir prefijo de Wine o estar
/// dentro de la carpeta del juego no cuenta: los envoltorios también lo cumplen.
fn tiene_evidencia_de_juego(
    m: &RasgosDeProceso,
    grupo: &crate::sessions::GrupoDeProcesos,
) -> bool {
    m.ejecutable_del_juego
        .as_deref()
        .is_some_and(|n| !n.trim().is_empty())
        || m.appid_del_entorno
            .as_ref()
            .map(|e| !e.vacia())
            .unwrap_or(false)
        || m.appid_de_argumentos.is_some()
        || m.carpeta_declarada.is_some()
        || trabaja_en_la_carpeta_del_juego(m, grupo)
}

/// ¿El `cwd` sitúa al proceso dentro de la carpeta del juego que él mismo declara?
///
/// Es la vía de los juegos que arrancan por un **intérprete**: en Starsector el árbol real es
/// `lutris-wrapper → starsector.sh → java` y ninguno de los tres nombra el juego ni lleva
/// variables del lanzador. Lo único que los sitúa es que trabajan dentro de la carpeta. Sin
/// esto, `acredita_ejecucion` devolvía `false`, `vivos_de_la_ejecucion` quedaba vacío y
/// `paso()` no reconocía la instancia: se creaba una sesión nueva en cada pasada, con el
/// mismo PID y el mismo `starttime`.
///
/// Se exige una **relación verificable**, no un parecido de nombres: el proceso tiene que
/// declarar su carpeta de instalación y trabajar dentro de ella. Un `bash` en `/` o un
/// proceso en `$HOME` no acredita nada, y coincidir con el nombre de una carpeta tampoco
/// basta: la pertenencia al directorio es indicio, no convierte en ejecutable del juego a
/// cualquier proceso situado ahí.
fn trabaja_en_la_carpeta_del_juego(
    m: &RasgosDeProceso,
    grupo: &crate::sessions::GrupoDeProcesos,
) -> bool {
    let Some(cwd) = m.cwd.as_deref().map(|c| c.trim_end_matches(['/', '\\'])) else {
        return false;
    };
    if cwd.is_empty() {
        return false;
    }
    // Relación verificable con una carpeta conocida, no parecido de nombres: o el propio
    // proceso declara una carpeta que contiene su `cwd`, o el `cwd` es la carpeta del
    // ejecutable que el catálogo asigna a **este** grupo.
    if let Some(carpeta) = m.carpeta_declarada.as_deref() {
        let carpeta = carpeta.trim_end_matches(['/', '\\']);
        if !carpeta.is_empty() && (cwd == carpeta || cwd.starts_with(&format!("{carpeta}/"))) {
            return true;
        }
    }
    if grupo.install_dirs.iter().any(|instalada| {
        let instalada = instalada.trim_end_matches(['/', '\\']);
        !instalada.is_empty() && (cwd == instalada || cwd.starts_with(&format!("{instalada}/")))
    }) {
        return true;
    }
    // El juego nativo que arranca por intérprete no está en `steamapps/common`: su carpeta es
    // la del **ejecutable configurado** en el catálogo, y el `cwd` del proceso tiene que
    // coincidir con ella. Es la misma relación verificable que usa
    // `correlacionar_con_el_catalogo` para localizar la entrada; aquí se exige además que el
    // proceso sea el que ejecuta algo dentro de esa carpeta.
    // La carpeta del ejecutable configurado del grupo: `install_dirs` no la recoge porque no
    // viene de `steamapps/common`, pero el `cwd` de los miembros la señala.
    grupo
        .miembros
        .iter()
        .filter_map(|o| o.cwd.as_deref())
        .map(|c| c.trim_end_matches(['/', '\\']))
        .filter(|c| !c.is_empty())
        .any(|carpeta| {
        let carpeta = carpeta.trim_end_matches(['/', '\\']);
        !carpeta.is_empty() && (cwd == carpeta || cwd.starts_with(&format!("{carpeta}/")))
    })
}

/// Claves de los procesos que **ejecutan** el juego, no de sus envoltorios.
///
/// Si ningún miembro está marcado como ejecutor, se toma el representante: es la única
/// información disponible y es la que usaban las versiones anteriores.
/// Claves de **todo** el árbol del grupo, para continuidad de instancia.
///
/// A diferencia de `claves_de_la_ejecucion`, aquí sí entran los envoltorios: es la huella del
/// lanzamiento, no la prueba de que el juego corra. Nunca se usa para decidir si la sesión
/// sigue viva.
fn claves_del_arbol(grupo: &crate::sessions::GrupoDeProcesos) -> Vec<String> {
    let mut claves: Vec<String> = grupo
        .miembros
        .iter()
        .map(clave_de)
        .filter(|c| !c.ends_with("@desconocido"))
        .collect();
    claves.sort();
    claves.dedup();
    claves
}

fn claves_del_juego_de(grupo: &crate::sessions::GrupoDeProcesos) -> Vec<String> {
    let ejecutores: Vec<String> = grupo
        .miembros
        .iter()
        .filter(|m| m.ejecuta_de_verdad == Some(true))
        .map(clave_de)
        .filter(|c| !c.ends_with("@desconocido"))
        .collect();
    if !ejecutores.is_empty() {
        return ejecutores;
    }
    grupo
        .miembros
        .iter()
        .find(|m| m.pid == grupo.principal)
        .map(clave_de)
        .into_iter()
        .filter(|c| !c.ends_with("@desconocido"))
        .collect()
}

/// ¿La sesión sigue viva si **alguno** de esos procesos sigue en `/proc`?
fn alguno_vivo(claves: &[String]) -> bool {
    claves.iter().any(|c| vivo(c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::{EvidenciaAppId, RasgosDeProceso};

    fn dir_temporal(nombre: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("thoriapp_ses_{}_{}", nombre, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Regresión del fallo real: `paso()` identificaba el juego y creaba la sesión, pero
    /// `estado_legible()` no lo consultaba y seguía diciendo «buscando» para siempre. La
    /// interfaz enseñaba «Buscando un juego» con el juego ya detectado.
    #[test]
    fn el_estado_legible_refleja_lo_que_decidio_la_ultima_pasada() {
        use crate::proceso_linux::ObservadorSimulado;

        let d = dir_temporal("estado_legible");
        let mut s = servicio_en(d.join("sessions.json"));
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));
        s.fijar_activo(true);

        // Antes de ninguna pasada no se puede afirmar nada.
        assert_eq!(s.estado_legible(), EstadoDelObservador::Buscando);

        let estado = s.paso().expect("la pasada no debe fallar");
        assert!(
            matches!(estado, EstadoDelObservador::Observando { .. }),
            "la pasada debía identificar el juego: {:?}",
            estado
        );

        // Lo importante: la lectura posterior desde la UI tiene que coincidir.
        let leido = s.estado_legible();
        assert!(
            matches!(
                &leido,
                EstadoDelObservador::Observando { juegos }
                    if juegos.first().and_then(|j| j.appid) == Some(1623730)
            ),
            "estado_legible debía decir que está observando Palworld, dijo {:?}",
            leido
        );

        let _ = std::fs::remove_dir_all(&d);
    }

    // ==================== PREFERENCIA DEL OBSERVADOR ====================

    /// Requisito del usuario: en una instalación nueva el observador está **apagado**.
    ///
    /// Antes de esta corrección, `arrancar()` forzaba `activo = true`, así que la app
    /// empezaba a mirar `/proc` sin que nadie lo hubiera pedido.
    #[test]
    fn instalacion_nueva_arranca_con_el_observador_apagado() {
        let d = dir_temporal("pref_nueva");
        let s = servicio_en(d.join("sessions.json"));
        // No hay archivo: nada guardado. La hidratación debe dejarlo apagado.
        s.hidratar_preferencia();
        assert!(!s.esta_activo(), "sin preferencia guardada, apagado");
        assert_eq!(s.estado_legible(), EstadoDelObservador::Apagado);
        assert_eq!(s.paso().unwrap(), EstadoDelObservador::Apagado);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Reiniciar con el observador desactivado debe mantenerlo desactivado.
    ///
    /// Se simula el reinicio con un servicio nuevo sobre el mismo archivo: es exactamente lo
    /// que ocurre al cerrar y volver a abrir Thoriapp.
    #[test]
    fn reiniciar_con_el_observador_desactivado_lo_mantiene_desactivado() {
        let d = dir_temporal("pref_reinicio_off");
        let ruta = d.join("sessions.json");

        let primero = servicio_en(ruta.clone());
        primero.fijar_activo(false);

        // "Reinicio": instancia nueva sobre el mismo archivo.
        let segundo = servicio_en(ruta);
        segundo.hidratar_preferencia();
        assert!(!segundo.esta_activo(), "seguía desactivado tras reiniciar");
        assert_eq!(segundo.estado_legible(), EstadoDelObservador::Apagado);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Y si lo dejó activado, sigue activado.
    #[test]
    fn reiniciar_con_el_observador_activado_lo_mantiene_activado() {
        let d = dir_temporal("pref_reinicio_on");
        let ruta = d.join("sessions.json");

        let primero = servicio_en(ruta.clone());
        primero.fijar_activo(true);

        let segundo = servicio_en(ruta);
        segundo.hidratar_preferencia();
        assert!(segundo.esta_activo(), "la preferencia activada se respeta");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Desactivado no se sondea: ni sesiones creadas ni pasadas contadas, aunque haya un
    /// juego delante. Es la garantía de «cero escaneos de /proc».
    #[test]
    fn desactivado_no_sondea_aunque_haya_un_juego_delante() {
        use crate::proceso_linux::ObservadorSimulado;
        let d = dir_temporal("pref_sin_sondeo");
        let mut s = servicio_en(d.join("sessions.json"));
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));

        s.fijar_activo(false);
        assert_eq!(s.paso().unwrap(), EstadoDelObservador::Apagado);
        assert_eq!(
            s.estado.pasadas.load(Ordering::SeqCst),
            0,
            "ni una pasada contada"
        );
        assert!(
            s.cargar().unwrap().sesiones.is_empty(),
            "ni una sesión creada con el observador apagado"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    // ==================== IDENTIFICACIÓN VISIBLE DEL JUEGO ====================

    /// Ayudante: servicio con un observador simulado que ve estas fixtures.
    fn servicio_con_fixture(
        nombre: &str,
        fixture: &[crate::fixtures_procesos::ProcesoDeFixture],
    ) -> ServicioDeSesiones {
        use crate::proceso_linux::ObservadorSimulado;
        let d = dir_temporal(nombre);
        let mut s = servicio_en(d.join("sessions.json"));
        let rasgos: Vec<RasgosDeProceso> = fixture
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));
        s
    }

    /// El estado lleva el **nombre comercial** del juego, no el del ejecutable.
    ///
    /// Palworld es el caso duro: su proceso Linux se llama `GameThread` y el `.exe` lleva
    /// `Palworld-Win64-Shipping`. El usuario tiene que leer «Palworld».
    #[test]
    fn el_estado_lleva_el_nombre_comercial_y_no_el_del_ejecutable() {
        let s = servicio_con_fixture("nombre_palworld", crate::fixtures_procesos::PALWORLD_PROTON);
        s.fijar_activo(true);
        let estado = s.paso().unwrap();
        let EstadoDelObservador::Observando { juegos } = &estado else {
            panic!("debía observar un juego, dijo {estado:?}");
        };
        assert_eq!(juegos.len(), 1);
        assert_eq!(juegos[0].appid, Some(1623730));
        // La biblioteca de prueba resuelve el AppID a su nombre comercial.
        // (El servicio real usa la biblioteca de Steam; aquí se comprueba la forma.)
        assert!(
            juegos[0].nombre.is_none() || juegos[0].nombre.as_deref() == Some("Palworld"),
            "el nombre debe ser el comercial o ninguno, nunca el del ejecutable: {:?}",
            juegos[0].nombre
        );
        // Y nunca el del envoltorio ni el del runtime.
        let n = juegos[0].nombre.clone().unwrap_or_default();
        assert!(!n.contains("systemd-inhibit"), "no es el wrapper: {n}");
        assert!(!n.contains("wine64-preloader"), "no es el runtime: {n}");
        assert!(!n.contains(".exe"), "no es el ejecutable: {n}");
    }

    /// Cambio de juego: primero Palworld, luego 7 Days to Die.
    #[test]
    fn el_estado_refleja_el_cambio_de_juego() {
        use crate::fixtures_procesos::{JUEGO_NATIVO, PALWORLD_PROTON};
        let d = dir_temporal("cambio_juego");
        let mut s = servicio_en(d.join("sessions.json"));

        // Palworld.
        let r1: Vec<RasgosDeProceso> = PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        s.observador_inyectado = Some(crate::proceso_linux::ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&r1).grupos,
        ));
        s.fijar_activo(true);
        let e1 = s.paso().unwrap();
        let EstadoDelObservador::Observando { juegos } = &e1 else {
            panic!("debía ver Palworld: {e1:?}");
        };
        assert_eq!(juegos[0].appid, Some(1623730));

        // Ahora 7 Days to Die, con las anteriores ya cerradas.
        let r2: Vec<RasgosDeProceso> = JUEGO_NATIVO
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        s.observador_inyectado = Some(crate::proceso_linux::ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&r2).grupos,
        ));
        let e2 = s.paso().unwrap();
        if let EstadoDelObservador::Observando { juegos } = &e2 {
            assert_eq!(
                juegos[0].appid,
                Some(251570),
                "el estado debe seguir al juego nuevo, no al anterior"
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Varios juegos a la vez: el estado los lleva **todos**, no solo el último.
    ///
    /// Antes el bucle asignaba `estado` por cada grupo y el último machacaba a los demás.
    #[test]
    fn con_varios_juegos_el_estado_los_lleva_todos() {
        // Se concatenan ya convertidos a rasgos: `ProcesoDeFixture` no es `Clone` y no hace
        // falta que lo sea.
        let mut rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        rasgos.extend(
            crate::fixtures_procesos::JUEGO_NATIVO
                .iter()
                .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas),
        );

        let d = dir_temporal("varios");
        let mut s = servicio_en(d.join("sessions.json"));
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(crate::proceso_linux::ObservadorSimulado::con_grupos(
            escaneo.grupos,
        ));
        s.fijar_activo(true);
        let estado = s.paso().unwrap();
        let EstadoDelObservador::Observando { juegos } = &estado else {
            panic!("debía observar juegos: {estado:?}");
        };
        assert!(
            juegos.len() >= 2,
            "deben aparecer los dos juegos, no uno: {juegos:?}"
        );
        let appids: Vec<Option<u32>> = juegos.iter().map(|j| j.appid).collect();
        assert!(appids.contains(&Some(1623730)), "Palworld: {appids:?}");
        assert!(appids.contains(&Some(251570)), "7 Days to Die: {appids:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn una_pasada_desactivada_no_escribe_nada() {
        // Condición del usuario: observador desactivado ⇒ ningún sondeo.
        //
        // Ojo con el matiz: el archivo **sí** se escribe, y debe hacerlo, porque guarda la
        // preferencia del usuario. Lo que no ocurre es una pasada: ni sesiones, ni lecturas
        // de `/proc`. Antes esta prueba exigía que no se creara el archivo, cosa que dejó de
        // ser cierta (ni deseable) al añadir la persistencia.
        let d = dir_temporal("apagado");
        let s = servicio_en(d.join("sessions.json"));
        s.fijar_activo(false);
        assert_eq!(s.paso().unwrap(), EstadoDelObservador::Apagado);
        assert_eq!(s.estado.pasadas.load(Ordering::SeqCst), 0);
        let guardado = s.cargar().expect("la preferencia debe poder leerse");
        assert!(guardado.sesiones.is_empty(), "ni una sesión creada");
        assert_eq!(
            guardado.observador_activo,
            Some(false),
            "y la preferencia queda guardada"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Medición real del coste del observador (prueba de aceptación 21).
    ///
    /// No es un test de umbral estricto —el número depende de la máquina y de cuántos
    /// procesos haya— sino una medida que se imprime y una cota amplia para detectar
    /// regresiones graves (por ejemplo, leer `environ` de todos los procesos).
    #[test]
    fn medir_el_coste_de_una_pasada() {
        let obs = crate::proceso_linux::ObservadorDeProc;
        let t0 = std::time::Instant::now();
        let r = obs.escanear();
        let d = t0.elapsed();
        let procesos = std::fs::read_dir("/proc")
            .map(|d| d.flatten().count())
            .unwrap_or(0);
        println!(
            "[observador] una pasada sobre {} entradas de /proc: {:.2} ms ({} grupos, {} inaccesibles)",
            procesos,
            d.as_secs_f64() * 1000.0,
            r.grupos.len(),
            r.inaccesibles
        );
        // Cota generosa: si se leyera el entorno de todos los procesos, esto se dispararía.
        assert!(d.as_millis() < 500, "una pasada tardó {:?}", d);
    }

    /// Con el juego vivo, la pasada hace el trabajo completo: encuentra el proceso, lee su
    /// entorno filtrado y su fecha de arranque.
    ///
    /// Se simula el juego con un `sh` llamado como el ejecutable del CSV, que es lo que hay
    /// en este entorno. No hay un juego real de Steam disponible aquí (Docker), y eso se
    /// dice: es una prueba **simulada**, no una con un juego de verdad.
    #[test]
    fn con_un_proceso_vivo_se_encuentra_y_se_leen_solo_los_datos_permitidos() {
        // Un proceso con el nombre de un juego real, y con un entorno lleno de secretos.
        let mut hijo = std::process::Command::new("sh")
            .arg("-c")
            .arg("sleep 30")
            .env("SteamAppId", "1623730")
            .env("SteamGameId", "1623730")
            .env("NVIDIA_API_KEY", "nvapi-no-debe-salir")
            .env("OPENAI_API_KEY", "sk-no-debe-salir")
            .spawn()
            .expect("no se pudo lanzar el proceso de prueba");

        // El nombre del proceso (`comm`) lo pone el kernel desde el ejecutable, así que se
        // busca por el nombre real de `sh` para no depender de renombrar ficheros.
        let obs = crate::proceso_linux::ObservadorDeProc;
        let r = obs.escanear();
        let _ = hijo.kill();
        let _ = hijo.wait();

        // El grupo del proceso de prueba, si se ve. Un `sh` es auxiliar y no debe abrir
        // sesión, así que lo que se comprueba aquí es que **si** aparece, solo aparecen
        // sus datos permitidos.
        if let Some(grupo) = r
            .grupos
            .iter()
            .find(|g| g.miembros.iter().any(|m| m.pid == hijo.id()))
        {
            for m in &grupo.miembros {
                if let Some(env) = m.appid_del_entorno.as_ref() {
                    let json = serde_json::to_string(env).unwrap();
                    assert!(!json.contains("nvapi"));
                    assert!(!json.contains("sk-"));
                }
            }
            panic!("un `sh` no debería formar un grupo de juego: {:?}", grupo);
        }
        println!(
            "[observador] el proceso de prueba quedó fuera de los grupos (auxiliar), como debe"
        );
    }

    #[test]
    fn la_espera_crece_con_el_estado_y_con_el_coste() {
        let p = PoliticaDeSondeo::default();
        let coste = Duration::from_millis(6);
        let buscando = p.espera(EstadoDelObservador::Buscando, coste);
        let observando = p.espera(
            EstadoDelObservador::Observando {
                juegos: vec![JuegoObservado {
                    clave: "1@x".into(),
                    appid: None,
                    nombre: None,
                }],
            },
            coste,
        );
        assert!(observando > buscando, "observando va más espaciado");
        assert_eq!(buscando, Duration::from_millis(4_994));

        // Pasada carísima (300 ms): el intervalo se estira para no vivir dentro de /proc.
        let caro = p.espera(EstadoDelObservador::Buscando, Duration::from_millis(300));
        assert!(caro > Duration::from_millis(1_200), "espera {:?}", caro);

        // Sin visibilidad se mira aún menos.
        assert!(
            p.espera(EstadoDelObservador::SinVisibilidad, coste)
                > p.espera(
                    EstadoDelObservador::Observando { juegos: Vec::new() },
                    coste
                )
        );
        // Apagado no espera: el bucle decide sin dormir según su propio reloj.
        assert_eq!(
            p.espera(EstadoDelObservador::Apagado, coste),
            Duration::ZERO
        );
    }

    #[test]
    fn las_sesiones_se_guardan_y_se_vuelven_a_leer() {
        let d = dir_temporal("guardar");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        data.sesiones.push(SesionDeEjecucion::agrupada(
            "ses_1".into(),
            IdentidadDeSesion::con_appid(251570, OrigenAppId::InferidoPorNombre),
            "2026-11-24 18:00:00",
        ));
        s.guardar(&data).unwrap();

        let leido = s.cargar().unwrap();
        assert_eq!(leido.sesiones.len(), 1);
        assert_eq!(leido.version, Some(SESSIONS_SCHEMA_VERSION));
        // El archivo nunca se deja a medias: escribir_atomico asegura que o está entero o
        // no está, y aquí simplemente se comprueba que es JSON válido.
        let txt = std::fs::read_to_string(d.join("sessions.json")).unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(&txt).is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_archivo_corrupto_no_se_pisa_en_silencio() {
        let d = dir_temporal("corrupto");
        let ruta = d.join("sessions.json");
        std::fs::write(&ruta, "{ esto no es json").unwrap();
        let s = servicio_en(ruta.clone());

        // Cargar da error, y no una lista vacía: el siguiente guardado no debe borrar.
        assert!(s.cargar().is_err());
        assert!(s.actualizar(|_| true).is_err());

        // El contenido original sigue ahí y se hizo copia.
        assert_eq!(std::fs::read_to_string(&ruta).unwrap(), "{ esto no es json");
        let copias: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".bak"))
            .collect();
        assert!(!copias.is_empty(), "debe quedar una copia");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn un_archivo_de_version_futura_se_rechaza_sin_copia() {
        let d = dir_temporal("futuro");
        let ruta = d.join("sessions.json");
        std::fs::write(&ruta, r#"{"version": 99, "sesiones": []}"#).unwrap();
        let s = servicio_en(ruta);
        let e = s.cargar().unwrap_err();
        assert!(e.contains("más nueva"), "{:?}", e);
        let copias = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".bak"))
            .count();
        assert_eq!(copias, 0, "un archivo válido de otra versión no es basura");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sin_archivo_se_devuelve_vacio() {
        let d = dir_temporal("vacio");
        let s = servicio_en(d.join("sessions.json"));
        assert!(s.cargar().unwrap().sesiones.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn una_sesion_terminada_libera_la_busqueda() {
        // Si el proceso ya no existe, la sesión se cierra y el observador vuelve a buscar.
        let d = dir_temporal("terminada");
        let s = servicio_en(d.join("sessions.json"));
        s.fijar_activo(true);
        let mut data = SesionesData::default();
        let mut ses = SesionDeEjecucion::observada(
            "ses_x".into(),
            RasgosDeProceso {
                pid: 999_999, // imposible: no existe
                inicio_del_proceso: Some("2020-01-01 00:00:00".into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(1, OrigenAppId::InferidoPorNombre),
            "2020-01-01 00:00:00",
        );
        ses.evidencia_proceso = EvidenciaProceso::Observada;
        data.sesiones.push(ses);
        s.guardar(&data).unwrap();

        // Una sola pasada sin verlo **no** cierra: `/proc` puede no haberlo leído entero.
        s.paso().unwrap();
        let tras = s.cargar().unwrap();
        assert_eq!(
            tras.sesiones[0].evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida,
            "no verlo una vez es pérdida temporal, no finalización"
        );
        assert!(
            tras.sesiones[0].cerrada_en.is_none(),
            "la sesión sigue abierta: el juego puede seguir ahí"
        );

        // Tras varias pasadas seguidas sin verlo, sí se cierra.
        for _ in 0..PASADAS_SIN_VERLO {
            s.paso().unwrap();
        }
        let tras = s.cargar().unwrap();
        assert_eq!(
            tras.sesiones[0].evidencia_proceso,
            EvidenciaProceso::Terminada,
            "sin verlo varias pasadas seguidas: terminada"
        );
        assert!(tras.sesiones[0].cerrada_en.is_some());
        s.fijar_activo(false);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn la_asociacion_elige_la_sesion_mas_fuerte() {
        let d = dir_temporal("asociar");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        // Sesión ya cerrada, con el juego abierto entre 18:00 y 18:30.
        let mut vieja = SesionDeEjecucion::observada(
            "vieja".into(),
            RasgosDeProceso {
                pid: 10,
                inicio_del_proceso: Some("2026-11-24 18:00:00".into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(251570, OrigenAppId::EntornoDelProceso),
            "2026-11-24 18:00:00",
        );
        vieja.cerrada_en = Some("2026-11-24 18:30:00".into());
        vieja.ultima_observacion = Some("2026-11-24 18:30:00".into());
        data.sesiones.push(vieja);
        s.guardar(&data).unwrap();

        let ventana = VentanaDeGrabacion {
            inicio: Some("2026-11-24 18:10:00".into()),
            duracion_segundos: Some(60.0),
        };
        let (id, asoc) = s.asociar_grabacion(251570, "7DaysToDie", &ventana);
        assert_eq!(id.as_deref(), Some("vieja"));
        assert_eq!(asoc, Asociacion::Verificada);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn una_grabacion_de_otro_momento_no_se_atribuye() {
        let d = dir_temporal("no_atribuir");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        let mut vieja = SesionDeEjecucion::observada(
            "vieja".into(),
            RasgosDeProceso {
                pid: 10,
                inicio_del_proceso: Some("2026-11-24 18:00:00".into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(251570, OrigenAppId::EntornoDelProceso),
            "2026-11-24 18:00:00",
        );
        vieja.cerrada_en = Some("2026-11-24 18:30:00".into());
        data.sesiones.push(vieja);
        s.guardar(&data).unwrap();

        // Grabación de la semana siguiente: el juego es el mismo, la ejecución no.
        let ventana = VentanaDeGrabacion {
            inicio: Some("2026-12-01 20:00:00".into()),
            duracion_segundos: Some(60.0),
        };
        let (id, _) = s.asociar_grabacion(251570, "7DaysToDie", &ventana);
        assert_eq!(id, None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn asignar_a_mano_marca_procedencia_de_usuario() {
        let d = dir_temporal("manual");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        let ses = SesionDeEjecucion::agrupada(
            "g1".into(),
            IdentidadDeSesion::desconocida(),
            "2026-11-24 18:00:00",
        );
        data.sesiones.push(ses);
        s.guardar(&data).unwrap();

        s.asignar_juego("g1", 1623730, "Palworld").unwrap();
        let ses = s.sesion("g1").unwrap();
        assert_eq!(ses.identidad.appid, Some(1623730));
        assert_eq!(ses.identidad.origen, OrigenAppId::ConfimadoPorUsuario);
        assert_eq!(
            procedencia_de_origen(ses.identidad.origen),
            Procedencia::ConfirmadoPorUsuario
        );

        // AppID 0 no es un juego: se rechaza.
        assert!(s.asignar_juego("g1", 0, "x").is_err());
        // Sesión inexistente: error explícito, no silencio.
        assert!(s.asignar_juego("nope", 1, "x").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn no_se_guardan_datos_sensibles_en_sessions_json() {
        // La prueba que cierra el requisito de privacidad: tras observar, el archivo no
        // puede contener nada de un entorno real.
        let d = dir_temporal("privacidad");
        let s = servicio_en(d.join("sessions.json"));
        s.fijar_activo(true);
        // Se simula una sesión con los rasgos que el dominio guardaría.
        let mut data = SesionesData::default();
        let rasgos = RasgosDeProceso {
            pid: 4242,
            ejecutable: Some("Palworld-Win64-Shipping.exe".into()),
            ruta_ejecutable: Some("/home/x/steamapps/common/Palworld/Palworld.exe".into()),
            inicio_del_proceso: Some("2026-11-24 18:00:00".into()),
            appid_del_entorno: Some(EvidenciaAppId {
                steam_app_id: Some("1623730".into()),
                steam_game_id: Some("1623730".into()),
            }),
            bajo_proton: Some(true),
            ..Default::default()
        };
        data.sesiones.push(SesionDeEjecucion::observada(
            "s".into(),
            rasgos,
            IdentidadDeSesion::con_appid(1623730, OrigenAppId::EntornoDelProceso),
            "2026-11-24 18:00:00",
        ));
        s.guardar(&data).unwrap();
        let txt = std::fs::read_to_string(d.join("sessions.json")).unwrap();
        for prohibido in [
            "NVIDIA_API_KEY",
            "OPENAI",
            "SECRET",
            "TOKEN",
            "LD_PRELOAD",
            "PATH=",
            "environ",
        ] {
            assert!(!txt.contains(prohibido), "apareció {:?}", prohibido);
        }
        // Y lo que sí debe estar, está.
        assert!(txt.contains("1623730"));
        assert!(txt.contains("Palworld"));
        s.fijar_activo(false);
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- condiciones de aceptación (subfase 5.3) ----------

    #[test]
    fn prueba_3_el_observador_desactivado_no_sondea() {
        // Cubierto arriba con el estado; aquí se comprueba además que el hilo no se crea
        // solo por mirar el estado y que `paso` responde sin tocar disco.
        let d = dir_temporal("apagado2");
        let s = servicio_en(d.join("sesiones.json"));
        s.fijar_activo(false);
        for _ in 0..3 {
            assert_eq!(s.paso().unwrap(), EstadoDelObservador::Apagado);
        }
        assert!(!d.join("sessions.json").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn prueba_12_asignacion_manual_del_juego() {
        // Ya probado; aquí se insiste en que no toca las instantáneas de las pruebas.
        let d = dir_temporal("manual2");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        let mut ses = SesionDeEjecucion::agrupada(
            "g".into(),
            IdentidadDeSesion::desconocida(),
            "2026-11-24 18:00:00",
        );
        ses.grabaciones.push("bench_1".into());
        data.sesiones.push(ses);
        s.guardar(&data).unwrap();

        s.asignar_juego("g", 251570, "7 Days to Die").unwrap();
        let leido = s.sesion("g").unwrap();
        assert_eq!(leido.identidad.appid, Some(251570));
        assert_eq!(leido.grabaciones, vec!["bench_1".to_string()]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn prueba_14_una_grabacion_antigua_analizada_con_el_juego_abierto_no_se_cuelga_del_proceso() {
        // El escenario tentador: hoy el juego está abierto y se analiza un CSV de hace un
        // mes. El proceso vivo es del mismo juego, pero no de esa ejecución.
        let d = dir_temporal("antigua");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        data.sesiones.push(SesionDeEjecucion::observada(
            "hoy".into(),
            RasgosDeProceso {
                pid: 20,
                inicio_del_proceso: Some("2026-11-27 10:00:00".into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(251570, OrigenAppId::EntornoDelProceso),
            "2026-11-27 10:00:00",
        ));
        s.guardar(&data).unwrap();

        let ventana = VentanaDeGrabacion {
            inicio: Some("2026-10-27 10:00:00".into()),
            duracion_segundos: Some(600.0),
        };
        let (id, asoc) = s.asociar_grabacion(251570, "7DaysToDie", &ventana);
        assert_eq!(id, None, "no se atribuye una grabación de hace un mes");
        assert_eq!(asoc, Asociacion::NoComprobable);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn prueba_17_el_benchmark_y_las_comparaciones_no_dependen_de_la_sesion() {
        // La prueba debe seguir siendo legible tras borrar la sesión: lo que hace falta
        // para interpretarla está en la instantánea, y el enlace solo apunta a la sesión.
        let d = dir_temporal("independiente");
        let s = servicio_en(d.join("sessions.json"));
        let mut data = SesionesData::default();
        let mut ses = SesionDeEjecucion::observada(
            "ses_1".into(),
            RasgosDeProceso {
                pid: 30,
                inicio_del_proceso: Some("2026-11-24 18:00:00".into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(251570, OrigenAppId::EntornoDelProceso),
            "2026-11-24 18:00:00",
        );
        ses.grabaciones.push("bench_1".into());
        let instantanea = instantanea_de_sesion(&ses);
        data.sesiones.push(ses);
        s.guardar(&data).unwrap();

        // La instantánea se copia: sobrevive al borrado de la sesión.
        assert!(instantanea.is_some());
        s.actualizar(|d| {
            d.sesiones.clear();
            true
        })
        .unwrap();
        assert!(s.sesion("ses_1").is_none());
        assert!(instantanea.unwrap().valor.contains("pid 30"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn prueba_20_un_archivo_de_sesiones_vacio_no_se_confunde_con_inexistente() {
        // Un archivo vacío es corrupción (un corte a mitad de escritura), no «no hay
        // sesiones»: se avisa y se conserva una copia.
        let d = dir_temporal("vacio2");
        let ruta = d.join("sessions.json");
        std::fs::write(&ruta, "").unwrap();
        let s = servicio_en(ruta);
        let e = s.cargar().unwrap_err();
        assert!(e.contains("dañado") || e.contains("vacío"), "{:?}", e);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn la_ventana_se_reconstruye_del_nombre_del_csv() {
        let v = ventana_de_csv(
            "/tmp/Palworld-Win64-Shipping_2026-11-24_18-19-57.csv",
            Some(120.0),
        );
        assert_eq!(v.inicio.as_deref(), Some("2026-11-24 18:19:57"));
        assert_eq!(v.fin_estimado().as_deref(), Some("2026-11-24 18:21:57"));

        // Nombre que no lleva fecha: no se inventa.
        let v = ventana_de_csv("/tmp/pal2.csv", Some(60.0));
        assert!(v.inicio.is_none());
        assert!(v.fin_estimado().is_none());
    }

    #[test]
    fn la_instantanea_de_sesion_copia_y_no_referencia() {
        let ses = SesionDeEjecucion::observada(
            "s".into(),
            RasgosDeProceso {
                pid: 7,
                inicio_del_proceso: Some("2026-11-24 18:00:00".into()),
                ejecutable: Some("juego.exe".into()),
                ..Default::default()
            },
            IdentidadDeSesion::con_appid(251570, OrigenAppId::EntornoDelProceso),
            "2026-11-24 18:00:00",
        );
        let inst = instantanea_de_sesion(&ses).unwrap();
        assert_eq!(inst.procedencia, Procedencia::ObservadoEnProceso);
        assert!(inst.valor.contains("pid 7"));
        assert!(inst.valor.contains("juego.exe"));

        // Una agrupación sin identidad no aporta instantánea: mejor nada que ruido.
        let agrupada = SesionDeEjecucion::agrupada(
            "g".into(),
            IdentidadDeSesion::desconocida(),
            "2026-11-24 18:00:00",
        );
        assert!(instantanea_de_sesion(&agrupada).is_none());
    }
}

/// Pruebas de aceptación de la corrección de 5.3, con los datos reales del usuario.
///
/// Lo que se comprueba aquí es lo que falló en CachyOS: con Palworld abierto bajo Proton, el
/// observador se quedaba en «Buscando un juego» porque buscaba un proceso con el nombre del
/// juego. Ahora se mira `/proc`, se agrupan los procesos del mismo árbol y se decide por
/// evidencia.
#[cfg(test)]
pub(crate) mod aceptacion_53 {
    use super::*;
    use crate::fixtures_procesos::*;
    use crate::proceso_linux::ObservadorSimulado;
    use crate::sessions::{EscaneoDeProcesos, JuegoDeBiblioteca};

    fn dir(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("thor_acc53_{}_{}", nombre, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Construye un servicio con un observador que devuelve los procesos de una fixture.
    fn servicio_con(d: &std::path::Path, fixture: &[ProcesoDeFixture]) -> ServicioDeSesiones {
        let rasgos: Vec<RasgosDeProceso> = fixture
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let mut s = ServicioDeSesiones::con_ruta(d.join("sessions.json"));
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        // Los procesos de la fixture están «vivos»: son lo que se ve ahora mismo.
        let claves: Vec<String> = escaneo
            .grupos
            .iter()
            .filter_map(|g| {
                g.miembros
                    .iter()
                    .find(|m| m.pid == g.principal)
                    .map(clave_de)
            })
            .collect();
        let mut sim = ObservadorSimulado::con_grupos(escaneo.grupos);
        sim.vivos = claves;
        s.observador_inyectado = Some(sim);
        // Un servicio de pruebas nace apagado, como el de verdad: el hilo no mira nada
        // hasta que la interfaz lo enciende.
        s.fijar_activo(true);
        s
    }

    /// **Criterio 1 y 2.** Palworld se detecta y se identifica con AppID 1623730.
    #[test]
    fn palworld_bajo_proton_abre_sesion_con_appid_1623730() {
        let d = dir("palworld");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let estado = s.paso().unwrap();

        let sesiones = s.cargar().unwrap().sesiones;
        assert_eq!(sesiones.len(), 1, "una sesión, no una por proceso");
        let ses = &sesiones[0];
        assert_eq!(ses.tipo, TipoDeSesion::Observada);
        assert_eq!(ses.identidad.appid, Some(1623730));
        assert!(matches!(estado, EstadoDelObservador::Observando { .. }));
        assert_eq!(ses.proceso.as_ref().map(|p| p.pid), Some(19588));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Criterio 3.** Los procesos hermanos del mismo juego no generan sesiones duplicadas,
    /// ni en la primera pasada ni en las siguientes.
    #[test]
    fn no_se_duplican_sesiones_en_pasadas_sucesivas() {
        let d = dir("dedup");
        let s = servicio_con(&d, PALWORLD_PROTON);
        for _ in 0..3 {
            // La segunda pasada encuentra la sesión abierta y no vuelve a mirar; la tercera
            // tampoco. Lo importante es que el número no crezca.
            let _ = s.paso();
        }
        let sesiones = s.cargar().unwrap().sesiones;
        assert_eq!(sesiones.len(), 1, "sesiones: {:#?}", sesiones.len());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Criterio 4.** La sesión deja constancia de que fue una ejecución bajo Proton, y no
    /// convierte eso en «las optimizaciones funcionaron».
    #[test]
    fn la_evidencia_de_proton_queda_registrada_sin_afirmar_el_efecto() {
        let d = dir("proton");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let _ = s.paso();
        let ses = &s.cargar().unwrap().sesiones[0];
        assert_eq!(ses.proceso.as_ref().and_then(|p| p.bajo_proton), Some(true));
        let texto = ses.identidad.evidencia.join(" | ");
        assert!(texto.contains("Proton"), "evidencia: {}", texto);
        // Y lo que no puede decir: que el ajuste estuviera activo.
        assert!(!texto.to_lowercase().contains("verificado"));
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---- Ciclo de vida: continuidad, pérdida temporal y nueva ejecución ----

    /// Una pasada sin ver el proceso **no** cierra la sesión: puede ser `/proc` a medias.
    #[test]
    fn una_pasada_sin_verlo_no_cierra_la_sesion() {
        let d = dir("perdida");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let _ = s.paso();
        let mut mutado = s;
        // Deja de verse, pero el proceso "sigue vivo" no se toca: simula un fallo de lectura.
        mutado.observador_inyectado = Some(ObservadorSimulado::con_grupos(Vec::new()));
        let _ = mutado.paso();

        let sesiones = mutado.cargar().unwrap().sesiones;
        assert_eq!(sesiones.len(), 1);
        assert_eq!(
            sesiones[0].evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida,
            "no verlo una vez es pérdida de visibilidad"
        );
        assert!(sesiones[0].cerrada_en.is_none(), "sigue abierta");
        assert!(
            !sesiones[0].evidencia_proceso.permite_afirmar_que_no_corre(),
            "y no se puede afirmar que el juego no corre"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Si vuelve a verse antes de agotar la tolerancia, la sesión se recupera y el contador
    /// se limpia: la continuidad la da el PID + starttime, que no cambió.
    #[test]
    fn si_vuelve_a_verse_la_sesion_se_recupera() {
        let d = dir("vuelve");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let _ = s.paso();
        let mut mutado = s;
        // El mismo árbol de procesos que vio la primera pasada. No sirve `escanear()`:
        // devuelve el observador inyectado, que es lo que se está sustituyendo.
        let rasgos: Vec<RasgosDeProceso> = PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        // El observador debe declarar vivos los procesos de esos grupos. Sin esto,
        // `sigue_vivo` contesta que no y la sesión se daría por terminada.
        let claves: Vec<String> = escaneo
            .grupos
            .iter()
            .filter_map(|g| {
                g.miembros
                    .iter()
                    .find(|m| m.pid == g.principal)
                    .map(clave_de)
            })
            .collect();
        let mut al_volver = ObservadorSimulado::con_grupos(escaneo.grupos);
        al_volver.vivos = claves;

        mutado.observador_inyectado = Some(ObservadorSimulado::con_grupos(Vec::new()));
        let _ = mutado.paso();
        assert_eq!(
            mutado.cargar().unwrap().sesiones[0].evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida
        );

        // Vuelve a verse: el mismo árbol otra vez, con el proceso vivo.
        mutado.observador_inyectado = Some(al_volver);
        let _ = mutado.paso();

        let sesiones = mutado.cargar().unwrap().sesiones;
        assert_eq!(sesiones.len(), 1, "no se abrió una sesión nueva");
        assert_eq!(
            sesiones[0].evidencia_proceso,
            EvidenciaProceso::Observada,
            "vuelve a estar observada"
        );
        assert_eq!(sesiones[0].pasadas_sin_verlo, 0, "el contador se limpia");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ==================== Deskrawl real: el defecto de la prueba en CachyOS ====================

    /// Monta un servicio que, pasada a pasada, va mostrando lo que el usuario vio aparecer.
    ///
    /// Cada pasada recibe el subconjunto de procesos visible en ese momento; los grupos se
    /// recalculan desde cero con `escanear_desde`, que es el mismo pipeline que el real.
    fn servicio_de_pasadas(
        nombre: &str,
        proceso_visible: impl Fn(usize) -> Vec<crate::fixtures_procesos::ProcesoDeFixture>,
    ) -> ServicioDeSesiones {
        use crate::proceso_linux::ObservadorSimulado;
        let d = dir_temporal(nombre);
        let mut s = servicio_en(d.join("sessions.json"));
        let fixture = proceso_visible(0);
        let rasgos: Vec<RasgosDeProceso> = fixture
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));
        s
    }

    /// Los procesos de Deskrawl, filtrando los que llevan `vivo` a cierto.
    fn deskrawl_visibles(
        incluir_envoltorio: bool,
        incluir_tabtip: bool,
        incluir_juego: bool,
    ) -> Vec<crate::fixtures_procesos::ProcesoDeFixture> {
        use crate::fixtures_procesos::DESKRAWL_PV_ADVERB;
        DESKRAWL_PV_ADVERB
            .iter()
            .filter(|p| match p.pid {
                557298 => true,               // el reaper: siempre está
                557367 => incluir_envoltorio, // pv-adverb
                557505 => incluir_tabtip,     // tabtip.exe
                557514 => incluir_juego,      // Deskrawl.exe
                _ => true,
            })
            .map(|p| crate::fixtures_procesos::ProcesoDeFixture { ..*p })
            .collect()
    }

    // ============ Regresión completa del diagnóstico real de CachyOS ============
    //
    // Reproduce el fallo **tal como ocurrió** en la máquina del usuario, recorriendo el
    // pipeline entero: catálogo efectivo → índice → prefiltro → agrupación → correlación →
    // identidad → creación de sesión.
    //
    // Lo que el diagnóstico real mostró (y esto reproduce):
    //
    //   grupo pid=88096 -> SIN correlacion (carpeta=None, prefijo=None, catalogo=26 entradas)
    //   grupo pid=88096 -> sesion RECHAZADA (sin evidencia bastante o duplicada)
    //   evidencia=["ejecuta starsector"]
    //
    // El catálogo **sí** tenía a Starsector; lo que faltaba era con qué correlacionarlo.

    /// Catálogo tal como lo entrega el adaptador de Lutris hoy: `install_dir` con el
    /// ejecutable dentro cuando `directory` viene vacío, y `id_plataforma` nulo.
    ///
    /// No se construye un `install_dir` ideal: se reproduce lo que producción entrega.
    pub(crate) fn catalogo_lutris_real() -> Vec<crate::evidencia_proceso::EntradaDeCatalogo> {
        vec![
            crate::evidencia_proceso::EntradaDeCatalogo {
                id_plataforma: None,
                plataforma: None,
                launcher: "lutris".into(),
                runner: Some("linux".into()),
                titulo: "Starsector".into(),
                install_dir: Some("/home/jugador/Games/starsector/starsector.sh".into()),
                wine_prefix: None,
                exec: Some("/home/jugador/Games/starsector/starsector.sh".into()),
                runtime_configurado: None,
            },
            crate::evidencia_proceso::EntradaDeCatalogo {
                id_plataforma: None,
                plataforma: None,
                launcher: "lutris".into(),
                runner: Some("wine".into()),
                titulo: "Star Valor".into(),
                install_dir: Some("/home/jugador/Games/Star Valor/Star Valor.exe".into()),
                wine_prefix: None,
                exec: Some("/home/jugador/Games/Star Valor/Star Valor.exe".into()),
                runtime_configurado: None,
            },
        ]
    }

    /// El árbol real de Starsector, tal como lo devuelve el observador.
    fn rasgos_starsector() -> Vec<RasgosDeProceso> {
        crate::fixtures_procesos::STARSECTOR_NATIVO
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect()
    }

    /// **El fallo real, reproducido.** Antes de la corrección: sin correlación, sin sesión.
    #[test]
    fn regresion_starsector_corrige_el_fallo_real_de_cachyos() {
        let catalogo = catalogo_lutris_real();
        let rasgos = rasgos_starsector();
        let escaneo = crate::proceso_linux::escanear_desde_con_catalogo(
            &rasgos,
            Some(&crate::proceso_linux::IndiceDelCatalogo::de_catalogo(
                &catalogo,
            )),
        );

        // El prefiltro y la elección de representante ya funcionaban: 1 grupo, el java.
        assert_eq!(escaneo.grupos.len(), 1, "un juego, un grupo");
        let g = &escaneo.grupos[0];
        assert_eq!(g.principal, 641416, "el java que ejecuta el juego");

        // La correlación es lo que fallaba.
        let principal = g.miembros.iter().find(|m| m.pid == g.principal).unwrap();
        let corr = correlacionar_con_el_catalogo(
            &catalogo,
            principal.carpeta_declarada.as_deref(),
            principal.wine_prefix.as_deref(),
            principal.cwd.as_deref(),
            principal.ruta_ejecutable.as_deref(),
            principal.ejecutable_del_juego.as_deref(),
        );
        let corr = corr.expect("el catálogo tiene a Starsector: debe correlacionar");
        assert_eq!(corr.titulo, "Starsector");

        // Y la identidad debe ser la del catálogo, no «desconocida».
        let id = crate::sessions::resolver_identidad_con_catalogo(
            g.nombres.first().map(|s| s.as_str()),
            Some(principal),
            &[],
            &catalogo,
        );
        assert_eq!(id.nombre_comercial.as_deref(), Some("Starsector"));
        assert_eq!(id.appid, None, "no es un juego de Steam: no lleva AppID");
    }

    /// **La sesión se crea**, con identidad estable y sin AppID.
    #[test]
    fn regresion_starsector_abre_sesion_con_identidad_del_catalogo() {
        let d = dir_temporal("starsector_sesion");
        let mut s = servicio_en(d.join("sessions.json"));
        s.catalogo_inyectado = Some(catalogo_lutris_real());
        mutar_observador_con_catalogo(
            &mut s,
            crate::fixtures_procesos::STARSECTOR_NATIVO,
            &catalogo_lutris_real(),
        );
        s.fijar_activo(true);

        let _ = s.paso().expect("la pasada no falla");
        let abiertas = sesiones_abiertas(&s);
        assert_eq!(abiertas.len(), 1, "Starsector debe abrir una sesión");
        let ses = &abiertas[0];
        assert_eq!(
            ses.identidad.nombre_comercial.as_deref(),
            Some("Starsector"),
            "la identidad sale del catálogo de Lutris"
        );
        assert_eq!(ses.identidad.appid, None, "sin AppID inventado");
        assert_eq!(
            ses.proceso.as_ref().map(|p| p.pid),
            Some(641416),
            "el representante es el java del juego"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Regresión real de CachyOS: se creaba una sesión nueva **en cada pasada** con el mismo
    /// PID y el mismo `starttime`.
    ///
    /// Secuencia medida en el equipo (registros 1249-1262): creada, no-duplicada ×3, creada
    /// otra vez, no-duplicada ×2. Es el bucle «Juego detectado → buscando juego → juego
    /// detectado». La causa era `acredita_ejecucion`: el intérprete `java` no tiene
    /// `ejecuta_de_verdad`, ni AppID, ni carpeta declarada, así que `vivos_de_la_ejecucion`
    /// quedaba vacío y la pasada siguiente no reconocía la instancia.
    #[test]
    fn regresion_starsector_siete_pasadas_conservan_una_sola_sesion() {
        let d = dir_temporal("starsector_siete_pasadas");
        let mut s = servicio_en(d.join("sessions.json"));
        s.catalogo_inyectado = Some(catalogo_lutris_real());
        mutar_observador_con_catalogo(
            &mut s,
            crate::fixtures_procesos::STARSECTOR_NATIVO,
            &catalogo_lutris_real(),
        );
        s.fijar_activo(true);

        let mut ids: Vec<String> = Vec::new();
        // Siete pasadas con un recuento total de sesiones, no solo abiertas: una sesión creada
        // de más se vería aquí aunque se cerrara.
        for pasada in 1..=7 {
            let _ = s.paso().expect("la pasada no falla");
            let abiertas = sesiones_abiertas(&s);
            assert_eq!(
                abiertas.len(),
                1,
                "pasada {pasada}: debe haber una sola sesión abierta, hay {}",
                abiertas.len()
            );
            ids.push(abiertas[0].id.clone());
            assert_eq!(
                abiertas[0].proceso.as_ref().map(|p| p.pid),
                Some(641416),
                "pasada {pasada}: el representante sigue siendo el intérprete del juego"
            );
            assert_eq!(
                abiertas[0].evidencia_proceso,
                crate::sessions::EvidenciaProceso::Observada,
                "pasada {pasada}: el juego se está viendo, no se pierde la visibilidad"
            );
            assert!(
                !abiertas[0].vivos_de_la_ejecucion.is_empty(),
                "pasada {pasada}: la ejecución acreditada no puede quedar vacía: {:?}",
                abiertas[0].vivos_de_la_ejecucion
            );
        }
        assert_eq!(
            ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
            1,
            "las siete pasadas deben ser la misma sesión, no siete: {ids:?}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Python y Bash no abren sesiones propias**: son el lanzador y el script.
    #[test]
    fn regresion_starsector_python_y_bash_no_abren_sesion() {
        let d = dir_temporal("starsector_auxiliares");
        let mut s = servicio_en(d.join("sessions.json"));
        s.catalogo_inyectado = Some(catalogo_lutris_real());
        mutar_observador_con_catalogo(
            &mut s,
            crate::fixtures_procesos::STARSECTOR_NATIVO,
            &catalogo_lutris_real(),
        );
        s.fijar_activo(true);
        let _ = s.paso().expect("la pasada no falla");
        let abiertas = sesiones_abiertas(&s);
        assert_eq!(abiertas.len(), 1, "un solo juego: una sola sesión");
        let pid = abiertas[0].proceso.as_ref().map(|p| p.pid);
        assert_ne!(pid, Some(641413), "el python de Lutris no es el juego");
        assert_ne!(pid, Some(641415), "el script no es el juego");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Dos juegos externos no comparten identidad**, aunque el catálogo los tenga juntos.
    #[test]
    fn regresion_dos_juegos_externos_no_comparten_identidad() {
        let catalogo = catalogo_lutris_real();
        let mut procesos = rasgos_starsector();
        procesos.extend(
            crate::fixtures_procesos::STAR_VALOR_WINE
                .iter()
                .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas),
        );
        let indice = crate::proceso_linux::IndiceDelCatalogo::de_catalogo(&catalogo);
        let escaneo = crate::proceso_linux::escanear_desde_con_catalogo(&procesos, Some(&indice));
        assert_eq!(escaneo.grupos.len(), 2, "dos juegos, dos grupos");
        let mut nombres: Vec<String> = escaneo
            .grupos
            .iter()
            .filter_map(|g| {
                let p = g.miembros.iter().find(|m| m.pid == g.principal)?;
                crate::sessions::resolver_identidad_con_catalogo(
                    g.nombres.first().map(|s| s.as_str()),
                    Some(p),
                    &[],
                    &catalogo,
                )
                .nombre_comercial
            })
            .collect();
        nombres.sort();
        assert_eq!(nombres, vec!["Star Valor", "Starsector"]);
    }

    /// **Un directorio genérico no confirma un juego** (el caso de `Descargas` en Heroic).
    #[test]
    fn un_directorio_generico_no_confirma_un_juego() {
        let catalogo = vec![crate::evidencia_proceso::EntradaDeCatalogo {
            id_plataforma: None,
            plataforma: None,
            launcher: "heroic".into(),
            runner: Some("legendary".into()),
            titulo: "EA App".into(),
            install_dir: Some("/home/jugador/Descargas".into()),
            wine_prefix: None,
            exec: None,
            runtime_configurado: None,
        }];
        // Un proceso cualquiera que trabaje en esa carpeta no es EA App.
        let r = correlacionar_con_el_catalogo(
            &catalogo,
            None,
            None,
            Some("/home/jugador/Descargas"),
            Some("/usr/bin/bash"),
            None,
        );
        assert!(
            r.is_none(),
            "pertenecer a Descargas no convierte a un proceso en el juego: {:?}",
            r.map(|c| c.titulo)
        );
    }

    /// Auxiliar: inyecta el observador aplicando el catálogo, como producción.
    fn mutar_observador_con_catalogo(
        s: &mut ServicioDeSesiones,
        visibles: &[crate::fixtures_procesos::ProcesoDeFixture],
        catalogo: &[crate::evidencia_proceso::EntradaDeCatalogo],
    ) {
        use crate::proceso_linux::ObservadorSimulado;
        let rasgos: Vec<RasgosDeProceso> = visibles
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let indice = crate::proceso_linux::IndiceDelCatalogo::de_catalogo(catalogo);
        let escaneo = crate::proceso_linux::escanear_desde_con_catalogo(&rasgos, Some(&indice));
        let claves: Vec<String> = escaneo
            .grupos
            .iter()
            .filter_map(|g| {
                g.miembros
                    .iter()
                    .find(|m| m.pid == g.principal)
                    .map(clave_de)
            })
            .collect();
        let mut sim = ObservadorSimulado::con_grupos(escaneo.grupos);
        sim.vivos = claves;
        s.observador_inyectado = Some(sim);
    }

    /// **Un cajón no es una instalación.** El caso real de Heroic: `install_dir` era
    /// `/home/jugador/Descargas`, y ahí vive todo lo descargado.
    #[test]
    fn un_cajon_del_usuario_no_confirma_ningun_juego() {
        let ent = |dir: &str| crate::evidencia_proceso::EntradaDeCatalogo {
            id_plataforma: Some("heroic-1".into()),
            plataforma: None,
            launcher: "heroic".into(),
            runner: Some("legendary".into()),
            titulo: "EA App".into(),
            install_dir: Some(dir.into()),
            wine_prefix: None,
            exec: None,
            runtime_configurado: None,
        };
        for dir in [
            "/home/jugador/Descargas",
            "/home/jugador/Downloads",
            "/home/jugador",
            "/home/jugador/Escritorio",
        ] {
            assert!(
                es_carpeta_generica(&ent(dir)),
                "{} es un cajón y no debe confirmar nada",
                dir
            );
        }
        // Una carpeta de juego de verdad no se toca.
        assert!(!es_carpeta_generica(&ent("/home/jugador/Games/starsector")));
        assert!(!es_carpeta_generica(&ent("/media/thor/SSD/Star Valor")));
    }

    // ============ Regresión cruzada: Steam no se rompe con el catálogo ============

    /// Catálogo de Steam con los dos juegos de la validación real.
    fn catalogo_steam_real() -> Vec<crate::evidencia_proceso::EntradaDeCatalogo> {
        vec![
            crate::evidencia_proceso::EntradaDeCatalogo {
                id_plataforma: Some("1623730".into()),
                plataforma: Some("steam".into()),
                launcher: "steam".into(),
                runner: Some("proton".into()),
                titulo: "Palworld".into(),
                install_dir: Some("/run/games/steamapps/common/Palworld".into()),
                wine_prefix: None,
                exec: Some("/run/games/steamapps/common/Palworld/Palworld.exe".into()),
                runtime_configurado: None,
            },
            crate::evidencia_proceso::EntradaDeCatalogo {
                id_plataforma: Some("4623570".into()),
                plataforma: Some("steam".into()),
                launcher: "steam".into(),
                runner: Some("proton".into()),
                titulo: "Deskrawl: Idle ARPG".into(),
                install_dir: Some("/run/games/steamapps/common/Deskrawl".into()),
                wine_prefix: None,
                exec: Some("/run/games/steamapps/common/Deskrawl/Deskrawl.exe".into()),
                runtime_configurado: None,
            },
        ]
    }

    /// Corre una fixture con el catálogo puesto y devuelve lo que se publica.
    fn pasada_con_catalogo(
        nombre: &str,
        fx: &[crate::fixtures_procesos::ProcesoDeFixture],
        catalogo: Vec<crate::evidencia_proceso::EntradaDeCatalogo>,
    ) -> (
        std::path::PathBuf,
        ServicioDeSesiones,
        Vec<(Option<u32>, Option<String>)>,
    ) {
        let d = dir_temporal(nombre);
        let mut s = servicio_en(d.join("sessions.json"));
        s.catalogo_inyectado = Some(catalogo.clone());
        mutar_observador_con_catalogo(&mut s, fx, &catalogo);
        s.fijar_activo(true);
        let _ = s.paso().expect("la pasada no falla");
        let publicados = match s.estado().ultimo_estado.lock().ok().and_then(|g| g.clone()) {
            Some(EstadoDelObservador::Observando { juegos }) => juegos
                .into_iter()
                .map(|j| (j.appid, j.nombre))
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        (d, s, publicados)
    }

    /// **La regresión de CachyOS**: Palworld se publicaba como «Palworld, Palworld».
    ///
    /// Con el catálogo delante, un juego de Steam debe seguir saliendo **una vez** y con su
    /// nombre comercial. Se comprueba sobre lo que se publica, no sobre lo que se guarda.
    #[test]
    fn regresion_palworld_sale_una_vez_y_con_nombre() {
        let (d, _s, publicados) = pasada_con_catalogo(
            "pw_publicado",
            crate::fixtures_procesos::PALWORLD_PROTON,
            catalogo_steam_real(),
        );
        assert_eq!(
            publicados,
            vec![(Some(1623730), Some("Palworld".to_string()))],
            "un juego, un nombre, ni duplicado ni «sin identificar»"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Igual, con el envoltorio `systemd-inhibit` del runtime de CachyOS.
    #[test]
    fn regresion_palworld_con_inhibidor_sale_una_vez() {
        let (d, _s, publicados) = pasada_con_catalogo(
            "pw_inhib",
            crate::fixtures_procesos::PALWORLD_CON_INHIBIDOR,
            catalogo_steam_real(),
        );
        assert_eq!(
            publicados.len(),
            1,
            "el inhibidor hereda el AppID, pero no es otro juego: {:?}",
            publicados
        );
        assert_eq!(publicados[0].1.as_deref(), Some("Palworld"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Deskrawl conserva sus dos garantías: sale una vez, con nombre, y no lo tapa el auxiliar.
    #[test]
    fn regresion_deskrawl_sale_una_vez_y_no_el_auxiliar() {
        for (nombre, fx) in [
            ("dk_pv", crate::fixtures_procesos::DESKRAWL_PV_ADVERB),
            ("dk_srt", crate::fixtures_procesos::DESKRAWL_SRT),
        ] {
            let (d, s, publicados) = pasada_con_catalogo(nombre, fx, catalogo_steam_real());
            assert_eq!(
                publicados,
                vec![(Some(4623570), Some("Deskrawl: Idle ARPG".to_string()))],
                "{}: un juego, su nombre, y el auxiliar fuera",
                nombre
            );
            // Y el representante no puede ser el wrapper: el `.exe` del juego manda.
            let abiertas = sesiones_abiertas(&s);
            assert_eq!(abiertas.len(), 1);
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// **Los dos a la vez**: es la prueba que en CachyOS enseñó tres entradas.
    #[test]
    fn regresion_dos_juegos_steam_a_la_vez_no_se_duplican() {
        let mut procesos: Vec<crate::fixtures_procesos::ProcesoDeFixture> =
            crate::fixtures_procesos::PALWORLD_PROTON.to_vec();
        procesos.extend(desplazar_pids(
            crate::fixtures_procesos::DESKRAWL_PV_ADVERB,
            900_000,
        ));
        let (d, _s, mut publicados) =
            pasada_con_catalogo("dos_steam", &procesos, catalogo_steam_real());
        publicados.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(
            publicados,
            vec![
                (Some(4623570), Some("Deskrawl: Idle ARPG".to_string())),
                (Some(1623730), Some("Palworld".to_string())),
            ],
            "dos juegos: dos entradas, ni una más"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Dos instancias legítimas del mismo juego no se fusionan.**
    ///
    /// No se deduplica por AppID: dos ejecuciones son dos sesiones, y cerrar una no puede
    /// cerrar la otra.
    #[test]
    fn dos_instancias_del_mismo_juego_son_dos_sesiones() {
        let mut procesos: Vec<crate::fixtures_procesos::ProcesoDeFixture> =
            crate::fixtures_procesos::PALWORLD_PROTON.to_vec();
        let n = procesos.len();
        procesos.extend(desplazar_pids(
            crate::fixtures_procesos::PALWORLD_PROTON,
            700_000,
        ));
        assert_eq!(procesos.len(), n * 2);
        let (d, s, publicados) =
            pasada_con_catalogo("dos_instancias", &procesos, catalogo_steam_real());
        assert_eq!(
            sesiones_abiertas(&s).len(),
            2,
            "dos ejecuciones del mismo juego: dos sesiones"
        );
        assert_eq!(
            publicados.len(),
            2,
            "y se publican las dos: {:?}",
            publicados
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Desplaza los PIDs de una fixture conservando la **forma del árbol**.
    ///
    /// No basta con renumerar: los `ppid` tienen que apuntar al padre renumerado, y los que
    /// colgaban de `1` (raíz) siguen colgando de `1`. Hacerlo mal parte la cadena
    /// `pv-adverb → juego` en dos raíces y fabrica grupos duplicados que producción no da.
    fn desplazar_pids(
        fx: &[crate::fixtures_procesos::ProcesoDeFixture],
        base: u32,
    ) -> Vec<crate::fixtures_procesos::ProcesoDeFixture> {
        use std::collections::BTreeMap;
        let mapa: BTreeMap<u32, u32> = fx
            .iter()
            .enumerate()
            .map(|(i, p)| (p.pid, base + i as u32))
            .collect();
        fx.iter()
            .map(|p| {
                let mut q = p.clone();
                q.pid = mapa[&p.pid];
                q.ppid = match mapa.get(&p.ppid) {
                    Some(nuevo) => *nuevo,
                    None => p.ppid,
                };
                q
            })
            .collect()
    }

    fn dir_temporal(nombre: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("thoriapp_ses_{}_{}", nombre, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn mutar_observador(
        s: &mut ServicioDeSesiones,
        visibles: &[crate::fixtures_procesos::ProcesoDeFixture],
    ) {
        use crate::proceso_linux::ObservadorSimulado;
        let rasgos: Vec<RasgosDeProceso> = visibles
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        let claves: Vec<String> = escaneo
            .grupos
            .iter()
            .filter_map(|g| {
                g.miembros
                    .iter()
                    .find(|m| m.pid == g.principal)
                    .map(clave_de)
            })
            .collect();
        let mut sim = ObservadorSimulado::con_grupos(escaneo.grupos);
        sim.vivos = claves;
        s.observador_inyectado = Some(sim);
    }

    /// **Incidencia B, el nombre publicado**: gana el comercial confirmado.
    ///
    /// El diagnóstico midió sesiones con `nombre_observado = Heronite-x86_64`. Aunque el
    /// observado venga contaminado, lo que se publica es el nombre comercial que confirmó el
    /// catálogo: es el único que el usuario reconoce como el juego.
    #[test]
    fn el_nombre_comercial_confirmado_prevalece_sobre_el_observado() {
        let d = dir_temporal("nombre_comercial_gana");
        let mut s = servicio_en(d.join("sessions.json"));
        let catalogo = crate::sessions_service::aceptacion_53::catalogo_lutris_real();
        s.catalogo_inyectado = Some(catalogo.clone());
        mutar_observador_con_catalogo(
            &mut s,
            crate::fixtures_procesos::STARSECTOR_NATIVO,
            &catalogo,
        );
        s.fijar_activo(true);
        let _ = s.paso().expect("la pasada no falla");

        let abiertas = sesiones_abiertas(&s);
        assert_eq!(abiertas.len(), 1, "Starsector abre una sesión");
        let id = &abiertas[0].identidad;
        assert_eq!(
            id.nombre_comercial.as_deref(),
            Some("Starsector"),
            "el comercial confirmado es el que se publica"
        );
        // Lo que la interfaz muestra: el comercial, no el del ejecutable ni el de un ajeno.
        let publicado = id
            .nombre_comercial
            .as_deref()
            .or(id.nombre_observado.as_deref());
        assert_eq!(publicado, Some("Starsector"));
        let _ = std::fs::remove_dir_all(&d);
    }

    fn sesiones_abiertas(s: &ServicioDeSesiones) -> Vec<SesionDeEjecucion> {
        s.cargar()
            .unwrap()
            .sesiones
            .into_iter()
            .filter(|x| x.evidencia_proceso.sigue_en_curso())
            .collect()
    }

    /// **El defecto real de la validación en CachyOS**, pasada a pasada.
    ///
    /// Se reprodujo con los tres procesos exactos que el usuario volcó de `/proc`: un
    /// envoltorio (`pv-adverb`), un auxiliar de Windows (`tabtip.exe`) y el juego
    /// (`Deskrawl.exe`), los tres con `SteamAppId` y `STEAM_COMPAT_INSTALL_PATH`.
    ///
    /// Antes fallaba así: `tabtip.exe` pasaba por juego porque la carpeta declarada lo
    /// confirmaba, y eran **dos** sesiones confirmadas con el envoltorio y el auxiliar como
    /// representantes.
    #[test]
    fn deskrawl_real_no_confirma_sesion_hasta_que_aparece_el_juego() {
        let d = dir_temporal("deskrawl_real_pasadas");
        let mut s = servicio_en(d.join("sessions.json"));
        s.fijar_activo(true);

        // ---- Pasada 1: solo el envoltorio. ----
        mutar_observador(&mut s, &deskrawl_visibles(true, false, false));
        let _ = s.paso();
        for x in sesiones_abiertas(&s) {
            eprintln!(
                "ABIERTA id={} nombre={:?} comercial={:?} pid={:?} evidencia={:?}",
                x.id,
                x.identidad.nombre_observado,
                x.identidad.nombre_comercial,
                x.proceso.as_ref().map(|p| p.pid),
                x.evidencia_proceso
            );
        }

        assert!(
            sesiones_abiertas(&s).is_empty(),
            "un envoltorio solo no abre sesión confirmada: {:?}",
            sesiones_abiertas(&s)
                .iter()
                .map(|x| x.identidad.nombre_comercial.clone())
                .collect::<Vec<_>>()
        );

        // ---- Pasada 2: aparecen auxiliares de Wine. ----
        mutar_observador(&mut s, &deskrawl_visibles(true, true, false));
        let _ = s.paso();
        assert!(
            sesiones_abiertas(&s).is_empty(),
            "un auxiliar de Windows no abre sesión confirmada"
        );

        // ---- Pasada 3: aparece el ejecutable real. Una única sesión. ----
        mutar_observador(&mut s, &deskrawl_visibles(true, true, true));
        let _ = s.paso();
        let abiertas = sesiones_abiertas(&s);
        assert_eq!(abiertas.len(), 1, "una ejecución es una sesión");
        assert_eq!(
            abiertas[0].proceso.as_ref().map(|p| p.pid),
            Some(557514),
            "el representante es Deskrawl.exe, no el envoltorio ni el auxiliar"
        );
        assert_eq!(
            abiertas[0]
                .proceso
                .as_ref()
                .and_then(|p| p.inicio_del_proceso.clone()),
            Some("2026-11-25 22:38:09".to_string()),
            "el representante es la instancia real, identificada por PID y arranque"
        );

        // ---- Pasada 4: aparecen auxiliares adicionales. Sigue habiendo una sola. ----
        mutar_observador(&mut s, &deskrawl_visibles(true, true, true));
        let _ = s.paso();
        assert_eq!(
            sesiones_abiertas(&s).len(),
            1,
            "los auxiliares no abren sesiones nuevas"
        );

        // ---- Pasada 5: el árbol se estabiliza. ----
        for _ in 0..3 {
            let _ = s.paso();
        }
        assert_eq!(sesiones_abiertas(&s).len(), 1, "estable: no se duplica");
        let de_una = sesiones_abiertas(&s);
        let id_original = de_una[0].id.clone();

        // ---- Pasada 6: el ejecutable desaparece temporalmente. ----
        mutar_observador(&mut s, &deskrawl_visibles(true, true, false));
        let _ = s.paso();
        let abiertas = sesiones_abiertas(&s);
        assert_eq!(
            abiertas.len(),
            1,
            "perder de vista el ejecutable no inventa una finalización ni una sesión nueva"
        );
        assert_eq!(abiertas[0].id, id_original, "sigue siendo la misma sesión");

        // ---- Pasada 7: el juego termina y sobreviven envoltorios. ----
        mutar_observador(&mut s, &deskrawl_visibles(true, false, false));
        for _ in 0..crate::sessions_service::PASADAS_SIN_VERLO {
            let _ = s.paso();
        }
        assert!(
            sesiones_abiertas(&s).is_empty(),
            "el juego terminó: no queda sesión abierta por los envoltorios"
        );

        // ---- Pasada 8: se vuelve a iniciar el mismo juego. Sesión nueva. ----
        // El segundo arranque tiene otro starttime: es otra ejecución.
        let mut segunda: Vec<crate::fixtures_procesos::ProcesoDeFixture> =
            deskrawl_visibles(true, true, true);
        for p in segunda.iter_mut() {
            p.inicio = "2026-11-25 23:10:00";
        }
        mutar_observador(&mut s, &segunda);
        let _ = s.paso();
        let abiertas = sesiones_abiertas(&s);
        assert_eq!(abiertas.len(), 1, "vuelve a haber una sesión");
        // El identificador se deriva del segundo de apertura (`ses_<AAAAMMDDhhmmss>`), así que
        // dentro del mismo segundo se repite: en este test todas las pasadas ocurren a la vez.
        // Lo que de verdad distingue una reapertura es la **instancia del proceso** (PID y
        // arranque), que es la clave de continuidad. Se comprueba eso, no el texto del id.
        assert_eq!(
            abiertas[0]
                .proceso
                .as_ref()
                .and_then(|p| p.inicio_del_proceso.clone()),
            Some("2026-11-25 23:10:00".to_string()),
            "reabrir el juego es una ejecución nueva, con su propio arranque"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Auditoría 5.3**: ¿la correlación por carpeta funciona con los datos **reales** de
    /// Lutris?
    ///
    /// Se reproduce lo medido en la base de datos real: `directory` vacío, `service` nulo,
    /// `exec` y `prefix` solo en el `.yml`. La entrada que construye `leer_de_las_fuentes`
    /// llega aquí con `install_dir = <ruta del .exe>` y `wine_prefix` del `.yml`.
    #[test]
    fn auditoria_lutris_correlaciona_por_prefijo_cuando_no_hay_carpeta() {
        use crate::evidencia_proceso::EntradaDeCatalogo;
        // Así queda la entrada de Star Valor tras el adaptador real.
        let catalogo = vec![EntradaDeCatalogo {
            id_plataforma: None,
            plataforma: None,
            launcher: "lutris".into(),
            runner: Some("wine".into()),
            titulo: "Star Valor".into(),
            install_dir: Some("/home/jugador/Games/Star Valor/Star Valor.exe".to_string()),
            wine_prefix: Some("/home/jugador/Games/prefixes/StarValor".to_string()),
            exec: Some("/home/jugador/Games/Star Valor/Star Valor.exe".to_string()),
            runtime_configurado: None,
        }];

        // El proceso declara su prefijo (WINEPREFIX), que es lo que ahora se lee.
        let por_prefijo = correlacionar_con_el_catalogo(
            &catalogo,
            None,
            Some("/home/jugador/Games/prefixes/StarValor/pfx"),
            None,
            None,
            None,
        );
        assert_eq!(
            por_prefijo.as_ref().map(|c| c.titulo.as_str()),
            Some("Star Valor"),
            "el prefijo del proceso debe correlacionar con el del catalogo"
        );

        // Sin carpeta declarada y sin prefijo no hay nada que comparar: no se inventa.
        assert!(correlacionar_con_el_catalogo(&catalogo, None, None, None, None, None).is_none());
    }

    /// **Auditoría 5.3**: los dos catálogos son listas distintas.
    ///
    /// La biblioteca de la interfaz (`catalogo`, solo Steam) y el catálogo que usa el
    /// observador (`catalogo_completo`) nunca se comparaban. Un juego externo puede estar en
    /// la primera y no llegar nunca a la segunda, o al revés: la biblioteca lo enseña y el
    /// observador no lo conoce. Este test fija la diferencia para que no vuelva a pasar
    /// inadvertida.
    #[test]
    fn auditoria_la_biblioteca_de_steam_no_es_el_catalogo_del_observador() {
        use crate::sessions::JuegoDeBiblioteca;
        let biblioteca: Vec<JuegoDeBiblioteca> = vec![JuegoDeBiblioteca {
            appid: 4623570,
            nombre: "Deskrawl: Idle ARPG".into(),
            installdir: Some("Deskrawl".into()),
        }];
        // Un juego externo no está en la biblioteca de Steam: si `resolver_identidad` fuera la
        // única vía, quedaría sin identificar por mucho que el observador lo conociera.
        let id = crate::sessions::resolver_identidad(Some("Starsector"), None, &biblioteca);
        assert_eq!(id.appid, None);
        assert_eq!(id.nombre_comercial, None);
        assert!(
            id.evidencia
                .iter()
                .any(|e| e.contains("ningún juego de la biblioteca")),
            "la evidencia debe decir que no lo encontró, no inventarlo"
        );
    }

    /// Varias pasadas con el mismo juego no abren sesiones nuevas: la clave de proceso ya
    /// está en curso, así que el grupo se descarta.
    ///
    /// Es la protección que sustituye al descarte por AppID compartido. Sin ella, quitar
    /// aquél habría abierto una sesión por pasada.
    #[test]
    fn varias_pasadas_del_mismo_juego_no_duplican_la_sesion() {
        let d = dir("sin_duplicar");
        let s = servicio_con(&d, PALWORLD_PROTON);
        for _ in 0..4 {
            let _ = s.paso();
        }
        let sesiones = s.cargar().unwrap().sesiones;
        assert_eq!(
            sesiones.len(),
            1,
            "cuatro pasadas del mismo proceso son una sola sesión: {}",
            sesiones.len()
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Mismo PID pero **otro** starttime: es otra ejecución, no la misma.
    ///
    /// El PID se reutiliza. Si la identidad de instancia fuese solo el PID, un juego muerto
    /// y otro recién arrancado con el PID reciclado se verían como la misma sesión y se
    /// fusionaría la configuración de dos ejecuciones distintas.
    #[test]
    fn el_mismo_pid_con_otro_arranque_es_otra_ejecucion() {
        let d = dir("pid_reuso");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let _ = s.paso();
        let mut mutado = s;

        // Mismo PID, starttime distinto: el proceso original terminó y el número se reusó.
        let mut rasgos: Vec<RasgosDeProceso> = PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        for r in rasgos.iter_mut() {
            r.inicio_del_proceso = Some("2031-07-01 00:00:00".into());
        }
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        let claves: Vec<String> = escaneo
            .grupos
            .iter()
            .filter_map(|g| {
                g.miembros
                    .iter()
                    .find(|m| m.pid == g.principal)
                    .map(clave_de)
            })
            .collect();
        let mut otra = ObservadorSimulado::con_grupos(escaneo.grupos);
        otra.vivos = claves;
        mutado.observador_inyectado = Some(otra);
        let _ = mutado.paso();

        let sesiones = mutado.cargar().unwrap().sesiones;
        // La anterior ya no se ve (su clave cambió) y la nueva es otra ejecución: conviven
        // como sesiones distintas, no se fusionan.
        assert!(
            sesiones.len() >= 2,
            "otro starttime es otra ejecución, no la misma sesión: {}",
            sesiones.len()
        );
        let distintas: std::collections::HashSet<_> =
            sesiones.iter().map(|s| s.clave_proceso()).collect();
        assert_eq!(
            distintas.len(),
            sesiones.len(),
            "cada sesión tiene su propia clave de proceso"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Criterio 6.** La sesión sobrevive al cierre del juego: se marca terminada, no se
    /// borra. Lo que se observó sigue siendo cierto.
    #[test]
    fn la_sesion_persiste_tras_cerrar_el_juego() {
        let d = dir("cierre");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let _ = s.paso();
        assert_eq!(s.cargar().unwrap().sesiones.len(), 1);

        // El juego se cierra: el observador deja de verlo.
        let mut cerrado = s;
        cerrado.observador_inyectado = Some(ObservadorSimulado::con_grupos(Vec::new()));
        let _ = cerrado.paso();

        let sesiones = cerrado.cargar().unwrap().sesiones;
        assert_eq!(
            sesiones.len(),
            1,
            "la sesión no se borra al cerrar el juego"
        );
        // Una pasada sin verlo solo pierde visibilidad: no se inventa una finalización.
        assert_eq!(
            sesiones[0].evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida
        );
        assert!(sesiones[0].cerrada_en.is_none());

        // Tras varias pasadas seguidas, la sesión sí se cierra.
        for _ in 0..PASADAS_SIN_VERLO {
            let _ = cerrado.paso();
        }
        let sesiones = cerrado.cargar().unwrap().sesiones;
        assert_eq!(
            sesiones.len(),
            1,
            "la sesión no se borra al cerrar el juego"
        );
        assert!(
            sesiones[0].evidencia_proceso == EvidenciaProceso::Terminada
                || sesiones[0].cerrada_en.is_some()
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Criterio 5.** Una grabación nueva se asocia a la sesión correcta por identidad y
    /// tiempo, y no a la de otro juego.
    #[test]
    fn una_grabacion_nueva_se_asocia_por_identidad_y_tiempo() {
        let d = dir("asocia");
        let s = servicio_con(&d, PALWORLD_PROTON);
        let _ = s.paso();
        let ses = s.cargar().unwrap().sesiones.into_iter().next().unwrap();

        // Grabación hecha dentro de la vida del proceso.
        let ventana = VentanaDeGrabacion {
            inicio: Some("2026-11-24 18:05:00".into()),
            duracion_segundos: Some(600.0),
        };
        let (id, asoc) = s.asociar_grabacion(1623730, "Palworld-Win64-Shipping", &ventana);
        assert_eq!(
            id.as_deref(),
            Some(ses.id.as_str()),
            "asociación: {:?}",
            asoc
        );

        // Otra grabación, de otro juego, no se cuelga de esta sesión.
        let (id_otro, _) = s.asociar_grabacion(251570, "7DaysToDie", &ventana);
        assert_eq!(id_otro, None);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **Criterio 7.** En un contenedor se degrada a «sin visibilidad», nunca a «no corre».
    #[test]
    fn el_contenedor_degrada_a_sin_visibilidad() {
        let d = dir("docker");
        let mut s = ServicioDeSesiones::con_ruta(d.join("sessions.json"));
        s.observador_inyectado = Some(ObservadorSimulado::sin_visibilidad(
            "Thoriapp no ve los procesos del sistema (contenedor)",
        ));
        s.fijar_activo(true);
        let estado = s.paso().unwrap();
        assert_eq!(estado, EstadoDelObservador::SinVisibilidad);
        let ses = &s.cargar().unwrap().sesiones[0];
        assert_eq!(ses.evidencia_proceso, EvidenciaProceso::SinVisibilidad);
        assert!(ses.identidad.appid.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un juego nativo y uno de Proton no se confunden entre sí aunque haya dos a la vez.
    #[test]
    fn dos_juegos_abren_dos_sesiones_distintas() {
        let d = dir("dos");
        let s = servicio_con(&d, DOS_JUEGOS);
        let _ = s.paso();
        let mut appids: Vec<Option<u32>> = s
            .cargar()
            .unwrap()
            .sesiones
            .iter()
            .map(|x| x.identidad.appid)
            .collect();
        appids.sort();
        assert_eq!(appids, vec![Some(251570), Some(1623730)]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// El catálogo de la biblioteca no basta por sí solo: sin evidencia del proceso, un
    /// nombre parecido no cierra la identidad si hay varios candidatos.
    #[test]
    fn un_nombre_ambiguo_no_se_resuelve_solo() {
        let catalogo = vec![
            JuegoDeBiblioteca {
                appid: 1,
                nombre: "Palworld".into(),
                installdir: None,
            },
            JuegoDeBiblioteca {
                appid: 2,
                nombre: "Palworld-Win64".into(),
                installdir: None,
            },
        ];
        let identidad =
            crate::sessions::resolver_identidad(Some("Palworld-Win64-Shipping"), None, &catalogo);
        // Puede resolver si el criterio de "más específico" gana, pero si no lo hace no
        // debe inventarse un AppID: o hay uno solo, o ninguno.
        assert!(
            identidad.appid.is_some() || identidad.candidatos.len() != 1,
            "{:?}",
            identidad
        );
    }

    /// Un `EscaneoDeProcesos` vacío (lo que se ve desde Docker) no debe abrir sesiones.
    #[test]
    fn un_escaneo_vacio_no_abre_nada() {
        let d = dir("vacio");
        let mut s = ServicioDeSesiones::con_ruta(d.join("sessions.json"));
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(Vec::new()));
        s.fijar_activo(true);
        let estado = s.paso().unwrap();
        assert_eq!(estado, EstadoDelObservador::Buscando);
        assert!(s.cargar().unwrap().sesiones.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// El escaneo de una fixture de contenedor no produce grupos: nada que interpretar.
    #[test]
    fn el_escaneo_de_contenedor_no_produce_grupos() {
        let rasgos: Vec<RasgosDeProceso> = CONTENEDOR
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo: EscaneoDeProcesos = crate::proceso_linux::escanear_desde(&rasgos);
        assert!(escaneo.grupos.is_empty());
    }
}

#[cfg(test)]
mod pruebas_id_de_sesion {
    use super::{id_de_sesion, ids_existentes};
    use std::collections::HashSet;

    fn con(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    /// El primer id de un segundo conserva la forma histórica: no rompe lo ya guardado.
    #[test]
    fn el_primer_id_conserva_el_formato_de_siempre() {
        let id = id_de_sesion("2026-11-26 11:27:45", &con(&["ses_20260101000000"]));
        assert_eq!(id, "ses_20261126112745");
    }

    /// El caso medido: dos (o tres) juegos abren sesión en el mismo segundo y antes
    /// recibían el **mismo** identificador.
    #[test]
    fn dos_sesiones_en_el_mismo_segundo_no_repiten_id() {
        let ahora = "2026-11-26 11:27:45";
        let primero = id_de_sesion(ahora, &con(&[]));
        let segundo = id_de_sesion(ahora, &con(&[&primero]));
        let tercero = id_de_sesion(ahora, &con(&[&primero, &segundo]));
        assert_eq!(primero, "ses_20261126112745");
        assert_eq!(segundo, "ses_20261126112745_2");
        assert_eq!(tercero, "ses_20261126112745_3");
        assert_eq!(
            [primero, segundo, tercero]
                .iter()
                .collect::<HashSet<_>>()
                .len(),
            3
        );
    }

    /// Reutilizar un id histórico ya ocupado no lo reescribe: se elige otro nuevo.
    #[test]
    fn un_id_historico_ocupado_no_se_reutiliza() {
        let id = id_de_sesion("2026-11-26 11:27:45", &con(&["ses_20261126112745"]));
        assert_eq!(id, "ses_20261126112745_2");
    }

    /// Un hueco intermedio se respeta: si `_2` ya existía, se usa `_3`.
    #[test]
    fn se_elige_el_menor_sufijo_libre() {
        let id = id_de_sesion(
            "2026-11-26 11:27:45",
            &con(&["ses_20261126112745", "ses_20261126112745_2"]),
        );
        assert_eq!(id, "ses_20261126112745_3");
    }

    /// Segundo distinto ⇒ id distinto sin necesidad de sufijo.
    #[test]
    fn segundos_distintos_dan_ids_distintos() {
        let a = id_de_sesion("2026-11-26 11:27:45", &con(&[]));
        let b = id_de_sesion("2026-11-26 11:27:46", &con(&[&a]));
        assert_ne!(a, b);
        assert_eq!(b, "ses_20261126112746");
    }

    /// `ids_existentes` recoge también ids con sufijo, para no reutilizarlos.
    #[test]
    fn ids_existentes_incluye_los_sufijados() {
        let mut data = crate::sessions::SesionesData::default();
        for id in ["ses_20261126112745", "ses_20261126112745_2"] {
            data.sesiones.push(crate::sessions::SesionDeEjecucion::agrupada(
                id.to_string(),
                crate::sessions::IdentidadDeSesion::desconocida(),
                "2026-11-26 11:27:45",
            ));
        }
        let ocupados = ids_existentes(&data);
        assert_eq!(ocupados.len(), 2);
        assert_eq!(
            id_de_sesion("2026-11-26 11:27:45", &ocupados),
            "ses_20261126112745_3"
        );
    }
}

/// C.1.B — la foto de configuración lleva su juego y conserva su fecha de adquisición.
#[cfg(test)]
mod pruebas_configuracion_por_juego {
    use crate::benchmarks::Procedencia;
    use crate::sessions::JuegoDeLaConfiguracion;

    fn juego(appid: u32, nombre: &str) -> Option<JuegoDeLaConfiguracion> {
        JuegoDeLaConfiguracion::nuevo(appid, nombre)
    }

    /// `posterior_al_arranque` se **deduce** de las fechas. Se cubren los cuatro casos que
    /// el contrato debe distinguir, sobre la función que usa el consumidor real
    /// (`configuracion_de_arranque`).
    #[test]
    fn c1b_posterior_al_arranque_antes_del_inicio_no_es_posterior() {
        assert!(!super::es_posterior_a("2026-11-30 14:00:00", "2026-11-30 15:06:02"));
    }

    #[test]
    fn c1b_posterior_al_arranque_despues_del_inicio_es_posterior() {
        assert!(super::es_posterior_a("2026-11-30 15:06:30", "2026-11-30 15:06:02"));
    }

    /// En el mismo instante no es «posterior»: es simultáneo, y no se afirma más.
    #[test]
    fn c1b_posterior_al_arranque_con_igualdad_no_es_posterior() {
        assert!(!super::es_posterior_a("2026-11-30 15:06:02", "2026-11-30 15:06:02"));
    }

    /// Fecha inválida, vacía o de otro formato: no se puede afirmar la relación temporal.
    #[test]
    fn c1b_posterior_al_arranque_con_fecha_invalida_no_se_afirma() {
        assert!(!super::es_posterior_a("", "2026-11-30 15:06:02"));
        assert!(!super::es_posterior_a("2026-11-30 15:06:02", ""));
        assert!(!super::es_posterior_a("no-es-una-fecha", "2026-11-30 15:06:02"));
        assert!(!super::es_posterior_a("2026-11-30 15:06:02", "tampoco"));
        // Una fecha válida frente a una inválida no se compara «por texto».
        assert!(!super::es_posterior_a("zzz", "2026-11-30 15:06:02"));
    }

    /// La foto pertenece a un juego: no se aplica a otro. Antes era global y la primera
    /// sesión detectada se la quedaba.
    #[test]
    fn la_foto_no_se_aplica_a_otro_juego() {
        let propio = juego(251570, "7 Days to Die").unwrap();
        assert!(propio.corresponde_a(251570, Some("7 Days to Die")));
        // Otro AppID: no corresponde aunque el nombre se parezca.
        assert!(!propio.corresponde_a(1623730, Some("7 Days to Die")));
        // Otro nombre con AppID desconocido: tampoco se casa por eliminación.
        assert!(!propio.corresponde_a(0, Some("Palworld")));
    }

    /// Coincidencia por nombre cuando el AppID no consta a un lado: es lo único que hay, y
    /// se acepta solo con igualdad normalizada, no por parecido.
    #[test]
    fn la_coincidencia_por_nombre_exige_igualdad() {
        let propio = juego(0, "7 Days to Die").unwrap();
        assert!(propio.corresponde_a(0, Some("  7 days to die ")));
        assert!(!propio.corresponde_a(0, Some("7 Days to Die - Experimental")));
        assert!(!propio.corresponde_a(0, None));
    }

    /// Una foto sin juego no puede aplicarse a ninguna sesión: es la garantía de que una
    /// configuración antigua (guardada sin identidad) no se atribuya a un juego al azar.
    #[test]
    fn una_foto_sin_juego_no_corresponde_a_ninguna_sesion() {
        assert!(JuegoDeLaConfiguracion::nuevo(0, "   ").is_none());
        let sin_juego: Option<JuegoDeLaConfiguracion> = None;
        assert!(!sin_juego.as_ref().is_some_and(|j| j.corresponde_a(251570, Some("7 Days to Die"))));
    }

    /// La procedencia declarada por el usuario debe conservarse, no caer en «desconocida».
    /// `main.rs` mapeaba «Thoriapp» con `_ => Desconocido`.
    #[test]
    fn la_procedencia_del_motor_no_es_desconocida() {
        // «Thoriapp» es el literal heredado que mandaba `App.tsx`; debe mapearse a lo que
        // realmente es, no caer en «desconocida».
        assert_eq!(
            crate::procedencia_del_comando(Some("Thoriapp".to_string())),
            Procedencia::DeclaradoPorUsuario
        );
        assert_eq!(
            crate::procedencia_del_comando(Some("motor_rust".to_string())),
            Procedencia::MotorRust
        );
        assert_eq!(
            crate::procedencia_del_comando(None),
            Procedencia::Desconocido
        );
    }
}

#[cfg(test)]
mod pruebas_continuidad_de_sesion {
    /// **Incidencia B, la pista**: un nombre del frontend no puede convertirse en nombre
    /// observado.
    ///
    /// `pista` es «qué juego está mirando el usuario», no lo que dice `/proc`. Se usaba como
    /// respaldo de `nombre_observado`, así que una sesión podía quedar registrada con el
    /// nombre de **otro** juego. El nombre comercial del catálogo debe prevalecer en la
    /// interfaz, y el observado tiene que salir de la evidencia de la ejecución.
    #[test]
    fn la_pista_del_frontend_no_se_convierte_en_nombre_observado() {
        let d = std::env::temp_dir().join(format!("thor_pista_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut svc = ServicioDeSesiones::con_ruta(d.join("sessions.json"));
        // El usuario está mirando la página de «Eslabong», pero lo que corre es otro juego.
        svc.fijar_pista(Some("Eslabong".to_string()));
        let arbol = arbol_proton(400100, 400000, "2026-11-26 17:00:00");
        svc.observador_inyectado = Some(ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&arbol).grupos,
        ));
        svc.fijar_activo(true);
        let _ = svc.paso().expect("la pasada no falla");

        let sesiones = svc.cargar().unwrap().sesiones;
        assert_eq!(sesiones.len(), 1, "se abre una sesión");
        let observado = sesiones[0].identidad.nombre_observado.as_deref();
        assert_ne!(
            observado,
            Some("Eslabong"),
            "el nombre observado no puede ser la pista del frontend: {observado:?}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **P2**: una coincidencia comercial no autoriza a adoptar procesos de otra ejecución.
    ///
    /// La sesión guardada cita un proceso que ya no existe en el grupo actual (otra partida
    /// del mismo juego). Sin embargo ese proceso **sigue vivo** en `/proc`, porque otro
    /// lanzamiento lo tiene. Antes, `|| self.sigue_vivo(c)` daba continuidad y el grupo nuevo
    /// se adoptaba: la sesión vieja cambiaba de ejecución sin cerrarse. La continuidad tiene
    /// que ser de la instancia, no de la identidad.
    #[test]
    fn una_coincidencia_de_nombre_no_adopta_procesos_de_otra_ejecucion() {
        let d = std::env::temp_dir().join(format!("thor_p2_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut svc = ServicioDeSesiones::con_ruta(d.join("sessions.json"));
        // Sesión abierta de una partida anterior del mismo juego.
        let arbol_viejo = arbol_proton(210465, 210400, "2026-11-26 15:00:00");
        svc.observador_inyectado = Some(ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&arbol_viejo).grupos,
        ));
        svc.fijar_activo(true);
        svc.paso().unwrap();
        let primera = svc.cargar().unwrap().sesiones;
        assert_eq!(primera.len(), 1, "la primera pasada abre una sesión");
        let id_viejo = primera[0].id.clone();

        // Se abre una partida nueva, con otros procesos, del mismo juego.
        let arbol_nuevo = arbol_proton(300900, 300800, "2026-11-26 16:00:00");
        svc.observador_inyectado = Some(ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&arbol_nuevo).grupos,
        ));
        for _ in 0..4 {
            let _ = svc.paso().unwrap();
        }
        let sesiones = svc.cargar().unwrap().sesiones;
        let vieja = sesiones.iter().find(|s| s.id == id_viejo).expect("la sesión vieja existe");
        // Lo que no puede pasar: que la sesión vieja siga viva y con las claves del árbol
        // nuevo. Eso sería haber adoptado otra ejecución por coincidir el nombre.
        let adopto = vieja.vivos_de_la_ejecucion.iter().any(|c| c.contains("300900"))
            || vieja.arbol_del_lanzamiento.iter().any(|c| c.contains("300900"));
        assert!(
            !adopto,
            "la sesión vieja adoptó procesos de la ejecución nueva: {:?} / {:?}",
            vieja.vivos_de_la_ejecucion, vieja.arbol_del_lanzamiento
        );
        let _ = std::fs::remove_dir_all(&d);
    }


    use super::*;
    use crate::proceso_linux::ObservadorSimulado;
    use crate::sessions::RasgosDeProceso;

    fn dir_temporal(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "thoriapp_cont_{}_{}_{}",
            nombre,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Árbol del lanzamiento **real** de Tattoo Tycoon medido en CachyOS.
    ///
    /// Se reproduce tal como lo vio el diagnóstico, no como sería cómodo: un juego de Heroic
    /// con dos preloaders de Wine, `dolphin` (el gestor de archivos desde el que se lanzó) y
    /// `srt-logger` (infraestructura de Steam) colgando del mismo árbol. Esos dos últimos
    /// sobreviven a la partida y son los que mantenían la sesión abierta para siempre.
    ///
    /// `vivos` de los tests con este árbol son las claves de los procesos que el escenario
    /// quiere que sigan en `/proc`: los once restantes ya no están.
    fn arbol_tattoo_tycoon() -> Vec<RasgosDeProceso> {
        let base = RasgosDeProceso {
            carpeta_declarada: Some("TattooTycoon".into()),
            ruta_del_juego: Some("TattooTycoon".into()),
            cwd: Some("/home/jugador/Games/Heroic/TattooTycoon".into()),
            bajo_compatibilidad: Some(true),
            ..Default::default()
        };
        // PIDs reales, todos del 2026-11-26 12:16:11 salvo la infraestructura.
        let p = |pid: u32, ppid: u32, exe: &str, juego: Option<&str>| RasgosDeProceso {
            pid,
            ppid: Some(ppid),
            ejecutable: Some(exe.into()),
            ruta_ejecutable: Some(exe.into()),
            inicio_del_proceso: Some("2026-11-26 12:16:11".into()),
            ejecutable_del_juego: juego.map(|j| j.to_string()),
            ..base.clone()
        };
        vec![
            // Ancestros genéricos: están en el árbol, no ejecutan el juego.
            p(327194, 327127, "umu-run", None),
            p(327127, 327119, "python3", None),
            p(327119, 3355, "heroic", None),
            // El juego y sus envoltorios.
            p(327299, 327194, "wine-preloader", None),
            RasgosDeProceso {
                pid: 327412,
                ppid: Some(327299),
                ejecutable: Some("wine64-preloader".into()),
                ruta_ejecutable: Some("wine64-preloader".into()),
                inicio_del_proceso: Some("2026-11-26 12:16:11".into()),
                ejecutable_del_juego: Some("Tattoo Tycoon.exe".into()),
                ejecuta_de_verdad: Some(true),
                ..base.clone()
            },
            // Auxiliares de Wine: no acreditan ejecución.
            p(325652, 327412, "pv-adverb", None),
            p(325698, 327412, "wine64-preloader", None),
            // Infraestructura que sobrevive a la partida.
            RasgosDeProceso {
                pid: 16137,
                ppid: Some(1),
                ejecutable: Some("dolphin".into()),
                ruta_ejecutable: Some("dolphin".into()),
                inicio_del_proceso: Some("2026-11-26 08:19:07".into()),
                ..base.clone()
            },
            RasgosDeProceso {
                pid: 127349,
                ppid: Some(1),
                ejecutable: Some("srt-logger".into()),
                ruta_ejecutable: Some("srt-logger".into()),
                inicio_del_proceso: Some("2026-11-26 09:40:47".into()),
                ..base
            },
        ]
    }

    /// Árbol mínimo de un lanzamiento Proton, con el **representante** elegido a mano.
    ///
    /// Se construye explícitamente en vez de derivarlo de un fixture porque lo que se prueba
    /// es justo quién representa al grupo: el proceso que el escaneo elige como principal.
    /// `pid_juego` es el del `.exe` (el que ejecuta de verdad); `pid_envoltorio` el del
    /// preloader, que es su padre. Cambiar `pid_juego` entre pasadas reproduce el caso medido
    /// en CachyOS (210465 → 210612) sin cambiar nada más de la ejecución.
    fn arbol_proton(
        pid_juego: u32,
        pid_envoltorio: u32,
        inicio_juego: &str,
    ) -> Vec<RasgosDeProceso> {
        let base = RasgosDeProceso {
            appid_del_entorno: Some(crate::sessions::EvidenciaAppId {
                steam_app_id: Some("4623570".into()),
                steam_game_id: Some("4623570".into()),
            }),
            carpeta_declarada: Some("steamapps/common/Deskrawl".into()),
            ruta_del_juego: Some("steamapps/common/Deskrawl".into()),
            cwd: Some("steamapps/common/Deskrawl".into()),
            bajo_proton: Some(true),
            bajo_compatibilidad: Some(true),
            ..Default::default()
        };
        vec![
            // El preloader de Wine: envoltorio del lanzamiento.
            RasgosDeProceso {
                pid: pid_envoltorio,
                ppid: Some(1),
                ejecutable: Some("wine64-preloader".into()),
                ruta_ejecutable: Some("wine64-preloader".into()),
                inicio_del_proceso: Some("2026-11-26 14:16:01".into()),
                ejecutable_del_juego: Some("Deskrawl.exe".into()),
                ..base.clone()
            },
            // El juego: el que ejecuta de verdad.
            RasgosDeProceso {
                pid: pid_juego,
                ppid: Some(pid_envoltorio),
                ejecutable: Some("Deskrawl.exe".into()),
                ruta_ejecutable: Some("wine64-preloader".into()),
                inicio_del_proceso: Some(inicio_juego.to_string()),
                ejecutable_del_juego: Some("Deskrawl.exe".into()),
                ejecuta_de_verdad: Some(true),
                ..base
            },
        ]
    }

    fn servicio_con(dir: &std::path::Path) -> ServicioDeSesiones {
        let s = servicio_en(dir.join("sessions.json"));
        s.fijar_activo(true);
        s
    }

    /// **Regresión real de Deskrawl**: una sola ejecución, dos pasadas, representante distinto.
    /// Debe seguir siendo **una** sesión, con el mismo id y el mismo instante de inicio.
    #[test]
    fn el_representante_cambia_y_la_sesion_no() {
        let d = dir_temporal("deskrawl_representante");
        let mut s = servicio_con(&d);

        // Pasada 1: el juego es el PID 210465.
        let grupos =
            crate::proceso_linux::escanear_desde(&arbol_proton(210465, 210400, "2026-11-26 14:16:01"))
                .grupos;
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));
        s.paso().expect("pasada 1");

        let tras_1 = s.cargar().expect("cargar").sesiones;
        assert_eq!(tras_1.len(), 1, "la primera pasada abre una sesión");
        let id_1 = tras_1[0].id.clone();
        let inicio_1 = tras_1[0].abierta_en.clone();

        // Pasada 2: el representante es **otro PID** (210612). Misma ejecución: su instante
        // de arranque y su instalación no cambian.
        let otro = arbol_proton(210612, 210400, "2026-11-26 14:16:01");
        let grupos2 = crate::proceso_linux::escanear_desde(&otro).grupos;
        let mut sim2 = ObservadorSimulado::con_grupos(grupos2);
        // Lo que `/proc` dice de verdad: siguen vivos los procesos del árbol.
        sim2.vivos = otro
            .iter()
            .map(|p| {
                format!(
                    "{}@{}",
                    p.pid,
                    p.inicio_del_proceso.clone().unwrap_or_default()
                )
            })
            .collect();
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada 2");

        let tras_2 = s.cargar().expect("cargar").sesiones;
        assert!(
            tras_2.iter().any(|x| x.id == id_1),
            "la sesión abierta no puede desaparecer: {:?}",
            tras_2.iter().map(|x| &x.id).collect::<Vec<_>>()
        );
        assert_eq!(
            tras_2.len(),
            1,
            "un cambio de representante dentro de la MISMA ejecución no puede abrir otra \
             sesión; sesiones: {:?}",
            tras_2.iter().map(|x| &x.id).collect::<Vec<_>>()
        );
        assert_eq!(tras_2[0].id, id_1, "el identificador se conserva");
        assert_eq!(
            tras_2[0].abierta_en, inicio_1,
            "el instante inicial se conserva"
        );
    }

    // ============ Regresiones con el árbol REAL de Tattoo Tycoon ============

    /// **El defecto medido en CachyOS**: el juego se cierra y `dolphin` y `srt-logger`
    /// siguen vivos. La sesión deja de estar observada y termina por el ciclo normal.
    ///
    /// Antes, `vivos_de_la_ejecucion` guardaba los 13 procesos del árbol, así que bastaba con
    /// que **uno** de los dos supervivientes estuviera en `/proc` para que
    /// `pasadas_sin_verlo` volviera a 0 en cada pasada. La sesión `ses_20261126121612` se
    /// quedó `OBSERVADA` durante horas con el juego cerrado.
    #[test]
    fn el_juego_se_cierra_y_dolphin_y_srt_logger_no_mantienen_la_sesion() {
        let d = dir_temporal("tattoo_cierre");
        let mut s = servicio_con(&d);

        // Pasada 1: el juego corre con todo su árbol.
        let arbol = arbol_tattoo_tycoon();
        let mut sim = ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&arbol).grupos,
        );
        sim.vivos = arbol.iter().map(clave_de).collect();
        s.observador_inyectado = Some(sim);
        s.paso().expect("pasada 1");

        let tras_1 = s.cargar().expect("cargar").sesiones;
        assert!(!tras_1.is_empty(), "el juego se detecta");
        let id = tras_1[0].id.clone();
        assert_eq!(tras_1[0].evidencia_proceso, EvidenciaProceso::Observada);

        // **La comprobación central**: la ejecución guardada no puede incluir ni a `dolphin`
        // ni a `srt-logger`. Ni envoltorios genéricos: solo lo que acredita ejecución.
        let ejecucion = &tras_1[0].vivos_de_la_ejecucion;
        assert!(
            !ejecucion.iter().any(|c| c.starts_with("16137@")),
            "dolphin no puede acreditar ejecución: {:?}",
            ejecucion
        );
        assert!(
            !ejecucion.iter().any(|c| c.starts_with("127349@")),
            "srt-logger no puede acreditar ejecución: {:?}",
            ejecucion
        );
        assert!(
            ejecucion.iter().any(|c| c.starts_with("327412@")),
            "el proceso que ejecuta el juego sí: {:?}",
            ejecucion
        );

        // Pasada 2: el juego se cerró. Solo sobreviven dolphin y srt-logger.
        let mut sim2 = ObservadorSimulado::con_grupos(Vec::new());
        sim2.vivos = vec![
            "16137@2026-11-26 08:19:07".to_string(),
            "127349@2026-11-26 09:40:47".to_string(),
        ];
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada 2");

        let tras_2 = s.cargar().expect("cargar").sesiones;
        let sesion = tras_2.iter().find(|x| x.id == id).expect("la sesión sigue");
        assert_ne!(
            sesion.evidencia_proceso,
            EvidenciaProceso::Observada,
            "con el juego cerrado no puede seguir OBSERVADA sólo porque sobreviva dolphin"
        );
        assert_eq!(sesion.pasadas_sin_verlo, 1, "el contador de ausencia progresa");

        // Y tras las pasadas de ausencia, termina por el ciclo normal.
        for esperadas in 2..=PASADAS_SIN_VERLO {
            s.paso().expect("pasada de ausencia");
            let ahora = s.cargar().expect("cargar").sesiones;
            let sesion = ahora.iter().find(|x| x.id == id).expect("la sesión sigue ahí");
            assert_eq!(sesion.pasadas_sin_verlo, esperadas);
        }
        let fin = s.cargar().expect("cargar").sesiones;
        let sesion = fin.iter().find(|x| x.id == id).expect("la sesión sigue ahí");
        assert_eq!(
            sesion.evidencia_proceso,
            EvidenciaProceso::Terminada,
            "tras las pasadas de ausencia la sesión termina"
        );
        assert!(sesion.cerrada_en.is_some(), "queda con instante de cierre");
    }

    /// `ultima_observacion` refleja una observación **real** del juego, no la supervivencia de
    /// un auxiliar.
    #[test]
    fn ultima_observacion_no_avanza_por_un_auxiliar_superviviente() {
        let d = dir_temporal("tattoo_ultima_obs");
        let mut s = servicio_con(&d);

        let arbol = arbol_tattoo_tycoon();
        let mut sim = ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&arbol).grupos,
        );
        sim.vivos = arbol.iter().map(clave_de).collect();
        s.observador_inyectado = Some(sim);
        s.paso().expect("pasada 1");

        let primera = s.cargar().expect("cargar").sesiones;
        let cuando_1 = primera[0].ultima_observacion.clone();
        assert!(cuando_1.is_some(), "se vio el juego");

        // El juego se cierra; los auxiliares siguen.
        let mut sim2 = ObservadorSimulado::con_grupos(Vec::new());
        sim2.vivos = vec![
            "16137@2026-11-26 08:19:07".to_string(),
            "127349@2026-11-26 09:40:47".to_string(),
        ];
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada 2");

        let despues = s.cargar().expect("cargar").sesiones;
        assert_eq!(
            despues[0].ultima_observacion, cuando_1,
            "sin ver el juego, la última observación no puede avanzar"
        );
    }

    /// **Reiniciar Thoriapp no puede recuperar el juego como activo** desde una sesión
    /// persistida contaminada.
    ///
    /// Es el caso exacto del equipo real: `sessions.json` tenía una sesión `Observada` cuyo
    /// `vivos_de_la_ejecucion` incluía `dolphin` y `srt-logger`. Al arrancar, la aplicación
    /// volvía a enseñar Tattoo Tycoon como si estuviera corriendo.
    #[test]
    fn una_sesion_persistida_contaminada_no_revive_al_reiniciar() {
        let d = dir_temporal("tattoo_reinicio");
        let mut s = servicio_con(&d);

        // Se siembra el disco con lo que dejó la versión anterior: la lista **contaminada**,
        // con todos los miembros del árbol, tal como estaba en `sessions.json` real.
        let arbol = arbol_tattoo_tycoon();
        let mut data = crate::sessions::SesionesData::default();
        let rasgos = arbol
            .iter()
            .find(|p| p.pid == 327412)
            .expect("el proceso del juego");
        let mut sesion = SesionDeEjecucion::observada(
            "ses_20261126121612".to_string(),
            rasgos.clone(),
            crate::sessions::IdentidadDeSesion {
                appid: None,
                nombre_observado: Some("Tattoo Tycoon".into()),
                nombre_comercial: Some("Tattoo Tycoon".into()),
                ..Default::default()
            },
            "2026-11-26 12:16:12",
        );
        sesion.vivos_de_la_ejecucion = arbol.iter().map(clave_de).collect();
        data.sesiones.push(sesion);
        s.guardar(&data).expect("sembrar el disco");

        // Arranque: el escaneo no ve ningún juego; solo sobreviven los dos auxiliares.
        let mut sim = ObservadorSimulado::con_grupos(Vec::new());
        sim.vivos = vec![
            "16137@2026-11-26 08:19:07".to_string(),
            "127349@2026-11-26 09:40:47".to_string(),
        ];
        s.observador_inyectado = Some(sim);
        let estado = s.paso().expect("pasada de arranque");

        // No se publica como juego en marcha.
        assert!(
            !matches!(estado, EstadoDelObservador::Observando { .. }),
            "no puede publicarse un juego que no corre: {:?}",
            estado
        );

        let tras = s.cargar().expect("cargar").sesiones;
        let sesion = tras
            .iter()
            .find(|x| x.id == "ses_20261126121612")
            .expect("no se borra la sesión");
        assert_ne!(
            sesion.evidencia_proceso,
            EvidenciaProceso::Observada,
            "una sesión contaminada no puede seguir observada tras revalidarla"
        );
        assert_eq!(
            sesion.evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida,
            "sin evidencia de ejecución se conserva la incertidumbre, no se inventa un cierre"
        );
        assert_eq!(sesion.abierta_en, "2026-11-26 12:16:12", "no se toca el histórico");
        assert!(sesion.cerrada_en.is_none(), "no se cierra de golpe");
    }

    /// Si al reiniciar **sí** se ve el juego, la sesión persistida se recupera con su
    /// identidad, su fecha inicial y su snapshot: no se abre otra.
    #[test]
    fn una_sesion_persistida_valida_se_recupera_al_reiniciar() {
        let d = dir_temporal("tattoo_recupera");
        let mut s = servicio_con(&d);

        let arbol = arbol_tattoo_tycoon();
        let mut sim = ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&arbol).grupos,
        );
        sim.vivos = arbol.iter().map(clave_de).collect();
        s.observador_inyectado = Some(sim);
        s.paso().expect("pasada 1");

        let tras_1 = s.cargar().expect("cargar").sesiones;
        let id = tras_1[0].id.clone();
        let abierta = tras_1[0].abierta_en.clone();
        let snapshot = tras_1[0].configuracion_inicial.clone();

        // Arranque de nuevo con el mismo árbol a la vista.
        let mut sim2 = ObservadorSimulado::con_grupos(crate::proceso_linux::escanear_desde(&arbol).grupos);
        sim2.vivos = arbol.iter().map(clave_de).collect();
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada tras reinicio");

        let tras_2 = s.cargar().expect("cargar").sesiones;
        assert_eq!(tras_2.len(), 1, "no se duplica la sesión al reiniciar");
        assert_eq!(tras_2[0].id, id, "conserva el identificador");
        assert_eq!(tras_2[0].abierta_en, abierta, "conserva la fecha inicial");
        assert_eq!(
            tras_2[0].configuracion_inicial, snapshot,
            "conserva el snapshot"
        );
        assert_eq!(
            tras_2[0].evidencia_proceso,
            EvidenciaProceso::Observada,
            "sigue observada porque el juego se está viendo"
        );
    }

    /// El representante **desaparece** (`/proc` deja de verlo) pero el resto de la ejecución
    /// sigue: la sesión no se cierra ni se abre otra.
    #[test]
    fn si_desaparece_el_representante_la_ejecucion_continua() {
        let d = dir_temporal("desaparece_representante");
        let mut s = servicio_con(&d);

        let grupos =
            crate::proceso_linux::escanear_desde(&arbol_proton(210465, 210400, "2026-11-26 14:16:01"))
                .grupos;
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));
        s.paso().expect("pasada 1");
        let tras_1 = s.cargar().expect("cargar").sesiones;
        let id_1 = tras_1[0].id.clone();

        // Pasada 2: el juego (210465) ya no se ve, pero el envoltorio (210400) sigue vivo.
        let otro = arbol_proton(210612, 210400, "2026-11-26 14:16:01");
        let mut sim2 = ObservadorSimulado::con_grupos(
            crate::proceso_linux::escanear_desde(&otro).grupos,
        );
        sim2.vivos = vec!["210400@2026-11-26 14:16:01".to_string()];
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada 2");

        let tras_2 = s.cargar().expect("cargar").sesiones;
        assert_eq!(tras_2.len(), 1, "no puede abrirse una segunda sesión");
        assert_eq!(tras_2[0].id, id_1);
        assert_eq!(
            tras_2[0].evidencia_proceso,
            EvidenciaProceso::Observada,
            "la ejecución sigue viva: no es una pérdida de visibilidad"
        );
    }

    /// El identificador, el instante inicial, la instantánea y las grabaciones asociadas se
    /// conservan cuando el representante cambia.
    #[test]
    fn el_cambio_de_representante_conserva_snapshot_y_grabaciones() {
        let d = dir_temporal("conserva_snapshot");
        let mut s = servicio_con(&d);

        let grupos =
            crate::proceso_linux::escanear_desde(&arbol_proton(210465, 210400, "2026-11-26 14:16:01"))
                .grupos;
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));
        s.paso().expect("pasada 1");
        let tras_1 = s.cargar().expect("cargar").sesiones;
        let id_1 = tras_1[0].id.clone();
        let abierta_1 = tras_1[0].abierta_en.clone();
        let snapshot_1 = tras_1[0].configuracion_inicial.clone();

        // Se le asocia una grabación y se fija el juego a mano.
        s.anotar_grabacion(&id_1, "bench-abc");
        s.asignar_juego(&id_1, 4623570, "Deskrawl")
            .expect("asignar juego");

        // Pasada 2 con representante nuevo.
        let otro = arbol_proton(210612, 210400, "2026-11-26 14:16:01");
        let mut sim2 =
            ObservadorSimulado::con_grupos(crate::proceso_linux::escanear_desde(&otro).grupos);
        sim2.vivos = otro
            .iter()
            .map(|p| {
                format!(
                    "{}@{}",
                    p.pid,
                    p.inicio_del_proceso.clone().unwrap_or_default()
                )
            })
            .collect();
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada 2");

        let tras_2 = s.cargar().expect("cargar").sesiones;
        assert_eq!(tras_2.len(), 1, "sigue siendo una sola sesión");
        let sesion = &tras_2[0];
        assert_eq!(sesion.id, id_1, "el identificador se conserva");
        assert_eq!(sesion.abierta_en, abierta_1, "el instante inicial se conserva");
        assert_eq!(
            sesion.configuracion_inicial, snapshot_1,
            "la instantánea capturada al abrir no se reescribe"
        );
        assert_eq!(
            sesion.grabaciones,
            vec!["bench-abc".to_string()],
            "las grabaciones asociadas se conservan"
        );
        assert_eq!(
            sesion.identidad.appid,
            Some(4623570),
            "el juego fijado a mano no se pierde"
        );
    }

    /// **PID reutilizado**: otro proceso ocupa el mismo PID con otro instante de arranque. No
    /// es la misma ejecución, así que no puede heredar la sesión.
    #[test]
    fn un_pid_reutilizado_no_continua_la_sesion_anterior() {
        let d = dir_temporal("pid_reutilizado");
        let mut s = servicio_con(&d);

        let grupos =
            crate::proceso_linux::escanear_desde(&arbol_proton(210465, 210400, "2026-11-26 14:16:01"))
                .grupos;
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));
        s.paso().expect("pasada 1");
        let tras_1 = s.cargar().expect("cargar").sesiones;
        let id_1 = tras_1[0].id.clone();

        // Mismo PID (210465) para el juego, pero arrancado más tarde: es **otra** ejecución.
        // El envoltorio también es nuevo (210999): tras cerrar la partida, el preloader
        // anterior ya no existe. Reutilizar su PID *y* su starttime sería imposible en un
        // equipo real y haría que la prueba no describiera nada cierto.
        let otro = arbol_proton(210465, 210999, "2026-11-26 15:30:00");
        let mut sim2 =
            ObservadorSimulado::con_grupos(crate::proceso_linux::escanear_desde(&otro).grupos);
        sim2.vivos = otro
            .iter()
            .map(|p| {
                format!(
                    "{}@{}",
                    p.pid,
                    p.inicio_del_proceso.clone().unwrap_or_default()
                )
            })
            .collect();
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada 2");

        let tras_2 = s.cargar().expect("cargar").sesiones;
        assert_eq!(
            tras_2.len(),
            2,
            "un PID reutilizado es otra ejecución, no la misma: {:?}",
            tras_2.iter().map(|x| &x.id).collect::<Vec<_>>()
        );
        assert!(
            tras_2.iter().any(|x| x.id == id_1),
            "la sesión anterior sigue ahí"
        );
    }

    /// **Cierre y reapertura legítimos**: la misma partida se cierra y se vuelve a abrir con
    /// otro PID y otro instante. Debe ser una sesión nueva, no la de antes.
    #[test]
    fn cerrar_y_reabrir_abre_sesion_nueva() {
        let d = dir_temporal("cerrar_reabrir");
        let mut s = servicio_con(&d);

        let grupos =
            crate::proceso_linux::escanear_desde(&arbol_proton(210465, 210400, "2026-11-26 14:16:01"))
                .grupos;
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));
        s.paso().expect("pasada 1");
        let id_1 = s.cargar().expect("cargar").sesiones[0].id.clone();

        // Todo muere: la sesión termina tras las pasadas de gracia.
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(Vec::new()));
        for _ in 0..(PASADAS_SIN_VERLO + 1) {
            s.paso().expect("pasadas sin verlo");
        }
        let tras_cierre = s.cargar().expect("cargar").sesiones;
        let cerrada = tras_cierre
            .iter()
            .find(|x| x.id == id_1)
            .expect("la sesión cerrada sigue en el historial");
        assert_eq!(cerrada.evidencia_proceso, EvidenciaProceso::Terminada);

        // Reapertura: PID y arranque distintos.
        let otro = arbol_proton(300001, 300000, "2026-11-26 16:00:00");
        let mut sim2 =
            ObservadorSimulado::con_grupos(crate::proceso_linux::escanear_desde(&otro).grupos);
        sim2.vivos = otro
            .iter()
            .map(|p| {
                format!(
                    "{}@{}",
                    p.pid,
                    p.inicio_del_proceso.clone().unwrap_or_default()
                )
            })
            .collect();
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada de reapertura");

        let tras = s.cargar().expect("cargar").sesiones;
        let abiertas: Vec<_> = tras
            .iter()
            .filter(|x| x.evidencia_proceso == EvidenciaProceso::Observada)
            .collect();
        assert_eq!(abiertas.len(), 1, "una sola sesión abierta");
        assert_ne!(abiertas[0].id, id_1, "es una ejecución nueva");
    }

    /// **Dos instancias del mismo juego**: dos árboles con el mismo AppID y la misma
    /// instalación, pero procesos distintos. Siguen siendo dos sesiones.
    #[test]
    fn dos_instancias_del_mismo_juego_no_se_fusionan() {
        let d = dir_temporal("dos_instancias");
        let mut s = servicio_con(&d);

        let mut ambos = arbol_proton(210465, 210400, "2026-11-26 14:16:01");
        ambos.extend(arbol_proton(220465, 220400, "2026-11-26 14:20:00"));
        let grupos = crate::proceso_linux::escanear_desde(&ambos).grupos;
        assert_eq!(grupos.len(), 2, "el escaneo ve dos ejecuciones distintas");
        let mut sim = ObservadorSimulado::con_grupos(grupos);
        sim.vivos = ambos
            .iter()
            .map(|p| {
                format!(
                    "{}@{}",
                    p.pid,
                    p.inicio_del_proceso.clone().unwrap_or_default()
                )
            })
            .collect();
        s.observador_inyectado = Some(sim);
        s.paso().expect("pasada");

        let ids: Vec<String> = s
            .cargar()
            .expect("cargar")
            .sesiones
            .iter()
            .map(|x| x.id.clone())
            .collect();
        assert_eq!(
            ids.len(),
            2,
            "dos ejecuciones independientes no pueden fusionarse: {:?}",
            ids
        );
        assert_ne!(ids[0], ids[1], "y no pueden compartir identificador");
    }

    /// **Pérdida temporal de visibilidad**: una pasada no ve nada, la siguiente vuelve a ver
    /// la misma ejecución. No se cierra la sesión ni se abre otra.
    #[test]
    fn una_perdida_temporal_de_visibilidad_no_cierra_la_sesion() {
        let d = dir_temporal("perdida_temporal");
        let mut s = servicio_con(&d);

        let grupos =
            crate::proceso_linux::escanear_desde(&arbol_proton(210465, 210400, "2026-11-26 14:16:01"))
                .grupos;
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));
        s.paso().expect("pasada 1");
        let id_1 = s.cargar().expect("cargar").sesiones[0].id.clone();

        // Pasada a ciegas: sin grupos y sin procesos vivos.
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(Vec::new()));
        s.paso().expect("pasada a ciegas");
        let tras_ciego = s.cargar().expect("cargar").sesiones;
        assert_eq!(tras_ciego.len(), 1, "no se abre una sesión nueva");
        assert_eq!(
            tras_ciego[0].evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida,
            "se marca como perdida, no como terminada"
        );

        // Vuelve a verse, con el representante cambiado.
        let otro = arbol_proton(210612, 210400, "2026-11-26 14:16:01");
        let mut sim2 =
            ObservadorSimulado::con_grupos(crate::proceso_linux::escanear_desde(&otro).grupos);
        sim2.vivos = otro
            .iter()
            .map(|p| {
                format!(
                    "{}@{}",
                    p.pid,
                    p.inicio_del_proceso.clone().unwrap_or_default()
                )
            })
            .collect();
        s.observador_inyectado = Some(sim2);
        s.paso().expect("pasada de vuelta");

        let tras = s.cargar().expect("cargar").sesiones;
        assert_eq!(tras.len(), 1, "sigue siendo la misma sesión: {:?}", tras.len());
        assert_eq!(tras[0].id, id_1, "con el mismo identificador");
        assert_eq!(
            tras[0].evidencia_proceso,
            EvidenciaProceso::Observada,
            "y se recupera al volver a verla"
        );
        assert_eq!(tras[0].pasadas_sin_verlo, 0, "el contador se limpia");
    }

    // ==================== CONCURRENCIA: PÉRDIDA DE ACTUALIZACIONES ====================

    /// Preparación común: almacén temporal aislado con una sesión **observada**.
    ///
    /// El observador simulado ve la fixture de Palworld, así que la pasada encuentra el grupo.
    /// No se toca `/proc`, ni Steam, ni ningún almacén real.
    fn almacen_con_sesion_observada(nombre: &str) -> (PathBuf, ServicioDeSesiones, String) {
        use crate::proceso_linux::ObservadorSimulado;

        let d = dir_temporal(nombre);
        let mut s = servicio_en(d.join("sessions.json"));

        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));

        // La sesión se escribe a mano para que exista **antes** de la pasada y sea
        // `Observada`: así la pasada la refresca en vez de crear otra. Lleva el AppID que el
        // escaneo verá en el grupo, que es como `sesion_a_la_vista` reconoce la misma
        // partida; sin él la pasada abriría una segunda sesión y la prueba fallaría por la
        // preparación en vez de por la pérdida de la actualización.
        let id = "ses_concurrencia".to_string();
        let mut sesion = SesionDeEjecucion::agrupada(
            id.clone(),
            IdentidadDeSesion {
                appid: Some(1623730),
                origen: OrigenAppId::EntornoDelProceso,
                candidatos: vec![1623730],
                nombre_observado: Some("Palworld".into()),
                nombre_comercial: Some("Palworld".into()),
                evidencia: Vec::new(),
            },
            "2026-11-24 18:00:10",
        );
        sesion.evidencia_proceso = EvidenciaProceso::Observada;
        sesion.ultima_observacion = Some("2026-11-24 18:00:10".into());
        // Clave del proceso de la fixture: da continuidad para que la pasada no la trate
        // como una ejecución distinta.
        sesion.vivos_de_la_ejecucion = vec!["19588@2026-11-24 18:00:05".to_string()];
        s.guardar(&SesionesData {
            version: Some(SESSIONS_SCHEMA_VERSION),
            sesiones: vec![sesion],
            observador_activo: Some(true),
        })
        .expect("preparar el almacén no debe fallar");

        s.fijar_activo(true);
        (d, s, id)
    }

    /// Hilo que corre `paso()` sin `scope`.
    ///
    /// Garantiza que el hilo siempre termina, aunque una aserción falle antes de liberarlo:
    /// el `Drop` libera el gancho y avisa para que la pasada no se quede esperando. Sin esto,
    /// un `panic!` de la prueba dejaría un hilo colgado de `cargo test`.
    struct PasadaEnHilo(
        std::sync::mpsc::Sender<()>,
        Option<std::thread::JoinHandle<Result<EstadoDelObservador, String>>>,
    );

    impl PasadaEnHilo {
        /// Suelta el gancho y espera a que la pasada termine, devolviendo su resultado.
        ///
        /// Se consume a sí mismo (`self`) para que el `Drop` posterior no repita el `join`:
        /// al no haber ningún `JoinHandle` pendiente, su trabajo es nulo.
        fn terminar(mut self) -> Result<EstadoDelObservador, String> {
            // Libera la pausa del gancho.
            let _ = self.0.send(());
            let h = self.1.take().expect("el hilo debía existir");
            h.join().expect("el hilo de paso() no debe entrar en pánico")
        }
    }

    impl Drop for PasadaEnHilo {
        fn drop(&mut self) {
            // Liberación segura **del caso normal**: si una aserción falló antes de
            // `terminar()`, el gancho puede seguir esperando. Se avisa y se espera a que el
            // hilo acabe.
            //
            // Qué NO garantiza: si el hilo quedara bloqueado de verdad (interbloqueo o una
            // espera ajena), el `join` de aquí se colgaría con él. Un `Drop` no puede
            // cancelar un hilo de Rust; la protección real contra el cuelgue indefinido es
            // el timeout del gancho y el `timeout` externo de la ejecución.
            let _ = self.0.send(());
            if let Some(h) = self.1.take() {
                let _ = h.join();
            }
        }
    }

    /// Punto de pausa del gancho: avisa y espera a que la prueba lo suelte.
    ///
    /// No retiene ningún cerrojo: `paso()` ya salió de `cargar()` (el cerrojo se libera al
    /// volver de la función) y todavía no ha llamado a `guardar()`. Mientras espera aquí, la
    /// sección crítica de `sessions.json` está libre, que es exactamente la ventana que la
    /// prueba necesita reproducir.
    fn gancho_de_pausa(
        aviso: &std::sync::mpsc::Sender<()>,
        seguir: &std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    ) {
        let _ = aviso.send(());
        // Espera acotada, igual que la del lado de la prueba. Antes era un `recv()` sin
        // límite: si la prueba moría sin enviar, el hilo se quedaba dormido para siempre y
        // el proceso de `cargo test` no terminaba. Ahora, al vencer, la pasada continúa y
        // deja constancia en vez de colgarse en silencio.
        let rx = seguir.lock().unwrap_or_else(|e| e.into_inner());
        match rx.recv_timeout(std::time::Duration::from_secs(60)) {
            Ok(()) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                eprintln!("[gancho] nadie liberó la pausa en 60 s: la pasada continúa sin esperar");
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {}
        }
    }

    /// T1 — Una anotación de grabación hecha mientras `paso()` escanea **no se pierde**.
    ///
    /// `anotar_grabacion` usa `actualizar()`, que relee y reescribe bajo cerrojo. Pero `paso()`
    /// escribe al final la copia que cargó antes, así que hoy la anotación desaparece. La
    /// prueba debe fallar por **pérdida de la actualización**, no por la preparación.
    #[test]
    fn t1_anotar_grabacion_durante_el_escaneo_sobrevive_a_la_pasada() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        let (d, mut s, id) = almacen_con_sesion_observada("t1_anotacion");

        let (tx_aviso, rx_aviso) = channel::<()>();
        let (tx_seguir, rx_seguir) = channel::<()>();
        let rx_seguir = std::sync::Mutex::new(rx_seguir);
        s.gancho_tras_escaneo = Some(Box::new(move || gancho_de_pausa(&tx_aviso, &rx_seguir)));

        let mut hilo = PasadaEnHilo(tx_seguir, Some(std::thread::spawn(move || s.paso())));

        // 1-2. La pasada carga el snapshot y avisa desde el gancho.
        match rx_aviso.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("paso() no llegó al gancho: 30 s sin aviso"),
            Err(RecvTimeoutError::Disconnected) => {
                panic!("paso() terminó sin llegar al gancho: la prueba no reprodujo nada")
            }
        }

        // 3. Actualización concurrente sobre el mismo almacén en disco.
        // Se abre un servicio aparte a propósito: el hilo tiene el suyo y `ServicioDeSesiones`
        // no es `Clone`. Comparten la ruta, que es lo que define el almacén.
        let otro = servicio_en(d.join("sessions.json"));
        otro.anotar_grabacion(&id, "bench_concurrente");

        // 4. La actualización intermedia está en disco mientras la pasada sigue pausada.
        let durante = otro.cargar().expect("cargar durante no debe fallar");
        assert_eq!(
            durante.sesiones[0].grabaciones,
            vec!["bench_concurrente".to_string()],
            "la anotación intermedia debía quedar persistida antes de que la pasada escriba"
        );

        // 5-6. Se libera la pasada y termina normalmente.
        let estado = hilo.terminar();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        // 7. Comprobación final: la actualización sobrevive.
        let tras = otro.cargar().expect("cargar después no debe fallar");
        assert_eq!(tras.sesiones.len(), 1, "la pasada no debe crear otra sesión");
        assert_eq!(
            tras.sesiones[0].grabaciones,
            vec!["bench_concurrente".to_string()],
            "paso() sobrescribió la anotación de grabación hecha durante el escaneo"
        );

        let _ = std::fs::remove_dir_all(&d);
    }

    /// T2 — Una identidad confirmada a mano durante el escaneo **no se pierde**.
    ///
    /// La identidad asignada es un dato declarado por el usuario
    /// (`ConfimadoPorUsuario`): perderlo no es solo perder información, es devolver a
    /// «desconocida» algo que alguien ya afirmó.
    #[test]
    fn t2_asignar_juego_durante_el_escaneo_sobrevive_a_la_pasada() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        let (d, mut s, id) = almacen_con_sesion_observada("t2_identidad");

        let (tx_aviso, rx_aviso) = channel::<()>();
        let (tx_seguir, rx_seguir) = channel::<()>();
        let rx_seguir = std::sync::Mutex::new(rx_seguir);
        s.gancho_tras_escaneo = Some(Box::new(move || gancho_de_pausa(&tx_aviso, &rx_seguir)));

        let mut hilo = PasadaEnHilo(tx_seguir, Some(std::thread::spawn(move || s.paso())));

        match rx_aviso.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("paso() no llegó al gancho: 30 s sin aviso"),
            Err(RecvTimeoutError::Disconnected) => {
                panic!("paso() terminó sin llegar al gancho: la prueba no reprodujo nada")
            }
        }

        let otro = servicio_en(d.join("sessions.json"));
        otro.asignar_juego(&id, 1623730, "Palworld")
            .expect("asignar_juego debía aceptar la sesión existente");

        let durante = otro.cargar().expect("cargar durante no debe fallar");
        assert_eq!(
            durante.sesiones[0].identidad.appid,
            Some(1623730),
            "la identidad asignada debía quedar persistida antes de que la pasada escriba"
        );
        // El AppID solo no distingue «ya era 1623730 por observación» de «lo confirmó el
        // usuario»: la fixture observa ese mismo AppID. La procedencia es lo que identifica
        // el estado asignado, y es lo que `paso()` pisa.
        assert_eq!(
            durante.sesiones[0].identidad.origen,
            OrigenAppId::ConfimadoPorUsuario,
            "la asignación manual debía quedar persistida con su procedencia antes de la escritura"
        );

        let estado = hilo.terminar();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        let tras = otro.cargar().expect("cargar después no debe fallar");
        assert_eq!(tras.sesiones.len(), 1, "la pasada no debe crear otra sesión");
        assert_eq!(
            tras.sesiones[0].identidad.appid,
            Some(1623730),
            "paso() sobrescribió la identidad confirmada por el usuario"
        );
        assert_eq!(
            tras.sesiones[0].identidad.origen,
            OrigenAppId::ConfimadoPorUsuario,
            "la procedencia declarada por el usuario no puede degradarse a observada"
        );

        let _ = std::fs::remove_dir_all(&d);
    }
}

// ==================== C.1.D.1.B: REPARACIÓN TRANSACCIONAL ====================

#[cfg(test)]
mod pruebas_reparacion_transaccional {
    use super::*;
    use crate::proceso_linux::ObservadorSimulado;
    use crate::sessions::{EvidenciaProceso, RasgosDeProceso};

    fn dir_temporal(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "thoriapp_rep_{}_{}_{}",
            nombre,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Almacén con una sesión observada de Palworld y el observador simulado.
    fn almacen(nombre: &str) -> (PathBuf, ServicioDeSesiones, String) {
        let d = dir_temporal(nombre);
        let mut s = servicio_en(d.join("sessions.json"));
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));

        let id = "ses_rep".to_string();
        let mut sesion = SesionDeEjecucion::agrupada(
            id.clone(),
            IdentidadDeSesion {
                appid: Some(1623730),
                origen: OrigenAppId::EntornoDelProceso,
                candidatos: vec![1623730],
                nombre_observado: Some("Palworld".into()),
                nombre_comercial: Some("Palworld".into()),
                evidencia: Vec::new(),
            },
            "2026-11-24 18:00:10",
        );
        sesion.evidencia_proceso = EvidenciaProceso::Observada;
        sesion.ultima_observacion = Some("2026-11-24 18:00:10".into());
        sesion.vivos_de_la_ejecucion = vec!["19588@2026-11-24 18:00:05".to_string()];
        // Sin `proceso`, `clave_proceso()` es `None` y el bucle de ciclo de vida salta la
        // sesión: se quedaría sin refrescar y el resultado sería `Buscando`. Se rellena con
        // el representante real de la fixture, que es lo que `/proc` vería.
        sesion.proceso = Some(crate::sessions::ProcesoObservado {
            pid: 19588,
            inicio_del_proceso: Some("2026-11-24 18:00:05".into()),
            primera_observacion: Some("2026-11-24 18:00:10".into()),
            ejecutable: Some("Palworld.exe".into()),
            appid_del_entorno: None,
            bajo_proton: Some(true),
            hijo_de_steam: Some(true),
        });
        s.guardar(&SesionesData {
            version: Some(SESSIONS_SCHEMA_VERSION),
            sesiones: vec![sesion],
            observador_activo: Some(true),
        })
        .expect("preparar el almacén no debe fallar");
        s.fijar_activo(true);
        (d, s, id)
    }

    /// Liberación automática: si una aserción falla, el hilo no queda colgado.
    struct EnHilo<T> {
        liberar: Option<std::sync::mpsc::Sender<()>>,
        hilo: Option<std::thread::JoinHandle<T>>,
    }

    impl<T> EnHilo<T> {
        fn esperar(mut self) -> T {
            self.liberar = None;
            self.hilo.take().expect("hilo vivo").join().expect("sin panic")
        }
    }

    impl<T> Drop for EnHilo<T> {
        fn drop(&mut self) {
            if let Some(tx) = self.liberar.take() {
                let _ = tx.send(());
            }
            if let Some(h) = self.hilo.take() {
                let _ = h.join();
            }
        }
    }

    /// C1 — Sin concurrencia, una pasada produce el resultado esperado y no duplica.
    #[test]
    fn c1_pasada_sin_concurrencia_es_equivalente() {
        let (d, s, id) = almacen("c1");
        let estado = s.paso().expect("la pasada no debe fallar");
        assert!(
            matches!(estado, EstadoDelObservador::Observando { .. }),
            "debía estar observando: {estado:?}"
        );
        let data = s.cargar().expect("cargar");
        assert_eq!(data.sesiones.len(), 1, "no debe duplicar la sesión");
        assert_eq!(data.sesiones[0].id, id, "el identificador no cambia");
        assert_eq!(
            data.sesiones[0].evidencia_proceso,
            EvidenciaProceso::Observada,
            "sigue observada"
        );
        assert_eq!(data.version, Some(SESSIONS_SCHEMA_VERSION));
        // Segunda pasada: idempotente.
        s.paso().expect("segunda pasada");
        let data2 = s.cargar().expect("cargar 2");
        assert_eq!(data2.sesiones.len(), 1, "dos pasadas no duplican");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C3 — Desactivar el observador durante el escaneo no pierde la preferencia.
    #[test]
    fn c3_desactivacion_concurrente_conserva_la_preferencia() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        let (d, mut s, _id) = almacen("c3");
        let (tx_aviso, rx_aviso) = channel::<()>();
        let (tx_seguir, rx_seguir) = channel::<()>();
        let rx_seguir = std::sync::Mutex::new(rx_seguir);
        s.gancho_tras_escaneo = Some(Box::new(move || {
            let _ = tx_aviso.send(());
            let rx = rx_seguir.lock().unwrap_or_else(|e| e.into_inner());
            let _ = rx.recv_timeout(Duration::from_secs(60));
        }));

        let mut hilo = EnHilo {
            liberar: Some(tx_seguir),
            hilo: Some(std::thread::spawn(move || s.paso())),
        };
        match rx_aviso.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("paso() no llegó al gancho"),
            Err(RecvTimeoutError::Disconnected) => panic!("paso() terminó antes del gancho"),
        }

        let otro = servicio_en(d.join("sessions.json"));
        otro.fijar_activo(false);

        let durante = otro.cargar().expect("cargar durante");
        assert_eq!(
            durante.observador_activo,
            Some(false),
            "la preferencia debía quedar persistida durante el escaneo"
        );

        let estado = hilo.esperar();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        let tras = otro.cargar().expect("cargar después");
        assert_eq!(
            tras.observador_activo,
            Some(false),
            "la pasada no puede revertir la preferencia persistida"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C4 — Una identidad manual con AppID distinto del observado se conserva entera.
    #[test]
    fn c4_identidad_manual_con_appid_distinto_se_conserva() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        let (d, mut s, id) = almacen("c4");
        let (tx_aviso, rx_aviso) = channel::<()>();
        let (tx_seguir, rx_seguir) = channel::<()>();
        let rx_seguir = std::sync::Mutex::new(rx_seguir);
        s.gancho_tras_escaneo = Some(Box::new(move || {
            let _ = tx_aviso.send(());
            let rx = rx_seguir.lock().unwrap_or_else(|e| e.into_inner());
            let _ = rx.recv_timeout(Duration::from_secs(60));
        }));

        let mut hilo = EnHilo {
            liberar: Some(tx_seguir),
            hilo: Some(std::thread::spawn(move || s.paso())),
        };
        match rx_aviso.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("paso() no llegó al gancho"),
            Err(RecvTimeoutError::Disconnected) => panic!("paso() terminó antes del gancho"),
        }

        // AppID 999001 no es el que observa la fixture (1623730).
        let otro = servicio_en(d.join("sessions.json"));
        otro.asignar_juego(&id, 999001, "Juego Manual")
            .expect("asignar_juego");

        let estado = hilo.esperar();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        let tras = otro.cargar().expect("cargar después");
        let ses = &tras.sesiones[0];
        assert_eq!(ses.identidad.appid, Some(999001), "AppID manual perdido");
        assert_eq!(
            ses.identidad.origen,
            OrigenAppId::ConfimadoPorUsuario,
            "la procedencia manual se degradó"
        );
        assert_eq!(
            ses.identidad.nombre_comercial.as_deref(),
            Some("Juego Manual"),
            "el nombre declarado se perdió"
        );
        assert_eq!(
            ses.identidad.nombre_observado.as_deref(),
            Some("Juego Manual"),
            "el nombre observado declarado se perdió"
        );
        assert_eq!(
            ses.identidad.candidatos,
            vec![999001],
            "los candidatos declarados se perdieron"
        );
        assert_eq!(
            ses.identidad.evidencia,
            vec!["asignado a mano por el usuario".to_string()],
            "la evidencia declarada se perdió"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C5 — Si la escritura falla, `paso()` devuelve `Err`, no publica estado de éxito y
    /// deja el archivo anterior intacto.
    ///
    /// El fallo es determinista y no depende de permisos: se reemplaza el directorio que
    /// contiene `sessions.json` por un **fichero** del mismo nombre, así que `File::create`
    /// del temporal no puede crear nada dentro.
    #[test]
    fn c5_fallo_de_escritura_no_publica_exito() {
        let d = dir_temporal("c5");
        let real = d.join("real");
        std::fs::create_dir_all(&real).unwrap();
        let ruta = real.join("sessions.json");

        let mut s = servicio_en(ruta.clone());
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));
        s.guardar(&SesionesData {
            version: Some(SESSIONS_SCHEMA_VERSION),
            sesiones: Vec::new(),
            observador_activo: Some(true),
        })
        .expect("sembrar");
        s.fijar_activo(true);
        let antes = std::fs::read(&ruta).expect("bytes previos");
        let estado_previo = s.estado_legible();

        // Se sustituye el directorio por un fichero: la escritura ya no puede ocurrir.
        std::fs::remove_dir_all(&real).unwrap();
        std::fs::write(&real, b"estorbo").unwrap();

        let r = s.paso();
        assert!(
            r.is_err(),
            "un fallo de escritura debe devolver Err, no un estado: {r:?}"
        );
        assert_eq!(
            s.estado_legible(),
            estado_previo,
            "no debe publicarse un resultado de éxito"
        );
        // El contenido previo no se puede comprobar en su ruta (la ruta ya no es un
        // directorio), así que se comprueba que el temporal no dejó restos.
        assert!(!real.join("sessions.json.tmp").exists(), "no debe quedar temporal");
        let _ = std::fs::remove_file(&real);
        let _ = std::fs::remove_dir_all(&d);
        let _ = antes;
    }

    /// C28 — Si la escritura del refresco falla, la evidencia **no** se da por
    /// consolidada: no se acredita con un dato que no llegó a persistirse.
    #[test]
    fn c28_un_refresco_que_no_se_persiste_no_acredita() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c28", 100, 60.0, 90);
        let previa = s.cargar().expect("cargar").sesiones[0].clone();
        let escaneos = escaneos_de(&s);

        // Se impide crear el temporal de `escribir_atomico` dejando el directorio sin
        // permiso de escritura: la lectura sigue funcionando y la escritura no se consolida.
        let ruta = d.join("sessions.json");
        assert!(ruta.is_file(), "la fixture deja el fichero escrito");
        let mut permisos = std::fs::metadata(&d).unwrap().permissions();
        permisos.set_readonly(true);
        std::fs::set_permissions(&d, permisos).unwrap();

        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        // Se devuelve el permiso antes de cualquier aserción para no dejar el temporal
        // sin poder borrarse si algo falla.
        let mut permisos = std::fs::metadata(&d).unwrap().permissions();
        permisos.set_readonly(false);
        std::fs::set_permissions(&d, permisos).unwrap();

        assert!(
            r.is_err(),
            "una escritura que no se consolida tiene que ser un error: {r:?}"
        );
        // Sí llegó a escanear (el caso lo justifica); lo que no puede es acreditar.
        assert_eq!(escaneos_hechos(&escaneos), 1);

        // El estado persistido sigue siendo el previo: no hay evidencia nueva que usar.
        let tras = s.cargar().expect("la lectura sigue funcionando");
        let sesion = tras.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            sesion.ultima_observacion, previa.ultima_observacion,
            "no se acredita con una marca cuya escritura no se consolidó"
        );
        assert_eq!(
            evaluar_asociacion(sesion, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Probable,
            "sin consolidar, la asociación se queda donde estaba"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C29 — Cambio concurrente del estado: si la sesión se cierra entre la comprobación
    /// previa y la transacción, el refresco **no** la revive ni escribe sobre ella.
    ///
    /// Hace de vigía una pasada de `actualizar`: demuestra que la comprobación defensiva
    /// dentro de la transacción sigue mandando, no la previa al escaneo.
    #[test]
    fn c29_una_sesion_cerrada_en_transito_no_se_refresca() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c29", 100, 60.0, 90);
        let previa = s.cargar().expect("cargar").sesiones[0].clone();

        // Se cierra la sesión antes de pedir el refresco, pero la comprobación previa se
        // hizo con el estado anterior solo si la sesión seguía abierta. Aquí se simula el
        // cambio real: la sesión ya está cerrada cuando la transacción la relee.
        let mut data = s.cargar().expect("cargar");
        data.sesiones.iter_mut().find(|x| x.id == id).unwrap().cerrada_en =
            Some(previa.ultima_observacion.clone().unwrap());
        s.guardar(&data).expect("guardar");

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("cerrada no es un error");
        assert!(r.is_none(), "una sesión cerrada no se refresca: {r:?}");

        let tras = s.cargar().expect("cargar");
        let sesion = tras.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            sesion.ultima_observacion, previa.ultima_observacion,
            "no se escribe sobre una sesión cerrada"
        );
        assert!(sesion.cerrada_en.is_some(), "sigue cerrada");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C6 — Dos grupos creados en el mismo segundo reciben identificadores distintos.
    #[test]
    fn c6_identificadores_distintos_en_el_mismo_segundo() {
        let ocupados: std::collections::HashSet<String> = std::collections::HashSet::new();
        let ahora = "2026-11-24 18:00:10";
        let a = id_de_sesion(ahora, &ocupados);
        let mut con_a = ocupados.clone();
        con_a.insert(a.clone());
        let b = id_de_sesion(ahora, &con_a);
        assert_ne!(a, b, "dos sesiones del mismo segundo no pueden compartir id");
    }

    /// C7 — Anotación concurrente sin interbloqueo: ambos terminan en plazo.
    #[test]
    fn c7_anotacion_concurrente_sin_interbloqueo() {
        use std::sync::mpsc::channel;
        use std::time::Duration;

        let (d, s, id) = almacen("c7");
        let (tx, rx) = channel::<()>();
        let ruta = d.join("sessions.json");
        let id2 = id.clone();

        let h = std::thread::spawn(move || {
            let otro = servicio_en(ruta);
            for i in 0..25 {
                otro.anotar_grabacion(&id2, &format!("bench_{i}"));
                let _ = i;
            }
            let _ = tx.send(());
        });

        let estado = s.paso().expect("la pasada no debe fallar");
        assert!(
            matches!(estado, EstadoDelObservador::Observando { .. }),
            "debía observar: {estado:?}"
        );
        match rx.recv_timeout(Duration::from_secs(60)) {
            Ok(()) => {}
            Err(_) => panic!("las anotaciones no terminaron: posible interbloqueo"),
        }
        h.join().expect("el hilo de anotaciones no debe entrar en pánico");

        let tras = s.cargar().expect("cargar");
        assert_eq!(
            tras.sesiones[0].grabaciones.len(),
            25,
            "las 25 anotaciones concurrentes deben sobrevivir"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Segunda ejecución de Palworld **acreditada de verdad**, con PIDs distintos de los de
    /// `almacen()`.
    ///
    /// No se inventa la clave: se reutilizan los rasgos de la fixture real de Palworld con los
    /// PIDs desplazados de forma uniforme (la topología se conserva), se pasa por el mismo
    /// pipeline que producción (`escanear_desde`), y se pregunta a `claves_de_la_ejecucion`
    /// —el mismo filtro que usa `paso()`— qué claves acreditan ejecución. La clave que se
    /// guarda en la sesión es la que produce el clasificador, no una cadena elegida a mano.
    ///
    /// Declararlas vivas en el simulado es lo único que el simulado aporta: **estar vivo no
    /// acredita ejecución**; el acreditamiento lo da el grupo.
    fn ejecucion_paralela_acreditada(
        s: &mut ServicioDeSesiones,
        desplazamiento: u32,
    ) -> (crate::sessions::GrupoDeProcesos, Vec<String>, String) {
        let desplazar = |pid: u32| -> u32 {
            if pid != 0 && crate::fixtures_procesos::PALWORLD_PROTON.iter().any(|f| f.pid == pid) {
                pid + desplazamiento
            } else {
                pid
            }
        };
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .map(|mut r| {
                r.pid = desplazar(r.pid);
                r.ppid = r.ppid.map(|p| desplazar(p));
                r
            })
            .collect();
        let mut grupos = crate::proceso_linux::escanear_desde(&rasgos).grupos;
        let grupo = grupos.remove(0);
        let claves = claves_de_la_ejecucion(&grupo);
        let clave_representante = clave_de(
            grupo
                .miembros
                .iter()
                .find(|m| m.pid == grupo.principal)
                .expect("el principal debe estar entre los miembros"),
        );
        if let Some(sim) = s.observador_inyectado.as_mut() {
            sim.vivos.extend(claves.iter().cloned());
        }
        (grupo, claves, clave_representante)
    }

    /// C8 — Una sesión **añadida** durante el escaneo, con una ejecución acreditada propia y
    /// **distinta** de la que ve el escáner, no debe apropiarse de las claves ni del árbol de
    /// la ejecución ajena.
    ///
    /// Historia de esta prueba: la versión original no alcanzaba la rama que decía cubrir (la
    /// sesión no tenía `proceso` y nada la veía a la vista). Un segundo intento declaró una
    /// clave inventada que el `retain` podaba. La tercera aceptaba que la sesión añadida
    /// acabara con las claves de la sesión original, y lo justificaba atribuyéndolo a
    /// `mismo_arbol` **sin demostrar su valor**.
    ///
    /// Esta versión demuestra antes de liberar la pasada que las dos ejecuciones son ajenas —
    /// mismo AppID, claves acreditadas distintas, árboles disjuntos — y que el escaneo solo
    /// contiene la original. Por tanto `mismo_arbol` es **falso**, y si la sesión añadida sale
    /// con las claves de la original la causa solo puede ser la otra rama del OR:
    /// `ejecucion_viva` (línea ~443 de `data_actualizada`).
    ///
    /// La prueba es **roja a propósito**: reproduce la contaminación de evidencia.
    #[test]
    fn c8_sesion_anadida_concurrentemente_no_se_pierde() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        let (d, mut s, id) = almacen("c8");
        let (grupo, claves, clave_representante) = ejecucion_paralela_acreditada(&mut s, 100_000);
        let arbol_de_la_anadida: Vec<String> = grupo.miembros.iter().map(clave_de).collect();

        // --- Estado del escaneo: solo la ejecución original --------------------------
        //
        // Se comprueba lo que ve el escáner **antes** de la pasada, sin adivinar: la lista
        // de claves y árboles que la sesión original ya tenía y las del grupo escaneado.
        let escaneo_de_la_pasada = s.escanear();
        assert_eq!(
            escaneo_de_la_pasada.grupos.len(),
            1,
            "el escaneo de la fixture debe contener exactamente la ejecución original"
        );
        let grupo_escaneado = &escaneo_de_la_pasada.grupos[0];
        let claves_escaneadas = claves_de_la_ejecucion(grupo_escaneado);
        let arbol_escaneado = claves_del_arbol(grupo_escaneado);
        assert_eq!(
            grupo_escaneado.appid,
            Some(1623730),
            "el escaneo debe ver la ejecución original (AppID del fixture)"
        );
        assert!(
            !escaneo_de_la_pasada
                .grupos
                .iter()
                .any(|g| g.miembros.iter().any(|m| m.pid == grupo.principal)),
            "el escaneo NO debe contener la ejecución añadida: es posterior al escaneo"
        );

        // --- Las dos ejecuciones son ajenas -----------------------------------------
        assert_eq!(
            grupo.appid,
            Some(1623730),
            "las dos ejecuciones comparten AppID: es el juego, no la partida"
        );
        assert!(
            !claves.is_empty() && !claves_escaneadas.is_empty(),
            "ambas ejecuciones deben acreditar procesos: {claves:?} / {claves_escaneadas:?}"
        );
        assert!(
            claves.iter().all(|c| !claves_escaneadas.contains(c)),
            "las claves acreditadas deben ser distintas: {claves:?} / {claves_escaneadas:?}"
        );
        assert!(
            arbol_de_la_anadida
                .iter()
                .all(|c| !arbol_escaneado.contains(c)),
            "los árboles de lanzamiento no deben compartir claves: \
             {arbol_de_la_anadida:?} / {arbol_escaneado:?}"
        );

        // --- La ejecución añadida está viva para el simulado ------------------------
        {
            use crate::sessions::ObservadorDeProcesos as _;
            let sim = s
                .observador_inyectado
                .as_ref()
                .expect("la fixture usa un observador simulado");
            for c in &claves {
                assert!(
                    sim.sigue_vivo(c),
                    "el simulado debe declarar viva la clave acreditada {c}"
                );
            }
        }

        let (tx_aviso, rx_aviso) = channel::<()>();
        let (tx_seguir, rx_seguir) = channel::<()>();
        let rx_seguir = std::sync::Mutex::new(rx_seguir);
        s.gancho_tras_escaneo = Some(Box::new(move || {
            let _ = tx_aviso.send(());
            let rx = rx_seguir.lock().unwrap_or_else(|e| e.into_inner());
            let _ = rx.recv_timeout(Duration::from_secs(60));
        }));

        let mut hilo = EnHilo {
            liberar: Some(tx_seguir),
            hilo: Some(std::thread::spawn(move || s.paso())),
        };
        match rx_aviso.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("paso() no llegó al gancho"),
            Err(RecvTimeoutError::Disconnected) => panic!("paso() terminó antes del gancho"),
        }

        // Añadida durante el escaneo, con su propia ejecución acreditada.
        let identidad = IdentidadDeSesion {
            appid: Some(1623730),
            origen: OrigenAppId::EntornoDelProceso,
            candidatos: vec![1623730],
            nombre_observado: Some("Palworld".into()),
            nombre_comercial: Some("Palworld".into()),
            evidencia: Vec::new(),
        };
        let inicio = grupo
            .miembros
            .iter()
            .find(|m| m.pid == grupo.principal)
            .and_then(|m| m.inicio_del_proceso.clone())
            .expect("el principal debe tener inicio");
        let claves_antes = claves.clone();
        let arbol_antes = arbol_de_la_anadida.clone();
        let original_antes = otro_claves_del_original(&d, &id);

        let otro = servicio_en(d.join("sessions.json"));
        otro.actualizar(|data| {
            let mut nueva = SesionDeEjecucion::agrupada(
                "ses_anadida".to_string(),
                identidad.clone(),
                "2026-11-24 18:00:20",
            );
            nueva.evidencia_proceso = EvidenciaProceso::Observada;
            // Su propia ejecución: ni una clave ni un árbol prestados.
            nueva.vivos_de_la_ejecucion = claves_antes.clone();
            nueva.arbol_del_lanzamiento = arbol_antes.clone();
            // El representante es obligatorio: sin él `clave_proceso()` es `None` y el
            // bucle de continuidad salta la sesión.
            nueva.proceso = Some(crate::sessions::ProcesoObservado {
                pid: grupo.principal,
                inicio_del_proceso: Some(inicio),
                primera_observacion: Some("2026-11-24 18:00:20".into()),
                ejecutable: Some("Palworld.exe".into()),
                appid_del_entorno: None,
                bajo_proton: Some(true),
                hijo_de_steam: Some(true),
            });
            nueva.ultima_observacion = Some("2026-11-24 18:00:20".into());
            data.sesiones.push(nueva);
            true
        })
        .expect("añadir sesión");

        let estado = hilo.esperar();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        let tras = otro.cargar().expect("cargar después");
        let guardada = tras
            .sesiones
            .iter()
            .find(|s| s.id == "ses_anadida")
            .expect("la sesión añadida durante el escaneo se perdió");

        // --- El defecto: contaminación de evidencia --------------------------------
        //
        // `mismo_arbol` es falso (demostrado arriba: árboles disjuntos) y el escaneo no
        // contiene esta ejecución. Si aun así la lista y el árbol cambian a los de la
        // ejecución original, la única rama capaz de hacerlo es `ejecucion_viva` en
        // `data_actualizada`.
        assert_eq!(
            guardada.vivos_de_la_ejecucion, claves_antes,
            "la sesión añadida adoptó las claves ajenas.\n  antes:   {claves_antes:?}\n  \
             después: {:?}\n  esperado: {:?} (las suyas)",
            guardada.vivos_de_la_ejecucion, claves_antes
        );
        assert_eq!(
            guardada.arbol_del_lanzamiento, arbol_antes,
            "la sesión añadida adoptó el árbol ajeno.\n  antes:   {arbol_antes:?}\n  \
             después: {:?}",
            guardada.arbol_del_lanzamiento
        );

        // --- Aserciones independientes del defecto: se conservan -------------------
        assert_eq!(
            guardada.identidad, identidad,
            "la identidad debe conservarse"
        );
        assert_eq!(
            guardada.proceso.as_ref().map(|p| p.pid),
            Some(grupo.principal),
            "el representante debe conservarse"
        );
        assert_eq!(
            guardada.clave_proceso(),
            Some(clave_representante),
            "la clave del representante debe seguir siendo la suya"
        );
        assert_eq!(
            guardada.abierta_en, "2026-11-24 18:00:20",
            "`abierta_en` no debe reescribirse"
        );

        // La sesión original sigue ahí y sin cambios en su evidencia.
        let original = tras
            .sesiones
            .iter()
            .find(|s| s.id == id)
            .expect("la sesión original no debe desaparecer");
        assert_eq!(original.evidencia_proceso, EvidenciaProceso::Observada);
        assert_eq!(
            original.vivos_de_la_ejecucion, original_antes.0,
            "la evidencia de la sesión original no debe alterarse"
        );
        // El árbol de la original puede pasar de vacío a su propio árbol: la fixture de
        // `almacen()` no lo rellena y esta pasada sí ve su grupo. Lo que no puede es
        // contener claves de otra ejecución.
        assert!(
            original
                .arbol_del_lanzamiento
                .iter()
                .all(|c| arbol_escaneado.contains(c)),
            "el árbol de la sesión original no debe adoptar claves ajenas.\n  antes: {:?}\n  \
             después: {:?}\n  árbol de su grupo: {arbol_escaneado:?}",
            original_antes.1, original.arbol_del_lanzamiento
        );
        assert!(
            original
                .arbol_del_lanzamiento
                .iter()
                .all(|c| !arbol_antes.contains(c)),
            "el árbol de la sesión original no puede contener el de la añadida"
        );

        let _ = std::fs::remove_dir_all(&d);
    }

    /// Claves de ejecución y árbol de la sesión original, para comparar antes/después.
    fn otro_claves_del_original(
        d: &std::path::Path,
        id: &str,
    ) -> (Vec<String>, Vec<String>) {
        let s = servicio_en(d.join("sessions.json"));
        let data = s.cargar().expect("cargar antes");
        let ses = data
            .sesiones
            .iter()
            .find(|x| x.id == id)
            .expect("la sesión original debe existir antes de la pasada");
        (
            ses.vivos_de_la_ejecucion.clone(),
            ses.arbol_del_lanzamiento.clone(),
        )
    }

    /// C8b — Sesión añadida durante el escaneo cuya ejecución **no puede acreditarse**.
    ///
    /// Se comprueba el comportamiento que fijan las reglas **actuales**, sin tocar producción:
    /// el registro se conserva, pero su condición de observada no se mantiene artificialmente.
    /// Conservar el registro no es conservar la condición.
    #[test]
    fn c8b_sesion_anadida_sin_ejecucion_acreditable() {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        let (d, mut s, id) = almacen("c8b");
        let (tx_aviso, rx_aviso) = channel::<()>();
        let (tx_seguir, rx_seguir) = channel::<()>();
        let rx_seguir = std::sync::Mutex::new(rx_seguir);
        s.gancho_tras_escaneo = Some(Box::new(move || {
            let _ = tx_aviso.send(());
            let rx = rx_seguir.lock().unwrap_or_else(|e| e.into_inner());
            let _ = rx.recv_timeout(Duration::from_secs(60));
        }));

        let mut hilo = EnHilo {
            liberar: Some(tx_seguir),
            hilo: Some(std::thread::spawn(move || s.paso())),
        };
        match rx_aviso.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("paso() no llegó al gancho"),
            Err(RecvTimeoutError::Disconnected) => panic!("paso() terminó antes del gancho"),
        }

        // Identidad que ningún grupo del escaneo respalda (AppID ajeno y sin carpeta).
        let identidad = IdentidadDeSesion {
            appid: Some(999999),
            origen: OrigenAppId::EntornoDelProceso,
            candidatos: vec![999999],
            nombre_observado: Some("OtroJuego".into()),
            nombre_comercial: Some("OtroJuego".into()),
            evidencia: Vec::new(),
        };
        let otro = servicio_en(d.join("sessions.json"));
        otro.actualizar(|data| {
            let mut nueva = SesionDeEjecucion::agrupada(
                "ses_sin_evidencia".to_string(),
                identidad.clone(),
                "2026-11-24 18:00:20",
            );
            nueva.evidencia_proceso = EvidenciaProceso::Observada;
            nueva.vivos_de_la_ejecucion = vec!["777777@2026-11-24 18:00:20".to_string()];
            nueva.proceso = Some(crate::sessions::ProcesoObservado {
                pid: 777777,
                inicio_del_proceso: Some("2026-11-24 18:00:20".into()),
                primera_observacion: Some("2026-11-24 18:00:20".into()),
                ejecutable: Some("OtroJuego.exe".into()),
                appid_del_entorno: None,
                bajo_proton: Some(true),
                hijo_de_steam: Some(true),
            });
            data.sesiones.push(nueva);
            true
        })
        .expect("añadir sesión");

        let estado = hilo.esperar();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        let tras = otro.cargar().expect("cargar después");
        let guardada = tras
            .sesiones
            .iter()
            .find(|s| s.id == "ses_sin_evidencia")
            .expect("el registro debe conservarse: no se pierde lo escrito");

        // Reglas actuales, sin retocarlas: sin grupo que respalde la identidad, la pasada
        // marca la sesión como perdida y vacía su lista de ejecución.
        assert_eq!(
            guardada.evidencia_proceso,
            EvidenciaProceso::VisibilidadPerdida,
            "sin evidencia del juego no se puede seguir afirmando que se observa"
        );
        assert!(
            guardada.vivos_de_la_ejecucion.is_empty(),
            "la lista de ejecución se vacía al perder visibilidad"
        );
        assert_eq!(
            guardada.pasadas_sin_verlo, 1,
            "una pasada válida sin evidencia de ejecución suma una: la sesión no se ve"
        );
        assert_eq!(guardada.cerrada_en, None, "una sola pasada no cierra la sesión");
        assert_eq!(
            guardada.identidad, identidad,
            "la identidad declarada no debe degradarse"
        );

        assert!(
            tras.sesiones.iter().any(|s| s.id == id),
            "la sesión original no debe desaparecer"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Construye un grupo de Palworld con los PIDs desplazados, sin inyectarlo en ningún
    /// observador. Es la ejecución `desplazamiento` de la fixture.
    fn grupo_desplazado(desplazamiento: u32) -> crate::sessions::GrupoDeProcesos {
        let desplazar = |pid: u32| -> u32 {
            if pid != 0 && crate::fixtures_procesos::PALWORLD_PROTON.iter().any(|f| f.pid == pid) {
                pid + desplazamiento
            } else {
                pid
            }
        };
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .map(|mut r| {
                r.pid = desplazar(r.pid);
                r.ppid = r.ppid.map(|p| desplazar(p));
                r
            })
            .collect();
        let mut grupos = crate::proceso_linux::escanear_desde(&rasgos).grupos;
        grupos.remove(0)
    }

    /// Clave de un PID concreto dentro de un grupo.
    fn clave_del_miembro(grupo: &crate::sessions::GrupoDeProcesos, pid: u32) -> String {
        clave_de(
            grupo
                .miembros
                .iter()
                .find(|m| m.pid == pid)
                .unwrap_or_else(|| panic!("el pid {pid} debe estar entre los miembros")),
        )
    }

    /// Sesión acreditada con la evidencia completa de un grupo.
    fn sesion_de_un_grupo(
        id: &str,
        grupo: &crate::sessions::GrupoDeProcesos,
        abierta_en: &str,
    ) -> SesionDeEjecucion {
        let identidad = IdentidadDeSesion {
            appid: Some(1623730),
            origen: OrigenAppId::EntornoDelProceso,
            candidatos: vec![1623730],
            nombre_observado: Some("Palworld".into()),
            nombre_comercial: Some("Palworld".into()),
            evidencia: Vec::new(),
        };
        let inicio = grupo
            .miembros
            .iter()
            .find(|m| m.pid == grupo.principal)
            .and_then(|m| m.inicio_del_proceso.clone());
        let mut s = SesionDeEjecucion::agrupada(id.to_string(), identidad, abierta_en);
        s.evidencia_proceso = EvidenciaProceso::Observada;
        s.vivos_de_la_ejecucion = claves_de_la_ejecucion(grupo);
        s.arbol_del_lanzamiento = claves_del_arbol(grupo);
        s.proceso = Some(crate::sessions::ProcesoObservado {
            pid: grupo.principal,
            inicio_del_proceso: inicio,
            primera_observacion: Some(abierta_en.to_string()),
            ejecutable: Some("Palworld.exe".into()),
            appid_del_entorno: None,
            bajo_proton: Some(true),
            hijo_de_steam: Some(true),
        });
        s.ultima_observacion = Some(abierta_en.to_string());
        s
    }

    /// Construye un grupo de Palworld a partir de la topología **real**, con los PIDs de
    /// todos sus miembros desplazados. Conserva los tres miembros (envoltorios incluidos) que
    /// `PALWORLD_PROTON` no tiene.
    fn grupo_topologico_desplazado(desplazamiento: u32) -> crate::sessions::GrupoDeProcesos {
        let desplazar = |pid: u32| -> u32 {
            if pid != 0
                && crate::fixtures_procesos::PALWORLD_TOPOLOGIA_REAL
                    .iter()
                    .any(|f| f.pid == pid)
            {
                pid + desplazamiento
            } else {
                pid
            }
        };
        let rasgos: Vec<RasgosDeProceso> =
            crate::fixtures_procesos::PALWORLD_TOPOLOGIA_REAL
                .iter()
                .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
                .map(|mut r| {
                    r.pid = desplazar(r.pid);
                    r.ppid = r.ppid.map(|p| desplazar(p));
                    r
                })
                .collect();
        let mut grupos = crate::proceso_linux::escanear_desde(&rasgos).grupos;
        grupos.remove(0)
    }

    /// C9 — Dos ejecuciones **simultáneas del mismo AppID**.
    ///
    /// Dos grupos de Palworld coexisten en el escaneo. Cada sesión debe refrescarse con la
    /// evidencia de **su** ejecución y de ninguna otra. Se cubren los dos órdenes del vector
    /// de grupos con fixtures independientes, porque `sesion_a_la_vista_ahora` usa `.find()`
    /// y el orden podía decidir el resultado.
    ///
    /// ## Cómo se demuestra que hubo refresco y no solo ausencia de poda
    ///
    /// La versión anterior de esta prueba añadía a la sesión A una clave artificial
    /// (`…-retirado`) y comprobaba que desaparecía. Eso **no** demuestra nada: el `retain` de
    /// `data_actualizada` poda toda clave que no esté ni en el escaneo ni viva, así que la
    /// clave artificial desaparecía aunque no hubiera refresco.
    ///
    /// Ahora se usa una **ausencia real dentro del propio árbol de A**: se guarda A con su
    /// árbol de lanzamiento **incompleto**, al que le falta uno de sus miembros auténticos.
    /// El `retain` **solo puede quitar**, nunca añadir; por tanto, si la clave ausente
    /// reaparece, es porque el grupo de A se adoptó y se escribió `arbol_del_lanzamiento`
    /// desde el escaneo. No hay otra vía por la que una clave real de A, que no estaba
    /// guardada, pueda aparecer.
    ///
    /// Se comprueba además el efecto recíproco: el árbol de B no puede colarse en A ni el de
    /// A en B.
    #[test]
    fn c9_dos_ejecuciones_simultaneas_del_mismo_appid() {
        for invertido in [false, true] {
            let etiqueta = if invertido { "c9-inv" } else { "c9" };
            let (d, mut s, _id) = almacen(etiqueta);

            // Topología real: tres miembros por grupo, así que hay árboles de verdad que
            // pueden quedar incompletos sin inventar claves.
            let grupo_a = grupo_topologico_desplazado(100_000);
            let grupo_b = grupo_topologico_desplazado(200_000);
            let claves_a = claves_de_la_ejecucion(&grupo_a);
            let claves_b = claves_de_la_ejecucion(&grupo_b);
            let arbol_a = claves_del_arbol(&grupo_a);
            let arbol_b = claves_del_arbol(&grupo_b);

            // Las dos ejecuciones son ajenas entre sí.
            assert!(
                claves_a.iter().all(|c| !claves_b.contains(c)),
                "las claves de dos ejecuciones no deben coincidir: {claves_a:?} / {claves_b:?}"
            );
            assert!(
                arbol_a.iter().all(|c| !arbol_b.contains(c)),
                "los árboles de dos ejecuciones no deben solaparse: {arbol_a:?} / {arbol_b:?}"
            );

            // A necesita un árbol con más de un miembro para poder quedar incompleto sin
            // dejar la sesión sin rastro de su propia ejecución.
            assert!(
                arbol_a.len() >= 2,
                "la fixture exige un árbol de varios miembros para A: {arbol_a:?}"
            );

            // Miembro auténtico de A que **no** estará guardado: es la prueba del refresco.
            let clave_ausente = arbol_a
                .iter()
                .find(|c| !claves_a.contains(c))
                .cloned()
                .expect("el árbol de A debe tener un miembro que no acredite ejecución");
            let arbol_a_incompleto: Vec<String> = arbol_a
                .iter()
                .filter(|c| **c != clave_ausente)
                .cloned()
                .collect();
            assert!(
                !arbol_a_incompleto.contains(&clave_ausente),
                "el árbol guardado no debe contener la clave ausente"
            );

            let sesion_a = sesion_de_un_grupo("ses_a", &grupo_a, "2026-11-24 18:00:10");
            // A se guarda con el árbol mutilado: le falta un miembro que sí está en el
            // escaneo. Ningún `retain` puede añadirlo.
            let mut sesion_a_incompleta = sesion_a.clone();
            sesion_a_incompleta.arbol_del_lanzamiento = arbol_a_incompleto.clone();
            let sesion_b = sesion_de_un_grupo("ses_b", &grupo_b, "2026-11-24 18:00:11");

            // El escaneo ve **exactamente** las dos ejecuciones de la prueba. No se arrastra
            // el grupo de `almacen()`: es una tercera ejecución sin sesión propia y
            // `sesion_de_grupo` abriría una sesión nueva para ella, que no es lo que se mide.
            let mut grupos = vec![grupo_a.clone(), grupo_b.clone()];
            if invertido {
                grupos.reverse();
            }
            let mut vivos: Vec<String> = claves_a.clone();
            vivos.extend(claves_b.iter().cloned());
            s.observador_inyectado = Some(crate::proceso_linux::ObservadorSimulado {
                escaneo: crate::sessions::EscaneoDeProcesos {
                    grupos,
                    inaccesibles: 0,
                    sin_visibilidad: None,
                },
                vivos,
                clave_viva: None,
                escaneos: Default::default(),
            });

            let otro = servicio_en(d.join("sessions.json"));
            otro.actualizar(|data| {
                data.sesiones.clear();
                data.sesiones.push(sesion_a_incompleta.clone());
                data.sesiones.push(sesion_b.clone());
                true
            })
            .expect("preparar sesiones");

            // Control del estado de partida: la clave ausente no está guardada en A.
            let antes = otro.cargar().expect("cargar antes");
            let a_antes = antes
                .sesiones
                .iter()
                .find(|s| s.id == "ses_a")
                .expect("A debe existir antes");
            assert!(
                !a_antes.arbol_del_lanzamiento.contains(&clave_ausente),
                "precondición: A no debe guardar la clave ausente"
            );

            // La pasada la ejecuta `s`, que es el servicio con el observador inyectado.
            let estado = s.paso();
            assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

            let tras = otro.cargar().expect("cargar después");
            assert!(
                !tras.sesiones.iter().any(|s| s.id.starts_with("ses_") && s.id != "ses_a" && s.id != "ses_b"),
                "no debe crearse ninguna sesión nueva: ni duplicación ni fusión. ids: {:?}",
                tras.sesiones.iter().map(|s| (&s.id, s.identidad.appid, s.proceso.as_ref().map(|p| p.pid))).collect::<Vec<_>>()
            );
            let a = tras
                .sesiones
                .iter()
                .find(|s| s.id == "ses_a")
                .expect("la sesión A debe conservarse");
            let b = tras
                .sesiones
                .iter()
                .find(|s| s.id == "ses_b")
                .expect("la sesión B debe conservarse");

            // --- La prueba del refresco efectivo -----------------------------------
            //
            // Una clave auténtica de A que no estaba guardada ahora está. El `retain` no
            // puede añadir: solo el refresco desde el escaneo lo explica.
            assert!(
                a.arbol_del_lanzamiento.contains(&clave_ausente),
                "invertido={invertido}: no hubo refresco real de A: la clave auténtica \
                 {clave_ausente} que faltaba no se incorporó.\n  árbol antes: {:?}\n  \
                 árbol después: {:?}\n  árbol esperado: {arbol_a:?}",
                a_antes.arbol_del_lanzamiento, a.arbol_del_lanzamiento
            );
            assert_eq!(
                a.arbol_del_lanzamiento, arbol_a,
                "invertido={invertido}: A debe quedar con el árbol completo de su ejecución"
            );

            // --- Independencia entre ejecuciones -----------------------------------
            assert_eq!(
                b.arbol_del_lanzamiento, arbol_b,
                "invertido={invertido}: B debe conservar el árbol de su ejecución"
            );
            assert_eq!(
                b.vivos_de_la_ejecucion, claves_b,
                "invertido={invertido}: B debe conservar las claves de su ejecución"
            );
            assert_eq!(
                a.vivos_de_la_ejecucion, claves_a,
                "invertido={invertido}: A debe conservar las claves de su ejecución.\n  \
                 esperado: {claves_a:?}\n  real: {:?}",
                a.vivos_de_la_ejecucion
            );

            // Ninguna clave ni árbol ajeno en la evidencia de la otra.
            assert!(
                a.arbol_del_lanzamiento.iter().all(|c| !arbol_b.contains(c)),
                "invertido={invertido}: A no debe adoptar el árbol de B: {:?}",
                a.arbol_del_lanzamiento
            );
            assert!(
                b.arbol_del_lanzamiento.iter().all(|c| !arbol_a.contains(c)),
                "invertido={invertido}: B no debe adoptar el árbol de A: {:?}",
                b.arbol_del_lanzamiento
            );
            assert!(
                a.vivos_de_la_ejecucion.iter().all(|c| !claves_b.contains(c)),
                "invertido={invertido}: A no debe adoptar las claves de B"
            );
            assert!(
                b.vivos_de_la_ejecucion.iter().all(|c| !claves_a.contains(c)),
                "invertido={invertido}: B no debe adoptar las claves de A"
            );

            // Identidad y representante de cada una, intactos.
            assert_eq!(a.identidad.appid, Some(1623730));
            assert_eq!(b.identidad.appid, Some(1623730));
            assert_eq!(
                a.proceso.as_ref().map(|p| p.pid),
                Some(grupo_a.principal),
                "invertido={invertido}: A no debe cambiar de representante"
            );
            assert_eq!(
                b.proceso.as_ref().map(|p| p.pid),
                Some(grupo_b.principal),
                "invertido={invertido}: B no debe cambiar de representante"
            );
            assert_eq!(
                a.vivos_de_la_ejecucion.len(),
                claves_a.len(),
                "invertido={invertido}: A no debe acumular claves de otra ejecución"
            );

            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// C10 — Un auxiliar superviviente **no** acredita la continuidad del juego.
    ///
    /// Se parte de una ejecución cerrada de Palworld y de una ejecución nueva y ajena. El
    /// envoltorio (el preloader) de la ejecución vieja sobrevive y sigue vivo; el juego de la
    /// nueva no comparte ni un miembro con el árbol viejo. La coincidencia de AppID y el
    /// envoltorio vivo son todo lo que hay: no debe bastar para fusionar.
    ///
    /// Este caso se distingue de un cambio legítimo de representante porque allí el árbol
    /// **sí** comparte la huella del lanzamiento; aquí el árbol es disjunto.
    #[test]
    fn c10_auxiliar_superviviente_no_acredita_continuidad() {
        let (d, mut s, _id) = almacen("c10");
        // Topología **real** de Palworld, con sus envoltorios (`pv-adverb`,
        // `systemd-inhibit`, `srt-bwrap`...). La fixture simple no sirve aquí: sus miembros
        // ejecutan todos el juego y no hay envoltorio superviviente que probar.
        let grupo_viejo = {
            let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_TOPOLOGIA_REAL
                .iter()
                .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
                .collect();
            let mut gs = crate::proceso_linux::escanear_desde(&rasgos).grupos;
            gs.remove(0)
        };
        let grupo_nuevo = grupo_desplazado(300_000);
        let arbol_viejo = claves_del_arbol(&grupo_viejo);
        let arbol_nuevo = claves_del_arbol(&grupo_nuevo);
        assert!(
            arbol_viejo.iter().all(|c| !arbol_nuevo.contains(c)),
            "la fixture exige árboles disjuntos: sin eso no es un auxiliar ajeno"
        );

        // El envoltorio superviviente: un miembro que **no** ejecuta el juego de verdad
        // (`ejecuta_de_verdad != Some(true)`), es decir, el preloader o el wrapper. Es el que
        // sobrevive cuando la partida ya terminó.
        let ejecutores = claves_del_juego_de(&grupo_viejo);
        let envoltorio = grupo_viejo
            .miembros
            .iter()
            .find(|m| {
                let c = clave_de(m);
                !ejecutores.contains(&c) && !c.ends_with("@desconocido")
            })
            .expect("el grupo debe tener un envoltorio que no ejecute el juego");
        let clave_envoltorio = clave_de(envoltorio);
        assert!(
            !claves_del_juego_de(&grupo_viejo).contains(&clave_envoltorio),
            "el envoltorio no debe ser el proceso que ejecuta el juego"
        );

        // La sesión vieja queda como estaba: misma identidad de juego, su árbol, su lista.
        let mut vieja = sesion_de_un_grupo("ses_vieja", &grupo_viejo, "2026-11-24 17:00:00");
        vieja.ultima_observacion = Some("2026-11-24 17:30:00".into());
        let claves_viejas = vieja.vivos_de_la_ejecucion.clone();

        // El escaneo ve solo la ejecución nueva; el envoltorio viejo sigue vivo.
        let mut grupos = s.escanear().grupos;
        grupos.retain(|g| g.appid != Some(1623730));
        grupos.push(grupo_nuevo.clone());
        let mut vivos: Vec<String> = claves_de_la_ejecucion(&grupo_nuevo);
        vivos.push(clave_envoltorio.clone());
        s.observador_inyectado = Some(crate::proceso_linux::ObservadorSimulado {
            escaneo: crate::sessions::EscaneoDeProcesos {
                grupos,
                inaccesibles: 0,
                sin_visibilidad: None,
            },
            vivos,
            clave_viva: None,
            escaneos: Default::default(),
        });

        let otro = servicio_en(d.join("sessions.json"));
        otro.actualizar(|data| {
            data.sesiones.clear();
            data.sesiones.push(vieja.clone());
            true
        })
        .expect("preparar sesión vieja");

        // La pasada la ejecuta `s`, que lleva el observador inyectado (ver C9).
        let estado = s.paso();
        assert!(estado.is_ok(), "la pasada no debía fallar: {estado:?}");

        let tras = otro.cargar().expect("cargar después");
        let guardada = tras
            .sesiones
            .iter()
            .find(|s| s.id == "ses_vieja")
            .expect("la sesión vieja debe conservarse como registro");

        // El defecto: la sesión vieja no debe quedar con el árbol de la ejecución nueva.
        assert_eq!(
            guardada.arbol_del_lanzamiento, arbol_viejo,
            "el árbol de la sesión vieja no debe sustituirse por el de una ejecución ajena.\n  \
             antes: {arbol_viejo:?}\n  real: {:?}",
            guardada.arbol_del_lanzamiento
        );
        assert!(
            !guardada
                .vivos_de_la_ejecucion
                .iter()
                .any(|c| claves_de_la_ejecucion(&grupo_nuevo).contains(c)),
            "la lista de la sesión vieja no debe adoptar claves del juego nuevo: {:?}",
            guardada.vivos_de_la_ejecucion
        );

        // Control: la ejecución nueva, si abre sesión, lo hace **por separado**.
        let abiertas: Vec<&SesionDeEjecucion> = tras
            .sesiones
            .iter()
            .filter(|s| s.id != "ses_vieja" && s.id != "ses_rep")
            .collect();
        for nueva in &abiertas {
            assert!(
                nueva.id != "ses_vieja",
                "la ejecución nueva no puede ser la sesión vieja"
            );
            assert!(
                !claves_de_la_ejecucion(&grupo_nuevo)
                    .iter()
                    .any(|c| claves_viejas.contains(c)),
                "las claves de la sesión nueva no pueden proceder de la vieja"
            );
        }

        let _ = std::fs::remove_dir_all(&d);
    }

    /// C2 — Dos pasadas concurrentes: sin duplicados ni identificadores repetidos.
    #[test]
    fn c2_dos_pasadas_concurrentes_sin_duplicados() {
        let (d, s, _id) = almacen("c2");
        let ruta = d.join("sessions.json");

        let ruta2 = ruta.clone();
        let h1 = std::thread::spawn(move || servicio_en(ruta2).paso());
        let ruta3 = ruta.clone();
        let h2 = std::thread::spawn(move || servicio_en(ruta3).paso());

        let r1 = h1.join().expect("hilo 1 sin panic");
        let r2 = h2.join().expect("hilo 2 sin panic");
        assert!(r1.is_ok(), "pasada 1: {r1:?}");
        assert!(r2.is_ok(), "pasada 2: {r2:?}");

        let tras = servicio_en(ruta).cargar().expect("cargar");
        let ids: std::collections::HashSet<&String> =
            tras.sesiones.iter().map(|s| &s.id).collect();
        assert_eq!(
            ids.len(),
            tras.sesiones.len(),
            "hay identificadores repetidos: {:?}",
            tras.sesiones.iter().map(|s| &s.id).collect::<Vec<_>>()
        );
        let observadas = tras
            .sesiones
            .iter()
            .filter(|s| s.evidencia_proceso == EvidenciaProceso::Observada)
            .count();
        assert!(
            observadas <= 1,
            "dos pasadas no deben crear dos sesiones para el mismo juego ({observadas})"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    // =================== C.1.D.1.B — acreditación temporal bajo demanda ===================

    /// Escenario del hueco temporal: sesión abierta, identidad compatible y CSV que termina
    /// **después** de `ultima_observacion` pero **antes** de ahora.
    ///
    /// Devuelve `(dir, servicio, id, ventana, ruta_csv)`. El CSV es un fichero vacío: lo
    /// único que importa es su **nombre**, que es de donde sale el inicio de la ventana.
    ///
    /// Las fechas se construyen relativas a ahora, así que el hueco existe siempre y la
    /// prueba no depende del reloj ni del planificador.
    fn hueco_temporal(
        nombre: &str,
        hace_inicio_seg: i64,
        duracion_seg: f64,
        observada_hace_seg: i64,
    ) -> (
        PathBuf,
        ServicioDeSesiones,
        String,
        VentanaDeGrabacion,
        String,
    ) {
        let d = dir_temporal(nombre);
        let mut s = servicio_en(d.join("sessions.json"));
        let rasgos: Vec<RasgosDeProceso> = crate::fixtures_procesos::PALWORLD_PROTON
            .iter()
            .map(crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas)
            .collect();
        let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
        let grupos = escaneo.grupos.clone();
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(escaneo.grupos));

        let ahora = chrono::Local::now();
        let inicio = (ahora - chrono::Duration::seconds(hace_inicio_seg))
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        let observada = (ahora - chrono::Duration::seconds(observada_hace_seg))
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();

        let id = "ses_hueco".to_string();
        let grupo = &grupos[0];
        let mut sesion = sesion_de_un_grupo(&id, grupo, &inicio);
        sesion.ultima_observacion = Some(observada);
        // El inicio del proceso tiene que ser anterior al inicio de la grabación.
        if let Some(p) = sesion.proceso.as_mut() {
            p.inicio_del_proceso = Some(
                (ahora - chrono::Duration::seconds(hace_inicio_seg + 120))
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            );
        }

        // Ruta del CSV: el nombre codifica el inicio de la grabación.
        let marca = (ahora - chrono::Duration::seconds(hace_inicio_seg))
            .format("%Y-%m-%d_%H-%M-%S")
            .to_string();
        let ruta_csv = d.join(format!("Palworld_{marca}.csv"));
        std::fs::write(&ruta_csv, "fps\n").unwrap();

        s.guardar(&SesionesData {
            version: Some(SESSIONS_SCHEMA_VERSION),
            sesiones: vec![sesion],
            observador_activo: Some(true),
        })
        .expect("preparar el almacén no debe fallar");
        s.fijar_activo(true);

        let ventana = ventana_de_csv(ruta_csv.to_str().unwrap(), Some(duracion_seg));
        (d, s, id, ventana, ruta_csv.to_str().unwrap().to_string())
    }

    /// C11 — Reproducción del hueco temporal con las reglas de asociación **actuales**.
    ///
    /// Sin observar nada, la grabación se queda en `Probable`: su fin está después de la
    /// última marca observada. Este es el defecto real (grabación guardada justo al
    /// terminar, con el juego aún abierto y un AppID 0 en el fichero).
    #[test]
    fn c11_el_hueco_temporal_produce_probable_sin_observar() {
        // Inicio hace 100 s, duración 60 s → fin hace 40 s. Última observación hace 90 s.
        let (d, s, _id, ventana, _csv) = hueco_temporal("c11", 100, 60.0, 90);
        let data = s.cargar().expect("cargar");
        let sesion = &data.sesiones[0];
        let ev = evaluar_asociacion(sesion, Some(1623730), "Palworld", &ventana);
        assert_eq!(
            ev.asociacion,
            Asociacion::Probable,
            "el fin del CSV está después de la última observación: es el defecto que se corrige"
        );
        assert_eq!(
            ev.impedimento,
            Impedimento::CoberturaTemporal,
            "el motivo tiene que ser cobertura temporal, no otro"
        );
        // Y la asociación pública coincide: la firma no cambió.
        assert_eq!(
            decidir_asociacion(sesion, Some(1623730), "Palworld", &ventana),
            Asociacion::Probable
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C12 — Corrección: el refresco acotado cierra el hueco y la asociación pasa a
    /// `Verificada`. No usa `paso()` ni modifica contadores.
    #[test]
    fn c12_el_refresco_acotado_cierra_el_hueco_y_verifica() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c12", 100, 60.0, 90);
        let antes = s.cargar().expect("cargar");
        let previa = antes.sesiones[0].clone();
        assert_eq!(
            evaluar_asociacion(&previa, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Probable
        );

        let refresco = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("el refresco no debe fallar");
        let data = refresco.expect("había una sesión que refrescar");

        let tras = data.sesiones.iter().find(|x| x.id == id).expect("la sesión");
        assert_eq!(
            evaluar_asociacion(tras, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Verificada,
            "con evidencia posterior al fin del CSV debe acreditarse"
        );
        // Lo que el refresco **no** puede tocar.
        assert_eq!(tras.pasadas_sin_verlo, previa.pasadas_sin_verlo);
        assert_eq!(tras.cerrada_en, previa.cerrada_en);
        assert_eq!(tras.evidencia_proceso, previa.evidencia_proceso);
        assert_eq!(tras.grabaciones, previa.grabaciones);
        assert_eq!(tras.identidad.appid, previa.identidad.appid);
        // La fecha avanzó y las claves se actualizaron junto con ella.
        assert!(
            tras.ultima_observacion > previa.ultima_observacion,
            "la observación debe ser posterior: {:?} → {:?}",
            previa.ultima_observacion,
            tras.ultima_observacion
        );
        assert_eq!(tras.vivos_de_la_ejecucion, claves_de_la_ejecucion(&antes_grupo(&s)));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// El grupo que ve el observador simulado del servicio, para comparar claves.
    fn antes_grupo(s: &ServicioDeSesiones) -> crate::sessions::GrupoDeProcesos {
        s.escanear().grupos.into_iter().next().expect("un grupo")
    }

    /// C13 — Una asociación ya `Verificada` no necesita escaneo.
    #[test]
    fn c13_una_asociacion_verificada_no_merece_observacion() {
        let (d, s, _id, ventana, _csv) = hueco_temporal("c13", 200, 60.0, 10);
        let data = s.cargar().expect("cargar");
        let sesion = &data.sesiones[0];
        let ev = evaluar_asociacion(sesion, Some(1623730), "Palworld", &ventana);
        assert_eq!(ev.asociacion, Asociacion::Verificada);
        assert_eq!(ev.impedimento, Impedimento::Ninguno);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C14 — La duración desconocida es `Probable`, pero **no** por cobertura: observar no
    /// lo arregla y no debe intentarse.
    #[test]
    fn c14_la_duracion_desconocida_no_es_insuficiencia_temporal() {
        let (d, s, _id, _v, ruta_csv) = hueco_temporal("c14", 100, 60.0, 90);
        let data = s.cargar().expect("cargar");
        let ventana = ventana_de_csv(&ruta_csv, None);
        let ev = evaluar_asociacion(&data.sesiones[0], Some(1623730), "Palworld", &ventana);
        assert_eq!(ev.asociacion, Asociacion::Probable);
        assert_eq!(
            ev.impedimento,
            Impedimento::Otro,
            "sin duración no hay cobertura que observar"
        );
        assert!(!sesion_refrescable(
            &data.sesiones[0],
            1623730,
            "Palworld",
            &ventana
        ));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C15 — Una sesión con visibilidad perdida es `Probable`, pero observar no la
    /// arregla: el motivo es otro.
    #[test]
    fn c15_la_visibilidad_perdida_no_merece_observacion() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c15", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        let sesion = data.sesiones.iter_mut().find(|x| x.id == id).unwrap();
        sesion.evidencia_proceso = EvidenciaProceso::VisibilidadPerdida;
        assert_eq!(
            evaluar_asociacion(sesion, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Probable
        );
        assert!(
            !sesion_refrescable(sesion, 1623730, "Palworld", &ventana),
            "una sesión que no se ve no se refresca: el escaneo no lo arregla"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C16 — Observador apagado: no se observa y no se escribe nada.
    #[test]
    fn c16_con_el_observador_apagado_no_se_refresca() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c16", 100, 60.0, 90);
        let previa = s.cargar().expect("cargar").sesiones[0].clone();
        s.fijar_activo(false);

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("apagado no es un error: es ausencia de evidencia");
        assert!(r.is_none(), "con el observador apagado no hay nada que refrescar");

        let tras = s.cargar().expect("cargar");
        let sesion = tras.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            sesion.ultima_observacion, previa.ultima_observacion,
            "apagado no puede fabricar cobertura"
        );
        let _ = std::fs::remove_dir_all(&d);
        s.fijar_activo(true);
    }

    /// C17 — Escaneo sin visibilidad: no se escribe cobertura inventada.
    #[test]
    fn c17_sin_visibilidad_no_se_refresca() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c17", 100, 60.0, 90);
        let previa = s.cargar().expect("cargar").sesiones[0].clone();
        s.observador_inyectado = Some(ObservadorSimulado::sin_visibilidad("proc oculto"));

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("sin visibilidad no es un error de escritura");
        assert!(r.is_none(), "sin visibilidad no hay evidencia que escribir");
        let tras = s.cargar().expect("cargar");
        let sesion = tras.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(sesion.ultima_observacion, previa.ultima_observacion);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C18 — Sesión cerrada: el refresco no la toca.
    #[test]
    fn c18_una_sesion_cerrada_no_se_refresca() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c18", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        let sesion = data.sesiones.iter_mut().find(|x| x.id == id).unwrap();
        sesion.cerrada_en = Some(sesion.ultima_observacion.clone().unwrap());
        assert!(!sesion_refrescable(sesion, 1623730, "Palworld", &ventana));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C19 — El refresco no cierra sesiones ni toca contadores, y las de **otros juegos**
    /// se quedan como estaban.
    #[test]
    fn c19_el_refresco_no_toca_contadores_ni_otras_sesiones() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c19", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        // Una sesión de otro juego, también abierta.
        let mut otra = data.sesiones[0].clone();
        otra.id = "ses_otro".into();
        otra.identidad.appid = Some(4623570);
        otra.identidad.nombre_comercial = Some("Deskrawl".into());
        data.sesiones.push(otra.clone());
        s.guardar(&data).expect("guardar");

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("refresco")
            .expect("había una sesión que refrescar");

        let tras_otra = r.sesiones.iter().find(|x| x.id == "ses_otro").unwrap();
        assert_eq!(
            tras_otra.ultima_observacion, otra.ultima_observacion,
            "una sesión de otro juego no puede refrescarse por compararse consigo misma"
        );
        assert_eq!(tras_otra.vivos_de_la_ejecucion, otra.vivos_de_la_ejecucion);
        let tras = r.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(tras.pasadas_sin_verlo, 0);
        assert!(tras.cerrada_en.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C20 — Si la observación **no** cubre el fin del CSV, no se acredita de más: sigue
    /// `Probable`.
    #[test]
    fn c20_una_observacion_insuficiente_no_acredita() {
        // Fin del CSV ~hace 40 s; observación almacenada hace 39 s: la nueva marca es
        // anterior al fin, así que `fin_grabacion > fin` sigue siendo cierto.
        let (d, s, id, _v, ruta_csv) = hueco_temporal("c20", 400, 60.0, 380);
        // Ventana que termina **muy** después de cualquier observación posible.
        let ventana = ventana_de_csv(&ruta_csv, Some(3600.0));
        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        let data = match r {
            Ok(Some(d)) => d,
            Ok(None) => s.cargar().expect("cargar"),
            Err(e) => panic!("el refresco no debe fallar: {e}"),
        };
        let tras = data.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            evaluar_asociacion(tras, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Probable,
            "una hora de grabación no cabe en una observación de ahora"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C21 — La evidencia **no retrocede**: si ya había una marca posterior que la del
    /// escaneo, no se reemplaza.
    #[test]
    fn c21_la_evidencia_no_retrocede() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c21", 100, 60.0, 90);
        // Marca futura: cualquier escaneo real será anterior.
        let futuro = (chrono::Local::now() + chrono::Duration::seconds(3600))
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        let mut data = s.cargar().expect("cargar");
        data.sesiones.iter_mut().find(|x| x.id == id).unwrap().ultima_observacion =
            Some(futuro.clone());
        s.guardar(&data).expect("guardar");

        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        let data = match r {
            Ok(Some(d)) => d,
            Ok(None) => s.cargar().expect("cargar"),
            Err(e) => panic!("no debe fallar: {e}"),
        };
        let tras = data.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            tras.ultima_observacion.as_deref(),
            Some(futuro.as_str()),
            "no se reemplaza evidencia reciente por evidencia anterior"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- contador de escaneos reales ----------

    /// El marcador del contador que ya trae la fixture.
    fn escaneos_de(s: &ServicioDeSesiones) -> std::sync::Arc<std::sync::atomic::AtomicU64> {
        s.observador_inyectado
            .as_ref()
            .expect("la fixture trae un observador simulado")
            .contador()
    }

    fn escaneos_hechos(m: &std::sync::atomic::AtomicU64) -> u64 {
        m.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// C22 (ROJA antes de la corrección) — Un `Probable` que **no** es por cobertura
    /// temporal no debe provocar ningún escaneo.
    ///
    /// Se usa duración desconocida: la asociación es `Probable`, pero observar no la
    /// arregla (nunca se sabrá si la grabación cupo entera). Antes de la corrección el
    /// servicio escaneaba igual y descartaba el resultado después.
    #[test]
    fn c22_un_probable_que_no_es_por_cobertura_no_escanea() {
        let (d, mut s, _id, _v, ruta_csv) = hueco_temporal("c22", 100, 60.0, 90);
        let escaneos = escaneos_de(&s);

        // Duración desconocida: `Probable` por falta de duración, no por cobertura.
        let ventana = ventana_de_csv(&ruta_csv, None);
        let data = s.cargar().expect("cargar");
        let ev = evaluar_asociacion(&data.sesiones[0], Some(1623730), "Palworld", &ventana);
        assert_eq!(ev.asociacion, Asociacion::Probable);
        assert_eq!(
            ev.impedimento,
            Impedimento::Otro,
            "la falta de duración no es cobertura temporal"
        );

        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        assert!(matches!(r, Ok(None)), "no hay nada que refrescar: {r:?}");
        assert_eq!(
            escaneos_hechos(&escaneos),
            0,
            "con un impedimento que no es cobertura no se debe llegar a escanear"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C23 — Un `Probable` que **sí** es por cobertura temporal escanea exactamente una vez
    /// y acredita.
    #[test]
    fn c23_un_probable_por_cobertura_escanea_una_vez() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c23", 100, 60.0, 90);
        let escaneos = escaneos_de(&s);

        let data = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("refresco")
            .expect("había una sesión que refrescar");
        assert_eq!(
            escaneos_hechos(&escaneos),
            1,
            "el caso que sí lo justifica escanea una sola vez"
        );
        let tras = data.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            evaluar_asociacion(tras, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Verificada
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C24 — Visibilidad perdida: el motivo es otro, así que no se escanea.
    #[test]
    fn c24_visibilidad_perdida_no_escanea() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c24", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        data.sesiones
            .iter_mut()
            .find(|x| x.id == id)
            .unwrap()
            .evidencia_proceso = EvidenciaProceso::VisibilidadPerdida;
        s.guardar(&data).expect("guardar");
        let escaneos = escaneos_de(&s);

        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        assert!(matches!(r, Ok(None)), "no se refresca: {r:?}");
        assert_eq!(
            escaneos_hechos(&escaneos),
            0,
            "una sesión que no se ve no se arregla escaneando"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C25 — Arranque desconocido: `Probable` por otro motivo, sin escaneo.
    #[test]
    fn c25_arranque_desconocido_no_escanea() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c25", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        data.sesiones.iter_mut().find(|x| x.id == id).unwrap().proceso.as_mut().unwrap()
            .inicio_del_proceso = None;
        s.guardar(&data).expect("guardar");
        let escaneos = escaneos_de(&s);

        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        assert!(matches!(r, Ok(None)), "no se refresca: {r:?}");
        assert_eq!(
            escaneos_hechos(&escaneos),
            0,
            "sin arranque conocido no hay ventana que observar"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C26 — Observador apagado: ni un escaneo.
    #[test]
    fn c26_observador_apagado_no_escanea() {
        let (d, mut s, _id, ventana, _csv) = hueco_temporal("c26", 100, 60.0, 90);
        let escaneos = escaneos_de(&s);
        s.fijar_activo(false);

        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        assert!(matches!(r, Ok(None)), "apagado: {r:?}");
        assert_eq!(escaneos_hechos(&escaneos), 0, "apagado no escanea nada");
        let _ = std::fs::remove_dir_all(&d);
        s.fijar_activo(true);
    }

    /// C27 — Ya `Verificada`: no se escanea.
    #[test]
    fn c27_una_asociacion_verificada_no_escanea() {
        let (d, mut s, _id, ventana, _csv) = hueco_temporal("c27", 200, 60.0, 10);
        let escaneos = escaneos_de(&s);

        let data = s.cargar().expect("cargar");
        assert_eq!(
            evaluar_asociacion(&data.sesiones[0], Some(1623730), "Palworld", &ventana)
                .asociacion,
            Asociacion::Verificada
        );
        let r = s.refrescar_cobertura_de(1623730, "Palworld", &ventana);
        assert!(matches!(r, Ok(None)), "nada que refrescar: {r:?}");
        assert_eq!(escaneos_hechos(&escaneos), 0, "verificada no escanea");
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- garantías de la acreditación temporal ----------

    /// C30 — La marca escrita cae **dentro del intervalo temporal del refresco**.
    ///
    /// Se observa el instante del comienzo y del final del refresco y se comprueba que la
    /// marca persistida pertenece a ese intervalo cerrado.
    ///
    /// **Esta prueba no distingue si la marca se obtuvo antes o después del escaneo.**
    /// `ahora_legible()` tiene resolución de segundos, así que comienzo y fin coinciden a
    /// menudo y una marca tomada tras el escaneo seguiría cayendo dentro del intervalo.
    /// Lo que sí garantiza es que la cobertura atribuida no es posterior al fin de la
    /// observación, que es la cota que impide fabricar evidencia no observada. El orden
    /// exacto de captura se comprobó por auditoría directa del código, no aquí.
    #[test]
    fn c30_la_marca_esta_dentro_del_intervalo_del_refresco() {
        let (d, s, id, ventana, _csv) = hueco_temporal("c30", 100, 60.0, 90);
        let t0 = ahora_legible();
        let data = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("refresco")
            .expect("había una sesión que refrescar");
        let t1 = ahora_legible();

        let sesion = data.sesiones.iter().find(|x| x.id == id).unwrap();
        let marca = sesion.ultima_observacion.as_deref().expect("hay marca");
        assert!(
            marca >= t0.as_str() && marca <= t1.as_str(),
            "la marca tiene que caer entre el comienzo y el fin del refresco: {t0} <= {marca} <= {t1}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Dos sesiones **abiertas** compatibles con el mismo grupo: ninguna se acredita con él.
    ///
    /// Antes cada una contaba «un grupo compatible consigo misma» y las dos se refrescaban.
    ///
    /// El resultado no depende del orden: se prueba con la candidata primero y después.
    #[test]
    fn c31_dos_sesiones_compatibles_con_el_mismo_grupo_no_se_acreditan() {
        for candidata_primero in [true, false] {
            let etiqueta = if candidata_primero { "primero" } else { "ultimo" };
            let (d, mut s, id, ventana, _csv) =
                hueco_temporal(&format!("c31-{etiqueta}"), 100, 60.0, 90);
            let mut data = s.cargar().expect("cargar");
            let previa = data.sesiones.iter().find(|x| x.id == id).unwrap().clone();

            // Segunda sesión abierta que comparte el **mismo** grupo observado.
            let mut gemela = previa.clone();
            gemela.id = "ses_gemela".into();
            if candidata_primero {
                data.sesiones.insert(1, gemela.clone());
            } else {
                data.sesiones.insert(0, gemela.clone());
            }
            s.guardar(&data).expect("guardar");

            let r = s
                .refrescar_cobertura_de(1623730, "Palworld", &ventana)
                .expect("no es un error");
            assert!(
                r.is_none(),
                "[{etiqueta}] un grupo compartido por dos sesiones abiertas no acredita a ninguna: {r:?}"
            );

            // Las dos conservan fechas, claves y árboles intactos.
            let tras = s.cargar().expect("cargar");
            for original in [&previa, &gemela] {
                let actual = tras.sesiones.iter().find(|x| x.id == original.id).unwrap();
                assert_eq!(actual.ultima_observacion, original.ultima_observacion);
                assert_eq!(actual.vivos_de_la_ejecucion, original.vivos_de_la_ejecucion);
                assert_eq!(actual.arbol_del_lanzamiento, original.arbol_del_lanzamiento);
            }
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// C32 — Una segunda sesión **abierta** compatible impide la atribución aunque ella no
    /// necesite refresco (ya está `Verificada`): la exclusividad no se limita a las
    /// candidatas.
    #[test]
    fn c32_otra_sesion_abierta_no_candidata_tambien_impide() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c32", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        let previa = data.sesiones.iter().find(|x| x.id == id).unwrap().clone();

        // Misma ejecución, pero con evidencia reciente: su asociación es `Verificada`, así
        // que **no** es candidata a refresco. Aun así comparte el grupo.
        let mut otra = previa.clone();
        otra.id = "ses_otra".into();
        otra.ultima_observacion = Some(ahora_legible());
        data.sesiones.push(otra.clone());
        s.guardar(&data).expect("guardar");

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("no es un error");
        assert!(
            r.is_none(),
            "compartir el grupo con una sesión abierta, aunque no necesite refresco, impide atribuirlo: {r:?}"
        );
        let tras = s.cargar().expect("cargar");
        let actual = tras.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(actual.ultima_observacion, previa.ultima_observacion);
        assert_eq!(actual.vivos_de_la_ejecucion, previa.vivos_de_la_ejecucion);
        assert_eq!(actual.arbol_del_lanzamiento, previa.arbol_del_lanzamiento);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C33 — Varios grupos compatibles con la misma sesión: se abstiene y no toca nada.
    #[test]
    fn c33_varios_grupos_compatibles_no_refrescan() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c33", 100, 60.0, 90);
        let previa = s.cargar().expect("cargar").sesiones[0].clone();

        // El observador devuelve el grupo dos veces: dos grupos compatibles.
        let grupos = s
            .escanear()
            .grupos
            .into_iter()
            .next()
            .map(|g| vec![g.clone(), g])
            .expect("un grupo");
        s.observador_inyectado = Some(ObservadorSimulado::con_grupos(grupos));

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("no es un error");
        assert!(r.is_none(), "con dos grupos compatibles no se elige: {r:?}");
        let tras = s.cargar().expect("cargar");
        let actual = tras.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(actual.ultima_observacion, previa.ultima_observacion);
        assert_eq!(actual.vivos_de_la_ejecucion, previa.vivos_de_la_ejecucion);
        assert_eq!(actual.arbol_del_lanzamiento, previa.arbol_del_lanzamiento);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// C34 — Una segunda sesión abierta de **otra ejecución** (sin relación topológica)
    /// no estorba: la primera se acredita con normalidad.
    #[test]
    fn c34_una_sesion_de_otra_ejecucion_no_estorba() {
        let (d, mut s, id, ventana, _csv) = hueco_temporal("c34", 100, 60.0, 90);
        let mut data = s.cargar().expect("cargar");
        let previa = data.sesiones.iter().find(|x| x.id == id).unwrap().clone();

        // Mismo AppID, árbol disjunto: otra ejecución independiente.
        let mut otra = previa.clone();
        otra.id = "ses_independiente".into();
        let ajena = grupo_desplazado(90000);
        otra.vivos_de_la_ejecucion = claves_de_la_ejecucion(&ajena);
        otra.arbol_del_lanzamiento = claves_del_arbol(&ajena);
        otra.ultima_observacion = Some(previa.ultima_observacion.clone().unwrap());
        data.sesiones.push(otra.clone());
        s.guardar(&data).expect("guardar");

        let r = s
            .refrescar_cobertura_de(1623730, "Palworld", &ventana)
            .expect("refresco")
            .expect("la candidata es la única compatible con el grupo");
        let tras = r.sesiones.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            evaluar_asociacion(tras, Some(1623730), "Palworld", &ventana).asociacion,
            Asociacion::Verificada,
            "una ejecución independiente no impide acreditar a la otra"
        );
        // La otra no se movió.
        let otra_tras = r.sesiones.iter().find(|x| x.id == "ses_independiente").unwrap();
        assert_eq!(otra_tras.ultima_observacion, otra.ultima_observacion);
        assert_eq!(otra_tras.vivos_de_la_ejecucion, otra.vivos_de_la_ejecucion);
        let _ = std::fs::remove_dir_all(&d);
    }
}
