//! Consumption registration.

use chrono::NaiveDate;

use super::*;

#[tokio::test]
async fn guardar_un_consumo_vuelve_a_la_lista_del_sector() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let respuesta = enviar(
        &app,
        post(
            &s,
            "/consumos/1",
            "fecha=2026-10-27&sector=menor&cantidad_1=2&cantidad_2=0".to_owned(),
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        cabecera(&respuesta, header::LOCATION),
        "/registro/menor?fecha=2026-10-27&ok=consumo"
    );
    assert_eq!(
        valor::<f64>(&estado, "SELECT SUM(total_linea) FROM consumos").await,
        3.0
    );
}

#[tokio::test]
async fn guardar_sin_sector_ni_grado_vuelve_a_la_lista_del_sector_del_estudiante() {
    // A cashier cannot open Inicio: without sector/grado the editor must not send them there.
    let estado = estado().await;
    let kiosco = cookies(&estado, false);
    let app = router(estado);
    for (estudiante, destino) in [
        (1, "/registro/menor?fecha=2026-10-27&ok=consumo"),
        (2, "/registro/mayor?fecha=2026-10-27&ok=consumo"),
    ] {
        let uri = format!("/consumos/{estudiante}");
        let cuerpo = "fecha=2026-10-27&cantidad_1=1".to_owned();
        let respuesta = enviar(&app, post(&kiosco, &uri, cuerpo)).await;
        assert_eq!(cabecera(&respuesta, header::LOCATION), destino, "{uri}");
    }
}

#[tokio::test]
async fn guardar_desde_la_tabla_semanal_vuelve_a_la_tabla() {
    let estado = estado().await;
    let s = editor(&estado);
    let cuerpo = "fecha=2026-10-27&grado=3&cantidad_1=1".to_owned();
    let respuesta = enviar(&router(estado), post(&s, "/consumos/1", cuerpo)).await;
    assert_eq!(
        cabecera(&respuesta, header::LOCATION),
        "/?fecha=2026-10-27&grado=3&ok=consumo"
    );
}

#[tokio::test]
async fn cancelar_en_el_editor_sin_sector_vuelve_a_la_lista_del_sector_del_estudiante() {
    let estado = estado().await;
    let kiosco = cookies(&estado, false);
    let html = texto(
        enviar(
            &router(estado),
            get(&kiosco, "/consumos/1?fecha=2026-10-27"),
        )
        .await,
    )
    .await;
    assert!(
        html.contains(r#"href="/registro/menor?fecha=2026-10-27""#),
        "cancel link"
    );
}

/// A consumption of a product deactivated later still counts in the debt, so
/// the editor lists it to be corrected: lowered or removed, never raised.
#[tokio::test]
async fn el_editor_muestra_lo_consumido_de_un_producto_inactivo_para_corregirlo() {
    let estado = estado().await;
    valor::<i64>(
        &estado,
        "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES (1, 3, 2, 1.75, '2026-10-27') RETURNING 1",
    )
    .await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/consumos/1?fecha=2026-10-27&grado=3"),
        )
        .await,
    )
    .await;
    let fila = html
        .split_once("Antiguo")
        .expect("inactive product listed")
        .1;
    let fila = &fila[..fila.find("</div></div>").unwrap_or(fila.len())];
    assert!(html.contains(r#"name="cantidad_3" value="2""#));
    assert!(fila.contains("1.75"), "shown at its sale price");
    assert!(fila.contains(r#"max="2""#), "cannot be raised");
    assert!(!html.contains("Agregar Antiguo"));
}

async fn cantidad_de(estado: &AppState, id_producto: i64) -> i64 {
    let consulta = match id_producto {
        1 => "SELECT COALESCE(SUM(cantidad), 0) FROM consumos WHERE id_producto = 1",
        2 => "SELECT COALESCE(SUM(cantidad), 0) FROM consumos WHERE id_producto = 2",
        3 => "SELECT COALESCE(SUM(cantidad), 0) FROM consumos WHERE id_producto = 3",
        _ => unreachable!("fixture has products 1 to 3"),
    };
    valor::<i64>(estado, consulta).await
}

/// `cuerpo` plus a fresh one-time token, as the editor renders it.
fn con_token(estado: &AppState, cuerpo: &str) -> String {
    format!("{cuerpo}&token={}", estado.envios_consumo.nuevo_token())
}

/// Two cashiers open the same student while Gelatina is at 1. A raises it to
/// 2 and saves; B, whose screen still shows 1, only adds a Broaster.
#[tokio::test]
async fn dos_editores_a_la_vez_no_pierden_la_venta_del_otro() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let abrir = "fecha=2026-10-27&grado=3&original_1=0&cantidad_1=1&original_2=0&cantidad_2=0";
    enviar(&app, post(&s, "/consumos/1", con_token(&estado, abrir))).await;

    let a = "fecha=2026-10-27&grado=3&original_1=1&cantidad_1=2&original_2=0&cantidad_2=0";
    let b = "fecha=2026-10-27&grado=3&original_1=1&cantidad_1=1&original_2=0&cantidad_2=1";
    for cuerpo in [a, b] {
        let respuesta = enviar(&app, post(&s, "/consumos/1", con_token(&estado, cuerpo))).await;
        assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
    }

    assert_eq!(cantidad_de(&estado, 1).await, 2, "A's Gelatina kept");
    assert_eq!(cantidad_de(&estado, 2).await, 1, "B's Broaster added");
}

#[tokio::test]
async fn dos_editores_que_suman_a_la_vez_acumulan_ambas_ventas() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = "fecha=2026-10-27&grado=3&original_1=0&cantidad_1=1";
    for _ in 0..2 {
        enviar(&app, post(&s, "/consumos/1", con_token(&estado, cuerpo))).await;
    }
    assert_eq!(cantidad_de(&estado, 1).await, 2);
}

#[tokio::test]
async fn dos_editores_que_quitan_lo_mismo_no_dejan_cantidades_negativas() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let vender = "fecha=2026-10-27&cantidad_1=1".to_owned();
    enviar(&app, post(&s, "/consumos/1", vender)).await;
    let quitar = "fecha=2026-10-27&grado=3&original_1=1&cantidad_1=0";
    for _ in 0..2 {
        enviar(&app, post(&s, "/consumos/1", con_token(&estado, quitar))).await;
    }
    assert_eq!(
        valor::<i64>(&estado, "SELECT COUNT(*) FROM consumos").await,
        0,
        "the cell is removed, never negative"
    );
}

