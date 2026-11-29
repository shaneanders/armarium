//! The Library's Books as a Qt list model for the grid and the list, with the
//! search, sort and selection from [`Shelf`] and Cover thumbnails made on a
//! worker thread.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::mpsc;

use armarium_core::library::Library;
use armarium_core::model::{Book, SortKey};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{
    QByteArray, QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QString, QVariant,
};

use crate::lines;
use crate::profile::Dirs;
use crate::settings;
use crate::shelf::Shelf;
use crate::thumbnails;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        #[qproperty(i32, count, READ, NOTIFY)]
        #[qproperty(i32, total, READ, NOTIFY)]
        #[qproperty(QString, query, READ, WRITE = set_query_and_filter, NOTIFY)]
        #[qproperty(QString, sort_key, READ, NOTIFY)]
        #[qproperty(bool, descending, READ, NOTIFY)]
        #[qproperty(i32, selected_count, READ, NOTIFY)]
        /// The single selected Book as JSON for the details sidebar, or "".
        #[qproperty(QString, details, READ, NOTIFY)]
        /// Why the Library could not be read, or "".
        #[qproperty(QString, error, READ, NOTIFY)]
        type BookModel = super::BookModelRust;

        fn set_query_and_filter(self: Pin<&mut BookModel>, query: QString);

        /// Opens the Library at `root` and shows its Books.
        #[qinvokable]
        fn load(self: Pin<&mut BookModel>, root: &QString);

        /// Sorts by `key` ("title", "authors", "series", "formats" or
        /// "date-added"), remembering the choice.
        #[qinvokable]
        fn sort_by(self: Pin<&mut BookModel>, key: &QString, descending: bool);

        /// Sorts by `key`: the other way round if it is already the sort,
        /// else in the key's natural direction. For list column headers.
        #[qinvokable]
        fn sort_by_column(self: Pin<&mut BookModel>, key: &QString);

        #[qinvokable]
        fn click(self: Pin<&mut BookModel>, row: i32, toggle: bool, extend: bool);

        #[qinvokable]
        fn select_all(self: Pin<&mut BookModel>);

        #[qinvokable]
        fn clear_selection(self: Pin<&mut BookModel>);

        /// The row of the first selected Book, or -1.
        #[qinvokable]
        fn first_selected_row(self: &BookModel) -> i32;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut BookModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut BookModel>);

        #[inherit]
        fn index(self: &BookModel, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;

        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut BookModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_override]
        fn data(self: &BookModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &BookModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &BookModel, parent: &QModelIndex) -> i32;
    }

    impl cxx_qt::Threading for BookModel {}
}

/// Qt::UserRole.
const USER_ROLE: i32 = 0x0100;

#[derive(Clone, Copy)]
#[repr(i32)]
enum Role {
    Title = USER_ROLE,
    Authors,
    Series,
    Formats,
    DateAdded,
    Thumbnail,
    Selected,
}

const ROLES: [(Role, &str); 7] = [
    (Role::Title, "title"),
    (Role::Authors, "authors"),
    (Role::Series, "series"),
    (Role::Formats, "formats"),
    (Role::DateAdded, "dateAdded"),
    (Role::Thumbnail, "thumbnail"),
    (Role::Selected, "selected"),
];

/// Thumbnails being made or made, by Cover path.
#[derive(Default)]
struct Thumbs {
    /// `None` once a Cover turned out unreadable, so it is not tried again.
    done: HashMap<PathBuf, Option<PathBuf>>,
    pending: HashSet<PathBuf>,
    /// Sends Covers to the worker, started on first use.
    worker: Option<mpsc::Sender<PathBuf>>,
}

pub struct BookModelRust {
    count: i32,
    total: i32,
    query: QString,
    sort_key: QString,
    descending: bool,
    selected_count: i32,
    details: QString,
    error: QString,
    shelf: Shelf,
    library: Option<Library>,
    thumbs: RefCell<Thumbs>,
}

impl Default for BookModelRust {
    fn default() -> Self {
        let (sort, descending) = settings::shared()
            .sort()
            .and_then(|(key, desc)| SortKey::parse(&key).map(|k| (k, desc)))
            .unwrap_or((SortKey::DateAdded, true));
        BookModelRust {
            count: 0,
            total: 0,
            query: QString::default(),
            sort_key: QString::from(sort.as_str()),
            descending,
            selected_count: 0,
            details: QString::default(),
            error: QString::default(),
            shelf: Shelf::new(sort, descending),
            library: None,
            thumbs: RefCell::default(),
        }
    }
}

