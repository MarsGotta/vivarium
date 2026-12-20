//! Who is present in a scene when no name says so, as the AI proposes it and the author decides.
//!
//! The deterministic code finds a character in a scene by its list of who is there, by name or alias,
//! by dialogue and by point of view. What it cannot see is a character only a pronoun refers to («ella
//! le sujetó la mano»). The AI may propose such a presence, always with an exact quote of the scene;
//! the engine keeps only what the quote and the work's characters support, and the author accepts or
//! sets each one aside. Proposals wait in `.vivarium/presence.json`, next to the other pending
//! proposals, keyed by the scene's text: when the text changes, an old proposal or dismissal no longer
//! applies. Accepting writes the scene's marker through the store (see `scenes`); nothing else of the
//! author's text is touched.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::{Config, TS};

use crate::error::EngineError;
use crate::store::{self, Directory, Store};

/// The scenes a check is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PresenceScope {
    /// The parts where one member of a relationship is present and the other is not.
    Relation {
        /// The relationship's root id.
        root: String,
    },
    /// Every scene of one part.
    Part {
        /// The part's branch identifier.
        branch: String,
    },
}

/// What a check would read, said before it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PresencePreview {
    /// How many scenes.
    pub scenes: u32,
    /// How many parts they are in.
    pub parts: u32,
    /// How many characters it would look for.
    pub characters: u32,
}

/// What the AI proposed: a character in a scene, with the words of the scene that show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PresenceProposal {
    /// The part's branch identifier.
    pub branch_id: String,
    /// The part's name for the author.
    pub part: String,
    /// The scene's place in the part, from 0.
    pub scene: u32,
    /// What the scene's text was when it was proposed: what accepting or dismissing names.
    pub scene_hash: String,
    /// The character's root id.
    pub root: String,
    /// The character's name.
    pub name: String,
    /// The exact words of the scene.
    pub evidence: String,
}

/// What the author did with a proposal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PresenceChoice {
    /// The part's branch identifier.
    pub branch_id: String,
    /// The scene's text, as the proposal gave it.
    pub scene_hash: String,
    /// The character's root id.
    pub root: String,
}

pub(crate) fn declarations(config: &Config) -> [String; 4] {
    [
        PresenceScope::decl(config),
        PresencePreview::decl(config),
        PresenceProposal::decl(config),
        PresenceChoice::decl(config),
    ]
}

/// One proposal waiting for the author.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Held {
    pub(crate) branch: String,
    pub(crate) scene: String,
    pub(crate) root: String,
    pub(crate) evidence: String,
}

/// One proposal the author set aside.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Dismissal {
    branch: String,
    scene: String,
    root: String,
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    proposals: Vec<Held>,
    #[serde(default)]
    dismissed: Vec<Dismissal>,
}

const AT: &str = ".vivarium/presence.json";

fn read(work: &Directory) -> (File, Option<String>) {
    match work.read(&PathBuf::from(AT)) {
        Ok(bytes) => (
            serde_json::from_slice(&bytes).unwrap_or_default(),
            Some(store::hash(&bytes)),
        ),
        Err(_) => (File::default(), None),
    }
}

fn save(
    store: &mut Store,
    work: &Directory,
    file: &File,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let bytes =
        serde_json::to_vec_pretty(file).map_err(|error| EngineError::Io(error.to_string()))?;
    let at = PathBuf::from(AT);
    match base {
        Some(base) => store
            .write_inside(work, &at, &bytes, base)
            .map_err(EngineError::from)?,
        None => store
            .create_inside(work, &at, &bytes, true)
            .map_err(EngineError::from)?,
    }
    store.versioned_paths(work.path(), &[&at]);
    Ok(())
}

/// What waits for the author.
pub(crate) fn held(work: &Directory) -> Vec<Held> {
    read(work).0.proposals
}

/// What the author set aside, read once.
pub(crate) struct SetAside(Vec<Dismissal>);

impl SetAside {
    pub(crate) fn read(work: &Directory) -> Self {
        Self(read(work).0.dismissed)
    }

    /// Whether the author set this proposal aside for this text of the scene.
    pub(crate) fn has(&self, branch: &str, scene: &str, root: &str) -> bool {
        self.0
            .iter()
            .any(|found| found.branch == branch && found.scene == scene && found.root == root)
    }
}

/// Keeps a proposal, replacing an earlier one about the same character in the same text.
pub(crate) fn keep(store: &mut Store, work: &Directory, more: Held) -> Result<(), EngineError> {
    let (mut file, base) = read(work);
    file.proposals.retain(|found| {
        !(found.branch == more.branch && found.scene == more.scene && found.root == more.root)
    });
    file.proposals.push(more);
    save(store, work, &file, base.as_deref())
}

/// Takes a proposal away because the author decided it; a dismissal also remembers it.
pub(crate) fn settle(
    store: &mut Store,
    work: &Directory,
    choice: &PresenceChoice,
    set_aside: bool,
) -> Result<(), EngineError> {
    let (mut file, base) = read(work);
    file.proposals.retain(|found| {
        !(found.branch == choice.branch_id
            && found.scene == choice.scene_hash
            && found.root == choice.root)
    });
    if set_aside {
        let dismissal = Dismissal {
            branch: choice.branch_id.clone(),
            scene: choice.scene_hash.clone(),
            root: choice.root.clone(),
        };
        if !file.dismissed.contains(&dismissal) {
            file.dismissed.push(dismissal);
        }
    }
    save(store, work, &file, base.as_deref())
}

