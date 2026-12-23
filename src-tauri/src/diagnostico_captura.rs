//! Captura acotada del diagnóstico de procesos/sesiones (INC-07.A.5.2.B).
//!
//! Convive con el volcado histórico de [`crate::diagnostico_procesos`] (`volcar`/`Informe`),
//! que no cambia. Aquí está solo lo que aquél no puede acreditar: un sobre común por línea,
//! un ciclo de captura con inicio y fin verificables, contadores, y los seis bloques
//! aprobados (procedencia de nombres, identidad de la sesión, identidad conservada,
//! evaluación de asociación, acreditación de persistencia y ciclo de captura).
//!
//! Reglas que este módulo **no** cambia:
//! - apagado = coste cero: sin E/S, sin cerrojos, sin construir eventos;
//! - la E/S de diagnóstico nunca ocurre con un cerrojo de negocio tomado; los eventos se
//!   encolan y se vuelcan al soltarlo;
//! - el estado se inyecta; el entorno solo se lee en la activación (`activar_por_entorno`).

use std::io::Write;
use std::path::PathBuf;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, Mutex};

/// Variable exclusiva de la captura estructurada; no mezclar con el JSONL histórico.
pub const VARIABLE: &str = "THORIAPP_DIAGNOSTICO_CAPTURA";

/// Versión del sobre de captura. El validador rechaza cualquier otro.
pub const ESQUEMA_DE_CAPTURA: u32 = 1;

/// Procedencia de un nombre dentro del grupo (bloque 1).
///
/// Se construye **en el mismo paso** que inserta el nombre en el grupo, para no reconstruir
/// después lo que el grupo hizo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcedenciaDeNombre {
    pub nombre: String,
    /// `representante` | `miembro` | `duplicado_descartado`
    pub origen: &'static str,
    pub pid: u32,
    pub papel: Option<String>,
    pub duplicado_de: Option<u32>,
}

/// Qué papel ocupó un miembro del grupo (bloque 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PapelDeMiembro {
    pub pid: u32,
    pub papel: Option<String>,
    pub principal: bool,
}

/// Grupo de procesos con su procedencia de nombres y papeles, para el diagnóstico.
#[derive(Debug, Clone)]
pub struct GrupoDiagnosticado {
    pub indice: usize,
    pub principal: u32,
    pub miembros: Vec<u32>,
    pub papeles: Vec<PapelDeMiembro>,
    /// Nombres finales, en el mismo orden que `GrupoDeProcesos::nombres`.
    pub nombres: Vec<String>,
    pub nombre_elegido: Option<String>,
    pub procedencia_de_nombres: Vec<ProcedenciaDeNombre>,
}

/// Identidad observada, sin enriquecerla ni tocarla.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdentidadObservada {
    pub appid: Option<u32>,
    pub nombre_observado: Option<String>,
    pub nombre_comercial: Option<String>,
    pub origen: Option<String>,
    pub candidatos: Vec<u32>,
    pub evidencia: Vec<String>,
}

/// Identidad resuelta de una grabación (`Benchmark` → `Identidad`), ya resuelta por la
/// regla de producción (`evidencia_de_identidad_guardada`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentidadDeGrabacion {
    pub appid: Option<u32>,
    pub nombre: String,
    pub calidad: String,
    pub procedencia: String,
    pub appid_observado: Option<u32>,
    pub asociacion: Option<String>,
    pub pertenencia: String,
    pub acredita_appid: bool,
}

/// Evaluación ya hecha por la regla de producción (`evaluar_asociacion`), copiada sin
/// recalcular nada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluacionObservada {
    pub asociacion: String,
    pub impedimento: String,
    pub evidencia: String,
}

/// Una candidata evaluada dentro de una línea `asociacion`.
#[derive(Debug, Clone)]
pub struct CandidataDeAsociacion {
    pub sesion_id: String,
    pub tipo: String,
    pub identidad_efectiva: IdentidadObservada,
    pub evaluacion: EvaluacionObservada,
    pub fuerza: u8,
    pub elegida: bool,
}

/// Resultado agregado de la asociación (bloque 4).
#[derive(Debug, Clone)]
pub struct ResultadoDeAsociacion {
    pub asociacion: String,
    pub sesion_id: Option<String>,
    pub elegida: Option<String>,
    pub n_elegidas: usize,
    pub maxima: u8,
    pub ambigua: bool,
}

