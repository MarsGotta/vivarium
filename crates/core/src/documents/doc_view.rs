//! What a document of the work is drawn from (P19). The document stays the author's text: Vivarium reads a few
//! forms in it, block by block, and draws them as cards. A name in bold at the start of a paragraph, a status
//! marker («(decidido)», «(decidido por … el …)», «(propuesta)», «se guarda para el final»), a root or a part
//! («8 (II)») and a date («14 de noviembre», «14 nov»). Every word comes from the kit, in the work's language.
//!
//! Blocks are numbered as the editor's block edits number them: the position of each block in the parsed
//! document, whose ids the editor and the engine share. The two changes a view makes to one paragraph
//! (deciding a proposal, discarding a paragraph) keep every byte outside it.

mod edits;
mod forms;
mod guide;
mod outline;
mod outline_write;
mod tone;
mod zeed;

#[cfg(test)]
mod guide_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tone_tests;

pub use edits::{ViewEditError, decide, decided_marker, discard};
pub(crate) use forms::capitalized;
pub use guide::{
    GuideChecklist, GuideExample, GuideItem, GuideParts, GuideQuote, PracticeMark, PracticeTrace,
    SettledItem, ToDo, guide_parts, log_entries, practice_trace, settle, table_entries,
    toggle_task,
};
pub use outline::{
    BranchLine, KeptLine, OutlinePremise, OutlineRule, OutlineRules, OutlineSummary, OutlineText,
    ThreadEntry, ThreadMark, TurningLine, lead_narrator, outline_sections, outline_text, plan_item,
};
pub use outline_write::{
    day_words, insert_block, move_block, remove_bare_heading, remove_block, renumber_references,
    replace_when, reword_block, set_line_body, set_line_narrator, swap_sections, write_thread,
};
pub use tone::{
    DIAL_SCALE, NeverRule, ToneDial, ToneHead, ToneList, ToneParts, ToneQuote, dials_end,
    is_example, never_rule, set_dial, tone_parts,
};
pub use zeed::{
    DecisionState, Saying, ZeedDecision, ZeedParts, ZeedPerson, ZeedQuestion, ZeedSwap,
    decided_titles, zeed_parts,
};

use std::collections::BTreeSet;

use crate::language::mentions::MentionNames;
use crate::text::document::{BlockKind, Document};
use crate::text::inline::Run;
use crate::text::rich::Node;

/// The words a kit gives the views of its documents, in the work's language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewWords {
    /// What a decided paragraph says in its marker («decidido»); the first is the one «Decidir» writes.
    pub decided: Vec<String>,
    /// What a proposal says in its marker («propuesta»).
    pub proposed: Vec<String>,
    /// What a paragraph says of what is kept for the end («se guarda para el final»).
    pub kept_for_end: Vec<String>,
    /// The words that may join what is kept to the thing kept («es», «son»), left out of the card.
    pub joiners: Vec<String>,
    /// The word before who decided («por»).
    pub by: Vec<String>,
    /// The word before the day of a decision («el»); the first is the one «Decidir» writes.
    pub on: Vec<String>,
    /// The word between a day, its month and its year («de»).
    pub of: String,
    /// The twelve months, January first.
    pub months: Vec<String>,
    /// What the Semilla's own paragraphs open with.
    pub zeed: ZeedWords,
    /// What the Tono's own paragraphs open with: its dials, its examples and its two lists.
    pub tone: ToneWords,
    /// What the practice guide's own paragraphs open with.
    pub guide: GuideWords,
    /// What the Escaleta's own paragraphs say.
    pub outline: OutlineWords,
}

/// The words of the Escaleta's own paragraphs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutlineWords {
    /// The bold word the line that says when a station happens opens with («Cuándo»); ask [`Self::when_word`].
    pub when: String,
    /// A reading rule that names a turning point of a line holds one of these («giro», «punto de giro»); the part
    /// it names, with the line, gets a key in the Recorrido.
    pub turning: Vec<String>,
    /// The heading the author's threads are listed under («Hilos»).
    pub threads: Vec<String>,
    /// What a thread does at a station, from the lightest to the key moment («asoma», «pesa», «momento clave»).
    pub marks: Vec<String>,
    /// The days of the week, Sunday first, so that a day written with its weekday keeps saying the right one.
    pub weekdays: Vec<String>,
}

