//! Notes the bring-in kept in `archive/` whose type is one the work's kit has now: Vivarium offers them as roots.
//!
//! A folder converted while its kit lacked a type (a group or a motif in the narrative kit, before it gained them) keeps those
//! notes in `archive/`. When the author's kit knows the type, one proposal in Salud says so and lists them. Accepting moves each
//! file to the kit's folder for its type, in one journalled step through the store, with its bytes as they are; only the `type`
//! value changes, and only when it is not the kit's own name for the type («Grupo» becomes «Group»). Declining hides the
//! proposal until the archive changes. The kit is data: nothing here knows a type by name. A note that a root or a page of the
//! notebook names among its sources was brought in already, whatever its file is called now: it is not offered.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{RootHeader, normalize_name, split};

use crate::base::error::EngineError;
use crate::base::names::nfc;
use crate::kit::payload::RootType;
use crate::roots::{link_path, reference_path};
use crate::store::layout::{NOTEBOOK, concept};
use crate::store::{self, Change, Directory, Store};

const ARCHIVE: &str = "archive";
/// Where what was brought in lives, each file with its sources.
const LIVE: [&str; 2] = ["roots", NOTEBOOK];
/// Roots the author archived on purpose (a replaced profile) are not offered back.
const ARCHIVED_ROOTS: &str = "archive/roots";
pub(crate) const DISMISSED: &str = ".vivarium/archived-roots-dismissed.json";
/// A note longer than this is not read for its type: it is a document, not a note.
const LONGEST: usize = 1 << 20;
/// How much of a note's header the proposal shows as raw text.
const PREVIEW: usize = 700;

/// One note of the archive the kit has a root type for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedNote {
    /// Where it is now, in the work.
    pub id: String,
    /// What it is called: its title, else its file name.
    pub title: String,
    /// The kit's name for its type, as the author reads it («Grupo»).
    pub kind: String,
    /// Where it would go.
    pub to: String,
    /// The `type` it has now, when the root reader needs the kit's own name instead: the only byte that changes.
    pub renamed_from: Option<String>,
    /// The kit's name that replaces it.
    pub renamed_to: Option<String>,
    /// The header as it would be saved, raw.
    pub preview: String,
    /// Whether a root with that file name is there already: the note stays in the archive.
    pub taken: bool,
}

/// What the work's archive holds that can become roots, and a mark of the archive as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedRoots {
    pub notes: Vec<ArchivedNote>,
    /// The kit's plural names of the types found, in order: «grupos», «motivos».
    pub kinds: Vec<String>,
    /// What the archive was when this was read; accepting or declining names it.
    pub fingerprint: String,
}

/// Why a note was not moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ArchivedRefusal {
    /// A root with that file name is there.
    Taken,
    /// The note changed since it was shown, or cannot be read now.
    Changed,
}

/// What accepting did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedReceipt {
    /// The roots made, by id.
    pub moved: Vec<String>,
    /// The notes left where they were, and why.
    pub refused: Vec<ArchivedRefused>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedRefused {
    pub id: String,
    pub title: String,
    pub reason: ArchivedRefusal,
}

