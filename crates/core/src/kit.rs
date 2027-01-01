pub(crate) mod species;

use crate::base::numerals::roman;

/// The grammatical gender of a type's noun, which decides «un» or «una», «nuevo» or «nueva».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    /// «episodio», «capítulo».
    Masculine,
    /// «parte».
    Feminine,
}

/// How a type writes its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numerals {
    /// «Capítulo 5».
    Arabic,
    /// «Parte (II)».
    RomanParenthesized,
}

/// What a number counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberingMode {
    /// The type gives no number: its nodes are known by their title.
    #[default]
    None,
    /// The position among the siblings of the same type.
    Siblings,
    /// The count of nodes of the same type that come before it in reading order, in the whole work.
    Work,
}

/// How a type numbers its nodes: an option of the type, never of a depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Numbering {
    /// What the number counts.
    pub mode: NumberingMode,
    /// How the number is written.
    pub numerals: Numerals,
}

/// How a file written before types existed is recognized as being of a type at read time, without
/// rewriting it: it names the type the file says, and what else it has.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LegacyMark {
    /// The type the file says in `x-vivarium-level`.
    pub from: String,
    /// The start of the file name that marks it, such as `eve-`.
    pub file_prefix: Option<String>,
    /// The order that, together with a label of its own, marks it.
    pub labelled_order: Option<u32>,
}

/// One type a node may have, with the words the author sees and what the app does with its nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeType {
    /// The identifier written in `x-vivarium-level`.
    pub id: String,
    /// The capitalized name that starts a label.
    pub label: String,
    /// The singular noun, lower case.
    pub noun: String,
    /// The plural noun, lower case.
    pub plural: String,
    /// The gender of the noun.
    pub gender: Gender,
    /// Short location label, when the type provides one.
    pub compact_label: Option<String>,
    /// How the type numbers its nodes.
    pub numbering: Numbering,
    /// Whether its nodes are what gets published.
    pub publishable: bool,
    /// Whether its nodes hold the plan of what is inside them.
    pub holds_plan: bool,
    /// Whether its nodes cover a span of days of the story.
    pub spans_days: bool,
    /// Whether its nodes are the columns that metrics, mentions and relation counts group by.
    pub groups: bool,
    /// Whether its nodes hold scenes.
    pub has_scenes: bool,
    /// Whether its nodes are verse: a single line break inside a paragraph is a line of the poem, and
    /// the indentation of a line is the author's own.
    pub verse: bool,
    /// The types it suggests for what goes inside a node of this type.
    pub children: Vec<String>,
    /// The words that name this type in the author's current folder, when she brings it in.
    pub bring_in_words: Vec<String>,
    /// How a file written before this type existed is recognized as one.
    pub legacy: Option<LegacyMark>,
}

/// Whether `id` can name a type: lowercase ASCII letters, digits and `-`, at most 40 bytes. A type's id
/// becomes part of file names, so nothing else is ever accepted.
#[must_use]
pub fn valid_type_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

impl NodeType {
    /// A type the kit does not know: the id a file says, shown as it is, with no number and no
    /// behaviour. Its nodes are never hidden.
    #[must_use]
    pub fn generic(id: &str) -> NodeType {
        NodeType {
            id: id.to_owned(),
            label: id.to_owned(),
            noun: id.to_owned(),
            plural: id.to_owned(),
            gender: Gender::Feminine,
            compact_label: None,
            numbering: Numbering {
                mode: NumberingMode::None,
                numerals: Numerals::Arabic,
            },
            publishable: false,
            holds_plan: false,
            spans_days: false,
            groups: false,
            has_scenes: false,
            verse: false,
            children: Vec::new(),
            bring_in_words: Vec::new(),
            legacy: None,
        }
    }

    /// Whether the type gives its nodes a number.
    #[must_use]
    pub fn numbered(&self) -> bool {
        self.numbering.mode != NumberingMode::None
    }

    /// The number as it is written: «7», or «II» for a type that writes Roman numerals.
    #[must_use]
    pub fn number_text(&self, number: u32) -> String {
        match self.numbering.numerals {
            Numerals::Arabic => number.to_string(),
            Numerals::RomanParenthesized => roman(number),
        }
    }

    /// The label of the node of this type that has number `number`.
    #[must_use]
    pub fn label_for(&self, number: u32) -> String {
        match self.numbering.numerals {
            Numerals::Arabic => format!("{} {number}", self.label),
            Numerals::RomanParenthesized => format!("{} ({})", self.label, roman(number)),
        }
    }

    /// A compact location as shown beside a mention.
    #[must_use]
    pub fn compact_label_for(&self, number: u32) -> String {
        match (&self.compact_label, self.numbering.numerals) {
            (Some(label), Numerals::Arabic) => format!("{label} {number}"),
            (Some(label), Numerals::RomanParenthesized) if label.is_empty() => {
                format!("({})", roman(number))
            }
            _ => self.label_for(number),
        }
    }

