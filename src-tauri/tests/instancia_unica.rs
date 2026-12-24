//! El pedido que el gestor de sesión le manda al escritorio para traerse al
//! frente al reabrirlo. El envío por D-Bus y el foco de la ventana son efectos
//! de entorno que no se pueden montar acá; lo que sí se prueba es el mensaje
//! armado, campo por campo.

use vasak_session_manager_lib::instancia_unica::present_app_message;
use zbus::message::Flags;

#[test]
fn el_pedido_al_frente_va_al_escritorio_con_el_app_id_del_gestor_y_sin_arrancarlo() {
    let mensaje = present_app_message().expect("el pedido debe poder armarse");
    let cabecera = mensaje.header();

    assert_eq!(cabecera.member().map(|m| m.as_str()), Some("PresentApp"));
    assert_eq!(
        cabecera.destination().map(|d| d.as_str()),
        Some("org.vasak.os.Desktop")
    );
    assert_eq!(
        cabecera.interface().map(|i| i.as_str()),
        Some("org.vasak.os.Desktop")
    );
    assert_eq!(
        cabecera.path().map(|p| p.as_str()),
        Some("/org/vasak/os/Desktop")
    );

    let app_id: String = mensaje
        .body()
        .deserialize()
        .expect("el cuerpo debe ser el app-id como texto");
    assert_eq!(app_id, "vasak-session-manager");

    let flags = cabecera.primary().flags();
    assert!(
        flags.contains(Flags::NoReplyExpected),
        "no espera respuesta"
    );
    assert!(
        flags.contains(Flags::NoAutoStart),
        "no debe arrancar el escritorio si no está"
    );
}
