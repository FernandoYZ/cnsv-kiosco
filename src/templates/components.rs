//! Reusable HTML pieces of the iOS-inspired design.

use chrono::NaiveDate;
use maud::{Markup, PreEscaped, html};

use crate::fechas;

/// Every icon is a Solar Icon Set drawing by 480 Design (CC BY 4.0, credited in
/// the README), copied unchanged from https://api.iconify.design/solar/<name>.svg.
#[derive(Clone, Copy)]
pub enum Icono {
    Estudiantes,
    Productos,
    Registro,
    Recibo,
    Inicio,
    ChevronIzquierda,
    ChevronDerecha,
    Buscar,
    Persona,
    Check,
    Dinero,
    Portapapeles,
    Alerta,
    Compartir,
    Copiar,
    Salir,
    Calculadora,
    Campana,
}

fn trazos(icono: Icono) -> &'static str {
    match icono {
        Icono::Estudiantes => {
            r#"<path d="M15.5 7.5C15.5 9.433 13.933 11 12 11C10.067 11 8.5 9.433 8.5 7.5C8.5 5.567 10.067 4 12 4C13.933 4 15.5 5.567 15.5 7.5Z" fill="currentColor"/><path opacity="0.4" d="M19.5 7.5C19.5 8.88071 18.3807 10 17 10C15.6193 10 14.5 8.88071 14.5 7.5C14.5 6.11929 15.6193 5 17 5C18.3807 5 19.5 6.11929 19.5 7.5Z" fill="currentColor"/><path opacity="0.4" d="M4.5 7.5C4.5 8.88071 5.61929 10 7 10C8.38071 10 9.5 8.88071 9.5 7.5C9.5 6.11929 8.38071 5 7 5C5.61929 5 4.5 6.11929 4.5 7.5Z" fill="currentColor"/><path d="M18 16.5C18 18.433 15.3137 20 12 20C8.68629 20 6 18.433 6 16.5C6 14.567 8.68629 13 12 13C15.3137 13 18 14.567 18 16.5Z" fill="currentColor"/><path opacity="0.4" d="M22 16.5C22 17.8807 20.2091 19 18 19C15.7909 19 14 17.8807 14 16.5C14 15.1193 15.7909 14 18 14C20.2091 14 22 15.1193 22 16.5Z" fill="currentColor"/><path opacity="0.4" d="M2 16.5C2 17.8807 3.79086 19 6 19C8.20914 19 10 17.8807 10 16.5C10 15.1193 8.20914 14 6 14C3.79086 14 2 15.1193 2 16.5Z" fill="currentColor"/>"#
        }
        Icono::Productos => {
            r#"<path d="M8.42229 20.6181C10.1779 21.5395 11.0557 22.0001 12 22.0001V12.0001L2.63802 7.07275C2.62423 7.09491 2.6107 7.11727 2.5974 7.13986C2 8.15436 2 9.41678 2 11.9416V12.0586C2 14.5834 2 15.8459 2.5974 16.8604C3.19479 17.8749 4.27063 18.4395 6.42229 19.5686L8.42229 20.6181Z" fill="currentColor"/><path opacity="0.7" d="M17.5774 4.43152L15.5774 3.38197C13.8218 2.46066 12.944 2 11.9997 2C11.0554 2 10.1776 2.46066 8.42197 3.38197L6.42197 4.43152C4.31821 5.53552 3.24291 6.09982 2.6377 7.07264L11.9997 12L21.3617 7.07264C20.7564 6.09982 19.6811 5.53552 17.5774 4.43152Z" fill="currentColor"/><path opacity="0.5" d="M21.4026 7.13986C21.3893 7.11727 21.3758 7.09491 21.362 7.07275L12 12.0001V22.0001C12.9443 22.0001 13.8221 21.5395 15.5777 20.6181L17.5777 19.5686C19.7294 18.4395 20.8052 17.8749 21.4026 16.8604C22 15.8459 22 14.5834 22 12.0586V11.9416C22 9.41678 22 8.15436 21.4026 7.13986Z" fill="currentColor"/>"#
        }
        Icono::Registro => {
            r#"<path opacity="0.5" d="M3 10C3 6.22876 3 4.34315 4.17157 3.17157C5.34315 2 7.22876 2 11 2H13C16.7712 2 18.6569 2 19.8284 3.17157C21 4.34315 21 6.22876 21 10V14C21 17.7712 21 19.6569 19.8284 20.8284C18.6569 22 16.7712 22 13 22H11C7.22876 22 5.34315 22 4.17157 20.8284C3 19.6569 3 17.7712 3 14V10Z" fill="currentColor"/><path fill-rule="evenodd" clip-rule="evenodd" d="M7.25 9C7.25 8.58579 7.58579 8.25 8 8.25H14.5C14.9142 8.25 15.25 8.58579 15.25 9C15.25 9.41421 14.9142 9.75 14.5 9.75H8C7.58579 9.75 7.25 9.41421 7.25 9ZM7.25 13C7.25 12.5858 7.58579 12.25 8 12.25H11C11.4142 12.25 11.75 12.5858 11.75 13C11.75 13.4142 11.4142 13.75 11 13.75H8C7.58579 13.75 7.25 13.4142 7.25 13ZM7.25 17C7.25 16.5858 7.58579 16.25 8 16.25H9.5C9.91421 16.25 10.25 16.5858 10.25 17C10.25 17.4142 9.91421 17.75 9.5 17.75H8C7.58579 17.75 7.25 17.4142 7.25 17Z" fill="currentColor"/>"#
        }
        Icono::Recibo => {
            r#"<path fill="currentColor" d="M7.24502 2H16.755C17.9139 2 18.4933 2 18.9606 2.16261C19.8468 2.47096 20.5425 3.18719 20.842 4.09946C21 4.58055 21 5.17705 21 6.37006V20.3742C21 21.2324 20.015 21.6878 19.3919 21.1176C19.0258 20.7826 18.4742 20.7826 18.1081 21.1176L17.625 21.5597C16.9834 22.1468 16.0166 22.1468 15.375 21.5597C14.7334 20.9726 13.7666 20.9726 13.125 21.5597C12.4834 22.1468 11.5166 22.1468 10.875 21.5597C10.2334 20.9726 9.26659 20.9726 8.625 21.5597C7.98341 22.1468 7.01659 22.1468 6.375 21.5597L5.8919 21.1176C5.52583 20.7826 4.97417 20.7826 4.6081 21.1176C3.985 21.6878 3 21.2324 3 20.3742V6.37006C3 5.17705 3 4.58055 3.15795 4.09946C3.45748 3.18719 4.15322 2.47096 5.03939 2.16261C5.50671 2 6.08614 2 7.24502 2Z" opacity=".5"/><path fill="currentColor" d="M7 6.75C6.58579 6.75 6.25 7.08579 6.25 7.5C6.25 7.91421 6.58579 8.25 7 8.25H7.5C7.91421 8.25 8.25 7.91421 8.25 7.5C8.25 7.08579 7.91421 6.75 7.5 6.75H7Z"/><path fill="currentColor" d="M10.5 6.75C10.0858 6.75 9.75 7.08579 9.75 7.5C9.75 7.91421 10.0858 8.25 10.5 8.25H17C17.4142 8.25 17.75 7.91421 17.75 7.5C17.75 7.08579 17.4142 6.75 17 6.75H10.5Z"/><path fill="currentColor" d="M7 10.25C6.58579 10.25 6.25 10.5858 6.25 11C6.25 11.4142 6.58579 11.75 7 11.75H7.5C7.91421 11.75 8.25 11.4142 8.25 11C8.25 10.5858 7.91421 10.25 7.5 10.25H7Z"/><path fill="currentColor" d="M10.5 10.25C10.0858 10.25 9.75 10.5858 9.75 11C9.75 11.4142 10.0858 11.75 10.5 11.75H17C17.4142 11.75 17.75 11.4142 17.75 11C17.75 10.5858 17.4142 10.25 17 10.25H10.5Z"/><path fill="currentColor" d="M7 13.75C6.58579 13.75 6.25 14.0858 6.25 14.5C6.25 14.9142 6.58579 15.25 7 15.25H7.5C7.91421 15.25 8.25 14.9142 8.25 14.5C8.25 14.0858 7.91421 13.75 7.5 13.75H7Z"/><path fill="currentColor" d="M10.5 13.75C10.0858 13.75 9.75 14.0858 9.75 14.5C9.75 14.9142 10.0858 15.25 10.5 15.25H17C17.4142 15.25 17.75 14.9142 17.75 14.5C17.75 14.0858 17.4142 13.75 17 13.75H10.5Z"/>"#
        }
        Icono::Inicio => {
            r#"<path d="M13.1061 22H10.8939C7.44737 22 5.72409 22 4.54903 20.9882C3.37396 19.9764 3.13025 18.2827 2.64284 14.8952L2.36407 12.9579C1.98463 10.3208 1.79491 9.00229 2.33537 7.87495C2.87583 6.7476 4.02619 6.06234 6.32691 4.69181L7.71175 3.86687C9.80104 2.62229 10.8457 2 12 2C13.1543 2 14.199 2.62229 16.2882 3.86687L17.6731 4.69181C19.9738 6.06234 21.1242 6.7476 21.6646 7.87495C22.2051 9.00229 22.0154 10.3208 21.6359 12.9579L21.3572 14.8952C20.8697 18.2827 20.626 19.9764 19.451 20.9882C18.2759 22 16.5526 22 13.1061 22ZM8.39757 15.5532C8.64423 15.2204 9.11395 15.1506 9.44671 15.3973C10.1751 15.9371 11.0542 16.2498 12.0001 16.2498C12.946 16.2498 13.8251 15.9371 14.5535 15.3973C14.8863 15.1506 15.356 15.2204 15.6026 15.5532C15.8493 15.8859 15.7795 16.3557 15.4467 16.6023C14.4743 17.3231 13.2851 17.7498 12.0001 17.7498C10.7151 17.7498 9.5259 17.3231 8.55349 16.6023C8.22072 16.3557 8.15092 15.8859 8.39757 15.5532Z" fill-rule="evenodd" clip-rule="evenodd" fill="currentColor"/>"#
        }
        Icono::ChevronIzquierda => {
            r#"<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M15 5L9 12L15 19"/>"#
        }
        Icono::ChevronDerecha => {
            r#"<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M9 5L15 12L9 19"/>"#
        }
        Icono::Buscar => {
            r#"<g fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="1.5"><circle cx="11.5" cy="11.5" r="9.5"/><path d="M18.2168 18.2178L21.9994 22.0004"/></g>"#
        }
        Icono::Persona => {
            r#"<circle cx="12" cy="6" r="4" fill="currentColor"/><path fill="currentColor" d="M20 17.5C20 19.9853 20 22 12 22C4 22 4 19.9853 4 17.5C4 15.0147 7.58172 13 12 13C16.4183 13 20 15.0147 20 17.5Z" opacity=".5"/>"#
        }
        Icono::Check => {
            r#"<path fill="currentColor" d="M18.4697 6.46967C18.7626 6.17678 19.2373 6.17678 19.5302 6.46967C19.8231 6.76256 19.8231 7.23732 19.5302 7.53022L9.53022 17.5302C9.23732 17.8231 8.76256 17.8231 8.46967 17.5302L4.46967 13.5302C4.17678 13.2373 4.17678 12.7626 4.46967 12.4697C4.76256 12.1768 5.23732 12.1768 5.53022 12.4697L8.99994 15.9394L18.4697 6.46967Z"/>"#
        }
        Icono::Dinero => {
            r#"<path d="M12 22C17.5228 22 22 17.5228 22 12C22 6.47715 17.5228 2 12 2C6.47715 2 2 6.47715 2 12C2 17.5228 6.47715 22 12 22ZM12.75 6C12.75 5.58579 12.4142 5.25 12 5.25C11.5858 5.25 11.25 5.58579 11.25 6V6.31673C9.61957 6.60867 8.25 7.83361 8.25 9.5C8.25 11.4172 10.0628 12.75 12 12.75C13.3765 12.75 14.25 13.6557 14.25 14.5C14.25 15.3443 13.3765 16.25 12 16.25C10.6235 16.25 9.75 15.3443 9.75 14.5C9.75 14.0858 9.41421 13.75 9 13.75C8.58579 13.75 8.25 14.0858 8.25 14.5C8.25 16.1664 9.61957 17.3913 11.25 17.6833V18C11.25 18.4142 11.5858 18.75 12 18.75C12.4142 18.75 12.75 18.4142 12.75 18V17.6833C14.3804 17.3913 15.75 16.1664 15.75 14.5C15.75 12.5828 13.9372 11.25 12 11.25C10.6235 11.25 9.75 10.3443 9.75 9.5C9.75 8.65573 10.6235 7.75 12 7.75C13.3765 7.75 14.25 8.65573 14.25 9.5C14.25 9.91421 14.5858 10.25 15 10.25C15.4142 10.25 15.75 9.91421 15.75 9.5C15.75 7.83361 14.3804 6.60867 12.75 6.31673V6Z" fill-rule="evenodd" clip-rule="evenodd" fill="currentColor"/>"#
        }
        Icono::Portapapeles => {
            r#"<path fill="currentColor" d="M21 15.9983V9.99826C21 7.16983 21 5.75562 20.1213 4.87694C19.3529 4.10856 18.175 4.01211 16 4H8C5.82497 4.01211 4.64706 4.10856 3.87868 4.87694C3 5.75562 3 7.16983 3 9.99826V15.9983C3 18.8267 3 20.2409 3.87868 21.1196C4.75736 21.9983 6.17157 21.9983 9 21.9983H15C17.8284 21.9983 19.2426 21.9983 20.1213 21.1196C21 20.2409 21 18.8267 21 15.9983Z" opacity=".5"/><path fill="currentColor" d="M7.5 16.75C7.91421 16.75 8.25 17.0858 8.25 17.5C8.25 17.9142 7.91421 18.25 7.5 18.25H7C6.58579 18.25 6.25 17.9142 6.25 17.5C6.25 17.0858 6.58579 16.75 7 16.75H7.5Z"/><path fill="currentColor" d="M17 16.75C17.4142 16.75 17.75 17.0858 17.75 17.5C17.75 17.9142 17.4142 18.25 17 18.25H10.5C10.0858 18.25 9.75 17.9142 9.75 17.5C9.75 17.0858 10.0858 16.75 10.5 16.75H17Z"/><path fill="currentColor" d="M7.5 13.25C7.91421 13.25 8.25 13.5858 8.25 14C8.25 14.4142 7.91421 14.75 7.5 14.75H7C6.58579 14.75 6.25 14.4142 6.25 14C6.25 13.5858 6.58579 13.25 7 13.25H7.5Z"/><path fill="currentColor" d="M17 13.25C17.4142 13.25 17.75 13.5858 17.75 14C17.75 14.4142 17.4142 14.75 17 14.75H10.5C10.0858 14.75 9.75 14.4142 9.75 14C9.75 13.5858 10.0858 13.25 10.5 13.25H17Z"/><path fill="currentColor" d="M7.5 9.75C7.91421 9.75 8.25 10.0858 8.25 10.5C8.25 10.9142 7.91421 11.25 7.5 11.25H7C6.58579 11.25 6.25 10.9142 6.25 10.5C6.25 10.0858 6.58579 9.75 7 9.75H7.5Z"/><path fill="currentColor" d="M17 9.75C17.4142 9.75 17.75 10.0858 17.75 10.5C17.75 10.9142 17.4142 11.25 17 11.25H10.5C10.0858 11.25 9.75 10.9142 9.75 10.5C9.75 10.0858 10.0858 9.75 10.5 9.75H17Z"/><path fill="currentColor" d="M14.5 2C15.3284 2 16 2.67157 16 3.5V4.5C16 5.32843 15.3284 6 14.5 6H9.5C8.67157 6 8 5.32843 8 4.5V3.5C8 2.67157 8.67157 2 9.5 2H14.5Z"/>"#
        }
        Icono::Alerta => {
            r#"<path fill="currentColor" d="M22 12C22 6.47715 17.5228 2 12 2C6.47715 2 2 6.47715 2 12C2 17.5228 6.47715 22 12 22C17.5228 22 22 17.5228 22 12Z" opacity=".5"/><path fill="currentColor" d="M12 6.25C12.4142 6.25 12.75 6.58579 12.75 7V13C12.75 13.4142 12.4142 13.75 12 13.75C11.5858 13.75 11.25 13.4142 11.25 13V7C11.25 6.58579 11.5858 6.25 12 6.25Z"/><path fill="currentColor" d="M12 17C12.5523 17 13 16.5523 13 16C13 15.4477 12.5523 15 12 15C11.4477 15 11 15.4477 11 16C11 16.5523 11.4477 17 12 17Z"/>"#
        }
        Icono::Compartir => {
            r#"<g fill="currentColor" fill-rule="evenodd" clip-rule="evenodd"><path d="M3 14.25C3.41421 14.25 3.75 14.5858 3.75 15C3.75 16.4354 3.75159 17.4365 3.85315 18.1919C3.9518 18.9257 4.13225 19.3142 4.40901 19.591C4.68577 19.8678 5.07435 20.0482 5.80812 20.1469C6.56347 20.2484 7.56459 20.25 9 20.25H15C16.4354 20.25 17.4365 20.2484 18.1919 20.1469C18.9257 20.0482 19.3142 19.8678 19.591 19.591C19.8678 19.3142 20.0482 18.9257 20.1469 18.1919C20.2484 17.4365 20.25 16.4354 20.25 15C20.25 14.5858 20.5858 14.25 21 14.25C21.4142 14.25 21.75 14.5858 21.75 15V15.0549C21.75 16.4225 21.75 17.5248 21.6335 18.3918C21.5125 19.2919 21.2536 20.0497 20.6517 20.6516C20.0497 21.2536 19.2919 21.5125 18.3918 21.6335C17.5248 21.75 16.4225 21.75 15.0549 21.75H8.94513C7.57754 21.75 6.47522 21.75 5.60825 21.6335C4.70814 21.5125 3.95027 21.2536 3.34835 20.6517C2.74643 20.0497 2.48754 19.2919 2.36652 18.3918C2.24996 17.5248 2.24998 16.4225 2.25 15.0549C2.25 15.0366 2.25 15.0183 2.25 15C2.25 14.5858 2.58579 14.25 3 14.25Z" opacity=".5"/><path d="M12 2.25C12.2106 2.25 12.4114 2.33852 12.5535 2.49392L16.5535 6.86892C16.833 7.17462 16.8118 7.64902 16.5061 7.92852C16.2004 8.20802 15.726 8.18678 15.4465 7.88108L12.75 4.9318V16C12.75 16.4142 12.4142 16.75 12 16.75C11.5858 16.75 11.25 16.4142 11.25 16V4.9318L8.55353 7.88108C8.27403 8.18678 7.79963 8.20802 7.49393 7.92852C7.18823 7.64902 7.16698 7.17462 7.44648 6.86892L11.4465 2.49392C11.5886 2.33852 11.7894 2.25 12 2.25Z"/></g>"#
        }
        Icono::Copiar => {
            r#"<g fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5"><rect x="9" y="9" width="12" height="12" rx="3"/><path d="M15 9V7a3 3 0 0 0-3-3H6a3 3 0 0 0-3 3v6a3 3 0 0 0 3 3h3"/></g>"#
        }
        Icono::Salir => {
            r#"<path d="M12.75 2C12.75 1.58579 12.4142 1.25 12 1.25C11.5858 1.25 11.25 1.58579 11.25 2V6C11.25 6.41421 11.5858 6.75 12 6.75C12.4142 6.75 12.75 6.41421 12.75 6V2Z" fill="currentColor"/><path d="M8.7919 4.39692C9.17345 4.23571 9.35208 3.79571 9.19087 3.41416C9.02966 3.0326 8.58966 2.85398 8.2081 3.01519C4.70832 4.49386 2.25 7.95905 2.25 12.0001C2.25 17.3849 6.61522 21.7501 12 21.7501C17.3848 21.7501 21.75 17.3849 21.75 12.0001C21.75 7.95905 19.2917 4.49386 15.7919 3.01519C15.4103 2.85398 14.9703 3.0326 14.8091 3.41416C14.6479 3.79571 14.8265 4.23571 15.2081 4.39692C18.1722 5.64927 20.25 8.58293 20.25 12.0001C20.25 16.5565 16.5563 20.2501 12 20.2501C7.44365 20.2501 3.75 16.5565 3.75 12.0001C3.75 8.58293 5.82779 5.64927 8.7919 4.39692Z" fill="currentColor"/>"#
        }
        Icono::Campana => {
            r#"<path fill="currentColor" d="M18.75 9.71v.7c0 .85.24 1.67.7 2.37l1.12 1.75c1.03 1.6.24 3.77-1.55 4.28a25.5 25.5 0 0 1-14.04 0c-1.79-.51-2.58-2.68-1.55-4.28l1.12-1.75c.46-.7.7-1.52.7-2.37v-.7C5.25 5.85 8.27 2.75 12 2.75s6.75 3.1 6.75 6.96Z" opacity=".5"/><path fill="currentColor" d="M7.5 19.24c.65 1.74 2.4 3.01 4.5 3.01s3.85-1.27 4.5-3.01c-2.99.56-6.01.56-9 0Z"/>"#
        }
        Icono::Calculadora => {
            r#"<path d="M12 22C7.28595 22 4.92893 22 3.46447 20.5355C2 19.0711 2 16.714 2 12C2 7.28595 2 4.92893 3.46447 3.46447C4.92893 2 7.28595 2 12 2C16.714 2 19.0711 2 20.5355 3.46447C22 4.92893 22 7.28595 22 12C22 16.714 22 19.0711 20.5355 20.5355C19.0711 22 16.714 22 12 22ZM8.75 6.49998C8.75 6.08576 8.41421 5.74998 8 5.74998C7.58579 5.74998 7.25 6.08576 7.25 6.49998L7.25 7.74999H6C5.58579 7.74999 5.25 8.08578 5.25 8.49999C5.25 8.91421 5.58579 9.24999 6 9.24999L7.25 9.24999V10.5C7.25 10.9142 7.58579 11.25 8 11.25C8.41421 11.25 8.75 10.9142 8.75 10.5V9.24999H10C10.4142 9.24999 10.75 8.91421 10.75 8.49999C10.75 8.08578 10.4142 7.74999 10 7.74999H8.75L8.75 6.49998ZM14 7.74998C13.5858 7.74998 13.25 8.08576 13.25 8.49998C13.25 8.91419 13.5858 9.24998 14 9.24998H18C18.4142 9.24998 18.75 8.91419 18.75 8.49998C18.75 8.08576 18.4142 7.74998 18 7.74998H14ZM14 13.75C13.5858 13.75 13.25 14.0858 13.25 14.5C13.25 14.9142 13.5858 15.25 14 15.25H18C18.4142 15.25 18.75 14.9142 18.75 14.5C18.75 14.0858 18.4142 13.75 18 13.75H14ZM7.03033 13.9697C6.73744 13.6768 6.26256 13.6768 5.96967 13.9697C5.67678 14.2626 5.67678 14.7374 5.96967 15.0303L6.93935 16L5.96968 16.9697C5.67679 17.2626 5.67679 17.7374 5.96968 18.0303C6.26258 18.3232 6.73745 18.3232 7.03034 18.0303L8.00001 17.0607L8.96966 18.0303C9.26255 18.3232 9.73742 18.3232 10.0303 18.0303C10.3232 17.7374 10.3232 17.2626 10.0303 16.9697L9.06067 16L10.0303 15.0303C10.3232 14.7374 10.3232 14.2626 10.0303 13.9697C9.73744 13.6768 9.26256 13.6768 8.96967 13.9697L8.00001 14.9393L7.03033 13.9697ZM14 16.75C13.5858 16.75 13.25 17.0858 13.25 17.5C13.25 17.9142 13.5858 18.25 14 18.25H18C18.4142 18.25 18.75 17.9142 18.75 17.5C18.75 17.0858 18.4142 16.75 18 16.75H14Z" fill-rule="evenodd" clip-rule="evenodd" fill="currentColor"/>"#
        }
    }
}

