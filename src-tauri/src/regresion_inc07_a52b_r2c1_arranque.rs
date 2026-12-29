//! INC-07.A.5.2.B.R2.C.1 — Validación de identidad durante el arranque.
//!
//! **Solo auditoría y pruebas.** Este módulo no modifica lógica de producción ni cambia
//! expectativas existentes. Comprueba si la identidad de sesión puede quedar contaminada
//! cuando un auxiliar del sistema Windows aparece **antes** que el ejecutable legítimo, y
//! recorre el ciclo temporal completo: escaneo → grupo → papel → representante → sesión →
//! identidad → asociación de una grabación sin AppID.
//!
//! **Fixtures sintéticas.** Toda la topología y todas las rutas de Windows de este fichero
//! son sintéticas: la ruta real de `lsass` en el equipo del propietario se desconoce y no se
//! presenta como observada. La única cobertura histórica es la de Deskrawl/Star Valor, con
//! datos del equipo anonimizados.
//!
//! Este módulo es de pruebas (`#[cfg(test)]`) y no se compila en producción.

#![cfg(test)]

use crate::evidencia_proceso::{es_auxiliar, PapelEnElLanzamiento};
use crate::fixtures_procesos::ProcesoDeFixture;
use crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas;
use crate::sessions::{EvidenciaProceso, RasgosDeProceso, SesionDeEjecucion};

const APPID_POE2: u32 = 2694490;
/// AppID de la grabación de MangoHud cuando no lo aporta: `0` = ausente.
const APPID_GRABACION: u32 = 0;
const NOMBRE_COMERCIAL: &str = "Path of Exile 2";
const NOMBRE_EJECUTABLE: &str = "PathOfExileSteam";
const NOMBRE_LSASS: &str = "lsass";

const RUTA_PRELOADER: &str =
    "/usr/lib/pressure-vessel/from-host/libexec/steam-runtime-tools-0/wine64-preloader";

/// Carpeta de instalación heredada que Proton pone sobre **todos** los procesos del
/// contenedor (`STEAM_COMPAT_INSTALL_PATH`): la del juego.
const INSTALL_DIR_POE2: &str = "steamapps/common/PathOfExile2";

const ENTORNO_POE2: &[(&str, &str)] = &[
    ("SteamAppId", "2694490"),
    ("SteamGameId", "2694490"),
    (
        "STEAM_COMPAT_INSTALL_PATH",
        "/home/jugador/.local/share/Steam/steamapps/common/PathOfExile2",
    ),
];

/// Línea de comandos del juego legítimo: una ruta Windows con el `.exe` del juego.
const CMDLINE_JUEGO: &str = "S:\\steamapps\\common\\PathOfExile2\\PathOfExileSteam.exe\0";
/// Línea de comandos del auxiliar con su **ruta original completa** de Windows (sintética).
const CMDLINE_LSASS_CON_RUTA: &str = "C:\\windows\\system32\\lsass.exe\0";

/// Raíz del árbol: el lanzador de Steam, sin evidencia de juego.
fn reaper() -> ProcesoDeFixture {
    ProcesoDeFixture {
        pid: 2999,
        ppid: 1,
        comm: "reaper",
        exe: Some("/usr/lib/steam/ubuntu12_32/reaper"),
        cmdline: "reaper\0SteamLaunch\0AppId=2694490\0--\0/reaper\0",
        entorno: &[],
        inicio: "2026-12-22 12:00:00",
        carpeta_declarada: None,
        cwd: None,
    }
}

/// Auxiliar del sistema Windows con AppID positivo y carpeta de instalación heredada.
fn lsass() -> ProcesoDeFixture {
    ProcesoDeFixture {
        pid: 3002,
        ppid: 2999,
        comm: "lsass.exe",
        exe: Some(RUTA_PRELOADER),
        cmdline: CMDLINE_LSASS_CON_RUTA,
        entorno: ENTORNO_POE2,
        inicio: "2026-12-22 12:00:02",
        carpeta_declarada: Some(INSTALL_DIR_POE2),
        cwd: Some(INSTALL_DIR_POE2),
    }
}

