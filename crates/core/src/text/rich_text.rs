//! The words a rich block shows, line by line: a heading, each paragraph of a list item or a quote, each
//! cell of a table. Mentions, norm rules and comments mark these words where the editor draws them, so
//! every one of them reads a block the same way: the texts in the order the editor shows them, joined by
//! one line break, measured in UTF-16 code units. Code is not prose and has no line.

use crate::base::offsets::byte_at_utf16;
use crate::text::inline::Run;
use crate::text::rich::{List, Node, Table, Text};

/// Every text of a block in the order the editor shows them.
pub(crate) fn texts(node: &Node) -> Vec<&Text> {
    let mut out = Vec::new();
    collect(node, &mut out);
    out
}

fn collect<'a>(node: &'a Node, out: &mut Vec<&'a Text>) {
    match node {
        Node::Paragraph(text) | Node::Verse(text) | Node::Heading { text, .. } => out.push(text),
        Node::List(List { items, .. }) => {
            for item in items {
                item.content.iter().for_each(|child| collect(child, out));
            }
        }
        Node::Quote { content, .. } => content.iter().for_each(|child| collect(child, out)),
        Node::Details {
            summary, content, ..
        } => {
            out.push(summary);
            content.iter().for_each(|child| collect(child, out));
        }
        Node::Table(Table { header, rows, .. }) => {
            out.extend(header);
            out.extend(rows.iter().flatten());
        }
        Node::Code { .. } => {}
    }
}

/// The same texts, to be changed.
pub(crate) fn texts_mut(node: &mut Node) -> Vec<&mut Text> {
    let mut out = Vec::new();
    collect_mut(node, &mut out);
    out
}

fn collect_mut<'a>(node: &'a mut Node, out: &mut Vec<&'a mut Text>) {
    match node {
        Node::Paragraph(text) | Node::Verse(text) | Node::Heading { text, .. } => out.push(text),
        Node::List(List { items, .. }) => {
            for item in items {
                item.content
                    .iter_mut()
                    .for_each(|child| collect_mut(child, out));
            }
        }
        Node::Quote { content, .. } => content.iter_mut().for_each(|child| collect_mut(child, out)),
        Node::Details {
            summary, content, ..
        } => {
            out.push(summary);
            content.iter_mut().for_each(|child| collect_mut(child, out));
        }
        Node::Table(Table { header, rows, .. }) => {
            out.extend(header.iter_mut());
            out.extend(rows.iter_mut().flatten());
        }
        Node::Code { .. } => {}
    }
}

/// The words of one text.
pub(crate) fn shown(text: &Text) -> String {
    text.runs.iter().map(|run| run.text.as_str()).collect()
}

/// The lines of a block: one per text.
#[must_use]
pub(crate) fn lines(node: &Node) -> Vec<String> {
    texts(node).into_iter().map(shown).collect()
}

/// Puts `with` in place of the words between two UTF-16 offsets of a text. The new words take the
/// marks of the words they replace; a range that crosses runs merges them into the first.
pub(crate) fn replace(text: &mut Text, start: usize, end: usize, with: &str) -> bool {
    let whole = shown(text);
    let (Some(from), Some(to)) = (byte_at_utf16(&whole, start), byte_at_utf16(&whole, end)) else {
        return false;
    };
    if from > to {
        return false;
    }
    text.runs = replaced(&text.runs, (from, to), with);
    true
}

/// The runs with the bytes `from..to` of their words replaced.
fn replaced(runs: &[Run], (from, to): (usize, usize), with: &str) -> Vec<Run> {
    let mut at = 0;
    let mut placed = false;
    let mut out: Vec<Run> = Vec::with_capacity(runs.len() + 1);
    for run in runs {
        let run_from = at;
        at += run.text.len();
        let mut kept = run.clone();
        if !placed && run_from <= from && from < at {
            placed = true;
            kept.text = format!(
                "{}{with}{}",
                &run.text[..from - run_from],
                after(run, run_from, to)
            );
        } else if placed && run_from < to {
            kept.text = after(run, run_from, to).to_owned();
        }
        out.push(kept);
    }
    if !placed {
        // The words end the text: they join the last run, or stand alone when there is none.
        match out.last_mut() {
            Some(last) => last.text.push_str(with),
            None => out.push(Run::plain(with)),
        }
    }
    out.retain(|run| !run.text.is_empty());
    out
}

/// What a run keeps after the byte `to` of the whole text, when the run starts at `run_from`.
fn after(run: &Run, run_from: usize, to: usize) -> &str {
    run.text.get(to.saturating_sub(run_from)..).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::document::Document;

    fn node(markdown: &str) -> Result<Node, String> {
        let document = Document::parse(markdown.to_owned());
        let block = document.blocks().first().ok_or("no block")?;
        document
            .rich_of(block)
            .ok_or_else(|| "not a rich block".to_owned())
    }

    fn heading(markdown: &str) -> Result<Text, String> {
        match node(markdown)? {
            Node::Heading { text, .. } => Ok(text),
            _ => Err("not a heading".to_owned()),
        }
    }

    #[test]
    fn a_heading_a_list_a_quote_and_a_table_read_line_by_line() -> Result<(), String> {
        assert_eq!(lines(&node("## La marea\n")?), ["La marea"]);
        assert_eq!(
            lines(&node("- Iris sube\n  - Theo baja\n- Nora\n")?),
            ["Iris sube", "Theo baja", "Nora"]
        );
        assert_eq!(lines(&node("> Una\n>\n> Dos\n")?), ["Una", "Dos"]);
        assert_eq!(
            lines(&node(
                "| Quién | Dónde |\n|---|---|\n| Iris | **Faro** |\n"
            )?),
            ["Quién", "Dónde", "Iris", "Faro"]
        );
        assert!(lines(&node("```\ncódigo\n```\n")?).is_empty());
        Ok(())
    }

    #[test]
    fn replacing_words_keeps_the_marks_of_the_words_replaced() -> Result<(), String> {
        let mut text = heading("# Un **gran** faro\n")?;
        assert!(replace(&mut text, 3, 7, "mayor"));
        assert_eq!(shown(&text), "Un mayor faro");
        assert!(text.runs.iter().any(|run| run.bold && run.text == "mayor"));
        assert!(!replace(&mut text, 50, 51, "x"));
        Ok(())
    }

    #[test]
    fn replacing_across_two_runs_merges_them_into_the_first() -> Result<(), String> {
        let mut text = heading("# Un **gran** faro\n")?;
        assert!(replace(&mut text, 1, 8, "n "));
        assert_eq!(shown(&text), "Un faro");
        Ok(())
    }

    #[test]
    fn words_added_at_the_end_join_the_last_run() -> Result<(), String> {
        let mut text = heading("# Un faro\n")?;
        assert!(replace(&mut text, 7, 7, "s"));
        assert_eq!(shown(&text), "Un faros");
        Ok(())
    }
}
