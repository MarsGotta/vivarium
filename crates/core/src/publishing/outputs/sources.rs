//! «De dónde sale cada cita» (P27): the line under a quote that links to the material or the canon
//! it was taken from. It is the author's record, so it leaves the quote in every output; a book may
//! list what was cited at its end.

use super::OutputBlock;
use crate::canon::material;
use crate::text::inline::Run;
use crate::text::rich::Node;

/// The folders a quote is taken from.
const FOLDERS: [&str; 2] = [material::FOLDER, "canon"];

/// Whether a link points into the material or the canon of its work.
fn cites(link: &str) -> bool {
    let mut path = link;
    while let Some(rest) = path.strip_prefix("../") {
        path = rest;
    }
    FOLDERS.iter().any(|folder| {
        path.strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Whether a paragraph is nothing but the link to where a quote came from.
fn is_source(runs: &[Run]) -> bool {
    !runs.is_empty()
        && runs
            .iter()
            .all(|run| run.link.as_deref().is_some_and(cites))
}

fn words(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

/// Takes the source line from under every quote and answers what they said, each once, in order.
pub fn take_sources(blocks: &mut [OutputBlock]) -> Vec<String> {
    let mut cited = Vec::new();
    for block in blocks {
        take(block, &mut cited);
    }
    cited
}

fn note(cited: &mut Vec<String>, said: String) {
    if !cited.contains(&said) {
        cited.push(said);
    }
}

fn take(block: &mut OutputBlock, cited: &mut Vec<String>) {
    match block {
        OutputBlock::Quote(content) => {
            content.retain(|inner| match inner {
                OutputBlock::Paragraph(runs) if is_source(runs) => {
                    note(cited, words(runs));
                    false
                }
                _ => true,
            });
            content.iter_mut().for_each(|inner| take(inner, cited));
        }
        OutputBlock::List { items, .. } => {
            for item in items {
                item.iter_mut().for_each(|inner| take(inner, cited));
            }
        }
        _ => {}
    }
}

/// The same block for the clipboard: no quote in it carries its source line.
pub(crate) fn unsourced(node: Node) -> Node {
    match node {
        Node::Quote {
            notice,
            content,
            style,
        } => Node::Quote {
            notice,
            content: content
                .into_iter()
                .filter(|inner| !matches!(inner, Node::Paragraph(text) if is_source(&text.runs)))
                .map(unsourced)
                .collect(),
            style,
        },
        Node::List(mut list) => {
            for item in &mut list.items {
                item.content = std::mem::take(&mut item.content)
                    .into_iter()
                    .map(unsourced)
                    .collect();
            }
            Node::List(list)
        }
        Node::Details {
            summary,
            content,
            style,
        } => Node::Details {
            summary,
            content: content.into_iter().map(unsourced).collect(),
            style,
        },
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::publishing::outputs::html_output;
    use crate::text::document::Document;

    const QUOTED: &str = "Nora abre.\n\n> Dejé la llave en el muelle.\n>\n> [Iris en el faro · 03:21](../../material/2026-01-02-1.md#l0004)\n\n> Otra cita.\n>\n> [Un enlace](https://example.org/material/x.md)\n";

    #[test]
    fn e163_the_source_under_a_quote_leaves_it_and_the_words_stay() {
        let mut blocks = Document::parse(QUOTED.to_owned()).output_blocks();
        assert_eq!(take_sources(&mut blocks), ["Iris en el faro · 03:21"]);
        let html = html_output(&blocks);
        assert!(html.contains("Dejé la llave en el muelle."), "{html}");
        assert!(
            !html.contains("faro") && !html.contains("material/2026"),
            "{html}"
        );
        assert!(
            html.contains("Un enlace"),
            "a link to elsewhere is hers: {html}"
        );
    }

    #[test]
    fn e163_no_quote_keeps_a_source_line_wherever_it_stands() {
        let deep = "- uno\n\n  > Antes.\n  >\n  > [faro](../material/2026-01-02-1.md)\n  >\n  > Y sigue.\n";
        let document = Document::parse(deep.to_owned());
        let mut blocks = document.output_blocks();
        take_sources(&mut blocks);
        assert!(!html_output(&blocks).contains("faro"));
        assert!(!document.publishing_copy().plain.contains("faro"));
    }

    #[test]
    fn e163_the_clipboard_copy_carries_no_source() {
        let copy = Document::parse(QUOTED.to_owned()).publishing_copy();
        assert!(copy.plain.contains("muelle"), "{}", copy.plain);
        assert!(!copy.plain.contains("faro"), "{}", copy.plain);
        assert!(!copy.html.contains("faro"), "{}", copy.html);
    }
}
