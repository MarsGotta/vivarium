//! What each character moves in a part, as the author's data, and the deterministic checks over it.
//!
//! # The data
//!
//! A part records its character functions in its own front matter, one line for each character that
//! moves something:
//!
//! ```text
//! x-vivarium-moves:
//!   - "Edith > El baile: pide otra pareja y lo consigue"
//!   - "Marta: acompaña a Iris al muelle"
//! ```
//!
//! A line reads «who > arc: what»; the arc is optional and `who` and `arc` are the names the author
//! uses for a character and for an arc (the engine resolves them against the roots). A part that has
//! the key, even with no lines, has been looked at: whoever appears in it and has no line moves
//! nothing there. A part without the key says nothing, and no check guesses about it.
//!
//! Everything here is plain functions over text and values.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use saphyr::{LoadableYamlNode, Yaml};

use crate::front::frontmatter::with_value;
use crate::front::frontmatter::{eol_of, split, yaml_between_fences};

/// The key of a part's front matter that holds what its characters move.
pub(crate) const MOVES: &str = "x-vivarium-moves";

/// The longest line the data keeps.
const LINE_LIMIT: usize = 400;

/// What one character moves in one part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// The character, by the name the author uses.
    pub who: String,
    /// The arc it moves, by name, when it moves one.
    pub arc: Option<String>,
    /// What it moves, in the author's words.
    pub text: String,
}

impl Move {
    /// The line the front matter keeps for this move.
    #[must_use]
    pub fn line(&self) -> String {
        let arc = self
            .arc
            .as_deref()
            .map_or_else(String::new, |arc| format!(" > {arc}"));
        format!("{}{arc}: {}", self.who, self.text)
    }

    /// Reads a line: `who > arc: what` or `who: what`. A line with no «who» or no «what» is not a move.
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        let (head, text) = line.split_once(':')?;
        let (who, arc) = match head.split_once('>') {
            Some((who, arc)) => (who.trim(), Some(arc.trim()).filter(|arc| !arc.is_empty())),
            None => (head.trim(), None),
        };
        let text = text.trim();
        (!who.is_empty() && !text.is_empty()).then(|| Self {
            who: who.to_owned(),
            arc: arc.map(str::to_owned),
            text: text.to_owned(),
        })
    }
}

/// What a part's front matter says its characters move: `None` when the part has not been looked at.
#[must_use]
pub fn read_moves(source: &str) -> Option<Vec<Move>> {
    let front = split(source).front;
    let yaml = yaml_between_fences(front)?;
    let documents = Yaml::load_from_str(yaml).ok()?;
    let [mapping] = documents.as_slice() else {
        return None;
    };
    let value = mapping.as_mapping_get(MOVES)?;
    let Some(items) = value.as_sequence() else {
        return Some(Vec::new());
    };
    Some(
        items
            .iter()
            .filter_map(Yaml::as_str)
            .filter_map(Move::parse)
            .collect(),
    )
}

/// The part's source with its moves set to `moves`, or `None` when the front matter cannot hold them.
/// Only the key changes: every other byte stays, the body included.
#[must_use]
pub fn with_moves(source: &str, moves: &[Move]) -> Option<String> {
    let lines: Vec<String> = moves.iter().map(Move::line).collect();
    if lines
        .iter()
        .any(|line| line.chars().any(char::is_control) || line.chars().count() > LINE_LIMIT)
    {
        return None;
    }
    let removed = with_value(source, MOVES, None)?;
    let parts = split(&removed);
    let yaml = yaml_between_fences(parts.front)?;
    let ending = eol_of(parts.front);
    let separator = if yaml.is_empty() || yaml.ends_with('\n') {
        ""
    } else {
        ending
    };
    let mut entry = format!("{MOVES}:");
    if lines.is_empty() {
        entry.push_str(" []");
    }
    entry.push_str(ending);
    for line in &lines {
        let escaped = line.replace('\\', "\\\\").replace('"', "\\\"");
        let _ = write!(entry, "  - \"{escaped}\"{ending}");
    }
    let start = parts.front.find('\n')? + 1;
    let end = start + yaml.len();
    let updated = format!(
        "{}{}{yaml}{separator}{entry}{}{}",
        parts.bom,
        &parts.front[..start],
        &parts.front[end..],
        parts.body
    );
    let written: Vec<Move> = lines.iter().filter_map(|line| Move::parse(line)).collect();
    (read_moves(&updated).as_deref() == Some(written.as_slice())).then_some(updated)
}

