//! Replacing a Book's Cover: reading the Cover Candidates Apple Books
//! returned, and staging the image the user chose until the Edit Metadata
//! dialog is saved. The network requests themselves are QML's (Qt's network
//! stack), so no HTTP or TLS code is compiled into the app.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use armarium_core::cover;
use armarium_core::cover_search;
use serde_json::json;

/// The candidates in an Apple Books response as a JSON array of
/// `{"title", "author", "thumbnail", "full"}`, those titled `title` first.
pub fn candidates_json(response: &[u8], title: &str) -> Result<String, String> {
    let candidates = cover_search::parse_results(response, title).map_err(|e| e.to_string())?;
    let rows: Vec<serde_json::Value> = candidates
        .into_iter()
        .map(|c| {
            json!({
                "title": c.title,
                "author": c.author,
                "thumbnail": c.thumbnail_url,
                "full": c.full_url,
            })
        })
        .collect();
    Ok(serde_json::Value::Array(rows).to_string())
}

/// Checks that `encoded` is an image and keeps it, as the JPEG the Cover will
/// be, in `dir` until Save. Returns the staged file.
pub fn stage(encoded: &[u8], dir: &Path) -> Result<PathBuf, String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!(
        "staged-cover-{}-{}.jpg",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    cover::save(encoded, &path).map_err(|e| format!("Could not read the image: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgb8(image::RgbImage::new(width, height))
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        bytes
    }

    #[test]
    fn stages_images_as_jpeg_and_refuses_anything_else() {
        let dir = std::env::temp_dir().join(format!("armarium-app-covers-{}", std::process::id()));
        let staged = stage(&png(20, 30), &dir).unwrap();
        assert_eq!(image::image_dimensions(&staged).unwrap(), (20, 30));
        assert_eq!(
            image::ImageReader::open(&staged)
                .unwrap()
                .with_guessed_format()
                .unwrap()
                .format(),
            Some(image::ImageFormat::Jpeg)
        );
        assert!(stage(b"not an image", &dir).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_candidates_with_the_same_title_first() {
        let response = br#"{"results": [
            {"trackName": "Dune Messiah", "artistName": "Frank Herbert", "artworkUrl100": "https://a/1/100x100bb.jpg"},
            {"trackName": "Dune", "artistName": "Frank Herbert", "artworkUrl100": "https://a/2/100x100bb.jpg"},
            {"trackName": "No Art", "artistName": "Nobody"}
        ]}"#;
        let rows: serde_json::Value =
            serde_json::from_str(&candidates_json(response, "Dune").unwrap()).unwrap();
        assert_eq!(rows.as_array().unwrap().len(), 2);
        assert_eq!(rows[0]["title"], "Dune");
        assert!(
            rows[0]["full"]
                .as_str()
                .unwrap()
                .starts_with("https://a/2/")
        );
        assert!(candidates_json(b"<html>", "Dune").is_err());
    }
}
