//! One window for the installed app: a second launch asks the first to come
//! forward, then exits. The first launch listens on a Unix socket; later ones
//! connect to it and say so. Debug builds skip this, so builds from different
//! worktrees can run side by side.
//!
//! A Unix socket works the same on Linux and macOS, where a `.app` launched
//! from Finder is single-instance anyway but the binary started from a
//! terminal is not.

use std::io::{self, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

const ACTIVATE: &[u8] = b"activate\n";

pub enum Claim {
    /// No other instance: this one serves later launches.
    Primary(UnixListener),
    /// Another instance was told to come forward; this one should exit.
    Forwarded,
}

/// The socket's path: in the per-user runtime folder on Linux, else in the
/// cache folder (macOS).
pub fn socket_path(cache_dir: &Path) -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute() && dir.is_dir())
        .map_or_else(
            || cache_dir.join("instance.sock"),
            |dir| dir.join(format!("{}.sock", crate::profile::APP_ID)),
        )
}

pub fn claim(path: &Path) -> io::Result<Claim> {
    if let Ok(mut stream) = UnixStream::connect(path) {
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        stream.write_all(ACTIVATE)?;
        return Ok(Claim::Forwarded);
    }
    // Nobody answered: any socket file there is left over from a crash.
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(Claim::Primary(UnixListener::bind(path)?))
}

/// Calls `activate` for every later launch, until the listener fails.
pub fn serve(listener: UnixListener, activate: impl Fn()) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut message = [0; ACTIVATE.len()];
        if stream.read_exact(&mut message).is_ok() && message == ACTIVATE {
            activate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "armarium-app-instance-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_second_launch_activates_the_first() {
        let dir = scratch("second");
        let path = dir.join("app.sock");
        let Claim::Primary(listener) = claim(&path).unwrap() else {
            panic!("the first launch should be primary");
        };
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || serve(listener, move || tx.send(()).unwrap()));
        assert!(matches!(claim(&path).unwrap(), Claim::Forwarded));
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_stale_socket_is_replaced() {
        let dir = scratch("stale");
        let path = dir.join("app.sock");
        drop(UnixListener::bind(&path).unwrap());
        assert!(path.exists());
        assert!(matches!(claim(&path).unwrap(), Claim::Primary(_)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