/// Evento de diagnóstico. Cada variante corresponde a uno de los bloques.
#[derive(Debug, Clone)]
pub enum Evento {
    /// Bloque 1: grupo de procesos con su procedencia de nombres.
    Escaneo {
        grupos_detalle: Vec<GrupoDiagnosticado>,
    },
    /// Bloque 2: sesión creada con la identidad propuesta, la ajustada y la devuelta.
    Sesion {
        sesion_id: String,
        fase: String,
        operacion_id: String,
        identidad_1: IdentidadObservada,
        identidad_2: IdentidadObservada,
        identidad_3: IdentidadObservada,
        identidad_cambiada: bool,
    },
    /// Bloque 3: identidad conservada tras un refresco (ordinario o de guardado).
    Refresco {
        sesion_id: String,
        operacion_id: String,
        origen_cambio: String,
        identidad_antes: IdentidadObservada,
        identidad_despues: IdentidadObservada,
        identidad_cambiada: bool,
        ultima_observacion_antes: Option<String>,
        ultima_observacion_despues: Option<String>,
    },
    /// Bloque 4: evaluación de asociación realmente utilizada.
    Asociacion {
        fase: String,
        operacion_id: String,
        entrada_appid: u32,
        entrada_nombre: String,
        entrada_ventana_inicio: Option<String>,
        entrada_ventana_fin: Option<String>,
        candidatas: Vec<CandidataDeAsociacion>,
        resultado: ResultadoDeAsociacion,
    },
    /// Bloque 4: el almacén de sesiones no se pudo leer (distinto de «no hay sesión»).
    LecturaFallida {
        operacion_id: String,
        error: String,
        entrada_appid: u32,
        entrada_nombre: String,
    },
    /// Bloque 5: acreditación y resultado real de la persistencia.
    Acreditacion {
        operacion_id: String,
        benchmark_id: String,
        fase: String,
        appid_entrada: u32,
        identidad_efectiva: IdentidadDeGrabacion,
        appid_final: u32,
        benchmarks_escrito: bool,
        sesion_id: Option<String>,
        sesion_encontrada: Option<bool>,
        grabacion_ya_presente: Option<bool>,
        sesiones_escrito: Option<bool>,
        anotacion_resultado: String,
        error_persistencia: Option<String>,
    },
}

impl Evento {
    /// `nota` con la que se escribe esta línea. Una de las del contrato.
    pub fn nota(&self) -> &'static str {
        match self {
            Evento::Escaneo { .. } => "escaneo",
            Evento::Sesion { .. } => "sesion",
            Evento::Refresco { .. } => "refresco",
            Evento::Asociacion { .. } => "asociacion",
            Evento::LecturaFallida { .. } => "lectura_fallida",
            Evento::Acreditacion { .. } => "acreditacion",
        }
    }

    /// `operacion_id` del evento, cuando lo lleva.
    pub fn operacion_id(&self) -> Option<&str> {
        match self {
            Evento::Escaneo { .. } => None,
            Evento::Sesion { operacion_id, .. }
            | Evento::Refresco { operacion_id, .. }
            | Evento::Asociacion { operacion_id, .. }
            | Evento::LecturaFallida { operacion_id, .. }
            | Evento::Acreditacion { operacion_id, .. } => Some(operacion_id),
        }
    }
}

/// Estado interno de la captura: TODO lo que decide la admisión, el encolado y el cierre.
///
/// Un **único** cerrojo (`estado`) protege la transición admisión → encolado → cierre, de
/// modo que no puede colarse un productor después de que el cierre empiece, ni perderse un
/// evento encolado antes de `captura_fin`. La E/S **no** ocurre bajo este cerrojo (B04).
#[derive(Debug, Default)]
struct EstadoInterno {
    seq: u64,
    intentados: u64,
    escritos: u64,
    errores_apertura: u64,
    errores_escritura: u64,
    abierta: bool,
    /// El cierre ha **empezado** (B03): desde aquí no se admite ningún productor nuevo.
    cerrando: bool,
    /// `captura_fin` ya escrita (o decidida sin escribir). No se acepta nada más.
    cerrada: bool,
    envenenada: bool,
    ts_apertura: Option<String>,
    /// Cola de eventos admitidos pendientes de escribir.
    cola: VecDeque<Pendiente>,
    /// Eventos descartados por saturación de la cola (B06). Saturación ⇒ incompleta.
    saturados: u64,
    descartados: u64,
    completa_final: bool,
}

/// Productores admitidos ahora mismo (para diagnosticar el cierre).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CuadroDeCierre {
    productores: u64,
    pendientes: usize,
    saturados: u64,
    descartados: u64,
    intentados: u64,
    escritos: u64,
    errores_apertura: u64,
    errores_escritura: u64,
    envenenada: bool,
}

/// Línea pendiente de escribirse a disco.
#[derive(Debug)]
struct Pendiente {
    evento: Evento,
    ts_hecho: String,
}

/// Límite de la cola de eventos pendientes (B06). Al superarlo se descarta el evento nuevo
/// y se anota la saturación: la captura nunca se declarará completa.
pub const LIMITE_DE_COLA: usize = 4096;

/// Estado de captura **inyectable** (no global en pruebas).
///
/// El cerrojo `estado` es el único del camino de encolado/cierre y **nunca** se tiene
/// mientras se hace E/S: el volcado copia el lote, suelta el cerrojo y escribe. El cerrojo
/// `salida` (también hoja) serializa los volcados entre sí para que el orden de líneas sea
/// el de `seq`, pero se toma **solo** fuera de `estado` y del cerrojo de negocio.
pub struct EstadoDeCaptura {
    ruta: PathBuf,
    captura_id: String,
    estado: Mutex<EstadoInterno>,
    salida: Mutex<()>,
    cierre: Mutex<()>,
    contador_operacion: AtomicU64,
    productores_activos: AtomicU64,
}

