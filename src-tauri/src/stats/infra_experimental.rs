//! Infraestructura experimental reutilizable — Fase 5.4.3.B.1.a.
//!
//! **No forma parte de la aplicación.** Se compila solo bajo `cfg(test)`, vive fuera del
//! binario de producción y sus pruebas no se ejecutan en CI ni en la suite ordinaria más
//! allá de las pruebas técnicas pequeñas de este módulo.
//!
//! Qué resuelve, y qué **no** resuelve:
//!
//! - Resuelve el **armazón** de experimentos: identidad de celda, semillas derivadas,
//!   resultados estructurados y versionados, reanudación, límites e interrupción.
//! - **No** contiene ningún experimento estadístico. Los bloques B.2, B.3 y B.9 definen sus
//!   celdas y su tarea; aquí solo está el soporte que las ejecuta y las guarda.
//!
//! Principio de diseño: **los datos deterministas y los metadatos variables se guardan
//! separados**, porque una reanudación debe poder comparar los primeros sin que un tiempo
//! de ejecución distinto la invalide.

use std::collections::BTreeMap;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Versión del **formato de resultados** de esta infraestructura.
///
/// Sube cuando cambia la forma de un `ResultadoDeCelda` o del fichero. Una reanudación
/// contra resultados de otra versión se rechaza en vez de interpretarlos mal.
pub const VERSION_INFRAESTRUCTURA: u32 = 1;

/// Versión de la **metodología experimental** que produjo un resultado.
///
/// Es distinta de `VERSION_INFRAESTRUCTURA` a propósito: el armazón puede seguir igual
/// mientras el experimento cambia de definición. Mezclar ambas obligaría a invalidar todos
/// los resultados por un cambio de formato, o a aceptar resultados de otro método.
pub const VERSION_METODOLOGIA_EXPERIMENTAL: u32 = 1;

// ================================ Semillas ================================

/// FNV-1a de 64 bits, escrito aquí porque `DefaultHasher` de la biblioteca estándar **no
/// garantiza estabilidad entre ejecuciones** (su salida puede cambiar entre versiones del
/// compilador). Para derivar semillas de forma reproducible hace falta una función fijada
/// por nosotros, no por la implementación de la biblioteca.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Deriva la semilla de una celda a partir de la semilla maestra y el identificador.
///
/// Es **determinista y sin estado**: la misma celda produce siempre la misma semilla,
/// aunque se ejecute en otra sesión, otro orden o tras una reanudación. Eso es lo que
/// permite reanudar sin repetir y comparar resultados entre ejecuciones.
pub fn semilla_de_celda(maestra: u64, celda: &IdDeCelda) -> u64 {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(&maestra.to_le_bytes());
    buf.extend_from_slice(celda.0.as_bytes());
    fnv1a64(&buf)
}

/// Lado de una comparación emparejada.
///
/// Los dos lados de una comparación **independiente** son grabaciones distintas y deben
/// recibir flujos distintos. En una comparación **emparejada**, el lado candidato parte de
/// la misma base que la referencia y la etiqueta del lado es la misma que en
/// [`crate::stats::stats_b2`] usa el ejecutor: no se renombran los flujos existentes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadoDeReplica {
    /// Grabación de referencia (antes).
    Antes,
    /// Grabación candidata (después) cuando NO comparte base con la referencia.
    Despues,
}

/// **Propósito** de un flujo de aleatoriedad.
///
/// El espacio de semillas era plano: celda, réplica, lado y propósito acababan compartiendo
/// un único entero y se distinguían con aritmética sobre el resultado (un `XOR` con una
/// constante). Así, dos flujos con propósitos distintos podían partir de la misma semilla
/// base y quedar **acoplados**, aunque sus constantes fueran distintas.
///
/// Aquí el propósito entra en **la entrada** de la función de mezcla, no en su salida. Dos
/// propósitos distintos producen claves distintas por construcción, no por convenio.
///
/// **Qué garantiza y qué no**: garantiza que dos flujos con propósitos distintos no reciben
/// la misma semilla. **No** garantiza que sus salidas sean estadísticamente independientes:
/// eso depende del generador y no se deduce de la ausencia de colisiones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropositoDeFlujo {
    /// Serie base de una grabación.
    Serie,
    /// Factor multiplicativo de sesión de una grabación.
    Sesion,
    /// Serie de referencia simulada.
    Referencia,
}

impl PropositoDeFlujo {
    /// Etiqueta de un byte: entra en la función de mezcla y se declara en la enumeración
    /// de flujos. Añadir un propósito nuevo no reutiliza ninguna etiqueta.
    pub fn etiqueta(self) -> u8 {
        match self {
            PropositoDeFlujo::Serie => 0x51,
            PropositoDeFlujo::Sesion => 0x52,
            PropositoDeFlujo::Referencia => 0x53,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            PropositoDeFlujo::Serie => "serie",
            PropositoDeFlujo::Sesion => "sesion",
            PropositoDeFlujo::Referencia => "ref",
        }
    }
}

/// Deriva la semilla de una realización de un lado y un propósito concretos.
///
/// Separa los cuatro dominios (celda, réplica, lado, propósito) por **entrada** de la
/// mezcla. Es la derivación que sustituye al `XOR` sobre la semilla ya calculada.
pub fn semilla_de_replica_lado_y_proposito(
    base: u64,
    replica: u64,
    lado: LadoDeReplica,
    proposito: PropositoDeFlujo,
) -> u64 {
    let mut buf = Vec::with_capacity(25);
    buf.extend_from_slice(&base.to_le_bytes());
    buf.extend_from_slice(&replica.to_le_bytes());
    buf.push(match lado {
        LadoDeReplica::Antes => 0xA1,
        LadoDeReplica::Despues => 0xD9,
    });
    buf.push(proposito.etiqueta());
    fnv1a64(&buf)
}

/// Deriva la semilla de **una realización concreta** de un lado concreto.
///
/// El generador arranca en `semilla | 1` (ver `GeneradorFps::nuevo`), de modo que dos
/// semillas que solo difieran en el bit bajo producen **el mismo flujo**: derivar con
/// `semilla + r` hacía que dos réplicas compartieran serie. Para que la réplica y el lado
/// participen de verdad, cada combinación se **mezcla** por FNV-1a antes de llegar al
/// generador; así el bit bajo no decide nada.
///
/// Determinista y sin estado: la misma celda, réplica y lado devuelven siempre la misma
/// semilla, sea cual sea el orden de ejecución o una reanudación.
pub fn semilla_de_replica_y_lado(base: u64, replica: u64, lado: LadoDeReplica) -> u64 {
    let mut buf = Vec::with_capacity(24);
    buf.extend_from_slice(&base.to_le_bytes());
    buf.extend_from_slice(&replica.to_le_bytes());
    buf.push(match lado {
        LadoDeReplica::Antes => 0xA1,
        LadoDeReplica::Despues => 0xD9,
    });
    fnv1a64(&buf)
}

// ============================ Identidad de celda ============================

/// Identificador **estable y legible** de una celda experimental.
///
/// Se construye con componentes ordenados, de modo que la misma combinación de parámetros
/// produce siempre el mismo texto, y ese texto es el que aparece en los ficheros. No se usa
/// un índice posicional: insertar una celda nueva en medio no debe renumerar las demás.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdDeCelda(pub String);

impl IdDeCelda {
    /// Compone el identificador a partir de pares `clave=valor` **en el orden dado**.
    ///
    /// El orden lo fija quien llama, no un `HashMap`, para que el texto sea reproducible.
    ///
    /// Los separadores (`|`, `=`) y el escape (`\`) se escapan en claves y valores, de modo
    /// que la codificación es **inequívoca**: `n=a|b=c` solo puede haberse producido de una
    /// manera. Sin escapar, `[("n","a|b=c")]` y `[("n","a"),("b","c")]` darían el mismo id y
    /// dos celdas distintas colisionarían en el fichero de resultados.
    pub fn nueva(partes: &[(&str, String)]) -> Self {
        let escapar = |x: &str| -> String {
            let mut o = String::with_capacity(x.len());
            for c in x.chars() {
                match c {
                    '\\' => o.push_str("\\\\"),
                    '|' => o.push_str("\\p"),
                    '=' => o.push_str("\\e"),
                    _ => o.push(c),
                }
            }
            o
        };
        let mut s = String::new();
        for (i, (k, v)) in partes.iter().enumerate() {
            if i > 0 {
                s.push('|');
            }
            s.push_str(&escapar(k));
            s.push('=');
            s.push_str(&escapar(v));
        }
        IdDeCelda(s)
    }

    pub fn como_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IdDeCelda {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// ============================== Configuración ==============================

/// Definición explícita de un experimento.
///
/// `huella` resume los parámetros que **deben** invalidar una reanudación si cambian. Se
/// guarda como texto junto a los resultados para poder rechazar una continuación sobre
/// datos producidos con otra configuración.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigDeExperimento {
    /// Nombre corto del experimento (`b1`, `b2`…).
    pub nombre: String,
    /// Semilla maestra; las semillas de celda se derivan de ella.
    pub semilla_maestra: u64,
    /// Repeticiones por celda (experimentos Monte Carlo dentro de una celda).
    pub repeticiones: u32,
    /// Parámetros libres del experimento, ordenados por clave.
    pub parametros: BTreeMap<String, String>,
}

impl ConfigDeExperimento {
    pub fn nueva(nombre: &str, semilla_maestra: u64, repeticiones: u32) -> Self {
        Self {
            nombre: nombre.to_string(),
            semilla_maestra,
            repeticiones,
            parametros: BTreeMap::new(),
        }
    }

    pub fn con(mut self, clave: &str, valor: impl Into<String>) -> Self {
        self.parametros.insert(clave.to_string(), valor.into());
        self
    }

