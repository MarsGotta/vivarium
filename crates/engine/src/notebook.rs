//! The work's notebook: its working memory, kept apart from what the text names. A decision, a note on a
//! revision and whatever the kit adds (for narrative, who knows what) are entries, one Markdown file each.
//!
//! New entries live under `notebook/<kind>/`. A decision the author recorded as a root, under the
//! kit's decision folder in `roots/`, is read as a decision of the notebook and stays where it is.
//! Every write goes through the store.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{RootHeader, RootSpec, root_file, split, with_entry_text, with_list};

use crate::error::EngineError;
use crate::kit::DecisionsConfig;
use crate::roots::{root_slug, root_sources};
use crate::store::{self, Directory, Store};

/// Where new entries go, inside the work.
pub(crate) const FOLDER: &str = "notebook";

/// The kind of entry every work has for what the author decided, and its folder.
pub(crate) const DECISION: &str = "decision";
/// The kind of entry every work has for a dated note on a part, and its folder.
pub(crate) const REVISION: &str = "revision";

const REVISION_TYPE: &str = "Revision";

/// One kind of entry and where its files are.
#[derive(Debug, Clone)]
pub(crate) struct KindDef {
    pub(crate) id: String,
    /// The OKF type of its files.
    pub(crate) type_id: String,
    /// The folder under `notebook/`.
    pub(crate) folder: String,
    /// The name the kit gives its section; the two kinds every work has are named by the interface.
    pub(crate) label: Option<String>,
    pub(crate) hint: Option<String>,
    /// Whether the section also shows the roots that declare who knows what.
    pub(crate) ledger: bool,
    /// Whether the kind lives in the roots' view of who knows what, not in the notebook.
    pub(crate) in_roots: bool,
}

impl DecisionsConfig {
    /// The kind every work has for what the author decided.
    pub(crate) fn decision_kind(&self) -> KindDef {
        KindDef {
            id: DECISION.to_owned(),
            type_id: self.decision_type.clone(),
            folder: "decisions".to_owned(),
            label: None,
            hint: None,
            ledger: false,
            in_roots: false,
        }
    }

    /// The kinds of the work: decisions, revisions, then what the kit adds.
    pub(crate) fn kinds(&self) -> Vec<KindDef> {
        let mut kinds = vec![
            self.decision_kind(),
            KindDef {
                id: REVISION.to_owned(),
                type_id: REVISION_TYPE.to_owned(),
                folder: "revisions".to_owned(),
                label: None,
                hint: None,
                ledger: false,
                in_roots: false,
            },
        ];
        kinds.extend(self.notebook.kinds.iter().map(|kind| KindDef {
            id: kind.id.clone(),
            type_id: kind.type_id.clone(),
            folder: kind.folder.clone(),
            label: Some(kind.label.clone()),
            hint: Some(kind.hint.clone()),
            ledger: kind.ledger,
            in_roots: kind.in_roots,
        }));
        kinds
    }

    pub(crate) fn kind(&self, id: &str) -> Option<KindDef> {
        self.kinds().into_iter().find(|kind| kind.id == id)
    }
}

/// One entry of the notebook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotebookEntry {
    /// The file's id in the work.
    pub id: String,
    /// The hash of the file as read: what a save is based on.
    pub revision: String,
    /// The kind: `decision`, `revision` or one the kit adds.
    pub kind: String,
    /// What the entry is called.
    pub title: String,
    /// The day it is about, as the author wrote it.
    pub date: Option<String>,
    /// The branch it is about, when it is linked to one.
    pub about: Option<String>,
    /// Where that branch sits, when it is still in the work.
    pub about_name: Option<String>,
    /// Who decided it.
    pub decided_by: Option<String>,
    /// What holds now.
    pub decision: Option<String>,
    /// What it replaced.
    pub replaces: Option<String>,
    /// How the replaced version was told: the phrases Comprobar looks for.
    pub phrases: Vec<String>,
    /// The state the author gave it, as written.
    pub state: Option<String>,
    /// Whether it is retired: it is no longer watched.
    pub retired: bool,
    /// Where it was brought in from, when it was: a file of the author's, as its path says.
    pub origin: Option<String>,
    /// Who the entry is about, when it says what somebody knows.
    pub who: Option<String>,
    /// Until when what it says holds, as the author wrote it.
    pub until: Option<String>,
    /// Its text.
    pub text: String,
    /// Whether it is a root kept in the decision folder of `roots/`, where it stays.
    pub legacy: bool,
}

