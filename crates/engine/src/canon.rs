//! Canon: the documents a work is built upon, kept in the work's `canon/` folder as Markdown with a
//! stable anchor on every line (`vivarium_core::canon`), searched by who said what to whom and where.
//!
//! The documents are the author's files and the only truth. What the AI proposes of who speaks stays
//! in `.vivarium/canon/` until the author confirms it, and then it is written into the line itself,
//! through the store. The `canon/` folder, documents and originals alike, goes into the versions
//! Vivarium makes like the rest of the work, so a document changed by mistake can be restored; what
//! the AI proposed is kept out of them.

mod proposals;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::{Config, TS};
use vivarium_core::{
    Canon, CanonFormat, CanonLine, CanonQuery, CanonScene, canon_lines_of, fold_name, import_canon,
    parse_canon, search_canon, set_canon_attribution, slug,
};

use crate::error::EngineError;
use crate::store::{self, Directory, Store};

pub(crate) use proposals::{Proposal, proposals_of, propose};

/// The most hits a search answers with.
pub(crate) const MOST_HITS: usize = 200;

/// A canon document, as the navigator lists it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonDocument {
    /// Its file name inside `canon/`.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Where it came from, relative to the work.
    pub source: Option<String>,
    /// How many lines it holds.
    pub lines: u32,
    /// How many of them say who speaks.
    pub attributed: u32,
    /// How many scenes and episodes it has.
    pub scenes: u32,
    /// How many attributions the AI proposed that the author has not decided.
    pub proposed: u32,
}

/// A scene or an episode of a canon document.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonSceneView {
    /// Its anchor.
    pub id: String,
    /// Its title.
    pub title: String,
    /// 2 for an episode, 3 for a scene.
    pub level: u32,
    /// The position of its episode, for a scene.
    pub episode: Option<u32>,
}

/// What the AI proposes of one line, for the author to decide.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonProposal {
    /// Who speaks.
    pub speaker: Option<String>,
    /// To whom.
    pub addressee: Option<String>,
    /// Why, in the words of the AI.
    pub reason: String,
}

/// One line of a canon document.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonLineView {
    /// Its anchor.
    pub id: String,
    /// The position of the scene it is in.
    pub scene: Option<u32>,
    /// Who speaks.
    pub speaker: Option<String>,
    /// To whom.
    pub addressee: Option<String>,
    /// What is said.
    pub text: String,
    /// What the AI proposes, when the author has not decided.
    pub proposal: Option<CanonProposal>,
}

/// A canon document with its scenes and lines.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonDocumentView {
    /// The document.
    pub document: CanonDocument,
    /// Its scenes and episodes, in order.
    pub scenes: Vec<CanonSceneView>,
    /// Its lines, in order.
    pub lines: Vec<CanonLineView>,
}

/// What a search asks for.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonSearchQuery {
    /// Who speaks, by name or alias.
    pub speaker: String,
    /// To whom.
    pub addressee: String,
    /// Words the line holds.
    pub words: String,
    /// A scene or an episode, by title or anchor.
    pub scene: String,
    /// One document, or all of them.
    pub document: Option<String>,
}

/// One line that answers a search, with where it is.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonHit {
    /// The document's file name.
    pub document: String,
    /// The document's title.
    pub document_title: String,
    /// The line.
    pub line: CanonLineView,
    /// The title of the episode it is in.
    pub episode: Option<String>,
    /// The title of the scene it is in.
    pub scene: Option<String>,
}

/// The answer to a search.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonSearch {
    /// The lines, capped, in the order of the documents.
    pub hits: Vec<CanonHit>,
    /// How many lines answered.
    pub total: u32,
}

/// A transcript made canon.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CanonImport {
    /// The new document.
    pub document: CanonDocument,
    /// Where the original was kept, relative to the work.
    pub original: String,
}

/// The declarations of the canon payloads, for the UI's bindings.
pub(crate) fn declarations(cfg: &Config) -> Vec<String> {
    vec![
        CanonDocument::decl(cfg),
        CanonSceneView::decl(cfg),
        CanonProposal::decl(cfg),
        CanonLineView::decl(cfg),
        CanonDocumentView::decl(cfg),
        CanonSearchQuery::decl(cfg),
        CanonHit::decl(cfg),
        CanonSearch::decl(cfg),
        CanonImport::decl(cfg),
    ]
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn folder() -> &'static Path {
    Path::new(vivarium_core::CANON_FOLDER)
}

/// The document's path inside the work, when `id` is the name of a document and nothing else.
fn relative(id: &str) -> Result<PathBuf, EngineError> {
    let plain = !id.is_empty()
        && !id.starts_with('.')
        && Path::new(id).extension().is_some_and(|ext| ext == "md")
        && Path::new(id).file_name().is_some_and(|name| name == id);
    if plain {
        Ok(folder().join(id))
    } else {
        Err(EngineError::NotFound(id.to_owned()))
    }
}

