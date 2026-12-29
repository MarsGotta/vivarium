//! The types a work adds to its kit's, or changes in them: the work's own settings, kept as plain
//! JSON in `.vivarium/types.json`. The kit only suggests types, and the author mixes them.

use std::path::Path;

use vivarium_core::{Gender, Kit, NodeType, Numbering, NumberingMode, Numerals};

use crate::error::EngineError;
use crate::kit::{WORK_TYPES, WorkTypesFile, for_work, node_type, type_file};
use crate::payload::{
    NumberingMode as ModeInfo, NumeralStyle, TypeInfo, TypeOrigin, WorkType, WorkTypes,
};
use crate::store::{self, Directory, Store};
use crate::tree;

const NAME_LIMIT: usize = 40;

/// The work's types as the settings list them: each with where it comes from and how many nodes have it.
pub(crate) fn list(work: &Path, base: &Kit) -> WorkTypes {
    let own = custom(work);
    let kit = for_work(base, work);
    let nodes = tree::scan(work, &kit);
    let count = |id: &str| {
        u32::try_from(nodes.iter().filter(|node| node.stored_level == id).count())
            .unwrap_or(u32::MAX)
    };
    let types = crate::species_kit::offered(&kit, work, |id| count(id) > 0)
        .iter()
        .map(|kind| WorkType {
            info: TypeInfo::from(kind),
            origin: match (
                base.node_type(&kind.id),
                own.iter().any(|mine| mine.id == kind.id),
            ) {
                (Some(_), true) => TypeOrigin::Changed,
                (Some(_), false) => TypeOrigin::Kit,
                (None, _) => TypeOrigin::Custom,
            },
            in_use: count(&kind.id),
        })
        .collect();
    WorkTypes { types }
}

fn custom(work: &Path) -> Vec<NodeType> {
    std::fs::read(work.join(WORK_TYPES))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<WorkTypesFile>(&bytes).ok())
        .map(|file| {
            file.types
                .into_iter()
                .filter(|kind| vivarium_core::valid_type_id(&kind.id))
                .map(node_type)
                .collect()
        })
        .unwrap_or_default()
}

/// The ids of the types the work's file holds that cannot be types: they are ignored.
pub(crate) fn ignored(work: &Path) -> Vec<String> {
    std::fs::read(work.join(WORK_TYPES))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<WorkTypesFile>(&bytes).ok())
        .map(|file| {
            file.types
                .into_iter()
                .map(|kind| kind.id)
                .filter(|id| !vivarium_core::valid_type_id(id))
                .collect()
        })
        .unwrap_or_default()
}

/// Adds a type to the work or changes one: a type with the id of a kit type replaces it for this work.
/// A type with no id gets one from its name.
pub(crate) fn save(
    store: &mut Store,
    work: &Directory,
    base: &Kit,
    info: &TypeInfo,
) -> Result<String, EngineError> {
    let label = clean(&info.label)?;
    let noun = clean(&info.noun)?;
    let plural = clean(&info.plural)?;
    let mut own = custom(work.path());
    let id = if info.id.trim().is_empty() {
        free_id(&label, base, &own)?
    } else if vivarium_core::valid_type_id(info.id.trim()) {
        info.id.trim().to_owned()
    } else {
        return Err(EngineError::Invalid(
            "the type's identifier is not valid".to_owned(),
        ));
    };
    let current = for_work(base, work.path());
    let known: Vec<&str> = current
        .types
        .iter()
        .map(|kind| kind.id.as_str())
        .chain(std::iter::once(id.as_str()))
        .collect();
    let mut kind = base
        .node_type(&id)
        .or_else(|| own.iter().find(|mine| mine.id == id))
        .cloned()
        .unwrap_or_else(|| NodeType::generic(&id));
    apply(&mut kind, info, [label, noun, plural], &known);
    match own.iter().position(|mine| mine.id == id) {
        Some(at) => own[at] = kind,
        None => own.push(kind),
    }
    write(store, work, &own)?;
    Ok(id)
}

