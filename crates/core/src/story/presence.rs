//! Who is present in a scene, and why we say so.
//!
//! A character is present in a scene for one or more reasons, each a [`Why`]. The reasons come from
//! sources that read the part (the scene's own list of who is present, the names in its prose, the
//! dialogue the ledger can attribute), and every source says what it found as [`Evidence`]. This module
//! only joins them: it knows nothing about where evidence comes from, so a new source (the part's
//! point-of-view character, present in every scene of their part) is one more [`Why`] and one more
//! producer of evidence, with no change to the rule below (the point of view was added that way, and
//! the AI's reading of who is in a scene can be next: one more `Why`, one more kind of evidence).
//!
//! The rule: a scene lists the characters the author says are there. When it lists any, that list is
//! the author's word and is the only evidence that counts for the scene; otherwise every reason counts.
//! What the author accepted from the AI ([`Why::Aided`]) counts either way and never makes a scene
//! one that lists. What the author says about one character in one scene beats every detection: a
//! character she confirmed ([`Why::Confirmed`]) is there, and one she set aside ([`Why::Excluded`]) is
//! not, whatever the list, the names or the dialogue say.

use std::collections::{BTreeMap, BTreeSet};

/// Why a character is taken to be in a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// The scene's marker lists them as present.
    Listed,
    /// The prose names them, by name or alias.
    Named,
    /// A line of dialogue is theirs.
    Speaks,
    /// A line of dialogue is said to them.
    Addressed,
    /// They are the point of view of the part: the one who tells it is in every scene of it.
    Narrates,
    /// The AI proposed that they are there, with a quote, and the author accepted it. It adds to what
    /// the scene says without replacing the scene's own list: the author never wrote this name there.
    Aided,
    /// The author said, for this character in this scene, that they are there.
    Confirmed,
    /// The author said, for this character in this scene, that they are not there. It is not a reason to
    /// be present: it takes away every other.
    Excluded,
}

/// One thing a source found about a character in a scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    /// The scene's place in the part, from 0.
    pub scene: usize,
    /// The character's root.
    pub root: String,
    /// Why it says they are there.
    pub why: Why,
    /// The other character of a line of dialogue, for [`Why::Speaks`] and [`Why::Addressed`].
    pub with: Option<String>,
}

/// A scene where every character asked for is present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Together {
    /// The scene's place in the part, from 0.
    pub scene: usize,
    /// For each character asked for, in the order asked, the reasons they are present.
    pub reasons: Vec<(String, Vec<Why>)>,
    /// One of the characters speaks to another of them in the scene.
    pub talk: bool,
}

/// The scenes where every one of `members` is present, in order.
///
/// `evidence` is everything the sources found, about any character; what is not about a member is
/// ignored.
#[must_use]
pub fn scenes_together(evidence: &[Evidence], members: &[&str]) -> Vec<Together> {
    present_by_scene(evidence, members)
        .into_iter()
        .filter(|(_, present)| members.iter().all(|member| present.contains_key(member)))
        .map(|(scene, present)| Together {
            scene,
            reasons: members
                .iter()
                .map(|member| {
                    let why = present.get(member).into_iter().flatten().copied();
                    ((*member).to_owned(), why.collect())
                })
                .collect(),
            talk: talk_in(evidence, members, scene),
        })
        .collect()
}

/// One of the members speaks to another of them in the scene.
fn talk_in(evidence: &[Evidence], members: &[&str], scene: usize) -> bool {
    evidence.iter().any(|found| {
        found.scene == scene
            && found.why == Why::Speaks
            && members.contains(&found.root.as_str())
            && found
                .with
                .as_deref()
                .is_some_and(|other| other != found.root && members.contains(&other))
    })
}

