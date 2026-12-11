//! Failed-login limit per client IP: 5 failures in 15 minutes (as in Go).
//!
//! A successful login only forgets the failures for that user name: in a
//! school every device shares one IP, and one person logging in must not
//! wipe the failures someone else piled up against another account.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{extract::ConnectInfo, http::Request};
use std::net::SocketAddr;

const MAXIMO: usize = 5;
const VENTANA: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Default)]
pub struct LimiteIntentos(Arc<Mutex<HashMap<String, Vec<Fallo>>>>, Turnos);

/// When a failure happened and which user name (lowercased) it was for.
type Fallo = (Instant, String);

/// One lock per client IP, so that IP's attempts are handled one at a time.
type Turnos = Arc<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>>;

impl LimiteIntentos {
    /// Waits for this IP's turn. Holding it while checking the limit, verifying
    /// the password and recording the result keeps concurrent attempts from
    /// all passing the check before any failure is recorded. Other IPs never wait.
    pub async fn turno(&self, ip: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let candado = {
            let mut turnos = self
                .1
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // Locks nobody holds or waits for (only the map refers to them) are dropped.
            turnos.retain(|_, candado| Arc::strong_count(candado) > 1);
            turnos.entry(ip.to_owned()).or_default().clone()
        };
        candado.lock_owned().await
    }

    pub fn bloqueado(&self, ip: &str) -> bool {
        let mut fallos = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        fallos.get_mut(ip).is_some_and(|lista| {
            lista.retain(|(t, _)| t.elapsed() < VENTANA);
            lista.len() >= MAXIMO
        })
    }

    pub fn fallo(&self, ip: &str, usuario: &str) {
        let mut fallos = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Forget old entries so the map only holds IPs seen in the last window.
        fallos.retain(|_, lista| {
            lista.retain(|(t, _)| t.elapsed() < VENTANA);
            !lista.is_empty()
        });
        fallos
            .entry(ip.to_owned())
            .or_default()
            .push((Instant::now(), usuario.to_lowercase()));
    }

    /// Forgets this IP's failures for `usuario`; the others keep counting.
    pub fn exito(&self, ip: &str, usuario: &str) {
        let usuario = usuario.to_lowercase();
        let mut fallos = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(lista) = fallos.get_mut(ip) {
            lista.retain(|(_, nombre)| *nombre != usuario);
            if lista.is_empty() {
                fallos.remove(ip);
            }
        }
    }
}

/// Client IP. Behind Caddy it is the LAST `X-Forwarded-For` value, the one
/// the proxy appended; earlier values come from the client and can be forged.
pub fn ip_cliente<B>(request: &Request<B>) -> String {
    let reenviada = request
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(str::trim)
        .rfind(|v| !v.is_empty());
    match reenviada {
        Some(ip) => ip.to_owned(),
        None => request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map_or_else(|| "desconocida".to_owned(), |c| c.0.ip().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};

    use super::{LimiteIntentos, MAXIMO, ip_cliente};

    #[test]
    fn bloquea_tras_cinco_fallos_y_un_acierto_reinicia() {
        let limite = LimiteIntentos::default();
        for _ in 0..MAXIMO - 1 {
            limite.fallo("1.1.1.1", "jenny");
        }
        assert!(!limite.bloqueado("1.1.1.1"));
        limite.fallo("1.1.1.1", "jenny");
        assert!(limite.bloqueado("1.1.1.1"));
        assert!(!limite.bloqueado("2.2.2.2"), "per IP");

        limite.exito("1.1.1.1", "Jenny");
        assert!(!limite.bloqueado("1.1.1.1"));
    }

    #[test]
    fn la_ip_es_la_que_agrego_el_proxy() {
        let request = Request::get("/")
            .header("x-forwarded-for", "6.6.6.6, 10.0.0.1")
            .body(Body::empty())
            .unwrap();
        assert_eq!(ip_cliente(&request), "10.0.0.1");
        let directa = Request::get("/").body(Body::empty()).unwrap();
        assert_eq!(ip_cliente(&directa), "desconocida");
    }
}
