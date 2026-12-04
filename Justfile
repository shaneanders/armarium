# Standard tasks. `just` lists them.

# Scratch Library, thumbnail cache and settings for manual testing, kept apart
# from the real ones.
scratch := justfile_directory() / "target/scratch"

# Where `just install` puts the app (binary in bin/, launcher in share/).
prefix := env("PREFIX", env("HOME") / ".local")
desktop := "io.github.shaneanders.Armarium.desktop"
metainfo := "io.github.shaneanders.Armarium.metainfo.xml"
icon := "share/icons/hicolor/scalable/apps/io.github.shaneanders.Armarium.svg"

# Books to import for manual testing: the public domain samples in the repo
# (see samples/README.md), unless ARMARIUM_SAMPLE_BOOKS names another folder.
books := env("ARMARIUM_SAMPLE_BOOKS", justfile_directory() / "samples/books")

[private]
default:
    @just --list

# Build the whole workspace
build:
    cargo build --workspace --all-targets

# Run a development build (its own settings, cache and Library under armarium-devel)
[positional-arguments]
run *args:
    cargo run -p armarium -- "$@"

# Build a release and install it for this user, with an app launcher entry, icon and AppStream metainfo
install: && refresh-icons
    cargo build --release -p armarium
    install -Dm755 target/release/armarium {{ quote(prefix / "bin/armarium") }}
    sed 's|^Exec=armarium$|Exec={{ prefix }}/bin/armarium|' app/data/{{ desktop }} \
        | install -Dm644 /dev/stdin {{ quote(prefix / "share/applications" / desktop) }}
    install -Dm644 app/data/icons/hicolor/scalable/apps/io.github.shaneanders.Armarium.svg {{ quote(prefix / icon) }}
    install -Dm644 app/data/{{ metainfo }} {{ quote(prefix / "share/metainfo" / metainfo) }}
    @echo "Installed {{ prefix }}/bin/armarium"

# Remove what `just install` added (the Library and settings are kept)
uninstall: && refresh-icons
    rm -f {{ quote(prefix / "bin/armarium") }} {{ quote(prefix / "share/applications" / desktop) }} \
        {{ quote(prefix / icon) }} {{ quote(prefix / "share/metainfo" / metainfo) }}

# Tell icon theme users that the hicolor theme changed. A cache that is already
# there is rebuilt, or GTK would keep using it and miss the change; none is
# created, since other installs that skip this step would leave it stale.
# Without a cache tool this only warns: the install itself has succeeded.
[private]
refresh-icons:
    #!/usr/bin/env sh
    set -eu
    dir={{ quote(prefix / "share/icons/hicolor") }}
    [ -d "$dir" ] || exit 0
    touch "$dir"
    [ -f "$dir/icon-theme.cache" ] || exit 0
    for tool in gtk4-update-icon-cache gtk-update-icon-cache; do
        if command -v "$tool" >/dev/null; then
            exec "$tool" --quiet --ignore-theme-index --force "$dir"
        fi
    done
    echo "warning: no gtk4-update-icon-cache or gtk-update-icon-cache, so $dir/icon-theme.cache" \
        "may be stale; install one and run it on that folder, or delete the cache" >&2

# Run every automated test: Rust crates and the cooldown script
test:
    cargo test --workspace
    python3 -I scripts/test_cooldown_check.py

# Format all code
fmt:
    cargo fmt --all

# Fail if any code is unformatted
fmt-check:
    cargo fmt --all --check

# Lint with warnings as errors
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Licences, sources and advisories (needs network)
deny:
    cargo deny check

# RustSec advisories (needs network)
audit:
    cargo audit

# Check Cargo.lock against the 7-day cooldown (needs network)
cooldown:
    python3 -I scripts/cooldown_check.py

# Validate the AppStream metainfo (offline: its screenshot URLs exist only on main)
metainfo:
    appstreamcli validate --no-net app/data/{{ metainfo }}

# Everything CI would run, slowest last
check: fmt-check metainfo clippy test cooldown deny audit

# Enable the repo's git hooks (once per clone)
hooks:
    git config core.hooksPath .githooks

# Import files or folders into a Library from the command line
[positional-arguments]
import library +paths:
    cargo run -p armarium-core --example import -- "$@"

# Convert an EPUB to AZW3 with its own Metadata and Cover, to try on a Kindle
azw3 epub out:
    cargo run --release -p armarium-core --example azw3 -- {{ quote(epub) }} {{ quote(out) }}

# Manual testing: fresh scratch Library, import sample books, open the app
try books_dir=books: reset-scratch
    just import {{ quote(scratch / "library") }} {{ quote(books_dir) }}
    just scratch

# Open the app on the existing scratch Library
[positional-arguments]
scratch *args:
    ARMARIUM_LIBRARY={{ quote(scratch / "library") }} XDG_CACHE_HOME={{ quote(scratch / "cache") }} \
        ARMARIUM_SETTINGS={{ quote(scratch / "settings.ini") }} \
        cargo run -p armarium -- "$@"

# Open the app on the scratch Library with a scratch Kindle (a plain folder) connected
[positional-arguments]
scratch-kindle *args:
    mkdir -p {{ quote(scratch / "kindle/documents") }} {{ quote(scratch / "kindle/system") }}
    ARMARIUM_DEVICE={{ quote(scratch / "kindle") }} just scratch "$@"

# Render the scratch Library's window to a PNG and quit
screenshot out=(scratch / "screenshot.png"):
    ARMARIUM_SCREENSHOT={{ quote(out) }} just scratch
    @echo "Saved {{ out }}"

# Delete the scratch Library and its cache
reset-scratch:
    rm -rf {{ quote(scratch) }}
    mkdir -p {{ quote(scratch / "library") }}

# Pick a git worktree and run a recipe there (default: open its scratch Library)
[positional-arguments]
wt recipe="scratch" *args:
    #!/usr/bin/env sh
    set -eu
    status=0
    dir=$(git worktree list --porcelain | sed -n 's/^worktree //p' | fzf --prompt="worktree> ") || status=$?
    # fzf exits 1 for no match and 130 when cancelled; anything else is a real failure.
    case $status in
        0) ;;
        1 | 130) exit 0 ;;
        *) exit "$status" ;;
    esac
    shift
    just -f "$dir/Justfile" {{ quote(recipe) }} "$@"
