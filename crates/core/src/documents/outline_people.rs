//! The people a cell of the outline's table names, as a list: «Mollie y Lev». Each name that stands for
//! one known person is a stretch to draw as a link; the text itself is never touched.

use crate::base::letters::word_fold;

/// A stretch of a text that names one person of a list, in UTF-16 code units of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonLink {
    /// Where the stretch starts.
    pub start: usize,
    /// Where it ends.
    pub end: usize,
    /// The index of the person it names.
    pub person: usize,
}

/// A piece of the list: its chars `from..to`.
struct Piece {
    from: usize,
    to: usize,
}

/// Whether the chars at `at` are a word that joins two names: « y » or « e ».
fn joiner(chars: &[char], at: usize) -> bool {
    matches!(chars.get(at), Some(' '))
        && matches!(chars.get(at + 1), Some('y' | 'Y' | 'e' | 'E'))
        && matches!(chars.get(at + 2), Some(' '))
}

/// The pieces a text lists: separated by commas, semicolons, « y » or « e », without the spaces around them.
fn pieces(chars: &[char]) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut from = 0;
    let mut at = 0;
    while at <= chars.len() {
        let end = at == chars.len();
        let stop = if end || matches!(chars[at], ',' | ';') {
            Some(1)
        } else {
            joiner(chars, at).then_some(3)
        };
        if let Some(width) = stop {
            let mut to = at;
            while from < to && chars[from].is_whitespace() {
                from += 1;
            }
            while to > from && chars[to - 1].is_whitespace() {
                to -= 1;
            }
            if to > from {
                found.push(Piece { from, to });
            }
            from = at + width;
            at += width;
        } else {
            at += 1;
        }
    }
    found
}

/// The one person a name stands for: the one with that name or alias, or else the only one whose first
/// name it is. Two that answer to it, or none, give nothing.
fn person_named(people: &[Vec<String>], name: &str) -> Option<usize> {
    let name = word_fold(name);
    let exact: Vec<usize> = (0..people.len())
        .filter(|&at| people[at].iter().any(|known| word_fold(known) == name))
        .collect();
    match exact.as_slice() {
        [one] => return Some(*one),
        [] => {}
        _ => return None,
    }
    let first: Vec<usize> = (0..people.len())
        .filter(|&at| {
            people[at]
                .iter()
                .any(|known| word_fold(known).split_whitespace().next() == Some(name.as_str()))
        })
        .collect();
    match first.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// The names in `text` that stand for one of `people` (each with the names it answers to), in order, when
/// the whole text is a list of them: «Mollie y Lev» names two. A text that holds anything else, such as a
/// sentence with a name in it, or a name that stands for no one or for two, is left alone.
#[must_use]
pub fn person_links(text: &str, people: &[Vec<String>]) -> Vec<PersonLink> {
    let chars: Vec<char> = text.chars().collect();
    let mut units = Vec::with_capacity(chars.len() + 1);
    let mut total = 0;
    for ch in &chars {
        units.push(total);
        total += ch.len_utf16();
    }
    units.push(total);
    let links: Option<Vec<PersonLink>> = pieces(&chars)
        .into_iter()
        .map(|piece| {
            let name: String = chars[piece.from..piece.to].iter().collect();
            let person = person_named(people, name.trim_end_matches(['.', ':']))?;
            Some(PersonLink {
                start: units[piece.from],
                end: units[piece.to],
                person,
            })
        })
        .collect();
    links.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::person_links;

    fn people() -> Vec<Vec<String>> {
        vec![
            vec!["Aida Barnes".to_owned(), "Mollie".to_owned()],
            vec!["Lev Atkinson".to_owned()],
            vec!["Greta Fletcher".to_owned()],
            vec!["Greta Morgan".to_owned()],
        ]
    }

    #[test]
    fn a_list_of_two_names_links_both() {
        let found = person_links("Mollie y Lev", &people());
        assert_eq!(
            found
                .iter()
                .map(|link| (link.start, link.end, link.person))
                .collect::<Vec<_>>(),
            [(0, 6, 0), (9, 12, 1)]
        );
    }

    #[test]
    fn a_name_two_people_answer_to_is_left_alone() {
        assert!(person_links("Greta", &people()).is_empty());
        let found = person_links("Greta Fletcher, Lev", &people());
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn a_text_that_is_not_only_names_links_nothing() {
        assert!(person_links("Mollie y alguien más", &people()).is_empty());
        assert!(
            person_links(
                "Aida dice el nombre de Lev a Stuart, y Mollie lo cree",
                &people()
            )
            .is_empty()
        );
    }

    #[test]
    fn words_that_are_not_names_are_left_alone() {
        assert!(person_links("Llega a casa", &people()).is_empty());
    }

    #[test]
    fn offsets_count_utf16_units() {
        let people = vec![vec!["Lev".to_owned()], vec!["Ana😀".to_owned()]];
        let found = person_links("Lev y Ana😀", &people);
        assert_eq!((found[1].start, found[1].end), (6, 11));
    }
}