struct Found {
    note: ArchivedNote,
    from: PathBuf,
    before: Vec<u8>,
    after: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
struct Dismissed {
    fingerprint: String,
}

/// The files of the archive that the roots and the notebook name as their sources, in their composed form.
fn brought(work: &Directory) -> BTreeSet<String> {
    let mut files = Vec::new();
    for folder in LIVE {
        walk(work, Path::new(folder), &mut files);
    }
    files
        .iter()
        .flat_map(|file| sources_of(work, file))
        .collect()
}

/// The files of the work one file names in its `sources`, when they are of the archive.
fn sources_of(work: &Directory, file: &Path) -> Vec<String> {
    let source = work
        .read(file)
        .ok()
        .filter(|bytes| bytes.len() <= LONGEST)
        .and_then(|bytes| String::from_utf8(bytes).ok());
    let (Some(source), Some(from)) = (source, file.to_str()) else {
        return Vec::new();
    };
    let Some(header) = RootHeader::read(split(&source).front) else {
        return Vec::new();
    };
    header
        .records("sources", &["resource".to_owned()])
        .into_iter()
        .filter_map(|row| row.into_iter().flatten().next().map(str::to_owned))
        .filter_map(link_path)
        .filter_map(|path| Some(nfc(reference_path(from, &path)?.to_str()?)))
        .filter(|path| Path::new(path).starts_with(ARCHIVE))
        .collect()
}

/// Every note of the archive with a root type of the kit that is not brought in yet, in path order.
fn found(work: &Directory, types: &[RootType]) -> Vec<Found> {
    let mut files = Vec::new();
    walk(work, Path::new(ARCHIVE), &mut files);
    // What was brought in is told by reading every root and note: with no archive there is nothing to ask it of.
    if files.is_empty() {
        return Vec::new();
    }
    let brought = brought(work);
    files.retain(|file| {
        file.to_str()
            .is_none_or(|file| !brought.contains(&nfc(file)))
    });
    files.sort();
    let mut taken: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for from in files {
        let Some(mut one) = read_note(work, &from, types) else {
            continue;
        };
        let to = PathBuf::from(&one.note.to);
        let exists = work.open_regular(&to).is_ok() || taken.contains(&to);
        if exists {
            one.note.taken = true;
        } else {
            taken.push(to);
        }
        out.push(one);
    }
    out
}

fn walk(work: &Directory, folder: &Path, files: &mut Vec<PathBuf>) {
    if folder == Path::new(ARCHIVED_ROOTS) {
        return;
    }
    let Ok(entries) = work.entries(folder) else {
        return;
    };
    for (name, is_folder) in entries {
        let Some(name) = name.to_str().filter(|name| !name.starts_with('.')) else {
            continue;
        };
        let path = folder.join(name);
        if name.ends_with(".assets") {
            continue; // The files a note keeps beside it: whatever they say, they are no notes of the archive.
        }
        if is_folder {
            walk(work, &path, files);
        } else if concept(&path) {
            files.push(path);
        }
    }
}

/// What a type was called before, which old notes still say.
const FORMER_LABELS: [(&str, &str); 1] = [("Group", "Grupo")];

/// The kit's type a note says it is, by its id or its label, now or before, in any case and with or without accents, and the words it said.
fn type_of<'a>(header: &RootHeader<'_>, types: &'a [RootType]) -> Option<(&'a RootType, String)> {
    let said = header.text("type")?.trim().to_owned();
    let wanted = normalize_name(&said);
    let kind = types.iter().find(|kind| {
        !kind.notebook
            && !kind.folder.is_empty()
            && (normalize_name(&kind.id) == wanted
                || normalize_name(&kind.label) == wanted
                || FORMER_LABELS
                    .iter()
                    .any(|(id, was)| *id == kind.id && normalize_name(was) == wanted))
    })?;
    Some((kind, said))
}

/// The header cut short, as raw text.
fn cut(front: &str) -> String {
    let mut preview: String = front.chars().take(PREVIEW).collect();
    if front.chars().count() > PREVIEW {
        preview.push('…');
    }
    preview
}

/// What a note is called: its title, else its file name.
fn title_of(header: &RootHeader<'_>, from: &Path) -> Option<String> {
    let title = header
        .text("title")
        .map(str::trim)
        .filter(|title| !title.is_empty());
    match title {
        Some(title) => Some(title.to_owned()),
        None => Some(from.file_stem()?.to_str()?.to_owned()),
    }
}

/// The header with the kit's name for the type when the note said it otherwise, and every other byte as it was.
fn retyped(header: &RootHeader<'_>, front: &str, kind: &RootType, renamed: bool) -> Option<String> {
    if renamed {
        header.with_text("type", &kind.id)
    } else {
        Some(front.to_owned())
    }
}

fn read_note(work: &Directory, from: &Path, types: &[RootType]) -> Option<Found> {
    let before = work
        .read(from)
        .ok()
        .filter(|bytes| bytes.len() <= LONGEST)?;
    let source = String::from_utf8(before.clone()).ok()?;
    let parts = split(&source);
    let header = RootHeader::read(parts.front)?;
    let (kind, said) = type_of(&header, types)?;
    let title = title_of(&header, from)?;
    let renamed = said != kind.id;
    let front = retyped(&header, parts.front, kind, renamed)?;
    let to = Path::new("roots")
        .join(&kind.folder)
        .join(from.file_name()?);
    Some(Found {
        note: ArchivedNote {
            id: from.to_str()?.to_owned(),
            title,
            kind: kind.label.clone(),
            to: to.to_str()?.to_owned(),
            renamed_to: renamed.then(|| kind.id.clone()),
            renamed_from: renamed.then_some(said),
            preview: cut(&front),
            taken: false,
        },
        from: from.to_owned(),
        before,
        after: format!("{}{front}{}", parts.bom, parts.body).into_bytes(),
    })
}

