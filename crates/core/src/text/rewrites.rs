//! What was rewritten between two states of a text: each passage that changed, as it was and as it
//! is now. A passage is a run of lines with no blank line in it. A passage only added or only taken
//! away is not a rewrite: nothing was redone.

use crate::base::diff::changes;
use crate::front::frontmatter::split;

/// How many insertions and deletions are followed before a text counts as written anew.
const LIMIT: usize = 400;

/// One passage that was redone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rewrite {
    /// As it was.
    pub before: String,
    /// As it is.
    pub after: String,
}

/// The passages of the body of `before` that read otherwise in `after`, in the order they come. The
/// front matter is left out. Nothing when the two differ too much to be told apart passage by passage.
#[must_use]
pub fn rewritten_passages(before: &str, after: &str) -> Vec<Rewrite> {
    let (old, new) = (passages(split(before).body), passages(split(after).body));
    let Some(found) = changes(&old, &new, LIMIT) else {
        return Vec::new();
    };
    found
        .into_iter()
        .filter(|change| !change.old.is_empty() && !change.new.is_empty())
        .map(|change| Rewrite {
            before: old[change.old].join("\n\n"),
            after: new[change.new].join("\n\n"),
        })
        .collect()
}

fn passages(body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut held: Vec<&str> = Vec::new();
    for line in body.lines().chain(std::iter::once("")) {
        if !line.trim().is_empty() {
            held.push(line.trim_end());
        } else if !held.is_empty() {
            out.push(held.join("\n"));
            held.clear();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: &str = "---\nstatus: stable\n---\n\n";

    #[test]
    fn e71_a_redone_passage_is_told_with_its_before_and_after() {
        let before = format!("{FRONT}Uno.\n\nDos.\n\nTres.\n");
        let after = format!("{FRONT}Uno.\n\nDos, otra vez.\n\nTres.\n\nCuatro.\n");

        assert_eq!(
            rewritten_passages(&before, &after),
            [Rewrite {
                before: "Dos.".to_owned(),
                after: "Dos, otra vez.".to_owned()
            }]
        );
    }

    #[test]
    fn e71_front_matter_and_added_or_removed_passages_are_not_rewrites() {
        let before = "---\nstatus: draft\n---\n\nUno.\n\nDos.\n";
        let after = "---\nstatus: stable\n---\n\nUno.\n";

        assert!(rewritten_passages(before, after).is_empty());
    }
}
