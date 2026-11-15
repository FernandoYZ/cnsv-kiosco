//! Consumption registration.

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