#[tokio::test]
async fn sumar_por_diferencia_no_supera_la_cantidad_maxima() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = "fecha=2026-10-27&grado=3&original_1=0&cantidad_1=999";
    for _ in 0..2 {
        enviar(&app, post(&s, "/consumos/1", con_token(&estado, cuerpo))).await;
    }
    assert_eq!(cantidad_de(&estado, 1).await, 999);
}

#[tokio::test]
async fn sin_cantidad_original_se_guarda_la_cantidad_tal_cual() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    for cuerpo in [
        "fecha=2026-10-27&cantidad_1=3",
        "fecha=2026-10-27&cantidad_1=1",
    ] {
        enviar(&app, post(&s, "/consumos/1", con_token(&estado, cuerpo))).await;
    }
    assert_eq!(cantidad_de(&estado, 1).await, 1);
}

/// Saving by difference is not idempotent, so without a token (a direct POST)
/// the quantities are saved as given, which is safe to repeat.
#[tokio::test]
async fn sin_token_se_guarda_la_cantidad_tal_cual_aunque_traiga_la_original() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = "fecha=2026-10-27&grado=3&original_1=0&cantidad_1=1";
    for _ in 0..2 {
        let respuesta = enviar(&app, post(&s, "/consumos/1", cuerpo.to_owned())).await;
        assert_eq!(
            cabecera(&respuesta, header::LOCATION),
            "/?fecha=2026-10-27&grado=3&ok=consumo"
        );
    }
    assert_eq!(cantidad_de(&estado, 1).await, 1);
}

/// The network fails after the server saved: app.js submits the same form again.
#[tokio::test]
async fn reenviar_el_mismo_formulario_no_suma_dos_veces() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = con_token(
        &estado,
        "fecha=2026-10-27&grado=3&original_1=0&cantidad_1=1",
    );
    let primera = enviar(&app, post(&s, "/consumos/1", cuerpo.clone())).await;
    assert_eq!(
        cabecera(&primera, header::LOCATION),
        "/?fecha=2026-10-27&grado=3&ok=consumo"
    );
    let segunda = enviar(&app, post(&s, "/consumos/1", cuerpo)).await;
    assert_eq!(
        cabecera(&segunda, header::LOCATION),
        "/?fecha=2026-10-27&grado=3&ok=consumo-duplicado"
    );
    assert_eq!(cantidad_de(&estado, 1).await, 1);
}

