//! The marks a document's view recognises, and the rule that lets the AI add them and nothing else.
//!
//! A document's view is drawn from what the author already wrote: a name in bold at the start of a
//! paragraph or of a list item, and a status in brackets, «(decidido)», «(decidida)», «(propuesta)» or
//! «(se guarda para el final)». «Preparar para la vista» lets the AI propose those marks for an old
//! document. Which paragraph deserves which mark is its judgment; that it adds or moves marks and
//! nothing else is checked here, with no model: the proposed block with the marks taken out must be
//! the author's block with the same marks taken out, byte for byte, and no mark the block had may go.

use crate::blocks::{is_bullet, is_ordered};

/// The status markers the AI may add or move, exactly as they are written.
pub const STATUS_MARKERS: [&str; 4] = [
    "(decidido)",
    "(decidida)",
    "(propuesta)",
    "(se guarda para el final)",
];

/// How a status the view recognises starts, in the short forms and in the author's longer ones
/// («(decidido por … el 12 de diciembre)»).
const STATUS_OPENINGS: [&str; 3] = ["(decidid", "(propuesta", "(se guarda para el final"];

/// Why a proposed block was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarksRefusal {
    /// It is the block exactly as it is: there is nothing to propose.
    Unchanged,
    /// Something besides the marks changed: a word, a sign, a space or a line break.
    TextChanged,
    /// A mark the block had is not there any more.
    MarkRemoved,
}

/// The marks a block holds: how many bold leads, and how many of each status marker.
#[derive(Debug, Default, PartialEq, Eq)]
struct Marks {
    leads: usize,
    markers: [usize; STATUS_MARKERS.len()],
}

impl Marks {
    /// Whether every mark of `before` is still here: marks may be added or moved, never taken away.
    fn keeps(&self, before: &Marks) -> bool {
        self.leads >= before.leads
            && self
                .markers
                .iter()
                .zip(&before.markers)
                .all(|(now, then)| now >= then)
    }
}

/// Whether `proposed` is the block `original` with the view's marks added or moved and nothing else.
///
/// # Errors
/// When nothing changes, when anything besides the marks changes, or when a mark the block had is gone.
pub fn marks_only(original: &str, proposed: &str) -> Result<(), MarksRefusal> {
    if original == proposed {
        return Err(MarksRefusal::Unchanged);
    }
    let (before, had) = stripped(original);
    let (after, has) = stripped(proposed);
    if before != after {
        return Err(MarksRefusal::TextChanged);
    }
    if !has.keeps(&had) {
        return Err(MarksRefusal::MarkRemoved);
    }
    Ok(())
}

/// The block with the view's marks taken out: the text the author's words alone make.
#[must_use]
pub fn without_view_marks(block: &str) -> String {
    stripped(block).0
}

/// Whether a block already holds a mark the view recognises: a bold lead, or a status in brackets in
/// its short or its longer form.
#[must_use]
pub fn has_view_marks(block: &str) -> bool {
    let (_, marks) = stripped(block);
    marks.leads > 0
        || STATUS_OPENINGS
            .iter()
            .any(|opening| block.contains(opening))
}

fn stripped(text: &str) -> (String, Marks) {
    let mut marks = Marks::default();
    let mut out = String::with_capacity(text.len());
    for (row, line) in text.split_inclusive('\n').enumerate() {
        let line = without_lead(line, row == 0, &mut marks.leads);
        out.push_str(&without_markers(&line, &mut marks.markers));
    }
    (out, marks)
}

/// Where a paragraph or a list item starts on a line: after the indent, the list marker and a task
/// box. A line that opens no item has a start only when it is the block's first.
fn lead_start(line: &str, first: bool) -> Option<usize> {
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let rest = &line[indent..];
    let marker = if is_bullet(rest) {
        1
    } else if is_ordered(rest) {
        rest.find(['.', ')']).map_or(0, |at| at + 1)
    } else if first {
        0
    } else {
        return None;
    };
    let after = &rest[marker..];
    let spaces = after.len() - after.trim_start_matches([' ', '\t']).len();
    let at = indent + marker + spaces;
    let boxed = ["[ ] ", "[x] ", "[X] "]
        .iter()
        .any(|task| marker > 0 && line[at..].starts_with(task));
    Some(if boxed { at + 4 } else { at })
}

/// The line with the bold lead's two `**` taken out, when it has one, counted in `leads`.
fn without_lead<'a>(line: &'a str, first: bool, leads: &mut usize) -> std::borrow::Cow<'a, str> {
    let Some(at) = lead_start(line, first) else {
        return line.into();
    };
    let Some(inner) = bold_at(&line[at..]) else {
        return line.into();
    };
    *leads += 1;
    let after = at + 2 + inner.len() + 2;
    format!("{}{inner}{}", &line[..at], &line[after..]).into()
}

/// The words of a bold run that opens `text` (`**Nora**, …`), when it opens with one on this line.
fn bold_at(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("**")?;
    if rest.starts_with(['*', ' ', '\t']) {
        return None;
    }
    let close = rest.find("**")?;
    let inner = &rest[..close];
    let closed =
        !inner.is_empty() && !inner.contains(['\n', '\r']) && !inner.ends_with([' ', '\t']);
    closed.then_some(inner)
}

/// The line with every status marker taken out, each with the one space that joined it to the text
/// (before it, or after it when it opens the line), counted in `found`.
fn without_markers(line: &str, found: &mut [usize; STATUS_MARKERS.len()]) -> String {
    let mut out = line.to_owned();
    while let Some((start, which)) = first_marker(&out) {
        found[which] += 1;
        let end = start + STATUS_MARKERS[which].len();
        let range = if out[..start].ends_with(' ') {
            start - 1..end
        } else if out[end..].starts_with(' ') {
            start..end + 1
        } else {
            start..end
        };
        out.replace_range(range, "");
    }
    out
}