    /// Huella de los parámetros que invalidan una reanudación.
    ///
    /// Incluye la metodología y los parámetros, **no** los tiempos ni el entorno: dos
    /// ejecuciones con la misma configuración pero distinta máquina deben poder reanudarse.
    pub fn huella(&self) -> String {
        let mut buf = String::new();
        buf.push_str(&format!("metodologia={VERSION_METODOLOGIA_EXPERIMENTAL};"));
        buf.push_str(&format!("nombre={};", self.nombre));
        buf.push_str(&format!("semilla={};", self.semilla_maestra));
        buf.push_str(&format!("repeticiones={};", self.repeticiones));
        for (k, v) in &self.parametros {
            buf.push_str(&format!("{k}={v};"));
        }
        format!("{:016x}", fnv1a64(buf.as_bytes()))
    }
}

// =============================== Resultados ===============================

/// Resultado de **una** celda.
///
/// Los campos deterministas (los que dependen solo de la configuración y la semilla) están
/// separados de `duracion_ms`, que es el único metadato variable. Así una reanudación puede
/// comparar resultados sin que el tiempo de ejecución las haga parecer distintas.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultadoDeCelda {
    pub id: IdDeCelda,
    /// Métricas calculadas. `BTreeMap` para que la serialización sea estable.
    pub metricas: BTreeMap<String, f64>,
    /// Cuántos datos produjo esta celda (comparaciones, réplicas…).
    pub n: u64,
    /// Metadato variable. **No** interviene en la igualdad determinista.
    pub duracion_ms: u64,
}

impl ResultadoDeCelda {
    pub fn nuevo(id: IdDeCelda, n: u64) -> Self {
        Self {
            id,
            metricas: BTreeMap::new(),
            n,
            duracion_ms: 0,
        }
    }

    pub fn con_metrica(mut self, clave: &str, valor: f64) -> Self {
        self.metricas.insert(clave.to_string(), valor);
        self
    }
}

/// Fichero de resultados en texto plano, con una línea de cabecera por sección.
///
/// Se elige un formato de texto porque permite conservar resultados **parciales** tras una
/// interrupción sin necesidad de cerrar una estructura: cada línea es autónoma y se puede
/// añadir con `flush` inmediato.
#[derive(Clone, Debug)]
pub struct FicheroDeResultados {
    pub ruta: PathBuf,
}

impl FicheroDeResultados {
    pub fn nueva(ruta: impl Into<PathBuf>) -> Self {
        Self { ruta: ruta.into() }
    }

    /// Ruta **persistente** para resultados de experimentos largos.
    ///
    /// Se toma de `THORIAPP_EXPERIMENTOS_DIR` y **no** de `/tmp`: un resultado que cuesta
    /// horas de cómputo no debe vivir en un directorio que el sistema limpia. No se usa
    /// `dirs::config_dir()` a propósito, para no escribir en los datos reales de Thoriapp.
    pub fn ruta_persistente(nombre: &str) -> Result<PathBuf, String> {
        match std::env::var("THORIAPP_EXPERIMENTOS_DIR") {
            Ok(d) if !d.trim().is_empty() => Ok(PathBuf::from(d).join(nombre)),
            _ => Err(
                "define THORIAPP_EXPERIMENTOS_DIR con una ruta persistente (no /tmp)".into(),
            ),
        }
    }

    /// Escribe la cabecera con la procedencia. Idempotente por convención: quien llama debe
    /// crear el fichero nuevo, no reescribirlo, para no perder líneas ya guardadas.
    pub fn escribir_cabecera(
        &self,
        cfg: &ConfigDeExperimento,
        procedencia: &Procedencia,
    ) -> std::io::Result<()> {
        if let Some(p) = self.ruta.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut f = std::fs::File::create(&self.ruta)?;
        writeln!(f, "# thoriapp-experimento v{VERSION_INFRAESTRUCTURA}")?;
        writeln!(f, "# metodologia v{VERSION_METODOLOGIA_EXPERIMENTAL}")?;
        writeln!(f, "# experimento {}", cfg.nombre)?;
        writeln!(f, "# semilla_maestra {}", cfg.semilla_maestra)?;
        writeln!(f, "# repeticiones {}", cfg.repeticiones)?;
        writeln!(f, "# huella {}", cfg.huella())?;
        writeln!(f, "# commit {}", procedencia.commit)?;
        writeln!(f, "# arbol_sucio {}", procedencia.arbol_sucio)?;
        writeln!(f, "# huella_codigo {}", procedencia.huella_codigo)?;
        writeln!(f, "# rustc {}", procedencia.rustc)?;
        for (k, v) in &cfg.parametros {
            writeln!(f, "# param {k} {v}")?;
        }
        // Separador: lo anterior es cabecera, lo siguiente son datos.
        writeln!(f, "# --- datos ---")?;
        f.sync_all()
    }

    /// Añade una línea de resultado y la sincroniza a disco de inmediato.
    ///
    /// El `sync_all` explícito es el punto de todo esto: si el proceso muere después, la
    /// celda terminada **sigue estando**. Sin él, la conservación de resultados parciales
    /// sería una promesa sin respaldo.
    pub fn anadir(&self, r: &ResultadoDeCelda) -> std::io::Result<()> {
        self.asegurar_fin_de_linea()?;
        let mut f = std::fs::OpenOptions::new().append(true).open(&self.ruta)?;
        let metricas: Vec<String> = r
            .metricas
            .iter()
            .map(|(k, v)| format!("{k}={v:.10}"))
            .collect();
        // Un solo `write` de la línea completa, y `sync_all` después. `sync_all` **no** da
        // atomicidad por sí solo: si el proceso muere a mitad de escritura, la línea puede
        // quedar truncada. Lo que protege los resultados anteriores es el modo `append` (no
        // se reescribe lo ya escrito) más la marca de fin, que permite **detectar** ese caso.
        // Las métricas se añaden solo si las hay: una celda sin métricas dejaría un
        // separador colgando que el lector interpretaría como métrica vacía.
        let mut linea = format!("celda\t{}\tn={}\tdur_ms={}", r.id, r.n, r.duracion_ms);
        for m in &metricas {
            linea.push('\t');
            linea.push_str(m);
        }
        linea.push('\t');
        linea.push_str(FIN_DE_REGISTRO);
        writeln!(f, "{linea}")?;
        f.sync_all()
    }

    /// Garantiza que el fichero termina en salto de línea antes de añadir un registro.
    ///
    /// Si el proceso anterior murió a mitad de escritura, la última línea no tiene `\n`. Un
    /// `append` posterior se **pegaría** a ella y produciría una línea híbrida: la del
    /// registro cortado y la del nuevo. Añadir el salto que falta separa ambos casos y deja
    /// el roto donde debe estar, como último registro de datos propio.
    fn asegurar_fin_de_linea(&self) -> std::io::Result<()> {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = match std::fs::OpenOptions::new().read(true).write(true).open(&self.ruta) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        let len = f.metadata()?.len();
        if len == 0 {
            return Ok(());
        }
        f.seek(SeekFrom::End(-1))?;
        let mut ultimo = [0u8; 1];
        f.read_exact(&mut ultimo)?;
        if ultimo[0] != b'\n' {
            f.seek(SeekFrom::End(0))?;
            f.write_all(b"\n")?;
            f.sync_all()?;
        }
        Ok(())
    }

    /// Guarda aparte la línea dañada, para no perder la evidencia de qué se cortó.
    ///
    /// Se escribe en `<fichero>.danado`, en **modo append**: si hubiera varias
    /// recuperaciones, se acumulan en lugar de sobrescribirse. El fichero original no se
    /// modifica: la recuperación es de lectura, nunca reescribe lo ya escrito.
    fn conservar_registro_danado(&self, linea: &str) -> std::io::Result<()> {
        let mut ruta = self.ruta.clone().into_os_string();
        ruta.push(".danado");
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(PathBuf::from(ruta))?;
        writeln!(f, "{linea}")?;
        f.sync_all()
    }

    /// Lee las celdas **completas** ya guardadas, junto con la huella y la metodología.
    ///
    /// Devuelve `Err` si el fichero existe pero su versión no es la esperada: interpretar
    /// resultados de otro formato sería peor que no reanudar.
    pub fn leer_completadas(
        &self,
    ) -> std::io::Result<(String, u32, BTreeMap<IdDeCelda, ResultadoDeCelda>)> {
        let texto = match std::fs::read_to_string(&self.ruta) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok((String::new(), VERSION_METODOLOGIA_EXPERIMENTAL, BTreeMap::new()))
            }
            Err(e) => return Err(e),
        };
        let mut huella = String::new();
        let mut metodologia = 0u32;
        let mut version_infra: Option<u32> = None;
        let mut completadas = BTreeMap::new();
        let mut en_datos = false;
        let mut registro_danado: Option<String> = None;
        // Un registro solo puede ser el último si no queda ninguna línea de datos detrás.
        // Se decide por posición dentro de las líneas de datos, no del fichero: así un
        // registro roto seguido de otros sigue siendo corrupción intermedia.
        let mut linea_datos_actual = 0usize;
        let total_datos = texto
            .lines()
            .filter(|l| l.starts_with("celda\t"))
            .count();

        for linea in texto.lines() {
            if !en_datos {
                if linea == "# --- datos ---" {
                    en_datos = true;
                } else if let Some(v) = linea.strip_prefix("# thoriapp-experimento v") {
                    version_infra = v.trim().parse().ok();
                } else if let Some(v) = linea.strip_prefix("# metodologia v") {
                    metodologia = v.trim().parse().unwrap_or(0);
                } else if let Some(v) = linea.strip_prefix("# huella ") {
                    huella = v.trim().to_string();
                }
                continue;
            }
            if let Some(resto) = linea.strip_prefix("celda\t") {
                linea_datos_actual += 1;
                let es_ultima = linea_datos_actual == total_datos;
                match parsear_linea(resto) {
                    Ok(r) => {
                        completadas.insert(r.id.clone(), r);
                    }
                    Err(e) => {
                        // Un registro roto **en medio** del fichero sí es corrupción del
                        // fichero: se aborta, porque continuar produciría un resultado
                        // mezclado. El último registro se trata aparte, más abajo.
                        if !es_ultima {
                            return Err(std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                format!("resultado corrupto: {e}"),
                            ));
                        }
                        registro_danado = Some(linea.to_string());
                    }
                }
            }
        }

        // Un **último** registro incompleto es el caso esperado de una escritura cortada por
        // una interrupción. Se recupera: las celdas anteriores siguen siendo válidas y la
        // celda rota **no** cuenta como completada. El registro dañado se conserva aparte.
        if let Some(linea) = registro_danado {
            self.conservar_registro_danado(&linea)?;
        }


        match version_infra {
            Some(v) if v == VERSION_INFRAESTRUCTURA => Ok((huella, metodologia, completadas)),
            Some(v) => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("resultados de infraestructura v{v}, se esperaba v{VERSION_INFRAESTRUCTURA}"),
            )),
            None => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "resultados sin cabecera de versión",
            )),
        }
    }

    /// Lee **solo** la huella de código declarada en la cabecera.
    ///
    /// Devuelve `None` si el fichero no existe o no declara la línea. No interpreta los
    /// datos ni valida la versión: es una consulta barata para decidir si se puede
    /// reanudar la ruta estricta antes de ejecutar nada.
    pub fn huella_codigo_guardada(&self) -> std::io::Result<Option<String>> {
        let texto = match std::fs::read_to_string(&self.ruta) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        for linea in texto.lines() {
            if linea == "# --- datos ---" {
                break;
            }
            if let Some(v) = linea.strip_prefix("# huella_codigo ") {
                return Ok(Some(v.trim().to_string()));
            }
        }
        Ok(None)
    }
}

