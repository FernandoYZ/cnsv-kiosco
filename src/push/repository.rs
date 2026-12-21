use tokio_rusqlite::rusqlite::{self, Connection, params};

use super::Suscripcion;

/// Saves a device for `id_usuario`; the same endpoint again replaces its keys
/// and owner.
pub fn guardar(c: &Connection, id_usuario: i64, s: &Suscripcion) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO suscripciones_push (id_usuario, endpoint, p256dh, auth)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (endpoint) DO UPDATE SET
             id_usuario = excluded.id_usuario,
             p256dh = excluded.p256dh,
             auth = excluded.auth",
        params![id_usuario, s.endpoint, s.p256dh, s.auth],
    )?;
    Ok(())
}

pub fn borrar(c: &Connection, endpoint: &str) -> rusqlite::Result<usize> {
    c.execute(
        "DELETE FROM suscripciones_push WHERE endpoint = ?1",
        [endpoint],
    )
}

/// Removes `endpoint` only if it belongs to `id_usuario`: one user cannot turn
/// off another user's device.
pub fn borrar_de(c: &Connection, id_usuario: i64, endpoint: &str) -> rusqlite::Result<usize> {
    c.execute(
        "DELETE FROM suscripciones_push WHERE endpoint = ?1 AND id_usuario = ?2",
        params![endpoint, id_usuario],
    )
}

pub fn todas(c: &Connection) -> rusqlite::Result<Vec<Suscripcion>> {
    let mut stmt = c.prepare_cached(
        "SELECT endpoint, p256dh, auth FROM suscripciones_push ORDER BY id_suscripcion",
    )?;
    stmt.query_map([], |r| {
        Ok(Suscripcion {
            endpoint: r.get(0)?,
            p256dh: r.get(1)?,
            auth: r.get(2)?,
        })
    })?
    .collect()
}
