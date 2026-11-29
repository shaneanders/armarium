---
status: rejected
---

# Qt Quick on Linux and macOS, written in Rust with cxx-qt

Rejected on 2026-11-29, after the Qt app was built: Armarium stays a GTK4 + libadwaita app for Linux only, and [ADR 0001](./0001-gtk4-libadwaita-in-rust.md) stands. The Qt work is in the closed pull requests #36 to #45. Removing `gio` from `core` (#34) was kept. The proposal follows as it was written.

The UI moves from GTK4 + libadwaita to Qt Quick, on both Linux and macOS, with the QObjects and list models behind the QML written in Rust using [cxx-qt](https://github.com/KDAB/cxx-qt). [ADR 0001](./0001-gtk4-libadwaita-in-rust.md) chose GTK so the app would blend in on Omarchy, but Omarchy has since moved to Qt. Its own apps (Hype, Monologue, Omacut, Omawrite) are Qt Quick. In [4.6](https://github.com/omacom/omarchy/releases/tag/v4.6.0-rc1) its own Folio, Omaview and Plain replace Nautilus, imv and mpv, and Qt apps follow the Omarchy theme through qtengine, which libadwaita apps ignore. Armarium also needs to run on macOS, and one Qt frontend serves both platforms. Qt's `GridView` and `TableView` virtualize their delegates, so the cover grid and list keep the property ADR 0001 chose GTK for.

## Considered Options

- **Keep GTK and port it to macOS through Homebrew**: the least work, but the app would look like a GNOME app on the Mac and out of place on Omarchy.
- **GTK on Linux, SwiftUI on macOS**: native on each, but two frontends to keep in step for a one-person app.
- **C++ and QML built with qmake, like Omarchy's own apps**: the house style, but `core` would need a C ABI, and the project would have two languages and two build systems. Most of the frontend is QML either way, so cxx-qt costs little and keeps `core` callable directly with one `cargo` build.
- **Slint, iced or a Tauri webview**: still rejected for the reasons in ADR 0001, or because Tauri brings in web tooling.

## Consequences

- `core` no longer depends on `gio`: Trash uses the `trash` crate (freedesktop Trash and the macOS Trash), and Device free space uses `statvfs`. `poppler` and `cairo` stay for PDF covers for now. Homebrew has both.
- The Apple Books Cover search uses Qt's `QNetworkAccessManager` instead of libsoup ([ADR 0009](./0009-online-cover-search-via-libsoup.md) still holds for the API, cache and privacy).
- Only the macOS build lacks Kindle support at first. On Linux, mounts come from `QStorageInfo` and Eject goes through UDisks2.
- On Omarchy the app follows the current theme live, like Omarchy's own apps. On macOS it uses a fixed palette that follows the system's light/dark setting.
- On Linux, paths and `settings.ini` stay exactly as the GTK app had them, so the switch needs no migration.
- The macOS build is for the author's own use: an unsigned `.app` made with `macdeployqt` against Homebrew's Qt 6 and poppler. Signing and notarization wait until someone else wants it.
- Building needs Qt 6 instead of GTK, libadwaita and `blueprint-compiler`.
