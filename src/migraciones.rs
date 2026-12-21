//! Schema migrations, applied automatically at startup.
//!
//! The schema version lives in `PRAGMA user_version`. Pending migrations run
//! in order, each in its own transaction together with the new version, after
//! a `VACUUM INTO` copy of the database (`pre-migracion-NNN.db`). Any failure
//! aborts startup, so the deploy health check fails and the previous binary
//! is restored.
//!
//! Migrations must stay backward compatible (add columns or indexes; drop or
//! rename only in a later release): a rollback leaves the previous binary
//! running on the new schema.

use std::{
    fs,
    path::{Path, PathBuf},
};

use tokio_rusqlite::rusqlite::{self, Connection, TransactionBehavior};

pub struct Migracion {
    pub version: u32,
    sql: &'static str,
    /// 001 was written to be run by hand with `sqlite3`, so it brings its own
    /// `BEGIN … COMMIT`. Later files must not: the runner wraps them.
    propia_transaccion: bool,
}

pub const MIGRACIONES: &[Migracion] = &[
    Migracion {
        version: 1,
        sql: include_str!("../migrations/001_consumos_unique.sql"),
        propia_transaccion: true,
    },
    Migracion {
        version: 2,
        sql: include_str!("../migrations/002_profesores.sql"),
        propia_transaccion: false,
    },
    Migracion {
        version: 3,
        sql: include_str!("../migrations/003_tipo_y_grado.sql"),
        propia_transaccion: false,
    },
    Migracion {
        version: 4,
        sql: include_str!("../migrations/004_suscripciones_push.sql"),
        propia_transaccion: false,
    },
];

#[derive(Debug, thiserror::Error)]
pub enum MigracionError {
    #[error("migration {version:03} failed: {source}")]
    Fallo {
        version: u32,
        source: rusqlite::Error,
    },
    #[error("cannot read the schema version: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("backup before migrating failed: {0}")]
    Respaldo(#[from] std::io::Error),
}

/// Schema version. A database migrated to 001 by hand (before this module
/// existed) has `user_version = 0` but the 001 index, so it counts as 1.
pub fn version(c: &Connection) -> rusqlite::Result<u32> {
    let version: u32 = c.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version == 0 && indice_001(c)? {
        Ok(1)
    } else {
        Ok(version)
    }
}

fn indice_001(c: &Connection) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = 'ux_consumos_celda')",
        [],
        |r| r.get(0),
    )
}

/// Migrations newer than the database. A database newer than this binary
/// (after a rollback) has none pending and is used as is.
pub fn pendientes(c: &Connection) -> rusqlite::Result<Vec<&'static Migracion>> {
    let actual = version(c)?;
    Ok(MIGRACIONES.iter().filter(|m| m.version > actual).collect())
}

/// Applies every pending migration without a backup (tests and `migrar`).
/// Returns the versions applied.
pub fn aplicar_pendientes(c: &mut Connection) -> Result<Vec<u32>, MigracionError> {
    let mut aplicadas = Vec::new();
    for m in pendientes(c)? {
        aplicar(c, m)?;
        tracing::info!(version = m.version, "migration applied");
        aplicadas.push(m.version);
    }
    Ok(aplicadas)
}

/// Startup entry point: copies the database to `respaldos` and applies the
/// pending migrations. Does nothing (and copies nothing) when up to date.
pub fn migrar(c: &mut Connection, respaldos: &Path) -> Result<Vec<u32>, MigracionError> {
    let Some(primera) = pendientes(c)?.first().map(|m| m.version) else {
        return Ok(Vec::new());
    };
    let copia = respaldar(c, respaldos, primera)?;
    tracing::info!(copia = %copia.display(), "backup before migrating");
    aplicar_pendientes(c)
}

fn aplicar(c: &mut Connection, m: &Migracion) -> Result<(), MigracionError> {
    let resultado = if m.propia_transaccion {
        let r = c
            .execute_batch(m.sql)
            .and_then(|()| c.pragma_update(None, "user_version", m.version));
        if r.is_err() && !c.is_autocommit() {
            let _ = c.execute_batch("ROLLBACK");
        }
        r
    } else {
        // Dropping the transaction on error rolls it back.
        c.transaction_with_behavior(TransactionBehavior::Immediate)
            .and_then(|tx| {
                tx.execute_batch(m.sql)?;
                tx.pragma_update(None, "user_version", m.version)?;
                tx.commit()
            })
    };
    resultado.map_err(|source| MigracionError::Fallo {
        version: m.version,
        source,
    })
}

