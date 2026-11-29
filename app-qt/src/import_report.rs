//! How an Import's outcome reads: a one-line summary for the toast and a
//! line per file for its Details.

use armarium_core::import::{ImportReport, Outcome};

/// "3 added · 1 merged as formats · 2 skipped".
pub fn summary(report: &ImportReport) -> String {
    let mut parts = Vec::new();
    if report.added() > 0 {
        parts.push(format!("{} added", report.added()));
    }
    if report.merged() > 0 {
        parts.push(format!("{} merged as formats", report.merged()));
    }
    if report.skipped() > 0 {
        parts.push(format!("{} skipped", report.skipped()));
    }
    if parts.is_empty() {
        parts.push("No EPUB or PDF files found".into());
    }
    parts.join(" · ")
}

/// Each file's name and what became of it, as a JSON array of
/// `{"file", "status"}`.
pub fn details_json(report: &ImportReport) -> String {
    let rows: Vec<serde_json::Value> = report
        .items
        .iter()
        .map(|(path, outcome)| {
            let status = match outcome {
                Outcome::Added(_) => "Added".to_owned(),
                Outcome::Merged(_) => "Added as a new format".to_owned(),
                Outcome::Skipped(reason) => format!("Skipped: {reason}"),
            };
            let file = path
                .file_name()
                .map_or_else(|| path.to_string_lossy(), |n| n.to_string_lossy());
            serde_json::json!({ "file": file, "path": path.to_string_lossy(), "status": status })
        })
        .collect();
    serde_json::Value::Array(rows).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use armarium_core::import::SkipReason;
    use armarium_core::model::BookId;
    use std::path::PathBuf;

    #[test]
    fn summarises_each_outcome() {
        let report = ImportReport {
            items: vec![
                (PathBuf::from("/in/a.epub"), Outcome::Added(BookId(1))),
                (PathBuf::from("/in/b.epub"), Outcome::Added(BookId(2))),
                (PathBuf::from("/in/a.pdf"), Outcome::Merged(BookId(1))),
                (
                    PathBuf::from("/in/c.txt"),
                    Outcome::Skipped(SkipReason::Unsupported),
                ),
            ],
        };
        assert_eq!(
            summary(&report),
            "2 added · 1 merged as formats · 1 skipped"
        );
        let rows: serde_json::Value = serde_json::from_str(&details_json(&report)).unwrap();
        assert_eq!(rows[2]["status"], "Added as a new format");
        assert_eq!(rows[3]["file"], "c.txt");
        assert_eq!(rows[3]["status"], "Skipped: not an EPUB or PDF");
    }

    #[test]
    fn nothing_found() {
        assert_eq!(
            summary(&ImportReport::default()),
            "No EPUB or PDF files found"
        );
        assert_eq!(details_json(&ImportReport::default()), "[]");
    }
}
