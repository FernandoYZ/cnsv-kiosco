//! Web Push notifications: the daily reminder to register consumption.
//!
//! Browsers subscribe from the Registro (`app.js`), the server stores each
//! device (`suscripciones_push`) and, at 18:00 from Monday to Saturday, sends
//! the reminder when nothing was registered that day (`programador`).
//! Messages are encrypted for each browser (RFC 8291) and signed with the
//! server's VAPID key (RFC 8292), so only that browser can read them and the
//! push service knows they come from us.

use std::{sync::Arc, time::Duration};

use axum::http::Uri;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use tokio_rusqlite::Connection;
use web_push_native::{
    Auth, WebPushBuilder,
    jwt_simple::algorithms::ES256KeyPair,
    p256::{self, elliptic_curve::sec1::ToSec1Point as _},
};

pub mod handler;
pub mod programador;
pub mod repository;

/// How long the push service keeps a message for an offline phone: the
/// reminder is useless the next day.
const VIGENCIA: Duration = Duration::from_secs(4 * 60 * 60);
/// Per-message timeout against the push service.
const TIEMPO_MAXIMO: Duration = Duration::from_secs(15);
/// Longest endpoint accepted; real ones are a few hundred characters.
const MAXIMO_ENDPOINT: usize = 1024;

/// Push services browsers use: the server only ever posts to these hosts, so a
/// subscription cannot point it at another machine. `jmt17.google.com` is
/// Google's endpoint for Chromium builds without Google API keys.
const SERVICIOS: [&str; 3] = [
    "fcm.googleapis.com",
    "jmt17.google.com",
    "web.push.apple.com",
];
const SUFIJOS: [&str; 3] = [
    ".push.services.mozilla.com",
    ".notify.windows.com",
    ".push.apple.com",
];

/// A browser's `PushSubscription`: where to post and the keys to encrypt with.
#[derive(Debug, Clone, Deserialize)]
pub struct Suscripcion {
    pub endpoint: String,
    /// Browser public key, base64url (uncompressed P-256 point).
    pub p256dh: String,
    /// Browser authentication secret, base64url (16 bytes).
    pub auth: String,
}

/// What the service worker shows (`public/sw.js`).
#[derive(Debug, Serialize)]
pub struct Aviso {
    pub title: &'static str,
    pub body: &'static str,
    /// Page opened when the notification is tapped.
    pub url: &'static str,
}

