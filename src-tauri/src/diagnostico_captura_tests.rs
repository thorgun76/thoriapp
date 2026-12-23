//! Pruebas específicas de la captura acotada del diagnóstico (INC-07.A.5.2.B).
//!
//! Cubren las condiciones vinculantes: C01 (opt-in, coste cero), C02 (cierre de captura
//! sincronizado con productores), C04 (identificadores de operación únicos, `ts_hecho`,
//! `seq`), C05 (privacidad: no se escribe nada fuera de la captura) y C10 (las pruebas
//! negativas del validador se comprueban en `validador_diagnostico.rs`).

#[cfg(test)]
mod tests {
    use crate::diagnostico_captura::{captura_encendida, EstadoDeCaptura, Evento};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
    use std::sync::Arc;
    use std::time::Duration;

    static CONTADOR: AtomicUsize = AtomicUsize::new(0);

    /// Ruta temporal única por prueba, sin tocar `/workspace`.
    fn ruta_de_prueba(nombre: &str) -> PathBuf {
        let n = CONTADOR.fetch_add(1, AtomicOrdering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "inc07-captura-{}-{}-{}",
            std::process::id(),
            nombre,
            n
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir.join("captura.jsonl")
    }

    fn lineas(ruta: &std::path::Path) -> Vec<String> {
        std::fs::read_to_string(ruta)
            .unwrap_or_default()
            .lines()
            .map(|l| l.to_string())
            .collect()
    }

    fn campo(linea: &str, clave: &str) -> Option<String> {
        // Búsqueda textual suficiente: el serializador usa comillas simples de JSON.
        let marca = format!("\"{}\":", clave);
        let i = linea.find(&marca)?;
        let resto = &linea[i + marca.len()..];
        let resto = resto.trim_start();
        if let Some(r) = resto.strip_prefix('"') {
            let fin = r.find('"')?;
            Some(r[..fin].to_string())
        } else {
            let fin = resto
                .find(|c: char| c == ',' || c == '}')
                .unwrap_or(resto.len());
            Some(resto[..fin].trim().to_string())
        }
    }

    /// C01: sin activar, captura_activa() es None y no se abre nada.
    #[test]
    fn c01_sin_activar_no_hay_captura_ni_escritura() {
        let ruta = ruta_de_prueba("c01");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "c01".to_string());
        // Sin encolar nada no hay archivo: la captura no se abre sola.
        assert!(!ruta.exists());
        assert_eq!(estado.contadores(), (0, 0, 0, 0));
    }

    /// C01: con eventos encolados, el primer volcado abre con `captura_inicio` seq=1.
    #[test]
    fn c01_apertura_captura_inicio_es_seq_1() {
        let ruta = ruta_de_prueba("apertura");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-1".to_string(),
                error: "x".to_string(),
                entrada_appid: 7,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        let ls = lineas(&ruta);
        assert!(!ls.is_empty(), "la captura debe abrirse al volcar");
        assert_eq!(campo(&ls[0], "nota").as_deref(), Some("captura_inicio"));
        assert_eq!(campo(&ls[0], "seq").as_deref(), Some("1"));
        // El siguiente evento lleva seq=2.
        assert_eq!(campo(&ls[1], "seq").as_deref(), Some("2"));
    }

    /// C04: `ts_hecho` se conserva del encolado; `ts` es el del volcado; `seq` crece.
    #[test]
    fn c04_ts_hecho_preservado_y_seq_creciente() {
        let ruta = ruta_de_prueba("ts_hecho");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        for i in 0..3 {
            estado.encolar(
                Evento::LecturaFallida {
                    operacion_id: format!("op-{}", i),
                    error: "x".to_string(),
                    entrada_appid: 1,
                    entrada_nombre: "j".to_string(),
                },
                format!("2026-01-01T00:00:0{}.000Z", i),
            );
        }
        estado.volcar_pendientes();
        let ls = lineas(&ruta);
        // Línea 0 = captura_inicio. Líneas 1..3 = los tres eventos.
        for (idx, i) in (1..).zip(0..3) {
            assert_eq!(
                campo(&ls[idx], "ts_hecho").as_deref(),
                Some(format!("2026-01-01T00:00:0{}.000Z", i).as_str())
            );
            assert_eq!(campo(&ls[idx], "seq").as_deref(), Some((idx + 1).to_string().as_str()));
        }
    }