pub fn icono(icono: Icono, clase: &str) -> Markup {
    html! {
        svg class=(clase) fill="none" viewBox="0 0 24 24" aria-hidden="true" { (PreEscaped(trazos(icono))) }
    }
}

/// `1,234.50` (no currency symbol): thousands separated by commas, rounded to
/// cents and never `-0.00`.
pub fn monto(valor: f64) -> String {
    let campo = monto_campo(valor);
    let (signo, sin_signo) = match campo.strip_prefix('-') {
        Some(resto) => ("-", resto),
        None => ("", campo.as_str()),
    };
    let (enteros, centimos) = sin_signo.split_once('.').unwrap_or((sin_signo, "00"));
    let mut agrupado = String::with_capacity(enteros.len() + enteros.len() / 3);
    for (i, digito) in enteros.chars().enumerate() {
        if i > 0 && (enteros.len() - i) % 3 == 0 {
            agrupado.push(',');
        }
        agrupado.push(digito);
    }
    format!("{signo}{agrupado}.{centimos}")
}

/// `1500.00`: a value for `<input type="number">`, which rejects thousands
/// separators. Rounded to cents and never `-0.00`.
pub fn monto_campo(valor: f64) -> String {
    let redondeado = (valor * 100.0).round() / 100.0;
    let redondeado = if redondeado == 0.0 { 0.0 } else { redondeado };
    format!("{redondeado:.2}")
}

