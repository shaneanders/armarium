# Qt Quick on Linux and macOS: Tasks

The work behind [ADR 0010](./adr/0010-qt-quick-on-linux-and-macos.md): replacing the GTK `app` with a Qt Quick frontend that also runs on macOS. The slices each end in something testable. Vocabulary is in [GLOSSARY.md](../GLOSSARY.md).

The new frontend is its own crate, `app-qt`, in the workspace next to the GTK `app`. Each slice lands on `main` as its own pull request from a worktree branch. `just install` keeps installing the GTK app until slice 11, which deletes it and switches over. Until then, `just run-qt` runs the Qt app.

Already done: slices 1 to 9, and slice 10 up to its check on a Mac. Try the Qt app on the scratch Library with `just scratch-qt`.

```
1 ────────────────► 9
                   ▲
2 ──► 3 ──┬────────┘
          ├──► 4
          ├──► 5
          ├──► 6
          ├──► 7
          └──► 8

2 ──► 10

11 (after all)
```

## Throughout

- Every new crate (`cxx-qt`, `cxx-qt-lib`, `cxx-qt-build`, `cxx`, `trash`, `rustix` or `fs4`) passes the [dependency policy](./v1-plan.md#dependency-policy) and the 7-day cooldown before it is added. Qt 6 comes from Arch's repos and Homebrew, not from a vendored build.
- The Rust behind the QML (list models, sort, filter, selection, settings) is unit-tested with `cargo test`. The QML itself is checked by hand with `just try`.
- Behaviour matches the GTK app unless this plan says otherwise. When in doubt, the GTK app is the spec.

## 1. `core`: drop `gio`

- Trash with the `trash` crate in place of `gio::File::trash` (`library.rs`). It handles the freedesktop Trash on Linux and the Finder Trash on macOS.
- `Device::free_space` with `statvfs` (through `rustix` or `fs4`) in place of `gio::File::query_filesystem_info`.
- Remove `gio` from `core/Cargo.toml`. `poppler-rs` and `cairo-rs` stay.

**Done when** `core` builds without `gio`, the existing Trash tests still pass through the injected `TrashFn`, a new test trashes a real file into a temporary home's Trash on Linux, and a free-space test reads a plausible value for a temporary folder. The GTK app still works.

## 2. `app-qt`: skeleton

- A cxx-qt crate built by `cargo` (`cxx-qt-build`), with a QML main window and `just run-qt`.
- Profile, matching `app/src/profile.rs`: the same app ids, and on Linux exactly the same paths: `~/.config/armarium/settings.ini`, `~/.cache/armarium` and `~/Books`, or the `armarium-devel` versions in debug builds. On macOS: `~/Library/Application Support/Armarium`, `~/Library/Caches/Armarium` (with `-Devel` for debug builds) and `~/Books`.
- Settings read and written in the GTK app's `settings.ini`, so either app can open the other's.
- Single instance for installed builds: a second launch raises the open window. A Unix socket does this on both platforms (in `$XDG_RUNTIME_DIR` on Linux, the cache folder on macOS), with no Qt Network dependency. Debug builds are not unique, and their window title names the checkout.
- Theming: on Omarchy, colours, fonts and icons follow the current theme live, the way Omarchy's own Qt apps do. On macOS, a fixed palette follows the system's light/dark setting.

**Done when** `just run-qt` opens an empty themed window on Linux and on the Mac, switching the Omarchy theme restyles it without a restart, a second installed launch raises the first window, and two debug builds from different worktrees open side by side.

## 3. `app-qt`: browsing the Library

- A Rust list model over the Library's Books behind a virtualized cover grid (`GridView`, resizable tiles) and list (`TableView`), with the same sorts: title, author, Series, Format and date added.
- Cover thumbnails from the existing cache under the cache folder, loaded off the main thread, with a small in-memory cache, as `app/src/thumbnails.rs` does.
- Search as you type, ignoring case and accents, through `core`.
- Single and multiple selection, and the details sidebar for the selected Book.

**Done when** a scratch Library of a few thousand Books (`just try`) scrolls smoothly in both views, sorting and search match the GTK app, and model tests cover sort, filter and selection.

## 4. Import

- Import files or whole folders through the system file dialogs (Qt Quick Dialogs, so the platform's own dialog), or by dropping them on the window, run in the background with progress, ending in the same summary as the GTK app (imported, skipped duplicates, merged Formats, failures with reasons). The folder dialog picks one folder at a time.

**Done when** importing a folder of mixed EPUBs and PDFs gives the same Library and summary as the GTK app does for the same folder.

## 5. Edit Metadata

- The Edit Metadata dialog for one Book, with the author, Series and publisher suggestions.
- The bulk dialog for several Books: authors, Series, publisher and language.

**Done when** edits made in the Qt app show up the same in the GTK app (and the other way round) for one Book and a multi-selection.

## 6. Covers

- Replace a Cover from an image file.
- Cover Candidates from Apple Books, fetched with QML's `XMLHttpRequest` (Qt's network stack, `QNetworkAccessManager` underneath) and cached in memory for the run, as [ADR 0009](./adr/0009-online-cover-search-via-libsoup.md) describes. Nothing is sent until the Cover picker opens.

**Done when** both ways of replacing a Cover work on Linux and the Mac, and reopening the picker for the same Book in one run sends no second request.

## 7. Open, Show in Folder, Merge and Delete

- Open a Format in the default Reader (`QDesktopServices`). Show it in the file manager: the `org.freedesktop.FileManager1` D-Bus interface on Linux, `open -R` on macOS.
- Merge: pick the Book whose Metadata and Cover to keep, as the GTK merge dialog does.
- Delete Books or a single Format to the Trash, with the same confirmation.

**Done when** each action works on Linux and the Mac, and a deleted Book lands in the system Trash on both.

## 8. Preferences

- Choose the Library location, as in the GTK app.

**Done when** changing the Library in the Qt app is picked up by the GTK app and the other way round.

## 9. Kindle on Linux

The GTK app's Device features, so the switch loses nothing ([device-tasks.md](./device-tasks.md)). Not on macOS yet.

- Notice Kindles as they are mounted and unmounted by reading `/proc/self/mountinfo` every two seconds (removable mounts under `/run/media`, `/media` and `/mnt`) and checking each with `Device::at`. The first one wins. The `ARMARIUM_DEVICE` override and `just scratch-kindle` keep working.
- The header indicator with name, free space and Eject. Eject goes through UDisks2 (`udisksctl unmount` and `power-off`), so the Kindle re-indexes.
- Ticks on Covers in both views and "On Kindle" in the sidebar.
- Send and Remove, with progress, the summary and the disconnect handling from the GTK app.

**Done when** the checks in device-tasks.md slices 2, 4 and 5 pass against the real Kindle with the Qt app.

## 10. macOS bundle

- `just bundle-mac` builds a release, then makes an unsigned `Armarium.app` with `macdeployqt`, against Homebrew's Qt 6 and poppler.
- A README section on building it on a Mac: the Homebrew packages, and the right-click > Open needed the first time because the bundle is unsigned.

**Done when** the bundle opens on the Mac from Finder, and each slice from 3 to 8 has been checked there.

## 11. Switch over

- Delete the GTK `app` and its Blueprint files, rename `app-qt` to `app`, and point `just install` and `just run` at it. Remove `gtk4`, `libadwaita` and `soup3` from the workspace.
- Update the README (requirements become Qt 6 in place of GTK, libadwaita and `blueprint-compiler`) and the Technology section of [v1-plan.md](./v1-plan.md#technology).
- Delete the `qt-experiment` branch.

**Done when** `just check` passes, `just install` installs the Qt app with its launcher entry, and the installed app opens your existing Library and settings unchanged.
