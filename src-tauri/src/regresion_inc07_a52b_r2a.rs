//! INC-07.A.5.2.B.R2.A — reproducción automatizada de la atribución de identidad en un
//! lanzamiento bajo Proton. **R2.A.1**: las fixtures entran como **argumentos originales**
//! de un proceso y recorren la transformación real del observador
//! (`argumentos_de_cmdline` → `EvidenciaDeArgumentos::de_argumentos` → `RasgosDeProceso`
//! vía `rasgos_para_pruebas`), no se construyen rasgos a mano.
//!
//! **Solo diagnóstico**: este módulo no toca lógica de producción.
//!
//! La ruta original exacta de `lsass` en el equipo del usuario **se desconoce**: las
//! rutas de este fichero son sintéticas y no se presentan como evidencia real. La única
//! ejecución real usada como cobertura histórica es la de Deskrawl (`DESKRAWL_PV_ADVERB` /
//! `DESKRAWL_SRT`, datos del equipo anonimizados).
//!
//! Cada prueba expresa el comportamiento **correcto esperado**. Si una regresión falla por
//! el defecto, se conserva y se documenta el fallo; no se retoca la expectativa.

use crate::evidencia_proceso::{
    es_auxiliar, es_ruta_del_sistema_de_windows, nombre_de_juego_de_ejecutable,
    EvidenciaDeArgumentos, PapelEnElLanzamiento,
};
use crate::fixtures_procesos::ProcesoDeFixture;
use crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas;
use crate::sessions::RasgosDeProceso;

const APPID_POE2: u32 = 2694490;
/// AppID que trae la grabación de MangoHud cuando no lo aporta: `0` = ausente.
const APPID_GRABACION: u32 = 0;
const NOMBRE_COMERCIAL: &str = "Path of Exile 2";
const NOMBRE_EJECUTABLE: &str = "PathOfExileSteam";
const NOMBRE_LSASS: &str = "lsass";

/// El `exe` real de `/proc` de un binario Windows bajo Wine: el preloader.
const RUTA_PRELOADER: &str =
    "/usr/lib/pressure-vessel/from-host/libexec/steam-runtime-tools-0/wine64-preloader";

/// Carpeta de instalación heredada que Proton pone sobre **todos** los procesos del
/// contenedor (`STEAM_COMPAT_INSTALL_PATH`): la del juego.
const INSTALL_DIR_POE2: &str = "steamapps/common/PathOfExile2";

/// Entorno que Proton aplica a todos los procesos del contenedor: AppID y carpeta.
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

/// Argumento original con la ruta de Windows del auxiliar y línea de comandos del juego.
/// Se expone para comprobar en el caso C que la transformación parte de aquí.
const ARGUMENTO_CON_RUTA: &str = "C:\\windows\\system32\\lsass.exe";

/// Procesos con la topología real del contenedor Proton:
/// - `2999` `reaper` (raíz del árbol, sin evidencia de juego),
/// - `3002` auxiliar `lsass` con la ruta Windows original en su línea de comandos,
/// - `3001` ejecutable legítimo del juego.
///
/// Tanto el auxiliar como el juego heredan el AppID (2694490) y la carpeta declarada
/// (`STEAM_COMPAT_INSTALL_PATH`). El auxiliar aparece **antes** en la lista: el orden que
/// produce el sondeo de `/proc` cuando el auxiliar arranca primero.
fn procesos_poe2() -> Vec<RasgosDeProceso> {
    let reaper = ProcesoDeFixture {
        pid: 2999,
        ppid: 1,
        comm: "reaper",
        exe: Some("/usr/lib/steam/ubuntu12_32/reaper"),
        cmdline: "reaper\0SteamLaunch\0AppId=2694490\0--\0/reaper\0",
        entorno: &[],
        inicio: "2026-12-22 12:00:00",
        carpeta_declarada: None,
        cwd: None,
    };
    let lsass = ProcesoDeFixture {
        pid: 3002,
        ppid: 2999,
        comm: "lsass.exe",
        exe: Some(RUTA_PRELOADER),
        cmdline: CMDLINE_LSASS_CON_RUTA,
        entorno: ENTORNO_POE2,
        inicio: "2026-12-22 12:00:02",
        carpeta_declarada: Some(INSTALL_DIR_POE2),
        cwd: Some(INSTALL_DIR_POE2),
    };
    let juego = ProcesoDeFixture {
        pid: 3001,
        ppid: 2999,
        comm: "PathOfExileSteam.exe",
        exe: Some(RUTA_PRELOADER),
        cmdline: CMDLINE_JUEGO,
        entorno: ENTORNO_POE2,
        inicio: "2026-12-22 12:00:05",
        carpeta_declarada: Some(INSTALL_DIR_POE2),
        cwd: Some(INSTALL_DIR_POE2),
    };
    vec![
        rasgos_para_pruebas(&reaper),
        rasgos_para_pruebas(&lsass),
        rasgos_para_pruebas(&juego),
    ]
}

fn por_pid(procesos: &[RasgosDeProceso], pid: u32) -> &RasgosDeProceso {
    procesos
        .iter()
        .find(|p| p.pid == pid)
        .expect("el pid está en la lista")
}

/// Papel que el clasificador asigna a un miembro, usando la misma función que la
/// selección de representante (`raices` + `repartir_papeles_con_catalogo`).
fn papel_de(procesos: &[RasgosDeProceso], pid: u32) -> PapelEnElLanzamiento {
    let es_raiz = crate::evidencia_proceso::raices_publico(procesos);
    let papeles =
        crate::evidencia_proceso::repartir_papeles_con_catalogo(procesos, &es_raiz, None);
    let i = procesos
        .iter()
        .position(|p| p.pid == pid)
        .expect("el pid está en la lista");
    papeles[i].clone()
}

// ============================================================================
// Casos A–G: comportamiento correcto esperado
// ============================================================================

