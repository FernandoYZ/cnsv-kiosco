use std::{path::Path, time::Duration};

use tokio_rusqlite::{
    Connection,
    rusqlite::{self, OpenFlags},
};

use crate::{error::StartupError, migraciones};

/// Opens the existing database and applies pending migrations (copying the
/// database to `respaldos` first). It never creates a new file:
/// `database/database.db` is the source of truth.
pub async fn open(path: &Path, respaldos: &Path) -> Result<Connection, StartupError> {
    if !path.is_file() {
        return Err(StartupError::DatabaseMissing(path.to_path_buf()));
    }

    // No SQLITE_OPEN_CREATE: opening fails instead of creating an empty database.
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_URI;
    let conn = Connection::open_with_flags(path, flags).await?;
    conn.call(configure).await?;
    let respaldos = respaldos.to_path_buf();
    conn.call(move |c| migraciones::migrar(c, &respaldos))
        .await
        .map_err(|e| match e {
            tokio_rusqlite::Error::Error(e) => StartupError::Migracion(e),
            otro => StartupError::Conexion(otro.to_string()),
        })?;
    tracing::info!(path = %path.display(), "database initialized");
    Ok(conn)
}

fn configure(conn: &mut rusqlite::Connection) -> rusqlite::Result<()> {
    let journal_mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.busy_timeout(Duration::from_millis(5000))?;
    // `PRAGMA foreign_key_check` returned no violations on 2026-11-13.
    conn.pragma_update(None, "foreign_keys", "ON")?;
    tracing::debug!(%journal_mode, "database pragmas applied");
    Ok(())
}

/// Health check: the app can read its schema and take the write lock.
///
/// The deploy script rolls back a new binary whose `/health` fails, so this
/// must fail whenever real requests would: a missing table, a connection that
/// rejects writes, or a database file that SQLite could only open read-only
/// (it silently falls back when the file is not writable).
pub async fn salud(conn: &Connection) -> Result<(), tokio_rusqlite::Error> {
    conn.call(|c| {
        if c.is_readonly(rusqlite::MAIN_DB)? {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_READONLY),
                Some("the database file is read-only".to_owned()),
            ));
        }
        c.query_row("SELECT COUNT(*) FROM usuarios", [], |_| Ok(()))?;
        // Takes and releases the write lock without changing anything.
        c.execute_batch("BEGIN IMMEDIATE; ROLLBACK;")
    })
    .await
}

#[cfg(test)]
mod tests {
    use crate::{
        migraciones::version,
        test_support::{MIGRACION_001, conexion_heredada},
    };

    #[test]
    fn la_migracion_001_fusiona_duplicados_sin_cambiar_totales_y_es_idempotente() {
        let c = conexion_heredada();
        c.execute_batch(
            "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES
               (1, 1, 1, 1.5, '2026-04-12'),
               (1, 1, 2, 1.5, '2026-04-12'),
               (1, 2, 1, 5.0, '2026-04-12'),
               (2, 1, 1, 1.5, '2026-04-12');",
        )
        .unwrap();
        let resumen = |c: &tokio_rusqlite::rusqlite::Connection| -> (i64, f64, i64) {
            c.query_row(
                "SELECT COUNT(*), SUM(total_linea), SUM(cantidad) FROM consumos",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap()
        };
        assert_eq!(resumen(&c), (4, 11.0, 5));

        c.execute_batch(MIGRACION_001).unwrap();
        // One row less, same money and units; the merged row keeps the oldest id.
        assert_eq!(resumen(&c), (3, 11.0, 5));
        let fusionada: (i64, i64) = c
            .query_row(
                "SELECT id_consumo, cantidad FROM consumos WHERE id_estudiante = 1 AND id_producto = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(fusionada, (1, 3));
        assert_eq!(version(&c).unwrap(), 1);

        c.execute_batch(MIGRACION_001).unwrap();
        assert_eq!(resumen(&c), (3, 11.0, 5));
    }
}
