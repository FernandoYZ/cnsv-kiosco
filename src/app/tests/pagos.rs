//! Payments and receipts: no duplicate payments, CSRF, navigation back.

use super::*;

#[tokio::test]
async fn reenviar_el_mismo_formulario_de_pago_registra_un_solo_pago() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let html = texto(enviar(&app, get(&s, "/pagos/1?fecha=2026-10-26&grado=3")).await).await;
    let token = extraer(&html, r#"name="token" value=""#).to_owned();
    let cuerpo = format!("monto=5.00&fecha_pago=2026-10-26&grado=3&token={token}");

    let primero = enviar(&app, post(&s, "/pagos/1", cuerpo.clone())).await;
    assert_eq!(primero.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        cabecera(&primero, header::LOCATION),
        "/pagos/1?fecha=2026-10-26&grado=3&ok=pago"
    );

    let segundo = enviar(&app, post(&s, "/pagos/1", cuerpo)).await;
    assert_eq!(
        cabecera(&segundo, header::LOCATION),
        "/pagos/1?fecha=2026-10-26&grado=3&ok=pago-duplicado"
    );
    assert_eq!(valor::<i64>(&estado, "SELECT COUNT(*) FROM pagos").await, 1);
    assert_eq!(valor::<f64>(&estado, "SELECT monto FROM pagos").await, 5.0);
}

#[tokio::test]
async fn un_pago_sin_token_se_rechaza_sin_escribir() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let respuesta = enviar(
        &app,
        post(&s, "/pagos/1", "monto=5&fecha_pago=2026-10-26".to_owned()),
    )
    .await;
    assert!(respuesta.status().is_client_error());
    assert_eq!(valor::<i64>(&estado, "SELECT COUNT(*) FROM pagos").await, 0);
}

#[tokio::test]
async fn el_comprobante_abierto_desde_cobranza_vuelve_a_cobranza() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado);
    let html = texto(
        enviar(
            &app,
            get(&s, "/comprobante/1?fecha=2026-10-26&grado=3&desde=cobranza"),
        )
        .await,
    )
    .await;
    assert!(html.contains(r#"href="/cobranza""#));
}

/// Student 1 pays S/ 2.00 in the week of Monday 2026-10-12 without consuming
/// anything: that week ends S/ 2.00 in their favor, and the next week starts
/// with it as previous balance.
async fn con_saldo_a_favor() -> AppState {
    let estado = estado().await;
    valor::<i64>(
        &estado,
        "INSERT INTO pagos (id_estudiante, monto, fecha_pago) VALUES (1, 2.00, '2026-10-14') RETURNING id_pago",
    )
    .await;
    estado
}

#[tokio::test]
async fn el_comprobante_muestra_saldo_a_favor_en_vez_de_un_total_negativo() {
    let estado = con_saldo_a_favor().await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/comprobante/1?fecha=2026-10-12&grado=3"),
        )
        .await,
    )
    .await;
    assert!(html.contains("Saldo a favor:"));
    assert!(!html.contains("Total a pagar:"));
    assert!(!html.contains("S/ -2.00"));
}

#[tokio::test]
async fn el_comprobante_muestra_el_saldo_a_favor_anterior_como_descuento() {
    let estado = con_saldo_a_favor().await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/comprobante/1?fecha=2026-10-19&grado=3"),
        )
        .await,
    )
    .await;
    assert!(html.contains("Saldo a favor anterior:"));
    assert!(!html.contains("Deuda anterior:"));
    assert!(html.contains("- S/ 2.00"));
    assert!(!html.contains("S/ -2.00"));
}

#[tokio::test]
async fn la_pagina_de_pagos_muestra_el_saldo_a_favor_sin_signo_negativo() {
    let estado = con_saldo_a_favor().await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/pagos/1?fecha=2026-10-19&grado=3"),
        )
        .await,
    )
    .await;
    assert!(html.contains("a favor"));
    assert!(html.contains("Saldo a favor anterior"));
    assert!(!html.contains("S/ -2.00"));
}

/// A token the server did not issue (forged, or issued before a restart)
/// must not register a payment: an old form resubmitted later would pay twice.
#[tokio::test]
async fn un_token_que_el_servidor_no_emitio_no_registra_el_pago() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let respuesta = enviar(
        &app,
        post(
            &s,
            "/pagos/1",
            "monto=5.00&fecha_pago=2026-10-26&grado=3&token=19a2b3c4d5e6f-0".to_owned(),
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        cabecera(&respuesta, header::LOCATION),
        "/pagos/1?fecha=2026-10-26&grado=3&ok=pago-vencido"
    );
    assert_eq!(valor::<i64>(&estado, "SELECT COUNT(*) FROM pagos").await, 0);
}