impl EstadoDeCaptura {
    /// Crea un estado de captura sobre `ruta`, con un `captura_id` propio
    /// (`{pid}-{epoch_millis}`, como en R1 §4.1).
    pub fn nuevo(ruta: PathBuf) -> Self {
        let pid = std::process::id();
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        Self::con_id(ruta, format!("{}-{}", pid, millis))
    }

    /// Crea un estado de captura con un `captura_id` explícito (pruebas deterministas).
    pub fn con_id(ruta: PathBuf, captura_id: String) -> Self {
        Self {
            ruta,
            captura_id,
            estado: Mutex::new(EstadoInterno::default()),
            salida: Mutex::new(()),
            cierre: Mutex::new(()),
            contador_operacion: AtomicU64::new(0),
            productores_activos: AtomicU64::new(0),
        }
    }

    /// Ruta del fichero de captura.
    #[cfg(test)]
    pub fn ruta(&self) -> &std::path::Path {
        &self.ruta
    }

    /// Identificador de la captura (el mismo en todas sus líneas).
    #[cfg(test)]
    pub fn captura_id(&self) -> &str {
        &self.captura_id
    }

    /// Siguiente número de operación (R08). Único aunque se repita el mismo id de sesión.
    pub fn siguiente_operacion(&self) -> u64 {
        self.contador_operacion.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Admite un productor (R04). Devuelve un guardia que lo libera al morir.
    ///
    /// B03: la admisión y el inicio del cierre se serializan bajo el mismo cerrojo. Si el
    /// cierre ya empezó, devuelve `None` y el llamador no debe producir eventos. El
    /// contador atómico se incrementa **dentro** del cerrojo, para que el cierre no pueda
    /// leer `0` mientras hay una admisión en vuelo.
    pub fn admitir_productor(&self) -> Option<GuardiaDeProductor<'_>> {
        let interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if interno.cerrando || interno.cerrada {
            return None;
        }
        self.productores_activos.fetch_add(1, Ordering::SeqCst);
        Some(GuardiaDeProductor { estado: self })
    }

    /// Productores admitidos en este instante.
    #[cfg(test)]
    pub fn productores_activos(&self) -> u64 {
        self.productores_activos.load(Ordering::SeqCst)
    }

    /// Encola un evento para escribirlo luego (fuera de cerrojos de negocio).
    ///
    /// B03/B06: bajo el cerrojo del estado se comprueba que la captura sigue abierta y que
    /// la cola no está saturada. Si el cierre ya empezó, o está cerrada o envenenada, el
    /// evento se cuenta como descartado; si la cola está llena se cuenta como saturado
    /// (⇒ la captura será `incompleta`). No hace E/S.
    fn encolar_admitido(&self, evento: Evento, ts_hecho: String) {
        let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if interno.cerrada || interno.cerrando || interno.envenenada {
            interno.descartados += 1;
            return;
        }
        if interno.cola.len() >= LIMITE_DE_COLA {
            interno.saturados += 1;
            return;
        }
        interno.cola.push_back(Pendiente { evento, ts_hecho });
    }

    // Adaptador de las pruebas históricas de la cola, no disponible en producción.
    #[cfg(test)]
    pub fn encolar(&self, evento: Evento, ts_hecho: String) {
        self.encolar_admitido(evento, ts_hecho);
    }

    #[cfg(test)]
    fn marcar_envenenada(&self) {
        let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        interno.envenenada = true;
    }

