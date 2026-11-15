//! One-time tokens for the payment form.
//!
//! Registering a payment is not idempotent (it is an INSERT). Each rendered
//! form carries a fresh token; the first submission consumes it and any later
//! submission with the same token (double tap, browser back + resubmit) is
//! recognised as a duplicate and not written again.
//!
//! Tokens are signed with a key that is random per process and expire after
//! [`VIGENCIA_SEGUNDOS`]. Consumed tokens are remembered for that same period,
//! so a token is either unknown-but-valid (first use), remembered (duplicate)
//! or rejected: forged, expired, or issued before a restart (whose memory of
//! consumed tokens is gone). Without the signature, an old form resubmitted
//! after a restart or after its memory was pruned would pay twice.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// How long a form's token is accepted, and how long a consumed one is
/// remembered. Same as a session: an older form needs a new login anyway.
pub const VIGENCIA_SEGUNDOS: i64 = crate::auth::sesion::DURACION_SEGUNDOS;

/// Outcome of submitting a payment form's token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Envio {
    /// First use of a valid token: the payment may be written.
    Nuevo,
    /// The token was already consumed: the payment is already registered.
    Duplicado,
    /// Forged, expired or issued before a restart: nothing may be written.
    Invalido,
}

#[derive(Clone)]
pub struct EnviosRecientes {
    llave: Arc<[u8; 32]>,
    /// Consumed tokens and the Unix second they were issued.
    usados: Arc<Mutex<HashMap<String, i64>>>,
    contador: Arc<AtomicU64>,
}

impl Default for EnviosRecientes {
    fn default() -> Self {
        let mut llave = [0u8; 32];
        getrandom::fill(&mut llave).expect("operating system random generator");
        Self {
            llave: Arc::new(llave),
            usados: Arc::default(),
            contador: Arc::default(),
        }
    }
}

fn ahora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}

impl EnviosRecientes {
    fn firma(&self, datos: &str) -> Hmac<Sha256> {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.llave.as_slice())
            .expect("HMAC accepts keys of any length");
        mac.update(datos.as_bytes());
        mac
    }

    /// Token for a new form.
    pub fn nuevo_token(&self) -> String {
        self.nuevo_token_en(ahora())
    }

    /// `emitido-contador.firma`, issued at `emitido` (Unix seconds).
    fn nuevo_token_en(&self, emitido: i64) -> String {
        let n = self.contador.fetch_add(1, Ordering::Relaxed);
        let datos = format!("{emitido:x}-{n:x}");
        let firma = URL_SAFE_NO_PAD.encode(self.firma(&datos).finalize().into_bytes());
        format!("{datos}.{firma}")
    }

    /// Issue time of a token signed by this process, if it has not expired.
    fn emitido(&self, token: &str, ahora: i64) -> Option<i64> {
        let (datos, firma) = token.split_once('.')?;
        let firma = URL_SAFE_NO_PAD.decode(firma).ok()?;
        self.firma(datos).verify_slice(&firma).ok()?;
        let (emitido, _) = datos.split_once('-')?;
        let emitido = i64::from_str_radix(emitido, 16).ok()?;
        (emitido <= ahora && ahora - emitido < VIGENCIA_SEGUNDOS).then_some(emitido)
    }

    /// Consumes `token` if it is valid and was not used before.
    pub fn consumir(&self, token: &str) -> Envio {
        self.consumir_en(token, ahora())
    }

    fn consumir_en(&self, token: &str, ahora: i64) -> Envio {
        let Some(emitido) = self.emitido(token, ahora) else {
            return Envio::Invalido;
        };
        let mut usados = self.usados.lock().unwrap_or_else(|e| e.into_inner());
        // Expired tokens are rejected above, so they no longer need remembering.
        usados.retain(|_, emitido| ahora - *emitido < VIGENCIA_SEGUNDOS);
        if usados.contains_key(token) {
            return Envio::Duplicado;
        }
        usados.insert(token.to_owned(), emitido);
        Envio::Nuevo
    }

    /// Releases a token whose payment could not be saved, so it can be retried.
    pub fn liberar(&self, token: &str) {
        self.usados
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(token);
    }
}

#[cfg(test)]
mod tests {
    use super::{Envio, EnviosRecientes, VIGENCIA_SEGUNDOS};

    const T0: i64 = 1_800_000_000;

    #[test]
    fn un_token_solo_se_puede_consumir_una_vez() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token();
        assert_eq!(envios.consumir(&token), Envio::Nuevo);
        assert_eq!(envios.consumir(&token), Envio::Duplicado);
    }

    #[test]
    fn liberar_un_token_permite_reintentar() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token();
        assert_eq!(envios.consumir(&token), Envio::Nuevo);
        envios.liberar(&token);
        assert_eq!(envios.consumir(&token), Envio::Nuevo);
    }

    #[test]
    fn cada_formulario_recibe_un_token_distinto() {
        let envios = EnviosRecientes::default();
        assert_ne!(envios.nuevo_token(), envios.nuevo_token());
    }

    #[test]
    fn un_token_que_el_servidor_no_emitio_se_rechaza() {
        let envios = EnviosRecientes::default();
        for token in [
            "",
            "abc",
            "19a2b3c4d5e6f-0",
            "6b49d200-0.firma",
            "6b49d200-0.",
        ] {
            assert_eq!(envios.consumir(token), Envio::Invalido, "{token:?}");
        }
    }

    #[test]
    fn un_token_alterado_se_rechaza() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token();
        let (datos, firma) = token.split_once('.').unwrap();
        let alterado = format!("{datos}0.{firma}");
        assert_eq!(envios.consumir(&alterado), Envio::Invalido);
    }

    /// A restart creates a new key: forms rendered before it are rejected,
    /// because the memory of which of them were already paid is gone.
    #[test]
    fn un_token_de_antes_de_reiniciar_se_rechaza() {
        let antes = EnviosRecientes::default();
        let token = antes.nuevo_token();
        assert_eq!(antes.consumir(&token), Envio::Nuevo);
        let despues = EnviosRecientes::default();
        assert_eq!(despues.consumir(&token), Envio::Invalido);
    }

    #[test]
    fn un_token_vencido_se_rechaza() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token_en(T0);
        assert_eq!(
            envios.consumir_en(&token, T0 + VIGENCIA_SEGUNDOS),
            Envio::Invalido
        );
    }

    #[test]
    fn un_token_vigente_se_acepta_hasta_el_ultimo_segundo() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token_en(T0);
        assert_eq!(
            envios.consumir_en(&token, T0 + VIGENCIA_SEGUNDOS - 1),
            Envio::Nuevo
        );
    }

    /// The old store forgot consumed tokens after one hour, so the same form
    /// resubmitted later paid twice.
    #[test]
    fn un_token_usado_se_recuerda_mientras_es_vigente() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token_en(T0);
        assert_eq!(envios.consumir_en(&token, T0), Envio::Nuevo);
        let otro = envios.nuevo_token_en(T0 + 2 * 3600);
        assert_eq!(envios.consumir_en(&otro, T0 + 2 * 3600), Envio::Nuevo);
        assert_eq!(
            envios.consumir_en(&token, T0 + VIGENCIA_SEGUNDOS - 1),
            Envio::Duplicado
        );
    }

    #[test]
    fn un_token_emitido_en_el_futuro_se_rechaza() {
        let envios = EnviosRecientes::default();
        let token = envios.nuevo_token_en(T0 + 60);
        assert_eq!(envios.consumir_en(&token, T0), Envio::Invalido);
    }
}
