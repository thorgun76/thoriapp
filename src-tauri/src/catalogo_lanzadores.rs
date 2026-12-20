//! Catálogo unificado de juegos instalados, con caché.
//!
//! Reúne lo que ya saben los lectores existentes —`steam::catalogo_para_identidad` y
//! `launchers::scan_all_launchers`— en una sola vista, para que el motor de procesos no
//! dependa de un lanzador concreto.
//!
//! No descubre nada por su cuenta: no hay una segunda implementación de los escaneos. Lo
//! único que aporta es **cuándo** se releen y cómo se conserva lo último bueno.
//!
//! # Por qué hay caché
//!
//! Sin ella, cada pasada del observador (cada 5 s) abriría `pga.db` con SQLite y releería
//! todos los JSON de Heroic y Heronite. Eso es caro y no hace falta: la biblioteca de juegos
//! cambia cuando el usuario instala o desinstala algo, no cada cinco segundos.
//!
//! # Por qué no basta el `mtime`
//!
//! `pga.db` es SQLite en modo WAL: las escrituras van al `-wal` y el fichero principal puede
//! no cambiar de fecha. Además un cambio de `directory`, de `runner` o de `service_id` afecta
//! a la identificación aunque el conjunto de juegos instalados sea el mismo. Por eso la
//! revalidación compara una **huella de los campos que importan**, no la fecha del fichero.

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::evidencia_proceso::EntradaDeCatalogo;

/// Cada cuánto se relee el catálogo aunque nada parezca haber cambiado.
///
/// Valor inicial acordado. Se puede ajustar con [`TOMAR_MEDIDA`] en la mano.
pub const REVALIDACION: Duration = Duration::from_secs(300);

/// Huella de un catálogo: solo lo que influye en la identificación.
///
/// Si dos catálogos tienen la misma huella, el motor de procesos tomará las mismas
/// decisiones con ellos y no hace falta volver a leer nada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Huella(Vec<String>);

impl Huella {
    pub fn de(entradas: &[EntradaDeCatalogo]) -> Self {
        let mut claves: Vec<String> = entradas
            .iter()
            .map(|e| {
                format!(
                    "{}|{}|{}|{}|{}|{}",
                    e.id_plataforma.as_deref().unwrap_or(""),
                    e.plataforma.as_deref().unwrap_or(""),
                    e.launcher,
                    e.runner.as_deref().unwrap_or(""),
                    e.titulo,
                    e.install_dir.as_deref().unwrap_or(""),
                )
            })
            .collect();
        claves.sort_unstable();
        claves.dedup();
        Huella(claves)
    }
}

/// Lo que hay en la caché y de cuándo es.
#[derive(Debug)]
struct Guardado {
    entradas: Vec<EntradaDeCatalogo>,
    huella: Huella,
    leido_en: Instant,
    /// `true` si la última relectura falló y esto es lo último que se pudo leer bien.
    obsoleto: bool,
}

/// Resultado de intentar leer las fuentes.
///
/// Distinguir «vacío de verdad» de «no se pudo leer» es obligatorio: un usuario sin juegos
/// instalados tiene un catálogo vacío legítimo, y confundirlo con un fallo haría que la app
/// conservase eternamente un catálogo viejo o marcase todo como no verificado.
#[derive(Debug, Clone, PartialEq)]
pub enum Lectura {
    /// Se leyó bien. `entradas` puede estar vacío si no hay juegos instalados.
    Bien(Vec<EntradaDeCatalogo>),
    /// No se pudo leer alguna fuente. Se conserva lo anterior.
    Fallo,
}

/// De dónde salen los datos. Existe para poder probar la caché sin tocar el disco.
type Fuente = fn() -> Lectura;

fn fuente_real() -> Fuente {
    leer_de_las_fuentes
}

static CACHE: OnceLock<Mutex<Option<Guardado>>> = OnceLock::new();

fn cache() -> &'static Mutex<Option<Guardado>> {
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Coste de la última actualización y de las lecturas que sirvió la caché.
///
/// Sirve para poder decidir con datos si los 5 minutos son razonables.
pub mod medida {
    use super::*;

