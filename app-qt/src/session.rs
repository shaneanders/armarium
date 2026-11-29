//! What the window needs to know about this run of the app: its title, the
//! Library it shows, and when a second launch asks it to come forward.

use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Mutex;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use crate::instance;
use crate::profile::{self, Dirs};
use crate::settings::Settings;

/// Set by `main` before QML loads, taken by the window's Session.
static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

pub fn hand_over(listener: UnixListener) {
    *LISTENER.lock().unwrap() = Some(listener);
}

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, title, READ, CONSTANT)]
        #[qproperty(QString, library, READ, CONSTANT)]
        #[qproperty(bool, devel, READ, CONSTANT)]
        /// `$ARMARIUM_SCREENSHOT`: where to save a picture of the window once
        /// it has settled, before quitting. Lets the UI be checked without
        /// access to the screen.
        #[qproperty(QString, screenshot, READ, CONSTANT)]
        type Session = super::SessionRust;

        /// Another launch of the app asked this one to come forward.
        #[qsignal]
        fn activated(self: Pin<&mut Session>);

        /// Starts answering later launches; called once the window exists.
        #[qinvokable]
        fn listen(self: Pin<&mut Session>);
    }

    impl cxx_qt::Threading for Session {}
}

pub struct SessionRust {
    title: QString,
    library: QString,
    devel: bool,
    screenshot: QString,
}

impl Default for SessionRust {
    fn default() -> Self {
        let dirs = Dirs::from_env();
        let settings = Settings::load(dirs.config_dir().join("settings.ini"));
        SessionRust {
            title: QString::from(profile::window_title()),
            library: QString::from(library_root(&dirs, &settings).to_string_lossy().as_ref()),
            devel: profile::DEVEL,
            screenshot: std::env::var_os("ARMARIUM_SCREENSHOT")
                .map(|path| QString::from(path.to_string_lossy().as_ref()))
                .unwrap_or_default(),
        }
    }
}

/// `$ARMARIUM_LIBRARY` (for trying the app on a scratch Library), else the
/// folder chosen in Preferences, else the default Library (`~/Books` for the
/// installed app).
pub fn library_root(dirs: &Dirs, settings: &Settings) -> PathBuf {
    std::env::var_os("ARMARIUM_LIBRARY")
        .map(PathBuf::from)
        .or_else(|| settings.library())
        .unwrap_or_else(|| dirs.default_library())
}

impl qobject::Session {
    fn listen(self: Pin<&mut Self>) {
        let Some(listener) = LISTENER.lock().unwrap().take() else {
            return;
        };
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            instance::serve(listener, || {
                // Fails only once the window is gone, when there is nothing
                // left to bring forward.
                let _ = thread.queue(|session| session.activated());
            });
        });
    }
}
