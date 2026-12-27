//! How the author's own documents name a branch: a heading of the outline, the title of a decision or a
//! heading of the working notes says «Parte 2», «8 (II)» or «Capítulo 8 · Parte (II)» for the same one.

use vivarium_core::fold_name;

use super::facts::BranchFact;

/// The words of a heading or a label, folded, with a roman numeral read as the number it is: «Parte
/// (II)» and «Parte 2» say the same.
pub(super) fn words(text: &str) -> Vec<String> {
    fold_name(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            (1..=60)
                .find(|number| roman(*number).eq_ignore_ascii_case(word))
                .map_or_else(|| word.to_owned(), |number| number.to_string())
        })
        .collect()
}

fn roman(mut number: u32) -> String {
    let mut text = String::new();
    for (value, letters) in [
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while number >= value {
            text.push_str(letters);
            number -= value;
        }
    }
    text
}

/// Whether `label` stands in `text`, one word after another.
pub(super) fn holds(text: &[String], label: &[String]) -> bool {
    !label.is_empty() && text.windows(label.len()).any(|at| at == label)
}

fn number(words: &[String]) -> Option<&String> {
    words
        .iter()
        .find(|word| word.chars().all(|c| c.is_ascii_digit()))
}

/// The ways of naming one branch that say which one it is.
pub(super) struct Naming {
    ways: Vec<Vec<String>>,
}

impl Naming {
    /// The names of the branch at `at`: with the number of the branch around it when its own label is
    /// no more than a number, since every one of those has a «Parte (I)»; else its own label.
    pub(super) fn of(facts: &[BranchFact], at: usize) -> Self {
        let node = &facts[at].node;
        let own = words(&node.label);
        let around = node
            .parent
            .and_then(|parent| facts.get(parent))
            .map(|parent| words(&parent.node.label));
        let ways = match (
            &node.title,
            number(&own),
            around.as_deref().and_then(number),
        ) {
            (None, Some(mine), Some(outer)) => {
                let mut whole = vec![outer.clone()];
                whole.extend(own.iter().cloned());
                vec![vec![outer.clone(), mine.clone()], whole]
            }
            _ => vec![own],
        };
        Self { ways }
    }

    /// Whether `text` names the branch.
    pub(super) fn is_in(&self, text: &str) -> bool {
        let text = words(text);
        self.ways.iter().any(|way| holds(&text, way))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_told_from_the_part_of_the_same_number_in_another_chapter() {
        let naming = Naming {
            ways: vec![
                vec!["8".into(), "2".into()],
                vec!["8".into(), "parte".into(), "2".into()],
            ],
        };
        for text in ["8 (II): la llave", "Capítulo 8 · Parte (II)", "En el 8.2"] {
            assert!(naming.is_in(text), "{text}");
        }
        for text in ["9 (II): la llave", "Capítulo 8", "8 (I)", "Parte (II)"] {
            assert!(!naming.is_in(text), "{text}");
        }
    }
}