/// The first status marker of `text`: where it starts and which it is.
fn first_marker(text: &str) -> Option<(usize, usize)> {
    STATUS_MARKERS
        .iter()
        .enumerate()
        .filter_map(|(which, marker)| text.find(marker).map(|at| (at, which)))
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "La marea manda en el pueblo. Nadie sale cuando sube.";

    #[test]
    fn an_added_bold_lead_is_accepted() {
        let marked = "**La marea manda en el pueblo**. Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, marked), Ok(()));
    }

    #[test]
    fn an_added_status_marker_is_accepted_with_its_one_space() {
        let marked = "La marea manda en el pueblo (decidido). Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, marked), Ok(()));
        let at_the_end = format!("{PLAIN} (propuesta)");
        assert_eq!(marks_only(PLAIN, &at_the_end), Ok(()));
        let at_the_start = format!("(se guarda para el final) {PLAIN}");
        assert_eq!(marks_only(PLAIN, &at_the_start), Ok(()));
    }

    #[test]
    fn a_bold_lead_and_a_marker_together_are_accepted() {
        let marked = "**La marea manda en el pueblo** (decidido). Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, marked), Ok(()));
    }

    #[test]
    fn a_bold_lead_on_each_item_of_a_list_is_accepted() {
        let list = "- Nora: quiere irse del puerto.\n- Iris: teme quedarse sola.";
        let marked = "- **Nora**: quiere irse del puerto.\n- **Iris**: teme quedarse sola.";
        assert_eq!(marks_only(list, marked), Ok(()));
        let numbered = "1. Nora decide.\n2. [ ] Iris calla.";
        let marked = "1. **Nora** decide.\n2. [ ] **Iris** calla.";
        assert_eq!(marks_only(numbered, marked), Ok(()));
    }

    #[test]
    fn a_changed_word_is_refused() {
        let changed = "**La marea manda en el puerto**. Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, changed), Err(MarksRefusal::TextChanged));
    }

    #[test]
    fn a_removed_sentence_is_refused() {
        let shorter = "**La marea manda en el pueblo**.";
        assert_eq!(marks_only(PLAIN, shorter), Err(MarksRefusal::TextChanged));
    }

    #[test]
    fn a_changed_quote_is_refused() {
        let quoted = "Nora dijo «la radio funciona» y nadie contestó.";
        let changed = "**Nora** dijo \"la radio funciona\" y nadie contestó.";
        assert_eq!(marks_only(quoted, changed), Err(MarksRefusal::TextChanged));
    }

    #[test]
    fn a_stray_extra_space_is_refused() {
        let spaced = "**La marea manda en el pueblo**.  Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, spaced), Err(MarksRefusal::TextChanged));
        let doubled = "La marea manda en el pueblo  (decidido). Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, doubled), Err(MarksRefusal::TextChanged));
        let trailing = format!("{PLAIN} ");
        assert_eq!(marks_only(PLAIN, &trailing), Err(MarksRefusal::TextChanged));
    }

    #[test]
    fn a_changed_line_break_is_refused() {
        let two = "Nora decide.\nIris calla.";
        assert_eq!(
            marks_only(two, "**Nora** decide. Iris calla."),
            Err(MarksRefusal::TextChanged)
        );
    }

    #[test]
    fn bold_anywhere_but_at_the_start_and_other_markers_are_refused() {
        let inside = "La marea manda en el **pueblo**. Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, inside), Err(MarksRefusal::TextChanged));
        let italic = "*La marea manda en el pueblo*. Nadie sale cuando sube.";
        assert_eq!(marks_only(PLAIN, italic), Err(MarksRefusal::TextChanged));
        let other = format!("{PLAIN} (decidido por la IA)");
        assert_eq!(marks_only(PLAIN, &other), Err(MarksRefusal::TextChanged));
        let capital = format!("{PLAIN} (Decidido)");
        assert_eq!(marks_only(PLAIN, &capital), Err(MarksRefusal::TextChanged));
    }

    #[test]
    fn the_same_block_proposes_nothing() {
        assert_eq!(marks_only(PLAIN, PLAIN), Err(MarksRefusal::Unchanged));
    }

    #[test]
    fn a_mark_the_block_had_may_move_but_not_go() {
        let marked = "Nora se queda (decidido). Iris se va.";
        let moved = "**Nora** se queda. Iris se va (decidido).";
        assert_eq!(marks_only(marked, moved), Ok(()));
        let gone = "**Nora** se queda. Iris se va.";
        assert_eq!(marks_only(marked, gone), Err(MarksRefusal::MarkRemoved));
        let bold = "**Nora** se queda.";
        assert_eq!(
            marks_only(bold, "Nora se queda (decidido)."),
            Err(MarksRefusal::MarkRemoved)
        );
    }

    #[test]
    fn the_marks_come_out_and_the_words_stay() {
        assert_eq!(
            without_view_marks("- **Nora** se queda (decidido).\n- Iris se va."),
            "- Nora se queda.\n- Iris se va."
        );
    }

    #[test]
    fn a_block_with_a_mark_says_so_in_its_short_or_long_form() {
        assert!(has_view_marks("**Nora** se queda."));
        assert!(has_view_marks("Nora se queda (decidido)."));
        assert!(has_view_marks(
            "Nora se queda (decidido por ella el 12 de diciembre)."
        ));
        assert!(has_view_marks("- Iris se va.\n- **Nora** se queda."));
        assert!(!has_view_marks(PLAIN));
        assert!(!has_view_marks("Nora **se queda**."));
    }
}