/// The documents of the canon folder, by name.
pub(crate) fn documents(work: &Directory) -> Vec<CanonDocument> {
    let mut names: Vec<String> = work
        .entries(folder())
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, is_directory)| !is_directory)
        .filter_map(|(name, _)| name.into_string().ok())
        .filter(|name| relative(name).is_ok())
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|id| document(work, &id).ok().map(|(document, _)| document))
        .collect()
}

/// A document's text, as saved.
fn text_of(work: &Directory, id: &str) -> Result<String, EngineError> {
    let bytes = work.read(&relative(id)?)?;
    String::from_utf8(bytes).map_err(|_| EngineError::Invalid(format!("{id} is not text")))
}

fn document(work: &Directory, id: &str) -> Result<(CanonDocument, Canon), EngineError> {
    let canon = parse_canon(&text_of(work, id)?);
    let pending = proposals_of(work, id);
    let document = CanonDocument {
        id: id.to_owned(),
        title: if canon.title.is_empty() {
            id.to_owned()
        } else {
            canon.title.clone()
        },
        source: canon.source.clone(),
        lines: count(canon.lines.len()),
        attributed: count(
            canon
                .lines
                .iter()
                .filter(|line| line.speaker.is_some())
                .count(),
        ),
        scenes: count(canon.scenes.len()),
        proposed: count(
            pending
                .iter()
                .filter(|found| canon.lines.iter().any(|line| line.id == found.line))
                .count(),
        ),
    };
    Ok((document, canon))
}

fn line_view(line: &CanonLine, proposed: Option<&Proposal>) -> CanonLineView {
    CanonLineView {
        id: line.id.clone(),
        scene: line.scene.map(count),
        speaker: line.speaker.clone(),
        addressee: line.addressee.clone(),
        text: line.text.clone(),
        proposal: proposed.map(|found| CanonProposal {
            speaker: found.speaker.clone(),
            addressee: found.addressee.clone(),
            reason: found.reason.clone(),
        }),
    }
}

fn scene_view(scene: &CanonScene) -> CanonSceneView {
    CanonSceneView {
        id: scene.id.clone(),
        title: scene.title.clone(),
        level: u32::from(scene.level),
        episode: scene.episode.map(count),
    }
}

/// One document, with the AI's proposals beside the lines they are about.
pub(crate) fn view(work: &Directory, id: &str) -> Result<CanonDocumentView, EngineError> {
    let (document, canon) = document(work, id)?;
    let pending = proposals_of(work, id);
    let lines = canon
        .lines
        .iter()
        .map(|line| line_view(line, pending.iter().find(|found| found.line == line.id)))
        .collect();
    Ok(CanonDocumentView {
        document,
        scenes: canon.scenes.iter().map(scene_view).collect(),
        lines,
    })
}

fn names(text: &str) -> Vec<String> {
    if fold_name(text).trim().is_empty() {
        Vec::new()
    } else {
        vec![text.to_owned()]
    }
}

fn hit(id: &str, canon: &Canon, title: &str, line: &CanonLine) -> CanonHit {
    let (episode, scene) = canon.place(line);
    CanonHit {
        document: id.to_owned(),
        document_title: title.to_owned(),
        line: line_view(line, None),
        episode: episode.map(|found| found.title.clone()),
        scene: scene.map(|found| found.title.clone()),
    }
}

/// The lines, across the documents, that answer a query.
pub(crate) fn search(
    work: &Directory,
    query: &CanonSearchQuery,
    limit: usize,
) -> Result<CanonSearch, EngineError> {
    let asked = CanonQuery {
        speaker: names(&query.speaker),
        addressee: names(&query.addressee),
        words: query.words.clone(),
        scene: query.scene.clone(),
    };
    let mut hits = Vec::new();
    let mut total = 0;
    for found in documents(work) {
        if query
            .document
            .as_deref()
            .is_some_and(|only| only != found.id)
        {
            continue;
        }
        let canon = parse_canon(&text_of(work, &found.id)?);
        let lines = search_canon(&canon, &asked);
        total += lines.len();
        let room = limit.saturating_sub(hits.len());
        hits.extend(
            lines
                .into_iter()
                .take(room)
                .map(|line| hit(&found.id, &canon, &found.title, line)),
        );
    }
    Ok(CanonSearch {
        hits,
        total: count(total),
    })
}

/// The lines in which one of `names` speaks or is spoken to, across the documents.
pub(crate) fn lines_for(work: &Directory, names: &[String]) -> Result<CanonSearch, EngineError> {
    let mut hits = Vec::new();
    let mut total = 0;
    for found in documents(work) {
        let canon = parse_canon(&text_of(work, &found.id)?);
        let lines = canon_lines_of(&canon, names);
        total += lines.len();
        let room = MOST_HITS.saturating_sub(hits.len());
        hits.extend(
            lines
                .into_iter()
                .take(room)
                .map(|line| hit(&found.id, &canon, &found.title, line)),
        );
    }
    Ok(CanonSearch {
        hits,
        total: count(total),
    })
}

