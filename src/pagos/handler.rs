use axum::{
    Form,
    extract::{Path, Query, State},
    response::Redirect,
};
use chrono::NaiveDate;
use maud::{Markup, html};
use serde::Deserialize;
use tokio_rusqlite::rusqlite::{self, Connection};

use super::{Pago, envios::Envio, repository};
use crate::{
    assets,
    consumos::{self, repository::ConsumoDetalle},
    error::AppError,
    estudiantes::{self, Estudiante, Grupo},
    fechas, forms, rutas,
    state::AppState,
    templates::{
        components::{Icono, a_favor, estado_vacio, icono, mensaje_flash, monto, saldo, soles},
        layout,
    },
};

#[derive(Deserialize)]
pub struct SemanaQuery {
    /// `cobranza` when the receipt was opened from the collections list.
    desde: Option<String>,
    fecha: Option<String>,
    grado: Option<String>,
    ok: Option<String>,
}

#[derive(Deserialize)]
pub struct PagoForm {
    monto: String,
    fecha_pago: String,
    grado: Option<String>,
    /// One-time token issued with the form (see `envios`).
    token: String,
}

#[derive(Deserialize)]
pub struct EliminarForm {
    semana: String,
    grado: Option<String>,
}

/// Everything about one student for one week.
struct Semana {
    estudiante: Estudiante,
    lunes: NaiveDate,
    deuda_anterior: f64,
    consumos: Vec<ConsumoDetalle>,
    pagos: Vec<Pago>,
}

impl Semana {
    fn subtotal(&self) -> f64 {
        self.consumos.iter().map(|c| c.total_linea).sum()
    }

    fn pagado(&self) -> f64 {
        self.pagos.iter().map(|p| p.monto).sum()
    }

    fn total(&self) -> f64 {
        self.deuda_anterior + self.subtotal() - self.pagado()
    }
}

/// Loads the week (Monday–Sunday) that contains `fecha`.
fn cargar_semana(
    c: &Connection,
    id_estudiante: i64,
    fecha: NaiveDate,
) -> rusqlite::Result<Option<Semana>> {
    let Some(estudiante) = estudiantes::repository::por_id(c, id_estudiante)? else {
        return Ok(None);
    };
    let lunes = fechas::lunes_de(fecha);
    let domingo = fechas::sumar_dias(lunes, 6);
    let deuda_anterior = consumos::repository::total_antes_de(c, id_estudiante, lunes)?
        - repository::total_antes_de(c, id_estudiante, lunes)?;
    Ok(Some(Semana {
        estudiante,
        lunes,
        deuda_anterior,
        consumos: consumos::repository::de_estudiante_entre(c, id_estudiante, lunes, domingo)?,
        pagos: repository::de_estudiante_entre(c, id_estudiante, lunes, domingo)?,
    }))
}

async fn semana(
    state: &AppState,
    id_estudiante: i64,
    fecha: Option<&str>,
) -> Result<Semana, AppError> {
    let fecha = fechas::parse_o_hoy(fecha);
    state
        .db
        .call(move |c| cargar_semana(c, id_estudiante, fecha))
        .await?
        .ok_or(AppError::NotFound)
}

/// `/pagos/{id}`: register and review payments of one week.
pub async fn gestion(
    State(state): State<AppState>,
    Path(id_estudiante): Path<i64>,
    Query(q): Query<SemanaQuery>,
) -> Result<Markup, AppError> {
    let semana = semana(&state, id_estudiante, q.fecha.as_deref()).await?;
    let grado = Grupo::desde(q.grado.as_deref()).or(semana.estudiante.grupo());
    let token = state.envios_pago.nuevo_token();
    Ok(vista_gestion(
        &semana,
        grado,
        &token,
        mensaje_flash(q.ok.as_deref()),
    ))
}