    /// Whether `title` is only the label the type would generate for some number, such as
    /// «Capítulo 7» or «Parte (II)»: a title nobody wrote.
    #[must_use]
    pub fn is_generated(&self, title: &str) -> bool {
        let title = title.trim();
        let Some(rest) = title.strip_prefix(self.label.as_str()) else {
            return false;
        };
        let rest = rest.trim();
        if rest.is_empty() {
            return true;
        }
        let bare = rest
            .strip_prefix('(')
            .and_then(|inner| inner.strip_suffix(')'))
            .unwrap_or(rest);
        !bare.is_empty()
            && (bare.chars().all(|c| c.is_ascii_digit())
                || bare.chars().all(|c| "IVXLCDM".contains(c)))
    }
}

/// A kind of writing: its name and the types its nodes may have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    /// The identifier a work records in `x-vivarium-kit`.
    pub id: String,
    /// The name shown to the author.
    pub name: String,
    /// The types a node may have. They are a catalogue, not an order: depth comes from nesting.
    pub types: Vec<NodeType>,
    /// The types the kit suggests for what goes at the top of a work.
    pub top_types: Vec<String>,
    /// Whether the work publishes its nodes one by one. A work that does not keeps every type's
    /// `publishable` flag off.
    pub publishes: bool,
    /// The words the kit gives to bringing in an existing folder.
    pub bring_in: BringIn,
}

/// Words that say what a file of the bible is, by its name or by the type its front matter gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BibleHint {
    /// Words that, found in the name or the type, say it.
    pub words: Vec<String>,
    /// `character`, `cast`, `place`, `reference`, `seed`, `outline` or `archive`.
    pub kind: String,
}

/// What a typed note of a generated graph becomes: the type of root, or none when it is not migrated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphType {
    /// Words that, found in the note's type, say it.
    pub words: Vec<String>,
    /// The root type it becomes.
    pub root: Option<String>,
}

/// The vocabulary of a kit for bringing in the author's existing folder: how its manuscript, its guide
/// and its bible are recognized. All of it is data of the kit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BringIn {
    /// Titles of the section of a guide that says where the work stands.
    pub where_we_are: Vec<String>,
    /// Names of the column of a status table that says each chapter's state.
    pub status_columns: Vec<String>,
    /// Names of the column of a status table that numbers the chapters.
    pub chapter_columns: Vec<String>,
    /// The words a state starts with when the chapter is published.
    pub published_words: Vec<String>,
    /// The words a state starts with when the author approved the text.
    pub approved_words: Vec<String>,
    /// The words a state starts with when the part is approved and has its day.
    pub scheduled_words: Vec<String>,
    /// Names of the column of a status table that says which part of a chapter a row is about.
    pub part_columns: Vec<String>,
    /// Names of the column of a status table that gives the day of a state.
    pub date_columns: Vec<String>,
    /// Names of the column of a status table that says who tells each part.
    pub point_of_view_columns: Vec<String>,
    /// The bold words an editorial note opens with, such as `Guía.` or `Propuesta.`: a quotation that opens
    /// with anything else is the author's text.
    pub note_labels: Vec<String>,
    /// Titles of the section of a file of the bible that says who knows what, one entry of the notebook for
    /// each row of its table.
    pub knowledge_sections: Vec<String>,
    /// The names of the columns of that table that list who knows the secret and who does not.
    pub known_columns: Vec<String>,
    pub unknown_columns: Vec<String>,
    /// Titles of the sections of a file of relationships that are about the document itself, not about
    /// the story: they stay in the archived file.
    pub document_sections: Vec<String>,
    /// The words that say a decision is only proposed («propuesta», «por confirmar»).
    pub proposal_words: Vec<String>,
    /// The state a proposed decision has in the notebook.
    pub proposal_state: String,
    /// Titles of the section of a guide that holds the rules the author already decided, one decision of the
    /// notebook for each row of its table.
    pub decided_sections: Vec<String>,
    /// Words in the name of a manuscript file that make it a guide, not a part.
    pub guide_words: Vec<String>,
    /// Hints for the files of the bible.
    pub bible_hints: Vec<BibleHint>,
    /// What each type of a generated graph's notes becomes.
    pub graph_types: Vec<GraphType>,
    /// Words in the name of a skill that make it the author's voice.
    pub voice_words: Vec<String>,
    /// Words in the name of a file that make it the author's practice guide.
    pub practice_guide_words: Vec<String>,
    /// Words in the name of a file that make it a log of what the author learned or prefers.
    pub learnings_words: Vec<String>,
    /// The kinds of scene the author's preference rules name.
    pub scene_kinds: Vec<String>,
    /// Titles of the section of a guide whose first paragraph says what the author practises now.
    pub practice_now_sections: Vec<String>,
    /// Names of the column of a guide's practice log that says what comes next: its last row is what
    /// the author practises now, before any section of `practice_now_sections`.
    pub practice_next_columns: Vec<String>,
    /// The line under what the author practises now that says the day it was noted, with `{date}`.
    pub practice_noted: String,
    /// The folder each root type is kept in, under `roots/`.
    pub root_folders: Vec<(String, String)>,
    /// What the files of the author's voice for this kind of writing are called.
    pub voice_kind: String,
    /// The title the author's voice has for this kind of writing.
    pub voice_name: String,
    /// Where the practice guide lives in the space.
    pub practice_path: String,
    /// The heading of the guide whose first paragraph says what the author practises now.
    pub practice_now: String,
    /// What a new practice guide holds.
    pub practice_seed: String,
    /// How the author's list of retired phrases is found and read.
    pub retired: RetiredWords,
    /// The labels of the old folder that name who is tied to a root, and the link each one makes.
    pub link_labels: Vec<LinkLabel>,
}