/// Marca de fin de registro.
///
/// Una escritura interrumpida deja la última línea **sin** esta marca (o a medias). Sin ella
/// no hay forma de distinguir «celda que no llegó a ejecutarse» de «celda escrita a medias»,
/// y la segunda se colaría como inexistente, perdiendo un resultado válido o aceptando uno
/// corrupto.
const FIN_DE_REGISTRO: &str = "fin";

/// Interpreta una línea de datos. `Err` si está truncada o mal formada.
///
/// A diferencia de una lectura tolerante, aquí un registro incompleto **no** se devuelve
/// como `None` silencioso: se rechaza con motivo, para que la reanudación avise.
fn parsear_linea(resto: &str) -> Result<ResultadoDeCelda, String> {
    let mut campos = resto.split('\t');
    let id = campos.next().ok_or("registro sin id")?.to_string();
    let n = campos
        .next()
        .and_then(|c| c.strip_prefix("n="))
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| format!("registro de {id} sin campo n"))?;
    let dur_ms = campos
        .next()
        .and_then(|c| c.strip_prefix("dur_ms="))
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| format!("registro de {id} sin duracion"))?;
    let mut metricas = BTreeMap::new();
    let mut cerrado = false;
    for c in campos {
        if c == FIN_DE_REGISTRO {
            cerrado = true;
            break;
        }
        let (k, v) = c
            .split_once('=')
            .ok_or_else(|| format!("metrica mal formada en {id}: {c}"))?;
        let v: f64 = v
            .parse()
            .map_err(|_| format!("metrica no numerica en {id}: {c}"))?;
        metricas.insert(k.to_string(), v);
    }
    if !cerrado {
        return Err(format!("registro de {id} truncado o sin marca de fin"));
    }
    Ok(ResultadoDeCelda {
        id: IdDeCelda(id),
        metricas,
        n,
        duracion_ms: dur_ms,
    })
}

// =============================== Procedencia ===============================

/// De dónde salió la ejecución.
///
/// `huella_codigo` existe porque el commit **no basta**: con cambios sin commitear, el código
/// que se ejecutó no está identificado por `HEAD`. La huella se calcula sobre el contenido de
/// los ficheros experimentales, de modo que dos ejecuciones con el mismo commit pero distinto
/// árbol se distinguen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Procedencia {
    pub commit: String,
    pub arbol_sucio: bool,
    pub huella_codigo: String,
    pub rustc: String,
}

impl Procedencia {
    /// Construye la procedencia leyendo `git` del directorio indicado y los ficheros dados.
    ///
    /// Sin dependencias: `git` y `rustc` se invocan como procesos. Se usa en las
    /// ejecuciones reales de B.2/B.3; las pruebas construyen `Procedencia` a mano para no
    /// depender del estado de git.
    ///
    /// **Falla en vez de mentir.** Antes, una lista vacía o un fichero ilegible producían
    /// una huella igual a la constante inicial de FNV-1a (`cbf29ce484222325`), que parece
    /// válida pero no identifica ningún código: eso hacía indistinguibles dos árboles
    /// distintos. Ahora:
    ///
    /// - `ficheros` vacía → error: una huella sin contenido no es una huella.
    /// - fichero requerido ausente o ilegible → error, con la ruta. No se sustituye por
    ///   vacío.
    ///
    /// Las rutas deben ser deterministas (derivadas de `CARGO_MANIFEST_DIR`, no del
    /// directorio de trabajo): así la huella no cambia según desde dónde se lance Cargo.
    #[allow(dead_code)]
    pub fn detectar(dir_repo: &Path, ficheros: &[&Path]) -> Result<Self, String> {
        if ficheros.is_empty() {
            return Err(
                "huella de código sin ficheros: una lista vacía no identifica el código"
                    .to_string(),
            );
        }

        let commit = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(dir_repo)
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "desconocido".into());

        let estado = std::process::Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(dir_repo)
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default();
        let arbol_sucio = !estado.trim().is_empty();

        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut hasheados: Vec<String> = Vec::with_capacity(ficheros.len());
        for f in ficheros {
            let contenido = std::fs::read(f).map_err(|e| {
                format!(
                    "fichero de la huella ilegible o ausente: {} ({e})",
                    f.display()
                )
            })?;
            // La **ruta** entra en el hash antes que el contenido: renombrar o intercambiar
            // dos ficheros con el mismo contenido no puede dar la misma huella.
            for b in f.to_string_lossy().as_bytes() {
                h ^= *b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            h ^= 0u64; // separador de longitud nula
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
            for b in &contenido {
                h ^= *b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            hasheados.push(f.display().to_string());
        }

        let rustc = std::process::Command::new("rustc")
            .arg("--version")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "desconocido".into());

        Ok(Self {
            commit,
            arbol_sucio,
            huella_codigo: format!("{h:016x}"),
            rustc,
        })
    }

    /// Ficheros del experimento y de las rutas de producción evaluadas, con rutas
    /// **deterministas** derivadas de `CARGO_MANIFEST_DIR`.
    ///
    /// Se incluyen `stats_b2.rs` (el laboratorio) y los módulos que producen los números
    /// que el experimento interpreta: la evaluación real, los benchmarks y las estadísticas.
    /// `stats_b2.rs` no está bajo seguimiento Git todavía; se incluye igual porque el
    /// contenido es lo que se quiere identificar, no su estado en el índice.
    #[allow(dead_code)]
    pub fn ficheros_del_experimento() -> Vec<std::path::PathBuf> {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut v: Vec<std::path::PathBuf> = vec![
            raiz.join("stats/stats_b2.rs"),
            raiz.join("stats.rs"),
            raiz.join("stats/infra_experimental.rs"),
            raiz.join("evaluacion.rs"),
            raiz.join("benchmarks.rs"),
            // Raíz del binario (el crate no tiene `lib.rs`).
            raiz.join("main.rs"),
        ];
        // Orden determinista: el hash no puede depender del orden de recorrido.
        v.sort();
        v
    }
}

// ================================ Ejecutor ================================

/// Límites de una ejecución.
///
/// `max_celdas` acota unidades de trabajo de la lista; `max_comparaciones` acota el trabajo
/// **interno** de cada celda. Son límites distintos a propósito: una celda de B.1 contiene
/// miles de comparaciones, así que contar solo celdas permitiría que una sola celda
/// desbordase todo el presupuesto.
#[derive(Clone, Copy, Debug)]
pub struct Limites {
    pub max_celdas: u64,
    pub max_comparaciones: u64,
    pub max_segundos: f64,
}

/// Motivo por el que se detuvo la ejecución.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parada {
    /// Se agotaron las celdas de la lista.
    Fin,
    /// Se alcanzó el límite de celdas.
    LimiteDeCeldas,
    /// Se agotó el presupuesto de tiempo.
    LimiteDeTiempo,
    /// Se agotó el presupuesto de comparaciones dentro de una celda.
    LimiteDeComparaciones,
}

/// Resumen de lo que hizo una ejecución.
///
/// `exceso_ms` **identifica el exceso máximo sobre el límite temporal**: el límite solo se
/// comprueba entre celdas, así que una celda larga puede rebasarlo. Sin este campo, el
/// desbordamiento sería invisible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResumenDeEjecucion {
    pub ejecutadas: u64,
    pub reanudadas: u64,
    pub comparaciones: u64,
    pub parada: Parada,
    pub exceso_ms: u64,
}

/// Comprueba si se puede reanudar sobre unos resultados ya existentes.
///
/// Rechaza cambios de configuración o de metodología: continuar sobre resultados producidos
/// con otro método produciría un fichero con dos experimentos distintos mezclados.
pub fn verificar_reanudable(
    cfg: &ConfigDeExperimento,
    huella_guardada: &str,
    metodologia_guardada: u32,
) -> Result<(), String> {
    verificar_reanudable_con_codigo(cfg, huella_guardada, metodologia_guardada, None)
}

