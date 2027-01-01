use std::cmp::Ordering;

use crate::front::frontmatter::{field, scalar_field, yaml_text};
use crate::kit::{Kit, NodeType};
use crate::tree::planned::{PLANNED, is_iso_date};

/// The `status` an archived branch carries.
pub(crate) const DEPRECATED: &str = "deprecated";
/// The key that holds the day a branch was archived.
pub(crate) const ARCHIVED: &str = "x-vivarium-archived";
/// The key that holds the name the author gave a branch.
pub(crate) const NAME: &str = "x-vivarium-name";
/// The key that holds the number a published branch had when it was published, so its label never
/// changes afterwards.
pub(crate) const NUMBER: &str = "x-vivarium-number";
/// The key that holds the day a branch was published.
const PUBLISHED: &str = "x-vivarium-published";
/// The key that holds a label of its own for a branch, such as «Víspera · Marta».
pub(crate) const LABEL: &str = "x-vivarium-label";

/// The branch's front matter with `status: deprecated` and the day it was archived, or with both
/// taken back (`status: draft`, no day) when `day` is `None`.
#[must_use]
pub fn with_archived(source: &str, day: Option<&str>) -> Option<String> {
    let status = crate::front::frontmatter::with_token(
        source,
        "status",
        Some(if day.is_some() { DEPRECATED } else { "draft" }),
    )?;
    crate::front::frontmatter::with_token(&status, ARCHIVED, day)
}

/// The key that holds the character who tells a chapter or a part: its point of view, as the root's
/// path from the work's folder («/roots/characters/edith.md»). A part without one takes its chapter's.
pub(crate) const POINT_OF_VIEW: &str = "x-vivarium-point-of-view";

/// The point of view a branch's own front matter names, as the path it was written with.
#[must_use]
pub fn point_of_view(source: &str) -> Option<String> {
    field(
        crate::front::frontmatter::split(source).front,
        POINT_OF_VIEW,
    )
    .filter(|root| !root.trim().is_empty())
}

/// The key that holds a part's header image: a path relative to the part, in `<part-stem>.assets/`.
pub(crate) const COVER: &str = "x-vivarium-cover";
/// The key that holds what the header image shows, in words.
pub(crate) const COVER_ALT: &str = "x-vivarium-cover-alt";

/// A part's header image: where it is and what it shows. It is no part of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartCover {
    /// The picture's path, relative to the part's file.
    pub path: String,
    /// What it shows, when the author said.
    pub alt: Option<String>,
}

/// The header image a branch's own front matter names.
#[must_use]
pub fn part_cover(source: &str) -> Option<PartCover> {
    let front = crate::front::frontmatter::split(source).front;
    let path = field(front, COVER).filter(|path| !path.trim().is_empty())?;
    let alt = field(front, COVER_ALT).filter(|alt| !alt.trim().is_empty());
    Some(PartCover { path, alt })
}

/// The branch's front matter with its header image kept in the folder it moved to: when the file's folder of pictures was renamed, the path
/// says the new name and keeps its words. A part with no header image, or one that names another folder, is returned as it is.
#[must_use]
pub fn with_part_cover_folder(source: &str, from: &str, to: &str) -> Option<String> {
    let Some(cover) = part_cover(source) else {
        return Some(source.to_owned());
    };
    let Some(file) = cover
        .path
        .strip_prefix(from)
        .and_then(|rest| rest.strip_prefix('/'))
    else {
        return Some(source.to_owned());
    };
    let moved = with_part_cover(source, Some(&format!("{to}/{file}")))?;
    match cover.alt {
        Some(alt) => with_part_cover_alt(&moved, &alt),
        None => Some(moved),
    }
}

/// What a model reads in the place of a part's header image, at the top of the part: its words in brackets. The picture itself is never sent.
#[must_use]
pub fn cover_stand_in(source: &str) -> Option<String> {
    let cover = part_cover(source)?;
    Some(match cover.alt {
        Some(alt) => format!("[imagen de cabecera: {alt}]"),
        None => "[imagen de cabecera]".to_owned(),
    })
}

/// The branch's front matter with its header image set (a new picture forgets what the old one showed),
/// or without one, and without its words, when `path` is `None`. Every other byte stays.
#[must_use]
pub fn with_part_cover(source: &str, path: Option<&str>) -> Option<String> {
    let bare = crate::front::frontmatter::with_text(source, COVER_ALT, None)?;
    crate::front::frontmatter::with_text(&bare, COVER, path)
}