    /// Vacía la cola y la escribe a disco.
    ///
    /// B04: la E/S ocurre **fuera** del cerrojo del estado. El lote se copia y se saca del
    /// estado bajo el cerrojo; la escritura se hace después, serializada por `salida`.
    /// Debe llamarse **fuera** de `CERROJO_SESIONES`, `CERROJO_BENCHMARKS`,
    /// `CERROJO_DE_PASADAS` y `CERROJO_ALMACEN`.
    pub fn volcar_pendientes(&self) {
        // Serializa el orden de escritura entre volcados concurrentes sin tocar `estado`.
        let _orden = self.salida.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let lote: Vec<Pendiente> = {
                let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
                if interno.envenenada || interno.cerrada {
                    return;
                }
                if interno.cola.is_empty() {
                    return;
                }
                interno.cola.drain(..).collect()
            };
            // Primero la apertura si aún no se escribió.
            let mut abierta_ahora = false;
            {
                let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
                if !interno.abierta {
                    interno.abierta = true;
                    abierta_ahora = true;
                }
            }
            if abierta_ahora {
                let ts = ahora_utc_milisegundos();
                let ts_hecho = lote
                    .first()
                    .map(|p| p.ts_hecho.clone())
                    .unwrap_or_else(|| ts.clone());
                let linea = linea_de_captura(
                    &self.captura_id,
                    1,
                    &ts,
                    &ts_hecho,
                    "captura_inicio",
                    None,
                    &captura_json("abierta", 0, 0, 0, 0, None, None),
                );
                let r = escribir_linea(&self.ruta, &linea);
                let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
                if interno.seq == 0 {
                    interno.ts_apertura = Some(ts_hecho.clone());
                    interno.seq = 1;
                }
                interno.intentados += 1;
                contar_resultado(&mut interno, r);
            }
            for p in lote {
                let ts = ahora_utc_milisegundos();
                let (seq, linea) = {
                    let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
                    interno.seq += 1;
                    interno.intentados += 1;
                    let seq = interno.seq;
                    (
                        seq,
                        evento_a_json(&p.evento, &ts, &p.ts_hecho, seq, &self.captura_id),
                    )
                };
                let _ = seq;
                let r = escribir_linea(&self.ruta, &linea);
                let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
                contar_resultado(&mut interno, r);
            }
            // Si llegaron más mientras se escribía, se vuelve a drenar.
            let quedan = {
                let interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
                !interno.cola.is_empty() && !interno.cerrada && !interno.envenenada
            };
            if !quedan {
                return;
            }
        }
    }

    /// Cierra la captura y escribe `captura_fin` (R03/R04).
    ///
    /// B03/B05: la transición de estado y el volcado final están sincronizados. Primero se
    /// **prohíbe** la admisión y fija un corte conservador (`cerrando = true`).
    /// Se vuelca la cola anterior al corte. Si había productores activos, el cierre
    /// es incompleto aunque terminen durante el volcado; sus eventos tardíos se cuentan
    /// como descartados en memoria, sin reabrir el fichero. Se escribe la línea
    /// de fin, contando su resultado real en `intentados`/`escritos`/errores. Una captura
    /// con productores activos, pendientes, saturación, errores o envenenada nunca se
    /// declara `cerrada`.
    pub fn cerrar(&self) {
        let _cierre = self.cierre.lock().unwrap_or_else(|e| e.into_inner());
        // 1. Cerrar la admisión: ningún productor nuevo entra desde aquí.
        let productores_al_corte = {
            let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
            if interno.cerrada || interno.cerrando {
                return;
            }
            interno.cerrando = true;
            self.productores_activos.load(Ordering::SeqCst)
        };
        // 2. Vaciar lo admitido (E/S fuera del cerrojo de `estado`).
        self.volcar_pendientes();
        // 3. Bajo `salida` (hoja) y `estado`: decidir y escribir `captura_fin`.
        let _orden = self.salida.lock().unwrap_or_else(|e| e.into_inner());
        let cuadro = {
            let interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
            if interno.cerrada {
                return;
            }
            CuadroDeCierre {
                productores: productores_al_corte,
                pendientes: interno.cola.len(),
                saturados: interno.saturados,
                descartados: interno.descartados,
                intentados: interno.intentados,
                escritos: interno.escritos,
                errores_apertura: interno.errores_apertura,
                errores_escritura: interno.errores_escritura,
                envenenada: interno.envenenada,
            }
        };
        if !{
            let interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
            interno.abierta
        } {
            // Nunca se abrió: no se inventa una captura vacía.
            let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
            interno.cerrada = true;
            return;
        }
        let completa = cuadro.productores == 0
            && cuadro.pendientes == 0
            && cuadro.saturados == 0
            && cuadro.descartados == 0
            && cuadro.intentados == cuadro.escritos
            && cuadro.errores_apertura == 0
            && cuadro.errores_escritura == 0
            && !cuadro.envenenada;
        let estado_final = if completa { "cerrada" } else { "incompleta" };
        let (seq, ts_hecho) = {
            let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
            interno.seq += 1;
            interno.intentados += 1;
            let ts_hecho = interno
                .ts_apertura
                .clone()
                .unwrap_or_else(ahora_utc_milisegundos);
            (interno.seq, ts_hecho)
        };
        let ts = ahora_utc_milisegundos();
        let linea = linea_de_captura(
            &self.captura_id,
            seq,
            &ts,
            &ts_hecho,
            "captura_fin",
            None,
            &captura_json(
                estado_final,
                cuadro.intentados + 1,
                cuadro.escritos + 1,
                cuadro.errores_apertura,
                cuadro.errores_escritura,
                Some(cuadro.productores),
                Some((cuadro.saturados, cuadro.descartados, cuadro.pendientes)),
            ),
        );
        // B05: el resultado real de la escritura de `captura_fin` cuenta.
        let r = escribir_linea(&self.ruta, &linea);
        let mut interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        interno.completa_final = completa && r.is_ok();
        contar_resultado(&mut interno, r);
        interno.cerrada = true;
    }

    /// ¿Se cerró ya?
    #[cfg(test)]
    pub fn cerrada(&self) -> bool {
        self.estado
            .lock()
            .map(|i| i.cerrada)
            .unwrap_or(true)
    }

    /// Contadores observables `(intentados, escritos, errores_de_apertura, errores_de_escritura)`.
    #[cfg(test)]
    pub fn contadores(&self) -> (u64, u64, u64, u64) {
        match self.estado.lock() {
            Ok(i) => (
                i.intentados,
                i.escritos,
                i.errores_apertura,
                i.errores_escritura,
            ),
            Err(_) => (0, 0, 0, 0),
        }
    }

    /// Eventos descartados por saturación de la cola (B06).
    #[cfg(test)]
    pub fn saturados(&self) -> u64 {
        self.estado.lock().map(|i| i.saturados).unwrap_or(0)
    }

    /// Eventos rechazados por cierre o estado envenenado, incluso tras el corte.
    #[cfg(test)]
    pub fn descartados(&self) -> u64 {
        self.estado.lock().map(|i| i.descartados).unwrap_or(0)
    }

    /// Envenena el estado (usado por las pruebas de error de E/S interna y por el cierre).
    #[cfg(test)]
    pub fn marcar_envenenada_para_pruebas(&self) {
        self.marcar_envenenada();
    }

    /// `true` si el último cierre dejó la captura **completa**.
    #[cfg(test)]
    pub fn fue_completa(&self) -> bool {
        let interno = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        interno.cerrada && interno.completa_final
    }
}

