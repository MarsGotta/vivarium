//! What a work's `species.md` says of its kit (P28): the names of its levels, how they number, how
//! the work comes out, and which of the kit's types are offered. Nothing here knows a kind of branch.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Gender, Kit, NodeType, NumberingMode, Species, SpeciesLevel as Level};

use crate::kit::files::KitFiles;
use crate::kit::{kit_data, traits};

/// The work's own file of its species.
pub(crate) const SPECIES: &str = "species.md";

/// The free species, which is also what any other takes for what it does not say.
const FREE: &str = include_str!("../../kits/species/free.md");

/// The species Vivarium ships for a kit with words of its own, as data.
const SHIPPED: [(&str, &str); 1] = [(
    "long-form-narrative",
    include_str!("../../kits/species/long-form-narrative.md"),
)];

/// A species file read over the free one.
pub(crate) fn read_species(source: &str) -> Species {
    vivarium_core::read_species(source, FREE)
}

/// The species a kit ships with; a kit that ships none keeps its id with the free words.
pub(crate) fn shipped_species(kit: &str) -> Species {
    if let Some((_, source)) = SHIPPED.iter().find(|(id, _)| *id == kit) {
        return read_species(source);
    }
    let mut species = read_species("");
    kit.clone_into(&mut species.id);
    species
}

/// One level of the branches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesLevel {
    /// The id a branch keeps.
    pub id: String,
    /// Its name, one of them.
    pub singular: String,
    /// Its name, several.
    pub plural: String,
    /// `masculine` or `feminine`.
    pub gender: String,
    /// Whether its branches show a number.
    pub numbered: bool,
}

/// What the work's species decides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesView {
    /// `free`, `long-form-narrative`, or another.
    pub id: String,
    /// Its name.
    pub title: String,
    /// The names of the levels.
    pub levels: Vec<SpeciesLevel>,
    /// `3.2` or `none`.
    pub numbers: String,
    /// What the order of the branches is called.
    pub outline_name: String,
    /// What the source material is called.
    pub material_name: String,
    /// `together` or `installments`.
    pub released: String,
    /// `approve` or `publish`.
    pub firm_at: String,
    /// `all` or `text`.
    pub goes_out: String,
    /// `list` or `dialogue`.
    pub dash: String,
    /// The questions of the Zeed.
    pub zeed: Vec<String>,
    /// What the Tone is measured in.
    pub tone: Vec<String>,
    /// What the AI reads for.
    pub readings: Vec<String>,
    /// Whether the work has its own `species.md`.
    pub own: bool,
    /// Whether the app speaks of it as a story: a work with no `species.md` always does.
    pub narrative: bool,
    /// Whether what is read of it are stories, as of short texts.
    pub short_texts: bool,
    /// The species the tree may be changed to, its own among them when it is one.
    pub choices: Vec<SpeciesChoice>,
}

/// A species a tree may be changed to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct SpeciesChoice {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// The settings of the tree the author changes; what is left out stays.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesEdit {
    /// Another species: it brings its own words.
    #[ts(optional)]
    pub species: Option<String>,
    /// The levels as they stay, from the outside in; one with no id is new.
    #[ts(optional)]
    pub levels: Option<Vec<SpeciesLevel>>,
    /// `3.2` or `none`.
    #[ts(optional)]
    pub numbers: Option<String>,
    /// What the order of the branches is called.
    #[ts(optional)]
    pub outline_name: Option<String>,
    /// What the source material is called.
    #[ts(optional)]
    pub material_name: Option<String>,
    /// `together` or `installments`.
    #[ts(optional)]
    pub released: Option<String>,
    /// `all` or `text`.
    #[ts(optional)]
    pub goes_out: Option<String>,
    /// `list` or `dialogue`.
    #[ts(optional)]
    pub dash: Option<String>,
}

/// When a fact is firm, as `species.md` says it: how the work comes out decides, and this agrees with it.
pub(crate) fn firm_at(released: &str) -> &'static str {
    if released == "installments" {
        "publish"
    } else {
        "approve"
    }
}

/// The work's own species file, read.
pub(crate) fn own_species(work: &Path) -> Option<Species> {
    KitFiles::new(work).species()
}