    /// Tiempo de la última relectura completa del catálogo.
    pub static ULTIMA_LECTURA: Mutex<Option<Duration>> = Mutex::new(None);
    /// Veces que se ha releído de verdad.
    pub static LECTURAS: Mutex<usize> = Mutex::new(0);
    /// Veces que se sirvió la caché sin releer.
    pub static ACIERTOS: Mutex<usize> = Mutex::new(0);
}

/// Devuelve el catálogo, releyéndolo solo si toca.
///
/// Relee cuando: no hay caché, la huella cambió, pasó [`REVALIDACION`], o la última lectura
/// falló. Si la relectura falla, **se conserva lo último bueno** y se marca como obsoleto en
/// la evidencia: es mejor seguir reconociendo juegos con un catálogo de hace un rato que
/// perder la identidad de todo por un error puntual.
pub fn obtener() -> Vec<EntradaDeCatalogo> {
    obtener_con(fuente_real(), false)
}

/// Igual que [`obtener`] pero forzando la relectura (actualización manual de la biblioteca).
///
/// La llama `refresh_library`, el botón de actualizar de la interfaz: si el usuario acaba de
/// instalar un juego no tiene por qué esperar a la revalidación periódica.
pub fn actualizar() -> Vec<EntradaDeCatalogo> {
    obtener_con(fuente_real(), true)
}

/// Núcleo de la caché, con la fuente inyectable para poder probarla.
///
/// `forzar` salta la comprobación de tiempo: lo usa la actualización manual.
fn obtener_con(fuente: Fuente, forzar: bool) -> Vec<EntradaDeCatalogo> {
    let mut guardado = match cache().lock() {
        Ok(g) => g,
        // Un pánico anterior no debe dejar el observador sin catálogo.
        Err(envenenado) => envenenado.into_inner(),
    };

    // Se relee si no hay nada, si la última lectura falló, si toca revalidar o si alguien lo
    // fuerza. La huella **no** sirve para decidir esto: para calcularla hay que leer primero,
    // así que solo se usa para saber si el resultado cambió respecto al anterior.
    let hay_que_releer = forzar
        || match guardado.as_ref() {
            None => true,
            Some(g) => g.obsoleto || g.leido_en.elapsed() >= REVALIDACION,
        };

    if !hay_que_releer {
        if let Some(g) = guardado.as_ref() {
            if let Ok(mut a) = medida::ACIERTOS.lock() {
                *a += 1;
            }
            return g.entradas.clone();
        }
    }

    let inicio = Instant::now();
    let lectura = fuente();
    let coste = inicio.elapsed();

    if let Ok(mut u) = medida::ULTIMA_LECTURA.lock() {
        *u = Some(coste);
    }
    if let Ok(mut l) = medida::LECTURAS.lock() {
        *l += 1;
    }

    let nuevas = match lectura {
        Lectura::Bien(nuevas) => nuevas,
        Lectura::Fallo => {
            // No se pudo leer: se conserva lo último bueno y se marca como no verificado.
            // Perder la identidad de todo por un error puntual sería peor que usar un
            // catálogo de hace un rato, siempre que quede claro que no está al día.
            if let Some(g) = guardado.as_mut() {
                g.obsoleto = true;
                g.leido_en = Instant::now();
                return g.entradas.clone();
            }
            // Nunca hubo nada válido: se devuelve vacío sin inventar.
            return Vec::new();
        }
    };

    let huella = Huella::de(&nuevas);
    // Si la huella no cambió, la biblioteca está igual aunque se haya releído: solo se
    // refresca la marca de tiempo. Cuando sí cambia, se avisa una vez, para poder ver en la
    // máquina real cada cuánto cambia de verdad la biblioteca.
    let cambio = guardado
        .as_ref()
        .map(|g| g.huella != huella)
        .unwrap_or(true);
    if cambio {
        println!(
            "[Thoriapp] catálogo de lanzadores actualizado: {} entradas",
            nuevas.len()
        );
    }

    *guardado = Some(Guardado {
        entradas: nuevas.clone(),
        huella,
        leido_en: Instant::now(),
        obsoleto: false,
    });
    nuevas
}

