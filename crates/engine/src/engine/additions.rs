//! «Añadir a una raíz»: what the card offers, what it writes and how it is taken back.

use std::path::Path;

use vivarium_core::{MentionNames, RootHeader, facts, markdown_prose, split};

use super::{Engine, State, lock};
use crate::additions::{
    AdditionAs, AdditionField, AdditionOptions, AdditionOutcome, AdditionRequest, AdditionRoot,
    AdditionSaved, AdditionSource, AdditionTarget, Composed, Entry, Kept, Log, NewRoot,
    NewRootRequest, OWN_KEY, PartAddition, RootFact, Source, compose, held, href, keep_undo,
    new_root, take_back,
};
use crate::error::EngineError;
use crate::knowers::KNOWN_BY;
use crate::payload::{RootSummary, RootType};
use crate::roots::{self, OWN_FIELDS};
use crate::store::{self, Directory};
use crate::tree::{self, Node};

/// The most roots «Cerca de esta frase» and «Hace poco» list.
const LISTED: usize = 3;

/// What the source of the words is called and whether it is still a draft.
struct Origin {
    label: Option<String>,
    draft: bool,
    part: bool,
}

impl Origin {
    fn source<'a>(&'a self, from: &'a AdditionSource) -> Source<'a> {
        Source {
            document: from.document.as_deref(),
            label: self.label.as_deref(),
            draft: self.draft,
            from_ai: from.from_ai,
            part: self.part,
        }
    }
}

/// The selected words, when they are to be another name of the new root.
fn alias(request: &NewRootRequest) -> Option<&str> {
    let words = request.source.words.trim();
    (request.alias && !words.eq_ignore_ascii_case(request.name.trim())).then_some(words)
}

/// Who the addition says learns something.
fn who(keep: &AdditionAs) -> Option<String> {
    match keep {
        AdditionAs::Learns { who, .. } => Some(who.clone()),
        _ => None,
    }
}

/// What composing found when there is nothing to write.
fn unwritten(composed: Composed, root_id: String, name: String) -> AdditionOutcome {
    match composed {
        Composed::Conflict {
            field,
            existing,
            existing_from,
            since,
        } => AdditionOutcome::Conflict {
            field,
            existing,
            existing_from,
            since,
        },
        Composed::Saved(field) | Composed::Text(_, field) => AdditionOutcome::Saved {
            root_id,
            name,
            field,
        },
    }
}

/// Writes a root's new text, keeping what takes it back. Returns the addition's id.
pub(super) fn splice(
    state: &mut State,
    work: &Directory,
    root: &str,
    (before, next): (&str, &str),
) -> Result<String, EngineError> {
    let addition = uuid()?;
    keep_undo(
        &mut state.store,
        work,
        &addition,
        root,
        (Some(before), next),
    )?;
    state
        .store
        .write_inside(
            work,
            Path::new(root),
            next.as_bytes(),
            &store::hash(before.as_bytes()),
        )
        .map_err(super::refused)?;
    Ok(addition)
}

/// The words to keep: those of the request, or the whole block as the root would link it.
fn words_kept(block: Option<&str>, request: &AdditionRequest, id: &str) -> String {
    match (block, &request.source.document) {
        (Some(block), Some(document)) => rebased(block, document, id),
        _ => request.text.clone(),
    }
}

fn origin(nodes: &[Node], source: &AdditionSource) -> Origin {
    let document = source.document.as_deref();
    let at = document.and_then(|id| nodes.iter().position(|node| node.id == id));
    Origin {
        label: at
            .map(|at| tree::short_label(nodes, at))
            .or_else(|| source.title.clone()),
        draft: at.is_some_and(|at| !nodes[at].firm),
        part: at.is_some(),
    }
}

fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_of(work: &Directory, path: &str) -> Option<String> {
    String::from_utf8(work.read(Path::new(path)).ok()?).ok()
}

