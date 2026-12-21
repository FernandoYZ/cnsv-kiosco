use axum::extract::{Query, State};
use maud::{Markup, html};
use serde::Deserialize;

use super::repository::{self, Saldo};
use crate::{
    error::AppError,
    estudiantes::Grupo,
    fechas, rutas,
    state::AppState,
    templates::{
        components::{Icono, avatar, estado_vacio, icono, ios_nav, monto, soles},
        layout,
    },
};

#[derive(Deserialize)]
pub struct Filtro {
    grado: Option<String>,
    /// `1` hides deactivated students from the list and the totals.
    activos: Option<String>,
}

/// Message shared with a family (WhatsApp, SMS…) from the collections list;
/// a teacher gets it directly.
fn mensaje(s: &Saldo) -> String {
    if s.estudiante.es_profesor() {
        return format!(
            "Hola, {} {}, le saludamos del Kiosco del Valle. Tiene un saldo pendiente de S/ {}. ¡Gracias por su preferencia!",
            s.estudiante.nombres,
            s.estudiante.apellidos,
            monto(s.saldo)
        );
    }
    format!(
        "Hola, le saludamos del Kiosco del Valle. {} {} ({}) tiene un saldo pendiente de S/ {}. ¡Gracias por su preferencia!",
        s.estudiante.nombres,
        s.estudiante.apellidos,
        s.estudiante.grado(),
        monto(s.saldo)
    )
}

/// `/cobranza`: students with debt, highest first.
pub async fn index(
    State(state): State<AppState>,
    Query(filtro): Query<Filtro>,
) -> Result<Markup, AppError> {
    let grupo = Grupo::desde(filtro.grado.as_deref());
    let saldos = state.db.call(move |c| repository::saldos(c, grupo)).await?;
    let solo_activos = filtro.activos.as_deref() == Some("1");
    let deudores: Vec<&Saldo> = saldos
        .iter()
        .filter(|s| s.saldo > 0.005 && (!solo_activos || s.estudiante.esta_activo))
        .collect();
    // Deactivated students only matter while they owe.
    let al_dia = saldos
        .iter()
        .filter(|s| s.estudiante.esta_activo && s.saldo <= 0.005)
        .count();
    Ok(vista(&deudores, al_dia, grupo, solo_activos))
}