/// The branch's front matter with what its header image shows, or without the words when `alt` is empty.
/// A part with no header image takes none.
#[must_use]
pub fn with_part_cover_alt(source: &str, alt: &str) -> Option<String> {
    part_cover(source)?;
    let alt = alt.trim();
    crate::front::frontmatter::with_text(source, COVER_ALT, Some(alt).filter(|alt| !alt.is_empty()))
}

/// The branch's front matter with its point of view, or without one when `root` is `None`.
#[must_use]
pub fn with_point_of_view(source: &str, root: Option<&str>) -> Option<String> {
    crate::front::frontmatter::with_text(source, POINT_OF_VIEW, root)
}

/// The branch's front matter with the story day it starts on, under the kit's `key`, or without one when `day` is `None`.
#[must_use]
pub fn with_story_start(source: &str, key: &str, day: Option<&str>) -> Option<String> {
    crate::front::frontmatter::with_token(source, key, day)
}

/// The branch's front matter with the name the author gave it, or without one when `name` is `None`.
#[must_use]
pub fn with_name(source: &str, name: Option<&str>) -> Option<String> {
    crate::front::frontmatter::with_text(source, NAME, name)
}

/// The branch's front matter with its type, written in `x-vivarium-level`, or without one when `kind`
/// is `None`. The prose and every other line stay as they are.
#[must_use]
pub fn with_type(source: &str, kind: Option<&str>) -> Option<String> {
    crate::front::frontmatter::with_token(source, "x-vivarium-level", kind)
}

/// The branch's front matter with the number it keeps from now on, or without one when `number` is
/// `None`.
#[must_use]
pub fn with_number(source: &str, number: Option<u32>) -> Option<String> {
    crate::front::frontmatter::with_token(source, NUMBER, number.map(|n| n.to_string()).as_deref())
}

/// The branch's front matter with its title, or without one when `title` is `None`.
#[must_use]
pub fn with_title(source: &str, title: Option<&str>) -> Option<String> {
    crate::front::frontmatter::with_text(source, "title", title)
}

/// Replaces the order value while keeping the original branch prose and surrounding header.
#[must_use]
pub fn with_order(source: &str, order: u32) -> Option<String> {
    crate::front::frontmatter::with_order(source, order)
}

/// The publication state a branch file records, the one source every view of a part reads.
///
/// A part goes `draft`, `approved`, `scheduled` (with its planned day) and `published` (with the
/// day it was published). The published state is written `stable`, as it always was; `published`
/// is read as the same state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// `draft`: still being written.
    Draft,
    /// `approved`: the author approved its text; it stays as it is until she unlocks it.
    Approved,
    /// `scheduled`: approved and given a day to be delivered, `x-vivarium-planned`.
    Scheduled,
    /// `stable`: published.
    Stable,
}

impl Status {
    /// Whether the text is published.
    #[must_use]
    pub fn is_published(self) -> bool {
        self == Status::Stable
    }

    /// Whether what the text says is settled, so that its facts are firm: published text always is,
    /// and in a work that does not come out in `installments` an approved one is too (scheduled is
    /// approved with a day).
    #[must_use]
    pub fn is_firm(self, installments: bool) -> bool {
        if installments {
            self.is_published()
        } else {
            self.is_locked()
        }
    }

    /// Whether the text is locked: approved, scheduled or published text changes only after the
    /// author unlocks it.
    #[must_use]
    pub fn is_locked(self) -> bool {
        self != Status::Draft
    }
}

/// The branch's front matter with its publication state set to approved, or taken back to a draft.
/// A scheduled state is written with [`with_scheduled`], which also holds the day.
#[must_use]
pub fn with_state(source: &str, state: Status) -> Option<String> {
    let word = match state {
        Status::Draft => "draft",
        Status::Approved => "approved",
        Status::Scheduled => "scheduled",
        Status::Stable => return None,
    };
    crate::front::frontmatter::with_token(source, "status", Some(word))
}