/// The paragraphs of a document, the one that holds the words first, then its neighbours.
fn around(source: &str, words: &str) -> Vec<String> {
    let paragraphs: Vec<String> = markdown_prose(split(source).body)
        .split("\n\n")
        .map(flat)
        .filter(|paragraph| !paragraph.is_empty())
        .collect();
    let wanted = flat(words);
    let at = paragraphs
        .iter()
        .position(|paragraph| paragraph.contains(&wanted));
    let Some(at) = at else {
        return vec![wanted];
    };
    [Some(at), at.checked_sub(1), Some(at + 1)]
        .into_iter()
        .flatten()
        .filter_map(|index| paragraphs.get(index).cloned())
        .collect()
}

/// The links of a block, written from `root` when they were written from `document`.
fn rebased(block: &str, document: &str, root: &str) -> String {
    let mut pieces = block.split("](");
    let mut out = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        let (target, rest) = piece.split_once(')').unwrap_or((piece, ""));
        let outside = target.contains(':') || target.starts_with(['/', '#']);
        let moved = (!outside)
            .then(|| roots::reference_path(document, target))
            .flatten()
            .and_then(|path| path.to_str().map(|path| href(root, path)));
        out.push_str("](");
        out.push_str(moved.as_deref().unwrap_or(target));
        out.push(')');
        out.push_str(rest);
    }
    out
}

/// The block of the open part that is kept whole, as its file writes it.
fn whole_block(state: &State, source: &AdditionSource) -> Result<Option<String>, EngineError> {
    let (Some(id), Some(document)) = (&source.block_id, &source.document) else {
        return Ok(None);
    };
    let open = state
        .open
        .as_ref()
        .filter(|open| &open.branch_id == document)
        .ok_or_else(|| EngineError::Invalid("the block is not of the open part".to_owned()))?;
    let block = open
        .document
        .blocks()
        .iter()
        .find(|block| &block.id == id)
        .ok_or_else(|| EngineError::NotFound(id.clone()))?;
    Ok(Some(open.document.text_of(block).to_owned()))
}

impl Engine {
    fn addable(&self, work: &Path) -> Result<Vec<RootSummary>, EngineError> {
        let types = &self.root_types_for(work);
        Ok(roots::catalogue(work, types)?
            .roots
            .into_iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .filter(|root| {
                !types
                    .iter()
                    .any(|kind| kind.id == root.type_id && kind.notebook)
            })
            .collect())
    }