fn vista(deudores: &[&Saldo], al_dia: usize, grupo: Option<Grupo>, solo_activos: bool) -> Markup {
    let total: f64 = deudores.iter().map(|s| s.saldo).sum();
    let hoy = fechas::hoy();
    let pill = |href: String, etiqueta: &str, activo: bool| {
        html! { a href=(href) data-replace aria-current=[activo.then_some("page")] class=(if activo { "pill pill-active" } else { "pill" }) { (etiqueta) } }
    };

    // Filters live in the URL: each link keeps the other one.
    let ruta = |grado: Option<Grupo>, activos: bool| {
        let base = match grado {
            Some(g) => format!("/cobranza?grado={g}"),
            None => "/cobranza".to_owned(),
        };
        match (activos, grado) {
            (false, _) => base,
            (true, Some(_)) => format!("{base}&activos=1"),
            (true, None) => format!("{base}?activos=1"),
        }
    };

    layout::page(
        "Cobranza",
        None,
        html! {
            (ios_nav(("/", "Atrás"), "Cobranza", html! {}))
            main class="mx-auto max-w-2xl px-4 pt-4 pb-10 sm:pt-6 lg:max-w-4xl" {
                header class="mb-4 sm:mb-6" {
                    h1 class="text-[28px] leading-tight font-bold tracking-tight text-gray-900 sm:text-[34px]" { "Cobranza" }
                }
                div class="ios-card mb-4 p-4 sm:mb-6 sm:p-5" {
                    p class="text-[13px] font-semibold tracking-wide text-ios-gray uppercase" { "Total por cobrar" }
                    p class="mt-1 text-[32px] leading-none font-black text-ios-red tabular-nums sm:text-[36px]" { (soles(total)) }
                    div class="mt-3 flex flex-wrap gap-2" {
                        span class="badge inline-flex items-center gap-1.5 bg-gray-100 text-gray-700" { span class="h-1.5 w-1.5 rounded-full bg-ios-red" {} (deudores.len()) " con deuda" }
                        span class="badge inline-flex items-center gap-1.5 bg-gray-100 text-gray-700" { span class="h-1.5 w-1.5 rounded-full bg-ios-green" {} (al_dia) " al día" }
                    }
                }
                nav class="no-scrollbar -mx-4 mb-4 flex gap-2 overflow-x-auto px-4 pb-1 sm:mx-0 sm:mb-6 sm:px-1" aria-label="Filtrar por grado" data-tabs data-keep-scroll="grados" {
                    (pill(ruta(None, solo_activos), "Todos", grupo.is_none()))
                    @for g in Grupo::todos() {
                        (pill(ruta(Some(g), solo_activos), g.nombre(), grupo == Some(g)))
                    }
                }
                a href=(ruta(grupo, !solo_activos)) data-replace role="switch"
                    aria-checked=(solo_activos) aria-label="Solo activos"
                    class="group ios-card mb-4 flex min-h-11 items-center justify-between gap-3 px-4 py-2.5 sm:mb-6" {
                    span class="text-[15px] font-medium text-gray-900" { "Solo activos" }
                    // Drawn from aria-checked, so app.js can flip it on tap before the page arrives.
                    span class="relative inline-flex h-[31px] w-[51px] shrink-0 rounded-full bg-gray-300 transition-colors duration-200 group-aria-checked:bg-ios-green" {
                        span class="absolute top-[2px] left-[2px] h-[27px] w-[27px] translate-x-0 rounded-full bg-white shadow-md transition-transform duration-200 group-aria-checked:translate-x-5" {}
                    }
                }
                div class="ios-card" {
                    @if deudores.is_empty() {
                        (estado_vacio(Icono::Check, "Todo al día", "No hay estudiantes con saldo pendiente."))
                    } @else {
                        div class="divide-y divide-gray-100" {
                            @for s in deudores {
                                // Narrow screens: info on top, full-width actions below. `lg`+: one row.
                                article class="flex flex-col gap-3 p-4 lg:flex-row lg:items-center lg:gap-4" {
                                    div class="flex min-w-0 flex-1 items-center gap-3" {
                                        (avatar(&s.estudiante.apellidos, true))
                                        div class="min-w-0 flex-1" {
                                            p class="line-clamp-2 text-[16px] leading-tight font-semibold text-gray-900 lg:truncate" { (s.estudiante.nombre_completo()) }
                                            p class="mt-0.5 truncate text-[13px] text-ios-gray" {
                                                (s.estudiante.grado())
                                                @if !s.estudiante.esta_activo { " · " span class="font-semibold text-ios-red" { "Dado de baja" } }
                                            }
                                            p class="truncate text-[12px] text-gray-400" {
                                                @match s.ultimo_pago {
                                                    Some(fecha) => { "Último pago " (fechas::corta(fecha)) }
                                                    None => { "Sin pagos" }
                                                }
                                            }
                                        }
                                        span class="shrink-0 self-start text-[17px] font-bold text-gray-900 tabular-nums lg:self-center" { (soles(s.saldo)) }
                                    }
                                    div class="grid grid-cols-2 gap-2 lg:flex lg:shrink-0" {
                                        a href=(format!("{}&desde=cobranza", rutas::comprobante(s.estudiante.id, fechas::lunes_de(hoy), s.estudiante.grupo())))
                                            class="inline-flex min-h-11 items-center justify-center gap-1.5 rounded-xl border border-gray-200 bg-white px-3 text-[14px] font-medium text-gray-700 transition-colors hover:bg-gray-50 active:scale-95 lg:min-h-9"
                                            title="Ver comprobante" {
                                            (icono(Icono::Recibo, "h-4 w-4 text-gray-400")) "Comprobante"
                                        }
                                        button type="button" data-share-text=(mensaje(s))
                                            class="inline-flex min-h-11 items-center justify-center gap-1.5 rounded-xl border border-gray-200 bg-white px-3 text-[14px] font-semibold text-ios-blue transition-colors hover:bg-blue-50 active:scale-95 lg:min-h-9"
                                            title="Compartir con la familia" {
                                            (icono(Icono::Compartir, "h-4 w-4")) "Compartir"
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
