//! The daily reminder: at 18:00 (server time, `TZ=America/Lima` in
//! production), Monday to Saturday, when nothing was registered that day.

use chrono::{Days, Local, NaiveDate, NaiveDateTime, NaiveTime};
use tokio_rusqlite::Connection;

use super::{Push, PushError, Resultado, recordatorio_de_hoy};
use crate::consumos::{repository::hay_consumos_en, service::recordar_registro};

/// Time of the reminder: the user's "A las 6p".
const HORA: NaiveTime = NaiveTime::from_hms_opt(18, 0, 0).expect("valid time");

/// Next reminder strictly after `ahora`. A server started after 18:00 waits
/// for the next day, so a restart never sends the reminder twice.
pub fn proxima_hora(ahora: NaiveDateTime) -> NaiveDateTime {
    let hoy = ahora.date().and_time(HORA);
    if ahora < hoy {
        hoy
    } else {
        hoy.checked_add_days(Days::new(1)).expect("date in range")
    }
}

/// Next reminder after `ahora`, skipping the day of `ultimo` (the last day a
/// reminder went out), so a clock stepped back never sends it twice.
pub fn siguiente_envio(ahora: NaiveDateTime, ultimo: Option<NaiveDate>) -> NaiveDateTime {
    let siguiente = proxima_hora(ahora);
    if Some(siguiente.date()) == ultimo {
        siguiente
            .checked_add_days(Days::new(1))
            .expect("date in range")
    } else {
        siguiente
    }
}

/// Sends the reminder for `hoy` if it is due (same rule as the in-app notice);
/// `None` when it is not.
pub async fn recordar(
    db: &Connection,
    push: &Push,
    hoy: NaiveDate,
) -> Result<Option<Resultado>, PushError> {
    let hay_consumos = db.call(move |c| hay_consumos_en(c, hoy)).await?;
    if !recordar_registro(hoy, hay_consumos) {
        return Ok(None);
    }
    push.enviar_a_todos(db, &recordatorio_de_hoy())
        .await
        .map(Some)
}

/// Runs the reminder every day at 18:00 for as long as the server runs.
pub fn programar(db: Connection, push: Push) {
    tokio::spawn(async move {
        let mut ultimo = None;
        loop {
            let ahora = Local::now().naive_local();
            let siguiente = siguiente_envio(ahora, ultimo);
            let espera = (siguiente - ahora).to_std().unwrap_or_default();
            tokio::time::sleep(espera).await;
            ultimo = Some(siguiente.date());
            match recordar(&db, &push, siguiente.date()).await {
                Ok(Some(r)) => tracing::info!(
                    entregados = r.entregados,
                    borrados = r.borrados,
                    fallidos = r.fallidos,
                    "registration reminder sent"
                ),
                Ok(None) => tracing::info!("registration reminder not needed today"),
                Err(err) => tracing::error!(error = %err, "registration reminder failed"),
            }
        }
    });
}