/// What the checks need to know about one part, in the order the work is told.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartFacts {
    /// The characters that appear in it, by root id.
    pub present: BTreeSet<String>,
    /// What it moves, by character root id and the arcs it moves (an empty set for a move of no arc);
    /// `None` when the part has not been looked at.
    pub moves: Option<BTreeMap<String, BTreeSet<String>>>,
}

/// A character that appeared in a run of consecutive parts and moved nothing in any of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuietRun {
    /// The character's root id.
    pub who: String,
    /// The first part of the run, as a position in the parts.
    pub first: usize,
    /// The last part of the run, as a position in the parts.
    pub last: usize,
}

impl QuietRun {
    /// How many parts the run lasts.
    #[must_use]
    pub fn parts(&self) -> usize {
        self.last - self.first + 1
    }
}

/// The runs of at least `run` consecutive parts in which a character appears and moves nothing. A part
/// the author has not looked at ends a run; a part where the character does not appear does too.
#[must_use]
pub fn quiet_runs(parts: &[PartFacts], run: usize) -> Vec<QuietRun> {
    let run = run.max(1);
    let everyone: BTreeSet<&String> = parts.iter().flat_map(|part| &part.present).collect();
    let mut found = Vec::new();
    for who in everyone {
        let mut start: Option<usize> = None;
        for at in 0..=parts.len() {
            let quiet = parts.get(at).is_some_and(|part| {
                part.present.contains(who)
                    && part
                        .moves
                        .as_ref()
                        .is_some_and(|moves| !moves.contains_key(who))
            });
            match (quiet, start) {
                (true, None) => start = Some(at),
                (false, Some(first)) => {
                    if at - first >= run {
                        found.push(QuietRun {
                            who: who.clone(),
                            first,
                            last: at - 1,
                        });
                    }
                    start = None;
                }
                _ => {}
            }
        }
    }
    found.sort_by(|a, b| a.first.cmp(&b.first).then_with(|| a.who.cmp(&b.who)));
    found
}

/// An announced arc that has not advanced for a stretch of the parts the author looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StalledArc {
    /// The arc's root id.
    pub arc: String,
    /// The last part in which it advanced, as a position in the parts; none when it never has.
    pub since: Option<usize>,
    /// How many of the parts looked at, counting back from the last, it has not advanced in.
    pub parts: usize,
}

