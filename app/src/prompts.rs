//! What the window asks before an action that can't be undone: moving Books
//! or a Format to the Trash, and Merging Books. Worded as the GTK app's
//! dialogs are.

use armarium_core::merge;
use armarium_core::model::{Book, Format};
use serde_json::{Value, json};

/// The question before moving `books` to the Trash.
pub fn delete_books(books: &[&Book]) -> Option<Value> {
    let (heading, body) = match books {
        [] => return None,
        [book] => (
            format!("Move “{}” to the Trash?", book.metadata.title),
            "Its files are moved to the Trash and it is removed from the library.",
        ),
        _ => (
            format!("Move {} Books to the Trash?", books.len()),
            "Their files are moved to the Trash and they are removed from the library.",
        ),
    };
    Some(json!({ "heading": heading, "body": body }))
}

/// The question before moving one `format` of `book` to the Trash.
pub fn delete_format(book: &Book, format: &Format) -> Value {
    let heading = format!(
        "Move the {} of “{}” to the Trash?",
        format.kind.label(),
        book.metadata.title
    );
    let body = if book.formats.len() == 1 {
        "It is the book’s only format, so the book is removed from the library too."
    } else {
        "The book keeps its other formats."
    };
    json!({ "heading": heading, "body": body })
}

/// The Merge dialog's text when keeping `books[keep]`, and whether Merging
/// moves anything to the Trash.
pub fn merge_body(books: &[Book], keep: usize) -> (String, bool) {
    let others: Vec<Book> = books
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != keep)
        .map(|(_, book)| book.clone())
        .collect();
    let plan = merge::plan(&books[keep], &others);
    let mut body = "The book you choose keeps its metadata and cover and gains the others’ \
                    formats. The others are removed from the library. This can’t be undone."
        .to_owned();
    if !plan.duplicates.is_empty() {
        body.push_str("\n\nThe kept book already has these formats, so they go to the Trash:");
        for (book, format) in &plan.duplicates {
            body.push_str(&format!(
                "\n• {} of “{}”",
                format.kind.label(),
                book.metadata.title
            ));
        }
    }
    (body, !plan.duplicates.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use armarium_core::model::{Author, BookId, FormatId, FormatKind, Metadata};

    fn book(id: i64, title: &str, kinds: &[FormatKind]) -> Book {
        Book {
            id: BookId(id),
            metadata: Metadata {
                title: title.into(),
                authors: vec![Author::new("Frank Herbert")],
                ..Metadata::default()
            },
            date_added: 0,
            path: id.to_string(),
            cover: None,
            formats: kinds
                .iter()
                .enumerate()
                .map(|(i, &kind)| Format {
                    id: FormatId(id * 10 + i as i64),
                    kind,
                    file_name: format!("{title}.{}", kind.extension()),
                    size: 1,
                })
                .collect(),
        }
    }

    #[test]
    fn asks_about_one_book_or_several() {
        let dune = book(1, "Dune", &[FormatKind::Epub]);
        let messiah = book(2, "Dune Messiah", &[FormatKind::Epub]);
        assert_eq!(
            delete_books(&[&dune]).unwrap()["heading"],
            "Move “Dune” to the Trash?"
        );
        assert_eq!(
            delete_books(&[&dune, &messiah]).unwrap()["heading"],
            "Move 2 Books to the Trash?"
        );
        assert!(delete_books(&[]).is_none());
    }

    #[test]
    fn says_when_the_last_format_takes_the_book_with_it() {
        let only = book(1, "Dune", &[FormatKind::Epub]);
        assert!(
            delete_format(&only, &only.formats[0])["body"]
                .as_str()
                .unwrap()
                .contains("only format")
        );
        let both = book(2, "Dune", &[FormatKind::Epub, FormatKind::Pdf]);
        assert_eq!(
            delete_format(&both, &both.formats[1])["heading"],
            "Move the PDF of “Dune” to the Trash?"
        );
    }

    #[test]
    fn merge_lists_formats_that_go_to_the_trash() {
        let books = [
            book(1, "Dune", &[FormatKind::Epub]),
            book(2, "Dune (scan)", &[FormatKind::Pdf]),
            book(3, "Dune copy", &[FormatKind::Epub]),
        ];
        let (body, destructive) = merge_body(&books, 0);
        assert!(destructive);
        assert!(body.contains("• EPUB of “Dune copy”"));
        let (body, destructive) = merge_body(&books[..2], 1);
        assert!(!destructive);
        assert!(!body.contains("Trash:"));
    }
}