pub fn recordatorio_de_hoy() -> Aviso {
    Aviso {
        title: "Kiosco del Valle",
        body: "Aún no hay consumos registrados hoy. Registra lo que consumieron los estudiantes.",
        url: "/registro",
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PushError {
    #[error("invalid VAPID private key (expected 32 bytes, base64url)")]
    ClaveInvalida,
    #[error("VAPID subject must start with mailto: or https://")]
    ContactoInvalido,
    #[error("KIOSCO_VAPID_SUBJECT is required when KIOSCO_VAPID_PRIVATE_KEY is set")]
    FaltaContacto,
    #[error("KIOSCO_VAPID_PRIVATE_KEY is not set")]
    SinClave,
    #[error("HTTP client: {0}")]
    Cliente(#[from] reqwest::Error),
    #[error("database error: {0}")]
    Database(#[from] tokio_rusqlite::Error),
}

/// Server side of push: the VAPID key pair and the HTTP client.
#[derive(Clone)]
pub struct Push {
    claves: Arc<ES256KeyPair>,
    clave_publica: Arc<str>,
    contacto: Arc<str>,
    cliente: reqwest::Client,
}

/// Outcome of one round of messages.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Resultado {
    pub entregados: usize,
    /// Subscriptions the push service no longer knows (404/410), deleted.
    pub borrados: usize,
    /// Other failures; the subscription is kept for the next day.
    pub fallidos: usize,
}

impl Push {
    /// `clave_privada`: the 32-byte P-256 private key, base64url
    /// (`cnsv-kiosco vapid` prints one). `contacto`: `mailto:` or `https://`
    /// address the push services can reach the operator at.
    pub fn nueva(clave_privada: &str, contacto: &str) -> Result<Self, PushError> {
        let bytes = URL_SAFE_NO_PAD
            .decode(clave_privada.trim())
            .map_err(|_| PushError::ClaveInvalida)?;
        let secreta = p256::SecretKey::from_slice(&bytes).map_err(|_| PushError::ClaveInvalida)?;
        let claves = ES256KeyPair::from_bytes(&bytes).map_err(|_| PushError::ClaveInvalida)?;
        if !(contacto.starts_with("mailto:") || contacto.starts_with("https://")) {
            return Err(PushError::ContactoInvalido);
        }
        let clave_publica = URL_SAFE_NO_PAD.encode(secreta.public_key().to_sec1_point(false));
        let cliente = reqwest::Client::builder()
            .timeout(TIEMPO_MAXIMO)
            // Only allowlisted hosts are contacted: a redirect could lead elsewhere.
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            claves: Arc::new(claves),
            clave_publica: clave_publica.into(),
            contacto: contacto.into(),
            cliente,
        })
    }

    /// Public key for `pushManager.subscribe` (`applicationServerKey`).
    pub fn clave_publica(&self) -> &str {
        &self.clave_publica
    }

    /// Sends `aviso` to every subscribed device, one after another.
    pub async fn enviar_a_todos(
        &self,
        db: &Connection,
        aviso: &Aviso,
    ) -> Result<Resultado, PushError> {
        let suscripciones = db.call(|c| repository::todas(c)).await?;
        let cuerpo = serde_json::to_vec(aviso).expect("notification serializes");
        let mut resultado = Resultado::default();
        for s in suscripciones {
            match self.enviar(&s, &cuerpo).await {
                Entrega::Entregado => resultado.entregados += 1,
                Entrega::Vencido => {
                    let endpoint = s.endpoint.clone();
                    db.call(move |c| repository::borrar(c, &endpoint)).await?;
                    resultado.borrados += 1;
                }
                Entrega::Fallido => resultado.fallidos += 1,
            }
        }
        Ok(resultado)
    }

    async fn enviar(&self, s: &Suscripcion, cuerpo: &[u8]) -> Entrega {
        let peticion = match self.peticion(s, cuerpo) {
            Ok(peticion) => peticion,
            Err(motivo) => {
                // Validated on subscribe, so only rows edited by hand get here.
                tracing::warn!(%motivo, "push subscription unusable");
                return Entrega::Fallido;
            }
        };
        match self.cliente.execute(peticion).await {
            Ok(r) if r.status().is_success() => Entrega::Entregado,
            Ok(r) if matches!(r.status().as_u16(), 404 | 410) => Entrega::Vencido,
            Ok(r) => {
                tracing::warn!(status = %r.status(), "push service rejected the message");
                Entrega::Fallido
            }
            Err(err) => {
                tracing::warn!(error = %sin_direccion(err), "push service unreachable");
                Entrega::Fallido
            }
        }
    }

    fn peticion(&self, s: &Suscripcion, cuerpo: &[u8]) -> Result<reqwest::Request, String> {
        let (publica, auth) = claves_del_navegador(s).ok_or("invalid browser keys")?;
        let endpoint: Uri = s.endpoint.parse().map_err(|_| "invalid endpoint")?;
        let peticion = WebPushBuilder::new(endpoint, publica, auth)
            .with_valid_duration(VIGENCIA)
            .with_vapid(&self.claves, &self.contacto)
            .build(cuerpo.to_vec())
            .map_err(|err| err.to_string())?;
        reqwest::Request::try_from(peticion).map_err(|err| err.to_string())
    }
}

enum Entrega {
    Entregado,
    Vencido,
    Fallido,
}

/// The browser's keys, when both decode to what the encryption needs.
fn claves_del_navegador(s: &Suscripcion) -> Option<(p256::PublicKey, Auth)> {
    let publica = URL_SAFE_NO_PAD.decode(&s.p256dh).ok()?;
    let publica = p256::PublicKey::from_sec1_bytes(&publica).ok()?;
    let auth = URL_SAFE_NO_PAD.decode(&s.auth).ok()?;
    Some((publica, Auth::try_from(auth.as_slice()).ok()?))
}

/// Whether a subscription is usable: an `https` endpoint on a known push
/// service and browser keys that decode.
pub fn valida(s: &Suscripcion) -> bool {
    endpoint_permitido(&s.endpoint) && claves_del_navegador(s).is_some()
}

/// `https` URL on a known push service host, with no user info or port.
pub fn endpoint_permitido(endpoint: &str) -> bool {
    if endpoint.len() > MAXIMO_ENDPOINT {
        return false;
    }
    let Ok(uri) = endpoint.parse::<Uri>() else {
        return false;
    };
    let Some(autoridad) = uri.authority() else {
        return false;
    };
    if uri.scheme_str() != Some("https")
        || autoridad.as_str().contains('@')
        || autoridad.port().is_some()
    {
        return false;
    }
    let host = autoridad.host().to_ascii_lowercase();
    SERVICIOS.contains(&host.as_str()) || SUFIJOS.iter().any(|s| host.ends_with(s))
}

/// Push from `KIOSCO_VAPID_PRIVATE_KEY` and `KIOSCO_VAPID_SUBJECT`; `None`
/// (push off) without a key. The key is a secret: it is never logged, and it
/// stays out of the config file on purpose.
pub fn desde_entorno() -> Result<Option<Push>, PushError> {
    let Ok(clave) = std::env::var("KIOSCO_VAPID_PRIVATE_KEY") else {
        return Ok(None);
    };
    let contacto = std::env::var("KIOSCO_VAPID_SUBJECT").map_err(|_| PushError::FaltaContacto)?;
    Push::nueva(&clave, &contacto).map(Some)
}

/// A new VAPID private key, base64url. Keep it: changing it invalidates every
/// subscription.
pub fn generar_clave() -> String {
    URL_SAFE_NO_PAD.encode(ES256KeyPair::generate().to_bytes())
}

#[cfg(test)]
mod tests;

/// Describes a network error without its URL: the endpoint is the device's
/// secret address and must not reach the logs.
fn sin_direccion(err: reqwest::Error) -> String {
    err.without_url().to_string()
}