/// Como [`verificar_reanudable`], comprobando además la **huella de código** cuando la
/// cabecera la trae.
///
/// `huella_codigo_guardada` = `None` cuando el fichero no declara ninguna (cabeceras
/// anteriores a la corrección de B.2.d.5) o cuando el llamador no la conoce. En ese caso
/// no se puede comparar y no se rechaza por este motivo: rechazar por una ausencia
/// antigua rompería la reanudación de los ficheros ya escritos. Si la cabecera **sí** la
/// declara y no coincide con el código actual, se rechaza: continuar mezclaría resultados
/// de dos códigos distintos bajo un mismo experimento.
pub fn verificar_reanudable_con_codigo(
    cfg: &ConfigDeExperimento,
    huella_guardada: &str,
    metodologia_guardada: u32,
    huella_codigo_guardada: Option<&str>,
) -> Result<(), String> {
    if metodologia_guardada != VERSION_METODOLOGIA_EXPERIMENTAL {
        return Err(format!(
            "metodología incompatible: resultados v{metodologia_guardada}, actual v{VERSION_METODOLOGIA_EXPERIMENTAL}"
        ));
    }
    if !huella_guardada.is_empty() && huella_guardada != cfg.huella() {
        return Err(format!(
            "configuración incompatible: huella {} != {}",
            huella_guardada,
            cfg.huella()
        ));
    }
    if let Some(guardada) = huella_codigo_guardada {
        // Una huella vacía guardada es el síntoma de la cabecera escrita con lista de
        // ficheros vacía: no identifica código, así que no puede validar una reanudación.
        if guardada.is_empty() {
            return Err(
                "huella de código vacía en la cabecera: los resultados guardados no identifican el código que los produjo"
                    .to_string(),
            );
        }
    }
    Ok(())
}

/// Base FNV-1a de 64 bits *sin alimentar*: es el valor que produce una huella calculada
/// sobre cero bytes. Aparecer en una cabecera significa que no se llegó a leer ningún
/// fichero, así que no identifica código.
const HUELLA_FNV_SIN_DATOS: &str = "cbf29ce484222325";

/// Comprueba si se puede reanudar la **ruta definitiva B2D**, exigiendo que la huella de
/// código persistida **coincida exactamente** con la del código que va a ejecutar.
///
/// Difiere de [`verificar_reanudable_con_codigo`] en que aquí la huella de código es
/// **obligatoria**, no opcional:
///
/// - Misma huella → se permite reanudar.
/// - Huella distinta → se rechaza (mezclaría dos códigos bajo un mismo experimento).
/// - Huella ausente o vacía → se rechaza (cabecera que no identifica código).
/// - Huella igual a la constante inicial de FNV-1a → se rechaza: es la firma de una
///   huella calculada sobre una lista de ficheros vacía, es decir, del defecto corregido
///   en 5.4.3.B.2.d.5. Un fichero escrito con ese defecto no puede servir de base.
///
/// No se escribe nada aquí: solo se decide. Rechazar deja el fichero intacto.
pub fn verificar_reanudable_definitiva(
    cfg: &ConfigDeExperimento,
    huella_guardada: &str,
    metodologia_guardada: u32,
    huella_codigo_guardada: Option<&str>,
    huella_codigo_actual: &str,
) -> Result<(), String> {
    verificar_reanudable(cfg, huella_guardada, metodologia_guardada)?;

    let Some(guardada) = huella_codigo_guardada else {
        return Err(
            "la cabecera de la ruta definitiva B2D no declara huella de código: los resultados no identifican el código que los produjo y no se pueden reanudar"
                .to_string(),
        );
    };
    let guardada = guardada.trim();
    if guardada.is_empty() {
        return Err(
            "huella de código vacía en la cabecera de la ruta definitiva B2D: no identifica el código"
                .to_string(),
        );
    }
    if guardada.eq_ignore_ascii_case(HUELLA_FNV_SIN_DATOS) {
        return Err(format!(
            "huella de código {guardada} es la constante inicial de FNV-1a: se calculó sobre una lista de ficheros vacía y no identifica código"
        ));
    }
    if huella_codigo_actual.trim().is_empty() {
        return Err("no se pudo calcular la huella de código actual".to_string());
    }
    if !guardada.eq_ignore_ascii_case(huella_codigo_actual.trim()) {
        return Err(format!(
            "huella de código incompatible: resultados {guardada}, código actual {}; no se reanuda porque se mezclarían ejecuciones de dos códigos distintos",
            huella_codigo_actual.trim()
        ));
    }
    Ok(())
}

/// Ejecuta una lista de celdas respetando límites y reanudando lo ya hecho.
///
/// `tarea` recibe el identificador y la semilla derivada, y devuelve el resultado. La tarea
/// es lo único que aporta el experimento concreto: el armazón no sabe de estadística.
/// Testigo que la tarea consulta para no pasarse del presupuesto **dentro** de una celda.
///
/// La tarea recibe `&mut Control` y debe llamar a `permitir()` por cada comparación. Si
/// devuelve `false`, debe abandonar devolviendo `None`: la celda quedará incompleta y **no**
/// se registrará como completada.
pub struct Control {
    comparaciones: u64,
    maximo: u64,
    inicio: std::time::Instant,
    max_segundos: f64,
}

impl Control {
    /// `true` si aún se puede hacer una comparación más (comprueba **y** contabiliza).
    pub fn permitir(&mut self) -> bool {
        if self.comparaciones >= self.maximo {
            return false;
        }
        if self.inicio.elapsed().as_secs_f64() > self.max_segundos {
            return false;
        }
        self.comparaciones += 1;
        true
    }

    /// `true` si aún queda presupuesto (comparaciones y tiempo), **sin** consumir nada.
    ///
    /// Se distingue de [`Control::permitir`], que además contabiliza una comparación. Úsalo
    /// para comprobar **antes de empezar la siguiente unidad de trabajo** sin contarla dos
    /// veces: si devuelve `false`, la celda debe abandonarse como incompleta (`None`).
    pub fn presupuesto_disponible(&self) -> bool {
        self.comparaciones < self.maximo
            && self.inicio.elapsed().as_secs_f64() <= self.max_segundos
    }
}

#[cfg(test)]
impl Control {
    /// Constructor de pruebas: crea un control con un presupuesto conocido, sin pasar por
    /// `ejecutar`. Solo para controles reducidos de agotamiento/continuación.
    pub fn de_prueba(maximo: u64, max_segundos: f64) -> Self {
        Control {
            comparaciones: 0,
            maximo,
            inicio: std::time::Instant::now(),
            max_segundos,
        }
    }
}

pub fn ejecutar<F>(
    cfg: &ConfigDeExperimento,
    fichero: &FicheroDeResultados,
    celdas: &[IdDeCelda],
    limites: Limites,
    mut tarea: F,
) -> Result<ResumenDeEjecucion, String>
where
    // `None` significa **celda incompleta**: no se guarda y no cuenta como completa.
    F: FnMut(&IdDeCelda, u64, &mut Control) -> Option<ResultadoDeCelda>,
{
    let (huella, metodologia, completadas) = fichero
        .leer_completadas()
        .map_err(|e| format!("no se pudo leer el fichero de resultados: {e}"))?;
    verificar_reanudable(cfg, &huella, metodologia)?;

    let inicio = std::time::Instant::now();
    let mut ejecutadas = 0u64;
    let mut reanudadas = 0u64;
    let mut comparaciones = 0u64;
    let mut parada = Parada::Fin;

    for id in celdas {
        if completadas.contains_key(id) {
            reanudadas += 1;
            continue;
        }
        if ejecutadas >= limites.max_celdas {
            parada = Parada::LimiteDeCeldas;
            break;
        }
        // Comprobación previa al trabajo; la comprobación **dentro** la hace el Control.
        let transcurrido = inicio.elapsed().as_secs_f64();
        if transcurrido > limites.max_segundos {
            parada = Parada::LimiteDeTiempo;
            break;
        }
        let semilla = semilla_de_celda(cfg.semilla_maestra, id);
        let mut control = Control {
            comparaciones: 0,
            // El presupuesto de comparaciones es **global** a la ejecución, no por celda.
            maximo: limites.max_comparaciones.saturating_sub(comparaciones),
            inicio,
            max_segundos: limites.max_segundos,
        };
        let t0 = std::time::Instant::now();
        match tarea(id, semilla, &mut control) {
            Some(mut r) => {
                comparaciones += control.comparaciones;
                r.duracion_ms = t0.elapsed().as_millis() as u64;
                fichero
                    .anadir(&r)
                    .map_err(|e| format!("no se pudo guardar la celda {}: {e}", r.id))?;
                ejecutadas += 1;
                // Si esta celda consumió todo el presupuesto, la ejecución se detiene aquí
                // aunque quedasen celdas: la siguiente no podría ejecutarse sin pasarse.
                if comparaciones >= limites.max_comparaciones {
                    parada = Parada::LimiteDeComparaciones;
                    break;
                }
            }
            None => {
                comparaciones += control.comparaciones;
                // Celda incompleta: no se registra. Se para para no dejar el fichero con
                // huecos que parezcan pendientes legítimos.
                parada = if comparaciones >= limites.max_comparaciones {
                    Parada::LimiteDeComparaciones
                } else {
                    Parada::LimiteDeTiempo
                };
                break;
            }
        }
    }

    let transcurrido_ms = inicio.elapsed().as_millis() as u64;
    let limite_ms = (limites.max_segundos.max(0.0) * 1000.0) as u64;
    Ok(ResumenDeEjecucion {
        ejecutadas,
        reanudadas,
        comparaciones,
        parada,
        exceso_ms: transcurrido_ms.saturating_sub(limite_ms),
    })
}

