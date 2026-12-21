//! Push notifications: keys, subscriptions, delivery and the daily reminder.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use tokio::net::TcpListener;
use web_push_native::{decrypt, p256};

use super::{
    Push, Suscripcion, endpoint_permitido, generar_clave,
    programador::{proxima_hora, siguiente_envio},
    recordatorio_de_hoy,
};
use crate::test_support::{estado, valor};

fn clave() -> String {
    generar_clave()
}

fn push() -> Push {
    Push::nueva(&clave(), "mailto:soporte@example.com").expect("valid key")
}

/// What a fake push service received.
#[derive(Clone, Default)]
struct Recibido {
    mensajes: Arc<Mutex<Vec<(HeaderMap, Bytes)>>>,
}

/// A push service on localhost answering `status` to every message.
async fn servicio_push(status: StatusCode) -> (String, Recibido) {
    let recibido = Recibido::default();
    let app = Router::new()
        .route(
            "/{*ruta}",
            post(
                move |State(r): State<Recibido>, headers: HeaderMap, cuerpo: Bytes| async move {
                    r.mensajes.lock().unwrap().push((headers, cuerpo));
                    status
                },
            ),
        )
        .with_state(recibido.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let direccion = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{direccion}"), recibido)
}

/// A browser subscription: the keys the browser keeps and what it sends us.
struct Navegador {
    secreta: p256::SecretKey,
    auth: [u8; 16],
}

impl Navegador {
    fn nuevo() -> Self {
        let clave = generar_clave();
        let bytes = URL_SAFE_NO_PAD.decode(clave).unwrap();
        Self {
            secreta: p256::SecretKey::from_slice(&bytes).unwrap(),
            auth: *b"0123456789abcdef",
        }
    }

    fn suscripcion(&self, endpoint: &str) -> Suscripcion {
        use web_push_native::p256::elliptic_curve::sec1::ToSec1Point as _;
        Suscripcion {
            endpoint: endpoint.to_owned(),
            p256dh: URL_SAFE_NO_PAD.encode(self.secreta.public_key().to_sec1_point(false)),
            auth: URL_SAFE_NO_PAD.encode(self.auth),
        }
    }

    fn leer(&self, cuerpo: &Bytes) -> serde_json::Value {
        let claro = decrypt(cuerpo.to_vec(), &self.secreta, &self.auth).expect("decrypts");
        serde_json::from_slice(&claro).expect("json payload")
    }
}

async fn guardar(estado: &crate::state::AppState, id_usuario: i64, s: Suscripcion) {
    estado
        .db
        .call(move |c| super::repository::guardar(c, id_usuario, &s))
        .await
        .unwrap();
}

// --- keys -------------------------------------------------------------------

#[test]
fn una_clave_generada_se_puede_cargar_y_da_su_clave_publica() {
    let push = Push::nueva(&clave(), "mailto:soporte@example.com").unwrap();
    let publica = URL_SAFE_NO_PAD.decode(push.clave_publica()).unwrap();
    assert_eq!(publica.len(), 65, "uncompressed P-256 point");
    assert_eq!(publica[0], 4);
}

#[test]
fn una_clave_o_un_contacto_invalidos_se_rechazan() {
    assert!(Push::nueva("no-es-una-clave", "mailto:a@b.c").is_err());
    assert!(Push::nueva(&clave(), "soporte@example.com").is_err());
    assert!(Push::nueva(&clave(), "https://kiosco.example.com").is_ok());
}

// --- endpoint validation ----------------------------------------------------

#[test]
fn solo_se_aceptan_endpoints_https_de_servicios_push_conocidos() {
    for valido in [
        "https://fcm.googleapis.com/fcm/send/abc",
        "https://jmt17.google.com/fcm/send/abc",
        "https://updates.push.services.mozilla.com/wpush/v2/abc",
        "https://web.push.apple.com/abc",
        "https://wns2-par02p.notify.windows.com/w/?token=abc",
    ] {
        assert!(endpoint_permitido(valido), "{valido}");
    }
    for invalido in [
        "http://fcm.googleapis.com/fcm/send/abc",
        "https://127.0.0.1/abc",
        "https://localhost/abc",
        "https://fcm.googleapis.com.evil.example/abc",
        "https://evilfcm.googleapis.com@attacker.example/abc",
        "https://attacker.example/fcm.googleapis.com",
        "javascript:alert(1)",
        "",
    ] {
        assert!(!endpoint_permitido(invalido), "{invalido}");
    }
}

// --- delivery ---------------------------------------------------------------

#[tokio::test]
async fn el_recordatorio_llega_cifrado_firmado_y_lleva_al_registro() {
    let estado = estado().await;
    let (base, recibido) = servicio_push(StatusCode::CREATED).await;
    let navegador = Navegador::nuevo();
    guardar(&estado, 1, navegador.suscripcion(&format!("{base}/a"))).await;

    let resultado = push()
        .enviar_a_todos(&estado.db, &recordatorio_de_hoy())
        .await
        .unwrap();
    assert_eq!(
        (resultado.entregados, resultado.borrados, resultado.fallidos),
        (1, 0, 0)
    );

    let mensajes = recibido.mensajes.lock().unwrap();
    let (headers, cuerpo) = &mensajes[0];
    assert_eq!(headers["content-encoding"], "aes128gcm");
    assert!(
        headers["authorization"]
            .to_str()
            .unwrap()
            .starts_with("vapid t=")
    );
    let aviso = navegador.leer(cuerpo);
    assert_eq!(aviso["url"], "/registro");
    assert_eq!(aviso["title"], "Kiosco del Valle");
    assert_eq!(
        aviso["body"],
        "Aún no hay consumos registrados hoy. Registra lo que consumieron los estudiantes."
    );
}

#[tokio::test]
async fn una_suscripcion_que_ya_no_existe_se_borra() {
    let estado = estado().await;
    let (vencido, _) = servicio_push(StatusCode::GONE).await;
    let (no_existe, _) = servicio_push(StatusCode::NOT_FOUND).await;
    let (vigente, recibido) = servicio_push(StatusCode::CREATED).await;
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion(&format!("{vencido}/a")),
    )
    .await;
    guardar(
        &estado,
        2,
        Navegador::nuevo().suscripcion(&format!("{no_existe}/b")),
    )
    .await;
    guardar(
        &estado,
        2,
        Navegador::nuevo().suscripcion(&format!("{vigente}/c")),
    )
    .await;

    let resultado = push()
        .enviar_a_todos(&estado.db, &recordatorio_de_hoy())
        .await
        .unwrap();
    assert_eq!(
        (resultado.entregados, resultado.borrados, resultado.fallidos),
        (1, 2, 0)
    );
    assert_eq!(recibido.mensajes.lock().unwrap().len(), 1);
    assert_eq!(
        valor::<i64>(&estado, "SELECT COUNT(*) FROM suscripciones_push").await,
        1
    );
}