/// The kit as the work's `species.md` shapes it.
pub(crate) fn shaped(mut kit: Kit, species: &Species) -> Kit {
    for at in 0..species.levels.len() {
        set_level(&mut kit, &species.levels, at);
    }
    if species.numbers == "none" {
        for kind in &mut kit.types {
            kind.numbering.mode = NumberingMode::None;
        }
    }
    let named = |id: &String| species.levels.iter().any(|level| level.id == *id);
    let gone = !kit.top_types.iter().any(named);
    if let Some(first) = species
        .levels
        .first()
        .filter(|_| traits(&kit.id).own_levels || gone)
    {
        kit.top_types = vec![first.id.clone()];
    }
    comes_out(&mut kit);
    kit
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Puts the words of one level on its type, making the type when the kit has none of that id.
fn set_level(kit: &mut Kit, levels: &[Level], at: usize) {
    let level = &levels[at];
    let found = kit.types.iter().position(|kind| kind.id == level.id);
    let index = found.unwrap_or_else(|| {
        kit.types.push(made(levels, at));
        add_child(kit, levels, at);
        kit.types.len() - 1
    });
    let kind = &mut kit.types[index];
    kind.label = capitalized(&level.singular);
    kind.noun = level.singular.to_lowercase();
    kind.plural = level.plural.to_lowercase();
    kind.gender = if level.gender == "feminine" {
        Gender::Feminine
    } else {
        Gender::Masculine
    };
    number(kind, level.numbered, at);
}

fn number(kind: &mut NodeType, numbered: bool, depth: usize) {
    let has = kind.numbering.mode != NumberingMode::None;
    if numbered == has {
        return;
    }
    kind.numbering.mode = match (numbered, depth) {
        (false, _) => NumberingMode::None,
        (true, 0) => NumberingMode::Work,
        (true, _) => NumberingMode::Siblings,
    };
}

/// A type for a level the kit does not know: the last one holds the text, the others group.
fn made(levels: &[Level], at: usize) -> NodeType {
    let next = levels.get(at + 1);
    let mut kind = NodeType::generic(&levels[at].id);
    kind.groups = next.is_some();
    kind.publishable = next.is_none();
    kind.children = next.map(|level| level.id.clone()).into_iter().collect();
    kind
}

/// The level above suggests a new one inside it.
fn add_child(kit: &mut Kit, levels: &[Level], at: usize) {
    let above = at.checked_sub(1).map(|at| &levels[at].id);
    let child = &levels[at].id;
    let parent = above.and_then(|above| kit.types.iter_mut().find(|kind| kind.id == *above));
    if let Some(parent) = parent.filter(|parent| !parent.children.contains(child)) {
        parent.children.push(child.clone());
    }
}

/// The branches that hold the text are read, closed and approved whichever way the work comes out: only a work in
/// installments marks them as published, which its release says.
fn comes_out(kit: &mut Kit) {
    kit.publishes = true;
    for kind in &mut kit.types {
        kind.publishable = kind.publishable || kind.children.is_empty();
    }
}

/// The types of a work's kit that are offered to it, given the ones its branches have (`used`). A
/// retired type, and in a free tree divided in levels any other than those, only where it is used.
pub(crate) fn offered(kit: &Kit, work: &Path, used: impl Fn(&str) -> bool) -> Vec<NodeType> {
    let levels = own_species(work).map_or_else(Vec::new, |species| species.levels);
    let named = |id: &str| levels.iter().any(|level| level.id == id);
    let retired = kit_data(&kit.id).map_or(&[][..], |data| data.retired.as_slice());
    let divided = !levels.is_empty();
    let gone = |id: &str| !named(id) && !used(id) && (divided || retired.iter().any(|r| r == id));
    let mut types: Vec<NodeType> = kit
        .types
        .iter()
        .filter(|kind| !gone(&kind.id))
        .cloned()
        .collect();
    for kind in &mut types {
        kind.children.retain(|child| !gone(child));
    }
    types
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_species_does_not_say_is_the_free_one() {
        let free = read_species("");
        assert_eq!((free.id.as_str(), free.title.as_str()), ("free", "Libre"));
        assert_eq!(free.outline_name, "Índice");
        assert!(free.levels.is_empty());
        let narrative = shipped_species("long-form-narrative");
        assert_eq!(narrative.outline_name, "Escaleta");
        assert_eq!(narrative.material_name, "Material");
        let poetry = shipped_species("poetry");
        assert_eq!(
            (poetry.id.as_str(), poetry.dash.as_str()),
            ("poetry", "list")
        );
    }
}
