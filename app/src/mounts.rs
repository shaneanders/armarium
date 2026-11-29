//! Finding a connected Kindle without GIO: the removable drives mounted
//! right now, read from `/proc/self/mountinfo` on Linux and `/Volumes` on
//! macOS. The window asks again every couple of seconds; that costs one small
//! read, and a drive only counts once [`Device::at`] recognises it.
//!
//! [`Device::at`]: armarium_core::device::Device::at

use std::path::{Path, PathBuf};

/// A mounted drive that could be a Kindle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    /// Where it is mounted, e.g. `/run/media/reader/Kindle`.
    pub root: PathBuf,
    /// The block device, e.g. `/dev/sdb1`, for ejecting it.
    pub source: String,
}

impl Mount {
    /// The drive's name: its folder's, as file managers show it.
    pub fn name(&self) -> String {
        self.root
            .file_name()
            .map_or_else(|| "Kindle".to_owned(), |n| n.to_string_lossy().into_owned())
    }
}

/// The drives mounted where desktops mount removable ones.
pub fn removable() -> Vec<Mount> {
    if cfg!(target_os = "macos") {
        return std::fs::read_dir("/Volumes")
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| Mount {
                        source: String::new(),
                        root: e.path(),
                    })
                    .collect()
            })
            .unwrap_or_default();
    }
    std::fs::read_to_string("/proc/self/mountinfo")
        .map(|text| parse_mountinfo(&text))
        .unwrap_or_default()
}

/// The removable mounts in a `mountinfo` listing: those under `/run/media`,
/// `/media` or `/mnt` with a `/dev/` source.
pub fn parse_mountinfo(text: &str) -> Vec<Mount> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(' ').collect();
            let root = unescape(fields.get(4)?);
            let separator = fields.iter().position(|f| *f == "-")?;
            let source = unescape(fields.get(separator + 2)?);
            let removable = ["/run/media/", "/media/", "/mnt/"]
                .iter()
                .any(|prefix| root.starts_with(prefix));
            (removable && source.starts_with("/dev/")).then(|| Mount {
                root: PathBuf::from(root),
                source,
            })
        })
        .collect()
}

/// Undoes mountinfo's octal escapes (`\040` for a space).
fn unescape(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 3 < bytes.len()
            && bytes[i + 1..i + 4]
                .iter()
                .all(|b| (b'0'..=b'7').contains(b))
        {
            let value =
                (bytes[i + 1] - b'0') * 64 + (bytes[i + 2] - b'0') * 8 + (bytes[i + 3] - b'0');
            out.push(value);
            i += 4;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Unmounts and powers off the drive behind `mount` so it can be unplugged,
/// through UDisks2 (macOS: `diskutil eject`). The Kindle only looks for new
/// Books after a safe eject. Returns what went wrong, if anything.
pub fn eject(mount: &Mount) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        return run("diskutil", &["eject", &mount.root.to_string_lossy()]);
    }
    run(
        "udisksctl",
        &[
            "unmount",
            "--block-device",
            &mount.source,
            "--no-user-interaction",
        ],
    )?;
    // Not every drive can be powered off; unmounted is safe to unplug.
    let _ = run(
        "udisksctl",
        &[
            "power-off",
            "--block-device",
            &mount.source,
            "--no-user-interaction",
        ],
    );
    Ok(())
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(if message.is_empty() {
            format!("{program} failed")
        } else {
            message
        })
    }
}

/// Whether `root` is still mounted and still a Kindle.
pub fn still_there(root: &Path) -> bool {
    armarium_core::device::Device::at(root).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOUNTINFO: &str = "\
26 33 0:24 / /proc rw,nosuid - proc proc rw
33 1 0:30 / / rw,relatime shared:1 - btrfs /dev/nvme0n1p2 rw
120 33 8:17 / /run/media/reader/Kindle rw,nosuid,nodev,relatime shared:70 - vfat /dev/sdb1 rw,uid=1000
121 33 8:33 / /run/media/reader/My\\040Drive rw,nosuid - exfat /dev/sdc1 rw
122 33 0:50 / /mnt/share rw - nfs server:/export rw
123 33 8:49 / /media/old rw - ext4 /dev/sdd1 rw
";

    #[test]
    fn finds_removable_drives() {
        let mounts = parse_mountinfo(MOUNTINFO);
        assert_eq!(
            mounts,
            [
                Mount {
                    root: "/run/media/reader/Kindle".into(),
                    source: "/dev/sdb1".into()
                },
                Mount {
                    root: "/run/media/reader/My Drive".into(),
                    source: "/dev/sdc1".into()
                },
                Mount {
                    root: "/media/old".into(),
                    source: "/dev/sdd1".into()
                },
            ]
        );
        assert_eq!(mounts[0].name(), "Kindle");
        assert_eq!(mounts[1].name(), "My Drive");
    }

    #[test]
    fn this_machine_s_listing_parses() {
        let _ = removable();
    }
}
