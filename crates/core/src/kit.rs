use crate::numerals::roman;

/// The grammatical gender of a level's noun, which decides «un» or «una», «nuevo» or «nueva».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    /// «episodio», «capítulo».
    Masculine,
    /// «parte».
    Feminine,
}

/// How a level writes its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numerals {
    /// «Capítulo 5».
    Arabic,
    /// «Parte (II)».
    RomanParenthesized,
}

/// One level of a kit's branches, with the words the author sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    /// The identifier written in `x-vivarium-level` and in new file names.
    pub id: String,
    /// The capitalized name that starts a label.
    pub label: String,
    /// The singular noun, lower case.
    pub noun: String,
    /// The plural noun, lower case.
    pub plural: String,
    /// The gender of the noun.
    pub gender: Gender,
    /// Short location label, when the kit provides one.
    pub compact_label: Option<String>,
    /// How the level numbers its branches.
    pub numerals: Numerals,
}

impl Level {
    /// The label of the branch of this level that has number `number`.
    #[must_use]
    pub fn label_for(&self, number: u32) -> String {
        match self.numerals {
            Numerals::Arabic => format!("{} {number}", self.label),
            Numerals::RomanParenthesized => format!("{} ({})", self.label, roman(number)),
        }
    }
    /// A compact location as shown beside a mention.
    #[must_use]
    pub fn compact_label_for(&self, number: u32) -> String {
        match (&self.compact_label, self.numerals) {
            (Some(label), Numerals::Arabic) => format!("{label} {number}"),
            (Some(label), Numerals::RomanParenthesized) if label.is_empty() => {
                format!("({})", roman(number))
            }
            _ => self.label_for(number),
        }
    }
}

/// A kind of writing: its name and the levels its branches come in, outermost first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    /// The identifier a work records in `x-vivarium-kit`.
    pub id: String,
    /// The name shown to the author.
    pub name: String,
    /// The levels, outermost first.
    pub levels: Vec<Level>,
    /// The branch level copied for publication.
    pub publishable_level: Option<String>,
    /// The words the kit gives to bringing in an existing folder.
    pub bring_in: BringIn,
}

/// A word that opens a branch in the author's current manuscript without being a level's label, such as
/// the short opening piece of an episode: it is a branch of `level`, kept in a file named `<file>-<name>.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningWord {
    /// The word as the heading writes it.
    pub word: String,
    /// The level of the branch it opens.
    pub level: String,
    /// The start of the file name the branch is kept in.
    pub file: String,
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
    /// Words that open a branch besides the levels' labels.
    pub opening_words: Vec<OpeningWord>,
    /// Titles of the section of a guide that says where the work stands.
    pub where_we_are: Vec<String>,
    /// Names of the column of a status table that says each chapter's state.
    pub status_columns: Vec<String>,
    /// Names of the column of a status table that numbers the chapters.
    pub chapter_columns: Vec<String>,
    /// The words a state starts with when the chapter is published.
    pub published_words: Vec<String>,
    /// The bold words an editorial note opens with, such as `Guía.` or `Propuesta.`: a quotation that opens
    /// with anything else is the author's text.
    pub note_labels: Vec<String>,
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
    /// The words that name what holds now.
    pub now_keys: Vec<String>,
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
    /// The level with identifier `id`.
    #[must_use]
    pub fn level(&self, id: &str) -> Option<&Level> {
        self.levels.iter().find(|level| level.id == id)
    }

    /// The level just inside the one with identifier `id`.
    #[must_use]
    pub fn level_below(&self, id: &str) -> Option<&Level> {
        let at = self.levels.iter().position(|level| level.id == id)?;
        self.levels.get(at + 1)
    }
}
