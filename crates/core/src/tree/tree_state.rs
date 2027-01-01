//! What the author says a tree is at, and whether they put it away, in the tree's own `index.md`.
//!
//! Only the lines of these two keys change. A tree that says nothing is an idea and is not archived.

use crate::base::letters::keeping_enye;
use crate::front::frontmatter::scalar_field;
use crate::front::frontmatter::with_token;
use crate::tree::planned::is_iso_date;

/// The key that holds what the author says the tree is at.
const STATE: &str = "x-vivarium-state";
/// The key that holds the day the author archived the tree.
const ARCHIVED: &str = "x-vivarium-archived";

/// What the author says a tree is at. The app never changes it by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeState {
    /// Loose notes: nothing is written yet.
    Idea,
    /// It is being written.
    Writing,
    /// The text is whole and is being polished.
    Reviewing,
    /// It was left on purpose.
    Paused,
    /// Nothing is left to write.
    Finished,
}

impl TreeState {
    const ALL: [Self; 5] = [
        Self::Idea,
        Self::Writing,
        Self::Reviewing,
        Self::Paused,
        Self::Finished,
    ];

    /// The word the file holds.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Idea => "idea",
            Self::Writing => "en-curso",
            Self::Reviewing => "en-revision",
            Self::Paused => "en-pausa",
            Self::Finished => "terminado",
        }
    }

    /// What the front matter says, however the author typed it by hand: «En revisión» is `en-revision`.
    #[must_use]
    pub fn read(front: &str) -> Option<Self> {
        let said = hyphenated(&scalar_field(front, STATE)?);
        Self::ALL.into_iter().find(|state| state.word() == said)
    }
}

fn hyphenated(word: &str) -> String {
    keeping_enye(word.trim()).replace([' ', '_'], "-")
}

/// The tree's `index.md` with what the author says it is at, or saying nothing when `state` is `None`.
#[must_use]
pub fn with_tree_state(source: &str, state: Option<TreeState>) -> Option<String> {
    with_token(source, STATE, state.map(TreeState::word))
}

/// Whether the author put a tree away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeArchived {
    No,
    /// With the day, when the file says one.
    Yes(Option<String>),
}

/// Whether the front matter says the tree is archived. The app writes the day; a `true` written by hand counts too.
#[must_use]
pub fn tree_archived(front: &str) -> TreeArchived {
    match scalar_field(front, ARCHIVED).as_deref().map(str::trim) {
        None | Some("" | "false" | "no" | "null" | "~") => TreeArchived::No,
        Some(day) if is_iso_date(day) => TreeArchived::Yes(Some(day.to_owned())),
        Some(_) => TreeArchived::Yes(None),
    }
}

/// The tree's `index.md` with the day it was archived, or without it. What the tree is at stays.
#[must_use]
pub fn with_tree_archived(source: &str, day: Option<&str>) -> Option<String> {
    with_token(source, ARCHIVED, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = "---\nokf_version: \"0.3\"\ntitle: Tidewater # mine\nx-other: keep\n---\n\nHer own words.\n";

    #[test]
    fn a_state_typed_with_its_accent_written_apart_is_read() {
        assert_eq!(
            TreeState::read("---\nx-vivarium-state: En revisio\u{301}n\n---\n"),
            Some(TreeState::Reviewing)
        );
    }

    #[test]
    fn a_tree_that_says_nothing_has_no_state_and_is_not_archived() {
        assert_eq!(TreeState::read(INDEX), None);
        assert_eq!(tree_archived(INDEX), TreeArchived::No);
    }

    #[test]
    fn every_state_is_written_on_its_own_line_and_read_back() -> Result<(), &'static str> {
        for state in TreeState::ALL {
            let written = with_tree_state(INDEX, Some(state)).ok_or("not written")?;
            assert_eq!(TreeState::read(&written), Some(state));
            assert_eq!(
                with_tree_state(&written, None).as_deref(),
                Some(INDEX),
                "{state:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_state_typed_by_hand_is_understood() {
        let with = |word: &str| format!("---\ntitle: Tidewater\nx-vivarium-state: {word}\n---\n");
        for word in ["En revisión", "en revision", "'EN-REVISION'"] {
            assert_eq!(
                TreeState::read(&with(word)),
                Some(TreeState::Reviewing),
                "{word}"
            );
        }
        assert_eq!(TreeState::read(&with("a medias")), None);
    }

    #[test]
    fn archiving_keeps_the_state_and_recovering_leaves_the_file_as_it_was()
    -> Result<(), &'static str> {
        let paused = with_tree_state(INDEX, Some(TreeState::Paused)).ok_or("no state")?;

        let archived = with_tree_archived(&paused, Some("2026-12-02")).ok_or("not archived")?;

        assert_eq!(
            tree_archived(&archived),
            TreeArchived::Yes(Some("2026-12-02".to_owned()))
        );
        assert_eq!(TreeState::read(&archived), Some(TreeState::Paused));
        assert_eq!(with_tree_archived(&archived, None), Some(paused));
        Ok(())
    }

    #[test]
    fn archived_written_by_hand_counts_without_a_day() {
        let with =
            |word: &str| format!("---\ntitle: Tidewater\nx-vivarium-archived: {word}\n---\n");
        assert_eq!(tree_archived(&with("true")), TreeArchived::Yes(None));
        assert_eq!(tree_archived(&with("false")), TreeArchived::No);
    }
}
