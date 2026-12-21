//! Collections (cobranza) and day close (cierre).

use super::*;

#[tokio::test]
async fn cobranza_y_cierre_muestran_saldos_y_ventas() {
    let estado = estado().await;
    estado
        .db
        .call(|c| {
            c.execute_batch(
                "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo)
                   VALUES (1, 2, 2, 5.0, '2026-10-27');
                 INSERT INTO pagos (id_estudiante, monto, fecha_pago) VALUES (1, 4.0, '2026-10-27');",
            )
        })
        .await
        .unwrap();
    let s = editor(&estado);
    let app = router(estado);

    let cobranza = texto(enviar(&app, get(&s, "/cobranza")).await).await;
    assert!(cobranza.contains("Alva, Ana"));
    assert!(cobranza.contains("S/ 6.00"), "10.00 consumed - 4.00 paid");
    assert!(cobranza.contains("tiene un saldo pendiente de S/ 6.00"));
    assert!(
        !cobranza.contains("Bravo, Luis"),
        "students without debt are not listed"
    );

    let cierre = texto(enviar(&app, get(&s, "/cierre?fecha=2026-10-27")).await).await;
    assert!(cierre.contains("S/ 10.00"), "sold");
    assert!(cierre.contains("S/ 4.00"), "collected");
}

/// Decision 2026-11-29: a deactivated student who still owes stays in
/// Cobranza, marked «Dado de baja», and the debt counts in the total.
#[tokio::test]
async fn un_estudiante_dado_de_baja_con_deuda_sigue_en_cobranza_marcado() {
    let estado = estado().await;
    valor::<i64>(
        &estado,
        "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES (3, 2, 1, 5.0, '2026-10-20'), (1, 1, 2, 1.5, '2026-10-20') RETURNING 1",
    )
    .await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/cobranza")).await).await;
    let tarjeta = &html[html.find("Baja, Rosa").expect("inactive debtor listed")..];
    let tarjeta = &tarjeta[..tarjeta.find("</article>").unwrap()];
    assert!(tarjeta.contains("Dado de baja"), "marked");
    assert!(tarjeta.contains("5.00"), "with its debt");
    assert!(html.contains("8.00"), "total por cobrar = 5.00 + 3.00");
}

#[tokio::test]
async fn un_estudiante_dado_de_baja_sin_deuda_no_aparece_en_cobranza_ni_cuenta_al_dia() {
    let estado = estado().await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/cobranza")).await).await;
    assert!(!html.contains("Baja, Rosa"));
    assert!(!html.contains("Dado de baja"));
    assert!(
        html.contains("2 al día"),
        "only Ana and Luis (active) are up to date"
    );
}

async fn con_deuda_de_una_baja() -> AppState {
    let estado = estado().await;
    valor::<i64>(
        &estado,
        "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES (3, 2, 1, 5.0, '2026-10-20'), (1, 1, 2, 1.5, '2026-10-20') RETURNING 1",
    )
    .await;
    estado
}

#[tokio::test]
async fn solo_activos_oculta_a_los_dados_de_baja_y_no_los_suma_al_total() {
    let estado = con_deuda_de_una_baja().await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/cobranza?activos=1")).await).await;
    assert!(!html.contains("Baja, Rosa"));
    assert!(!html.contains("Dado de baja"));
    assert!(html.contains("S/ 3.00"), "total only counts active debtors");
    assert!(!html.contains("8.00"));
    assert!(html.contains("1 con deuda"));
}

#[tokio::test]
async fn solo_activos_combina_con_el_grado_en_los_enlaces() {
    let estado = con_deuda_de_una_baja().await;
    let s = editor(&estado);
    let app = router(estado);
    let activo = texto(enviar(&app, get(&s, "/cobranza?activos=1&grado=3")).await).await;
    assert!(
        activo.contains(r#"href="/cobranza?grado=3&amp;activos=1""#),
        "pill keeps activos"
    );
    assert!(
        activo.contains(r#"href="/cobranza?grado=3""#),
        "switch keeps grado and turns itself off"
    );
    assert!(activo.contains(r#"aria-checked="true""#));
    let inactivo = texto(enviar(&app, get(&s, "/cobranza?grado=3")).await).await;
    assert!(inactivo.contains(r#"role="switch""#) && inactivo.contains(r#"aria-checked="false""#));
    assert!(
        inactivo.contains(r#"href="/cobranza?grado=3&amp;activos=1""#),
        "switch keeps grado and turns itself on"
    );
}

#[tokio::test]
async fn el_filtro_de_grado_activo_en_cobranza_se_marca_como_pagina_actual() {
    let estado = con_deuda_de_una_baja().await;
    let s = editor(&estado);
    let app = router(estado);
    let html = texto(enviar(&app, get(&s, "/cobranza?grado=3")).await).await;
    let actuales: Vec<&str> = html
        .match_indices(r#"aria-current="page""#)
        .map(|(i, _)| &html[..i])
        .collect();
    assert_eq!(actuales.len(), 1, "only the active filter is current");
    let pill = &actuales[0][actuales[0].rfind("<a ").unwrap()..];
    assert!(pill.contains(r#"href="/cobranza?grado=3""#), "{pill}");

    let todos = texto(enviar(&app, get(&s, "/cobranza")).await).await;
    let inicio = todos
        .find(r#"aria-current="page""#)
        .expect("\"Todos\" is current");
    let pill = &todos[todos[..inicio].rfind("<a ").unwrap()..];
    assert!(
        pill.starts_with(r#"<a href="/cobranza""#),
        "{}",
        &pill[..80]
    );
}
