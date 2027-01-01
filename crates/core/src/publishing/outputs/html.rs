//! The HTML file of a part: its blocks, ready to paste on a website.

use crate::publishing::outputs::OutputBlock;
use crate::publishing::outputs::chart::{drawing, svg};
use crate::publishing::outputs::picture::{PictureData, Pictures, base64};
use crate::publishing::outputs::verse_lines;
use crate::text::inline::Run;

/// A change of scene as words: a line drawn with `<hr>` is dropped by the sites that take a part pasted.
pub(crate) const STARS_HTML: &str = "<p style=\"text-align:center\">***</p>";

/// The HTML file of a part: its blocks, ready to paste on a website.
#[must_use]
pub fn html_output(blocks: &[OutputBlock]) -> String {
    html_output_with(blocks, &Pictures::new())
}

/// The same file with the pictures it names inside it.
#[must_use]
pub fn html_output_with(blocks: &[OutputBlock], pictures: &Pictures) -> String {
    let mut html = String::from(
        "<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n",
    );
    for block in blocks {
        write_block(block, pictures, &mut html);
    }
    html.push_str("</body>\n</html>\n");
    html
}

fn write_quote(blocks: &[OutputBlock], pictures: &Pictures, html: &mut String) {
    html.push_str("<blockquote>\n");
    for inner in blocks {
        write_block(inner, pictures, html);
    }
    html.push_str("</blockquote>\n");
}

pub(super) fn write_block(block: &OutputBlock, pictures: &Pictures, html: &mut String) {
    match block {
        OutputBlock::Picture { path, alt } => write_picture(pictures.get(path), alt, html),
        OutputBlock::Chart(text) => write_chart(text, html),
        OutputBlock::Stars | OutputBlock::Rule => write_break(block, html),
        OutputBlock::Paragraph(runs) => write_element("p", runs, html),
        OutputBlock::Heading { level, runs } => {
            write_element(&format!("h{}", (*level).clamp(1, 6)), runs, html);
        }
        OutputBlock::Quote(blocks) => write_quote(blocks, pictures, html),
        OutputBlock::List {
            ordered,
            start,
            items,
        } => write_list(*ordered, *start, items, pictures, html),
        OutputBlock::Table { header, rows } => write_table(header, rows, html),
        OutputBlock::Verse(runs) => write_verse(runs, html),
        OutputBlock::Code(text) => write_code(text, html),
    }
}

/// A change of scene keeps its asterisks where the page is pasted; any other division is a line.
fn write_break(block: &OutputBlock, html: &mut String) {
    let stars = matches!(block, OutputBlock::Stars);
    html.push_str(if stars { STARS_HTML } else { "<hr>" });
    html.push('\n');
}

fn write_code(text: &str, html: &mut String) {
    html.push_str("<pre><code>");
    escape_code(text, html);
    html.push_str("</code></pre>\n");
}

/// A stanza: a line of its own for each verse, so that what is pasted keeps them, and one too wide
/// folds with an indent.
fn write_verse(runs: &[Run], html: &mut String) {
    html.push_str("<div class=\"verse\" style=\"margin:1em 0\">\n");
    for line in verse_lines(runs) {
        html.push_str("<div style=\"padding-left:2em;text-indent:-2em;white-space:pre-wrap\">");
        if line.is_empty() {
            html.push_str("<br>");
        }
        write_runs(&line, html);
        html.push_str("</div>\n");
    }
    html.push_str("</div>\n");
}

fn write_element(tag: &str, runs: &[Run], html: &mut String) {
    write_inline(tag, runs, html);
    html.push('\n');
}

fn write_inline(tag: &str, runs: &[Run], html: &mut String) {
    html.push_str(&format!("<{tag}>"));
    write_runs(runs, html);
    html.push_str(&format!("</{tag}>"));
}

