//! The outputs of a part: an HTML file to paste on a website and a PDF to read on the phone, written
//! to a folder the author chose, never inside her prose. The folder is kept in the space's
//! settings, one per work; the files go through the store.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};
use ts_rs::TS;
use vivarium_core::{Document, GoesOut, OutputBlock, Pictures, html_output_with, pdf_output_with};

use crate::error::EngineError;
use crate::store::{self, Directory, Store};

mod gif;
pub(crate) mod pictures;

/// One of the two files a part is saved as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OutputFormat {
    /// The file to paste where the work is published.
    Html,
    /// The file to read on a phone.
    Pdf,
}

impl OutputFormat {
    const ALL: [Self; 2] = [Self::Html, Self::Pdf];

    fn extension(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Pdf => "pdf",
        }
    }

    fn bytes(self, blocks: &[OutputBlock], pictures: &Pictures) -> Vec<u8> {
        match self {
            Self::Html => html_output_with(blocks, pictures).into_bytes(),
            Self::Pdf => pdf_output_with(blocks, pictures),
        }
    }
}

/// What writing the outputs of a part returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutputsReceipt {
    /// The folder they were written to; none when the author has not chosen one yet and nothing
    /// was written.
    pub folder: Option<String>,
    /// The names of the files written, the HTML first.
    pub files: Vec<String>,
    /// The ones that could not be written: the other stays saved.
    pub failed: Vec<OutputFormat>,
    /// Whether the decision log holds the entry for them.
    pub recorded: bool,
    /// The pictures the text shows that the files could not take.
    pub pictures_left: u32,
}

const KEY: &str = "outputs";

/// The folder the author chose for a work's outputs, when she chose one and it is still there.
pub(crate) fn folder_of(root: &Path, work_id: &str) -> Result<Option<PathBuf>, EngineError> {
    let (_lock, file) = store::review::space_settings(root)?;
    let data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    Ok(data
        .get(KEY)
        .and_then(|chosen| chosen.get(work_id))
        .and_then(Value::as_str)
        .map(PathBuf::from))
}

/// Whether `folder` is a place the outputs may go: a folder that exists and is not inside the work,
/// where the prose lives.
pub(crate) fn check_folder(folder: &Path, work: &Path) -> Result<PathBuf, EngineError> {
    if !folder.is_absolute() {
        return Err(EngineError::Invalid(
            "the outputs folder is not an absolute path".to_owned(),
        ));
    }
    let folder = folder
        .canonicalize()
        .map_err(|_| EngineError::Invalid("the outputs folder is not there".to_owned()))?;
    if !folder.is_dir() {
        return Err(EngineError::Invalid(
            "the outputs folder is not a folder".to_owned(),
        ));
    }
    let work = work.canonicalize()?;
    if folder.starts_with(&work) {
        return Err(EngineError::Invalid(
            "the outputs never go inside the prose".to_owned(),
        ));
    }
    Ok(folder)
}

/// Keeps the folder the author chose for a work's outputs.
pub(crate) fn choose(
    root: &Path,
    store: &mut Store,
    work_id: &str,
    folder: &Path,
) -> Result<(), EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut chosen = match data.remove(KEY) {
        Some(Value::Object(chosen)) => chosen,
        _ => Map::new(),
    };
    let value = Value::String(folder.to_string_lossy().into_owned());
    if chosen.get(work_id) != Some(&value) {
        chosen.insert(work_id.to_owned(), value);
    }
    data.insert(KEY.to_owned(), Value::Object(chosen));
    file.save(store, &data)?;
    Ok(())
}

/// The name an output of a part carries, from where the part lives: `ep3-ch-05-part-2`.
pub(crate) fn stem(branch_id: &str) -> Result<String, EngineError> {
    if !crate::tree::valid_id(branch_id) || branch_id.split('/').any(|part| part == "..") {
        return Err(EngineError::Invalid("not a branch of the work".to_owned()));
    }
    let id = branch_id.strip_prefix("branches/").unwrap_or(branch_id);
    Ok(id.strip_suffix(".md").unwrap_or(id).replace('/', "-"))
}

/// What became of the two files of a part.
pub(crate) struct Written {
    pub(crate) files: Vec<String>,
    /// The ones that could not be written.
    pub(crate) failed: Vec<OutputFormat>,
    pub(crate) pictures_left: u32,
}

/// Writes the HTML and the PDF of the saved text `source` into `folder`, each on its own, replacing the ones an earlier run left
/// there. Returns the names written and the files that could not be: one that fails never takes the other with it.
pub(crate) fn write(
    store: &Store,
    work: &Path,
    folder: &Path,
    branch_id: &str,
    source: String,
    release: GoesOut,
) -> Result<Written, EngineError> {
    let mut blocks = Document::parse(source).output_blocks_of(release);
    // Where a quote came from is the author's record: it does not go out with the part.
    vivarium_core::take_sources(&mut blocks);
    pictures::place(branch_id, &mut blocks);
    let held = pictures::load(&Directory::open(work)?, blocks.iter(), &|| false);
    let stem = stem(branch_id)?;
    let mut names = Vec::new();
    let mut failed = Vec::new();
    for format in OutputFormat::ALL {
        let name = format!("{stem}.{}", format.extension());
        match write_one(store, &folder.join(&name), &format.bytes(&blocks, &held)) {
            Ok(()) => names.push(name),
            Err(_) => failed.push(format),
        }
    }
    Ok(Written {
        files: names,
        failed,
        pictures_left: pictures::left_out(blocks.iter(), &held),
    })
}

/// Writes one output, never over a file Vivarium did not make.
fn write_one(store: &Store, path: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    match std::fs::read(path) {
        Ok(held) if !left_by_vivarium(&held) => Err(EngineError::Invalid(
            "a file that is not an output of Vivarium is left as it is".to_owned(),
        )),
        _ => store
            .write_output(path, bytes)
            .map_err(crate::engine::refused),
    }
}

/// The file of a part's outputs to show in the Finder: the HTML when it is there, or the PDF, or else the folder.
pub(crate) fn shown(folder: &Path, branch_id: &str) -> Result<PathBuf, EngineError> {
    let stem = stem(branch_id)?;
    Ok(OutputFormat::ALL
        .map(|format| folder.join(format!("{stem}.{}", format.extension())))
        .into_iter()
        .find(|path| path.is_file())
        .unwrap_or_else(|| folder.to_path_buf()))
}

/// Whether a file is an output an earlier run left: only those are replaced, never a file the author keeps by that name.
pub(crate) fn left_by_vivarium(held: &[u8]) -> bool {
    const HTML: &[u8] =
        b"<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n";
    const PDF: &[u8] = b"%PDF-1.4\n1 0 obj";
    held.starts_with(HTML) || held.starts_with(PDF)
}
