//! [F18-r8] Contrato interno de **cobertura de escaneo**.
//!
//! Los escáneres de biblioteca devolvían solo la lista de juegos encontrados. Eso hace
//! imposible distinguir tres situaciones que no son la misma:
//!
//!   - el usuario no tiene ese lanzador (no hay nada que leer),
//!   - el lanzador está y se leyó bien, pero no tenía juegos,
//!   - el lanzador está y **no se pudo leer** (permisos, base corrupta, JSON inválido…).
//!
//! Confundirlas tiene consecuencia directa en la identificación: dar por «no hay homónimos»
//! lo que en realidad es «no se pudo mirar» convierte un fallo de lectura en una afirmación
//! sobre el contenido del disco.
//!
//! Este módulo no implementa ninguna lectura: solo describe **cómo fue** una lectura hecha
//! por los escáneres existentes. Una sola lectura por fuente, y de ella salen a la vez los
//! juegos y su estado.
//!
//! No se persiste en disco ni se cachea: describe un escaneo concreto.

/// Cómo fue la consulta de **una** fuente de biblioteca.
///
/// Deliberadamente no hay un estado «vacía»: una fuente consultada sin juegos es
/// [`EstadoDeFuente::Completa`] con cero entradas, porque «cero juegos» es un hecho, no una
/// avería. La cobertura no se deduce del número de juegos encontrados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoDeFuente {
    /// La fuente no existe en esta máquina. No es un fallo: no hay nada que consultar.
    Ausente,
    /// Se consultó entera y sin errores. Puede tener cero juegos.
    Completa,
    /// Se consultó, pero algo quedó sin leer: puede faltar alguna entrada.
    Parcial { motivo: String },
    /// La fuente existe pero no se pudo consultar. No es «no hay juegos».
    NoDisponible { motivo: String },
    /// [PUB-STEAM.2.A] La fuente **no se consultó** porque esta versión de la aplicación no
    /// la soporta.
    ///
    /// No es `Ausente` (no dice que el lanzador no exista) ni un fallo de lectura: no se
    /// intentó localizar ni leer. Por eso **no permite afirmar ausencia** de juegos en ella.
    Deshabilitado,
}

impl EstadoDeFuente {
    /// ¿Se leyó todo lo que esa fuente podía aportar?
    ///
    /// `Ausente` cuenta como completa: una fuente que no existe no oculta nada.
    ///
    /// `Deshabilitado` **no** cuenta: no se miró, así que no se sabe si oculta algo o no.
    pub fn permite_afirmar_ausencia(&self) -> bool {
        matches!(self, EstadoDeFuente::Ausente | EstadoDeFuente::Completa)
    }

    /// [PUB-STEAM.2.A] ¿La fuente se dejó sin consultar por política de soporte?
    pub fn esta_deshabilitada(&self) -> bool {
        matches!(self, EstadoDeFuente::Deshabilitado)
    }

    /// ¿La fuente existe y no se pudo leer del todo?
    ///
    /// Hoy solo la usan las pruebas de cobertura y de escáneres; se delimita a `test` para
    /// que el compilador no la cuente como código productivo sin lector.
    #[cfg(test)]
    pub fn es_fallo(&self) -> bool {
        matches!(
            self,
            EstadoDeFuente::Parcial { .. } | EstadoDeFuente::NoDisponible { .. }
        )
    }

}

/// Lo que devuelve un escáner: los juegos **y** cómo fue la consulta.
///
/// Se construye con el mismo recorrido que ya hacía el escáner, sin una segunda lectura.
#[derive(Debug, Clone)]
pub struct ResultadoDeEscaneo<T> {
    /// Entradas encontradas, en el orden que fija el escáner.
    pub juegos: Vec<T>,
    /// Estado de la consulta que produjo esos juegos.
    pub estado: EstadoDeFuente,
    /// Rutas efectivamente consultadas, para diagnóstico y pruebas. No afecta a la identidad.
    // Pendiente de integración productiva en F19.1 (6.5.E.0).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fuentes_consultadas: Vec<String>,
}

impl<T> ResultadoDeEscaneo<T> {
    /// Resultado de una fuente que no existe en la máquina.
    pub fn ausente() -> Self {
        Self {
            juegos: Vec::new(),
            estado: EstadoDeFuente::Ausente,
            fuentes_consultadas: Vec::new(),
        }
    }

    /// Resultado completo de una fuente consultada, con los juegos que haya (quizá ninguno).
    pub fn completa(juegos: Vec<T>, fuentes: Vec<String>) -> Self {
        Self {
            juegos,
            estado: EstadoDeFuente::Completa,
            fuentes_consultadas: fuentes,
        }
    }

