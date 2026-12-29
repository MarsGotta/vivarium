//! Whatever the editor holds can be saved. A block the author can make there, with lines still empty
//! or with words that look like Markdown, never keeps the rest of the text from being written, and no
//! word of it is left out.

use vivarium_core::{
    Align, Document, Edit, EditError, Item, List, ListKind, Quiet, RichNode, RichText, Run, Table,
};

const SOURCE: &str = "---\ntype: Branch\n---\n\nAntes.\n\nDespués.\n";

/// What a line of the editor may say, the marks of Markdown typed as words among them.
const WORDS: [&str; 17] = [
    "",
    "",
    "",
    "Lena",
    "el faro",
    "- dos",
    "-",
    "1. uno",
    "# tres",
    "> cita",
    "[ ] tarea",
    "[!TIP]",
    "* * *",
    "---",
    "===",
    "| a | b |",
    "```",
];

/// A small generator with a seed, so that a failure can be repeated.
struct Dice(u64);

impl Dice {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % 1_000_003).unwrap_or_default() % sides
    }

    fn words(&mut self) -> &'static str {
        WORDS[self.roll(WORDS.len())]
    }

    fn text(&mut self) -> RichText {
        let mut run = Run::plain(self.words());
        run.bold = self.roll(6) == 0;
        RichText::new(if run.text.is_empty() {
            Vec::new()
        } else {
            vec![run]
        })
    }

    fn code(&mut self) -> RichNode {
        RichNode::Code {
            info: String::new(),
            text: ["", "sea ancha", "```"][self.roll(3)].to_owned(),
            style: Quiet::default(),
        }
    }

    /// What a list item holds under its first line, or what a quote or a folding block holds.
    fn inside(&mut self, depth: usize) -> Vec<RichNode> {
        (0..=self.roll(3))
            .map(|_| match self.roll(if depth > 2 { 4 } else { 7 }) {
                0..=2 => RichNode::Paragraph(self.text()),
                3 => self.code(),
                4 => self.quote(depth + 1),
                _ => self.list(depth + 1),
            })
            .collect()
    }

    fn quote(&mut self, depth: usize) -> RichNode {
        RichNode::Quote {
            notice: (self.roll(3) == 0).then(|| "NOTE".to_owned()),
            content: self.inside(depth),
            style: Quiet::default(),
        }
    }

    fn item(&mut self, kind: ListKind, depth: usize) -> Item {
        let mut content = vec![RichNode::Paragraph(self.text())];
        if depth < 3 && self.roll(3) == 0 {
            content.extend(self.inside(depth));
        }
        Item {
            checked: (kind == ListKind::Task).then(|| self.roll(2) == 0),
            content,
            style: Quiet::default(),
        }
    }

    fn list(&mut self, depth: usize) -> RichNode {
        let kind = [ListKind::Bullet, ListKind::Ordered, ListKind::Task][self.roll(3)];
        RichNode::List(List {
            kind,
            start: 1,
            items: (0..=self.roll(3)).map(|_| self.item(kind, depth)).collect(),
            style: Quiet::default(),
        })
    }

    fn table(&mut self) -> RichNode {
        let columns = 1 + self.roll(3);
        let row = |dice: &mut Self| (0..columns).map(|_| dice.text()).collect::<Vec<_>>();
        RichNode::Table(Table {
            align: vec![Align::None; columns],
            header: row(self),
            rows: (0..self.roll(3)).map(|_| row(self)).collect(),
            style: Quiet::default(),
        })
    }

    fn block(&mut self) -> RichNode {
        match self.roll(8) {
            0 | 1 => self.quote(0),
            2 => RichNode::Details {
                summary: RichText::new(vec![Run::plain(self.words())]),
                content: self.inside(0),
                style: Quiet::default(),
            },
            3 => self.table(),
            4 => RichNode::Heading {
                level: 2,
                text: self.text(),
                style: Quiet::default(),
            },
            _ => self.list(0),
        }
    }
}

/// The letters a block shows, in order: the marks of Markdown and the numbers of a list are not words.
fn letters(node: &RichNode, out: &mut String) {
    let mut say = |text: &RichText| text.runs.iter().for_each(|run| out.push_str(&run.text));
    match node {
        RichNode::Paragraph(text) | RichNode::Verse(text) | RichNode::Heading { text, .. } => {
            say(text);
        }
        RichNode::Table(table) => table
            .header
            .iter()
            .chain(table.rows.iter().flatten())
            .for_each(say),
        RichNode::Code { text, .. } => out.push_str(text),
        RichNode::List(list) => list
            .items
            .iter()
            .flat_map(|item| &item.content)
            .for_each(|node| letters(node, out)),
        RichNode::Quote { content, .. } => content.iter().for_each(|node| letters(node, out)),
        RichNode::Details {
            summary, content, ..
        } => {
            say(summary);
            content.iter().for_each(|node| letters(node, out));
        }
    }
}

fn only_letters(text: &str) -> String {
    text.chars().filter(|c| c.is_alphabetic()).collect()
}