impl OutlineWords {
    /// The kit's word for the line that says when, or «Cuándo» when it says none.
    #[must_use]
    pub fn when_word(&self) -> &str {
        if self.when.is_empty() {
            "Cuándo"
        } else {
            &self.when
        }
    }
}

/// The words of the Tono's own paragraphs (DocTono).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToneWords {
    /// The dials, in the order the view draws them: a paragraph whose bold lead is a dial's name is that dial's.
    pub dials: Vec<DialWords>,
    /// A paragraph right after a head's that opens with one of these in bold is the head's example («Ejemplo»).
    pub example: Vec<String>,
    /// The lead or heading over the list of what the text does («Sí»).
    pub yes: Vec<String>,
    /// The lead or heading over the list of what it never does («Nunca»).
    pub never: Vec<String>,
    /// The heading over the sentences of the work the author keeps as how it sounds («Así suena»).
    pub quoted: Vec<String>,
    /// The deterministic checks a «nunca» rule may name, each with the words that name it.
    pub checks: Vec<(NeverRule, Vec<String>)>,
}

/// One dial of the Tono: its name and its two ends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialWords {
    /// Its name, as the view titles it and the paragraph's lead writes it («Distancia»).
    pub name: String,
    /// The end at 0 («Dentro de la cabeza»).
    pub low: String,
    /// The end at the top of the scale («Desde fuera»).
    pub high: String,
}

/// The words of the practice guide's own paragraphs (DocGuia).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuideWords {
    /// The heading over what the author practises now («Ahora»).
    pub now: Vec<String>,
    /// The word before the day an item is practised from («desde»).
    pub since: Vec<String>,
    /// The lead of the example of how it is not done («Así no»).
    pub not: Vec<String>,
    /// The lead of the example of how it is done («Así sí»).
    pub so: Vec<String>,
    /// The first word of the marker of what is settled («asentado»); the first is the one «Dar por asentado» writes.
    pub settled: Vec<String>,
    /// The heading over what is settled («Lo que ya tienes»); the first is the one written when the guide has none.
    pub have: Vec<String>,
    /// The heading or lead over the list to look at before publishing («Antes de publicar»).
    pub before: Vec<String>,
    /// The word before the first day of a range («del»).
    pub from: String,
    /// The word before its last day («al»).
    pub to: String,
}

/// The words of the Semilla's own paragraphs: its title, its premise, its question and its people.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZeedWords {
    /// A bold lead that names the work's title opens with one («Título»).
    pub title: Vec<String>,
    /// A bold lead that names the premise holds one («Premisa»).
    pub premise: Vec<String>,
    /// A bold lead or a heading that names the question holds one («pregunta»).
    pub question: Vec<String>,
    /// A sentence that says where the question is answered opens with one («Se contesta»).
    pub answered: Vec<String>,
    /// A sentence that says what someone wants opens with one («Quiere»).
    pub wants: Vec<String>,
    /// A sentence that says what someone fears opens with one («Teme», «Le cuesta»).
    pub fears: Vec<String>,
    /// A paragraph among the people that says how they stood in an earlier season opens with one followed by a number
    /// («En la temporada 1 era al revés»): it is the sign between the two people.
    pub swap: Vec<String>,
    /// A heading over the paragraphs that each say one of the people the work is for («Para quién»): then
    /// they need no root.
    pub audience: Vec<String>,
}

/// A day as the text writes it: the year only when it says one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    /// The year, when the text says it.
    pub year: Option<u16>,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month.
    pub day: u8,
}

/// What a paragraph's status marker says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    /// «(decidido)», with who decided and when, when the marker says it.
    Decided {
        /// Who decided, as the marker names them.
        by: Option<String>,
        /// When.
        on: Option<Day>,
    },
    /// «(propuesta)».
    Proposed,
}

/// What a block is, for a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A paragraph of prose.
    Paragraph,
    /// A heading, with its level.
    Heading(u8),
    /// A list, quote, table, code block or a block the editor cannot model.
    Other,
}