/// `S/ 12.50`
pub fn soles(valor: f64) -> String {
    format!("S/ {}", monto(valor))
}

pub fn es_cero(valor: f64) -> bool {
    (valor * 100.0).round() == 0.0
}

/// A negative balance is money in the student's favor (they paid more than
/// they consumed); it is shown as a positive amount labelled «a favor».
pub fn a_favor(valor: f64) -> bool {
    (valor * 100.0).round() < 0.0
}

/// Balance as `S/ 12.50`, or `S/ 2.00 a favor` when it is negative. `apilado`
/// puts «a favor» on its own line (narrow table cells).
pub fn saldo(valor: f64, apilado: bool) -> Markup {
    html! {
        @if a_favor(valor) {
            (soles(-valor))
            @if apilado {
                span class="block text-[10px] font-semibold uppercase" { "a favor" }
            } @else {
                " " span class="text-[0.75em] font-semibold" { "a favor" }
            }
        } @else {
            (soles(valor))
        }
    }
}

/// Sticky top bar: back link, centered title and an optional right slot.
pub fn ios_nav(atras: (&str, &str), titulo: &str, derecha: Markup) -> Markup {
    html! {
        nav class="ios-nav" {
            div class="mx-auto flex max-w-2xl items-center justify-between gap-3 lg:max-w-6xl" {
                a href=(atras.0) class="ios-link shrink-0" {
                    (icono(Icono::ChevronIzquierda, "-ml-2 h-6 w-6"))
                    span class="text-[17px] font-medium" { (atras.1) }
                }
                h2 class="truncate text-[17px] font-semibold" { (titulo) }
                div class="flex min-w-12 shrink-0 justify-end" { (derecha) }
            }
        }
    }
}

