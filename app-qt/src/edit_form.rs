//! The Edit Metadata forms, as JSON the QML dialogs fill in and send back.
//!
//! For one Book the form holds every field. For several it holds the fields
//! they can share (Authors, Series, Publisher, Language); a field they all
//! share shows its value, one they differ in is "mixed", and only the fields
//! the user changes are saved, as the GTK app's dialogs do.

use armarium_core::model::{Author, Book, FieldEdit, Metadata, MetadataEdit};
use armarium_core::text;
use serde_json::{Value, json};

/// The form for one Book.
pub fn single(book: &Book) -> Value {
    let m = &book.metadata;
    json!({
        "title": m.title,
        "authors": authors_json(&m.authors),
        "series": m.series.clone().unwrap_or_default(),
        "seriesIndex": m.series_index.map(|i| i.to_string()).unwrap_or_default(),
        "publisher": m.publisher.clone().unwrap_or_default(),
        "published": m.published.clone().unwrap_or_default(),
        "language": m.language.clone().unwrap_or_default(),
        "isbn": m.isbn.clone().unwrap_or_default(),
        "description": m.description.clone().unwrap_or_default(),
    })
}

/// The Metadata a filled-in single form describes. Errors name what is
/// wrong, for the dialog to show.
pub fn metadata(form: &Value) -> Result<Metadata, String> {
    let text = |key: &str| {
        Some(form[key].as_str().unwrap_or_default().trim().to_owned()).filter(|t| !t.is_empty())
    };
    let title = text("title").ok_or("A book needs a title")?;
    let series_index = series_index(form["seriesIndex"].as_str().unwrap_or_default())
        .map_err(|()| "The number in series must be a number, like 2 or 1.5".to_owned())?;
    Ok(Metadata {
        title,
        authors: authors(&form["authors"]),
        series: text("series"),
        series_index,
        publisher: text("publisher"),
        published: text("published"),
        language: text("language"),
        isbn: text("isbn"),
        description: text("description"),
    })
}

/// "2", "1.5" or "1,5" (a decimal comma), or nothing.
pub fn series_index(text: &str) -> Result<Option<f64>, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|i| i.is_finite())
        .map(Some)
        .ok_or(())
}

/// The form for several Books.
pub fn bulk(books: &[&Book]) -> Value {
    let field = |get: fn(&Metadata) -> Option<String>| match shared(books, |m| get(m)) {
        Some(value) => json!({ "mixed": false, "value": value.unwrap_or_default() }),
        None => json!({ "mixed": true, "value": "" }),
    };
    let authors = shared(books, |m| m.authors.clone());
    json!({
        "count": books.len(),
        "authorsMixed": authors.is_none(),
        "authors": authors_json(&authors.unwrap_or_default()),
        "series": field(|m| m.series.clone()),
        "publisher": field(|m| m.publisher.clone()),
        "language": field(|m| m.language.clone()),
    })
}

/// The change a filled-in bulk form makes, given the form it started as.
/// Each field in `form` is `{"value", "cleared"}`; `authors` is the list as
/// edited.
pub fn bulk_edit(initial: &Value, form: &Value) -> MetadataEdit {
    let field = |key: &str| {
        let value = form[key]["value"].as_str().unwrap_or_default().trim();
        let cleared = form[key]["cleared"].as_bool().unwrap_or(false);
        let start = &initial[key];
        if value.is_empty() {
            if cleared {
                FieldEdit::Clear
            } else {
                FieldEdit::Keep
            }
        } else if start["mixed"] == false && start["value"].as_str() == Some(value) {
            FieldEdit::Keep
        } else {
            FieldEdit::Set(value.to_owned())
        }
    };
    let rows = form["authors"].as_array().cloned().unwrap_or_default();
    let start = initial["authors"].as_array().cloned().unwrap_or_default();
    let unchanged = rows.len() == start.len()
        && rows.iter().zip(&start).all(|(row, author)| {
            row["name"] == author["name"] && row["sortName"] == author["sortName"]
        });
    MetadataEdit {
        authors: (!unchanged).then(|| authors(&form["authors"])),
        series: field("series"),
        publisher: field("publisher"),
        language: field("language"),
    }
}

/// Why a bulk edit can't be saved, or `None` if it can.
pub fn bulk_problem(edit: &MetadataEdit) -> Option<&'static str> {
    if edit.is_empty() {
        Some("Nothing has changed")
    } else if edit.authors.as_ref().is_some_and(Vec::is_empty) {
        Some("The books need at least one author")
    } else {
        None
    }
}

/// The value every Book has, or `None` if they differ.
fn shared<T: PartialEq>(books: &[&Book], get: impl Fn(&Metadata) -> T) -> Option<T> {
    let mut values = books.iter().map(|b| get(&b.metadata));
    let first = values.next()?;
    values.all(|v| v == first).then_some(first)
}

fn authors_json(authors: &[Author]) -> Value {
    authors
        .iter()
        .map(|a| json!({ "name": a.name, "sortName": a.sort_name }))
        .collect()
}

