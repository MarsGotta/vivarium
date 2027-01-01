//! The types a work adds to its kit's, or changes in them: the work's own settings, kept as plain
//! JSON in `.vivarium/types.json`. The kit only suggests types, and the author mixes them.

use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{Gender, Kit, NodeType, Numbering, NumberingMode, Numerals};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::kit::payload::{NumeralStyle, TypeInfo, TypeOrigin, WorkType, WorkTypes};
use crate::kit::species::{self, SpeciesChoice, SpeciesLevel, SpeciesView, shipped_species};
use crate::kit::{
    self, WORK_TYPES, WorkOutlineFile, WorkTypesFile, for_work, node_type, type_file,
};
use crate::store::{self, Change, Directory};
use crate::tree::{self, types as work_types};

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
    let types = species::offered(&kit, work, |id| count(id) > 0)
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
    kinds(shown_file(work))
}

/// The types of the work's file that can be types.
fn kinds(file: WorkTypesFile) -> Vec<NodeType> {
    file.types
        .into_iter()
        .filter(|kind| vivarium_core::valid_type_id(&kind.id))
        .map(node_type)
        .collect()
}

/// The ids of the types the work's file holds that cannot be types: they are ignored.
pub(crate) fn ignored(work: &Path) -> Vec<String> {
    shown_file(work)
        .types
        .into_iter()
        .map(|kind| kind.id)
        .filter(|id| !vivarium_core::valid_type_id(id))
        .collect()
}

/// The file of types as a change leaves it, and the bytes it was worked out from.
pub(crate) struct TypesEdit {
    file: WorkTypesFile,
    held: Option<Vec<u8>>,
}

impl TypesEdit {
    /// The change of the file of types. The outline's name leaves it once `species.md` says it (`outline_moved`).
    pub(crate) fn change(mut self, outline_moved: bool) -> Result<Change, EngineError> {
        if outline_moved {
            self.file.outline = None;
        }
        let mut bytes = serde_json::to_vec_pretty(&self.file).map_err(io::Error::other)?;
        bytes.push(b'\n');
        Ok(Change {
            path: PathBuf::from(WORK_TYPES),
            before: self.held,
            after: Some(bytes),
            permissions: None,
        })
    }
}

/// The work's types once one is added or changed, and its id: a type with the id of a kit type replaces it for this
/// work. A type with no id gets one from its name.
pub(crate) fn saved(
    work: &Directory,
    base: &Kit,
    info: &TypeInfo,
) -> Result<(String, TypesEdit), EngineError> {
    let label = clean(&info.label)?;
    let noun = clean(&info.noun)?;
    let plural = clean(&info.plural)?;
    let (file, held) = own_file(work)?;
    let outline = file.outline.clone();
    let mut own = kinds(file);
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
    Ok((id, edit_of(&own, outline, held)))
}