/// `pre-migracion-NNN.db`, named after the first migration to apply. An
/// existing copy is kept: it comes from an earlier failed attempt, when the
/// database was in this same state.
fn respaldar(c: &Connection, directorio: &Path, version: u32) -> Result<PathBuf, MigracionError> {
    fs::create_dir_all(directorio)?;
    let destino = directorio.join(format!("pre-migracion-{version:03}.db"));
    if !destino.exists() {
        let temporal = destino.with_extension("db.tmp");
        let _ = fs::remove_file(&temporal);
        c.execute("VACUUM INTO ?1", [temporal.to_string_lossy()])?;
        fs::rename(&temporal, &destino)?;
    }
    Ok(destino)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tokio_rusqlite::rusqlite::{self, Connection};

    use super::{MIGRACIONES, aplicar_pendientes, migrar, pendientes, version};
    use crate::test_support::{conexion, conexion_heredada};

    const ULTIMA: u32 = 4;

    fn carpeta(nombre: &str) -> std::path::PathBuf {
        let ruta =
            std::env::temp_dir().join(format!("kiosco-migracion-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&ruta);
        ruta
    }

    fn user_version(c: &Connection) -> u32 {
        c.pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap()
    }

    fn columnas(c: &Connection, tabla: &str) -> Vec<String> {
        let mut st = c
            .prepare(&format!("SELECT name FROM pragma_table_info('{tabla}')"))
            .unwrap();
        st.query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    #[test]
    fn las_migraciones_estan_numeradas_en_orden_sin_huecos() {
        let versiones: Vec<u32> = MIGRACIONES.iter().map(|m| m.version).collect();
        assert_eq!(versiones, (1..=ULTIMA).collect::<Vec<_>>());
    }

    #[test]
    fn una_base_heredada_recibe_todas_las_migraciones_en_orden() {
        let mut c = conexion_heredada();
        assert_eq!(version(&c).unwrap(), 0);
        assert_eq!(
            aplicar_pendientes(&mut c).unwrap(),
            (1..=ULTIMA).collect::<Vec<_>>()
        );
        assert_eq!(user_version(&c), ULTIMA);
        assert!(columnas(&c, "estudiantes").contains(&"tipo".to_owned()));
    }

    #[test]
    fn la_001_aplicada_a_mano_cuenta_como_version_1() {
        // Production: 001 applied with sqlite3, user_version never set.
        let mut c = conexion_heredada();
        c.execute_batch(include_str!("../migrations/001_consumos_unique.sql"))
            .unwrap();
        assert_eq!(user_version(&c), 0);
        assert_eq!(version(&c).unwrap(), 1);
        assert_eq!(
            aplicar_pendientes(&mut c).unwrap(),
            (2..=ULTIMA).collect::<Vec<_>>()
        );
    }

    #[test]
    fn una_base_al_dia_no_cambia_ni_se_respalda() {
        let dir = carpeta("al-dia");
        let mut c = conexion_heredada();
        aplicar_pendientes(&mut c).unwrap();
        assert!(migrar(&mut c, &dir).unwrap().is_empty());
        assert_eq!(user_version(&c), ULTIMA);
        assert!(!dir.exists(), "no backup when nothing is pending");
    }

    #[test]
    fn una_base_mas_nueva_que_la_app_se_usa_tal_cual() {
        // After a rollback the previous binary meets a newer schema.
        let mut c = conexion_heredada();
        aplicar_pendientes(&mut c).unwrap();
        c.pragma_update(None, "user_version", ULTIMA + 1).unwrap();
        assert!(pendientes(&c).unwrap().is_empty());
        assert!(aplicar_pendientes(&mut c).unwrap().is_empty());
        assert_eq!(user_version(&c), ULTIMA + 1);
    }

    #[test]
    fn antes_de_migrar_se_copia_la_base_sin_migrar() {
        let dir = carpeta("respaldo");
        let mut c = conexion_heredada();
        assert_eq!(
            migrar(&mut c, &dir).unwrap(),
            (1..=ULTIMA).collect::<Vec<_>>()
        );

        let copia = Connection::open(dir.join("pre-migracion-001.db")).unwrap();
        assert_eq!(user_version(&copia), 0);
        assert!(!columnas(&copia, "estudiantes").contains(&"tipo".to_owned()));
        let estudiantes: i64 = copia
            .query_row("SELECT COUNT(*) FROM estudiantes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(estudiantes, 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn una_migracion_que_falla_no_deja_cambios_ni_sube_la_version() {
        let dir = carpeta("falla");
        let mut c = conexion_heredada();
        c.execute_batch(include_str!("../migrations/001_consumos_unique.sql"))
            .unwrap();
        // A column named like the new one makes 002 fail halfway.
        c.execute_batch("CREATE TABLE marca (x); ALTER TABLE estudiantes ADD COLUMN tipo TEXT;")
            .unwrap();

        let error = migrar(&mut c, &dir).unwrap_err();
        assert!(
            error.to_string().starts_with("migration 002 failed"),
            "{error}"
        );
        assert_eq!(user_version(&c), 0);
        assert!(c.is_autocommit(), "no transaction left open");
        assert!(dir.join("pre-migracion-002.db").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_migracion_002_deja_a_todos_como_estudiantes() {
        let mut c = conexion_heredada();
        aplicar_pendientes(&mut c).unwrap();
        let tipos: Vec<String> = c
            .prepare("SELECT DISTINCT tipo FROM estudiantes")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(tipos, vec!["estudiante"]);
        // The previous binary's insert (no `tipo`) still works.
        c.execute(
            "INSERT INTO estudiantes (nombres, apellidos, id_grado) VALUES ('Eva', 'Paz', 1)",
            [],
        )
        .unwrap();
        assert!(
            c.execute(
                "INSERT INTO estudiantes (nombres, apellidos, tipo) VALUES ('X', 'Y', 'otro')",
                [],
            )
            .is_err()
        );
    }

    fn inserta(c: &Connection, tipo: &str, id_grado: Option<i64>) -> rusqlite::Result<usize> {
        c.execute(
            "INSERT INTO estudiantes (nombres, apellidos, id_grado, tipo) VALUES ('N', 'A', ?1, ?2)",
            rusqlite::params![id_grado, tipo],
        )
    }

    fn rechazo(resultado: rusqlite::Result<usize>) -> String {
        resultado
            .expect_err("the triggers must reject it")
            .to_string()
    }

    #[test]
    fn un_profesor_con_grado_se_rechaza() {
        let c = conexion();
        assert!(rechazo(inserta(&c, "profesor", Some(3))).contains("a teacher has no grade"));
        assert_eq!(inserta(&c, "profesor", None).unwrap(), 1);
    }

    #[test]
    fn un_estudiante_sin_grado_se_rechaza() {
        let c = conexion();
        assert!(rechazo(inserta(&c, "estudiante", None)).contains("a student needs a grade"));
        assert_eq!(inserta(&c, "estudiante", Some(3)).unwrap(), 1);
    }

    #[test]
    fn cambiar_tipo_o_grado_a_una_combinacion_invalida_se_rechaza() {
        let c = conexion();
        // Seed: student 1 in grade 3.
        let a_profesor = c.execute(
            "UPDATE estudiantes SET tipo = 'profesor' WHERE id_estudiante = 1",
            [],
        );
        assert!(rechazo(a_profesor).contains("a teacher has no grade"));
        let sin_grado = c.execute(
            "UPDATE estudiantes SET id_grado = NULL WHERE id_estudiante = 1",
            [],
        );
        assert!(rechazo(sin_grado).contains("a student needs a grade"));
        let valido = c.execute(
            "UPDATE estudiantes SET tipo = 'profesor', id_grado = NULL WHERE id_estudiante = 1",
            [],
        );
        assert_eq!(valido.unwrap(), 1);
    }

    #[test]
    fn una_fila_vieja_sin_grado_se_puede_seguir_editando() {
        let mut c = conexion_heredada();
        c.execute(
            "INSERT INTO estudiantes (id_estudiante, nombres, apellidos, id_grado, esta_activo) VALUES (50, 'Vieja', 'Fila', NULL, 1)",
            [],
        )
        .unwrap();
        aplicar_pendientes(&mut c).unwrap();
        let editar = c.execute(
            "UPDATE estudiantes SET esta_activo = 0, nombres = 'Otra' WHERE id_estudiante = 50",
            [],
        );
        assert_eq!(
            editar.unwrap(),
            1,
            "columns other than tipo and id_grado stay editable"
        );
    }
}