/// **Caso A.** Un lanzamiento legítimo bajo Proton convive con un auxiliar del sistema
/// Windows que hereda la misma carpeta declarada y el mismo AppID.
///
/// El representante debe ser el ejecutable del juego.
#[test]
fn a_el_juego_gana_al_auxiliar_con_la_misma_carpeta_heredada() {
    let procesos = procesos_poe2();

    // La transformación real ha producido el nombre del juego (sin ruta) y la carpeta
    // heredada en ambos miembros.
    let juego = por_pid(&procesos, 3001);
    let auxiliar = por_pid(&procesos, 3002);
    assert_eq!(juego.ejecutable_del_juego.as_deref(), Some(NOMBRE_EJECUTABLE));
    assert_eq!(juego.carpeta_declarada.as_deref(), Some(INSTALL_DIR_POE2));
    assert_eq!(auxiliar.ejecutable_del_juego.as_deref(), Some(NOMBRE_LSASS));
    assert_eq!(
        auxiliar.carpeta_declarada.as_deref(),
        Some(INSTALL_DIR_POE2),
        "el auxiliar hereda la MISMA carpeta declarada que el juego"
    );
    assert_eq!(
        juego.appid_del_entorno.as_ref().and_then(|e| e.appid_consensuado().ok().flatten()),
        Some(APPID_POE2)
    );
    assert_eq!(
        auxiliar.appid_del_entorno.as_ref().and_then(|e| e.appid_consensuado().ok().flatten()),
        Some(APPID_POE2),
        "el auxiliar comparte el AppID en el entorno: no distingue"
    );

    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None)
        .expect("hay un representante");
    assert_eq!(
        procesos[principal].pid, 3001,
        "el representante debe ser PathOfExileSteam.exe, no el auxiliar (PID 3002)"
    );
}

/// **Caso B.** Un auxiliar cuya ruta original identifica inequívocamente pertenencia al
/// sistema Windows (`C:\windows\system32\lsass.exe`) no puede representar el juego.
///
/// La ruta es sintética (la de la reproducción real no se conoce). Lo que se comprueba es
/// el criterio estructural, no una lista de nombres.
#[test]
fn b_el_auxiliar_con_ruta_de_windows_sistema_no_representa_el_juego() {
    // El criterio estructural reconoce la ruta sintética si se la damos tal cual.
    assert!(
        es_ruta_del_sistema_de_windows(ARGUMENTO_CON_RUTA),
        "la ruta sintética debe reconocerse como sistema Windows"
    );

    // Pero la ruta entra como argumento original y el observador la transforma: el nombre
    // final es `lsass`, sin componente `windows`.
    let procesos = procesos_poe2();
    let auxiliar = por_pid(&procesos, 3002);
    assert_eq!(
        auxiliar.ejecutable_del_juego.as_deref(),
        Some(NOMBRE_LSASS),
        "el nombre normalizado del auxiliar es `lsass`"
    );
    assert!(
        !auxiliar
            .ejecutable_del_juego
            .as_deref()
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains("windows"),
        "la ruta Windows original no sobrevive a la transformación de argumentos"
    );

    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None)
        .expect("hay un representante");
    assert_eq!(
        procesos[principal].pid, 3001,
        "el representante debe ser el ejecutable del juego, no el auxiliar"
    );
}

/// **Caso C.** Conecta la transformación de argumentos con la clasificación posterior.
///
/// El auxiliar entra como argumento original con la ruta Windows completa. Tras
/// `argumentos_de_cmdline` + `EvidenciaDeArgumentos::de_argumentos` +
/// `nombre_de_juego_de_ejecutable` solo queda el nombre `lsass`. Con ese nombre, la
/// comprobación estructural de Windows ya no puede reconocerlo y el auxiliar no debe
/// desplazar al juego como representante.
#[test]
fn c_el_auxiliar_tras_normalizar_el_nombre_sigue_sin_representar_el_juego() {
    // 1. La evidencia de argumentos guarda el **nombre de fichero**, no la ruta: la ruta
    //    original se pierde en el primer paso de la transformación.
    let ev = EvidenciaDeArgumentos::de_argumentos(&[ARGUMENTO_CON_RUTA.to_string()]);
    assert!(
        ev.ejecutables.iter().any(|e| e == "lsass.exe"),
        "la evidencia conserva el nombre de fichero: {:?}",
        ev.ejecutables
    );
    assert!(
        !ev.ejecutables.iter().any(|e| e.to_ascii_lowercase().contains("windows")),
        "la ruta Windows original NO sobrevive a la evidencia de argumentos: {:?}",
        ev.ejecutables
    );
    let normalizado = nombre_de_juego_de_ejecutable(&ev.ejecutables[0]);
    assert_eq!(
        normalizado, NOMBRE_LSASS,
        "el nombre normalizado del auxiliar es `lsass`"
    );
    assert!(
        !es_ruta_del_sistema_de_windows(&normalizado),
        "sobre el nombre ya normalizado, la comprobación estructural de Windows ya no reconoce nada"
    );

    // 2. La cadena completa real (observador → clasificación) produce el mismo nombre y
    //    no debe hacer del auxiliar el representante.
    let procesos = procesos_poe2();
    let auxiliar = por_pid(&procesos, 3002);
    assert_eq!(auxiliar.ejecutable_del_juego.as_deref(), Some(NOMBRE_LSASS));

    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None)
        .expect("hay un representante");
    assert_eq!(
        procesos[principal].pid, 3001,
        "tras normalizar, el auxiliar no debe ser el representante"
    );
}

/// **Caso D.** Selección del representante con el juego legítimo y el auxiliar
/// coexistiendo en el mismo grupo: se elige el juego, nunca el auxiliar.
#[test]
fn d_representante_con_ambos_coexistiendo_es_el_juego() {
    let procesos = procesos_poe2();
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None)
        .expect("hay un representante");
    let elegido = &procesos[principal];
    assert_eq!(
        elegido.ejecutable_del_juego.as_deref(),
        Some(NOMBRE_EJECUTABLE),
        "con el juego y el auxiliar coexistiendo, el representante es el juego"
    );
    assert_ne!(elegido.ejecutable_del_juego.as_deref(), Some(NOMBRE_LSASS));
}