/// Ejecutable legítimo del juego, con el mismo entorno heredado.
fn juego() -> ProcesoDeFixture {
    ProcesoDeFixture {
        pid: 3001,
        ppid: 2999,
        comm: "PathOfExileSteam.exe",
        exe: Some(RUTA_PRELOADER),
        cmdline: CMDLINE_JUEGO,
        entorno: ENTORNO_POE2,
        inicio: "2026-12-22 12:00:05",
        carpeta_declarada: Some(INSTALL_DIR_POE2),
        cwd: Some(INSTALL_DIR_POE2),
    }
}

/// Catálogo del lanzador con la ficha de PoE 2 (sintética).
fn catalogo_poe2() -> Vec<crate::evidencia_proceso::EntradaDeCatalogo> {
    vec![crate::evidencia_proceso::EntradaDeCatalogo {
        id_plataforma: Some(APPID_POE2.to_string()),
        plataforma: Some("steam".to_string()),
        launcher: "steam".to_string(),
        runner: Some("proton".to_string()),
        titulo: NOMBRE_COMERCIAL.to_string(),
        install_dir: Some(
            "/home/jugador/.local/share/Steam/steamapps/common/PathOfExile2".into(),
        ),
        wine_prefix: None,
        exec: None,
        runtime_configurado: None,
    }]
}

/// Biblioteca de Steam con el juego identificado por AppID.
fn biblioteca_poe2() -> Vec<crate::sessions::JuegoDeBiblioteca> {
    vec![crate::sessions::JuegoDeBiblioteca {
        appid: APPID_POE2,
        nombre: NOMBRE_COMERCIAL.to_string(),
        installdir: Some("PathOfExile2".to_string()),
    }]
}

/// Un paso del ciclo de vida, con lo que la pasada produce.
struct Traza {
    /// Grupos admitidos en el escaneo y su representante elegido.
    grupos: Vec<(u32, Option<String>)>,
    /// Papel asignado a cada pid observable en este paso.
    papeles: Vec<(u32, PapelEnElLanzamiento)>,
    /// Sesiones observadas tras la pasada, con su identidad efectiva.
    sesiones: Vec<(String, Option<u32>, Option<String>, Option<String>)>,
}

