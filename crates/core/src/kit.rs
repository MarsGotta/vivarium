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
