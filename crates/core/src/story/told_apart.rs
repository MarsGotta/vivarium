//! Entries that begin with the same words, told apart by what each one says after them: one title over all, and
//! under it what is only in each.

use crate::voice::voice_traits::sentences_of;

/// An entry as it is written: its title, which may have been cut («Repaso de la cena…»), and its text.
#[derive(Debug, Clone, Copy)]
pub struct Told<'a> {
    pub title: &'a str,
    pub text: &'a str,
}

/// One title of a list, and what the entries under it say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToldTogether {
    pub title: String,
    /// What each entry says after the words they share; empty when the title stands for one alone.
    pub each: Vec<String>,
    /// The entries it stands for, by their place in what was given.
    pub entries: Vec<usize>,
}

/// The entries in their order, those with the same beginning under one title where the first of them was. Two entries
/// that say the same are one.
#[must_use]
pub fn told_together(entries: &[Told<'_>]) -> Vec<ToldTogether> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (at, entry) in entries.iter().enumerate() {
        let same = |group: &&mut Vec<usize>| {
            group
                .iter()
                .any(|&other| begin_alike(entries[other].title, entry.title))
        };
        match groups.iter_mut().find(same) {
            Some(group) => group.push(at),
            None => groups.push(vec![at]),
        }
    }
    groups
        .into_iter()
        .map(|group| together(entries, group))
        .collect()
}

fn together(entries: &[Told<'_>], group: Vec<usize>) -> ToldTogether {
    let titles: Vec<&str> = group.iter().map(|&at| entries[at].title).collect();
    let mut texts: Vec<Vec<String>> = Vec::new();
    for &at in &group {
        let said = sentences_of(entries[at].text);
        if !texts.contains(&said) {
            texts.push(said);
        }
    }
    if texts.len() < 2 {
        return ToldTogether {
            title: titles[0].to_owned(),
            each: Vec::new(),
            entries: group,
        };
    }
    ToldTogether {
        title: shared_title(&titles),
        each: (0..texts.len()).map(|at| own_words(&texts, at)).collect(),
        entries: group,
    }
}

/// Whether two titles are the same one: written alike, or one of them cut where the other goes on.
fn begin_alike(one: &str, other: &str) -> bool {
    let goes_on = |cut: &str, whole: &str| {
        uncut(cut).is_some_and(|start| !start.is_empty() && whole.starts_with(start))
    };
    one == other || goes_on(one, other) || goes_on(other, one)
}

/// The words of a title that was cut, without the mark of the cut.
fn uncut(title: &str) -> Option<&str> {
    let title = title.trim_end();
    title
        .strip_suffix('…')
        .or_else(|| title.strip_suffix("..."))
        .map(str::trim_end)
}

/// The title they share: when it was cut, only up to its first pause, so that it reads whole.
fn shared_title(titles: &[&str]) -> String {
    let longest = titles.iter().max_by_key(|title| title.len());
    let longest = longest.copied().unwrap_or_default();
    let cut = titles.iter().any(|title| uncut(title).is_some());
    match longest.find([',', ';', ':', '(']) {
        Some(end) if cut && end > 0 => longest[..end].trim_end().to_owned(),
        _ => longest.to_owned(),
    }
}

/// The first sentence of an entry that no other of its group begins with as well.
fn own_words(texts: &[Vec<String>], at: usize) -> String {
    let own = &texts[at];
    let shared = texts
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != at)
        .map(|(_, other)| own.iter().zip(other).take_while(|(a, b)| a == b).count())
        .max()
        .unwrap_or(0);
    own.get(shared)
        .or_else(|| own.last())
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REASON: &str = "Repaso de la cena del faro, hecho con Lena una tarde, porque la cena quedaba larga: se quitó del texto.";
    const CUT: &str = "Repaso de la cena del faro, hecho con Lena una tarde, porque la cena…";

    fn told(entries: &[(&str, String)]) -> Vec<(String, Vec<String>)> {
        let entries: Vec<Told<'_>> = entries
            .iter()
            .map(|(title, text)| Told { title, text })
            .collect();
        told_together(&entries)
            .into_iter()
            .map(|group| (group.title, group.each))
            .collect()
    }

    #[test]
    fn decisions_with_the_same_beginning_go_under_one_title_by_what_each_decides() {
        let entries = [
            (
                CUT,
                format!(
                    "{REASON} Theo no compra el farol. Queda en el muelle.\n\n**Dónde.** El muelle.\n"
                ),
            ),
            (
                "Repaso de la cena del faro…",
                format!("{REASON} Lena no baja al bar.\n\n**Dónde.** El muelle.\n"),
            ),
            ("Nora mira el mar", "Las barcas ya no salen.\n".to_owned()),
        ];
        assert_eq!(
            told(&entries),
            [
                (
                    "Repaso de la cena del faro".to_owned(),
                    vec![
                        "Theo no compra el farol.".to_owned(),
                        "Lena no baja al bar.".to_owned()
                    ]
                ),
                ("Nora mira el mar".to_owned(), Vec::new()),
            ]
        );
    }

    #[test]
    fn two_that_say_the_same_are_one() {
        let text = format!("{REASON} Theo no compra el farol.\n");
        assert_eq!(
            told(&[(CUT, text.clone()), (CUT, text)]),
            [(CUT.to_owned(), Vec::new())]
        );
    }

    #[test]
    fn a_title_that_was_not_cut_keeps_its_own_line_beside_a_longer_one() {
        let entries = [
            ("Nora", "Uno.\n".to_owned()),
            ("Nora mira el mar", "Otro.\n".to_owned()),
        ];
        assert_eq!(told(&entries).len(), 2);
    }

    #[test]
    fn those_that_share_more_than_the_others_are_told_by_what_only_they_say() {
        let entries = [
            (CUT, format!("{REASON} Theo se queda. Lo dice Iris.\n")),
            (CUT, format!("{REASON} Theo se queda. Lo dice Lena.\n")),
            (CUT, REASON.to_owned()),
        ];
        assert_eq!(
            told(&entries)[0].1,
            ["Lo dice Iris.", "Lo dice Lena.", REASON]
        );
    }
}
