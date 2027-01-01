//! «Añadir a una raíz»: what the card offers, what it writes and how it is taken back.

use std::path::Path;

use vivarium_core::facts;

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::kit;
use crate::kit::payload::RootType;
use crate::kit::templates::{root_type, root_types_of};
use crate::roots;
use crate::roots::additions::{
    AdditionOptions, AdditionOutcome, AdditionRequest, AdditionSource, AdditionTarget, Composed,
    Entry, Kept, Log, NewRoot, NewRootRequest, PartAddition, Resolution, RootFact, alias, compose,
    fields, flat, keep_undo, listed, near, new_root, occurrences, origin, rebased, recent, saved,
    still_there, take_back, unwritten, uuid, who, words_kept,
};
use crate::roots::api::convert;
use crate::roots::knowers::KNOWN_BY;
use crate::roots::payload::RootSummary;
use crate::store::{self, Directory};
use crate::tree;

/// Writes a root's new text, keeping what takes it back. Returns the addition's id.
pub(crate) fn splice(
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
    state.store.write_inside(
        work,
        Path::new(root),
        next.as_bytes(),
        &store::hash(before.as_bytes()),
    )?;
    Ok(addition)
}

/// The block of the open part that is kept whole, as its file writes it.
fn whole_block(state: &State, source: &AdditionSource) -> Result<Option<String>, EngineError> {
    let (Some(id), Some(document)) = (&source.block_id, &source.document) else {
        return Ok(None);
    };
    let open = state
        .open
        .as_ref()
        .filter(|open| open.branch_id() == document)
        .ok_or_else(|| EngineError::Invalid("the block is not of the open part".to_owned()))?;
    let block = open
        .document()
        .blocks()
        .iter()
        .find(|block| &block.id == id)
        .ok_or_else(|| EngineError::NotFound(id.clone()))?;
    Ok(Some(open.document().text_of(block).to_owned()))
}

/// Saying since when turns a root, and no root is turned without its version before.
fn check_kept(
    kept: Option<&convert::Kept<'_>>,
    root: &roots::OpenRoot,
    next: &str,
) -> Result<(), EngineError> {
    if roots::turns(root.source(), next) && !convert::turns(kept, root) {
        return Err(EngineError::Invalid(
            "the version before turning the root could not be kept".to_owned(),
        ));
    }
    Ok(())
}

impl Engine {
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
        let opened = self.opened_work(&path)?;
        let work = opened.directory().clone();
        let found = addable(&path)?;
        let from = origin(opened.nodes(), source);
        let near = near(&found, &work, source);
        let log = Log::read(&work)?;
        Ok(AdditionOptions {
            near,
            recent: recent(&log, &found),
            saved: saved(&log, &work, &found, source),
            source: from.label,
            draft: from.draft,
            occurrences: occurrences(&opened, &source.words),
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
        let types = &root_types_of(&path);
        let view = root.view(types);
        let kind = types.iter().find(|kind| kind.id == view.summary.type_id);
        let config = kit::additions(&self.work_kit(&path));
        let knows = kind.is_some_and(|kind| kind.fields.iter().any(|field| field.key == KNOWN_BY));
        let knowers = if knows {
            addable(&path)?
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
        // Saying since when turns a root: its version is kept before the state is taken, which git would keep waiting.
        let turning = |_: &roots::OpenRoot| request.resolution == Some(Resolution::Since);
        let kept = self.keep_to_convert(work_id, &request.root_id, turning)?;
        let mut state = self.state();
        let path = state.work(work_id)?;
        let outcome = self.keep_in(&mut state, &path, request, kept.as_ref())?;
        drop(state);
        drop(kept);
        self.refresh_mentions(&path, work_id);
        Ok(outcome)
    }

    fn keep_in(
        &self,
        state: &mut State,
        path: &Path,
        request: &AdditionRequest,
        kept: Option<&convert::Kept<'_>>,
    ) -> Result<AdditionOutcome, EngineError> {
        let block = whole_block(state, &request.source)?;
        let _files = store::review::lock(path)?;
        let work = Directory::open(path)?;
        let root = roots::OpenRoot::read(path, &request.root_id)?;
        let id = root.id().to_owned();
        let name = root.view(&root_types_of(path)).summary.name;
        let text = words_kept(block.as_deref(), request, &id);
        let composed = self.composed(&work, &root, request, (&text, block.is_some()))?;
        let (next, field) = match composed {
            Composed::Text(next, field) => (next, field),
            other => return Ok(unwritten(other, id, name)),
        };
        check_kept(kept, &root, &next)?;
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

    fn composed(
        &self,
        work: &Directory,
        root: &roots::OpenRoot,
        request: &AdditionRequest,
        (text, whole): (&str, bool),
    ) -> Result<Composed, EngineError> {
        let path = work.path();
        let kit = self.work_kit(path);
        let types = &root_types_of(path);
        let view = root.view(types);
        let from = origin(&tree::scan_open(work, &kit), &request.source);
        compose(&Kept {
            root_id: root.id(),
            file: root.source(),
            kind: types.iter().find(|kind| kind.id == view.summary.type_id),
            config: &kit::additions(&kit),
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
            &kit::additions(&kit),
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
        let mut state = self.state();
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
        let kind = root_type(path, &request.type_id)?;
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
        let mut hold = self.hold(work_id)?;
        let (state, path) = hold.parts();
        let work = Directory::open(path.path())?;
        take_back(&mut state.store, &work, id)?;
        let mut log = Log::read(&work)?;
        log.entries.retain(|entry| entry.id != id);
        log.save(&mut state.store)?;
        let path = path.clone();
        drop(hold);
        self.refresh_mentions(path.path(), work_id);
        Ok(())
    }

    /// The facts a root keeps from texts, each with where it comes from and whether that is a draft.
    ///
    /// # Errors
    /// When the root is not there.
    pub fn root_facts(&self, work_id: &str, root_id: &str) -> Result<Vec<RootFact>, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let moves = tree::Locations::read(&work)?;
        let root = roots::OpenRoot::read(&path, root_id)?;
        let kit = self.work_kit(&path);
        let nodes = tree::scan_open(&work, &kit);
        let config = kit::additions(&kit);
        let ai_note = config.ai_note.clone();
        // Only what stands under a field of the sheet or a heading of the kit: a footnote under a
        // heading of her own is her text, and stays where she wrote it.
        let kept_under: Vec<String> = root
            .view(&root_types_of(&path))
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
                let document = roots::linked_now(&moves, root.id(), &href);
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
        let found = addable(&path)?;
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

fn record(state: &mut State, work: &Directory, entry: Entry) -> Result<(), EngineError> {
    let mut log = Log::read(work)?;
    log.entries.push(entry);
    log.save(&mut state.store)
}

fn addable(work: &Path) -> Result<Vec<RootSummary>, EngineError> {
    let types = &root_types_of(work);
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
