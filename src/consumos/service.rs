use std::collections::HashMap;

use chrono::{Datelike, NaiveDate, Weekday};
use tokio_rusqlite::rusqlite::{self, Connection, TransactionBehavior};

use super::repository;
use crate::forms::CANTIDAD_MAXIMA;
use crate::{estudiantes, productos};

/// Whether the home pages remind to record today's consumption: Monday to
/// Saturday (school days) while nothing was recorded for `hoy` yet.
pub fn recordar_registro(hoy: NaiveDate, hay_consumos: bool) -> bool {
    hoy.weekday() != Weekday::Sun && !hay_consumos
}

/// Saves what one student consumed on one day, in a single transaction.
///
/// `cantidades` holds (product id, quantity). Only products whose quantity
/// changed are written, so untouched products keep the price they were sold
/// at. An inactive product is only written when it was already consumed that
/// day and its quantity goes down (keeping its sale price); otherwise it, like
/// an unknown product, is skipped. Returns `None` when the
/// student does not exist or is inactive (nothing is written).
///
/// `originales` holds the quantities the editor showed when it was opened.
/// A product found there is saved as a difference (`current + new − shown`,
/// kept within 0..=999), so two cashiers editing the same student at once do
/// not overwrite each other. A product missing from it is saved as given.
pub fn guardar_dia(
    c: &mut Connection,
    id_estudiante: i64,
    fecha: NaiveDate,
    cantidades: &[(i64, i64)],
    originales: &HashMap<i64, i64>,
) -> rusqlite::Result<Option<usize>> {
    // IMMEDIATE takes the write lock up front, so another process writing the
    // same file cannot invalidate this read-then-write sequence midway.
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;

    match estudiantes::repository::por_id(&tx, id_estudiante)? {
        Some(estudiante) if estudiante.esta_activo => {}
        _ => return Ok(None),
    }
    let precios: HashMap<i64, f64> = productos::repository::activos(&tx)?
        .into_iter()
        .map(|p| (p.id, p.precio_unitario))
        .collect();

    let mut cambios = 0;
    for &(id_producto, nueva) in cantidades {
        let filas = repository::filas_de_celda(&tx, id_estudiante, id_producto, fecha)?;
        let actual: i64 = filas.iter().map(|f| f.cantidad).sum();
        let cantidad = match originales.get(&id_producto) {
            Some(&original) if nueva == original => continue,
            Some(&original) => (actual + nueva - original).clamp(0, CANTIDAD_MAXIMA),
            None => nueva,
        };
        let precio = match precios.get(&id_producto) {
            Some(&precio) => precio,
            // Inactive (or unknown) product: it cannot be sold again, but what
            // was already sold can be lowered or removed at its sale price.
            None => match filas.first() {
                Some(primera) if cantidad < actual => primera.precio,
                _ => continue,
            },
        };
        if actualizar_celda(&tx, id_estudiante, id_producto, fecha, cantidad, precio)? {
            cambios += 1;
        }
    }

    tx.commit()?;
    Ok(Some(cambios))
}

