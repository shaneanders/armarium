//! Generates the C++ side of the Rust QObjects with cxx-qt and compiles the
//! QML into the binary as the `Armarium` module.

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("Armarium").qml_files(["qml/Main.qml"]))
        .qt_module("Gui")
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .files(["src/session.rs", "src/theme.rs"])
        .build();
}