#[tokio::test]
async fn un_error_del_servicio_no_borra_la_suscripcion() {
    let estado = estado().await;
    let (caido, _) = servicio_push(StatusCode::INTERNAL_SERVER_ERROR).await;
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion(&format!("{caido}/a")),
    )
    .await;
    // Nothing listens here: the connection is refused.
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion("http://127.0.0.1:9/b"),
    )
    .await;

    let resultado = push()
        .enviar_a_todos(&estado.db, &recordatorio_de_hoy())
        .await
        .unwrap();
    assert_eq!(
        (resultado.entregados, resultado.borrados, resultado.fallidos),
        (0, 0, 2)
    );
    assert_eq!(
        valor::<i64>(&estado, "SELECT COUNT(*) FROM suscripciones_push").await,
        2
    );
}

// --- schedule ---------------------------------------------------------------

fn momento(dia: u32, hora: u32, minuto: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, dia)
        .unwrap()
        .and_time(NaiveTime::from_hms_opt(hora, minuto, 0).unwrap())
}

#[test]
fn el_proximo_aviso_es_hoy_a_las_seis_si_aun_no_pasaron() {
    assert_eq!(proxima_hora(momento(21, 9, 30)), momento(21, 18, 0));
    assert_eq!(proxima_hora(momento(21, 17, 59)), momento(21, 18, 0));
}

#[test]
fn pasadas_las_seis_el_proximo_aviso_es_manana() {
    // A restart after 18:00 does not send again that day.
    assert_eq!(proxima_hora(momento(21, 18, 0)), momento(22, 18, 0));
    assert_eq!(proxima_hora(momento(21, 23, 10)), momento(22, 18, 0));
}