/// Large page title with grey subtitle.
pub fn encabezado(titulo: &str, subtitulo: &str) -> Markup {
    html! {
        header class="mb-6 sm:mb-8" {
            h1 class="text-[28px] leading-tight font-bold tracking-tight text-gray-900 sm:text-[34px]" { (titulo) }
            p class="mt-1 text-[15px] font-medium text-ios-gray sm:text-[17px]" { (subtitulo) }
        }
    }
}

pub fn estado_vacio(icono_vacio: Icono, titulo: &str, texto: &str) -> Markup {
    html! {
        div class="px-6 py-16 text-center sm:py-20" {
            div class="mx-auto mb-4 flex h-20 w-20 items-center justify-center rounded-full bg-ios-bg" {
                (icono(icono_vacio, "h-10 w-10 text-ios-gray-light"))
            }
            h3 class="text-[19px] font-bold text-gray-900" { (titulo) }
            p class="mx-auto mt-2 max-w-[260px] text-[15px] text-ios-gray" { (texto) }
        }
    }
}

/// First letter of the surname inside a circle.
pub fn avatar(texto: &str, activo: bool) -> Markup {
    let inicial: String = texto
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    html! {
        div class=(if activo { "avatar" } else { "avatar bg-gray-100 text-gray-400 opacity-50" }) { (inicial) }
    }
}

