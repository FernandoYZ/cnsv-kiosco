use std::collections::HashMap;

use chrono::NaiveDate;
use tokio_rusqlite::rusqlite::{self, Connection, params};

use crate::estudiantes::Sector;

/// One stored row of a student × product × day cell.
pub struct FilaCelda {
    pub id: i64,
    pub cantidad: i64,
    /// Unit price the row was sold at.
    pub precio: f64,
}

/// An inactive product the student already consumed on a day: it can only be
/// lowered or removed, at the price it was sold at.
pub struct Historico {
    pub id_producto: i64,
    pub nombre: String,
    pub cantidad: i64,
    pub precio: f64,
}

pub struct LineaResumen {
    pub id_estudiante: i64,
    pub nombres: String,
    pub apellidos: String,
    pub nombre_grado: String,
    pub nombre_producto: String,
    pub cantidad: i64,
}

pub struct ConsumoDetalle {
    pub fecha: NaiveDate,
    pub nombre_producto: String,
    pub cantidad: i64,
    pub total_linea: f64,
}

/// ActualizarConsumo step 1. Returns every row of the cell: legacy data has
/// duplicates because there is no UNIQUE constraint.
pub fn filas_de_celda(
    c: &Connection,
    id_estudiante: i64,
    id_producto: i64,
    fecha: NaiveDate,
) -> rusqlite::Result<Vec<FilaCelda>> {
    let mut stmt = c.prepare_cached(
        "SELECT id_consumo, cantidad, precio_unitario_venta FROM consumos
         WHERE id_estudiante = ?1 AND id_producto = ?2 AND fecha_consumo = ?3
         ORDER BY id_consumo",
    )?;
    stmt.query_map(params![id_estudiante, id_producto, fecha], |r| {
        Ok(FilaCelda {
            id: r.get(0)?,
            cantidad: r.get(1)?,
            precio: r.get(2)?,
        })
    })?
    .collect()
}

/// Inactive products consumed by the student on `fecha`, with the price of
/// the cell's first row (the one kept when the cell is edited).
pub fn historicos(
    c: &Connection,
    id_estudiante: i64,
    fecha: NaiveDate,
) -> rusqlite::Result<Vec<Historico>> {
    let mut stmt = c.prepare_cached(
        "SELECT p.id_producto, p.nombre, SUM(c.cantidad),
                (SELECT c2.precio_unitario_venta FROM consumos c2
                 WHERE c2.id_estudiante = ?1 AND c2.id_producto = p.id_producto
                   AND c2.fecha_consumo = ?2
                 ORDER BY c2.id_consumo LIMIT 1)
         FROM consumos c
         JOIN productos p ON p.id_producto = c.id_producto
         WHERE c.id_estudiante = ?1 AND c.fecha_consumo = ?2 AND p.esta_activo = 0
         GROUP BY p.id_producto
         HAVING SUM(c.cantidad) > 0
         ORDER BY p.nombre",
    )?;
    stmt.query_map(params![id_estudiante, fecha], |r| {
        Ok(Historico {
            id_producto: r.get(0)?,
            nombre: r.get(1)?,
            cantidad: r.get(2)?,
            precio: r.get(3)?,
        })
    })?
    .collect()
}

/// RegistrarConsumo: `total_linea` is a generated column.
pub fn registrar(
    c: &Connection,
    id_estudiante: i64,
    id_producto: i64,
    cantidad: i64,
    precio: f64,
    fecha: NaiveDate,
) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id_estudiante, id_producto, cantidad, precio, fecha],
    )?;
    Ok(())
}

/// Whether anything (any student or teacher) was consumed on `fecha`.
pub fn hay_consumos_en(c: &Connection, fecha: NaiveDate) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT EXISTS(SELECT 1 FROM consumos WHERE fecha_consumo = ?1)",
        params![fecha],
        |fila| fila.get(0),
    )
}

/// ActualizarConsumo step 2c.
pub fn actualizar(
    c: &Connection,
    id_consumo: i64,
    cantidad: i64,
    precio: f64,
) -> rusqlite::Result<()> {
    c.execute(
        "UPDATE consumos SET cantidad = ?1, precio_unitario_venta = ?2 WHERE id_consumo = ?3",
        params![cantidad, precio, id_consumo],
    )?;
    Ok(())
}

