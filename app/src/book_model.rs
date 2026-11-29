//! The Library's Books as a Qt list model for the grid and the list, with the
//! search, sort and selection from [`Shelf`] and Cover thumbnails made on a
//! worker thread.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::mpsc;

use armarium_core::device::{Device, Stage};
use armarium_core::library::Library;
use armarium_core::model::{Book, BookId, FormatKind, SortKey};
use armarium_core::suggest::Suggestions;
use armarium_core::text;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{
    QByteArray, QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QString, QVariant,
};

use crate::book_model::qobject::QList_QUrl;
use crate::covers;
use crate::edit_form;
use crate::files;
use crate::import_report;
use crate::lines;
use crate::mounts;
use crate::profile::Dirs;
use crate::prompts;
use crate::send_report;
use crate::settings;
use crate::shelf::Shelf;
use crate::thumbnails;
use cxx_qt_lib::QUrl;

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
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        type QList_QUrl = cxx_qt_lib::QList<cxx_qt_lib::QUrl>;
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;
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
        /// Whether an Import is running.
        #[qproperty(bool, importing, READ, NOTIFY)]
        /// How far the running Import is, from 0 to 1.
        #[qproperty(f64, progress, READ, NOTIFY)]
        /// Whether Metadata is being saved to several Books.
        #[qproperty(bool, editing, READ, NOTIFY)]
        /// The Library's folder.
        #[qproperty(QString, location, READ, NOTIFY)]
        /// The connected Kindle's name, or "" when none is.
        #[qproperty(QString, device_name, READ, NOTIFY)]
        /// "1.2 GB free" on the connected Kindle.
        #[qproperty(QString, device_free, READ, NOTIFY)]
        /// Whether Books are being Sent to the Kindle.
        #[qproperty(bool, sending, READ, NOTIFY)]
        type BookModel = super::BookModelRust;

        /// Looks for a Kindle being connected or disconnected; the window
        /// calls it every couple of seconds.
        #[qinvokable]
        fn check_device(self: Pin<&mut BookModel>);

        /// The question to ask before Sending the selection, if any of it
        /// has both an EPUB and a PDF, as JSON `{"heading", "body"}`, or "".
        #[qinvokable]
        fn send_prompt(self: &BookModel) -> QString;

        /// Sends the selection to the Kindle on a worker thread, preferring
        /// `prefer` ("epub" or "pdf") for Books that have both. `sent` says
        /// how it went.
        #[qinvokable]
        fn send(self: Pin<&mut BookModel>, prefer: &QString);

        /// Ejects the Kindle so it can be unplugged.
        #[qinvokable]
        fn eject(self: Pin<&mut BookModel>);

        /// A Send finished: a summary, and each Book's outcome as JSON.
        #[qsignal]
        fn sent(self: Pin<&mut BookModel>, summary: QString, details: QString);

        /// Opens the Library in the folder at `url` (an empty one if it has
        /// none yet) and remembers it; returns why not, or "".
        #[qinvokable]
        fn switch_library(self: Pin<&mut BookModel>, url: &QUrl) -> QString;

        /// A bulk Metadata edit finished; `error` is "" if it went well.
        #[qsignal]
        fn bulk_saved(self: Pin<&mut BookModel>, error: QString);

        /// The Edit Metadata form for the selection as JSON: `{"mode":
        /// "single", "id", "form"}` for one Book, `{"mode": "bulk", "ids",
        /// "form"}` for several, or "" for none.
        #[qinvokable]
        fn edit_form(self: &BookModel) -> QString;

        /// Saves a filled-in single form; returns what went wrong, or "".
        #[qinvokable]
        fn save_book(self: Pin<&mut BookModel>, id: i64, form: &QString) -> QString;

        /// Checks a filled-in bulk form against the one it started as and,
        /// if it can be saved, saves it on a worker thread and returns "";
        /// otherwise returns why not. `bulkSaved` says how it went.
        #[qinvokable]
        fn save_books(self: Pin<&mut BookModel>, edit: &QString) -> QString;

        /// The Library's Series names that match what has been typed, as a
        /// JSON array.
        #[qinvokable]
        fn series_suggestions(self: &BookModel, typed: &QString) -> QString;

        /// The Apple Books search to start from for a Book titled `title`
        /// whose first author sorts as `author_sort_name`.
        #[qinvokable]
        fn cover_search_term(
            self: &BookModel,
            title: &QString,
            author_sort_name: &QString,
        ) -> QString;

        /// The Apple Books request for `term`.
        #[qinvokable]
        fn cover_search_url(self: &BookModel, term: &QString) -> QString;

        /// The Cover Candidates in an Apple Books `response` as JSON:
        /// `{"candidates": [...]}` or `{"error": "..."}`.
        #[qinvokable]
        fn cover_candidates(self: &BookModel, response: &QString, title: &QString) -> QString;

        /// Keeps an image the user chose (downloaded `bytes`, or the file at
        /// `url`) until Save, as JSON: `{"path", "url"}` or `{"error"}`.
        #[qinvokable]
        fn stage_cover_bytes(self: &BookModel, bytes: &QByteArray) -> QString;

        #[qinvokable]
        fn stage_cover_file(self: &BookModel, url: &QUrl) -> QString;

        /// Where the selected Book's Format with extension `ext` is, to open
        /// it: `{"url"}`, or `{"error"}` if it is missing. An empty `ext`
        /// means the Book's EPUB, or else its PDF.
        #[qinvokable]
        fn format_url(self: &BookModel, ext: &QString) -> QString;

        /// Shows the selected Book in the file manager, its first Format
        /// selected. Returns a folder URL for QML to open if the file
        /// manager can't be asked directly, else "".
        #[qinvokable]
        fn show_in_files(self: &BookModel) -> QString;

        /// The question before moving the selection to the Trash, as JSON
        /// `{"heading", "body"}`, or "" with nothing selected.
        #[qinvokable]
        fn delete_prompt(self: &BookModel) -> QString;

        /// Moves the selected Books to the Trash; returns what went wrong,
        /// or "".
        #[qinvokable]
        fn delete_selected(self: Pin<&mut BookModel>) -> QString;

        #[qinvokable]
        fn delete_format_prompt(self: &BookModel, ext: &QString) -> QString;

        /// Moves the selected Book's Format with extension `ext` to the
        /// Trash; returns what went wrong, or "".
        #[qinvokable]
        fn delete_format(self: Pin<&mut BookModel>, ext: &QString) -> QString;

        /// The selected Books for the Merge dialog as JSON: `{"books":
        /// [{"id", "title", "subtitle", "cover"}], "keep"}` (the one kept
        /// unless the user picks another), or "".
        #[qinvokable]
        fn merge_form(self: &BookModel) -> QString;

        /// The Merge dialog's text when keeping Book `keep` of `ids`, as
        /// JSON `{"body", "destructive"}`.
        #[qinvokable]
        fn merge_body(self: &BookModel, ids: &QString, keep: i64) -> QString;

        /// Merges the Books `ids` into `keep`; returns a summary or what went
        /// wrong, as JSON `{"message"}` or `{"error"}`.
        #[qinvokable]
        fn merge(self: Pin<&mut BookModel>, ids: &QString, keep: i64) -> QString;

        /// Whether `text` is empty or a number in series ("2", "1.5",
        /// "1,5").
        #[qinvokable]
        fn series_index_valid(self: &BookModel, text: &QString) -> bool;

        /// How an author's name sorts ("Le Guin, Ursula K."), for the sort
        /// name to follow the name as it is typed.
        #[qinvokable]
        fn author_sort_name(self: &BookModel, name: &QString) -> QString;

        /// An Import finished: a one-line summary, and the outcome of each
        /// file as JSON (see `import_report`).
        #[qsignal]
        fn imported(self: Pin<&mut BookModel>, summary: QString, details: QString);

        /// Something to tell the user in passing, such as a failure.
        #[qsignal]
        fn notice(self: Pin<&mut BookModel>, text: QString);

        /// Imports files and folders (searched for EPUBs and PDFs) on a
        /// worker thread, then reloads.
        #[qinvokable]
        fn import_urls(self: Pin<&mut BookModel>, urls: &QList_QUrl);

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
    OnDevice,
}

