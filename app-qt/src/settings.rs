//! Preferences remembered across sessions, in the same `settings.ini` the GTK
//! app keeps (a GLib key file), so either app reads what the other wrote.
//! `$ARMARIUM_SETTINGS` points somewhere else, for trying the app without
//! touching it. A missing or unreadable file means defaults; the app never
//! fails to start over it.
//!
//! Only the `[armarium]` group is read or changed. Every other line, comments
//! and unknown keys included, is written back as it was.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::profile::Dirs;

const GROUP: &str = "armarium";

/// The app's one `Settings`. Every part of the window reads and writes
/// through it, so no part overwrites what another saved.
pub fn shared() -> MutexGuard<'static, Settings> {
    static SHARED: OnceLock<Mutex<Settings>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            Mutex::new(Settings::load(
                Dirs::from_env().config_dir().join("settings.ini"),
            ))
        })
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub struct Settings {
    path: PathBuf,
    lines: Vec<String>,
}

impl Settings {
    pub fn load(default_path: PathBuf) -> Settings {
        let path = std::env::var_os("ARMARIUM_SETTINGS").map_or(default_path, PathBuf::from);
        Settings::load_from(path)
    }

    fn load_from(path: PathBuf) -> Settings {
        let lines = match std::fs::read_to_string(&path) {
            Ok(text) => text.lines().map(str::to_owned).collect(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => {
                eprintln!("ignoring {}: {e}", path.display());
                Vec::new()
            }
        };
        Settings { path, lines }
    }

    /// The Library folder chosen in Preferences, if any.
    pub fn library(&self) -> Option<PathBuf> {
        self.string("library").map(PathBuf::from)
    }

    #[allow(dead_code, reason = "Preferences arrive in a later slice")]
    pub fn set_library(&mut self, path: &Path) {
        self.set_string("library", &path.to_string_lossy());
    }

    pub fn cover_width(&self) -> Option<i32> {
        self.value("cover-width")?.trim().parse().ok()
    }

    pub fn set_cover_width(&mut self, width: i32) {
        self.set("cover-width", &width.to_string());
    }

    /// "grid" or "list".
    pub fn view(&self) -> Option<String> {
        self.string("view")
    }

    pub fn set_view(&mut self, view: &str) {
        self.set_string("view", view);
    }

    /// The sort key's name and whether it is descending.
    pub fn sort(&self) -> Option<(String, bool)> {
        let key = self.string("sort")?;
        let descending = match self.value("sort-descending")?.trim() {
            "true" => true,
            "false" => false,
            _ => return None,
        };
        Some((key, descending))
    }

    pub fn set_sort(&mut self, key: &str, descending: bool) {
        self.set_string("sort", key);
        self.set("sort-descending", if descending { "true" } else { "false" });
    }

    fn string(&self, key: &str) -> Option<String> {
        self.value(key).map(unescape)
    }

    fn set_string(&mut self, key: &str, value: &str) {
        self.set(key, &escape(value));
    }

    /// The raw value of `key` in the `[armarium]` group.
    fn value(&self, key: &str) -> Option<&str> {
        let (start, end) = self.group()?;
        self.lines[start..end]
            .iter()
            .rev()
            .find_map(|line| entry(line).filter(|(k, _)| *k == key).map(|(_, v)| v))
    }

    /// Sets `key` to the raw `value`, then saves.
    fn set(&mut self, key: &str, value: &str) {
        let line = format!("{key}={value}");
        match self.group() {
            Some((start, end)) => {
                let existing = (start..end)
                    .rev()
                    .find(|&i| entry(&self.lines[i]).is_some_and(|(k, _)| k == key));
                match existing {
                    Some(i) => self.lines[i] = line,
                    None => {
                        // After the group's last entry, before any blank
                        // lines or comments that lead into the next group.
                        let at = (start..end)
                            .rev()
                            .find(|&i| entry(&self.lines[i]).is_some())
                            .map_or(start, |i| i + 1);
                        self.lines.insert(at, line);
                    }
                }
            }
            None => {
                if self.lines.last().is_some_and(|l| !l.trim().is_empty()) {
                    self.lines.push(String::new());
                }
                self.lines.push(format!("[{GROUP}]"));
                self.lines.push(line);
            }
        }
        self.save();
    }

    /// The `[armarium]` group's lines, after its header and up to the next
    /// group.
    fn group(&self) -> Option<(usize, usize)> {
        let header = format!("[{GROUP}]");
        let start = self.lines.iter().position(|l| l.trim() == header)? + 1;
        let end = self.lines[start..]
            .iter()
            .position(|l| l.trim_start().starts_with('['))
            .map_or(self.lines.len(), |i| start + i);
        Some((start, end))
    }

    fn save(&self) {
        let mut text = self.lines.join("\n");
        text.push('\n');
        let result = self
            .path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                let partial = self.path.with_extension("ini.part");
                std::fs::write(&partial, text)?;
                std::fs::rename(&partial, &self.path)
            });
        if let Err(e) = result {
            eprintln!("could not save {}: {e}", self.path.display());
        }
    }
}