/// Puts what the author said about a type on it: its words, how it numbers, what it does and the types
/// it suggests inside it (only those that exist).
fn apply(kind: &mut NodeType, info: &TypeInfo, words: [String; 3], known: &[&str]) {
    let [label, noun, plural] = words;
    kind.label = label;
    kind.noun = noun;
    kind.plural = plural;
    kind.gender = match info.gender {
        crate::payload::Gender::Masculine => Gender::Masculine,
        crate::payload::Gender::Feminine => Gender::Feminine,
    };
    kind.numbering = Numbering {
        mode: match info.numbering {
            ModeInfo::None => NumberingMode::None,
            ModeInfo::Siblings => NumberingMode::Siblings,
            ModeInfo::Work => NumberingMode::Work,
        },
        numerals: match info.numerals {
            NumeralStyle::Arabic => Numerals::Arabic,
            NumeralStyle::RomanParenthesized => Numerals::RomanParenthesized,
        },
    };
    kind.publishable = info.publishable;
    kind.holds_plan = info.holds_plan;
    kind.spans_days = info.spans_days;
    kind.groups = info.groups;
    kind.has_scenes = info.has_scenes;
    kind.verse = info.verse;
    kind.children = info
        .children
        .iter()
        .filter(|child| known.contains(&child.as_str()))
        .cloned()
        .collect();
}

/// Takes a type the work added out of its settings, or puts a kit type back as the kit has it. A type
/// that nodes still have stays until they are given another.
pub(crate) fn remove(
    store: &mut Store,
    work: &Directory,
    base: &Kit,
    id: &str,
) -> Result<(), EngineError> {
    let mut own = custom(work.path());
    if !own.iter().any(|mine| mine.id == id) {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let kit = for_work(base, work.path());
    let in_use = tree::scan(work.path(), &kit)
        .iter()
        .any(|node| node.stored_level == id);
    if in_use && base.node_type(id).is_none() {
        return Err(EngineError::Invalid(
            "the type is in use: give its branches another type first".to_owned(),
        ));
    }
    own.retain(|mine| mine.id != id);
    write(store, work, &own)
}

fn write(store: &mut Store, work: &Directory, own: &[NodeType]) -> Result<(), EngineError> {
    let file = WorkTypesFile {
        types: own.iter().map(type_file).collect(),
        outline: own_file(work.path()).and_then(|file| file.outline),
    };
    write_file(store, work, &file)
}

/// The work's own file of settings, when it reads.
fn own_file(work: &Path) -> Option<WorkTypesFile> {
    std::fs::read(work.join(WORK_TYPES))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<WorkTypesFile>(&bytes).ok())
}

/// The name the author gave the work's outline, when she gave one.
pub(crate) fn outline_name(work: &Path) -> Option<String> {
    let moved = std::fs::read_to_string(work.join(crate::templates::SPECIES))
        .ok()
        .and_then(|source| {
            vivarium_core::field(
                vivarium_core::split(&source).front,
                "x-vivarium-outline-name",
            )
        });
    moved
        .or_else(|| own_file(work)?.outline.map(|outline| outline.name))
        .filter(|name| !name.trim().is_empty())
}

/// A name for the outline as it is kept: its spaces collapsed, none when it is empty.
pub(crate) fn outline_words(name: Option<&str>) -> Result<Option<String>, EngineError> {
    let name = name
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|name| !name.is_empty());
    if name
        .as_ref()
        .is_some_and(|name| name.chars().count() > NAME_LIMIT)
    {
        return Err(EngineError::Invalid(
            "the name of the outline is too long".to_owned(),
        ));
    }
    Ok(name)
}

/// Takes the outline's name out of the file of types, once `species.md` says it.
pub(crate) fn forget_outline_name(store: &mut Store, work: &Directory) -> Result<(), EngineError> {
    let Some(mut file) = own_file(work.path()) else {
        return Ok(());
    };
    if file.outline.take().is_none() {
        return Ok(());
    }
    write_file(store, work, &file)
}