/// Reminder to record today's consumption (see `consumos::service::recordar_registro`).
/// `enlace` adds a button to the registration screen; `None` on that screen itself.
pub fn recordatorio_registro(enlace: Option<&str>) -> Markup {
    html! {
        aside data-recordatorio-registro
            class="mb-6 flex flex-wrap items-center gap-x-4 gap-y-3 rounded-3xl border border-amber-200 bg-amber-50 px-5 py-4 print:hidden" {
            div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-2xl bg-amber-100 text-amber-600" {
                (icono(Icono::Alerta, "h-6 w-6"))
            }
            div class="min-w-48 flex-1" {
                p class="text-[15px] font-bold text-gray-900" { "Aún no hay consumos registrados hoy" }
                p class="text-[13px] font-medium text-amber-800" { "Registra lo que consumieron los estudiantes." }
            }
            @if let Some(href) = enlace {
                a href=(href) class="w-full shrink-0 rounded-xl bg-amber-500 px-4 py-2.5 text-center text-[13px] font-bold text-white shadow-sm transition-transform active:scale-95 sm:w-auto" {
                    "Registrar ahora"
                }
            }
        }
    }
}

/// Push reminder switch on the Registro. Rendered hidden: `app.js` shows it
/// only where the browser supports push, in the state that applies (offer to
/// turn it on, or say it is on with a way to turn it off).
pub fn activar_notificaciones(clave_publica: &str) -> Markup {
    html! {
        section hidden data-notificaciones data-clave=(clave_publica)
            class="mb-6 rounded-3xl border border-blue-100 bg-blue-50 px-5 py-4 print:hidden" {
            div class="flex flex-wrap items-center gap-x-4 gap-y-3" {
                div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-2xl bg-blue-100 text-ios-blue" {
                    (icono(Icono::Campana, "h-6 w-6"))
                }
                div class="min-w-48 flex-1" {
                    p class="text-[15px] font-bold text-gray-900" { "Recordatorio de las 6 p. m." }
                    p data-notificaciones-estado class="text-[13px] font-medium text-blue-800" {
                        "De lunes a sábado, si aún no se registró ningún consumo."
                    }
                }
                button type="button" data-notificaciones-activar
                    class="w-full shrink-0 cursor-pointer rounded-xl bg-ios-blue px-4 py-2.5 text-[13px] font-bold text-white shadow-sm transition-transform active:scale-95 sm:w-auto" {
                    "Activar"
                }
                button type="button" hidden data-notificaciones-desactivar
                    class="w-full shrink-0 cursor-pointer rounded-xl bg-white px-4 py-2.5 text-[13px] font-bold text-ios-blue shadow-sm transition-transform active:scale-95 sm:w-auto" {
                    "Desactivar"
                }
            }
        }
    }
}