/// ActualizarConsumo step 2b.
pub fn eliminar(c: &Connection, id_consumo: i64) -> rusqlite::Result<()> {
    c.execute("DELETE FROM consumos WHERE id_consumo = ?1", [id_consumo])?;
    Ok(())
}

/// Items (sum of quantities) per student on one day, for the sector list badges.
pub fn items_por_estudiante(
    c: &Connection,
    fecha: NaiveDate,
) -> rusqlite::Result<HashMap<i64, i64>> {
    let mut stmt = c.prepare_cached(
        "SELECT id_estudiante, SUM(cantidad) FROM consumos
         WHERE fecha_consumo = ?1
         GROUP BY id_estudiante",
    )?;
    stmt.query_map([fecha], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// Quantity per product of one student on one day (prefills the editor).
pub fn cantidades_de_estudiante(
    c: &Connection,
    id_estudiante: i64,
    fecha: NaiveDate,
) -> rusqlite::Result<HashMap<i64, i64>> {
    let mut stmt = c.prepare_cached(
        "SELECT id_producto, SUM(cantidad) FROM consumos
         WHERE id_estudiante = ?1 AND fecha_consumo = ?2
         GROUP BY id_producto",
    )?;
    stmt.query_map(params![id_estudiante, fecha], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?
    .collect()
}

/// ObtenerResumenDiario.
pub fn resumen_diario(
    c: &Connection,
    sector: Sector,
    fecha: NaiveDate,
) -> rusqlite::Result<Vec<LineaResumen>> {
    let sql = format!(
        "SELECT e.id_estudiante, e.nombres, e.apellidos,
                CASE WHEN e.tipo = 'profesor' THEN 'Profesor'
                     ELSE COALESCE(g.anio_grado || ' ' || g.nivel_grado, 'Sin grado') END AS nombre_grado,
                p.nombre AS nombre_producto,
                c.cantidad
         FROM consumos c
         JOIN estudiantes e ON c.id_estudiante = e.id_estudiante
         LEFT JOIN grados g ON e.id_grado = g.id_grado
         JOIN productos p   ON c.id_producto = p.id_producto
         WHERE c.fecha_consumo = ?1
           AND {}
         ORDER BY e.apellidos, e.nombres, p.nombre",
        sector.condicion_sql()
    );
    let mut stmt = c.prepare_cached(&sql)?;
    stmt.query_map([fecha], |r| {
        Ok(LineaResumen {
            id_estudiante: r.get(0)?,
            nombres: r.get(1)?,
            apellidos: r.get(2)?,
            nombre_grado: r.get(3)?,
            nombre_producto: r.get(4)?,
            cantidad: r.get(5)?,
        })
    })?
    .collect()
}

/// Consumption of one student between two dates (inclusive), with product names.
pub fn de_estudiante_entre(
    c: &Connection,
    id_estudiante: i64,
    inicio: NaiveDate,
    fin: NaiveDate,
) -> rusqlite::Result<Vec<ConsumoDetalle>> {
    let mut stmt = c.prepare_cached(
        "SELECT c.fecha_consumo, p.nombre, c.cantidad, c.total_linea
         FROM consumos c
         JOIN productos p ON p.id_producto = c.id_producto
         WHERE c.id_estudiante = ?1 AND c.fecha_consumo BETWEEN ?2 AND ?3
         ORDER BY c.fecha_consumo, p.nombre",
    )?;
    stmt.query_map(params![id_estudiante, inicio, fin], |r| {
        Ok(ConsumoDetalle {
            fecha: r.get(0)?,
            nombre_producto: r.get(1)?,
            cantidad: r.get(2)?,
            total_linea: r.get(3)?,
        })
    })?
    .collect()
}

/// ObtenerDeudaAnterior, consumption part.
pub fn total_antes_de(
    c: &Connection,
    id_estudiante: i64,
    fecha: NaiveDate,
) -> rusqlite::Result<f64> {
    c.query_row(
        "SELECT COALESCE(SUM(total_linea), 0) FROM consumos
         WHERE id_estudiante = ?1 AND fecha_consumo < ?2",
        params![id_estudiante, fecha],
        |r| r.get(0),
    )
}
