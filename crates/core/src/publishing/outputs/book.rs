//! The files of a whole work (P27): its title and author, an index and its texts in order. The
//! index of the HTML links to each heading; the index of the PDF says its page.

use super::html::write_block;
use super::pdf::{Line, Pages, block_lines, bold_runs, file_of, paragraph_lines, set_last_gap};
use crate::publishing::outputs::OutputBlock;
use crate::publishing::outputs::escape_html;
use crate::publishing::outputs::picture::Pictures;
use crate::text::inline::Run;

/// A heading of the work and the text under it; a level that only gathers others has no text.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookPart {
    /// How deep it stands: 0 for the ones at the top.
    pub depth: u8,
    pub title: String,
    pub blocks: Vec<OutputBlock>,
}

/// A whole work as it goes out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Book {
    /// The title and, when the author asked for them, who wrote it.
    pub front: Option<(String, Option<String>)>,
    /// The heading of the index, when the files carry one.
    pub index: Option<String>,
    pub parts: Vec<BookPart>,
}

fn escaped(text: &str) -> String {
    let mut html = String::new();
    escape_html(text, &mut html);
    html
}

fn level(depth: u8) -> u8 {
    depth.saturating_add(2).min(6)
}

/// The HTML file of a whole work.
#[must_use]
pub fn html_book(book: &Book, pictures: &Pictures) -> String {
    let mut html = String::from(
        "<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n",
    );
    if let Some((title, by)) = &book.front {
        html.push_str(&format!("<h1>{}</h1>\n", escaped(title)));
        if let Some(by) = by {
            html.push_str(&format!("<p>{}</p>\n", escaped(by)));
        }
    }
    if let Some(index) = &book.index {
        html_index(index, &book.parts, &mut html);
    }
    for (at, part) in book.parts.iter().enumerate() {
        let level = level(part.depth);
        let title = escaped(&part.title);
        html.push_str(&format!("<h{level} id=\"t{at}\">{title}</h{level}>\n"));
        for block in &part.blocks {
            write_block(block, pictures, &mut html);
        }
    }
    html.push_str("</body>\n</html>\n");
    html
}

fn html_index(index: &str, parts: &[BookPart], html: &mut String) {
    html.push_str(&format!(
        "<nav>\n<h2>{}</h2>\n<ul style=\"list-style:none;padding:0\">\n",
        escaped(index)
    ));
    for (at, part) in parts.iter().enumerate() {
        html.push_str(&format!(
            "<li style=\"margin-left:{}em\"><a href=\"#t{at}\">{}</a></li>\n",
            part.depth,
            escaped(&part.title)
        ));
    }
    html.push_str("</ul>\n</nav>\n");
}

const GAP: f64 = 10.0;

fn heading(pages: &mut Pages, runs: &[Run], indent: f64) {
    let mut lines = paragraph_lines(&bold_runs(runs), indent, 0.0);
    set_last_gap(&mut lines, GAP);
    for line in lines {
        pages.place(line);
    }
}

/// The pages of the texts, and the page each heading landed on, counted from their first.
fn body(parts: &[BookPart], pictures: &Pictures) -> (Pages, Vec<usize>) {
    let mut pages = Pages::new();
    let mut at = Vec::new();
    for part in parts {
        heading(&mut pages, &[Run::plain(&part.title)], 0.0);
        at.push(pages.page());
        for block in &part.blocks {
            let mut lines = block_lines(block, 0.0, pictures);
            set_last_gap(&mut lines, super::pdf::PARAGRAPH_GAP);
            for line in lines {
                pages.place(line);
            }
        }
    }
    (pages, at)
}

/// The pages before the texts, saying for each entry of the index the page `numbers` gives it.
fn front(book: &Book, numbers: &[usize]) -> Pages {
    let mut pages = Pages::new();
    if let Some((title, by)) = &book.front {
        heading(&mut pages, &[Run::plain(title)], 0.0);
        if let Some(by) = by {
            heading(&mut pages, &[Run::plain(by)], 0.0);
        }
    }
    let Some(index) = &book.index else {
        return pages;
    };
    heading(&mut pages, &[Run::plain(index)], 0.0);
    for (part, number) in book.parts.iter().zip(numbers) {
        let indent = f64::from(part.depth) * 12.0;
        let entry = format!("{}  ·  {number}", part.title);
        let lines: Vec<Line> = paragraph_lines(&[Run::plain(&entry)], indent, 12.0);
        for line in lines {
            pages.place(line);
        }
    }
    pages
}

/// The PDF file of a whole work. It holds no date, so the same work always gives the same bytes.
#[must_use]
pub fn pdf_book(book: &Book, pictures: &Pictures) -> Vec<u8> {
    let (body, landed) = body(&book.parts, pictures);
    let has_front = book.front.is_some() || book.index.is_some();
    if !has_front {
        return file_of(&body.done, pictures);
    }
    // The front is laid out twice: first to know how many pages it takes.
    let before = front(book, &landed).done.len();
    let numbers: Vec<usize> = landed.iter().map(|page| page + before + 1).collect();
    let mut pages = front(book, &numbers).done;
    pages.extend(body.done);
    file_of(&pages, pictures)
}
