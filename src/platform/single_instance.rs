//! Garantía de instancia única para LyraFlow.
//!
//! Puertos locales por contrato de `.agents/rules/base.md`:
//! - `stable`: `127.0.0.1:49281`
//! - `dev`: `127.0.0.1:49283`
//! - `test`: `127.0.0.1:49285`

use crate::platform::tray::TrayEvent;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

pub const PORT_STABLE: u16 = 49281;
pub const PORT_DEV: u16 = 49283;
#[allow(dead_code)]
pub const PORT_TEST: u16 = 49285;

pub fn is_dev_mode() -> bool {
    if cfg!(debug_assertions) {
        return true;
    }
    if std::env::var("LYRAFLOW_DEV").ok().as_deref() == Some("true") {
        return true;
    }
    if std::env::var("CARGO").is_ok() || std::env::var("CARGO_MANIFEST_DIR").is_ok() {
        return true;
    }
    false
}

pub fn data_dir_names_for(dev: bool) -> (&'static str, &'static str) {
    if dev {
        ("LyraFlow-Dev", "lyraflow-dev")
    } else {
        ("LyraFlow", "lyraflow")
    }
}

pub fn data_dir_names() -> (&'static str, &'static str) {
    data_dir_names_for(is_dev_mode())
}

pub fn window_title_for(dev: bool) -> &'static str {
    if dev {
        "LyraFlow (Dev)"
    } else {
        "LyraFlow"
    }
}

pub fn window_title() -> &'static str {
    window_title_for(is_dev_mode())
}

pub fn app_id_for(dev: bool) -> &'static str {
    if dev {
        "com.biglexj.lyraflow.dev"
    } else {
        "com.biglexj.lyraflow"
    }
}

pub fn app_id() -> &'static str {
    app_id_for(is_dev_mode())
}

pub fn lock_port() -> u16 {
    if is_dev_mode() {
        PORT_DEV
    } else {
        PORT_STABLE
    }
}

/// Intenta adquirir el puerto exclusivo del canal.
/// Si ya existe otra instancia viva (incluso oculta en la bandeja), le envía
/// `FOCUS` para restaurar su ventana y devuelve `None`.
pub fn acquire_or_notify() -> Option<TcpListener> {
    acquire_on_port(lock_port())
}

pub fn acquire_on_port(port: u16) -> Option<TcpListener> {
    let addr = format!("127.0.0.1:{port}");
    match TcpListener::bind(&addr) {
        Ok(listener) => Some(listener),
        Err(_) => {
            if let Ok(mut stream) = TcpStream::connect(&addr) {
                let _ = stream.set_write_timeout(Some(Duration::from_millis(1500)));
                let _ = writeln!(stream, "FOCUS");
                let _ = stream.flush();
            }
            None
        }
    }
}

pub fn listen_for_activation(listener: TcpListener, tx: Sender<TrayEvent>) {
    let _ = thread::Builder::new()
        .name("lyraflow-single-instance".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_ok() {
                    let cmd = line.trim();
                    if cmd.is_empty() || cmd.eq_ignore_ascii_case("FOCUS") {
                        let _ = tx.send(TrayEvent::OpenApp);
                    } else if cmd.eq_ignore_ascii_case("TOGGLE") {
                        let _ = tx.send(TrayEvent::ToggleDictation);
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn second_instance_notifies_primary_to_open_window() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("ephemeral port");
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = mpsc::channel();
        listen_for_activation(listener, tx);

        assert!(acquire_on_port(port).is_none());
        let event = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("primary should receive FOCUS activation");
        assert_eq!(event, TrayEvent::OpenApp);
    }

    #[test]
    fn dev_and_stable_channels_have_distinct_identities() {
        assert_ne!(PORT_DEV, PORT_STABLE);
        assert_ne!(data_dir_names_for(true), data_dir_names_for(false));
        assert_ne!(window_title_for(true), window_title_for(false));
        assert_ne!(app_id_for(true), app_id_for(false));
    }
}