    /// Resultado de una fuente que se leyó a medias.
    pub fn parcial(juegos: Vec<T>, fuentes: Vec<String>, motivo: impl Into<String>) -> Self {
        Self {
            juegos,
            estado: EstadoDeFuente::Parcial {
                motivo: motivo.into(),
            },
            fuentes_consultadas: fuentes,
        }
    }

    /// [PUB-STEAM.2.A] Resultado de una fuente que no se consultó por política de soporte.
    ///
    /// Sin juegos y sin rutas consultadas: no se localizó ni se leyó nada.
    pub fn deshabilitado() -> Self {
        Self {
            juegos: Vec::new(),
            estado: EstadoDeFuente::Deshabilitado,
            fuentes_consultadas: Vec::new(),
        }
    }

    /// Resultado de una fuente que existe y no se pudo consultar.
    ///
    /// Puede llevar juegos si se alcanzó a leer una parte: siguen siendo válidos, pero el
    /// estado advierte de que la vista no está completa.
    pub fn no_disponible(juegos: Vec<T>, fuentes: Vec<String>, motivo: impl Into<String>) -> Self {
        Self {
            juegos,
            estado: EstadoDeFuente::NoDisponible {
                motivo: motivo.into(),
            },
            fuentes_consultadas: fuentes,
        }
    }

    /// Combina el estado de varias lecturas de la misma fuente (nativa y Flatpak).
    ///
    /// El resultado es tan completo como la menos completa de las partes: no se puede
    /// declarar cobertura total si una ubicación relevante quedó sin leer. Los juegos se
    /// acumulan **sin fusionarlos**: deduplicar es responsabilidad de quien conoce la
    /// identidad, y aquí no se altera la identidad de ninguna entrada.
    // Pendiente de integración en F19.1 (6.5.E.0).
    // Conservar el contrato de cobertura y sus pruebas.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn combinar(mut partes: Vec<ResultadoDeEscaneo<T>>) -> ResultadoDeEscaneo<T> {
        if partes.is_empty() {
            return Self::ausente();
        }
        let mut juegos = Vec::new();
        let mut fuentes = Vec::new();
        let mut fallos: Vec<String> = Vec::new();
        let mut alguna_consultada = false;
        let mut alguna_no_disponible = false;
        let mut partes_deshabilitadas = false;

        for p in partes.drain(..) {
            juegos.extend(p.juegos);
            fuentes.extend(p.fuentes_consultadas);
            match &p.estado {
                EstadoDeFuente::Ausente => {}
                EstadoDeFuente::Completa => alguna_consultada = true,
                EstadoDeFuente::Parcial { motivo } => {
                    alguna_consultada = true;
                    fallos.push(motivo.clone());
                }
                EstadoDeFuente::NoDisponible { motivo } => {
                    alguna_no_disponible = true;
                    fallos.push(motivo.clone());
                }
                // [PUB-STEAM.2.A] Una parte deshabilitada no aporta juegos ni fallo, y
                // tampoco convierte el resto en «ausente»: si nada se consultó, el
                // resultado sigue siendo `Deshabilitado` y no afirma ausencia.
                EstadoDeFuente::Deshabilitado => partes_deshabilitadas = true,
            }
        }

        let estado = if !fallos.is_empty() {
            if alguna_consultada {
                EstadoDeFuente::Parcial {
                    motivo: fallos.join("; "),
                }
            } else if alguna_no_disponible {
                EstadoDeFuente::NoDisponible {
                    motivo: fallos.join("; "),
                }
            } else {
                EstadoDeFuente::Ausente
            }
        } else if alguna_consultada {
            EstadoDeFuente::Completa
        } else if partes_deshabilitadas {
            EstadoDeFuente::Deshabilitado
        } else {
            EstadoDeFuente::Ausente
        };

        Self {
            juegos,
            estado,
            fuentes_consultadas: fuentes,
        }
    }
}

/// Cobertura conjunta de varias fuentes distintas (Steam, Lutris, Heroic, GOG…).
///
/// La cobertura global **no** se deduce de cuántos juegos se encontraron, sino de cuántas
/// fuentes se pudieron leer enteras.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoberturaDeBiblioteca {
    /// Todas las fuentes presentes se leyeron enteras.
    Completa,
    /// Alguna fuente presente quedó sin leer del todo: puede faltar un homónimo.
    Parcial,
    /// No se pudo leer ninguna fuente presente.
    NoDisponible,
}

impl CoberturaDeBiblioteca {
    /// ¿Consta que no hay más identidades de las vistas?
    ///
    /// Solo con la cobertura completa. Un fallo de lectura nunca se convierte en ausencia.
    pub fn permite_afirmar_ausencia(self) -> bool {
        matches!(self, CoberturaDeBiblioteca::Completa)
    }
}

