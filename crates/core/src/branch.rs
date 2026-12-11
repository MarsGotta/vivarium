use std::cmp::Ordering;

use crate::frontmatter::{field, yaml_text};
use crate::kit::{Kit, Level};
use crate::planned::{PLANNED, is_iso_date};

/// The `status` an archived branch carries.
pub(crate) const DEPRECATED: &str = "deprecated";
/// The key that holds the day a branch was archived.
pub(crate) const ARCHIVED: &str = "x-vivarium-archived";
/// The key that holds the name the author gave a branch.
pub(crate) const NAME: &str = "x-vivarium-name";

/// The branch's front matter with `status: deprecated` and the day it was archived, or with both
/// taken back (`status: draft`, no day) when `day` is `None`.
#[must_use]
pub fn with_archived(source: &str, day: Option<&str>) -> Option<String> {
    let status = crate::planned::with_token(
        source,
        "status",
        Some(if day.is_some() { DEPRECATED } else { "draft" }),
    )?;
    crate::planned::with_token(&status, ARCHIVED, day)
}

/// The branch's front matter with the name the author gave it, or without one when `name` is `None`.
#[must_use]
pub fn with_name(source: &str, name: Option<&str>) -> Option<String> {
    crate::planned::with_text(source, NAME, name)
}

/// Replaces the order value while keeping the original branch prose and surrounding header.
#[must_use]
pub fn with_order(source: &str, order: u32) -> Option<String> {
    crate::planned::with_order(source, order)
}

/// The status a branch file records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// `draft`: still being written.
    Draft,
    /// `stable`: published.
    Stable,
}

/// What the front matter of a branch file says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchInfo {
    /// The identifier of its level in the kit.
    pub level: String,
    /// Its `x-vivarium-order`, which orders it among its siblings and numbers it.
    pub order: Option<u32>,
    /// Its status, when it is one the app knows.
    pub status: Option<Status>,
    /// The day it is planned to be delivered, `x-vivarium-planned`, when it is a day that exists.
    pub planned: Option<String>,
    /// Whether the author archived it: `status: deprecated`. An archived branch keeps its file and
    /// leaves the tree.
    pub archived: bool,
    /// The day it was archived, `x-vivarium-archived`, when it says one.
    pub archived_on: Option<String>,
    /// The name the author gave it, `x-vivarium-name`, besides the kit's label.
    pub name: Option<String>,
}

/// Reads a front matter as a branch: only a file with `type: Branch` and a level the kit defines is one.
#[must_use]
pub fn read_branch(front: &str, kit: &Kit) -> Option<BranchInfo> {
    let info = read_branch_header(front)?;
    kit.level(&info.level)?;
    Some(info)
}

/// Reads a branch's own metadata when its kit definition is unavailable.
#[must_use]
pub fn read_branch_header(front: &str) -> Option<BranchInfo> {
    if field(front, "type")? != "Branch" {
        return None;
    }
    let level = field(front, "x-vivarium-level").filter(|level| !level.trim().is_empty())?;
    let order = field(front, "x-vivarium-order").and_then(|value| value.parse().ok());
    let status = field(front, "status").and_then(|value| match value.as_str() {
        "draft" => Some(Status::Draft),
        "stable" => Some(Status::Stable),
        _ => None,
    });
    let archived = field(front, "status").as_deref() == Some(DEPRECATED);
    Some(BranchInfo {
        level,
        order,
        status,
        archived,
        archived_on: field(front, ARCHIVED).filter(|day| is_iso_date(day)),
        name: yaml_text(front, NAME)
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty()),
        planned: field(front, PLANNED).and_then(|value| {
            if is_iso_date(&value) {
                Some(value)
            } else {
                yaml_text(front, PLANNED).filter(|date| is_iso_date(date))
            }
        }),
    })
}

/// Orders siblings by `x-vivarium-order` and then by file name; a sibling without an order comes last.
#[must_use]
pub fn order_cmp(a: (Option<u32>, &str), b: (Option<u32>, &str)) -> Ordering {
    match (a.0, b.0) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.1.cmp(b.1)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.1.cmp(b.1),
    }
}

/// The order a new branch takes among siblings of its level: one after the highest, or after the count.
#[must_use]
pub fn next_order(siblings: &[Option<u32>]) -> u32 {
    let highest = siblings.iter().flatten().max().copied();
    let count = u32::try_from(siblings.len()).unwrap_or(u32::MAX);
    highest.map_or(count.saturating_add(1), |order| order.saturating_add(1))
}

/// The bytes of a new, empty branch of `level` with `order`: front matter and nothing else.
#[must_use]
pub fn new_branch_file(level: &Level, order: u32) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {}\ntitle: {}\nstatus: draft\nx-vivarium-order: {order}\n---\n",
        level.id,
        level.label_for(order),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::split;

    #[test]
    fn archiving_sets_the_status_and_the_day_and_taking_it_back_clears_both()
    -> Result<(), &'static str> {
        let source = "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\nProse.\n";
        let archived = with_archived(source, Some("2026-12-11")).ok_or("archive")?;
        assert!(archived.contains("status: deprecated\n"), "{archived}");
        assert!(
            archived.contains("x-vivarium-archived: \"2026-12-11\"\n"),
            "{archived}"
        );
        assert!(archived.ends_with("\nProse.\n"));
        let info = read_branch_header(split(&archived).front).ok_or("header")?;
        assert!(info.archived);
        assert_eq!(info.archived_on.as_deref(), Some("2026-12-11"));
        assert_eq!(with_archived(&archived, None).ok_or("restore")?, source);
        Ok(())
    }

    #[test]
    fn a_name_is_written_quoted_read_back_and_removed() -> Result<(), &'static str> {
        let source = "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (II)\nstatus: draft\n---\nBody\n";
        let wanted = "El \"faro\": de noche \\ día";
        let named = with_name(source, Some(wanted)).ok_or("name")?;
        let info = read_branch_header(split(&named).front).ok_or("header")?;
        assert_eq!(info.name.as_deref(), Some(wanted));
        assert!(
            named.contains("title: Parte (II)\n"),
            "the title is left alone: {named}"
        );
        let renamed = with_name(&named, Some("Otro")).ok_or("rename")?;
        assert_eq!(renamed.matches("x-vivarium-name").count(), 1);
        assert_eq!(with_name(&renamed, None).ok_or("clear")?, source);
        assert!(with_name(source, Some("a\nb")).is_none());
        Ok(())
    }

    #[test]
    fn renumbering_preserves_the_rest_of_a_quoted_crlf_header_and_prose() {
        let before = "\u{feff}---\r\ntype: Branch\r\n'x-vivarium-order': '3' # keep this\r\nx-other: untouched\r\n---\r\n\r\n—No.  ";
        let expected = before.replacen("'3'", "'2'", 1);
        assert_eq!(with_order(before, 2).as_deref(), Some(expected.as_str()));
    }
}