impl qobject::BookModel {
    fn load(mut self: Pin<&mut Self>, root: &QString) {
        let root = PathBuf::from(root.to_string());
        let result = Library::open(&root).and_then(|library| {
            let books = library.books()?;
            Ok((library, books))
        });
        let (library, books, error) = match result {
            Ok((library, books)) => (Some(library), books, String::new()),
            Err(e) => (
                None,
                Vec::new(),
                format!("Cannot open the Library at {}: {e}", root.display()),
            ),
        };
        self.as_mut().rust_mut().library = library;
        self.as_mut().set_error_text(&error);
        self.as_mut().reshelve(|shelf| shelf.set_books(books));
    }

    fn set_query_and_filter(mut self: Pin<&mut Self>, query: QString) {
        if query == self.query {
            return;
        }
        let text = query.to_string();
        self.as_mut().rust_mut().query = query;
        self.as_mut().query_changed();
        self.reshelve(|shelf| shelf.set_query(&text));
    }

    fn sort_by(mut self: Pin<&mut Self>, key: &QString, descending: bool) {
        let Some(key) = SortKey::parse(&key.to_string()) else {
            return;
        };
        settings::shared().set_sort(key.as_str(), descending);
        if self.descending != descending {
            self.as_mut().rust_mut().descending = descending;
            self.as_mut().descending_changed();
        }
        if self.sort_key.to_string() != key.as_str() {
            self.as_mut().rust_mut().sort_key = QString::from(key.as_str());
            self.as_mut().sort_key_changed();
        }
        self.reshelve(|shelf| shelf.set_sort(key, descending));
    }

    fn sort_by_column(self: Pin<&mut Self>, key: &QString) {
        let Some(sort) = SortKey::parse(&key.to_string()) else {
            return;
        };
        let (current, descending) = self.shelf.sort();
        let descending = if current == sort {
            !descending
        } else {
            sort.starts_descending()
        };
        self.sort_by(key, descending);
    }

    fn click(mut self: Pin<&mut Self>, row: i32, toggle: bool, extend: bool) {
        let Ok(row) = usize::try_from(row) else {
            return;
        };
        self.as_mut().rust_mut().shelf.click(row, toggle, extend);
        self.selection_changed();
    }

    fn select_all(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().shelf.select_all();
        self.selection_changed();
    }

    fn clear_selection(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().shelf.clear_selection();
        self.selection_changed();
    }

    fn first_selected_row(&self) -> i32 {
        self.shelf
            .selection()
            .first()
            .and_then(|book| self.shelf.row_of(book.id))
            .map_or(-1, |row| row as i32)
    }

    fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.shelf.len() as i32
    }

    fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut names = QHash::<QHashPair_i32_QByteArray>::default();
        for (role, name) in ROLES {
            names.insert(role as i32, QByteArray::from(name));
        }
        names
    }

    fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(book) = usize::try_from(index.row())
            .ok()
            .and_then(|row| self.shelf.book(row))
        else {
            return QVariant::default();
        };
        let text = |s: String| QVariant::from(&QString::from(s.as_str()));
        match role {
            r if r == Role::Title as i32 => text(book.metadata.title.clone()),
            r if r == Role::Authors as i32 => text(lines::authors_line(book)),
            r if r == Role::Series as i32 => text(lines::series_line(book)),
            r if r == Role::Formats as i32 => text(lines::formats_line(book)),
            r if r == Role::DateAdded as i32 => QVariant::from(&(book.date_added as f64)),
            r if r == Role::Thumbnail as i32 => text(self.thumbnail_url(book)),
            r if r == Role::Selected as i32 => {
                QVariant::from(&self.shelf.is_selected(index.row() as usize))
            }
            _ => QVariant::default(),
        }
    }

    /// The thumbnail's `file:` URL if it is made; otherwise "" and asks the
    /// worker to make it.
    fn thumbnail_url(&self, book: &Book) -> String {
        let Some(cover) = self.library.as_ref().and_then(|l| l.cover_path(book)) else {
            return String::new();
        };
        let mut thumbs = self.thumbs.borrow_mut();
        if let Some(done) = thumbs.done.get(&cover) {
            return done.as_deref().map(file_url).unwrap_or_default();
        }
        if thumbs.pending.insert(cover.clone()) {
            if thumbs.worker.is_none() {
                thumbs.worker = Some(self.start_worker());
            }
            if let Some(worker) = &thumbs.worker {
                let _ = worker.send(cover);
            }
        }
        String::new()
    }

    fn start_worker(&self) -> mpsc::Sender<PathBuf> {
        let (tx, rx) = mpsc::channel::<PathBuf>();
        let thread = self.qt_thread();
        let dir = Dirs::from_env().cache_dir().join("thumbnails");
        std::thread::spawn(move || {
            for cover in rx {
                let thumb = thumbnails::ensure(&dir, &cover);
                let delivered = thread.queue(move |model| model.thumbnail_ready(cover, thumb));
                if delivered.is_err() {
                    break;
                }
            }
        });
        tx
    }

    fn thumbnail_ready(mut self: Pin<&mut Self>, cover: PathBuf, thumb: Option<PathBuf>) {
        {
            let mut thumbs = self.thumbs.borrow_mut();
            thumbs.pending.remove(&cover);
            thumbs.done.insert(cover.clone(), thumb);
        }
        let Some(library) = &self.library else {
            return;
        };
        let rows: Vec<i32> = (0..self.shelf.len())
            .filter(|&row| {
                self.shelf
                    .book(row)
                    .and_then(|book| library.cover_path(book))
                    .is_some_and(|path| path == cover)
            })
            .map(|row| row as i32)
            .collect();
        for row in rows {
            self.as_mut().rows_changed(row, row, Role::Thumbnail);
        }
        if self.shelf.single().is_some() {
            self.update_details();
        }
    }

    fn rows_changed(mut self: Pin<&mut Self>, first: i32, last: i32, role: Role) {
        if last < first {
            return;
        }
        let root = QModelIndex::default();
        let top = self.index(first, 0, &root);
        let bottom = self.index(last, 0, &root);
        let mut roles = QList::<i32>::default();
        roles.append(role as i32);
        self.as_mut().data_changed(&top, &bottom, &roles);
    }

    /// Changes the shelf in a way that can change which Books are shown or
    /// their order, resetting the model around it.
    fn reshelve(mut self: Pin<&mut Self>, change: impl FnOnce(&mut Shelf)) {
        self.as_mut().begin_reset_model();
        change(&mut self.as_mut().rust_mut().shelf);
        self.as_mut().end_reset_model();
        let (count, total) = (self.shelf.len() as i32, self.shelf.total() as i32);
        if count != self.count {
            self.as_mut().rust_mut().count = count;
            self.as_mut().count_changed();
        }
        if total != self.total {
            self.as_mut().rust_mut().total = total;
            self.as_mut().total_changed();
        }
        self.selection_changed();
    }

    fn selection_changed(mut self: Pin<&mut Self>) {
        let last = self.shelf.len() as i32 - 1;
        self.as_mut().rows_changed(0, last, Role::Selected);
        let selected = self.shelf.selection().len() as i32;
        if selected != self.selected_count {
            self.as_mut().rust_mut().selected_count = selected;
            self.as_mut().selected_count_changed();
        }
        self.update_details();
    }

    fn update_details(mut self: Pin<&mut Self>) {
        let json = self
            .shelf
            .single()
            .map(|book| {
                let cover = self
                    .library
                    .as_ref()
                    .and_then(|l| l.cover_path(book))
                    .filter(|path| path.exists())
                    .map(|path| file_url(&path))
                    .unwrap_or_default();
                details_json(book, &cover)
            })
            .unwrap_or_default();
        if json != self.details.to_string() {
            self.as_mut().rust_mut().details = QString::from(json.as_str());
            self.as_mut().details_changed();
        }
    }

    fn set_error_text(mut self: Pin<&mut Self>, error: &str) {
        if error != self.error.to_string() {
            if !error.is_empty() {
                eprintln!("{error}");
            }
            self.as_mut().rust_mut().error = QString::from(error);
            self.as_mut().error_changed();
        }
    }
}

fn file_url(path: &std::path::Path) -> String {
    let mut url = String::from("file://");
    for byte in path.to_string_lossy().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                url.push(byte as char);
            }
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    url
}

/// What the details sidebar shows for `book`.
fn details_json(book: &Book, cover: &str) -> String {
    let m = &book.metadata;
    let formats: Vec<serde_json::Value> = book
        .formats
        .iter()
        .map(|f| {
            serde_json::json!({
                "label": f.kind.label(),
                "extension": f.kind.extension(),
                "size": lines::file_size(f.size),
                "fileName": f.file_name,
            })
        })
        .collect();
    let rows: Vec<serde_json::Value> = [
        ("Series", lines::series_detail(book)),
        ("Publisher", m.publisher.clone()),
        ("Published", m.published.clone()),
        ("Language", m.language.clone()),
        ("ISBN", m.isbn.clone()),
    ]
    .into_iter()
    .filter_map(|(label, value)| {
        value
            .filter(|v| !v.is_empty())
            .map(|value| serde_json::json!({ "label": label, "value": value }))
    })
    .collect();
    serde_json::json!({
        "id": book.id.0,
        "title": m.title,
        "authors": lines::authors_line(book),
        "cover": cover,
        "formats": formats,
        "rows": rows,
        "dateAdded": book.date_added,
        "description": m.description.clone().unwrap_or_default(),
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_escape_what_urls_cannot_hold() {
        assert_eq!(
            file_url(std::path::Path::new(
                "/home/reader/Books/Brontë #1/cover.jpg"
            )),
            "file:///home/reader/Books/Bront%C3%AB%20%231/cover.jpg"
        );
    }
}
