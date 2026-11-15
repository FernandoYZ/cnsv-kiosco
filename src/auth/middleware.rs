use axum::{
    Extension,
    extract::{Request, State},
    http::header,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use super::{leer_cookie, repository, sesion};
use crate::{error::AppError, state::AppState};

/// Valid session cookie of an existing user → `Extension<Sesion>` with the
/// user's *current* permission (read from `usuarios` on every request, so a
/// permission change or a removed user applies without a new login);
/// otherwise clear the cookie and go to `/login`.
pub async fn requiere_sesion(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let token = leer_cookie(request.headers(), sesion::COOKIE);
    let ahora = chrono::Utc::now().timestamp();
    if let Some(firmada) = token.and_then(|t| state.auth.llave.verificar(t, ahora)) {
        let id_usuario = firmada.id_usuario;
        let permiso = state
            .db
            .call(move |c| repository::puede_editar(c, id_usuario))
            .await;
        match permiso {
            Ok(Some(puede_editar)) => {
                request.extensions_mut().insert(sesion::Sesion {
                    id_usuario,
                    puede_editar,
                });
                return next.run(request).await;
            }
            Ok(None) => tracing::info!(id_usuario, "session of a removed user rejected"),
            // Fail closed: without the user's current permission, nothing is served.
            Err(err) => return AppError::from(err).into_response(),
        }
    }
    let mut respuesta = Redirect::to("/login").into_response();
    if token.is_some() {
        let borrar = state.auth.cookie(sesion::COOKIE, "", Some(0), true);
        respuesta.headers_mut().append(header::SET_COOKIE, borrar);
    }
    respuesta
}

/// Users without `puede_editar` are sent to the consumption screen (as in Go).
/// Must run after [`requiere_sesion`].
pub async fn requiere_edicion(
    Extension(sesion): Extension<sesion::Sesion>,
    request: Request,
    next: Next,
) -> Response {
    if sesion.puede_editar {
        next.run(request).await
    } else {
        tracing::info!(id_usuario = sesion.id_usuario, path = %request.uri().path(), "edit permission required");
        Redirect::to("/registro").into_response()
    }
}