    /// The first step of the card: the roots, the ones near the words and the last used.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn addition_options(
        &self,
        work_id: &str,
        source: &AdditionSource,
    ) -> Result<AdditionOptions, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let kit = self.work_kit(&path);
        let found = self.addable(&path)?;
        let from = origin(&tree::scan_open(&work, &kit), source);
        let near = near(&found, &work, source);
        let log = Log::read(&work)?;
        Ok(AdditionOptions {
            near,
            recent: recent(&log, &found),
            saved: saved(&log, &work, &found, source),
            source: from.label,
            draft: from.draft,
            occurrences: occurrences(&work, &kit, &source.words),
            roots: found.into_iter().map(listed).collect(),
        })
    }

    /// The second step: what a chosen root can keep.
    ///
    /// # Errors
    /// When the work or the root is not there.
    pub fn addition_target(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<AdditionTarget, EngineError> {
        let path = self.work(work_id)?;
        let root = roots::OpenRoot::read(&path, root_id)?;
        let types = &self.root_types_for(&path);
        let view = root.view(types);
        let kind = types.iter().find(|kind| kind.id == view.summary.type_id);
        let config = crate::kit::additions(&self.work_kit(&path));
        let knows = kind.is_some_and(|kind| kind.fields.iter().any(|field| field.key == KNOWN_BY));
        let knowers = if knows {
            self.addable(&path)?
                .into_iter()
                .filter(|root| config.knower_types.contains(&root.type_id))
                .map(listed)
                .collect()
        } else {
            Vec::new()
        };
        Ok(AdditionTarget {
            fields: fields(&roots::seen_file(root.source()), kind),
            learns: (knows && !config.learns_label.is_empty()).then(|| config.learns_label.clone()),
            knowers,
            together: (kind.is_some_and(|kind| kind.relation) && !config.together_label.is_empty())
                .then(|| config.together_label.clone()),
        })
    }

    /// Keeps words in a root. Nothing is written when they are there already or the field says
    /// something else and the author has not chosen.
    ///
    /// # Errors
    /// When the root is not there, changed meanwhile or its header cannot take the addition.
    pub fn add_to_root(
        &self,
        work_id: &str,
        request: &AdditionRequest,
    ) -> Result<AdditionOutcome, EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let outcome = self.keep_in(&mut state, &path, request)?;
        drop(state);
        self.refresh_mentions(&path, work_id);
        Ok(outcome)
    }

    fn keep_in(
        &self,
        state: &mut State,
        path: &Path,
        request: &AdditionRequest,
    ) -> Result<AdditionOutcome, EngineError> {
        let block = whole_block(state, &request.source)?;
        let _files = store::review::lock(path)?;
        let work = Directory::open(path)?;
        let root = roots::OpenRoot::read(path, &request.root_id)?;
        let id = root.id().to_owned();
        let name = root.view(&self.root_types_for(path)).summary.name;
        let text = words_kept(block.as_deref(), request, &id);
        let composed = self.composed(&work, &root, request, (&text, block.is_some()))?;
        let (next, field) = match composed {
            Composed::Text(next, field) => (next, field),
            other => return Ok(unwritten(other, id, name)),
        };
        self.keep_if_turning(state, path, &id, (root.source(), &next))?;
        let addition = splice(state, &work, &id, (root.source(), &next))?;
        let ids = (addition.as_str(), id.as_str());
        let entry = Entry::of(
            &request.source,
            ids,
            (field, flat(&text)),
            who(&request.keep),
        );
        record(state, &work, entry)?;
        Ok(AdditionOutcome::Added {
            id: addition,
            root_id: id,
            name,
        })
    }

    /// Saying since when turns a root, and no root is turned without its version before.
    fn keep_if_turning(
        &self,
        state: &State,
        path: &Path,
        id: &str,
        (before, next): (&str, &str),
    ) -> Result<(), EngineError> {
        let space = state.root()?;
        if roots::turns(before, next) && !self.keep_first(space, path, &[id]) {
            return Err(EngineError::Invalid(
                "the version before turning the root could not be kept".to_owned(),
            ));
        }
        Ok(())
    }

    fn composed(
        &self,
        work: &Directory,
        root: &roots::OpenRoot,
        request: &AdditionRequest,
        (text, whole): (&str, bool),
    ) -> Result<Composed, EngineError> {
        let path = work.path();
        let kit = self.work_kit(path);
        let types = &self.root_types_for(path);
        let view = root.view(types);
        let from = origin(&tree::scan_open(work, &kit), &request.source);
        compose(&Kept {
            root_id: root.id(),
            file: root.source(),
            kind: types.iter().find(|kind| kind.id == view.summary.type_id),
            config: &crate::kit::additions(&kit),
            from: &from.source(&request.source),
            keep: &request.keep,
            text,
            whole,
            resolution: request.resolution,
        })
    }

    /// The new root's file, written from the words of a text.
    fn drafted(
        &self,
        work: &Directory,
        kind: &RootType,
        request: &NewRootRequest,
        block: Option<&str>,
    ) -> Result<String, EngineError> {
        let kit = self.work_kit(work.path());
        let document = request.source.document.as_deref();
        let from = origin(&tree::scan_open(work, &kit), &request.source);
        let stands = format!("roots/{}/new.md", kind.folder);
        let block = block
            .zip(document)
            .map(|(block, document)| rebased(block, document, &stands));
        let date = self.today();
        new_root(
            &NewRoot {
                kind,
                name: request.name.trim(),
                alias: alias(request),
                block: block.as_deref(),
                date: &date,
            },
            &from.source(&request.source),
            &crate::kit::additions(&kit),
        )
    }

    /// Makes a root from words of a text.
    ///
    /// # Errors
    /// When the type is not of the work's kit or the file cannot be made.
    pub fn create_addition_root(
        &self,
        work_id: &str,
        request: &NewRootRequest,
    ) -> Result<AdditionOutcome, EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let outcome = self.create_in(&mut state, &path, request)?;
        drop(state);
        self.refresh_mentions(&path, work_id);
        Ok(outcome)
    }

    fn create_in(
        &self,
        state: &mut State,
        path: &Path,
        request: &NewRootRequest,
    ) -> Result<AdditionOutcome, EngineError> {
        let block = whole_block(state, &request.source)?;
        let _files = store::review::lock(path)?;
        let work = Directory::open(path)?;
        let kind = self.root_type(path, &request.type_id)?;
        let name = request.name.trim().to_owned();
        let text = self.drafted(&work, &kind, request, block.as_deref())?;
        let root = roots::create_text(&mut state.store, path, &kind, None, &name, text)?;
        let addition = uuid()?;
        let id = root.id().to_owned();
        let written = (None, root.source());
        keep_undo(&mut state.store, &work, &addition, &id, written)?;
        let saved = alias(request).unwrap_or(&name).to_owned();
        let ids = (addition.as_str(), id.as_str());
        let mut entry = Entry::of(&request.source, ids, (String::new(), saved), None);
        entry.since = None;
        record(state, &work, entry)?;
        Ok(AdditionOutcome::Added {
            id: addition,
            root_id: id,
            name,
        })
    }

    /// Takes an addition back: the root gets its exact bytes again, or goes if the addition made it.
    ///
    /// # Errors
    /// `ExternalEditConflict` when the file changed since.
    pub fn undo_addition(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let files = store::review::lock(&path)?;
        let work = Directory::open(&path)?;
        let target = take_back(&mut state.store, &work, id)?;
        if state
            .open_root
            .as_ref()
            .is_some_and(|root| root.matches(&path, &target))
        {
            state.open_root = None;
        }
        let mut log = Log::read(&work)?;
        log.entries.retain(|entry| entry.id != id);
        log.save(&mut state.store)?;
        drop(files);
        drop(state);
        self.refresh_mentions(&path, work_id);
        Ok(())
    }

    /// The facts a root keeps from texts, each with where it comes from and whether that is a draft.
    ///
    /// # Errors
    /// When the root is not there.
    pub fn root_facts(&self, work_id: &str, root_id: &str) -> Result<Vec<RootFact>, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let root = roots::OpenRoot::read(&path, root_id)?;
        let kit = self.work_kit(&path);
        let nodes = tree::scan_open(&work, &kit);
        let config = crate::kit::additions(&kit);
        let ai_note = config.ai_note.clone();
        // Only what stands under a field of the sheet or a heading of the kit: a footnote under a
        // heading of her own is her text, and stays where she wrote it.
        let kept_under: Vec<String> = root
            .view(&self.root_types_for(&path))
            .fields
            .into_iter()
            .map(|row| row.field.label)
            .chain([config.quotes_heading, config.together_label])
            .map(|heading| vivarium_core::normalize_name(&heading))
            .collect();
        Ok(facts(root.source())
            .into_iter()
            .filter(|fact| kept_under.contains(&vivarium_core::normalize_name(&fact.heading)))
            .filter_map(|fact| {
                let (words, href) = fact.link?;
                let document = roots::reference_path(root.id(), &href)
                    .and_then(|path| path.to_str().map(str::to_owned));
                let node = nodes
                    .iter()
                    .find(|node| Some(&node.id) == document.as_ref());
                Some(RootFact {
                    heading: fact.heading,
                    text: fact.text,
                    label: fact.label,
                    quoted: fact.quoted,
                    source: words,
                    draft: node.is_some_and(|node| !node.firm),
                    document: node.map(|node| node.id.clone()),
                    from_ai: !ai_note.is_empty() && fact.tail.contains(&ai_note),
                })
            })
            .collect())
    }

    /// What was kept from a part and is still in its root, for the marks in its margin.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn part_additions(
        &self,
        work_id: &str,
        document: &str,
    ) -> Result<Vec<PartAddition>, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let found = self.addable(&path)?;
        Ok(Log::read(&work)?
            .entries
            .into_iter()
            .filter(|entry| entry.document.as_deref() == Some(document))
            .filter_map(|entry| {
                let root = found.iter().find(|root| root.id == entry.root)?;
                still_there(&work, &entry).then(|| PartAddition {
                    id: entry.id,
                    words: entry.words,
                    root_id: entry.root,
                    name: root.name.clone(),
                    field: entry.field,
                    saved: entry.saved,
                })
            })
            .collect())
    }
}

