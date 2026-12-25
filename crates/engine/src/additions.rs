//! «Añadir a una raíz»: keeps words of a text in a root, without touching the text.
//!
//! What is added is written into the root (and only the lines it adds), with a footnote that names
//! where it comes from. Whether it is a draft is read from the part it comes from: the word in the
//! footnote is for who reads the file, and publishing the part takes it out.

mod compose;
mod firm;
mod log;
mod types;

pub(crate) use compose::{Composed, Kept, NewRoot, OWN_KEY, Source, compose, held, new_root};
pub(crate) use firm::{draft_facts, firm};
pub(crate) use log::{Entry, Log, keep_undo, take_back};
pub(crate) use types::declarations;
pub use types::{
    AdditionAs, AdditionField, AdditionOptions, AdditionOutcome, AdditionRequest, AdditionRoot,
    AdditionSaved, AdditionSource, AdditionTarget, NewRootRequest, PartAddition, Resolution,
    RootFact,
};

use std::path::Path;

use vivarium_core::okf_path;

/// The link to `target` as a file of the folder of `from` writes it; both are paths of the work.
pub(crate) fn href(from: &str, target: &str) -> String {
    let folder = Path::new(from).parent().unwrap_or(Path::new(""));
    okf_path(&crate::roots::relative(folder, target))
}