/// The announced arcs no character has moved in the last `run` or more parts the author looked at.
#[must_use]
pub fn stalled_arcs(
    parts: &[PartFacts],
    announced: &BTreeSet<String>,
    run: usize,
) -> Vec<StalledArc> {
    let run = run.max(1);
    let looked: Vec<(usize, &BTreeMap<String, BTreeSet<String>>)> = parts
        .iter()
        .enumerate()
        .filter_map(|(at, part)| part.moves.as_ref().map(|moves| (at, moves)))
        .collect();
    announced
        .iter()
        .filter_map(|arc| {
            let advances = |moves: &BTreeMap<String, BTreeSet<String>>| {
                moves.values().any(|arcs| arcs.contains(arc))
            };
            let quiet = looked
                .iter()
                .rev()
                .take_while(|(_, moves)| !advances(moves))
                .count();
            (quiet >= run).then(|| StalledArc {
                arc: arc.clone(),
                since: looked
                    .iter()
                    .rposition(|(_, moves)| advances(moves))
                    .map(|at| looked[at].0),
                parts: quiet,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moved(who: &str, arc: Option<&str>, text: &str) -> Move {
        Move {
            who: who.to_owned(),
            arc: arc.map(str::to_owned),
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_line_reads_who_arc_and_what() {
        assert_eq!(
            Move::parse("Edith > El baile: pide otra pareja"),
            Some(moved("Edith", Some("El baile"), "pide otra pareja"))
        );
        assert_eq!(
            Move::parse("Marta: ayuda"),
            Some(moved("Marta", None, "ayuda"))
        );
        assert_eq!(Move::parse("Marta:"), None);
        assert_eq!(Move::parse("sin dos puntos"), None);
        assert_eq!(Move::parse(": nada"), None);
    }

    #[test]
    fn writing_moves_changes_only_their_key_and_reads_back() -> Result<(), &'static str> {
        let source = "---\ntype: Part\ntitle: Dos\n---\n\nTexto.\n";
        let list = vec![
            moved("Edith", Some("El baile"), "pide \"otra\" pareja"),
            moved("Marta", None, "acompaña"),
        ];
        let written = with_moves(source, &list).ok_or("does not write")?;
        assert!(written.ends_with("---\n\nTexto.\n"));
        assert!(written.starts_with("---\ntype: Part\ntitle: Dos\n"));
        assert_eq!(read_moves(&written), Some(list.clone()));
        let again = with_moves(&written, &list).ok_or("does not write again")?;
        assert_eq!(again, written);
        let cleared = with_moves(&written, &[]).ok_or("does not clear")?;
        assert_eq!(read_moves(&cleared), Some(Vec::new()));
        assert!(cleared.contains("x-vivarium-moves: []"));
        Ok(())
    }

    #[test]
    fn a_part_without_the_key_has_not_been_looked_at() {
        assert_eq!(read_moves("---\ntype: Part\n---\n\nTexto.\n"), None);
        assert_eq!(read_moves("Texto sin cabecera.\n"), None);
        assert_eq!(with_moves("Texto sin cabecera.\n", &[]), None);
    }

    #[test]
    fn a_control_character_or_a_very_long_line_is_refused() {
        let source = "---\ntype: Part\n---\n";
        assert_eq!(with_moves(source, &[moved("A", None, "uno\ndos")]), None);
        assert_eq!(
            with_moves(source, &[moved("A", None, &"x".repeat(500))]),
            None
        );
    }

    type Moved<'a> = &'a [(&'a str, &'a [&'a str])];

    fn part(present: &[&str], moved: Option<Moved<'_>>) -> PartFacts {
        PartFacts {
            present: present.iter().map(|id| (*id).to_owned()).collect(),
            moves: moved.map(|list| {
                list.iter()
                    .map(|(who, arcs)| {
                        (
                            (*who).to_owned(),
                            arcs.iter().map(|arc| (*arc).to_owned()).collect(),
                        )
                    })
                    .collect()
            }),
        }
    }

    #[test]
    fn a_character_present_and_moving_nothing_for_n_parts_in_a_row_is_a_quiet_run() {
        let parts = [
            part(&["a", "b"], Some(&[("b", &[])])),
            part(&["a", "b"], Some(&[("b", &[])])),
            part(&["a", "b"], Some(&[])),
            part(&["a"], Some(&[])),
        ];
        let runs = quiet_runs(&parts, 3);
        assert_eq!(
            runs,
            [QuietRun {
                who: "a".to_owned(),
                first: 0,
                last: 3
            }]
        );
        assert_eq!(runs[0].parts(), 4);
        assert!(quiet_runs(&parts, 5).is_empty());
    }

    #[test]
    fn an_unrecorded_part_or_an_absence_ends_a_run() {
        let parts = [
            part(&["a"], Some(&[])),
            part(&["a"], None),
            part(&["a"], Some(&[])),
            part(&[], Some(&[])),
            part(&["a"], Some(&[])),
        ];
        assert!(quiet_runs(&parts, 2).is_empty());
        assert_eq!(quiet_runs(&parts, 1).len(), 3);
    }

    #[test]
    fn an_announced_arc_that_no_one_moves_for_n_recorded_parts_stalls() {
        let parts = [
            part(&["a"], Some(&[("a", &["arc"])])),
            part(&["a"], Some(&[("a", &[])])),
            part(&["a"], None),
            part(&["a"], Some(&[])),
            part(&["a"], Some(&[("a", &["other"])])),
        ];
        let announced = BTreeSet::from(["arc".to_owned()]);
        assert_eq!(
            stalled_arcs(&parts, &announced, 3),
            [StalledArc {
                arc: "arc".to_owned(),
                since: Some(0),
                parts: 3
            }]
        );
        assert!(stalled_arcs(&parts, &announced, 4).is_empty());
        let never = BTreeSet::from(["unseen".to_owned()]);
        assert_eq!(stalled_arcs(&parts, &never, 3)[0].since, None);
    }

    #[test]
    fn an_arc_moved_in_the_last_part_does_not_stall() {
        let parts = [part(&[], Some(&[])), part(&["a"], Some(&[("a", &["arc"])]))];
        let announced = BTreeSet::from(["arc".to_owned()]);
        assert!(stalled_arcs(&parts, &announced, 1).is_empty());
    }
}
