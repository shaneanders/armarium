//! The Books the window shows: every Book in the Library, the ones the search
//! lets through in the chosen order, and which of them are selected. Kept
//! free of Qt so it can be tested on its own; `book_model` puts it behind
//! QML.

use std::collections::HashSet;

use armarium_core::model::{self, Book, BookId, SortKey, SortKeys};

struct Entry {
    book: Book,
    search_text: String,
    sort_keys: SortKeys,
}

pub struct Shelf {
    entries: Vec<Entry>,
    /// Indexes into `entries` of the Books shown, in order.
    shown: Vec<usize>,
    query: String,
    sort: SortKey,
    descending: bool,
    selected: HashSet<BookId>,
    /// Where a Shift-click range starts: the last Book clicked without Shift.
    anchor: Option<BookId>,
}

impl Shelf {
    pub fn new(sort: SortKey, descending: bool) -> Shelf {
        Shelf {
            entries: Vec::new(),
            shown: Vec::new(),
            query: String::new(),
            sort,
            descending,
            selected: HashSet::new(),
            anchor: None,
        }
    }

    /// Replaces every Book. The selection keeps the Books that remain.
    pub fn set_books(&mut self, books: Vec<Book>) {
        self.entries = books
            .into_iter()
            .map(|book| Entry {
                search_text: book.search_text(),
                sort_keys: book.sort_keys(),
                book,
            })
            .collect();
        let ids: HashSet<BookId> = self.entries.iter().map(|e| e.book.id).collect();
        self.selected.retain(|id| ids.contains(id));
        if self.anchor.is_some_and(|id| !ids.contains(&id)) {
            self.anchor = None;
        }
        self.refresh();
    }

    pub fn set_query(&mut self, query: &str) {
        if query != self.query {
            self.query = query.to_owned();
            self.refresh();
        }
    }

    pub fn set_sort(&mut self, sort: SortKey, descending: bool) {
        if (sort, descending) != (self.sort, self.descending) {
            self.sort = sort;
            self.descending = descending;
            self.refresh();
        }
    }

    pub fn sort(&self) -> (SortKey, bool) {
        (self.sort, self.descending)
    }

    /// Books in the Library, shown or not.
    pub fn total(&self) -> usize {
        self.entries.len()
    }

    /// Books shown.
    pub fn len(&self) -> usize {
        self.shown.len()
    }

    pub fn book(&self, row: usize) -> Option<&Book> {
        self.shown.get(row).map(|&i| &self.entries[i].book)
    }

    /// Every Book in the Library, shown or not.
    pub fn all(&self) -> impl Iterator<Item = &Book> {
        self.entries.iter().map(|e| &e.book)
    }

    pub fn row_of(&self, id: BookId) -> Option<usize> {
        self.shown
            .iter()
            .position(|&i| self.entries[i].book.id == id)
    }

    pub fn is_selected(&self, row: usize) -> bool {
        self.book(row)
            .is_some_and(|book| self.selected.contains(&book.id))
    }

    /// The selected Books that are shown, in the order shown. A search hides
    /// Books without deselecting them, but actions only reach what the user
    /// can see.
    pub fn selection(&self) -> Vec<&Book> {
        self.shown
            .iter()
            .map(|&i| &self.entries[i].book)
            .filter(|book| self.selected.contains(&book.id))
            .collect()
    }

    /// The one selected Book, if exactly one is.
    pub fn single(&self) -> Option<&Book> {
        match self.selection().as_slice() {
            [book] => Some(book),
            _ => None,
        }
    }

    /// A click on `row`: alone it selects just that Book, with `toggle`
    /// (Ctrl, or Cmd on macOS) it adds or removes it, and with `extend`
    /// (Shift) it selects the range from the last plain click.
    pub fn click(&mut self, row: usize, toggle: bool, extend: bool) {
        let Some(id) = self.book(row).map(|b| b.id) else {
            return;
        };
        let anchor_row = self.anchor.and_then(|a| self.row_of(a));
        match (extend, anchor_row) {
            (true, Some(from)) => {
                if !toggle {
                    self.selected.clear();
                }
                let (lo, hi) = if from <= row {
                    (from, row)
                } else {
                    (row, from)
                };
                for r in lo..=hi {
                    let id = self.entries[self.shown[r]].book.id;
                    self.selected.insert(id);
                }
            }
            _ if toggle => {
                if !self.selected.remove(&id) {
                    self.selected.insert(id);
                }
                self.anchor = Some(id);
            }
            _ => {
                self.selected.clear();
                self.selected.insert(id);
                self.anchor = Some(id);
            }
        }
    }

