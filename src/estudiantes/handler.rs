use axum::{
    Form,
    extract::{Path, Query, State},
    response::Redirect,
};
use maud::{Markup, html};
use serde::Deserialize;

use super::{Estudiante, GRADOS, Grupo, repository};
use crate::{
    error::AppError,
    forms, rutas,
    state::AppState,
    templates::{
        components::{Icono, avatar, encabezado, estado_vacio, ios_nav, mensaje_flash},
        layout,
    },
};

#[derive(Deserialize)]
pub struct ListaQuery {
    grado: Option<String>,
    editar: Option<i64>,
    ok: Option<String>,
}

#[derive(Deserialize)]
pub struct EstudianteForm {
    nombres: String,
    apellidos: String,
    id_grado: String,
    /// Grade filter to return to after saving.
    filtro: Option<String>,
}

#[derive(Deserialize)]
pub struct EstadoForm {
    activo: u8,
    filtro: Option<String>,
}

struct DatosEstudiante {
    nombres: String,
    apellidos: String,
    grupo: Grupo,
}

fn validar(form: &EstudianteForm) -> Result<DatosEstudiante, AppError> {
    let grupo = Grupo::desde(Some(&form.id_grado))
        .ok_or_else(|| AppError::BadRequest("Selecciona un grado válido.".to_owned()))?;
    Ok(DatosEstudiante {
        nombres: forms::texto(&form.nombres, "Nombres", 100)?,
        apellidos: forms::texto(&form.apellidos, "Apellidos", 100)?,
        grupo,
    })
}

fn url_lista(filtro: Option<Grupo>, ok: &str) -> String {
    rutas::con_grado(format!("/estudiantes?ok={ok}"), filtro)
}

pub async fn listar(
    State(state): State<AppState>,
    Query(q): Query<ListaQuery>,
) -> Result<Markup, AppError> {
    let filtro = Grupo::desde(q.grado.as_deref());
    let estudiantes = state.db.call(|c| repository::todos(c)).await?;
    let visibles: Vec<&Estudiante> = estudiantes
        .iter()
        .filter(|e| filtro.is_none_or(|g| g.contiene(e)))
        .collect();
    Ok(vista(
        &visibles,
        filtro,
        q.editar,
        mensaje_flash(q.ok.as_deref()),
    ))
}

/// Another person (not `id`) with the same names in the same grade, or
/// among the teachers, ignoring case and spacing (decisions 2026-11-29 and
/// 2026-12-10).
fn repetido(
    c: &tokio_rusqlite::rusqlite::Connection,
    id: Option<i64>,
    d: &DatosEstudiante,
) -> tokio_rusqlite::rusqlite::Result<bool> {
    let (nombres, apellidos) = (forms::clave(&d.nombres), forms::clave(&d.apellidos));
    Ok(repository::todos(c)?.iter().any(|e| {
        Some(e.id) != id
            && d.grupo.contiene(e)
            && forms::clave(&e.nombres) == nombres
            && forms::clave(&e.apellidos) == apellidos
    }))
}

fn repetido_en(grupo: Grupo) -> AppError {
    let mensaje = match grupo {
        Grupo::Grado(_) => "Ya existe un estudiante con ese nombre en ese grado.",
        Grupo::Profesores => "Ya existe un profesor con ese nombre.",
    };
    AppError::BadRequest(mensaje.to_owned())
}

pub async fn crear(
    State(state): State<AppState>,
    Form(form): Form<EstudianteForm>,
) -> Result<Redirect, AppError> {
    let datos = validar(&form)?;
    let grupo = datos.grupo;
    let creado = state
        .db
        .call(move |c| {
            if repetido(c, None, &datos)? {
                return Ok::<_, tokio_rusqlite::rusqlite::Error>(false);
            }
            repository::insertar(c, &datos.nombres, &datos.apellidos, datos.grupo)?;
            Ok(true)
        })
        .await?;
    if !creado {
        return Err(repetido_en(grupo));
    }
    Ok(Redirect::to(&url_lista(
        Grupo::desde(form.filtro.as_deref()),
        "estudiante-creado",
    )))
}

