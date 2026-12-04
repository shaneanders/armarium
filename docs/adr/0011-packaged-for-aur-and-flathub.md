# Packaged for the AUR and Flathub, not as deb or rpm

Armarium will be packaged in two places: the AUR, as `armarium` built from a tagged release's source, and Flathub. It will not be packaged as deb or rpm ([#51](https://github.com/shaneanders/armarium/issues/51)). The app builds against GTK 4.22 and libadwaita 1.9 (the `v4_22` and `v1_9` features in `app/Cargo.toml`), and we keep that floor rather than hold the UI back. That rules out Debian stable and older Ubuntu and Fedora releases. A Flatpak brings its own GTK in the GNOME runtime, so one build serves every other distribution. On Arch, the author's own platform, the AUR package builds against the system GTK. This reverses the v1 plan's "No Flatpak", which assumed the sandbox would block Device access over USB. The Device is reached as a mounted filesystem, which a Flatpak can be allowed to read and write; a prototype confirms this before the app goes to Flathub.

## Considered Options

- **Native deb and rpm**: these would need a build for each distribution release, and older releases can't run the app at all without lowering the GTK floor.
- **Lowering the GTK and libadwaita floor**: this would reach Debian stable, but means fallbacks for newer widgets in a one-person app.
- **AppImage**: it bundles GTK too, but doesn't follow the system theme reliably, has no sandbox and no update channel, and Flathub already reaches the same users.
- **`armarium-bin` on the AUR**: a binary built against one set of Arch library versions can break after Arch updates. Building from source avoids that.
- **`armarium-git` on the AUR**: it duplicates `just install` for the one person likely to want it.
- **A self-hosted Flatpak repository**: signing keys and hosting to look after, with none of Flathub's discoverability.

## Consequences

- Releases are tagged by hand as 0.x versions. A CI workflow on each tag builds both packages from it and publishes a GitHub Release with the source only, so there are no unsigned binaries to rely on.
- The AUR package builds with `rustup` against `rust-toolchain.toml`, so it uses the same exact toolchain as development. The PKGBUILD will live in `packaging/aur/` and be pushed to the AUR by hand, so no AUR key is stored as a repository secret.
- The Flatpak manifest will live in `packaging/flatpak/` and in Flathub's repository for the app. It builds `blueprint-compiler` and `poppler` as modules, and the crates are listed as offline sources, because the GNOME runtime lacks both tools and Flathub builds have no network.
- The app needs AppStream metainfo.
- In the Flatpak, finding and ejecting the Kindle, deleting to the Trash, and the `~/Books` Library all depend on sandbox permissions that a prototype has to confirm. Settings and the cache live under `~/.var/app/` instead of `~/.config` and `~/.cache`.
- Two installs, one from the AUR and one from Flathub, would share one Library while running as separate instances, so users should install only one.