/// Mobile floating bottom navigation (hidden from `sm` up).
pub fn bottom_nav() -> Markup {
    let item = |href: &str, ico: Icono, etiqueta: &str| {
        html! {
            a href=(href) class="flex h-full flex-1 flex-col items-center justify-center gap-1.5 text-ios-gray transition-transform active:scale-90 active:text-ios-blue" {
                (icono(ico, "h-7 w-7"))
                span class="text-[10px] font-bold tracking-wider uppercase" { (etiqueta) }
            }
        }
    };
    html! {
        nav id="bottom-nav" class="fixed right-6 bottom-6 left-6 z-50 rounded-[28px] border border-white/20 bg-white/80 shadow-[0_20px_50px_rgba(0,0,0,0.15)] backdrop-blur-2xl transition-transform duration-300 sm:hidden print:hidden"
            style="padding-bottom: env(safe-area-inset-bottom)" {
            div class="flex h-20 items-center justify-around px-2" {
                // Shown only on the weekly view, so "Inicio" would point to itself.
                (item("/estudiantes", Icono::Estudiantes, "Alumnos"))
                (item("/productos", Icono::Productos, "Productos"))
                (item("/registro", Icono::Registro, "Registro"))
                (item("/cobranza", Icono::Dinero, "Cobranza"))
                (item("/cierre", Icono::Calculadora, "Cierre"))
            }
        }
    }
}

