//! Cover thumbnails for the grid and list: scaled copies of each `cover.jpg`
//! cached under the cache folder's `thumbnails/` (rebuildable), made off the
//! main thread. QML loads the files itself, asynchronously.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use armarium_core::cover;

/// Longest side of a cached thumbnail; enough for the largest tile at 2×.
pub const MAX_SIDE: u32 = 720;

/// The thumbnail file for the Cover at `cover`, keyed on its path and
/// modification time so a replaced Cover gets a fresh one. `None` if the
/// Cover cannot be read.
pub fn path_for(dir: &Path, cover: &Path) -> Option<PathBuf> {
    let modified = std::fs::metadata(cover).ok()?.modified().ok()?;
    let mut hasher = DefaultHasher::new();
    cover.hash(&mut hasher);
    modified
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos()
        .hash(&mut hasher);
    Some(dir.join(format!("{:016x}.jpg", hasher.finish())))
}

/// Makes the thumbnail for `cover` if it is missing, and returns its path.
pub fn ensure(dir: &Path, cover: &Path) -> Option<PathBuf> {
    let thumb = path_for(dir, cover)?;
    if !thumb.exists() {
        cover::thumbnail(cover, &thumb, MAX_SIDE).ok()?;
    }
    Some(thumb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_a_thumbnail_once_and_renames_it_when_the_cover_changes() {
        let dir = std::env::temp_dir().join(format!("armarium-app-thumbs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cover = dir.join("cover.jpg");
        image::RgbImage::new(1200, 1800).save(&cover).unwrap();

        let thumbs = dir.join("thumbnails");
        let first = ensure(&thumbs, &cover).unwrap();
        let (w, h) = image::image_dimensions(&first).unwrap();
        assert_eq!((w, h), (480, MAX_SIDE));
        assert_eq!(ensure(&thumbs, &cover), Some(first.clone()));

        std::thread::sleep(std::time::Duration::from_millis(20));
        image::RgbImage::new(600, 900).save(&cover).unwrap();
        assert_ne!(path_for(&thumbs, &cover), Some(first));

        assert_eq!(ensure(&thumbs, &dir.join("missing.jpg")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
