//! What the window needs to know about this run of the app: its title, the
//! Library it shows, and when a second launch asks it to come forward.

use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Mutex;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::instance;
use crate::profile::{self, Dirs};
use crate::settings::{self, Settings};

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
        /// "grid" or "list", remembered.
        #[qproperty(QString, view, READ, WRITE = set_view_and_remember, NOTIFY)]
        /// The grid's Cover width in pixels, remembered.
        #[qproperty(i32, cover_width, READ, WRITE = set_cover_width_and_remember, NOTIFY)]
        type Session = super::SessionRust;

        fn set_view_and_remember(self: Pin<&mut Session>, view: QString);
        fn set_cover_width_and_remember(self: Pin<&mut Session>, width: i32);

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
    view: QString,
    cover_width: i32,
}

/// The grid's Cover widths: the default, and the range zooming stays in.
pub const DEFAULT_COVER_WIDTH: i32 = 160;
pub const COVER_WIDTHS: std::ops::RangeInclusive<i32> = 96..=320;

impl Default for SessionRust {
    fn default() -> Self {
        let dirs = Dirs::from_env();
        let settings = settings::shared();
        let library = library_root(&dirs, &settings);
        let view = match settings.view().as_deref() {
            Some("list") => "list",
            _ => "grid",
        };
        let cover_width = settings.cover_width().map_or(DEFAULT_COVER_WIDTH, |w| {
            w.clamp(*COVER_WIDTHS.start(), *COVER_WIDTHS.end())
        });
        SessionRust {
            title: QString::from(profile::window_title()),
            library: QString::from(library.to_string_lossy().as_ref()),
            devel: profile::DEVEL,
            screenshot: std::env::var_os("ARMARIUM_SCREENSHOT")
                .map(|path| QString::from(path.to_string_lossy().as_ref()))
                .unwrap_or_default(),
            view: QString::from(view),
            cover_width,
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
    fn set_view_and_remember(mut self: Pin<&mut Self>, view: QString) {
        let name = view.to_string();
        if view == self.view || !matches!(name.as_str(), "grid" | "list") {
            return;
        }
        settings::shared().set_view(&name);
        self.as_mut().rust_mut().view = view;
        self.view_changed();
    }

    fn set_cover_width_and_remember(mut self: Pin<&mut Self>, width: i32) {
        let width = width.clamp(*COVER_WIDTHS.start(), *COVER_WIDTHS.end());
        if width == self.cover_width {
            return;
        }
        settings::shared().set_cover_width(width);
        self.as_mut().rust_mut().cover_width = width;
        self.cover_width_changed();
    }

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