/// Day `<select>` for the week of `fecha` (Monday–Saturday) that navigates on change.
pub fn selector_dia(fecha: NaiveDate, url: impl Fn(NaiveDate) -> String) -> Markup {
    let lunes = fechas::lunes_de(fecha);
    let mut dias: Vec<NaiveDate> = (0..6).map(|d| fechas::sumar_dias(lunes, d)).collect();
    if !dias.contains(&fecha) {
        dias.push(fecha);
    }
    html! {
        div class="px-3 py-3 sm:px-4 sm:py-4 print:hidden" {
            div class="mx-auto flex max-w-2xl items-center gap-2 lg:max-w-6xl" {
                a href=(url(fechas::sumar_dias(lunes, -7))) class="rounded-xl p-2.5 text-gray-500 hover:bg-white hover:text-ios-blue" title="Semana anterior" {
                    (icono(Icono::ChevronIzquierda, "h-5 w-5"))
                }
                select data-navigate aria-label="Día" class="select-ios" {
                    @for dia in &dias {
                        option value=(url(*dia)) selected[*dia == fecha] { (fechas::opcion_dia(*dia)) }
                    }
                }
                a href=(url(fechas::sumar_dias(lunes, 7))) class="rounded-xl p-2.5 text-gray-500 hover:bg-white hover:text-ios-blue" title="Semana siguiente" {
                    (icono(Icono::ChevronDerecha, "h-5 w-5"))
                }
            }
        }
    }
}

