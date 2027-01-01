//! Whatever the editor holds can be saved, and is what the file gives back when it is opened again. A block the
//! author can make there, with lines still empty or with words that look like Markdown, never keeps the rest of
//! the text from being written, and no word of it is left out.

use vivarium_core::{
    Align, BlockKind, Document, Edit, EditError, Item, List, ListKind, Quiet, RichNode, RichText,
    Run, Table,
};

const SOURCE: &str = "---\ntype: Branch\n---\n\nAntes.\n\nDespués.\n";

/// A text in prose with what the editor shows as it is and blocks with no blank line between them.
const PROSE: &str = "---\ntype: Branch\n---\n\nAntes.\n\n  Sangría.\n\n- uno\n- dos\n\n* * *\n\n[^1]: nota\n\n    código\n\nUn texto.\n- sal\n- velas\n# Título\nOtro.\n\nDespués.\n";

const POEM: &str =
    "---\ntype: Branch\n---\n\nAntes  \ndel mar.\n\n  Sangría\n      y más\n\n* * *\n\nDespués.\n";

/// A text with no header and rules, any of which may come to stand first.
const HEADLESS: &str = "Antes.\n\n---\n\nUn texto.\n\n---\n\nDespués.\n";

/// A text whose last block is code the file never closes.
const OPEN: &str = "Antes.\n\n```\nuna\n";

/// What a stretch of a line may say: the marks of Markdown typed as words, with tabs and spaces at the ends.
const WORDS: [&str; 45] = [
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
    " ",
    "pan ",
    "  velas  ",
    "nota #",
    "#",
    "a|b",
    "|",
    "\tsal",
    "     brea",
    "--",
    "~~~",
    "\\",
    "uno\\",
    "a\\|b",
    "a]b",
    "¡Ven!",
    "1.",
    "+ dos",
    "`a`",
    "<br>",
    "<!-- nota",
    "</details>",
    "[^1]: nota",
    "mar\t",
    "\u{a0}",
    "\u{a0}- uno",
    "\u{a0}\u{a0}~~~",
    "\u{2003}# uno",
];