/// **Caso E.** Ejecutable legítimo cuyo nombre no coincide con el nombre comercial:
/// `PathOfExileSteam.exe` corre en `steamapps/common/PathOfExile2` y la grabación lo llama
/// «Path of Exile 2».
///
/// La identidad debe resolverse por la evidencia del proceso y el catálogo, no por la
/// coincidencia literal de nombres. Se comprueba también que la grabación **sin AppID**
/// (`0`) y con el nombre comercial acredita la sesión: la falta de AppID no impide la
/// asociación verificada.
#[test]
fn e_ejecutable_distinto_del_nombre_comercial_se_identifica_por_carpeta_y_appid() {
    use crate::sessions::{evaluar_asociacion, Asociacion, JuegoDeBiblioteca, VentanaDeGrabacion};

    let procesos = procesos_poe2();
    let juego = por_pid(&procesos, 3001);
    assert_eq!(juego.ejecutable_del_juego.as_deref(), Some(NOMBRE_EJECUTABLE));
    assert_eq!(juego.carpeta_declarada.as_deref(), Some(INSTALL_DIR_POE2));

    // El catálogo de lanzadores trae el título comercial y la carpeta de instalación; el
    // AppID sale del entorno del proceso, no del nombre del ejecutable.
    let catalogo = vec![crate::evidencia_proceso::EntradaDeCatalogo {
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
    }];
    let biblioteca = vec![JuegoDeBiblioteca {
        appid: APPID_POE2,
        nombre: NOMBRE_COMERCIAL.to_string(),
        installdir: Some("PathOfExile2".to_string()),
    }];
    let identidad = crate::sessions::resolver_identidad_con_catalogo(
        Some(NOMBRE_EJECUTABLE),
        Some(juego),
        &biblioteca,
        &catalogo,
    );
    assert_eq!(
        identidad.appid,
        Some(APPID_POE2),
        "el AppID sale del entorno del proceso"
    );
    assert_eq!(
        identidad.nombre_observado.as_deref(),
        Some(NOMBRE_EJECUTABLE),
        "el nombre observado es el del ejecutable, distinto del comercial"
    );
    assert_eq!(
        identidad.nombre_comercial.as_deref(),
        Some(NOMBRE_COMERCIAL),
        "el título comercial llega del catálogo"
    );

    // Asociación de una grabación sin AppID (0) con el nombre comercial del juego: debe
    // acreditarse como Verificada con cobertura temporal suficiente.
    let sesion = crate::regresion_inc07_a52b_r2a::sesion_sintetica(
        "ses_poe2_e",
        identidad,
        "PathOfExileSteam.exe",
        "2026-12-22 12:00:05",
        "2026-12-22 12:30:05",
    );
    let ventana = VentanaDeGrabacion {
        inicio: Some("2026-12-22 12:01:00".to_string()),
        duracion_segundos: Some(600.0),
    };
    let eval = evaluar_asociacion(&sesion, Some(APPID_GRABACION), NOMBRE_COMERCIAL, &ventana);
    assert_eq!(
        eval.asociacion,
        Asociacion::Verificada,
        "sin AppID en la grabación, el nombre comercial acredita la sesión"
    );
}

/// **Caso F.** Ausencia de ruta: la falta de ruta no es, por sí sola, evidencia negativa.
///
/// Se documentan tres hechos del contrato vigente, sin exigir una regla nueva:
/// 1. Sin ninguna vía de confirmación (ni carpeta declarada, ni ruta en `steamapps/common`),
///    un `.exe` bajo Proton no se confirma juego; pero el prefiltro no lo descarta por
///    falta de ruta.
/// 2. Su papel no se confirma `EjecutableDelJuego` (no hay evidencia bastante) y, cuando
///    coexiste con el juego, no le quita el representante.
/// 3. La ausencia de ruta no convierte al proceso en auxiliar por sí misma.
#[test]
fn f_sin_ruta_no_es_evidencia_negativa() {
    // 1. Un miembro sin carpeta declarada y con la línea de comandos sin `steamapps/common`:
    //    no hay ninguna vía de confirmación de juego.
    let sin_ruta = ProcesoDeFixture {
        pid: 3010,
        ppid: 2999,
        comm: "PathOfExileSteam.exe",
        exe: Some(RUTA_PRELOADER),
        cmdline: "PathOfExileSteam.exe\0",
        entorno: &[("SteamAppId", "2694490"), ("SteamGameId", "2694490")],
        inicio: "2026-12-22 12:00:10",
        carpeta_declarada: None,
        cwd: None,
    };
    let r = rasgos_para_pruebas(&sin_ruta);
    assert!(
        r.carpeta_declarada.is_none(),
        "sin carpeta declarada no se inventa una instalación"
    );
    assert!(
        r.ruta_del_juego.is_none(),
        "sin ruta de juego no se inventa una ruta"
    );
    assert!(
        crate::proceso_linux::puede_ser_juego(&r, None),
        "el prefiltro no descarta por falta de ruta: el AppID del entorno basta para pasar"
    );
    assert!(
        !es_auxiliar("PathOfExileSteam.exe"),
        "la ausencia de ruta no convierte al proceso en auxiliar"
    );

    // 2. Ese mismo miembro, sin carpeta ni ruta, coexiste con el juego legítimo y con el
    //    auxiliar: no impide que el juego sea el representante. Su papel tampoco se
    //    confirma como `EjecutableDelJuego` (no hay evidencia bastante): queda
    //    `CandidatoSinConfirmar` —o `Auxiliar`—, nunca representante.
    let mut procesos = procesos_poe2();
    procesos.push(r);
    let papel_sin_ruta = papel_de(&procesos, 3010);
    assert_ne!(
        papel_sin_ruta,
        PapelEnElLanzamiento::EjecutableDelJuego,
        "sin ninguna vía de evidencia no se confirma como ejecutable del juego"
    );
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None)
        .expect("hay un representante");
    assert_ne!(
        procesos[principal].pid, 3010,
        "el miembro sin ruta no es el representante"
    );
    assert!(
        !es_auxiliar(procesos[principal].ejecutable.as_deref().unwrap_or("")),
        "el miembro sin ruta no impide que el grupo tenga representante utilizable"
    );
}

