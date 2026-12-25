//! The HTML file of a part: its blocks, ready to paste on a website.

use crate::publishing::escape_html;
use crate::{OutputBlock, Run};

/// The HTML file of a part: its blocks, ready to paste on a website.
#[must_use]
pub fn html_output(blocks: &[OutputBlock]) -> String {
    html_output_with_cover(blocks, None)
}

/// The HTML file of a part with its header image at the top, when it has one.
#[must_use]
pub fn html_output_with_cover(blocks: &[OutputBlock], cover: Option<&super::CoverImage>) -> String {
    let mut html = String::from(
        "<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n",
    );
    if let Some(cover) = cover {
        html.push_str(&super::cover::html_image(cover));
    }
    for block in blocks {
        write_block(block, &mut html);
    }
    html.push_str("</body>\n</html>\n");
    html
}

fn write_block(block: &OutputBlock, html: &mut String) {
    match block {
        OutputBlock::Rule => html.push_str("<hr>\n"),
        OutputBlock::Paragraph(runs) => write_element("p", runs, html),
        OutputBlock::Heading { level, runs } => {
            write_element(&format!("h{}", (*level).clamp(1, 6)), runs, html);
        }
        OutputBlock::Quote(blocks) => {
            html.push_str("<blockquote>\n");
            for inner in blocks {
                write_block(inner, html);
            }
            html.push_str("</blockquote>\n");
        }
        OutputBlock::List {
            ordered,
            start,
            items,
        } => write_list(*ordered, *start, items, html),
        OutputBlock::Table { header, rows } => write_table(header, rows, html),
        OutputBlock::Code(text) => {
            html.push_str("<pre><code>");
            escape_code(text, html);
            html.push_str("</code></pre>\n");
        }
    }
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

fn write_list(ordered: bool, start: u32, items: &[Vec<OutputBlock>], html: &mut String) {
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
            write_block(block, html);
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
