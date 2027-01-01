//! What the author reads of a conversion: the words of its rows and groups, its title and its report.

use crate::bring_in::migration::{self, Applying, GroupKind, MigrationReport, PlanKind};
use crate::kit::payload::RootType;

/// A word of a root type of the kit: its label, or its plural.
pub(crate) fn type_word(types: &[RootType], id: &str, plural: bool) -> String {
    types
        .iter()
        .find(|kind| kind.id == id)
        .map_or_else(String::new, |kind| {
            if plural {
                kind.plural.clone()
            } else {
                kind.label.clone()
            }
        })
}

/// What a row of the plan becomes when it is a root, in the words of the kit: the type of the root and
/// whether the file makes one root or one for each pair or section.
pub(crate) const ROOT_DETAILS: [(PlanKind, &str, &str); 7] = [
    (PlanKind::Character, "Character", "Raíz · {}"),
    (
        PlanKind::Relationships,
        "Relationship",
        "Una raíz {} por pareja",
    ),
    (PlanKind::Secrets, "Secret", "Raíz · {}"),
    (PlanKind::Place, "Place", "Raíz · {}"),
    (PlanKind::Object, "Object", "Raíz · {}"),
    (PlanKind::Reference, "Reference", "Raíz · {}"),
    (PlanKind::Cast, "Character", "Una raíz {} por sección"),
];

/// What the kit calls a group of the proposal.
pub(crate) fn group_label(kind: GroupKind, types: &[RootType]) -> String {
    match kind {
        GroupKind::Characters => type_word(types, "Character", true),
        GroupKind::Relationships => type_word(types, "Relationship", true),
        GroupKind::Secrets => type_word(types, "Secret", true),
        GroupKind::Branches => "Ramas".to_owned(),
        GroupKind::Bible => "Biblia".to_owned(),
        GroupKind::Graph => "Notas del grafo".to_owned(),
        GroupKind::Documents => "Documentos".to_owned(),
    }
}

/// The title the work had when the conversion started, as the names of its versions say.
pub(crate) fn work_title_of(applying: &Applying, folder: &str) -> String {
    if applying.title.is_empty() {
        vivarium_core::work_title(folder)
    } else {
        applying.title.clone()
    }
}

/// What the final report will say, counted from what the conversion is going to make.
pub(crate) fn report_of(folder: &str, built: &migration::Built) -> MigrationReport {
    let under = |prefix: &str| {
        let prefix = format!("{folder}/{prefix}/");
        let count = built
            .units
            .iter()
            .flat_map(|unit| &unit.writes)
            .filter(|write| {
                write.target.starts_with(&prefix) && !write.target.ends_with("/notes.md")
            })
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    };
    MigrationReport {
        roots: under("roots"),
        branches: under("branches"),
        drafts: built.drafts,
        by_hand: built.by_hand.clone(),
        unresolved_links: built.unresolved.clone(),
    }
}
