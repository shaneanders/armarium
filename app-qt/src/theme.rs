//! Follows the Omarchy theme live, the way Omarchy's own apps do: its colours
//! from `~/.local/state/omarchy/current/theme/colors.toml` and its corner
//! rounding from Hyprland. QML calls `refresh` on a timer; a theme switch
//! replaces files and symlinks, so reading the file again is simpler and
//! sturdier than keeping a watcher armed. Without Omarchy (on macOS, say)
//! `omarchy` is false and QML falls back to a palette of its own that
//! follows the system's light/dark setting.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Command;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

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
        #[qproperty(bool, omarchy)]
        #[qproperty(bool, dark)]
        #[qproperty(QString, accent)]
        #[qproperty(QString, background)]
        #[qproperty(QString, dark_background)]
        #[qproperty(QString, lighter_background)]
        #[qproperty(QString, foreground)]
        #[qproperty(QString, dark_foreground)]
        #[qproperty(QString, selection)]
        #[qproperty(QString, red)]
        #[qproperty(QString, green)]
        #[qproperty(i32, radius)]
        type Theme = super::ThemeRust;

        /// Reads the theme again, changing only the properties that differ.
        #[qinvokable]
        fn refresh(self: Pin<&mut Theme>);
    }
}

pub struct ThemeRust {
    omarchy: bool,
    dark: bool,
    accent: QString,
    background: QString,
    dark_background: QString,
    lighter_background: QString,
    foreground: QString,
    dark_foreground: QString,
    selection: QString,
    red: QString,
    green: QString,
    radius: i32,
    /// `colors.toml` as last read, so an unchanged theme costs one read.
    last: Option<String>,
}

impl Default for ThemeRust {
    fn default() -> Self {
        ThemeRust {
            omarchy: false,
            dark: true,
            accent: QString::default(),
            background: QString::default(),
            dark_background: QString::default(),
            lighter_background: QString::default(),
            foreground: QString::default(),
            dark_foreground: QString::default(),
            selection: QString::default(),
            red: QString::default(),
            green: QString::default(),
            radius: 0,
            last: None,
        }
    }
}

impl qobject::Theme {
    fn refresh(mut self: Pin<&mut Self>) {
        let text = std::fs::read_to_string(colors_path()).ok();
        if text == self.rust().last && self.rust().last.is_some() {
            return;
        }
        self.as_mut().rust_mut().last = text.clone();
        let Some(colors) = text.as_deref().map(Colors::parse) else {
            self.as_mut().set_omarchy(false);
            return;
        };
        let set = |value: Option<&str>| QString::from(value.unwrap_or_default());
        self.as_mut().set_dark(colors.get("mode") != Some("light"));
        self.as_mut().set_accent(set(colors.get("accent")));
        self.as_mut().set_background(set(colors.get("background")));
        self.as_mut()
            .set_dark_background(set(colors.get("dark_background")));
        self.as_mut()
            .set_lighter_background(set(colors.get("lighter_background")));
        self.as_mut().set_foreground(set(colors.get("foreground")));
        self.as_mut()
            .set_dark_foreground(set(colors.get("dark_foreground")));
        self.as_mut().set_selection(set(colors.get("selection")));
        self.as_mut().set_red(set(colors.get("red")));
        self.as_mut().set_green(set(colors.get("green")));
        self.as_mut().set_radius(hyprland_rounding().unwrap_or(0));
        self.as_mut().set_omarchy(true);
    }
}

fn colors_path() -> PathBuf {
    let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from);
    theme_dir(&home).join("colors.toml")
}

fn theme_dir(home: &Path) -> PathBuf {
    home.join(".local/state/omarchy/current/theme")
}

/// The effective `decoration:rounding`, asked of Hyprland itself so a theme's
/// or the user's override counts. Only read when the theme changes.
fn hyprland_rounding() -> Option<i32> {
    let output = Command::new("hyprctl")
        .args(["getoption", "decoration:rounding", "-j"])
        .output()
        .ok()?;
    parse_rounding(&String::from_utf8_lossy(&output.stdout))
}

/// `{"option": "decoration:rounding", "int": 8, "set": true }` → 8.
fn parse_rounding(json: &str) -> Option<i32> {
    let rest = &json[json.find("\"int\"")? + 5..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '-'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok().filter(|r| *r >= 0)
}

/// The `key = "value"` lines of `colors.toml`. Omarchy writes them flat, with
/// no tables or arrays, so this is all the TOML it needs.
struct Colors(Vec<(String, String)>);

impl Colors {
    fn parse(text: &str) -> Colors {
        let pairs = text
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.starts_with('#') {
                    return None;
                }
                let (key, value) = line.split_once('=')?;
                let value = value.trim();
                let value = value
                    .strip_prefix('"')
                    .and_then(|v| v.split_once('"'))
                    .map(|(v, _)| v)
                    .or_else(|| {
                        value
                            .strip_prefix('\'')
                            .and_then(|v| v.split_once('\''))
                            .map(|(v, _)| v)
                    })?;
                Some((key.trim().to_owned(), value.to_owned()))
            })
            .collect();
        Colors(pairs)
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_omarchy_colors() {
        let colors = Colors::parse(
            "mode = \"dark\"\n\naccent = \"#89b4fa\" # blue\n# muted = \"#000\"\nbackground='#1e1e2e'\nbroken = #fff\n",
        );
        assert_eq!(colors.get("mode"), Some("dark"));
        assert_eq!(colors.get("accent"), Some("#89b4fa"));
        assert_eq!(colors.get("background"), Some("#1e1e2e"));
        assert_eq!(colors.get("muted"), None);
        assert_eq!(colors.get("broken"), None);
    }

    #[test]
    fn reads_hyprland_rounding() {
        assert_eq!(
            parse_rounding(r#"{"option": "decoration:rounding", "int": 8, "set": true }"#),
            Some(8)
        );
        assert_eq!(parse_rounding(r#"{"int":0}"#), Some(0));
        assert_eq!(parse_rounding("no such option"), None);
        assert_eq!(parse_rounding(r#"{"int": -3}"#), None);
    }

    #[test]
    fn the_theme_lives_under_local_state() {
        assert_eq!(
            theme_dir(Path::new("/home/reader")),
            Path::new("/home/reader/.local/state/omarchy/current/theme")
        );
    }
}