/// The branch's front matter with its planned day set or cleared. A scheduled part whose day is
/// cleared goes back to approved, so a scheduled state never lacks its day.
#[must_use]
pub fn with_planned_day(source: &str, day: Option<&str>) -> Option<String> {
    let planned = crate::tree::planned::with_planned(source, day)?;
    let scheduled = day.is_none()
        && field(crate::front::frontmatter::split(&planned).front, "status").as_deref()
            == Some("scheduled");
    if scheduled {
        with_state(&planned, Status::Approved)
    } else {
        Some(planned)
    }
}

/// The branch's front matter saying it is scheduled for `day`: the state and the planned day go
/// together, so a scheduled part always has its day.
#[must_use]
pub fn with_scheduled(source: &str, day: &str) -> Option<String> {
    let state = with_state(source, Status::Scheduled)?;
    crate::tree::planned::with_planned(&state, Some(day))
}

/// What the front matter of a branch file says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchInfo {
    /// The identifier of its type, from `x-vivarium-level`; empty when the file says none. A type the
    /// kit does not know is still a type: the branch is never hidden for it.
    pub level: String,
    /// The `title:` of its front matter.
    pub title: Option<String>,
    /// The number it kept when it was published, `x-vivarium-number`.
    pub number: Option<u32>,
    /// Its `x-vivarium-order`, which orders it among its siblings and numbers it.
    pub order: Option<u32>,
    /// Its status, when it is one the app knows.
    pub status: Option<Status>,
    /// The day it is planned to be delivered, `x-vivarium-planned`, when it is a day that exists.
    pub planned: Option<String>,
    /// The day it was published, `x-vivarium-published`, when it is a day that exists.
    pub published_on: Option<String>,
    /// Whether the author archived it: `status: deprecated`. An archived branch keeps its file and
    /// leaves the tree.
    pub archived: bool,
    /// The day it was archived, `x-vivarium-archived`, when it says one.
    pub archived_on: Option<String>,
    /// The name the author gave it, `x-vivarium-name`, besides the kit's label.
    pub name: Option<String>,
    /// The label of its own, `x-vivarium-label`, shown where the kit's label would be.
    pub label: Option<String>,
}

/// Reads a front matter as a branch: any file with `type: Branch` is one, whatever type it says.
#[must_use]
pub fn read_branch(front: &str, kit: &Kit) -> Option<BranchInfo> {
    let mut info = read_branch_header(front)?;
    recognize(&mut info, "", kit);
    Some(info)
}

/// Gives a branch written before its type existed the type the kit recognizes it as, without
/// rewriting the file: by its label of its own with a given order, or by the start of its file name.
pub fn recognize(info: &mut BranchInfo, file_stem: &str, kit: &Kit) {
    for kind in &kit.types {
        let Some(legacy) = &kind.legacy else { continue };
        if legacy.from != info.level || kind.id == info.level {
            continue;
        }
        let by_name = legacy
            .file_prefix
            .as_deref()
            .is_some_and(|prefix| !file_stem.is_empty() && file_stem.starts_with(prefix));
        let by_label = legacy
            .labelled_order
            .is_some_and(|order| info.label.is_some() && info.order == Some(order));
        if by_name || by_label {
            info.level.clone_from(&kind.id);
            return;
        }
    }
}

/// Reads a branch's own metadata when its kit definition is unavailable.
#[must_use]
pub fn read_branch_header(front: &str) -> Option<BranchInfo> {
    if field(front, "type")? != "Branch" {
        return None;
    }
    let level = field(front, "x-vivarium-level")
        .map(|level| level.trim().to_owned())
        .unwrap_or_default();
    let order = field(front, "x-vivarium-order").and_then(|value| value.parse().ok());
    let planned = field(front, PLANNED).and_then(|value| {
        if is_iso_date(&value) {
            Some(value)
        } else {
            yaml_text(front, PLANNED).filter(|date| is_iso_date(date))
        }
    });
    let status = status_of(front, planned.is_some());
    let archived = scalar_field(front, "status").as_deref() == Some(DEPRECATED);
    Some(BranchInfo {
        level,
        title: yaml_text(front, "title")
            .map(|title| title.trim().to_owned())
            .filter(|title| !title.is_empty()),
        number: field(front, NUMBER).and_then(|value| value.parse().ok()),
        order,
        status,
        archived,
        archived_on: field(front, ARCHIVED).filter(|day| is_iso_date(day)),
        name: yaml_text(front, NAME)
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty()),
        label: yaml_text(front, LABEL)
            .map(|label| label.trim().to_owned())
            .filter(|label| !label.is_empty()),
        planned,
        published_on: field(front, PUBLISHED)
            .filter(|day| is_iso_date(day))
            .or_else(|| yaml_text(front, PUBLISHED).filter(|day| is_iso_date(day))),
    })
}