fn fingerprint(found: &[Found]) -> String {
    let mut marks = Vec::new();
    for one in found {
        marks.extend_from_slice(one.note.id.as_bytes());
        marks.extend_from_slice(store::hash(&one.before).as_bytes());
    }
    store::hash(&marks)
}

/// The proposal for a work: its archive's notes the kit has a type for, unless there is nothing to move or the author declined
/// it for this archive.
#[must_use]
pub(crate) fn proposal(work: &Directory, types: &[RootType]) -> Option<ArchivedRoots> {
    let all = found(work, types);
    if !all.iter().any(|one| !one.note.taken) {
        return None;
    }
    let mark = fingerprint(&all);
    let declined: Option<Dismissed> = work
        .read(Path::new(DISMISSED))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if declined.is_some_and(|declined| declined.fingerprint == mark) {
        return None;
    }
    let mut kinds: Vec<String> = Vec::new();
    for one in &all {
        let plural = types
            .iter()
            .find(|kind| kind.label == one.note.kind)
            .map_or(one.note.kind.to_lowercase(), |kind| {
                kind.plural.to_lowercase()
            });
        if !kinds.contains(&plural) {
            kinds.push(plural);
        }
    }
    Some(ArchivedRoots {
        notes: all.into_iter().map(|one| one.note).collect(),
        kinds,
        fingerprint: mark,
    })
}

/// Remembers that the author declined the proposal for the archive as it is.
pub(crate) fn decline(
    store: &mut Store,
    work: &Directory,
    types: &[RootType],
    fingerprint_seen: &str,
) -> Result<(), EngineError> {
    let all = found(work, types);
    if fingerprint(&all) != fingerprint_seen {
        return Err(EngineError::StaleComment);
    }
    let bytes = serde_json::to_vec_pretty(&Dismissed {
        fingerprint: fingerprint_seen.to_owned(),
    })
    .map_err(|error| EngineError::Io(error.to_string()))?;
    let at = PathBuf::from(DISMISSED);
    match work.read(&at) {
        Ok(held) => store.write_inside(work, &at, &bytes, &store::hash(&held))?,
        Err(_) => store.create_inside(work, &at, &bytes, true)?,
    }
    store.versioned_paths(work.path(), &[&at]);
    Ok(())
}

/// Moves the notes the author saw to the kit's folders, in one journalled step. A note whose place is taken or that changed is left
/// where it is and said; the rest move.
///
/// # Errors
/// If the archive is not what the author saw, or the step cannot be made.
pub(crate) fn bring(
    store: &mut Store,
    work: &Directory,
    types: &[RootType],
    fingerprint_seen: &str,
) -> Result<ArchivedReceipt, EngineError> {
    let all = found(work, types);
    if fingerprint(&all) != fingerprint_seen {
        return Err(EngineError::StaleComment);
    }
    let mut receipt = ArchivedReceipt {
        moved: Vec::new(),
        refused: Vec::new(),
    };
    let mut changes = Vec::new();
    for one in all {
        let refuse = |reason| ArchivedRefused {
            id: one.note.id.clone(),
            title: one.note.title.clone(),
            reason,
        };
        if one.note.taken {
            receipt.refused.push(refuse(ArchivedRefusal::Taken));
        } else if work.read(&one.from).ok().as_deref() != Some(one.before.as_slice()) {
            receipt.refused.push(refuse(ArchivedRefusal::Changed));
        } else {
            receipt.moved.push(one.note.to.clone());
            changes.push(Change {
                path: one.from.clone(),
                before: Some(one.before.clone()),
                after: None,
                permissions: None,
            });
            changes.push(Change {
                path: PathBuf::from(&one.note.to),
                before: None,
                after: Some(one.after),
                permissions: None,
            });
        }
    }
    store.reorder(work, &changes)?;
    Ok(receipt)
}
