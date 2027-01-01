//! How much of one text is in another, by the pairs of words that follow each other in both: whether two paragraphs are the same one
//! rewritten, or two files the same part. Two texts that say different things share many words and hardly any pair.

/// The pairs of words that follow each other in a text, in alphabetical order, each as many times as it is there. A text of one word
/// is that word.
pub(crate) fn word_pairs(text: &str) -> Vec<String> {
    let words: Vec<&str> = text
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let mut pairs: Vec<String> = match words[..] {
        [only] => vec![only.to_owned()],
        _ => words.windows(2).map(|pair| pair.join(" ")).collect(),
    };
    pairs.sort_unstable();
    pairs
}

/// How many pairs two texts share, each counted as many times as both have it. Both lists are in order (`word_pairs`).
pub(crate) fn shared_pairs(one: &[String], other: &[String]) -> usize {
    let (mut i, mut j, mut common) = (0, 0, 0);
    while i < one.len() && j < other.len() {
        match one[i].cmp(&other[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                (i, j, common) = (i + 1, j + 1, common + 1);
            }
        }
    }
    common
}

/// The fewest pairs of words two texts must share to be called the same one: fewer are in any two short texts.
const FEWEST_PAIRS: usize = 6;

/// Whether two files hold the same text, changed: after their front matter, which is alike in every file of a work, they share at least
/// half of what the shorter one says.
#[must_use]
pub fn is_same_text(one: &str, other: &str) -> bool {
    let pairs = |text| word_pairs(crate::front::frontmatter::split(text).body);
    let (one, other) = (pairs(one), pairs(other));
    let common = shared_pairs(&one, &other);
    common >= FEWEST_PAIRS && common * 2 >= one.len().min(other.len())
}

/// Whether two files have a whole paragraph in common, of more than a few words, after their front matter.
#[must_use]
pub fn shares_a_paragraph(one: &str, other: &str) -> bool {
    let paragraphs = |text| {
        let body = crate::front::frontmatter::split(text).body;
        body.split("\n\n").map(str::trim)
    };
    let of_other: std::collections::BTreeSet<&str> = paragraphs(other).collect();
    paragraphs(one).any(|text| of_other.contains(text) && word_pairs(text).len() >= FEWEST_PAIRS)
}

#[cfg(test)]
mod tests {
    use super::{is_same_text, shares_a_paragraph};

    #[test]
    fn a_text_written_anew_but_for_a_paragraph_shares_it_and_a_short_line_is_shared_by_any() {
        let kept = "La farera sube la escalera con la lámpara apagada.";
        let one = format!("---\ntype: Branch\n---\n\n{kept}\n\n—Vale.\n\nAbajo rompe el mar.\n");
        let other = format!("Nora cuenta las barcas.\n\n—Vale.\n\n{kept}\n");
        assert!(shares_a_paragraph(&one, &other));
        assert!(!shares_a_paragraph(
            &one,
            "Nora cuenta las barcas.\n\n—Vale.\n"
        ));
    }

    #[test]
    fn a_text_with_a_changed_paragraph_is_the_same_and_another_of_its_kind_is_not() {
        let part = "---\ntype: Branch\n---\n\nLa farera sube la escalera con la lámpara apagada.\n\nAbajo el mar rompe contra la puerta vieja.\n";
        let edited = part.replace("Abajo el mar rompe", "Abajo, por fin, la marea golpea");
        let another = "---\ntype: Branch\n---\n\nNora cuenta las barcas desde la ventana del mercado.\n\nNinguna trae noticias de la isla.\n";
        assert!(is_same_text(part, &edited));
        assert!(!is_same_text(part, another));
        assert!(!is_same_text(
            "---\ntype: Branch\n---\n",
            "---\ntype: Branch\n---\n"
        ));
    }
}