/// Where a link may lead.
const ADDRESSES: [&str; 5] = ["https://faro.test", "a b", "a)b", "a<b>", ""];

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

    fn run(&mut self) -> Run {
        let mut run = Run::plain(self.words());
        run.bold = self.roll(6) == 0;
        run.italic = self.roll(9) == 0;
        run.strike = self.roll(15) == 0;
        run.code = self.roll(9) == 0;
        let address = (self.roll(12) == 0).then(|| ADDRESSES[self.roll(ADDRESSES.len())]);
        run.link = address.map(str::to_owned);
        run
    }

    fn runs(&mut self) -> Vec<Run> {
        let mut runs: Vec<Run> = (0..[1, 1, 2, 3][self.roll(4)])
            .map(|_| self.run())
            .collect();
        runs.retain(|run| !run.text.is_empty());
        runs
    }

    fn text(&mut self) -> RichText {
        RichText::new(self.runs())
    }

    /// The lines of a stanza, or of several with a blank line between them.
    fn lines(&mut self) -> Vec<Run> {
        let mut runs = self.runs();
        for _ in 0..self.roll(4) {
            runs.push(Run::plain("\n"));
            runs.extend(self.runs());
        }
        runs
    }

    fn verse(&mut self) -> RichNode {
        RichNode::Verse(RichText::new(self.lines()))
    }

    fn code(&mut self) -> RichNode {
        let text = [
            "",
            "sea ancha",
            "```",
            "~~~\n```\n",
            "\tsal\n\n\t\n    y mar",
            "- a\n\n  b",
            "</details>",
        ];
        RichNode::Code {
            info: ["", "rust", " a` "][self.roll(3)].to_owned(),
            text: text[self.roll(text.len())].to_owned(),
            style: Quiet::default(),
        }
    }

    fn heading(&mut self) -> RichNode {
        RichNode::Heading {
            level: [1, 2, 6][self.roll(3)],
            text: self.text(),
            style: Quiet::default(),
        }
    }

    /// What a list item holds under its first line, or what a quote or a folding block holds.
    fn inside(&mut self, depth: usize) -> Vec<RichNode> {
        (0..=self.roll(3))
            .map(|_| match self.roll(if depth > 2 { 8 } else { 13 }) {
                0..=3 => RichNode::Paragraph(self.text()),
                4 => self.code(),
                5 => self.heading(),
                6 => self.table(),
                7 => self.verse(),
                8 => self.details(depth + 1),
                9 | 10 => self.quote(depth + 1),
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

    fn details(&mut self, depth: usize) -> RichNode {
        RichNode::Details {
            summary: RichText::new(vec![Run::plain(self.words())]),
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
        let start = [1, 3][self.roll(2)];
        RichNode::List(List {
            kind,
            start: if kind == ListKind::Ordered { start } else { 1 },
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
        match self.roll(10) {
            0 | 1 => self.quote(0),
            2 => self.details(0),
            3 => self.table(),
            4 => self.heading(),
            5 => self.code(),
            6 => self.verse(),
            _ => self.list(0),
        }
    }

    /// A block, or a paragraph: in a poem, of as many lines as the author likes.
    fn edit(&mut self, id: String, verse: bool) -> Edit {
        match self.roll(3) {
            0 if verse => Edit::Paragraph {
                id,
                runs: self.lines(),
            },
            0 => Edit::Paragraph {
                id,
                runs: self.runs(),
            },
            _ => Edit::Rich {
                id,
                node: self.block(),
            },
        }
    }

    /// What the editor holds after the author has worked on it a little more: blocks that stay, change, go or are
    /// new. One the editor cannot touch goes only when the author says so.
    fn work(&mut self, held: &[Edit], step: usize, verse: bool) -> Vec<Edit> {
        let mut now = Vec::new();
        for edit in held {
            if self.roll(5) == 0 {
                now.push(self.edit(format!("n{step}-{}", now.len()), verse));
            }
            match (self.roll(8), edit) {
                (0, Edit::Fixed { id, .. }) => now.push(Edit::Removed { id: id.clone() }),
                (0, _) => {}
                (1, Edit::Paragraph { id, .. } | Edit::Rich { id, .. }) => {
                    now.push(self.edit(id.clone(), verse));
                }
                _ => now.push(edit.clone()),
            }
        }
        if self.roll(3) == 0 {
            now.push(self.edit(format!("n{step}-{}", now.len()), verse));
        }
        now
    }
}

/// The words of a text without the spaces at its ends, which show nothing.
fn words(text: &RichText) -> String {
    said(&text.runs).trim_matches([' ', '\t']).to_owned()
}

/// What a block shows, with the blocks it holds and no marks. A line or a quote with nothing in it yet shows
/// nothing.
fn shown(node: &RichNode) -> String {
    match node {
        RichNode::Paragraph(text) | RichNode::Verse(text) => lines_shown(&text.runs).concat(),
        RichNode::Heading { level, text, .. } => format!("h{level}{:?} ", words(text)),
        RichNode::Code { info, text, .. } => {
            format!("code{:?}{text:?} ", info.replace('`', "").trim())
        }
        RichNode::Table(table) => {
            let rows = std::iter::once(&table.header).chain(&table.rows);
            let rows: Vec<Vec<String>> = rows.map(|row| row.iter().map(words).collect()).collect();
            format!("table{rows:?} ")
        }
        RichNode::Quote {
            notice, content, ..
        } => said_in(&format!("quote{notice:?}"), content, notice.is_some()),
        RichNode::Details {
            summary, content, ..
        } => said_in(&format!("details{:?}", words(summary)), content, true),
        RichNode::List(list) => {
            let item = |item: &Item| {
                said_in(
                    &format!("{:?}", item.checked),
                    &item.content,
                    item.checked.is_some(),
                )
            };
            let items: String = list.items.iter().map(item).collect();
            if items.is_empty() {
                items
            } else {
                format!("{:?}{}[{items}] ", list.kind, list.start)
            }
        }
    }
}

/// What a block that holds others shows: nothing when they show nothing, unless it `stays` all the same.
fn said_in(name: &str, content: &[RichNode], stays: bool) -> String {
    let holds: String = content.iter().map(shown).collect();
    if holds.is_empty() && !stays {
        return holds;
    }
    format!("{name}({holds}) ")
}

/// What a paragraph shows in a text in prose, or each stanza of a verse: one line alone may be either, and four spaces
/// before a first line would make code of it.
fn lines_shown(runs: &[Run]) -> Vec<String> {
    let shown = |stanza: String| {
        let kind = if stanza.contains('\n') { "verse" } else { "p" };
        format!("{kind}{:?} ", stanza.trim_start_matches([' ', '\t']))
    };
    stanzas(runs).into_iter().map(shown).collect()
}

/// The stanzas a text of verse holds: a line with nothing in it parts two. The spaces that end a line show nothing.
fn stanzas(runs: &[Run]) -> Vec<String> {
    let text = said(runs);
    let lines = text
        .split('\n')
        .map(|line| line.trim_end_matches([' ', '\t']));
    let lines: Vec<&str> = lines.collect();
    lines
        .split(|line| line.is_empty())
        .filter(|stanza| !stanza.is_empty())
        .map(|stanza| stanza.join("\n"))
        .collect()
}

/// What each block of the text shows, in order.
fn text_shown(edits: &[Edit], verse: bool) -> Vec<String> {
    let blocks = edits.iter().flat_map(|edit| match edit {
        Edit::Paragraph { runs, .. }
        | Edit::Rich {
            node: RichNode::Verse(RichText { runs, .. }),
            ..
        } => {
            if verse {
                stanzas(runs)
            } else {
                lines_shown(runs)
            }
        }
        Edit::Rich { node, .. } => vec![shown(node)],
        Edit::Fixed { text, .. } => vec![format!("as it is {text:?}")],
        _ => Vec::new(),
    });
    blocks.filter(|block| !block.is_empty()).collect()
}

/// The blocks of a document as the editor holds them on opening it.
fn opened(document: &Document) -> Vec<Edit> {
    let blocks = document.blocks().iter();
    blocks.map(|block| document.unchanged_edit(block)).collect()
}

/// Saves what the editor holds, or says what is wrong: it is refused, the file does not give it back, or saving
/// the same again moves something.
fn saves(document: &Document, held: &[Edit]) -> Result<Document, String> {
    let verse = document.is_verse();
    let want = text_shown(held, verse);
    let done = document
        .compose(held)
        .map_err(|error| format!("{error:?} for {want:#?}"))?;
    let got = text_shown(&opened(&document.reread(done.source().to_owned())), verse);
    if got != want {
        return Err(format!(
            "{want:#?} is written as {:?} and read as {got:#?}",
            done.source()
        ));
    }
    let same: Vec<Edit> = held
        .iter()
        .filter(|edit| !matches!(edit, Edit::Removed { .. }))
        .cloned()
        .collect();
    match done.compose(&same) {
        Ok(again) if again.source() == done.source() => Ok(done),
        again => Err(format!("{:?} is saved again as {again:?}", done.source())),
    }
}

/// The author works on a text, saves it three times and now and then opens it again in between.
fn author_works(seed: u64) -> Result<(), String> {
    let mut dice = Dice::new(seed);
    let of = dice.roll(6);
    let verse = of == 0;
    let source = match of {
        0 => POEM.to_owned(),
        1 => OPEN.to_owned(),
        2 => PROSE.replace('\n', "\r\n"),
        _ => PROSE.to_owned(),
    };
    works_on(dice, Document::parse_as(source, verse))
}

/// The work of [`author_works`] on `document`.
fn works_on(mut dice: Dice, mut document: Document) -> Result<(), String> {
    let verse = document.is_verse();
    let mut held = opened(&document);
    for step in 0..3 {
        held = dice.work(&held, step, verse);
        document = saves(&document, &held).map_err(|fault| format!("step {step}: {fault}"))?;
        held.retain(|edit| !matches!(edit, Edit::Removed { .. }));
        if dice.roll(2) == 0 {
            document = document.reread(document.source().to_owned());
            held = opened(&document);
        }
    }
    Ok(())
}

/// Writing these afresh cannot keep the marks on `[`, and writing over what that gives can.
#[test]
fn marks_that_only_the_next_save_could_write_are_written_at_once() {
    let marked = |text: &str, [bold, italic, strike]: [bool; 3]| Run {
        bold,
        italic,
        strike,
        ..Run::plain(text)
    };
    let runs = vec![
        marked("1. uno", [true, false, false]),
        marked("a|b", [false, true, true]),
        marked("[!TIP]", [true, true, false]),
    ];
    let node = RichNode::Paragraph(RichText::new(runs));
    let saved = saves(&Document::parse(SOURCE.to_owned()), &edits(&node));
    assert_eq!(saved.err(), None);
}

/// A link or a code span over a space alone is written as nothing, and the block under it still has the list above.
#[test]
fn a_block_under_one_written_as_nothing_is_not_read_into_the_list_above() {
    let linked = Run {
        link: Some("a".to_owned()),
        ..Run::plain(" ")
    };
    let verse = RichNode::Verse(RichText::new(vec![linked.clone()]));
    let id = "a".to_owned();
    for empty in [
        Edit::Paragraph {
            id: id.clone(),
            runs: vec![linked],
        },
        Edit::Rich { id, node: verse },
    ] {
        let document = Document::parse("- uno\n- dos\n".to_owned());
        let mut held = opened(&document);
        held.push(empty);
        held.push(Edit::Paragraph {
            id: "b".to_owned(),
            runs: vec![Run::plain("  Tres")],
        });
        let saved = saves(&document, &held).map(|saved| saved.source().to_owned());
        assert_eq!(saved.as_deref(), Ok("- uno\n- dos\n\n<!-- -->\n\n  Tres\n"));
    }
}

#[test]
fn what_the_editor_holds_is_saved_and_is_what_the_file_gives_back() {
    // A seed takes some 20 ms in a debug build: 4,000 would hold the run for over a minute, so it
    // tries 1,000. VIVARIUM_SEEDS asks for more, as after a change of how a block is written.
    let seeds =
        std::env::var("VIVARIUM_SEEDS").map_or(1_000, |count| count.parse().unwrap_or(1_000));
    for seed in 1..=seeds {
        let fault = author_works(seed).err().unwrap_or_default();
        assert!(fault.is_empty(), "seed {seed}: {fault}");
    }
}

#[test]
fn a_text_with_no_header_is_never_saved_as_if_it_had_one() {
    for seed in 1..=300 {
        let document = Document::parse(HEADLESS.to_owned());
        let fault = works_on(Dice::new(seed), document)
            .err()
            .unwrap_or_default();
        assert!(fault.is_empty(), "seed {seed}: {fault}");
    }
}

/// The text with `node` between its two paragraphs, as the editor sends it at every save.
fn edits(node: &RichNode) -> [Edit; 3] {
    let said = |id: &str, text: &str| Edit::Paragraph {
        id: id.to_owned(),
        runs: vec![Run::plain(text)],
    };
    let id = "b".to_owned();
    let block = match node {
        RichNode::Paragraph(text) => Edit::Paragraph {
            id,
            runs: text.runs.clone(),
        },
        node => Edit::Rich {
            id,
            node: node.clone(),
        },
    };
    [said("a", "Antes."), block, said("c", "Después.")]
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
fn a_space_left_at_the_end_of_a_text_does_not_stop_the_save() -> Result<(), EditError> {
    let text = |words: &str| RichText::new(vec![Run::plain(words)]);
    let heading = |words: &str| RichNode::Heading {
        level: 1,
        text: text(words),
        style: Quiet::default(),
    };
    let quote = RichNode::Quote {
        notice: None,
        content: vec![paragraph(" uno "), paragraph(" ")],
        style: Quiet::default(),
    };
    let fold = RichNode::Details {
        summary: text("Más "),
        content: vec![paragraph("uno ")],
        style: Quiet::default(),
    };
    let table = RichNode::Table(Table {
        align: vec![Align::None; 2],
        header: vec![text("Día "), text(" ")],
        rows: Vec::new(),
        style: Quiet::default(),
    });
    let document = Document::parse(SOURCE.to_owned());
    for (node, written) in [
        (
            bullets(&["Comprar pan ", "Leche"]),
            "- Comprar pan\n- Leche\n\n",
        ),
        (bullets(&[" ", "Leche "]), "-\n- Leche\n\n"),
        (bullets(&[" "]), ""),
        (heading("Título "), "# Título\n\n"),
        (heading("Nota #"), "# Nota \\#\n\n"),
        (quote, "> uno\n\n"),
        (
            fold,
            "<details>\n<summary>Más</summary>\n\nuno\n\n</details>\n\n",
        ),
        (table, "| Día |  |\n| --- | --- |\n\n"),
        (paragraph(" "), ""),
    ] {
        let body = body_with(&document, &node)?;
        assert_eq!(body, format!("Antes.\n\n{written}Después.\n"), "{node:?}");
    }
    Ok(())
}

#[test]
fn a_mark_no_file_can_say_inside_a_block_does_not_stop_the_save() -> Result<(), EditError> {
    let text = RichText::new(vec![
        Run {
            italic: true,
            ..Run::plain("Una ")
        },
        Run::plain("frase"),
    ]);
    let table = RichNode::Table(Table {
        align: vec![Align::None],
        header: vec![text.clone()],
        rows: Vec::new(),
        style: Quiet::default(),
    });
    let heading = RichNode::Heading {
        level: 2,
        text: text.clone(),
        style: Quiet::default(),
    };
    let quote = RichNode::Quote {
        notice: None,
        content: vec![RichNode::Paragraph(text)],
        style: Quiet::default(),
    };
    let document = Document::parse(SOURCE.to_owned());
    for (node, written) in [
        (table, "| *Una* frase |\n| --- |"),
        (heading, "## *Una* frase"),
        (quote, "> *Una* frase"),
    ] {
        let body = body_with(&document, &node)?;
        assert_eq!(body, format!("Antes.\n\n{written}\n\nDespués.\n"));
    }
    Ok(())
}

#[test]
fn a_block_nested_deeper_than_a_file_can_hold_keeps_its_words() -> Result<(), EditError> {
    let mut quote = paragraph("uno");
    for _ in 0..40 {
        quote = RichNode::Quote {
            notice: None,
            content: vec![quote],
            style: Quiet::default(),
        };
    }
    let document = Document::parse(SOURCE.to_owned());
    let held = edits(&quote);
    let saved = document.compose(&held)?;
    let again = document.reread(saved.source().to_owned());
    assert_eq!(again.blocks()[1].kind, BlockKind::Rich);
    assert!(again.text_of(&again.blocks()[1]).ends_with("> uno"));
    assert_eq!(saved.compose(&held)?.source(), saved.source());
    Ok(())
}

#[test]
fn a_paragraph_that_opens_with_a_tab_or_four_spaces_is_text() -> Result<(), EditError> {
    let document = Document::parse(SOURCE.to_owned());
    for typed in ["\tHola.", "    Hola.", "  \t Hola. "] {
        let body = body_with(&document, &paragraph(typed))?;
        assert_eq!(body, "Antes.\n\nHola.\n\nDespués.\n", "{typed:?}");
    }
    let body = body_with(&document, &paragraph("  Hola. "))?;
    assert_eq!(body, "Antes.\n\n  Hola. \n\nDespués.\n");
    Ok(())
}

#[test]
fn a_space_typed_at_the_end_of_an_item_of_the_file_moves_no_byte_of_it() -> Result<(), EditError> {
    let source = "*   uno\n*   dos\n";
    let document = Document::parse(source.to_owned());
    let edit = Edit::Rich {
        id: document.blocks()[0].id.clone(),
        node: bullets(&["uno", "dos "]),
    };
    assert_eq!(document.compose(&[edit])?.source(), source);
    Ok(())
}

#[test]
fn a_list_of_one_line_is_not_read_as_dialogue_and_takes_the_hyphen_when_it_grows()
-> Result<(), EditError> {
    let document = Document::parse(SOURCE.to_owned());
    let one = document.compose(&edits(&bullets(&["El muelle"])))?;
    assert_eq!(
        body_with(&document, &bullets(&["El muelle"]))?,
        "Antes.\n\n* El muelle\n\nDespués.\n"
    );
    assert_eq!(
        body_with(&one, &bullets(&["El muelle", "El faro"]))?,
        "Antes.\n\n- El muelle\n- El faro\n\nDespués.\n"
    );
    Ok(())
}

#[test]
fn an_item_that_says_only_two_hyphens_is_not_read_as_a_scene_break() -> Result<(), EditError> {
    let document = Document::parse(SOURCE.to_owned());
    let list = bullets(&["--", "dos"]);
    let saved = document.compose(&edits(&list))?;
    assert_eq!(
        body_with(&document, &list)?,
        "Antes.\n\n- \\--\n- dos\n\nDespués.\n"
    );
    let again = document.reread(saved.source().to_owned());
    assert_eq!(again.rich_of(&again.blocks()[1]), Some(list));
    Ok(())
}

#[test]
fn a_list_inside_an_item_is_not_read_as_more_of_its_text() -> Result<(), EditError> {
    let nested = |text: &str, start: u32, under: &str| {
        let RichNode::List(mut inner) = bullets(&[under]) else {
            return bullets(&[]);
        };
        if start != 1 {
            (inner.kind, inner.start) = (ListKind::Ordered, start);
        }
        let mut node = bullets(&[text, "fin"]);
        if let RichNode::List(list) = &mut node {
            list.items[0].content.push(RichNode::List(inner));
        }
        node
    };
    let document = Document::parse(SOURCE.to_owned());
    for (node, written) in [
        (nested("uno", 1, "dos"), "- uno\n  - dos\n- fin"),
        (nested("uno", 3, "dos"), "- uno\n\n  3. dos\n- fin"),
        (nested("|", 1, "|"), "- |\n\n  - |\n- fin"),
    ] {
        let body = body_with(&document, &node)?;
        assert_eq!(body, format!("Antes.\n\n{written}\n\nDespués.\n"));
    }
    Ok(())
}

#[test]
fn an_indented_paragraph_under_a_list_is_kept_out_of_its_last_item() -> Result<(), EditError> {
    let document = Document::parse("Antes.\n\n  Sangría.\n".to_owned());
    let mut held = opened(&document);
    held.insert(
        1,
        Edit::Rich {
            id: "b".to_owned(),
            node: bullets(&["uno", "dos"]),
        },
    );
    let saved = document.compose(&held)?;
    assert_eq!(
        saved.source(),
        "Antes.\n\n- uno\n- dos\n\n<!-- -->\n\n  Sangría.\n"
    );
    assert_eq!(opened(&document.reread(saved.source().to_owned())).len(), 3);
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
    let held = opened(&document);
    assert!(
        matches!(&held[..], [Edit::Rich { node, .. }] if *node == bullets(&["uno", "", "tres"]))
    );
    assert_eq!(document.compose(&held)?.source(), source);
    Ok(())
}

/// What a stretch of a paragraph may say, with spaces and signs at its edges.
const STRETCHES: [&str; 14] = [
    "frase ",
    " frase",
    " frase ",
    " ",
    "Nora",
    ", dijo",
    "¿Vienes?",
    "—No",
    "«sí»",
    "a",
    "*",
    "dos  ",
    "_uno_",
    "3 * 4",
];

fn stretch(dice: &mut Dice) -> Run {
    let mut run = Run::plain(STRETCHES[dice.roll(STRETCHES.len())]);
    run.bold = dice.roll(3) == 0;
    run.italic = dice.roll(3) == 0;
    run.strike = dice.roll(9) == 0;
    run.code = dice.roll(12) == 0;
    if dice.roll(12) == 0 {
        run.link = Some("https://faro.test".to_owned());
    }
    run
}

fn said(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

/// The paragraph as it reads back after `runs` are saved in place of `Antes.` or as a new one.
fn read_back(runs: &[Run], id: Option<&str>) -> Result<Vec<Run>, String> {
    let document = Document::parse(SOURCE.to_owned());
    let edit = Edit::Paragraph {
        id: id.unwrap_or("new").to_owned(),
        runs: runs.to_vec(),
    };
    let saved = document
        .compose(&[edit])
        .map_err(|error| format!("{error}: {runs:?}"))?;
    let body = saved.source().split("---\n\n").nth(1).unwrap_or_default();
    let line = body.split("\n\n").next().unwrap_or_default();
    Ok(vivarium_core::parse_runs(line.trim_end_matches('\n')))
}

#[test]
fn a_paragraph_is_saved_with_all_its_words_wherever_its_marks_begin_and_end() -> Result<(), String>
{
    let first = Document::parse(SOURCE.to_owned()).blocks()[0].id.clone();
    for seed in 1..=20_000 {
        let mut dice = Dice::new(seed);
        let runs: Vec<Run> = (0..=dice.roll(4)).map(|_| stretch(&mut dice)).collect();
        let words = said(&runs);
        if words.trim().is_empty() {
            continue;
        }
        for id in [None, Some(first.as_str())] {
            let again = said(&read_back(&runs, id)?);
            if words.trim() == words {
                assert_eq!(again, words, "{runs:?}");
            } else {
                // A paragraph keeps no blank at its ends: words that bring one are compared without.
                assert_eq!(again.trim(), words.trim(), "{runs:?}");
            }
        }
    }
    Ok(())
}

#[test]
fn a_mark_that_takes_in_the_space_beside_it_is_saved_on_its_words() -> Result<(), String> {
    let italic = |text: &str| Run {
        italic: true,
        ..Run::plain(text)
    };
    let frase = [Run::plain("Una "), italic("frase"), Run::plain(" corta.")];
    for runs in [
        vec![Run::plain("Una "), italic("frase "), Run::plain("corta.")],
        vec![Run::plain("Una"), italic(" frase"), Run::plain(" corta.")],
        vec![Run::plain("Una"), italic(" frase "), Run::plain("corta.")],
    ] {
        assert_eq!(read_back(&runs, None)?, frase);
    }
    // A comma glued to the word before goes out of the italics; the rest stays in them.
    let glued = [
        Run::plain("Nora"),
        italic(", la de siempre"),
        Run::plain("."),
    ];
    let kept = [
        Run::plain("Nora, "),
        italic("la de siempre"),
        Run::plain("."),
    ];
    assert_eq!(read_back(&glued, None)?, kept);
    // Glued to a bold word it goes out as well, and each keeps its own mark.
    let [name, sign, rest, stop] = [
        Run {
            bold: true,
            ..Run::plain("Nora")
        },
        Run::plain(", "),
        italic("la de siempre"),
        Run::plain("."),
    ];
    let glued = [name.clone(), italic(", la de siempre"), stop.clone()];
    assert_eq!(read_back(&glued, None)?, [name, sign, rest, stop]);
    Ok(())
}