/// Puts what the author said about a type on it: its words, how it numbers, what it does and the types
/// it suggests inside it (only those that exist).
fn apply(kind: &mut NodeType, info: &TypeInfo, words: [String; 3], known: &[&str]) {
    let [label, noun, plural] = words;
    kind.label = label;
    kind.noun = noun;
    kind.plural = plural;
    kind.gender = match info.gender {
        crate::kit::payload::Gender::Masculine => Gender::Masculine,
        crate::kit::payload::Gender::Feminine => Gender::Feminine,
    };
    kind.numbering = Numbering {
        mode: match info.numbering {
            crate::kit::payload::NumberingMode::None => NumberingMode::None,
            crate::kit::payload::NumberingMode::Siblings => NumberingMode::Siblings,
            crate::kit::payload::NumberingMode::Work => NumberingMode::Work,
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

/// The work's types once one it added is taken out of its settings, or a kit type is put back as the kit has it. A type
/// that nodes still have stays until they are given another.
pub(crate) fn removed(work: &Directory, base: &Kit, id: &str) -> Result<TypesEdit, EngineError> {
    let (file, held) = own_file(work)?;
    let outline = file.outline.clone();
    let mut own = kinds(file);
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
    Ok(edit_of(&own, outline, held))
}

fn edit_of(own: &[NodeType], outline: Option<WorkOutlineFile>, held: Option<Vec<u8>>) -> TypesEdit {
    let file = WorkTypesFile {
        types: own.iter().map(type_file).collect(),
        outline,
    };
    TypesEdit { file, held }
}

/// The work's own file of settings and the bytes it held: the empty one, with none, when there is no file. One that
/// cannot be read is an error that names it.
fn own_file(work: &Directory) -> io::Result<(WorkTypesFile, Option<Vec<u8>>)> {
    let record = store::review::read_whole(work, PathBuf::from(WORK_TYPES))?;
    Ok((record.decode()?.unwrap_or_default(), record.into_bytes()))
}

/// The same for what only reads it: an unreadable file says nothing, and stays as it is.
fn shown_file(work: &Path) -> WorkTypesFile {
    let read = Directory::open(work).and_then(|work| own_file(&work));
    let read = read.noted("tree", "types-unreadable");
    read.unwrap_or_default().0
}

/// The name the author gave the work's outline, when she gave one.
pub(crate) fn outline_name(work: &Path) -> Option<String> {
    kit::species_word(work, "x-vivarium-outline-name")
        .or_else(|| shown_file(work).outline.map(|outline| outline.name))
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

/// The work's type settings without the name of the outline they kept, for the change that says it in `species.md`.
/// None when they kept none.
pub(crate) fn without_outline_name(work: &Directory) -> Result<Option<Change>, EngineError> {
    // A file that cannot be read gave no name to take out.
    let Some((file, held)) = own_file(work).noted("tree", "types-unreadable") else {
        return Ok(None);
    };
    if file.outline.is_none() {
        return Ok(None);
    }
    TypesEdit { file, held }.change(true).map(Some)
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
    let folded: String = vivarium_core::keeping_enye(label)
        .chars()
        .map(|c| match c {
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

pub(crate) fn kit_level(kind: &vivarium_core::NodeType) -> SpeciesLevel {
    let gender = match kind.gender {
        vivarium_core::Gender::Masculine => "masculine",
        vivarium_core::Gender::Feminine => "feminine",
    };
    SpeciesLevel {
        id: kind.id.clone(),
        singular: kind.label.clone(),
        plural: kind.plural.clone(),
        gender: gender.to_owned(),
        numbered: kind.numbering.mode != vivarium_core::NumberingMode::None,
    }
}

/// The name of the outline of a work with no form of its own: the one its author gave it, or the one its kit gives it.
fn outline_name_of(work: &Path, kit: &vivarium_core::Kit) -> Option<String> {
    work_types::outline_name(work).or_else(|| {
        let form = kit::work_form(work);
        kit::outline(kit, form.as_deref()).map(|outline| outline.name)
    })
}

/// The forms any work can take.
fn open_choices() -> Vec<SpeciesChoice> {
    let open = kit::open_to_any().into_iter();
    open.map(|data| SpeciesChoice {
        id: data.kit.id.clone(),
        name: data.kit.name.clone(),
    })
    .collect()
}

/// The same, from the work's own folder and the kit it is read with.
pub(crate) fn species_of(
    work: &Path,
    directory: &Directory,
    kit: &vivarium_core::Kit,
) -> SpeciesView {
    let said = species::own_species(work);
    let own = said.is_some();
    let species = said.unwrap_or_else(|| shipped_species(&kit.id));
    let mut levels: Vec<SpeciesLevel> = species
        .levels
        .into_iter()
        .map(|level| SpeciesLevel {
            id: level.id,
            singular: level.singular,
            plural: level.plural,
            gender: level.gender,
            numbered: level.numbered,
        })
        .collect();
    if !own {
        let nodes = tree::scan_open(directory, kit);
        let used = |id: &str| nodes.iter().any(|node| node.level.id == id);
        let types = species::offered(kit, work, used);
        levels = types.iter().map(kit_level).collect();
    }
    let released = match (own, kit.publishes) {
        (true, _) => species.released,
        (false, true) => "installments".to_owned(),
        (false, false) => "together".to_owned(),
    };
    SpeciesView {
        narrative: !own || kit::traits(&species.id).narrative,
        short_texts: kit::traits(&species.id).short_texts,
        choices: open_choices(),
        id: species.id,
        title: if own { species.title } else { kit.name.clone() },
        levels,
        numbers: species.numbers,
        outline_name: (!own)
            .then(|| outline_name_of(work, kit))
            .flatten()
            .unwrap_or(species.outline_name),
        material_name: species.material_name,
        firm_at: species::firm_at(&released).to_owned(),
        released,
        goes_out: species.goes_out,
        dash: species.dash,
        zeed: species.zeed,
        tone: species.tone,
        readings: species.readings,
        own,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::default_kit;
    use crate::store::Store;

    #[test]
    fn a_name_with_its_accent_written_apart_gives_the_same_id() {
        assert_eq!(slug_of("Vi\u{301}spera del an\u{303}o"), "vispera-del-ano");
    }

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
        let result = tree::add_branch_of(&mut store, &work, &invalid);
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