const ROLES: [(Role, &str); 8] = [
    (Role::Title, "title"),
    (Role::Authors, "authors"),
    (Role::Series, "series"),
    (Role::Formats, "formats"),
    (Role::DateAdded, "dateAdded"),
    (Role::Thumbnail, "thumbnail"),
    (Role::Selected, "selected"),
    (Role::OnDevice, "onDevice"),
];

/// The connected Kindle.
struct Connected {
    device: Device,
    name: String,
    /// `None` for a folder standing in for one (`ARMARIUM_DEVICE`).
    mount: Option<mounts::Mount>,
}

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
    importing: bool,
    progress: f64,
    editing: bool,
    location: QString,
    device_name: QString,
    device_free: QString,
    sending: bool,
    device: Option<Connected>,
    /// The Books with a copy on the connected Kindle.
    on_device: HashSet<BookId>,
    /// The Library's folder, which may not exist until the first Import.
    root: PathBuf,
    shelf: Shelf,
    library: Option<Library>,
    thumbs: RefCell<Thumbs>,
}

impl Default for BookModelRust {
    fn default() -> Self {
        // Covers chosen in an edit that was then cancelled.
        let _ = std::fs::remove_dir_all(staging_dir());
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
            importing: false,
            progress: 0.0,
            editing: false,
            location: QString::default(),
            device_name: QString::default(),
            device_free: QString::default(),
            sending: false,
            device: None,
            on_device: HashSet::new(),
            root: PathBuf::new(),
            shelf: Shelf::new(sort, descending),
            library: None,
            thumbs: RefCell::default(),
        }
    }
}