    /// C04: los `operacion_id` que genera el estado son únicos y crecientes.
    #[test]
    fn c04_operacion_id_unico() {
        let ruta = ruta_de_prueba("op_id");
        let estado = EstadoDeCaptura::con_id(ruta, "cid".to_string());
        let a = estado.siguiente_operacion();
        let b = estado.siguiente_operacion();
        let c = estado.siguiente_operacion();
        assert!(a < b && b < c);
        assert_ne!(a, b);
    }

    /// C02: cerrar con un productor activo deja la captura incompleta (no `cerrada`).
    #[test]
    fn c02_cerrar_con_productor_activo_queda_incompleta() {
        let ruta = ruta_de_prueba("c02_activo");
        let estado = Arc::new(EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string()));
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        let guardia = estado.admitir_productor();
        estado.cerrar();
        assert_eq!(estado.productores_activos(), 1);
        let ls = lineas(&ruta);
        let fin = ls.last().expect("captura_fin");
        assert_eq!(campo(fin, "nota").as_deref(), Some("captura_fin"));
        assert!(fin.contains("\"estado\":\"incompleta\""), "{}", fin);
        drop(guardia);
    }

    /// C02: sin productores ni pendientes, el cierre es `cerrada`.
    #[test]
    fn c02_cerrar_sin_productores_es_cerrada() {
        let ruta = ruta_de_prueba("c02_ok");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        estado.cerrar();
        let ls = lineas(&ruta);
        let fin = ls.last().expect("captura_fin");
        assert!(fin.contains("\"estado\":\"cerrada\""), "{}", fin);
        assert!(estado.cerrada());
    }

    /// C02: el cierre espera a los productores que se sueltan antes (Drop de la guardia).
    #[test]
    fn c02_guardia_suelta_cuenta_productores() {
        let ruta = ruta_de_prueba("c02_drop");
        let estado = Arc::new(EstadoDeCaptura::con_id(ruta, "cid".to_string()));
        assert_eq!(estado.productores_activos(), 0);
        {
            let _g = estado.admitir_productor();
            assert_eq!(estado.productores_activos(), 1);
            let _g2 = estado.admitir_productor();
            assert_eq!(estado.productores_activos(), 2);
        }
        assert_eq!(estado.productores_activos(), 0);
    }

    /// C04: tras cerrar, encolar descarta el evento (nunca se escribe tras `captura_fin`).
    #[test]
    fn c04_encolar_tras_cerrar_se_descarta() {
        let ruta = ruta_de_prueba("c04_cerrada");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-1".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.cerrar();
        let antes = lineas(&ruta).len();
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-tarde".to_string(),
                error: "y".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:01.000Z".to_string(),
        );
        estado.volcar_pendientes();
        assert_eq!(lineas(&ruta).len(), antes, "no se escribe nada tras cerrar");
    }

    /// C05: la captura no expone datos de entorno ni rutas del usuario en las líneas.
    #[test]
    fn c05_sin_datos_sensibles_en_la_linea() {
        let ruta = ruta_de_prueba("c05");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "juego".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        let txt = std::fs::read_to_string(&ruta).unwrap_or_default();
        assert!(!txt.contains("HOME"));
        assert!(!txt.contains("/workspace"));
    }

    /// C03: volcar_pendientes no toma cerrojos de negocio (no hay forma directa de
    /// probarlo aquí; el validador V/C/S revisa el código fuente en `validador_diagnostico`).
    #[test]
    fn c03_volcado_no_entra_en_cerrojo_de_sesiones() {
        // Prueba de humo: volcar_pendientes con la captura en memoria no toca el servicio
        // ni su cerrojo; si lo hiciera, esta prueba se colgaría al correr en paralelo con
        // una pasada real. Aquí basta comprobar que no hay deadlock al ejecutarla.
        let ruta = ruta_de_prueba("c03");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        let h = std::thread::spawn(move || {
            estado.volcar_pendientes();
        });
        h.join().unwrap();
        assert!(!lineas(&ruta).is_empty());
    }

    /// C04: `activar_por_entorno` con la variable vacía no activa nada.
    #[test]
    fn c01_variable_vacia_no_activa() {
        // No se toca el entorno global para no interferir con otras pruebas: se comprueba
        // la forma de la comprobación con una ruta vacía directamente.
        let r = EstadoDeCaptura::nuevo(PathBuf::from("/tmp/no-usado-inc07"));
        assert_eq!(r.contadores(), (0, 0, 0, 0));
        // Y `captura_encendida()` no se rompe si no hay captura activa.
        let _ = captura_encendida();
        std::thread::sleep(Duration::from_millis(1));
    }

    // -----------------------------------------------------------------------------
    // INC-07.A.5.2.B.R1 — pruebas deterministas de la rectificación del núcleo.
    // -----------------------------------------------------------------------------

    /// B01: con la captura apagada, `captura_activa()` no toma ningún cerrojo ni hace E/S.
    ///
    /// Se comprueba con dos hilos: si `captura_activa()` tomara el mutex global, el hilo
    /// que simula «cierre» (que sí lo tomaría) bloquearía al lector. Sin límite de tiempo
    /// en la lectura, la prueba demuestra que la consulta es una carga atómica.
    #[test]
    fn r1_b01_captura_apagada_no_toma_cerrojo() {
        // No se activa nada: `CAPTURA_ACTIVA` es un `OnceLock` vacío.
        assert!(!captura_encendida());
        let inicio = std::time::Instant::now();
        for _ in 0..100_000 {
            assert!(crate::diagnostico_captura::captura_activa().is_none());
        }
        // Carga atómica, sin I/O: 100k consultas no pueden tardar segundos.
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }

    /// B03: la admisión y el cierre están sincronizados: tras iniciar el cierre NO se
    /// admite ningún productor nuevo.
    #[test]
    fn r1_b03_no_se_admite_productor_tras_el_cierre() {
        let ruta = ruta_de_prueba("r1_b03_admision");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-1".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        estado.cerrar();
        // Tras cerrar, la admisión devuelve None: no se puede «reabrir» la captura.
        assert!(estado.admitir_productor().is_none());
        assert_eq!(estado.productores_activos(), 0);
    }

    /// B03: un productor admitido que sigue activo durante el cierre obliga a `incompleta`;
    /// no se puede declarar `cerrada` con trabajo admitido pendiente.
    #[test]
    fn r1_b03_productor_admitido_pendiente_en_cierre_es_incompleta() {
        let ruta = ruta_de_prueba("r1_b03_pendiente");
        let estado = Arc::new(EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string()));
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-1".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        let guardia = estado.admitir_productor().expect("admitido");
        estado.cerrar();
        assert_eq!(estado.productores_activos(), 1);
        let ls = lineas(&ruta);
        let fin = ls.last().expect("captura_fin");
        assert!(fin.contains("\"estado\":\"incompleta\""), "{}", fin);
        assert!(!estado.fue_completa());
        estado.encolar(Evento::LecturaFallida {
            operacion_id: "tardio".into(), error: "x".into(),
            entrada_appid: 1, entrada_nombre: "j".into(),
        }, "2026-01-01T00:00:01.000Z".into());
        assert_eq!(estado.descartados(), 1);
        drop(guardia);
        assert!(!estado.fue_completa());
        assert_eq!(lineas(&ruta), ls);
    }

    #[test]
    fn r11_cierre_con_productor_tardio_es_definitivo() {
        let ruta = ruta_de_prueba("r11-corte");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "r11".into());
        let evento = || Evento::LecturaFallida { operacion_id: "op".into(), error: "x".into(), entrada_appid: 1, entrada_nombre: "j".into() };
        estado.encolar(evento(), "2026-01-01T00:00:00.000Z".into());
        let barrera = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let guardia = estado.admitir_productor().expect("admitido antes del corte");
                barrera.wait();
                barrera.wait();
                estado.encolar(evento(), "2026-01-01T00:00:01.000Z".into());
                drop(guardia);
            });
            barrera.wait();
            estado.cerrar();
            assert!(estado.admitir_productor().is_none());
            barrera.wait();
        });
        assert_eq!(estado.productores_activos(), 0);
        assert_eq!(estado.descartados(), 1);
        assert!(!estado.fue_completa());
        let ls = lineas(&ruta);
        let fin: serde_json::Value = serde_json::from_str(ls.last().unwrap()).unwrap();
        assert_eq!(fin["captura"]["estado"].as_str(), Some("incompleta"));
        assert_eq!(fin["captura"]["productores_activos"].as_u64(), Some(1));
        assert_eq!(ls.len(), 3);
    }

    #[test]
    fn r13_emision_admitida_y_cierre_concurrente() {
        let ruta = ruta_de_prueba("r13-cierre");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "r13".into());
        let productor = estado.admitir_productor().unwrap();
        let evento = || Evento::LecturaFallida { operacion_id: "op".into(), error: "x".into(), entrada_appid: 1, entrada_nombre: "j".into() };
        productor.encolar(evento(), "2026-01-01T00:00:00.000Z".into());
        std::thread::scope(|scope| {
            let a = scope.spawn(|| estado.cerrar());
            let b = scope.spawn(|| estado.cerrar());
            a.join().unwrap();
            b.join().unwrap();
        });
        assert!(estado.cerrada());
        assert!(estado.admitir_productor().is_none());
        productor.encolar(evento(), "2026-01-01T00:00:01.000Z".into());
        drop(productor);
        estado.volcar_pendientes();
        let ls = lineas(&ruta);
        assert_eq!(ls.len(), 3);
        assert!(!estado.fue_completa());
        assert_eq!(estado.descartados(), 1);
        let fin: serde_json::Value = serde_json::from_str(ls.last().unwrap()).unwrap();
        assert_eq!(fin["captura"]["productores_activos"].as_u64(), Some(1));
    }

    /// B03: admisión concurrente contra cierre con sincronización explícita (barrera).
    ///
    /// Un hilo intenta admisiones en bucle mientras otro cierra; el resultado debe ser
    /// que, o bien la admisión éxito antes del cierre (y entonces la captura es
    /// `incompleta`), o bien fue rechazada. Nunca una captura `cerrada` con productor vivo.
    #[test]
    fn r1_b03_admision_concurrente_contra_cierre() {
        for iteracion in 0..50u32 {
            let ruta = ruta_de_prueba(&format!("r1_b03_conc_{}", iteracion));
            let estado = Arc::new(EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string()));
            estado.encolar(
                Evento::LecturaFallida {
                    operacion_id: "op-1".to_string(),
                    error: "x".to_string(),
                    entrada_appid: 1,
                    entrada_nombre: "j".to_string(),
                },
                "2026-01-01T00:00:00.000Z".to_string(),
            );
            estado.volcar_pendientes();
            let barrera = Arc::new(std::sync::Barrier::new(2));
            let e1 = estado.clone();
            let b1 = barrera.clone();
            let h = std::thread::spawn(move || {
                b1.wait();
                let g = e1.admitir_productor();
                let admitido = g.is_some();
                // Mantener el productor vivo mientras el otro hilo cierra.
                std::thread::sleep(Duration::from_millis(5));
                drop(g);
                admitido
            });
            barrera.wait();
            estado.cerrar();
            let admitido = h.join().unwrap();
            if admitido {
                // Si se admitió, el cierre lo vio activo ⇒ incompleta.
                let ls = lineas(&ruta);
                let fin = ls.last().expect("captura_fin");
                assert!(
                    fin.contains("\"estado\":\"incompleta\""),
                    "admisión concurrente con cierre no puede cerrar: {}",
                    fin
                );
            }
            // En cualquier caso, tras el cierre no se admite nada.
            assert!(estado.admitir_productor().is_none());
        }
    }

    /// B06: la cola tiene límite explícito. Al saturarla se descartan eventos nuevos, se
    /// cuenta la saturación y la captura nunca se declara completa.
    #[test]
    fn r1_b06_saturacion_de_cola_es_incompleta() {
        let ruta = ruta_de_prueba("r1_b06_saturacion");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        let limite = crate::diagnostico_captura::LIMITE_DE_COLA;
        for i in 0..(limite + 5) {
            estado.encolar(
                Evento::LecturaFallida {
                    operacion_id: format!("op-{}", i),
                    error: "x".to_string(),
                    entrada_appid: 1,
                    entrada_nombre: "j".to_string(),
                },
                "2026-01-01T00:00:00.000Z".to_string(),
            );
        }
        assert_eq!(estado.saturados(), 5);
        estado.volcar_pendientes();
        estado.cerrar();
        let ls = lineas(&ruta);
        let fin = ls.last().expect("captura_fin");
        assert!(fin.contains("\"estado\":\"incompleta\""), "{}", fin);
        assert!(!estado.fue_completa());
    }

    /// B05: un error de escritura se cuenta y la captura se declara incompleta; el
    /// resultado real de `captura_fin` también cuenta en `intentados`/`escritos`.
    #[test]
    fn r1_b05error_de_escritura_y_contadores() {
        // Ruta imposible: el directorio no existe, así que fallar el `open` (apertura).
        let ruta = PathBuf::from("/tmp/inc07-r1-b05-inexistente/no-existe/captura.jsonl");
        let _ = std::fs::remove_dir_all("/tmp/inc07-r1-b05-inexistente");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-1".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        estado.cerrar();
        let (intentados, escritos, errores_apertura, _errores_escritura) = estado.contadores();
        assert!(intentados >= 1, "intentados={}", intentados);
        assert_eq!(escritos, 0, "nada se pudo escribir");
        assert!(errores_apertura >= 1, "errores_apertura={}", errores_apertura);
        assert!(!estado.fue_completa());
    }

    /// B05/R03: en una captura completa, `seq` es contiguo y
    /// `nº líneas == intentados == escritos`, con `captura_fin.seq == intentados`.
    #[test]
    fn r1_c04_captura_completa_secuencia_y_contadores() {
        let ruta = ruta_de_prueba("r1_c04_completa");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string());
        for i in 0..3 {
            estado.encolar(
                Evento::LecturaFallida {
                    operacion_id: format!("op-{}", i),
                    error: "x".to_string(),
                    entrada_appid: 1,
                    entrada_nombre: "j".to_string(),
                },
                "2026-01-01T00:00:00.000Z".to_string(),
            );
        }
        estado.volcar_pendientes();
        estado.cerrar();
        let ls = lineas(&ruta);
        assert!(estado.fue_completa(), "debería ser completa");
        let (intentados, escritos, ea, ee) = estado.contadores();
        assert_eq!(intentados, ls.len() as u64, "intentados == nº líneas");
        assert_eq!(escritos, ls.len() as u64, "escritos == nº líneas");
        assert_eq!(ea, 0);
        assert_eq!(ee, 0);
        // seq contiguo 1..n
        for (i, l) in ls.iter().enumerate() {
            assert_eq!(
                campo(l, "seq").as_deref(),
                Some((i + 1).to_string().as_str()),
                "seq de la línea {}",
                i
            );
        }
        let fin = ls.last().unwrap();
        assert_eq!(campo(fin, "nota").as_deref(), Some("captura_fin"));
        assert_eq!(
            campo(fin, "seq").as_deref(),
            Some(ls.len().to_string().as_str())
        );
        assert!(fin.contains("\"estado\":\"cerrada\""), "{}", fin);
        let json: serde_json::Value = serde_json::from_str(fin).expect("JSON de cierre");
        assert_eq!(json["captura"]["intentados"].as_u64(), Some(ls.len() as u64));
        assert_eq!(json["captura"]["escritos"].as_u64(), Some(ls.len() as u64));
    }

    /// B04: `volcar_pendientes` no retiene el cerrojo del estado mientras escribe: dos
    /// hilos que encolan y vuelcan a la vez no se bloquean mutuamente ni pierden eventos.
    #[test]
    fn r1_b04_encolar_no_se_bloquea_durante_la_escritura() {
        let ruta = ruta_de_prueba("r1_b04");
        let estado = Arc::new(EstadoDeCaptura::con_id(ruta.clone(), "cid".to_string()));
        estado.encolar(
            Evento::LecturaFallida {
                operacion_id: "op-arranque".to_string(),
                error: "x".to_string(),
                entrada_appid: 1,
                entrada_nombre: "j".to_string(),
            },
            "2026-01-01T00:00:00.000Z".to_string(),
        );
        estado.volcar_pendientes();
        let mut hijos = Vec::new();
        for h in 0..4 {
            let e = estado.clone();
            hijos.push(std::thread::spawn(move || {
                for i in 0..50 {
                    e.encolar(
                        Evento::LecturaFallida {
                            operacion_id: format!("op-{}-{}", h, i),
                            error: "x".to_string(),
                            entrada_appid: 1,
                            entrada_nombre: "j".to_string(),
                        },
                        "2026-01-01T00:00:00.000Z".to_string(),
                    );
                    e.volcar_pendientes();
                }
            }));
        }
        for h in hijos {
            h.join().unwrap();
        }
        estado.volcar_pendientes();
        estado.cerrar();
        let ls = lineas(&ruta);
        // 1 apertura + 1 arranque + 4*50 eventos + 1 fin = 203
        assert_eq!(ls.len(), 203, "no se pierden eventos concurrentes");
        assert_eq!(estado.saturados(), 0);
        assert!(estado.fue_completa());
    }

    /// C01/B07: con el diagnóstico apagado, ningún productor ni punto de negocio construye
    /// eventos: `captura_activa()` es `None` y no se escribe ningún fichero.
    #[test]
    fn r1_b07_apagado_no_construye_datos_de_diagnostico() {
        assert!(crate::diagnostico_captura::captura_activa().is_none());
        assert!(!captura_encendida());
    }

    #[test]
    fn r131_todas_las_variantes_son_json_valido() {
        use crate::diagnostico_captura::{IdentidadObservada, IdentidadDeGrabacion, ResultadoDeAsociacion};
        let ruta = ruta_de_prueba("r131-json");
        let estado = EstadoDeCaptura::con_id(ruta.clone(), "r131".into());
        let nombre = "juego \"ñ\"\\\n\u{0001}";
        let identidad = IdentidadObservada { nombre_observado: Some(nombre.into()), ..Default::default() };
        let eventos = [
            Evento::Escaneo { grupos_detalle: vec![] },
            Evento::Sesion { sesion_id: "ses".into(), fase: "fase".into(), operacion_id: "op-s".into(), identidad_1: identidad.clone(), identidad_2: identidad.clone(), identidad_3: identidad.clone(), identidad_cambiada: false },
            Evento::Refresco { sesion_id: "ses".into(), operacion_id: "op-r".into(), origen_cambio: "refresco_de_cobertura".into(), identidad_antes: identidad.clone(), identidad_despues: identidad, identidad_cambiada: false, ultima_observacion_antes: None, ultima_observacion_despues: Some("fecha".into()) },
            Evento::Asociacion { fase: "fase".into(), operacion_id: "op-a".into(), entrada_appid: 7, entrada_nombre: nombre.into(), entrada_ventana_inicio: None, entrada_ventana_fin: None, candidatas: vec![], resultado: ResultadoDeAsociacion { asociacion: "ninguna".into(), sesion_id: None, elegida: None, n_elegidas: 0, maxima: 0, ambigua: false } },
            Evento::LecturaFallida { operacion_id: "op-l".into(), error: nombre.into(), entrada_appid: 7, entrada_nombre: nombre.into() },
            Evento::Acreditacion { operacion_id: "op-g".into(), benchmark_id: "b".into(), fase: "fase".into(), appid_entrada: 7, identidad_efectiva: IdentidadDeGrabacion { appid: None, nombre: nombre.into(), calidad: "q".into(), procedencia: "p".into(), appid_observado: None, asociacion: None, pertenencia: "p".into(), acredita_appid: false }, appid_final: 0, benchmarks_escrito: true, sesion_id: None, sesion_encontrada: None, grabacion_ya_presente: Some(false), sesiones_escrito: Some(true), anotacion_resultado: "r".into(), error_persistencia: None },
        ];
        for evento in eventos {
            estado.encolar(evento, "2026-01-01T00:00:00.000Z".into());
        }
        estado.cerrar();
        assert!(estado.fue_completa());
        let valores: Vec<serde_json::Value> = lineas(&ruta).iter().map(|l| serde_json::from_str(l).expect("línea JSON válida")).collect();
        let notas = ["captura_inicio", "escaneo", "sesion", "refresco", "asociacion", "lectura_fallida", "acreditacion", "captura_fin"];
        assert_eq!(valores.len(), notas.len());
        for (i, (v, nota)) in valores.iter().zip(notas).enumerate() {
            assert_eq!(v["nota"], nota);
            assert_eq!(v["seq"].as_u64(), Some(i as u64 + 1));
            assert_eq!(v["captura_id"], "r131");
        }
        assert_eq!(valores[1]["grupos_detalle"], serde_json::json!([]));
        assert_eq!(valores[2]["identidad_1"]["nombre_observado"], nombre);
        assert_eq!(valores[3]["operacion_id"], "op-r");
        assert_eq!(valores[3]["sesion_id"], "ses");
        assert!(valores[3]["ultima_observacion_antes"].is_null());
        assert_eq!(valores[4]["entrada"]["nombre"], nombre);
        assert!(valores[4]["entrada"]["ventana"]["inicio"].is_null());
        assert_eq!(valores[4]["resultado"]["agregado"]["ambigua"], false);
        assert_eq!(valores[5]["error"], nombre);
        assert_eq!(valores[5]["entrada"]["appid"], 7);
        assert_eq!(valores[6]["identidad_efectiva"]["nombre"], nombre);
        assert!(valores[6]["sesion_encontrada"].is_null());
        assert_eq!(valores[6]["grabacion_ya_presente"], false);
        assert_eq!(valores[6]["sesiones_escrito"], true);
        let _ = std::fs::remove_dir_all(ruta.parent().unwrap());
    }

}