/// One block of a document as a view reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewBlock {
    /// Its position in the document: the block edits' numbering.
    pub index: usize,
    /// The id the editor and the engine give it.
    pub id: String,
    /// What it is.
    pub shape: Shape,
    /// The text it shows, without marks: a paragraph's or a heading's words, another block's source.
    pub text: String,
    /// The name in bold at the start of a paragraph, without its closing point or colon and without its marker.
    pub lead: Option<String>,
    /// The root the lead names, when the whole lead is the name of one root.
    pub lead_root: Option<String>,
    /// A paragraph's text after its lead, with its marker taken out.
    pub body: Vec<Run>,
    /// Its status marker.
    pub mark: Option<Mark>,
    /// What the paragraph keeps for the end, when it says so: the words after «se guarda para el final».
    pub kept: Option<String>,
    /// The days it names, in order.
    pub dates: Vec<Day>,
    /// The parts it names («8 (II)»), as written.
    pub parts: Vec<String>,
    /// The roots it names, in order, each once.
    pub mentions: Vec<String>,
    /// The heading it stands under, by index.
    pub section: Option<usize>,
}

/// Reads every block of a document with the forms the views draw from. `names` matches the work's roots.
#[must_use]
pub fn view_blocks(document: &Document, words: &ViewWords, names: &MentionNames) -> Vec<ViewBlock> {
    let mut section = None;
    let mut read = Vec::with_capacity(document.blocks().len());
    for (index, block) in document.blocks().iter().enumerate() {
        let mut view = match block.kind {
            BlockKind::Paragraph => paragraph(index, &document.runs_of(block), words, names),
            BlockKind::Rich => match document.rich_of(block) {
                Some(Node::Heading { level, text, .. }) => heading(index, level, &text.runs),
                _ => other(index, document.text_of(block)),
            },
            BlockKind::Fixed { .. } => other(index, document.text_of(block)),
        };
        block.id.clone_into(&mut view.id);
        view.section = section;
        if matches!(view.shape, Shape::Heading(_)) {
            section = Some(index);
        }
        read.push(view);
    }
    read
}

fn plain(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

fn empty(index: usize, shape: Shape, text: String) -> ViewBlock {
    ViewBlock {
        index,
        id: String::new(),
        shape,
        text,
        lead: None,
        lead_root: None,
        body: Vec::new(),
        mark: None,
        kept: None,
        dates: Vec::new(),
        parts: Vec::new(),
        mentions: Vec::new(),
        section: None,
    }
}

fn heading(index: usize, level: u8, runs: &[Run]) -> ViewBlock {
    empty(index, Shape::Heading(level), plain(runs).trim().to_owned())
}

fn other(index: usize, source: &str) -> ViewBlock {
    empty(index, Shape::Other, source.to_owned())
}

fn paragraph(index: usize, runs: &[Run], words: &ViewWords, names: &MentionNames) -> ViewBlock {
    let text = plain(runs);
    let mut view = empty(index, Shape::Paragraph, text.clone());
    let (lead, body) = match forms::split_lead(runs) {
        Some((lead, body)) => (Some(lead), body),
        None => (None, runs.to_vec()),
    };
    let (lead, lead_mark) = lead.map_or((None, None), |lead| forms::read_lead(&lead, words));
    let (body, body_mark) = forms::take_mark(&body, words);
    view.mark = lead_mark.or(body_mark);
    view.kept = forms::kept(lead.as_deref(), &plain(&body), words);
    view.lead_root = lead
        .as_deref()
        .and_then(|lead| forms::whole_root(lead, names));
    view.lead = lead;
    view.body = body;
    view.dates = forms::dates(&text, words);
    view.parts = forms::parts(&text);
    view.mentions = forms::mentions(&text, names);
    view
}

/// The blocks a view did not use, in order. A heading goes with them when its section has nothing under it or holds
/// one of them, so that a note keeps the heading it was written under.
#[must_use]
pub fn notes_of(blocks: &[ViewBlock], used: &BTreeSet<usize>) -> Vec<usize> {
    let noted = |block: &ViewBlock| {
        !matches!(block.shape, Shape::Heading(_)) && !used.contains(&block.index)
    };
    blocks
        .iter()
        .filter(|block| match block.shape {
            Shape::Heading(_) => {
                let mut section = blocks
                    .iter()
                    .filter(|other| other.section == Some(block.index))
                    .peekable();
                section.peek().is_none() || section.any(noted)
            }
            _ => noted(block),
        })
        .map(|block| block.index)
        .collect()
}
