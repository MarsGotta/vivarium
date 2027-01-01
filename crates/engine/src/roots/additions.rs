//! «Añadir a una raíz»: keeps words of a text in a root, without touching the text.
//!
//! What is added is written into the root (and only the lines it adds), with a footnote that names
//! where it comes from. Whether it is a draft is read from the part it comes from: the word in the
//! footnote is for who reads the file, and publishing the part takes it out.

mod compose;
pub(crate) mod firm;
mod log;
mod types;

pub(crate) use compose::{Composed, Kept, NewRoot, OWN_KEY, Source, compose, held, new_root};
pub(crate) use firm::{Named, draft_facts, firm};
pub(crate) use log::{Entry, Log, keep_undo, take_back};
pub(crate) use types::declarations;
pub use types::{
    AdditionAs, AdditionField, AdditionOptions, AdditionOutcome, AdditionRequest, AdditionRoot,
    AdditionSaved, AdditionSource, AdditionTarget, NewRootRequest, PartAddition, Resolution,
    RootFact,
};

use std::path::Path;

use vivarium_core::{MentionNames, RootHeader, markdown_prose, okf_path, split};

use crate::base::error::EngineError;
use crate::base::random;
use crate::kit::payload::RootType;
use crate::roots::payload::RootSummary;
use crate::roots::{self, OWN_FIELDS};
use crate::store::Directory;
use crate::tree::opened::OpenedWork;
use crate::tree::{self, Node};

/// The link to `target` as a file of the folder of `from` writes it; both are paths of the work.
pub(crate) fn href(from: &str, target: &str) -> String {
    let folder = Path::new(from).parent().unwrap_or(Path::new(""));
    okf_path(&roots::relative(folder, target))
}

/// The most roots «Cerca de esta frase» and «Hace poco» list.
pub(crate) const LISTED: usize = 3;

/// What the source of the words is called and whether it is still a draft.
pub(crate) struct Origin {
    pub(crate) label: Option<String>,
    pub(crate) draft: bool,
    part: bool,
}

impl Origin {
    pub(crate) fn source<'a>(&'a self, from: &'a AdditionSource) -> Source<'a> {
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
pub(crate) fn alias(request: &NewRootRequest) -> Option<&str> {
    let words = request.source.words.trim();
    (request.alias && !words.eq_ignore_ascii_case(request.name.trim())).then_some(words)
}

/// Who the addition says learns something.
pub(crate) fn who(keep: &AdditionAs) -> Option<String> {
    match keep {
        AdditionAs::Learns { who, .. } => Some(who.clone()),
        _ => None,
    }
}

/// What composing found when there is nothing to write.
pub(crate) fn unwritten(composed: Composed, root_id: String, name: String) -> AdditionOutcome {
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

/// The words to keep: those of the request, or the whole block as the root would link it.
pub(crate) fn words_kept(block: Option<&str>, request: &AdditionRequest, id: &str) -> String {
    match (block, &request.source.document) {
        (Some(block), Some(document)) => rebased(block, document, id),
        _ => request.text.clone(),
    }
}

pub(crate) fn origin(nodes: &[Node], source: &AdditionSource) -> Origin {
    let document = source.document.as_deref();
    let at = document.and_then(|id| nodes.iter().position(|node| node.id == id));
    Origin {
        label: at
            .map(|at| tree::code_label(nodes, at))
            .or_else(|| source.title.clone()),
        draft: at.is_some_and(|at| !nodes[at].firm),
        part: at.is_some(),
    }
}

pub(crate) fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn text_of(work: &Directory, path: &str) -> Option<String> {
    String::from_utf8(work.read(Path::new(path)).ok()?).ok()
}

/// The paragraphs of a document, the one that holds the words first, then its neighbours.
pub(crate) fn around(source: &str, words: &str) -> Vec<String> {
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
pub(crate) fn rebased(block: &str, document: &str, root: &str) -> String {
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

pub(crate) fn uuid() -> Result<String, EngineError> {
    Ok(random::uuid()?)
}

pub(crate) fn listed(root: RootSummary) -> AdditionRoot {
    AdditionRoot {
        id: root.id,
        name: root.name,
        type_id: root.type_id,
        aliases: root.aliases,
    }
}

/// The text fields of a root's type and the author's own, with what each says.
pub(crate) fn fields(file: &str, kind: Option<&RootType>) -> Vec<AdditionField> {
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
pub(crate) fn near(
    found: &[RootSummary],
    work: &Directory,
    source: &AdditionSource,
) -> Vec<String> {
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
pub(crate) fn recent(log: &Log, found: &[RootSummary]) -> Vec<String> {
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
pub(crate) fn still_there(work: &Directory, entry: &Entry) -> bool {
    text_of(work, &entry.root).is_some_and(|file| flat(&file).contains(&entry.saved))
}

/// Where the same words are kept already.
pub(crate) fn saved(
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
pub(crate) fn occurrences(work: &OpenedWork<'_>, words: &str) -> usize {
    let words = flat(words);
    if words.is_empty() {
        return 0;
    }
    let names = MentionNames::new([("words", words.as_str())]);
    work.nodes()
        .iter()
        .filter_map(|node| work.text(&node.id))
        .map(|text| names.appearances(&markdown_prose(split(text).body)).len())
        .sum()
}