pub async fn registrar(
    State(state): State<AppState>,
    Path(id_estudiante): Path<i64>,
    Form(form): Form<PagoForm>,
) -> Result<Redirect, AppError> {
    let monto = forms::monto(&form.monto, "Monto")?;
    let fecha = forms::fecha_hasta(&form.fecha_pago, "Fecha", fechas::hoy())?;
    let token = forms::texto(&form.token, "Token", 128)?;
    let grado = Grupo::desde(form.grado.as_deref());

    match state.envios_pago.consumir(&token) {
        Envio::Nuevo => {}
        // Same form submitted again (double tap, back + resubmit): do not pay twice.
        Envio::Duplicado => {
            tracing::warn!(id_estudiante, "duplicate payment submission ignored");
            return Ok(Redirect::to(&format!(
                "{}&ok=pago-duplicado",
                rutas::pagos(id_estudiante, fecha, grado)
            )));
        }
        // Forged, expired or from before a restart: whether it was already
        // paid is unknown, so nothing is written and the form is reloaded.
        Envio::Invalido => {
            tracing::warn!(id_estudiante, "expired or unknown payment token rejected");
            return Ok(Redirect::to(&format!(
                "{}&ok=pago-vencido",
                rutas::pagos(id_estudiante, fecha, grado)
            )));
        }
    }

    let resultado = state
        .db
        .call(move |c| {
            if estudiantes::repository::por_id(c, id_estudiante)?.is_none() {
                return Ok::<_, rusqlite::Error>(false);
            }
            repository::registrar(c, id_estudiante, monto, fecha)?;
            Ok(true)
        })
        .await;
    match resultado {
        Ok(true) => Ok(Redirect::to(&format!(
            "{}&ok=pago",
            rutas::pagos(id_estudiante, fecha, grado)
        ))),
        Ok(false) => {
            state.envios_pago.liberar(&token);
            Err(AppError::NotFound)
        }
        Err(err) => {
            state.envios_pago.liberar(&token);
            Err(err.into())
        }
    }
}

pub async fn eliminar(
    State(state): State<AppState>,
    Path((id_estudiante, id_pago)): Path<(i64, i64)>,
    Form(form): Form<EliminarForm>,
) -> Result<Redirect, AppError> {
    let filas = state
        .db
        .call(move |c| repository::eliminar(c, id_pago, id_estudiante))
        .await?;
    if filas == 0 {
        return Err(AppError::NotFound);
    }
    let semana = fechas::parse_o_hoy(Some(&form.semana));
    let grado = Grupo::desde(form.grado.as_deref());
    Ok(Redirect::to(&format!(
        "{}&ok=pago-eliminado",
        rutas::pagos(id_estudiante, semana, grado)
    )))
}

fn color_saldo(total: f64) -> &'static str {
    if total > 0.005 {
        "text-ios-red"
    } else {
        "text-ios-green"
    }
}