/// Resume los estados de una lista de fuentes en una cobertura global.
///
/// [PUB-STEAM.2.A] `Deshabilitado` no se cuenta como fuente presente: no se consultó por
/// política de soporte, así que no puede degradar la cobertura de las que sí se miraron
/// (Steam completa con tres fuentes deshabilitadas sigue siendo `Completa`). La falta de
/// conocimiento sobre esas fuentes se modela aparte, espacio por espacio, para no usar la
/// cobertura de Steam como prueba sobre lanzadores externos.
pub fn cobertura_de(estados: &[EstadoDeFuente]) -> CoberturaDeBiblioteca {
    let presentes: Vec<&EstadoDeFuente> = estados
        .iter()
        .filter(|e| {
            !matches!(
                e,
                EstadoDeFuente::Ausente | EstadoDeFuente::Deshabilitado
            )
        })
        .collect();

    if presentes.is_empty() {
        // Ni una sola fuente presente: no hay biblioteca que consultar. Se informa como
        // completa porque no hay nada oculto; quien consume decide qué significa.
        return CoberturaDeBiblioteca::Completa;
    }
    if presentes.iter().all(|e| e.permite_afirmar_ausencia()) {
        return CoberturaDeBiblioteca::Completa;
    }
    if presentes
        .iter()
        .any(|e| matches!(e, EstadoDeFuente::Completa | EstadoDeFuente::Parcial { .. }))
    {
        // Al menos una se leyó en parte: hay vista, pero no completa.
        return CoberturaDeBiblioteca::Parcial;
    }
    CoberturaDeBiblioteca::NoDisponible
}

#[cfg(test)]
mod pruebas_cobertura {
    use super::*;

    fn e_parcial(m: &str) -> EstadoDeFuente {
        EstadoDeFuente::Parcial {
            motivo: m.to_string(),
        }
    }
    fn e_nd(m: &str) -> EstadoDeFuente {
        EstadoDeFuente::NoDisponible {
            motivo: m.to_string(),
        }
    }

    #[test]
    fn ausente_no_oculta_nada() {
        assert!(EstadoDeFuente::Ausente.permite_afirmar_ausencia());
        assert!(!EstadoDeFuente::Ausente.es_fallo());
    }

    #[test]
    fn completa_vacia_no_es_fallo() {
        let r: ResultadoDeEscaneo<u32> = ResultadoDeEscaneo::completa(Vec::new(), vec!["x".into()]);
        assert_eq!(r.estado, EstadoDeFuente::Completa);
        assert!(r.juegos.is_empty());
        assert!(r.estado.permite_afirmar_ausencia());
    }

    #[test]
    fn parcial_y_no_disponible_no_afirman_ausencia() {
        assert!(!e_parcial("db corrupta").permite_afirmar_ausencia());
        assert!(!e_nd("sin permisos").permite_afirmar_ausencia());
    }

    #[test]
    fn la_cobertura_no_depende_del_numero_de_juegos() {
        // Cero juegos y todo leído → completa.
        let vacia = cobertura_de(&[EstadoDeFuente::Completa]);
        assert_eq!(vacia, CoberturaDeBiblioteca::Completa);
        // Muchos juegos pero una fuente ilegible → parcial.
        let con_fallo = cobertura_de(&[EstadoDeFuente::Completa, e_nd("permisos")]);
        assert_eq!(con_fallo, CoberturaDeBiblioteca::Parcial);
    }

    #[test]
    fn una_fuente_ilegible_no_es_ausencia_de_juegos() {
        let c = cobertura_de(&[e_nd("read_dir falló")]);
        assert_eq!(c, CoberturaDeBiblioteca::NoDisponible);
        assert!(!c.permite_afirmar_ausencia());
    }

    #[test]
    fn sin_fuentes_presentes_es_completa() {
        assert_eq!(
            cobertura_de(&[EstadoDeFuente::Ausente, EstadoDeFuente::Ausente]),
            CoberturaDeBiblioteca::Completa
        );
    }

    #[test]
    fn combinar_conserva_el_peor_estado() {
        let a = ResultadoDeEscaneo::completa(vec![1u32], vec!["nativa".into()]);
        let b = ResultadoDeEscaneo::no_disponible(vec![], vec!["flatpak".into()], "sin lectura");
        let c = ResultadoDeEscaneo::combinar(vec![a, b]);
        assert_eq!(c.juegos, vec![1]);
        assert!(matches!(c.estado, EstadoDeFuente::Parcial { .. }));
        assert!(!c.estado.permite_afirmar_ausencia());
    }

