use std::ops::RangeInclusive;

pub mod handler;
pub mod repository;

/// A buyer: a row of `estudiantes`, which holds students and teachers.
#[derive(Debug, Clone)]
pub struct Estudiante {
    pub id: i64,
    pub nombres: String,
    pub apellidos: String,
    pub esta_activo: bool,
    pub tipo: Tipo,
}

/// Student or teacher (column `tipo`). Only a student carries a grade, so a
/// teacher with a grade cannot be represented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tipo {
    /// Rows saved before grades were required may lack one (shown as "Sin grado").
    Estudiante { id_grado: Option<i64> },
    /// Teachers buy on credit like students but have no grade.
    Profesor,
}

impl Estudiante {
    pub fn nombre_completo(&self) -> String {
        format!("{}, {}", self.apellidos, self.nombres)
    }

    pub fn es_profesor(&self) -> bool {
        self.tipo == Tipo::Profesor
    }

    pub fn grado(&self) -> &'static str {
        match self.tipo {
            Tipo::Profesor => "Profesor",
            Tipo::Estudiante { id_grado } => nombre_del_grado(id_grado),
        }
    }

    /// Tab or list this person belongs to (`None` for a student without a known grade).
    pub fn grupo(&self) -> Option<Grupo> {
        match self.tipo {
            Tipo::Profesor => Some(Grupo::Profesores),
            Tipo::Estudiante { id_grado } => {
                id_grado.filter(|id| grado_valido(*id)).map(Grupo::Grado)
            }
        }
    }
}

/// What a tab, filter or return URL points at: one grade or the teachers.
/// In URLs it travels as `grado=N` or `grado=profesores`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grupo {
    Grado(i64),
    Profesores,
}

const PROFESORES: &str = "profesores";

impl Grupo {
    /// Parses `grado=` from a query string or form; `None` when missing or unknown.
    pub fn desde(valor: Option<&str>) -> Option<Self> {
        let valor = valor?.trim();
        if valor == PROFESORES {
            Some(Grupo::Profesores)
        } else {
            grado_desde(Some(valor)).map(Grupo::Grado)
        }
    }

    /// Every grade in order, then the teachers.
    pub fn todos() -> impl Iterator<Item = Grupo> {
        GRADOS
            .iter()
            .map(|g| Grupo::Grado(g.id))
            .chain([Grupo::Profesores])
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Grupo::Grado(id) => nombre_del_grado(Some(id)),
            Grupo::Profesores => "Profesores",
        }
    }

    pub fn id_grado(self) -> Option<i64> {
        match self {
            Grupo::Grado(id) => Some(id),
            Grupo::Profesores => None,
        }
    }

    pub fn contiene(self, e: &Estudiante) -> bool {
        e.grupo() == Some(self)
    }
}

impl std::fmt::Display for Grupo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Grupo::Grado(id) => write!(f, "{id}"),
            Grupo::Profesores => f.write_str(PROFESORES),
        }
    }
}

pub struct Grado {
    pub id: i64,
    pub nombre: &'static str,
}

/// Grade catalog, in display order: the only source of grade names and order.
/// The `grados` table keeps the same ids only so `estudiantes.id_grado` has
/// a foreign key; its name columns are not read (a test checks they agree).
pub const GRADOS: [Grado; 7] = [
    Grado {
        id: 1,
        nombre: "5to Primaria",
    },
    Grado {
        id: 2,
        nombre: "6to Primaria",
    },
    Grado {
        id: 3,
        nombre: "1ro Secundaria",
    },
    Grado {
        id: 4,
        nombre: "2do Secundaria",
    },
    Grado {
        id: 5,
        nombre: "3ro Secundaria",
    },
    Grado {
        id: 6,
        nombre: "4to Secundaria",
    },
    Grado {
        id: 7,
        nombre: "5to Secundaria",
    },
];

/// Display name of a grade id; "Sin grado" when missing or unknown.
pub fn nombre_del_grado(id: Option<i64>) -> &'static str {
    id.and_then(|id| GRADOS.iter().find(|g| g.id == id))
        .map_or("Sin grado", |g| g.nombre)
}