/// Suma el resultado de una escritura a los contadores del estado interno.
fn contar_resultado(interno: &mut EstadoInterno, r: Result<(), TipoDeError>) {
    match r {
        Ok(()) => interno.escritos += 1,
        Err(TipoDeError::Apertura) => interno.errores_apertura += 1,
        Err(TipoDeError::Escritura) => interno.errores_escritura += 1,
    }
}

/// Guardia que libera un productor al morir (R04).
///
/// El productor se cuenta desde que entra en `paso`/`save_benchmark_con` hasta que sale,
/// sea cual sea el camino (incluido un `Err`).
pub struct GuardiaDeProductor<'a> {
    estado: &'a EstadoDeCaptura,
}

impl GuardiaDeProductor<'_> {
    pub fn encolar(&self, evento: Evento, ts_hecho: String) {
        self.estado.encolar_admitido(evento, ts_hecho);
    }

    pub fn siguiente_operacion(&self) -> u64 {
        self.estado.siguiente_operacion()
    }

    pub fn volcar_pendientes(&self) {
        self.estado.volcar_pendientes();
    }
}

impl Drop for GuardiaDeProductor<'_> {
    fn drop(&mut self) {
        self.estado
            .productores_activos
            .fetch_sub(1, Ordering::SeqCst);
    }
}

/// Error de escritura de una línea de captura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipoDeError {
    Apertura,
    Escritura,
}

/// Escribe una línea (con `\n`) en el fichero de captura.
fn escribir_linea(ruta: &std::path::Path, linea: &str) -> Result<(), TipoDeError> {
    #[cfg(test)]
    COMPROBAR_ESCRITURA.with(|c| { if let Some(comprobar) = c.get() { comprobar(); } });
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(ruta)
        .map_err(|e| {
            eprintln!("[diagnostico] no se pudo abrir {}: {}", ruta.display(), e);
            TipoDeError::Apertura
        })?;
    writeln!(f, "{}", linea).map_err(|e| {
        eprintln!(
            "[diagnostico] no se pudo escribir en {}: {}",
            ruta.display(),
            e
        );
        TipoDeError::Escritura
    })
}

/// Instante UTC en RFC3339 con milisegundos (`2026-12-22T12:54:00.123Z`).
///
/// Es el `ts` de emisión y, tomado en el punto del hecho, también el `ts_hecho`.
pub fn ahora_utc_milisegundos() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// Sobre común: `esquema`, `version_app`, `captura_id`, `seq`, `ts`, `ts_hecho`, `nota`,
/// `operacion_id` (si existe) y el cuerpo.
fn linea_de_captura(
    captura_id: &str,
    seq: u64,
    ts: &str,
    ts_hecho: &str,
    nota: &str,
    operacion_id: Option<&str>,
    cuerpo: &str,
) -> String {
    let mut s = String::with_capacity(512);
    s.push('{');
    s.push_str(&format!("\"esquema\":{},", ESQUEMA_DE_CAPTURA));
    s.push_str(&format!(
        "\"version_app\":{},",
        esc(env!("CARGO_PKG_VERSION"))
    ));
    s.push_str(&format!("\"captura_id\":{},", esc(captura_id)));
    s.push_str(&format!("\"seq\":{},", seq));
    s.push_str(&format!("\"ts\":{},", esc(ts)));
    s.push_str(&format!("\"ts_hecho\":{},", esc(ts_hecho)));
    s.push_str(&format!("\"nota\":{},", esc(nota)));
    if let Some(op) = operacion_id {
        s.push_str(&format!("\"operacion_id\":{},", esc(op)));
    }
    s.push_str(cuerpo);
    s.push('}');
    s
}

