//! The author's own writes in the layer: the three documents she edits as plain text and the memories
//! she opens or deletes. They are hers, so they go through the store like any other write to her
//! folder; nothing a model says reaches them without her.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::store::outcomes::FOLDER;
use crate::store::{self, Directory, Store};
use crate::team::memory::assemble::{APP_IDENTITY, Origin};
use crate::team::memory::entries::{self, AgentLayer, MemoryError};
use crate::team::memory::layers::{Layers, Unreadable, read_text};

/// The most one of these documents may hold, in bytes.
const DOCUMENT_LIMIT: usize = 256 * 1024;

/// A document the author edits.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AgentDocument {
    /// Who the editorial team is, for every work of the space. Hers replaces the app's.
    Identity,
    /// How she works with the team, for every work of the space.
    Author,
    /// What the team should know in this work. It adds to the rest and replaces nothing.
    Work,
}

impl AgentDocument {
    fn layer(self) -> AgentLayer {
        match self {
            Self::Identity | Self::Author => AgentLayer::Space,
            Self::Work => AgentLayer::Work,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Identity => "identity.md",
            Self::Author => "author.md",
            Self::Work => "work.md",
        }
    }
}

/// A document as the author edits it: the text that counts now, where it comes from, and the hash of
/// her own file (none while she has not written it), which her next save is checked against.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentDocumentView {
    pub document: AgentDocument,
    pub origin: Origin,
    pub text: String,
    pub hash: Option<String>,
}

fn unreadable(_: Unreadable) -> EngineError {
    EngineError::Io("the file cannot be read as plain text".to_owned())
}

/// The document as it stands. Her identity starts as the app's, so she can begin from it.
pub(crate) fn read_document(
    layers: &Layers,
    document: AgentDocument,
) -> Result<AgentDocumentView, EngineError> {
    let held = layers
        .text(document.layer(), document.name())
        .map_err(unreadable)?;
    let hash = held.as_deref().map(|text| store::hash(text.as_bytes()));
    let own = held.filter(|text| !text.trim().is_empty());
    let (origin, text) = match (own, document) {
        (Some(text), _) => (layer_origin(document.layer()), text),
        (None, AgentDocument::Identity) => (Origin::App, APP_IDENTITY.to_owned()),
        (None, _) => (layer_origin(document.layer()), String::new()),
    };
    Ok(AgentDocumentView {
        document,
        origin,
        text,
        hash,
    })
}

fn layer_origin(layer: AgentLayer) -> Origin {
    match layer {
        AgentLayer::Space => Origin::Space,
        AgentLayer::Work => Origin::Work,
    }
}

/// Keeps the author's text of a document. `base` is the hash her file had when she opened it: if the
/// file is different now, nothing is written. A text with nothing in it takes her file away, and the
/// layer below speaks again.
pub(crate) fn save_document(
    store: &mut Store,
    layers: &Layers,
    document: AgentDocument,
    text: &str,
    base: Option<&str>,
) -> Result<(), EngineError> {
    if text.contains('\0') || text.len() > DOCUMENT_LIMIT {
        return Err(EngineError::Invalid(
            "the text is too long or is not plain text".to_owned(),
        ));
    }
    let directory = open_layer(layers, document.layer())?;
    let relative = Path::new(FOLDER).join(document.name());
    let held = match directory.read(&relative) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    if held.as_deref().map(store::hash).as_deref() != base {
        return Err(EngineError::ExternalEditConflict);
    }
    write_text(store, (directory, &relative), held, text)
}

/// Puts her text where her file is: a new file, the same file with other bytes, or no file at all.
fn write_text(
    store: &mut Store,
    (directory, relative): (&Directory, &Path),
    held: Option<Vec<u8>>,
    text: &str,
) -> Result<(), EngineError> {
    let Some(bytes) = held else {
        if text.trim().is_empty() {
            return Ok(());
        }
        return store
            .create_inside(directory, relative, text.as_bytes(), true)
            .map_err(created);
    };
    if text.trim().is_empty() {
        store.remove(&directory.path().join(relative), &store::hash(&bytes))?;
    } else if bytes != text.as_bytes() {
        store.write_inside(directory, relative, text.as_bytes(), &store::hash(&bytes))?;
    }
    Ok(())
}

/// The folder of a layer, which the work's is not while no work is open.
fn open_layer(layers: &Layers, layer: AgentLayer) -> Result<&Directory, EngineError> {
    layers
        .directory(layer)
        .ok_or_else(|| EngineError::Invalid("no work is open".to_owned()))
}

fn created(error: io::Error) -> EngineError {
    if error.kind() == io::ErrorKind::AlreadyExists {
        EngineError::ExternalEditConflict
    } else {
        error.into()
    }
}

impl From<MemoryError> for EngineError {
    fn from(error: MemoryError) -> Self {
        match error {
            MemoryError::BadName => EngineError::Invalid(error.to_string()),
            MemoryError::Missing => EngineError::NotFound("the memory".to_owned()),
        }
    }
}

/// Deletes a memory, which only the author does, and the line of the layer's index that named it. The
/// versions of her folder keep what was there.
pub(crate) fn delete_memory(
    store: &mut Store,
    layers: &Layers,
    layer: AgentLayer,
    slug: &str,
) -> Result<(), EngineError> {
    let view = entries::read_memory(layers, layer, slug)?;
    let directory = open_layer(layers, layer)?;
    store.remove(&directory.path().join(entries::path_of(slug)), &view.hash)?;
    let index = Path::new(FOLDER).join("memory.md");
    let held = read_text(directory, &index).map_err(unreadable)?;
    if let Some(held) = held
        && let Some(next) = entries::index_without(&held, slug)
    {
        store.write_inside(
            directory,
            &index,
            next.as_bytes(),
            &store::hash(held.as_bytes()),
        )?;
    }
    Ok(())
}