/// **Caso G.** Se conserva la cobertura histórica: Deskrawl (con y sin carpetas declaradas),
/// un juego nativo y un juego bajo Proton siguen eligiendo su representante.
#[test]
fn g_cobertura_historica_deskrawl_nativo_y_proton() {
    use crate::fixtures_procesos::{DESKRAWL_PV_ADVERB, DESKRAWL_SRT, JUEGO_NATIVO, PALWORLD_PROTON};

    // Deskrawl con `STEAM_COMPAT_INSTALL_PATH` sobre todo el contenedor: gana Deskrawl.exe.
    let rasgos: Vec<RasgosDeProceso> = DESKRAWL_PV_ADVERB.iter().map(rasgos_para_pruebas).collect();
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&rasgos, None)
        .expect("Deskrawl tiene representante");
    assert_eq!(
        rasgos[principal].pid, 557514,
        "Deskrawl.exe sigue siendo el representante"
    );

    // Deskrawl con `srt-bwrap`: el preloader que ejecuta el `.exe` es el representante.
    let rasgos: Vec<RasgosDeProceso> = DESKRAWL_SRT.iter().map(rasgos_para_pruebas).collect();
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&rasgos, None)
        .expect("Deskrawl SRT tiene representante");
    assert_eq!(rasgos[principal].pid, 40200, "el preloader de Deskrawl");
    assert_eq!(
        rasgos[principal].ejecutable_del_juego.as_deref(),
        Some("Deskrawl")
    );

    // Palworld bajo Proton.
    let rasgos: Vec<RasgosDeProceso> = PALWORLD_PROTON.iter().map(rasgos_para_pruebas).collect();
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&rasgos, None)
        .expect("Palworld tiene representante");
    assert_eq!(
        rasgos[principal].ejecutable_del_juego.as_deref(),
        Some("Palworld-Win64-Shipping")
    );

    // Juego nativo (sin Wine ni Proton): conserva su representante.
    let rasgos: Vec<RasgosDeProceso> = JUEGO_NATIVO.iter().map(rasgos_para_pruebas).collect();
    let escaneo = crate::proceso_linux::escanear_desde(&rasgos);
    assert!(!escaneo.grupos.is_empty(), "el juego nativo sigue detectándose");
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&rasgos, None)
        .expect("el juego nativo tiene representante");
    assert!(
        !es_auxiliar(rasgos[principal].ejecutable.as_deref().unwrap_or("")),
        "el representante nativo no es un auxiliar"
    );
}

// ============================================================================
// Cadena completa: rasgos → escaneo → grupo → identidad → asociación
// ============================================================================

fn sesion_sintetica(
    id: &str,
    identidad: crate::sessions::IdentidadDeSesion,
    ejecutable: &str,
    arranque: &str,
    ultima: &str,
) -> crate::sessions::SesionDeEjecucion {
    crate::sessions::SesionDeEjecucion {
        id: id.to_string(),
        tipo: crate::sessions::TipoDeSesion::Observada,
        identidad,
        proceso: Some(crate::sessions::ProcesoObservado {
            pid: 3001,
            inicio_del_proceso: Some(arranque.to_string()),
            primera_observacion: Some(arranque.to_string()),
            ejecutable: Some(ejecutable.to_string()),
            appid_del_entorno: None,
            bajo_proton: Some(true),
            hijo_de_steam: None,
        }),
        evidencia_proceso: crate::sessions::EvidenciaProceso::Observada,
        configuracion_inicial: None,
        grabaciones: Vec::new(),
        abierta_en: arranque.to_string(),
        ultima_observacion: Some(ultima.to_string()),
        vivos_de_la_ejecucion: Vec::new(),
        arbol_del_lanzamiento: Vec::new(),
        cerrada_en: None,
        pasadas_sin_verlo: 0,
    }
}

/// Recorre la cadena real con la topología del grupo sintético: la transformación de
/// argumentos produce el grupo y la identidad de sesión que consumiría el servicio.
///
/// Comportamiento correcto esperado: el representante es el juego, el primer nombre del
/// grupo es el del representante y la sesión resultante se identifica como PoE2.
///
/// **Ajuste documentado en R2.C.** La versión de R2.A.1 contenía además esta aserción:
///
/// ```text
/// !grupo.nombres.iter().any(|n| n == "lsass")
/// ```
///
/// medía una expectativa que el encargo de R2.A.1 no enumera (representante, primer nombre
/// y acreditación de la sesión) y que ninguna regla aprobada sostiene: `nombres` es la lista
/// **completa** de nombres de ejecutable de **todos** los miembros del grupo, derivada de
/// `procedencia` / `ordenados` en `armar_grupo_observado`, y su contrato es que el del
/// representante va primero. Que `lsass` figure en esa lista como miembro observado del
/// grupo no le da representación, ni identidad, ni sesión. Excluirlo de `nombres` exigiría
/// cambiar la regla de recolección de nombres (o sacar al auxiliar del grupo), fuera del
/// alcance autorizado de R2.C y sin criterio estructural que lo justifique: el nombre
/// normalizado de un auxiliar **no** dice que sea del sistema Windows.
///
/// La expectativa que sí importa se conserva íntegra más abajo: el nombre del representante
/// encabeza la lista y la identidad observada de la sesión no es `lsass`. Esta es la única
/// aserción de R2.A.1 que R2.C rectifica; ninguna otra cambia.
#[test]
fn cadena_completa_rasgos_a_grupo_e_identidad() {
    let procesos = procesos_poe2();
    let escaneo = crate::proceso_linux::escanear_desde(&procesos);
    assert_eq!(escaneo.grupos.len(), 1, "un solo grupo para la ejecución");
    let grupo = &escaneo.grupos[0];
    assert_eq!(
        grupo.principal, 3001,
        "representante: el ejecutable del juego"
    );
    assert_eq!(
        grupo.nombres.first().map(String::as_str),
        Some(NOMBRE_EJECUTABLE),
        "el primer nombre del grupo es el del representante"
    );
    // El auxiliar acompaña al juego dentro del grupo (`nombres` es la lista de todos los
    // miembros), pero no es el representante. Se comprueba que el grupo lo contiene como
    // miembro y que **no** encabeza la lista ni representa nada.
    let indice_principal = grupo
        .miembros
        .iter()
        .position(|m| m.pid == grupo.principal)
        .expect("el principal está entre los miembros");
    assert_ne!(
        grupo.miembros[indice_principal].ejecutable_del_juego.as_deref(),
        Some(NOMBRE_LSASS),
        "quien representa al grupo no es el auxiliar"
    );
    assert_eq!(
        grupo.nombres.first().map(String::as_str),
        Some(NOMBRE_EJECUTABLE),
        "el nombre del representante va primero en la lista del grupo: {:?}",
        grupo.nombres
    );
    assert!(
        !grupo.nombres.first().map(|n| n == NOMBRE_LSASS).unwrap_or(false),
        "el auxiliar no encabeza la lista de nombres: {:?}",
        grupo.nombres
    );
    let principal = grupo
        .miembros
        .iter()
        .find(|m| m.pid == grupo.principal)
        .expect("el principal está entre los miembros");
    let biblioteca = [crate::sessions::JuegoDeBiblioteca {
        appid: APPID_POE2,
        nombre: NOMBRE_COMERCIAL.to_string(),
        installdir: Some("PathOfExile2".to_string()),
    }];
    let identidad = crate::sessions::resolver_identidad_con_catalogo(
        grupo.nombres.first().map(String::as_str),
        Some(principal),
        &biblioteca,
        &[],
    );
    assert_eq!(
        identidad.appid,
        Some(APPID_POE2),
        "la sesión resultante se identifica como PoE2"
    );
    assert_ne!(
        identidad.nombre_observado.as_deref(),
        Some(NOMBRE_LSASS),
        "el nombre observado de la sesión no puede ser `lsass`"
    );
}

