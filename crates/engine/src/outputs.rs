//! The outputs of a part: an HTML file to paste in Wattpad and a PDF to read on the phone, written
//! to a folder the author chose, never inside her prose. The folder is kept in the space's
//! settings, one per work; the files go through the store.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};
use ts_rs::TS;
use vivarium_core::{
    CoverImage, Document, html_output_with_cover, mime_type, part_cover, pdf_output_with_cover,
};

use crate::error::EngineError;
use crate::store::{self, Store};

/// What writing the outputs of a part returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutputsReceipt {
    /// The folder they were written to; none when the author has not chosen one yet and nothing
    /// was written.
    pub folder: Option<String>,
    /// The names of the files written, the HTML first.
    pub files: Vec<String>,
    /// Whether the decision log holds the entry for them.
    pub recorded: bool,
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

/// Writes the HTML and the PDF of the saved text `source` into `folder`, replacing the ones a
/// earlier run left there. Returns the names written.
pub(crate) fn write(
    store: &Store,
    folder: &Path,
    branch_id: &str,
    source: String,
    cover: Option<&CoverImage>,
) -> Result<Vec<String>, EngineError> {
    let blocks = Document::parse(source).output_blocks();
    let stem = stem(branch_id)?;
    let files = [
        (
            format!("{stem}.html"),
            html_output_with_cover(&blocks, cover).into_bytes(),
        ),
        (format!("{stem}.pdf"), pdf_output_with_cover(&blocks, cover)),
    ];
    let mut names = Vec::new();
    for (name, bytes) in files {
        let path = folder.join(&name);
        if let Ok(held) = std::fs::read(&path)
            && !left_by_vivarium(&held)
        {
            return Err(EngineError::Invalid(format!(
                "{name} is already in that folder and is not an output of Vivarium: it is left as it is"
            )));
        }
        store
            .write_output(&folder.join(&name), &bytes)
            .map_err(crate::engine::refused)?;
        names.push(name);
    }
    Ok(names)
}

/// Whether a file is an output an earlier run left: only those are replaced, never a file the author keeps by that name.
fn left_by_vivarium(held: &[u8]) -> bool {
    const HTML: &[u8] =
        b"<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n";
    const PDF: &[u8] = b"%PDF-1.4\n1 0 obj";
    held.starts_with(HTML) || held.starts_with(PDF)
}

/// The header image of a part as its outputs hold it: the picture beside the part that its front matter names, read through the work's
/// own directory (never a path the interface wrote), when it is a picture and no larger than a media file may be.
pub(crate) fn cover_of(
    work: &crate::store::Directory,
    branch_id: &str,
    source: &str,
) -> Option<CoverImage> {
    let cover = part_cover(source)?;
    if vivarium_core::media_kind(&cover.path) != Some(vivarium_core::MediaKind::Image) {
        return None;
    }
    let relative = Path::new(branch_id).parent()?.join(&cover.path);
    let bytes = work.read(&relative).ok()?;
    (bytes.len() <= vivarium_core::MAX_MEDIA_BYTES).then(|| CoverImage {
        bytes,
        mime: mime_type(&cover.path),
        alt: cover.alt,
    })
}
