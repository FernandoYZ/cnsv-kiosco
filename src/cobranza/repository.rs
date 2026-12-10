use chrono::NaiveDate;
use tokio_rusqlite::rusqlite::{self, Connection};

use crate::estudiantes::{
    Estudiante, Grupo,
    repository::{ANCHO, COLUMNAS, DESDE, condicion_grupo, mapear},
};

pub struct Saldo {
    pub estudiante: Estudiante,
    /// All consumption minus all payments.
    pub saldo: f64,
    pub ultimo_pago: Option<NaiveDate>,
}

/// Current balance of every student and teacher, active or not (`None` → all
/// groups), highest debt first. A deactivated student who still owes stays
/// listed for collection (decision 2026-11-29).
pub fn saldos(c: &Connection, grupo: Option<Grupo>) -> rusqlite::Result<Vec<Saldo>> {
    let sql = format!(
        "SELECT {COLUMNAS},
                COALESCE((SELECT SUM(c.total_linea) FROM consumos c
                          WHERE c.id_estudiante = e.id_estudiante), 0)
              - COALESCE((SELECT SUM(p.monto) FROM pagos p
                          WHERE p.id_estudiante = e.id_estudiante), 0) AS saldo,
                (SELECT MAX(p.fecha_pago) FROM pagos p
                 WHERE p.id_estudiante = e.id_estudiante) AS ultimo_pago
         {DESDE}
         WHERE {}
         ORDER BY saldo DESC, e.apellidos, e.nombres",
        grupo.map_or_else(|| "1 = 1".to_owned(), condicion_grupo)
    );
    let mut stmt = c.prepare_cached(&sql)?;
    stmt.query_map([], |r| {
        Ok(Saldo {
            estudiante: mapear(r)?,
            saldo: r.get(ANCHO)?,
            ultimo_pago: r.get(ANCHO + 1)?,
        })
    })?
    .collect()
}

#[cfg(test)]
mod tests {
    use super::saldos;
    use crate::estudiantes::Grupo;
    use crate::test_support::conexion;

    #[test]
    fn el_saldo_es_todo_lo_consumido_menos_todo_lo_pagado_y_ordena_por_deuda() {
        let c = conexion();
        c.execute_batch(
            "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES
               (1, 2, 2, 5.0, '2026-10-20'),
               (2, 1, 1, 1.5, '2026-10-21');
             INSERT INTO pagos (id_estudiante, monto, fecha_pago) VALUES
               (1, 4.0, '2026-10-19'),
               (1, 1.0, '2026-10-26');",
        )
        .unwrap();

        let todos = saldos(&c, None).unwrap();
        let resumen: Vec<(i64, f64)> = todos.iter().map(|s| (s.estudiante.id, s.saldo)).collect();
        // Ana 10.00 - 5.00 = 5.00, Luis 1.50; Rosa (inactive) owes nothing.
        assert_eq!(resumen, vec![(1, 5.0), (2, 1.5), (3, 0.0)]);
        assert_eq!(
            todos[0].ultimo_pago.map(|f| f.to_string()),
            Some("2026-10-26".into())
        );
        assert_eq!(todos[1].ultimo_pago, None);
        assert!(!todos[2].estudiante.esta_activo);

        let grado7 = saldos(&c, Some(Grupo::Grado(7))).unwrap();
        assert_eq!(grado7.len(), 1);
        assert_eq!(grado7[0].estudiante.id, 2);
    }
}
