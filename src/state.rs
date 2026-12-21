use chrono::NaiveDate;
use tokio_rusqlite::Connection;

use crate::{auth::Auth, pagos::envios::EnviosRecientes, push::Push};

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub db: Connection,
    /// One-time tokens of the payment form (prevents double payments).
    pub envios_pago: EnviosRecientes,
    /// One-time tokens of the consumption editor: saving by difference is not
    /// idempotent, so a resubmitted form must not be applied twice.
    pub envios_consumo: EnviosRecientes,
    pub auth: Auth,
    /// Today's date: `fechas::hoy` in production, a fixed day in tests.
    pub hoy: fn() -> NaiveDate,
    /// Push notifications; `None` when no VAPID key is configured.
    pub push: Option<Push>,
}