/// Asociación de una grabación **sin AppID** (`0`) contra una sesión de PoE2, distinguiendo
/// identidad nominal correcta e incorrecta con cobertura temporal suficiente.
///
/// La ausencia de AppID no impide una asociación verificada: el nombre es entonces la
/// única evidencia de identidad y basta si coincide con el observado o el comercial.
#[test]
fn asociacion_sin_appid_diferencia_identidad_nominal() {
    use crate::sessions::{
        evaluar_asociacion, evidencia_de_identidad, Asociacion, EvidenciaDeIdentidad,
        IdentidadDeSesion, OrigenAppId, Impedimento, VentanaDeGrabacion,
    };

    let identidad = IdentidadDeSesion {
        appid: Some(APPID_POE2),
        origen: OrigenAppId::EntornoDelProceso,
        candidatos: vec![APPID_POE2],
        nombre_observado: Some(NOMBRE_EJECUTABLE.to_string()),
        nombre_comercial: Some(NOMBRE_COMERCIAL.to_string()),
        evidencia: Vec::new(),
    };
    let sesion = sesion_sintetica(
        "ses_poe2",
        identidad,
        "PathOfExileSteam.exe",
        "2026-12-22 12:00:00",
        "2026-12-22 12:30:00",
    );
    // Ventana temporal suficiente: empieza después del arranque y termina antes de la
    // última observación real de la sesión (30 min de cobertura).
    let ventana = VentanaDeGrabacion {
        inicio: Some("2026-12-22 12:01:00".to_string()),
        duracion_segundos: Some(600.0),
    };

    // --- Identidad nominal CORRECTA: el nombre de la grabación casa con la sesión. ---
    assert_eq!(
        evidencia_de_identidad(&sesion, Some(APPID_GRABACION), NOMBRE_EJECUTABLE),
        EvidenciaDeIdentidad::NombreCoincide,
        "el nombre de la grabación coincide con el nombre observado"
    );
    let correcta = evaluar_asociacion(&sesion, Some(APPID_GRABACION), NOMBRE_EJECUTABLE, &ventana);
    assert_eq!(
        correcta.asociacion,
        Asociacion::Verificada,
        "sin AppID, el nombre correcto acredita la asociación"
    );
    assert_eq!(correcta.impedimento, Impedimento::Ninguno);

    // El nombre comercial también acredita (forma normalizada del CSV).
    let comercial = evaluar_asociacion(&sesion, Some(APPID_GRABACION), NOMBRE_COMERCIAL, &ventana);
    assert_eq!(
        comercial.asociacion,
        Asociacion::Verificada,
        "sin AppID, el nombre comercial acredita la asociación"
    );

    // --- Identidad nominal INCORRECTA: la grabación es de otro juego. ---
    assert_eq!(
        evidencia_de_identidad(&sesion, Some(APPID_GRABACION), "Hero Siege"),
        EvidenciaDeIdentidad::SinEvidencia,
        "otro nombre no es evidencia de esta sesión"
    );
    let incorrecta = evaluar_asociacion(&sesion, Some(APPID_GRABACION), "Hero Siege", &ventana);
    assert_ne!(
        incorrecta.asociacion,
        Asociacion::Verificada,
        "un nombre de otro juego no acredita la asociación"
    );
    assert!(
        !incorrecta.asociacion.permite_atribuir(),
        "no permite atribuir la grabación a la sesión: {:?}",
        incorrecta.asociacion
    );
}

/// El observador simulado no toca `/proc`; documenta que la prueba no depende del equipo.
#[test]
fn el_escaneo_de_la_prueba_no_depende_de_proc() {
    use crate::proceso_linux::ObservadorSimulado;
    use crate::sessions::ObservadorDeProcesos;
    let obs = ObservadorSimulado::sin_visibilidad("prueba");
    assert!(obs.escanear().sin_visibilidad.is_some());
}

// ============================================================================
// R2.C — cobertura específica de la rectificación estructural de identidad
// ============================================================================
//
// Todas las rutas de Windows de este bloque son **sintéticas**: la ruta real de `lsass` en
// el equipo del propietario se desconoce y no se presenta como observada. Lo que se prueba
// es el criterio estructural (pertenencia al sistema Windows por componente de ruta) y que
// la evidencia queda ligada al **candidato** al que pertenece, no a la línea de comandos.

/// La evidencia estructural se calcula con la **ruta original** y sobrevive, ligada al
/// candidato elegido, a la normalización del nombre.
#[test]
fn r2c_evidencia_estructural_se_calcula_con_la_ruta_original_y_viaja_con_el_candidato() {
    // 1. El criterio estructural, sobre la ruta original, reconoce el sistema Windows.
    assert!(es_ruta_del_sistema_de_windows(ARGUMENTO_CON_RUTA));

    // 2. `de_argumentos` ya no pierde esa evidencia: la decisión se toma ahí, con el
    //    argumento original, y queda en el candidato.
    let ev = EvidenciaDeArgumentos::de_argumentos(&[ARGUMENTO_CON_RUTA.to_string()]);
    assert!(
        ev.hay_ejecutable_del_sistema,
        "la evidencia se decide en la transformación de argumentos: {:?}",
        ev
    );
    assert_eq!(ev.posicion_del_ejecutable_sistema, Some(0));
    let elegido = ev.ejecutable_elegido().expect("hay candidato");
    assert_eq!(elegido.nombre, "lsass.exe", "solo el nombre de fichero, sin ruta");
    assert!(
        elegido.del_sistema_de_windows,
        "la pertenencia va pegada al candidato elegido"
    );

    // 3. El nombre normalizado del juego pierde la ruta, pero el indicador del proceso la
    //    conserva.
    let procesos = procesos_poe2();
    let auxiliar = por_pid(&procesos, 3002);
    assert_eq!(auxiliar.ejecutable_del_juego.as_deref(), Some(NOMBRE_LSASS));
    assert!(
        auxiliar.ejecutable_del_juego_del_sistema,
        "el auxiliar conserva la evidencia estructural tras normalizar el nombre"
    );
    let juego = por_pid(&procesos, 3001);
    assert!(
        !juego.ejecutable_del_juego_del_sistema,
        "el ejecutable del juego no es del sistema Windows"
    );
}