/// Where an author may keep a list of the phrases they retired, and the words that name each part of
/// an entry of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetiredWords {
    /// The files that hold such a list, inside the folder or in the space beside it.
    pub files: Vec<String>,
    /// The words that name the retired phrase of an entry.
    pub phrase_keys: Vec<String>,
    /// The words that name why it was retired.
    pub reason_keys: Vec<String>,
    /// The words that name the day it was retired.
    pub since_keys: Vec<String>,
    /// The words that name who an entry is about, when it says what somebody knows.
    pub who_keys: Vec<String>,
    /// The words that name until when what it says holds.
    pub until_keys: Vec<String>,
    /// The words that name what holds now.
    pub now_keys: Vec<String>,
    /// The words that name the kind an entry says it is.
    pub kind_keys: Vec<String>,
    /// The words an entry may use to say its kind, for each kind.
    pub kind_labels: Vec<KindWords>,
    /// The words of a reason that tell its kind when the entry does not say it, in the order they are tried.
    pub kind_hints: Vec<KindWords>,
    /// The kind of an entry that says nothing and tells nothing.
    pub default_kind: String,
    /// The twelve month names, in order, for the day a reason says it was written.
    pub months: Vec<String>,
}

/// A label of the author's own files that lists the roots tied to this one («visitantes», «dueño»), and
/// the words the link to each of them carries on the map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkLabel {
    /// The words the label may be written with.
    pub keys: Vec<String>,
    /// What the link to each name says.
    pub label: String,
}

/// Words that name one kind of notebook entry. A word ending in `*` is a stem: it matches any word that
/// begins with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KindWords {
    /// The notebook kind.
    pub kind: String,
    /// The words.
    pub words: Vec<String>,
}

impl BringIn {
    /// The folder of the roots of a type.
    #[must_use]
    pub fn root_folder(&self, kind: &str) -> Option<&str> {
        self.root_folders
            .iter()
            .find(|(known, _)| known == kind)
            .map(|(_, folder)| folder.as_str())
    }
}

impl Kit {
    /// The type with identifier `id`.
    #[must_use]
    pub fn node_type(&self, id: &str) -> Option<&NodeType> {
        self.types.iter().find(|kind| kind.id == id)
    }

    /// The type with identifier `id`, or a generic one that shows the id as it is.
    #[must_use]
    pub fn type_or_generic(&self, id: &str) -> NodeType {
        self.node_type(id)
            .cloned()
            .unwrap_or_else(|| NodeType::generic(id))
    }

    /// Whether nodes of type `id` are what gets published.
    #[must_use]
    pub fn is_publishable(&self, id: &str) -> bool {
        self.publishes && self.node_type(id).is_some_and(|kind| kind.publishable)
    }

    /// The first type that is published and numbers its nodes (an eve does not number), or else the first that is
    /// published, when the work publishes by node.
    #[must_use]
    pub fn publishable_type(&self) -> Option<&NodeType> {
        self.types
            .iter()
            .find(|kind| self.is_publishable(&kind.id) && kind.numbered())
            .or_else(|| self.types.iter().find(|kind| self.is_publishable(&kind.id)))
    }

    /// The types the kit suggests inside a node of type `id`, in the order it gives them.
    #[must_use]
    pub fn suggested_inside(&self, id: &str) -> Vec<&NodeType> {
        self.node_type(id).map_or_else(Vec::new, |kind| {
            kind.children
                .iter()
                .filter_map(|child| self.node_type(child))
                .collect()
        })
    }

    /// The types the kit suggests at the top of the work.
    #[must_use]
    pub fn suggested_top(&self) -> Vec<&NodeType> {
        self.top_types
            .iter()
            .filter_map(|id| self.node_type(id))
            .collect()
    }
}