/// Cuerpo JSON del estado de captura (`captura_inicio`/`captura_fin`).
fn captura_json(
    estado: &str,
    intentados: u64,
    escritos: u64,
    errores_apertura: u64,
    errores_escritura: u64,
    productores: Option<u64>,
    perdidas: Option<(u64, u64, usize)>,
) -> String {
    let mut s = String::new();
    s.push_str(&format!("\"captura\":{{\"estado\":{},", esc(estado)));
    s.push_str(&format!("\"intentados\":{},", intentados));
    s.push_str(&format!("\"escritos\":{},", escritos));
    s.push_str(&format!(
        "\"errores\":{{\"apertura\":{},\"escritura\":{}}}",
        errores_apertura, errores_escritura
    ));
    if let Some(p) = productores {
        s.push_str(&format!(",\"productores_activos\":{}", p));
    }
    if let Some((saturados, descartados, pendientes)) = perdidas {
        s.push_str(&format!(",\"saturados\":{},\"descartados\":{},\"pendientes\":{}", saturados, descartados, pendientes));
    }
    s.push('}');
    s
}

fn identidad_json(i: &IdentidadObservada) -> String {
    let mut s = String::from("{");
    s.push_str(&format!("\"appid\":{},", num(i.appid.map(|a| a as u64))));
    s.push_str(&format!(
        "\"nombre_observado\":{},",
        opt(&i.nombre_observado)
    ));
    s.push_str(&format!(
        "\"nombre_comercial\":{},",
        opt(&i.nombre_comercial)
    ));
    s.push_str(&format!("\"origen\":{},", opt(&i.origen)));
    s.push_str(&format!("\"candidatos\":{},", lista_de_u32(&i.candidatos)));
    s.push_str(&format!("\"evidencia\":{}", lista_de_cadenas(&i.evidencia)));
    s.push('}');
    s
}

fn lista_de_u32(v: &[u32]) -> String {
    let cuerpo: Vec<String> = v.iter().map(|p| p.to_string()).collect();
    format!("[{}]", cuerpo.join(","))
}

fn lista_de_cadenas(v: &[String]) -> String {
    let cuerpo: Vec<String> = v.iter().map(|x| esc(x)).collect();
    format!("[{}]", cuerpo.join(","))
}

/// Serializa un evento en una línea JSON completa (con sobre).
fn evento_a_json(
    evento: &Evento,
    ts: &str,
    ts_hecho: &str,
    seq: u64,
    captura_id: &str,
) -> String {
    let op = evento.operacion_id();
    let cuerpo = match evento {
        Evento::Escaneo { grupos_detalle } => {
            let mut s = String::from("\"grupos_detalle\":[");
            for (i, g) in grupos_detalle.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&grupo_json(g));
            }
            s.push(']');
            s
        }
        Evento::Sesion {
            sesion_id,
            fase,
            identidad_1,
            identidad_2,
            identidad_3,
            identidad_cambiada,
            ..
        } => {
            let mut s = String::new();
            s.push_str(&format!("\"sesion_id\":{},", esc(sesion_id)));
            s.push_str(&format!("\"fase\":{},", esc(fase)));
            s.push_str(&format!("\"identidad_1\":{},", identidad_json(identidad_1)));
            s.push_str(&format!("\"identidad_2\":{},", identidad_json(identidad_2)));
            s.push_str(&format!("\"identidad_3\":{},", identidad_json(identidad_3)));
            s.push_str(&format!("\"identidad_cambiada\":{}", identidad_cambiada));
            s
        }
        Evento::Refresco {
            sesion_id,
            origen_cambio,
            identidad_antes,
            identidad_despues,
            identidad_cambiada,
            ultima_observacion_antes,
            ultima_observacion_despues,
            ..
        } => {
            let mut s = String::new();
            s.push_str(&format!("\"sesion_id\":{},", esc(sesion_id)));
            s.push_str(&format!("\"origen_cambio\":{},", esc(origen_cambio)));
            s.push_str(&format!(
                "\"identidad_antes\":{},",
                identidad_json(identidad_antes)
            ));
            s.push_str(&format!(
                "\"identidad_despues\":{},",
                identidad_json(identidad_despues)
            ));
            s.push_str(&format!("\"identidad_cambiada\":{},", identidad_cambiada));
            s.push_str(&format!(
                "\"ultima_observacion_antes\":{},",
                opt(ultima_observacion_antes)
            ));
            s.push_str(&format!(
                "\"ultima_observacion_despues\":{}",
                opt(ultima_observacion_despues)
            ));
            s
        }
        Evento::Asociacion {
            fase,
            entrada_appid,
            entrada_nombre,
            entrada_ventana_inicio,
            entrada_ventana_fin,
            candidatas,
            resultado,
            ..
        } => {
            let mut s = String::new();
            s.push_str(&format!("\"fase\":{},", esc(fase)));
            s.push_str(&format!("\"entrada\":{{\"appid\":{},", entrada_appid));
            s.push_str(&format!("\"nombre\":{},", esc(entrada_nombre)));
            s.push_str(&format!(
                "\"ventana\":{{\"inicio\":{},",
                opt(entrada_ventana_inicio)
            ));
            s.push_str(&format!("\"fin\":{}}}}},", opt(entrada_ventana_fin)));
            s.push_str("\"candidatas\":[");
            for (i, c) in candidatas.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&candidata_json(c));
            }
            s.push_str("],");
            s.push_str(&format!("\"resultado\":{}", resultado_json(resultado)));
            s
        }
        Evento::LecturaFallida {
            error,
            entrada_appid,
            entrada_nombre,
            ..
        } => {
            let mut s = String::new();
            s.push_str(&format!("\"error\":{},", esc(error)));
            s.push_str(&format!("\"entrada\":{{\"appid\":{},", entrada_appid));
            s.push_str(&format!("\"nombre\":{}}}", esc(entrada_nombre)));
            s
        }
        Evento::Acreditacion {
            benchmark_id,
            fase,
            appid_entrada,
            identidad_efectiva,
            appid_final,
            benchmarks_escrito,
            sesion_id,
            sesion_encontrada,
            grabacion_ya_presente,
            sesiones_escrito,
            anotacion_resultado,
            error_persistencia,
            ..
        } => {
            let mut s = String::new();
            s.push_str(&format!("\"benchmark_id\":{},", esc(benchmark_id)));
            s.push_str(&format!("\"fase\":{},", esc(fase)));
            s.push_str(&format!("\"appid_entrada\":{},", appid_entrada));
            s.push_str(&format!(
                "\"identidad_efectiva\":{},",
                identidad_grabacion_json(identidad_efectiva)
            ));
            s.push_str(&format!("\"appid_final\":{},", appid_final));
            s.push_str(&format!("\"benchmarks_escrito\":{},", benchmarks_escrito));
            s.push_str(&format!("\"sesion_id\":{},", opt(sesion_id)));
            s.push_str(&format!(
                "\"sesion_encontrada\":{},",
                booleano(*sesion_encontrada)
            ));
            s.push_str(&format!(
                "\"grabacion_ya_presente\":{},",
                booleano(*grabacion_ya_presente)
            ));
            s.push_str(&format!(
                "\"sesiones_escrito\":{},",
                booleano(*sesiones_escrito)
            ));
            s.push_str(&format!(
                "\"anotacion_resultado\":{},",
                esc(anotacion_resultado)
            ));
            s.push_str(&format!("\"error_persistencia\":{}", opt(error_persistencia)));
            s
        }
    };
    linea_de_captura(captura_id, seq, ts, ts_hecho, evento.nota(), op, &cuerpo)
}