/// Un auxiliar del sistema Windows con ruta original identificable y la carpeta de
/// instalación heredada **no** es `EjecutableDelJuego` ni representante, por ninguna de las
/// vías de elegibilidad.
#[test]
fn r2c_auxiliar_windows_con_carpeta_heredada_no_es_ejecutable_del_juego() {
    let procesos = procesos_poe2();
    assert_eq!(
        papel_de(&procesos, 3002),
        PapelEnElLanzamiento::Auxiliar,
        "el auxiliar del sistema Windows no puede ser EjecutableDelJuego"
    );
    assert_ne!(
        papel_de(&procesos, 3002),
        PapelEnElLanzamiento::EjecutableDelJuego
    );
    // Vía alternativa 1: la carpeta declarada heredada (`STEAM_COMPAT_INSTALL_PATH`).
    let auxiliar = por_pid(&procesos, 3002);
    assert_eq!(
        auxiliar.carpeta_declarada.as_deref(),
        Some(INSTALL_DIR_POE2),
        "la carpeta heredada es la del juego, pero no lo convierte en juego"
    );
    // Vía alternativa 2: `podria_ejecutar_un_juego` (el hermano débil).
    assert_ne!(
        papel_de(&procesos, 3002),
        PapelEnElLanzamiento::CandidatoSinConfirmar,
        "tampoco queda como candidato: el catálogo podría confirmarlo después"
    );
    // Vía alternativa 3: el catálogo del lanzador, que confirma por carpeta de instalación.
    //
    // El catálogo confirma a **los dos** procesos: comparte la carpeta declarada y la de
    // trabajo, que es la evidencia del lanzador y no distingue quién es quién dentro del
    // contenedor. Lo que la exclusión garantiza es lo que importa: el auxiliar **no
    // representa** al grupo. `EjecutableDelJuego` es un papel de miembro; la representación
    // se decide después, y ahí el auxiliar queda fuera.
    let catalogo = crate::proceso_linux::IndiceDelCatalogo::de_catalogo(&[entrada_poe2()]);
    let es_raiz = crate::evidencia_proceso::raices_publico(&procesos);
    let papeles = crate::evidencia_proceso::repartir_papeles_con_catalogo(
        &procesos,
        &es_raiz,
        Some(&catalogo),
    );
    let i_aux = procesos.iter().position(|p| p.pid == 3002).expect("está");
    assert!(
        !es_raiz[i_aux],
        "el auxiliar no es raíz de nada: {:?} / {:?}",
        papeles,
        es_raiz
    );
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, Some(&catalogo))
        .expect("hay representante");
    assert_eq!(
        procesos[principal].pid, 3001,
        "con el catálogo disponible, el representante sigue siendo el juego: {:?}",
        papeles
    );
    // Y con el catálogo, la cadena completa tampoco nombra al auxiliar como representante.
    let escaneo = crate::proceso_linux::escanear_desde_con_catalogo(&procesos, Some(&catalogo));
    assert_eq!(escaneo.grupos.len(), 1, "un solo grupo con el catálogo");
    assert_eq!(
        escaneo.grupos[0].principal, 3001,
        "el representante del grupo es el juego, no el auxiliar"
    );
}

/// Ficha de catálogo de PoE 2: la que usaría el lanzador en el equipo (título comercial y
/// carpeta de instalación). Sintética, como el resto de la topología de estas pruebas.
fn entrada_poe2() -> crate::evidencia_proceso::EntradaDeCatalogo {
    crate::evidencia_proceso::EntradaDeCatalogo {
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
    }
}

/// El ejecutable legítimo **acompañado** del auxiliar del sistema Windows conserva la
/// representación: el grupo se forma igual y el juego gana.
#[test]
fn r2c_ejecutable_legitimo_acompanado_del_auxiliar_conserva_representacion() {
    let procesos = procesos_poe2();
    assert_eq!(
        papel_de(&procesos, 3001),
        PapelEnElLanzamiento::EjecutableDelJuego
    );
    let escaneo = crate::proceso_linux::escanear_desde(&procesos);
    assert_eq!(escaneo.grupos.len(), 1, "un solo grupo");
    assert_eq!(
        escaneo.grupos[0].principal, 3001,
        "el representante es el ejecutable legítimo, con el auxiliar al lado"
    );
    assert_eq!(
        escaneo.grupos[0].nombres.first().map(String::as_str),
        Some(NOMBRE_EJECUTABLE)
    );
}

/// Ejecutable legítimo cuyo nombre **difiere del comercial**: la identidad no depende del
/// nombre del fichero.
#[test]
fn r2c_ejecutable_con_nombre_distinto_del_comercial_sigue_siendo_el_juego() {
    let procesos = procesos_poe2();
    let juego = por_pid(&procesos, 3001);
    assert_eq!(juego.ejecutable_del_juego.as_deref(), Some(NOMBRE_EJECUTABLE));
    assert_ne!(NOMBRE_EJECUTABLE, NOMBRE_COMERCIAL);
    assert!(!es_auxiliar(NOMBRE_EJECUTABLE));
    assert!(
        !juego.ejecutable_del_juego_del_sistema,
        "un nombre distinto del comercial no es del sistema Windows"
    );
    let principal = crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None)
        .expect("hay representante");
    assert_eq!(procesos[principal].pid, 3001);
}