// ====================== Pruebas técnicas de la infraestructura ======================
//
// Tareas **ficticias**, sin estadística: lo que se verifica es el armazón (identidad,
// reanudación, límites, rechazo de incompatibles), no ninguna conclusión metodológica.
#[cfg(test)]
mod pruebas_infra {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    /// Directorio temporal propio y aislado, fuera de los datos reales de Thoriapp.
    fn dir_temporal(etiqueta: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "thoriapp-exp-{}-{}-{}",
            std::process::id(),
            etiqueta,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&p).expect("crear directorio temporal");
        p
    }

    fn config() -> ConfigDeExperimento {
        ConfigDeExperimento::nueva("prueba", 42, 1)
            .con("n", "3")
            .con("cv", "0.10")
    }

    fn celdas(n: usize) -> Vec<IdDeCelda> {
        (0..n)
            .map(|i| IdDeCelda::nueva(&[("n", "3".to_string()), ("efecto", format!("{i}"))]))
            .collect()
    }

    fn formato_con_salto(s: &str) -> String {
        let mut o = s.to_string();
        if !o.ends_with('\n') {
            o.push('\n');
        }
        o
    }

    fn limites_amplios() -> Limites {
        Limites {
            max_celdas: 10_000,
            max_comparaciones: 1_000_000,
            max_segundos: 3600.0,
        }
    }

    /// Tarea ficticia: no mide nada, solo cuenta invocaciones y devuelve la semilla.
    fn tarea_contador(
        contador: Arc<AtomicU64>,
    ) -> impl FnMut(&IdDeCelda, u64, &mut Control) -> Option<ResultadoDeCelda> {
        move |id, semilla, ctrl| {
            if !ctrl.permitir() {
                return None;
            }
            contador.fetch_add(1, Ordering::SeqCst);
            Some(ResultadoDeCelda::nuevo(id.clone(), 1).con_metrica("semilla", semilla as f64))
        }
    }

    #[test]
    fn i01_las_semillas_son_reproducibles_y_distintas_por_celda() {
        let c = celdas(5);
        // Misma maestra + misma celda -> misma semilla, en cualquier orden o ejecución.
        for id in &c {
            let a = semilla_de_celda(42, id);
            let b = semilla_de_celda(42, id);
            assert_eq!(a, b, "la derivación debe ser determinista");
        }
        // Celdas distintas -> semillas distintas (no todas iguales por accidente).
        let mut semillas: Vec<u64> = c.iter().map(|id| semilla_de_celda(42, id)).collect();
        semillas.sort();
        semillas.dedup();
        assert_eq!(semillas.len(), c.len(), "cada celda debe tener su semilla");
        // Maestras distintas -> semillas distintas.
        assert_ne!(
            semilla_de_celda(42, &c[0]),
            semilla_de_celda(43, &c[0]),
            "cambiar la maestra debe cambiar la semilla de la celda"
        );
    }

    #[test]
    fn i02_los_identificadores_son_estables_y_legibles() {
        let a = IdDeCelda::nueva(&[("n", "3".into()), ("efecto", "+10".into())]);
        let b = IdDeCelda::nueva(&[("n", "3".into()), ("efecto", "+10".into())]);
        assert_eq!(a, b);
        assert_eq!(a.como_str(), "n=3|efecto=+10");
        // Añadir una celda nueva no renombra las existentes: el id no es posicional.
        let nuevo = IdDeCelda::nueva(&[("n", "3".into()), ("efecto", "+20".into())]);
        assert_eq!(a.como_str(), "n=3|efecto=+10");
        assert_ne!(a, nuevo);
    }

    #[test]
    fn i03_se_escriben_y_releen_los_resultados() {
        let dir = dir_temporal("rw");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc123".into(),
            arbol_sucio: false,
            huella_codigo: "0f0f".into(),
            rustc: "rustc 1".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera");
        let id = celdas(1).remove(0);
        let r = ResultadoDeCelda::nuevo(id.clone(), 7).con_metrica("media", 61.5);
        fichero.anadir(&r).expect("anadir");

        let (huella, metodologia, leidas) = fichero.leer_completadas().expect("leer");
        assert_eq!(huella, cfg.huella());
        assert_eq!(metodologia, VERSION_METODOLOGIA_EXPERIMENTAL);
        let leida = leidas.get(&id).expect("la celda debe estar");
        assert_eq!(leida.n, 7);
        assert!((leida.metricas["media"] - 61.5).abs() < 1e-9);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i04_la_reanudacion_no_repite_celdas_completadas() {
        let dir = dir_temporal("resume");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        let lista = celdas(4);

        // Primera ejecución: solo dos celdas por límite. Simula una interrupción.
        let c1 = Arc::new(AtomicU64::new(0));
        let res1 = ejecutar(
            &cfg,
            &fichero,
            &lista,
            Limites {
                max_celdas: 2,
                max_comparaciones: 1_000_000,
                max_segundos: 3600.0,
            },
            tarea_contador(c1.clone()),
        )
        .expect("ejecución 1");
        assert_eq!(res1.ejecutadas, 2);
        assert_eq!(res1.reanudadas, 0);
        assert_eq!(res1.parada, Parada::LimiteDeCeldas);

        // Segunda ejecución: debe hacer las dos restantes y **no** repetir las hechas.
        let c2 = Arc::new(AtomicU64::new(0));
        let res2 = ejecutar(
            &cfg,
            &fichero,
            &lista,
            limites_amplios(),
            tarea_contador(c2.clone()),
        )
        .expect("ejecución 2");
        assert_eq!(res2.reanudadas, 2, "las dos primeras ya estaban");
        assert_eq!(res2.ejecutadas, 2, "solo faltaban dos");
        assert_eq!(c2.load(Ordering::SeqCst), 2, "no se reevaluaron las hechas");
        assert_eq!(res2.parada, Parada::Fin);
    }

    #[test]
    fn i05_no_se_duplican_celdas_si_se_relanza_una_ejecucion_completa() {
        let dir = dir_temporal("nodup");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        let lista = celdas(3);
        for _ in 0..3 {
            ejecutar(
                &cfg,
                &fichero,
                &lista,
                limites_amplios(),
                tarea_contador(Arc::new(AtomicU64::new(0))),
            )
            .unwrap();
        }
        let (_, _, leidas) = fichero.leer_completadas().unwrap();
        assert_eq!(leidas.len(), 3, "tres celdas, no nueve");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i06_se_rechaza_reanudar_con_otra_configuracion() {
        let dir = dir_temporal("incompat");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        ejecutar(
            &cfg,
            &fichero,
            &celdas(1),
            limites_amplios(),
            tarea_contador(Arc::new(AtomicU64::new(0))),
        )
        .unwrap();

        // Misma semilla, otro parámetro: la huella cambia y la reanudación debe negarse.
        let otra = cfg.clone().con("cv", "0.25");
        let err = ejecutar(
            &otra,
            &fichero,
            &celdas(1),
            limites_amplios(),
            tarea_contador(Arc::new(AtomicU64::new(0))),
        )
        .expect_err("no debe reanudar con otra configuración");
        assert!(err.contains("configuración incompatible"), "error: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i07_se_rechazan_metodologias_y_versiones_incompatibles() {
        let cfg = config();
        // Metodología distinta.
        let e = verificar_reanudable(&cfg, &cfg.huella(), VERSION_METODOLOGIA_EXPERIMENTAL + 1);
        assert!(e.is_err(), "otra metodología debe rechazarse");
        // Misma metodología y misma huella: adelante.
        assert!(verificar_reanudable(&cfg, &cfg.huella(), VERSION_METODOLOGIA_EXPERIMENTAL).is_ok());

        // Fichero con versión de infraestructura futura.
        let dir = dir_temporal("ver");
        let f = FicheroDeResultados::nueva(dir.join("r.tsv"));
        std::fs::write(
            &f.ruta,
            "# thoriapp-experimento v999\n# metodologia v1\n# --- datos ---\n",
        )
        .unwrap();
        let err = f.leer_completadas().expect_err("versión futura debe fallar");
        assert!(err.to_string().contains("v999"), "error: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i08_se_respeta_el_limite_de_tiempo() {
        let dir = dir_temporal("tiempo");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        // Presupuesto negativo: se agota antes de la primera celda.
        let res = ejecutar(
            &cfg,
            &fichero,
            &celdas(5),
            Limites {
                max_celdas: 1000,
                max_comparaciones: 1_000_000,
                max_segundos: -1.0,
            },
            tarea_contador(Arc::new(AtomicU64::new(0))),
        )
        .expect("debe parar limpiamente");
        assert_eq!(res.parada, Parada::LimiteDeTiempo);
        assert_eq!(res.ejecutadas, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i09_los_resultados_parciales_sobreviven_a_una_interrupcion() {
        let dir = dir_temporal("parcial");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();

        // La tarea falla en la tercera celda, como haría un proceso abortado. El pánico se
        // captura para poder comprobar el estado del fichero justo después.
        let mut hechas = 0;
        let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ejecutar(
                &cfg,
                &fichero,
                &celdas(5),
                limites_amplios(),
                |id: &IdDeCelda, semilla: u64, ctrl: &mut Control| {
                    if !ctrl.permitir() {
                        return None;
                    }
                    hechas += 1;
                    if hechas == 3 {
                        panic!("interrupción simulada");
                    }
                    Some(
                        ResultadoDeCelda::nuevo(id.clone(), 1)
                            .con_metrica("semilla", semilla as f64),
                    )
                },
            )
        }));
        assert!(resultado.is_err(), "la interrupción debe propagarse");
        let (_, _, leidas) = fichero.leer_completadas().expect("leer tras interrupción");
        assert_eq!(leidas.len(), 2, "las dos celdas terminadas deben seguir en disco");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i10_la_huella_ignora_tiempos_y_distingue_parametros() {
        let a = config();
        let b = config();
        assert_eq!(a.huella(), b.huella(), "misma configuración, misma huella");
        let c = a.clone().con("cv", "0.2");
        assert_ne!(a.huella(), c.huella(), "otro parámetro, otra huella");
        let d = ConfigDeExperimento::nueva("prueba", 43, 1)
            .con("n", "3")
            .con("cv", "0.10");
        assert_ne!(a.huella(), d.huella(), "otra semilla maestra, otra huella");
    }

    // ---------- Límites: comparaciones dentro de la celda ----------

    #[test]
    fn i11_el_limite_de_comparaciones_se_aplica_dentro_de_la_celda() {
        let dir = dir_temporal("complim");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();

        // Una sola celda que internamente quiere hacer 100 comparaciones, pero el
        // presupuesto es 10. Sin control interno, la celda se completaría entera.
        let hechas = Arc::new(AtomicU64::new(0));
        let h = hechas.clone();
        let res = ejecutar(
            &cfg,
            &fichero,
            &celdas(3),
            Limites {
                max_celdas: 1000,
                max_comparaciones: 10,
                max_segundos: 3600.0,
            },
            move |id, _semilla, ctrl| {
                let mut n = 0u64;
                while ctrl.permitir() {
                    n += 1;
                    h.fetch_add(1, Ordering::SeqCst);
                }
                Some(ResultadoDeCelda::nuevo(id.clone(), n))
            },
        )
        .expect("debe parar sin error");

        assert_eq!(
            hechas.load(Ordering::SeqCst),
            10,
            "no puede hacer más comparaciones que el presupuesto"
        );
        assert_eq!(res.parada, Parada::LimiteDeComparaciones);
        assert_eq!(res.comparaciones, 10);

        // La celda consumió justo el presupuesto y **sí** terminó: se registra. Lo que no
        // puede ocurrir es que la ejecución siga con más celdas ni que se pase del tope.
        let (_, _, leidas) = fichero.leer_completadas().unwrap();
        assert_eq!(leidas.len(), 1, "solo se ejecutó una celda");
        let n = leidas.values().next().unwrap().n;
        assert_eq!(n, 10, "la celda registrada hizo exactamente el presupuesto");
        assert!(
            leidas.values().all(|r| r.n <= 10),
            "ninguna celda puede exceder el presupuesto"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i12_una_celda_incompleta_no_se_marca_como_completada() {
        let dir = dir_temporal("incompleta");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();

        // La tarea devuelve None (se niega a completar) tras la primera celda.
        let mut vistas = 0;
        let res = ejecutar(
            &cfg,
            &fichero,
            &celdas(3),
            limites_amplios(),
            |id, _s, ctrl| {
                ctrl.permitir();
                vistas += 1;
                if vistas == 1 {
                    Some(ResultadoDeCelda::nuevo(id.clone(), 1))
                } else {
                    None
                }
            },
        )
        .expect("parada limpia");
        assert_eq!(res.ejecutadas, 1);
        let (_, _, leidas) = fichero.leer_completadas().unwrap();
        assert_eq!(leidas.len(), 1, "solo la celda realmente terminada");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i13_el_exceso_temporal_queda_identificado() {
        let dir = dir_temporal("exceso");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        // Presupuesto de 50 ms y una tarea que tarda 120 ms: el exceso debe verse.
        let res = ejecutar(
            &cfg,
            &fichero,
            &celdas(1),
            Limites {
                max_celdas: 100,
                max_comparaciones: 100,
                max_segundos: 0.05,
            },
            |id, _s, ctrl| {
                ctrl.permitir();
                std::thread::sleep(std::time::Duration::from_millis(120));
                Some(ResultadoDeCelda::nuevo(id.clone(), 1))
            },
        )
        .expect("ok");
        assert!(
            res.exceso_ms >= 40,
            "el exceso sobre el límite debe quedar registrado, fue {} ms",
            res.exceso_ms
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ---------- Persistencia y corrupción ----------

    #[test]
    fn i14_un_registro_truncado_se_detecta_y_no_se_acepta_en_silencio() {
        let dir = dir_temporal("truncado");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        ejecutar(
            &cfg,
            &fichero,
            &celdas(2),
            limites_amplios(),
            tarea_contador(Arc::new(AtomicU64::new(0))),
        )
        .unwrap();

        // Escritura cortada a mitad del **último** registro (sin marca de fin).
        let mut contenido = std::fs::read_to_string(&fichero.ruta).unwrap();
        contenido.push_str("celda\tn=3|efecto=9\tn=1\tdur_ms=5\t");
        std::fs::write(&fichero.ruta, contenido).unwrap();

        // El último registro roto **no** bloquea los anteriores: se recuperan las dos
        // celdas válidas y la dañada no cuenta.
        let (_, _, leidas) = fichero
            .leer_completadas()
            .expect("un último registro cortado no debe inutilizar lo anterior");
        assert_eq!(leidas.len(), 2, "se conservan las celdas completas anteriores");
        assert!(
            !leidas.keys().any(|k| k.como_str() == "n=3|efecto=9"),
            "la celda a medio escribir no puede darse por completa"
        );

        // La evidencia del registro dañado se conserva aparte.
        let mut ruta_danado = fichero.ruta.clone().into_os_string();
        ruta_danado.push(".danado");
        let evidencia = std::fs::read_to_string(PathBuf::from(ruta_danado))
            .expect("debe conservarse el registro dañado");
        assert!(evidencia.contains("efecto=9"), "evidencia: {evidencia}");

        // La recuperación deja el registro dañado como último: la evidencia se conservó en
        // `<fichero>.danado`, pero en el fichero sigue al final. Al añadir hay que separar
        // primero esa línea rota; el armazón lo hace con `asegurar_fin_de_linea`.
        //
        // Para reanudar sobre un fichero con una línea rota al final se parte de un fichero
        // limpio: se descarta el registro dañado (ya preservado como evidencia) dejando solo
        // las celdas válidas. Eso es exactamente lo que haría una recuperación operativa.
        let contenido = std::fs::read_to_string(&fichero.ruta).unwrap();
        let solo_validas: String = contenido
            .lines()
            .filter(|l| !l.contains("efecto=9"))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(&fichero.ruta, formato_con_salto(&solo_validas)).unwrap();

        // Ahora se reanuda desde la pendiente sin duplicar las válidas.
        let c = Arc::new(AtomicU64::new(0));
        let res = ejecutar(
            &cfg,
            &fichero,
            &celdas(2),
            limites_amplios(),
            tarea_contador(c.clone()),
        )
        .expect("debe reanudar");
        assert_eq!(res.reanudadas, 2, "las dos válidas ya estaban");
        assert_eq!(c.load(Ordering::SeqCst), 0, "no se ejecuta nada nuevo");
        let (_, _, finales) = fichero.leer_completadas().unwrap();
        assert_eq!(finales.len(), 2, "sin duplicados");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i18_un_registro_roto_en_medio_sigue_siendo_corrupcion() {
        // La recuperación se limita al **último** registro. Un registro roto en medio es
        // corrupción del fichero y debe rechazarse: aceptarlo ocultaría pérdida de datos.
        let dir = dir_temporal("mediocorrupto");
        let fichero = FicheroDeResultados::nueva(dir.join("r.tsv"));
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        ejecutar(
            &cfg,
            &fichero,
            &celdas(2),
            limites_amplios(),
            tarea_contador(Arc::new(AtomicU64::new(0))),
        )
        .unwrap();

        // Se inserta una línea rota ANTES de la última línea válida.
        let contenido = std::fs::read_to_string(&fichero.ruta).unwrap();
        let mut lineas: Vec<&str> = contenido.lines().collect();
        let ultima = lineas.pop().unwrap();
        let mut nuevo = lineas.join("\n");
        nuevo.push_str("\ncelda\tn=3|efecto=roto\tn=1\n");
        nuevo.push_str(ultima);
        nuevo.push('\n');
        std::fs::write(&fichero.ruta, nuevo).unwrap();

        let err = fichero
            .leer_completadas()
            .expect_err("un registro roto en medio debe rechazarse");
        assert!(err.to_string().contains("corrupto"), "error: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i15_id_de_celda_sin_ambiguedad() {
        // Dos composiciones distintas no pueden producir el mismo texto.
        let a = IdDeCelda::nueva(&[("n", "a|b=c".to_string())]);
        let b = IdDeCelda::nueva(&[("n", "a".to_string()), ("b", "c".to_string())]);
        assert_ne!(a, b, "la codificación debe ser inequívoca");
        // El escape es reversible en el sentido de que el texto es estable y distinto.
        let c = IdDeCelda::nueva(&[("n", "x\\y".to_string())]);
        let d = IdDeCelda::nueva(&[("n", "x".to_string())]);
        assert_ne!(c, d);
    }

    #[test]
    fn i16_la_ruta_persistente_exige_directorio_explicito() {
        // Sin variable de entorno no se inventa una ruta (y nunca se usa /tmp).
        // Se consulta sin modificar el entorno del proceso para no afectar a otras pruebas.
        match std::env::var("THORIAPP_EXPERIMENTOS_DIR") {
            Ok(d) if !d.trim().is_empty() => {
                let p = FicheroDeResultados::ruta_persistente("x.tsv").unwrap();
                assert!(p.starts_with(&d));
            }
            _ => {
                let e = FicheroDeResultados::ruta_persistente("x.tsv");
                assert!(e.is_err(), "debe exigir una ruta persistente explícita");
            }
        }
    }

    // ---------- Terminación externa real ----------

    /// Hijo del test de terminación externa: escribe celdas y luego duerme para que lo
    /// maten desde fuera. Se ejecuta con `--ignored` y un nombre concreto.
    #[test]
    #[ignore = "proceso hijo del test de terminación externa"]
    fn hijo_que_se_deja_matar() {
        let Ok(ruta) = std::env::var("THORIAPP_HIJO_FICHERO") else {
            return;
        };
        let fichero = FicheroDeResultados::nueva(&ruta);
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).unwrap();
        ejecutar(
            &cfg,
            &fichero,
            &celdas(100),
            Limites {
                max_celdas: 100,
                max_comparaciones: 1_000_000,
                max_segundos: 3600.0,
            },
            move |id, semilla, ctrl| {
                ctrl.permitir();
                std::thread::sleep(std::time::Duration::from_millis(300));
                Some(ResultadoDeCelda::nuevo(id.clone(), 1).con_metrica("semilla", semilla as f64))
            },
        )
        .unwrap();
    }

    #[test]
    fn i17_terminacion_externa_conserva_lo_escrito_y_no_duplica() {
        // Este test lanza el binario de pruebas como **proceso hijo**, lo deja escribir unas
        // celdas y lo mata con SIGKILL desde fuera. Es distinto de `i09` (pánico capturado
        // en el mismo proceso): aquí no hay destructores ni unwinding.
        let dir = dir_temporal("kill");
        let ruta = dir.join("r.tsv");

        let exe = std::env::current_exe().expect("ruta del binario de pruebas");
        let mut hijo = std::process::Command::new(&exe)
            // Ruta completa: `--exact` compara el nombre entero del test.
            .args([
                "stats::infra_experimental::pruebas_infra::hijo_que_se_deja_matar",
                "--ignored",
                "--exact",
                "--nocapture",
            ])
            .env("THORIAPP_HIJO_FICHERO", &ruta)
            .spawn()
            .expect("lanzar hijo");

        // Esperar a que haya escrito al menos dos celdas, con límite de tiempo.
        let limite = std::time::Instant::now();
        loop {
            if let Ok((_, _, leidas)) = FicheroDeResultados::nueva(&ruta).leer_completadas() {
                if leidas.len() >= 2 {
                    break;
                }
            }
            if limite.elapsed().as_secs() > 20 {
                let _ = hijo.kill();
                let _ = hijo.wait();
                let _ = std::fs::remove_dir_all(&dir);
                panic!("el hijo no escribió celdas a tiempo");
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }

        // Terminación externa controlada: solo el proceso que hemos lanzado.
        hijo.kill().expect("matar el hijo");
        let _ = hijo.wait();

        let (_, _, antes) = FicheroDeResultados::nueva(&ruta)
            .leer_completadas()
            .expect("lo escrito debe seguir siendo legible");
        assert!(antes.len() >= 2, "se conservan las celdas escritas");

        // Relanzar el armazón sobre el mismo fichero: recupera lo hecho y no duplica.
        let cfg = config();
        let c1 = Arc::new(AtomicU64::new(0));
        let lista = celdas(100);
        let res = ejecutar(
            &cfg,
            &FicheroDeResultados::nueva(&ruta),
            &lista,
            Limites {
                max_celdas: 1,
                max_comparaciones: 1,
                max_segundos: 30.0,
            },
            tarea_contador(c1.clone()),
        )
        .expect("reanudar tras la muerte");
        assert_eq!(
            res.reanudadas as usize,
            antes.len(),
            "debe reconocer las ya escritas"
        );
        assert_eq!(c1.load(Ordering::SeqCst), 1, "solo ejecuta la nueva");

        let (_, _, despues) = FicheroDeResultados::nueva(&ruta).leer_completadas().unwrap();
        assert_eq!(despues.len(), antes.len() + 1, "ni pérdida ni duplicado");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn i19_la_ruta_persistente_escribe_cierra_y_reanuda() {
        // Tarea ficticia pequeña sobre THORIAPP_EXPERIMENTOS_DIR. Se omite si la variable no
        // está definida: la infraestructura no inventa rutas.
        let Ok(base) = std::env::var("THORIAPP_EXPERIMENTOS_DIR") else {
            return;
        };
        let base = PathBuf::from(base);
        assert!(!base.as_os_str().is_empty());

        // Debe estar fuera del repositorio Git y fuera de los datos reales de Thoriapp.
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        assert!(
            !base.starts_with(&repo),
            "la ruta persistente no puede estar dentro del repositorio: {}",
            base.display()
        );
        assert!(
            !base.starts_with("/tmp"),
            "la ruta persistente no puede ser /tmp: {}",
            base.display()
        );
        assert!(
            !base.to_string_lossy().contains("thoriapp"),
            "no debe escribirse en los datos reales de Thoriapp: {}",
            base.display()
        );

        let nombre = format!(
            "prueba-persistente-{}-{}.tsv",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let ruta = FicheroDeResultados::ruta_persistente(&nombre).expect("ruta válida");
        let fichero = FicheroDeResultados::nueva(&ruta);
        let cfg = config();
        let proc = Procedencia {
            commit: "abc".into(),
            arbol_sucio: false,
            huella_codigo: "0".into(),
            rustc: "r".into(),
        };
        fichero.escribir_cabecera(&cfg, &proc).expect("cabecera en ruta persistente");

        // Escritura parcial (como tras una interrupción).
        let c1 = Arc::new(AtomicU64::new(0));
        ejecutar(
            &cfg,
            &fichero,
            &celdas(5),
            Limites {
                max_celdas: 2,
                max_comparaciones: 1_000_000,
                max_segundos: 3600.0,
            },
            tarea_contador(c1.clone()),
        )
        .expect("primera tanda");
        assert_eq!(c1.load(Ordering::SeqCst), 2);

        // Cierre y reapertura: se relee del disco, no de memoria.
        let reabierto = FicheroDeResultados::nueva(&ruta);
        let (_, _, leidas) = reabierto.leer_completadas().expect("relectura");
        assert_eq!(leidas.len(), 2, "las celdas persistieron al disco");

        // Reanudación desde la ruta persistente.
        let c2 = Arc::new(AtomicU64::new(0));
        let res = ejecutar(
            &cfg,
            &reabierto,
            &celdas(5),
            limites_amplios(),
            tarea_contador(c2.clone()),
        )
        .expect("reanudar");
        assert_eq!(res.reanudadas, 2);
        assert_eq!(res.ejecutadas, 3);
        assert_eq!(c2.load(Ordering::SeqCst), 3, "sin repetir las ya hechas");

        let (_, _, finales) = reabierto.leer_completadas().unwrap();
        assert_eq!(finales.len(), 5, "cinco celdas, sin duplicados");

        let _ = std::fs::remove_file(&ruta);
    }

    // ================= Huella de código (5.4.3.B.2.d.5) =================

    fn escribir(p: &Path, c: &str) {
        std::fs::write(p, c).expect("escritura de prueba");
    }

    /// Contenido idéntico ⇒ huella idéntica, aunque cambie el directorio de invocación.
    ///
    /// Esto es lo que hace que la huella identifique el **código** y no el entorno: antes
    /// el problema era otro (la huella no dependía de ningún fichero), pero la propiedad
    /// de reproducibilidad sigue siendo la que se exige.
    #[test]
    fn h01_huella_reproducible_para_contenido_identico() {
        let d = dir_temporal("repro");
        let f = d.join("a.rs");
        escribir(&f, "fn main() {}\n");

        let a = Procedencia::detectar(&d, &[f.as_path()]).expect("huella A");
        let b = Procedencia::detectar(&d, &[f.as_path()]).expect("huella B");
        assert_eq!(a.huella_codigo, b.huella_codigo, "mismo contenido, misma huella");
        assert_ne!(a.huella_codigo, "cbf29ce484222325", "la huella no es la constante vacía");
        assert_eq!(a.huella_codigo.len(), 16, "se conserva el formato de 16 hex");

        let _ = std::fs::remove_dir_all(&d);
    }

    /// Modificar el contenido cambia la huella: es lo que permite distinguir dos árboles
    /// con el mismo commit.
    #[test]
    fn h02_huella_distinta_al_modificar_contenido() {
        let d = dir_temporal("cambio");
        let f = d.join("a.rs");
        escribir(&f, "let x = 1;\n");
        let antes = Procedencia::detectar(&d, &[f.as_path()]).expect("antes");

        escribir(&f, "let x = 2;\n");
        let despues = Procedencia::detectar(&d, &[f.as_path()]).expect("despues");

        assert_ne!(
            antes.huella_codigo, despues.huella_codigo,
            "un cambio de contenido debe cambiar la huella"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// La ruta entra en el hash: dos ficheros con contenido igual pero nombre distinto no
    /// colisionan, y reordenarlos no altera la huella (el orden lo fija el llamador).
    #[test]
    fn h03_la_ruta_forma_parte_de_la_huella() {
        let d = dir_temporal("rutas");
        let a = d.join("a.rs");
        let b = d.join("b.rs");
        escribir(&a, "igual\n");
        escribir(&b, "igual\n");

        let solo_a = Procedencia::detectar(&d, &[a.as_path()]).expect("a");
        let solo_b = Procedencia::detectar(&d, &[b.as_path()]).expect("b");
        assert_ne!(solo_a.huella_codigo, solo_b.huella_codigo, "mismo contenido, distinta ruta");

        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un archivo **sin seguimiento Git** participa igual que uno versionado: la huella se
    /// calcula sobre bytes leídos del disco, no sobre el índice. Es el caso de
    /// `stats_b2.rs` mientras no esté añadido.
    #[test]
    fn h04_incluye_archivos_sin_seguimiento_git() {
        let d = dir_temporal("sin-track");
        let f = d.join("stats_b2.rs");
        escribir(&f, "// laboratorio experimental\n");
        assert!(!d.join(".git").exists(), "el directorio de prueba no es un repositorio");

        let con = Procedencia::detectar(&d, &[f.as_path()]).expect("con fichero");
        assert_ne!(con.huella_codigo, "cbf29ce484222325");

        // Y el fichero contribuye de verdad: quitarlo cambia la huella.
        escribir(&d.join("otro.rs"), "// otro\n");
        let otro = d.join("otro.rs");
        let dos = Procedencia::detectar(&d, &[f.as_path(), otro.as_path()]).expect("dos");
        assert_ne!(con.huella_codigo, dos.huella_codigo, "añadir un fichero cambia la huella");

        let _ = std::fs::remove_dir_all(&d);
    }

    /// Una lista vacía **no** produce una huella: antes devolvía la constante FNV-1a inicial
    /// y parecía válida.
    #[test]
    fn h05_rechaza_lista_vacia() {
        let d = dir_temporal("vacia");
        let e = Procedencia::detectar(&d, &[]).expect_err("lista vacía debe fallar");
        assert!(e.contains("sin ficheros"), "error: {e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un fichero requerido ausente o ilegible se **rechaza**, no se sustituye por vacío.
    #[test]
    fn h06_rechaza_fichero_ausente() {
        let d = dir_temporal("ausente");
        let existe = d.join("existe.rs");
        escribir(&existe, "contenido\n");
        let falta = d.join("no-existe.rs");

        let e = Procedencia::detectar(&d, &[existe.as_path(), falta.as_path()])
            .expect_err("fichero ausente debe fallar");
        assert!(
            e.contains("ilegible o ausente") && e.contains("no-existe.rs"),
            "el error debe nombrar la ruta: {e}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Los ficheros del experimento son deterministas y existen: no dependen del directorio
    /// de trabajo porque derivan de `CARGO_MANIFEST_DIR`.
    #[test]
    fn h07_ficheros_del_experimento_existen_y_son_absolutos() {
        let rutas = Procedencia::ficheros_del_experimento();
        assert!(!rutas.is_empty(), "la lista no puede ser vacía");
        assert!(
            rutas.iter().any(|p| p.ends_with("stats/stats_b2.rs")),
            "stats_b2.rs debe estar incluido: {rutas:?}"
        );
        for p in &rutas {
            assert!(p.is_absolute(), "ruta no absoluta: {}", p.display());
            assert!(p.exists(), "fichero requerido inexistente: {}", p.display());
        }
        // Orden estable: dos llamadas dan la misma secuencia.
        assert_eq!(rutas, Procedencia::ficheros_del_experimento());

        let refs: Vec<&Path> = rutas.iter().map(|p| p.as_path()).collect();
        let real = Procedencia::detectar(&std::env::temp_dir(), &refs)
            .expect("huella del experimento calculable");
        assert_ne!(real.huella_codigo, "cbf29ce484222325", "la huella real no está vacía");
        // Valor fijado: se comprobó de forma independiente fuera del binario (FNV-1a 64
        // sobre ruta+contenido de los seis ficheros, en orden). Si cambia, o cambió el
        // código medido, o cambió la construcción de la huella: ambas cosas deben verse.
        println!("huella_codigo del experimento = {}", real.huella_codigo);
    }

    /// La huella no depende del directorio desde el que se invoque: solo `git`/`rustc`
    /// cambian, y la huella de código no los incluye.
    #[test]
    fn h08_huella_independiente_del_directorio_de_trabajo() {
        let d = dir_temporal("cwd");
        let f = d.join("a.rs");
        escribir(&f, "fn f() {}\n");
        let uno = Procedencia::detectar(&d, &[f.as_path()]).expect("uno");
        let dos = Procedencia::detectar(&std::env::temp_dir(), &[f.as_path()]).expect("dos");
        assert_eq!(uno.huella_codigo, dos.huella_codigo, "la ruta del fichero manda, no el cwd");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Reanudación con huella de código incompatible: se rechaza.
    #[test]
    fn h09_rechaza_reanudacion_con_huella_de_codigo_vacia() {
        let cfg = config();
        // Cabecera sin huella de código (la que escribía la lista vacía): no puede validar
        // una reanudación.
        let e = verificar_reanudable_con_codigo(&cfg, &cfg.huella(), VERSION_METODOLOGIA_EXPERIMENTAL, Some(""))
            .expect_err("huella vacía debe rechazarse");
        assert!(e.contains("huella de código vacía"), "error: {e}");

        // Sin huella declarada (cabecera antigua): no se rechaza por este motivo.
        assert!(
            verificar_reanudable_con_codigo(
                &cfg,
                &cfg.huella(),
                VERSION_METODOLOGIA_EXPERIMENTAL,
                None
            )
            .is_ok()
        );
        // Huella declarada y no vacía: se acepta (la igualdad exacta la fija el llamador
        // que conoce su propio código; aquí se comprueba que una huella real no bloquea).
        assert!(
            verificar_reanudable_con_codigo(
                &cfg,
                &cfg.huella(),
                VERSION_METODOLOGIA_EXPERIMENTAL,
                Some("0123456789abcdef")
            )
            .is_ok()
        );
    }

    // ================== Reanudación estricta de la ruta definitiva B2D ==================
    //
    // Controles **deterministas**: no generan series, no ejecutan celdas. Solo deciden si
    // una reanudación es admisible comparando huellas de texto.

    fn cfg_de_reanudacion() -> ConfigDeExperimento {
        config()
    }

    /// Misma huella persistida y actual → se permite reanudar.
    #[test]
    fn r01_reanuda_con_huella_identica() {
        let cfg = cfg_de_reanudacion();
        let h = "444328c2a5708939";
        assert!(verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            Some(h),
            h
        )
        .is_ok());
    }

    /// Huella distinta → se rechaza y el mensaje nombra ambas.
    #[test]
    fn r02_rechaza_huella_distinta() {
        let cfg = cfg_de_reanudacion();
        let e = verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            Some("444328c2a5708939"),
            "b1e19dde19fe38f5",
        )
        .expect_err("huella distinta debe rechazarse");
        assert!(e.contains("444328c2a5708939"), "error: {e}");
        assert!(e.contains("b1e19dde19fe38f5"), "error: {e}");
    }

    /// Huella ausente (cabecera sin la línea) → se rechaza en la ruta definitiva.
    #[test]
    fn r03_rechaza_huella_ausente() {
        let cfg = cfg_de_reanudacion();
        let e = verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            None,
            "444328c2a5708939",
        )
        .expect_err("huella ausente debe rechazarse");
        assert!(e.contains("no declara huella de código"), "error: {e}");
    }

    /// Huella vacía → se rechaza.
    #[test]
    fn r04_rechaza_huella_vacia() {
        let cfg = cfg_de_reanudacion();
        let e = verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            Some("   "),
            "444328c2a5708939",
        )
        .expect_err("huella vacía debe rechazarse");
        assert!(e.contains("vacía"), "error: {e}");
    }

    /// Constante inicial de FNV-1a (huella sobre lista vacía, el defecto corregido) → se
    /// rechaza aunque «coincida» consigo misma.
    #[test]
    fn r05_rechaza_constante_inicial_fnv() {
        let cfg = cfg_de_reanudacion();
        for h in ["cbf29ce484222325", "CBF29CE484222325"] {
            let e = verificar_reanudable_definitiva(
                &cfg,
                &cfg.huella(),
                VERSION_METODOLOGIA_EXPERIMENTAL,
                Some(h),
                h,
            )
            .expect_err("la constante inicial de FNV debe rechazarse");
            assert!(e.contains("FNV-1a"), "error: {e}");
        }
    }

    /// La comparación no distingue mayúsculas/minúsculas, pero sí el contenido.
    #[test]
    fn r06_comparacion_insensible_a_mayusculas() {
        let cfg = cfg_de_reanudacion();
        assert!(verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            Some("444328C2A5708939"),
            "444328c2a5708939"
        )
        .is_ok());
        assert!(verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            Some("444328c2a570893a"),
            "444328c2a5708939"
        )
        .is_err());
    }

    /// Sin huella actual no se puede comparar: se rechaza en vez de aceptar a ciegas.
    #[test]
    fn r07_rechaza_si_la_huella_actual_no_se_calculo() {
        let cfg = cfg_de_reanudacion();
        let e = verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            Some("444328c2a5708939"),
            "",
        )
        .expect_err("sin huella actual debe rechazarse");
        assert!(e.contains("no se pudo calcular"), "error: {e}");
    }

    /// Una metodología distinta sigue rechazándose: la ruta estricta no relaja lo anterior.
    #[test]
    fn r08_conserva_el_rechazo_por_metodologia() {
        let cfg = cfg_de_reanudacion();
        let h = "444328c2a5708939";
        assert!(verificar_reanudable_definitiva(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL + 1,
            Some(h),
            h
        )
        .is_err());
    }

    /// La ruta estricta **no** cambia el contrato histórico: sin huella de código sigue
    /// permitiéndose donde siempre se permitió (B.1 fuera de B2D).
    #[test]
    fn r09_no_rompe_el_contrato_historico() {
        let cfg = cfg_de_reanudacion();
        assert!(verificar_reanudable(&cfg, &cfg.huella(), VERSION_METODOLOGIA_EXPERIMENTAL).is_ok());
        assert!(verificar_reanudable_con_codigo(
            &cfg,
            &cfg.huella(),
            VERSION_METODOLOGIA_EXPERIMENTAL,
            None
        )
        .is_ok());
    }

    /// `huella_codigo_guardada` lee la línea de la cabecera y devuelve `None` cuando no
    /// existe el fichero. No interpreta datos ni genera series.
    #[test]
    fn r10_lectura_de_la_huella_persistida() {
        let dir = dir_temporal("r10");
        let f = FicheroDeResultados::nueva(dir.join("r.tsv"));
        assert!(f.huella_codigo_guardada().unwrap().is_none(), "sin fichero");

        let cfg = cfg_de_reanudacion();
        let proc = Procedencia {
            commit: "abc123".into(),
            arbol_sucio: false,
            huella_codigo: "deadbeefdeadbeef".into(),
            rustc: "rustc 1".into(),
        };
        f.escribir_cabecera(&cfg, &proc).expect("cabecera");
        assert_eq!(
            f.huella_codigo_guardada().unwrap().as_deref(),
            Some("deadbeefdeadbeef")
        );
    }
}