/// Flash messages passed as `?ok=<code>` after a redirect.
pub fn mensaje_flash(codigo: Option<&str>) -> Option<&'static str> {
    Some(match codigo? {
        "consumo" => "Consumo guardado",
        "consumo-duplicado" => "Ese consumo ya estaba guardado: no se guardó de nuevo",
        "consumo-vencido" => {
            "El formulario venció y el consumo no se guardó: vuelve a abrir al estudiante y regístralo"
        }
        "pago" => "Abono registrado",
        "pago-duplicado" => "Ese abono ya estaba registrado: no se guardó de nuevo",
        "pago-vencido" => {
            "El formulario venció y el abono no se guardó: revisa los pagos y vuelve a registrarlo"
        }
        "pago-eliminado" => "Pago eliminado",
        "estudiante-creado" => "Estudiante registrado",
        "estudiante-actualizado" => "Estudiante actualizado",
        "estudiante-estado" => "Estado del estudiante actualizado",
        "producto-creado" => "Producto agregado",
        "producto-actualizado" => "Producto actualizado",
        "producto-estado" => "Estado del producto actualizado",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::mil(1000.0, "1,000.00")]
    #[case::ejemplo_del_usuario(9999.99, "9,999.99")]
    #[case::millon(1_234_567.5, "1,234,567.50")]
    fn los_montos_de_mil_o_mas_separan_los_miles_con_coma(
        #[case] valor: f64,
        #[case] esperado: &str,
    ) {
        assert_eq!(monto(valor), esperado);
    }

    #[rstest]
    #[case::cero(0.0, "0.00")]
    #[case::centimos(0.5, "0.50")]
    #[case::bajo_mil(999.99, "999.99")]
    fn los_montos_menores_a_mil_no_cambian(#[case] valor: f64, #[case] esperado: &str) {
        assert_eq!(monto(valor), esperado);
    }

    #[test]
    fn un_monto_negativo_conserva_el_signo_delante_de_los_miles() {
        assert_eq!(monto(-1234.5), "-1,234.50");
    }

    #[test]
    fn un_monto_que_redondea_a_cero_nunca_muestra_menos_cero() {
        assert_eq!(monto(-0.001), "0.00");
    }

    #[test]
    fn redondear_a_centimos_puede_llevar_el_monto_a_mil() {
        assert_eq!(monto(999.999), "1,000.00");
    }

    #[test]
    fn soles_antepone_el_simbolo_al_monto_con_miles() {
        assert_eq!(soles(2500.0), "S/ 2,500.00");
    }

    #[test]
    fn el_valor_de_un_campo_numerico_no_lleva_separador_de_miles() {
        assert_eq!(monto_campo(1500.0), "1500.00");
    }
}
