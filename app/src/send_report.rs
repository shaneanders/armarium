//! The words around Sending to a Kindle: whether to ask EPUB or PDF first,
//! and how a Send went. Worded as the GTK app does.

use armarium_core::device::{SendOutcome, SendReport};
use armarium_core::model::{Book, FormatKind};
use serde_json::{Value, json};

/// The question before Sending `books` when some have both an EPUB and a
/// PDF, as `{"heading", "body"}`; `None` if there's nothing to ask.
pub fn prompt(books: &[&Book]) -> Option<Value> {
    let both = books
        .iter()
        .filter(|b| b.format(FormatKind::Epub).is_some() && b.format(FormatKind::Pdf).is_some())
        .count();
    if both == 0 {
        return None;
    }
    let (heading, body) = match books {
        [book] => (
            format!("Send “{}” as EPUB or PDF?", book.metadata.title),
            "The EPUB is converted for the Kindle; the PDF is sent as it is. \
             A copy already on the Kindle is replaced."
                .to_owned(),
        ),
        _ => {
            let n = books.len();
            let body = match both {
                1 => format!("One of the {n} books has both."),
                _ if both == n => format!("All {n} books have both."),
                _ => format!("{both} of the {n} books have both."),
            };
            let others = if both < n {
                " The others are sent in the one format they have."
            } else {
                ""
            };
            ("Send EPUB or PDF?".to_owned(), format!("{body}{others}"))
        }
    };
    Some(json!({ "heading": heading, "body": body }))
}

/// "3 sent · 1 failed".
pub fn summary(report: &SendReport) -> String {
    let failed = report
        .items
        .iter()
        .filter(|(_, outcome)| matches!(outcome, SendOutcome::Failed(_)))
        .count();
    let sent = report.items.len() - failed;
    let mut parts = Vec::new();
    if sent > 0 {
        parts.push(format!("{sent} sent"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    parts.join(" · ")
}

/// Each Book's title and how its Send went, as a JSON array of
/// `{"file", "path", "status"}` for the same Details dialog Import uses.
pub fn details_json(report: &SendReport, books: &[Book]) -> String {
    let rows: Vec<Value> = report
        .items
        .iter()
        .map(|(id, outcome)| {
            let title = books
                .iter()
                .find(|b| b.id == *id)
                .map_or("", |b| b.metadata.title.as_str());
            let status = match outcome {
                SendOutcome::Sent => "Sent".to_owned(),
                SendOutcome::Failed(reason) => format!("Failed: {reason}"),
            };
            json!({ "file": title, "path": title, "status": status })
        })
        .collect();
    Value::Array(rows).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use armarium_core::model::{Author, BookId, Format, FormatId, Metadata};

    fn book(id: i64, kinds: &[FormatKind]) -> Book {
        Book {
            id: BookId(id),
            metadata: Metadata {
                title: format!("Book {id}"),
                authors: vec![Author::new("Anne")],
                ..Metadata::default()
            },
            date_added: 0,
            path: id.to_string(),
            cover: None,
            formats: kinds
                .iter()
                .map(|&kind| Format {
                    id: FormatId(id),
                    kind,
                    file_name: format!("b.{}", kind.extension()),
                    size: 1,
                })
                .collect(),
        }
    }

    #[test]
    fn asks_only_when_a_book_has_both_formats() {
        let epub = book(1, &[FormatKind::Epub]);
        let both = book(2, &[FormatKind::Epub, FormatKind::Pdf]);
        assert!(prompt(&[&epub]).is_none());
        assert_eq!(
            prompt(&[&both]).unwrap()["heading"],
            "Send “Book 2” as EPUB or PDF?"
        );
        assert_eq!(
            prompt(&[&epub, &both]).unwrap()["body"],
            "One of the 2 books has both. The others are sent in the one format they have."
        );
        assert_eq!(
            prompt(&[&both, &both]).unwrap()["body"],
            "All 2 books have both."
        );
    }

    #[test]
    fn summarises_a_send() {
        let report = SendReport {
            items: vec![
                (BookId(1), SendOutcome::Sent),
                (BookId(2), SendOutcome::Failed("no room".into())),
            ],
        };
        assert_eq!(summary(&report), "1 sent · 1 failed");
        let rows: Value = serde_json::from_str(&details_json(&report, &[book(2, &[])])).unwrap();
        assert_eq!(rows[1]["file"], "Book 2");
        assert_eq!(rows[1]["status"], "Failed: no room");
    }
}
