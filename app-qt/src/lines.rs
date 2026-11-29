//! How a Book's fields read as one line of text, shared by the list, the
//! grid and the details sidebar.

use armarium_core::model::Book;

pub fn authors_line(book: &Book) -> String {
    book.metadata
        .authors
        .iter()
        .map(|a| a.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// "Dune 2", "Discworld 1.5", or "" outside a series.
pub fn series_line(book: &Book) -> String {
    let m = &book.metadata;
    match (&m.series, m.series_index) {
        (Some(series), Some(index)) => format!("{series} {index}"),
        (Some(series), None) => series.clone(),
        (None, _) => String::new(),
    }
}

/// "Dune, book 2" for the details sidebar.
pub fn series_detail(book: &Book) -> Option<String> {
    let m = &book.metadata;
    m.series.as_ref().map(|s| match m.series_index {
        Some(i) => format!("{s}, book {i}"),
        None => s.clone(),
    })
}

pub fn formats_line(book: &Book) -> String {
    book.formats
        .iter()
        .map(|f| f.kind.label())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A file size in decimal units, as GNOME shows them: "512 bytes", "1.2 MB".
pub fn file_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["kB", "MB", "GB", "TB", "PB"];
    if bytes < 1000 {
        return if bytes == 1 {
            "1 byte".to_owned()
        } else {
            format!("{bytes} bytes")
        };
    }
    let mut value = bytes as f64 / 1000.0;
    let mut unit = 0;
    while value >= 999.95 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;
    use armarium_core::model::{Author, BookId, Metadata};

    fn book() -> Book {
        Book {
            id: BookId(1),
            metadata: Metadata {
                title: "Guards! Guards!".into(),
                authors: vec![Author::new("Terry Pratchett"), Author::new("Someone Else")],
                series: Some("Discworld".into()),
                series_index: Some(8.0),
                ..Metadata::default()
            },
            date_added: 0,
            path: "1".into(),
            cover: None,
            formats: Vec::new(),
        }
    }

    #[test]
    fn lines() {
        let mut book = book();
        assert_eq!(authors_line(&book), "Terry Pratchett, Someone Else");
        assert_eq!(series_line(&book), "Discworld 8");
        assert_eq!(series_detail(&book).as_deref(), Some("Discworld, book 8"));
        book.metadata.series_index = Some(1.5);
        assert_eq!(series_line(&book), "Discworld 1.5");
        book.metadata.series = None;
        assert_eq!(series_line(&book), "");
        assert_eq!(series_detail(&book), None);
    }

    #[test]
    fn file_sizes() {
        assert_eq!(file_size(1), "1 byte");
        assert_eq!(file_size(512), "512 bytes");
        assert_eq!(file_size(1_234), "1.2 kB");
        assert_eq!(file_size(1_234_567), "1.2 MB");
        assert_eq!(file_size(999_999), "1.0 MB");
        assert_eq!(file_size(3_000_000_000), "3.0 GB");
    }
}
