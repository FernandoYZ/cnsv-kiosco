use axum::{Extension, Json, extract::State, http::StatusCode};
use serde::Deserialize;

use super::{Suscripcion, repository, valida};
use crate::{auth::sesion::Sesion, error::AppError, state::AppState};

/// `PushSubscription.toJSON()` as the browser sends it.
#[derive(Deserialize)]
pub struct SuscripcionJson {
    endpoint: String,
    keys: Claves,
}

#[derive(Deserialize)]
struct Claves {
    p256dh: String,
    auth: String,
}

#[derive(Deserialize)]
pub struct BajaJson {
    endpoint: String,
}

/// Saves this device for the signed-in user.
pub async fn suscribir(
    State(state): State<AppState>,
    Extension(sesion): Extension<Sesion>,
    Json(cuerpo): Json<SuscripcionJson>,
) -> Result<StatusCode, AppError> {
    if state.push.is_none() {
        return Err(AppError::NotFound);
    }
    let suscripcion = Suscripcion {
        endpoint: cuerpo.endpoint,
        p256dh: cuerpo.keys.p256dh,
        auth: cuerpo.keys.auth,
    };
    if !valida(&suscripcion) {
        return Err(AppError::BadRequest("Suscripción no válida.".to_owned()));
    }
    state
        .db
        .call(move |c| repository::guardar(c, sesion.id_usuario, &suscripcion))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Forgets this device (notifications turned off in the app).
pub async fn dar_de_baja(
    State(state): State<AppState>,
    Extension(sesion): Extension<Sesion>,
    Json(cuerpo): Json<BajaJson>,
) -> Result<StatusCode, AppError> {
    state
        .db
        .call(move |c| repository::borrar_de(c, sesion.id_usuario, &cuerpo.endpoint))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