pub async fn actualizar(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<EstudianteForm>,
) -> Result<Redirect, AppError> {
    let datos = validar(&form)?;
    let grupo = datos.grupo;
    let filas = state
        .db
        .call(move |c| {
            if repetido(c, Some(id), &datos)? {
                return Ok::<_, tokio_rusqlite::rusqlite::Error>(None);
            }
            repository::actualizar(c, id, &datos.nombres, &datos.apellidos, datos.grupo).map(Some)
        })
        .await?
        .ok_or_else(|| repetido_en(grupo))?;
    if filas == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Redirect::to(&url_lista(
        Grupo::desde(form.filtro.as_deref()),
        "estudiante-actualizado",
    )))
}

pub async fn cambiar_estado(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<EstadoForm>,
) -> Result<Redirect, AppError> {
    let activo = form.activo == 1;
    let filas = state
        .db
        .call(move |c| repository::cambiar_estado(c, id, activo))
        .await?;
    if filas == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Redirect::to(&url_lista(
        Grupo::desde(form.filtro.as_deref()),
        "estudiante-estado",
    )))
}

/// Grades, then «Profesor» (value `profesores`) instead of a grade.
fn opciones_grado(seleccionado: Option<Grupo>) -> Markup {
    html! {
        @for g in &GRADOS {
            option value=(g.id) selected[seleccionado == Some(Grupo::Grado(g.id))] { (g.nombre) }
        }
        option value=(Grupo::Profesores) selected[seleccionado == Some(Grupo::Profesores)] { "Profesor" }
    }
}

fn campo_filtro(filtro: Option<Grupo>) -> Markup {
    html! {
        @if let Some(grado) = filtro { input type="hidden" name="filtro" value=(grado); }
    }
}

fn fila(e: &Estudiante, filtro: Option<Grupo>) -> Markup {
    let editar = format!(
        "{}#e{}",
        rutas::con_grado(format!("/estudiantes?editar={}", e.id), filtro),
        e.id
    );
    html! {
        div class="flex items-center justify-between gap-2 p-4 transition-colors hover:bg-gray-50" {
            div class="flex min-w-0 items-center gap-4" {
                (avatar(&e.apellidos, e.esta_activo))
                div class="min-w-0" {
                    p class=(if e.esta_activo { "truncate text-[17px] leading-tight font-semibold text-gray-900" } else { "truncate text-[17px] leading-tight font-semibold text-gray-400 line-through" }) {
                        (e.nombre_completo())
                    }
                    p class="text-[15px] font-medium text-ios-gray" { (e.grado()) }
                }
            }
            div class="flex shrink-0 items-center gap-1" {
                a href=(editar) data-replace class="btn-text text-ios-blue hover:bg-blue-50" { "Editar" }
                form method="post" action=(format!("/estudiantes/{}/estado", e.id))
                    data-confirm=[e.esta_activo.then(|| format!("¿Desactivar a {}?", e.nombres))] {
                    input type="hidden" name="activo" value=(if e.esta_activo { "0" } else { "1" });
                    (campo_filtro(filtro))
                    @if e.esta_activo {
                        button type="submit" class="btn-text text-ios-red hover:bg-red-50" { "Bajar" }
                    } @else {
                        button type="submit" class="btn-text text-ios-green hover:bg-green-50" { "Activar" }
                    }
                }
            }
        }
    }
}

fn fila_edicion(e: &Estudiante, filtro: Option<Grupo>) -> Markup {
    let cancelar = match filtro {
        Some(g) => format!("/estudiantes?grado={g}"),
        None => "/estudiantes".to_owned(),
    };
    html! {
        div class="border-l-4 border-ios-blue bg-[#f9f9f9] p-5" {
            form method="post" action=(format!("/estudiantes/{}", e.id)) class="space-y-4" {
                (campo_filtro(filtro))
                div class="grid grid-cols-1 gap-4 sm:grid-cols-2" {
                    label class="block rounded-xl border border-gray-200 bg-white p-3 shadow-sm" {
                        span class="mb-1 block text-[12px] font-bold text-gray-400 uppercase" { "Apellidos" }
                        input type="text" name="apellidos" value=(e.apellidos) required maxlength="100" autofocus
                            class="w-full border-none bg-transparent p-0 text-[17px] font-medium text-gray-900";
                    }
                    label class="block rounded-xl border border-gray-200 bg-white p-3 shadow-sm" {
                        span class="mb-1 block text-[12px] font-bold text-gray-400 uppercase" { "Nombres" }
                        input type="text" name="nombres" value=(e.nombres) required maxlength="100"
                            class="w-full border-none bg-transparent p-0 text-[17px] font-medium text-gray-900";
                    }
                }
                label class="block rounded-xl border border-gray-200 bg-white p-3 shadow-sm" {
                    span class="mb-1 block text-[12px] font-bold text-gray-400 uppercase" { "Grado" }
                    select name="id_grado" required class="w-full appearance-none border-none bg-transparent p-0 text-[17px] font-medium text-gray-900" {
                        (opciones_grado(e.grupo()))
                    }
                }
                div class="flex gap-3" {
                    button type="submit" class="flex-1 rounded-xl bg-ios-blue py-3 font-bold text-white shadow-md transition-all active:scale-95" { "Guardar Cambios" }
                    a href=(cancelar) data-replace class="rounded-xl border border-gray-200 bg-white px-6 py-3 font-semibold text-gray-600 transition-all active:scale-95" { "Cancelar" }
                }
            }
        }
    }
}