fn uuid() -> Result<String, EngineError> {
    Ok(crate::random::uuid()?)
}

fn record(state: &mut State, work: &Directory, entry: Entry) -> Result<(), EngineError> {
    let mut log = Log::read(work)?;
    log.entries.push(entry);
    log.save(&mut state.store)
}

fn listed(root: RootSummary) -> AdditionRoot {
    AdditionRoot {
        id: root.id,
        name: root.name,
        type_id: root.type_id,
        aliases: root.aliases,
    }
}

/// The text fields of a root's type and the author's own, with what each says.
fn fields(file: &str, kind: Option<&RootType>) -> Vec<AdditionField> {
    let own = RootHeader::read(split(file).front).map_or_else(Vec::new, |header| {
        header
            .records(OWN_FIELDS, &["label".to_owned(), "value".to_owned()])
            .into_iter()
            .filter_map(|cells| cells.first().copied().flatten())
            .map(|label| format!("{OWN_KEY}{label}"))
            .collect()
    });
    kind.into_iter()
        .flat_map(|kind| &kind.fields)
        .filter(|field| !field.structured)
        .map(|field| field.key.clone())
        .chain(own)
        .filter_map(|key| {
            let held = held(file, kind, &key).ok()?;
            Some(AdditionField {
                key,
                label: held.label,
                value: held.value,
            })
        })
        .collect()
}

