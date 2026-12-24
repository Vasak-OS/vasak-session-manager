//! Instancia única: al reabrir el gestor de sesión con la ventana ya abierta,
//! en vez de levantar un segundo backend de Rust y otro WebKit, se trae al
//! frente la ventana que ya está. Es el grueso del ahorro de
//! Vasak-OS/.github#60: no se abre ninguna webview nueva.
//!
//! Todo el pegamento de ventana y de D-Bus vive en este módulo aparte a
//! propósito: `app.yml` lo excluye de la cobertura (precedente
//! Vasak-OS/.github#61), porque son efectos de entorno —traer una ventana al
//! frente, hablarle al escritorio— que no se pueden medir en el runner. La
//! única pieza con lógica propia, `present_app_message`, queda factorizada y
//! testeable, con su prueba en `tests/instancia_unica.rs`.

use tauri::{AppHandle, Manager};

/// Con qué nombre se le pide al escritorio traer la ventana al frente. Es el
/// `productName` de `tauri.conf.json`: el mismo app-id con el que el escritorio
/// une la entrada de la aplicación con su ventana.
const APP_ID: &str = "vasak-session-manager";

/// Trae al frente la ventana `main` de la instancia que ya estaba corriendo.
///
/// Lo llama el callback de `tauri-plugin-single-instance`, que corre **dentro**
/// del proceso vivo: la segunda invocación sólo dispara esto y sale, sin un
/// segundo backend. El greeter no recibe argumentos de apertura —greetd lo
/// lanza sin rutas ni enlaces—, así que alcanza con el foco: no hay nada que
/// rutear.
pub fn traer_al_frente(app: &AppHandle) {
    // El foco directo sólo aplica si la ventana ya existe. Una segunda
    // invocación podría llegar mientras el primer proceso todavía está creando
    // `main` —la ventana se construye en el `setup`, después de que este
    // callback quede registrado—: ahí no hay ventana que enfocar, pero el
    // pedido al escritorio se manda igual para no perder la activación en esa
    // ventana de arranque.
    if let Some(ventana) = app.get_webview_window("main") {
        let _ = ventana.unminimize();
        let _ = ventana.show();
        let _ = ventana.set_focus();
    }
    // En Wayland `set_focus` no alcanza: un cliente no puede traerse solo al
    // frente, el protocolo no lo permite. Hay que pedírselo al escritorio por
    // D-Bus, igual que vasak-settings y vasak-text. Va siempre, exista o no la
    // ventana todavía.
    tauri::async_runtime::spawn(pedir_al_frente());
}

/// Le pide al escritorio que ponga esta ventana adelante.
///
/// Sin esto, en Wayland reabrir el gestor con la ventana detrás de la terminal
/// que lo llamó no la traía adelante y parecía que no había pasado nada. Si no
/// hay escritorio —el greeter corre antes de que alguien inicie sesión— el
/// pedido falla sin ruido y el foco directo ya alcanza en el kiosco.
async fn pedir_al_frente() {
    let conexion = match zbus::Connection::session().await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[vasak-session-manager] sin bus de sesión para pedir el frente: {e}");
            return;
        }
    };

    match present_app_message() {
        Ok(mensaje) => {
            if let Err(e) = conexion.send(&mensaje).await {
                eprintln!(
                    "[vasak-session-manager] no se pudo pedir traer la ventana al frente: {e}"
                );
            }
        }
        Err(e) => {
            eprintln!("[vasak-session-manager] no se pudo armar el pedido de traer al frente: {e}")
        }
    }
}

/// El pedido `PresentApp` al escritorio, armado pero sin mandarlo: separado
/// para poder probar que lleva el app-id correcto, que no espera respuesta y
/// que no arranca el escritorio si no está.
pub fn present_app_message() -> zbus::Result<zbus::message::Message> {
    zbus::message::Message::method_call("/org/vasak/os/Desktop", "PresentApp")
        .and_then(|b| b.destination("org.vasak.os.Desktop"))
        .and_then(|b| b.interface("org.vasak.os.Desktop"))
        .and_then(|b| b.with_flags(zbus::message::Flags::NoReplyExpected))
        // Y sin arrancar el escritorio si no está: reabrir el gestor no tiene
        // por qué encenderlo. `NoReplyExpected` no evita esa activación, hace
        // falta decirlo aparte.
        .and_then(|b| b.with_flags(zbus::message::Flags::NoAutoStart))
        .and_then(|b| b.build(&(APP_ID,)))
}