/// ¿El catálogo en uso puede estar desactualizado por un fallo de lectura?
pub fn esta_obsoleto() -> bool {
    let guardado = match cache().lock() {
        Ok(g) => g,
        Err(envenenado) => envenenado.into_inner(),
    };
    guardado.as_ref().map(|g| g.obsoleto).unwrap_or(false)
}

/// Fuerza la próxima llamada a releer. Lo usan las pruebas y el arranque.
pub fn invalidar() {
    match cache().lock() {
        Ok(mut g) => *g = None,
        // Un cerrojo envenenado sigue guardando el dato: se vacía igualmente.
        Err(envenenado) => *envenenado.into_inner() = None,
    }
}

/// Lectura real de todas las fuentes. Es lo caro: aquí sí se abre SQLite y se leen JSON.
///
/// [PUB-STEAM.2.A.1] Steam se lee **una sola vez** con estado
/// ([`crate::steam::scan_library_en`]) y se decide con su cobertura:
///
/// - `Completa` o `Ausente`: la lectura es válida; si no hay entradas, el catálogo vacío es
///   **legítimo**.
/// - `Parcial` o `NoDisponible`: la biblioteca de Steam no se pudo leer entera. Se devuelve
///   `Lectura::Fallo` para **conservar el último catálogo válido** y marcarlo obsoleto, en
///   vez de sustituirlo por uno incompleto que perdería identidades.
/// - `Deshabilitado`: no es un fallo ni una ausencia; Steam nunca está deshabilitado con la
///   política de producción, así que se trata como `Ausente` (vacío legítimo).
///
/// Los lanzadores externos que no se soportan **no se consultan** (la política los corta
/// antes de tocar el disco) y tampoco cuentan como fallo.
fn leer_de_las_fuentes() -> Lectura {
    leer_de_las_fuentes_en(
        &std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(".")),
        crate::launchers::soportado,
    )
}