/// A picture inside the file; one whose bytes are not there leaves what is said of it.
fn write_picture(picture: Option<&PictureData>, alt: &str, html: &mut String) {
    let Some(picture) = picture else {
        if !alt.is_empty() {
            write_element("p", &[Run::plain(alt)], html);
        }
        return;
    };
    html.push_str(&format!(
        "<p><img src=\"data:{};base64,{}\" alt=\"",
        picture.kind.mime(),
        base64(&picture.data)
    ));
    escape_attribute(alt, html);
    html.push_str("\" style=\"max-width:100%\"></p>\n");
}

fn write_chart(text: &str, html: &mut String) {
    match drawing(text) {
        Some(drawing) => html.push_str(&svg(&drawing, escaped)),
        None => {
            html.push_str("<pre><code>");
            escape_code(text, html);
            html.push_str("</code></pre>\n");
        }
    }
}

fn escaped(text: &str) -> String {
    let mut html = String::new();
    escape_html(text, &mut html);
    html
}

fn write_list(
    ordered: bool,
    start: u32,
    items: &[Vec<OutputBlock>],
    pictures: &Pictures,
    html: &mut String,
) {
    let tag = if ordered { "ol" } else { "ul" };
    if ordered && start != 1 {
        html.push_str(&format!("<ol start=\"{start}\">\n"));
    } else {
        html.push_str(&format!("<{tag}>\n"));
    }
    for item in items {
        html.push_str("<li>");
        let rest = match item.split_first() {
            Some((OutputBlock::Paragraph(runs), rest)) => {
                write_runs(runs, html);
                rest
            }
            _ => item.as_slice(),
        };
        if !rest.is_empty() {
            html.push('\n');
        }
        for block in rest {
            write_block(block, pictures, html);
        }
        html.push_str("</li>\n");
    }
    html.push_str(&format!("</{tag}>\n"));
}

fn write_table(header: &[Vec<Run>], rows: &[Vec<Vec<Run>>], html: &mut String) {
    html.push_str("<table>\n<thead>\n");
    write_row("th", header, html);
    html.push_str("</thead>\n<tbody>\n");
    for row in rows {
        write_row("td", row, html);
    }
    html.push_str("</tbody>\n</table>\n");
}

fn write_row(cell: &str, cells: &[Vec<Run>], html: &mut String) {
    html.push_str("<tr>");
    for runs in cells {
        write_inline(cell, runs, html);
    }
    html.push_str("</tr>\n");
}

/// Runs of text with their marks: a link outside, then bold, italic, strike-through and code inside.
fn write_runs(runs: &[Run], html: &mut String) {
    for run in runs {
        let link = run.link.as_deref().filter(|url| is_safe(url));
        if let Some(url) = link {
            html.push_str("<a href=\"");
            escape_attribute(url, html);
            html.push_str("\">");
        }
        let marks = [
            (run.bold, "strong"),
            (run.italic, "em"),
            (run.strike, "s"),
            (run.code, "code"),
        ];
        for (on, tag) in marks {
            if on {
                html.push_str(&format!("<{tag}>"));
            }
        }
        escape_html(&run.text, html);
        for (on, tag) in marks.iter().rev() {
            if *on {
                html.push_str(&format!("</{tag}>"));
            }
        }
        if link.is_some() {
            html.push_str("</a>");
        }
    }
}

/// Whether a link goes where a reader expects: the web or a mail address, never a script.
pub(super) fn is_safe(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|scheme| url.starts_with(scheme))
}

fn escape_attribute(text: &str, html: &mut String) {
    for ch in text.trim().chars() {
        match ch {
            '&' => html.push_str("&amp;"),
            '"' => html.push_str("&quot;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            _ => html.push(ch),
        }
    }
}

/// Code keeps its line breaks and its spaces: only what HTML reads as markup is escaped.
fn escape_code(text: &str, html: &mut String) {
    for ch in text.chars() {
        match ch {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '\r' => {}
            _ => html.push(ch),
        }
    }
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