/// What the author changes in an entry. A field left out stays as it is; an empty one is taken away.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotebookEdit {
    /// The new title.
    pub title: Option<String>,
    /// The new day.
    pub date: Option<String>,
    /// The branch it is about.
    pub about: Option<String>,
    /// Who decided it.
    pub decided_by: Option<String>,
    /// What holds now.
    pub decision: Option<String>,
    /// What it replaced.
    pub replaces: Option<String>,
    /// The state.
    pub state: Option<String>,
    /// The retired phrases, all of them.
    pub phrases: Option<Vec<String>>,
    /// The text.
    pub text: Option<String>,
}

fn text_of(header: &RootHeader<'_>, key: &str) -> Option<String> {
    header
        .text(key)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// The entry a file says it is, or nothing when its front matter cannot be read.
pub(crate) fn entry_of(
    keys: &DecisionsConfig,
    kind: &str,
    id: &str,
    source: &str,
    legacy: bool,
) -> Option<NotebookEntry> {
    let parts = split(source);
    let header = RootHeader::read(parts.front)?;
    let config = keys;
    let state = header
        .text(&config.state)
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let name = Path::new(id)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(id);
    Some(NotebookEntry {
        id: id.to_owned(),
        revision: store::hash(source.as_bytes()),
        kind: kind.to_owned(),
        title: text_of(&header, "title").map_or_else(
            || name.to_owned(),
            |title| vivarium_core::tidy_title(&title),
        ),
        date: text_of(&header, &config.decided_on)
            .or_else(|| text_of(&header, &keys.notebook.date)),
        about: text_of(&header, &keys.notebook.about),
        about_name: None,
        decided_by: text_of(&header, &config.decided_by),
        decision: text_of(&header, &config.decision),
        replaces: text_of(&header, &config.replaces),
        phrases: header
            .values(&config.retired_phrases)
            .into_iter()
            .map(|phrase| phrase.trim().to_owned())
            .filter(|phrase| !phrase.is_empty())
            .collect(),
        state: text_of(&header, &config.state),
        retired: config.retired_states.contains(&state),
        origin: text_of(&header, &keys.notebook.origin),
        who: text_of(&header, &keys.notebook.who)
            .or_else(|| told(parts.body, &keys.notebook.told.who)),
        until: text_of(&header, &keys.notebook.until)
            .or_else(|| told(parts.body, &keys.notebook.told.until)),
        text: parts.body.trim().to_owned(),
        legacy,
    })
}

/// What a line of the text says under a bold label, as the bring-in wrote it: «**Quién.** Anya. **Hasta.** el episodio 6.»
/// gives «Anya» for `Quién`. The file is only read: nothing is written back.
fn told(body: &str, label: &str) -> Option<String> {
    let open = format!("**{label}.**");
    let rest = &body[body.find(&open)? + open.len()..];
    let end = [rest.find("**"), rest.find("\n\n")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(rest.len());
    let said = rest[..end].trim().trim_end_matches('.').trim();
    (!said.is_empty()).then(|| said.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn read_text(work: &Directory, id: &Path) -> Option<String> {
    String::from_utf8(work.read(id).ok()?).ok()
}

fn files_of(work: &Directory, folder: &str) -> Vec<PathBuf> {
    let base = Path::new(FOLDER).join(folder);
    let mut found: Vec<PathBuf> = work
        .entries(&base)
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, directory)| {
            let name = name.to_string_lossy();
            !directory
                && name.ends_with(".md")
                && !name.starts_with('.')
                && name != "index.md"
                && name != "log.md"
        })
        .map(|(name, _)| base.join(name))
        .collect();
    found.sort();
    found
}

/// Every entry of the notebook, in both places: the files under `notebook/` and the decisions that are
/// roots. Newest first inside a kind; what has no day comes last.
pub(crate) fn read_entries(work: &Directory, keys: &DecisionsConfig) -> Vec<NotebookEntry> {
    let mut found = Vec::new();
    for kind in keys.kinds() {
        for path in files_of(work, &kind.folder) {
            let id = path.to_string_lossy().into_owned();
            let entry = read_text(work, &path)
                .and_then(|source| entry_of(keys, &kind.id, &id, &source, false));
            found.extend(entry);
        }
    }
    for root in root_sources(work) {
        let is_decision = RootHeader::read(split(&root.source).front)
            .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()));
        if is_decision {
            found.extend(entry_of(keys, DECISION, &root.id, &root.source, true));
        }
    }
    found.sort_by(|left, right| {
        right
            .date
            .is_some()
            .cmp(&left.date.is_some())
            .then_with(|| right.date.cmp(&left.date))
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
    found
}

/// A file of the notebook, and the kind its folder says it is, or nothing when the id is not one.
fn kind_of_path(keys: &DecisionsConfig, id: &str) -> Option<KindDef> {
    let path = Path::new(id);
    let mut parts = path.components();
    let (first, second) = (parts.next()?, parts.next()?);
    (first.as_os_str() == FOLDER && parts.count() == 1)
        .then(|| {
            keys.kinds()
                .into_iter()
                .find(|kind| second.as_os_str() == Path::new(&kind.folder).as_os_str())
        })
        .flatten()
}

fn first_free(work: &Directory, folder: &Path, title: &str) -> PathBuf {
    let stem = root_slug(title);
    let mut path = folder.join(format!("{stem}.md"));
    let mut suffix = 2;
    while work.read(&path).is_ok() {
        path = folder.join(format!("{stem}-{suffix}.md"));
        suffix += 1;
    }
    path
}

fn quoted(key: &str, value: &str) -> String {
    format!("{key}: {}", vivarium_core::quote(value))
}

/// The file of a new entry of `kind`.
pub(crate) fn new_file(
    keys: &DecisionsConfig,
    kind: &KindDef,
    title: &str,
    date: &str,
    about: Option<&str>,
) -> String {
    let mut lines = vec![quoted(&keys.notebook.date, date)];
    if let Some(about) = about.filter(|about| !about.is_empty()) {
        lines.push(quoted(&keys.notebook.about, about));
    }
    if kind.id == DECISION {
        lines.push(format!("{}: decidida", keys.state));
    }
    root_file(&RootSpec {
        kind: &kind.type_id,
        title,
        draft: false,
        lines,
        sources: Vec::new(),
        body: "",
    })
}

/// Writes a new entry through the store, at the first free name for its title.
pub(crate) fn create(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    kind: &str,
    title: &str,
    date: &str,
    about: Option<&str>,
) -> Result<NotebookEntry, EngineError> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        return Err(EngineError::Invalid("an entry needs a title".to_owned()));
    }
    let kind = keys
        .kind(kind)
        .ok_or_else(|| EngineError::Invalid("unknown notebook kind".to_owned()))?;
    let text = new_file(keys, &kind, &title, date, about);
    let folder = Path::new(FOLDER).join(&kind.folder);
    loop {
        let path = first_free(work, &folder, &title);
        match store.create_inside(work, &path, text.as_bytes(), true) {
            Ok(()) => {
                let id = path.to_string_lossy().into_owned();
                return entry_of(keys, &kind.id, &id, &text, false)
                    .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
}

fn set(front: &str, key: &str, value: &str) -> Result<String, EngineError> {
    let header = RootHeader::read(front).ok_or_else(unreadable)?;
    if value.is_empty() {
        return if header.text(key).is_none() {
            Ok(front.to_owned())
        } else {
            header.without(key).ok_or_else(unreadable)
        };
    }
    header.with_text(key, value).ok_or_else(unreadable)
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the entry has front matter that cannot be edited".to_owned())
}

/// The file with the author's changes applied, and nothing else touched.
pub(crate) fn edited(
    keys: &DecisionsConfig,
    source: &str,
    edit: &NotebookEdit,
) -> Result<String, EngineError> {
    let parts = split(source);
    let mut front = parts.front.to_owned();
    let words = keys;
    let single = [
        ("title", edit.title.as_deref()),
        (words.decided_on.as_str(), edit.date.as_deref()),
        (words.decided_by.as_str(), edit.decided_by.as_deref()),
        (words.decision.as_str(), edit.decision.as_deref()),
        (words.replaces.as_str(), edit.replaces.as_deref()),
        (words.state.as_str(), edit.state.as_deref()),
        (keys.notebook.about.as_str(), edit.about.as_deref()),
    ];
    for (key, value) in single {
        if let Some(value) = value {
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            if key == "title" && value.is_empty() {
                return Err(EngineError::Invalid("an entry needs a title".to_owned()));
            }
            front = set(&front, key, &value)?;
        }
    }
    if let Some(phrases) = &edit.phrases {
        let phrases: Vec<String> = phrases
            .iter()
            .map(|phrase| phrase.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|phrase| !phrase.is_empty())
            .collect();
        front = with_list(&front, &words.retired_phrases, &phrases).ok_or_else(unreadable)?;
    }
    let source = format!("{}{front}{}", parts.bom, parts.body);
    Ok(match &edit.text {
        Some(text) => with_entry_text(&source, text),
        None => source,
    })
}

/// Saves the author's changes to an entry, when the file is still the one they saw.
pub(crate) fn save(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
    edit: &NotebookEdit,
) -> Result<NotebookEntry, EngineError> {
    let (kind, legacy) = match kind_of_path(keys, id) {
        Some(kind) => (kind.id, false),
        None if is_legacy(work, keys, id) => (DECISION.to_owned(), true),
        None => return Err(EngineError::NotFound(id.to_owned())),
    };
    let path = Path::new(id);
    let bytes = work
        .read(path)
        .map_err(|_| EngineError::ExternalEditConflict)?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = String::from_utf8(bytes).map_err(|_| unreadable())?;
    let next = edited(keys, &source, edit)?;
    if next != source {
        store
            .write_inside(work, path, next.as_bytes(), base)
            .map_err(crate::engine::refused)?;
    }
    entry_of(keys, &kind, id, &next, legacy)
        .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()))
}

/// The bytes of a note of the notebook as they are saved, when they are the ones the author saw (`base`).
/// Only a file of the notebook itself goes: a decision kept as a root is deleted as a root.
pub(crate) fn removal(
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
) -> Result<Vec<u8>, EngineError> {
    kind_of_path(keys, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let bytes = work
        .read(Path::new(id))
        .map_err(|_| EngineError::NotFound(id.to_owned()))?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(bytes)
}

/// Takes a note out of the notebook: its file goes, over the bytes the author saw, through the store.
pub(crate) fn delete(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
) -> Result<(), EngineError> {
    let bytes = removal(work, keys, id, base)?;
    let change = store::Change {
        path: PathBuf::from(id),
        before: Some(bytes),
        after: None,
        permissions: None,
    };
    store
        .reorder(work, &[change])
        .map_err(crate::engine::refused)
}

fn is_legacy(work: &Directory, keys: &DecisionsConfig, id: &str) -> bool {
    root_sources(work).iter().any(|root| {
        root.id == id
            && RootHeader::read(split(&root.source).front)
                .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()))
    })
}