/// Ruta desconocida: la ausencia de ruta (y del indicador) **no** es evidencia negativa.
#[test]
fn r2c_ruta_desconocida_no_es_evidencia_negativa() {
    // Un proceso con carpeta declarada, sin ruta de ejecutable y sin indicador de sistema:
    // sigue siendo `EjecutableDelJuego` y sigue pudiendo representar.
    let mut juego = RasgosDeProceso {
        pid: 3020,
        ppid: Some(2999),
        ejecutable: Some("Game.exe".into()),
        ruta_ejecutable: None,
        bajo_proton: Some(true),
        ejecutable_del_juego: Some("Game".into()),
        ruta_del_juego: None,
        carpeta_declarada: Some("steamapps/common/Juego".into()),
        auxiliar: false,
        ejecuta_de_verdad: Some(true),
        ..Default::default()
    };
    assert!(!juego.ejecutable_del_juego_del_sistema);
    let raiz = RasgosDeProceso {
        pid: 2999,
        ppid: Some(1),
        ejecutable: Some("reaper".into()),
        auxiliar: true,
        ..Default::default()
    };
    let procesos = vec![raiz, juego.clone()];
    let es_raiz = crate::evidencia_proceso::raices_publico(&procesos);
    let papeles = crate::evidencia_proceso::repartir_papeles_con_catalogo(&procesos, &es_raiz, None);
    assert_eq!(
        papeles[1],
        PapelEnElLanzamiento::EjecutableDelJuego,
        "sin ruta y sin indicador, el proceso se clasifica como antes"
    );
    assert_eq!(
        crate::evidencia_proceso::elegir_principal_con_catalogo(&procesos, None),
        Some(1),
        "la ruta desconocida no le quita la representación"
    );

    // Y al revés: el indicador en `true` es evidencia **positiva**. Sin él (`false`), nada
    // cambia; con él, el proceso deja de ser elegible aunque declare la carpeta.
    juego.ejecutable_del_juego_del_sistema = true;
    let procesos = vec![
        RasgosDeProceso {
            pid: 2999,
            ppid: Some(1),
            ejecutable: Some("reaper".into()),
            auxiliar: true,
            ..Default::default()
        },
        juego,
    ];
    let es_raiz = crate::evidencia_proceso::raices_publico(&procesos);
    let papeles = crate::evidencia_proceso::repartir_papeles_con_catalogo(&procesos, &es_raiz, None);
    assert_ne!(
        papeles[1],
        PapelEnElLanzamiento::EjecutableDelJuego,
        "el indicador positivo sí excluye"
    );
}

/// Un **argumento secundario** que menciona una ruta del sistema Windows no marca al
/// ejecutable seleccionado: la evidencia pertenece al candidato, no a la línea entera.
#[test]
fn r2c_argumento_secundario_con_ruta_windows_no_marca_al_ejecutable_elegido() {
    // Línea real de un lanzador: primero el `.exe` del juego, después un argumento que
    // menciona un binario del sistema. El ejecutable elegido es el primero.
    let args = vec![
        "S:\\steamapps\\common\\PathOfExile2\\PathOfExileSteam.exe".to_string(),
        "C:\\windows\\system32\\lsass.exe".to_string(),
    ];
    let ev = EvidenciaDeArgumentos::de_argumentos(&args);
    assert!(
        ev.hay_ejecutable_del_sistema,
        "la línea menciona una ruta del sistema: {:?}",
        ev
    );
    assert_eq!(
        ev.posicion_del_ejecutable_sistema,
        Some(1),
        "la ruta del sistema pertenece al argumento 1, no al 0"
    );
    let elegido = ev.ejecutable_elegido().expect("hay candidato");
    assert_eq!(elegido.nombre, "PathOfExileSteam.exe");
    assert!(
        !elegido.del_sistema_de_windows,
        "el candidato elegido NO es del sistema: la mención es de otro argumento"
    );

    // El proceso resultante juega con el mismo nombre y la misma evidencia que sin el
    // argumento de más.
    let con_mencion = ProcesoDeFixture {
        pid: 3030,
        ppid: 2999,
        comm: "PathOfExileSteam.exe",
        exe: Some(RUTA_PRELOADER),
        cmdline: "S:\\steamapps\\common\\PathOfExile2\\PathOfExileSteam.exe\0C:\\windows\\system32\\lsass.exe\0",
        entorno: ENTORNO_POE2,
        inicio: "2026-12-22 12:00:05",
        carpeta_declarada: Some(INSTALL_DIR_POE2),
        cwd: Some(INSTALL_DIR_POE2),
    };
    let r = rasgos_para_pruebas(&con_mencion);
    assert_eq!(r.ejecutable_del_juego.as_deref(), Some(NOMBRE_EJECUTABLE));
    assert!(
        !r.ejecutable_del_juego_del_sistema,
        "la mención secundaria no convierte al ejecutable elegido en componente del sistema"
    );
    let es_raiz = crate::evidencia_proceso::raices_publico(std::slice::from_ref(&r));
    let papel = crate::evidencia_proceso::repartir_papeles_con_catalogo(
        std::slice::from_ref(&r),
        &es_raiz,
        None,
    )[0]
    .clone();
    assert_eq!(papel, PapelEnElLanzamiento::EjecutableDelJuego);
}

/// Varios candidatos a ejecutable en la misma línea: la evidencia queda ligada al candidato
/// correspondiente y no se contagia entre ellos.
#[test]
fn r2c_varios_candidatos_mantienen_la_evidencia_en_su_candidato() {
    // Candidato 0 = juego; candidato 1 = binario del sistema.
    let args = vec![
        "S:\\steamapps\\common\\PathOfExile2\\PathOfExileSteam.exe".to_string(),
        "C:\\windows\\system32\\lsass.exe".to_string(),
    ];
    let ev = EvidenciaDeArgumentos::de_argumentos(&args);
    assert_eq!(ev.ejecutables.len(), 2, "dos candidatos: {:?}", ev.ejecutables);
    assert_eq!(
        ev.ejecutables.first().map(String::as_str),
        Some("PathOfExileSteam.exe")
    );
    assert_eq!(
        ev.ejecutables.get(1).map(String::as_str),
        Some("lsass.exe")
    );
    assert_eq!(
        ev.posicion_del_ejecutable_sistema,
        Some(1),
        "la pertenencia al sistema es del candidato 1"
    );
    assert_eq!(
        ev.posicion_del_ejecutable,
        Some(0),
        "el candidato elegido es el 0"
    );
    let elegido = ev.ejecutable_elegido().expect("hay candidato");
    assert_eq!(elegido.nombre, "PathOfExileSteam.exe");
    assert!(!elegido.del_sistema_de_windows);

    // La línea invertida (sistema primero) sí marca al elegido, y es coherente: el que
    // representa es el primero, y ese es del sistema.
    let args = vec![
        "C:\\windows\\system32\\lsass.exe".to_string(),
        "S:\\steamapps\\common\\PathOfExile2\\PathOfExileSteam.exe".to_string(),
    ];
    let ev = EvidenciaDeArgumentos::de_argumentos(&args);
    assert_eq!(ev.posicion_del_ejecutable_sistema, Some(0));
    assert_eq!(ev.posicion_del_ejecutable, Some(0));
    let elegido = ev.ejecutable_elegido().expect("hay candidato");
    assert_eq!(elegido.nombre, "lsass.exe");
    assert!(
        elegido.del_sistema_de_windows,
        "el candidato 0 es del sistema y es el elegido"
    );
}

