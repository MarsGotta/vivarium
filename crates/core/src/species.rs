//! `species.md` (P28): what a kind of writing decides, as data. What a species does not say takes
//! the value of the free one, so nothing is ever missing. Reading never changes the file, and a
//! species Vivarium does not know keeps its own id and words.

use crate::front_data::{Data, read_front};
use crate::frontmatter::split;

/// The free species, which is also what any other takes for what it does not say.
const FREE: &str = include_str!("species/free.md");
const NARRATIVE: &str = include_str!("species/long-form-narrative.md");

/// The species Vivarium ships for a kit, read; another kit keeps its id with the free words.
#[must_use]
pub fn shipped_species(kit: &str) -> Species {
    if kit == "long-form-narrative" {
        return read_species(NARRATIVE);
    }
    let mut species = read_species("");
    kit.clone_into(&mut species.id);
    species
}

/// One step of the branches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    /// The id a branch keeps in `x-vivarium-level`.
    pub id: String,
    /// Its name, one of them.
    pub singular: String,
    /// Its name, several.
    pub plural: String,
    /// `masculine` or `feminine`, so that the sentences agree.
    pub gender: String,
    /// Whether its branches show a number.
    pub numbered: bool,
}

/// What a tree's species says, with every gap filled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Species {
    /// `free`, `long-form-narrative`, another that ships, or one Vivarium does not know.
    pub id: String,
    /// Its name as the author reads it.
    pub title: String,
    /// The levels, from the outside in.
    pub levels: Vec<Level>,
    /// `3.2` or `none`.
    pub numbers: String,
    /// What the order of the branches is called.
    pub outline_name: String,
    /// What the source material is called.
    pub material_name: String,
    /// `together` or `installments`.
    pub released: String,
    /// `approve` or `publish`: when a fact is firm.
    pub firm_at: String,
    /// `all` or `text`: what goes out.
    pub goes_out: String,
    /// `list` or `dialogue`: what a dash at the start of a line does.
    pub dash: String,
    /// The questions of the Zeed.
    pub zeed: Vec<String>,
    /// What the Tone is measured in.
    pub tone: Vec<String>,
    /// What the AI reads for.
    pub readings: Vec<String>,
}

fn front_of(source: &str) -> Data {
    read_front(split(source).front).unwrap_or(Data::Null)
}

fn level(data: &Data) -> Option<Level> {
    let word = |name: &str| data.get(name).and_then(Data::word);
    let singular = word("singular")?;
    Some(Level {
        id: word("id")?,
        plural: word("plural").unwrap_or_else(|| singular.clone()),
        singular,
        gender: word("gender").unwrap_or_else(|| "masculine".to_owned()),
        numbered: matches!(data.get("numbered"), Some(Data::Bool(true))),
    })
}

/// A species file read over the free one. A file that does not read gives the free species.
#[must_use]
pub fn read_species(source: &str) -> Species {
    let own = front_of(source);
    let base = front_of(FREE);
    let value = |name: &str| {
        let key = format!("x-vivarium-{name}");
        own.get(&key).or_else(|| base.get(&key)).cloned()
    };
    let word = |name: &str| value(name).and_then(|data| data.word()).unwrap_or_default();
    let words = |name: &str| value(name).map(|data| data.words()).unwrap_or_default();
    Species {
        id: word("species"),
        title: own
            .get("title")
            .or_else(|| base.get("title"))
            .and_then(Data::word)
            .unwrap_or_default(),
        levels: value("levels")
            .map(|list| list.items().iter().filter_map(level).collect())
            .unwrap_or_default(),
        numbers: word("numbers"),
        outline_name: word("outline-name"),
        material_name: word("material-name"),
        released: word("released"),
        firm_at: word("firm-at"),
        goes_out: word("goes-out"),
        dash: word("dash"),
        zeed: words("zeed"),
        tone: words("tone"),
        readings: words("readings"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_species_does_not_say_is_the_free_one() {
        let free = read_species("");
        assert_eq!((free.id.as_str(), free.title.as_str()), ("free", "Libre"));
        assert_eq!(free.outline_name, "Índice");
        assert!(free.levels.is_empty());
        let own = "---\ntype: Species\nx-vivarium-species: recipes\nx-vivarium-levels:\n  - { id: n1, singular: Tanda, plural: Tandas, gender: feminine, numbered: true }\n---\n";
        let read = read_species(own);
        assert_eq!(read.id, "recipes");
        assert_eq!(read.levels[0].plural, "Tandas");
        assert!(read.levels[0].numbered);
        assert_eq!(read.tone, free.tone);
        let narrative = shipped_species("long-form-narrative");
        assert_eq!(narrative.outline_name, "Escaleta");
        assert_eq!(narrative.material_name, "Material");
        assert_eq!(shipped_species("poetry").dash, "list");
    }
}
