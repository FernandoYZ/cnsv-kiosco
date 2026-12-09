//! Duplicate names in the catalogs (decision 2026-11-29).

use super::*;

async fn cuenta(estado: &AppState, sql: &'static str) -> i64 {
    valor::<i64>(estado, sql).await
}

#[tokio::test]
async fn un_estudiante_con_el_mismo_nombre_y_grado_se_rechaza() {
    let estado = estado().await;
    let s = editor(&estado);
    // Fixture: «Alva, Ana» in grade 3.
    let cuerpo = "nombres=+ana+&apellidos=ALVA++&id_grado=3".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/estudiantes", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    assert_eq!(cuenta(&estado, "SELECT COUNT(*) FROM estudiantes").await, 3);
}

#[tokio::test]
async fn el_mismo_nombre_en_otro_grado_se_acepta() {
    let estado = estado().await;
    let s = editor(&estado);
    let cuerpo = "nombres=Ana&apellidos=Alva&id_grado=7".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/estudiantes", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
    assert_eq!(cuenta(&estado, "SELECT COUNT(*) FROM estudiantes").await, 4);
}

#[tokio::test]
async fn editar_un_estudiante_con_el_nombre_de_otro_del_mismo_grado_se_rechaza() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    // Luis (grade 7) renamed and moved to grade 3 as «Alva, Ana».
    let cuerpo = "nombres=Ana&apellidos=Alva&id_grado=3".to_owned();
    let respuesta = enviar(&app, post(&s, "/estudiantes/2", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    // Saving a student with its own name is not a duplicate.
    let propio = "nombres=Ana&apellidos=Alva&id_grado=3".to_owned();
    let respuesta = enviar(&app, post(&s, "/estudiantes/1", propio)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn un_producto_con_el_nombre_de_otro_activo_se_rechaza() {
    let estado = estado().await;
    let s = editor(&estado);
    let cuerpo = "nombre=++gelatina+&precio_unitario=2.00".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/productos", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    assert_eq!(cuenta(&estado, "SELECT COUNT(*) FROM productos").await, 3);
}

#[tokio::test]
async fn un_producto_con_el_nombre_de_uno_inactivo_se_acepta() {
    let estado = estado().await;
    let s = editor(&estado);
    let cuerpo = "nombre=Antiguo&precio_unitario=2.50".to_owned();
    let respuesta = enviar(&router(estado.clone()), post(&s, "/productos", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn editar_un_producto_con_el_nombre_de_otro_activo_se_rechaza() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let cuerpo = "nombre=Gelatina&precio_unitario=5.00".to_owned();
    let respuesta = enviar(&app, post(&s, "/productos/2", cuerpo)).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    let propio = "nombre=Gelatina&precio_unitario=1.80".to_owned();
    let respuesta = enviar(&app, post(&s, "/productos/1", propio)).await;
    assert_eq!(respuesta.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn reactivar_un_producto_con_el_nombre_de_otro_activo_se_rechaza() {
    let estado = estado().await;
    let s = editor(&estado);
    let app = router(estado.clone());
    let nuevo = "nombre=antiguo&precio_unitario=2.50".to_owned();
    assert_eq!(
        enviar(&app, post(&s, "/productos", nuevo)).await.status(),
        StatusCode::SEE_OTHER
    );
    let respuesta = enviar(&app, post(&s, "/productos/3/estado", "activo=1".to_owned())).await;
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        cuenta(
            &estado,
            "SELECT COUNT(*) FROM productos WHERE esta_activo = 1"
        )
        .await,
        3
    );
}