/// The publication state the `status` line records. A scheduled part without a day is only approved:
/// the state never says more than the file.
fn status_of(front: &str, has_day: bool) -> Option<Status> {
    match scalar_field(front, "status")?.as_str() {
        "draft" => Some(Status::Draft),
        "approved" => Some(Status::Approved),
        "scheduled" if has_day => Some(Status::Scheduled),
        "scheduled" => Some(Status::Approved),
        "stable" | "published" => Some(Status::Stable),
        _ => None,
    }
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

/// The bytes of a new, empty branch of `kind` with `order`: front matter and nothing else. A branch
/// of no type has no `x-vivarium-level` line, and none has a title: the title is the author's to give.
#[must_use]
pub fn new_branch_file(kind: Option<&NodeType>, order: u32) -> String {
    let level = kind.map_or_else(String::new, |kind| {
        format!("x-vivarium-level: {}\n", kind.id)
    });
    format!("---\ntype: Branch\n{level}status: draft\nx-vivarium-order: {order}\n---\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::front::frontmatter::split;

    const DRAFT: &str = "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\nProse.\n";

    fn info_of(source: &str) -> Result<BranchInfo, &'static str> {
        read_branch_header(split(source).front).ok_or("header")
    }

    #[test]
    fn a_part_goes_from_draft_to_approved_to_scheduled_and_keeps_every_other_byte()
    -> Result<(), &'static str> {
        let approved = with_state(DRAFT, Status::Approved).ok_or("approve")?;
        assert_eq!(approved, DRAFT.replace("status: draft", "status: approved"));
        assert_eq!(info_of(&approved)?.status, Some(Status::Approved));
        let scheduled = with_scheduled(&approved, "2026-12-19").ok_or("schedule")?;
        let info = info_of(&scheduled)?;
        assert_eq!(info.status, Some(Status::Scheduled));
        assert_eq!(info.planned.as_deref(), Some("2026-12-19"));
        assert!(scheduled.ends_with("\n---\n\nProse.\n"));
        assert!(Status::Scheduled.is_locked() && !Status::Scheduled.is_published());
        assert!(!Status::Draft.is_locked() && Status::Stable.is_published());
        for (status, together, serial) in [
            (Status::Draft, false, false),
            (Status::Approved, true, false),
            (Status::Scheduled, true, false),
            (Status::Stable, true, true),
        ] {
            assert_eq!(status.is_firm(false), together);
            assert_eq!(status.is_firm(true), serial);
        }
        Ok(())
    }

    #[test]
    fn clearing_the_day_of_a_scheduled_part_makes_it_approved() -> Result<(), &'static str> {
        let scheduled = with_scheduled(DRAFT, "2026-12-19").ok_or("schedule")?;
        let cleared = with_planned_day(&scheduled, None).ok_or("clear")?;
        let info = info_of(&cleared)?;
        assert_eq!(info.status, Some(Status::Approved));
        assert_eq!(info.planned, None);
        let draft_dated = with_planned_day(DRAFT, Some("2026-12-20")).ok_or("plan")?;
        assert_eq!(info_of(&draft_dated)?.status, Some(Status::Draft));
        Ok(())
    }

    #[test]
    fn a_scheduled_status_without_a_day_reads_as_approved_and_published_reads_as_stable()
    -> Result<(), &'static str> {
        let no_day = DRAFT.replace("status: draft", "status: scheduled");
        assert_eq!(info_of(&no_day)?.status, Some(Status::Approved));
        let published = DRAFT.replace(
            "status: draft",
            "status: published\nx-vivarium-published: 2026-12-09",
        );
        let info = info_of(&published)?;
        assert_eq!(info.status, Some(Status::Stable));
        assert_eq!(info.published_on.as_deref(), Some("2026-12-09"));
        assert!(with_state(DRAFT, Status::Stable).is_none());
        Ok(())
    }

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

#[cfg(test)]
mod point_of_view_tests {
    use super::*;