/// A character of the work, as the check knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Character {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) aliases: Vec<String>,
}

/// What a proposal came to once the engine looked at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Kept for the author.
    Keep,
    /// The names already show they are there: nothing to ask.
    Covered,
    /// The author already set it aside for this text.
    Dismissed,
}

/// What the engine knows about the place a proposal is about.
pub(crate) struct Place<'a> {
    /// The scene's saved text.
    pub(crate) text: &'a str,
    /// Whether the deterministic reasons already put the character in the scene.
    pub(crate) covered: bool,
    /// Whether the author set this proposal aside for this text.
    pub(crate) dismissed: bool,
}

/// Whether `quote` is in `text`, word for word: spaces and line breaks may differ, nothing else.
pub(crate) fn quoted(text: &str, quote: &str) -> bool {
    let squash = |value: &str| value.split_whitespace().collect::<Vec<_>>().join(" ");
    let quote = squash(quote);
    quote.chars().filter(|c| c.is_alphanumeric()).count() >= 3 && squash(text).contains(&quote)
}

/// Judges a proposal: the character must be one of the run's, the quote must be in the scene's saved
/// text, and what the names already show, or the author already set aside, is dropped.
///
/// # Errors
/// Why the proposal is refused, in words the model can act on.
pub(crate) fn judge(
    root: &str,
    quote: &str,
    allowed: &[Character],
    place: &Place<'_>,
) -> Result<Verdict, EngineError> {
    if !allowed.iter().any(|character| character.id == root) {
        return Err(EngineError::Invalid(format!(
            "{root} is not a character you were asked about: use a root id from list_roots whose type is a character"
        )));
    }
    if !quoted(place.text, quote) {
        return Err(EngineError::Invalid(
            "the evidence is not in that scene's saved text: quote it exactly, from read_scene"
                .to_owned(),
        ));
    }
    Ok(if place.covered {
        Verdict::Covered
    } else if place.dismissed {
        Verdict::Dismissed
    } else {
        Verdict::Keep
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aida() -> Vec<Character> {
        vec![Character {
            id: "roots/characters/aida.md".to_owned(),
            name: "Aida Barnes".to_owned(),
            aliases: Vec::new(),
        }]
    }

    fn place(text: &str) -> Place<'_> {
        Place {
            text,
            covered: false,
            dismissed: false,
        }
    }

    const TEXT: &str = "Edith cruzó el patio.\nElla le sujetó la mano\ny no la soltó.";

    #[test]
    fn a_quote_must_be_in_the_scene_word_for_word() {
        assert!(quoted(TEXT, "Ella le sujetó la mano"));
        assert!(quoted(TEXT, "Ella le sujetó la mano y no la soltó."));
        assert!(!quoted(TEXT, "Ella le soltó la mano"), "other words");
        assert!(!quoted(TEXT, "ella le sujetó la mano"), "other case");
        assert!(!quoted(TEXT, "  . "), "nothing to show");
        assert!(!quoted(TEXT, "la"), "too little to show anything");
    }

    #[test]
    fn a_proposal_with_a_quote_of_the_scene_for_a_character_of_the_run_is_kept() {
        let verdict = judge(
            "roots/characters/aida.md",
            "Ella le sujetó la mano",
            &aida(),
            &place(TEXT),
        );
        assert_eq!(verdict.ok(), Some(Verdict::Keep));
    }

    #[test]
    fn a_root_that_is_not_a_character_of_the_run_is_refused() {
        for root in ["roots/places/el-faro.md", "../outside.md", ""] {
            let refused = judge(root, "Ella le sujetó la mano", &aida(), &place(TEXT));
            assert!(
                matches!(&refused, Err(EngineError::Invalid(why)) if why.contains("not a character")),
                "{root}: {refused:?}"
            );
        }
    }

    #[test]
    fn evidence_that_is_not_in_the_scene_is_refused() {
        for quote in ["Aida sonrió.", "", "   ", "Ella le sujetó la mano derecha"] {
            let refused = judge("roots/characters/aida.md", quote, &aida(), &place(TEXT));
            assert!(
                matches!(&refused, Err(EngineError::Invalid(why)) if why.contains("not in that scene")),
                "{quote:?}: {refused:?}"
            );
        }
    }

    #[test]
    fn what_the_names_already_show_or_the_author_set_aside_is_dropped() {
        let covered = Place {
            covered: true,
            ..place(TEXT)
        };
        assert_eq!(
            judge(
                "roots/characters/aida.md",
                "Ella le sujetó la mano",
                &aida(),
                &covered
            )
            .ok(),
            Some(Verdict::Covered)
        );
        let dismissed = Place {
            dismissed: true,
            ..place(TEXT)
        };
        assert_eq!(
            judge(
                "roots/characters/aida.md",
                "Ella le sujetó la mano",
                &aida(),
                &dismissed
            )
            .ok(),
            Some(Verdict::Dismissed)
        );
        // A refusal comes before a drop: a quote that is not there is never accepted quietly.
        let bad = judge(
            "roots/characters/aida.md",
            "Nada de esto",
            &aida(),
            &covered,
        );
        assert!(bad.is_err());
    }
}
