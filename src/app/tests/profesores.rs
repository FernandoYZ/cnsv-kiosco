//! Teachers buy on credit like students (feature 2026-12-10).

use super::*;

/// Fixture teacher: «Paz, Eva», id 4.
async fn con_profesor() -> AppState {
    let estado = estado().await;
    estado
        .db
        .call(|c| {
            c.execute(
                "INSERT INTO estudiantes (id_estudiante, nombres, apellidos, id_grado, tipo) VALUES (4, 'Eva', 'Paz', NULL, 'profesor')",
                [],
            )
        })
        .await
        .unwrap();
    estado
}

async fn tipo_y_grado(estado: &AppState, id: i64) -> (String, Option<i64>) {
    estado
        .db
        .call(move |c| {
            c.query_row(
                "SELECT tipo, id_grado FROM estudiantes WHERE id_estudiante = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .await
        .unwrap()
}

// --- Alta (S3) ---

#[tokio::test]
async fn un_profesor_se_registra_sin_grado() {
    let estado = estado().await;
    let s = editor(&estado);
    let cuerpo = "nombres=Eva&apellidos=Paz&id_grado=profesores".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/estudiantes", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        redirige_a(&respuesta),
        Some("/estudiantes?ok=estudiante-creado")
    );
    assert_eq!(
        tipo_y_grado(&estado, 4).await,
        ("profesor".to_owned(), None)
    );
}

#[tokio::test]
async fn un_profesor_con_el_nombre_de_otro_profesor_se_rechaza() {
    let estado = con_profesor().await;
    let s = editor(&estado);
    let cuerpo = "nombres=+EVA+&apellidos=paz&id_grado=profesores".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/estudiantes", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    assert!(
        texto(respuesta)
            .await
            .contains("Ya existe un profesor con ese nombre.")
    );
    assert_eq!(
        valor::<i64>(&estado, "SELECT COUNT(*) FROM estudiantes").await,
        4
    );
}

#[tokio::test]
async fn un_profesor_con_el_nombre_de_un_estudiante_se_acepta() {
    let estado = estado().await;
    let s = editor(&estado);
    // Fixture student «Alva, Ana» (grade 3).
    let cuerpo = "nombres=Ana&apellidos=Alva&id_grado=profesores".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/estudiantes", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn un_estudiante_se_puede_pasar_a_profesor_y_volver() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = "nombres=Ana&apellidos=Alva&id_grado=profesores".to_owned();
    let respuesta = enviar(&app, post(&s, "/estudiantes/1", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        tipo_y_grado(&estado, 1).await,
        ("profesor".to_owned(), None)
    );

    let cuerpo = "nombres=Ana&apellidos=Alva&id_grado=3".to_owned();
    enviar(&app, post(&s, "/estudiantes/1", cuerpo)).await;
    assert_eq!(
        tipo_y_grado(&estado, 1).await,
        ("estudiante".to_owned(), Some(3))
    );
}

#[tokio::test]
async fn la_lista_filtrada_por_profesores_muestra_solo_profesores() {
    let estado = con_profesor().await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/estudiantes?grado=profesores")).await).await;
    assert!(html.contains("Paz, Eva"));
    assert!(!html.contains("Alva, Ana"));
    assert!(html.contains(r#"<option value="profesores" selected>Profesor</option>"#));
}

#[tokio::test]
async fn un_profesor_se_muestra_como_profesor_y_no_sin_grado() {
    let estado = con_profesor().await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/estudiantes")).await).await;
    assert!(!html.contains("Sin grado"));
    assert!(html.contains(">Profesor</p>"));
}

/// Teacher «Paz, Eva» (id 4) bought 2 × S/ 5.00 on 2026-10-27; student Ana
/// (id 1) bought 1 × S/ 1.50 the same day.
async fn con_consumo_de_profesor() -> AppState {
    let estado = con_profesor().await;
    estado
        .db
        .call(|c| {
            c.execute_batch(
                "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo) VALUES
                   (4, 2, 2, 5.0, '2026-10-27'),
                   (1, 1, 1, 1.5, '2026-10-27');",
            )
        })
        .await
        .unwrap();
    estado
}

// --- Registro (S4) ---

#[tokio::test]
async fn registro_tiene_la_tarjeta_profesores() {
    let estado = estado().await;
    let kiosco = cookies(&estado, false);
    let html = texto(enviar(&router(estado), get(&kiosco, "/registro")).await).await;
    assert!(html.contains(r#"href="/registro/profesores""#));
}

#[tokio::test]
async fn la_lista_de_profesores_muestra_solo_profesores() {
    let estado = con_profesor().await;
    let kiosco = cookies(&estado, false);
    let app = router(estado);
    let html =
        texto(enviar(&app, get(&kiosco, "/registro/profesores?fecha=2026-10-27")).await).await;
    assert!(html.contains("Paz, Eva"));
    assert!(!html.contains("Alva, Ana"));
    assert!(html.contains(r#"href="/consumos/4?fecha=2026-10-27&amp;sector=profesores""#));
}

#[tokio::test]
async fn los_sectores_de_estudiantes_no_muestran_profesores() {
    let estado = con_profesor().await;
    let kiosco = cookies(&estado, false);
    let app = router(estado);
    for sector in ["menor", "mayor"] {
        let uri = format!("/registro/{sector}");
        let html = texto(enviar(&app, get(&kiosco, &uri)).await).await;
        assert!(!html.contains("Paz, Eva"), "{uri}");
    }
}

#[tokio::test]
async fn guardar_el_consumo_de_un_profesor_vuelve_a_la_lista_de_profesores() {
    let estado = con_profesor().await;
    let kiosco = cookies(&estado, false);
    // Opened from Registro (sector in the form) and without sector or grade.
    for cuerpo in [
        "fecha=2026-10-27&sector=profesores&cantidad_1=1",
        "fecha=2026-10-27&cantidad_1=1",
    ] {
        let respuesta = enviar(
            &router(estado.clone()),
            post(&kiosco, "/consumos/4", cuerpo.to_owned()),
        )
        .await;
        assert_eq!(
            cabecera(&respuesta, header::LOCATION),
            "/registro/profesores?fecha=2026-10-27&ok=consumo",
            "{cuerpo}"
        );
    }
    assert_eq!(
        valor::<i64>(
            &estado,
            "SELECT cantidad FROM consumos WHERE id_estudiante = 4"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn el_resumen_del_dia_de_profesores_lista_solo_sus_consumos() {
    let estado = con_consumo_de_profesor().await;
    let kiosco = cookies(&estado, false);
    let app = router(estado);
    let html =
        texto(enviar(&app, get(&kiosco, "/resumen/profesores?fecha=2026-10-27")).await).await;
    assert!(html.contains("Paz"));
    assert!(!html.contains("Alva"));
    assert!(html.contains("1 profesor(es) con consumo"));
    let menor = texto(enviar(&app, get(&kiosco, "/resumen/menor?fecha=2026-10-27")).await).await;
    assert!(!menor.contains("Paz"));
}

// --- Semana, pagos, comprobante, cobranza y cierre (S5) ---

#[tokio::test]
async fn la_semana_tiene_la_pestana_profesores_con_solo_profesores() {
    let estado = con_consumo_de_profesor().await;
    let s = editor(&estado);
    let app = router(estado);
    let html = texto(enviar(&app, get(&s, "/?fecha=2026-10-27&grado=profesores")).await).await;
    assert!(html.contains(r#"href="/?fecha=2026-10-26&amp;grado=profesores" aria-current="page""#));
    assert!(html.contains("Paz, Eva"));
    assert!(!html.contains("Alva, Ana"));
    assert!(html.contains("S/ 10.00"), "the teacher's week total");
    // Links from the teachers tab come back to it.
    assert!(html.contains("/pagos/4?fecha=2026-10-26&amp;grado=profesores"));
    assert!(html.contains("/consumos/4?fecha=2026-10-27&amp;grado=profesores"));

    let grado3 = texto(enviar(&app, get(&s, "/?fecha=2026-10-27&grado=3")).await).await;
    assert!(!grado3.contains("Paz, Eva"));
}

#[tokio::test]
async fn el_comprobante_de_un_profesor_dice_profesor_en_lugar_del_grado() {
    let estado = con_consumo_de_profesor().await;
    let s = editor(&estado);
    let html =
        texto(enviar(&router(estado), get(&s, "/comprobante/4?fecha=2026-10-26")).await).await;
    assert!(html.contains("Tipo:"));
    assert!(html.contains(">Profesor</span>"));
    assert!(!html.contains("Grado:"));
    assert!(html.contains("10.00"));
}

#[tokio::test]
async fn pagar_desde_la_pestana_profesores_vuelve_a_ella() {
    let estado = con_consumo_de_profesor().await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/pagos/4?fecha=2026-10-26")).await).await;
    assert!(html.contains(r#"href="/?fecha=2026-10-26&amp;grado=profesores""#));
}

#[tokio::test]
async fn cobranza_filtra_profesores_y_les_escribe_a_ellos() {
    let estado = con_consumo_de_profesor().await;
    let s = editor(&estado);
    let app = router(estado);
    let html = texto(enviar(&app, get(&s, "/cobranza?grado=profesores")).await).await;
    assert!(html.contains("Paz, Eva"));
    assert!(!html.contains("Alva, Ana"));
    assert!(html.contains(
        "Hola, Eva Paz, le saludamos del Kiosco del Valle. Tiene un saldo pendiente de S/ 10.00."
    ));
    let todos = texto(enviar(&app, get(&s, "/cobranza")).await).await;
    assert!(todos.contains("Paz, Eva") && todos.contains("Alva, Ana"));
    assert!(todos.contains(r#"href="/cobranza?grado=profesores""#));
}

#[tokio::test]
async fn el_cierre_separa_lo_vendido_a_profesores() {
    let estado = con_consumo_de_profesor().await;
    let s = editor(&estado);
    let html = texto(enviar(&router(estado), get(&s, "/cierre?fecha=2026-10-27")).await).await;
    let fila = &html[html.find(">Profesores<").expect("teachers bucket")..];
    assert!(fila[..200].contains("S/ 10.00"), "{}", &fila[..200]);
    let menor = &html[html.find(">Sector Menor<").unwrap()..];
    assert!(menor[..200].contains("S/ 1.50"), "students only");
    assert!(html.contains("S/ 11.50"), "total sold includes both");
}