// --- daily reminder -----------------------------------------------------------

const LUNES: (i32, u32, u32) = (2026, 12, 21);
const DOMINGO: (i32, u32, u32) = (2026, 12, 27);

fn dia((a, m, d): (i32, u32, u32)) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, d).unwrap()
}

#[tokio::test]
async fn de_lunes_a_sabado_sin_consumos_se_avisa_a_todos() {
    let estado = estado().await;
    let (base, recibido) = servicio_push(StatusCode::CREATED).await;
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion(&format!("{base}/editor")),
    )
    .await;
    guardar(
        &estado,
        2,
        Navegador::nuevo().suscripcion(&format!("{base}/cajero")),
    )
    .await;

    let resultado = super::programador::recordar(&estado.db, &push(), dia(LUNES))
        .await
        .unwrap();
    assert_eq!(resultado.map(|r| r.entregados), Some(2));
    assert_eq!(recibido.mensajes.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn con_consumos_registrados_hoy_no_se_avisa() {
    let estado = estado().await;
    let (base, recibido) = servicio_push(StatusCode::CREATED).await;
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion(&format!("{base}/a")),
    )
    .await;
    estado
        .db
        .call(|c| {
            c.execute(
                "INSERT INTO consumos (id_estudiante, id_producto, cantidad, precio_unitario_venta, fecha_consumo)
                 VALUES (1, 1, 1, 1.5, '2026-12-21')",
                [],
            )
        })
        .await
        .unwrap();

    let resultado = super::programador::recordar(&estado.db, &push(), dia(LUNES))
        .await
        .unwrap();
    assert!(resultado.is_none());
    assert!(recibido.mensajes.lock().unwrap().is_empty());
}

#[tokio::test]
async fn el_domingo_no_se_avisa() {
    let estado = estado().await;
    let (base, recibido) = servicio_push(StatusCode::CREATED).await;
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion(&format!("{base}/a")),
    )
    .await;

    let resultado = super::programador::recordar(&estado.db, &push(), dia(DOMINGO))
        .await
        .unwrap();
    assert!(resultado.is_none());
    assert!(recibido.mensajes.lock().unwrap().is_empty());
}

// --- hardening ----------------------------------------------------------------

#[tokio::test]
async fn una_redireccion_del_servicio_push_no_se_sigue() {
    let estado = estado().await;
    let (destino, recibido_destino) = servicio_push(StatusCode::CREATED).await;
    let app = Router::new().route(
        "/{*ruta}",
        post(move || {
            let destino = destino.clone();
            async move {
                (
                    StatusCode::TEMPORARY_REDIRECT,
                    [("location", format!("{destino}/otro"))],
                )
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let redirige = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    guardar(
        &estado,
        1,
        Navegador::nuevo().suscripcion(&format!("{redirige}/a")),
    )
    .await;

    let resultado = push()
        .enviar_a_todos(&estado.db, &recordatorio_de_hoy())
        .await
        .unwrap();
    assert_eq!((resultado.entregados, resultado.fallidos), (0, 1));
    assert!(recibido_destino.mensajes.lock().unwrap().is_empty());
}

#[tokio::test]
async fn un_error_de_red_no_muestra_la_url_secreta_del_dispositivo() {
    let err = reqwest::Client::new()
        .post("http://127.0.0.1:9/token-secreto-del-dispositivo")
        .send()
        .await
        .expect_err("nothing listens on port 9");
    assert!(
        err.to_string().contains("token-secreto"),
        "precondition: {err}"
    );
    let texto = super::sin_direccion(err);
    assert!(!texto.contains("token-secreto"), "{texto}");
}

#[test]
fn si_ya_se_aviso_hoy_el_siguiente_es_manana_aunque_el_reloj_retroceda() {
    // Sent at 18:00 on the 21st; the clock steps back to 17:59:58.
    let ultimo = Some(dia(LUNES));
    assert_eq!(
        siguiente_envio(momento(21, 17, 59), ultimo),
        momento(22, 18, 0)
    );
    assert_eq!(
        siguiente_envio(momento(21, 17, 59), None),
        momento(21, 18, 0)
    );
    assert_eq!(
        siguiente_envio(momento(22, 9, 0), ultimo),
        momento(22, 18, 0)
    );
}