/// A `key=value` line's key and raw value; `None` for comments, blank lines,
/// group headers and localised keys (`key[de]=…`).
fn entry(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || trimmed.starts_with('[') {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    let key = key.trim();
    (!key.is_empty() && !key.contains('[')).then_some((key, value.trim_start()))
}

/// Decodes a GLib key file string: `\s`, `\n`, `\t`, `\r` and `\\`.
fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Encodes a string as GLib does: a leading space as `\s`, and newlines, tabs,
/// carriage returns and backslashes escaped.
fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for (i, c) in value.chars().enumerate() {
        match c {
            ' ' if i == 0 => out.push_str("\\s"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir = std::env::temp_dir().join(format!(
                "armarium-qt-settings-{}-{name}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.ini")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reads_what_the_gtk_app_wrote() {
        let dir = Scratch::new("read");
        fs::write(
            dir.file(),
            "[armarium]\nview=grid\nsort=authors\nsort-descending=false\ncover-width=180\nlibrary=/home/reader/My\\sBooks\\\\old\n",
        )
        .unwrap();
        let settings = Settings::load_from(dir.file());
        assert_eq!(settings.view().as_deref(), Some("grid"));
        assert_eq!(settings.sort(), Some(("authors".into(), false)));
        assert_eq!(settings.cover_width(), Some(180));
        assert_eq!(
            settings.library(),
            Some(PathBuf::from("/home/reader/My Books\\old"))
        );
    }

    #[test]
    fn a_missing_file_means_defaults_and_is_created_on_first_save() {
        let dir = Scratch::new("missing");
        let mut settings = Settings::load_from(dir.file());
        assert_eq!(settings.view(), None);
        assert_eq!(settings.sort(), None);
        settings.set_view("list");
        assert_eq!(
            fs::read_to_string(dir.file()).unwrap(),
            "[armarium]\nview=list\n"
        );
    }

    #[test]
    fn saving_keeps_other_groups_comments_and_keys() {
        let dir = Scratch::new("keep");
        fs::write(
            dir.file(),
            "# mine\n[armarium]\n# a note\nview=grid\nfuture-key=1\n\n[other]\nview=keep\n",
        )
        .unwrap();
        let mut settings = Settings::load_from(dir.file());
        settings.set_view("list");
        settings.set_sort("title", true);
        assert_eq!(
            fs::read_to_string(dir.file()).unwrap(),
            "# mine\n[armarium]\n# a note\nview=list\nfuture-key=1\nsort=title\nsort-descending=true\n\n[other]\nview=keep\n"
        );
        let again = Settings::load_from(dir.file());
        assert_eq!(again.sort(), Some(("title".into(), true)));
    }

    #[test]
    fn paths_round_trip_through_glib_escapes() {
        let dir = Scratch::new("escape");
        let mut settings = Settings::load_from(dir.file());
        let odd = Path::new(" leading space/tab\there/back\\slash");
        settings.set_library(odd);
        assert!(
            fs::read_to_string(dir.file())
                .unwrap()
                .contains("library=\\sleading space/tab\\there/back\\\\slash")
        );
        assert_eq!(
            Settings::load_from(dir.file()).library().as_deref(),
            Some(odd)
        );
    }

    #[test]
    fn a_bad_boolean_means_no_sort() {
        let dir = Scratch::new("bool");
        fs::write(
            dir.file(),
            "[armarium]\nsort=title\nsort-descending=maybe\n",
        )
        .unwrap();
        assert_eq!(Settings::load_from(dir.file()).sort(), None);
    }
}
