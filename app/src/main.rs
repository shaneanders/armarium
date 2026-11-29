//! Armarium's Qt Quick frontend (ADR 0010). The window is QML; the objects
//! behind it are Rust, through cxx-qt.

mod book_model;
mod covers;
mod edit_form;
mod files;
mod import_report;
mod instance;
mod lines;
mod mounts;
mod profile;
mod prompts;
mod send_report;
mod session;
mod settings;
mod shelf;
mod theme;
mod thumbnails;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

const MAIN_QML: &str = "qrc:/qt/qml/Armarium/qml/Main.qml";

fn main() {
    let dirs = profile::Dirs::from_env();
    if !profile::DEVEL {
        let socket = instance::socket_path(&dirs.cache_dir());
        match instance::claim(&socket) {
            Ok(instance::Claim::Primary(listener)) => session::hand_over(listener),
            Ok(instance::Claim::Forwarded) => return,
            // Better two windows than none.
            Err(e) => eprintln!("cannot claim {}: {e}", socket.display()),
        }
    }

    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from(profile::APP_ID));
    if let Some(mut app) = app.as_mut() {
        app.as_mut()
            .set_application_name(&QString::from("Armarium"));
        app.set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    }
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // QML errors are already on stderr; without a window there is
        // nothing to run.
        engine
            .as_mut()
            .on_object_creation_failed(|_, _| std::process::exit(1))
            .release();
        engine.load(&QUrl::from(MAIN_QML));
    }
    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}