    pub fn select_all(&mut self) {
        for &i in &self.shown {
            self.selected.insert(self.entries[i].book.id);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }

    fn refresh(&mut self) {
        let mut shown: Vec<usize> = (0..self.entries.len())
            .filter(|&i| model::search_matches(&self.entries[i].search_text, &self.query))
            .collect();
        let (entries, sort, descending) = (&self.entries, self.sort, self.descending);
        shown.sort_by(|&a, &b| {
            let order = entries[a].sort_keys.compare(&entries[b].sort_keys, sort);
            if descending { order.reverse() } else { order }
        });
        self.shown = shown;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use armarium_core::model::{Author, Metadata};

    fn book(id: i64, title: &str, author: &str, added: i64) -> Book {
        Book {
            id: BookId(id),
            metadata: Metadata {
                title: title.into(),
                authors: vec![Author::new(author)],
                ..Metadata::default()
            },
            date_added: added,
            path: format!("{id}"),
            cover: None,
            formats: Vec::new(),
        }
    }

    fn shelf() -> Shelf {
        let mut shelf = Shelf::new(SortKey::Title, false);
        shelf.set_books(vec![
            book(1, "Dune", "Frank Herbert", 30),
            book(2, "Wuthering Heights", "Emily Brontë", 10),
            book(3, "The Left Hand of Darkness", "Ursula K. Le Guin", 20),
            book(4, "Children of Dune", "Frank Herbert", 40),
        ]);
        shelf
    }

    fn titles(shelf: &Shelf) -> Vec<&str> {
        (0..shelf.len())
            .map(|r| shelf.book(r).unwrap().metadata.title.as_str())
            .collect()
    }

    fn selected(shelf: &Shelf) -> Vec<i64> {
        let mut ids: Vec<i64> = shelf.selection().iter().map(|b| b.id.0).collect();
        ids.sort();
        ids
    }

    #[test]
    fn sorts_ascending_and_descending() {
        let mut shelf = shelf();
        assert_eq!(
            titles(&shelf),
            [
                "Children of Dune",
                "Dune",
                "The Left Hand of Darkness",
                "Wuthering Heights"
            ]
        );
        shelf.set_sort(SortKey::DateAdded, false);
        assert_eq!(
            titles(&shelf),
            [
                "Wuthering Heights",
                "The Left Hand of Darkness",
                "Dune",
                "Children of Dune"
            ]
        );
        shelf.set_sort(SortKey::DateAdded, true);
        assert_eq!(
            titles(&shelf),
            [
                "Children of Dune",
                "Dune",
                "The Left Hand of Darkness",
                "Wuthering Heights"
            ]
        );
        assert_eq!(shelf.sort(), (SortKey::DateAdded, true));
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let mut shelf = shelf();
        shelf.set_query("bronte");
        assert_eq!(titles(&shelf), ["Wuthering Heights"]);
        shelf.set_query("DUNE herbert");
        assert_eq!(titles(&shelf), ["Children of Dune", "Dune"]);
        shelf.set_query("");
        assert_eq!(shelf.len(), 4);
        assert_eq!(shelf.total(), 4);
    }

    #[test]
    fn a_plain_click_selects_one_book() {
        let mut shelf = shelf();
        shelf.click(0, false, false);
        shelf.click(2, false, false);
        assert_eq!(selected(&shelf), [3]);
        assert_eq!(shelf.single().map(|b| b.id), Some(BookId(3)));
    }

    #[test]
    fn ctrl_click_toggles_and_shift_click_selects_a_range() {
        let mut shelf = shelf();
        shelf.click(0, false, false);
        shelf.click(2, true, false);
        assert_eq!(selected(&shelf), [3, 4]);
        shelf.click(0, true, false);
        assert_eq!(selected(&shelf), [3]);
        // The anchor is now row 0 (the last toggle).
        shelf.click(3, false, true);
        assert_eq!(selected(&shelf), [1, 2, 3, 4]);
        shelf.click(1, false, false);
        shelf.click(2, false, true);
        assert_eq!(selected(&shelf), [1, 3]);
        assert_eq!(shelf.single(), None);
    }

    #[test]
    fn a_search_hides_selected_books_from_actions_but_keeps_them_selected() {
        let mut shelf = shelf();
        shelf.select_all();
        shelf.set_query("dune");
        assert_eq!(selected(&shelf), [1, 4]);
        shelf.set_query("");
        assert_eq!(selected(&shelf), [1, 2, 3, 4]);
        assert!(shelf.is_selected(0));
    }

    #[test]
    fn reloading_keeps_the_selection_of_books_that_remain() {
        let mut shelf = shelf();
        shelf.click(0, false, false);
        shelf.click(1, true, false);
        shelf.set_books(vec![book(1, "Dune", "Frank Herbert", 30)]);
        assert_eq!(selected(&shelf), [1]);
        shelf.clear_selection();
        assert!(shelf.selection().is_empty());
    }
}