impl qobject::BookModel {
    fn load(self: Pin<&mut Self>, root: &QString) {
        self.open(PathBuf::from(root.to_string()));
    }

    fn open(mut self: Pin<&mut Self>, root: PathBuf) {
        self.as_mut().rust_mut().root = root.clone();
        let location = QString::from(root.to_string_lossy().as_ref());
        if location != self.location {
            self.as_mut().rust_mut().location = location;
            self.as_mut().location_changed();
        }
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

    fn import_urls(mut self: Pin<&mut Self>, urls: &QList_QUrl) {
        let paths: Vec<PathBuf> = urls
            .iter()
            .filter_map(|url| url.to_local_file())
            .map(|path| PathBuf::from(path.to_string()))
            .collect();
        if paths.is_empty() {
            return;
        }
        if self.importing {
            self.notice(QString::from("An import is already running"));
            return;
        }
        if let Some(reason) = self.busy_reason() {
            self.notice(QString::from(reason));
            return;
        }
        self.as_mut().set_importing(true);
        self.as_mut().set_progress_value(0.0);
        let root = self.root.clone();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let progress_thread = thread.clone();
            let result = Library::open(&root).and_then(|mut library| {
                library.import(&paths, |p| {
                    let fraction = p.done as f64 / p.total.max(1) as f64;
                    let _ = progress_thread.queue(move |model| model.set_progress_value(fraction));
                })
            });
            let _ = thread.queue(move |mut model| {
                model.as_mut().set_importing(false);
                // The Import may have created the Library, so open it again.
                let root = model.root.clone();
                model.as_mut().open(root);
                match result {
                    Ok(report) => model.imported(
                        QString::from(import_report::summary(&report).as_str()),
                        QString::from(import_report::details_json(&report).as_str()),
                    ),
                    Err(e) => model.notice(QString::from(format!("Import failed: {e}").as_str())),
                }
            });
        });
    }

    fn check_device(mut self: Pin<&mut Self>) {
        if let Some(connected) = &self.device {
            if connected.mount.is_none() || mounts::still_there(connected.device.root()) {
                return;
            }
            self.as_mut().set_device(None);
        }
        if let Some(found) = find_device() {
            self.set_device(Some(found));
        }
    }

    fn set_device(mut self: Pin<&mut Self>, connected: Option<Connected>) {
        if let Some(c) = &connected
            && let Err(e) = c.device.clean_up()
        {
            eprintln!("could not clean up {}: {e}", c.device.root().display());
        }
        let name = connected
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_default();
        self.as_mut().rust_mut().device = connected;
        if name != self.device_name.to_string() {
            self.as_mut().rust_mut().device_name = QString::from(name.as_str());
            self.as_mut().device_name_changed();
        }
        self.refresh_device();
    }

    /// Reads which Books are on the Kindle, and its free space, again.
    fn refresh_device(mut self: Pin<&mut Self>) {
        let mut on_device = HashSet::new();
        let mut free = String::new();
        let mut problem = None;
        if let Some(c) = &self.device {
            match c.device.books() {
                Ok(books) => on_device.extend(books.into_keys()),
                Err(e) => problem = Some(format!("Could not read the books on {}: {e}", c.name)),
            }
            if let Ok(bytes) = c.device.free_space() {
                free = format!("{} free", lines::file_size(bytes));
            }
        }
        self.as_mut().rust_mut().on_device = on_device;
        if free != self.device_free.to_string() {
            self.as_mut().rust_mut().device_free = QString::from(free.as_str());
            self.as_mut().device_free_changed();
        }
        let last = self.shelf.len() as i32 - 1;
        self.as_mut().rows_changed(0, last, Role::OnDevice);
        self.as_mut().update_details();
        if let Some(problem) = problem {
            self.notice(QString::from(problem.as_str()));
        }
    }

    fn send_prompt(&self) -> QString {
        let prompt = send_report::prompt(&self.shelf.selection());
        QString::from(prompt.map(|p| p.to_string()).unwrap_or_default().as_str())
    }

    fn send(mut self: Pin<&mut Self>, prefer: &QString) {
        if let Some(reason) = self.busy_reason() {
            self.notice(QString::from(reason));
            return;
        }
        let Some(device) = self.device.as_ref().map(|c| c.device.clone()) else {
            return;
        };
        let books: Vec<Book> = self.shelf.selection().into_iter().cloned().collect();
        if books.is_empty() {
            return;
        }
        // The Kindle may have gone without the next check noticing yet.
        if !mounts::still_there(device.root()) {
            self.as_mut().set_device(None);
            self.notice(QString::from("Kindle disconnected"));
            return;
        }
        let prefer = if prefer.to_string() == "pdf" {
            FormatKind::Pdf
        } else {
            FormatKind::Epub
        };
        self.as_mut().set_sending(true);
        self.as_mut().set_progress_value(0.0);
        let root = self.root.clone();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let progress_thread = thread.clone();
            let result = Library::open(&root).and_then(|library| {
                device.send(&library, &books, prefer, |p| {
                    // Converting takes the first half of the bar and copying
                    // the second.
                    let half = match p.stage {
                        Stage::Converting => 0.0,
                        Stage::Copying => 0.5,
                    };
                    let fraction = half + p.done as f64 / p.total.max(1) as f64 / 2.0;
                    let _ = progress_thread.queue(move |model| model.set_progress_value(fraction));
                })
            });
            let _ = thread.queue(move |mut model| {
                model.as_mut().set_sending(false);
                model.as_mut().refresh_device();
                match result {
                    Ok(report) => model.sent(
                        QString::from(send_report::summary(&report).as_str()),
                        QString::from(send_report::details_json(&report, &books).as_str()),
                    ),
                    Err(e) => {
                        model.notice(QString::from(format!("Nothing was sent: {e}").as_str()))
                    }
                }
            });
        });
    }

    fn eject(self: Pin<&mut Self>) {
        if self.sending {
            return;
        }
        let Some(connected) = &self.device else {
            return;
        };
        let name = connected.name.clone();
        let Some(mount) = connected.mount.clone() else {
            // A folder standing in for a Kindle just goes away.
            self.set_device(None);
            return;
        };
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = mounts::eject(&mount);
            let _ = thread.queue(move |mut model| {
                let message = match result {
                    Ok(()) => {
                        model.as_mut().set_device(None);
                        format!("{name} can be unplugged")
                    }
                    Err(e) => format!("Could not eject {name}: {e}"),
                };
                model.notice(QString::from(message.as_str()));
            });
        });
    }

    fn set_sending(mut self: Pin<&mut Self>, sending: bool) {
        if sending != self.sending {
            self.as_mut().rust_mut().sending = sending;
            self.sending_changed();
        }
    }

    fn switch_library(mut self: Pin<&mut Self>, url: &QUrl) -> QString {
        if self.importing {
            return QString::from("Wait for the import to finish");
        }
        if self.editing {
            return QString::from("Wait for the Metadata to be saved");
        }
        let Some(path) = url.to_local_file().map(|p| PathBuf::from(p.to_string())) else {
            return QString::from("Choose a folder on this computer");
        };
        settings::shared().set_library(&path);
        // Ids from the old Library mean nothing in the new one.
        self.as_mut().rust_mut().shelf.clear_selection();
        self.open(path);
        QString::default()
    }

    fn edit_form(&self) -> QString {
        let selection = self.shelf.selection();
        let value = match selection.as_slice() {
            [] => return QString::default(),
            [book] => serde_json::json!({
                "mode": "single",
                "id": book.id.0,
                "form": edit_form::single(book),
                "cover": self.cover_url(book),
            }),
            books => serde_json::json!({
                "mode": "bulk",
                "ids": books.iter().map(|b| b.id.0).collect::<Vec<_>>(),
                "form": edit_form::bulk(books),
            }),
        };
        QString::from(value.to_string().as_str())
    }

    fn save_book(mut self: Pin<&mut Self>, id: i64, form: &QString) -> QString {
        if let Some(reason) = self.busy_reason() {
            return QString::from(reason);
        }
        let result = serde_json::from_str::<serde_json::Value>(&form.to_string())
            .map_err(|e| e.to_string())
            .and_then(|form| {
                let metadata = edit_form::metadata(&form)?;
                let staged = form["cover"]
                    .as_str()
                    .filter(|p| !p.is_empty())
                    .map(PathBuf::from);
                Ok((metadata, staged))
            })
            .and_then(|(metadata, staged)| {
                let mut rust = self.as_mut().rust_mut();
                let library = rust.library.as_mut().ok_or("The Library is not open")?;
                library
                    .update_metadata(BookId(id), metadata)
                    .map_err(|e| e.to_string())?;
                let Some(staged) = staged else {
                    return Ok(None);
                };
                let image = std::fs::read(&staged).map_err(|e| e.to_string())?;
                library
                    .set_cover(BookId(id), &image)
                    .map_err(|e| e.to_string())?;
                let _ = std::fs::remove_file(staged);
                let book = library.book(BookId(id)).map_err(|e| e.to_string())?;
                Ok(book.and_then(|book| library.cover_path(&book)))
            });
        // The new Cover keeps the old one's path, so forget its thumbnail.
        if let Ok(Some(cover)) = &result {
            self.thumbs.borrow_mut().done.remove(cover);
        }
        self.as_mut().reload();
        match result {
            Ok(_) => QString::default(),
            Err(e) => QString::from(e.as_str()),
        }
    }

    fn save_books(mut self: Pin<&mut Self>, edit: &QString) -> QString {
        if let Some(reason) = self.busy_reason() {
            return QString::from(reason);
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&edit.to_string()) else {
            return QString::from("The form could not be read");
        };
        let change = edit_form::bulk_edit(&value["initial"], &value["form"]);
        if let Some(problem) = edit_form::bulk_problem(&change) {
            return QString::from(problem);
        }
        let ids: Vec<BookId> = value["ids"]
            .as_array()
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| id.as_i64())
                    .map(BookId)
                    .collect()
            })
            .unwrap_or_default();
        self.as_mut().set_editing(true);
        let root = self.root.clone();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = Library::open(&root)
                .map_err(|e| e.to_string())
                .and_then(|mut library| {
                    library
                        .edit_metadata(&ids, &change)
                        .map_err(|(updated, e)| {
                            format!("{e} ({updated} of {} books were changed)", ids.len())
                        })
                });
            let _ = thread.queue(move |mut model| {
                model.as_mut().set_editing(false);
                model.as_mut().reload();
                let error = result.err().unwrap_or_default();
                model.bulk_saved(QString::from(error.as_str()));
            });
        });
        QString::default()
    }

    fn series_suggestions(&self, typed: &QString) -> QString {
        let suggestions = Suggestions::new(
            self.shelf
                .all()
                .filter_map(|b| b.metadata.series.as_deref()),
        );
        let matches = suggestions.matching(&typed.to_string());
        QString::from(serde_json::to_string(&matches).unwrap_or_default().as_str())
    }

    fn cover_search_term(&self, title: &QString, author_sort_name: &QString) -> QString {
        let sort_name = author_sort_name.to_string();
        let metadata = armarium_core::model::Metadata {
            title: title.to_string(),
            authors: (!sort_name.trim().is_empty())
                .then(|| armarium_core::model::Author {
                    name: sort_name.clone(),
                    sort_name,
                })
                .into_iter()
                .collect(),
            ..Default::default()
        };
        QString::from(armarium_core::cover_search::search_term(&metadata).as_str())
    }

    fn cover_search_url(&self, term: &QString) -> QString {
        QString::from(armarium_core::cover_search::search_url(&term.to_string()).as_str())
    }

    fn cover_candidates(&self, response: &QString, title: &QString) -> QString {
        let value =
            match covers::candidates_json(response.to_string().as_bytes(), &title.to_string()) {
                Ok(rows) => format!("{{\"candidates\": {rows}}}"),
                Err(e) => serde_json::json!({ "error": e }).to_string(),
            };
        QString::from(value.as_str())
    }

    fn stage_cover_bytes(&self, bytes: &QByteArray) -> QString {
        staged_json(covers::stage(bytes.as_slice(), &staging_dir()))
    }

    fn stage_cover_file(&self, url: &QUrl) -> QString {
        let result = url
            .to_local_file()
            .ok_or_else(|| "Only files on this computer can be used".to_owned())
            .and_then(|path| {
                std::fs::read(path.to_string())
                    .map_err(|e| format!("Could not read the image: {e}"))
            })
            .and_then(|bytes: Vec<u8>| covers::stage(&bytes, &staging_dir()));
        staged_json(result)
    }

    fn format_url(&self, ext: &QString) -> QString {
        let ext = ext.to_string();
        let value = (|| {
            let book = self.shelf.single()?;
            let library = self.library.as_ref()?;
            let format = if ext.is_empty() {
                book.format(FormatKind::Epub)
                    .or_else(|| book.format(FormatKind::Pdf))
            } else {
                FormatKind::from_extension(&ext).and_then(|kind| book.format(kind))
            }?;
            let path = library.format_path(book, format);
            Some(if path.exists() {
                serde_json::json!({ "url": file_url(&path) })
            } else {
                serde_json::json!({
                    "error": format!("“{}” is missing from the library folder", format.file_name)
                })
            })
        })();
        QString::from(value.map(|v| v.to_string()).unwrap_or_default().as_str())
    }

    fn show_in_files(&self) -> QString {
        let (Some(book), Some(library)) = (self.shelf.single(), self.library.as_ref()) else {
            return QString::default();
        };
        let dir = library.book_dir(book);
        let file = book
            .formats
            .first()
            .map(|f| library.format_path(book, f))
            .filter(|f| f.exists());
        match file {
            Some(file) if files::reveal(&file) => QString::default(),
            _ => QString::from(file_url(&dir).as_str()),
        }
    }

    fn delete_prompt(&self) -> QString {
        let prompt = prompts::delete_books(&self.shelf.selection());
        QString::from(prompt.map(|p| p.to_string()).unwrap_or_default().as_str())
    }

    fn delete_selected(mut self: Pin<&mut Self>) -> QString {
        if let Some(reason) = self.busy_reason() {
            return QString::from(reason);
        }
        let ids: Vec<BookId> = self.shelf.selection().iter().map(|b| b.id).collect();
        let result = match self.as_mut().rust_mut().library.as_mut() {
            Some(library) => library.delete_books(&ids).map_err(|e| e.to_string()),
            None => Ok(()),
        };
        self.as_mut().reload();
        trash_result(result)
    }

    fn delete_format_prompt(&self, ext: &QString) -> QString {
        let ext = ext.to_string();
        let prompt = self.shelf.single().and_then(|book| {
            let format = book.format(FormatKind::from_extension(&ext)?)?;
            Some(prompts::delete_format(book, format).to_string())
        });
        QString::from(prompt.unwrap_or_default().as_str())
    }

    fn delete_format(mut self: Pin<&mut Self>, ext: &QString) -> QString {
        if let Some(reason) = self.busy_reason() {
            return QString::from(reason);
        }
        let ext = ext.to_string();
        let target = self.shelf.single().and_then(|book| {
            let format = book.format(FormatKind::from_extension(&ext)?)?;
            Some((book.id, format.id))
        });
        let result = match (target, self.as_mut().rust_mut().library.as_mut()) {
            (Some((id, format)), Some(library)) => {
                library.delete_format(id, format).map_err(|e| e.to_string())
            }
            _ => Ok(()),
        };
        self.as_mut().reload();
        trash_result(result)
    }

    fn merge_form(&self) -> QString {
        let books = self.shelf.selection();
        if books.len() < 2 {
            return QString::default();
        }
        let owned: Vec<Book> = books.iter().map(|&b| b.clone()).collect();
        let rows: Vec<serde_json::Value> = books
            .iter()
            .map(|book| {
                serde_json::json!({
                    "id": book.id.0,
                    "title": book.metadata.title,
                    "subtitle": format!("{} · {}", lines::authors_line(book), lines::formats_line(book)),
                    "cover": self.cover_url(book),
                })
            })
            .collect();
        let keep = armarium_core::merge::default_keep(&owned);
        QString::from(
            serde_json::json!({ "books": rows, "keep": keep })
                .to_string()
                .as_str(),
        )
    }

    fn merge_body(&self, ids: &QString, keep: i64) -> QString {
        let books = self.books_by_ids(ids);
        let Some(index) = books.iter().position(|b| b.id.0 == keep) else {
            return QString::default();
        };
        let (body, destructive) = prompts::merge_body(&books, index);
        QString::from(
            serde_json::json!({ "body": body, "destructive": destructive })
                .to_string()
                .as_str(),
        )
    }

    fn merge(mut self: Pin<&mut Self>, ids: &QString, keep: i64) -> QString {
        let reply = |value: serde_json::Value| QString::from(value.to_string().as_str());
        if let Some(reason) = self.busy_reason() {
            return reply(serde_json::json!({ "error": reason }));
        }
        let others: Vec<BookId> = self
            .books_by_ids(ids)
            .iter()
            .map(|b| b.id)
            .filter(|id| id.0 != keep)
            .collect();
        let result = match self.as_mut().rust_mut().library.as_mut() {
            Some(library) => library.merge_books(BookId(keep), &others),
            None => Ok(()),
        };
        self.as_mut().reload();
        reply(match result {
            Ok(()) => {
                serde_json::json!({ "message": format!("Merged {} books", others.len() + 1) })
            }
            Err(e) => serde_json::json!({ "error": format!("Could not merge: {e}") }),
        })
    }

    /// The Books whose ids are in the JSON array `ids`, in that order.
    fn books_by_ids(&self, ids: &QString) -> Vec<Book> {
        let ids: Vec<i64> = serde_json::from_str(&ids.to_string()).unwrap_or_default();
        ids.iter()
            .filter_map(|&id| self.shelf.all().find(|b| b.id.0 == id).cloned())
            .collect()
    }

    fn series_index_valid(&self, text: &QString) -> bool {
        edit_form::series_index(&text.to_string()).is_ok()
    }

    fn author_sort_name(&self, name: &QString) -> QString {
        QString::from(text::author_sort_name(name.to_string().trim()).as_str())
    }

    /// Why the Library can't be changed right now, if it can't.
    fn busy_reason(&self) -> Option<&'static str> {
        if self.importing {
            Some("Wait for the import to finish, then save again")
        } else if self.editing {
            Some("Wait for the Metadata to be saved")
        } else if self.sending {
            Some("Wait for the books to be sent to the Kindle")
        } else {
            None
        }
    }

    /// Reads every Book from the open Library again, keeping the search,
    /// sort and selection.
    fn reload(self: Pin<&mut Self>) {
        let books = match self.library.as_ref().map(Library::books) {
            Some(Ok(books)) => books,
            Some(Err(e)) => {
                self.notice(QString::from(
                    format!("Could not read the library: {e}").as_str(),
                ));
                return;
            }
            None => Vec::new(),
        };
        self.reshelve(|shelf| shelf.set_books(books));
    }

    fn set_editing(mut self: Pin<&mut Self>, editing: bool) {
        if editing != self.editing {
            self.as_mut().rust_mut().editing = editing;
            self.editing_changed();
        }
    }

    fn set_importing(mut self: Pin<&mut Self>, importing: bool) {
        if importing != self.importing {
            self.as_mut().rust_mut().importing = importing;
            self.importing_changed();
        }
    }

    fn set_progress_value(mut self: Pin<&mut Self>, progress: f64) {
        if progress != self.progress {
            self.as_mut().rust_mut().progress = progress;
            self.progress_changed();
        }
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
            r if r == Role::OnDevice as i32 => QVariant::from(&self.on_device.contains(&book.id)),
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
                details_json(
                    book,
                    &self.cover_url(book),
                    self.on_device.contains(&book.id),
                )
            })
            .unwrap_or_default();
        if json != self.details.to_string() {
            self.as_mut().rust_mut().details = QString::from(json.as_str());
            self.as_mut().details_changed();
        }
    }

    /// The Book's full-size Cover as a URL, or "". The modification time
    /// tells a replaced Cover from the one QML cached under the same path.
    fn cover_url(&self, book: &Book) -> String {
        self.library
            .as_ref()
            .and_then(|l| l.cover_path(book))
            .and_then(|path| {
                let modified = std::fs::metadata(&path).ok()?.modified().ok()?;
                let stamp = modified
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?
                    .as_millis();
                Some(format!("{}?v={stamp}", file_url(&path)))
            })
            .unwrap_or_default()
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

fn trash_result(result: Result<(), String>) -> QString {
    match result {
        Ok(()) => QString::default(),
        Err(e) => QString::from(format!("Could not move to the Trash: {e}").as_str()),
    }
}

/// The Kindle connected right now, if any. Development builds can stand a
/// plain folder in for one with `ARMARIUM_DEVICE=<folder>`.
fn find_device() -> Option<Connected> {
    if crate::profile::DEVEL
        && let Some(folder) = std::env::var_os("ARMARIUM_DEVICE").map(PathBuf::from)
    {
        return Device::at(&folder).map(|device| Connected {
            device,
            name: "Kindle".into(),
            mount: None,
        });
    }
    mounts::removable().into_iter().find_map(|mount| {
        Some(Connected {
            device: Device::at(&mount.root)?,
            name: mount.name(),
            mount: Some(mount),
        })
    })
}

/// Where chosen Covers wait for Save.
fn staging_dir() -> PathBuf {
    Dirs::from_env().cache_dir().join("staged")
}

fn staged_json(result: Result<PathBuf, String>) -> QString {
    let value = match result {
        Ok(path) => serde_json::json!({
            "path": path.to_string_lossy(),
            "url": file_url(&path),
        }),
        Err(e) => serde_json::json!({ "error": e }),
    };
    QString::from(value.to_string().as_str())
}

pub fn file_url(path: &std::path::Path) -> String {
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
fn details_json(book: &Book, cover: &str, on_device: bool) -> String {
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
        "onDevice": on_device,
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