/// The authors in a form's list, skipping blank names. A blank sort name is
/// derived from the name.
fn authors(list: &Value) -> Vec<Author> {
    list.as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let name = row["name"].as_str().unwrap_or_default().trim().to_owned();
                    if name.is_empty() {
                        return None;
                    }
                    let sort_name = Some(row["sortName"].as_str().unwrap_or_default().trim())
                        .filter(|s| !s.is_empty())
                        .map_or_else(|| text::author_sort_name(&name), str::to_owned);
                    Some(Author { name, sort_name })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use armarium_core::model::BookId;

    fn book(id: i64, series: Option<&str>, publisher: Option<&str>, author: &str) -> Book {
        Book {
            id: BookId(id),
            metadata: Metadata {
                title: format!("Book {id}"),
                authors: vec![Author::new(author)],
                series: series.map(str::to_owned),
                series_index: Some(id as f64),
                publisher: publisher.map(str::to_owned),
                ..Metadata::default()
            },
            date_added: 0,
            path: id.to_string(),
            cover: None,
            formats: Vec::new(),
        }
    }

    #[test]
    fn a_single_form_round_trips() {
        let mut original = book(3, Some("Discworld"), Some("Gollancz"), "Terry Pratchett");
        original.metadata.description = Some("Witches.".into());
        let form = single(&original);
        assert_eq!(form["seriesIndex"], "3");
        assert_eq!(metadata(&form).unwrap(), original.metadata);
    }

    #[test]
    fn a_single_form_is_checked() {
        let mut form = single(&book(1, None, None, "Anne"));
        form["seriesIndex"] = json!("1,5");
        assert_eq!(metadata(&form).unwrap().series_index, Some(1.5));
        form["seriesIndex"] = json!("two");
        assert!(metadata(&form).is_err());
        form["seriesIndex"] = json!("");
        form["title"] = json!("   ");
        assert_eq!(metadata(&form).unwrap_err(), "A book needs a title");
    }

    #[test]
    fn blank_authors_are_dropped_and_sort_names_derived() {
        let mut form = single(&book(1, None, None, "Anne"));
        form["authors"] = json!([
            { "name": "Ursula K. Le Guin", "sortName": "" },
            { "name": "  ", "sortName": "x" },
            { "name": "Iain M. Banks", "sortName": "Banks, Iain" },
        ]);
        let authors = metadata(&form).unwrap().authors;
        assert_eq!(authors.len(), 2);
        assert_eq!(
            authors[0].sort_name,
            text::author_sort_name("Ursula K. Le Guin")
        );
        assert_eq!(authors[1].sort_name, "Banks, Iain");
    }

    #[test]
    fn a_bulk_form_shows_shared_values_and_marks_mixed_ones() {
        let a = book(1, Some("Discworld"), Some("Gollancz"), "Terry Pratchett");
        let b = book(2, Some("Discworld"), Some("Corgi"), "Terry Pratchett");
        let form = bulk(&[&a, &b]);
        assert_eq!(form["count"], 2);
        assert_eq!(
            form["series"],
            json!({ "mixed": false, "value": "Discworld" })
        );
        assert_eq!(form["publisher"]["mixed"], true);
        assert_eq!(form["language"], json!({ "mixed": false, "value": "" }));
        assert_eq!(form["authorsMixed"], false);
        assert_eq!(form["authors"][0]["name"], "Terry Pratchett");
    }

    #[test]
    fn a_bulk_edit_changes_only_what_the_user_changed() {
        let a = book(1, Some("Discworld"), Some("Gollancz"), "Terry Pratchett");
        let b = book(2, Some("Discworld"), Some("Corgi"), "Neil Gaiman");
        let initial = bulk(&[&a, &b]);
        let untouched = json!({
            "authors": [],
            "series": { "value": "Discworld", "cleared": false },
            "publisher": { "value": "", "cleared": false },
            "language": { "value": "", "cleared": false },
        });
        let edit = bulk_edit(&initial, &untouched);
        assert!(edit.is_empty());
        assert_eq!(bulk_problem(&edit), Some("Nothing has changed"));

        let changed = json!({
            "authors": [{ "name": "Terry Pratchett", "sortName": "" }],
            "series": { "value": "", "cleared": true },
            "publisher": { "value": "Gollancz", "cleared": false },
            "language": { "value": "en", "cleared": false },
        });
        let edit = bulk_edit(&initial, &changed);
        assert_eq!(edit.authors.as_ref().map(Vec::len), Some(1));
        assert_eq!(edit.series, FieldEdit::Clear);
        assert_eq!(edit.publisher, FieldEdit::Set("Gollancz".into()));
        assert_eq!(edit.language, FieldEdit::Set("en".into()));
        assert_eq!(bulk_problem(&edit), None);
    }

    #[test]
    fn removing_every_author_cannot_be_saved() {
        let a = book(1, None, None, "Terry Pratchett");
        let b = book(2, None, None, "Terry Pratchett");
        let initial = bulk(&[&a, &b]);
        let form = json!({
            "authors": [],
            "series": { "value": "", "cleared": false },
            "publisher": { "value": "", "cleared": false },
            "language": { "value": "", "cleared": false },
        });
        let edit = bulk_edit(&initial, &form);
        assert_eq!(edit.authors, Some(Vec::new()));
        assert_eq!(
            bulk_problem(&edit),
            Some("The books need at least one author")
        );
    }
}
