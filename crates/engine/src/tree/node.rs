//! A branch as it was found on disk, or archived, and what it says of itself.

use std::path::PathBuf;

use vivarium_core::{Document, Gender, NodeType, Status};

use crate::tree::payload::NodeStatus;

/// The type of a branch whose file names none: a group when it holds others, a text when it does not. It is what the
/// author reads, on the screen and in the name of a version, so it is in her language.
pub(super) fn untyped(group: bool) -> NodeType {
    let (label, noun, plural) = if group {
        ("Grupo", "grupo", "grupos")
    } else {
        ("Texto", "texto", "textos")
    };
    NodeType {
        label: label.to_owned(),
        noun: noun.to_owned(),
        plural: plural.to_owned(),
        gender: Gender::Masculine,
        ..NodeType::generic("")
    }
}

/// A branch found on disk.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub(crate) id: String,
    pub(crate) parent: Option<usize>,
    pub(crate) depth: u32,
    /// Its type: the kit's, or a generic one that shows the id its file says.
    pub(crate) level: NodeType,
    /// The type its file says, or the one the kit recognizes it as at read time (an eve written before
    /// types): empty when it says none.
    pub(crate) stored_level: String,
    /// Whether it has a type of its own, known or not.
    pub(crate) typed: bool,
    pub(crate) order: Option<u32>,
    /// Its number, when its type numbers: counted from where it stands, or the one it kept when it
    /// was published.
    pub(crate) number: Option<u32>,
    /// The number of the branch it is counted inside, when the work writes numbers as «3.2».
    pub(crate) within: Option<String>,
    /// Whether its file holds no text yet.
    pub(crate) blank: bool,
    /// The title the author gave it: its name, a title of its own or a label of its own.
    pub(crate) title: Option<String>,
    /// What the navigator and every view call it: its number and title, or what its type generates.
    pub(crate) label: String,
    pub(crate) saved_status: Option<Status>,
    /// Whether what it says is settled ([`Status::is_firm`]); in a work that comes out together, also a
    /// branch with no text of its own whose branches all are.
    pub(crate) firm: bool,
    pub(crate) shown: Option<NodeStatus>,
    pub(crate) planned: Option<String>,
    /// The day it was published, from its front matter.
    pub(crate) published_on: Option<String>,
    pub(crate) dir: Option<PathBuf>,
    /// The name the author gave it (`x-vivarium-name`).
    pub(crate) name: Option<String>,
    /// What its front matter says: the pieces its title and number come from.
    pub(crate) written: Written,
    /// A folder with no `branch.md`: a generic group the tree shows as it is. Its file is made the
    /// first time something has to be written in it (a name, a type, an order), and it never moves.
    pub(crate) headless: bool,
}

/// What a branch file made for a folder that had none holds, before anything is written in it.
pub(crate) const HEADLESS_FILE: &str = "---\ntype: Branch\n---\n";

/// The words and numbers a branch's front matter holds, before the tree decides what they mean.
#[derive(Debug, Clone, Default)]
pub(crate) struct Written {
    pub(crate) title: Option<String>,
    pub(crate) label: Option<String>,
    pub(crate) number: Option<u32>,
}

impl Node {
    /// The branch's text read as its type is written: line by line when it is verse.
    pub(crate) fn document(&self, source: String) -> Document {
        Document::parse_as(source, self.level.verse)
    }

    /// How a location beside a mention names it: «Cap. 3», «(II)», or its title when it has no number.
    pub(crate) fn compact_label(&self) -> String {
        match self.number {
            Some(number) => self.level.compact_label_for(number),
            None => self.label.clone(),
        }
    }

    /// Whether its text is published.
    pub(crate) fn published(&self) -> bool {
        self.saved_status == Some(Status::Stable)
    }

    /// Whether it is behind the author: approved, scheduled or published.
    pub(crate) fn done(&self) -> bool {
        matches!(
            self.saved_status,
            Some(Status::Approved | Status::Scheduled | Status::Stable)
        )
    }

    /// Whether it is published and numbered: its place cannot change without changing a label that
    /// readers already have.
    pub(crate) fn fixed(&self) -> bool {
        self.published() && self.level.numbered()
    }

    /// The number as it is written, apart from its title: «7», «II».
    pub(crate) fn number_text(&self) -> Option<String> {
        self.number.map(|number| {
            let own = self.level.number_text(number);
            match &self.within {
                Some(within) => format!("{within}.{own}"),
                None => own,
            }
        })
    }

    /// «3.2», the number that already says which branch holds it: all a narrow place needs.
    pub(crate) fn dotted_number(&self) -> Option<String> {
        self.within.as_ref().and_then(|_| self.number_text())
    }

    /// Its level and its number, for a branch with no title: «Parte (II)», «Tema 2.1».
    pub(super) fn numbered_label(&self, number: u32) -> String {
        match self.within {
            Some(_) => format!(
                "{} {}",
                self.level.label,
                self.number_text().unwrap_or_default()
            ),
            None => self.level.label_for(number),
        }
    }

    /// How a button or a heading says it in a sentence: the label its type generates in lower case («parte
    /// (II)», «capítulo 7»), then its title between quotes, without the type a title of its own may begin
    /// with («víspera «Marta»» for «Víspera · Marta»).
    pub(crate) fn spoken(&self) -> String {
        let named = match self.number {
            Some(number) => {
                let label = self.numbered_label(number);
                let mut chars = label.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_lowercase().chain(chars).collect()
                })
            }
            None => self.level.noun.clone(),
        };
        match &self.title {
            Some(title) => format!("{named} «{}»", self.without_type(title)),
            None => named,
        }
    }

    /// A title without the label of its type at its start, when more follows it.
    fn without_type<'a>(&self, title: &'a str) -> &'a str {
        title
            .strip_prefix(self.level.label.as_str())
            .and_then(|rest| rest.trim_start().strip_prefix('·'))
            .map(str::trim)
            .filter(|rest| self.typed && !rest.is_empty())
            .unwrap_or(title)
    }

    /// How a sentence names it: its type's noun and number, then its title between quotes.
    pub(crate) fn reference(&self) -> String {
        let named = match self.number_text() {
            Some(number) => format!("{} {number}", self.level.noun),
            None => self.level.noun.clone(),
        };
        match &self.title {
            Some(title) => format!("{named} «{title}»"),
            None => named,
        }
    }
}

/// A branch the author archived: its file stays where it is, out of the tree.
#[derive(Debug, Clone)]
pub(crate) struct Archived {
    pub(crate) id: String,
    pub(crate) level: NodeType,
    pub(crate) label: String,
    pub(crate) name: Option<String>,
    pub(crate) archived_on: Option<String>,
    pub(crate) container: bool,
}