fn write_file(
    store: &mut Store,
    work: &Directory,
    file: &WorkTypesFile,
) -> Result<(), EngineError> {
    let mut bytes = serde_json::to_vec_pretty(file).map_err(std::io::Error::other)?;
    bytes.push(b'\n');
    let path = Path::new(WORK_TYPES);
    match work.read(path) {
        Ok(current) => store
            .write_inside(work, path, &bytes, &store::hash(&current))
            .map_err(crate::engine::refused),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => store
            .create_inside(work, path, &bytes, true)
            .map_err(|error| EngineError::SaveFailed(error.to_string())),
        Err(error) => Err(error.into()),
    }
}

fn clean(text: &str) -> Result<String, EngineError> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() || text.chars().count() > NAME_LIMIT {
        return Err(EngineError::Invalid(
            "the name of a type is empty or too long".to_owned(),
        ));
    }
    Ok(text)
}

/// The words of a name folded to ASCII letters and digits joined by hyphens, short enough to leave room
/// for a number after it.
fn slug_of(label: &str) -> String {
    let folded: String = label
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        })
        .collect();
    let joined = folded
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let short: String = joined.chars().take(32).collect();
    if short.is_empty() {
        "type".to_owned()
    } else {
        short.trim_end_matches('-').to_owned()
    }
}

/// An identifier from a name, with a number after it when it is taken.
fn free_id(label: &str, base: &Kit, own: &[NodeType]) -> Result<String, EngineError> {
    let slug = slug_of(label);
    let taken = |id: &str| base.node_type(id).is_some() || own.iter().any(|mine| mine.id == id);
    (1..1000)
        .map(|n| {
            if n == 1 {
                slug.clone()
            } else {
                format!("{slug}-{n}")
            }
        })
        .find(|id| !taken(id))
        .ok_or_else(|| EngineError::Invalid("no free identifier for the type".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::default_kit;

    fn entry(id: &str) -> serde_json::Value {
        serde_json::json!({
            "id": id, "label": "X", "noun": "x", "plural": "xs", "gender": "feminine"
        })
    }

    #[test]
    fn a_type_whose_id_could_leave_the_work_is_ignored_and_nothing_is_written_outside()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let work = space.path().join("work");
        std::fs::create_dir_all(work.join(".vivarium"))?;
        std::fs::create_dir_all(work.join("branches"))?;
        std::fs::write(work.join("index.md"), "---\nokf_version: \"0.3\"\n---\n")?;
        let long = "a".repeat(41);
        let bad = [
            "../evil",
            "/abs",
            "a/b",
            "Upper",
            long.as_str(),
            "nul\u{0}x",
            "",
        ];
        let mut types: Vec<_> = bad.iter().map(|id| entry(id)).collect();
        types.push(entry("fine-1"));
        std::fs::write(
            work.join(WORK_TYPES),
            serde_json::to_vec(&serde_json::json!({ "types": types }))?,
        )?;
        let base = default_kit()?.kit;
        let kit = for_work(&base, &work);
        for id in bad {
            assert!(kit.node_type(id).is_none(), "{id:?} is a type");
        }
        assert!(kit.node_type("fine-1").is_some());
        assert_eq!(ignored(&work).len(), bad.len());
        let listed = list(&work, &base);
        assert!(listed.types.iter().all(|kind| kind.info.id != "../evil"));
        // Adding a node of an invalid type is refused, and nothing appears outside the work.
        let mut store = Store::default();
        let mut invalid = kit.node_type("fine-1").cloned().ok_or("no type")?;
        invalid.id = "../../escape".to_owned();
        let result = crate::tree::add_branch_of(&mut store, &work, &invalid);
        assert!(result.is_err());
        assert!(!space.path().join("escape-1.md").exists());
        assert!(
            !space
                .path()
                .parent()
                .is_some_and(|up| up.join("escape-1.md").exists())
        );
        Ok(())
    }
}