/// For each scene, the reasons each member is there, once the scene's list and the author's own word
/// have decided which evidence counts.
fn present_by_scene<'a>(
    evidence: &[Evidence],
    members: &[&'a str],
) -> BTreeMap<usize, BTreeMap<&'a str, BTreeSet<Why>>> {
    let listed: BTreeSet<usize> = evidence
        .iter()
        .filter(|found| found.why == Why::Listed)
        .map(|found| found.scene)
        .collect();
    let excluded: BTreeSet<(usize, &str)> = evidence
        .iter()
        .filter(|found| found.why == Why::Excluded)
        .map(|found| (found.scene, found.root.as_str()))
        .collect();
    let mut by_scene: BTreeMap<usize, BTreeMap<&str, BTreeSet<Why>>> = BTreeMap::new();
    for found in evidence {
        let counts = !listed.contains(&found.scene)
            || matches!(found.why, Why::Listed | Why::Aided | Why::Confirmed);
        let set_aside =
            found.why == Why::Excluded || excluded.contains(&(found.scene, found.root.as_str()));
        let member = members.iter().find(|member| **member == found.root);
        if let (true, false, Some(member)) = (counts, set_aside, member) {
            by_scene
                .entry(found.scene)
                .or_default()
                .entry(member)
                .or_default()
                .insert(found.why);
        }
    }
    by_scene
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(scene: usize, root: &str, why: Why, with: Option<&str>) -> Evidence {
        Evidence {
            scene,
            root: root.to_owned(),
            why,
            with: with.map(str::to_owned),
        }
    }

    #[test]
    fn a_scene_counts_when_every_member_is_present_for_any_reason() {
        let evidence = [
            found(0, "ana", Why::Named, None),
            found(0, "eli", Why::Named, None),
            found(1, "ana", Why::Named, None),
            found(2, "ana", Why::Speaks, Some("eli")),
            found(2, "eli", Why::Addressed, Some("ana")),
            found(2, "eli", Why::Named, None),
        ];
        let together = scenes_together(&evidence, &["ana", "eli"]);
        assert_eq!(together.iter().map(|t| t.scene).collect::<Vec<_>>(), [0, 2]);
        assert!(!together[0].talk);
        assert!(together[1].talk, "ana speaks to eli");
        assert_eq!(
            together[1].reasons,
            [
                ("ana".to_owned(), vec![Why::Speaks]),
                ("eli".to_owned(), vec![Why::Named, Why::Addressed])
            ]
        );
    }

    #[test]
    fn what_the_author_accepted_from_the_ai_counts_without_making_the_scene_one_that_lists() {
        let evidence = [
            found(0, "ana", Why::Aided, None),
            found(0, "eli", Why::Named, None),
            found(1, "ana", Why::Listed, None),
            found(1, "eli", Why::Aided, None),
            found(1, "eli", Why::Named, None),
        ];
        let together = scenes_together(&evidence, &["ana", "eli"]);
        assert_eq!(
            together.iter().map(|t| t.scene).collect::<Vec<_>>(),
            [0, 1],
            "the accepted name adds to the names, and to the list"
        );
        assert_eq!(together[0].reasons[0].1, vec![Why::Aided]);
        assert_eq!(together[1].reasons[1].1, vec![Why::Aided]);
    }

    #[test]
    fn what_the_author_says_about_one_character_in_one_scene_beats_the_detection() {
        let evidence = [
            found(0, "ana", Why::Named, None),
            found(0, "eli", Why::Named, None),
            found(0, "eli", Why::Excluded, None),
            found(1, "ana", Why::Listed, None),
            found(1, "", Why::Listed, None),
            found(1, "eli", Why::Confirmed, None),
            found(2, "ana", Why::Listed, None),
            found(2, "eli", Why::Listed, None),
            found(2, "eli", Why::Excluded, None),
        ];
        let together = scenes_together(&evidence, &["ana", "eli"]);
        assert_eq!(
            together.iter().map(|t| t.scene).collect::<Vec<_>>(),
            [1],
            "eli is set aside in scenes 0 and 2, even where a name or the list says she is there"
        );
        assert_eq!(together[0].reasons[1].1, vec![Why::Confirmed]);
    }

    #[test]
    fn what_the_scene_lists_is_the_only_evidence_that_counts_for_it() {
        let evidence = [
            found(0, "ana", Why::Listed, None),
            found(0, "eli", Why::Named, None),
            found(1, "ana", Why::Listed, None),
            found(1, "eli", Why::Listed, None),
            found(1, "eli", Why::Named, None),
        ];
        let together = scenes_together(&evidence, &["ana", "eli"]);
        assert_eq!(together.len(), 1, "the list leaves eli out of scene 0");
        assert_eq!(together[0].scene, 1);
        assert_eq!(together[0].reasons[1].1, vec![Why::Listed]);
    }
}
