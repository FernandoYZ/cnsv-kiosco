//! Push notification subscriptions (any logged-in user) and the Registro card.

use super::*;
use crate::push::{Push, generar_clave};

const ENDPOINT: &str = "https://fcm.googleapis.com/fcm/send/dispositivo-1";
/// A valid uncompressed P-256 point and a 16-byte secret, base64url.
const P256DH: &str =
    "BLn9b-VR0ca83knDNZ32dCHGyjJp-1riX9ZTN40MqV8K_LpQmLqxC_DoHvqvFXO_nGdAB4W9dogZb_sM-uV4JbY";
const AUTH: &str = "_ordMnz7uTCmrpBTeUV4Bw";

async fn con_push() -> AppState {
    let mut estado = estado().await;
    estado.push = Some(Push::nueva(&generar_clave(), "mailto:soporte@example.com").unwrap());
    estado
}

fn json(cookies: &str, uri: &str, cuerpo: String) -> Request<Body> {
    Request::post(uri)
        .header(header::COOKIE, cookies)
        .header(csrf::CABECERA, CSRF)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo))
        .unwrap()
}

fn suscripcion(endpoint: &str, p256dh: &str, auth: &str) -> String {
    format!(r#"{{"endpoint":"{endpoint}","keys":{{"p256dh":"{p256dh}","auth":"{auth}"}}}}"#)
}

async fn filas(estado: &AppState) -> i64 {
    valor::<i64>(estado, "SELECT COUNT(*) FROM suscripciones_push").await
}

#[tokio::test]
async fn el_cajero_activa_las_notificaciones_y_queda_guardado_su_dispositivo() {
    let estado = con_push().await;
    let cajero = cookies(&estado, false);
    let respuesta = enviar(
        &router(estado.clone()),
        json(
            &cajero,
            "/notificaciones/suscripcion",
            suscripcion(ENDPOINT, P256DH, AUTH),
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::NO_CONTENT);
    assert_eq!(filas(&estado).await, 1);
    assert_eq!(
        valor::<i64>(&estado, "SELECT id_usuario FROM suscripciones_push").await,
        2
    );
}

#[tokio::test]
async fn suscribir_otra_vez_el_mismo_dispositivo_no_lo_duplica_y_pasa_al_ultimo_usuario() {
    let estado = con_push().await;
    let app = router(estado.clone());
    let cuerpo = suscripcion(ENDPOINT, P256DH, AUTH);
    enviar(
        &app,
        json(
            &editor(&estado),
            "/notificaciones/suscripcion",
            cuerpo.clone(),
        ),
    )
    .await;
    let respuesta = enviar(
        &app,
        json(
            &cookies(&estado, false),
            "/notificaciones/suscripcion",
            cuerpo,
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::NO_CONTENT);
    assert_eq!(filas(&estado).await, 1);
    assert_eq!(
        valor::<i64>(&estado, "SELECT id_usuario FROM suscripciones_push").await,
        2
    );
}

#[tokio::test]
async fn una_suscripcion_a_un_servidor_desconocido_o_con_claves_invalidas_se_rechaza() {
    let estado = con_push().await;
    let app = router(estado.clone());
    for cuerpo in [
        suscripcion("https://127.0.0.1:8080/x", P256DH, AUTH),
        suscripcion("http://fcm.googleapis.com/fcm/send/x", P256DH, AUTH),
        suscripcion(ENDPOINT, "no-es-una-clave", AUTH),
        suscripcion(ENDPOINT, P256DH, "corta"),
        r#"{"endpoint":"https://fcm.googleapis.com/x"}"#.to_owned(),
        "esto no es json".to_owned(),
    ] {
        let respuesta = enviar(
            &app,
            json(
                &editor(&estado),
                "/notificaciones/suscripcion",
                cuerpo.clone(),
            ),
        )
        .await;
        assert!(
            respuesta.status().is_client_error(),
            "{cuerpo}: {}",
            respuesta.status()
        );
    }
    assert_eq!(filas(&estado).await, 0);
}

#[tokio::test]
async fn sin_sesion_no_se_puede_suscribir() {
    let estado = con_push().await;
    let respuesta = enviar(
        &router(estado.clone()),
        json(
            &anonimo(),
            "/notificaciones/suscripcion",
            suscripcion(ENDPOINT, P256DH, AUTH),
        ),
    )
    .await;
    assert!(!respuesta.status().is_success());
    assert_eq!(filas(&estado).await, 0);
}

#[tokio::test]
async fn sin_el_token_csrf_no_se_puede_suscribir() {
    let estado = con_push().await;
    let peticion = Request::post("/notificaciones/suscripcion")
        .header(header::COOKIE, editor(&estado))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(suscripcion(ENDPOINT, P256DH, AUTH)))
        .unwrap();
    let respuesta = enviar(&router(estado.clone()), peticion).await;
    assert_eq!(respuesta.status(), StatusCode::FORBIDDEN);
    assert_eq!(filas(&estado).await, 0);
}

#[tokio::test]
async fn desactivar_borra_solo_ese_dispositivo() {
    let estado = con_push().await;
    let app = router(estado.clone());
    let otro = "https://fcm.googleapis.com/fcm/send/dispositivo-2";
    enviar(
        &app,
        json(
            &editor(&estado),
            "/notificaciones/suscripcion",
            suscripcion(ENDPOINT, P256DH, AUTH),
        ),
    )
    .await;
    enviar(
        &app,
        json(
            &editor(&estado),
            "/notificaciones/suscripcion",
            suscripcion(otro, P256DH, AUTH),
        ),
    )
    .await;

    let respuesta = enviar(
        &app,
        json(
            &editor(&estado),
            "/notificaciones/baja",
            format!(r#"{{"endpoint":"{ENDPOINT}"}}"#),
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::NO_CONTENT);
    assert_eq!(filas(&estado).await, 1);
    assert_eq!(
        valor::<String>(&estado, "SELECT endpoint FROM suscripciones_push").await,
        otro
    );
}

#[tokio::test]
async fn sin_clave_configurada_no_se_aceptan_suscripciones() {
    let estado = estado().await;
    let respuesta = enviar(
        &router(estado.clone()),
        json(
            &editor(&estado),
            "/notificaciones/suscripcion",
            suscripcion(ENDPOINT, P256DH, AUTH),
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::NOT_FOUND);
    assert_eq!(filas(&estado).await, 0);
}

#[tokio::test]
async fn el_registro_ofrece_activar_el_recordatorio_con_la_clave_publica() {
    let estado = con_push().await;
    let clave = estado.push.as_ref().unwrap().clave_publica().to_owned();
    let html = texto(
        enviar(
            &router(estado.clone()),
            get(&cookies(&estado, false), "/registro"),
        )
        .await,
    )
    .await;
    let tarjeta = &html[html.find("data-notificaciones").expect("card")..];
    assert!(tarjeta.contains(&format!(r#"data-clave="{clave}""#)));
    assert!(tarjeta.contains("Recordatorio de las 6 p. m."));
    // Hidden until app.js knows the browser supports it and it is not on yet.
    assert!(html[..html.find("data-notificaciones").unwrap()].ends_with("hidden "));
}

#[tokio::test]
async fn sin_clave_configurada_el_registro_no_ofrece_notificaciones() {
    let estado = estado().await;
    let html = texto(
        enviar(
            &router(estado.clone()),
            get(&cookies(&estado, false), "/registro"),
        )
        .await,
    )
    .await;
    assert!(!html.contains("data-notificaciones"));
}

#[tokio::test]
async fn nadie_puede_dar_de_baja_el_dispositivo_de_otro_usuario() {
    let estado = con_push().await;
    let app = router(estado.clone());
    enviar(
        &app,
        json(
            &editor(&estado),
            "/notificaciones/suscripcion",
            suscripcion(ENDPOINT, P256DH, AUTH),
        ),
    )
    .await;

    let respuesta = enviar(
        &app,
        json(
            &cookies(&estado, false),
            "/notificaciones/baja",
            format!(r#"{{"endpoint":"{ENDPOINT}"}}"#),
        ),
    )
    .await;
    assert_eq!(respuesta.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        filas(&estado).await,
        1,
        "the editor's device stays subscribed"
    );
}
