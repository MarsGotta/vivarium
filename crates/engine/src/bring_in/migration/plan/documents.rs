//! The documents the guides, the skills and what is beside the folder can make, and the rows of the guides
//! that say where the work stands.

use vivarium_core::{Kit, StatusRow, after_heading, status_table};

use crate::bring_in::migration::scan::{Extra, ExtraKind, Role, Scan};
use crate::bring_in::migration::view::PlanKind;

/// The documents the conversion makes of guides and skills, which the author accepts or not.
#[derive(Debug, Clone)]
pub(crate) struct Document {
    pub(crate) id: &'static str,
    pub(crate) summary: String,
    pub(crate) plan: PlanKind,
    pub(crate) from: String,
    pub(crate) to: String,
}

/// The first line that says something, to show what a document is made of.
fn summary(text: &str) -> String {
    after_heading(text)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with("---"))
        .unwrap_or_default()
        .chars()
        .take(180)
        .collect()
}

/// The rows of every status table the folder holds, found by their header and not by the name of the
/// file: the rows that name their piece («Capítulo 3 (I)», «Víspera 1») come first, since they say more
/// than a row about a whole chapter.
pub(crate) fn guide_rows(scan: &Scan, kit: &Kit) -> Vec<StatusRow> {
    let mut rows: Vec<StatusRow> = scan
        .files
        .iter()
        .filter(|found| !matches!(found.role, Role::Skill | Role::Unreadable | Role::Ignored))
        .filter_map(|found| found.text.as_deref())
        .flat_map(|text| status_table(text, kit))
        .collect();
    rows.sort_by_key(|row| !row.labelled);
    rows
}

/// The document an extra source makes, when it has anything to make one of.
fn extra_document(extra: &Extra, kit: &Kit) -> Option<Document> {
    let (id, plan, to) = match extra.kind {
        ExtraKind::Voice => ("documents:voice", PlanKind::Voice, "voice/"),
        ExtraKind::Practice => (
            "documents:practice",
            PlanKind::Practice,
            kit.bring_in.practice_path.as_str(),
        ),
        ExtraKind::Learnings => (
            "documents:learnings",
            PlanKind::Preferences,
            "voice/preferences.md",
        ),
        ExtraKind::Retired => ("documents:decisions", PlanKind::Decisions, "notebook/"),
    };
    let what = if extra.kind == ExtraKind::Retired {
        let phrases = vivarium_core::read_retired_list(&extra.text, &kit.bring_in.retired).len();
        if phrases == 0 {
            return None;
        }
        format!("{phrases} frases retiradas")
    } else {
        summary(&extra.text)
    };
    Some(Document {
        id,
        summary: what,
        plan,
        from: extra.rel.clone(),
        to: to.to_owned(),
    })
}

/// The documents the folder, the guides and the skills can make.
pub(crate) fn documents(scan: &Scan, kit: &Kit) -> Vec<Document> {
    let mut out = Vec::new();
    for found in scan.of(Role::Guide) {
        let Some(text) = found.text.as_deref() else {
            continue;
        };
        if let Some(section) = vivarium_core::section_named(text, &kit.bring_in.where_we_are) {
            out.push(Document {
                id: "documents:where-we-are",
                summary: summary(&text[section.body.0..section.body.1]),
                plan: PlanKind::State,
                from: found.rel.clone(),
                to: "where-we-are.md".to_owned(),
            });
            break;
        }
    }
    out.extend(
        scan.extras
            .iter()
            .filter_map(|extra| extra_document(extra, kit)),
    );
    out
}
