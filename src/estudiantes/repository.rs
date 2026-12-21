use tokio_rusqlite::rusqlite::{self, Connection, OptionalExtension, Row, params};

use super::{Estudiante, Grupo, Sector, Tipo};

/// Columns read by `mapear`, in order; other queries may append their own
/// starting at index `ANCHO`.
pub const COLUMNAS: &str =
    "e.id_estudiante, e.nombres, e.apellidos, e.id_grado, e.esta_activo, e.tipo";
pub const ANCHO: usize = 6;
pub const DESDE: &str = "FROM estudiantes e";

/// Grades in catalog order (`GRADOS` ids are ascending), teachers after every grade.
const ORDEN_GRUPO: &str = "e.tipo, e.id_grado";

pub fn mapear(row: &Row) -> rusqlite::Result<Estudiante> {
    let tipo: String = row.get(5)?;
    let tipo = match tipo.as_str() {
        // A teacher never carries a grade: one left on an old row is ignored
        // (migration 003 rejects it on new or changed rows).
        "profesor" => Tipo::Profesor,
        "estudiante" => Tipo::Estudiante {
            id_grado: row.get(3)?,
        },
        otro => {
            return Err(rusqlite::Error::FromSqlConversionFailure(
                5,
                rusqlite::types::Type::Text,
                format!("unknown estudiantes.tipo {otro:?}").into(),
            ));
        }
    };
    Ok(Estudiante {
        id: row.get(0)?,
        nombres: row.get(1)?,
        apellidos: row.get(2)?,
        esta_activo: row.get(4)?,
        tipo,
    })
}

/// SQL condition selecting a group, built from constants, never from user input.
pub fn condicion_grupo(grupo: Grupo) -> String {
    match grupo {
        Grupo::Grado(id) => format!("(e.tipo = 'estudiante' AND e.id_grado = {id})"),
        Grupo::Profesores => "e.tipo = 'profesor'".to_owned(),
    }
}

/// Active people of one group, by name.
pub fn activos_del_grupo(c: &Connection, grupo: Grupo) -> rusqlite::Result<Vec<Estudiante>> {
    let sql = format!(
        "SELECT {COLUMNAS} {DESDE}
         WHERE e.esta_activo = 1 AND {}
         ORDER BY e.apellidos, e.nombres",
        condicion_grupo(grupo)
    );
    let mut stmt = c.prepare_cached(&sql)?;

    stmt.query_map([], mapear)?.collect()
}

/// ObtenerTodosEstudiantes: active first.
pub fn todos(c: &Connection) -> rusqlite::Result<Vec<Estudiante>> {
    let sql = format!(
        "SELECT {COLUMNAS} {DESDE}
         ORDER BY e.esta_activo DESC, {ORDEN_GRUPO}, e.apellidos, e.nombres"
    );
    let mut stmt = c.prepare_cached(&sql)?;

    stmt.query_map([], mapear)?.collect()
}

/// ObtenerEstudiantePorId.
pub fn por_id(c: &Connection, id: i64) -> rusqlite::Result<Option<Estudiante>> {
    let sql = format!("SELECT {COLUMNAS} {DESDE} WHERE e.id_estudiante = ?1");
    c.query_row(&sql, [id], mapear).optional()
}

/// ObtenerEstudiantesActivosPorSector.
pub fn activos_por_sector(c: &Connection, sector: Sector) -> rusqlite::Result<Vec<Estudiante>> {
    let sql = format!(
        "SELECT {COLUMNAS} {DESDE}
         WHERE e.esta_activo = 1 AND {}
         ORDER BY e.apellidos, e.nombres",
        sector.condicion_sql()
    );
    let mut stmt = c.prepare_cached(&sql)?;

    stmt.query_map([], mapear)?.collect()
}

fn tipo(grupo: Grupo) -> &'static str {
    match grupo {
        Grupo::Grado(_) => "estudiante",
        Grupo::Profesores => "profesor",
    }
}

/// InsertarEstudiante: new students and teachers are active.
pub fn insertar(
    c: &Connection,
    nombres: &str,
    apellidos: &str,
    grupo: Grupo,
) -> rusqlite::Result<i64> {
    c.execute(
        "INSERT INTO estudiantes (nombres, apellidos, id_grado, tipo, esta_activo) VALUES (?1, ?2, ?3, ?4, 1)",
        params![nombres, apellidos, grupo.id_grado(), tipo(grupo)],
    )?;
    Ok(c.last_insert_rowid())
}

/// ActualizarEstudiante (a student can become a teacher and back).
pub fn actualizar(
    c: &Connection,
    id: i64,
    nombres: &str,
    apellidos: &str,
    grupo: Grupo,
) -> rusqlite::Result<usize> {
    c.execute(
        "UPDATE estudiantes SET nombres = ?1, apellidos = ?2, id_grado = ?3, tipo = ?4 WHERE id_estudiante = ?5",
        params![nombres, apellidos, grupo.id_grado(), tipo(grupo), id],
    )
}

/// CambiarEstadoEstudiante: logical enable/disable.
pub fn cambiar_estado(c: &Connection, id: i64, activo: bool) -> rusqlite::Result<usize> {
    c.execute(
        "UPDATE estudiantes SET esta_activo = ?1 WHERE id_estudiante = ?2",
        params![activo, id],
    )
}

#[cfg(test)]
mod tests {
    use super::todos;
    use crate::estudiantes::GRADOS;
    use crate::test_support::conexion;

    #[test]
    fn la_lista_completa_sigue_el_orden_de_los_grados() {
        let c = conexion();
        // Surnames sorted against the grades, so only the grade order can win.
        c.execute_batch(
            "INSERT INTO estudiantes (nombres, apellidos, id_grado) VALUES
               ('A', 'Zeta', 3), ('B', 'Abad', 6), ('C', 'Mora', 4), ('D', 'Bello', 7);",
        )
        .unwrap();
        let grados: Vec<i64> = todos(&c)
            .unwrap()
            .iter()
            .filter(|e| e.esta_activo)
            .filter_map(|e| e.grupo())
            .filter_map(|g| g.id_grado())
            .collect();
        let mut esperado = grados.clone();
        esperado.sort_by_key(|id| GRADOS.iter().position(|g| g.id == *id));
        assert_eq!(grados, esperado, "grades out of catalog order");
    }

    #[test]
    fn el_catalogo_de_grados_coincide_con_la_tabla() {
        let c = conexion();
        let mut stmt = c
            .prepare(
                "SELECT id_grado, anio_grado || ' ' || nivel_grado FROM grados ORDER BY id_grado",
            )
            .unwrap();
        let tabla: Vec<(i64, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let catalogo: Vec<(i64, String)> =
            GRADOS.iter().map(|g| (g.id, g.nombre.to_owned())).collect();
        assert_eq!(tabla, catalogo);
    }
}