/// `ActualizarConsumo`, now transactional. Returns whether the cell changed.
///
/// If legacy duplicate rows exist for the cell, they are merged into the first
/// row when the cell is edited.
fn actualizar_celda(
    tx: &Connection,
    id_estudiante: i64,
    id_producto: i64,
    fecha: NaiveDate,
    cantidad: i64,
    precio: f64,
) -> rusqlite::Result<bool> {
    let filas = repository::filas_de_celda(tx, id_estudiante, id_producto, fecha)?;
    let actual: i64 = filas.iter().map(|f| f.cantidad).sum();
    if actual == cantidad {
        return Ok(false);
    }

    match filas.split_first() {
        None => repository::registrar(tx, id_estudiante, id_producto, cantidad, precio, fecha)?,
        Some((primera, duplicadas)) => {
            for fila in duplicadas {
                repository::eliminar(tx, fila.id)?;
            }
            if cantidad <= 0 {
                repository::eliminar(tx, primera.id)?;
            } else {
                repository::actualizar(tx, primera.id, cantidad, precio)?;
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use tokio_rusqlite::rusqlite::{Connection, params};

    use std::collections::HashMap;

    use rstest::rstest;

    use super::{guardar_dia, recordar_registro};
    use crate::test_support::{conexion, conexion_heredada};

    fn dia() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, 27).unwrap()
    }

    /// (cantidad, precio_unitario_venta, total_linea) of a cell, in insertion order.
    fn celda(c: &Connection, estudiante: i64, producto: i64) -> Vec<(i64, f64, f64)> {
        let mut stmt = c
            .prepare(
                "SELECT cantidad, precio_unitario_venta, total_linea FROM consumos
                 WHERE id_estudiante = ?1 AND id_producto = ?2 AND fecha_consumo = '2026-10-27'
                 ORDER BY id_consumo",
            )
            .unwrap();
        stmt.query_map([estudiante, producto], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
    }

    fn vender(c: &Connection, estudiante: i64, producto: i64, cantidad: i64, precio: f64) {
        c.execute(
            "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo)
             VALUES (?1, ?2, ?3, ?4, '2026-10-27')",
            params![estudiante, producto, cantidad, precio],
        )
        .unwrap();
    }

    #[test]
    fn registra_una_celda_nueva_con_el_precio_vigente() {
        let mut c = conexion();
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(1, 2)], &HashMap::new()).unwrap(),
            Some(1)
        );
        assert_eq!(celda(&c, 1, 1), vec![(2, 1.5, 3.0)]);
    }

    #[test]
    fn una_celda_sin_cambios_conserva_su_precio_de_venta() {
        let mut c = conexion();
        vender(&c, 1, 1, 2, 1.0);
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(1, 2)], &HashMap::new()).unwrap(),
            Some(0)
        );
        assert_eq!(celda(&c, 1, 1), vec![(2, 1.0, 2.0)]);
    }

    #[test]
    fn cambiar_la_cantidad_usa_el_precio_vigente() {
        let mut c = conexion();
        vender(&c, 1, 1, 2, 1.0);
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(1, 3)], &HashMap::new()).unwrap(),
            Some(1)
        );
        assert_eq!(celda(&c, 1, 1), vec![(3, 1.5, 4.5)]);
    }

    #[test]
    fn cantidad_cero_elimina_la_celda() {
        let mut c = conexion();
        vender(&c, 1, 1, 2, 1.5);
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(1, 0)], &HashMap::new()).unwrap(),
            Some(1)
        );
        assert!(celda(&c, 1, 1).is_empty());
    }

    #[test]
    fn duplicados_heredados_se_respetan_si_no_cambian_y_se_fusionan_al_editar() {
        // A database from before migration 001 may still have duplicates.
        // Startup now applies 001, but the service still copes with them;
        // 002 adds the column the student query reads.
        let mut c = conexion_heredada();
        c.execute_batch(include_str!("../../migrations/002_profesores.sql"))
            .unwrap();
        vender(&c, 1, 1, 1, 1.0);
        vender(&c, 1, 1, 1, 1.0);
        // The editor shows the sum (2): saving it untouched writes nothing.
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(1, 2)], &HashMap::new()).unwrap(),
            Some(0)
        );
        assert_eq!(celda(&c, 1, 1).len(), 2);
        // Editing merges both rows into one.
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(1, 5)], &HashMap::new()).unwrap(),
            Some(1)
        );
        assert_eq!(celda(&c, 1, 1), vec![(5, 1.5, 7.5)]);
    }

    #[test]
    fn con_el_indice_unique_guardar_varias_veces_mantiene_una_fila_por_celda() {
        let mut c = conexion();
        for cantidad in [1, 3, 2] {
            guardar_dia(&mut c, 1, dia(), &[(1, cantidad)], &HashMap::new()).unwrap();
        }
        assert_eq!(celda(&c, 1, 1), vec![(2, 1.5, 3.0)]);
    }

    #[test]
    fn la_base_rechaza_un_duplicado_insertado_por_fuera_de_la_app() {
        let c = conexion();
        vender(&c, 1, 1, 1, 1.5);
        let duplicado = c.execute(
            "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo)
             VALUES (1, 1, 1, 1.5, '2026-10-27')",
            [],
        );
        assert!(duplicado.is_err());
    }

    #[test]
    fn un_estudiante_inactivo_o_inexistente_no_escribe_nada() {
        let mut c = conexion();
        assert_eq!(
            guardar_dia(&mut c, 3, dia(), &[(1, 2)], &HashMap::new()).unwrap(),
            None
        );
        assert_eq!(
            guardar_dia(&mut c, 99, dia(), &[(1, 2)], &HashMap::new()).unwrap(),
            None
        );
        let filas: i64 = c
            .query_row("SELECT COUNT(*) FROM consumos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(filas, 0);
    }

    #[test]
    fn productos_inactivos_o_desconocidos_se_ignoran() {
        let mut c = conexion();
        let cambios = guardar_dia(
            &mut c,
            1,
            dia(),
            &[(3, 2), (99, 1), (2, 1)],
            &HashMap::new(),
        )
        .unwrap();
        assert_eq!(cambios, Some(1));
        assert!(celda(&c, 1, 3).is_empty());
        assert_eq!(celda(&c, 1, 2), vec![(1, 5.0, 5.0)]);
    }

    // Product 3 («Antiguo», S/ 2.00) is inactive; it was sold at S/ 1.75.

    #[test]
    fn un_producto_inactivo_ya_vendido_se_puede_reducir_con_su_precio_de_venta() {
        let mut c = conexion();
        vender(&c, 1, 3, 3, 1.75);
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(3, 1)], &HashMap::new()).unwrap(),
            Some(1)
        );
        assert_eq!(celda(&c, 1, 3), vec![(1, 1.75, 1.75)]);
    }

    #[test]
    fn un_producto_inactivo_ya_vendido_se_puede_eliminar() {
        let mut c = conexion();
        vender(&c, 1, 3, 3, 1.75);
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(3, 0)], &HashMap::new()).unwrap(),
            Some(1)
        );
        assert!(celda(&c, 1, 3).is_empty());
    }

    #[test]
    fn un_producto_inactivo_ya_vendido_no_se_puede_aumentar() {
        let mut c = conexion();
        vender(&c, 1, 3, 3, 1.75);
        assert_eq!(
            guardar_dia(&mut c, 1, dia(), &[(3, 5)], &HashMap::new()).unwrap(),
            Some(0)
        );
        assert_eq!(celda(&c, 1, 3), vec![(3, 1.75, 5.25)]);
    }

    #[rstest]
    #[case::lunes(21)]
    #[case::martes(22)]
    #[case::miercoles(23)]
    #[case::jueves(24)]
    #[case::viernes(25)]
    #[case::sabado(26)]
    fn de_lunes_a_sabado_sin_consumos_se_recuerda_registrar(#[case] dia: u32) {
        let hoy = NaiveDate::from_ymd_opt(2026, 12, dia).unwrap();
        assert!(recordar_registro(hoy, false), "{hoy}");
        assert!(!recordar_registro(hoy, true), "{hoy} with consumption");
    }

    #[test]
    fn el_domingo_nunca_se_recuerda_registrar() {
        let domingo = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        assert!(!recordar_registro(domingo, false));
        assert!(!recordar_registro(domingo, true));
    }
}
