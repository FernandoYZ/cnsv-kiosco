//! `/health`: the deploy script rolls back the new binary when it does not
//! answer 200, so it must fail whenever the app could not serve real requests.

use tokio_rusqlite::rusqlite::OpenFlags;

use super::*;
use crate::test_support::{conexion, estado_con};

async fn salud(estado: AppState) -> Response {
    enviar(&router(estado), get("", "/health")).await
}

async fn ejecutar(estado: &AppState, sql: &'static str) {
    estado
        .db
        .call(move |c| c.execute_batch(sql))
        .await
        .expect("sql");
}

#[tokio::test]
async fn la_salud_responde_ok_con_la_base_sana() {
    let respuesta = salud(estado().await).await;
    assert_eq!(respuesta.status(), StatusCode::OK);
    assert_eq!(texto(respuesta).await, "ok");
}

#[tokio::test]
async fn la_salud_falla_si_falta_una_tabla_del_esquema() {
    let estado = estado().await;
    ejecutar(&estado, "PRAGMA foreign_keys = OFF; DROP TABLE usuarios;").await;
    assert_eq!(
        salud(estado).await.status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

#[tokio::test]
async fn la_salud_falla_si_la_base_no_admite_escrituras() {
    let estado = estado().await;
    ejecutar(&estado, "PRAGMA query_only = ON;").await;
    assert_eq!(
        salud(estado).await.status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

#[tokio::test]
async fn la_salud_falla_si_el_archivo_de_la_base_quedo_de_solo_lectura() {
    let ruta = std::env::temp_dir().join(format!("kiosco-salud-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    conexion()
        .execute("VACUUM INTO ?1", [ruta.to_string_lossy()])
        .expect("copy schema to a file");
    let db = tokio_rusqlite::Connection::open_with_flags(&ruta, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .await
        .expect("open read-only");
    let estado = estado_con(db);
    let status = salud(estado).await.status();
    let _ = std::fs::remove_file(&ruta);
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
}