/// Two simultaneous submissions of the same form (a double tap that reaches
/// the server at once) register a single payment.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn dos_envios_simultaneos_del_mismo_formulario_registran_un_solo_pago() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let html = texto(enviar(&app, get(&s, "/pagos/1?fecha=2026-10-26&grado=3")).await).await;
    let token = extraer(&html, r#"name="token" value=""#).to_owned();
    let cuerpo = format!("monto=5.00&fecha_pago=2026-10-26&grado=3&token={token}");

    let (a, b) = tokio::join!(
        enviar(&app, post(&s, "/pagos/1", cuerpo.clone())),
        enviar(&app, post(&s, "/pagos/1", cuerpo)),
    );
    let mut destinos = [
        cabecera(&a, header::LOCATION).to_owned(),
        cabecera(&b, header::LOCATION).to_owned(),
    ];
    destinos.sort();
    assert_eq!(
        destinos,
        [
            "/pagos/1?fecha=2026-10-26&grado=3&ok=pago",
            "/pagos/1?fecha=2026-10-26&grado=3&ok=pago-duplicado",
        ]
    );
    assert_eq!(valor::<i64>(&estado, "SELECT COUNT(*) FROM pagos").await, 1);
}

/// Decision 2026-11-29: payments only up to today.
#[tokio::test]
async fn un_abono_con_fecha_futura_se_rechaza_y_el_de_hoy_se_acepta() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let hoy = crate::fechas::hoy();
    for (fecha, esperado) in [
        (hoy.succ_opt().unwrap(), StatusCode::BAD_REQUEST),
        (hoy, StatusCode::SEE_OTHER),
    ] {
        let token = estado.envios_pago.nuevo_token();
        let cuerpo = format!("monto=2.00&fecha_pago={fecha}&token={token}");
        let respuesta = enviar(&app, post(&s, "/pagos/1", cuerpo)).await;
        assert_eq!(respuesta.status(), esperado, "{fecha}");
    }
    assert_eq!(valor::<i64>(&estado, "SELECT COUNT(*) FROM pagos").await, 1);
}

// --- Comprobante: flechas para cambiar de semana ---

use crate::fechas;

async fn html_comprobante(ruta: &str) -> String {
    let estado = estado().await;
    let s = editor(&estado);
    texto(enviar(&router(estado), get(&s, ruta)).await).await
}

#[tokio::test]
async fn el_comprobante_enlaza_la_semana_anterior_y_la_siguiente_conservando_el_grado() {
    let html = html_comprobante("/comprobante/1?fecha=2026-10-21&grado=3").await;
    assert!(html.contains(
        r#"href="/comprobante/1?fecha=2026-10-12&amp;grado=3" aria-label="Semana anterior""#
    ));
    assert!(html.contains(
        r#"href="/comprobante/1?fecha=2026-10-26&amp;grado=3" aria-label="Semana siguiente""#
    ));
}

#[tokio::test]
async fn las_flechas_del_comprobante_abierto_desde_cobranza_siguen_volviendo_a_cobranza() {
    let html = html_comprobante("/comprobante/1?fecha=2026-10-19&grado=3&desde=cobranza").await;
    assert!(
        html.contains(r#"href="/comprobante/1?fecha=2026-10-12&amp;grado=3&amp;desde=cobranza""#)
    );
    assert!(
        html.contains(r#"href="/comprobante/1?fecha=2026-10-26&amp;grado=3&amp;desde=cobranza""#)
    );
}

#[tokio::test]
async fn el_comprobante_de_la_semana_actual_no_avanza_a_una_semana_futura() {
    let lunes = fechas::lunes_de(fechas::hoy());
    let html = html_comprobante(&format!("/comprobante/1?fecha={lunes}&grado=3")).await;
    let siguiente = fechas::sumar_dias(lunes, 7);
    assert!(!html.contains(&format!("fecha={siguiente}")));
    assert!(html.contains(r#"aria-label="Semana anterior""#));
}

#[tokio::test]
async fn las_flechas_quedan_fuera_de_la_imagen_del_comprobante() {
    let html = html_comprobante("/comprobante/1?fecha=2026-10-19&grado=3").await;
    let imagen = html.find(r#"id="comprobante""#).unwrap();
    assert!(html.find(r#"aria-label="Semana anterior""#).unwrap() < imagen);
}

#[tokio::test]
async fn el_comprobante_enlaza_a_registrar_el_pago_de_esa_semana() {
    let estado = estado().await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/comprobante/1?fecha=2026-10-26&grado=3"),
        )
        .await,
    )
    .await;
    assert!(html.contains(r#"href="/pagos/1?fecha=2026-10-26&amp;grado=3""#));
    assert!(html.contains("Registrar pago"));
}

#[tokio::test]
async fn el_comprobante_no_usa_emojis_en_los_botones() {
    let estado = estado().await;
    let s = editor(&estado);
    let html =
        texto(enviar(&router(estado), get(&s, "/comprobante/1?fecha=2026-10-26")).await).await;
    for emoji in ["📤", "📋", "←"] {
        assert!(!html.contains(emoji), "{emoji} must be an icon");
    }
}