/// The roots named in the paragraph of the words and then in the ones beside it.
fn near(found: &[RootSummary], work: &Directory, source: &AdditionSource) -> Vec<String> {
    let names = MentionNames::new(found.iter().flat_map(|root| {
        std::iter::once(&root.name)
            .chain(&root.aliases)
            .map(|name| (root.id.as_str(), name.as_str()))
    }));
    let text = source
        .document
        .as_deref()
        .and_then(|document| text_of(work, document));
    let mut near: Vec<String> = Vec::new();
    for paragraph in text.map_or_else(
        || vec![flat(&source.words)],
        |text| around(&text, &source.words),
    ) {
        for appearance in names.appearances(&paragraph) {
            if near.len() < LISTED && !near.iter().any(|id| id == appearance.root) {
                near.push(appearance.root.to_owned());
            }
        }
    }
    near
}

/// The roots something was last kept in, the newest first.
fn recent(log: &Log, found: &[RootSummary]) -> Vec<String> {
    let mut recent: Vec<String> = Vec::new();
    for entry in log.entries.iter().rev() {
        let listed = found.iter().any(|root| root.id == entry.root);
        if listed && recent.len() < LISTED && !recent.contains(&entry.root) {
            recent.push(entry.root.clone());
        }
    }
    recent
}

/// Whether the root still holds what an entry says was written.
fn still_there(work: &Directory, entry: &Entry) -> bool {
    text_of(work, &entry.root).is_some_and(|file| flat(&file).contains(&entry.saved))
}

/// Where the same words are kept already.
fn saved(
    log: &Log,
    work: &Directory,
    found: &[RootSummary],
    source: &AdditionSource,
) -> Option<AdditionSaved> {
    let words = flat(&source.words);
    log.entries.iter().rev().find_map(|entry| {
        let same = entry.document == source.document && flat(&entry.words) == words;
        let root = found.iter().find(|root| root.id == entry.root)?;
        (same && entry.who.is_none() && still_there(work, entry)).then(|| AdditionSaved {
            root_id: root.id.clone(),
            name: root.name.clone(),
            field: entry.field.clone(),
        })
    })
}

/// How many times the words stand in the branches of the work.
fn occurrences(work: &Directory, kit: &vivarium_core::Kit, words: &str) -> usize {
    let words = flat(words);
    if words.is_empty() {
        return 0;
    }
    let names = MentionNames::new([("words", words.as_str())]);
    tree::scan_open(work, kit)
        .iter()
        .filter_map(|node| text_of(work, &node.id))
        .map(|text| names.appearances(&markdown_prose(split(&text).body)).len())
        .sum()
}