fn grupo_json(g: &GrupoDiagnosticado) -> String {
    let mut s = String::from("{");
    s.push_str(&format!("\"indice\":{},", g.indice));
    s.push_str(&format!("\"principal\":{},", g.principal));
    s.push_str(&format!("\"miembros\":{},", lista_de_u32(&g.miembros)));
    s.push_str("\"papeles\":[");
    for (i, p) in g.papeles.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"pid\":{},\"papel\":{},\"principal\":{}}}",
            p.pid,
            opt(&p.papel),
            p.principal
        ));
    }
    s.push_str("],");
    s.push_str(&format!("\"nombres\":{},", lista_de_cadenas(&g.nombres)));
    s.push_str(&format!("\"nombre_elegido\":{},", opt(&g.nombre_elegido)));
    s.push_str("\"procedencia_de_nombres\":[");
    for (i, p) in g.procedencia_de_nombres.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"nombre\":{},\"origen\":{},\"pid\":{},\"papel\":{},\"duplicado_de\":{}}}",
            esc(&p.nombre),
            esc(p.origen),
            p.pid,
            opt(&p.papel),
            num(p.duplicado_de.map(|v| v as u64))
        ));
    }
    s.push_str("]}");
    s
}

fn candidata_json(c: &CandidataDeAsociacion) -> String {
    let mut s = String::from("{");
    s.push_str(&format!("\"sesion_id\":{},", esc(&c.sesion_id)));
    s.push_str(&format!("\"tipo\":{},", esc(&c.tipo)));
    s.push_str(&format!(
        "\"identidad_efectiva\":{},",
        identidad_json(&c.identidad_efectiva)
    ));
    s.push_str(&format!(
        "\"evaluacion\":{{\"asociacion\":{},\"impedimento\":{},\"evidencia\":{}}},",
        esc(&c.evaluacion.asociacion),
        esc(&c.evaluacion.impedimento),
        esc(&c.evaluacion.evidencia)
    ));
    s.push_str(&format!("\"fuerza\":{},", c.fuerza));
    s.push_str(&format!("\"elegida\":{}", c.elegida));
    s.push('}');
    s
}

fn resultado_json(r: &ResultadoDeAsociacion) -> String {
    let mut s = String::from("{");
    s.push_str(&format!("\"asociacion\":{},", esc(&r.asociacion)));
    s.push_str(&format!("\"sesion_id\":{},", opt(&r.sesion_id)));
    s.push_str(&format!("\"elegida\":{},", opt(&r.elegida)));
    s.push_str(&format!(
        "\"agregado\":{{\"n_elegidas\":{},\"maxima\":{},\"ambigua\":{}}}",
        r.n_elegidas, r.maxima, r.ambigua
    ));
    s.push('}');
    s
}