#[tokio::test]
async fn un_token_invalido_no_guarda_nada_y_avisa() {
    let estado = estado().await;
    let s = editor(&estado);
    let otro_proceso = crate::pagos::envios::EnviosRecientes::default().nuevo_token();
    for token in ["inventado", otro_proceso.as_str()] {
        let cuerpo = format!("fecha=2026-10-27&grado=3&original_1=0&cantidad_1=1&token={token}");
        let respuesta = enviar(&router(estado.clone()), post(&s, "/consumos/1", cuerpo)).await;
        assert_eq!(
            cabecera(&respuesta, header::LOCATION),
            "/?fecha=2026-10-27&grado=3&ok=consumo-vencido",
            "{token}"
        );
    }
    assert_eq!(
        valor::<i64>(&estado, "SELECT COUNT(*) FROM consumos").await,
        0
    );
}

#[tokio::test]
async fn un_guardado_que_falla_libera_el_token_para_reintentar() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = con_token(
        &estado,
        "fecha=2026-10-27&grado=3&original_1=0&cantidad_1=1",
    );
    // Student 3 is inactive: nothing is saved.
    let fallo = enviar(&app, post(&s, "/consumos/3", cuerpo.clone())).await;
    assert_eq!(fallo.status(), StatusCode::NOT_FOUND);
    let reintento = enviar(&app, post(&s, "/consumos/1", cuerpo)).await;
    assert_eq!(
        cabecera(&reintento, header::LOCATION),
        "/?fecha=2026-10-27&grado=3&ok=consumo"
    );
    assert_eq!(cantidad_de(&estado, 1).await, 1);
}

#[tokio::test]
async fn el_editor_emite_un_token_nuevo_cada_vez_que_se_abre() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado);
    let mut tokens = Vec::new();
    for _ in 0..2 {
        let html = texto(enviar(&app, get(&s, "/consumos/1?fecha=2026-10-27&grado=3")).await).await;
        let token = html
            .split_once(r#"type="hidden" name="token" value=""#)
            .expect("token field")
            .1
            .split('"')
            .next()
            .unwrap()
            .to_owned();
        tokens.push(token);
    }
    assert!(!tokens[0].is_empty());
    assert_ne!(tokens[0], tokens[1]);
}

#[tokio::test]
async fn una_cantidad_original_invalida_se_rechaza() {
    let estado = estado().await;
    let s = editor(&estado);
    let cuerpo = "fecha=2026-10-27&original_1=-1&cantidad_1=1".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/consumos/1", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        valor::<i64>(&estado, "SELECT COUNT(*) FROM consumos").await,
        0
    );
}