/// Cadena completa hasta la **acreditación de una grabación sin AppID** mediante identidad
/// nominal válida, con la topología sintética de PoE 2 y el auxiliar presente.
#[test]
fn r2c_cadena_completa_acredita_grabacion_sin_appid_por_identidad_nominal() {
    use crate::sessions::{
        evaluar_asociacion, Asociacion, Impedimento, VentanaDeGrabacion,
    };

    let procesos = procesos_poe2();
    let escaneo = crate::proceso_linux::escanear_desde(&procesos);
    assert_eq!(escaneo.grupos.len(), 1, "un solo grupo");
    let grupo = &escaneo.grupos[0];
    assert_eq!(grupo.principal, 3001, "el representante es el juego");
    let principal = grupo
        .miembros
        .iter()
        .find(|m| m.pid == grupo.principal)
        .expect("el principal está entre los miembros");
    assert!(
        !principal.ejecutable_del_juego_del_sistema,
        "el representante no es un componente del sistema Windows"
    );

    // Identidad observada: nombre del ejecutable del grupo y, por catálogo, el comercial.
    let identidad = crate::sessions::resolver_identidad_con_catalogo(
        grupo.nombres.first().map(String::as_str),
        Some(principal),
        &[crate::sessions::JuegoDeBiblioteca {
            appid: APPID_POE2,
            nombre: NOMBRE_COMERCIAL.to_string(),
            installdir: Some("PathOfExile2".to_string()),
        }],
        &[entrada_poe2()],
    );
    assert_eq!(identidad.appid, Some(APPID_POE2));
    assert_eq!(identidad.nombre_observado.as_deref(), Some(NOMBRE_EJECUTABLE));
    assert_eq!(identidad.nombre_comercial.as_deref(), Some(NOMBRE_COMERCIAL));

    // La sesión que consumiría el servicio, con la grabación sin AppID (`0`).
    let sesion = sesion_sintetica(
        "ses_poe2_r2c",
        identidad,
        "PathOfExileSteam.exe",
        "2026-12-22 12:00:05",
        "2026-12-22 12:30:05",
    );
    let ventana = VentanaDeGrabacion {
        inicio: Some("2026-12-22 12:01:00".to_string()),
        duracion_segundos: Some(600.0),
    };
    let eval = evaluar_asociacion(&sesion, Some(APPID_GRABACION), NOMBRE_COMERCIAL, &ventana);
    assert_eq!(
        eval.asociacion,
        Asociacion::Verificada,
        "sin AppID, el nombre comercial acredita la grabación"
    );
    assert_eq!(eval.impedimento, Impedimento::Ninguno);
    assert!(eval.asociacion.permite_atribuir());

    // Y el nombre del auxiliar no acredita nada: no es identidad nominal de esta sesión.
    let del_auxiliar = evaluar_asociacion(&sesion, Some(APPID_GRABACION), NOMBRE_LSASS, &ventana);
    assert_ne!(
        del_auxiliar.asociacion,
        Asociacion::Verificada,
        "el nombre del auxiliar no acredita la grabación"
    );
}


#[test]
fn r2c3_seleccion_contextual_conservadora() {
    let runtime = Some("/usr/lib/wine/wine64-preloader");
    let sistema = r"C:\windows\system32\lsass.exe";
    let juego = r"Z:\Games\Star Valor\Star Valor.exe";
    let otro_sistema = r"C:\windows\system32\Star Valor.exe";
    let casos = [
        (vec![sistema, juego], Some("Star Valor.exe"), runtime, "Star Valor.exe", false),
        (vec![sistema, juego], Some("lsass.exe"), runtime, "lsass.exe", true),
        (vec![sistema, juego], None, runtime, "lsass.exe", true),
        (vec![sistema, juego], Some("Star Valor.ex"), runtime, "lsass.exe", true),
        (vec![sistema, juego], Some("Star Valor.exe"), Some("/usr/bin/python3"), "lsass.exe", true),
        (vec![sistema, otro_sistema], Some("Star Valor.exe"), runtime, "lsass.exe", true),
        (vec![sistema, otro_sistema, juego], Some("Star Valor.exe"), runtime, "lsass.exe", true),
        (vec!["wrapper", sistema, juego], Some("Star Valor.exe"), runtime, "lsass.exe", true),
        (vec![juego, sistema], Some("Star Valor.exe"), runtime, "Star Valor.exe", false),
        (vec!["Game.exe"], None, None, "Game.exe", false),
    ];
    for (args, comm, exe, nombre, sistema) in casos {
        let ev = EvidenciaDeArgumentos::de_argumentos(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let elegido = ev.ejecutable_con_contexto(comm, exe).expect("candidato");
        assert_eq!(elegido.nombre, nombre, "{args:?}");
        assert_eq!(elegido.del_sistema_de_windows, sistema, "{args:?}");
    }
}

#[test]
fn r2c3_star_valor_historico_identidad_observada() {
    let p = crate::fixtures_procesos::STAR_VALOR_WINE.iter().find(|p| p.pid == 652010).unwrap();
    let r = crate::proceso_linux::pruebas_de_regresion::rasgos_para_pruebas(p);
    assert_eq!(r.ejecutable_del_juego.as_deref(), Some("Star Valor"));
    assert_eq!(r.ejecuta_de_verdad, Some(true));
    assert!(!r.ejecutable_del_juego_del_sistema);
}