/// What the AI proposed, written through the store and kept out of the versions Vivarium makes: it is
/// not the author's until she confirms it, and then it is written into the document itself.
fn keep_local(
    store: &mut Store,
    work: &Directory,
    relative: &Path,
    written: Result<(), impl Into<EngineError>>,
) -> Result<(), EngineError> {
    written.map_err(Into::into)?;
    store.versioned_paths(work.path(), &[relative]);
    Ok(())
}

/// A name nothing in `canon/` holds yet, made of `stem` and `extension`.
fn free_name(work: &Directory, folder: &Path, stem: &str, extension: &str) -> String {
    let taken: Vec<String> = work
        .entries(folder)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(name, _)| name.into_string().ok())
        .collect();
    let first = format!("{stem}.{extension}");
    if !taken.contains(&first) {
        return first;
    }
    (2..)
        .map(|number| format!("{stem}-{number}.{extension}"))
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or(first)
}

/// Makes a canon document of a transcript the author chose, and keeps the original as it came.
pub(crate) fn import(
    store: &mut Store,
    work: &Directory,
    name: &str,
    bytes: &[u8],
) -> Result<CanonImport, EngineError> {
    let format = CanonFormat::of(name)
        .ok_or_else(|| EngineError::Invalid("a transcript is an HTML page or a text".to_owned()))?;
    let text = std::str::from_utf8(bytes)
        .map_err(|_| EngineError::Invalid("the transcript is not UTF-8 text".to_owned()))?;
    let stem = Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("canon");
    let stem = match slug(stem) {
        found if found.is_empty() => "canon".to_owned(),
        found => found,
    };
    let original_name = free_name(
        work,
        &folder().join("originals"),
        &stem,
        Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("txt"),
    );
    let original = folder().join("originals").join(&original_name);
    let source = original.to_string_lossy().into_owned();
    let made = import_canon(text, format, stem.replace('-', " ").trim(), Some(&source));
    let id = free_name(work, folder(), &stem, "md");
    let path = folder().join(&id);
    store.create_inside(work, &original, bytes, true)?;
    store.create_inside(work, &path, made.markdown.as_bytes(), true)?;
    let (document, _) = document(work, &id)?;
    Ok(CanonImport {
        document,
        original: source,
    })
}

/// Writes who speaks and to whom on one line: the author's decision.
pub(crate) fn confirm(
    store: &mut Store,
    work: &Directory,
    id: &str,
    line: &str,
    speaker: Option<&str>,
    addressee: Option<&str>,
) -> Result<CanonDocumentView, EngineError> {
    let path = relative(id)?;
    let current = work.read(&path)?;
    let text = String::from_utf8(current.clone())
        .map_err(|_| EngineError::Invalid(format!("{id} is not text")))?;
    let changed = set_canon_attribution(&text, line, speaker, addressee)
        .map_err(|error| EngineError::Invalid(error.to_string()))?;
    store.write_inside(work, &path, changed.as_bytes(), &store::hash(&current))?;
    proposals::forget(store, work, id, line)?;
    view(work, id)
}

/// The document's file, when `id` names a document of the work's canon.
pub(crate) fn file_of(work: &Directory, id: &str) -> Result<PathBuf, EngineError> {
    let path = relative(id)?;
    if work.read(&path).is_err() {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    Ok(work.path().join(path))
}

/// Puts the bytes a version holds of a document back in its file, over the bytes it holds now. What it
/// holds now is kept in a version first, and the restoring is a version of its own: none is lost.
pub(crate) fn restore(
    root: &Path,
    work: &Directory,
    id: &str,
    bytes: Vec<u8>,
) -> Result<(), EngineError> {
    let path = relative(id)?;
    if std::str::from_utf8(&bytes).is_err() {
        return Err(EngineError::Invalid(
            "the version of the document is not UTF-8 text".to_owned(),
        ));
    }
    let current = work.read(&path)?;
    store::recover(
        root,
        store::SavedFile::new(&work.path().join(&path), current),
        bytes,
    )?;
    Ok(())
}

/// The author leaves a proposal aside: the line stays as it is.
pub(crate) fn dismiss(
    store: &mut Store,
    work: &Directory,
    id: &str,
    line: &str,
) -> Result<CanonDocumentView, EngineError> {
    relative(id)?;
    proposals::forget(store, work, id, line)?;
    view(work, id)
}

/// The lines of a document that nobody is marked on, as the AI is asked to attribute them.
pub(crate) fn unattributed(work: &Directory, id: &str) -> Result<Vec<CanonLine>, EngineError> {
    let canon = parse_canon(&text_of(work, id)?);
    Ok(canon
        .lines
        .into_iter()
        .filter(|line| line.speaker.is_none())
        .collect())
}

/// Whether `id` is a document of the work.
pub(crate) fn exists(work: &Directory, id: &str) -> bool {
    text_of(work, id).is_ok()
}