    #[test]
    fn the_point_of_view_is_written_read_and_taken_back() {
        let source = "---\ntype: Branch\ntitle: Edith\n---\n\nProse.\n";
        let set =
            with_point_of_view(source, Some("/roots/characters/edith.md")).unwrap_or_default();
        assert_eq!(
            point_of_view(&set).as_deref(),
            Some("/roots/characters/edith.md")
        );
        assert!(set.ends_with("---\n\nProse.\n"), "{set}");
        let cleared = with_point_of_view(&set, None).unwrap_or_default();
        assert_eq!(cleared, source);
        assert_eq!(point_of_view(&cleared), None);
    }
}

#[cfg(test)]
mod type_tests {
    use super::*;
    use crate::front::frontmatter::split;

    const SOURCE: &str = "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\nProse.\n";

    #[test]
    fn a_number_and_a_type_are_written_and_read_back_and_nothing_else_changes()
    -> Result<(), &'static str> {
        let numbered = with_number(SOURCE, Some(2)).ok_or("number")?;
        let info = read_branch_header(split(&numbered).front).ok_or("header")?;
        assert_eq!(info.number, Some(2));
        assert!(numbered.ends_with("---\n\nProse.\n"));
        assert_eq!(with_number(&numbered, None).ok_or("clear")?, SOURCE);
        let retyped = with_type(SOURCE, Some("chapter")).ok_or("type")?;
        assert_eq!(
            read_branch_header(split(&retyped).front)
                .ok_or("header")?
                .level,
            "chapter"
        );
        assert!(
            with_type(SOURCE, Some("../x")).is_none(),
            "an id that is no word is refused"
        );
        Ok(())
    }
}

#[cfg(test)]
mod cover_tests {
    use super::*;

    const PART: &str =
        "---\ntype: Branch\nstatus: stable\nx-keep: \"yes\"  # mine\n---\n\nUna frase.\n";

    #[test]
    fn a_cover_is_set_read_and_taken_away_and_every_other_byte_stays() {
        let with = with_part_cover(PART, Some("part-2.assets/cabecera.jpg")).unwrap_or_default();
        assert_eq!(
            part_cover(&with),
            Some(PartCover {
                path: "part-2.assets/cabecera.jpg".into(),
                alt: None
            })
        );
        assert!(with.starts_with("---\ntype: Branch\nstatus: stable\nx-keep: \"yes\"  # mine\n"));
        assert!(with.ends_with("---\n\nUna frase.\n"));
        assert_eq!(with_part_cover(&with, None).as_deref(), Some(PART));
    }

    #[test]
    fn the_picture_follows_its_folder_when_the_folder_is_renamed() {
        let with = with_part_cover(PART, Some("part-2.assets/a.jpg")).unwrap_or_default();
        let said = with_part_cover_alt(&with, "El faro").unwrap_or_default();
        let moved =
            with_part_cover_folder(&said, "part-2.assets", "branch.assets").unwrap_or_default();
        assert_eq!(
            part_cover(&moved).map(|c| (c.path, c.alt)),
            Some(("branch.assets/a.jpg".into(), Some("El faro".into())))
        );
        assert_eq!(
            with_part_cover_folder(&said, "other.assets", "x.assets").as_deref(),
            Some(said.as_str())
        );
        assert_eq!(
            with_part_cover_folder(PART, "a.assets", "b.assets").as_deref(),
            Some(PART)
        );
    }

    #[test]
    fn the_words_go_with_the_picture_and_a_new_picture_forgets_them() {
        let with = with_part_cover(PART, Some("part-2.assets/a.jpg")).unwrap_or_default();
        let said = with_part_cover_alt(&with, "El faro al amanecer").unwrap_or_default();
        assert_eq!(
            part_cover(&said).and_then(|c| c.alt).as_deref(),
            Some("El faro al amanecer")
        );
        let other = with_part_cover(&said, Some("part-2.assets/b.jpg")).unwrap_or_default();
        assert_eq!(
            part_cover(&other).map(|c| (c.path, c.alt)),
            Some(("part-2.assets/b.jpg".into(), None))
        );
        let cleared = with_part_cover_alt(&said, "  ").unwrap_or_default();
        assert_eq!(part_cover(&cleared).and_then(|c| c.alt), None);
        assert_eq!(with_part_cover(&said, None).as_deref(), Some(PART));
        assert_eq!(with_part_cover_alt(PART, "x"), None);
    }
}