fn identidad_grabacion_json(i: &IdentidadDeGrabacion) -> String {
    let mut s = String::from("{");
    s.push_str(&format!("\"appid\":{},", num(i.appid.map(|a| a as u64))));
    s.push_str(&format!("\"nombre\":{},", esc(&i.nombre)));
    s.push_str(&format!("\"calidad\":{},", esc(&i.calidad)));
    s.push_str(&format!("\"procedencia\":{},", esc(&i.procedencia)));
    s.push_str(&format!(
        "\"appid_observado\":{},",
        num(i.appid_observado.map(|a| a as u64))
    ));
    s.push_str(&format!("\"asociacion\":{},", opt(&i.asociacion)));
    s.push_str(&format!("\"pertenencia\":{},", esc(&i.pertenencia)));
    s.push_str(&format!("\"acredita_appid\":{}", i.acredita_appid));
    s.push('}');
    s
}

fn num(v: Option<u64>) -> String {
    v.map(|x| x.to_string()).unwrap_or_else(|| "null".into())
}

fn booleano(v: Option<bool>) -> String {
    match v {
        Some(true) => "true".into(),
        Some(false) => "false".into(),
        None => "null".into(),
    }
}

fn opt(v: &Option<String>) -> String {
    v.as_deref().map(esc).unwrap_or_else(|| "null".into())
}

/// Escapa una cadena para JSON, incluidas comillas, barras y controles.
fn esc(v: &str) -> String {
    let mut o = String::with_capacity(v.len() + 2);
    o.push('"');
    for c in v.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

// Inyección local al hilo de prueba; no toca el entorno ni el OnceLock de producción.
#[cfg(test)]
thread_local! {
    static CAPTURA_PRUEBA: std::cell::RefCell<Option<Arc<EstadoDeCaptura>>> = const { std::cell::RefCell::new(None) };
    static COMPROBAR_ESCRITURA: std::cell::Cell<Option<fn()>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn con_captura_de_prueba<T>(captura: Arc<EstadoDeCaptura>, comprobar: fn(), f: impl FnOnce() -> T) -> T {
    struct Restaurar;
    impl Drop for Restaurar {
        fn drop(&mut self) {
            CAPTURA_PRUEBA.with(|c| { c.replace(None); });
            COMPROBAR_ESCRITURA.with(|c| c.set(None));
        }
    }
    CAPTURA_PRUEBA.with(|c| { assert!(c.borrow().is_none()); c.replace(Some(captura)); });
    COMPROBAR_ESCRITURA.with(|c| c.set(Some(comprobar)));
    let _restaurar = Restaurar;
    f()
}

/// Captura global del proceso, instanciada al activar el diagnóstico.
///
/// B01: **sin cerrojo** en el camino de apagado. `OnceLock` guarda la captura una sola vez
/// al activarla; `captura_activa()` es una carga atómica y devuelve `None` si no se activó.
/// No hay `Mutex` ni `LazyLock` que tomar en cada llamada de negocio cuando el diagnóstico
/// está apagado (coste cero: sin E/S, sin cerrojo, sin construir eventos).
///
/// En pruebas se usa una inyección local al hilo, sin modificar este global.
static CAPTURA_ACTIVA: OnceLock<Arc<EstadoDeCaptura>> = OnceLock::new();

/// Activa la captura global apuntando a la ruta de la variable de entorno.
///
/// Es la única lectura de THORIAPP_DIAGNOSTICO_CAPTURA.
/// Devuelve `true` si quedó activa.
pub fn activar_por_entorno() -> bool {
    let Some(ruta) = std::env::var(VARIABLE)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
    else {
        return false;
    };
    let estado = Arc::new(EstadoDeCaptura::nuevo(PathBuf::from(ruta)));
    CAPTURA_ACTIVA.set(estado).is_ok()
}

/// Estado de captura global, si está activo. `None` = diagnóstico apagado (coste cero).
///
/// B01: carga atómica de un `OnceLock`; no toma ningún cerrojo.
pub fn captura_activa() -> Option<Arc<EstadoDeCaptura>> {
    #[cfg(test)]
    if let Some(c) = CAPTURA_PRUEBA.with(|c| c.borrow().clone()) {
        return Some(c);
    }
    CAPTURA_ACTIVA.get().cloned()
}

/// Cierra la captura global, si la hubiera (llamado por `main.rs` en `RunEvent::Exit`).
pub fn cerrar_captura() {
    if let Some(estado) = CAPTURA_ACTIVA.get() {
        estado.cerrar();
    }
}

/// ¿Hay captura acotada activa? Comprobación barata (sin E/S, sin cerrojo, sin construir nada).
#[cfg(test)]
#[inline]
pub fn captura_encendida() -> bool {
    #[cfg(test)]
    if CAPTURA_PRUEBA.with(|c| c.borrow().is_some()) { return true; }
    CAPTURA_ACTIVA.get().is_some()
}