    #[test]
    fn combinar_no_fusiona_juegos_distintos() {
        let a = ResultadoDeEscaneo::completa(vec![1u32], vec!["n".into()]);
        let b = ResultadoDeEscaneo::completa(vec![2u32], vec!["f".into()]);
        let c = ResultadoDeEscaneo::combinar(vec![a, b]);
        assert_eq!(c.juegos, vec![1, 2], "no se fusiona nada aquí");
        assert_eq!(c.estado, EstadoDeFuente::Completa);
    }

    // ==================== [PUB-STEAM.2.A] Deshabilitado ====================

    /// A5 · `Deshabilitado` no es ausencia ni fallo: no afirma ausencia y no se informa
    /// como error de lectura.
    #[test]
    fn a5_deshabilitado_no_es_ausencia_ni_fallo() {
        let d = EstadoDeFuente::Deshabilitado;
        assert!(d.esta_deshabilitada());
        assert_eq!(d, EstadoDeFuente::Deshabilitado);
        assert_ne!(d, EstadoDeFuente::Ausente);
        assert!(!d.permite_afirmar_ausencia(), "no se miró: no afirma ausencia");
        #[cfg(test)]
        assert!(!d.es_fallo(), "no es un fallo de lectura");
        let r: ResultadoDeEscaneo<u32> = ResultadoDeEscaneo::deshabilitado();
        assert!(r.juegos.is_empty());
        assert!(r.fuentes_consultadas.is_empty(), "no se consultó ninguna ruta");
        assert_eq!(r.estado, EstadoDeFuente::Deshabilitado);
    }

    /// A6 · Steam `Completa` con fuentes deshabilitadas no degrada la cobertura: sigue
    /// siendo `Completa`. Una fuente deshabilitada no se cuenta como presente.
    #[test]
    fn a6_deshabilitado_no_degrada_la_cobertura() {
        use CoberturaDeBiblioteca::{Completa, Parcial};
        // Steam completa + tres deshabilitadas → completa, no parcial.
        let c = cobertura_de(&[
            EstadoDeFuente::Completa,
            EstadoDeFuente::Deshabilitado,
            EstadoDeFuente::Deshabilitado,
            EstadoDeFuente::Deshabilitado,
        ]);
        assert_eq!(c, Completa);
        // Y sin Steam (todas deshabilitadas) tampoco se convierte en un fallo: nada se miró.
        let c2 = cobertura_de(&[
            EstadoDeFuente::Deshabilitado,
            EstadoDeFuente::Deshabilitado,
            EstadoDeFuente::Deshabilitado,
        ]);
        assert_eq!(c2, Completa);
        // Una parcial de verdad sigue siendo parcial aunque las demás estén deshabilitadas.
        let c3 = cobertura_de(&[
            EstadoDeFuente::Completa,
            EstadoDeFuente::Deshabilitado,
            EstadoDeFuente::Parcial {
                motivo: "ilegible".into(),
            },
        ]);
        assert_eq!(c3, Parcial);
    }

    /// A5 · `combinar` con solo partes deshabilitadas devuelve `Deshabilitado`, no
    /// `Ausente`: no convierte «no se miró» en «no existe».
    #[test]
    fn a5_combinar_solo_deshabilitadas_no_es_ausente() {
        let a: ResultadoDeEscaneo<u32> = ResultadoDeEscaneo::deshabilitado();
        let b: ResultadoDeEscaneo<u32> = ResultadoDeEscaneo::deshabilitado();
        let c = ResultadoDeEscaneo::combinar(vec![a, b]);
        assert_eq!(c.estado, EstadoDeFuente::Deshabilitado);
        assert_ne!(c.estado, EstadoDeFuente::Ausente);
        assert!(!c.estado.permite_afirmar_ausencia());
        assert!(c.juegos.is_empty());
        assert!(c.fuentes_consultadas.is_empty());
    }

    /// A5 · Una parte deshabilitada junto a una completa no la contamina: el resultado es
    /// `Completa` con los juegos de la consultada.
    #[test]
    fn a5_combinar_deshabilitada_y_completa() {
        let a = ResultadoDeEscaneo::completa(vec![7u32], vec!["leida".into()]);
        let b: ResultadoDeEscaneo<u32> = ResultadoDeEscaneo::deshabilitado();
        let c = ResultadoDeEscaneo::combinar(vec![a, b]);
        assert_eq!(c.estado, EstadoDeFuente::Completa);
        assert_eq!(c.juegos, vec![7]);
        assert_eq!(c.fuentes_consultadas, vec!["leida"]);
    }
}