/// The text with `node` between its two paragraphs, as the editor sends it at every save.
fn edits(node: &RichNode) -> [Edit; 3] {
    let said = |id: &str, text: &str| Edit::Paragraph {
        id: id.to_owned(),
        runs: vec![Run::plain(text)],
    };
    let block = Edit::Rich {
        id: "b".to_owned(),
        node: node.clone(),
    };
    [said("a", "Antes."), block, said("c", "Después.")]
}

/// What the file says of the block between the two paragraphs.
fn between(document: &Document) -> String {
    let body = document.source().replace("---\ntype: Branch\n---\n", "");
    let body = body
        .replace("<details>", "")
        .replace("</details>", "")
        .replace("<summary>", "")
        .replace("</summary>", "")
        .replace("[!NOTE]", "")
        .replace("[x]", "")
        .replace("&gt;", ">");
    let body = body.trim();
    let body = body.strip_prefix("Antes.").unwrap_or(body);
    only_letters(body.strip_suffix("Después.").unwrap_or(body))
}

fn saves(document: &Document, node: &RichNode) -> Result<Document, String> {
    let done = document
        .compose(&edits(node))
        .map_err(|error| format!("{error:?} for {node:?}"))?;
    let mut shown = String::new();
    letters(node, &mut shown);
    if only_letters(&shown) != between(&done) {
        return Err(format!("{node:?} is written as {:?}", done.source()));
    }
    Ok(done)
}

#[test]
fn every_block_the_editor_holds_is_saved_with_all_its_words() -> Result<(), String> {
    let seeds =
        std::env::var("VIVARIUM_SEEDS").map_or(4_000, |count| count.parse().unwrap_or(4_000));
    for seed in 1..=seeds {
        let mut dice = Dice::new(seed);
        let mut document = Document::parse(SOURCE.to_owned());
        for step in 0..3 {
            let node = dice.block();
            document = saves(&document, &node)
                .map_err(|fault| format!("seed {seed}, step {step}: {fault}"))?;
            let again = saves(&document, &node)?;
            assert_eq!(
                again.source(),
                document.source(),
                "seed {seed}, step {step}: saving again moves nothing"
            );
        }
    }
    Ok(())
}

fn bullets(lines: &[&str]) -> RichNode {
    let item = |line: &&str| Item {
        checked: None,
        content: vec![paragraph(line)],
        style: Quiet::default(),
    };
    RichNode::List(List {
        kind: ListKind::Bullet,
        start: 1,
        items: lines.iter().map(item).collect(),
        style: Quiet::default(),
    })
}

fn paragraph(line: &str) -> RichNode {
    RichNode::Paragraph(RichText::new(if line.is_empty() {
        Vec::new()
    } else {
        vec![Run::plain(line)]
    }))
}

fn body_with(document: &Document, node: &RichNode) -> Result<String, EditError> {
    let saved = document.compose(&edits(node))?;
    Ok(saved.source().replace("---\ntype: Branch\n---\n\n", ""))
}

#[test]
fn an_item_still_empty_is_its_mark_and_a_list_with_nothing_in_it_is_not_written()
-> Result<(), EditError> {
    let document = Document::parse(SOURCE.to_owned());
    assert_eq!(
        body_with(&document, &bullets(&["uno", ""]))?,
        "Antes.\n\n- uno\n-\n\nDespués.\n"
    );
    assert_eq!(
        body_with(&document, &bullets(&["", "dos"]))?,
        "Antes.\n\n-\n- dos\n\nDespués.\n"
    );
    assert_eq!(
        body_with(&document, &bullets(&[""]))?,
        "Antes.\n\nDespués.\n"
    );
    let written = document.compose(&edits(&bullets(&["uno"])))?;
    assert_eq!(
        body_with(&written, &bullets(&[""]))?,
        "Antes.\n\nDespués.\n"
    );
    Ok(())
}

#[test]
fn the_empty_line_enter_opens_in_a_quote_waits_for_its_words() -> Result<(), EditError> {
    let document = Document::parse(SOURCE.to_owned());
    let quote = |lines: &[&str]| RichNode::Quote {
        notice: None,
        content: lines.iter().map(|line| paragraph(line)).collect(),
        style: Quiet::default(),
    };
    assert_eq!(
        body_with(&document, &quote(&["uno", ""]))?,
        "Antes.\n\n> uno\n\nDespués.\n"
    );
    assert_eq!(
        body_with(&document, &quote(&["uno", "dos"]))?,
        "Antes.\n\n> uno\n>\n> dos\n\nDespués.\n"
    );
    Ok(())
}

#[test]
fn a_file_with_an_empty_item_opens_as_a_list_and_keeps_its_bytes() -> Result<(), EditError> {
    let source = "- uno\n-\n- tres\n";
    let document = Document::parse(source.to_owned());
    let held: Vec<Edit> = document
        .blocks()
        .iter()
        .map(|block| document.unchanged_edit(block))
        .collect();
    assert!(
        matches!(&held[..], [Edit::Rich { node, .. }] if *node == bullets(&["uno", "", "tres"]))
    );
    assert_eq!(document.compose(&held)?.source(), source);
    Ok(())
}