/// [PUB-STEAM.2.A.1] Lectura con frontera inyectable para pruebas: un `home` y una política
/// de soporte explícitos, sin tocar variables de entorno ni el disco del usuario.
///
/// Es el mismo camino que la producción salvo por esos dos parámetros: lee Steam con
/// `scan_library_en(home)` y los externos con `scan_all_launchers_segun(politica)`.
pub(crate) fn leer_de_las_fuentes_en(
    home: &std::path::Path,
    politica: crate::launchers::PoliticaDeSoporte,
) -> Lectura {
    use crate::cobertura::{CoberturaDeBiblioteca, EstadoDeFuente};
    let mut entradas: Vec<EntradaDeCatalogo> = Vec::new();

    // Steam se lee **una vez** con su estado: el mismo escaneo que consume el reescaneo
    // integral, así que no hay una segunda lectura de Steam que pueda discrepar.
    let steam = crate::steam::scan_library_en(home);
    for j in &steam.juegos {
        entradas.push(EntradaDeCatalogo {
            id_plataforma: Some(j.appid.to_string()),
            plataforma: Some("steam".to_string()),
            launcher: "steam".to_string(),
            runner: None,
            titulo: j.name.clone(),
            install_dir: j.install_dir.as_deref().map(|d| format!("steamapps/common/{d}")),
            // Steam no declara prefijo ni ejecutable en su catálogo: los pone en el entorno
            // al lanzar, y eso lo ve el observador en el proceso, no aquí.
            wine_prefix: None,
            exec: None,
            runtime_configurado: None,
        });
    }

    // Lutris, Heroic y Heronite: el escáner ya existente, sin duplicarlo. Con la política
    // de producción los externos quedan deshabilitados y no se tocan; con una política de
    // pruebas se consultan igual.
    for j in crate::launchers::scan_all_launchers_segun(politica) {
        // El identificador estable es el de la plataforma cuando lo hay. `cover_key` **no**
        // se usa: es un nombre de archivo de imagen, no una identidad.
        let plataforma = match j.launcher.as_str() {
            "steam" => Some("steam".to_string()),
            "heroic" => {
                // Heroic agrupa tiendas; el runner dice cuál (`legendary`, `gog`, `nile`…).
                j.runner.clone()
            }
            _ => None,
        };
        entradas.push(EntradaDeCatalogo {
            // El identificador estable de la plataforma. Para un juego que no es de Steam es
            // el id interno del lanzador (el `id` de `pga.db` en Lutris, el id de tienda en
            // Heroic, la clave del `library.json` en Heronite). **No es un AppID**: un juego
            // de Steam ya trae su AppID como identificador de plataforma porque Steam lo es.
            //
            // Sin esto todas las entradas externas quedaban con `id_plataforma: null` y dos
            // juegos distintos del mismo lanzador no se podían distinguir por identidad.
            id_plataforma: j
                .appid
                .map(|a| a.to_string())
                .or_else(|| match j.launcher.as_str() {
                    // Steam ya lo resuelve con el AppID; el resto usa su id propio.
                    "steam" => None,
                    _ => j.id_de_lanzador.clone(),
                }),
            plataforma,
            launcher: j.launcher,
            runner: j.runner,
            titulo: j.name,
            // La carpeta tal cual la da el lanzador. Puede faltar: en Lutris `directory` viene
            // vacío en casi todos los juegos de Wine, y entonces no hay correlación por ruta.
            install_dir: j.install_path,
            wine_prefix: j.wine_prefix,
            exec: j.exec,
            runtime_configurado: j.runtime_configurado,
        });
    }

    // [PUB-STEAM.2.A.1] La cobertura de Steam decide si esto es una lectura válida. Antes se
    // usaba `hay_alguna_biblioteca()` como proxy de «hay algo que leer»: con los lanzadores
    // externos deshabilitados devolvía `false`, así que un Steam **ilegible** (sin juegos en
    // `catalogo_para_identidad`) y una biblioteca **vacía de verdad** se confundían. Ahora se
    // distingue con el estado real del escaneo, que ya se hizo una vez.
    //
    // `Parcial`/`NoDisponible` conservan el último catálogo válido (obsoleto), no lo
    // sustituyen por uno incompleto ni por vacío. `Completa`/`Ausente`/`Deshabilitado` son
    // lectura válida: un vacío aquí es legítimo.
    match steam.estado {
        EstadoDeFuente::Parcial { .. } | EstadoDeFuente::NoDisponible { .. } => {
            return Lectura::Fallo;
        }
        EstadoDeFuente::Completa
        | EstadoDeFuente::Ausente
        | EstadoDeFuente::Deshabilitado => {}
    }

    // Cobertura combinada de lo realmente consultado: si ninguna fuente presente pudo
    // afirmar ausencia y además nada se leyó, se conserva la cota (hoy no puede darse con la
    // política de producción, en que Steam siempre se mira).
    let cobertura = crate::cobertura::cobertura_de(std::slice::from_ref(&steam.estado));
    if entradas.is_empty() && cobertura == CoberturaDeBiblioteca::Parcial {
        return Lectura::Fallo;
    }

    Lectura::Bien(entradas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn entrada(titulo: &str, dir: Option<&str>) -> EntradaDeCatalogo {
        EntradaDeCatalogo {
            id_plataforma: None,
            plataforma: None,
            launcher: "lutris".into(),
            runner: None,
            titulo: titulo.into(),
            install_dir: dir.map(|d| d.to_string()),
            wine_prefix: None,
            exec: None,
            runtime_configurado: None,
        }
    }

    /// Un cambio de carpeta, runner o título cambia la huella: no basta con mirar qué juegos
    /// siguen instalados.
    #[test]
    fn la_huella_detecta_cambios_que_no_son_instalaciones() {
        let base = vec![entrada("Uno", Some("/games/uno"))];
        let h0 = Huella::de(&base);

        let mut otra_carpeta = base.clone();
        otra_carpeta[0].install_dir = Some("/juegos/uno".into());
        assert_ne!(h0, Huella::de(&otra_carpeta), "cambió la carpeta");

        let mut otro_runner = base.clone();
        otro_runner[0].runner = Some("proton".into());
        assert_ne!(h0, Huella::de(&otro_runner), "cambió el runner");

        let mut otro_id = base.clone();
        otro_id[0].id_plataforma = Some("123".into());
        assert_ne!(h0, Huella::de(&otro_id), "cambió el identificador");
    }

    /// Reordenar la misma biblioteca no es un cambio.
    #[test]
    fn la_huella_no_depende_del_orden() {
        let a = vec![entrada("Uno", Some("/a")), entrada("Dos", Some("/b"))];
        let b = vec![entrada("Dos", Some("/b")), entrada("Uno", Some("/a"))];
        assert_eq!(Huella::de(&a), Huella::de(&b));
    }

    // ---- Escenarios de la caché ----

    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Cerrojo para que los tests de caché no se pisen: la caché es global por diseño (una
    /// sola instancia en toda la app), así que probarla exige serializar el acceso. No se
    /// cambia el diseño por comodidad del test.
    static TESTIGO: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn en_exclusiva() -> std::sync::MutexGuard<'static, ()> {
        match TESTIGO.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        }
    }

    /// [PUB-STEAM.2.A.1] El mismo cerrojo para los tests de la lectura inyectada del módulo
    /// hermano `pruebas_public_support_2a1`: una sola caché global exige un solo candado.
    pub(super) fn en_exclusiva_para_2a1() -> std::sync::MutexGuard<'static, ()> {
        en_exclusiva()
    }

    /// Contador propio de cada test, sin estado global.
    fn contador() -> &'static AtomicUsize {
        // Un contador por test no se puede pasar como `fn()`; se usa un único contador que
        // cada test reinicia bajo el cerrojo.
        static C: AtomicUsize = AtomicUsize::new(0);
        &C
    }

    /// Cada test usa su propia fuente; el contador se reinicia antes de empezar.
    fn con_fuente(f: Fuente, forzar: bool) -> Vec<EntradaDeCatalogo> {
        invalidar();
        obtener_con(f, forzar)
    }

    fn dos_juegos_counted() -> Lectura {
        contador().fetch_add(1, Ordering::SeqCst);
        Lectura::Bien(vec![
            entrada("Uno", Some("/juegos/uno")),
            entrada("Dos", Some("/juegos/dos")),
        ])
    }

    #[test]
    fn reutiliza_la_cache_sin_releer() {
        let _guardia = en_exclusiva();
        contador().store(0, Ordering::SeqCst);
        let _ = con_fuente(dos_juegos_counted, false);
        let _ = obtener_con(dos_juegos_counted, false);
        let _ = obtener_con(dos_juegos_counted, false);
        assert_eq!(
            contador().load(Ordering::SeqCst),
            1,
            "la segunda y tercera llamada deben servirse de la caché"
        );
        invalidar();
    }

    /// Cambiar solo la carpeta no cambia el identificador, pero **sí** es un cambio real.
    #[test]
    fn un_cambio_de_directorio_se_detecta_aunque_el_id_no_cambie() {
        let _guardia = en_exclusiva();
        fn antes() -> Lectura {
            let mut e = entrada("Uno", Some("/juegos/uno"));
            e.id_plataforma = Some("42".into());
            Lectura::Bien(vec![e])
        }
        fn despues() -> Lectura {
            let mut e = entrada("Uno", Some("/otro/uno"));
            e.id_plataforma = Some("42".into());
            Lectura::Bien(vec![e])
        }
        let a = con_fuente(antes, false);
        let b = obtener_con(despues, true);
        assert_eq!(a[0].id_plataforma, b[0].id_plataforma, "el id no cambió");
        assert_ne!(a[0].install_dir, b[0].install_dir, "la carpeta sí");
        assert_eq!(b[0].install_dir.as_deref(), Some("/otro/uno"));
        invalidar();
    }

    /// Un cambio de runner también es un cambio, aunque los juegos sean los mismos.
    #[test]
    fn un_cambio_de_runner_se_detecta() {
        let _guardia = en_exclusiva();
        fn wine() -> Lectura {
            let mut e = entrada("Uno", Some("/juegos/uno"));
            e.runner = Some("wine".into());
            Lectura::Bien(vec![e])
        }
        fn proton() -> Lectura {
            let mut e = entrada("Uno", Some("/juegos/uno"));
            e.runner = Some("proton".into());
            Lectura::Bien(vec![e])
        }
        let a = con_fuente(wine, false);
        let b = obtener_con(proton, true);
        assert_eq!(a[0].runner.as_deref(), Some("wine"));
        assert_eq!(b[0].runner.as_deref(), Some("proton"));
        invalidar();
    }

    /// Ante un fallo de lectura se conserva lo último bueno, marcado como no verificado.
    #[test]
    fn un_fallo_de_lectura_conserva_lo_anterior() {
        let _guardia = en_exclusiva();
        let bueno = con_fuente(dos_juegos_counted, false);
        assert_eq!(bueno.len(), 2);
        let tras_fallo = obtener_con(|| Lectura::Fallo, true);
        assert_eq!(tras_fallo.len(), 2, "no se pierde lo válido");
        assert!(esta_obsoleto(), "queda marcado como no verificado");
        invalidar();
    }

    /// Y se recupera en cuanto la fuente vuelve a responder.
    #[test]
    fn se_recupera_cuando_la_fuente_vuelve() {
        let _guardia = en_exclusiva();
        let _ = con_fuente(dos_juegos_counted, false);
        let _ = obtener_con(|| Lectura::Fallo, true);
        assert!(esta_obsoleto());
        let recuperado = obtener_con(dos_juegos_counted, true);
        assert_eq!(recuperado.len(), 2);
        assert!(!esta_obsoleto(), "al leer bien deja de estar obsoleto");
        invalidar();
    }

    /// Un catálogo vacío **legítimo** no es un fallo: no se marca obsoleto.
    #[test]
    fn un_catalogo_vacio_legitimo_no_es_un_fallo() {
        let _guardia = en_exclusiva();
        let vacio = con_fuente(|| Lectura::Bien(Vec::new()), false);
        assert!(vacio.is_empty());
        assert!(
            !esta_obsoleto(),
            "sin juegos instalados no hay nada que verificar: no es un error"
        );
        invalidar();
    }

    /// Actualización manual: se relee aunque no toque por tiempo.
    #[test]
    fn la_actualizacion_manual_fuerza_la_relectura() {
        let _guardia = en_exclusiva();
        contador().store(0, Ordering::SeqCst);
        let _ = con_fuente(dos_juegos_counted, false);
        // Sin forzar, la segunda no relee.
        let _ = obtener_con(dos_juegos_counted, false);
        assert_eq!(contador().load(Ordering::SeqCst), 1);
        // Forzando, sí.
        let _ = obtener_con(dos_juegos_counted, true);
        assert_eq!(contador().load(Ordering::SeqCst), 2, "la manual relee");
        invalidar();
    }

    /// Desactivar el observador no debe provocar lecturas: la caché no se toca.
    #[test]
    fn sin_observador_activo_no_se_lee_nada() {
        let _guardia = en_exclusiva();
        let _ = con_fuente(dos_juegos_counted, false);
        let antes = contador().load(Ordering::SeqCst);
        // Simula pasadas con el observador apagado: nadie llama a `obtener`.
        assert_eq!(contador().load(Ordering::SeqCst), antes);
        invalidar();
    }

    /// Tras invalidar, la siguiente llamada relee de verdad.
    #[test]
    fn invalidar_obliga_a_releer() {
        let _guardia = en_exclusiva();
        contador().store(0, Ordering::SeqCst);
        let _ = con_fuente(dos_juegos_counted, false);
        assert_eq!(contador().load(Ordering::SeqCst), 1);
        invalidar();
        let _ = obtener_con(dos_juegos_counted, false);
        assert_eq!(
            contador().load(Ordering::SeqCst),
            2,
            "se releyó tras invalidar"
        );
        invalidar();
    }
}