fn vista(
    estudiantes: &[&Estudiante],
    filtro: Option<Grupo>,
    editar: Option<i64>,
    flash: Option<&str>,
) -> Markup {
    let pill = |href: String, etiqueta: &str, activo: bool| {
        html! { a href=(href) class=(if activo { "pill pill-active" } else { "pill" }) { (etiqueta) } }
    };
    layout::page(
        "Estudiantes",
        flash,
        html! {
            (ios_nav(("/", "Atrás"), "Configuración", html! {}))
            main class="mx-auto max-w-2xl px-4 pt-8 pb-10 lg:max-w-6xl" {
                (encabezado("Estudiantes", "Gestión de alumnos por grado y profesores"))
                div class="items-start lg:grid lg:grid-cols-12 lg:gap-10" {
                    aside class="mb-10 lg:sticky lg:top-24 lg:col-span-5" {
                        h3 class="section-title" { "Nuevo registro" }
                        div class="ios-card rounded-[32px]" {
                            form method="post" action="/estudiantes" autocomplete="off" class="divide-y divide-gray-100" {
                                (campo_filtro(filtro))
                                div class="ios-row" {
                                    label for="new-last" class="ios-label w-20" { "Apellidos" }
                                    input id="new-last" type="text" name="apellidos" placeholder="Ej. Bazán" required maxlength="100" class="ios-input";
                                }
                                div class="ios-row" {
                                    label for="new-first" class="ios-label w-20" { "Nombres" }
                                    input id="new-first" type="text" name="nombres" placeholder="Ej. Fernando" required maxlength="100" class="ios-input";
                                }
                                div class="ios-row" {
                                    label for="new-grade" class="ios-label w-20" { "Grado" }
                                    select id="new-grade" name="id_grado" required class="ios-input appearance-none font-bold text-ios-blue" {
                                        (opciones_grado(filtro.or(Some(Grupo::Grado(GRADOS[0].id)))))
                                    }
                                }
                                div class="bg-gray-50/50 p-4" {
                                    button type="submit" class="btn-ios" { "Registrar" }
                                }
                            }
                        }
                    }
                    section class="lg:col-span-7" {
                        div class="mb-3 flex items-center justify-between px-4" {
                            h3 class="text-[13px] font-bold tracking-wide text-ios-gray uppercase" { "Listado general" }
                            span class="badge bg-indigo-50 text-indigo-600" { (estudiantes.len()) " total" }
                        }
                        nav class="no-scrollbar mb-6 flex gap-2 overflow-x-auto px-1 pb-1" aria-label="Filtrar por grado" {
                            (pill("/estudiantes".to_owned(), "Todos", filtro.is_none()))
                            @for g in Grupo::todos() {
                                (pill(format!("/estudiantes?grado={g}"), g.nombre(), filtro == Some(g)))
                            }
                        }
                        div class="ios-card rounded-[32px]" {
                            @if estudiantes.is_empty() {
                                (estado_vacio(Icono::Estudiantes, "Sin alumnos", "Comienza agregando estudiantes en el panel lateral."))
                            } @else {
                                div class="divide-y divide-gray-100" {
                                    @for e in estudiantes {
                                        div id=(format!("e{}", e.id)) class="scroll-mt-24" {
                                            @if editar == Some(e.id) { (fila_edicion(e, filtro)) } @else { (fila(e, filtro)) }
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
