//! What a work's `species.md` says of its kit (P28): the names of its levels, how they number, how
//! the work comes out, and which of the kit's types are offered. Nothing here knows a kind of branch.

use std::path::Path;

use vivarium_core::{
    Gender, Kit, NodeType, NumberingMode, Species, SpeciesLevel as Level, read_species,
};

use crate::kit::kit_data;
use crate::templates::SPECIES;

/// The kit of the free species, which a work divides as its author says.
pub(crate) const FREE_KIT: &str = "free";

/// The work's own species file, read.
pub(crate) fn own_species(work: &Path) -> Option<Species> {
    let source = std::fs::read_to_string(work.join(SPECIES)).ok()?;
    Some(read_species(&source))
}

/// The kit as the work's `species.md` shapes it. A work without one is left as it is.
pub(crate) fn shaped(mut kit: Kit, work: &Path) -> Kit {
    let Some(species) = own_species(work) else {
        return kit;
    };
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
        .filter(|_| kit.id == FREE_KIT || gone)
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