#[tokio::test]
async fn el_editor_envia_la_cantidad_que_mostro_al_abrirse() {
    let estado = estado().await;
    valor::<i64>(
        &estado,
        "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES (1, 1, 2, 1.5, '2026-10-27'), (1, 3, 2, 1.75, '2026-10-27') RETURNING 1",
    )
    .await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/consumos/1?fecha=2026-10-27&grado=3"),
        )
        .await,
    )
    .await;
    assert!(
        html.contains(r#"type="hidden" name="original_1" value="2""#),
        "active product"
    );
    assert!(
        html.contains(r#"type="hidden" name="original_2" value="0""#),
        "not consumed yet"
    );
    assert!(
        html.contains(r#"type="hidden" name="original_3" value="2""#),
        "inactive product"
    );
}

#[tokio::test]
async fn un_producto_inactivo_se_reduce_por_diferencia_pero_no_se_aumenta() {
    let estado = estado().await;
    valor::<i64>(
        &estado,
        "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES (1, 3, 3, 1.75, '2026-10-27') RETURNING 1",
    )
    .await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = "fecha=2026-10-27&grado=3&original_3=3&cantidad_3=2";
    enviar(&app, post(&s, "/consumos/1", cuerpo.to_owned())).await;
    assert_eq!(cantidad_de(&estado, 3).await, 2);
    let subir = "fecha=2026-10-27&grado=3&original_3=2&cantidad_3=3";
    enviar(&app, post(&s, "/consumos/1", subir.to_owned())).await;
    assert_eq!(cantidad_de(&estado, 3).await, 2, "never raised");
    assert_eq!(
        valor::<f64>(
            &estado,
            "SELECT precio_unitario_venta FROM consumos WHERE id_producto = 3"
        )
        .await,
        1.75
    );
}

#[tokio::test]
async fn un_producto_inactivo_sin_consumo_no_aparece_en_el_editor() {
    let estado = estado().await;
    let s = editor(&estado);
    let html = texto(
        enviar(
            &router(estado),
            get(&s, "/consumos/1?fecha=2026-10-27&grado=3"),
        )
        .await,
    )
    .await;
    assert!(html.contains("Gelatina"));
    assert!(!html.contains("Antiguo"));
}

/// Decision 2026-11-29: consumption only up to today.
#[tokio::test]
async fn un_consumo_con_fecha_futura_se_rechaza_y_el_de_hoy_se_acepta() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let hoy = crate::fechas::hoy();
    for (fecha, esperado) in [
        (hoy.succ_opt().unwrap(), StatusCode::BAD_REQUEST),
        (hoy, StatusCode::SEE_OTHER),
    ] {
        let cuerpo = con_token(&estado, &format!("fecha={fecha}&original_1=0&cantidad_1=1"));
        let respuesta = enviar(&app, post(&s, "/consumos/1", cuerpo)).await;
        assert_eq!(respuesta.status(), esperado, "{fecha}");
    }
    assert_eq!(cantidad_de(&estado, 1).await, 1);
}

/// Monday to Saturday, while today has no consumption yet, the home pages
/// remind to record it. Sundays are not school days.
const LUNES: fn() -> NaiveDate = || NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
const SABADO: fn() -> NaiveDate = || NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
const DOMINGO: fn() -> NaiveDate = || NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();

async fn estado_el(hoy: fn() -> NaiveDate) -> AppState {
    let mut estado = estado().await;
    estado.hoy = hoy;
    estado
}

/// The reminder's markup, from its marker to the end of its `<aside>`.
fn recordatorio(html: &str) -> Option<&str> {
    let desde = &html[html.find("data-recordatorio-registro")?..];
    Some(&desde[..desde.find("</aside>").expect("end of reminder")])
}

#[tokio::test]
async fn sin_consumos_de_hoy_inicio_recuerda_registrarlos_con_enlace_al_registro() {
    for hoy in [LUNES, SABADO] {
        let estado = estado_el(hoy).await;
        let s = editor(&estado);
        let html = texto(enviar(&router(estado), get(&s, "/")).await).await;
        let aviso = recordatorio(&html).unwrap_or_else(|| panic!("reminder on {}", hoy()));
        assert!(
            aviso.contains("Aún no hay consumos registrados hoy"),
            "{aviso}"
        );
        assert!(aviso.contains(r#"href="/registro""#), "{aviso}");
    }
}

#[tokio::test]
async fn sin_consumos_de_hoy_el_registro_lo_recuerda_a_la_cajera_sin_enlace_a_si_mismo() {
    let estado = estado_el(LUNES).await;
    let cajera = cookies(&estado, false);
    let html = texto(enviar(&router(estado), get(&cajera, "/registro")).await).await;
    let aviso = recordatorio(&html).expect("reminder on /registro");
    assert!(
        aviso.contains("Aún no hay consumos registrados hoy"),
        "{aviso}"
    );
    assert!(!aviso.contains("href="), "{aviso}");
}

#[tokio::test]
async fn el_domingo_no_hay_recordatorio() {
    let estado = estado_el(DOMINGO).await;
    let s = editor(&estado);
    let cajera = cookies(&estado, false);
    let app = router(estado);
    for (sesion, ruta) in [(&s, "/"), (&cajera, "/registro")] {
        let html = texto(enviar(&app, get(sesion, ruta)).await).await;
        assert_eq!(recordatorio(&html), None, "{ruta}");
    }
}

#[tokio::test]
async fn con_un_consumo_de_hoy_no_hay_recordatorio() {
    let estado = estado_el(LUNES).await;
    estado
        .db
        .call(|c| crate::consumos::repository::registrar(c, 1, 1, 1, 1.5, LUNES()))
        .await
        .unwrap();
    let s = editor(&estado);
    let cajera = cookies(&estado, false);
    let app = router(estado);
    for (sesion, ruta) in [(&s, "/"), (&cajera, "/registro")] {
        let html = texto(enviar(&app, get(sesion, ruta)).await).await;
        assert_eq!(recordatorio(&html), None, "{ruta}");
    }
}

#[tokio::test]
async fn un_consumo_de_otro_dia_no_apaga_el_recordatorio() {
    let estado = estado_el(LUNES).await;
    let ayer = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
    estado
        .db
        .call(move |c| crate::consumos::repository::registrar(c, 1, 1, 1, 1.5, ayer))
        .await
        .unwrap();
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/")).await).await;
    assert!(recordatorio(&html).is_some());
}