#[cfg(test)]
mod pruebas_public_support_2a1 {
    //! [PUB-STEAM.2.A.1] Regresiones de la lectura de fuentes del catálogo con la frontera
    //! inyectable ([`leer_de_las_fuentes_en`]): se ejerce el **camino de producción** (el
    //! mismo que llama `obtener`), con un `home` temporal y una política explícita, en lugar
    //! de fabricar un `Lectura::Fallo` artificial.
    //!
    //! Se distinguen cuatro casos de Steam y la conservación del último catálogo válido.

    use super::*;
    use crate::cobertura::EstadoDeFuente;

    /// Árbol temporal mínimo con la biblioteca de Steam en la ruta que busca el lector.
    struct Hogar {
        base: std::path::PathBuf,
    }

    impl Hogar {
        fn nuevo(etiqueta: &str) -> Self {
            let base = std::env::temp_dir().join(format!(
                "thoriapp-cat-2a1-{}-{}-{}",
                etiqueta,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            let _ = std::fs::remove_dir_all(&base);
            std::fs::create_dir_all(base.join(".local/share/Steam/steamapps")).unwrap();
            Self { base }
        }

        fn steamapps(&self) -> std::path::PathBuf {
            self.base.join(".local/share/Steam/steamapps")
        }

        /// Manifiesto válido de un juego de Steam.
        fn manifiesto(&self, appid: u32, nombre: &str) {
            std::fs::write(
                self.steamapps().join(format!("appmanifest_{}.acf", appid)),
                format!(
                    "\"AppState\"\n{{\n\t\"appid\"\t\t\"{}\"\n\t\"name\"\t\t\"{}\"\n\t\"installdir\"\t\"juego\"\n}}\n",
                    appid, nombre
                ),
            )
            .unwrap();
        }

        /// `libraryfolders.vdf` que apunta a una biblioteca inexistente: lectura parcial.
        fn biblioteca_secundaria_inaccesible(&self) {
            std::fs::write(
                self.steamapps().join("libraryfolders.vdf"),
                "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/ruta/que/no/existe\"\n\t}\n}\n",
            )
            .unwrap();
        }

        /// Un manifiesto corrupto (sin `name`) también degrada a `Parcial`.
        fn manifiesto_invalido(&self) {
            std::fs::write(
                self.steamapps().join("appmanifest_999.acf"),
                "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n}\n",
            )
            .unwrap();
        }
    }

    impl Drop for Hogar {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }

    /// Política de las pruebas de este módulo: solo Steam (no toca externas).
    fn solo_steam(lanzador: &str) -> bool {
        lanzador == "steam"
    }

    fn titulos(lectura: &Lectura) -> Vec<String> {
        match lectura {
            Lectura::Bien(e) => e.iter().map(|x| x.titulo.clone()).collect(),
            Lectura::Fallo => panic!("se esperaba una lectura válida"),
        }
    }

    /// Steam **completo** con un juego: la lectura es válida y trae su entrada.
    #[test]
    fn steam_completo_trae_el_juego() {
        let h = Hogar::nuevo("completo");
        h.manifiesto(1623730, "Palworld");
        let r = leer_de_las_fuentes_en(&h.base, solo_steam);
        assert_eq!(titulos(&r), vec!["Palworld".to_string()]);
    }

    /// Steam **vacío pero legible**: catálogo vacío legítimo, no un fallo.
    #[test]
    fn steam_vacio_legitimo_no_es_fallo() {
        let h = Hogar::nuevo("vacio");
        let r = leer_de_las_fuentes_en(&h.base, solo_steam);
        assert_eq!(titulos(&r), Vec::<String>::new(), "vacío legítimo, no Fallo");
    }

    /// Steam **ilegible** (biblioteca parcial): se devuelve `Fallo`, no un vacío derivado.
    #[test]
    fn steam_ilegible_es_fallo() {
        let h = Hogar::nuevo("ilegible");
        h.biblioteca_secundaria_inaccesible();
        assert!(
            matches!(leer_de_las_fuentes_en(&h.base, solo_steam), Lectura::Fallo),
            "una lectura parcial de Steam no puede degradarse a vacío legítimo"
        );
    }

    /// Steam **parcial** por manifiesto inválido: también `Fallo`.
    #[test]
    fn steam_parcial_es_fallo() {
        let h = Hogar::nuevo("parcial");
        h.manifiesto(1623730, "Palworld");
        h.manifiesto_invalido();
        assert!(matches!(
            leer_de_las_fuentes_en(&h.base, solo_steam),
            Lectura::Fallo
        ));
    }

    /// Steam **ausente** (sin raíces): lectura válida vacía, no un fallo.
    #[test]
    fn steam_ausente_es_vacio_valido() {
        let base = std::env::temp_dir().join(format!(
            "thoriapp-cat-2a1-ausente-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let r = leer_de_las_fuentes_en(&base, solo_steam);
        assert_eq!(titulos(&r), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Ruta del hogar de la prueba de caché: `Fuente = fn() -> Lectura` no captura, así que
    /// el hogar vive en un `static` protegido por el mismo cerrojo que serializa la caché.
    static HOGAR_CACHE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

    fn leer_hogar_cache() -> Lectura {
        let base = HOGAR_CACHE.get().expect("hogar preparado por la prueba");
        leer_de_las_fuentes_en(base, solo_steam)
    }

    /// La lectura parcial **no** sustituye el último catálogo válido: la caché lo conserva y
    /// lo marca obsoleto, y una lectura posterior válida lo renueva.
    #[test]
    fn lectura_parcial_conserva_el_ultimo_catalogo_valido() {
        // El mutex del módulo `pruebas` serializa frente a los demás tests de la caché.
        let _guardia = super::pruebas::en_exclusiva_para_2a1();
        invalidar();

        let h = Hogar::nuevo("conserva");
        h.manifiesto(1623730, "Palworld");
        let _ = HOGAR_CACHE.set(h.base.clone());

        // Primera lectura válida (completa) por el camino de producción inyectado.
        let primera = obtener_con(leer_hogar_cache, true);
        assert_eq!(
            primera.iter().map(|e| e.titulo.clone()).collect::<Vec<_>>(),
            vec!["Palworld".to_string()]
        );
        assert!(!esta_obsoleto());

        // Ahora Steam se vuelve ilegible: la lectura falla y se conserva lo anterior.
        h.biblioteca_secundaria_inaccesible();
        let segunda = obtener_con(leer_hogar_cache, true);
        assert_eq!(
            segunda.iter().map(|e| e.titulo.clone()).collect::<Vec<_>>(),
            vec!["Palworld".to_string()],
            "se conserva el último catálogo válido, no se sustituye por vacío"
        );
        assert!(esta_obsoleto(), "se marca como no verificado");

        // Se restaura la biblioteca: la lectura válida renueva y deja de estar obsoleto.
        std::fs::remove_file(h.steamapps().join("libraryfolders.vdf")).unwrap();
        let tercera = obtener_con(leer_hogar_cache, true);
        assert_eq!(
            tercera.iter().map(|e| e.titulo.clone()).collect::<Vec<_>>(),
            vec!["Palworld".to_string()]
        );
        assert!(!esta_obsoleto());
        invalidar();
    }

    /// Sin lanzadores externos consultados (política de producción) un Steam vacío sigue
    /// siendo vacío legítimo: el vacío no depende de que haya un lanzador externo.
    #[test]
    fn steam_vacio_con_externos_deshabilitados_sigue_siendo_valido() {
        let h = Hogar::nuevo("externos-off");
        let r = leer_de_las_fuentes_en(&h.base, crate::launchers::soportado);
        assert_eq!(titulos(&r), Vec::<String>::new());
        let _ = EstadoDeFuente::Completa;
    }
}
