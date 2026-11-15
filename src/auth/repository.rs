use tokio_rusqlite::rusqlite::{self, Connection, OptionalExtension};

pub struct Usuario {
    pub id: i64,
    pub contrasenha: String,
    pub puede_editar: bool,
}

/// Current edit permission of a user; `None` when the user no longer exists.
pub fn puede_editar(c: &Connection, id_usuario: i64) -> rusqlite::Result<Option<bool>> {
    c.query_row(
        "SELECT puede_editar FROM usuarios WHERE id_usuario = ?1",
        [id_usuario],
        |r| r.get(0),
    )
    .optional()
}

pub fn por_nombre(c: &Connection, usuario: &str) -> rusqlite::Result<Option<Usuario>> {
    c.query_row(
        "SELECT id_usuario, contrasenha, puede_editar FROM usuarios WHERE usuario = ?1",
        [usuario],
        |r| {
            Ok(Usuario {
                id: r.get(0)?,
                contrasenha: r.get(1)?,
                puede_editar: r.get(2)?,
            })
        },
    )
    .optional()
}
