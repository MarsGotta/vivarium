use crate::blocks::fixed_is_prose;
use crate::inline::publishing_runs;
use crate::scenes::{MarkerBlock, marker_block};
use crate::{BlockKind, Document, Run};

const PARAGRAPH: &str = "<p style=\"white-space:break-spaces\">";

/// The two clipboard representations of a saved branch's body.
pub struct PublishingCopy {
    /// Prose with emphasis markers removed and the source's whitespace preserved.
    pub plain: String,
    /// The same prose in HTML, with bold and italic rendered.
    pub html: String,
    /// Reading time rounded to the nearest minute, at 200 words per minute.
    pub minutes: usize,
}

impl Document {
    /// Renders the body of this branch for pasting into a publishing editor.
    #[must_use]
    pub fn publishing_copy(&self) -> PublishingCopy {
        let mut plain = String::new();
        let mut html = String::from("<meta charset=\"utf-8\">");
        let mut previous = self.body_start;
        let mut skip_gap = false;
        for block in self.blocks() {
            if !skip_gap {
                plain.push_str(&self.source()[previous..block.span.start]);
            }
            skip_gap = false;
            let source = self.text_of(block);
            // A scene marker is the author's bookkeeping: what is published carries none.
            let source = match marker_block(block.kind, source) {
                MarkerBlock::Alone => {
                    previous = block.span.end;
                    skip_gap = true;
                    continue;
                }
                MarkerBlock::WithBreak => source.lines().next().unwrap_or_default(),
                MarkerBlock::No => source,
            };
            block_copy(block.kind, source, &mut plain, &mut html);
            previous = block.span.end;
        }
        plain.push_str(&self.source()[previous..]);
        let words = plain
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphanumeric))
            .count();
        let minutes = ((words + 100) / 200).max(1);
        PublishingCopy {
            plain,
            html,
            minutes,
        }
    }
}

/// One block of the body, as plain text and as HTML.
fn block_copy(kind: BlockKind, source: &str, plain: &mut String, html: &mut String) {
    match kind.as_source() {
        BlockKind::Paragraph => paragraph(&publishing_runs(source), plain, html),
        BlockKind::Fixed { rule: true } => {
            plain.push_str(source);
            html.push_str("<hr>");
        }
        BlockKind::Fixed { rule: false } if fixed_is_prose(source) => {
            paragraph(&publishing_runs(source), plain, html);
        }
        BlockKind::Fixed { rule: false } | BlockKind::Rich => {
            plain.push_str(source);
            html.push_str(PARAGRAPH);
            escape_html(source, html);
            html.push_str("</p>");
        }
    }
}

fn paragraph(runs: &[Run], plain: &mut String, html: &mut String) {
    html.push_str(PARAGRAPH);
    for run in runs {
        plain.push_str(&run.text);
        let (open, close) = match (run.bold, run.italic) {
            (true, true) => ("<strong><em>", "</em></strong>"),
            (true, false) => ("<strong>", "</strong>"),
            (false, true) => ("<em>", "</em>"),
            (false, false) => ("", ""),
        };
        html.push_str(open);
        escape_html(&run.text, html);
        html.push_str(close);
    }
    html.push_str("</p>");
}

pub(crate) fn escape_html(text: &str, html: &mut String) {
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' => html.push_str("&#13;"),
            '\n' => html.push_str("<br>"),
            _ => html.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_preserves_unfixed_dialogue_emphasis_and_hard_breaks() {
        let source =
            "---\r\ntype: Branch\r\n---\r\n\r\n- *Espera*\r\n\r\n**Dos  pasos**  \r\ny uno.\r\n";
        let copy = Document::parse(source.to_owned()).publishing_copy();

        assert_eq!(copy.plain, "\r\n- Espera\r\n\r\nDos  pasos  \r\ny uno.\r\n");
        assert_eq!(
            copy.html,
            concat!(
                "<meta charset=\"utf-8\">",
                "<p style=\"white-space:break-spaces\">- <em>Espera</em></p>",
                "<p style=\"white-space:break-spaces\"><strong>Dos  pasos</strong>  <br>y uno.</p>"
            )
        );
    }
}