fn dir_temporal(nombre: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("thoriapp-r2c1-{}-{}", nombre, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("directorio temporal de prueba");
    d
}

/// Ejecuta **una pasada real** del servicio observador sobre la topología dada.
///
/// No construye la sesión a mano: inyecta los grupos que produce el escaneo de producción
/// (`escanear_desde_con_catalogo`) y deja que `paso()` haga el ciclo de vida, la identidad y
/// la persistencia. Es el mismo camino que seguiría el equipo del usuario.
fn una_pasada(
    servicio: &mut crate::sessions_service::ServicioDeSesiones,
    visibles: &[ProcesoDeFixture],
) -> Traza {
    let catalogo = catalogo_poe2();
    let rasgos: Vec<RasgosDeProceso> = visibles.iter().map(rasgos_para_pruebas).collect();
    let indice = crate::proceso_linux::IndiceDelCatalogo::de_catalogo(&catalogo);
    let escaneo = crate::proceso_linux::escanear_desde_con_catalogo(&rasgos, Some(&indice));

    // Papeles que la clasificación asigna a cada proceso visible de este paso.
    let es_raiz = crate::evidencia_proceso::raices_publico(&rasgos);
    let papeles = crate::evidencia_proceso::repartir_papeles_con_catalogo(
        &rasgos,
        &es_raiz,
        Some(&indice),
    );
    let papeles_de_este_paso: Vec<(u32, PapelEnElLanzamiento)> = rasgos
        .iter()
        .zip(papeles.iter())
        .map(|(r, papel)| (r.pid, papel.clone()))
        .collect();

    let grupos: Vec<(u32, Option<String>)> = escaneo
        .grupos
        .iter()
        .map(|g| (g.principal, g.nombres.first().cloned()))
        .collect();

    // Inyección: el mismo observador simulado que usan las pruebas del servicio.
    let claves: Vec<String> = escaneo
        .grupos
        .iter()
        .filter_map(|g| {
            g.miembros
                .iter()
                .find(|m| m.pid == g.principal)
                .map(crate::sessions_service::ayudas_de_prueba_r2c1::clave_de_proceso)
        })
        .collect();
    crate::sessions_service::ayudas_de_prueba_r2c1::inyectar(
        servicio,
        escaneo,
        catalogo.clone(),
        claves,
    );

    let _ = servicio.paso().expect("la pasada no falla");

    let sesiones: Vec<(String, Option<u32>, Option<String>, Option<String>)> = servicio
        .cargar()
        .expect("las sesiones se leen")
        .sesiones
        .into_iter()
        .filter(|s: &SesionDeEjecucion| s.evidencia_proceso == EvidenciaProceso::Observada)
        .map(|s| {
            (
                s.id.clone(),
                s.identidad.appid,
                s.identidad.nombre_observado.clone(),
                s.identidad.nombre_comercial.clone(),
            )
        })
        .collect();

    Traza {
        grupos,
        papeles: papeles_de_este_paso,
        sesiones,
    }
}

fn sesion_de_prueba(nombre: &str) -> crate::sessions_service::ServicioDeSesiones {
    let d = dir_temporal(nombre);
    let s = crate::sessions_service::servicio_en(d.join("sessions.json"));
    s.fijar_activo(true).unwrap();
    s
}

// ============================================================================
// Escenario A — primer escaneo: solo el auxiliar
// ============================================================================

/// Primer escaneo: únicamente el auxiliar estructuralmente identificado como componente del
/// sistema Windows, con AppID positivo y carpeta heredada.
///
/// Lo que se comprueba es lo que **debe** pasar: el auxiliar no representa al juego. Si el
/// grupo se admite y el auxiliar acaba siendo el representante y abre sesión, el defecto
/// está reproducido y esta prueba falla.
///
/// **DEFECTO RESIDUAL REPRODUCIDO (R2.C.1).** Esta prueba **falla** contra la implementación
/// actual y se conserva sin reparar, según el encargo. Causa: la exclusión de R2.C está en
/// `repartir_papeles_con_catalogo` y es **comparativa** (`hay_otro_candidato`). Cuando el
/// auxiliar es el **único** candidato del grupo —el juego aún no ha arrancado— la condición
/// no se cumple, la marca `ejecutable_del_juego_del_sistema` no degrada el papel y el
/// auxiliar queda como `EjecutableDelJuego` y representante del grupo.
///
/// Observado con la sonda: `solo_auxiliar` → `pid=3002 papel=EjecutableDelJuego`,
/// `grupo principal=3002 nombres=["lsass"]`; `auxiliar_y_juego` → `pid=3002 papel=Auxiliar`,
/// `principal=3001`. El defecto dura lo que dura el arranque: desaparece en cuanto el
/// ejecutable legítimo pasa a estar presente.
#[test]
fn r2c1_escenario_a_primer_escaneo_solo_auxiliar() {
    let mut s = sesion_de_prueba("r2c1-a");
    let traza = una_pasada(&mut s, &[reaper(), lsass()]);

    // El auxiliar no es `EjecutableDelJuego` ni candidato.
    let papel_lsass = traza
        .papeles
        .iter()
        .find(|(pid, _)| *pid == 3002)
        .map(|(_, p)| p.clone())
        .expect("el auxiliar está entre los procesos visibles");
    assert_ne!(
        papel_lsass,
        PapelEnElLanzamiento::EjecutableDelJuego,
        "el auxiliar del sistema Windows no puede ser EjecutableDelJuego: {:?}",
        traza.papeles
    );

    // Ninguna sesión observada puede tener como nombre observado el del auxiliar.
    for (id, _, observado, _) in &traza.sesiones {
        assert_ne!(
            observado.as_deref(),
            Some(NOMBRE_LSASS),
            "la sesión {} tiene el nombre del auxiliar como identidad: {:?}",
            id,
            traza.sesiones
        );
    }
}

// ============================================================================
// Escenario B — segundo escaneo: aparece el ejecutable legítimo
// ============================================================================

/// Segundo escaneo: el ejecutable legítimo aparece mientras el auxiliar continúa presente.
///
/// El recorrido temporal es el que importa: si la primera pasada abrió una sesión con el
/// auxiliar, esta pasada debe corregir la identidad de la sesión existente, no dejarla
/// contaminada.
///
/// **DEFECTO RESIDUAL REPRODUCIDO (R2.C.1).** Esta prueba **falla**: la sesión abierta en la
/// primera pasada queda identificada para siempre. El segundo escaneo ya elige bien
/// (`principal=3001`), pero la sesión existente **no corrige** `nombre_observado`, que sigue
/// siendo `lsass`. La razón es que la continuidad de ejecución se reconoce por solape de
/// claves y la sesión se adopta tal cual: `sesion_de_grupo_observada` devuelve `YaContado` y
/// la identidad guardada no se reevalúa.
#[test]
fn r2c1_escenario_b_segundo_escaneo_aparece_el_juego() {
    let mut s = sesion_de_prueba("r2c1-b");
    let _primera = una_pasada(&mut s, &[reaper(), lsass()]);
    let segunda = una_pasada(&mut s, &[reaper(), lsass(), juego()]);

    // En la segunda pasada se ve el ejecutable legítimo.
    assert!(
        segunda.papeles.iter().any(|(pid, papel)| *pid == 3001
            && *papel == PapelEnElLanzamiento::EjecutableDelJuego),
        "el ejecutable legítimo debe ser EjecutableDelJuego: {:?}",
        segunda.papeles
    );

    // La identidad efectiva de la sesión no puede quedar como `lsass`.
    for (id, appid, observado, _) in &segunda.sesiones {
        assert_ne!(
            observado.as_deref(),
            Some(NOMBRE_LSASS),
            "la sesión {} quedó con el nombre del auxiliar tras aparecer el juego: {:?}",
            id,
            segunda.sesiones
        );
        assert_eq!(
            *appid,
            Some(APPID_POE2),
            "la sesión {} debe estar identificada como PoE 2",
            id
        );
    }
}

// ============================================================================
// Escenario C — tercer escaneo: ambos procesos permanecen
// ============================================================================

/// Tercer escaneo con ambos procesos aún activos: la identidad no cambia ni se contamina.
/// La sesión no debe duplicarse ni pasar a nombrar al auxiliar.
///
/// **DEFECTO RESIDUAL REPRODUCIDO (R2.C.1).** Falla por la misma causa que el escenario B:
/// la sesión arrastra `nombre_observado = "lsass"` desde la primera pasada y ningún escaneo
/// posterior lo corrige.
#[test]
fn r2c1_escenario_c_tercer_escaneo_ambos_presentes() {
    let mut s = sesion_de_prueba("r2c1-c");
    let _primera = una_pasada(&mut s, &[reaper(), lsass()]);
    let segunda = una_pasada(&mut s, &[reaper(), lsass(), juego()]);
    let tercera = una_pasada(&mut s, &[reaper(), lsass(), juego()]);

    assert_eq!(
        tercera.sesiones.len(),
        segunda.sesiones.len(),
        "el tercer escaneo no cambia el número de sesiones observadas: {:?} vs {:?}",
        tercera.sesiones,
        segunda.sesiones
    );
    for (id, appid, observado, comercial) in &tercera.sesiones {
        assert_ne!(
            observado.as_deref(),
            Some(NOMBRE_LSASS),
            "la sesión {} volvió a nombrar al auxiliar: {:?}",
            id,
            tercera.sesiones
        );
        assert_eq!(*appid, Some(APPID_POE2));
        assert_eq!(comercial.as_deref(), Some(NOMBRE_COMERCIAL));
    }
}

// ============================================================================
// Escenario D — control histórico de Wine (wineboot.exe primero)
// ============================================================================

/// Control histórico de Wine: el **primer** argumento de la línea es `wineboot.exe` (un
/// binario del sistema) y el `.exe` del juego va detrás.
///
/// El proceso legítimo debe seguir siendo detectable y representante: la exclusión
/// comparativa no puede confundir el proceso del juego con un auxiliar.
#[test]
fn r2c1_escenario_d_wineboot_primero_sigue_siendo_detectable() {
    // Fixture **histórica** (Star Valor en Lutris con Wine, `directory` vacío y sin AppID):
    // el primer argumento del proceso Windows es `C:\windows\system32\wineboot.exe` y el
    // `.exe` del juego va detrás.
    let catalogo = crate::proceso_linux::pruebas_de_regresion::catalogo_real_publico();
    let escaneo = crate::proceso_linux::pruebas_de_regresion::escanear_fixture_con_catalogo(
        crate::fixtures_procesos::STAR_VALOR_WINE,
        &catalogo,
    );
    assert_eq!(
        escaneo.grupos.len(),
        1,
        "el juego bajo Wine sigue formando un grupo"
    );
    assert_eq!(
        escaneo.grupos[0].principal, 652010,
        "el proceso del juego es el representante aunque su primer argumento sea wineboot.exe: {:?}",
        escaneo.grupos[0]
    );
    assert!(
        !es_auxiliar("Star Valor.exe"),
        "el ejecutable del juego no es un auxiliar"
    );
}

// ============================================================================
// Asociación posterior de una grabación sin AppID
// ============================================================================

/// Tras el recorrido temporal, una grabación **sin AppID** (`0`) se acredita por identidad
/// nominal correcta con cobertura temporal suficiente.
///
/// **DEFECTO RESIDUAL REPRODUCIDO (R2.C.1).** La asociación **sí** acredita (`Verificada`),
/// pero sobre una sesión cuya identidad observada es `lsass`: el AppID del grupo coincide y
/// la ventana temporal encaja, así que la grabación queda atribuida a una sesión contaminada
/// en el nombre. Esta prueba falla en la aserción de identidad observada, no en la de
/// asociación.
#[test]
fn r2c1_asociacion_sin_appid_tras_el_recorrido_temporal() {
    use crate::sessions::{
        evaluar_asociacion, Asociacion, Impedimento, VentanaDeGrabacion,
    };

    let mut s = sesion_de_prueba("r2c1-asoc");
    let _primera = una_pasada(&mut s, &[reaper(), lsass()]);
    let segunda = una_pasada(&mut s, &[reaper(), lsass(), juego()]);
    assert!(
        !segunda.sesiones.is_empty(),
        "hay una sesión observada tras el arranque: {:?}",
        segunda.sesiones
    );

    let sesion = s
        .cargar()
        .expect("se leen las sesiones")
        .sesiones
        .into_iter()
        .find(|x| x.evidencia_proceso == EvidenciaProceso::Observada)
        .expect("una sesión observada");

    let ventana = VentanaDeGrabacion {
        inicio: Some("2026-12-22 12:01:00".to_string()),
        duracion_segundos: Some(600.0),
    };
    let eval = evaluar_asociacion(&sesion, Some(APPID_GRABACION), NOMBRE_COMERCIAL, &ventana);
    assert_eq!(
        eval.asociacion,
        Asociacion::Verificada,
        "sin AppID, el nombre comercial acredita la grabación: {:?}",
        eval
    );
    assert_eq!(eval.impedimento, Impedimento::Ninguno);
    assert!(eval.asociacion.permite_atribuir());

    // La evidencia que acredita la grabación no puede ser el nombre del auxiliar: si la
    // sesión quedó nombrada «lsass», la acreditación se apoya en una identidad contaminada
    // aunque el AppID del grupo también coincida.
    assert_ne!(
        sesion.identidad.nombre_observado.as_deref(),
        Some(NOMBRE_LSASS),
        "la sesión no puede estar nombrada como el auxiliar: {:?}",
        sesion.identidad
    );
    assert_eq!(
        sesion.identidad.nombre_observado.as_deref(),
        Some(NOMBRE_EJECUTABLE),
        "el nombre observado debe ser el del ejecutable legítimo: {:?}",
        sesion.identidad
    );
}


#[test]
fn r2c3_identidad_estable_y_asociacion_nominal() {
    use crate::sessions::{evaluar_asociacion, Asociacion, VentanaDeGrabacion};
    let mut s = sesion_de_prueba("r2c3-nominal");
    assert!(una_pasada(&mut s, &[reaper(), lsass()]).sesiones.is_empty());
    let segunda = una_pasada(&mut s, &[reaper(), lsass(), juego()]);
    assert_eq!(segunda.sesiones.len(), 1);
    assert_eq!(segunda.sesiones[0].2.as_deref(), Some(NOMBRE_EJECUTABLE));
    let tercera = una_pasada(&mut s, &[reaper(), lsass(), juego()]);
    assert_eq!(segunda.sesiones, tercera.sesiones);
    let sesion = s.cargar().expect("sesiones").sesiones.into_iter()
        .find(|x| x.evidencia_proceso == EvidenciaProceso::Observada).expect("sesion");
    let ventana = VentanaDeGrabacion {
        inicio: Some("2026-12-22 12:01:00".to_string()),
        duracion_segundos: Some(600.0),
    };
    for nombre in [NOMBRE_EJECUTABLE, NOMBRE_COMERCIAL] {
        let eval = evaluar_asociacion(&sesion, Some(0), nombre, &ventana);
        assert_eq!(eval.asociacion, Asociacion::Verificada, "{nombre}: {eval:?}");
    }
}
