//! What each work of the space is called and which kit it has, each from what the author said before
//! anything that is guessed, and the name of the space itself.

use std::collections::BTreeSet;
use std::path::Path;

use vivarium_core::{front_field, heading, read_labels, slug, work_title};

use super::discovery::{Found, SourceFile};
use super::{KitBy, NameSource, SpaceName, SpaceRecord, WorkHow};
use crate::kit::{self, KitData};
use crate::library::space;
use crate::store::{Directory, layout};

/// The kit a word names: its id or its name, as the author wrote it in `tipo_de_obra`.
fn kit_named(word: &str) -> Option<&'static KitData> {
    let word = slug(word);
    kit::registry()
        .iter()
        .find(|data| slug(&data.kit.id) == word || slug(&data.kit.name) == word)
}

/// The kit whose words name a folder, when exactly one kit does: the whole name of the folder is one of
/// the words of a type, or one of its words is a word of the folder's name.
fn kit_by_words(name: &str) -> Option<&'static KitData> {
    let folder = slug(name);
    let tokens: BTreeSet<&str> = folder.split('-').collect();
    let matching: Vec<&KitData> = kit::registry()
        .iter()
        .filter(|data| {
            data.kit
                .types
                .iter()
                .flat_map(|kind| &kind.bring_in_words)
                .map(|word| slug(word))
                .any(|word| word == folder || tokens.contains(word.as_str()))
        })
        .collect();
    match matching.as_slice() {
        [one] => Some(one),
        _ => None,
    }
}

/// The kit a found work has, and where it came from.
pub(super) fn kit_of(
    found: &Found,
    default: &'static KitData,
    record: &SpaceRecord,
) -> (&'static KitData, KitBy) {
    if let Some(data) =
        SpaceRecord::find(&record.kits, &found.source).and_then(|id| kit::kit_data(id))
    {
        return (data, KitBy::Chosen);
    }
    if found.how == WorkHow::Novel {
        return (default, KitBy::Label);
    }
    if let Some(data) = found.labels.work_kind.as_deref().and_then(kit_named) {
        return (data, KitBy::Label);
    }
    let name = Path::new(&found.source)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = if found.how == WorkHow::File {
        stem(&name)
    } else {
        name
    };
    if let Some(data) = kit_by_words(&name) {
        return (data, KitBy::Words);
    }
    (short_default(default), KitBy::Asked)
}

/// The kit offered when nothing says: the one for short texts, or else the first there is.
fn short_default(first: &'static KitData) -> &'static KitData {
    kit::for_short_texts().unwrap_or(first)
}

pub(super) fn stem(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    name.strip_suffix(".md").unwrap_or(name).to_owned()
}

/// What a text is called: the title its front matter gives, the first heading, or its file name.
pub(super) fn title_of_file(file: &SourceFile) -> String {
    front_field(&file.text, "title")
        .or_else(|| heading(&file.text))
        .unwrap_or_else(|| work_title(&stem(&file.rel)))
}

/// What a work is called: what the author said, else what it is made of.
pub(super) fn title_of(found: &Found, record: &SpaceRecord, offered_novel: &str) -> String {
    if let Some(title) = SpaceRecord::find(&record.titles, &found.source) {
        return title.clone();
    }
    if let Some(title) = &found.labels.work {
        return title.clone();
    }
    match found.how {
        WorkHow::Novel => offered_novel.to_owned(),
        WorkHow::File => found.files.first().map_or_else(String::new, title_of_file),
        WorkHow::Folder => work_title(
            Path::new(&found.source)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default(),
        ),
    }
}

/// The name the space's own label gives it, when one exists: in `vivarium.yml` or in the `index.md` of its top.
fn label_name(space: &Directory) -> Option<String> {
    let read = |file: &str| String::from_utf8(space.read(Path::new(file)).ok()?).ok();
    let from_marker =
        read("vivarium.yml").and_then(|text| read_labels(&format!("---\n{text}\n---\n")).space);
    from_marker.or_else(|| read("index.md").and_then(|text| read_labels(&text).space))
}

/// A folder name read as words: hyphens and underscores are spaces and each word has a capital.
pub(crate) fn readable(name: &str) -> String {
    name.split(['-', '_', ' '])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The name the space will have.
pub(super) fn name_of(space: &Directory, root: &Path, record: &SpaceRecord) -> SpaceName {
    if let Some(name) = record.name.clone().filter(|name| !name.trim().is_empty()) {
        return SpaceName {
            value: name,
            source: NameSource::Chosen,
        };
    }
    if let Some(name) = space::display_name(root) {
        return SpaceName {
            value: name,
            source: NameSource::Existing,
        };
    }
    match label_name(space) {
        Some(name) => SpaceName {
            value: name,
            source: NameSource::Label,
        },
        None => SpaceName {
            value: readable(&layout::folder_name(root)),
            source: NameSource::Folder,
        },
    }
}

/// A folder name for a work that nothing in the space holds yet.
pub(super) fn free_id(taken: &mut BTreeSet<String>, wanted: &str) -> String {
    let base = match slug(wanted) {
        base if base.is_empty() => "obra".to_owned(),
        base => base,
    };
    let mut chosen = base.clone();
    let mut n = 2;
    while !taken.insert(chosen.to_lowercase()) {
        chosen = format!("{base}-{n}");
        n += 1;
    }
    chosen
}
