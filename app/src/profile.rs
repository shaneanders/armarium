//! Keeps development builds apart from the installed app. Debug builds use
//! their own application id and their own settings, thumbnail cache and
//! default Library, so work in progress never touches the real Library. They
//! also skip single-instance behaviour, so builds from different git
//! worktrees can run side by side.
//!
//! On Linux the folders are exactly the GTK app's (`~/.config/armarium`,
//! `~/.cache/armarium`), so either app opens the other's settings and cache.

use std::path::{Path, PathBuf};

pub const DEVEL: bool = cfg!(debug_assertions);

pub const APP_ID: &str = if DEVEL {
    "io.github.shaneanders.Armarium.Devel"
} else {
    "io.github.shaneanders.Armarium"
};

/// Window title: plain for the installed app; for debug builds it names the
/// checkout they were built from, so windows from different worktrees can be
/// told apart.
pub fn window_title() -> String {
    if DEVEL {
        format!("Armarium (Development) – {}", checkout_name())
    } else {
        "Armarium".to_owned()
    }
}

/// The folder holding the workspace this build came from: the worktree name,
/// or the main checkout's folder.
fn checkout_name() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|dir| dir.file_name())
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The base folders the profile's folders live under, read from the
/// environment once so tests can supply their own.
#[derive(Debug, Clone)]
pub struct Dirs {
    home: PathBuf,
    config: PathBuf,
    cache: PathBuf,
    data: PathBuf,
}

impl Dirs {
    /// XDG base directories on Linux; `~/Library` on macOS.
    pub fn from_env() -> Dirs {
        let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from);
        if cfg!(target_os = "macos") {
            let library = home.join("Library");
            return Dirs {
                config: library.join("Application Support"),
                cache: library.join("Caches"),
                data: library.join("Application Support"),
                home,
            };
        }
        let xdg = |var: &str, fallback: &str| {
            std::env::var_os(var)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .unwrap_or_else(|| home.join(fallback))
        };
        Dirs {
            config: xdg("XDG_CONFIG_HOME", ".config"),
            cache: xdg("XDG_CACHE_HOME", ".cache"),
            data: xdg("XDG_DATA_HOME", ".local/share"),
            home,
        }
    }

    pub fn config_dir(&self) -> PathBuf {
        self.config.join(dir_name())
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.cache.join(dir_name())
    }

    /// `~/Books` for the installed app; a Library under the data folder for
    /// development builds.
    pub fn default_library(&self) -> PathBuf {
        if DEVEL {
            self.data.join(dir_name()).join("Books")
        } else {
            self.home.join("Books")
        }
    }
}

/// Folder name under the config, cache and data folders: the GTK app's on
/// Linux, and the capitalised name macOS apps use.
fn dir_name() -> &'static str {
    match (cfg!(target_os = "macos"), DEVEL) {
        (false, false) => "armarium",
        (false, true) => "armarium-devel",
        (true, false) => "Armarium",
        (true, true) => "Armarium-Devel",
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn dirs() -> Dirs {
        Dirs {
            home: "/home/reader".into(),
            config: "/home/reader/.config".into(),
            cache: "/home/reader/.cache".into(),
            data: "/home/reader/.local/share".into(),
        }
    }

    #[test]
    fn linux_folders_match_the_gtk_app() {
        let dirs = dirs();
        let name = if DEVEL { "armarium-devel" } else { "armarium" };
        assert_eq!(
            dirs.config_dir(),
            Path::new("/home/reader/.config").join(name)
        );
        assert_eq!(
            dirs.cache_dir(),
            Path::new("/home/reader/.cache").join(name)
        );
    }

    #[test]
    fn debug_builds_keep_their_own_library() {
        let library = dirs().default_library();
        if DEVEL {
            assert_eq!(
                library,
                Path::new("/home/reader/.local/share/armarium-devel/Books")
            );
        } else {
            assert_eq!(library, Path::new("/home/reader/Books"));
        }
    }
}
