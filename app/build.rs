//! Generates the C++ side of the Rust QObjects with cxx-qt and compiles the
//! QML into the binary as the `Armarium` module.

use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("Armarium").qml_files([
        QmlFile::from("qml/Main.qml"),
        QmlFile::from("qml/BookGrid.qml"),
        QmlFile::from("qml/BookList.qml"),
        QmlFile::from("qml/ConfirmDialog.qml"),
        QmlFile::from("qml/CoverImage.qml"),
        QmlFile::from("qml/CoverPicker.qml"),
        QmlFile::from("qml/DetailsPane.qml"),
        QmlFile::from("qml/AboutDialog.qml"),
        QmlFile::from("qml/AuthorsEditor.qml"),
        QmlFile::from("qml/BulkMetadataDialog.qml"),
        QmlFile::from("qml/ImportDetails.qml"),
        QmlFile::from("qml/MergeDialog.qml"),
        QmlFile::from("qml/MetadataDialog.qml"),
        QmlFile::from("qml/PreferencesDialog.qml"),
        QmlFile::from("qml/SuggestField.qml"),
        QmlFile::from("qml/Toast.qml"),
        QmlFile::from("qml/Style.qml").singleton(true),
    ]))
    .qt_module("Gui")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/book_model.rs", "src/session.rs", "src/theme.rs"])
    .build();
}