fn vista_gestion(
    semana: &Semana,
    grado: Option<Grupo>,
    token: &str,
    flash: Option<&str>,
) -> Markup {
    let id = semana.estudiante.id;
    let total = semana.total();
    let pagado = semana.pagado();
    let nombre = semana.estudiante.nombre_completo();
    let navegar = |dias: i64| rutas::pagos(id, fechas::sumar_dias(semana.lunes, dias), grado);

    layout::page(
        &format!("Pagos - {nombre}"),
        flash,
        html! {
            nav class="ios-nav" {
                div class="mx-auto flex max-w-2xl items-center justify-between lg:max-w-6xl" {
                    a href=(rutas::semana(semana.lunes, grado)) class="ios-link" {
                        (icono(Icono::ChevronIzquierda, "-ml-2 h-6 w-6"))
                        span class="text-[17px] font-medium" { "Atrás" }
                    }
                    h2 class="hidden truncate px-4 text-[17px] font-semibold sm:block" { "Gestión de Pagos" }
                    div class="flex items-center gap-2" {
                        span class="text-[13px] font-semibold tracking-wider text-ios-gray uppercase" { "Saldo:" }
                        span class=(format!("text-[17px] font-bold tabular-nums {}", color_saldo(total))) { (saldo(total, false)) }
                    }
                }
            }
            main class="mx-auto max-w-2xl px-4 pt-6 pb-20 lg:max-w-6xl lg:pt-10" {
                header class="mb-8 lg:mb-12" {
                    h1 class="text-[34px] leading-tight font-bold tracking-tight text-gray-900" { (nombre) }
                    p class="mt-1 text-[17px] font-medium text-ios-gray" { (fechas::etiqueta_semana(semana.lunes)) }
                    // Desktop-only extras; mobile keeps the original Go layout.
                    div class="mt-2 hidden items-center gap-3 lg:flex" {
                        a href=(navegar(-7)) class="inline-flex items-center text-[15px] font-semibold text-ios-blue" { (icono(Icono::ChevronIzquierda, "h-4 w-4")) "Semana anterior" }
                        a href=(navegar(7)) class="inline-flex items-center text-[15px] font-semibold text-ios-blue" { "Semana siguiente" (icono(Icono::ChevronDerecha, "h-4 w-4")) }
                        a href=(rutas::comprobante(id, semana.lunes, grado)) class="ml-auto inline-flex items-center gap-1 text-[15px] font-semibold text-ios-blue" {
                            (icono(Icono::Recibo, "h-5 w-5")) "Comprobante"
                        }
                    }
                }
                div class="lg:grid lg:grid-cols-12 lg:items-start lg:gap-10" {
                    aside class="mb-10 lg:sticky lg:top-24 lg:col-span-5 lg:mb-0" {
                        h3 class="section-title font-medium" { "Registrar nuevo pago" }
                        div class="ios-card" {
                            form method="post" action=(format!("/pagos/{id}")) autocomplete="off" class="divide-y divide-gray-100" {
                                input type="hidden" name="token" value=(token);
                                @if let Some(g) = grado { input type="hidden" name="grado" value=(g); }
                                div class="ios-row" {
                                    label for="monto" class="ios-label text-gray-600" { "Monto" }
                                    div class="flex min-w-0 flex-1 items-center" {
                                        span class="mr-1 text-[19px] font-semibold text-gray-400" { "S/" }
                                        input type="number" name="monto" id="monto" step="0.01" min="0.01" placeholder="0.00" required inputmode="decimal" autofocus
                                            class="ios-input text-[20px] font-bold tabular-nums text-ios-blue";
                                    }
                                }
                                div class="ios-row" {
                                    label for="fecha_pago" class="ios-label text-gray-600" { "Fecha" }
                                    input type="date" name="fecha_pago" id="fecha_pago" required value=(semana.lunes)
                                        class="ios-input font-semibold text-ios-blue";
                                }
                                div class="bg-gray-50/50 p-4" {
                                    button type="submit" class="btn-ios" { "Registrar Abono" }
                                }
                            }
                        }
                        div class="mt-6 hidden space-y-2 rounded-3xl border border-gray-200 bg-white p-5 text-[15px] lg:block" {
                            div class="flex justify-between" { span class="text-gray-500" { "Consumo de la semana" } span class="font-semibold tabular-nums" { (soles(semana.subtotal())) } }
                            div class="flex justify-between" {
                                @if a_favor(semana.deuda_anterior) {
                                    span class="text-gray-500" { "Saldo a favor anterior" } span class="font-semibold tabular-nums text-ios-green" { "- " (soles(-semana.deuda_anterior)) }
                                } @else {
                                    span class="text-gray-500" { "Deuda anterior" } span class="font-semibold tabular-nums" { (soles(semana.deuda_anterior)) }
                                }
                            }
                            div class="flex justify-between" { span class="text-gray-500" { "Pagos de la semana" } span class="font-semibold tabular-nums" { "- " (soles(pagado)) } }
                            div class="flex items-center justify-between border-t border-gray-100 pt-2" {
                                span class="font-medium text-gray-700" { "Saldo actual" }
                                span class=(format!("text-[20px] font-black tabular-nums {}", color_saldo(total))) { (saldo(total, false)) }
                            }
                        }
                    }
                    section class="lg:col-span-7" {
                        div class="mb-3 flex items-end justify-between px-4" {
                            h3 class="text-[13px] font-medium tracking-wide text-ios-gray uppercase" { "Histórico de pagos" }
                            @if !semana.pagos.is_empty() {
                                div class="text-right" {
                                    span class="block text-[11px] font-bold text-gray-400 uppercase" { "Total abonado" }
                                    span class="text-[17px] font-bold text-ios-green" { (soles(pagado)) }
                                }
                            }
                        }
                        div class="ios-card" {
                            @if semana.pagos.is_empty() {
                                (estado_vacio(Icono::Dinero, "Historial vacío", "Aún no se han registrado pagos para esta semana."))
                            } @else {
                                div class="divide-y divide-gray-100" {
                                    @for pago in &semana.pagos {
                                        div class="flex items-center justify-between p-5 transition-colors hover:bg-gray-50" {
                                            div class="flex items-center gap-4" {
                                                div class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full bg-ios-green-soft" {
                                                    (icono(Icono::Check, "h-6 w-6 text-ios-green"))
                                                }
                                                div {
                                                    p class="text-[19px] leading-tight font-bold text-gray-900 tabular-nums" { (soles(pago.monto)) }
                                                    p class="mt-0.5 text-[14px] text-ios-gray" { (fechas::larga(pago.fecha)) }
                                                }
                                            }
                                            form method="post" action=(format!("/pagos/{id}/{}/eliminar", pago.id)) data-confirm="¿Estás seguro de eliminar este pago?" {
                                                input type="hidden" name="semana" value=(semana.lunes);
                                                @if let Some(g) = grado { input type="hidden" name="grado" value=(g); }
                                                button type="submit" class="-mr-2 px-3 py-2 text-[15px] font-semibold text-ios-red transition-colors hover:text-red-700" { "Eliminar" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

/// `/comprobante/{id}`: weekly sales note that can be copied as an image.
pub async fn comprobante(
    State(state): State<AppState>,
    Path(id_estudiante): Path<i64>,
    Query(q): Query<SemanaQuery>,
) -> Result<Markup, AppError> {
    let semana = semana(&state, id_estudiante, q.fecha.as_deref()).await?;
    let grado = Grupo::desde(q.grado.as_deref()).or(semana.estudiante.grupo());
    let desde_cobranza = q.desde.as_deref() == Some("cobranza");
    let volver = if desde_cobranza {
        "/cobranza".to_owned()
    } else {
        rutas::semana(semana.lunes, grado)
    };
    // The arrows keep the group and where the receipt was opened from.
    let otra_semana = |dias: i64| {
        let ruta = rutas::comprobante(
            semana.estudiante.id,
            fechas::sumar_dias(semana.lunes, dias),
            grado,
        );
        if desde_cobranza {
            format!("{ruta}&desde=cobranza")
        } else {
            ruta
        }
    };
    let anterior = otra_semana(-7);
    // Never past the current week: there is nothing to charge there yet.
    let siguiente = (semana.lunes < fechas::lunes_de(fechas::hoy())).then(|| otra_semana(7));
    let registrar_pago = rutas::pagos(semana.estudiante.id, semana.lunes, grado);
    Ok(vista_comprobante(
        &semana,
        &volver,
        &registrar_pago,
        &anterior,
        siguiente.as_deref(),
    ))
}

fn vista_comprobante(
    semana: &Semana,
    volver: &str,
    registrar_pago: &str,
    anterior: &str,
    siguiente: Option<&str>,
) -> Markup {
    // Consumption arrives ordered by date: group consecutive lines per day.
    let por_dia: Vec<&[ConsumoDetalle]> = semana
        .consumos
        .chunk_by(|a, b| a.fecha == b.fecha)
        .collect();
    let nombre = semana.estudiante.nombre_completo();

    layout::page(
        &format!("Comprobante - {nombre}"),
        None,
        html! {
            // Same library as the Go app: the browser itself renders the node,
            // so modern CSS (Tailwind v4 `oklch()` colors) is supported.
            script src=(assets::url("js/vendor/html-to-image.min.js")) defer {}
            main class="mx-auto max-w-2xl p-2 sm:p-4" {
                div class="mb-4 flex items-center justify-between gap-3" {
                    a href=(volver) class="ios-link" {
                        (icono(Icono::ChevronIzquierda, "-ml-2 h-6 w-6"))
                        span class="text-[17px] font-medium" { "Atrás" }
                    }
                    div class="flex gap-2" {
                        // Shares the receipt image (WhatsApp, etc.) where the browser supports it.
                        button type="button" data-share-receipt hidden
                            data-file-name=(format!("nota-venta-{nombre}.png"))
                            data-caption=(if a_favor(semana.total()) {
                                format!("Nota de venta semanal de {} – Kiosco del Valle. Saldo a favor: {}", semana.estudiante.nombres, soles(-semana.total()))
                            } else {
                                format!("Nota de venta semanal de {} – Kiosco del Valle. Total a pagar: {}", semana.estudiante.nombres, soles(semana.total()))
                            })
                            class="inline-flex min-h-10 items-center gap-1.5 rounded-xl border border-gray-200 bg-white px-3 text-[14px] font-semibold text-ios-blue transition-colors hover:bg-blue-50 active:scale-95 disabled:opacity-60" {
                            (icono(Icono::Compartir, "h-4 w-4"))
                            span { "Compartir" }
                        }
                        button type="button" data-copy-receipt data-file-name=(format!("nota-venta-{nombre}.png"))
                            class="inline-flex min-h-10 items-center gap-1.5 rounded-xl border border-gray-200 bg-white px-3 text-[14px] font-semibold text-ios-blue transition-colors hover:bg-blue-50 active:scale-95 disabled:cursor-not-allowed disabled:opacity-60" {
                            (icono(Icono::Copiar, "h-4 w-4"))
                            span { "Copiar" }
                        }
                    }
                }
                // Outside #comprobante so it never appears in the shared image.
                a href=(registrar_pago)
                    class="mb-3 flex min-h-11 items-center justify-center gap-2 rounded-xl bg-ios-blue px-4 text-[15px] font-semibold text-white transition-colors active:scale-95" {
                    (icono(Icono::Dinero, "h-5 w-5"))
                    "Registrar pago"
                }
                // Outside #comprobante so the arrows never show in the shared image.
                div class="mb-3 flex items-center justify-between gap-2" {
                    a href=(anterior) aria-label="Semana anterior" class="flex h-10 w-10 items-center justify-center rounded-full border border-gray-200/50 bg-white/70 text-gray-700 shadow-sm transition-all duration-150 hover:bg-white/90 active:scale-95" {
                        (icono(Icono::ChevronIzquierda, "h-5 w-5"))
                    }
                    span class="text-sm font-medium text-gray-700" { (fechas::etiqueta_semana(semana.lunes)) }
                    @if let Some(siguiente) = siguiente {
                        a href=(siguiente) aria-label="Semana siguiente" class="flex h-10 w-10 items-center justify-center rounded-full border border-gray-200/50 bg-white/70 text-gray-700 shadow-sm transition-all duration-150 hover:bg-white/90 active:scale-95" {
                            (icono(Icono::ChevronDerecha, "h-5 w-5"))
                        }
                    } @else {
                        span aria-hidden="true" class="h-10 w-10" {}
                    }
                }
                div id="comprobante" class="overflow-hidden rounded-lg border-2 border-gray-800 bg-white shadow-lg" {
                    div class="border-b-2 border-gray-800 px-4 py-3 text-center" {
                        h1 class="text-xl font-bold tracking-wide text-gray-900 uppercase" { "Kiosco Escolar" }
                        p class="mt-0.5 text-xs font-semibold text-gray-600" { "Nota de Venta Semanal" }
                    }
                    div class="space-y-1 border-b-2 border-dashed border-gray-400 bg-gray-50 px-4 py-3 text-xs" {
                        div class="flex justify-between gap-4" {
                            span class="text-[10px] font-medium text-gray-600 uppercase" { "Cliente:" }
                            span class="text-right font-bold text-gray-900" { (nombre) }
                        }
                        div class="flex justify-between gap-4" {
                            span class="text-[10px] font-medium text-gray-600 uppercase" { (if semana.estudiante.es_profesor() { "Tipo:" } else { "Grado:" }) }
                            span class="font-medium text-gray-800" { (semana.estudiante.grado()) }
                        }
                        div class="flex justify-between gap-4" {
                            span class="text-[10px] font-medium text-gray-600 uppercase" { "Periodo:" }
                            span class="font-medium text-gray-800" { (fechas::periodo(semana.lunes)) }
                        }
                    }
                    div class="px-4 py-3" {
                        @if por_dia.is_empty() {
                            p class="py-4 text-center text-xs text-gray-500" { "No hay consumos en esta semana" }
                        } @else {
                            div class="grid grid-cols-2 gap-2" {
                                @for &dia in &por_dia {
                                    div class="rounded border-2 border-gray-300" {
                                        div class="flex items-center justify-between border-b-2 border-gray-300 bg-gray-100 px-2 py-1" {
                                            span class="text-xs font-bold text-gray-900 uppercase" { (fechas::corta(dia[0].fecha)) }
                                            span class="text-xs font-bold text-gray-900" { (soles(dia.iter().map(|c| c.total_linea).sum())) }
                                        }
                                        div class="divide-y divide-gray-100" {
                                            @for linea in dia {
                                                div class="flex items-center justify-between px-2 py-1 text-xs" {
                                                    div class="flex min-w-0 items-center gap-1" {
                                                        span class="truncate text-gray-700" { (linea.nombre_producto) }
                                                        span class="shrink-0 text-[10px] text-gray-400" { "× " (linea.cantidad) }
                                                    }
                                                    span class="ml-1 shrink-0 font-semibold text-gray-900" { (monto(linea.total_linea)) }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div class="px-4 pb-3" {
                        div class="space-y-1.5 rounded border-2 border-gray-800 bg-white p-3 text-xs" {
                            div class="flex justify-between py-0.5" { span class="font-medium text-gray-700 uppercase" { "Subtotal semana:" } span class="font-bold text-gray-900 tabular-nums" { (soles(semana.subtotal())) } }
                            div class="flex justify-between py-0.5" {
                                @if a_favor(semana.deuda_anterior) {
                                    span class="font-medium text-gray-700 uppercase" { "Saldo a favor anterior:" } span class="font-bold text-gray-900 tabular-nums" { "- " (soles(-semana.deuda_anterior)) }
                                } @else {
                                    span class="font-medium text-gray-700 uppercase" { "Deuda anterior:" } span class="font-bold text-gray-900 tabular-nums" { (soles(semana.deuda_anterior)) }
                                }
                            }
                            div class="flex justify-between py-0.5" { span class="font-medium text-gray-700 uppercase" { "Pagos realizados:" } span class="font-bold text-gray-900 tabular-nums" { "- " (soles(semana.pagado())) } }
                            div class="mt-2 flex items-center justify-between border-t-2 border-gray-800 pt-2" {
                                @if a_favor(semana.total()) {
                                    span class="text-sm font-bold text-gray-900 uppercase" { "Saldo a favor:" }
                                    span class="text-lg font-black text-gray-900 tabular-nums" { (soles(-semana.total())) }
                                } @else {
                                    span class="text-sm font-bold text-gray-900 uppercase" { "Total a pagar:" }
                                    span class="text-lg font-black text-gray-900 tabular-nums" { (soles(semana.total())) }
                                }
                            }
                        }
                    }
                    div class="border-t-2 border-gray-800 bg-gray-100 px-3 py-2" {
                        p class="text-center text-[10px] font-medium tracking-wide text-gray-600 uppercase" { "Nota de venta - Semana del " (fechas::larga(semana.lunes)) }
                        p class="mt-0.5 text-center text-[9px] text-gray-500" { "Gracias por su preferencia" }
                    }
                }
            }
        },
    )
}