fn grado_valido(id: i64) -> bool {
    GRADOS.iter().any(|g| g.id == id)
}

/// Parses a grade id from a query string; `None` when missing or unknown.
pub fn grado_desde(valor: Option<&str>) -> Option<i64> {
    valor
        .and_then(|v| v.trim().parse().ok())
        .filter(|id| grado_valido(*id))
}

/// Registro work areas: `menor` = grades 1–4, `mayor` = grades 5–7,
/// `profesores` = the teachers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sector {
    Menor,
    Mayor,
    Profesores,
}

impl Sector {
    pub fn desde(valor: &str) -> Option<Self> {
        match valor {
            "menor" => Some(Sector::Menor),
            "mayor" => Some(Sector::Mayor),
            PROFESORES => Some(Sector::Profesores),
            _ => None,
        }
    }

    pub fn clave(self) -> &'static str {
        match self {
            Sector::Menor => "menor",
            Sector::Mayor => "mayor",
            Sector::Profesores => PROFESORES,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Sector::Menor => "Sector Menor",
            Sector::Mayor => "Sector Mayor",
            Sector::Profesores => "Profesores",
        }
    }

    /// Grades of a student sector; teachers have none.
    fn ids(self) -> RangeInclusive<i64> {
        match self {
            Sector::Menor => 1..=4,
            Sector::Mayor => 5..=7,
            #[allow(clippy::reversed_empty_ranges)]
            Sector::Profesores => 1..=0,
        }
    }

    /// Sector a group belongs to (`None` for an unknown grade).
    pub fn de_grupo(grupo: Grupo) -> Option<Self> {
        match grupo {
            Grupo::Grado(id) => [Sector::Menor, Sector::Mayor]
                .into_iter()
                .find(|s| s.ids().contains(&id)),
            Grupo::Profesores => Some(Sector::Profesores),
        }
    }

    pub fn grados(self) -> impl Iterator<Item = &'static Grado> {
        let ids = self.ids();
        GRADOS.iter().filter(move |g| ids.contains(&g.id))
    }

    /// SQL condition selecting the sector's people, built from constants,
    /// never from user input.
    pub fn condicion_sql(self) -> String {
        match self {
            Sector::Profesores => "e.tipo = 'profesor'".to_owned(),
            _ => {
                let ids = self.ids();
                format!(
                    "(e.tipo = 'estudiante' AND e.id_grado BETWEEN {} AND {})",
                    ids.start(),
                    ids.end()
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Estudiante, Grupo, Tipo};

    fn persona(tipo: Tipo) -> Estudiante {
        Estudiante {
            id: 1,
            nombres: "Ana".to_owned(),
            apellidos: "Alva".to_owned(),
            esta_activo: true,
            tipo,
        }
    }

    fn estudiante(id_grado: Option<i64>) -> Estudiante {
        persona(Tipo::Estudiante { id_grado })
    }

    #[test]
    fn un_profesor_se_muestra_como_profesor_y_va_con_los_profesores() {
        let p = persona(Tipo::Profesor);
        assert_eq!(p.grado(), "Profesor");
        assert_eq!(p.grupo(), Some(Grupo::Profesores));
        assert!(p.es_profesor());
    }

    #[test]
    fn un_estudiante_muestra_su_grado_y_va_con_su_grado() {
        let e = estudiante(Some(3));
        assert_eq!(e.grado(), "1ro Secundaria");
        assert_eq!(e.grupo(), Some(Grupo::Grado(3)));
        assert!(!e.es_profesor());
    }

    #[test]
    fn un_estudiante_sin_grado_conocido_no_pertenece_a_ningun_grado() {
        let sin_grado = estudiante(None);
        assert_eq!(sin_grado.grado(), "Sin grado");
        assert_eq!(sin_grado.grupo(), None);
        let grado_inexistente = estudiante(Some(99));
        assert_eq!(grado_inexistente.grupo(), None);
    }
}
